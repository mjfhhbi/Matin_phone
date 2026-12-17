# Universal compatibility strategy and device matrix

## Core rule

"All phones" is not technically achievable for every feature. Matin Phone will target the broadest practical range, negotiate capabilities at pairing, and show limitations honestly. Compatibility depends on OS APIs, Bluetooth roles, hardware, vendor firmware, and background policies—not only the model name.

## Current upstream build floors

| Role | Current source minimum | Practical implication |
| --- | --- | --- |
| Android Sender (SIM phone) | Android 8 / API 26 | Candidate for older Android phones that support BLE peripheral advertising and required telephony APIs. |
| Android Receiver (second Android) | Android 10 / API 29 | Current Receiver APK does not install on Android 8 or 9. |
| iPhone Receiver | iOS 16 | Current iOS app does not install on older iPhones capped below iOS 16. |

The two Android roles have different minimum SDKs. Android 8+ is only the current Sender baseline, not a claim that both Android apps support Android 8.

## Older iPhone tiers

- **iOS 15 probe:** the best practical next target. It may extend support to iPhone 6s, iPhone 7, and first-generation iPhone SE. CI now probes the existing iOS app at deployment target 15.0 without blocking the current iOS 16 build.
- **iPhone 6 / iOS 12.5.8:** not compatible with the current app. A reduced sideload-only client is a separate experiment; Apple's current App Store minimum is iOS 13.
- **iPhone 5 / iOS 10.3.4:** 32-bit. Xcode 14 removed 32-bit iOS binary builds, and iOS 10 was the last iOS release that ran 32-bit apps. A legacy toolchain and non-App-Store distribution would be required; this is not a reliable general-public target.
- Lowering the deployment target alone does not backport modern APIs, cryptography, Bluetooth background behavior, or system privileges.

See [Legacy iPhone compatibility](LEGACY_IOS_COMPATIBILITY.md) for the detailed plan and Apple references.

## iOS API boundaries

The iPhone app is a remote UI for the Android Sender, not a replacement for the iPhone's own SIM:
- It can display SMS content forwarded from Android and send a command for Android to send a carrier SMS.
- It cannot freely read the iPhone's private SMS database or silently send arbitrary SMS using public iOS APIs.
- It cannot take over native cellular call audio or the built-in Phone app. CallKit is for VoIP call integration, not a general bridge into another phone's cellular call.
- With strict offline operation, remote PushKit/APNs wake-up is unavailable. BLE background delivery is subject to iOS scheduling; force-quit behavior must be tested and cannot be promised as always-on.

## Broadest feasible support plan

1. **Android SIM Sender:** retain API 26 as the current baseline; add runtime checks for BLE peripheral advertising, telephony permissions, and OEM battery/background restrictions.
2. **Android Receiver:** investigate lowering API 29 only after auditing every API and dependency and running lint plus Android 8/9 device tests. Do not edit one minSdk number and call it supported.
3. **iOS Receiver:** retain iOS 16 as the release baseline until the iOS 15 probe passes. Backport unavailable APIs, then test on a physical iOS 15 device before changing the advertised minimum.
4. **Legacy iOS 12/10:** keep separate from the modern app. Only pursue a reduced BLE companion if signing, toolchain, cryptography, and physical-device tests are practical.
5. **Feature negotiation:** exchange a versioned capability document at pairing and hide unsupported controls.
6. **Test matrix:** Android 8/9/10/11/12/13/14/15/16 across OEMs; iOS 15/16/17/18/26. Test central/peripheral BLE roles, locked/background operation, permissions, SMS, call control, and local Wi-Fi independently.

## Call audio capability

- Upstream documents relayed SIM call audio for Android 13+ and compatible hardware, with additional setup.
- Android 8–12L may support SMS and call notifications/controls, but two-way call audio is not promised.
- Android 9 (including the Galaxy A8 target) is below the documented audio floor. A software-only wireless route is not verified. Rooting, bootloader changes, and cables are not part of the baseline.
- Call audio must be tested separately in both directions. A successful notification/control test does not prove audio works.

## Free distribution

- Android APKs can be distributed free from GitHub Releases; users do not need a Play Store account.
- The app itself can be free on iOS, but public App Store distribution requires the publisher to maintain Apple Developer Program membership and satisfy Apple's signing, SDK, and OS requirements.
- If no paid Apple developer membership is available, per-user sideloading is possible only with additional signing/install steps and is not an equivalent one-tap public release.
- No subscriptions, message quotas, paid relay infrastructure, or mandatory cloud accounts will be added to core offline features.
