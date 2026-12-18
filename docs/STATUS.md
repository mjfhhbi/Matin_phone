# Project status

## Current independent implementation

The product work is on branch `rewrite/independent-native-core`, proposed through [PR #2](https://github.com/mjfhhbi/Matin_phone/pull/2). The PR remains a draft and is not merged. The default `main` branch has not been changed by this work.

### Implemented in the independent tree

- Kotlin and Swift MPHN v1 frame codecs with a shared golden vector and malformed-frame tests.
- Kotlin and Swift GATT stream reassemblers with tests for arbitrary two-part splits, multiple frames per chunk, incomplete buffering, malformed headers, oversized lengths and reset.
- Android GATT service now exposes a version READ characteristic, RX WRITE/WRITE_WITHOUT_RESPONSE characteristic, TX NOTIFY characteristic and CCCD.
- Android validates RX writes, reassembles MPHN frames, rejects malformed streams and discards unauthenticated frame payloads.
- Android sends a fixed, non-sensitive MPHN diagnostic ping after the iPhone subscribes to TX notifications.
- iOS discovers RX/TX/version characteristics, subscribes to TX notifications, reassembles incoming MPHN frames, and writes a fixed diagnostic ping to Android using write-with-response and platform-sized chunks.
- iOS links the shared `ios-core` Swift package rather than maintaining a second frame codec.
- The Android Sender app compiles the shared `android-core` Kotlin sources.
- Android still enforces a one-client-at-a-time prototype policy.
- Kotlin and Swift fail-closed pairing authorization state machines and their matching tests.
- CI workflows for protocol tests and Android/iOS builds.

### BLE transport status

The GATT RX/TX plumbing is now connected at source level in both apps. The iPhone can send a fixed diagnostic frame through RX; Android parses and discards it. Android emits a fixed diagnostic frame through TX; iPhone parses and discards it. This verifies intended data direction in the code path, but it is not yet a verified end-to-end physical BLE exchange.

The diagnostic frames contain no SMS, contacts, caller IDs, call state or other private information. No arbitrary app payload is accepted for processing. The transport is not encrypted or authenticated. Do not send private information over it.

### BLE lifecycle hardening

- iOS has an explicit disconnect action and local alert for unexpected link loss.
- Unknown protocol versions and malformed version responses are rejected.
- Connection failure/disconnect clears stale transport state.
- iOS CoreBluetooth state restoration and the `bluetooth-central` background mode are enabled.
- Restored connections rediscover the service and revalidate the protocol version.
- Background BLE delivery remains controlled by iOS and is not guaranteed after force-quit or if notifications are disabled.

### Not implemented

- No production Noise handshake or encrypted transport.
- No cryptographic SAS derivation or verification.
- No protected identity storage, peer pinning or persistent paired-device list.
- No SMS, contacts, caller metadata, call state, call control or call audio transfer.
- No multi-iPhone concurrent BLE support.
- No physical-device test or packet-capture evidence.
- No MTU negotiation-based chunk sizing on Android TX, notification pacing, partial-frame timeout or production back-pressure.
- No authenticated request/response, application acknowledgements, replay protection or durable delivery semantics.

The pairing state machine is only deterministic authorization logic. It is not a security boundary until a reviewed Noise adapter is integrated and its callbacks are connected exclusively to verified handshake results and authenticated peer confirmations.

## Bidirectional sender/receiver requirement

The product requirement is bidirectional at the application layer. The current GATT transport topology remains Android peripheral/server and iOS central/client, but the iPhone now has a diagnostic RX write path and Android has a TX notification path. This does not yet enable SMS or private application data.

The iPhone can eventually act as an application-level Sender for permitted commands, acknowledgements, capability updates and app-owned data. This does not grant access to the iPhone's native Messages database or unrestricted carrier SMS sending through its own SIM; iOS does not provide those public APIs to third-party apps. Android remains the carrier-SMS sender through its SIM where Android permissions, roles and OEM behavior permit it.

## Android 9 transport decision

The Galaxy A8 runs Android 9/API 28, so the baseline remains GATT. The transport uses Matin Phone-owned UUIDs and does not depend on Tether source or runtime code. See [Bidirectional BLE transport design](BIDIRECTIONAL_TRANSPORT_DESIGN.md).

## Security library decision

No Noise implementation is approved for production. Noise-Rust at pinned commit `ffb4de5b752c88256ea31c118c0c4af5269093fc` remains research-only. Its isolated spike passed XX smoke tests and Android API 28/iOS 15 static-library builds. `cargo audit` reports `RUSTSEC-2026-0620` for `curve25519-dalek 4.1.3`, but the advisory is specifically limited to the AVX-512 backend on x86_64 and explicitly excludes X-only multiplication used by x25519-dalek. The spike uses only X25519, stable Rust and ARM64 Android/iOS targets, so this code path is not compiled or executable in the tested target builds. The raw audit warning remains visible (not suppressed); this is a target-scoped non-applicability assessment, not a patched dependency or blanket clearance. The isolated spike branch now commits its Cargo.lock and uses `--locked`. Reassess if target, compiler, crypto profile or dependency changes. No independent audit was found, so this is not production approval. Snow 0.10.3 has a Trail of Bits assessment (10 findings; 1 medium, 1 low, 8 informational; 1Password reported 8 resolved and 2 informational remaining) and fixes for later 2026 advisories, but source review found raw private-key, cipher-key and chaining-key storage without explicit zeroization in the inspected default path. Keep Snow as a build baseline only unless a separately reviewed zeroization solution is proven. Android API 28 and iOS 15 builds, official vectors, cross-implementation interoperability, dependency audit, FFI review and key-lifecycle review are mandatory before any integration. The swift-noise/noise-java pair remains a fallback without independent audit evidence for the inspected implementations. Noise-C remains rejected for this project as a reference implementation with a broad conditional crypto build surface. Do not write a custom Noise handshake or custom cryptographic primitives.

## Platform targets

- Android Sender: Galaxy A8 2018, SM-A530F/DS, Android 9.
- Main iOS Receiver: iPhone 17, iOS 26.
- iOS 15 / iPhone 7 compatibility remains a build-and-device test target, not a verified support claim.
- Two-way call audio on Android 9 is not promised.
- iOS background BLE is subject to OS scheduling and is not guaranteed after force-quit.

## CI and release truth

On exact branch HEAD `2a0cefad9fd10aff44ea8037c09b7dad019a6439`, all three current workflows completed successfully: Kotlin and Swift protocol tests, Android Sender build, and iOS Client simulator build. These results certify this exact source revision only; they do not prove physical BLE interoperability or product functionality.

Any CI artifacts are engineering prototypes only—not an SMS/call relay and not a production release. The diagnostic BLE code has not been tested on the physical Galaxy A8 and iPhone 17, and no packet-capture evidence exists.

No merge, release or distribution is authorized by this status document. Physical testing on the target phones and an independent security review remain mandatory.
