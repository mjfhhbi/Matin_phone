//! Isolated Noise-Rust compatibility spike; not a production crypto adapter.

pub mod session;
pub mod ffi;

use chacha20poly1305::{
    AeadInPlace, ChaCha20Poly1305 as RustCryptoChaCha20Poly1305, KeyInit, Nonce, Tag,
};
use core::ops::{Deref, DerefMut};
use noise_protocol::{Cipher, DH, Hash as NoiseHash, U8Array};
use x25519_dalek::{PublicKey, StaticSecret};
use sha2::{Digest, Sha256 as Sha256Core};
use zeroize::{Zeroize, Zeroizing};


/// Fixed-size secret storage that is zeroized when dropped.
struct Sensitive<A: U8Array + Zeroize>(Zeroizing<A>);

impl<A: U8Array + Zeroize> Sensitive<A> {
    fn from(value: Zeroizing<A>) -> Self { Self(value) }
}

impl<A: U8Array + Zeroize> Deref for Sensitive<A> {
    type Target = A;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<A: U8Array + Zeroize> DerefMut for Sensitive<A> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl<A: U8Array + Zeroize> U8Array for Sensitive<A> {
    fn new() -> Self { Self::from(Zeroizing::new(A::new())) }
    fn new_with(value: u8) -> Self { Self::from(Zeroizing::new(A::new_with(value))) }
    fn from_slice(value: &[u8]) -> Self { Self::from(Zeroizing::new(A::from_slice(value))) }
    fn len() -> usize { A::len() }
    fn as_slice(&self) -> &[u8] { self.0.as_slice() }
    fn as_mut(&mut self) -> &mut [u8] { self.0.as_mut().as_mut() }
}

/// SecureX25519 provider using x25519-dalek 3.x / curve25519-dalek 5.x.
enum SecureX25519 {}

impl DH for SecureX25519 {
    type Key = Sensitive<[u8; 32]>;
    type Pubkey = [u8; 32];
    type Output = Sensitive<[u8; 32]>;

    fn name() -> &'static str { "25519" }

    fn genkey() -> Self::Key {
        let secret = StaticSecret::random();
        let mut copied_bytes = *secret.as_bytes();
        let protected = Self::Key::from(Zeroizing::new(copied_bytes));
        copied_bytes.zeroize();
        protected
    }

    fn pubkey(key: &Self::Key) -> Self::Pubkey {
        let mut copied_bytes = **key;
        let secret = StaticSecret::from(copied_bytes);
        copied_bytes.zeroize();
        *PublicKey::from(&secret).as_bytes()
    }

    fn dh(key: &Self::Key, peer: &Self::Pubkey) -> Result<Self::Output, ()> {
        let mut copied_bytes = **key;
        let secret = StaticSecret::from(copied_bytes);
        copied_bytes.zeroize();
        let public = PublicKey::from(*peer);
        let shared = secret.diffie_hellman(&public);
        // Reject low-order/non-contributory peer keys before Noise mixes a
        // publicly predictable all-zero DH result into the chaining key.
        if !shared.was_contributory() {
            return Err(());
        }
        let mut shared_bytes = *shared.as_bytes();
        let protected = Self::Output::from(Zeroizing::new(shared_bytes));
        shared_bytes.zeroize();
        Ok(protected)
    }
}

#[cfg(test)]
const PROLOGUE: &[u8] = b"MatinPhone/MPHN/Noise_XX/v1";
#[cfg(test)]
const MESSAGE: &[u8] = b"Matin Phone Noise-Rust mobile spike";
#[cfg(test)]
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
    

    #[test]
    fn xx_handshake_binds_prologue_peer_keys_and_transcript() {
        let initiator_static = SecureX25519::genkey();
        let responder_static = SecureX25519::genkey();
        let initiator_public = SecureX25519::pubkey(&initiator_static);
        let responder_public = SecureX25519::pubkey(&responder_static);

        let mut initiator_builder = HandshakeStateBuilder::<SecureX25519>::new();
        initiator_builder.set_is_initiator(true).set_pattern(noise_xx())
            .set_prologue(PROLOGUE).set_s(initiator_static);
        let mut initiator =
            initiator_builder.build_handshake_state::<SecureChaCha20Poly1305, SecureSha256>();

        let mut responder_builder = HandshakeStateBuilder::<SecureX25519>::new();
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

    fn decode_hex(input: &str) -> Vec<u8> {
        input.as_bytes().chunks_exact(2).map(|pair| {
            let digit = |b: u8| match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                _ => panic!("invalid lowercase hex"),
            };
            (digit(pair[0]) << 4) | digit(pair[1])
        }).collect()
    }

