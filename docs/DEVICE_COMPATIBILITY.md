# Matin Phone device compatibility

This matrix is a development target, not a claim that the devices have passed physical testing.

## Planned device roles

| Device | Role | Planned support | Current verification |
|---|---|---|---|
| Samsung Galaxy A8 2018 / SM-A530F/DS / Android 9 | Sender with SIM | Android BLE GATT peripheral, SMS/call source | Not physically tested |
| Recent Xiaomi Android phone with SIM | Sender with SIM | Same Android Sender app, subject to OEM BLE/background restrictions | Not physically tested |
| iPhone 17 / iOS 26 | Receiver | iOS CoreBluetooth client | No physical test |
| iPhone 7 / iOS 15.x | Receiver | iOS deployment target 15.0 | Compatibility target only; not installed or tested |

## Intended topology

One Android phone contains the SIM and stays nearby. One or more iPhones connect directly to it over Bluetooth LE. The iPhone client is intended to display and control the Android phone's supported SMS and call functions without requiring a SIM in the iPhone.

The first release should validate one Android Sender and one iPhone Receiver. Multiple iPhones are a design goal, but simultaneous BLE central connections must be tested on each Android OEM before enabling that feature by default.

## Samsung Galaxy A8 (SM-A530F/DS), Android 9

Android 9 meets the Android app's planned minimum API level (26). The handset must also support BLE peripheral advertising, have an active SIM, and expose the required telephony APIs. OS version alone does not prove these capabilities.

Candidate features after permission and device tests:
- BLE local connection and pairing.
- SMS receive and send through the Android SIM.
- Call-state notifications and supported telephony controls.

Not promised:
- Two-way call audio. Android 9 is below the documented baseline for upstream relayed SIM audio (Android 13+ and compatible hardware).
- Reliable background behavior after Android Settings → Force stop. The app must be reopened after force-stop.
- Operation if Bluetooth is disabled or Android terminates the foreground service.

## Recent Xiaomi Android phones

The planned Android minimum is API 26, but Xiaomi background execution and autostart policies vary by model and OS release. Battery optimization may need a user-approved exception. Do not assume one Xiaomi model's test proves all Xiaomi models.

## iPhone 17, iOS 26

The iOS client target is iOS 15+. iPhone 17 is within that target. Physical build, signing and installation are not yet verified.

## iPhone 7, iOS 15.x

iPhone 7 is an iOS 15-era target and is included in the deployment target. Compatibility is not proven until the app builds against the minimum deployment target and is installed and tested on a physical iPhone 7.

## Platform boundaries

- An iPhone app cannot use public iOS APIs to read the iPhone's private native SMS inbox or send arbitrary carrier SMS from the iPhone SIM.
- The intended SMS source and carrier connection are the Android Sender's SIM and telephony service.
- The iPhone app may display Android-originated SMS inside Matin Phone and send an instruction to the Android Sender to transmit an SMS.
- The iPhone app cannot replace Apple's Phone app or guarantee cellular call audio routing to/from a third-party app.
- Android 9 on the Galaxy A8 is not a supported basis for promising bidirectional call-audio relay. Call notification, call control and audio must be tested as separate capabilities.
- Background BLE behavior is subject to iOS lifecycle policy and Android OEM battery management. A force-quit iOS app cannot be promised to reconnect or alert continuously.

## Network policy

- BLE is the intended local transport.
- A local Wi-Fi/hotspot path may be evaluated for larger transfers, but must not route through the internet.
- Internet relay servers, APNs/PushKit remote wake-up, cloud accounts, analytics and remote diagnostic upload are excluded from the offline build.

## Acceptance sequence

1. Build and install Android Sender on a SIM-equipped Android device.
2. Build and install the iOS client on iPhone 17.
3. Discover, connect and read the Matin Phone protocol version over BLE.
4. Repeat on iPhone 7 with its actual installed iOS version.
5. Complete authenticated pairing and encrypted reconnect.
6. Verify SMS receive and send using Android SIM.
7. Verify incoming call event and permitted call controls.
8. Test background/locked-screen behavior and reconnect on every target OEM.
9. Test two iPhones paired to one Android Sender and revoke one pairing independently.
10. Capture traffic with public internet disabled and verify no cloud or public network dependency.
