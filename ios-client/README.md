# Matin Phone iOS Client

## Scope

This is an iOS 15+ discovery/client scaffold. It scans for the Matin Phone GATT service, connects to an Android Sender and reads the one-byte protocol version.

It does not read or send iPhone carrier SMS, access the native Messages database, control the iPhone Phone app, or relay call audio. It does not yet pair securely or exchange private data.

## Background Bluetooth behavior

- The app declares the `bluetooth-central` background mode and creates its central manager with a stable Core Bluetooth restoration identifier.
- The last explicitly selected Android peripheral UUID is persisted locally. When Bluetooth becomes available, the client attempts to retrieve and reconnect to that peripheral.
- If iOS terminates the app while it is eligible for Core Bluetooth state preservation/restoration, iOS may relaunch it for Bluetooth events and the client restores the peripheral, GATT discovery and notification subscription.
- Unexpected disconnects trigger reconnection attempts with bounded exponential backoff. A deliberate disconnect clears the remembered peripheral and disables automatic reconnection.
- Background BLE execution and restoration are system-managed and best-effort. They are not a permanent background process or a guarantee of uninterrupted connectivity.
- **Force Quit limitation:** when the user swipes the app away in the App Switcher, iOS suppresses automatic relaunch for Bluetooth events until the user opens the app again. Matin Phone does not attempt to bypass this platform rule.

The Release configuration explicitly uses the checked-in `Info.plist`, so `UIBackgroundModes = bluetooth-central` is retained in Release builds as well as Debug builds.

## Build

Open `MatinPhoneClient.xcodeproj` in Xcode and build the `MatinPhoneClient` scheme for an iOS 15+ device or simulator. For a physical iPhone, use a valid Apple signing team.

## First integration test

1. Run the Android Sender on a BLE-peripheral-capable Android phone.
2. Open Matin Phone Client on the iPhone and allow Bluetooth access.
3. Tap **جست‌وجوی گوشی اندرویدی**.
4. Select the discovered Sender.
5. The client should display protocol version `1`.

## Background restoration test

1. Pair/connect the two physical devices and verify the protocol version.
2. Put Matin Phone in the background normally (do not swipe it away).
3. Temporarily move the Android Sender out of range, then bring it back; verify reconnection.
4. With the app still backgrounded, allow iOS to suspend/terminate it under normal system conditions and verify whether a Bluetooth event causes state restoration.
5. Repeat after a deliberate disconnect; the client should not auto-reconnect until the user selects a device again.
6. Separately force-quit the iOS app from App Switcher; automatic relaunch is not expected. Reopen the app to resume.

These checks require a physical iPhone and Android Sender. A simulator build cannot prove background radio behavior.

This test proves only BLE discovery, GATT connection and a public version-byte read. It does not prove secure pairing, SMS, calls or audio.
