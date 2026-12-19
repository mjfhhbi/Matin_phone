//! Isolated Noise-Rust compatibility spike; not a production crypto adapter.

use chacha20poly1305::{
    AeadInPlace, ChaCha20Poly1305 as RustCryptoChaCha20Poly1305, KeyInit, Nonce, Tag,
};
use noise_protocol::{Cipher, Hash as NoiseHash, U8Array};
use noise_rust_crypto::sensitive::Sensitive;
use sha2::{Digest, Sha256 as Sha256Core};
use zeroize::{Zeroize, Zeroizing};

const PROLOGUE: &[u8] = b"MatinPhone/MPHN/Noise_XX/v1";
const MESSAGE: &[u8] = b"Matin Phone Noise-Rust mobile spike";
const REPLY: &[u8] = b"reverse direction verified";

/// SHA-256 provider with zeroized state, outputs, HMAC pads and HKDF temporaries.
#[derive(Clone, Default)]
struct SecureSha256(Sha256Core);

impl NoiseHash for SecureSha256 {
    fn name() -> &'static str { "SHA256" }

    type Block = [u8; 64];
    type Output = Sensitive<[u8; 32]>;

    fn input(&mut self, data: &[u8]) { self.0.update(data); }

    fn result(&mut self) -> Self::Output {
        let mut digest = self.0.finalize_reset();
        let mut output = [0u8; 32];
        output.copy_from_slice(digest.as_slice());
        let digest_bytes: &mut [u8] = digest.as_mut();
        digest_bytes.zeroize();
        Sensitive::from(Zeroizing::new(output))
    }

    fn hmac_many(key: &[u8], data: &[&[u8]]) -> Self::Output {
        assert!(key.len() <= Self::block_len());
        let mut ipad = Zeroizing::new([0x36u8; 64]);
        let mut opad = Zeroizing::new([0x5cu8; 64]);
        for (i, byte) in key.iter().enumerate() {
            ipad[i] ^= byte;
            opad[i] ^= byte;
        }
        let mut hasher = Self::default();
        hasher.input(&ipad[..]);
        for part in data { hasher.input(part); }
        let inner = hasher.result();
        hasher.reset();
        hasher.input(&opad[..]);
        hasher.input(inner.as_slice());
        hasher.result()
    }

    fn hkdf(chaining_key: &[u8], input_key_material: &[u8]) -> (Self::Output, Self::Output) {
        let temp_key = Self::hmac(chaining_key, input_key_material);
        let out1 = Self::hmac(temp_key.as_slice(), &[1u8]);
        let out2 = Self::hmac_many(temp_key.as_slice(), &[out1.as_slice(), &[2u8]]);
        (out1, out2)
    }

    fn hkdf3(
        chaining_key: &[u8],
        input_key_material: &[u8],
    ) -> (Self::Output, Self::Output, Self::Output) {
        let temp_key = Self::hmac(chaining_key, input_key_material);
        let out1 = Self::hmac(temp_key.as_slice(), &[1u8]);
        let out2 = Self::hmac_many(temp_key.as_slice(), &[out1.as_slice(), &[2u8]]);
        let out3 = Self::hmac_many(temp_key.as_slice(), &[out2.as_slice(), &[3u8]]);
        (out1, out2, out3)
    }
}

/// Noise Cipher adapter. The pinned RustCrypto type zeroizes its key on drop;
/// stored Noise keys are also wrapped in Sensitive.
enum SecureChaCha20Poly1305 {}

impl Cipher for SecureChaCha20Poly1305 {
    fn name() -> &'static str { "ChaChaPoly" }
    type Key = Sensitive<[u8; 32]>;

    fn encrypt(key: &Self::Key, nonce: u64, ad: &[u8], plaintext: &[u8], out: &mut [u8]) {
        assert_eq!(plaintext.len().checked_add(16), Some(out.len()));
        let mut full_nonce = [0u8; 12];
        full_nonce[4..].copy_from_slice(&nonce.to_le_bytes());
        let (body, tag_out) = out.split_at_mut(plaintext.len());
        body.copy_from_slice(plaintext);
        let cipher = RustCryptoChaCha20Poly1305::new(&(**key).into());
        let tag = cipher.encrypt_in_place_detached(Nonce::from_slice(&full_nonce), ad, body).unwrap();
        tag_out.copy_from_slice(tag.as_slice());
    }

    fn encrypt_in_place(
        key: &Self::Key, nonce: u64, ad: &[u8], in_out: &mut [u8], plaintext_len: usize,
    ) -> usize {
        assert!(plaintext_len.checked_add(16).is_some_and(|n| n <= in_out.len()));
        let mut full_nonce = [0u8; 12];
        full_nonce[4..].copy_from_slice(&nonce.to_le_bytes());
        let (body, tag_out) = in_out[..plaintext_len + 16].split_at_mut(plaintext_len);
        let cipher = RustCryptoChaCha20Poly1305::new(&(**key).into());
        let tag = cipher.encrypt_in_place_detached(Nonce::from_slice(&full_nonce), ad, body).unwrap();
        tag_out.copy_from_slice(tag.as_slice());
        plaintext_len + 16
    }

