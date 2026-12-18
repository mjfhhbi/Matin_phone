# Noise library compatibility review

Status: research only. No third-party Noise implementation has been integrated into Matin Phone. Do not enable private data until a library passes the target-platform build, cross-platform test vectors, review and security release gates.

## Required target matrix

- Android Sender: Android 9 / API 28 on Samsung Galaxy A8.
- iOS Client: iOS 15 minimum, including the iPhone 7 compatibility target.
- One identical Noise protocol name and wire behavior on both platforms.
- Offline operation; no hosted service, account, runtime download or license payment.
- Maintained source, compatible license, deterministic version pinning, official Noise test vectors and a reviewable transport API.

## Candidates

| Candidate | Positive evidence | Blocking issue / risk | Decision |
|---|---|---|---|
| `trancee/noise-protocol` | Shared Kotlin and Swift implementations, common JSON test vectors and MIT/Unlicense terms | Its own manifests declare iOS 16 minimum and Java 21 toolchain; this excludes iPhone 7/iOS 15 and the Android 9 runtime target. | Reject for current device matrix. |
| `swift-libp2p/swift-noise` + `rweather/noise-java` | Swift package declares iOS 13 support and MIT; Java library is pure Java and contains fallback X25519/ChaChaPoly implementations suitable for investigation on older Android runtimes. | Two separate implementations with different APIs; the Java project describes itself as a reference implementation. Cross-platform test-vector parity and Android 9 behavior must be independently proven. | Candidate pair for a test spike only; not approved. |
| `rweather/noise-c` with libsodium backend | Single C implementation for both platforms, MIT, optional libsodium backend, and a substantial project history. A shared C core could avoid two independent Noise state machines. | Project describes itself as a reference implementation. Mobile build integration, libsodium packaging, iOS 15/Android 9 compilation and security review are not yet verified. | Preferred shared-core spike, not approved for production. |
| `mcginty/snow` via Rust FFI | Widely used pure-Rust Noise implementation; current crate supports XX/IK and is available under Apache-2.0 OR MIT. | Crate explicitly warns it has not received a formal audit; Rust FFI/UniFFI, Android NDK and iOS integration add build complexity. | Backup candidate only. |

## Mandatory validation before choosing

1. Pin an immutable release or commit and record its license and transitive dependencies.
2. Build the exact dependency for Android API 28 and iOS 15; do not infer compatibility from desktop builds.
3. Run the official Noise test vectors on both targets and compare every handshake and transport output byte-for-byte.
4. Add a Kotlin-to-Swift interoperability test using deterministic test keys and a fixed `Noise_XX_25519_ChaChaPoly_SHA256` suite.
5. Verify transcript/SAS derivation, peer-key pinning, disconnect/reconnect, malformed packets, replay handling and per-client key isolation.
6. Review random number generation, zeroization, error paths, nonce handling and secure key storage.
7. Keep SMS, contacts, caller metadata and commands disabled until an independent security review and physical-device tests pass.

## Current decision

Do not integrate the first library that happens to compile. The shared C implementation with libsodium is the first architecture to prototype because it can provide one Noise state machine to Android and iOS, but it remains unapproved until the complete target matrix and official vectors pass. If it cannot be built and reviewed cleanly, compare the separate Swift/Java pair against the same tests. No custom Noise handshake or hand-written cryptographic primitives are permitted.
