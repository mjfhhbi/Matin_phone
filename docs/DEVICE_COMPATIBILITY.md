# Target-device compatibility

## Samsung Galaxy A8 (SM-A530F/DS), Android 9

The pinned EZcall Sender release states Android 8+ as its baseline, so Android 9 meets the stated OS minimum. The handset must also support BLE peripheral advertising, have an active SIM, and expose the required telephony APIs. Those capabilities must be tested on the actual firmware; OS version alone does not prove them.

Expected candidate features:
- BLE local connection and pairing.
- SMS receive and send, after granting Android SMS permissions and validating the default SMS/provider behavior.
- Call-state notifications and supported telephony controls, after granting the relevant permissions.

Not promised:
- Two-way call audio. Upstream documents relayed SIM audio for Android 13+ and compatible hardware. Android 9 is below that baseline.
- Reliable background behavior after Android Settings → Force stop. The app must be reopened after force-stop.
- Operation if Bluetooth is disabled or Android terminates the foreground service.

## iPhone 17, iOS 26

The upstream app lists iOS 16+ as its minimum, so iOS 26 meets the stated OS floor. iOS build-from-source requires Xcode, signing/provisioning, and a Mac. The App Store app is upstream-branded; a Matin Phone-branded build requires separate source changes and signing.

iOS background BLE restoration is best-effort. Force-quitting the iOS app can prevent normal background relaunch. Internet PushKit wake-up is not compatible with the project's strict offline requirement and must not be relied upon.

## Network policy

- BLE is the intended local transport.
- A local Wi-Fi/hotspot path may be evaluated for data/audio where supported, but must not route through the internet.
- Internet relay servers, APNs/PushKit remote wake-up, cloud accounts, analytics and remote diagnostic upload are excluded from the offline build.

## Acceptance tests

1. Pair over BLE with no SIM-data/Wi-Fi internet access.
2. Receive an SMS on the Samsung and confirm it appears on the iPhone.
3. Send a test SMS from the iPhone and confirm the Samsung SIM sends it.
4. Place a call and verify caller ID/state notification.
5. Test incoming call answer and reject from the iPhone.
6. Verify that all SMS and call content stays on the two devices.
7. Repeat with screen locked, app in background, Bluetooth toggled, and after reboot.
8. Test call audio only as a separate experiment; record each direction independently.
