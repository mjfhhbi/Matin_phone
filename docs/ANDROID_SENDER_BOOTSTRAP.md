# Android Sender bootstrap

## Scope of this increment

This increment creates a separate Android application project with a minimum SDK of 26 (Android 8). It starts a foreground service, registers a small Matin Phone GATT service and advertises its service UUID.

The only readable GATT value is the protocol version byte. The scaffold intentionally does not expose SMS, contacts, caller IDs, call controls, pairing secrets or arbitrary command writes. It is not a phone relay and must not be presented as one.

## Build

From the repository root:

```sh
cd android-sender
gradle :app:assembleDebug
```

The generated debug APK is under `android-sender/app/build/outputs/apk/debug/`.

## Device checks

1. Install on an Android 8+ device with BLE peripheral advertising support.
2. Open Matin Phone Sender and grant Bluetooth/notification permissions when requested.
3. Start the Bluetooth service.
4. Verify that the service UUID is advertised and that a BLE central can discover it.
5. Connect and read the version characteristic; expected value is one byte: `0x01`.
6. Stop the app/service and verify advertising stops.

Some Android phones do not support BLE peripheral mode even when they support BLE central mode. Runtime detection and physical testing are mandatory.

## Security and privacy gate

Do not add private-data characteristics or telephony commands until the authenticated pairing/session layer in `protocol/SECURITY_V1.md` is implemented and tested across Kotlin and Swift. A GATT connection alone is not trusted pairing.

## Current limitations

- No iOS app/client exists yet.
- No SMS or call APIs are connected.
- No call audio relay exists.
- No multi-client trust store exists yet.
- Android 8+ is a build target; OEM BLE and telephony behavior still requires device tests.
