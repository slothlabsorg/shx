//! The [`Cmd`] builder: configure, then run or parse.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command as StdCommand, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use wait_timeout::ChildExt;

use crate::error::{Output, ShxError};

/// A lazily-executed command.
///
/// `Cmd` is a builder: it spawns a program **directly with an argv array** —
/// there is no shell, so a value you pass via [`Cmd::arg`] can never break out
/// into another command, no matter what it contains (spaces, `;`, `$(...)`,
/// quotes). That is the library's core safety property.
///
/// ```
/// use shx::Cmd;
///
/// // `user` is always exactly one argument, even if it is `"a; rm -rf /"`.
/// let user = "a; rm -rf /";
/// let cmd = Cmd::new("echo").arg(user);
/// assert_eq!(cmd.argv(), &["echo", "a; rm -rf /"]);
/// ```
#[derive(Debug, Clone)]
pub struct Cmd {
    argv: Vec<String>,
    cwd: Option<PathBuf>,
    env: BTreeMap<String, String>,
    timeout: Option<Duration>,
    stdin: Option<Vec<u8>>,
    allowed_exit_codes: Vec<i32>,
}

impl Cmd {
    /// Start a command with the given program. Subsequent values are added with
    /// [`Cmd::arg`] / [`Cmd::args`] and are never split or shell-interpreted.
    pub fn new(program: impl Into<String>) -> Self {
        Cmd {
            argv: vec![program.into()],
            cwd: None,
            env: BTreeMap::new(),
            timeout: None,
            stdin: None,
            allowed_exit_codes: vec![0],
        }
    }

