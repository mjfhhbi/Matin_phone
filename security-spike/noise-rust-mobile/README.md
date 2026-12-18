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
