//! Argv-building / safety tests mirroring `test/argv.test.ts`.
//!
//! The Rust port has no tagged templates; the equivalent guarantee is that a
//! value passed to `.arg()` / `cmd!` is always exactly one argv element.

use shx::{cmd, Cmd};

#[test]
fn program_and_args_build_argv() {
    let c = Cmd::new("git").args(["rev-parse", "HEAD"]);
    assert_eq!(c.argv(), &["git", "rev-parse", "HEAD"]);
}

#[test]
fn interpolated_value_is_always_exactly_one_argument() {
    let evil = "a; rm -rf / $(whoami)";
    let c = Cmd::new("echo").arg(evil);
    assert_eq!(c.argv(), &["echo", "a; rm -rf / $(whoami)"]);
}

#[test]
fn value_with_spaces_stays_one_argument() {
    let c = Cmd::new("app").arg(format!("--name={}", "my app"));
    assert_eq!(c.argv(), &["app", "--name=my app"]);
}

#[test]
fn args_expand_to_multiple_arguments() {
    let c = Cmd::new("grep").arg("x").args(["a.rs", "b.rs"]);
    assert_eq!(c.argv(), &["grep", "x", "a.rs", "b.rs"]);
}

#[test]
fn cmd_macro_keeps_each_value_as_one_arg() {
    let evil = "a; rm -rf /";
    let c = cmd!("echo", "hello", evil);
    assert_eq!(c.argv(), &["echo", "hello", "a; rm -rf /"]);
}

#[test]
fn cmd_macro_program_only() {
    let c = cmd!("ls");
    assert_eq!(c.argv(), &["ls"]);
}
