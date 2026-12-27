package com.matinphone.protocol

import java.nio.ByteBuffer
import java.nio.ByteOrder

/** Independent Matin Phone v1 frame codec. Cryptographic session protection is a separate layer. */
data class WireFrame(
    val type: Int,
    val sequence: Long,
    val payload: ByteArray,
)

object FrameCodec {
    private val magic = byteArrayOf(0x4d, 0x50, 0x48, 0x4e) // MPHN
    const val VERSION: Int = 1
    const val MAX_PAYLOAD_BYTES: Int = 1_048_576
    private const val HEADER_BYTES = 14

    fun encode(frame: WireFrame): ByteArray {
        require(frame.type in 1..8) { "Unknown frame type" }
        require(frame.sequence in 0..0xffff_ffffL) { "Sequence out of range" }
        require(frame.payload.size <= MAX_PAYLOAD_BYTES) { "Payload too large" }
        val out = ByteBuffer.allocate(HEADER_BYTES + frame.payload.size).order(ByteOrder.BIG_ENDIAN)
        out.put(magic)
        out.put(VERSION.toByte())
        out.put(frame.type.toByte())
        out.putInt(frame.sequence.toInt())
        out.putInt(frame.payload.size)
        out.put(frame.payload)
        return out.array()
    }

    fun decode(bytes: ByteArray): WireFrame {
        require(bytes.size >= HEADER_BYTES) { "Truncated frame header" }
        val input = ByteBuffer.wrap(bytes).order(ByteOrder.BIG_ENDIAN)
        val actualMagic = ByteArray(4).also(input::get)
        require(actualMagic.contentEquals(magic)) { "Invalid frame magic" }
        require(input.get().toInt() and 0xff == VERSION) { "Unsupported protocol version" }
        val type = input.get().toInt() and 0xff
        require(type in 1..8) { "Unknown frame type" }
        val sequence = input.int.toLong() and 0xffff_ffffL
        val length = input.int
        require(length in 0..MAX_PAYLOAD_BYTES) { "Invalid payload length" }
        require(bytes.size == HEADER_BYTES + length) { "Frame length mismatch" }
        return WireFrame(type, sequence, ByteArray(length).also(input::get))
    }
}
