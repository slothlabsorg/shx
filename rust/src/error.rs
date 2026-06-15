//! The error and result types produced when a command runs.

use std::error::Error;
use std::fmt;

/// The raw outcome of running a [`Cmd`](crate::Cmd).
///
/// Returned by [`Cmd::output`](crate::Cmd::output) (which never errors on a
/// non-zero exit) and carried inside [`ShxError`] (which is produced by
/// [`Cmd::run`](crate::Cmd::run) on failure). It is also handed to the parser
/// methods before they extract a typed value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Human-readable reconstruction of the command, for logs.
    pub command: String,
    /// The exact argv that was spawned (`argv[0]` is the program).
    pub argv: Vec<String>,
    /// Captured standard output.
    pub stdout: String,
    /// Captured standard error.
    pub stderr: String,
    /// Exit code, or `None` if the process was killed by a signal.
    pub exit_code: Option<i32>,
    /// Terminating signal number, if the process was killed by one (Unix).
    pub signal: Option<i32>,
    /// `true` when the exit code was in the allowed set.
    pub ok: bool,
    /// Wall-clock duration in milliseconds.
    pub duration_ms: u128,
    /// `true` when the command was killed because it exceeded its timeout.
    pub timed_out: bool,
}

/// Raised when a command exits with a code outside its allowed set, fails to
/// spawn, or times out.
///
/// It carries the full [`Output`]-style context so callers can inspect
/// `stdout`/`stderr`/`exit_code` without re-running the command. The fields are
/// re-exposed directly (rather than only via the wrapped [`Output`]) to mirror
/// the ergonomics of the reference implementation.
#[derive(Debug)]
pub struct ShxError {
    message: String,
    /// Human-readable reconstruction of the command.
    pub command: String,
    /// The exact argv that was spawned.
    pub argv: Vec<String>,
    /// Exit code, or `None` if killed by a signal or never started.
    pub exit_code: Option<i32>,
    /// Terminating signal number, if any.
    pub signal: Option<i32>,
    /// Captured standard output up to the point of failure.
    pub stdout: String,
    /// Captured standard error up to the point of failure.
    pub stderr: String,
    /// `true` when the failure was a timeout.
    pub timed_out: bool,
    /// Wall-clock duration in milliseconds.
    pub duration_ms: u128,
    /// The underlying spawn error, when the failure was a spawn failure.
    source: Option<std::io::Error>,
}

impl ShxError {
    /// Build an error from a finished [`Output`] and a rendered message.
    pub(crate) fn from_output(message: String, out: &Output) -> Self {
        ShxError {
            message,
            command: out.command.clone(),
            argv: out.argv.clone(),
            exit_code: out.exit_code,
            signal: out.signal,
            stdout: out.stdout.clone(),
            stderr: out.stderr.clone(),
            timed_out: out.timed_out,
            duration_ms: out.duration_ms,
            source: None,
        }
    }

    /// Build an error that carries an underlying I/O cause (spawn failure).
    pub(crate) fn from_output_with_source(
        message: String,
        out: &Output,
        source: std::io::Error,
    ) -> Self {
        let mut err = ShxError::from_output(message, out);
        err.source = Some(source);
        err
    }
}

impl fmt::Display for ShxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for ShxError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_ref().map(|e| e as &(dyn Error + 'static))
    }
}
