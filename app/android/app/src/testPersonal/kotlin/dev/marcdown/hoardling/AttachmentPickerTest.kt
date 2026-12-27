package dev.marcdown.hoardling

import java.io.ByteArrayInputStream
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AttachmentPickerTest {
    @Test
    fun acceptsExactRemainingSizeAcrossShortReads() {
        val data = byteArrayOf(1, 2, 3, 4)
        val stream = object : ByteArrayInputStream(data) {
            override fun read(buffer: ByteArray, off: Int, len: Int) =
                super.read(buffer, off, minOf(len, 1))
        }
        assertArrayEquals(data, readAttachment(stream, data.size))
    }

    @Test
    fun rejectsEmptyOversizedAndInvalidAllowances() {
        val input = byteArrayOf(1, 2, 3)
        for (limit in listOf(0, -1, 2, 10 * 1024 * 1024 + 1)) {
            assertTrue(runCatching { readAttachment(input.inputStream(), limit) }.isFailure)
        }
        assertTrue(runCatching { readAttachment(byteArrayOf().inputStream(), 1) }.isFailure)
    }
}
