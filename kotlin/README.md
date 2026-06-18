# shx

**Type-safe shell runner for Kotlin (JVM) with safe-by-default interpolation
and typed output parsers.**

Shelling out from the JVM is either unsafe (`Runtime.exec("sh -c …")` with
string concatenation — hello injection) or stringly-typed (`ProcessBuilder` is
fine, but you still hand-parse every `stdout`). `shx` fixes both:

- **Injection-proof by construction.** Commands run through `ProcessBuilder`
  with an explicit argument list and **no shell**. Every value you pass is
  exactly one argument — never split on whitespace, never interpreted by a
  shell.
- **Output is typed.** `.text()`, `.lines()`, `.parse { }`, and `.json { }` are
  first-class — parsing is part of running, not an afterthought.
- **Coroutine-native & dependency-light.** `suspend fun run()` reads stdout and
  stderr concurrently (no pipe deadlocks) and honours timeouts via
  `withTimeoutOrNull`. The only runtime dependency is kotlinx-coroutines.

```kotlin
import com.slothlabs.shx.sh

val branch = sh("git", "rev-parse", "--abbrev-ref", "HEAD").text()
val files = sh("git", "ls-files").lines()

// Safe even if `id` contains spaces, ';', or '$(...)':
sh("docker", "stop", id).run()
```

## Why safe-by-default matters

```kotlin
val name = "foo; rm -rf / #"
sh("docker", "rm", name).run()
// argv == ["docker", "rm", "foo; rm -rf / #"]   ← one argument, no shell
```

There is no string the caller can pass that breaks out into another command,
because there is no shell to break out of. Kotlin has no tagged templates, so
`shx` takes the program and its arguments as a `vararg` (or a `List`): each
value is one argument. Collections expand to multiple arguments
(`sh("grep", pattern, files)`); `null` and non-scalar values throw rather than
silently stringify.

```kotlin
sh("grep", "x", listOf("a.kt", "b.kt"))   // -> grep x a.kt b.kt
sh("retry", 3, "--verbose", true)         // numbers/booleans stringify
sh("echo", null)                          // throws IllegalArgumentException
```

## Install

```kotlin
// build.gradle.kts
repositories {
    mavenCentral()
    maven("https://jitpack.io")
}

dependencies {
    implementation("com.github.slothlabsorg:shx:v0.1.0")
}
```

Requires JDK 17+. Built by [JitPack](https://jitpack.io) straight from a git
tag. A GitHub Packages coordinate (`com.slothlabs:shx`) is also published on
`jvm-v*` tags — see [RELEASING.md](../RELEASING.md).

## Running commands

Every `sh(...)` returns a lazy, immutable `Command`. Configure it with chainable
methods, then run it with a parser method (or `run()` for the raw result). All
terminal methods are `suspend` functions — call them from a coroutine.

```kotlin
val result = sh("npm", "test")
    .cwd(packageDir)
    .env("CI", "true")
    .timeout(60.seconds)
    .run() // -> RunResult(stdout, stderr, exitCode, ok, durationMs, timedOut, …)
```

### Parsers

| Method            | Returns        | Notes                                  |
|-------------------|----------------|----------------------------------------|
| `.text()`         | `String`       | trimmed stdout                         |
| `.lines()`        | `List<String>` | non-empty lines                        |
| `.parse { }`      | `T`            | your own `(String) -> T`               |
| `.json { }`       | `T`            | alias for `parse`; bring a deserializer|
| `.run()`          | `RunResult`    | raw result, never parsed               |

Standalone parsers are exported for reuse:

```kotlin
import com.slothlabs.shx.parsers

val table = sh("kubectl", "get", "pods").parse(parsers::columns)         // List<List<String>>
val rows = sh("cat", "data.csv").parse(parsers::csv)                     // RFC-4180-ish
val ver = sh("git", "--version").parse(parsers.match(Regex("version (\\d+\\.\\d+\\.\\d+)")))
```

### JSON

Core does not depend on a JSON library. Pair `.json { }` (or `.parse { }`) with
[kotlinx.serialization](https://github.com/Kotlin/kotlinx.serialization):

```kotlin
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class PodList(val items: List<Pod>)

val json = Json { ignoreUnknownKeys = true }

val pods = sh("kubectl", "get", "pods", "-o", "json")
    .json { json.decodeFromString<PodList>(it) }
```

### Errors

A non-zero exit (outside the allowed set) throws `ShxException`, which carries
`command`, `argv`, `exitCode`, `stdout`, `stderr`, `timedOut`, and `durationMs`
— so you never have to re-run to see what went wrong. A spawn failure and a
timeout also throw `ShxException`.

```kotlin
import com.slothlabs.shx.ShxException

try {
    sh("kubectl", "apply", "-f", "bad.yaml").run()
} catch (e: ShxException) {
    System.err.println("${e.exitCode}: ${e.stderr}")
}

// Or opt out of throwing and inspect the result:
val (ok, exitCode) = sh("grep", "needle", "haystack")
    .allowExitCodes(1)
    .noThrow()
    .run()
    .let { it.ok to it.exitCode }
```

## Builder reference

| Method                   | Effect                                                |
|--------------------------|-------------------------------------------------------|
| `.cwd(dir)`              | working directory                                     |
| `.env(map)` / `.env(k,v)`| merge environment variables over the inherited env    |
| `.timeout(duration)`     | kill the process if it runs longer than `duration`    |
| `.stdin(input)`          | write `input` to the process's standard input         |
| `.allowExitCodes(…)`     | treat extra exit codes (besides `0`) as success       |
| `.noThrow()`             | resolve with a `RunResult` instead of throwing        |

Every method returns a new `Command`; the receiver is never mutated.

## License

MIT © SlothLabs
