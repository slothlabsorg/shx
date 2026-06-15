//! Parser tests mirroring the reference TS suite (`test/parsers.test.ts`).

use shx::parsers;

#[test]
fn columns_splits_aligned_tables() {
    let out = "NAME   READY  STATUS\nweb    1/1    Running\napi    0/1    Pending\n";
    assert_eq!(
        parsers::columns(out),
        vec![
            vec!["NAME", "READY", "STATUS"],
            vec!["web", "1/1", "Running"],
            vec!["api", "0/1", "Pending"],
        ]
    );
}

#[test]
fn match_returns_first_capture_group_or_none() {
    let version = parsers::match_re(r"version (\d+\.\d+\.\d+)");
    assert_eq!(version("git version 2.43.0"), Some("2.43.0".to_string()));
    assert_eq!(version("no version here"), None);
}

#[test]
fn match_returns_whole_match_without_capture_group() {
    let digits = parsers::match_re(r"\d+");
    assert_eq!(digits("abc 123 def"), Some("123".to_string()));
}

#[test]
fn csv_handles_quotes_commas_and_newlines() {
    let csv = "name,note\n\"Doe, John\",\"say \"\"hi\"\"\nthere\"\nplain,value";
    assert_eq!(
        parsers::csv(csv),
        vec![
            vec!["name", "note"],
            vec!["Doe, John", "say \"hi\"\nthere"],
            vec!["plain", "value"],
        ]
    );
}

#[test]
fn csv_flushes_final_row_without_trailing_newline() {
    assert_eq!(parsers::csv("a,b,c"), vec![vec!["a", "b", "c"]]);
}

#[test]
fn lines_drops_blank_lines() {
    assert_eq!(parsers::lines("a\n\r\nb\n"), vec!["a", "b"]);
}

#[test]
fn trimmed_trims_whole_output() {
    assert_eq!(parsers::trimmed("  hello \n\n"), "hello");
}
