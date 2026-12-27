# Matin Phone wire protocol v1

This is an independent protocol implementation. EZcall is a feature/reference checklist only; it is not a runtime dependency.

## Frame

All integers are unsigned big-endian.

| Field | Bytes | Meaning |
|---|---:|---|
| Magic | 4 | ASCII `MPHN` |
| Version | 1 | `1` |
| Type | 1 | Message type |
| Sequence | 4 | Monotonic per-session sequence |
| Payload length | 4 | Payload bytes; maximum 1 MiB |
| Payload | N | Opaque bytes at the framing layer; application encoding is defined by the authenticated protocol profile |

The header is exactly 14 bytes. Decoders must reject an invalid magic value, unsupported version, unknown type, payload larger than 1 MiB, truncated header, declared-length mismatch, and trailing bytes. Integer fields are unsigned big-endian. Sequence numbers are scoped to a single authenticated session and must never wrap; establish a fresh session before exhaustion.

## Cross-platform conformance vector

Encoding type `5`, sequence `42`, and UTF-8 payload `ping` must produce exactly:

```text
4d50484e01050000002a0000000470696e67
```

Kotlin and Swift tests must assert this same byte sequence, not merely their own encode/decode round trip.

## Message types

- 1: pairing challenge
- 2: pairing proof
- 3: capability exchange
- 4: command
- 5: event
- 6: data page
- 7: acknowledgement
- 8: error

Message type identifiers are framing identifiers only. They do not authorize a message. The initial BLE discovery phase may expose only the protocol version and non-sensitive feature identifiers. Noise handshake messages are carried by a separately specified handshake transport. Application commands and private data types are rejected until mutual authentication and an encrypted session have completed.

## Transport policy

BLE GATT is the baseline transport. Optional L2CAP and local Wi-Fi may be negotiated later. No public relay, cloud signaling, push wake-up, analytics or account service is part of the offline profile.

## Security gate

The frame codec does not authenticate or encrypt frames. It is not a secure channel. Pairing, key agreement, replay protection, authenticated encryption, key rotation, peer authorization and secure local storage are separate mandatory implementation and test gates. Do not send SMS, contacts, caller IDs, call state, history or control commands through an unprotected frame.
