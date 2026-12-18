//! Isolated Noise-Rust compatibility spike; not a production crypto adapter.

use noise_protocol::patterns::noise_xx;
use noise_protocol::{DH, HandshakeStateBuilder, Hash as NoiseHash};
use noise_rust_crypto::sensitive::Sensitive;
use noise_rust_crypto::{ChaCha20Poly1305, X25519};
use sha2::{Digest, Sha256 as Sha256Core};
use zeroize::{Zeroize, Zeroizing};

const PROLOGUE: &[u8] = b"MatinPhone/MPHN/Noise_XX/v1";
const MESSAGE: &[u8] = b"Matin Phone Noise-Rust mobile spike";
const REPLY: &[u8] = b"reverse direction verified";

/// SHA-256 provider whose Noise outputs and hasher state are zeroized on drop.
#[derive(Clone, Default)]
struct SecureSha256(Sha256Core);

impl NoiseHash for SecureSha256 {
    fn name() -> &'static str {
        "SHA256"
    }

    type Block = [u8; 64];
    type Output = Sensitive<[u8; 32]>;

    fn input(&mut self, data: &[u8]) {
        self.0.update(data);
    }

    fn result(&mut self) -> Self::Output {
        let mut digest = self.0.finalize_reset();
        let mut output = [0u8; 32];
        output.copy_from_slice(digest.as_slice());
        let digest_bytes: &mut [u8] = digest.as_mut();
        digest_bytes.zeroize();
        Sensitive::from(Zeroizing::new(output))
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn matin_phone_noise_rust_spike_abi_version() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xx_handshake_binds_prologue_peer_keys_and_transcript() {
        let initiator_static = X25519::genkey();
        let responder_static = X25519::genkey();
        let initiator_public = X25519::pubkey(&initiator_static);
        let responder_public = X25519::pubkey(&responder_static);

        let mut initiator_builder = HandshakeStateBuilder::<X25519>::new();
        initiator_builder
            .set_is_initiator(true)
            .set_pattern(noise_xx())
            .set_prologue(PROLOGUE)
            .set_s(initiator_static);
        let mut initiator =
            initiator_builder.build_handshake_state::<ChaCha20Poly1305, SecureSha256>();

        let mut responder_builder = HandshakeStateBuilder::<X25519>::new();
        responder_builder
            .set_is_initiator(false)
            .set_pattern(noise_xx())
            .set_prologue(PROLOGUE)
            .set_s(responder_static);
        let mut responder =
            responder_builder.build_handshake_state::<ChaCha20Poly1305, SecureSha256>();

        let message1 = initiator.write_message_vec(&[]).unwrap();
        assert!(responder.read_message_vec(&message1).unwrap().is_empty());

        let message2 = responder.write_message_vec(&[]).unwrap();
        assert!(initiator.read_message_vec(&message2).unwrap().is_empty());

        let message3 = initiator.write_message_vec(&[]).unwrap();
        assert!(responder.read_message_vec(&message3).unwrap().is_empty());

        assert!(initiator.completed());
        assert!(responder.completed());
        assert_eq!(initiator.get_hash(), responder.get_hash());
        assert_eq!(initiator.get_rs(), Some(responder_public));
        assert_eq!(responder.get_rs(), Some(initiator_public));

        // get_ciphers clones the transport keys; drop handshake states immediately
        // so their copies of the sensitive state are zeroized.
        let (mut initiator_send, mut initiator_receive) = initiator.get_ciphers();
        let (mut responder_receive, mut responder_send) = responder.get_ciphers();
        drop(initiator);
        drop(responder);

        let ciphertext = initiator_send.encrypt_vec(MESSAGE);
        let mut tampered = ciphertext.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0x01;

        // Authentication failure must not advance the receive nonce.
        assert!(responder_receive.decrypt_vec(&tampered).is_err());
        assert_eq!(responder_receive.decrypt_vec(&ciphertext).unwrap(), MESSAGE);

        let reply = responder_send.encrypt_vec(REPLY);
        assert_eq!(initiator_receive.decrypt_vec(&reply).unwrap(), REPLY);
    }

    #[test]
    fn exported_abi_version_is_stable() {
        assert_eq!(matin_phone_noise_rust_spike_abi_version(), 1);
    }
}
