# Matin Phone iOS Client

## Scope

This is an iOS 15+ discovery/client scaffold. It scans for the Matin Phone GATT service, connects to an Android Sender and reads the one-byte protocol version characteristic.

It does not read or send iPhone carrier SMS, access the native Messages database, control the iPhone Phone app, or relay call audio. It does not yet pair securely or exchange private data.

## Build

Open `MatinPhoneClient.xcodeproj` in Xcode and build the `MatinPhoneClient` scheme for an iOS 15+ device or simulator. For a physical iPhone, use a valid Apple signing team.

## First integration test

1. Run the Android Sender on a BLE-peripheral-capable Android phone.
2. Open Matin Phone Client on the iPhone and allow Bluetooth access.
3. Tap **جست‌وجوی گوشی اندرویدی**.
4. Select the discovered Sender.
5. The client should display protocol version `1`.

This test proves only BLE discovery, GATT connection and a public version-byte read. It does not prove secure pairing, SMS, calls or audio.
