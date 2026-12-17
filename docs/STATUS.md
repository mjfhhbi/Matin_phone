# Project status

## Source integration
- [x] Matin Phone repository initialized.
- [x] EZcall source pinned to upstream release `android-0.1.81-0.1.58` (commit `ec57261d825beb30eb2aeb9e9cf207056506c8f6`).
- [x] Android Sender and Receiver debug APKs built; Android unit tests passed on an earlier successful run.
- [x] Cross-platform CI reports static offline-readiness findings and tests its scanner.
- [x] iOS simulator build and Swift protocol fixtures passed at the iOS 16 baseline in an earlier run.
- [x] Reduced iOS sideload preparation removes optional app-extension embedding, uses a minimal entitlement file, and falls back to app-local storage.
- [ ] Verify the current iOS 16+ main-app simulator build and unsigned device IPA.
- [ ] Verify Android 8/9 Receiver compatibility probe.
- [ ] Rebrand Android package IDs and app labels to Matin Phone.
- [ ] Disable upstream internet relay, remote signaling, telemetry upload, and automatic update checks.
- [ ] Add local-only call notification actions for iOS when PushKit is removed.
- [ ] Add endpoint classification tests and packet-capture verification.
- [ ] Physical BLE, SMS, call-control, background and reconnect tests.
- [ ] Produce stable signed Android release APKs (requires a protected signing key).
- [ ] Verify unsigned iOS IPA installation via a free Apple-ID sideload tool.
- [x] Documented Android 9 call-audio API restrictions.
- [x] Documented legacy iPhone OS, architecture, App Store and toolchain limitations.

## Current interpretation

The latest Android APKs are **upstream debug builds**, not yet branded Matin Phone packages. The iOS main-app target is being built at iOS 16+ without embedded Widget/AutoFill extensions and with a minimal entitlement file. The CI device build is intended to package an **unsigned** IPA; it is not directly installable until the user re-signs it with AltStore/Sideloadly or a developer certificate. No physical iPhone has been tested yet.

## Legacy iPhone status

The iOS 15 probe failed in core and optional source files that use iOS 16 APIs, including ContinuousClock/Duration, OSAllocatedUnfairLock, PhotosPicker/DataScanner, AppIntents and LocalizedStringResource. iOS 15 is therefore **not supported yet**; a compatibility layer and separate reduced UI/audio path would be needed. iPhone 6s/7/SE (1st generation), iPhone 6 and iPhone 5 are not currently covered by the iOS build.

## Offline/security status

- [x] Identified Android remote call wake-up, internet relay/signaling, Play Integrity proof, remote diagnostic upload, and GitHub release update checks.
- [x] Identified iOS remote relay, PushKit/APNs, App Attest, diagnostic upload, and automatic update-policy fetch.
- [x] Confirmed local BLE and local Wi-Fi transport paths exist; local LAN address checks are present in SMS/audio transport.
- [ ] Apply strict-offline guards and disable automatic update checks.
- [ ] Verify zero public network traffic during pairing, SMS sync and supported call-control.

## Device validation

- [ ] Confirm BLE peripheral advertising on Samsung SM-A530F/DS Android 9.
- [ ] Pair iPhone 17 to Android Sender.
- [ ] Verify incoming SMS delivery and SMS sending through the Samsung SIM.
- [ ] Verify incoming-call notification and answer/reject/dial controls.
- [ ] Verify locked/background operation and reconnect after Bluetooth toggle/reboot.
- [ ] Test force-quit behavior separately; iOS does not guarantee BLE background wake after force-quit.
- [ ] Verify Android 9 call-audio limitations on the physical A8.
