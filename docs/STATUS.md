# Project status

## Source integration
- [x] Matin Phone repository initialized.
- [x] EZcall source pinned to upstream release `android-0.1.81-0.1.58` (commit `ec57261d825beb30eb2aeb9e9cf207056506c8f6`).
- [x] Android Sender and Receiver debug APKs built; Android unit tests passed on run 25 (Android job succeeded).
- [x] Android debug APK artifact downloaded and inspected: Sender and Receiver APKs exist. They are upstream debug builds, not yet branded or offline-patched Matin Phone releases.
- [x] Cross-platform CI runs the static offline scanner and its unit tests.
- [x] iOS 16 simulator build and Swift protocol fixtures passed in an earlier run.
- [x] Reduced iOS sideload preparation removes optional app-extension embedding, uses a minimal entitlement file, and falls back to app-local storage.
- [x] Verify iOS 16+ simulator build, Swift protocol fixtures, and unsigned device IPA (run 25 succeeded).
- [x] Verify Android Sender/Receiver build and unit tests (run 25 succeeded).
- [ ] Review the Android 8/9 Receiver compatibility probe result separately; its step is configured as non-blocking and does not establish physical-device support.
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

The available Android APKs are **upstream debug builds**, not yet branded Matin Phone packages. The APK artifact contains separate Sender and Receiver APKs. The iOS main-app target has been built at iOS 16+ without embedded Widget/AutoFill extensions and with a minimal entitlement file. The downloaded IPA was inspected: bundle ID `com.matinphone.app`, display name `Matin Phone`, MinimumOSVersion `16.0`. It is **unsigned** and not directly installable until re-signed with AltStore/Sideloadly or a developer certificate. No physical iPhone has been tested yet.

## Legacy iPhone status

The iOS 15 probe failed in core and optional source files that use iOS 16 APIs, including ContinuousClock/Duration, OSAllocatedUnfairLock, PhotosPicker/DataScanner, AppIntents and LocalizedStringResource. iOS 15 is therefore **not supported yet**; a compatibility layer and separate reduced UI/audio path would be needed. iPhone 6s/7/SE (1st generation), iPhone 6 and iPhone 5 are not currently covered by the iOS build.

## Offline/security status

- [x] Identified Android remote call wake-up, internet relay/signaling, Play Integrity proof, remote diagnostic upload, and GitHub release update checks.
- [x] Identified iOS remote relay, PushKit/APNs, App Attest, diagnostic upload, and automatic update-policy fetch.
- [x] Confirmed local BLE and local Wi-Fi transport paths exist; local LAN address checks are present in SMS/audio transport.
- [x] Latest static audit run 25 completed successfully and reported **57 known remote-path matches** across Android and iOS. This is a detection report, not a clean offline audit.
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


## Latest verified CI run
- Run: [50152429468](https://github.com/mjfhhbi/Matin_phone/actions/runs/50152429468)
- Commit: `c5457d4abab9a8591ffbf940bf0725aadd080f95`
- Android build/tests: success; upstream debug APK artifacts generated.
- iOS simulator/device build and Swift fixture checks: success; unsigned IPA artifact generated and inspected.
- Offline audit: job succeeded but reported 57 known remote-path matches; strict-offline release gate was skipped because this was not a release event.
- Artifacts are temporary GitHub Actions artifacts, not public release assets. No branded offline Android release or signed iOS install package exists yet.

## CI hardening in progress
- Commit `348c40940b98f77e26204ce06d6a4f3ae562bba9` removes a duplicate iOS preparation invocation and adds hard checks for the IPA bundle ID, display name, iOS minimum version, and ZIP integrity.
- Validation run: [50154947199](https://github.com/mjfhhbi/Matin_phone/actions/runs/50154947199). At the last check, offline audit had passed; Android 8/9 Receiver probe and iOS rebuild were still running.
