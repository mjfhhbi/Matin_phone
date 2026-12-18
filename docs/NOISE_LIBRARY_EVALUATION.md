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
| `swift-libp2p/swift-noise` + `rweather/noise-java` | Swift package declares iOS 13 minimum and MIT; README documents XX/IK, channel binding and transport cipher states. Its latest inspected source includes tests for edge cases, nonce overflow and rekeying. Noise-Java is plain Java, MIT, with Java 8 source/target. | Swift package requires Swift tools 6.0 and depends on swift-crypto 4.x. The Swift repository has a small contributor/activity footprint and no independent audit evidence was found. Noise-Java describes itself as a reference implementation; its last source push is 2024-03-28 and it has no claimed independent formal audit. Different state machines and APIs require full interoperability validation. | Do not select as the first mobile integration candidate. Keep as a fallback only if a Snow-based shared Rust bridge fails target builds. |
| `blckngm/noise-rust` (`noise-protocol` + `noise-rust-crypto`) | Supports XX with X25519, ChaChaPoly and SHA-256; upstream repository includes Cacophony and Snow test-vector coverage. The crypto adapter wraps X25519 private keys, DH outputs, AEAD keys and hash outputs in `Sensitive` / `Zeroizing`; the isolated spike supplies a SHA-256 provider using `sha2 0.11.0` with its `zeroize` feature so the hasher state is also cleared on drop. | No independent audit evidence found. The protocol crate stores PSK slots as raw arrays, so this project must keep PSK patterns disabled; failed handshake reads invalidate the state and must terminate the session rather than retry. A custom hash adapter and FFI still require review. | Leading candidate for isolated Android/iOS build, vector and interop testing only; not production-approved. |
| `rweather/noise-c` | MIT-licensed C API exposes handshake state, transcript hash, split cipher states and authenticated encrypt/decrypt. Supports optional libsodium backend and has its own vector/unit-test suites. | README explicitly calls it a reference implementation. At inspected revision `cfe25410979a87391bb9ac8d4d4bef64e9f268c6`, the build is Autotools-based; `src/protocol/Makefile.am` selects a broad set of protocol, Curve448/Goldilocks, NewHope, AES, ChaCha, Poly1305, SHA-2, Ed25519 and backend sources through conditional branches. Android NDK/iOS static builds and backend packaging are unverified. | Reject as current production choice; source/build surface is broad and it is still a reference implementation. |
| `mcginty/snow` via Rust FFI | Pure-Rust implementation, active release line, Apache-2.0 OR MIT. Trail of Bits performed an independent assessment (four engineer-weeks; 10 findings: 1 medium, 1 low, 8 informational). 1Password reports 8/10 findings resolved, including the medium nonce-handling flaw and invalid-PSK panic; two informational findings remained. | Audit is from 2024 and does not certify later revisions. Public advisories disclosed Dec 2026: the handshake rollback issue is fixed in 0.10.2; two low-severity correctness issues are addressed in 0.10.3. Current 0.10.3 requires Rust 1.87 / edition 2024. Source review of the default resolver and protocol state found private keys, DH state, cipher keys and chaining-key material stored in raw arrays/Vecs without explicit zeroization on drop. Host and iOS builds passed in the isolated spike; Android build remains in progress. | Keep only as a cross-platform build baseline. Do not select for private-data transport unless a separately reviewed zeroization solution is proven. |

## Snow audit and current advisory review

- Trail of Bits' public assessment was conducted for AgileBits/1Password in March 2024 and published in June 2026. 1Password describes four engineer-weeks of manual review and automated testing, with 10 findings: one medium, one low and eight informational. It reports eight resolved, including the nonce-handling issue and invalid-PSK panic; two informational findings remained at publication. This is meaningful independent evidence, but it is not a blanket certification of all later Snow versions or of Matin Phone's integration. The current Snow `main` README links the assessment and removed the old disclaimer; the immutable `v0.10.3` tag's README still says it has not received a formal audit, despite the Trail of Bits assessment having been publicly released in June 2026; the current main-branch README later removed the disclaimer and links the report. We therefore treat the audit as evidence for the reviewed code/revision and require an independent review of the exact dependency and bridge used here.
- Snow's GitHub security index lists a moderate handshake rollback advisory (GHSA-hxgq-9wwm-g797) and two low-severity advisories (GHSA-5396-6p4r-5hxg, GHSA-wgf2-rcv2-vhhr), all published Dec 1, 2026. The release notes for 0.10.3 state that it follows 0.10.2 to fix two additional low-severity correctness issues. Pinning 0.10.3 is therefore the minimum version for this spike; do not use older versions. The moderate rollback issue was fixed in 0.10.2.
- Inspected `Cargo.toml` for Snow 0.10.3: edition 2024 and `rust-version = 1.87`. Its pure-Rust design is a plausible single implementation for both platforms, but Rust target builds and FFI are not yet verified.
- Proposed spike boundary: isolated Rust `staticlib`/C ABI wrapper only; no BLE callbacks, telephony permissions, keychain/keystore integration or private data. Build for Android API 28 and iOS 15, run official Noise vectors, then test deterministic Kotlin/Swift interoperability. Treat any FFI wrapper as security-sensitive code requiring panic containment, strict buffer validation, ownership rules and zeroization review.

