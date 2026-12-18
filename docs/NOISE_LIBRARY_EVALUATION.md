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
| `swift-libp2p/swift-noise` + `rweather/noise-java` | Swift package declares iOS 13 minimum and MIT; README documents XX/IK, channel binding and transport cipher states. Noise-Java is plain Java, MIT, with Java 8 source/target. | Swift package requires Swift tools 6.0 and depends on swift-crypto 4.x. Its README explicitly calls the code a proof of concept and invites safer alternatives. Noise-Java describes itself as a reference implementation; its last source push is 2024-03-28 and it has no claimed independent formal audit. Different state machines and APIs require full interoperability validation. | Reject as production pairing pending stronger implementation/audit evidence. Do not integrate merely because the platform declarations appear compatible. |
| `rweather/noise-c` | MIT-licensed C API exposes handshake state, transcript hash, split cipher states and authenticated encrypt/decrypt. Supports optional libsodium backend and has its own vector/unit-test suites. | README explicitly calls it a reference implementation. At inspected revision `cfe25410979a87391bb9ac8d4d4bef64e9f268c6`, the build is Autotools-based; `src/protocol/Makefile.am` selects a broad set of protocol, Curve448/Goldilocks, NewHope, AES, ChaCha, Poly1305, SHA-2, Ed25519 and backend sources through conditional branches. Android NDK/iOS static builds and backend packaging are unverified. | Reject as current production choice; source/build surface is broad and it is still a reference implementation. |
| `mcginty/snow` via Rust FFI | Pure-Rust Noise implementation; supports XX/IK and Apache-2.0 OR MIT licensing. | Crate warns it has not received a formal audit; Rust FFI/UniFFI, Android NDK and iOS integration add build complexity. | Backup candidate only. |

## Immutable source revisions inspected

The following revisions were inspected during the compatibility spike; these are research references, not approved dependencies:

- `swift-libp2p/swift-noise`: `0adfd28786322784860fb3c8f228591c6e8fd92f` (main).
  - `Package.swift` uses Swift tools 6.0, declares iOS 13, and resolves `swift-crypto` from 4.0.0.
  - Its README lists the XX pattern and official vector tests, but explicitly describes the implementation as a proof of concept.
  - The XX test source includes the requested `Noise_XX_25519_ChaChaPoly_SHA256` vector family. Presence of vectors is not an independent security audit.
- `rweather/noise-java`: `49377b6dfc6a1e75740bce2318118291a57c0d6e` (master).
  - `pom.xml` targets Java 8 and declares MIT licensing.
  - The project describes itself as a reference implementation. A Java 8 target alone does not establish Android API 28 provider, entropy, or device compatibility.
- The GitHub source metadata showed no formal independent security audit claim for either candidate.

## Key findings

- iOS 15 compatibility is possible at the Swift package declaration level for swift-noise, but this is not proof of a successful iOS 15 device build.
- The Swift tools 6.0 manifest is a toolchain requirement; the current iOS CI must be checked for its exact Xcode/Swift toolchain before attempting integration.
- Noise-Java's Java 8 bytecode target is promising for Android 9, but Android API 28 behavior, provider availability, RNG quality and all cipher fallbacks still need device-target tests.
- Noise-C was inspected at immutable revision `cfe25410979a87391bb9ac8d4d4bef64e9f268c6`. Its Autotools build recursively composes several libraries and conditionally selects crypto backends; the protocol archive also compiles multiple reference crypto implementations and ancillary algorithms. A handwritten reduced source list would create a high-risk fork of upstream build logic. Do not assume it can be dropped into the current Android Gradle or Xcode projects.
- A library's MIT license and successful compilation do not constitute a security audit. No candidate reviewed here is approved for production.
- Do not combine independent protocol code paths or introduce custom cryptographic glue merely to make integration convenient.

## Mandatory validation before choosing

1. Pin an immutable release or commit and record its license and transitive dependencies.
2. Build the exact dependency for Android API 28 and iOS 15; do not infer compatibility from desktop builds.
3. Run the official Noise test vectors on both targets and compare every handshake and transport output byte-for-byte.
4. Add a Kotlin-to-Swift interoperability test using deterministic test keys and a fixed `Noise_XX_25519_ChaChaPoly_SHA256` suite.
5. Verify transcript/SAS derivation, peer-key pinning, disconnect/reconnect, malformed packets, replay handling and per-client key isolation.
6. Review random number generation, zeroization, error paths, nonce handling and secure key storage.
7. Keep SMS, contacts, caller metadata and commands disabled until an independent security review and physical-device tests pass.

## Current decision and next gate

No candidate is approved for production. The swift-noise/noise-java pair has now been inspected at immutable source revisions; it is not safe to treat it as production-ready. In particular, swift-noise's own README calls it a proof of concept, and Noise-Java calls itself a reference implementation. Do not add either as a runtime dependency at this stage.

The Noise-C source/build review is complete enough to reject it for this project: it is explicitly a reference implementation and its build selects a wide, conditional set of crypto sources. A minimal manually curated mobile source list would be an unsafe maintenance fork; a full Autotools cross-build on both Apple and Android toolchains would add substantial build-system complexity without resolving the lack of independent audit evidence. Do not spend the next implementation cycle integrating it. Reconsider only a maintained implementation with credible independent review/audit evidence and reproducible target-platform builds. No custom Noise handshake or hand-written cryptographic primitives are permitted.
