# Matin Phone architecture

## Source of truth

The initial placeholder frame protocol has been superseded. The implementation baseline is the pinned EZcall source in `vendor/EZcall`, using the upstream BLE GATT protocol and authenticated encrypted session described in `vendor/EZcall/docs/protocol-v1.md`.

Do not implement the earlier draft `protocol/frame.schema.json` as a parallel wire protocol. It is not interoperable with EZcall.

## Planned product delta

1. Keep the upstream local BLE pairing and authenticated transport.
2. Keep SMS, contacts and call control local to the Android SIM phone.
3. Disable internet relay, remote PushKit wake-up, cloud services and remote diagnostics in the offline build.
4. Rebrand Android and iOS UI/package metadata to Matin Phone after a source audit.
5. Preserve MIT and third-party notices.
6. Add target-specific capability reporting so unsupported audio is shown as unavailable, not as a failed/working feature.

## Trust boundaries

- QR pairing secret is a credential; display it only during explicit pairing.
- Require authenticated encryption before transmitting SMS, contacts or call metadata.
- Honor Android Sharing permissions per data category.
- Do not log message bodies, phone numbers, contact data or pairing secrets.
- No personal data leaves the two devices in offline mode.

## Platform constraints

Android 9 can meet the Sender baseline but does not meet the documented Android 13+ call-audio baseline. iOS background BLE restoration is best-effort; force-quit requires reopening. BLE is for control/data, not a generic iPhone HFP audio sink.
