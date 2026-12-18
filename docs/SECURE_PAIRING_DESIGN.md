# Matin Phone secure pairing design

Status: design proposal only. No cryptographic handshake is implemented by this document.

## Security goals

- Pair directly over the nearby BLE link with no account, cloud, public relay or Internet dependency.
- Support one Android Sender paired with several iOS Receiver devices.
- Authenticate each paired iPhone independently; one lost iPhone can be revoked without resetting every other pairing.
- Never expose SMS bodies, contact details, phone numbers, call metadata or control commands before an authenticated encrypted session exists.
- Reject replayed, reordered or cross-session application messages.
- Keep private keys in platform-protected storage and never log secrets or message content.

## Handshake proposal

Use the standard Noise Protocol Framework pattern `Noise_XX_25519_ChaChaPoly_SHA256` for first-time mutual authentication, using a maintained and audited implementation rather than a hand-written cryptographic construction.

1. Android Sender and iOS Receiver exchange protocol version and supported feature identifiers. This preflight contains no personal data.
2. Run the Noise XX handshake over the established BLE GATT connection.
3. Derive a short authentication string from the complete handshake transcript. Display the same six-digit comparison code on both screens.
4. Require the user to confirm that the codes match on both devices. Do not silently accept first-use pairing.
5. Persist the authenticated peer static public key and a random local pairing identifier in platform-protected storage.
6. On reconnect, use a standard authenticated Noise pattern that pins the previously trusted static key (candidate: Noise IK), and reject key changes until the user explicitly re-pairs.
7. Derive separate directional transport keys and nonce state from the completed handshake. Application frames are accepted only inside this encrypted session.

The exact Noise implementation and key-storage adapters must be selected and reviewed before coding the handshake. Do not substitute custom X25519/HKDF/AEAD message sequencing for the standard Noise state machine.

## Multiple iPhones

- Android Sender is the authority for its local paired-device list.
- Every iPhone receives its own peer identity, key material and pairing record.
- Each connected client has an independent session, sequence space, replay window and authorization scope.
- A per-device revoke action removes that peer's trusted key and terminates its active session.
- Do not broadcast private SMS/call events to all connected devices by default. Each device must be explicitly authorized for the relevant capability.
- Initial implementation should allow one active BLE client at a time until concurrent GATT behavior is tested on target Android hardware. Multi-client concurrency is a later acceptance gate, not an assumption.

## Frame and transport rules

- The existing MPHN frame codec is framing only; it is not encryption or authentication.
- After handshake, wrap every application frame in the Noise transport state.
- Enforce monotonically increasing per-direction nonces and reject duplicate/replayed frames.
- Bound frame sizes and queue depth; disconnect peers that repeatedly violate framing or authentication rules.
- BLE link encryption is not a replacement for application-layer end-to-end authentication.

## Threats and mitigations

| Threat | Required mitigation |
|---|---|
| Nearby unauthorized phone | Explicit user pairing + transcript comparison |
| Man-in-the-middle during first pairing | Six-digit transcript authentication on both devices |
| Previously paired phone impersonation | Pinned static peer key + authenticated reconnect |
| Captured packet replay | Fresh session keys + per-direction monotonic nonce |
| Lost iPhone | Per-device revoke on Android Sender |
| Accidental data exposure before pairing | No private application messages before secure-session state |
| Logs leaking private data | Redacted diagnostics; no SMS, contact or caller content in logs |

## Required tests before private data is enabled

- Cross-platform Noise handshake test vectors and transcript equality.
- Matching and mismatching SAS confirmation.
- Unknown peer, changed peer key and revoked peer rejection.
- Replay, duplicate, reordered, truncated and oversized frame rejection.
- Disconnect during handshake and reconnect behavior.
- Two separately paired iPhones with isolated session keys.
- Revoke one iPhone while preserving the other pairing.
- Packet capture proving that SMS/contact/call payloads are not readable over BLE.
- Offline test with public Internet disabled.

## Release gate

No SMS, contacts, call state, call history or commands may be enabled until the secure session and the above negative tests pass on Android and iOS. This document does not claim that any of these features are currently implemented.
