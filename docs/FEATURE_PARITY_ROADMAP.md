# Matin Phone feature-parity roadmap

## Product boundary

Matin Phone is an independent implementation. The user-owned repository `mjfhhbi/EZcall` is retained as a research and compatibility reference only. The fork currently matches upstream `ehsatn/EZcall` exactly at commit `ec57261d825beb30eb2aeb9e9cf207056506c8f6`; it is not a Matin Phone code dependency.

Do not copy the EZcall runtime into the product or make a Git submodule a runtime/build dependency. Implement Matin Phone's own protocol, Android application, iOS application, UI, tests and release pipeline.

## Target devices

- First Android SIM device: Samsung Galaxy A8 2018, SM-A530F/DS, Android 9.
- First receiver: iPhone 17, iOS 26.
- Android 8+ sender compatibility is a design goal, subject to API and OEM limits.
- iOS 15 is the planned minimum client baseline so iPhone 7 can be evaluated as a receiver. This is a compatibility target, not a verified build or support claim; physical-device testing is required.

## Feature inventory and implementation order

| Area | Matin Phone target | Priority / constraints |
|---|---|---|
| Pairing | BLE enrollment, explicit pairing window, six-digit transcript comparison, multiple trusted receivers, revoke/unpair | P0; standard Noise handshake, protected identity storage |
| BLE control | Android GATT peripheral and iOS central, chunking, MTU negotiation, reconnect, request IDs, acknowledgements | P0; baseline must work without internet |
| Security | Standard Noise handshake and transport, peer authentication, replay protection, key lifecycle, permission gating | P0; no private data before mutual authentication |
| SMS inbox | Initial and incremental sync, paginated batches, unread/read state, deduplication, safe resume | P0; Android permissions and OEM provider behavior |
| SMS send | Compose and send through Android SIM, delivery/result state, SIM selection where supported | P0; send only after explicit Sender opt-in |
| Contacts | Read-only sync, search, favorites and phone-number normalization | P1; explicit Android and iOS permissions |
| Contact editing | Optional create/edit on Android with revision conflict checks | P2; only when permissions and provider support allow |
| Incoming calls | Caller metadata, ringing/active/ended/missed state, lock-screen CallKit presentation | P0; iOS system behavior governs presentation |
| Call controls | Answer, decline, end, dial, DTMF, SIM selection | P1; exact APIs vary by Android version, role and OEM |
| Call history | Paginated recent call log, missed-call list and redial | P2; explicit permission |
| Call audio | Encrypted two-way audio, route selection, reconnect and diagnostics | P3; not promised on Android 9; requires supported Android version/device and permitted capture path |
| Local media transport | Optional local Wi-Fi/UDP for large transfers or media, with BLE control fallback | P3; link-local only, no public relay or cloud fallback |
| Phone tools | Optional remote control of hotspot/mobile data/Wi-Fi/Bluetooth/ringer | P4; each action separately opted-in; Android restrictions apply |
| Status | Sender battery, connection and capability status | P1; minimize exposed device metadata |
| Diagnostics | Local test, bounded diagnostic export, opt-in sharing only | P2; no automatic telemetry |
| iOS widgets and shortcuts | Connection status, quick open to calls/messages, Siri App Intents where allowed | P4; iOS lifecycle and entitlement limits |
| Android receiver | A second Android device as client | P4; after iPhone client and Sender stabilize |
| Internet relay / cloud wake-up | Not part of the offline product | Excluded; no accounts, public relay, PushKit service, quota or subscription |


## Bidirectional device roles (required product capability)

Matin Phone is bidirectional at the application/protocol layer: neither phone is permanently designated as the only sender or only receiver. Both peers may initiate authenticated requests, send events/data pages, receive responses, and acknowledge delivery. The protocol must support simultaneous in-flight transactions in both directions with independent request IDs, per-direction sequence/counter state, bounded queues, back-pressure, and explicit acknowledgements.

