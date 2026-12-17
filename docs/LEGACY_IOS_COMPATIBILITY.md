# Legacy iPhone compatibility plan

## Why the current iOS app cannot cover every old iPhone

The current EZcall-based Receiver requires iOS 16. A device that cannot install iOS 16 needs a separately engineered legacy target; changing one deployment-target number is not enough.

### iPhone 5

- The iPhone 5 is limited to iOS 10.3.4 and uses a 32-bit ARM architecture.
- iOS 10 was the last iOS release that could run 32-bit apps. Xcode 14 removed the ability to build 32-bit iOS binaries.
- A new App Store app must target iOS 13 or later under Apple's current submission requirements.
- A working iPhone 5 build would therefore require a legacy 32-bit toolchain and a non-App-Store installation/signing path. This is not a realistic general-public distribution target.

### iPhone 6

- The iPhone 6 is 64-bit but tops out at iOS 12.5.8.
- Apple's current App Store minimum is iOS 13, so an iOS 12-only build cannot be distributed through the normal App Store route.
- Xcode 26 supports on-device debugging on iOS 15 and later, so a physical iPhone 6 test needs a separate older toolchain/install route.
- A sideload-only experimental Receiver may be investigated, but it cannot be promised as a frictionless public install.

### Best practical older-iPhone target

The next useful compatibility target is iOS 15. It covers devices such as iPhone 6s, iPhone 7, and first-generation iPhone SE, and it remains above Apple's current App Store minimum. CI now includes a non-blocking iOS 15 deployment-target probe. If the probe fails, the compiler output will identify which iOS 16-only APIs need backporting or removal.

## What a legacy Receiver could do

A separate, reduced client can potentially use BLE as a local remote-control link to the Android Sender:

- receive SMS data forwarded by the Android Sender and display it in its own conversation UI;
- send a compose request to the Android Sender, which sends the carrier SMS using its own SIM;
- show incoming-call notifications and send answer/reject/dial commands back to Android;
- use local notifications when iOS wakes the app for a permitted Bluetooth event.

It does **not** gain access to the iPhone's private SMS database or native carrier-call controls. The SIM remains in the Android Sender. Call audio remains on the Android phone unless a separately verified wireless audio path is available.

## Wireless and offline constraints

- BLE is the mandatory transport; no cable is part of the design.
- Local Wi-Fi may be used as an optional higher-bandwidth peer-to-peer path, but it must not fall back to a public relay.
- Removing internet PushKit/APNs means background call alerts depend on iOS Bluetooth background delivery and are not guaranteed after the user force-quits the app.
- Legacy protocol cryptography and state restoration must be tested on each supported iOS generation. A modern app binary cannot simply be copied onto iOS 10/12.

## Distribution

Android can be distributed as free APKs from GitHub Releases. iOS can also be free to users, but public App Store distribution requires the publisher to maintain Apple Developer Program membership and meet Apple's current SDK and OS requirements. Free source code does not remove Apple's signing/distribution requirements.

## Apple references

- [Xcode 14 discontinued 32-bit app builds](https://developer.apple.com/support/upcoming-requirements/requirement-20220606a)
- [Xcode 26 device debugging support](https://developer.apple.com/documentation/xcode-release-notes/xcode-26-release-notes)
- [Current App Store OS and SDK submission requirements](https://developer.apple.com/support/upcoming-requirements/?id=02032026a)
- [MessageUI message composition API](https://developer.apple.com/documentation/messageui/mfmessagecomposeviewcontroller)
- [CallKit framework](https://developer.apple.com/documentation/callkit)

## Current state

This is a feasibility and release-policy plan, not a claim that an iOS 10/12 app exists. The current iOS app remains iOS 16+ until the iOS 15 probe and any required backports pass CI and physical-device tests.
