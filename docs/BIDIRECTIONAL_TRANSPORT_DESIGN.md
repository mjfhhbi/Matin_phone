# Bidirectional BLE transport design

## Purpose

This document defines the first bidirectional transport for Matin Phone. It is an independent design informed by public interoperability patterns, not copied source code or a runtime dependency.

The first BLE topology is intentionally asymmetric while the application protocol is bidirectional:

- Android is the BLE GATT peripheral/server.
- iPhone is the BLE central/client.
- iPhone sends bytes to Android by writing the Android RX characteristic.
- Android sends bytes to iPhone by notifying the Android TX characteristic.
- Either device can later initiate application requests after the authenticated session is established.

The iPhone Sender requirement is application-level; it does not require the iPhone to become the GATT peripheral in the first release.

## Android 9 transport decision

The Galaxy A8 target runs Android 9 (API 28). The baseline therefore uses GATT and must not require LE credit-based L2CAP CoC. A future optional L2CAP transport may be evaluated on Android 10+ devices, but it must carry the same authenticated byte stream and must not be required for core features.

## GATT service layout

Matin Phone uses its own UUIDs, not UUIDs copied from other projects.

| Characteristic | Android GATT properties | Direction | Purpose |
|---|---|---|---|
| Protocol version | READ | Android → iPhone | Pre-auth discovery |
| RX stream | WRITE, WRITE_WITHOUT_RESPONSE | iPhone → Android | Diagnostic frames now; handshake and encrypted records only after secure-channel integration |
| TX stream | NOTIFY | Android → iPhone | Diagnostic frames now; handshake and encrypted records only after secure-channel integration |
| TX CCCD | Descriptor | iPhone subscribes | Enables TX notifications |

The current iOS client uses write-with-response. The Android service currently supports one active peer and uses the default ATT payload size for its fixed diagnostic TX frame.

## Stream framing over GATT

ATT packet boundaries are not application-message boundaries. The Kotlin and Swift stream reassemblers accumulate arbitrary chunks, validate the MPHN header and declared payload length, and emit only complete frames. Malformed headers clear buffered state and cause the caller to reject the stream.

Production transport still needs:
1. Negotiated MTU handling and chunk sizing in both directions.
2. Bounded outbound queues and notification/write pacing.
3. Partial-frame timeout and stale-frame cleanup.
4. Explicit back-pressure and disconnect recovery.
5. Application acknowledgements distinct from GATT write/notification completion.

The current iOS write path uses CoreBluetooth's maximum write-with-response length and sends chunks sequentially. The fixed diagnostic frame fits in the default ATT payload. Android TX currently sends a fixed 18-byte diagnostic frame, which fits the minimum MTU 23 payload (20 bytes).

## Bidirectional application semantics

When secure application messaging is implemented:
- Sequence counters must be independent per direction and per authenticated session.
- A sender must never reuse a sequence number; the receiver must reject duplicates and replays.
- Request IDs must correlate responses independently of transport direction.
- Either peer may initiate bounded requests.
- Events are unsolicited messages and require explicit acknowledgements where reliable delivery is required.
- The receiver must deduplicate retried commands using authenticated request IDs.
- Disconnect must clear partial chunks, in-flight writes and session-scoped counters.
- Urgent call-state events may be prioritized over bulk sync without reordering bytes inside an active frame.

These are requirements, not claims about the current implementation.

## Security gates

- GATT characteristics are transport only; their existence does not authorize application messages.
- Current diagnostic ping frames are non-sensitive and are deliberately discarded after parsing.
- No SMS, contacts, caller IDs, call state, history, commands or other private content may traverse this transport until a reviewed handshake and authenticated encrypted record layer are implemented.
- Do not rely on Bluetooth bonding or link-layer encryption as the sole security boundary.
- RX writes must remain length-bounded, rate-limited and validated before dispatch.
- Pairing authorization and peer identity must be bound to the cryptographic session, not a BLE address.
- Do not log plaintext, tokens, phone numbers, key material or decrypted payloads.

## Required acceptance tests

1. iOS discovers RX/TX, enables TX notifications, reads version and writes a known non-sensitive test vector.
2. Android receives and validates the write; iOS receives Android's notification vector.
3. Test write-with-response and (separately) paced write-without-response.
4. Test MTU 23 fallback, larger MTUs, multi-chunk frames, malformed lengths, stalled partial records and disconnect mid-frame.
5. Test independent iPhone-initiated request and Android-initiated event, with correlated response and acknowledgement in each direction after encryption exists.
6. Repeat on Galaxy A8 Android 9 and iPhone 17 with internet disabled. CI is not a substitute for physical BLE validation.

## Current implementation truth

The Android service now exposes version READ, RX WRITE/WRITE_WITHOUT_RESPONSE, TX NOTIFY and the TX CCCD. It reassembles incoming RX writes and discards unauthenticated frames. On subscription it sends one fixed MPHN diagnostic ping through TX.

The iOS client discovers these characteristics, subscribes to TX, reads the protocol version, reassembles notifications and discards parsed unauthenticated frames. A user-triggered UI action sends a fixed diagnostic ping to Android using write-with-response and sequential chunks. The app links the shared Swift protocol package; the Android app compiles the shared Kotlin core.

This is source-level transport integration only. CI builds and unit tests must pass on the exact commit, then the path must be physically tested on the target devices. It is not SMS/call relay functionality, is not encrypted, and must not carry private data.
