package com.slothlabs.shx

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNull

class ParsersTest {
    @Test
    fun `columns splits aligned tables`() {
        val out = "NAME   READY  STATUS\nweb    1/1    Running\napi    0/1    Pending\n"
        assertEquals(
            listOf(
                listOf("NAME", "READY", "STATUS"),
                listOf("web", "1/1", "Running"),
                listOf("api", "0/1", "Pending"),
            ),
            parsers.columns(out),
        )
    }

    @Test
    fun `match returns the first capture group`() {
        val version = parsers.match(Regex("version (\\d+\\.\\d+\\.\\d+)"))
        assertEquals("2.43.0", version("git version 2.43.0"))
    }

    @Test
    fun `match returns null when the pattern does not match`() {
        val version = parsers.match(Regex("version (\\d+\\.\\d+\\.\\d+)"))
        assertNull(version("no version here"))
    }

    @Test
    fun `match falls back to the whole match without a capture group`() {
        val word = parsers.match(Regex("\\w+"))
        assertEquals("hello", word("  hello world"))
    }

    @Test
    fun `csv handles quotes, embedded commas, and newlines`() {
        val csv = "name,note\n\"Doe, John\",\"say \"\"hi\"\"\nthere\"\nplain,value"
        assertEquals(
            listOf(
                listOf("name", "note"),
                listOf("Doe, John", "say \"hi\"\nthere"),
                listOf("plain", "value"),
            ),
            parsers.csv(csv),
        )
    }

    @Test
    fun `csv flushes a final row without trailing newline`() {
        assertEquals(listOf(listOf("a", "b", "c")), parsers.csv("a,b,c"))
    }

    @Test
    fun `lines drops blank lines`() {
        assertEquals(listOf("a", "b"), parsers.lines("a\n\r\nb\n"))
    }

    @Test
    fun `trimmed trims the whole output`() {
        assertEquals("hello", parsers.trimmed("  hello\n"))
    }
}
