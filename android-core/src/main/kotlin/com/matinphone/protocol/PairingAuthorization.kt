package com.matinphone.protocol

/**
 * Fail-closed pairing authorization state.
 *
 * This is not cryptography. Call acceptVerifiedHandshake only after a reviewed Noise
 * adapter has verified the complete handshake, and call
 * acceptAuthenticatedPeerConfirmation only after the peer confirmation was received
 * inside that authenticated Noise session. Never wire these methods directly to
 * unauthenticated BLE callbacks.
 */
class PairingAuthorization {
    enum class State { DISCONNECTED, HANDSHAKING, AWAITING_CONFIRMATION, AUTHORIZED, FAILED }

    var state: State = State.DISCONNECTED
        private set

    var shortAuthenticationString: String? = null
        private set

    private var localConfirmed = false
    private var peerConfirmed = false

    val canExchangePrivateData: Boolean
        get() = state == State.AUTHORIZED

    fun beginConnection() {
        check(state == State.DISCONNECTED || state == State.FAILED) {
            "Connection can only begin from a disconnected or failed state"
        }
        clearConfirmation()
        state = State.HANDSHAKING
    }

    fun acceptVerifiedHandshake(sas: String) {
        check(state == State.HANDSHAKING) { "Handshake result received out of order" }
        require(sas.matches(Regex("[0-9]{6}"))) { "SAS must contain exactly six digits" }
        shortAuthenticationString = sas
        state = State.AWAITING_CONFIRMATION
    }

    fun confirmLocalUser(matchesPeerDisplay: Boolean) {
        check(state == State.AWAITING_CONFIRMATION) { "Local confirmation is not expected" }
        if (!matchesPeerDisplay) {
            fail()
            return
        }
        localConfirmed = true
        updateAuthorization()
    }

    fun acceptAuthenticatedPeerConfirmation(matchesLocalDisplay: Boolean) {
        check(state == State.AWAITING_CONFIRMATION || state == State.AUTHORIZED) {
            "Peer confirmation is not expected"
        }
        if (!matchesLocalDisplay) {
            fail()
            return
        }
        peerConfirmed = true
        updateAuthorization()
    }

    fun disconnect() {
        clearConfirmation()
        state = State.DISCONNECTED
    }

    fun abort() {
        fail()
    }

    private fun updateAuthorization() {
        if (localConfirmed && peerConfirmed) state = State.AUTHORIZED
    }

    private fun fail() {
        clearConfirmation()
        state = State.FAILED
    }

    private fun clearConfirmation() {
        shortAuthenticationString = null
        localConfirmed = false
        peerConfirmed = false
    }
}
