# Matin Phone secure pairing and session design (draft)

## Status

Design specification only. No cryptographic handshake or encrypted transport is implemented yet. Do not send SMS, contacts, caller IDs or call metadata over the current frame codec.

## Threat model

Protect private phone data against passive radio observers, replayed commands, forged clients and accidental pairing with a nearby stranger. Assume the public internet is unavailable and that all normal operation stays on a local Bluetooth or local-network link.

This design does not protect a device that is already compromised, a malicious operating system, a user who approves an attacker during pairing, or cellular-network metadata visible to the carrier.

## Cryptographic suite

Use algorithms available in the supported platform baselines:

- Ephemeral ECDH on NIST P-256 / secp256r1.
- HKDF-SHA-256 for key derivation.
- HMAC-SHA-256 for transcript confirmation and key confirmation.
- AES-256-GCM for authenticated encryption.
- Cryptographically secure random 32-byte nonces and ephemeral private keys.
- Canonical binary transcript encoding; do not hash ambiguous JSON serialization.

Android implementation must use platform/JCA primitives available on Android 9 or a vetted, pinned, audited dependency. iOS implementation uses CryptoKit APIs available on the planned iOS 15 baseline. Do not implement elliptic-curve arithmetic or AES-GCM manually.

## Pairing flow

1. Sender enters a short, user-visible pairing window and generates a cryptographically random pairing identifier, nonce and ephemeral P-256 key pair.
2. Sender displays a QR code containing only protocol version, pairing identifier, nonce, ephemeral public key and a short expiry. No phone numbers, SMS, contacts or persistent private keys are included.
3. Client scans the QR, validates the protocol version and expiry, creates its own ephemeral P-256 key pair and nonce, and sends its public key and nonce over the local BLE connection.
4. Both sides derive the same ECDH shared secret and construct the exact same transcript from protocol version, roles, pairing identifier, both nonces and both ephemeral public keys.
5. Both sides derive directional encryption keys and a short authentication string from the shared secret and transcript using HKDF-SHA-256.
6. Both screens display the same short authentication string. The user must explicitly confirm that the values match on both devices. No private data is released before both confirmations succeed.
7. Both sides exchange transcript MACs under independently derived confirmation keys. A mismatch aborts pairing and clears ephemeral material.
8. Sender assigns a random client identity and stores the client's long-term public identity/key material. Client stores the Sender identity and its own key material in platform secure storage.
9. Pairing secrets are erased from memory when practical. Re-pairing is required after trust revocation or identity loss.

## Session protection

- Derive separate 256-bit keys for Sender-to-Client and Client-to-Sender traffic, plus independent confirmation keys.
- Each direction maintains its own monotonically increasing 64-bit message counter.
- Derive a unique 96-bit AES-GCM nonce from a per-session random nonce prefix and the counter. Never reuse a nonce with the same key.
- Authenticate the complete frame header, protocol version, session identifier and direction as associated data.
- Reject duplicate, decreasing or out-of-window counters before dispatching commands.
- Rekey before counter exhaustion and after a bounded session lifetime. A reconnect must create a fresh ephemeral session; never resume with reset counters and old keys.
- Any tag failure, malformed protected frame or replay closes the session and requires a fresh authenticated handshake.

## Multiple clients

- Sender stores a separate trust record and independent session state for every approved iPhone.
- Pairing a new client requires a physical pairing window and explicit confirmation on the Sender.
- Each client can be individually revoked. Revocation deletes its trust record and rejects all future sessions from that identity.
- One client must never receive another client's private keys or local database.
- Start with a tested limit of two clients; raise the supported limit only after concurrency, battery and privacy tests.

## Storage

- Android: use Android Keystore-backed keys where the required key types and operations are supported on Android 9; otherwise use a vetted encrypted-storage design with a Keystore-protected wrapping key. Never store raw long-term private keys in preferences or source-controlled files.
- iOS: store long-term private key material in Keychain with the strongest accessibility class compatible with the intended foreground/background behavior.
- Do not back up session keys, ephemeral keys, pairing QR payloads or decrypted SMS caches to cloud backup.
- Unpair must revoke the trust record and delete local synced data and key material.

## Required tests before private data is enabled

- Cross-platform golden vectors for ECDH public keys, shared secret, HKDF outputs, transcript authentication and AES-GCM frames.
- Same QR scanned by the intended client; mismatched authentication string; expired QR; malformed key; wrong protocol version.
- Tampered ciphertext, wrong associated data, wrong direction, duplicate counter, reordered frame and nonce reuse attempt.
- Reconnect with fresh keys, revoke one of multiple clients, and ensure the other remains paired.
- Fuzz frame and transcript decoders.
- Run tests with internet disabled and verify no public DNS/IP requests.
- Independent security review before public release.

## Non-negotiable gate

The current MPHN frame codec is only framing. It must remain disconnected from SMS/contact/call data until this design is implemented, reviewed and covered by cross-platform tests. A successful BLE connection is not proof of an authenticated or encrypted session.