    /// Append a single argument. The value is passed verbatim as one argv
    /// element — never tokenized on whitespace, never passed through a shell.
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.argv.push(arg.into());
        self
    }

    /// Append several arguments, each as its own argv element.
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.argv.extend(args.into_iter().map(Into::into));
        self
    }

    /// Set the working directory for the child process.
    pub fn current_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }

    /// Set an environment variable, merged over the inherited environment.
    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.insert(key.into(), value.into());
        self
    }

    /// Set several environment variables at once.
    pub fn envs<I, K, V>(mut self, vars: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        for (k, v) in vars {
            self.env.insert(k.into(), v.into());
        }
        self
    }

    /// Kill the process if it runs longer than `dur`. A timeout produces a
    /// [`ShxError`] with [`timed_out`](ShxError::timed_out) set.
    pub fn timeout(mut self, dur: Duration) -> Self {
        self.timeout = Some(dur);
        self
    }

    /// Data to write to the child's stdin. Accepts anything convertible to
    /// bytes (`&str`, `String`, `Vec<u8>`, `&[u8]`).
    pub fn stdin(mut self, input: impl Into<Vec<u8>>) -> Self {
        self.stdin = Some(input.into());
        self
    }

    /// Treat these exit codes (in addition to the default `0`) as success.
    pub fn allow_exit_codes<I: IntoIterator<Item = i32>>(mut self, codes: I) -> Self {
        for c in codes {
            if !self.allowed_exit_codes.contains(&c) {
                self.allowed_exit_codes.push(c);
            }
        }
        self
    }

    /// The argv that will be spawned (`argv[0]` is the program). Useful for
    /// logging or assertions.
    pub fn argv(&self) -> &[String] {
        &self.argv
    }

    /// Execute and return the raw [`Output`] **regardless of exit code** — the
    /// "nothrow" mode. Only an inability to spawn the program produces an
    /// `Err`. Inspect [`Output::ok`] / [`Output::exit_code`] yourself.
    ///
    /// Contrast with [`Cmd::run`], which errors on a disallowed exit.
    pub fn output(&self) -> Result<Output, ShxError> {
        self.execute()
    }

    /// Execute and return the [`Output`] only if the command succeeded (exit
    /// code in the allowed set). A disallowed exit, a spawn failure, or a
    /// timeout returns `Err(ShxError)` carrying full context.
    pub fn run(&self) -> Result<Output, ShxError> {
        let out = self.execute()?;
        if out.ok {
            Ok(out)
        } else {
            Err(ShxError::from_output(failure_message(&out), &out))
        }
    }

    /// Run and return trimmed stdout. Errors on a disallowed exit.
    pub fn text(&self) -> Result<String, ShxError> {
        Ok(self.run()?.stdout.trim().to_string())
    }

    /// Run and return non-empty stdout lines. Errors on a disallowed exit.
    pub fn lines(&self) -> Result<Vec<String>, ShxError> {
        Ok(crate::parsers::lines(&self.run()?.stdout))
    }

    /// Run and transform stdout with a custom parser. Errors on a disallowed
    /// exit; the parser itself runs only on success.
    pub fn parse<T>(&self, parser: impl FnOnce(&str) -> T) -> Result<T, ShxError> {
        let out = self.run()?;
        Ok(parser(&out.stdout))
    }

    /// Run and parse stdout as JSON, deserialized into `T`.
    ///
    /// Available with the `serde` feature. A disallowed exit returns
    /// `Err(JsonError::Shx)`; malformed JSON returns `Err(JsonError::Parse)`.
    #[cfg(feature = "serde")]
    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T, crate::JsonError> {
        let out = self.run().map_err(crate::JsonError::Shx)?;
        serde_json::from_str(&out.stdout).map_err(crate::JsonError::Parse)
    }

    fn execute(&self) -> Result<Output, ShxError> {
        let command = self.argv.join(" ");
        let start = Instant::now();

        let mut std_cmd = StdCommand::new(&self.argv[0]);
        std_cmd.args(&self.argv[1..]);
        if let Some(cwd) = &self.cwd {
            std_cmd.current_dir(cwd);
        }
        for (k, v) in &self.env {
            std_cmd.env(k, v);
        }
        std_cmd.stdout(Stdio::piped());
        std_cmd.stderr(Stdio::piped());
        std_cmd.stdin(if self.stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });

        let mut child = match std_cmd.spawn() {
            Ok(child) => child,
            Err(err) => {
                let out = self.spawn_failure_output(&command, start);
                let msg = format!("shx: failed to run `{command}`: {err}");
                return Err(ShxError::from_output_with_source(msg, &out, err));
            }
        };

        // Stream stdin on a thread so a large payload cannot deadlock against a
        // full stdout pipe.
        let stdin_handle = if let Some(data) = self.stdin.clone() {
            child.stdin.take().map(|mut sink| {
                thread::spawn(move || {
                    let _ = sink.write_all(&data);
                    // Dropping `sink` closes the pipe (EOF for the child).
                })
            })
        } else {
            None
        };

        // Capture stdout/stderr on threads for the same reason.
        let out_handle = child.stdout.take().map(|mut r| {
            thread::spawn(move || {
                let mut buf = Vec::new();
                let _ = r.read_to_end(&mut buf);
                buf
            })
        });
        let err_handle = child.stderr.take().map(|mut r| {
            thread::spawn(move || {
                let mut buf = Vec::new();
                let _ = r.read_to_end(&mut buf);
                buf
            })
        });

        let mut timed_out = false;
        let status = match self.timeout {
            Some(dur) => match child.wait_timeout(dur).expect("wait_timeout failed") {
                Some(status) => status,
                None => {
                    timed_out = true;
                    let _ = child.kill();
                    child.wait().expect("wait after kill failed")
                }
            },
            None => child.wait().expect("wait failed"),
        };

        if let Some(h) = stdin_handle {
            let _ = h.join();
        }
        let stdout = out_handle
            .map(|h| h.join().unwrap_or_default())
            .unwrap_or_default();
        let stderr = err_handle
            .map(|h| h.join().unwrap_or_default())
            .unwrap_or_default();

        let exit_code = status.code();
        let signal = exit_signal(&status);
        let ok = exit_code.is_some_and(|c| self.allowed_exit_codes.contains(&c));

        Ok(Output {
            command,
            argv: self.argv.clone(),
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
            exit_code,
            signal,
            ok,
            duration_ms: start.elapsed().as_millis(),
            timed_out,
        })
    }

    fn spawn_failure_output(&self, command: &str, start: Instant) -> Output {
        Output {
            command: command.to_string(),
            argv: self.argv.clone(),
            stdout: String::new(),
            stderr: String::new(),
            exit_code: None,
            signal: None,
            ok: false,
            duration_ms: start.elapsed().as_millis(),
            timed_out: false,
        }
    }
}

fn failure_message(out: &Output) -> String {
    if out.timed_out {
        return format!(
            "shx: `{}` timed out after {}ms",
            out.command, out.duration_ms
        );
    }
    match out.exit_code {
        None => format!(
            "shx: `{}` was killed by signal {}",
            out.command,
            out.signal.map(|s| s.to_string()).unwrap_or_default()
        ),
        Some(code) => {
            let tail = out.stderr.trim().lines().next_back().unwrap_or("");
            if tail.is_empty() {
                format!("shx: `{}` exited with code {code}", out.command)
            } else {
                format!("shx: `{}` exited with code {code}: {tail}", out.command)
            }
        }
    }
}

#[cfg(unix)]
fn exit_signal(status: &std::process::ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

#[cfg(not(unix))]
fn exit_signal(_status: &std::process::ExitStatus) -> Option<i32> {
    None
}
