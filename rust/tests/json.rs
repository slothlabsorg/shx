//! JSON parsing tests (require the `serde` feature).
#![cfg(feature = "serde")]

use serde::Deserialize;
use shx::{Cmd, JsonError};

#[derive(Debug, Deserialize)]
struct Payload {
    n: i32,
    ok: bool,
}

#[test]
fn json_parses_typed_output() {
    let data: Payload = Cmd::new("printf")
        .arg(r#"{"n":42,"ok":true}"#)
        .json()
        .unwrap();
    assert_eq!(data.n, 42);
    assert!(data.ok);
}

#[test]
fn json_errors_on_malformed_output() {
    let err = Cmd::new("printf")
        .arg("not json")
        .json::<Payload>()
        .unwrap_err();
    assert!(matches!(err, JsonError::Parse(_)));
}

#[test]
fn json_surfaces_command_failure() {
    let err = Cmd::new("/bin/sh")
        .args(["-c", "exit 1"])
        .json::<Payload>()
        .unwrap_err();
    assert!(matches!(err, JsonError::Shx(_)));
}

#[test]
fn standalone_json_parser() {
    let v: Payload = shx::parsers::json(r#"{"n":1,"ok":false}"#).unwrap();
    assert_eq!(v.n, 1);
    assert!(!v.ok);
}
