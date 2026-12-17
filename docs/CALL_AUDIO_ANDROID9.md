# Call-audio feasibility on Android 9 (Galaxy A8 SM-A530F)

## Decision

Do not promise software-only, two-way SIM-call audio on stock Android 9. Keep SMS and call controls independent from audio so a failed audio experiment cannot break the reliable BLE features.

The upstream EZcall release explicitly supports call-audio relay only on Android 13+ compatible devices. On Android 8 through 12L, its documented behavior is to keep call audio on the Sender. This is a supported-product boundary, not merely a Bluetooth speed setting.

## Why ordinary app APIs are blocked

Android's `MediaRecorder.AudioSource.VOICE_CALL`, `VOICE_UPLINK` and `VOICE_DOWNLINK` require `CAPTURE_AUDIO_OUTPUT`. Android documents this permission as reserved for system components and unavailable to ordinary third-party apps. Android 9 also gives the carrier call priority over ordinary audio capture. A normal APK, Shizuku shell permission, or changing sample rate does not grant this privileged access.

Sources:
- https://developer.android.com/reference/android/media/MediaRecorder.AudioSource
- https://developer.android.com/media/platform/sharing-audio-input
- https://developer.android.com/reference/android/Manifest.permission#CAPTURE_AUDIO_OUTPUT

## Experimental paths, in order

### A. External analog duplex bridge (no root; hardware experiment)

Samsung's official SM-A530F specification confirms USB-C, Bluetooth 5.0 LE and a 3.5 mm earjack. A full-duplex analog bridge could in principle connect the A8 to a class-compliant USB audio interface on the iPhone 17's USB-C port. iOS-compatible USB audio interfaces are documented by manufacturers, but that does not prove a specific interface/cable will work with this cellular-call route. A full-duplex analog bridge could in principle connect:
- A8 headset output (remote caller audio) to a USB audio interface input on iPhone.
- iPhone USB audio interface output (user microphone audio) to the A8 headset microphone input.

This is not a simple passive headphone cable. It needs correct CTIA TRRS wiring, attenuation, DC-bias handling for the headset microphone, isolation against ground loops, and a USB audio interface that supports simultaneous input and output on iOS. The iOS app must open a full-duplex audio session and the Android call must actually route to the wired headset. A hardware prototype and live call test are required before claiming success.

This bypasses Android's restricted digital call-capture API, but may introduce echo, noise, latency, level mismatch, or call-routing incompatibility. No adapter is selected or certified yet. Reference: https://www.samsung.com/sg/business/smartphones/galaxy-a/galaxy-a8-sm-a530-sm-a530fzkdxsp/ and https://zoomcorp.com/en/us/news/usb-c_iphone/

### B. Root/system audio capture (high risk; not guaranteed)

A rooted Android 9 build might allow an engineering experiment with privileged audio permissions, systemless priv-app placement, permission allowlisting, and vendor audio policy/HAL inspection. Root by itself does not guarantee call uplink/downlink PCM access. Samsung's vendor audio HAL and SELinux policy may still block the route; firmware changes can break telephony, camera, biometrics, OTA updates, or boot.

This project must not unlock the bootloader, root, flash, or alter the user's handset without separate explicit approval. Do not present Shizuku alone as a fix for a signature/privileged permission.

### C. Bluetooth SCO / A2DP

Bluetooth SCO is designed for a phone-to-headset route. Android's AudioManager documentation says an ordinary app cannot take over SCO while the cellular Phone app owns the active call; the Phone app has priority. A2DP is playback-oriented and does not provide a two-way cellular call bridge to an iPhone app. Neither is a standalone software fix.

## Required validation before enabling an audio mode

1. Confirm the A8 routes an active cellular call to a wired CTIA headset.
2. Record remote-party downlink at the headset output.
3. Inject a low-level test signal into headset microphone input and confirm the remote party hears it.
4. Measure both directions separately for clipping, echo, noise and latency.
5. Connect the bridge to a class-compliant full-duplex USB audio interface and iPhone app.
6. Run at least 10 calls, including screen-locked and reconnect cases.
7. Enable the feature only when both directions pass; otherwise show "Audio stays on Samsung" and retain call controls.

## Product fallback

The dependable baseline remains encrypted local BLE for SMS, contacts and call-state/control. Local Wi-Fi may be evaluated only if a separate data/audio path is verified. Call conversation audio stays on the Samsung when the A8 cannot provide a valid relay route.

No internet relay, cloud audio, or remote wake-up is required for offline mode.
