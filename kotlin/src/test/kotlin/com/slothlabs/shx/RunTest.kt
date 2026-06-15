package com.slothlabs.shx

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse
import kotlin.test.assertTrue
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.runBlocking

class RunTest {
    @Test
    fun `text returns trimmed stdout`() = runBlocking {
        // printf does not append a newline, so add leading/trailing space to trim.
        val out = sh("printf", "  hello\n").text()
        assertEquals("hello", out)
    }

    @Test
    fun `lines splits and drops empties`() = runBlocking {
        val lines = sh("printf", "a\n\nb\n").lines()
        assertEquals(listOf("a", "b"), lines)
    }

    @Test
    fun `parse runs a custom parser over stdout`() = runBlocking {
        val n = sh("printf", "a,b,c").parse { it.split(",").size }
        assertEquals(3, n)
    }

    @Test
    fun `json hook deserializes via the supplied function`() = runBlocking {
        // No JSON lib in core: bring your own deserializer.
        val value = sh("printf", "42").json { it.trim().toInt() }
        assertEquals(42, value)
    }

    @Test
    fun `non-zero exit throws ShxException with context`() = runBlocking {
        val ex =
            assertFailsWith<ShxException> {
                // sh -c is NOT used by the library; we invoke a tool that writes
                // stderr and exits non-zero. `printf` to stderr then `false`.
                sh("cat", "/no/such/file/shx-test").run()
            }
        assertFalse(ex.exitCode == 0)
        assertTrue(ex.stderr.isNotEmpty())
        assertTrue(ex.message!!.contains("cat"))
    }

    @Test
    fun `noThrow resolves with the failing result`() = runBlocking {
        val result = sh("false").noThrow().run()
        assertFalse(result.ok)
        assertEquals(1, result.exitCode)
    }

    @Test
    fun `allowExitCodes widens success`() = runBlocking {
        val result = sh("false").allowExitCodes(1).run()
        assertTrue(result.ok)
        assertEquals(1, result.exitCode)
    }

    @Test
    fun `timeout kills and reports timedOut`() = runBlocking {
        val ex =
            assertFailsWith<ShxException> {
                sh("sleep", "10").timeout(150.milliseconds).run()
            }
        assertTrue(ex.timedOut)
    }

    @Test
    fun `stdin is piped to the process`() = runBlocking {
        val out = sh("cat").stdin("abc").text()
        assertEquals("abc", out)
    }

    @Test
    fun `failure to spawn throws ShxException`() = runBlocking {
        assertFailsWith<ShxException> {
            sh("definitely-not-a-real-binary-xyz").run()
        }
    }

    @Test
    fun `run reports duration and exact argv`() = runBlocking {
        val result = sh("printf", "x").run()
        assertTrue(result.ok)
        assertEquals(listOf("printf", "x"), result.argv)
        assertTrue(result.durationMs >= 0)
    }

    @Test
    fun `cwd controls the working directory`() = runBlocking {
        val tmp = System.getProperty("java.io.tmpdir").trimEnd('/')
        val out = sh("pwd").cwd(tmp).text()
        // macOS /tmp is a symlink to /private/tmp; compare on the basename.
        assertTrue(out.endsWith(tmp.substringAfterLast('/')))
    }

    @Test
    fun `env vars are passed to the process`() = runBlocking {
        // `env` prints the environment; grep would need a shell, so parse here.
        val value =
            sh("env").env("SHX_TEST_VAR", "hello-shx").parse { out ->
                out.lineSequence().firstOrNull { it.startsWith("SHX_TEST_VAR=") }
                    ?.substringAfter("=")
            }
        assertEquals("hello-shx", value)
    }

    @Test
    fun `a hostile value cannot inject a second command`() = runBlocking {
        // If a shell were involved, the `; printf pwned` would run. It must not.
        val out = sh("printf", "%s", "safe; printf pwned").text()
        assertEquals("safe; printf pwned", out)
    }

    @Test
    fun `does not deadlock on large output`() = runBlocking {
        // 100k of output would fill a pipe buffer if not drained concurrently.
        val big = "x".repeat(100_000)
        val out = sh("printf", "%s", big).text()
        assertEquals(big, out)
    }
}
