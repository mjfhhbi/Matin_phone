# Legacy iPhone 5/6 feasibility

iPhone 5 (iOS 10.3.4) and iPhone 6 (iOS 12.5.8) cannot run the pinned EZcall iOS receiver, whose deployment target is iOS 16.

A normal third-party iOS app cannot subscribe to the private system SMS inbox, silently send arbitrary carrier SMS, or control the built-in cellular call UI as a SIM relay. CoreBluetooth BLE Peripheral mode does not grant those telephony privileges. The standard MessageUI compose API requires user interaction.

Therefore the old iPhones cannot serve as full SIM-owning Sender devices or as the current Receiver. A separate legacy iOS app could expose a limited BLE accessory protocol, but it still could not read/relay native SMS and carrier calls. Jailbreak/private-API approaches are unsupported and cannot be promised stable or secure.

The supported product roles remain Android 8+ Sender (actual model/firmware validation required) and iOS 16+ Receiver.
