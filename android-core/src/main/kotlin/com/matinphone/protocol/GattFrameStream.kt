package com.matinphone.protocol

/**
 * Reassembles MPHN frames from an arbitrary byte stream (for example, GATT
 * characteristic writes/notifications). ATT chunk boundaries have no meaning.
 *
 * The caller must serialize access to an instance. A malformed header clears
 * buffered bytes and throws; callers should terminate/reset the transport.
 */
class GattFrameStream {
    // Keep spare capacity between BLE fragments. Appending to a growing
    // ByteArray on every ATT packet would repeatedly copy the entire prefix.
    private var pending = ByteArray(HEADER_BYTES)
    private var pendingCount = 0

    fun append(chunk: ByteArray): List<WireFrame> {
        val frames = mutableListOf<WireFrame>()
        var offset = 0

        while (offset < chunk.size) {
            if (pendingCount < HEADER_BYTES) {
                val count = minOf(HEADER_BYTES - pendingCount, chunk.size - offset)
                appendBytes(chunk, offset, count)
                offset += count
                if (pendingCount < HEADER_BYTES) break
            }

            val expectedSize = try {
                expectedFrameSize()
            } catch (error: IllegalArgumentException) {
                clearPending()
                throw error
            }
            val remaining = expectedSize - pendingCount
            if (remaining > 0) {
                val count = minOf(remaining, chunk.size - offset)
                appendBytes(chunk, offset, count)
                offset += count
            }

            if (pendingCount == expectedSize) {
                try {
                    frames += FrameCodec.decode(pending.copyOf(expectedSize))
                } catch (error: IllegalArgumentException) {
                    clearPending()
                    throw error
                }
                clearPending()
            }
        }
        return frames
    }

    fun reset() {
        clearPending()
    }

    val bufferedByteCount: Int
        get() = pendingCount

    private fun appendBytes(source: ByteArray, offset: Int, count: Int) {
        if (count == 0) return
        val required = pendingCount + count
        require(required <= MAX_FRAME_BYTES) { "Buffered frame exceeds maximum size" }
        if (required > pending.size) {
            var capacity = pending.size
            while (capacity < required) {
                capacity = minOf(capacity * 2, MAX_FRAME_BYTES)
            }
            pending = pending.copyOf(capacity)
        }
        System.arraycopy(source, offset, pending, pendingCount, count)
        pendingCount = required
    }

    private fun clearPending() {
        // Clear consumed bytes before reusing the backing array.
        pending.fill(0, 0, pendingCount)
        pendingCount = 0
    }

    private fun expectedFrameSize(): Int {
        require(pending.copyOfRange(0, 4).contentEquals(MAGIC)) { "Invalid stream frame magic" }
        require((pending[4].toInt() and 0xff) == FrameCodec.VERSION) { "Unsupported stream frame version" }
        require((pending[5].toInt() and 0xff) in 1..8) { "Unknown stream frame type" }
        val length = ByteBufferView.readInt(pending, 10)
        require(length in 0..FrameCodec.MAX_PAYLOAD_BYTES) { "Invalid stream payload length" }
        return HEADER_BYTES + length
    }

    private object ByteBufferView {
        fun readInt(bytes: ByteArray, offset: Int): Int =
            ((bytes[offset].toInt() and 0xff) shl 24) or
                ((bytes[offset + 1].toInt() and 0xff) shl 16) or
                ((bytes[offset + 2].toInt() and 0xff) shl 8) or
                (bytes[offset + 3].toInt() and 0xff)
    }

    private companion object {
        const val HEADER_BYTES = 14
        const val MAX_FRAME_BYTES = HEADER_BYTES + FrameCodec.MAX_PAYLOAD_BYTES
        val MAGIC = byteArrayOf(0x4d, 0x50, 0x48, 0x4e)
    }
}
