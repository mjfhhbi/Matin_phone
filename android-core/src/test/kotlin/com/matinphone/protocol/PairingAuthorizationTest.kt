package com.matinphone.protocol

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.assertThrows
import org.junit.Test

class PairingAuthorizationTest {
    @Test fun privateDataIsBlockedUntilBothSidesConfirm() {
        val pairing = PairingAuthorization()
        assertFalse(pairing.canExchangePrivateData)

        pairing.beginConnection()
        assertFalse(pairing.canExchangePrivateData)

        pairing.acceptVerifiedHandshake("123456")
        pairing.confirmLocalUser(matchesPeerDisplay = true)
        assertFalse(pairing.canExchangePrivateData)

        pairing.acceptAuthenticatedPeerConfirmation(matchesLocalDisplay = true)
        assertEquals(PairingAuthorization.State.AUTHORIZED, pairing.state)
        assertTrue(pairing.canExchangePrivateData)
    }

    @Test fun peerConfirmationFirstAlsoRequiresLocalConfirmation() {
        val pairing = readyForConfirmation()
        pairing.acceptAuthenticatedPeerConfirmation(matchesLocalDisplay = true)
        assertFalse(pairing.canExchangePrivateData)
        pairing.confirmLocalUser(matchesPeerDisplay = true)
        assertTrue(pairing.canExchangePrivateData)
    }

    @Test fun mismatchedSASFailsClosedAndClearsDisplayedCode() {
        val pairing = readyForConfirmation()
        pairing.confirmLocalUser(matchesPeerDisplay = false)
        assertEquals(PairingAuthorization.State.FAILED, pairing.state)
        assertFalse(pairing.canExchangePrivateData)
        assertEquals(null, pairing.shortAuthenticationString)
    }

    @Test fun invalidSASAndOutOfOrderEventsAreRejected() {
        val pairing = PairingAuthorization()
        assertThrows(IllegalStateException::class.java) {
            pairing.acceptVerifiedHandshake("123456")
        }
        pairing.beginConnection()
        assertThrows(IllegalArgumentException::class.java) {
            pairing.acceptVerifiedHandshake("12345x")
        }
        assertEquals(PairingAuthorization.State.HANDSHAKING, pairing.state)
    }

    @Test fun disconnectRevokesCurrentSessionAndClearsState() {
        val pairing = readyForConfirmation()
        pairing.confirmLocalUser(matchesPeerDisplay = true)
        pairing.acceptAuthenticatedPeerConfirmation(matchesLocalDisplay = true)
        assertTrue(pairing.canExchangePrivateData)

        pairing.disconnect()
        assertEquals(PairingAuthorization.State.DISCONNECTED, pairing.state)
        assertFalse(pairing.canExchangePrivateData)
        assertEquals(null, pairing.shortAuthenticationString)
    }

    @Test fun abortCannotBeReusedWithoutNewConnection() {
        val pairing = readyForConfirmation()
        pairing.abort()
        assertEquals(PairingAuthorization.State.FAILED, pairing.state)
        assertFalse(pairing.canExchangePrivateData)
        assertThrows(IllegalStateException::class.java) {
            pairing.confirmLocalUser(matchesPeerDisplay = true)
        }
    }

    private fun readyForConfirmation(): PairingAuthorization {
        val pairing = PairingAuthorization()
        pairing.beginConnection()
        pairing.acceptVerifiedHandshake("123456")
        return pairing
    }
}