    fn decrypt(
        key: &Self::Key, nonce: u64, ad: &[u8], ciphertext: &[u8], out: &mut [u8],
    ) -> Result<(), ()> {
        if ciphertext.len().checked_sub(16) != Some(out.len()) { return Err(()); }
        let mut full_nonce = [0u8; 12];
        full_nonce[4..].copy_from_slice(&nonce.to_le_bytes());
        out.copy_from_slice(&ciphertext[..out.len()]);
        let cipher = RustCryptoChaCha20Poly1305::new(&(**key).into());
        cipher.decrypt_in_place_detached(
            Nonce::from_slice(&full_nonce), ad, out, Tag::from_slice(&ciphertext[out.len()..]),
        ).map_err(|_| ())
    }

    fn decrypt_in_place(
        key: &Self::Key, nonce: u64, ad: &[u8], in_out: &mut [u8], ciphertext_len: usize,
    ) -> Result<usize, ()> {
        if ciphertext_len > in_out.len() || ciphertext_len < 16 { return Err(()); }
        let mut full_nonce = [0u8; 12];
        full_nonce[4..].copy_from_slice(&nonce.to_le_bytes());
        let (body, tag) = in_out[..ciphertext_len].split_at_mut(ciphertext_len - 16);
        let cipher = RustCryptoChaCha20Poly1305::new(&(**key).into());
        cipher.decrypt_in_place_detached(
            Nonce::from_slice(&full_nonce), ad, body, Tag::from_slice(tag),
        ).map_err(|_| ())?;
        Ok(body.len())
    }

    fn rekey(key: &Self::Key) -> Self::Key {
        let mut material = Zeroizing::new([0u8; 48]);
        Self::encrypt(key, u64::MAX, &[], &[0u8; 32], &mut *material);
        Self::Key::from_slice(&material[..32])
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn matin_phone_noise_rust_spike_abi_version() -> u32 { 1 }

#[cfg(test)]
mod tests {
    use super::*;
    use noise_protocol::patterns::noise_xx;
    use noise_protocol::{DH, HandshakeStateBuilder};
    use noise_rust_crypto::X25519;

    #[test]
    fn xx_handshake_binds_prologue_peer_keys_and_transcript() {
        let initiator_static = X25519::genkey();
        let responder_static = X25519::genkey();
        let initiator_public = X25519::pubkey(&initiator_static);
        let responder_public = X25519::pubkey(&responder_static);

        let mut initiator_builder = HandshakeStateBuilder::<X25519>::new();
        initiator_builder.set_is_initiator(true).set_pattern(noise_xx())
            .set_prologue(PROLOGUE).set_s(initiator_static);
        let mut initiator =
            initiator_builder.build_handshake_state::<SecureChaCha20Poly1305, SecureSha256>();

        let mut responder_builder = HandshakeStateBuilder::<X25519>::new();
        responder_builder.set_is_initiator(false).set_pattern(noise_xx())
            .set_prologue(PROLOGUE).set_s(responder_static);
        let mut responder =
            responder_builder.build_handshake_state::<SecureChaCha20Poly1305, SecureSha256>();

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

        let (mut initiator_send, mut initiator_receive) = initiator.get_ciphers();
        let (mut responder_receive, mut responder_send) = responder.get_ciphers();
        drop(initiator);
        drop(responder);

        let ciphertext = initiator_send.encrypt_vec(MESSAGE);
        let mut tampered = ciphertext.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 1;
        assert!(responder_receive.decrypt_vec(&tampered).is_err());
        assert_eq!(responder_receive.decrypt_vec(&ciphertext).unwrap(), MESSAGE);
        let reply = responder_send.encrypt_vec(REPLY);
        assert_eq!(initiator_receive.decrypt_vec(&reply).unwrap(), REPLY);
    }

    #[test]
    fn exported_abi_version_is_stable() {
        assert_eq!(matin_phone_noise_rust_spike_abi_version(), 1);
    }
    #[test]
    fn hmac_sha256_matches_rfc4231_case_one() {
        let result = SecureSha256::hmac(&[0x0b; 20], b"Hi There");
        assert_eq!(result.as_slice(), &[
            0xb0, 0x34, 0x4c, 0x61, 0xd8, 0xdb, 0x38, 0x53,
            0x5c, 0xa8, 0xaf, 0xce, 0xaf, 0x0b, 0xf1, 0x2b,
            0x88, 0x1d, 0xc2, 0x00, 0xc9, 0x83, 0x3d, 0xa7,
            0x26, 0xe9, 0x37, 0x6c, 0x2e, 0x32, 0xcf, 0xf7,
        ]);
    }

    #[test]
    fn custom_rekey_preserves_chacha_transport_operation() {
        let original = Sensitive::from(Zeroizing::new([0x42u8; 32]));
        let rekeyed = SecureChaCha20Poly1305::rekey(&original);
        let plaintext = b"ok";
        let mut ciphertext = [0u8; 18];
        SecureChaCha20Poly1305::encrypt(&rekeyed, 0, &[], plaintext, &mut ciphertext);
        let mut recovered = [0u8; 2];
        SecureChaCha20Poly1305::decrypt(&rekeyed, 0, &[], &ciphertext, &mut recovered).unwrap();
        assert_eq!(&recovered, plaintext);
    }

}