    #[test]
    fn official_cacophony_noise_xx_25519_chachapoly_sha256_vector() {
        // Official Noise test vector from the pinned upstream Cacophony suite.
        let prologue = b"John Galt";
        let init_static = decode_hex("e61ef9919cde45dd5f82166404bd08e38bceb5dfdfded0a34c8df7ed542214d1");
        let init_ephemeral = decode_hex("893e28b9dc6ca8d611ab664754b8ceb7bac5117349a4439a6b0569da977c464a");
        let resp_static = decode_hex("4a3acbfdb163dec651dfa3194dece676d437029c62a408b4c5ea9114246e4893");
        let resp_ephemeral = decode_hex("bbdb4cdbd309f1a1f2e1456967fe288cadd6f712d65dc7b7793d5e63da6b375b");

        let mut ib = HandshakeStateBuilder::<SecureX25519>::new();
        ib.set_is_initiator(true).set_pattern(noise_xx()).set_prologue(prologue)
            .set_s(Sensitive::from(Zeroizing::new(init_static.as_slice().try_into().unwrap())))
            .set_e(Sensitive::from(Zeroizing::new(init_ephemeral.as_slice().try_into().unwrap())));
        let mut initiator = ib.build_handshake_state::<SecureChaCha20Poly1305, SecureSha256>();

        let mut rb = HandshakeStateBuilder::<SecureX25519>::new();
        rb.set_is_initiator(false).set_pattern(noise_xx()).set_prologue(prologue)
            .set_s(Sensitive::from(Zeroizing::new(resp_static.as_slice().try_into().unwrap())))
            .set_e(Sensitive::from(Zeroizing::new(resp_ephemeral.as_slice().try_into().unwrap())));
        let mut responder = rb.build_handshake_state::<SecureChaCha20Poly1305, SecureSha256>();

        let payloads = [
            "4c756477696720766f6e204d69736573",
            "4d757272617920526f746862617264",
            "462e20412e20486179656b",
            "4361726c204d656e676572",
            "4a65616e2d426170746973746520536179",
            "457567656e2042f6686d20766f6e2042617765726b",
        ];
        let ciphertexts = [
            "ca35def5ae56cec33dc2036731ab14896bc4c75dbb07a61f879f8e3afa4c79444c756477696720766f6e204d69736573",
            "95ebc60d2b1fa672c1f46a8aa265ef51bfe38e7ccb39ec5be34069f14480884381cbad1f276e038c48378ffce2b65285e08d6b68aaa3629a5a8639392490e5b9bd5269c2f1e4f488ed8831161f19b7815528f8982ffe09be9b5c412f8a0db50f8814c7194e83f23dbd8d162c9326ad",
            "c7195ffacac1307ff99046f219750fc47693e23c3cb08b89c2af808b444850a80ae475b9df0f169ae80a89be0865b57f58c9fea0d4ec82a286427402f113e4b6ae769a1d95941d49b25030",
            "96763ed773f8e47bb3712f0e29b3060ffc956ffc146cee53d5e1df",
            "3e40f15f6f3a46ae446b253bf8b1d9ffb6ed9b174d272328ff91a7e2e5c79c07f5",
            "eb3f3515110702e047a6c9da4478b6ead94873c11c0f2d710ddb3f09fce024b3a58502ae3f",
        ];

        for index in 0..3 {
            let payload = decode_hex(payloads[index]);
            let expected = decode_hex(ciphertexts[index]);
            let (sender, receiver) = if index % 2 == 0 {
                (&mut initiator, &mut responder)
            } else {
                (&mut responder, &mut initiator)
            };
            let ciphertext = sender.write_message_vec(&payload).unwrap();
            assert_eq!(ciphertext, expected, "official handshake message {index}");
            assert_eq!(receiver.read_message_vec(&ciphertext).unwrap(), payload);
        }

        assert!(initiator.completed() && responder.completed());
        let expected_hash = decode_hex("c8e5f64e846193be2a834104c2a009868d6c9f3bd3c186299888b488b2f1f58e");
        assert_eq!(initiator.get_hash(), expected_hash.as_slice());
        assert_eq!(responder.get_hash(), expected_hash.as_slice());

        let (mut init_send, mut init_receive) = initiator.get_ciphers();
        let (mut resp_receive, mut resp_send) = responder.get_ciphers();
        drop(initiator);
        drop(responder);

        for index in 3..6 {
            let payload = decode_hex(payloads[index]);
            let expected = decode_hex(ciphertexts[index]);
            if index % 2 == 0 {
                let ciphertext = init_send.encrypt_vec(&payload);
                assert_eq!(ciphertext, expected, "official transport message {index}");
                assert_eq!(resp_receive.decrypt_vec(&ciphertext).unwrap(), payload);
            } else {
                let ciphertext = resp_send.encrypt_vec(&payload);
                assert_eq!(ciphertext, expected, "official transport message {index}");
                assert_eq!(init_receive.decrypt_vec(&ciphertext).unwrap(), payload);
            }
        }
    }

    #[test]
    fn exported_abi_version_is_stable() {
        assert_eq!(matin_phone_noise_rust_spike_abi_version(), 1);
    }

    #[test]
    fn x25519_rejects_non_contributory_all_zero_peer_key() {
        let private = SecureX25519::genkey();
        assert!(SecureX25519::dh(&private, &[0u8; 32]).is_err());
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
