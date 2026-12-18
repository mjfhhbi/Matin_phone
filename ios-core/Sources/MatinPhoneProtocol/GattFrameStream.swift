import Foundation

/// Reassembles MPHN frames from an arbitrary byte stream (for example, GATT
/// characteristic writes/notifications). ATT chunk boundaries have no meaning.
/// The caller must serialize access to an instance.
public struct GattFrameStream {
    private var pending = Data()

    public init() {}

    public var bufferedByteCount: Int { pending.count }

    public mutating func append(_ chunk: Data) throws -> [WireFrame] {
        // Data.SubSequence preserves its original indices. Normalize incoming
        // BLE fragments so all offsets below are relative to zero.
        let bytes = Data(chunk)
        var frames: [WireFrame] = []
        var offset = 0

        while offset < bytes.count {
            if pending.count < Self.headerBytes {
                let count = min(Self.headerBytes - pending.count, bytes.count - offset)
                pending.append(bytes.subdata(in: offset..<(offset + count)))
                offset += count
                if pending.count < Self.headerBytes { break }
            }

            let expectedSize: Int
            do {
                expectedSize = try expectedFrameSize()
            } catch {
                pending.removeAll(keepingCapacity: false)
                throw error
            }
            let remaining = expectedSize - pending.count
            if remaining > 0 {
                let count = min(remaining, bytes.count - offset)
                pending.append(bytes.subdata(in: offset..<(offset + count)))
                offset += count
            }

            if pending.count == expectedSize {
                do {
                    frames.append(try FrameCodec.decode(pending))
                } catch {
                    pending.removeAll(keepingCapacity: false)
                    throw error
                }
                pending.removeAll(keepingCapacity: true)
            }
        }
        return frames
    }

    public mutating func reset() {
        pending.removeAll(keepingCapacity: false)
    }

    private func expectedFrameSize() throws -> Int {
        guard pending.prefix(4) == Self.magic else { throw GattFrameStreamError.invalidMagic }
        guard pending[4] == FrameCodec.version else { throw GattFrameStreamError.unsupportedVersion }
        guard (1...8).contains(pending[5]) else { throw GattFrameStreamError.unknownType }
        let length = readBE32(pending, at: 10)
        guard length <= UInt32(FrameCodec.maximumPayloadBytes) else {
            throw GattFrameStreamError.payloadTooLarge
        }
        return Self.headerBytes + Int(length)
    }

    private func readBE32(_ data: Data, at offset: Int) -> UInt32 {
        (UInt32(data[offset]) << 24) | (UInt32(data[offset + 1]) << 16)
            | (UInt32(data[offset + 2]) << 8) | UInt32(data[offset + 3])
    }

    private static let headerBytes = 14
    private static let magic = Data([0x4d, 0x50, 0x48, 0x4e])
}

public enum GattFrameStreamError: Error, Equatable {
    case invalidMagic
    case unsupportedVersion
    case unknownType
    case payloadTooLarge
}
