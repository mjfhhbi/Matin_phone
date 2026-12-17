# Universal compatibility strategy and device matrix

## Core rule

"All phones" is not technically achievable for every feature. Matin Phone will target the broadest practical range, but it must negotiate capabilities and report limitations honestly. Compatibility is determined by OS APIs, Bluetooth hardware/roles, telephony permissions, vendor firmware, and background policies—not just the phone's marketing model.

## Current upstream build floors

| Role | Current source minimum | Practical implication |
| --- | --- | --- |
| Android Sender (SIM phone) | Android 8 / API 26 | Can be considered for older Android phones with BLE peripheral advertising and cellular telephony. |
| Android Receiver (second Android) | Android 10 / API 29 | The current Receiver APK cannot be installed on Android 8 or 9. |
| iPhone Receiver | iOS 16 | Older iPhones that cannot update to iOS 16 cannot install the current iOS app. |

The Android Sender and Receiver have different minimum SDKs. Do not describe Android 8+ as support for both Android roles.

## Older iPhone reality

- iPhone 5 tops out at iOS 10.3.4; iPhone 6 tops out at iOS 12.5.8. Neither reaches the iOS 16 app minimum.
- Lowering the deployment target alone does not make modern Swift frameworks, SDK APIs, Bluetooth background behavior, or telephony privileges available on those devices.
- Public iOS APIs do not let a third-party app freely read the native SMS database, silently send arbitrary carrier SMS, or take over the built-in cellular call UI/audio.
- A lightweight web page/PWA is not an equivalent replacement: it cannot acquire the missing telephony privileges and cannot provide a persistent BLE background service.
- Therefore, iPhone 5/6 cannot be promised as full-featured Receivers. A separate legacy client would be a limited companion only, and should be built only if a specific useful subset can be tested on-device.

## Broadest feasible support plan

1. **Android SIM Sender:** retain an API-26 baseline where the hardware supports BLE peripheral advertising and the required telephony APIs. Add a runtime capability check and a vendor-specific battery/background setup guide.
2. **Android Receiver:** investigate lowering the API-29 floor only after auditing every API/dependency and adding Android 8/9/10 device builds. Do not lower minSdk by editing one number.
3. **iOS Receiver:** keep iOS 16 as the first supported app baseline for the current Swift code. A separate legacy branch for iOS 10–15 is a distinct engineering project, with reduced features and real hardware tests.
4. **Feature negotiation:** exchange a versioned capability document at pairing. Hide unsupported controls rather than displaying broken buttons.
5. **Test matrix:** cover Android 8/9/10/11/12/13/14/15/16 across multiple OEMs, and iOS 16/17/18/26 where devices are available. Test Bluetooth central/peripheral roles, locked/background operation, permissions, telephony, SMS, and local Wi-Fi independently.

## Call audio capability

- Upstream states relayed SIM call audio requires Android 13+ and compatible hardware, with additional setup.
- Android 8–12L can still be considered for supported call notifications/controls and SMS, but do not promise two-way call audio.
- Android 9 (including the Galaxy A8 target) is below the documented call-audio floor. A software-only path has not been verified. Rooting or bootloader changes are not part of the baseline.
- iPhone Receiver audio support depends on the Android Sender's verified route and iOS audio session behavior. Test uplink and downlink separately.

## Distribution and "free for everyone"

- Android APKs can be published free from GitHub Releases without a Play Store account.
- iOS source can be open and the app can be free, but public App Store distribution and ordinary device signing are governed by Apple's developer program and provisioning rules. A free App Store install for everyone cannot be guaranteed merely by keeping the source open.
- Do not introduce subscriptions, message quotas, paid relay infrastructure, or required cloud accounts into the core offline feature set.
