import XCTest
@testable import MatinPhoneProtocol

final class FrameCodecTests: XCTestCase {
    func testRoundTrip() throws {
        let original = WireFrame(type: 5, sequence: 42, payload: Data("ping".utf8))
        XCTAssertEqual(try FrameCodec.decode(FrameCodec.encode(original)), original)
    }

    func testRejectsTruncatedFrame() {
        XCTAssertThrowsError(try FrameCodec.decode(Data([0x4d, 0x50])))
    }

    func testRejectsWrongMagic() throws {
        let encoded = try FrameCodec.encode(WireFrame(type: 5, sequence: 1, payload: Data()))
        var corrupted = encoded
        corrupted[0] = 0
        XCTAssertThrowsError(try FrameCodec.decode(corrupted))
    }
}
