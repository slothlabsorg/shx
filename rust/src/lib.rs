//! # shx
//!
//! A type-safe shell runner with **safe-by-default** interpolation and typed
//! output parsers — the Rust port of the [`shx`] TypeScript library.
//!
//! Shelling out is usually either unsafe (string-concatenated `sh -c "..."` —
//! hello injection) or stringly-typed (you hand-parse every `stdout`). `shx`
//! fixes both:
//!
//! - **Injection-proof by construction.** A command spawns a program directly
//!   with an argv array. There is *no shell*, so a value you interpolate can
//!   never break out into another command, no matter what it contains — spaces,
//!   `;`, `$(...)`, quotes. Each value is exactly one argument.
//! - **Output is typed.** [`Cmd::text`], [`Cmd::lines`], [`Cmd::json`] (with the
//!   `serde` feature), and [`Cmd::parse`] make parsing part of running, not an
//!   afterthought.
//!
//! ```no_run
//! use shx::Cmd;
//!
//! let branch = Cmd::new("git").args(["rev-parse", "--abbrev-ref", "HEAD"]).text()?;
//! let files = Cmd::new("git").arg("ls-files").lines()?;
//! # Ok::<(), shx::ShxError>(())
//! ```
//!
//! ## Why safe-by-default matters
//!
//! ```
//! use shx::Cmd;
//!
//! let name = "foo; rm -rf / #";
//! let cmd = Cmd::new("docker").arg("rm").arg(name);
//! // argv == ["docker", "rm", "foo; rm -rf / #"]  ← one argument, no shell
//! assert_eq!(cmd.argv(), &["docker", "rm", "foo; rm -rf / #"]);
//! ```
//!
//! There is no string a caller can pass that breaks out into another command,
//! because there is no shell to break out of.
//!
//! ## The [`cmd!`] macro
//!
//! For terseness, [`cmd!`] builds a [`Cmd`]. Every interpolated expression is a
//! single argument — the macro never splits values on whitespace:
//!
//! ```
//! use shx::cmd;
//!
//! let file = "my file.txt";
//! let c = cmd!("cat", file);
//! assert_eq!(c.argv(), &["cat", "my file.txt"]);
//! ```
//!
//! [`shx`]: https://github.com/SlothLabs/shx

// `ShxError` is intentionally a rich, by-value error carrying the full command
// context (argv, stdout, stderr, timings). That makes it larger than the lint's
// threshold, but boxing it on every fallible method would hurt ergonomics for
// the common success path, so we accept the size here.
#![allow(clippy::result_large_err)]

mod command;
mod error;
pub mod parsers;
mod regex;

pub use command::Cmd;
pub use error::{Output, ShxError};

/// The error returned by [`Cmd::json`], distinguishing a command failure from a
/// JSON parse failure. Available with the `serde` feature.
#[cfg(feature = "serde")]
#[derive(Debug)]
pub enum JsonError {
    /// The command failed (disallowed exit, spawn failure, or timeout).
    Shx(ShxError),
    /// The command succeeded but its stdout was not valid JSON for `T`.
    Parse(serde_json::Error),
}

#[cfg(feature = "serde")]
impl std::fmt::Display for JsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JsonError::Shx(e) => write!(f, "{e}"),
            JsonError::Parse(e) => write!(f, "shx: invalid JSON: {e}"),
        }
    }
}

#[cfg(feature = "serde")]
impl std::error::Error for JsonError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            JsonError::Shx(e) => Some(e),
            JsonError::Parse(e) => Some(e),
        }
    }
}

/// Build a [`Cmd`] tersely. The first argument is the program; each remaining
/// expression becomes exactly one argument (never split on whitespace, never
/// shell-interpreted).
///
/// ```
/// use shx::cmd;
///
/// let rev = "HEAD~3";
/// let c = cmd!("git", "log", rev);
/// assert_eq!(c.argv(), &["git", "log", "HEAD~3"]);
/// ```
///
/// To splat a collection of arguments, build with [`Cmd::args`] instead.
#[macro_export]
macro_rules! cmd {
    ($program:expr $(, $arg:expr )* $(,)?) => {{
        let cmd = $crate::Cmd::new($program);
        $( let cmd = cmd.arg($arg); )*
        cmd
    }};
}
