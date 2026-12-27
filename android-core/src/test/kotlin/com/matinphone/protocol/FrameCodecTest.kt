package com.matinphone.protocol

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class FrameCodecTest {
    private fun hex(bytes: ByteArray): String =
        bytes.joinToString("") { "%02x".format(it.toInt() and 0xff) }

    @Test fun roundTrip() {
        val original = WireFrame(5, 42, "ping".toByteArray())
        val decoded = FrameCodec.decode(FrameCodec.encode(original))
        assertEquals(original.type, decoded.type)
        assertEquals(original.sequence, decoded.sequence)
        assertArrayEquals(original.payload, decoded.payload)
    }

    @Test fun matchesCrossPlatformGoldenVector() {
        val encoded = FrameCodec.encode(WireFrame(5, 42, "ping".toByteArray()))
        assertEquals("4d50484e01050000002a0000000470696e67", hex(encoded))
    }

    @Test fun preservesUnsignedMaximumSequence() {
        val decoded = FrameCodec.decode(FrameCodec.encode(WireFrame(8, 0xffff_ffffL, byteArrayOf())))
        assertEquals(0xffff_ffffL, decoded.sequence)
    }

    @Test fun rejectsTruncatedHeader() {
        assertThrows(IllegalArgumentException::class.java) {
            FrameCodec.decode(byteArrayOf(0x4d, 0x50))
        }
    }

    @Test fun rejectsUnknownType() {
        val encoded = FrameCodec.encode(WireFrame(5, 1, byteArrayOf()))
        encoded[5] = 9
        assertThrows(IllegalArgumentException::class.java) { FrameCodec.decode(encoded) }
    }

    @Test fun rejectsUnsupportedVersion() {
        val encoded = FrameCodec.encode(WireFrame(5, 1, byteArrayOf()))
        encoded[4] = 2
        assertThrows(IllegalArgumentException::class.java) { FrameCodec.decode(encoded) }
    }

    @Test fun rejectsLengthMismatchAndTrailingBytes() {
        val encoded = FrameCodec.encode(WireFrame(5, 1, byteArrayOf(1, 2)))
        encoded[13] = 1
        assertThrows(IllegalArgumentException::class.java) { FrameCodec.decode(encoded) }

        val withTrailingByte = FrameCodec.encode(WireFrame(5, 1, byteArrayOf(1, 2))) + byteArrayOf(3)
        assertThrows(IllegalArgumentException::class.java) { FrameCodec.decode(withTrailingByte) }
    }

    @Test fun rejectsOversizedPayload() {
        val oversized = ByteArray(FrameCodec.MAX_PAYLOAD_BYTES + 1)
        assertThrows(IllegalArgumentException::class.java) {
            FrameCodec.encode(WireFrame(5, 1, oversized))
        }
    }
}
