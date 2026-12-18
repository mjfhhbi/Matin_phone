# Multi-device compatibility and product requirements

## User-visible goal

One nearby Android phone contains the active SIM. One or more iPhones act as wireless clients. From each supported iPhone, the owner can view and send carrier SMS through the Android SIM phone, see incoming calls, and use supported call controls. Where the Android model and OS expose a permitted two-way audio path, the iPhone can also be the call handset. The system must work locally without public internet and without a subscription, account, quota, relay, or vendor-controlled service.

This is a product requirement, not a claim that the current prototype already works.

## Roles

- **SIM Sender:** Android phone with the active SIM and cellular service. It owns SMS and carrier-call operations.
- **iPhone Client:** iPhone with Matin Phone installed. It is a remote interface and audio endpoint only when the Sender reports audio capability.
- **Multiple clients:** One Sender may pair with multiple trusted clients, each separately approved and revocable. Multi-iPhone support is a product goal. The initial implementation stays at one active BLE client until concurrent GATT behavior, isolation, battery use and revoke flows pass physical tests; then raise the tested limit (first target: two).
- **Optional Android Client:** A second Android phone may be supported later using the same client protocol.

## Device scenarios

| Scenario | SMS through SIM | Call controls | Two-way call audio | Status |
|---|---|---|---|---|
| Xiaomi Android 13+ with SIM + iPhone 17 | Target | Target | Conditional on exact model, firmware and permitted audio path | Primary compatibility target |
| Samsung Galaxy A8 Android 9 with SIM + iPhone 17 | Target | Target, subject to Samsung/Android permission behavior | Not promised; current EZcall documentation also sets Android 13+ as its audio baseline | First development test |
| Android SIM phone + iPhone 7 (iOS 15) | Target if iOS 15 client build passes tests | Target, subject to CallKit/iOS behavior | Conditional on Sender; iPhone 7 performance and iOS lifecycle must be tested | Legacy client target |
| iPhone 7 with SIM + iPhone 17 | Not supported as a SIM Sender using public iOS APIs | Not supported as a remote SIM call controller | Not supported | Explicit platform limitation |
| iPhone 17 with SIM + another iPhone | Not a Matin Phone relay scenario | Not supported by this Android-Sender architecture | Not supported | Out of scope |

## iOS version strategy

- Set the planned iOS deployment target to **iOS 15** so iPhone 7 can be evaluated as a receiver/client.
- Keep the implementation on public CoreBluetooth and CallKit APIs available at the minimum supported OS.
- Avoid features that require iOS 16+ unless guarded as optional.
- iPhone 7 support is a target requiring an actual build, installation and physical tests; it is not yet verified.
- A third-party iOS app cannot read the private native Messages database or send carrier SMS from the iPhone's own SIM. Therefore an iPhone 7 cannot replace the Android SIM Sender.

## Functional requirements

### SMS
- Sync messages from Android to all explicitly approved clients.
- Send SMS from any approved client through the Sender's active SIM.
- Return queued/sent/failed status and preserve message identity to prevent duplicates.
- Support dual-SIM selection only where Android telephony APIs and OEM firmware expose it.
- Do not silently fall back to internet messaging.

### Calls
- Show incoming caller metadata and ringing/active/ended/missed state on clients.
- Expose answer, decline, hang up and outgoing dial commands only when the Sender advertises support.
- Present incoming calls through CallKit where permitted.
- Separate call-control capability from audio capability. A visible call screen does not prove that two-way audio works.

### Two-way audio
- Treat two-way cellular call audio as a separately negotiated optional capability.
- Test both directions: Sender microphone to iPhone speaker, and iPhone microphone to the remote caller.
- Prefer local Wi-Fi/hotspot for media and BLE for control when both devices support it; never use public relay or cloud fallback.
- If the Sender cannot legally/technically expose both audio directions, keep call controls available and clearly indicate that audio remains on the Sender.
- Android 9 Galaxy A8 is not an audio acceptance target. Do not promise this feature on it.

### Offline and free operation
- Pair and operate locally over BLE without internet.
- Optional local Wi-Fi/hotspot media transport must stay on the local network.
- No account, subscription, payment check, usage quota, telemetry, public push, cloud signaling, remote wake-up, or mandatory backend.
- App Store distribution may impose developer-account costs on the publisher; this is separate from keeping end-user functionality free. GitHub source alone does not remove iOS signing/distribution requirements.

## Release and support policy

- Android Sender APKs and source are published in the Matin Phone GitHub repository with signed checksums and reproducible release notes.
- iOS client source is public. App Store distribution is preferred for simple installation; alternative signed installation may be documented, but free personal provisioning profiles can expire and require periodic re-signing.
- No feature is marked supported until automated tests, installation tests and physical-device acceptance tests pass.
- Compatibility must be capability-negotiated at runtime; do not assume every Xiaomi/Samsung model exposes the same telephony, dual-SIM or audio APIs.

## Current implementation reality

The repository has the initial Kotlin and Swift frame codecs, basic tests, an Android debug APK with BLE discovery/peripheral scaffolding, and an iOS Simulator build pipeline. The Android APK only advertises a BLE service and exposes the protocol version; it is not a phone relay. No physical iPhone-installable build has been verified. Secure pairing, telephony integration, SMS/call UI, multi-client management, audio relay and physical-device testing remain unimplemented.
