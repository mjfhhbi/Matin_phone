# Universal compatibility strategy and device matrix

## Core rule

"All phones" cannot mean every feature on every device. Matin Phone targets the broadest practical range using capability negotiation. Compatibility depends on OS APIs, Bluetooth roles, hardware, firmware, permissions and background policy—not just model name.

## Verified upstream minimums

| Role | Current source minimum | Verified status |
| --- | --- | --- |
| Android Sender (SIM phone) | Android 8 / API 26 | Upstream debug build succeeds; device compatibility still needs physical tests. |
| Android Receiver (second Android) | Android 10 / API 29 | Normal build succeeds. Android 8/9 compatibility experiment failed lint (73 errors, 106 warnings) after temporary minSdk lowering. |
| iPhone Receiver | iOS 16 | Simulator and unsigned device IPA builds pass; no physical install/device test yet. |

Android 8+ is only the Sender baseline; it does not mean the Receiver supports Android 8.

## Older iPhone tiers

- **iOS 15 / iPhone 6s, iPhone 7, first-generation iPhone SE:** not yet validated. CI now runs a non-blocking iOS 15 deployment-target probe; passing that probe alone does not establish runtime compatibility. A source-level backport and physical-device test are still required.
- **iPhone 6 / iOS 12.5.8:** not supported by the current iOS 16 app. A reduced legacy client would be a separate project.
- **iPhone 5 / iOS 10.3.4:** 32-bit legacy platform requiring a legacy toolchain and non-App-Store distribution. Not a reliable public target for the current app.
- Lowering the deployment target alone does not backport APIs, cryptography, Bluetooth background behavior or system privileges.

## iOS API boundaries

The iPhone app is a remote client for the Android Sender, not a replacement for the iPhone's own SIM:
- It can display SMS forwarded from Android and request that Android send a carrier SMS.
- Public iOS APIs do not permit unrestricted reading of the private SMS database or silent arbitrary carrier SMS sending.
- It cannot take over native cellular call audio or act as a general remote controller for the built-in Phone app. CallKit supports VoIP call integration, not arbitrary cellular-call bridging.
- Without APNs/PushKit, remote wake-up is unavailable. BLE background delivery is constrained by iOS scheduling; force-quit does not guarantee background reconnection.

## Broad compatibility strategy

1. Keep Android Sender API 26 as the provisional floor; check BLE peripheral advertising, telephony permissions and OEM background restrictions at runtime.
2. Keep Android Receiver API 29 until every dependency/API is audited and Android 8/9 builds plus physical-device tests pass. A minSdk edit alone is insufficient.
3. Keep iOS 16 as the current floor. Investigate iOS 15 as a separate compatibility branch; older iOS 12/10 devices need a substantially reduced legacy client and independent signing/toolchain.
4. Negotiate a versioned capability document during pairing and expose only features actually supported by both devices.
5. Test Android 8/9/10/11/12/13/14/15/16 across manufacturers and iOS 15/16/17/18/26 where toolchains permit. Test BLE roles, locked/background operation, SMS, call controls, local Wi-Fi and reconnect independently.

## Call audio

- Upstream documents relayed SIM call audio on Android 13+ and compatible hardware, with additional setup.
- Android 8–12L may support SMS and call notifications/controls, but two-way call audio is not promised.
- Android 9 Galaxy A8 is below the documented audio floor. A software-only wireless route is not verified. No cable or root path is part of the baseline.
- Call audio must be tested separately in both directions. Successful notification/control does not prove audio relay.

## Free distribution

- Android APKs can be distributed free through GitHub Releases.
- iOS can be free to users, but public App Store distribution requires Apple signing and developer-program requirements. Free per-device sideloading needs user-side signing/install steps and is not equivalent to a public App Store install.
- Core local features are intended to have no subscription, message quota, paid relay infrastructure or mandatory cloud account.
