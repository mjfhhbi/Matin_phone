# Offline and privacy audit

## Audit result

**The pinned upstream build is not yet a strict offline build.** It contains local BLE and local-network paths, but it also contains internet-dependent signaling, remote call wake-up, diagnostics, and service infrastructure. Do not distribute the current upstream APKs as Matin Phone or describe them as fully offline.

## Evidence inspected

- Android Sender manifest requests `INTERNET` and `ACCESS_NETWORK_STATE`. The comment explicitly mentions loopback call audio and discovery of the Wireless debugging endpoint; the permission is also used by network features.
- Android Receiver manifest also requests `INTERNET`.
- Android Sender `VoipPush.kt` contains a fixed HTTPS endpoint (`ezcall-push.chbkn.dev/v1/ring`) and posts call wake-up requests.
- Android Sender `RelayService` has a separate network worker and network refresh/signaling flow, in addition to its BLE peripheral and local LAN SMS synchronization.
- iOS app declares `bluetooth-central` and `voip` background modes, and its entitlements include `aps-environment` and production App Attest.
- Upstream push-service documentation describes APNs VoIP wake-up. Relay-service documentation describes remote signaling hubs and TURN fallback.

## Required Matin Phone offline design

1. **BLE is the required baseline.** Pairing, identity exchange, capability negotiation, encrypted control, SMS sync, and call-state relay must operate over the authenticated local BLE connection.
2. **Local Wi-Fi is optional and local-only.** Use it only for payloads/audio that need more bandwidth. Validate that the peer address is on the directly connected local subnet and never fall back to a public relay.
3. **No remote signaling or wake-up.** Remove/compile out the remote relay clients, APNs/PushKit registration and wake-up, App Attest admission flow used only for internet links, cloud diagnostic uploads, and automatic endpoint discovery.
4. **Keep local networking possible.** Do not blindly remove Android's `INTERNET` permission: Android local TCP sockets also use this permission. Instead, make the offline build's network layer reject non-local destinations and add tests that prove no public DNS/HTTPS/WebSocket/TURN endpoint is contacted.
5. **No telemetry by default.** Logs stay on-device, redact message bodies, phone numbers, pairing secrets, contact details, and call identifiers. Any user-exported diagnostic report must be an explicit local export, not an upload.
6. **Clear offline state.** If Bluetooth/local Wi-Fi is unavailable, show disconnected and retry locally. Never silently switch to internet.

## Verification gates before calling it offline

- Static source scan finds no active public relay, push, analytics, telemetry, or remote diagnostic call sites in the offline variant.
- Unit tests cover endpoint classification: loopback/private peer allowed where intended; public IPv4/IPv6, DNS names, and public URLs rejected.
- Instrumented tests run with internet unavailable and still pair, sync SMS, and relay supported call events.
- Network capture confirms no public packets during pairing, SMS, or local call-control tests.
- CI builds the offline variant separately from any optional online experiment.
- Force-quit and background behavior is tested separately; offline BLE does not imply unlimited background execution on iOS.

## Current state

This audit is a source review, not an implementation claim. The pinned submodule is still upstream EZcall 0.1.79/0.1.56. The current GitHub Actions APKs are upstream debug builds. No strict-offline Matin Phone variant has yet been built or packet-capture tested.
