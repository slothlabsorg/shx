# shx

**Type-safe shell runner with safe-by-default interpolation and typed output
parsers.**

Shelling out from Rust is easy to get wrong: build a `sh -c "..."` string and
you have invited command injection; capture `Output` and you are back to
hand-parsing `stdout` for every call. `shx` fixes both.

- **Injection-proof by construction.** A command spawns a program *directly with
  an argv array* — there is **no shell**. Every value you pass with `.arg(...)`
  is exactly one argument, no matter what it contains (spaces, `;`, `$(...)`,
  quotes). There is no string a caller can pass that breaks out into another
  command, because there is no shell to break out of.
- **Output is typed.** `.text()`, `.lines()`, `.json::<T>()`, and `.parse(fn)`
  make parsing part of running, not an afterthought.
- **Tiny dependency footprint.** Only `wait-timeout` by default; `serde` /
  `serde_json` are gated behind an optional `serde` feature.

```rust
use shx::Cmd;

let branch = Cmd::new("git")
    .args(["rev-parse", "--abbrev-ref", "HEAD"])
    .text()?;

let files = Cmd::new("git").arg("ls-files").lines()?;

// Safe even if `id` contains spaces, ';', or '$(...)':
Cmd::new("docker").arg("stop").arg(id).run()?;
# Ok::<(), shx::ShxError>(())
```

## Why safe-by-default matters

```rust
use shx::Cmd;

let name = "foo; rm -rf / #";
let cmd = Cmd::new("docker").arg("rm").arg(name);
// argv == ["docker", "rm", "foo; rm -rf / #"]   ← one argument, no shell
assert_eq!(cmd.argv(), &["docker", "rm", "foo; rm -rf / #"]);
```

Rust has no tagged templates, so the ergonomic equivalent is the builder (and
the `cmd!` macro). The safety property is the same: **interpolated values are
always single arguments**.

```rust
use shx::cmd;

let rev = "HEAD~3";
let c = cmd!("git", "log", rev);
assert_eq!(c.argv(), &["git", "log", "HEAD~3"]);
```

## Install

The crate name `shx` is taken on crates.io, so install from git (this keeps the
`use shx::...` import):

```bash
cargo add shx --git https://github.com/slothlabsorg/shx
# JSON parsing (.json::<T>()) lives behind the `serde` feature:
cargo add shx --git https://github.com/slothlabsorg/shx --features serde
```

or in `Cargo.toml`:

```toml
[dependencies]
shx = { git = "https://github.com/slothlabsorg/shx", features = ["serde"] }
```

Publishing to crates.io requires renaming the package (because `shx` is taken);
see [RELEASING.md](../RELEASING.md).

## Running commands

`Cmd` is a builder. Configure it with chainable methods, then run it with a
parser method (or `.run()` / `.output()` for the raw result):

```rust
use std::time::Duration;
use shx::Cmd;

let result = Cmd::new("cargo")
    .arg("test")
    .current_dir("/path/to/crate")
    .env("CI", "true")
    .timeout(Duration::from_secs(60))
    .run()?; // -> Output { stdout, stderr, exit_code, ok, duration_ms, timed_out, .. }
# Ok::<(), shx::ShxError>(())
```

### Throw vs. nothrow

| Method       | On a disallowed exit code        |
|--------------|----------------------------------|
| `.run()`     | returns `Err(ShxError)`          |
| `.output()`  | returns `Ok(Output)` (inspect `ok` yourself) |

```rust
use shx::Cmd;

// nothrow-style: never errors on a non-zero exit
let out = Cmd::new("grep")
    .args(["needle", "haystack"])
    .allow_exit_codes([1]) // grep exits 1 on "no match"
    .output()?;
println!("matched: {}", out.ok);
# Ok::<(), shx::ShxError>(())
```

### Parsers

| Method            | Returns               | Notes                          |
|-------------------|-----------------------|--------------------------------|
| `.text()`         | `String`              | trimmed stdout                 |
| `.lines()`        | `Vec<String>`         | non-empty lines                |
| `.json::<T>()`    | `T`                   | `serde` feature                |
| `.parse(fn)`      | `T`                   | your own `Fn(&str) -> T`       |
| `.run()`          | `Output`              | raw result; errors on bad exit |
| `.output()`       | `Output`              | raw result; never errors on exit |

Standalone parsers are exported for reuse:

```rust
use shx::{Cmd, parsers};

let table = Cmd::new("kubectl").arg("get").arg("pods").parse(parsers::columns)?;
let rows  = Cmd::new("cat").arg("data.csv").parse(parsers::csv)?;
let ver   = Cmd::new("git").arg("--version")
    .parse(parsers::match_re(r"version (\d+\.\d+\.\d+)"))?;
# Ok::<(), shx::ShxError>(())
```

The CSV parser is RFC-4180-ish: quoted fields, escaped quotes (`""`), embedded
commas, and embedded newlines. `match_re` returns the first capture group (or
the whole match when there is none), or `None` when the pattern does not match —
backed by a tiny built-in matcher, so there is no `regex` dependency.

### Errors

A non-zero exit (outside the allowed set), a spawn failure, or a timeout returns
`ShxError`, which carries `command`, `argv`, `exit_code`, `signal`, `stdout`,
`stderr`, `timed_out`, and `duration_ms` — so you never have to re-run to see
what went wrong.

```rust
use shx::{Cmd, ShxError};

match Cmd::new("kubectl").args(["apply", "-f", "bad.yaml"]).run() {
    Ok(out) => println!("{}", out.stdout),
    Err(err) => eprintln!("exit {:?}: {}", err.exit_code, err.stderr),
}
```

### Timeouts

`.timeout(Duration)` kills the child if it overruns and sets `timed_out` on the
resulting `ShxError`. (Implemented with the small `wait-timeout` crate, since
`std` has no wait-with-timeout.)

## License

MIT © SlothLabs
