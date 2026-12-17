# Performance and stability requirements

This document defines measurable goals. They are acceptance targets, not claims that the target phones have already passed them.

## Product priorities

1. Keep the authenticated BLE link alive while the app and OS permit it.
2. Reuse a saved pairing credential. QR enrollment is a one-time operation unless the user unpairs or resets credentials.
3. Prefer reconnecting directly to the saved peripheral before starting a broad discovery scan.
4. Keep BLE callbacks, cryptography, database work and message parsing off the UI thread.
5. Use bounded queues, back-pressure and request IDs. Never let a disconnected link accumulate an unbounded queue.
6. Request the negotiated MTU and use the protocol's supported fragment size; do not assume the largest MTU is supported by the older handset.
7. Keep the local BLE path as the only transport in offline mode. Never silently fall back to cloud relays.
8. Avoid continuous aggressive scanning and busy polling. Use CoreBluetooth/Android callbacks and bounded retry backoff.

## Existing upstream mechanisms

The pinned EZcall release already contains authenticated BLE pairing, saved reconnect credentials, BLE GATT framing, MTU-aware transmission, a direct retry for a saved peripheral, adaptive link timing, and connection tests. These mechanisms should be preserved rather than replaced by an untested custom transport.

The wire protocol's current frame limit is 65,536 bytes. The protocol describes a server indication payload up to min(180, MTU - 3), with the central using the ordinary ATT payload limit and waiting for each write completion. Any tuning must remain interoperable with the pinned iOS and Android implementations.

## Acceptance targets for the Matin Phone build

Measure on the actual Galaxy A8 and iPhone 17, with Wi-Fi/mobile data disabled and Bluetooth enabled:

| Test | Goal |
| --- | --- |
| Reconnect after a short BLE interruption, both apps foreground | p95 ≤ 3 seconds |
| Receive an SMS after Android has received it | p95 ≤ 1.5 seconds to render on iPhone |
| UI responsiveness during sync of 5,000 SMS records | No main-thread disk/network/crypto work; no ANR or visible freeze |
| Sustained link | 30-minute session with no app crash, ANR, or unbounded memory/queue growth |
| Recovery | Recover after Bluetooth off/on without rescanning QR |
| Data integrity | No missing or duplicated SMS after a complete sync; interrupted sync must not replace the last complete snapshot |
| Background | Test separately with screen locked, app backgrounded, app swiped away, and Android Force Stop; document OS-imposed limits |

A first-time QR pairing may take longer than a saved reconnection. Do not conflate first pairing with reconnect latency.

## Performance test report format

For each run record:
- Android model, firmware, Android version, battery state and Bluetooth state.
- iPhone model and iOS version.
- RSSI and negotiated ATT MTU if available.
- Time from scan start to GATT connection, authenticated session, first ping/pong and first SMS render.
- Median, p95 and maximum latency over at least 30 repeated reconnects.
- Number of disconnects, retries, failed frames, duplicates, missing messages and UI stalls.
- Whether the app was foregrounded, backgrounded or the screen was locked.

Never include message bodies, phone numbers, contacts, QR secrets or pairing keys in a report.

## Important limits

Radio interference, distance, battery optimization, OS background scheduling and vendor Bluetooth firmware affect latency. No app can guarantee a fixed connection time on every phone. Do not claim "instant", "zero lag", or "never hangs" until repeated device tests support the claim.
