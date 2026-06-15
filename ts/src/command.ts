import { spawn } from "node:child_process";

import { buildArgv } from "./argv.ts";
import { ShxError, type RunResult } from "./error.ts";

/** Options controlling how a {@link Command} executes. All are optional. */
export interface CommandOptions {
  cwd?: string;
  /** Extra environment variables, merged over `process.env`. */
  env?: Record<string, string>;
  /** Kill the process if it runs longer than this many milliseconds. */
  timeoutMs?: number;
  /** External cancellation. Aborting kills the process and rejects. */
  signal?: AbortSignal;
  /** Data to write to the process's stdin. */
  stdin?: string;
  /** Exit codes treated as success. Defaults to `[0]`. */
  allowedExitCodes?: readonly number[];
  /** When true, a disallowed exit code resolves instead of throwing. */
  nothrow?: boolean;
}

const DEFAULT_ALLOWED = [0] as const;

/**
 * A lazily-executed command. It is a builder (every option method returns a new
 * immutable `Command`) and a `PromiseLike<RunResult>` (you can `await` it
 * directly). The parser methods — {@link Command.text}, {@link Command.json},
 * {@link Command.lines}, {@link Command.parse} — run the command and return a
 * typed value.
 */
export class Command implements PromiseLike<RunResult> {
  readonly #argv: readonly string[];
  readonly #opts: CommandOptions;

  constructor(argv: readonly string[], opts: CommandOptions = {}) {
    if (argv.length === 0) {
      throw new TypeError("shx: empty command");
    }
    this.#argv = argv;
    this.#opts = opts;
  }

  #with(patch: Partial<CommandOptions>): Command {
    return new Command(this.#argv, { ...this.#opts, ...patch });
  }

  cwd(dir: string): Command {
    return this.#with({ cwd: dir });
  }

  env(vars: Record<string, string>): Command {
    return this.#with({ env: { ...this.#opts.env, ...vars } });
  }

  timeout(ms: number): Command {
    return this.#with({ timeoutMs: ms });
  }

  signal(signal: AbortSignal): Command {
    return this.#with({ signal });
  }

  stdin(input: string): Command {
    return this.#with({ stdin: input });
  }

  /** Treat these exit codes (in addition to `0`) as success. */
  allowExitCodes(...codes: number[]): Command {
    const merged = new Set([...(this.#opts.allowedExitCodes ?? DEFAULT_ALLOWED), ...codes]);
    return this.#with({ allowedExitCodes: [...merged] });
  }

  /** Resolve with a {@link RunResult} even on failure, instead of throwing. */
  nothrow(): Command {
    return this.#with({ nothrow: true });
  }

  /** The argv that will be spawned. Useful for logging or assertions. */
  get argv(): readonly string[] {
    return this.#argv;
  }

  /** Execute and resolve with the raw {@link RunResult}. */
  run(): Promise<RunResult> {
    return execute(this.#argv, this.#opts);
  }

  then<TResult1 = RunResult, TResult2 = never>(
    onfulfilled?: ((value: RunResult) => TResult1 | PromiseLike<TResult1>) | null,
    onrejected?: ((reason: unknown) => TResult2 | PromiseLike<TResult2>) | null,
  ): Promise<TResult1 | TResult2> {
    return this.run().then(onfulfilled, onrejected);
  }

  /** Run and return trimmed stdout. */
  async text(): Promise<string> {
    const { stdout } = await this.run();
    return stdout.trim();
  }

  /** Run and parse stdout as JSON, typed as `T`. */
  async json<T = unknown>(): Promise<T> {
    const { stdout } = await this.run();
    try {
      return JSON.parse(stdout) as T;
    } catch (cause) {
      const preview = stdout.length > 200 ? `${stdout.slice(0, 200)}…` : stdout;
      throw new TypeError(`shx: expected JSON from \`${this.#argv.join(" ")}\`, got: ${preview}`, {
        cause,
      });
    }
  }

  /** Run and return non-empty stdout lines. */
  async lines(): Promise<string[]> {
    const { stdout } = await this.run();
    return stdout.split(/\r?\n/).filter((line) => line.length > 0);
  }

  /** Run and transform stdout with a custom parser. */
  async parse<T>(parser: (stdout: string) => T): Promise<T> {
    const { stdout } = await this.run();
    return parser(stdout);
  }
}

function execute(argv: readonly string[], opts: CommandOptions): Promise<RunResult> {
  const command = argv.join(" ");
  const allowed = opts.allowedExitCodes ?? DEFAULT_ALLOWED;
  const start = Date.now();

  return new Promise<RunResult>((resolve, reject) => {
    if (opts.signal?.aborted) {
      reject(abortError(command, argv));
      return;
    }

    const child = spawn(argv[0]!, argv.slice(1), {
      cwd: opts.cwd,
      env: opts.env ? { ...process.env, ...opts.env } : process.env,
      signal: opts.signal,
    });

    let stdout = "";
    let stderr = "";
    let timedOut = false;
    let settled = false;

    const timer =
      opts.timeoutMs !== undefined
        ? setTimeout(() => {
            timedOut = true;
            child.kill("SIGTERM");
          }, opts.timeoutMs)
        : undefined;

    child.stdout?.on("data", (chunk: Buffer) => {
      stdout += chunk.toString();
    });
    child.stderr?.on("data", (chunk: Buffer) => {
      stderr += chunk.toString();
    });

    if (opts.stdin !== undefined) {
      child.stdin?.end(opts.stdin);
    }

    child.on("error", (err) => {
      if (settled) return;
      settled = true;
      if (timer) clearTimeout(timer);
      const result = makeResult(command, argv, stdout, stderr, null, null, start, timedOut, allowed);
      // AbortError surfaces here when the signal fires mid-run.
      reject(new ShxError(`shx: failed to run \`${command}\`: ${err.message}`, result, { cause: err }));
    });

    child.on("close", (code, signal) => {
      if (settled) return;
      settled = true;
      if (timer) clearTimeout(timer);
      const result = makeResult(command, argv, stdout, stderr, code, signal, start, timedOut, allowed);

      if (result.ok || opts.nothrow) {
        resolve(result);
        return;
      }
      reject(new ShxError(failureMessage(result), result));
    });
  });
}

function makeResult(
  command: string,
  argv: readonly string[],
  stdout: string,
  stderr: string,
  exitCode: number | null,
  signal: NodeJS.Signals | null,
  start: number,
  timedOut: boolean,
  allowed: readonly number[],
): RunResult {
  return {
    command,
    argv,
    stdout,
    stderr,
    exitCode,
    signal,
    ok: exitCode !== null && allowed.includes(exitCode),
    durationMs: Date.now() - start,
    timedOut,
  };
}

function failureMessage(result: RunResult): string {
  if (result.timedOut) {
    return `shx: \`${result.command}\` timed out after ${result.durationMs}ms`;
  }
  if (result.exitCode === null) {
    return `shx: \`${result.command}\` was killed by signal ${result.signal}`;
  }
  const tail = result.stderr.trim().split(/\r?\n/).slice(-1)[0] ?? "";
  return `shx: \`${result.command}\` exited with code ${result.exitCode}${tail ? `: ${tail}` : ""}`;
}

function abortError(command: string, argv: readonly string[]): ShxError {
  const result: RunResult = {
    command,
    argv,
    stdout: "",
    stderr: "",
    exitCode: null,
    signal: null,
    ok: false,
    durationMs: 0,
    timedOut: false,
  };
  return new ShxError(`shx: \`${command}\` aborted before starting`, result);
}
