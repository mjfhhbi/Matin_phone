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
| Payload | N | UTF-8 JSON for v1 control messages |

The frame codec validates magic, version, type range, exact payload length and the maximum size. It does not itself authenticate or encrypt frames. Production transport must wrap frames in an authenticated session before any private SMS/contact/call data is sent.

## Message types

- 1: pairing challenge
- 2: pairing proof
- 3: capability exchange
- 4: command
- 5: event
- 6: data page
- 7: acknowledgement
- 8: error

## Transport policy

BLE GATT is the baseline transport. Optional L2CAP and local Wi-Fi may be negotiated later. No public relay, cloud signaling, push wake-up, analytics or account service is part of the offline profile.

## Security gate

Do not ship this codec as a secure channel. Pairing, key agreement, replay protection, authenticated encryption, key rotation and secure local storage are separate mandatory implementation and test gates.
