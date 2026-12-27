# Upstream source and release record

Matin Phone uses the MIT-licensed open-source project [ehsatn/EZcall](https://github.com/ehsatn/EZcall) as its technical base. The source is included as a Git submodule at `vendor/EZcall`.

## Current pinned release

- Release: [android-0.1.81-0.1.58](https://github.com/ehsatn/EZcall/releases/tag/android-0.1.81-0.1.58)
- Exact tag commit: `ec57261d825beb30eb2aeb9e9cf207056506c8f6`
- Published: 2026-12-17
- Android Sender: 0.1.81 (Android 8+ / API 26)
- Android Receiver: 0.1.58 (Android 10+ / API 29)
- iPhone Receiver: iOS 16+
- Release notes: Shizuku status and permissions, Xiaomi/Redmi/POCO background guidance, bounded audio recovery, improved Bluetooth reconnect after network changes, and connection/response-time diagnostics.

### Official release APK checksums

| Asset | SHA-256 |
| --- | --- |
| `ezcall-sender-0.1.81-release.apk` | `4a5a5b2e64d5bd574f76f92d5315c32b8cf3d24012c6a04744900c46c9eae699` |
| `ezcall-sender-0.1.81-release-arm64.apk` | `fcaad48bbd6ccabc2741f90a590fae8461707d26c42ba88bab04d7da42e6ef06` |
| `ezcall-receiver-0.1.58-release.apk` | `fa60b9d96d16cc425738cfb25e7b92f338e776a849b4d65f7335eadb2ff19f19` |
| `ezcall-receiver-0.1.58-release-arm64.apk` | `29d82ed0d862968976c850d1cda29ae311d12deb1120018778fd98049363617d` |
| `SHA256SUMS.txt` | `a4d6d85762dba9103006e182e0082b5e8283a22acdb89f947d2cd6e946fd9785` |

These are upstream release artifacts, not Matin Phone builds. Do not redistribute them under the Matin Phone name or imply that they have passed our offline audit.

## Previous baseline

The repository previously pinned Sender 0.1.79 / Receiver 0.1.56 at commit `3a06702c911aadcea0dfff2b52a706a59733c038`. The pin was advanced to 0.1.81 / 0.1.58 on 2026-12-17 so subsequent CI validates the current upstream source.

## Offline policy

The current upstream release still contains internet-dependent features:
- Android call wake-up through a remote HTTPS push endpoint.
- Remote signaling/relay and TURN fallback.
- iOS APNs/PushKit wake-up and App Attest configuration.
- Optional remote diagnostic upload.

Those paths are not part of Matin Phone's strict offline scope. Preserve local BLE and approved local-network transport while disabling remote signaling, push, cloud diagnostics, and public relay fallback. Do not blindly remove Android's `INTERNET` permission because local TCP sockets may require it; enforce and test a local-destination allowlist in the application layer.

## Licensing

EZcall is MIT-licensed. Retain the original LICENSE and third-party notices in the submodule when creating and distributing derivative builds. Record Matin Phone modifications separately and do not imply that upstream code was authored by Matin Phone.
