import XCTest
@testable import MatinPhoneProtocol

final class GattFrameStreamTests: XCTestCase {
    func testReassemblesEveryPossibleTwoPartSplit() throws {
        let encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 42, payload: Data("fragmented-ping".utf8)))
        for split in 1..<encoded.count {
            var stream = GattFrameStream()
            XCTAssertTrue(try stream.append(encoded.subdata(in: 0..<split)).isEmpty)
            let frames = try stream.append(encoded.subdata(in: split..<encoded.count))
            XCTAssertEqual(frames.count, 1)
            XCTAssertEqual(String(data: frames[0].payload, encoding: .utf8), "fragmented-ping")
            XCTAssertEqual(stream.bufferedByteCount, 0)
        }
    }

    func testAcceptsMultipleFramesInOneChunk() throws {
        let first = WireFrame(type: 5, sequence: 1, payload: Data([1]))
        let second = WireFrame(type: 7, sequence: 2, payload: Data([2, 3]))
        var stream = GattFrameStream()
        let decoded = try stream.append(FrameCodec.encode(first) + FrameCodec.encode(second))
        XCTAssertEqual(decoded, [first, second])
    }

    func testRetainsIncompleteFrameUntilMoreBytesArrive() throws {
        let payload = Data((0..<128).map(UInt8.init))
        let encoded = try FrameCodec.encode(WireFrame(type: 6, sequence: 9, payload: payload))
        var stream = GattFrameStream()
        XCTAssertTrue(try stream.append(encoded.prefix(20)).isEmpty)
        XCTAssertEqual(stream.bufferedByteCount, 20)
        XCTAssertEqual(try stream.append(encoded.suffix(from: 20)).count, 1)
        XCTAssertEqual(stream.bufferedByteCount, 0)
    }

    func testRejectsMalformedHeaderAndClearsBuffer() throws {
        var stream = GattFrameStream()
        var malformed = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data()))
        malformed[0] = 0
        XCTAssertThrowsError(try stream.append(malformed))
        XCTAssertEqual(stream.bufferedByteCount, 0)
    }

    func testRejectsOversizedDeclaredLengthAndClearsBuffer() throws {
        var stream = GattFrameStream()
        var malformed = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data()))
        malformed[10] = 0
        malformed[11] = 0x10
        malformed[12] = 0
        malformed[13] = 1
        XCTAssertThrowsError(try stream.append(malformed))
        XCTAssertEqual(stream.bufferedByteCount, 0)
    }

    func testResetDropsPartialFrameAndAcceptsFreshFrame() throws {
        let encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data(repeating: 0, count: 10)))
        var stream = GattFrameStream()
        _ = try stream.append(encoded.prefix(8))
        stream.reset()
        XCTAssertEqual(stream.bufferedByteCount, 0)
        let frames = try stream.append(encoded)
        XCTAssertEqual(frames.count, 1)
        XCTAssertEqual(frames.first?.sequence, 1)
    }
}
