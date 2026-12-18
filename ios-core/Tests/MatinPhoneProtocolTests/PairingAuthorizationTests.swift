import XCTest
@testable import MatinPhoneProtocol

final class PairingAuthorizationTests: XCTestCase {
    func testPrivateDataBlockedUntilBothSidesConfirm() throws {
        var pairing = PairingAuthorization()
        XCTAssertFalse(pairing.canExchangePrivateData)

        try pairing.beginConnection()
        XCTAssertFalse(pairing.canExchangePrivateData)

        try pairing.acceptVerifiedHandshake(sas: "123456")
        try pairing.confirmLocalUser(matchesPeerDisplay: true)
        XCTAssertFalse(pairing.canExchangePrivateData)

        try pairing.acceptAuthenticatedPeerConfirmation(matchesLocalDisplay: true)
        XCTAssertEqual(pairing.state, .authorized)
        XCTAssertTrue(pairing.canExchangePrivateData)
    }

    func testPeerConfirmationFirstStillRequiresLocalConfirmation() throws {
        var pairing = try readyForConfirmation()
        try pairing.acceptAuthenticatedPeerConfirmation(matchesLocalDisplay: true)
        XCTAssertFalse(pairing.canExchangePrivateData)
        try pairing.confirmLocalUser(matchesPeerDisplay: true)
        XCTAssertTrue(pairing.canExchangePrivateData)
    }

    func testMismatchedSASFailsClosedAndClearsDisplayedCode() throws {
        var pairing = try readyForConfirmation()
        try pairing.confirmLocalUser(matchesPeerDisplay: false)
        XCTAssertEqual(pairing.state, .failed)
        XCTAssertFalse(pairing.canExchangePrivateData)
        XCTAssertNil(pairing.shortAuthenticationString)
    }

    func testInvalidSASAndOutOfOrderEventsAreRejected() throws {
        var pairing = PairingAuthorization()
        XCTAssertThrowsError(try pairing.acceptVerifiedHandshake(sas: "123456"))
        try pairing.beginConnection()
        XCTAssertThrowsError(try pairing.acceptVerifiedHandshake(sas: "12345x"))
        XCTAssertEqual(pairing.state, .handshaking)
    }

    func testDisconnectRevokesCurrentSessionAndClearsState() throws {
        var pairing = try readyForConfirmation()
        try pairing.confirmLocalUser(matchesPeerDisplay: true)
        try pairing.acceptAuthenticatedPeerConfirmation(matchesLocalDisplay: true)
        XCTAssertTrue(pairing.canExchangePrivateData)

        pairing.disconnect()
        XCTAssertEqual(pairing.state, .disconnected)
        XCTAssertFalse(pairing.canExchangePrivateData)
        XCTAssertNil(pairing.shortAuthenticationString)
    }

    func testAbortCannotBeReusedWithoutNewConnection() throws {
        var pairing = try readyForConfirmation()
        pairing.abort()
        XCTAssertEqual(pairing.state, .failed)
        XCTAssertFalse(pairing.canExchangePrivateData)
        XCTAssertThrowsError(try pairing.confirmLocalUser(matchesPeerDisplay: true))
    }

    private func readyForConfirmation() throws -> PairingAuthorization {
        var pairing = PairingAuthorization()
        try pairing.beginConnection()
        try pairing.acceptVerifiedHandshake(sas: "123456")
        return pairing
    }
}
