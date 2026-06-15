package com.slothlabs.shx

/**
 * Coerce a single interpolated value into argument text.
 *
 * Kotlin has no tagged templates, so [sh] takes its arguments as a `vararg`
 * (or a [List]). Each argument is *one* argument to the spawned process —
 * never split on whitespace, never interpreted by a shell. That is the core
 * safety property: a value containing spaces, `;`, `$(...)`, or quotes still
 * arrives at the program as exactly one token.
 *
 * Accepted types mirror the TypeScript reference:
 *  - [String] is used verbatim.
 *  - [Int], [Long], [Short], [Byte], [java.math.BigInteger] and [Boolean]
 *    stringify via [toString].
 *  - `null` is rejected (almost always a bug).
 *  - Collections/arrays are expanded by [buildArgv], not here.
 *
 * Anything else throws [IllegalArgumentException] rather than silently calling
 * `toString()` on, say, a data class.
 */
internal fun stringifyScalar(value: Any?): String =
    when (value) {
        null ->
            throw IllegalArgumentException(
                "shx: refusing to interpolate null into a command (likely a bug)",
            )
        is String -> value
        is Int, is Long, is Short, is Byte, is java.math.BigInteger, is Boolean -> value.toString()
        else ->
            throw IllegalArgumentException(
                "shx: cannot interpolate value of type ${value::class.simpleName}; " +
                    "pass a String, number, Boolean, or a collection of those",
            )
    }

/**
 * Build the argv list from a sequence of values.
 *
 * Unlike the TypeScript tagged-template builder, the Kotlin API hands each
 * value to the runner as a discrete argument, so there is no static text to
 * tokenize and no whitespace-splitting to reason about. The rules are:
 *
 *  - A [String]/number/[Boolean] becomes exactly one argument.
 *  - An [Iterable] or array expands to one argument per element, each coerced
 *    by [stringifyScalar] (so `listOf("a.kt", "b.kt")` becomes two args).
 *  - Nested collections are flattened one level (matching the TS array rule).
 *  - `null` — whether passed directly or as a collection element — throws.
 *
 * The resulting list must be non-empty; an empty command is a programming
 * error and throws.
 */
internal fun buildArgv(values: List<Any?>): List<String> {
    val argv = ArrayList<String>(values.size)
    for (value in values) {
        when (value) {
            is Iterable<*> -> value.forEach { argv += stringifyScalar(it) }
            is Array<*> -> value.forEach { argv += stringifyScalar(it) }
            is IntArray -> value.forEach { argv += it.toString() }
            is LongArray -> value.forEach { argv += it.toString() }
            else -> argv += stringifyScalar(value)
        }
    }
    require(argv.isNotEmpty()) { "shx: empty command" }
    return argv
}
