# Tether reference evaluation

Reviewed against the public `amirwmr/tether` repository on 2026-12-19. Tether is an architectural reference only. Matin Phone remains a clean-room implementation: do not copy Tether source files, UUIDs, wire protocol, cryptographic construction, app identity, or runtime dependencies.

## Compatibility findings

- Tether's README advertises Android 8+ and iOS 16+. Its Android app declares `minSdk = 26`, so the Galaxy A8 on Android 9/API 28 meets the Android minimum.
- Tether's Swift package declares iOS 16 as its minimum. That excludes the iPhone 7 when it is limited to iOS 15. The iPhone 17 on iOS 26 meets the stated minimum.
- Tether's Android BLE peripheral starts L2CAP only on API 29+ and provides a GATT fallback. The Galaxy A8/API 28 therefore uses GATT; Matin Phone must not require L2CAP for its baseline.
- Tether documents an RX-write / TX-notify GATT fallback, chunked as a byte stream with ATT MTU minus 3. This supports the general architecture chosen in `BIDIRECTIONAL_TRANSPORT_DESIGN.md`, but Matin Phone must define its own UUIDs, stream adapter, queue limits, framing and tests.

## Capabilities and privileged integration

- Tether's README advertises relayed SMS, contacts, call history, CallKit call controls, and two-way call audio on Android phones that permit it.
- Its architecture includes a separate Android Shell Helper for call audio and certain network controls. The Android app includes an ADB library and `WRITE_SECURE_SETTINGS` permission. This is materially more privileged than a simple BLE-only relay.
- Tether's own SECURITY.md warns that on Android 8–10, enabling `adb tcpip` exposes the ADB daemon on every network interface. Matin Phone must not silently enable TCP ADB, leave debugging exposed, or require this helper for its core offline SMS path.
- Android 9 call-audio support must not be inferred from Tether's broad compatibility badge. The README qualifies audio support by what each Android phone permits; Galaxy A8 physical validation is still required.

## Security and licensing

- Tether's LICENSE is MIT. This does not change Matin Phone's clean-room decision: use documented interoperability ideas only, not copied implementation code.
- Tether's public protocol describes P-256 ECDH, HKDF-SHA256 and AES-256-GCM records, with per-direction counters and an out-of-band QR pairing token. This is a separate custom protocol, not a Noise implementation.
- The reviewed README, SECURITY.md and protocol document do not establish an independent security audit. Do not treat the presence of end-to-end encryption or a published protocol as proof of audited security.
- Matin Phone will keep its own versioned protocol and will not adopt Tether's cryptographic construction as a shortcut. Its secure-channel selection still requires a reviewed implementation, key-lifecycle analysis, official vectors, cross-platform interoperability and independent review evidence.

## Source references

- [Tether README](https://github.com/amirwmr/tether/blob/main/README.md)
- [Tether Android build configuration](https://github.com/amirwmr/tether/blob/main/android/app/build.gradle.kts)
- [Tether iOS Swift package manifest](https://github.com/amirwmr/tether/blob/main/Package.swift)
- [Tether Android BLE peripheral](https://github.com/amirwmr/tether/blob/main/android/app/src/main/java/app/tether/link/BlePeripheral.kt)
- [Tether Android manifest](https://github.com/amirwmr/tether/blob/main/android/app/src/main/AndroidManifest.xml)
- [Tether security notes](https://github.com/amirwmr/tether/blob/main/SECURITY.md)
- [Tether wire protocol](https://github.com/amirwmr/tether/blob/main/protocol/PROTOCOL.md)
- [Matin Phone bidirectional transport design](BIDIRECTIONAL_TRANSPORT_DESIGN.md)

## Decision

Reuse only the high-level engineering lesson that a bidirectional application protocol can run over an asymmetric BLE GATT central/peripheral topology, with L2CAP optional on newer Android versions. Keep GATT mandatory for Android 9, keep the iPhone 7/iOS 15 target in the compatibility matrix, and do not adopt Tether's ADB helper or crypto protocol.