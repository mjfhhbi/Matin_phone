# Upstream source and release record

Matin Phone uses the MIT-licensed open-source project [ehsatn/EZcall](https://github.com/ehsatn/EZcall) as its technical base. The source is included as a Git submodule at `vendor/EZcall`, pinned to the exact commit for the release supplied by the user.

## Pinned release

- Release: [android-0.1.79-0.1.56](https://github.com/ehsatn/EZcall/releases/tag/android-0.1.79-0.1.56)
- Tag commit: `3a06702c911aadcea0dfff2b52a706a59733c038`
- Published: 2026-12-15
- Android Sender: 0.1.79
- Android Receiver: 0.1.56
- Release notes: when direct connectivity fails, this release can try additional relay servers; new relay endpoints can be added without another app update. The standard APKs target ARMv7 + ARM64; `-arm64.apk` packages are smaller ARM64-only builds.
- Release assets and SHA-256 digests:

| Asset | SHA-256 |
| --- | --- |
| [`ezcall-sender-0.1.79-release.apk`](https://github.com/ehsatn/EZcall/releases/download/android-0.1.79-0.1.56/ezcall-sender-0.1.79-release.apk) | `6af079f577cf60670b82f36b6044030562e6f74058db9889261f6347f69081f7` |
| [`ezcall-sender-0.1.79-release-arm64.apk`](https://github.com/ehsatn/EZcall/releases/download/android-0.1.79-0.1.56/ezcall-sender-0.1.79-release-arm64.apk) | `dcbd190624cfce4bae65ce33fd49ab9f8393ff3c50b05804b32b34b84f034525` |
| [`ezcall-receiver-0.1.56-release.apk`](https://github.com/ehsatn/EZcall/releases/download/android-0.1.79-0.1.56/ezcall-receiver-0.1.56-release.apk) | `a2e8abfef1d78faafbd2b21cb568199b35ea7977928122077e17fd536ab7d49e` |
| [`ezcall-receiver-0.1.56-release-arm64.apk`](https://github.com/ehsatn/EZcall/releases/download/android-0.1.79-0.1.56/ezcall-receiver-0.1.56-release-arm64.apk) | `b9b877ae2694a0afb939e7fabf1825b92cf00f097b59a3c6b6263d021069b2f4` |
| [`SHA256SUMS.txt`](https://github.com/ehsatn/EZcall/releases/download/android-0.1.79-0.1.56/SHA256SUMS.txt) | `2c876fd11c73113d6eae73635b6ca4c2e8ba9a48f8b67c984fac4610cb14e04d` |

Do not redistribute upstream APKs as Matin Phone builds. The release assets retain the upstream app identity and signing certificate.

## Offline policy

The release's additional relay-server fallback is an internet feature. It is intentionally out of scope for Matin Phone's fully offline mode. Keep local BLE available; do not configure cloud relay, PushKit wake-up, telemetry, or remote diagnostic upload. The app should clearly report when a local link is unavailable instead of silently falling back to the internet.

## Licensing and modifications

EZcall is MIT-licensed. Its original LICENSE and THIRD_PARTY notices are retained in the submodule. Keep those files when distributing derivative builds. Record Matin Phone changes separately and do not imply that upstream code was authored by Matin Phone.
