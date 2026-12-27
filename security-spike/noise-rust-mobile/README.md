# Noise-Rust mobile compatibility spike

This is an isolated engineering experiment. It is not connected to the Android Sender or iOS Client and must not carry SMS, contacts, caller metadata, call state, or user commands.

## Pinned implementation

- Noise state machine and crypto adapters: `blckngm/noise-rust` at commit `ffb4de5b752c88256ea31c118c0c4af5269093fc`.
- Pattern and suite: `Noise_XX_25519_ChaChaPoly_SHA256`.
- `noise-rust-crypto` wraps X25519 private keys, DH outputs, cipher keys and hash outputs in its `Sensitive` / `Zeroizing` types.
- The spike supplies its own SHA-256 provider using `sha2 0.11.0` with the `zeroize` feature, so Noise chaining-key/hash outputs and the hasher state are also cleared on drop.
- XX does not use PSKs; the protocol crate's separate PSK queue is therefore not populated.
- The upstream project reports successful Cacophony and Snow test-vector verification. This local test checks a three-message XX handshake, transcript agreement, remote static-key agreement, bidirectional transport, and that a rejected tampered transport message does not advance the receive nonce.

## What this does not prove

The Noise-Rust implementation has no independent security audit found in this review. A passing build and smoke test do not certify the protocol implementation, the RustCrypto dependency graph, the custom SHA-256 adapter, FFI memory ownership, keychain/keystore integration, SAS design, peer pinning, BLE fragmentation, actual Samsung/iPhone devices, or offline packet-capture behavior.

The FFI export is a version-only symbol; no cryptographic state or secret crosses the C boundary. Do not integrate private-data transport before a separate FFI/security review and physical-device tests.

## Local commands

```sh
cargo generate-lockfile --manifest-path security-spike/noise-rust-mobile/Cargo.toml
cargo test --locked --manifest-path security-spike/noise-rust-mobile/Cargo.toml
cargo build --locked --release --manifest-path security-spike/noise-rust-mobile/Cargo.toml --target aarch64-linux-android
cargo build --locked --release --manifest-path security-spike/noise-rust-mobile/Cargo.toml --target aarch64-apple-ios
```


## Dependency advisory triage (2026-12-19)

The committed `Cargo.lock` pins the exact dependency graph used by the spike. The first `cargo audit` run reported `RUSTSEC-2026-0620` for `curve25519-dalek 4.1.3`. The advisory's own scope is narrower than the crate-level report: the incorrect arithmetic is in the AVX-512 backend on x86_64; it does not affect the serial, Fiat, or AVX2 backends, and explicitly states that X-only multiplication used by `x25519-dalek` is unaffected. For versions 4.0.0–4.1.3, the advisory says the affected AVX-512 backend requires a nightly compiler and an AVX-512-capable CPU.

This spike uses the upstream `noise-rust-crypto::X25519` implementation only, not Edwards/Ristretto scalar multiplication. Its CI uses the stable Rust toolchain. The Android product target is `aarch64-linux-android` (API 28); the iOS target is `aarch64-apple-ios` (iOS 15). Therefore the reported AVX-512 path is not compiled or executable in the tested product target builds. The host smoke-test job is also pinned to stable Rust, so the nightly-only backend is not selected there.

The raw `cargo audit` command still reports the advisory because it evaluates the crate/version without understanding the exact target architecture, compiler channel, or X25519-only call path. The CI audit job intentionally remains visible and failing rather than hiding or blanket-ignoring the advisory. Treat this as a documented, target-scoped non-applicability assessment—not as a patched dependency and not as a general clearance for x86_64/nightly builds. Reassess if the crypto profile, compiler channel, target architecture, or upstream dependency versions change.

The lockfile is now committed and all spike builds use `--locked`; dependency resolution can no longer silently drift between CI jobs. This still does not replace an independent security audit of Noise-Rust, its adapter, the SHA-256 provider, or the FFI boundary.


## Source-level security review (2026-12-20)

A manual read of the pinned upstream sources found additional zeroization blockers that are not covered by the smoke tests:

- In `noise-protocol/src/traits.rs`, the default `Hash::hmac_many` creates `ipad` and `opad` block buffers derived from the HMAC key and does not explicitly zeroize those buffers before return.
- The default `Cipher::rekey` creates a 48-byte stack buffer named `k1`; the upstream source itself marks this with `XXX: k1 is not zeroed.`
- The exact locked `chacha20poly1305 0.10.1` source has an unconditional `Drop` implementation that zeroizes its stored 32-byte key. The temporary AEAD object constructed by `ChaCha20Poly1305::new` therefore does have key-erasure behavior on drop; this item is not a blocker for the pinned version. The local adapter retains a direct dependency pin so its exact implementation remains visible and reviewable.
- The upstream handshake and cipher-state types implement `Clone`, which can create additional copies of sensitive state. Production code must avoid cloning these states and must explicitly bound ownership and drop order.

