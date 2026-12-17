# Matin Phone 📱

Offline companion app for using an Android phone's SIM messaging and call controls from an iPhone over a local Bluetooth Low Energy (BLE) link.

## Current scope

This repository is the initial project scaffold. It is **not yet a working SMS/call relay** and no APK/IPA is published.

### Target devices
- Android host: Samsung Galaxy A8 (SM-A530F/DS), Android 9
- iOS client: iPhone, iOS 16 or later

### Planned milestones
1. Establish an authenticated BLE connection and exchange protocol frames.
2. Relay incoming SMS notifications from Android to iOS.
3. Send SMS requests from iOS to Android and return delivery/result status.
4. Relay call-state notifications and implement supported answer/reject/end controls.
5. Add reconnect, background operation, diagnostics, and device testing.

## Important platform limitation

Two-way cellular call audio is **not promised**. Android 9 and iOS do not provide a general supported way for an ordinary third-party app to turn an iPhone into a Bluetooth HFP headset for another phone's SIM call. This must be evaluated separately and cannot be inferred from successful BLE messaging.

## Privacy and connectivity

The intended design uses BLE locally and does not require cloud services or internet access. Do not add analytics, remote notification services, or upload personal SMS/call data.

## Build status

See [docs/STATUS.md](docs/STATUS.md). Android builds require Android Studio/Android SDK. iOS builds require Xcode on macOS.
