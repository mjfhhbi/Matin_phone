# Project status

## Current independent implementation

The product work is on branch `rewrite/independent-native-core`, proposed through [PR #2](https://github.com/mjfhhbi/Matin_phone/pull/2). The PR remains a draft and is not merged. The default `main` branch has not been changed by this work.

### Implemented in the independent tree

- Kotlin and Swift MPHN v1 frame codecs.
- Shared golden frame vector and malformed-frame rejection tests.
- Android BLE GATT Sender scaffold that exposes only protocol version and rejects additional simultaneous clients (one-client prototype policy).
- iOS CoreBluetooth client scaffold that discovers, connects and reads protocol version.
- Kotlin and Swift fail-closed pairing authorization state machines.
- Matching tests for both state machines: no authorization before both user confirmations, mismatched SAS rejection, out-of-order event rejection, abort and disconnect reset.
- Kotlin and Swift GATT stream reassemblers that turn arbitrary BLE byte chunks into complete MPHN frames, with matching tests for every two-part split, multiple frames per chunk, incomplete buffering, malformed headers and reset.
- CI workflows for protocol tests and Android/iOS builds.

### BLE lifecycle hardening (latest)

- Added explicit disconnect action in the iOS client.
- Requests iOS notification permission and shows a local alert when an established BLE link drops unexpectedly, including Bluetooth becoming unavailable; intentional user disconnects do not generate a redundant alert. Foreground notifications are presented as banners.
- Rejects unknown protocol versions and malformed version responses instead of displaying arbitrary values.
- Handles connection failure/disconnect and clears stale connection state when Bluetooth becomes unavailable.
- Prevents selecting another peer while a connection is pending or active.
- Enables the iOS `bluetooth-central` background mode and CoreBluetooth state restoration so iOS can relaunch/wake the app for eligible BLE events.
- When CoreBluetooth restores an existing connection, the client resumes service discovery and re-validates the protocol version before treating the link as a verified prototype connection.
- Requests notification permission and schedules a local alert for unexpected disconnects; intentional manual disconnects are silent. Foreground alerts are presented as banners.
- Background delivery remains controlled by iOS and is not guaranteed after the user force-quits the app or disables notifications.
- These changes remain a discovery prototype; no private data is sent.

### Not implemented

- No Noise handshake or encrypted transport.
- No six-digit SAS derivation or cryptographic verification.
- No protected identity storage, peer pinning or persistent paired-device list.
- No SMS, contacts, caller metadata, call state, call control or call audio transfer.
- No multi-iPhone concurrent BLE support; Android scaffold currently accepts at most one BLE client at a time, pending physical validation.
- No physical-device test or packet-capture evidence.

The pairing state machine is only deterministic authorization logic. It is not a security boundary until a reviewed Noise adapter is integrated and its callbacks are connected exclusively to verified handshake results and authenticated peer confirmations.


## Bidirectional BLE transport gap (verified source review)

The product requirement is bidirectional, but the current BLE code does not yet implement iPhone-originated data. The Android GATT service currently exposes only a READ protocol-version characteristic; it has no RX WRITE characteristic, no TX NOTIFY characteristic/CCCD and no write callback. The iOS central only reads the version characteristic and has no write or notification subscription path. Therefore the current prototype remains discovery-only, not a bidirectional transport.

A pure Kotlin/Swift GATT stream reassembler is now implemented and covered by cross-platform tests, but it is not yet connected to CoreBluetooth or Android GATT callbacks. The proposed first transport is Android GATT peripheral/server with an RX write stream (iPhone → Android) and TX notify stream (Android → iPhone). The iPhone remains the GATT central/client but can initiate application requests by writing RX. This is the required application-level Sender capability without reversing the BLE central/peripheral roles.

The Galaxy A8 runs Android 9/API 28, so the baseline must be GATT. Tether's public protocol documentation confirms the same broad platform constraint: its L2CAP CoC path is Android 10+ and it falls back to GATT on Android 8/9. Its documented RX-write/TX-notify split, bounded chunking, and per-direction counters are useful architecture references only; Matin Phone must use its own UUIDs, framing, secure-channel review and implementation. See [Bidirectional BLE transport design](BIDIRECTIONAL_TRANSPORT_DESIGN.md).

No private data is allowed over the new RX/TX path until the selected secure handshake and encrypted record layer are implemented and verified. Physical tests on the Galaxy A8 and iPhone 17 are required before claiming bidirectional BLE support.

## Bidirectional sender/receiver requirement

The product requirement is bidirectional at the application layer: iPhone and Android must both be able to initiate authenticated requests, send permitted app data/events, receive responses and acknowledge delivery. The current BLE transport prototype is still asymmetric (Android GATT peripheral, iOS central), but this transport-role asymmetry must not constrain application message direction. Initial implementation can keep that BLE topology while supporting iPhone-initiated commands/data over the established connection.

The iPhone can act as an application-level Sender for permitted commands, acknowledgements, capability updates and app-owned data. This does not grant access to the iPhone's native Messages database or unrestricted carrier SMS sending through its own SIM; iOS does not provide those public APIs to third-party apps. Android remains the carrier-SMS sender through its SIM where Android permissions, roles and OEM behavior permit it. Bidirectional request/response and event/acknowledgement flows require offline acceptance tests in both directions.

## Security library decision

No Noise implementation is approved for production. Noise-Rust at pinned commit `ffb4de5b752c88256ea31c118c0c4af5269093fc` is the leading candidate for an isolated mobile build/vector/interoperability spike because its crypto adapter wraps X25519 private keys, DH outputs, cipher keys and hash outputs in `Sensitive` / `Zeroizing`; the spike also uses a SHA-256 adapter with `sha2` zeroization enabled. No independent audit was found, so this is not production approval. Snow 0.10.3 has a Trail of Bits assessment (10 findings; 1 medium, 1 low, 8 informational; 1Password reported 8 resolved and 2 informational remaining) and fixes for later 2026 advisories, but source review found raw private-key, cipher-key and chaining-key storage without explicit zeroization in the inspected default path. Keep Snow as a build baseline only unless a separately reviewed zeroization solution is proven. Android API 28 and iOS 15 builds, official vectors, cross-implementation interoperability, dependency audit, FFI review and key-lifecycle review are mandatory before any integration. The swift-noise/noise-java pair remains a fallback without independent audit evidence for the inspected implementations. Noise-C remains rejected for this project as a reference implementation with a broad conditional crypto build surface. Do not write a custom Noise handshake or custom cryptographic primitives.

## Platform targets

- Android Sender: Galaxy A8 2018, SM-A530F/DS, Android 9.
- Main iOS Receiver: iPhone 17, iOS 26.
- iOS 15 / iPhone 7 compatibility remains a build-and-device test target, not a verified support claim.
- Two-way call audio on Android 9 is not promised.
- iOS background BLE is subject to OS scheduling and is not guaranteed after force-quit.

## CI and release truth

CI has previously passed Kotlin/Swift codec tests and Android/iOS build jobs on earlier commits. Every new commit must be checked at its own exact SHA; older successful workflows do not certify a newer commit. Current artifacts, when generated, are engineering prototypes only—not an SMS/call relay and not a production release.

No merge, release or distribution is authorized by this status document. Physical testing on the target phones and an independent security review remain mandatory.
