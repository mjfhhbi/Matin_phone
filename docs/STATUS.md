# Project status

## Verified CI outputs

Latest verified run: [50154947199](https://github.com/mjfhhbi/Matin_phone/actions/runs/50154947199), commit `348c40940b98f77e26204ce06d6a4f3ae562bba9`.

- Android Sender and Receiver debug builds: **success**.
- Android unit tests: **success**.
- iOS 16+ simulator build and Swift protocol fixture checks: **success**.
- iOS device build and unsigned IPA packaging: **success**. The IPA was inspected; it contains the Matin Phone display name and bundle ID `com.matinphone.app`, with minimum iOS 16.0.
- Offline scanner unit tests: **success**, but the scan found **57 known remote-path matches**. This is not a clean offline audit.
- Android 8/9 Receiver compatibility experiment: **failed** during lint with 73 errors and 106 warnings after temporarily lowering minSdk. It was explicitly non-blocking. The normal Android 10+ Receiver build passed.
- The strict-offline release gate was skipped because this was a push build, not a release event.

## What the artifacts actually are

- Android artifact `ezcall-upstream-debug-apks` contains `app-debug.apk` (Sender) and `receiver-debug.apk`. These are **upstream EZcall debug APKs**, not branded or strict-offline Matin Phone APKs.
- iOS artifact `matin-phone-unsigned-ipa` is a Matin Phone-branded, **unsigned** IPA. It needs signing/sideloading before installation. It is not an App Store release.
- CI artifacts are temporary downloads, not permanent public releases.

## Source and architecture

- [x] Repository initialized and upstream EZcall source pinned at `ec57261d825beb30eb2aeb9e9cf207056506c8f6`.
- [x] iOS sideload preparation removes optional extension embedding and uses a minimal entitlement file.
- [x] Android 9 call-audio API limitations documented.
- [x] Legacy iPhone and broad device compatibility limits documented.
- [ ] Replace the upstream submodule build with a maintained Matin Phone offline fork/patch set.
- [ ] Remove or compile out remote signaling, internet relay, remote call wake-up, diagnostic upload, and remote update paths.
- [ ] Add network-destination allowlisting and packet-capture tests.
- [ ] Rebrand Android application IDs and labels to Matin Phone.
- [ ] Implement capability negotiation and feature gating across OS/device versions.
- [ ] Build signed Android release APKs.
- [ ] Test unsigned iOS IPA installation using a free Apple-ID sideload route.
- [ ] Physical BLE, SMS, call-control, background and reconnect tests.

## Compatibility findings

- Android Sender upstream floor: Android 8 / API 26, with BLE peripheral advertising and telephony requirements.
- Android Receiver upstream floor: Android 10 / API 29. The Android 8/9 lowering experiment did not pass lint, so do not claim Android 8/9 Receiver support.
- iPhone Receiver upstream floor: iOS 16. The iOS 16+ simulator and device builds passed; no physical iPhone test has been done.
- The iOS 15 compatibility probe has **not** been run in the current workflow. Older iPhones capped below iOS 16 are not currently supported.
- Android 8–12L may support SMS and call controls, but upstream call-audio relay requires Android 13+ and compatible hardware. Android 9 call audio is not supported by the documented upstream path.
- iOS BLE background execution is constrained by Apple's lifecycle rules. Force-quit and always-on behavior cannot be guaranteed.

## Strict-offline audit findings

The pinned upstream code is **not strict-offline**. The latest static audit found 57 matches in:
- Android VoIP push and remote wake-up.
- Android InternetRoutes / InternetLink / relay proof.
- Android remote diagnostics.
- iOS InternetLink and remote signaling.
- iOS PushKit route registration and remote wake-up.
- iOS VoIP background mode and APNs/App Attest entitlements.

A static match count is a source-review signal, not a packet capture. The code must be patched and dynamically tested before calling it offline. Do not distribute current upstream APKs as Matin Phone or claim strict-offline behavior.

## Distribution and cost

- Android APK distribution through GitHub Releases can be free.
- An unsigned iOS IPA can be built in CI, but public App Store distribution requires Apple's signing and developer-program requirements. Free per-device sideloading requires user-side signing/install steps and is not one-tap distribution.
- No subscription, quota, paid relay, or mandatory cloud account is intended for core local features.
