# Matin Phone secure pairing and session design (draft)

## Status and source of truth

Design only. No cryptographic handshake, encrypted transport, pairing UI or key storage is implemented.

This document is the canonical security design for MPHN v1. It supersedes the earlier draft that proposed a custom P-256 / HKDF / HMAC / AES-GCM handshake and QR-carried ephemeral keys. Do not implement that earlier flow.

Never send SMS, contacts, phone numbers, caller IDs, call metadata or control commands over the current frame codec.

## Threat model

Protect private phone data against passive radio observers, replayed commands, forged clients and accidental pairing with a nearby stranger. Normal operation must work without public internet and remain on a direct local Bluetooth or local-network link.

This design does not protect a compromised device or operating system, a malicious user who approves an attacker during pairing, or cellular-network metadata visible to the carrier.

## Cryptographic protocol

- Use the standard Noise Protocol Framework pattern `Noise_XX_25519_ChaChaPoly_SHA256` for first-time mutual authentication.
- Use a maintained, pinned, audited Noise implementation compatible with Android 9/JVM and iOS 15. Select and verify the exact library and license before implementation.
- Do not implement a custom handshake, key schedule, transcript MAC, nonce construction, or cryptographic primitive.
- The six-digit short authentication string (SAS) must be derived from the complete Noise handshake transcript using a reviewed, unambiguous encoding. Display the same value on both devices and require explicit confirmation on both.
- For reconnects, use a standard Noise pattern that authenticates the previously pinned peer static key (candidate: Noise IK), only after the selected library's state machine and identity model have been reviewed.
- If the required maintained Noise implementation is not compatible with either platform baseline, stop and document the compatibility issue. Do not silently substitute the superseded custom design.

## First-time pairing

1. The Android Sender enters a short, user-visible pairing window. No private data is exposed during discovery.
2. The iOS Receiver discovers the Sender over BLE and the devices establish a GATT connection.
3. Both sides exchange only protocol version and supported feature identifiers before authentication.
4. Run the standard Noise XX handshake over the BLE connection.
5. Both devices display the same six-digit SAS derived from the complete handshake transcript.
6. The user explicitly confirms that the values match on both devices. A mismatch, timeout, disconnect or declined confirmation aborts pairing.
7. Only after both confirmations succeed may the devices persist their authenticated peer identity and pairing record.
8. Store long-term identity material using platform-protected storage. Never persist ephemeral handshake secrets.
9. No private application message is accepted or sent before the authenticated encrypted session is established.

## Session protection

- Use the Noise transport state for all application messages after handshake completion.
- Preserve the library-defined directional keys, nonce progression and rekey behavior. Do not invent a parallel AES-GCM envelope or reset nonce state.
- Bind application framing and message direction to the authenticated session according to the reviewed transport integration.
- Reject malformed, oversized, replayed, out-of-state or unauthenticated messages before dispatch.
- A reconnect must establish a fresh authenticated session. Never resume old transport keys with reset counters.
- Authentication failure closes the session and requires a fresh handshake.
- The existing MPHN frame codec is framing only; it is not encryption or authentication.

## Multiple iPhones

- Android Sender is the authority for its local paired-device list.
- Every iPhone receives its own trusted peer identity, pairing record and independent session.
- Each connected client has independent authorization state; private events are never broadcast to every paired phone by default.
- A per-device revoke action removes that peer's trust record and terminates its active session.
- Start with one active BLE client. Enable concurrent clients only after physical compatibility, isolation, battery and privacy tests on the target Android devices.
- A lost or revoked iPhone must not invalidate other independently paired devices.

## Storage and privacy

- Android: use Android Keystore-backed identity material where supported on Android 9; otherwise select a reviewed, Keystore-wrapped storage design.
- iOS: use Keychain with an accessibility class compatible with the intended foreground/background behavior.
- Do not back up session keys, ephemeral secrets, pairing state secrets or decrypted SMS caches to cloud backup.
- Unpair must revoke the trust record and delete local synced data and key material.
- Logs must not contain secrets, SMS bodies, contact details, phone numbers or caller content.

## Required tests before private data is enabled

- Cross-platform Noise handshake test vectors and transcript equality.
- Matching and mismatching SAS confirmation; confirmation on both devices required.
- Unknown peer, changed pinned key, timeout, interrupted handshake and revoked peer rejection.
- Replay, duplicate, reordered, truncated and oversized frame rejection.
- Reconnect with fresh session keys.
- Two separately paired iPhones with isolated session keys and authorization.
- Revoke one iPhone while preserving the other pairing.
- Packet capture proving SMS/contact/call payloads are not readable over BLE.
- Offline test with public internet disabled and no public DNS/IP traffic.
- Independent security review before public release.

## Non-negotiable release gate

No SMS, contacts, call state, call history or commands may be enabled until the selected standard Noise implementation, secure storage, authorization gates and negative tests pass on Android and iOS. A successful BLE connection is not proof of an authenticated or encrypted session.
