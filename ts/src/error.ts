/** Details captured when a command finishes (successfully or not). */
export interface RunResult {
  /** Human-readable reconstruction of the command, for logs. */
  readonly command: string;
  /** The exact argv that was spawned (argv[0] is the program). */
  readonly argv: readonly string[];
  readonly stdout: string;
  readonly stderr: string;
  /** Exit code, or `null` if the process was killed by a signal. */
  readonly exitCode: number | null;
  /** Terminating signal, if any. */
  readonly signal: NodeJS.Signals | null;
  /** True when the exit code was in the allowed set. */
  readonly ok: boolean;
  /** Wall-clock duration in milliseconds. */
  readonly durationMs: number;
  /** True when the command was killed because it exceeded its timeout. */
  readonly timedOut: boolean;
}

/**
 * Thrown when a command exits with a code outside its allowed set, fails to
 * spawn, or times out. Carries the full {@link RunResult}-style context so
 * callers can inspect `stdout`/`stderr`/`exitCode` without re-running.
 */
export class ShxError extends Error {
  readonly command: string;
  readonly argv: readonly string[];
  readonly exitCode: number | null;
  readonly signal: NodeJS.Signals | null;
  readonly stdout: string;
  readonly stderr: string;
  readonly timedOut: boolean;
  readonly durationMs: number;

  constructor(message: string, result: RunResult, options?: { cause?: unknown }) {
    super(message, options);
    this.name = "ShxError";
    this.command = result.command;
    this.argv = result.argv;
    this.exitCode = result.exitCode;
    this.signal = result.signal;
    this.stdout = result.stdout;
    this.stderr = result.stderr;
    this.timedOut = result.timedOut;
    this.durationMs = result.durationMs;
  }
}
