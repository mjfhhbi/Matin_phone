# Independent Matin Phone rebuild

Matin Phone is being implemented as its own product and codebase. EZcall is used as a public feature and compatibility reference only; the independent runtime will not depend on the EZcall submodule or require its binaries.

## Product target

- Android SIM Sender, initially Android 8+ where telephony and BLE peripheral capabilities are available.
- iPhone client, initially iOS 16+ using public CoreBluetooth APIs.
- Android-to-iPhone SMS inbox sync and SIM SMS send commands.
- Incoming-call events and supported call control commands.
- Contacts sync only with explicit permission.
- Authenticated BLE GATT as the baseline; optional local Wi-Fi for higher-throughput transfers.
- No public relay, cloud signaling, remote push, analytics, mandatory account, quota or paid service in the offline profile.

## Independent implementation sequence

1. Cross-platform wire format and conformance tests.
2. Authenticated pairing, QR bootstrap, key agreement, replay protection and encrypted session.
3. Android BLE peripheral service and iOS BLE central/client.
4. Android telephony adapters: SMS receive/send, call-state events and permitted call actions.
5. iOS local message/contact/call UI and resilient connection state.
6. Permission-aware capability negotiation and feature gating.
7. Optional local-network data/audio transport with no public fallback.
8. Compatibility matrix, device tests, privacy review and release packaging.

## Explicit platform limits

- Android 9 Galaxy A8 is the first Sender test target. SMS/call control are the primary initial goals.
- Two-way cellular call audio is not promised on Android 9. Android telephony audio capture is privileged/restricted; the documented EZcall implementation requires Android 13+ compatible hardware.
- iOS cannot access the native SMS database or directly send carrier SMS from its own SIM. It can show messages delivered by Android and ask Android to send through its SIM.
- iOS background BLE execution is system-managed. No third-party app can guarantee delivery after the user force-quits it.
- Android call answer/reject APIs and SMS permissions vary by Android version, default roles, OEM and distribution policy.

## Current milestone

The first independent framing codec exists in Kotlin and Swift with matching v1 header fields and basic round-trip tests. It is not yet an encrypted/authenticated transport and is not an installable app. Do not install or distribute it as a working phone relay until the remaining milestones and physical tests pass.
