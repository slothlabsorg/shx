package com.slothlabs.shx

/**
 * Standalone, reusable parsers for command output.
 *
 * Use them with [Command.parse] or on their own:
 *
 * ```kotlin
 * val rows = sh("cat", "data.csv").parse(parsers::csv)
 * val ver = sh("git", "--version").parse(parsers.match(Regex("version (\\d+\\.\\d+\\.\\d+)")))
 * ```
 */
object parsers {
    /** Non-empty lines, splitting on `\n` or `\r\n` and dropping blanks. */
    fun lines(stdout: String): List<String> =
        stdout.split(Regex("\\r?\\n")).filter { it.isNotEmpty() }

    /** The whole output, trimmed. */
    fun trimmed(stdout: String): String = stdout.trim()

    /**
     * Whitespace-delimited columns — handy for the many CLIs that print aligned
     * tables (`kubectl get`, `docker ps`, `ps aux`). One `List<String>` per
     * non-empty line.
     */
    fun columns(stdout: String): List<List<String>> =
        lines(stdout).map { it.trim().split(Regex("\\s+")) }

    /**
     * Returns a parser yielding the first capture group of [pattern], or `null`
     * if the pattern does not match. With a capture group, returns group 1;
     * otherwise returns the whole match.
     */
    fun match(pattern: Regex): (String) -> String? =
        { stdout ->
            pattern.find(stdout)?.let { m ->
                // Mirror TS `m[1] ?? m[0]`: prefer group 1 when the pattern has
                // one and it participated, otherwise fall back to the whole match.
                val group1 = if (m.groupValues.size > 1) m.groups[1] else null
                group1?.value ?: m.value
            }
        }

    /**
     * RFC-4180-ish CSV. Handles quoted fields, embedded commas, escaped quotes
     * (`""` inside a quoted field), and embedded newlines. A trailing field or
     * row with no final newline is flushed. `\r` outside quotes is dropped so
     * CRLF files parse cleanly.
     */
    fun csv(stdout: String): List<List<String>> {
        val rows = ArrayList<List<String>>()
        var row = ArrayList<String>()
        val field = StringBuilder()
        var inQuotes = false
        var i = 0
        while (i < stdout.length) {
            val ch = stdout[i]
            if (inQuotes) {
                if (ch == '"') {
                    if (i + 1 < stdout.length && stdout[i + 1] == '"') {
                        field.append('"')
                        i++
                    } else {
                        inQuotes = false
                    }
                } else {
                    field.append(ch)
                }
                i++
                continue
            }
            when (ch) {
                '"' -> inQuotes = true
                ',' -> {
                    row.add(field.toString())
                    field.setLength(0)
                }
                '\r' -> {}
                '\n' -> {
                    row.add(field.toString())
                    rows.add(row)
                    row = ArrayList()
                    field.setLength(0)
                }
                else -> field.append(ch)
            }
            i++
        }
        // Flush a trailing field/row when the input has no final newline.
        if (field.isNotEmpty() || row.isNotEmpty()) {
            row.add(field.toString())
            rows.add(row)
        }
        return rows
    }
}
