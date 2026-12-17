# Offline and privacy audit

## Current result

**The pinned upstream source is not a strict-offline build. Do not distribute its APKs as Matin Phone or describe them as fully offline.**

The latest verified CI run [50154947199](https://github.com/mjfhhbi/Matin_phone/actions/runs/50154947199) completed the static scanner and scanner unit tests successfully, but the generated report contains **57 known remote-path matches**. A successful scanner job means the report was generated—not that the source passed strict-offline validation.

## Repository implementation constraint

The pinned `vendor/EZcall` directory is a Git submodule, not source files owned by this repository. Changes to `Matin_phone` documentation, CI, or the submodule pointer do not modify the upstream Android/iOS implementation. A maintained Matin Phone fork of EZcall is required before source-level offline changes can be committed and built. The submodule URL and pinned commit must then be switched to that fork, with the upstream license and notices preserved.

Until that fork exists and the remote paths are disabled in its actual source, this repository must not publish or describe any APK/IPA as the strict-offline Matin Phone release.

## Findings

The scan detected known remote paths in:
- Android VoIP push and remote call wake-up.
- Android internet signaling and WebSocket relay routes.
- Android relay attestation/proof.
- Android remote diagnostic upload.
- iOS internet WebSocket signaling.
- iOS PushKit route synchronization and remote wake-up.
- iOS VoIP background mode.
- iOS APNs and App Attest entitlements.

The scan is deliberately narrow. It can miss indirect networking, dynamically assembled endpoints, native libraries and dependencies. A count of matches is not a network capture.

## Offline design requirements

1. **BLE is the required baseline.** Pairing, identity exchange, capability negotiation, encrypted control, SMS sync and call-state relay must work over authenticated local BLE.
2. **Local Wi-Fi is optional and local-only.** Use it for higher-bandwidth payloads/audio only when needed. Validate the peer is on the directly connected local subnet; never fall back to a public relay.
3. **No remote signaling or wake-up.** Remove or compile out remote relay clients, APNs/PushKit registration and wake-up, App Attest admission used only for internet links, cloud diagnostic uploads and automatic endpoint discovery.
4. **Preserve local networking.** Do not blindly remove Android's `INTERNET` permission: local TCP sockets may require it. Enforce destination policy in the app network layer and test that public DNS/HTTPS/WebSocket/TURN endpoints are never contacted.
5. **No telemetry by default.** Logs stay on-device and redact message bodies, phone numbers, pairing secrets, contacts and call identifiers. Diagnostics must be local export, never automatic upload.
6. **No silent fallback.** If Bluetooth/local Wi-Fi is unavailable, show disconnected and retry locally.

## Required verification gates

- Static source audit finds no active public relay, push, analytics, telemetry, remote diagnostics or automatic update paths in the offline variant.
- Unit tests cover endpoint classification: intended loopback/private peer allowed; public IPv4/IPv6, DNS names and public URLs rejected.
- Instrumented tests pair and sync while internet is unavailable.
- Packet capture confirms no public packets during pairing, SMS sync or call-control.
- CI builds the offline variant separately and blocks release if any forbidden path remains.
- Force-quit/background behavior is tested separately; offline BLE does not imply unlimited iOS background execution.

## Current state

The submodule is pinned to upstream EZcall Sender 0.1.81 / Receiver 0.1.58. Local BLE and local-network transports exist, but remote internet paths remain in source. Strict-offline behavior has **not** been implemented. No packet-capture or physical-device verification has passed.