Transport roles are separate from application roles. CoreBluetooth's central/peripheral roles and Android's GATT client/server roles may remain asymmetric for a given BLE connection; that does not make the application protocol one-way. The first implementation may keep Android as the BLE GATT peripheral and iPhone as central while allowing the iPhone to initiate commands and data transfers over that connection. A later transport-role negotiation/reversal is optional and must be proven on physical devices before being promised.

### iPhone as application-level Sender

- The iPhone must be able to initiate authenticated commands and send app-owned data to Android, not merely display data pushed by Android.
- The iPhone can send message composition requests, call-control requests, acknowledgements, capability updates, and other explicitly authorized app data to Android.
- The Android phone remains the device that can send carrier SMS through its SIM, subject to Android permissions/default-role/OEM support.
- iOS does not expose unrestricted access to its native Messages database and does not let a third-party app send arbitrary carrier SMS through the iPhone's own SIM. Therefore "iPhone Sender" does **not** mean an unrestricted iPhone-SIM SMS relay. Any iPhone-originated carrier messaging must use an explicitly supported iOS API and its user/system consent flow; do not promise it as a general capability.
- The UI and protocol must label the source device and direction clearly, and every privileged action must require explicit user intent and an authenticated peer.
- Acceptance tests must prove iPhone-initiated request → Android handling → authenticated response/acknowledgement, and Android-initiated event → iPhone handling → acknowledgement, with internet disabled.

## Offline guarantees

1. Pairing and ordinary SMS/call-event control must operate directly over BLE with cellular data and Wi-Fi internet disabled.
2. Optional high-throughput transport may use only a directly reachable local-network address and must never fall back to a public server.
3. No telemetry, crash upload, public push, analytics, remote configuration, account sign-in, quota service or background cloud signaling.
4. DNS and public IP traffic must be absent in offline acceptance tests. Android INTERNET permission is not itself proof of internet use; inspect actual destinations and sockets.
5. Tests must run with the public internet blocked and packet capture enabled. Static code scans alone are insufficient.
6. All shared categories remain disabled until the owner grants them on Android. Unpair must revoke credentials and clear the receiver's local synced cache.

## Platform truth and acceptance

- iOS cannot expose the native Messages database or send carrier SMS from the iPhone's own SIM. The iPhone client can display data received from Android and issue a send command to Android.
- iOS does not provide third-party apps with unrestricted control of the native Phone app or arbitrary call-audio routing.
- iOS background BLE is system-managed; delivery cannot be guaranteed after a user force-quits the app or while devices are out of range.
- Android 9 is the first SIM Sender target. Do not promise two-way call audio on this device. Android 9 does not provide the later Wireless Debugging workflow used by some modern call-audio implementations.
- Call answer/reject, SMS provider access and call-log access must be checked against runtime permissions, default roles, distribution policy and OEM implementation.
- No feature is considered complete until unit tests, protocol conformance tests, Android/iOS builds and physical-device tests pass. BLE pairing, SMS send/receive, incoming call, call controls, background behavior, reconnect, airplane-mode operation and offline packet capture each need explicit acceptance evidence.

## Milestones

1. Cross-platform protocol codec and conformance fixtures.
2. Select and validate a maintained Noise library for Android 9 and iOS 15; implement mutually confirmed pairing, encrypted sessions and key lifecycle.
3. Android 9 BLE GATT Sender and iOS BLE client.
4. SMS receive/sync/send and incoming-call event path.
5. iOS Calls/Messages UI and Android permission/capability negotiation.
6. Call control and contacts/call-history features where platform APIs permit.
7. Optional local Wi-Fi transport and advanced media capabilities.
8. Widgets, shortcuts, second Android receiver and remaining optional tools.
9. Full device matrix, offline network audit, privacy review and signed release process.

## Current implementation status

The independent repository currently contains Kotlin and Swift framing codecs with cross-platform golden-vector and malformed-frame tests, plus a BLE discovery/connection scaffold that reads only the protocol version. A Kotlin/Swift fail-closed pairing authorization state machine now requires both local user confirmation and an authenticated peer confirmation before exposing an authorization state; it is state logic only, not cryptography. No Noise handshake, encryption, key storage, telephony adapters, SMS/call UI, or physical-device validation is complete. Do not distribute the current APK as a working phone relay.