The first two findings are concrete source-level gaps in the pinned protocol crate. Wrapping X25519 keys, DH outputs, hash outputs, and stored cipher keys in `Sensitive` does not resolve these temporary-buffer gaps. Do not integrate this dependency into the product or carry private user data with it until the gaps are fixed in a reviewed maintained fork (or an alternative implementation is selected), tests verify zeroization-sensitive paths, and an independent cryptographic review is completed. The passing Android/iOS builds establish compilation compatibility only, not key-erasure security.


## Follow-up adapter hardening (2026-12-20)

The isolated adapter now overrides Noise's default HMAC/HKDF helpers so HMAC ipad/opad buffers use `Zeroizing`, HKDF intermediate outputs use the `Sensitive` wrapper, and the Noise cipher adapter overrides `rekey` so its 48-byte temporary buffer is zeroized. It also uses the pinned RustCrypto ChaCha20-Poly1305 implementation directly; the locked 0.10.1 source confirms its cipher object's `Drop` zeroizes the stored key. These changes are experimental until the latest commit passes host tests and both mobile target builds, and still require independent review.


## Latest validation snapshot

Commit `b550597c9df6586c872560c3ebb722dedfad1cd3` (workflow run `50678717668`):

- Host protocol and adapter tests: **passed**.
- Official Cacophony Noise_XX_25519_ChaChaPoly_SHA256 vector test: included in the passing host test job.
- Android arm64 / API 28 static-library build: **passed**.
- iOS arm64 / iOS 15 static-library build: **passed**.
- Raw `cargo audit`: **failed**, reporting `RUSTSEC-2026-0620` for `curve25519-dalek 4.1.3`. The target-scoped AVX-512 non-applicability assessment remains documented above; the audit is intentionally not suppressed.

The SHA-256 backend source at the pinned `sha2 0.11.0` tag was also inspected: its SHA-256 core implements `Drop` and zeroizes the internal chaining state and block count when the `zeroize` feature is enabled. This supports the selected hasher-state cleanup claim, but does not prove every transient buffer or compiler-generated copy is erased.

**FFI status:** this spike currently exports only an ABI-version probe. It does not yet expose a reviewed C ABI for handshake/session creation, message processing, transport encryption/decryption, cancellation, or destruction. Therefore the static-library build is a compile-compatibility result only; there is no mobile-callable cryptographic session API and no Android/iOS application integration.

**Decision:** keep this isolated. Do not merge it into the product branch, use it for customer/SMS content, or describe it as production-ready. Remaining work includes a reviewed ownership-safe FFI, memory-lifecycle tests, interoperability tests against an independent implementation, complete dependency review, and independent cryptographic review.


## Additional API and secret-lifetime review (2026-12-20)

A follow-up inspection of the pinned upstream source and the exact locked feature graph found further constraints for any future FFI/session wrapper:

- The selected `use-x25519` feature enables `x25519-dalek/static_secrets`, `x25519-dalek/zeroize`, and `getrandom`. The locked graph resolves `x25519-dalek 2.0.1`; the `StaticSecret` temporaries constructed by the upstream `X25519::pubkey` and `X25519::dh` implementations therefore use the crate's zeroization-enabled static-secret type. This is positive source/configuration evidence, not proof against compiler-created copies or all platform memory behavior.
- The protocol API exposes `Clone` implementations for `HandshakeState` and `CipherState`. `HandshakeState::clone` copies local static/ephemeral private keys, symmetric state and PSK storage; `CipherState::clone` copies the cipher key and nonce. A production wrapper must not expose or invoke these clone paths.
- Convenience APIs such as `read_message_vec` return plaintext in an ordinary `Vec<u8>`. The current vector tests use this convenience API, but a production boundary must not allow decrypted SMS or other private payloads to remain in ordinary heap allocations. Use bounded caller-owned buffers with explicit zeroizing ownership, and ensure error paths clear partially decrypted output.
- The upstream state-machine methods document panic conditions for invalid sequencing, buffer sizing and nonce exhaustion. A C ABI must validate all lengths and state transitions before calling them, catch no unwinding across FFI, and convert every failure into stable error codes. The present spike has no such wrapper.

These observations add constraints; they do not resolve the earlier zeroization blockers or justify implementing an FFI yet. Keep the spike isolated pending a maintained/reviewed protocol implementation, a bounded zeroizing session API, negative/error-path tests, independent interoperability, complete dependency review and independent cryptographic review.


## Updated dependency and validation decision (2026-12-21)

**This section supersedes the earlier snapshot above where it describes the X25519 dependency, RustSec result, and lockfile status.**

