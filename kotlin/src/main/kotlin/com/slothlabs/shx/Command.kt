package com.slothlabs.shx

import java.io.IOException
import kotlin.time.Duration
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull

/** Options controlling how a [Command] executes. All have sensible defaults. */
internal data class CommandOptions(
    val cwd: String? = null,
    /** Extra environment variables, merged over the inherited environment. */
    val env: Map<String, String> = emptyMap(),
    /** Kill the process if it runs longer than this. `null` means no timeout. */
    val timeout: Duration? = null,
    /** Data to write to the process's standard input, if any. */
    val stdin: String? = null,
    /** Exit codes treated as success. Defaults to `[0]`. */
    val allowedExitCodes: Set<Int> = setOf(0),
    /** When `true`, a disallowed exit resolves with a result instead of throwing. */
    val noThrow: Boolean = false,
)

/**
 * A lazily-executed, immutable command.
 *
 * Construct one with [sh] (varargs) or [sh] (a [List]); every value you pass
 * becomes exactly one argument to the spawned process. Commands run **without
 * a shell** — there is no string a caller can supply that breaks out into
 * another command, because there is no shell to break out of.
 *
 * `Command` is a builder: each configuration method ([cwd], [env], [timeout],
 * [stdin], [allowExitCodes], [noThrow]) returns a new `Command`, leaving the
 * receiver untouched. Terminal methods run the process: [run] returns the raw
 * [RunResult], while [text], [lines], [json], and [parse] run it and return a
 * typed value.
 *
 * ```kotlin
 * val branch = sh("git", "rev-parse", "--abbrev-ref", "HEAD").text()
 * val files = sh("git", "ls-files").lines()
 * sh("docker", "stop", containerId).run() // safe even if id is hostile
 * ```
 */
class Command internal constructor(
    argv: List<String>,
    private val opts: CommandOptions = CommandOptions(),
) {
    /** The argv that will be spawned. Useful for logging or assertions. */
    val argv: List<String> = argv.toList()

    init {
        require(this.argv.isNotEmpty()) { "shx: empty command" }
    }

    private fun with(opts: CommandOptions): Command = Command(argv, opts)

    /** Run the process with this working directory. */
    fun cwd(dir: String): Command = with(opts.copy(cwd = dir))

    /** Merge these environment variables over the current set (and the inherited env). */
    fun env(vars: Map<String, String>): Command = with(opts.copy(env = opts.env + vars))

    /** Merge a single environment variable. */
    fun env(key: String, value: String): Command = env(mapOf(key to value))

    /** Kill the process if it runs longer than [duration]. */
    fun timeout(duration: Duration): Command = with(opts.copy(timeout = duration))

    /** Write [input] to the process's standard input. */
    fun stdin(input: String): Command = with(opts.copy(stdin = input))

    /** Treat these exit codes (in addition to `0`) as success. */
    fun allowExitCodes(vararg codes: Int): Command =
        with(opts.copy(allowedExitCodes = opts.allowedExitCodes + codes.toSet()))

    /** Resolve with a [RunResult] even on a disallowed exit, instead of throwing. */
    fun noThrow(): Command = with(opts.copy(noThrow = true))

    /**
     * Execute the command and return the raw [RunResult].
     *
     * Throws [ShxException] on a disallowed exit code (unless [noThrow] is set),
     * on a spawn failure, or on a timeout. Reads stdout and stderr concurrently
     * so a chatty process cannot deadlock by filling a pipe buffer.
     */
    suspend fun run(): RunResult = execute(argv, opts)

    /** Run and return the trimmed standard output. */
    suspend fun text(): String = run().stdout.trim()

    /** Run and return the non-empty lines of standard output. */
    suspend fun lines(): List<String> = parsers.lines(run().stdout)

    /**
     * Run and transform standard output with [parser].
     *
     * This is the JSON-friendly hook: Kotlin has no built-in JSON, so pair this
     * with kotlinx.serialization (see the README) rather than depending on a
     * JSON library in core.
     *
     * ```kotlin
     * val pods = sh("kubectl", "get", "pods", "-o", "json")
     *     .parse { Json.decodeFromString<PodList>(it) }
     * ```
     */
    suspend fun <T> parse(parser: (String) -> T): T = parser(run().stdout)

    /**
     * Run and deserialize standard output with the supplied [deserializer].
     *
     * A thin alias for [parse] that reads as JSON intent at the call site while
     * keeping core dependency-light: you bring your own deserializer (typically
     * a kotlinx.serialization `Json.decodeFromString` call).
     */
    suspend fun <T> json(deserializer: (String) -> T): T = parse(deserializer)
}

