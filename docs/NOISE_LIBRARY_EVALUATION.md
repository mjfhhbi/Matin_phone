# Noise library compatibility review

Status: research only. No third-party Noise implementation has been integrated into Matin Phone. Do not enable private data until a library passes the target-platform build, cross-platform test vectors, review and security release gates.

## Required target matrix

- Android Sender: Android 9 / API 28 on Samsung Galaxy A8.
- iOS Client: iOS 15 minimum, including the iPhone 7 compatibility target.
- One identical Noise protocol name and wire behavior on both platforms.
- Offline operation; no hosted service, account, runtime download or license payment.
- Immutable dependency pins, compatible licenses, official Noise test vectors and a reviewable transport API.

## Candidates

| Candidate | Positive evidence | Blocking issue / risk | Decision |
|---|---|---|---|
| `trancee/noise-protocol` | Shared Kotlin and Swift implementations, common JSON test vectors and MIT/Unlicense terms | Its own manifests declare iOS 16 minimum and Java 21 toolchain; this excludes iPhone 7/iOS 15 and the Android 9 runtime target. | Reject for current device matrix. |
| `swift-libp2p/swift-noise` + `rweather/noise-java` | Swift package declares iOS 13 minimum and MIT; Noise-Java is plain Java, MIT, with Java 8 source/target and fallback implementations for unsupported primitives. | Swift package uses Swift tools 6.0 and depends on swift-crypto 4.x. Its README explicitly calls the code a proof of concept and invites safer alternatives. Noise-Java describes itself as a reference implementation and its latest source push is from 2024. Separate state machines and APIs need cross-platform vector testing. Neither project claims a formal security audit. | Technically plausible compatibility spike, not production-approved. |
| `rweather/noise-c` | MIT-licensed C API exposes handshake state, transcript hash, split cipher states and authenticated encrypt/decrypt. Supports optional libsodium backend and has its own vector/unit-test suites. | README describes it as a reference implementation. Build is Autotools-based, not CMake/SwiftPM; its static library source list includes a large crypto and protocol tree. Android NDK/iOS static builds, libsodium packaging and mobile lifecycle integration are not verified. | Do not prefer until a minimal Android/iOS build proof exists. |
| `mcginty/snow` via Rust FFI | Pure-Rust Noise implementation; supports XX/IK and Apache-2.0 OR MIT licensing. | Crate warns it has not received a formal audit; Rust FFI/UniFFI, Android NDK and iOS integration add build complexity. | Backup candidate only. |

## Key findings

- iOS 15 compatibility is possible at the Swift package declaration level for swift-noise, but this is not proof of a successful iOS 15 device build.
- Noise-Java's Java 8 bytecode target is promising for Android 9, but Android API 28 behavior, provider availability, RNG quality and all cipher fallbacks still need device-target tests.
- Noise-C has the clearest low-level C API for transcript hash and split transport states, but its Autotools source composition makes it a non-trivial mobile integration. Do not assume it can be dropped into the current Android Gradle or Xcode projects.
- A library's MIT license and successful compilation do not constitute a security audit. The candidate projects inspected here do not provide evidence of an independent formal audit.
- Do not combine independent protocol code paths or introduce custom cryptographic glue merely to make integration convenient.

## Mandatory validation before choosing

1. Pin an immutable release or commit and record its license and transitive dependencies.
2. Build the exact dependency for Android API 28 and iOS 15; do not infer compatibility from desktop builds.
3. Run the official Noise test vectors on both targets and compare every handshake and transport output byte-for-byte.
4. Add a Kotlin-to-Swift interoperability test using deterministic test keys and a fixed `Noise_XX_25519_ChaChaPoly_SHA256` suite.
5. Verify transcript/SAS derivation, peer-key pinning, disconnect/reconnect, malformed packets, replay handling and per-client key isolation.
6. Review random number generation, zeroization, error paths, nonce handling and secure key storage.
7. Keep SMS, contacts, caller metadata and commands disabled until an independent security review and physical-device tests pass.

## Current decision

No candidate is approved for production. The next engineering task is a bounded compatibility spike: build swift-noise on the iOS 15 deployment target, compile Noise-Java into the Android app and run the same official XX test vectors in both CI jobs. In parallel, only investigate Noise-C if its full static-library build can be automated without maintaining a fragile hand-copied source list. Select the least risky implementation only after byte-for-byte cross-platform tests and review. No custom Noise handshake or hand-written cryptographic primitives are permitted.
