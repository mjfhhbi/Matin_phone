# Architecture

Android is the SIM-owning host and exposes a BLE GATT service. iOS is the BLE central/client. The Android side is responsible for telephony permissions and SMS/call operations; iOS sends explicit requests and displays results.

## Transport
- BLE GATT, local only.
- Versioned JSON envelope (see protocol/frame.schema.json).
- Pairing/authentication must be implemented before transmitting private message content.
- Use bounded frames and chunking for payloads larger than the negotiated MTU.

## Platform constraints
- Android 9 permissions and background execution differ from current Android releases.
- iOS background BLE restoration is best-effort; force-quitting the app prevents normal background relaunch.
- BLE transports data/control, not cellular call audio.
- Call audio needs a separate feasibility investigation and must not be advertised as working until tested.

## Security requirements
- Never log SMS bodies, phone numbers, or contact data.
- Require explicit pairing and revoke/unpair support.
- Validate message type, version, size, and request identifiers.
