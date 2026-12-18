package com.matinphone.protocol

/**
 * Reassembles MPHN frames from an arbitrary byte stream (for example, GATT
 * characteristic writes/notifications). ATT chunk boundaries have no meaning.
 *
 * The caller must serialize access to an instance. A malformed header clears
 * buffered bytes and throws; callers should terminate/reset the transport.
 */
class GattFrameStream {
    private var pending = ByteArray(0)

    fun append(chunk: ByteArray): List<WireFrame> {
        val frames = mutableListOf<WireFrame>()
        var offset = 0

        while (offset < chunk.size) {
            if (pending.size < HEADER_BYTES) {
                val count = minOf(HEADER_BYTES - pending.size, chunk.size - offset)
                pending += chunk.copyOfRange(offset, offset + count)
                offset += count
                if (pending.size < HEADER_BYTES) break
            }

            val expectedSize = try {
                expectedFrameSize()
            } catch (error: IllegalArgumentException) {
                pending = ByteArray(0)
                throw error
            }
            val remaining = expectedSize - pending.size
            if (remaining > 0) {
                val count = minOf(remaining, chunk.size - offset)
                pending += chunk.copyOfRange(offset, offset + count)
                offset += count
            }

            if (pending.size == expectedSize) {
                frames += try {
                    FrameCodec.decode(pending)
                } catch (error: IllegalArgumentException) {
                    pending = ByteArray(0)
                    throw error
                }
                pending = ByteArray(0)
            }
        }
        return frames
    }

    fun reset() {
        pending = ByteArray(0)
    }

    val bufferedByteCount: Int
        get() = pending.size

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
        val MAGIC = byteArrayOf(0x4d, 0x50, 0x48, 0x4e)
    }
}
