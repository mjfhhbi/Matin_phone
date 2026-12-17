# Offline and privacy audit

## Audit result

**The pinned upstream build is not yet a strict offline build.** It contains local BLE and local-network paths, but also internet-dependent signaling, remote call wake-up, diagnostics, and service infrastructure. Do not distribute current upstream APKs as Matin Phone or describe them as fully offline.

## Evidence inspected

- Android Sender manifest requests `INTERNET` and `ACCESS_NETWORK_STATE`. The permission is also needed for local TCP sockets; its presence alone does not prove public internet traffic.
- Android Receiver manifest also requests `INTERNET`.
- Android Sender `VoipPush.kt` contains a fixed HTTPS endpoint (`ezcall-push.chbkn.dev/v1/ring`) and posts call wake-up requests.
- Android shared code contains `InternetRoutes`, `InternetLink`, and `RelayProof` paths for remote signaling/relay.
- Android shared `ConnectionCheck` contains remote diagnostic-upload behavior.
- iOS app declares `bluetooth-central` and `voip` background modes; its entitlements include `aps-environment` and production App Attest.
- Upstream service documentation describes APNs VoIP wake-up, remote signaling hubs, and TURN fallback.

## Required Matin Phone offline design

1. **BLE is the required baseline.** Pairing, identity exchange, capability negotiation, encrypted control, SMS sync, and call-state relay must work over authenticated local BLE.
2. **Local Wi-Fi is optional and local-only.** Use it only for payloads/audio that need more bandwidth. Validate that the peer is on the directly connected local subnet and never fall back to a public relay.
3. **No remote signaling or wake-up.** Remove/compile out remote relay clients, APNs/PushKit registration and wake-up, App Attest admission used only for internet links, cloud diagnostic uploads, and automatic endpoint discovery.
4. **Keep local networking possible.** Do not blindly remove Android's `INTERNET` permission: Android local TCP sockets also use it. Instead, reject non-local destinations in the offline network layer and test that public DNS/HTTPS/WebSocket/TURN endpoints are never contacted.
5. **No telemetry by default.** Logs stay on-device and redact message bodies, phone numbers, pairing secrets, contacts, and call identifiers. Any diagnostic report is an explicit local export, never an upload.
6. **Clear offline state.** If Bluetooth/local Wi-Fi is unavailable, show disconnected and retry locally. Never silently switch to internet.

## Automated source audit

Run from the repository root after cloning with submodules:

```bash
python3 scripts/test_offline_audit.py
python3 scripts/audit_offline.py --root vendor/EZcall
python3 scripts/audit_offline.py --root vendor/EZcall --strict
```

The report checks known upstream remote-push, signaling, relay-proof, diagnostic, APNs/PushKit, and App Attest source paths. The `--strict` mode is intended as a release gate. The scanner is conservative and incomplete by design; it does not replace dynamic network capture.

## Verification gates before calling it offline

- Static source scan finds no active public relay, push, analytics, telemetry, or remote diagnostic paths in the offline variant.
- Unit tests cover endpoint classification: intended loopback/private peer allowed; public IPv4/IPv6, DNS names, and public URLs rejected.
- Instrumented tests run with internet unavailable and still pair, sync SMS, and relay supported call events.
- Network capture confirms no public packets during pairing, SMS, or local call-control.
- CI builds the offline variant separately from any optional online experiment.
- Force-quit and background behavior is tested separately; offline BLE does not imply unlimited background execution on iOS.

## Current state

The submodule is pinned to upstream EZcall Sender 0.1.81 / Receiver 0.1.58. The static audit and unit tests are being added to CI. Strict-offline behavior is not implemented yet, and no packet-capture or physical-device verification has passed.
