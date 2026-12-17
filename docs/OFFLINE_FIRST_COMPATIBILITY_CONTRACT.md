# Offline-first protocol and compatibility contract

## Goal

The peer capability exchange makes Matin Phone feature-aware instead of assuming every Android/iPhone can do everything. It is sent only after authenticated pairing over a local transport. It must not include phone numbers, SMS bodies, contacts, account IDs, advertising IDs, or hardware serials.

## Connection strategy

1. BLE GATT is the baseline discovery, pairing, control, and low-bandwidth data transport.
2. BLE L2CAP CoC is an optional high-throughput channel only when both OS versions and controllers support it. It is never required for basic pairing or SMS/control.
3. Local Wi-Fi is an optional direct peer-to-peer/LAN transport for larger transfers and audio. It must be authenticated and restricted to the paired peer on a private/local route. It must never fall back to a public relay.
4. Internet relay, push wake-up, cloud signaling, analytics, remote diagnostics, and mandatory accounts are not part of the offline product.

## Negotiation

- Exchange protocol major/minor, role, OS family/API, supported local transports, feature booleans, and safe frame limits.
- Reject an unknown protocol major. Ignore unknown optional minor fields only after authenticated decoding and schema validation.
- Compute the usable feature set as the intersection of both peers' advertised capabilities and local runtime permission state.
- Never advertise a capability merely because an API symbol exists; runtime permissions, telephony role, OEM behavior, and hardware must be checked.
- The UI must label unavailable features and explain whether the reason is OS policy, permission, missing hardware, or peer limitation.
- Do not infer support from device marketing name alone.

## Feature reality by platform

| Capability | Android SIM phone | iPhone client |
| --- | --- | --- |
| Receive forwarded SMS | Sender reads Android telephony inbox with granted permission | Display messages received from paired Android |
| Send SIM SMS | Android sends through its SIM after permission/user setup | Sends a command to Android; iPhone cannot send using Android SIM independently |
| Call notifications | Android telephony callbacks/notification access vary by OS | Display paired Android call state, subject to BLE background execution |
| Answer/reject/dial | Telephony APIs, roles and OEM restrictions vary | Request Android to execute supported call action |
| Cellular call audio | Documented upstream support is Android 13+ on compatible hardware | Receive audio only if Android can provide a valid two-way stream; iOS app cannot take over iPhone's native cellular call |
| Always-on background | Android foreground service and OEM battery policy | iOS BLE scheduling is system-managed; force-quit prevents an always-on guarantee |

## Legacy device tiers

- Android Sender: upstream source currently declares API 26 (Android 8) minimum. Validate BLE peripheral role, telephony permissions, and OEM background limits at runtime.
- Android Receiver: upstream declares API 29 (Android 10) minimum. A trial minSdk reduction to API 26 generated 73 lint errors/106 warnings; do not lower the supported minimum until API-specific code is guarded and real Android 8/9 tests pass.
- iOS client: current build minimum is iOS 16. iOS 15 compatibility is unverified. iOS 12 and iOS 10 require separate legacy builds/toolchains; iPhone 5 is 32-bit and is not a realistic first public target.
- "Support older phones" means progressively adding tested compatibility tiers, not promising all features on every model.

## Release gates

1. Capability schema and protocol compatibility tests pass.
2. No public endpoints, remote signaling, APNs/PushKit, telemetry uploads, or remote diagnostics are active in offline build.
3. Network capture confirms no public traffic during pair, SMS sync, and supported call control.
4. BLE-only pairing and messaging work with internet disabled.
5. Local Wi-Fi fallback works without internet and is bound to the paired peer.
6. Physical device matrix passes before changing a platform minimum.
7. Signed Android artifacts and a repeatable iOS signing/install guide exist before public release.

## Free distribution

Android builds can be published as free GitHub Release APKs. iOS app source and unsigned build can be free, but public App Store distribution and effortless installation are governed by Apple's signing/developer requirements. Free sideloading is possible with per-device user action and is not equivalent to a public App Store install.


## Primary platform references

- Android documents LE L2CAP CoC creation APIs as added in API 29. This makes CoC an optional high-throughput channel, not a valid universal baseline. The protocol must keep control and SMS transport on BLE GATT when CoC is unavailable: https://developer.android.com/reference/android/bluetooth/BluetoothDevice#createL2capChannel(int)
- Apple documents Core Bluetooth central/peripheral background modes, but also states that background execution is constrained and apps may be terminated. State restoration can help resume work; it does not create an always-running guarantee: https://developer.apple.com/library/archive/documentation/NetworkingInternetWeb/Conceptual/CoreBluetooth_concepts/CoreBluetoothBackgroundProcessingForIOSApps/PerformingTasksWhileYourAppIsInTheBackground.html
- Apple's free Personal Team provisioning expires after 7 days and limits registered App IDs/devices; public distribution requires paid Apple Developer Program membership: https://developer.apple.com/help/account/basics/about-your-developer-account/ and https://developer.apple.com/help/account/membership/program-enrollment/

These platform rules are release constraints, not bugs that an app can bypass through ordinary public APIs.
