# Project status

## Source integration
- [x] Matin Phone repository initialized.
- [x] EZcall source pinned as a Git submodule to release `android-0.1.79-0.1.56`.
- [x] Release metadata and SHA-256 values recorded in [UPSTREAM.md](../UPSTREAM.md).
- [x] Target-device constraints documented.
- [ ] Build upstream Android Sender from this checkout.
- [ ] Rebrand package/application identifiers for Matin Phone.
- [ ] Remove or hard-disable internet relay and remote wake-up paths.
- [ ] Implement Matin Phone-specific settings and UI.
- [ ] Build/sign iOS app with Xcode.

## Device validation
- [ ] Confirm BLE peripheral advertising on Samsung SM-A530F/DS Android 9.
- [ ] Pair iPhone 17 to Android Sender.
- [ ] Verify incoming SMS delivery.
- [ ] Verify SMS sending from iPhone through Samsung SIM.
- [ ] Verify incoming call notification and answer/reject/dial controls.
- [ ] Verify lock-screen and background reconnection behavior.
- [ ] Test after Bluetooth off/on, app swipe-away, reboot, and force-stop.
- [ ] Evaluate call audio separately; Android 9 is below the documented Android 13+ requirement.

No APK/IPA has been built or tested on the physical target phones by this repository workflow yet. A green source integration is not proof of runtime compatibility.
