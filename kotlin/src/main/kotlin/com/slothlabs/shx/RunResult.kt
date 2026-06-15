package com.slothlabs.shx

/**
 * Details captured when a command finishes — successfully or not.
 *
 * @property command human-readable reconstruction of the command, for logs
 * @property argv the exact argv that was spawned (`argv[0]` is the program)
 * @property stdout everything the process wrote to standard output
 * @property stderr everything the process wrote to standard error
 * @property exitCode the process exit code, or `null` if it was killed by a
 *   signal (for example, on timeout)
 * @property ok `true` when [exitCode] was in the command's allowed set
 * @property durationMs wall-clock duration in milliseconds
 * @property timedOut `true` when the process was killed for exceeding its timeout
 */
data class RunResult(
    val command: String,
    val argv: List<String>,
    val stdout: String,
    val stderr: String,
    val exitCode: Int?,
    val ok: Boolean,
    val durationMs: Long,
    val timedOut: Boolean,
)

/**
 * Thrown when a command exits with a code outside its allowed set, fails to
 * spawn, or times out. Carries the full execution context so callers can
 * inspect [stdout]/[stderr]/[exitCode] without re-running the command.
 *
 * @property command human-readable reconstruction of the command
 * @property argv the exact argv that was (or would have been) spawned
 * @property exitCode exit code, or `null` if killed by a signal / never started
 * @property stdout captured standard output up to the point of failure
 * @property stderr captured standard error up to the point of failure
 * @property timedOut `true` when the failure was a timeout kill
 * @property durationMs wall-clock duration in milliseconds
 */
class ShxException internal constructor(
    message: String,
    val command: String,
    val argv: List<String>,
    val exitCode: Int?,
    val stdout: String,
    val stderr: String,
    val timedOut: Boolean,
    val durationMs: Long,
    cause: Throwable? = null,
) : RuntimeException(message, cause) {
    internal constructor(
        message: String,
        result: RunResult,
        cause: Throwable? = null,
    ) : this(
        message = message,
        command = result.command,
        argv = result.argv,
        exitCode = result.exitCode,
        stdout = result.stdout,
        stderr = result.stderr,
        timedOut = result.timedOut,
        durationMs = result.durationMs,
        cause = cause,
    )
}
