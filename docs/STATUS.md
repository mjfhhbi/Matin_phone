# Project status

## Source integration
- [x] Matin Phone repository initialized.
- [x] EZcall source pinned as a Git submodule to release `android-0.1.79-0.1.56`.
- [x] Release metadata and SHA-256 values recorded in [UPSTREAM.md](../UPSTREAM.md).
- [x] Target-device constraints documented.
- [ ] Build upstream Android Sender from this checkout (CI currently validating).
- [x] Document legacy iPhone 5/6 OS and API limitations.
- [x] Define measurable reconnect, message-latency and stability acceptance targets.
- [ ] Rebrand package/application identifiers for Matin Phone.
- [ ] Remove or hard-disable internet relay and remote wake-up paths.
- [ ] Implement Matin Phone-specific settings and UI.
- [ ] Build iOS app for simulator in CI.
- [ ] Sign/install on iPhone (requires Apple signing/provisioning and physical-device test).

## Device validation
- [ ] Confirm BLE peripheral advertising on Samsung SM-A530F/DS Android 9.
- [ ] Pair iPhone 17 to Android Sender.
- [ ] Verify incoming SMS delivery.
- [ ] Verify SMS sending from iPhone through Samsung SIM.
- [ ] Verify incoming call notification and answer/reject/dial controls.
- [ ] Verify lock-screen and background reconnection behavior.
- [ ] Test after Bluetooth off/on, app swipe-away, reboot, and force-stop.
- [x] Documented Android 9 call-audio API restrictions and external analog duplex experiment.
- [ ] Test any audio workaround on the physical A8; no software-only Android 9 solution is currently verified.

The initial Android CI failures were traced to SDK installation/pipe handling and corrected. The latest cross-platform workflow now builds Android Sender/Receiver and the iOS simulator app and runs protocol checks. No APK/IPA has yet been confirmed successful, signed for distribution, or tested on the physical target phones. A green source integration is not proof of runtime compatibility.
