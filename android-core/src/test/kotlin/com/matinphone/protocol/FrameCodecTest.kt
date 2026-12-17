package com.matinphone.protocol

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class FrameCodecTest {
    @Test fun roundTrip() {
        val original = WireFrame(5, 42, "ping".toByteArray())
        val decoded = FrameCodec.decode(FrameCodec.encode(original))
        assertEquals(original.type, decoded.type)
        assertEquals(original.sequence, decoded.sequence)
        assertArrayEquals(original.payload, decoded.payload)
    }

    @Test fun rejectsTruncatedHeader() {
        assertThrows(IllegalArgumentException::class.java) { FrameCodec.decode(byteArrayOf(0x4d, 0x50)) }
    }
}
