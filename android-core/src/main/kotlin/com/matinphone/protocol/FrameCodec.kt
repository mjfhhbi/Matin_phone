package com.matinphone.protocol

import java.nio.ByteBuffer
import java.nio.ByteOrder

/** Independent Matin Phone v1 frame codec. Cryptographic session protection is a separate layer. */
data class WireFrame(val type: Int, val sequence: Long, val payload: ByteArray)

object FrameCodec {
    private val magic = byteArrayOf(0x4d, 0x50, 0x48, 0x4e)
    const val VERSION = 1
    const val MAX_PAYLOAD_BYTES = 1_048_576
    private const val HEADER_BYTES = 14

    fun encode(frame: WireFrame): ByteArray {
        require(frame.type in 1..8)
        require(frame.sequence in 0..0xffff_ffffL)
        require(frame.payload.size <= MAX_PAYLOAD_BYTES)
        return ByteBuffer.allocate(HEADER_BYTES + frame.payload.size).order(ByteOrder.BIG_ENDIAN).apply {
            put(magic); put(VERSION.toByte()); put(frame.type.toByte())
            putInt(frame.sequence.toInt()); putInt(frame.payload.size); put(frame.payload)
        }.array()
    }

    fun decode(bytes: ByteArray): WireFrame {
        require(bytes.size >= HEADER_BYTES) { "Truncated frame header" }
        val input = ByteBuffer.wrap(bytes).order(ByteOrder.BIG_ENDIAN)
        val actualMagic = ByteArray(4).also { input.get(it) }
        require(actualMagic.contentEquals(magic)) { "Invalid frame magic" }
        require((input.get().toInt() and 0xff) == VERSION) { "Unsupported protocol version" }
        val type = input.get().toInt() and 0xff
        require(type in 1..8) { "Unknown frame type" }
        val sequence = input.int.toLong() and 0xffff_ffffL
        val length = input.int
        require(length in 0..MAX_PAYLOAD_BYTES) { "Invalid payload length" }
        require(bytes.size == HEADER_BYTES + length) { "Frame length mismatch" }
        return WireFrame(type, sequence, ByteArray(length).also { input.get(it) })
    }
}
