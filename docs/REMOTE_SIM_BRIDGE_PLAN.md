# Remote SIM bridge: iPhone client + Android 9 SIM host

Status: architecture and feasibility decision; not an implemented/verified feature.

## User goal

An iPhone 17, away from home and connected to the internet, must send and receive SMS through the SIM installed in a Samsung Galaxy A8 (SM-A530F/DS, stock Android 9) that remains powered on at home. The iPhone should also place and receive ordinary cellular calls using that SIM, with two-way conversation audio on the iPhone.

## Transport decision

The existing MPHN GATT transport is local-range BLE. It cannot connect an iPhone across the public internet to a Samsung at home. Keep local BLE for nearby pairing/maintenance, but add a separate, explicitly opt-in remote transport:

- Android establishes an outbound authenticated TLS WebSocket to a user-controlled relay. No inbound port forwarding is required at home.
- iPhone connects to the same relay over HTTPS/WSS.
- The relay routes opaque, end-to-end encrypted packets only; it must not hold message bodies, phone numbers, call audio, or decryption keys.
- Both apps pin the paired device identity; use the reviewed Noise-based secure channel only after FFI integration, SAS confirmation, replay protection, and key persistence are complete.
- No public relay means no remote connection over arbitrary distances. A self-hosted relay still needs a reachable host and internet; hosting/bandwidth may not be free. Never silently fall back to a vendor cloud.
- Android must show a persistent foreground-service notification while online. A8 battery optimization, Wi-Fi sleep, router outage, and force-stop can interrupt availability. iOS background availability is best-effort and may require APNs for incoming-call wake-up; do not promise delivery after force-quit without a supported push path.

## SMS feasibility on Galaxy A8 / Android 9

- Outgoing SMS: Android's SmsManager can submit a message through the selected SIM with explicit SEND_SMS permission and user consent. Dual-SIM selection and subscriptionId must be handled; the app must report submitted/sent/delivery states separately.
- Incoming SMS: receive SMS_DELIVER as the default SMS handler, or use SMS_RECEIVED with RECEIVE_SMS subject to platform and distribution-policy restrictions. For a reliable inbox and message history, implement the full default-SMS role flow and persist messages locally.
- The remote iPhone can request send, list/sync, and read operations only after pairing authorization and user opt-in. Never auto-send from arbitrary remote payloads; validate recipient, length, encoding, rate limits, and require an explicit send action in the iPhone UI.
- Android 9 supports the underlying telephony/SMS APIs. Real SIM, carrier, dual-SIM, and delivery-report behavior must be tested on the actual SM-A530F/DS.
- iOS does not grant third-party apps general access to the iPhone Messages database or arbitrary carrier SMS sending. The Android host SIM is the only carrier-SMS origin in this design.

## Cellular call feasibility

Call control and call audio are separate features.

- Android can receive telephony state and launch/answer/hang up calls only within the permissions, default-dialer/role, and user-interaction rules of its Android version. The remote iPhone UI can request actions, but Android must enforce local authorization and safety checks.
- Stock Android 9 on the Galaxy A8 cannot be assumed to expose cellular call uplink/downlink PCM to an ordinary app. CAPTURE_AUDIO_OUTPUT is privileged; a normal APK or Shizuku does not grant it. Do not mark remote two-way audio as supported.
- The existing CALL_AUDIO_ANDROID9.md documents a possible hardware experiment: A8 wired-headset audio routed through a correctly engineered full-duplex USB audio interface attached to iPhone USB-C. It requires CTIA mic bias/attenuation/isolation, simultaneous USB input/output support, iOS audio-session work, and real-call validation. No adapter/cable is certified yet.
- Without a verified audio bridge, the app may expose remote call control/state only, while audio remains on the Samsung. This does not satisfy the user's requested conversation experience and must be labelled incomplete.
- Root/system audio capture is not the default plan and must never be attempted on the user's handset without separate explicit approval.

## Implementation phases

1. **Remote secure transport**: relay protocol, device pairing, identity pinning, key confirmation, replay/expiry protection, reconnect queue, explicit remote-mode toggle, no telemetry.
2. **SMS**: Android default-SMS onboarding, SIM selection, inbound/outbound event model, local persistence, encrypted remote sync, iOS conversation UI, delivery states, abuse/rate controls.
3. **Call control**: Android telephony state, outgoing/incoming call actions, caller ID and state events, permission/role onboarding, reliable remote command acknowledgements.
4. **Audio research spike**: validate wired headset routing on A8, then full-duplex USB audio interface on iPhone 17. Only integrate if both directions pass repeatable real calls.
5. **Hardening**: Android 9 physical tests, iPhone 17 physical tests, background/reboot/network loss, dual-SIM, carrier failures, security review, packet capture, and documented privacy model.

## Acceptance tests

- A8 stays at home on Wi-Fi and power; iPhone on a different network can pair and exchange encrypted test messages.
- No private payload is sent before secure pairing and explicit consent.
- SMS sent from iPhone appears as sent by the A8's actual SIM; inbound SMS is delivered to iPhone with correct sender, timestamp, multipart ordering, and duplicate suppression.
- Disconnect/reconnect never duplicates an SMS; uncertain send state is displayed as unknown rather than retried blindly.
- Call control is tested separately from audio. Remote two-way audio is not accepted until both directions are measured in real cellular calls with screen locked and network interruption tests.
- Force-quit, power loss, Wi-Fi sleep, router reboot, SIM removal, no service, and low battery are shown as offline/unavailable states, not silently reported as connected.

## Current implementation gap

The existing app has only a diagnostic local BLE GATT prototype. It has no remote relay, secure channel integrated into the apps, SMS APIs/UI, telephony control, or call audio bridge. This document records the implementation boundary and phased plan; it is not evidence that those features are already working.
