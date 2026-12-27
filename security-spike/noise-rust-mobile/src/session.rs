//! Bounded, single-owner Rust session facade for the isolated Noise spike.
//! Not exported through C ABI and not approved for production use.

use noise_protocol::{patterns::noise_xx, CipherState, DH, HandshakeState, HandshakeStateBuilder};
use zeroize::Zeroize;

use crate::{SecureChaCha20Poly1305, SecureSha256, SecureX25519};

const PROLOGUE: &[u8] = b"MatinPhone/MPHN/Noise_XX/v1";
pub const MAX_PLAINTEXT: usize = 64 * 1024;
pub const TAG_LEN: usize = 16;

type Handshake = HandshakeState<SecureX25519, SecureChaCha20Poly1305, SecureSha256>;
type Transport = CipherState<SecureChaCha20Poly1305>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    Closed,
    WrongPhase,
    WrongTurn,
    MessageTooLarge,
    BufferTooSmall,
    MalformedMessage,
    AuthenticationFailed,
    CryptoFailure,
    NonceExhausted,
}

/// Owns exactly one handshake or one pair of transport cipher states.
/// Deliberately does not implement Clone.
pub struct NoiseSession {
    initiator: bool,
    handshake: Option<Handshake>,
    send: Option<Transport>,
    receive: Option<Transport>,
    closed: bool,
}

impl NoiseSession {
    pub fn new(initiator: bool) -> Self {
        let mut builder = HandshakeStateBuilder::<SecureX25519>::new();
        builder
            .set_is_initiator(initiator)
            .set_pattern(noise_xx())
            .set_prologue(PROLOGUE)
            .set_s(SecureX25519::genkey());
        let handshake = builder
            .build_handshake_state::<SecureChaCha20Poly1305, SecureSha256>();
        Self {
            initiator,
            handshake: Some(handshake),
            send: None,
            receive: None,
            closed: false,
        }
    }

