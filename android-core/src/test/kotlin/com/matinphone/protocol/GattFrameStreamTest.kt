package com.matinphone.protocol

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class GattFrameStreamTest {
    @Test fun reassemblesEveryPossibleTwoPartSplit() {
        val encoded = FrameCodec.encode(WireFrame(5, 42, "fragmented-ping".toByteArray()))
        for (split in 1 until encoded.size) {
            val stream = GattFrameStream()
            assertTrue(stream.append(encoded.copyOfRange(0, split)).isEmpty())
            val frames = stream.append(encoded.copyOfRange(split, encoded.size))
            assertEquals(1, frames.size)
            assertEquals("fragmented-ping", frames.single().payload.decodeToString())
            assertEquals(0, stream.bufferedByteCount)
        }
    }

    @Test fun acceptsMultipleFramesInOneChunk() {
        val first = WireFrame(5, 1, byteArrayOf(1))
        val second = WireFrame(7, 2, byteArrayOf(2, 3))
        val stream = GattFrameStream()
        val decoded = stream.append(FrameCodec.encode(first) + FrameCodec.encode(second))
        assertEquals(listOf(first.type, second.type), decoded.map { it.type })
        assertEquals(listOf(first.sequence, second.sequence), decoded.map { it.sequence })
        org.junit.Assert.assertArrayEquals(first.payload, decoded[0].payload)
        org.junit.Assert.assertArrayEquals(second.payload, decoded[1].payload)
    }

    @Test fun retainsIncompleteFrameUntilMoreBytesArrive() {
        val encoded = FrameCodec.encode(WireFrame(6, 9, ByteArray(128) { it.toByte() }))
        val stream = GattFrameStream()
        assertTrue(stream.append(encoded.copyOfRange(0, 20)).isEmpty())
        assertEquals(20, stream.bufferedByteCount)
        assertEquals(1, stream.append(encoded.copyOfRange(20, encoded.size)).size)
        assertEquals(0, stream.bufferedByteCount)
    }

    @Test fun rejectsMalformedHeaderAndClearsBuffer() {
        val stream = GattFrameStream()
        val malformed = FrameCodec.encode(WireFrame(5, 1, byteArrayOf())).also { it[0] = 0 }
        org.junit.Assert.assertThrows(IllegalArgumentException::class.java) {
            stream.append(malformed)
        }
        assertEquals(0, stream.bufferedByteCount)
    }

    @Test fun rejectsOversizedDeclaredLengthAndClearsBuffer() {
        val stream = GattFrameStream()
        val malformed = FrameCodec.encode(WireFrame(5, 1, byteArrayOf()))
        malformed[10] = 0
        malformed[11] = 0x10
        malformed[12] = 0
        malformed[13] = 1
        org.junit.Assert.assertThrows(IllegalArgumentException::class.java) {
            stream.append(malformed)
        }
        assertEquals(0, stream.bufferedByteCount)
    }

    @Test fun resetDropsPartialFrameAndAcceptsFreshFrame() {
        val encoded = FrameCodec.encode(WireFrame(5, 1, ByteArray(10)))
        val stream = GattFrameStream()
        stream.append(encoded.copyOfRange(0, 8))
        stream.reset()
        assertEquals(0, stream.bufferedByteCount)
        val frames = stream.append(encoded)
        assertEquals(1, frames.size)
        assertEquals(1L, frames.single().sequence)
    }

    @Test fun reassemblesLargeFrameAcrossSmallBleFragments() {
        val payload = ByteArray(64 * 1024) { (it * 31).toByte() }
        val original = WireFrame(6, 0x1234, payload)
        val encoded = FrameCodec.encode(original)
        val stream = GattFrameStream()
        val decoded = mutableListOf<WireFrame>()
        var offset = 0
        while (offset < encoded.size) {
            val end = minOf(offset + 19, encoded.size)
            decoded += stream.append(encoded.copyOfRange(offset, end))
            offset = end
        }
        assertEquals(1, decoded.size)
        assertEquals(original.type, decoded.single().type)
        assertEquals(original.sequence, decoded.single().sequence)
        org.junit.Assert.assertArrayEquals(payload, decoded.single().payload)
        assertEquals(0, stream.bufferedByteCount)
    }

    @Test fun malformedFrameDoesNotPoisonNextStreamAfterReset() {
        val stream = GattFrameStream()
        val malformed = FrameCodec.encode(WireFrame(5, 1, byteArrayOf())).also { it[5] = 99 }
        org.junit.Assert.assertThrows(IllegalArgumentException::class.java) {
            stream.append(malformed)
        }
        val valid = FrameCodec.encode(WireFrame(5, 2, byteArrayOf(7)))
        val decoded = stream.append(valid)
        assertEquals(2L, decoded.single().sequence)
        org.junit.Assert.assertArrayEquals(byteArrayOf(7), decoded.single().payload)
    }
}
