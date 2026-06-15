//! Execution tests mirroring `test/run.test.ts`, using real subprocesses.
//!
//! The library itself never uses a shell. These tests, however, are allowed to
//! spawn `/bin/sh` *as a fixture* to produce deterministic stdout/stderr/exit
//! behavior — the program is still passed as a normal argv to the library.

use std::time::Duration;

use shx::Cmd;

const SH: &str = "/bin/sh";

#[test]
fn text_returns_trimmed_stdout() {
    let out = Cmd::new("printf").arg("  hello\n").text().unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn lines_splits_and_drops_empties() {
    let out = Cmd::new("printf").arg("a\n\nb\n").lines().unwrap();
    assert_eq!(out, vec!["a", "b"]);
}

#[test]
fn parse_runs_a_custom_parser() {
    let n = Cmd::new("printf")
        .arg("21")
        .parse(|s| s.trim().parse::<i32>().unwrap() * 2)
        .unwrap();
    assert_eq!(n, 42);
}

#[test]
fn non_zero_exit_errors_with_context() {
    let err = Cmd::new(SH)
        .args(["-c", "printf boom >&2; exit 3"])
        .run()
        .unwrap_err();
    assert_eq!(err.exit_code, Some(3));
    assert!(err.stderr.contains("boom"), "stderr: {}", err.stderr);
    assert!(err.to_string().contains("boom"), "message: {}", err);
    assert!(!err.timed_out);
}

#[test]
fn output_returns_failing_result_without_error() {
    // output() is the "nothrow" equivalent: it never errors on a bad exit.
    let result = Cmd::new(SH).args(["-c", "exit 7"]).output().unwrap();
    assert!(!result.ok);
    assert_eq!(result.exit_code, Some(7));
}

#[test]
fn allow_exit_codes_widens_success() {
    let result = Cmd::new(SH)
        .args(["-c", "exit 2"])
        .allow_exit_codes([2])
        .run()
        .unwrap();
    assert!(result.ok);
    assert_eq!(result.exit_code, Some(2));
}

#[test]
fn timeout_kills_and_reports_timed_out() {
    let err = Cmd::new("sleep")
        .arg("10")
        .timeout(Duration::from_millis(150))
        .run()
        .unwrap_err();
    assert!(err.timed_out, "expected timed_out, message: {err}");
}

#[test]
fn stdin_is_piped_to_the_process() {
    // `cat` echoes stdin back to stdout.
    let out = Cmd::new("cat").stdin("abc").text().unwrap();
    assert_eq!(out, "abc");
}

#[test]
fn stdin_accepts_bytes() {
    let out = Cmd::new("cat").stdin(b"hello".to_vec()).text().unwrap();
    assert_eq!(out, "hello");
}

#[test]
fn spawn_failure_errors() {
    let err = Cmd::new("definitely-not-a-real-binary-xyz")
        .run()
        .unwrap_err();
    assert_eq!(err.exit_code, None);
    // The spawn error is preserved as the std::error::Error source.
    assert!(std::error::Error::source(&err).is_some());
}

#[test]
fn current_dir_changes_working_directory() {
    let out = Cmd::new("pwd").current_dir("/tmp").text().unwrap();
    // macOS symlinks /tmp -> /private/tmp; just assert it ends with tmp.
    assert!(out.ends_with("tmp"), "pwd was {out}");
}

#[test]
fn env_is_passed_to_the_child() {
    let out = Cmd::new(SH)
        .args(["-c", "printf %s \"$SHX_TEST_VAR\""])
        .env("SHX_TEST_VAR", "orbit")
        .text()
        .unwrap();
    assert_eq!(out, "orbit");
}

#[test]
fn output_reports_duration() {
    let result = Cmd::new("printf").arg("x").output().unwrap();
    assert!(result.ok);
    // duration_ms is a u128; just confirm the field is populated and small.
    assert!(result.duration_ms < 60_000);
}
