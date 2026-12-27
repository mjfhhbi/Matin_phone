import Foundation

public struct WireFrame: Equatable {
    public let type: UInt8
    public let sequence: UInt32
    public let payload: Data

    public init(type: UInt8, sequence: UInt32, payload: Data) {
        self.type = type
        self.sequence = sequence
        self.payload = payload
    }
}

/// Independent Matin Phone v1 codec. This is framing, not encryption or authentication.
public enum FrameCodec {
    public static let version: UInt8 = 1
    public static let maximumPayloadBytes = 1_048_576
    private static let magic = Data([0x4d, 0x50, 0x48, 0x4e])
    private static let headerBytes = 14

    public enum CodecError: Error {
        case truncatedHeader, invalidMagic, unsupportedVersion, unknownType
        case payloadTooLarge, lengthMismatch
    }

    public static func encode(_ frame: WireFrame) throws -> Data {
        guard (1...8).contains(frame.type) else { throw CodecError.unknownType }
        guard frame.payload.count <= maximumPayloadBytes else { throw CodecError.payloadTooLarge }
        var data = magic
        data.append(version)
        data.append(frame.type)
        appendBE(frame.sequence, to: &data)
        appendBE(UInt32(frame.payload.count), to: &data)
        data.append(frame.payload)
        return data
    }

    public static func decode(_ data: Data) throws -> WireFrame {
        guard data.count >= headerBytes else { throw CodecError.truncatedHeader }
        guard data.prefix(4) == magic else { throw CodecError.invalidMagic }
        guard data[4] == version else { throw CodecError.unsupportedVersion }
        let type = data[5]
        guard (1...8).contains(type) else { throw CodecError.unknownType }
        let sequence = readBE32(data, at: 6)
        let length = Int(readBE32(data, at: 10))
        guard length <= maximumPayloadBytes else { throw CodecError.payloadTooLarge }
        guard data.count == headerBytes + length else { throw CodecError.lengthMismatch }
        return WireFrame(type: type, sequence: sequence, payload: data.subdata(in: headerBytes..<data.count))
    }

    private static func appendBE(_ value: UInt32, to data: inout Data) {
        data.append(UInt8((value >> 24) & 0xff))
        data.append(UInt8((value >> 16) & 0xff))
        data.append(UInt8((value >> 8) & 0xff))
        data.append(UInt8(value & 0xff))
    }

    private static func readBE32(_ data: Data, at offset: Int) -> UInt32 {
        (UInt32(data[offset]) << 24) | (UInt32(data[offset + 1]) << 16)
            | (UInt32(data[offset + 2]) << 8) | UInt32(data[offset + 3])
    }
}
