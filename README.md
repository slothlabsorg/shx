# shx

**Type-safe shell runner with safe-by-default interpolation and typed output
parsers — three native implementations.**

Shelling out is either unsafe (string concatenation — hello injection) or
stringly-typed (you hand-parse every `stdout`). `shx` fixes both:

- **Injection-proof by construction.** Commands are built from an argument list
  and spawned **without a shell**. Every interpolated/user value is exactly one
  argument — there is no shell to break out of.
- **Output is typed.** Parsing (`text` / `lines` / `json` / `csv` / custom) is a
  first-class part of running a command, not an afterthought.
- **Tiny dependency footprint** in every language.

```ts
// TypeScript
const branch = await sh`git rev-parse --abbrev-ref HEAD`.text();
const pods   = await sh`kubectl get pods -o json`.json<PodList>();
await sh`docker stop ${id}`;            // safe even if id is hostile
```

```rust
// Rust
let branch = Cmd::new("git").args(["rev-parse", "--abbrev-ref", "HEAD"]).text()?;
let pods: PodList = Cmd::new("kubectl").args(["get","pods","-o","json"]).json()?;
```

```kotlin
// Kotlin
val branch = sh("git", "rev-parse", "--abbrev-ref", "HEAD").text()
val files  = sh("git", "ls-files").lines()
```

## Implementations

| Language   | Path                 | Install (see [Install](#install)) | Concurrency / timeout            |
|------------|----------------------|-----------------------------------|----------------------------------|
| Rust       | [`rust/`](rust/)     | `cargo add shx --git …`           | watcher thread + `wait-timeout`  |
| TypeScript | [`ts/`](ts/)         | `npm i @slothlabs/shx`            | `AbortSignal` + timer (zero deps)|
| Kotlin/JVM | [`kotlin/`](kotlin/) | JitPack `com.github.slothlabsorg:shx` | coroutines (`withTimeoutOrNull`) |

Each exposes the same surface: a command builder configuring `cwd`, `env`,
`timeout`, `stdin`, allowed exit codes, and a no-throw mode; parser methods
(`text`, `lines`, `json`, `parse`); a rich error/exception carrying
`exitCode`, `stdout`, `stderr`, `timedOut`, and `durationMs`; and standalone
reusable parsers (`columns`, `match`, `csv`, …) with identical semantics.

The languages differ where idioms differ: TS uses tagged templates, Rust a
builder + `cmd!` macro, Kotlin varargs/lists. All preserve the one-value =
one-argument safety boundary.

See each subdirectory's README for the language-specific API.

## Install

### Rust (from git)

The crate name `shx` is taken on crates.io, so the immediate path is git:

```bash
cargo add shx --git https://github.com/slothlabsorg/shx --features serde
```

or in `Cargo.toml`:

```toml
[dependencies]
shx = { git = "https://github.com/slothlabsorg/shx", features = ["serde"] }
```

```rust
use shx::Cmd;
```

The `serde` feature enables `.json()`. (Publishing to crates.io requires
renaming the package — see [RELEASING.md](RELEASING.md).)

### Kotlin/JVM (JitPack)

```kotlin
repositories {
    mavenCentral()
    maven("https://jitpack.io")
}

dependencies {
    implementation("com.github.slothlabsorg:shx:v0.1.0")
}
```

Requires JDK 17+. (A GitHub Packages coordinate `com.slothlabs:shx` is also
published on `jvm-v*` tags.)

### TypeScript / Node (npm)

```bash
npm i @slothlabs/shx
```

Requires Node ≥ 22.6. Published on `npm-v*` tags; see
[RELEASING.md](RELEASING.md).

## License

MIT © SlothLabs