private suspend fun execute(argv: List<String>, opts: CommandOptions): RunResult {
    val command = argv.joinToString(" ")
    val start = System.nanoTime()

    val process =
        try {
            withContext(Dispatchers.IO) {
                ProcessBuilder(argv)
                    .apply {
                        opts.cwd?.let { directory(java.io.File(it)) }
                        if (opts.env.isNotEmpty()) environment().putAll(opts.env)
                    }
                    .start()
            }
        } catch (e: IOException) {
            val result = makeResult(command, argv, "", "", null, start, false, opts.allowedExitCodes)
            throw ShxException("shx: failed to run `$command`: ${e.message}", result, e)
        }

    val outcome =
        try {
            coroutineScope {
                // Drain both pipes concurrently to avoid a deadlock when one
                // fills while we block waiting on the other.
                val stdoutJob = async(Dispatchers.IO) { process.inputStream.readBytes().decodeToString() }
                val stderrJob = async(Dispatchers.IO) { process.errorStream.readBytes().decodeToString() }

                if (opts.stdin != null) {
                    withContext(Dispatchers.IO) {
                        process.outputStream.use { it.write(opts.stdin.toByteArray()) }
                    }
                } else {
                    withContext(Dispatchers.IO) { process.outputStream.close() }
                }

                val code: Int? =
                    if (opts.timeout != null) {
                        withTimeoutOrNull(opts.timeout) {
                            withContext(Dispatchers.IO) { process.waitFor() }
                        }
                    } else {
                        withContext(Dispatchers.IO) { process.waitFor() }
                    }

                val timedOut = code == null
                if (timedOut) {
                    process.destroyForcibly()
                    withContext(Dispatchers.IO) { process.waitFor() }
                }

                Outcome(
                    exitCode = code,
                    timedOut = timedOut,
                    stdout = stdoutJob.await(),
                    stderr = stderrJob.await(),
                )
            }
        } catch (e: CancellationException) {
            process.destroyForcibly()
            throw e
        }

    val result =
        makeResult(
            command = command,
            argv = argv,
            stdout = outcome.stdout,
            stderr = outcome.stderr,
            exitCode = outcome.exitCode,
            start = start,
            timedOut = outcome.timedOut,
            allowed = opts.allowedExitCodes,
        )

    if (result.ok || opts.noThrow) return result
    throw ShxException(failureMessage(result), result)
}

/** Internal carrier for the four values produced while draining the process. */
private class Outcome(
    val exitCode: Int?,
    val timedOut: Boolean,
    val stdout: String,
    val stderr: String,
)

private fun makeResult(
    command: String,
    argv: List<String>,
    stdout: String,
    stderr: String,
    exitCode: Int?,
    start: Long,
    timedOut: Boolean,
    allowed: Set<Int>,
): RunResult =
    RunResult(
        command = command,
        argv = argv,
        stdout = stdout,
        stderr = stderr,
        exitCode = exitCode,
        ok = exitCode != null && !timedOut && exitCode in allowed,
        durationMs = (System.nanoTime() - start) / 1_000_000,
        timedOut = timedOut,
    )

private fun failureMessage(result: RunResult): String =
    when {
        result.timedOut -> "shx: `${result.command}` timed out after ${result.durationMs}ms"
        result.exitCode == null -> "shx: `${result.command}` was killed by a signal"
        else -> {
            val tail = result.stderr.trim().split(Regex("\\r?\\n")).lastOrNull().orEmpty()
            "shx: `${result.command}` exited with code ${result.exitCode}" +
                if (tail.isNotEmpty()) ": $tail" else ""
        }
    }