    pub fn is_established(&self) -> bool {
        self.send.is_some() && self.receive.is_some() && !self.closed
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Writes one Noise handshake message directly into caller-owned memory.
    /// The output slice must be exactly payload length plus protocol overhead.
    pub fn write_handshake(&mut self, payload: &[u8], out: &mut [u8]) -> Result<usize, SessionError> {
        if self.closed { return Err(SessionError::Closed); }
        let hs = self.handshake.as_mut().ok_or(SessionError::WrongPhase)?;
        if !hs.is_write_turn() { return Err(SessionError::WrongTurn); }
        if payload.len() > MAX_PLAINTEXT { return Err(SessionError::MessageTooLarge); }
        let overhead = hs.get_next_message_overhead();
        let needed = payload.len().checked_add(overhead).ok_or(SessionError::MessageTooLarge)?;
        if out.len() < needed { out.zeroize(); return Err(SessionError::BufferTooSmall); }
        out.zeroize();
        match hs.write_message(payload, &mut out[..needed]) {
            Ok(()) => {
                self.promote_if_complete();
                Ok(needed)
            }
            Err(_) => {
                out.zeroize();
                self.fail_closed();
                Err(SessionError::CryptoFailure)
            }
        }
    }

    /// Reads one Noise handshake message into caller-owned memory.
    /// Any protocol failure invalidates and destroys this handshake state.
    pub fn read_handshake(&mut self, input: &[u8], out: &mut [u8]) -> Result<usize, SessionError> {
        out.zeroize();
        if self.closed { return Err(SessionError::Closed); }
        let hs = self.handshake.as_mut().ok_or(SessionError::WrongPhase)?;
        if hs.is_write_turn() { return Err(SessionError::WrongTurn); }
        if input.len() > MAX_PLAINTEXT + 256 {
            self.fail_closed();
            return Err(SessionError::MessageTooLarge);
        }
        let overhead = hs.get_next_message_overhead();
        if input.len() < overhead {
            self.fail_closed();
            return Err(SessionError::MalformedMessage);
        }
        let needed = input.len() - overhead;
        if needed > MAX_PLAINTEXT {
            self.fail_closed();
            return Err(SessionError::MessageTooLarge);
        }
        if out.len() < needed { return Err(SessionError::BufferTooSmall); }
        match hs.read_message(input, &mut out[..needed]) {
            Ok(()) => {
                self.promote_if_complete();
                Ok(needed)
            }
            Err(_) => {
                out.zeroize();
                self.fail_closed();
                Err(SessionError::AuthenticationFailed)
            }
        }
    }

    /// Encrypts a transport message without allocating or returning plaintext/ciphertext Vecs.
    pub fn encrypt(&mut self, plaintext: &[u8], out: &mut [u8]) -> Result<usize, SessionError> {
        // Clear the complete caller-owned output on entry. This avoids leaving
        // stale bytes in unused capacity and guarantees zeroed output on errors.
        out.zeroize();
        if self.closed { return Err(SessionError::Closed); }
        if plaintext.len() > MAX_PLAINTEXT { return Err(SessionError::MessageTooLarge); }
        let needed = plaintext.len().checked_add(TAG_LEN).ok_or(SessionError::MessageTooLarge)?;
        if out.len() < needed { return Err(SessionError::BufferTooSmall); }
        let state = self.send.as_mut().ok_or(SessionError::WrongPhase)?;
        if state.get_next_n() == u64::MAX { self.fail_closed(); return Err(SessionError::NonceExhausted); }
        // The public facade accepts any sufficiently large caller buffer, but
        // Noise's cipher API requires an exact-sized output slice.
        state.encrypt(plaintext, &mut out[..needed]);
        Ok(needed)
    }

    /// Decrypts into caller-owned memory. Authentication failure clears the entire output.
    pub fn decrypt(&mut self, ciphertext: &[u8], out: &mut [u8]) -> Result<usize, SessionError> {
        out.zeroize();
        if self.closed { return Err(SessionError::Closed); }
        if ciphertext.len() < TAG_LEN || ciphertext.len() > MAX_PLAINTEXT + TAG_LEN {
            out.zeroize();
            return Err(SessionError::MalformedMessage);
        }
        let needed = ciphertext.len() - TAG_LEN;
        if out.len() < needed { out.zeroize(); return Err(SessionError::BufferTooSmall); }
        let state = self.receive.as_mut().ok_or(SessionError::WrongPhase)?;
        if state.get_next_n() == u64::MAX { self.fail_closed(); out.zeroize(); return Err(SessionError::NonceExhausted); }
        match state.decrypt(ciphertext, &mut out[..needed]) {
            Ok(()) => Ok(needed),
            Err(()) => {
                out.zeroize();
                Err(SessionError::AuthenticationFailed)
            }
        }
    }

    /// Deterministically invalidates and drops all session state. Safe to call repeatedly.
    pub fn cancel(&mut self) {
        self.fail_closed();
    }

    fn promote_if_complete(&mut self) {
        let complete = self.handshake.as_ref().is_some_and(HandshakeState::completed);
        if !complete { return; }
        if let Some(hs) = self.handshake.take() {
            let (initiator_to_responder, responder_to_initiator) = hs.get_ciphers();
            if self.initiator {
                self.send = Some(initiator_to_responder);
                self.receive = Some(responder_to_initiator);
            } else {
                self.send = Some(responder_to_initiator);
                self.receive = Some(initiator_to_responder);
            }
        }
    }

    fn fail_closed(&mut self) {
        self.handshake = None;
        self.send = None;
        self.receive = None;
        self.closed = true;
    }
}

impl Drop for NoiseSession {
    fn drop(&mut self) {
        self.fail_closed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange_handshake(a: &mut NoiseSession, b: &mut NoiseSession) {
        let mut m1 = [0u8; 128];
        let n1 = a.write_handshake(&[], &mut m1).unwrap();
        let mut p1 = [];
        b.read_handshake(&m1[..n1], &mut p1).unwrap();

        let mut m2 = [0u8; 128];
        let n2 = b.write_handshake(&[], &mut m2).unwrap();
        let mut p2 = [];
        a.read_handshake(&m2[..n2], &mut p2).unwrap();

        let mut m3 = [0u8; 128];
        let n3 = a.write_handshake(&[], &mut m3).unwrap();
        let mut p3 = [];
        b.read_handshake(&m3[..n3], &mut p3).unwrap();
        assert!(a.is_established() && b.is_established());
    }

    #[test]
    fn bounded_session_handshake_and_bidirectional_transport() {
        let mut a = NoiseSession::new(true);
        let mut b = NoiseSession::new(false);
        exchange_handshake(&mut a, &mut b);

        let message = b"bounded caller-owned buffer";
        let mut encrypted = [0u8; 128];
        let n = a.encrypt(message, &mut encrypted[..message.len() + TAG_LEN]).unwrap();
        let mut plain = [0u8; 128];
        let p = b.decrypt(&encrypted[..n], &mut plain[..message.len()]).unwrap();
        assert_eq!(&plain[..p], message);

        let reply = b"reply";
        let n = b.encrypt(reply, &mut encrypted[..reply.len() + TAG_LEN]).unwrap();
        let p = a.decrypt(&encrypted[..n], &mut plain[..reply.len()]).unwrap();
        assert_eq!(&plain[..p], reply);
    }

    #[test]
    fn transport_accepts_oversized_caller_buffers_and_zeroes_unused_output() {
        let mut initiator = NoiseSession::new(true);
        let mut responder = NoiseSession::new(false);
        exchange_handshake(&mut initiator, &mut responder);

        let message = b"buffer capacity exceeds message";
        let mut ciphertext = [0xa5u8; 256];
        let n = initiator.encrypt(message, &mut ciphertext).unwrap();
        assert_eq!(n, message.len() + TAG_LEN);
        assert!(ciphertext[n..].iter().all(|byte| *byte == 0));

        let mut plaintext = [0xa5u8; 256];
        let p = responder.decrypt(&ciphertext[..n], &mut plaintext).unwrap();
        assert_eq!(p, message.len());
        assert_eq!(&plaintext[..p], message);
        assert!(plaintext[p..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn buffer_too_small_does_not_advance_handshake() {
        let mut a = NoiseSession::new(true);
        let mut tiny = [0u8; 1];
        assert_eq!(a.write_handshake(&[], &mut tiny), Err(SessionError::BufferTooSmall));
        let mut enough = [0u8; 128];
        assert!(a.write_handshake(&[], &mut enough).is_ok());
    }

    #[test]
    fn failed_transport_authentication_clears_output_and_keeps_session_live() {
        let mut a = NoiseSession::new(true);
        let mut b = NoiseSession::new(false);
        exchange_handshake(&mut a, &mut b);
        let message = b"secret";
        let mut encrypted = [0u8; 64];
        let n = a.encrypt(message, &mut encrypted[..message.len() + TAG_LEN]).unwrap();
        encrypted[n - 1] ^= 0x80;
        let mut plain = [0xa5u8; 6];
        assert_eq!(b.decrypt(&encrypted[..n], &mut plain), Err(SessionError::AuthenticationFailed));
        assert_eq!(plain, [0u8; 6]);
        encrypted[n - 1] ^= 0x80;
        let p = b.decrypt(&encrypted[..n], &mut plain).unwrap();
        assert_eq!(&plain[..p], message);
    }

    #[test]
    fn cancel_is_idempotent_and_drops_session_state() {
        let mut session = NoiseSession::new(true);
        session.cancel();
        session.cancel();
        assert!(session.is_closed());
        let mut out = [0u8; 128];
        assert_eq!(session.write_handshake(&[], &mut out), Err(SessionError::Closed));
    }


    #[test]
    fn read_buffer_too_small_can_retry_without_advancing_handshake() {
        let mut initiator = NoiseSession::new(true);
        let mut responder = NoiseSession::new(false);
        let mut message = [0u8; 128];
        let n = initiator.write_handshake(b"hi", &mut message).unwrap();

        let mut tiny = [0xa5u8; 1];
        assert_eq!(responder.read_handshake(&message[..n], &mut tiny), Err(SessionError::BufferTooSmall));
        assert_eq!(tiny, [0u8; 1]);

        let mut enough = [0xa5u8; 2];
        let written = responder.read_handshake(&message[..n], &mut enough).unwrap();
        assert_eq!(written, 2);
        assert_eq!(&enough[..written], b"hi");
    }

    #[test]
    fn cancel_after_establishment_closes_transport_operations() {
        let mut initiator = NoiseSession::new(true);
        let mut responder = NoiseSession::new(false);
        exchange_handshake(&mut initiator, &mut responder);
        initiator.cancel();

        let mut ciphertext = [0u8; 32];
        assert_eq!(initiator.encrypt(b"x", &mut ciphertext[..17]), Err(SessionError::Closed));
        let mut plaintext = [0xa5u8; 1];
        assert_eq!(initiator.decrypt(&[0u8; 17], &mut plaintext), Err(SessionError::Closed));
        assert_eq!(plaintext, [0u8; 1]);
        assert!(initiator.is_closed());
        assert!(responder.is_established());
    }

    #[test]
    fn synchronized_rekey_keeps_transport_interoperable() {
        let mut initiator = NoiseSession::new(true);
        let mut responder = NoiseSession::new(false);
        exchange_handshake(&mut initiator, &mut responder);
        initiator.send.as_mut().unwrap().rekey();
        responder.receive.as_mut().unwrap().rekey();

        let mut ciphertext = [0u8; 32];
        let n = initiator.encrypt(b"after rekey", &mut ciphertext[..27]).unwrap();
        let mut plaintext = [0u8; 11];
        let p = responder.decrypt(&ciphertext[..n], &mut plaintext).unwrap();
        assert_eq!(&plaintext[..p], b"after rekey");
    }

    #[test]
    fn malformed_handshake_fails_closed_without_plaintext() {
        let mut responder = NoiseSession::new(false);
        let mut out = [0xa5u8; 32];
        assert_eq!(responder.read_handshake(&[0u8; 1], &mut out), Err(SessionError::MalformedMessage));
        assert_eq!(out, [0u8; 32]); // Error paths clear caller-owned output.
        assert!(responder.is_closed());
    }
}
