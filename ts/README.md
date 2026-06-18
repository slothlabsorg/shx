# @slothlabs/shx

**Type-safe, zero-dependency shell runner with safe-by-default interpolation and
typed output parsers.**

Shelling out from Node is either unsafe (`exec` with string concatenation — hello
injection) or stringly-typed (`execa` is great, but you still hand-parse every
`stdout`). `shx` fixes both:

- **Injection-proof by construction.** Commands are tagged templates. Static
  text is the *only* thing tokenized; every interpolated value is passed as a
  single literal argument, with **no shell involved**.
- **Output is typed.** `.json<T>()`, `.lines()`, `.text()`, `.parse(fn)` are
  first-class — parsing is part of running, not an afterthought.
- **Zero runtime dependencies.** Just `node:child_process`.

```ts
import { sh } from "@slothlabs/shx";

const branch = await sh`git rev-parse --abbrev-ref HEAD`.text();
const pods = await sh`kubectl get pods -o json`.json<PodList>();
const files = await sh`git ls-files`.lines();

// Safe even if `id` contains spaces, ';', or '$(...)':
await sh`docker stop ${id}`;
```

## Why safe-by-default matters

```ts
const name = "foo; rm -rf / #";
await sh`docker rm ${name}`;
// argv === ["docker", "rm", "foo; rm -rf / #"]   ← one argument, no shell
```

There is no string the caller can pass that breaks out into another command,
because there is no shell to break out of. Arrays expand to multiple arguments;
text adjacent to a value joins it (`--name=${x}`); `null`/`undefined` and
non-scalar values throw rather than silently stringify.

## Install

```bash
npm install @slothlabs/shx
```

Requires Node ≥ 22.6. Published to npm on `npm-v*` tags — see
[RELEASING.md](../RELEASING.md).

## Running commands

Every `sh\`…\`` returns a lazy, immutable `Command`. Configure it with chainable
methods, then run it with a parser method (or just `await` it for the raw
result):

```ts
const result = await sh`npm test`
  .cwd(packageDir)
  .env({ CI: "true" })
  .timeout(60_000)
  .signal(controller.signal)
  .run(); // -> { stdout, stderr, exitCode, ok, durationMs, timedOut, ... }
```

### Parsers

| Method            | Returns        | Notes                                  |
|-------------------|----------------|----------------------------------------|
| `.text()`         | `string`       | trimmed stdout                         |
| `.json<T>()`      | `T`            | `JSON.parse`, typed                    |
| `.lines()`        | `string[]`     | non-empty lines                        |
| `.parse(fn)`      | `T`            | your own `(stdout) => T`               |
| `.run()`          | `RunResult`    | raw result, never parsed               |

Standalone parsers are exported for reuse:

```ts
import { sh, parsers } from "@slothlabs/shx";

const table = await sh`kubectl get pods`.parse(parsers.columns); // string[][]
const rows = await sh`cat data.csv`.parse(parsers.csv);          // RFC-4180-ish
const ver = await sh`git --version`.parse(parsers.match(/version (\d+\.\d+\.\d+)/));
```

### Errors

A non-zero exit (outside the allowed set) throws `ShxError`, which carries
`exitCode`, `signal`, `stdout`, `stderr`, `timedOut`, and `durationMs` — so you
never have to re-run to see what went wrong.

```ts
import { ShxError } from "@slothlabs/shx";

try {
  await sh`kubectl apply -f bad.yaml`;
} catch (err) {
  if (err instanceof ShxError) console.error(err.exitCode, err.stderr);
}

// Or opt out of throwing and inspect the result:
const { ok, exitCode } = await sh`grep needle haystack`.allowExitCodes(1).nothrow().run();
```

## Shared configuration

```ts
import { shWith } from "@slothlabs/shx";

const git = shWith({ cwd: repoDir, timeoutMs: 10_000 });
await git`fetch --all`;
const status = await git`status --porcelain`.lines();
```

## License

MIT © SlothLabs
