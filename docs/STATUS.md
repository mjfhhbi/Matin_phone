# Project status

## Source integration
- [x] Matin Phone repository initialized.
- [x] EZcall source pinned to current release `android-0.1.81-0.1.58` (commit `ec57261d825beb30eb2aeb9e9cf207056506c8f6`).
- [x] Release metadata and official APK SHA-256 values recorded in [UPSTREAM.md](../UPSTREAM.md).
- [x] Target-device constraints documented.
- [x] Previous pinned release (0.1.79/0.1.56) Android Sender and Receiver debug APKs built; Android unit tests passed.
- [x] Current 0.1.81/0.1.58 Android Sender and Receiver debug APKs built; Android unit tests passed in run [50146968938](https://github.com/mjfhhbi/Matin_phone/actions/runs/50146968938).
- [ ] iOS simulator build and protocol checks (macOS runner was queued at last poll).
- [ ] iOS 15 compatibility probe; current release baseline remains iOS 16.
- [ ] Rebrand package/application identifiers for Matin Phone.
- [ ] Remove or hard-disable internet relay, remote signaling, telemetry upload, and APNs/PushKit wake-up in offline variant.
- [ ] Implement Matin Phone-specific settings and UI.
- [ ] Produce a signed iOS device build (requires Apple signing/provisioning).
- [x] Document legacy iPhone 5/6 OS, architecture, App Store, and toolchain limitations.
- [x] Define measurable reconnect, message-latency and stability acceptance targets.
- [x] Add a source-level offline/privacy audit and broad compatibility strategy.

## Offline/security status
- [x] Identified upstream internet-dependent code paths: Android VoIP push endpoint, relay/signaling clients, iOS APNs/PushKit capability, App Attest, and remote diagnostics.
- [x] Added a static source-audit script and unit tests; CI report and strict release gate are being added.
- [ ] Implement offline-only build variant.
- [ ] Add endpoint classification tests and packet-capture verification.
- [ ] Verify no outbound internet traffic during pairing, SMS sync, and local call-control.

## Device validation
- [ ] Confirm BLE peripheral advertising on Samsung SM-A530F/DS Android 9.
- [ ] Pair iPhone 17 to Android Sender.
- [ ] Verify incoming SMS delivery.
- [ ] Verify SMS sending from iPhone through Samsung SIM.
- [ ] Verify incoming call notification and answer/reject/dial controls.
- [ ] Verify lock-screen and background reconnection behavior.
- [ ] Test after Bluetooth off/on, app swipe-away, reboot, and force-stop.
- [x] Documented Android 9 call-audio API restrictions.
- [ ] Test any Android 9 audio workaround on the physical A8; no software-only wireless route is currently verified.

## Important interpretation

The Android CI success built **upstream** debug APKs, not customized Matin Phone packages. It does not mean strict offline behavior is implemented or that the APKs have been tested on real phones. The iOS simulator build is separate from a signed installable IPA. A green CI build is not proof of runtime compatibility.
