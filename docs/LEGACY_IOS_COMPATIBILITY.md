# Legacy iPhone compatibility plan

## Current supported build target

The practical iOS target for the current upstream Receiver is **iOS 16 or later**. The reduced Matin Phone build removes optional app-extension embedding and restricted entitlements for a free sideload route, but it does not yet backport the source to iOS 15.

## Why iOS 15 is not ready

CI now includes a non-blocking iOS 15 deployment-target probe. Its result must be reviewed separately; even a successful deployment-target build would not prove runtime compatibility. The known source-level blockers include:

- `ContinuousClock`, `Duration` and `OSAllocatedUnfairLock` are used by call-audio and controller timing code.
- `PhotosPicker`, `PhotosPickerItem` and VisionKit `DataScannerViewController` require newer OS APIs.
- AppIntents/Siri and several widget/live-activity files use iOS 16+ APIs such as `LocalizedStringResource`.
- Additional call-audio and scanner code needs a real compatibility layer, not only a lower deployment-target number.

A future iOS 15 variant would need a tested monotonic-clock/lock shim, a legacy QR scanner or manual pairing flow, and a reduced audio/widget/Siri UI. It must be built and tested independently before iOS 15 can be advertised.

## Older iPhone implications

- iPhone 5: limited to iOS 10.3.4 and 32-bit ARM. It is not a realistic target for this modern Swift/SwiftUI codebase.
- iPhone 6: limited to iOS 12.5.8; below the current iOS 16 target.
- iPhone 6s, iPhone 7 and first-generation iPhone SE: limited to iOS 15; not supported by the current build.
- iPhone 8, iPhone X, iPhone SE (2nd generation) and newer can run iOS 16; they are the next practical older-iPhone cohort, subject to device testing.

## Reduced iOS feature set

For the iOS 16+ sideload build:
- BLE remains the required wireless transport.
- Local Wi-Fi may be used for peer-to-peer high-bandwidth transport.
- Optional app extensions are not embedded.
- The main app uses app-local Application Support as a fallback for cached relay passcodes.
- Restricted App Groups, APNs and App Attest entitlements are not included in the free-sideload entitlement file.
- PushKit and other internet-dependent runtime paths still need to be disabled in the strict-offline patch.

## Free installation path

CI is being prepared to package an unsigned device IPA. The IPA is not directly installable; each iPhone user must re-sign it on their own computer with a personal Apple ID using AltStore or a similar sideload tool. This avoids the project owner paying for App Store distribution, but it is not a one-tap App Store install and free signing has periodic refresh limits. The actual IPA still needs to be built and installation-tested.

## Current state

iOS 16+ simulator build and Swift protocol fixtures have passed in an earlier run. The latest pipeline now builds an iOS 16+ device app and packages it as an unsigned IPA. The build and sideload installation are not yet verified on a physical iPhone.
