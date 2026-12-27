# Matin Phone — Product Scope

## Product goal
Matin Phone is a free, privacy-first, device-to-device companion for Android and iOS. It is not limited to a specific phone pair. The product must not require an account, subscription, cloud relay, or paid server for its core local features.

## Compatibility strategy
Support is capability-based, not model-name-based. At pairing time each device advertises only capabilities that its OS version, hardware, permissions, and app role actually provide. The UI must never promise a feature that the platform does not expose.

### Android
- Android 8+ is the initial target for BLE pairing and supported local message/notification relay features, subject to runtime permissions and vendor background restrictions.
- Newer Android versions may expose additional call-audio capabilities on supported devices; validate by OS/API level and hardware.
- Android 8–12L call controls/notifications must not be described as two-way call-audio relay unless verified for that exact device.
- No root, bootloader unlock, hidden API, privileged permission, or firmware modification is required for the baseline product.

### iOS
- Support only iOS versions that can run the shipped app and its current SDK requirements.
- iOS public APIs do not provide unrestricted access to the native SMS inbox, silent carrier SMS sending, or arbitrary control of native cellular calls. The app must use supported user-mediated flows and clearly label unavailable features.
- BLE and local-network features must work without a cloud account. Background behavior is best-effort within Apple's lifecycle rules; do not promise permanent background execution.

## Free and offline requirements
- Core pairing and supported device-to-device functions work over local BLE and, where appropriate, a user-approved local network transport.
- No mandatory login, analytics upload, push provider, remote signaling, or cloud fallback.
- Any optional internet-dependent feature must be separately disabled by default and must never be required for core pairing.
- Do not remove the Android INTERNET permission blindly: local network sockets may require it. Enforce offline mode in the application networking layer and verify it with source audit and network tests.
- No subscription, message quota, or paid relay service in the core product.

## Capability matrix
Each feature has one of these states per device pair:
- Available: implemented and tested on that OS/device combination.
- Limited: a supported alternative exists, with the limitation explained in the UI.
- Unavailable: the operating system or hardware does not expose a safe public route.
- Experimental: isolated behind an explicit opt-in and not represented as stable.

## Engineering requirements
1. Maintain separate Android and iOS implementations behind a versioned, platform-neutral protocol.
2. Use BLE for discovery/pairing and negotiate a local transport when useful.
3. Encrypt paired-device traffic; authenticate pairing and support revocation.
4. Use bounded queues, resumable synchronization, deduplication, and reconnect backoff.
5. Keep sensitive message/call data on-device; redact logs.
6. Test a compatibility matrix across OS versions and multiple manufacturers, not only the original A8/iPhone 17 pair.
7. CI artifacts must be labeled as upstream/scaffold builds until the customized Matin Phone app is actually implemented and verified.

## Explicit non-goals
- Bypassing OS security boundaries or abusing private APIs.
- Guaranteeing SMS/call features on every phone regardless of OS restrictions.
- Claiming call audio works merely because call notifications or controls work.
- Depending on a public cloud relay while describing the app as fully offline.