- The spike no longer depends on the upstream `noise-rust-crypto` X25519 provider. It now implements a local `SecureX25519` provider against `x25519-dalek 3.0.0`, with `static_secrets`, `getrandom`, and `zeroize` enabled. The resolved graph uses `curve25519-dalek 5.1.0`, which includes the fix for the AVX-512 issue reported in `RUSTSEC-2026-0620`.
- The current lockfile is committed and pins the new graph (39 packages). CI uses `--locked` for host tests, dependency audit, Android and iOS builds. The resolved lockfile is also uploaded as a short-lived CI artifact for review.
- The previous audit failure was caused by the old `x25519-dalek 2.0.1` -> `curve25519-dalek 4.1.3` dependency chain. That chain has been removed from the spike. On the current 39-package graph, raw `cargo audit` completed successfully; no advisory was reported.
- The local X25519 provider wraps persistent keys and shared-secret output in `Sensitive`/ `Zeroizing`, uses `StaticSecret` with its zeroize feature, and explicitly zeroizes transient copied key/shared-secret byte arrays after constructing the zeroizing secret objects. This is source-level mitigation, not a proof that compiler-generated copies or all platform memory are erased.
- The existing Noise HMAC/HKDF and rekey overrides remain in place. The upstream protocol crate's cloneability and ordinary-Vec plaintext convenience APIs remain unresolved constraints. The tests still use Vec-returning helpers; a production session boundary must instead use bounded caller-owned buffers with explicit zeroizing ownership and error-path clearing.

Latest source commit containing the explicit transient-byte cleanup: `9ae195082bf633ed9b093ce7689a0d011bdbc8f1`. Workflow/tooling updates and the committed lockfile follow on the same isolated research branch. On the subsequent CI run, host tests and raw RustSec audit passed; Android and iOS target jobs are being re-run against the committed lockfile. Do not treat this as production approval: the C ABI still exposes only the ABI-version probe, no app session lifecycle exists, and independent cryptographic review/interoperability and memory-lifecycle testing remain mandatory.

**Decision remains unchanged:** keep this spike isolated; do not merge it into the product branch or use it for real SMS/customer content.


## Bounded Rust-only session facade (2026-12-21)

The isolated spike now contains `src/session.rs`, a non-FFI, single-owner Rust facade for the Noise XX handshake and transport phase. It uses caller-owned bounded buffers (64 KiB maximum plaintext), does not expose the upstream Vec-returning plaintext helpers, rejects wrong-phase/wrong-turn/oversized operations, clears caller output buffers on handshake-read and transport-decrypt errors, and drops session state on handshake failure or idempotent cancellation. Transport authentication failures clear output and do not advance the receive nonce.

The facade is deliberately not exported through the C ABI. Its state-machine safety depends on validating all sequencing and lengths before calling the pinned upstream methods, which have documented panic conditions. The session tests cover a full three-message handshake, bidirectional transport, too-small buffers, tampered transport authentication and retry behavior, malformed handshake fail-closed behavior, and repeated cancellation.

The mobile build jobs now consume the committed lockfile directly with `--locked`; they no longer regenerate dependency resolution independently. A successful host test run and target builds remain required before treating this facade as validated. This is still an engineering spike only: no app integration, no device interoperability, no production cryptographic approval, and no reviewed C ABI.


## Current bounded-session validation (2026-12-21)

The bounded Rust-only facade now accepts larger caller-owned output buffers while passing only the exact protocol-sized slice into Noise. The initial implementation incorrectly required exact caller-buffer lengths; the corrected implementation retains bounded writes and zeroes the caller's full output buffer before writing. The latest workflow run for commit `94688cdcb2b32523d9855949831361f669a5845f` passed all 10 host tests, the raw RustSec audit, and both Android arm64/API 28 and iOS arm64/iOS 15 static-library builds.

The iOS workflow is being tightened to consume the committed lockfile directly with `--locked`, matching the other jobs. Additional lifecycle/retry/rekey tests are being added. These results remain CI-only; they do not establish device interoperability, a production FFI, or cryptographic approval.


## X25519 contributory-key check (2026-12-21)

The local DH adapter now checks `SharedSecret::was_contributory()` and returns a DH error for non-contributory peer public keys before copying or mixing the shared secret into Noise. This prevents a low-order/all-zero X25519 result from silently entering the handshake. A negative test uses an all-zero peer public key. The API is provided by the pinned `x25519-dalek 3.0.0` SharedSecret type; CI must pass on the exact commit before treating the regression test as validated.


## Experimental bounded session facade and C ABI (2026-12-21)

A Rust-only `NoiseSession` facade owns either one XX handshake state or the
resulting send/receive transport states. It is intentionally non-Clone and
accepts caller-owned bounded buffers instead of returning plaintext or
ciphertext `Vec` values. It has explicit cancel/drop behavior, exact output
length reporting, and clears output buffers on authentication and operation
errors.

An experimental C ABI is now provided in `src/ffi.rs`, with declarations in
`include/matin_noise_spike.h`. It exposes create, cancel, destroy, handshake
read/write, and transport encrypt/decrypt. It uses opaque handles, requires
serialized calls per handle, requires destroy exactly once, catches Rust
unwinding at the ABI boundary, and clears caller output buffers on failed
operations. Null pointer and length combinations are checked before slice
construction. The ABI does not make arbitrary invalid pointers or use-after-free
safe; the C caller must obey the header contract.

The C ABI is still an experiment. It has not been reviewed by an independent
FFI/security reviewer, has not been exercised from Swift/Kotlin, and is not
wired into either mobile app. It does not establish production readiness,
memory-erasure guarantees for all compiler/runtime copies, or cryptographic
approval. CI on the exact commit is required before treating it as build/test
validated.
