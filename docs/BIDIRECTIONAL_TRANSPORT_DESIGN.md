# Bidirectional BLE transport design

## Purpose

This document defines the first bidirectional transport for Matin Phone. It is an independent design informed by public interoperability patterns (including Tether's documented GATT RX/TX split), not copied source code or a runtime dependency.

The product protocol is bidirectional even while the first BLE topology is asymmetric:

- Android is the BLE GATT peripheral/server.
- iPhone is the BLE central/client.
- iPhone sends bytes to Android by writing the Android RX characteristic.
- Android sends bytes to iPhone by notifying the Android TX characteristic.
- Both devices may independently initiate application requests after the authenticated session is established.

This distinction is essential: "iPhone Sender" means the iPhone can initiate authenticated application messages and commands; it does not mean the iPhone becomes the GATT peripheral in the first release.

## Android 9 transport decision

The Galaxy A8 target runs Android 9 (API 28). The first transport must therefore use GATT only. Do not require LE credit-based L2CAP CoC for this device. A future optional L2CAP transport may be evaluated on Android 10+ devices, but it must carry the same authenticated byte stream and must not be required for core SMS/call-event features.

## GATT service layout

Use Matin Phone-owned UUIDs; never reuse Tether UUIDs.

| Characteristic | Android GATT properties | Direction | Purpose |
|---|---|---|---|
| Protocol version | READ | Android → iPhone | Existing pre-auth discovery only |
| RX stream | WRITE, WRITE_WITHOUT_RESPONSE | iPhone → Android | Handshake records and, only after secure session, authenticated records |
| TX stream | NOTIFY | Android → iPhone | Handshake records and, only after secure session, authenticated records |
| TX CCCD | READ/WRITE descriptor | iPhone subscribes | Enables TX notifications |
| Wake hint (optional later) | NOTIFY + CCCD | Android → iPhone | Non-sensitive wake signal only; never carries private payload |

The first implementation should use write-with-response for handshake/control until MTU negotiation and flow control have been physically tested. Write-without-response may be enabled later for throughput only with explicit pacing, queue bounds and drop/recovery behavior.

## Stream framing over GATT

ATT packet boundaries are not application-message boundaries. Implement a bounded stream adapter:

1. Negotiate the effective MTU and derive the maximum ATT value size (MTU minus 3).
2. Split the authenticated byte stream into chunks no larger than the negotiated value size.
3. Reassemble in order on the receiver; reject overflow, invalid lengths, impossible state transitions and stale partial records.
4. Bound memory per peer and set a short partial-record timeout. Disconnect and reset the transport on malformed or stalled streams.
5. Apply back-pressure: one bounded outbound queue per direction, a single in-flight GATT write/notification where required by the platform, and explicit completion handling.
6. Never assume a GATT write callback or notification means the remote application processed a message; application acknowledgements are separate protocol messages.

Chunk boundaries must not change the MPHN frame bytes. Do not create a second framing format inside the stream adapter unless a measured platform constraint requires it and a new versioned spec is added.

## Bidirectional application semantics

- Sequence counters are independent per direction and per authenticated session.
- A sender never reuses a sequence number; a receiver rejects duplicates, replays and unexpected gaps according to the secure transport's record rules.
- Request IDs are unique within a session and correlate responses independently of transport direction.
- Either peer may have multiple bounded in-flight requests; responses do not consume the other direction's request namespace.
- Events are unsolicited messages and require explicit acknowledgements where reliable delivery is required.
- The receiver deduplicates retried commands using authenticated request IDs and a bounded replay/deduplication cache.
- Priority queues may prioritize urgent call-state events over bulk sync pages without reordering records inside an already-started stream record.
- Disconnect clears all partial chunks, in-flight transport writes and session-scoped counters. A new authenticated session starts fresh counters.

## Security gates

- The GATT characteristics are transport only; their existence does not authorize application messages.
- Before a verified handshake, only protocol discovery and the standard handshake records may traverse RX/TX. No SMS, contacts, caller IDs, call state, history, commands or other private content.
- After handshake, all application records must be authenticated and encrypted by the selected reviewed secure-channel implementation. Do not rely on Bluetooth bonding or link-layer encryption as the sole security boundary.
- RX writes must be length-bounded, rate-limited and validated before allocation or dispatch.
- Pairing authorization and peer identity must be bound to the cryptographic session, not a BLE address.
- Do not log plaintext, tokens, phone numbers, key material or decrypted payloads.

## Required implementation and acceptance tests

1. iOS discovers RX and TX, enables TX notifications, reads version, and can write a known non-sensitive handshake test vector to RX.
2. Android receives and validates the write callback, then sends a test response through TX notification; iOS receives exact expected bytes.
3. Test both write-with-response and (separately) paced write-without-response.
4. Test MTU 23 fallback, negotiated larger MTUs, multi-chunk frames, empty and maximum permitted records, malformed length, out-of-order chunks, duplicate chunks, stalled partial records and disconnect mid-record.
5. Test simultaneous independent iPhone-initiated request and Android-initiated event, with correlated response and acknowledgement in each direction.
6. Repeat on Galaxy A8 Android 9 and iPhone 17 with internet disabled. Unit/CI success is not a substitute for physical BLE validation.

## Current implementation truth

A cross-platform pure stream reassembler now exists in `android-core` and `ios-core`, with tests for every two-part split of a frame, multiple frames in one input chunk, incomplete-frame buffering, malformed headers and reset behavior. It accepts arbitrary byte-stream chunks and emits only complete MPHN frames.

The stream reassembler is not yet connected to CoreBluetooth or Android GATT. The Android prototype still exposes only a readable version characteristic; it has no RX write characteristic or TX notification characteristic. The iOS client still only reads the version characteristic and has no write/notification path. Therefore the prototype must not be described as supporting iPhone-initiated application data until the GATT characteristics, bounded queues, notification subscription, write pacing and physical-device tests are implemented.
