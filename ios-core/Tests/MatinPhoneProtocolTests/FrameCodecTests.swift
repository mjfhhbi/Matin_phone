import XCTest
@testable import MatinPhoneProtocol

final class FrameCodecTests: XCTestCase {
    func testRoundTrip() throws {
        let original = WireFrame(type: 5, sequence: 42, payload: Data("ping".utf8))
        XCTAssertEqual(try FrameCodec.decode(FrameCodec.encode(original)), original)
    }

    func testMatchesCrossPlatformGoldenVector() throws {
        let encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 42, payload: Data("ping".utf8)))
        XCTAssertEqual(encoded.map { String(format: "%02x", $0) }.joined(), "4d50484e01050000002a0000000470696e67")
    }

    func testPreservesMaximumSequence() throws {
        let original = WireFrame(type: 8, sequence: UInt32.max, payload: Data())
        XCTAssertEqual(try FrameCodec.decode(FrameCodec.encode(original)), original)
    }

    func testRejectsTruncatedFrame() {
        XCTAssertThrowsError(try FrameCodec.decode(Data([0x4d, 0x50])))
    }

    func testRejectsWrongMagic() throws {
        var encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data()))
        encoded[0] = 0
        XCTAssertThrowsError(try FrameCodec.decode(encoded))
    }

    func testRejectsUnknownType() throws {
        var encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data()))
        encoded[5] = 9
        XCTAssertThrowsError(try FrameCodec.decode(encoded))
    }

    func testRejectsUnsupportedVersion() throws {
        var encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data()))
        encoded[4] = 2
        XCTAssertThrowsError(try FrameCodec.decode(encoded))
    }

    func testRejectsLengthMismatchAndTrailingBytes() throws {
        var encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data([1, 2])))
        encoded[13] = 1
        XCTAssertThrowsError(try FrameCodec.decode(encoded))

        var withTrailingByte = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data([1, 2])))
        withTrailingByte.append(3)
        XCTAssertThrowsError(try FrameCodec.decode(withTrailingByte))
    }

    func testRejectsOversizedPayload() {
        let oversized = Data(repeating: 0, count: FrameCodec.maximumPayloadBytes + 1)
        XCTAssertThrowsError(try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: oversized)))
    }
}
