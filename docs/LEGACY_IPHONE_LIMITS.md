# iPhone 5 / iPhone 6 compatibility and sender-role feasibility

## Device OS ceilings

- iPhone 5: maximum iOS 10.3.4.
- iPhone 6: maximum iOS 12.5.8.
- The pinned EZcall iOS project sets its app deployment target to iOS 16.0. Therefore neither iPhone 5 nor iPhone 6 can install or run this receiver build.

## Could an old iPhone act as the SIM Sender?

Not as a supported, reliable ordinary iOS app.

CoreBluetooth can expose BLE peripheral functionality on supported iOS devices, including older iOS generations. That only provides a BLE data transport. It does not grant an app access to the private system SMS inbox/database, silent arbitrary carrier-SMS sending, or system cellular-call control.

Apple's public MessageUI API presents the standard compose screen and requires the person to approve/send the message. Incoming SMS are handled by the built-in Messages app, not delivered to an ordinary app as a general SMS inbox stream. CallKit is not a general-purpose API for controlling the iPhone's native carrier calls from another phone.

A jailbreak/private-API implementation might alter some of these limits on certain old firmware, but it is unsupported, security-sensitive, version-specific, and not an acceptable basis for the requested fast, stable, no-hang product. Matin Phone will not claim it works.

## Supported role matrix

| Device | Sender role (owns SIM) | Receiver role |
| --- | --- | --- |
| Galaxy A8, Android 9 | Candidate supported by upstream Android 8+ baseline; must test BLE advertising, SMS and telephony permissions on the actual handset | Not needed for the current setup |
| iPhone 17, iOS 26 | Not a supported SIM Sender role | Supported receiver baseline (upstream minimum iOS 16) |
| iPhone 6, iOS 12.5.7 | Not supported | Not supported by the pinned app (requires iOS 16) |
| iPhone 5, iOS 10.3.4 | Not supported | Not supported by the pinned app (requires iOS 16) |

## Product decision

The first reliable release targets:
- Android 9 Galaxy A8 as the SIM-owning Sender.
- iPhone 17 as the iOS Receiver.
- Local encrypted BLE for pairing, SMS, contacts and call-control data.
- No internet relay, cloud wake-up, analytics or remote diagnostics.

Supporting iPhone 5/6 as receivers would require a separate legacy iOS client and a lower-deployment-target code path; it still would not make those phones supported SIM Senders. Supporting an iPhone as a SIM Sender would require a different hardware/OS architecture and cannot be delivered through public iOS app APIs.
