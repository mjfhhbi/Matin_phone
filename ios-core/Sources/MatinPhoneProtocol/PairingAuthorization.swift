import Foundation

/// Fail-closed pairing authorization state.
///
/// This is not cryptography. Call acceptVerifiedHandshake only after a reviewed Noise
/// adapter has verified the complete handshake, and call
/// acceptAuthenticatedPeerConfirmation only after the peer confirmation was received
/// inside that authenticated Noise session. Never wire these methods directly to
/// unauthenticated BLE callbacks.
public struct PairingAuthorization {
    public enum State: Equatable {
        case disconnected
        case handshaking
        case awaitingConfirmation
        case authorized
        case failed
    }

    public private(set) var state: State = .disconnected
    public private(set) var shortAuthenticationString: String?

    private var localConfirmed = false
    private var peerConfirmed = false

    public init() {}

    public var canExchangePrivateData: Bool {
        state == .authorized
    }

    public mutating func beginConnection() throws {
        guard state == .disconnected || state == .failed else {
            throw PairingAuthorizationError.invalidTransition
        }
        clearConfirmation()
        state = .handshaking
    }

    public mutating func acceptVerifiedHandshake(sas: String) throws {
        guard state == .handshaking else {
            throw PairingAuthorizationError.invalidTransition
        }
        guard sas.range(of: "^[0-9]{6}$", options: .regularExpression) != nil else {
            throw PairingAuthorizationError.invalidSAS
        }
        shortAuthenticationString = sas
        state = .awaitingConfirmation
    }

    public mutating func confirmLocalUser(matchesPeerDisplay: Bool) throws {
        guard state == .awaitingConfirmation else {
            throw PairingAuthorizationError.invalidTransition
        }
        guard matchesPeerDisplay else {
            fail()
            return
        }
        localConfirmed = true
        updateAuthorization()
    }

    public mutating func acceptAuthenticatedPeerConfirmation(matchesLocalDisplay: Bool) throws {
        guard state == .awaitingConfirmation || state == .authorized else {
            throw PairingAuthorizationError.invalidTransition
        }
        guard matchesLocalDisplay else {
            fail()
            return
        }
        peerConfirmed = true
        updateAuthorization()
    }

    public mutating func disconnect() {
        clearConfirmation()
        state = .disconnected
    }

    public mutating func abort() {
        fail()
    }

    private mutating func updateAuthorization() {
        if localConfirmed && peerConfirmed {
            state = .authorized
        }
    }

    private mutating func fail() {
        clearConfirmation()
        state = .failed
    }

    private mutating func clearConfirmation() {
        shortAuthenticationString = nil
        localConfirmed = false
        peerConfirmed = false
    }
}

public enum PairingAuthorizationError: Error, Equatable {
    case invalidTransition
    case invalidSAS
}
