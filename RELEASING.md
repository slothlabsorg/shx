# Releasing

Each language implementation releases independently, triggered by pushing a
**tag with a language-specific prefix**. The matching workflow in
`.github/workflows/` does the publish.

| Implementation | Tag prefix | Workflow                   | Registry                         |
|----------------|------------|----------------------------|----------------------------------|
| Rust           | `rust-v*`  | `release-rust.yml`         | crates.io                        |
| TypeScript     | `npm-v*`   | `release-npm.yml`          | npmjs (`@slothlabs/shx`)         |
| Kotlin/JVM     | `jvm-v*`   | `release-maven.yml`        | GitHub Packages                  |
| Kotlin/JVM     | any tag    | (none — JitPack builds it) | JitPack (`com.github.slothlabsorg:shx`) |

Example: `git tag rust-v0.2.0 && git push origin rust-v0.2.0` publishes the
crate. The plain `v0.1.0` tag is a marker for the combined initial release and
does not trigger any publish workflow.

---

## Rust → crates.io  (`rust-v*`)

> **The crate name `shx` is already TAKEN on crates.io.** This is deliberate and
> must be handled before the first publish — `cargo publish` will fail with a
> name-collision error otherwise.

`rust/Cargo.toml` keeps `name = "shx"` so that **consuming via git works now**:

```toml
shx = { git = "https://github.com/slothlabsorg/shx", features = ["serde"] }
```
```rust
use shx::Cmd;
```

To publish to crates.io you must **rename the published package**. In
`rust/Cargo.toml`:

```toml
[package]
# name = "shx"
name = "slothlabs-shx"   # pick an available crates.io name
```

- This changes the crate users `cargo add` to `slothlabs-shx`.
- By default it also changes the **import** to `slothlabs_shx` (`use slothlabs_shx::Cmd;`).
- If you want the import to stay `shx::` even when published as `slothlabs-shx`,
  keep `[lib] name = "shx"` (it already is) — then the package is
  `slothlabs-shx` but the import remains `use shx::...`. Decide which you want
  and document it in the README before tagging.

One-time setup:

1. Create a crates.io API token and add it as the repo secret
   **`CARGO_REGISTRY_TOKEN`**.
2. Rename the package as above and commit.

Then release:

```bash
git tag rust-v0.1.0
git push origin rust-v0.1.0
```

The workflow runs `cargo publish` from `rust/`.

---

## TypeScript → npmjs  (`npm-v*`)

One-time setup:

1. **Own the `@slothlabs` npm org/scope** (the package is `@slothlabs/shx`).
   The scope must exist and your token must be allowed to publish to it.
2. Create an npm **automation** token and add it as the repo secret
   **`NPM_TOKEN`**.

The workflow publishes with **provenance** (`--provenance`), which is why it
requests `id-token: write`. `publishConfig.access` is `public` and the package
is scoped, so first publish is public.

```bash
git tag npm-v0.1.0
git push origin npm-v0.1.0
```

---

## Kotlin/JVM

### JitPack (no setup, just a tag)

JitPack builds the artifact straight from a git tag — **no token, no secret, no
workflow**. The repo-root `jitpack.yml` tells it to build the `kotlin/`
subproject and `publishToMavenLocal`. Consumers add the JitPack repo:

```kotlin
repositories { maven("https://jitpack.io") }
dependencies { implementation("com.github.slothlabsorg:shx:v0.1.0") }
```

The coordinate group is derived from the GitHub org (`com.github.slothlabsorg`),
not the Maven `group` (`com.slothlabs`). Any pushed tag (e.g. `v0.1.0` or
`jvm-v0.1.0`) is resolvable.

### GitHub Packages  (`jvm-v*`)

`release-maven.yml` publishes `com.slothlabs:shx` to GitHub Packages using the
built-in `GITHUB_TOKEN` — no extra secret required (`permissions: packages:
write`). The Maven repo block in `kotlin/build.gradle.kts` is **guarded**: it is
only configured when `GITHUB_ACTOR`/`GITHUB_TOKEN` (or `gpr.user`/`gpr.token`)
are present, so local `publishToMavenLocal` and JitPack builds need no
credentials.

```bash
git tag jvm-v0.1.0
git push origin jvm-v0.1.0
```

### Maven Central (optional)

Not configured here. If you later want Central: register the `com.slothlabs`
namespace with Sonatype, add the `signing` plugin + GPG key and Sonatype
credentials, and publish to the Central portal. The POM in
`kotlin/build.gradle.kts` already carries the required metadata (name,
description, url, license, scm, developer).
