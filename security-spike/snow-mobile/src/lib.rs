//! Isolated compatibility spike only. This is not the Matin Phone production crypto layer.

#[unsafe(no_mangle)]
pub extern "C" fn matin_phone_noise_spike_abi_version() -> u32 {
    1
}

#[cfg(test)]
mod tests {
    use snow::Builder;

    const PROTOCOL: &str = "Noise_XX_25519_ChaChaPoly_SHA256";
    const MESSAGE: &[u8] = b"Matin Phone isolated Noise XX mobile build spike";

    fn static_private_key() -> Vec<u8> {
        Builder::new(PROTOCOL.parse().expect("valid Noise protocol name"))
            .generate_keypair()
            .expect("static key generation")
            .private
    }

    #[test]
    fn xx_handshake_and_bidirectional_transport_round_trip() {
        let initiator_static = static_private_key();
        let responder_static = static_private_key();

        let mut initiator = Builder::new(PROTOCOL.parse().unwrap())
            .local_private_key(&initiator_static)
            .unwrap()
            .build_initiator()
            .unwrap();

        let mut responder = Builder::new(PROTOCOL.parse().unwrap())
            .local_private_key(&responder_static)
            .unwrap()
            .build_responder()
            .unwrap();

        let mut initiator_to_responder = vec![0_u8; 65_535];
        let mut responder_to_initiator = vec![0_u8; 65_535];
        let mut scratch = vec![0_u8; 65_535];

        // XX message 1: initiator -> responder (e)
        let len = initiator.write_message(&[], &mut initiator_to_responder).unwrap();
        responder
            .read_message(&initiator_to_responder[..len], &mut scratch)
            .unwrap();

        // XX message 2: responder -> initiator (e, ee, s, es)
        let len = responder.write_message(&[], &mut responder_to_initiator).unwrap();
        initiator
            .read_message(&responder_to_initiator[..len], &mut scratch)
            .unwrap();

        // XX message 3: initiator -> responder (s, se)
        let len = initiator.write_message(&[], &mut initiator_to_responder).unwrap();
        responder
            .read_message(&initiator_to_responder[..len], &mut scratch)
            .unwrap();

        let mut initiator_transport = initiator.into_transport_mode().unwrap();
        let mut responder_transport = responder.into_transport_mode().unwrap();

        let encrypted_len = initiator_transport
            .write_message(MESSAGE, &mut initiator_to_responder)
            .unwrap();
        let plaintext_len = responder_transport
            .read_message(&initiator_to_responder[..encrypted_len], &mut scratch)
            .unwrap();
        assert_eq!(&scratch[..plaintext_len], MESSAGE);

        let reply = b"reverse direction verified";
        let encrypted_len = responder_transport
            .write_message(reply, &mut responder_to_initiator)
            .unwrap();
        let plaintext_len = initiator_transport
            .read_message(&responder_to_initiator[..encrypted_len], &mut scratch)
            .unwrap();
        assert_eq!(&scratch[..plaintext_len], reply);
    }
}