## Secret-memory review

- Snow 0.10.3's inspected default resolver stores the X25519 private key as a raw byte array; the inspected symmetric/cipher state also retains chain/cipher key material in ordinary arrays. No explicit zeroization-on-drop path was found for those fields. This is independent of the Trail of Bits assessment and blocks direct production use until addressed and reviewed.
- Noise-Rust's `noise-rust-crypto` adapter uses `Sensitive` backed by `Zeroizing` for X25519 keys, DH outputs, cipher keys and hash outputs. The local spike uses a custom SHA-256 adapter whose output is `Sensitive<[u8; 32]>` and whose `sha2` state uses the `zeroize` feature. The protocol crate's PSK queue is ordinary memory; Matin Phone's XX profile must not populate PSKs.
- These are source-level findings, not proof of complete zeroization. Compiler temporaries, dependency internals, panic paths and the eventual FFI boundary still need an independent review.

## Immutable source revisions inspected

The following revisions were inspected during the compatibility spike; these are research references, not approved dependencies:

- `swift-libp2p/swift-noise`: `0adfd28786322784860fb3c8f228591c6e8fd92f` (main as inspected 2026-12-18).
  - `Package.swift` uses Swift tools 6.0, declares iOS 13, and resolves `swift-crypto` from 4.0.0.
  - Its README lists the XX pattern and official vector tests. It does not contain the proof-of-concept warning; that warning belongs to the separate `swift-libp2p-noise` integration package. The standalone Swift library still has a small repository footprint and no independent audit evidence was found.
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
- A permissive license and successful compilation do not constitute a security audit. Snow has credible independent audit evidence, but the audit predates the current release and leaves two informational findings; the latest advisories must also be tracked.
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

Noise-Rust is now the leading candidate for a bounded, isolated mobile build/vector/interop spike because its crypto adapter provides stronger explicit secret-memory clearing for the key types and hash outputs used by the XX profile. This is not production approval: no independent audit was found, and the custom SHA-256 adapter and FFI boundary require review. Snow 0.10.3 remains useful as a build baseline and has Trail of Bits assessment evidence, but its inspected default resolver/state does not explicitly zeroize raw private-key, cipher-key and chaining-key buffers. Do not enable private data or wire either library into BLE until Android API 28 and iOS 15 builds, official vectors, cross-implementation interoperability, dependency audit and FFI/key-lifecycle security review pass. The Swift-only/noise-java pair remains a fallback.

The Noise-C source/build review is complete enough to reject it for this project: it is explicitly a reference implementation and its build selects a wide, conditional set of crypto sources. A minimal manually curated mobile source list would be an unsafe maintenance fork; a full Autotools cross-build on both Apple and Android toolchains would add substantial build-system complexity without resolving the lack of independent audit evidence. Do not spend the next implementation cycle integrating it. Reconsider only a maintained implementation with credible independent review/audit evidence and reproducible target-platform builds. No custom Noise handshake or hand-written cryptographic primitives are permitted.


## Follow-up dependency audit: Noise-Rust spike (2026-12-18)

The isolated Noise-Rust spike reached successful test and target-build steps on commit `43ea6ed46a10a8a5bc5b884462b7329726d2f37e`: the XX handshake/transport smoke tests passed, and static libraries were produced for Android arm64/API 28 and iOS arm64/iOS 15. This is limited build evidence, not production approval.

The same workflow's dependency audit failed. `cargo audit` reported `RUSTSEC-2026-0620` for `curve25519-dalek 4.1.3`, titled “Scalar Multiplication Arithmetic Bug in AVX-512 Backend”, published 2026-11-29; the advisory lists `>=5.1.0` as patched. The advisory's own scope is narrower than the crate-level report: the arithmetic flaw is confined to the AVX-512 backend on x86_64; serial, Fiat and AVX2 are unaffected, and the advisory explicitly says X-only multiplication used by x25519-dalek is unaffected. For curve25519-dalek 4.0.0–4.1.3, the affected AVX-512 backend requires a nightly compiler and an AVX-512-capable CPU. This spike uses only the upstream X25519 primitive, stable Rust, and aarch64 Android/iOS targets. Thus the reported AVX-512 path is not compiled or executable in the tested product target builds. The raw cargo-audit result remains visible and failing because it does not model this target/call-path scope; it is not suppressed or blanket-ignored. This is a target-scoped non-applicability assessment, not a patched dependency or blanket clearance for x86_64/nightly builds.

The isolated research branch `spike/noise-rust-zeroize-mobile-build` now commits the exact generated `Cargo.lock` and runs all target builds with `--locked`. The audit result remains a documented target-specific exception requiring re-review whenever the crypto profile, compiler channel, target architecture or upstream dependency versions change. Do not force a major-version override solely to silence a generic audit result; preserve the exact X25519-only, stable-toolchain, ARM64 constraints and verify them in CI.

Decision: Noise-Rust remains an isolated research candidate only. Despite successful Android/iOS archive builds and protocol smoke tests, the dependency audit failure and lack of an independent audit for this exact implementation prevent production selection. No private payloads may be enabled.
