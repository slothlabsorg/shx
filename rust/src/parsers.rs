//! Standalone, reusable parsers for command output.
//!
//! Each parser is a plain function `fn(&str) -> T`, so they compose with
//! [`Cmd::parse`](crate::Cmd::parse) or stand on their own:
//!
//! ```
//! use shx::parsers;
//!
//! let rows = parsers::csv("a,b\n1,2");
//! assert_eq!(rows, vec![vec!["a", "b"], vec!["1", "2"]]);
//! ```

/// Trimmed whole-output string.
///
/// ```
/// assert_eq!(shx::parsers::trimmed("  hi \n"), "hi");
/// ```
pub fn trimmed(stdout: &str) -> String {
    stdout.trim().to_string()
}

/// Non-empty lines, with trailing `\r` stripped.
///
/// Blank lines (including a lone `\r`) are dropped, matching the reference
/// implementation's `split(/\r?\n/).filter(len > 0)`.
///
/// ```
/// assert_eq!(shx::parsers::lines("a\n\r\nb\n"), vec!["a", "b"]);
/// ```
pub fn lines(stdout: &str) -> Vec<String> {
    stdout
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .filter(|line| !line.is_empty())
        .map(|line| line.to_string())
        .collect()
}

/// Whitespace-delimited columns — handy for the many CLIs that print aligned
/// tables (`kubectl get`, `docker ps`, `ps aux`). One `Vec<String>` per line.
///
/// ```
/// let out = "NAME READY\nweb 1/1\n";
/// assert_eq!(
///     shx::parsers::columns(out),
///     vec![vec!["NAME", "READY"], vec!["web", "1/1"]],
/// );
/// ```
pub fn columns(stdout: &str) -> Vec<Vec<String>> {
    lines(stdout)
        .iter()
        .map(|line| line.split_whitespace().map(|s| s.to_string()).collect())
        .collect()
}

/// Build a parser returning the first regex capture group, or `None` when the
/// pattern does not match.
///
/// This is a tiny self-contained matcher (no `regex` dependency) supporting the
/// common subset needed for CLI output scraping: literal characters, character
/// classes (`[...]`, including ranges and `\d`/`\w`/`\s`), the predefined
/// escapes `\d` `\w` `\s` and their negations, `.`, anchors `^`/`$`, the
/// quantifiers `*` `+` `?` and `{m}`/`{m,}`/`{m,n}` (greedy), and a single
/// capture group `(...)`. If a capture group is present its first match is
/// returned; otherwise the whole match is returned.
///
/// ```
/// let version = shx::parsers::match_re(r"version (\d+\.\d+\.\d+)");
/// assert_eq!(version("git version 2.43.0"), Some("2.43.0".to_string()));
/// assert_eq!(version("no version here"), None);
/// ```
pub fn match_re(pattern: &str) -> impl Fn(&str) -> Option<String> {
    let re = crate::regex::Regex::compile(pattern);
    move |stdout: &str| {
        re.find(stdout)
            .map(|m| m.group(1).unwrap_or_else(|| m.whole()).to_string())
    }
}

/// RFC-4180-ish CSV: handles quoted fields, escaped quotes (`""`), embedded
/// commas, and embedded newlines.
///
/// ```
/// let csv = "name,note\n\"Doe, John\",\"a\nb\"";
/// let rows = shx::parsers::csv(csv);
/// assert_eq!(rows[1], vec!["Doe, John", "a\nb"]);
/// ```
pub fn csv(stdout: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;

    let chars: Vec<char> = stdout.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if in_quotes {
            if ch == '"' {
                if chars.get(i + 1) == Some(&'"') {
                    field.push('"');
                    i += 1;
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            i += 1;
            continue;
        }
        match ch {
            '"' => in_quotes = true,
            ',' => {
                row.push(std::mem::take(&mut field));
            }
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            _ => field.push(ch),
        }
        i += 1;
    }

    // Flush a trailing field/row when the input has no final newline.
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Parse JSON into a type implementing [`serde::de::DeserializeOwned`].
///
/// Available with the `serde` feature. Returns the `serde_json` error on
/// failure so callers can decide how to surface it.
#[cfg(feature = "serde")]
pub fn json<T: serde::de::DeserializeOwned>(stdout: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(stdout)
}
