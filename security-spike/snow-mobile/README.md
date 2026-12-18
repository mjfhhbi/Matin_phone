# Snow 0.10.3 mobile compatibility spike

This directory is an isolated engineering experiment. It is not linked to the Android Sender or iOS Client, does not handle BLE callbacks, and must not carry SMS, contacts, caller metadata, call state, or user commands.

## Scope

- Pin the Noise implementation to exactly `snow = 0.10.3`.
- Build a Rust static library for Android arm64 (API 28) and iOS arm64 (iOS 15 deployment target).
- Run a host-side `Noise_XX_25519_ChaChaPoly_SHA256` handshake and bidirectional encrypted-transport smoke test.
- Export one version-only C ABI symbol to prove the static library can expose a C-callable symbol. No cryptographic state or secret crosses this boundary yet.

## What this does not prove

A successful build or smoke test is not a security approval. This spike does not test the actual Samsung Galaxy A8, iPhone 17, iPhone 7, BLE MTU/fragmentation, keychain/keystore persistence, transcript/SAS confirmation, peer pinning, FFI memory ownership, panic containment for a future FFI, zeroization, offline packet capture, or interoperability with a Swift/Kotlin wrapper.

The exact dependency graph is generated once per workflow and shared across the host, Android, and iOS jobs. The generated lockfile is retained as a CI artifact for review; it is not a production dependency lock until it is reviewed and committed deliberately.

## Local commands

```sh
cargo generate-lockfile --manifest-path security-spike/snow-mobile/Cargo.toml
cargo test --locked --manifest-path security-spike/snow-mobile/Cargo.toml
cargo build --locked --release --manifest-path security-spike/snow-mobile/Cargo.toml --target aarch64-linux-android
cargo build --locked --release --manifest-path security-spike/snow-mobile/Cargo.toml --target aarch64-apple-ios
```
