/**
 * # @slothlabs/shx
 *
 * A type-safe, zero-dependency shell runner. Commands are written as tagged
 * templates with **safe-by-default** interpolation (no shell, no injection),
 * and their output is parsed into typed values as a first-class concern.
 *
 * ```ts
 * import { sh } from "@slothlabs/shx";
 *
 * const branch = await sh`git rev-parse --abbrev-ref HEAD`.text();
 * const pods = await sh`kubectl get pods -o json`.json<PodList>();
 * const files = await sh`git ls-files`.lines();
 * ```
 */
import { buildArgv } from "./argv.ts";
import { Command, type CommandOptions } from "./command.ts";

export { Command, type CommandOptions } from "./command.ts";
export { ShxError, type RunResult } from "./error.ts";
export { parsers } from "./parsers.ts";

/**
 * Build a {@link Command} from a tagged template. Interpolated values are
 * inserted as literal, single arguments — never split on whitespace, never
 * passed through a shell.
 *
 * ```ts
 * await sh`docker stop ${containerId}`;          // safe even if id is weird
 * await sh`grep ${pattern} ${files}`;            // array → multiple args
 * ```
 */
export function sh(strings: TemplateStringsArray, ...values: unknown[]): Command {
  return new Command(buildArgv(strings, values));
}

/**
 * Like {@link sh}, but pre-binds options (cwd, env, timeout, …) so a group of
 * commands share configuration.
 *
 * ```ts
 * const run = shWith({ cwd: repoDir, timeoutMs: 10_000 });
 * await run`git fetch`;
 * await run`git status`.text();
 * ```
 */
export function shWith(
  options: CommandOptions,
): (strings: TemplateStringsArray, ...values: unknown[]) => Command {
  return (strings, ...values) => new Command(buildArgv(strings, values), options);
}
