/**
 * # com.slothlabs.shx
 *
 * A type-safe shell runner with **safe-by-default** interpolation and typed
 * output parsing as a first-class concern.
 *
 * Commands run through [ProcessBuilder] with an explicit argument list and
 * **no shell**, so every value you pass is exactly one argument — injection is
 * impossible by construction.
 *
 * ```kotlin
 * import com.slothlabs.shx.sh
 *
 * val branch = sh("git", "rev-parse", "--abbrev-ref", "HEAD").text()
 * val files = sh("git", "ls-files").lines()
 * sh("docker", "stop", containerId).run() // safe even if id is hostile
 * ```
 */
package com.slothlabs.shx

/**
 * Build a [Command] from a program and its arguments.
 *
 * Each argument is passed to the process verbatim, as one token — never split
 * on whitespace, never interpreted by a shell. A value containing spaces, `;`,
 * `$(...)`, or quotes is therefore harmless.
 *
 * Collections and arrays among the arguments expand to one argument per
 * element, so `sh("grep", pattern, files)` where `files` is a `List<String>`
 * works as expected.
 *
 * ```kotlin
 * sh("docker", "stop", containerId)           // safe even if id is weird
 * sh("grep", pattern, listOf("a.kt", "b.kt")) // list -> multiple args
 * ```
 *
 * @throws IllegalArgumentException if no arguments are given, or a value is
 *   `null` or a non-scalar, non-collection type.
 */
fun sh(vararg args: Any?): Command = Command(buildArgv(args.asList()))

/**
 * Build a [Command] from a pre-assembled argument list. Equivalent to the
 * vararg [sh] but convenient when the argv is computed.
 *
 * @throws IllegalArgumentException if the list is empty or contains a `null` /
 *   non-scalar element.
 */
fun sh(args: List<Any?>): Command = Command(buildArgv(args))
