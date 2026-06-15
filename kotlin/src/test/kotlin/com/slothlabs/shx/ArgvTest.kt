package com.slothlabs.shx

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class ArgvTest {
    @Test
    fun `plain args become argv verbatim`() {
        assertEquals(listOf("git", "rev-parse", "HEAD"), sh("git", "rev-parse", "HEAD").argv)
    }

    @Test
    fun `a value is always exactly one argument`() {
        val evil = "a; rm -rf / \$(whoami)"
        assertEquals(listOf("echo", evil), sh("echo", evil).argv)
    }

    @Test
    fun `a value with spaces stays one argument`() {
        assertEquals(listOf("app", "--name=my app"), sh("app", "--name=my app").argv)
    }

    @Test
    fun `lists expand to multiple arguments`() {
        assertEquals(
            listOf("grep", "x", "a.kt", "b.kt"),
            sh("grep", "x", listOf("a.kt", "b.kt")).argv,
        )
    }

    @Test
    fun `numbers and booleans stringify`() {
        assertEquals(
            listOf("retry", "3", "--verbose", "true"),
            sh("retry", 3, "--verbose", true).argv,
        )
    }

    @Test
    fun `null interpolation throws`() {
        assertFailsWith<IllegalArgumentException> { sh("echo", null) }
    }

    @Test
    fun `null inside a collection throws`() {
        assertFailsWith<IllegalArgumentException> { sh("echo", listOf("a", null)) }
    }

    @Test
    fun `non-scalar interpolation throws`() {
        assertFailsWith<IllegalArgumentException> { sh("echo", mapOf("a" to 1)) }
    }

    @Test
    fun `empty command throws`() {
        assertFailsWith<IllegalArgumentException> { sh(emptyList<Any?>()) }
    }

    @Test
    fun `list overload builds the same argv`() {
        assertEquals(listOf("ls", "-la"), sh(listOf("ls", "-la")).argv)
    }
}
