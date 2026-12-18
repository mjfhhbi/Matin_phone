import Foundation
import Combine
import CoreBluetooth
import UserNotifications
import MatinPhoneProtocol

final class BluetoothCentral: NSObject, ObservableObject {
    @Published private(set) var status = "در حال آماده‌سازی Bluetooth…"
    @Published private(set) var devices: [CBPeripheral] = []
    @Published private(set) var protocolVersion: String?
    @Published private(set) var canSendDiagnosticPing = false

    private var central: CBCentralManager!
    private var connectedPeripheral: CBPeripheral?
    private var intentionalDisconnect = false
    private var rxCharacteristic: CBCharacteristic?
    private var txCharacteristic: CBCharacteristic?
    private var txNotificationsReady = false
    private var frameStream = GattFrameStream()
    private var writeQueue: [Data] = []
    private var writeInProgress = false

    private let serviceUUID = CBUUID(string: "6d617469-6e70-686f-6e65-000000000001")
    private let versionUUID = CBUUID(string: "6d617469-6e70-686f-6e65-000000000002")
    private let rxUUID = CBUUID(string: "6d617469-6e70-686f-6e65-000000000003")
    private let txUUID = CBUUID(string: "6d617469-6e70-686f-6e65-000000000004")
    private let supportedProtocolVersion: UInt8 = 1

    var canScan: Bool { central?.state == .poweredOn }
    var isConnected: Bool { connectedPeripheral?.state == .connected }
    var hasConnection: Bool { connectedPeripheral != nil }

    override init() {
        super.init()
        DisconnectNotification.shared.requestAuthorization()
        central = CBCentralManager(
            delegate: self,
            queue: .main,
            options: [CBCentralManagerOptionRestoreIdentifierKey: "com.matinphone.client.bluetooth-central"]
        )
    }

    func startScan() {
        guard central.state == .poweredOn else {
            status = "Bluetooth آیفون روشن و آماده نیست."
            return
        }
        if let connectedPeripheral { central.cancelPeripheralConnection(connectedPeripheral) }
        central.stopScan()
        devices.removeAll()
        protocolVersion = nil
        status = "در حال جست‌وجوی Matin Phone Sender…"
        central.scanForPeripherals(withServices: [serviceUUID], options: [
            CBCentralManagerScanOptionAllowDuplicatesKey: false
        ])
    }

    func connect(to peripheral: CBPeripheral) {
        guard central.state == .poweredOn else {
            status = "Bluetooth آماده نیست."
            return
        }
        guard connectedPeripheral == nil else {
            status = "ابتدا اتصال فعلی را قطع کن."
            return
        }
        central.stopScan()
        connectedPeripheral = peripheral
        intentionalDisconnect = false
        resetTransportState()
        status = "در حال اتصال به گوشی اندرویدی…"
        central.connect(peripheral, options: nil)
    }

    func disconnect() {
        guard let connectedPeripheral else { return }
        status = "در حال قطع اتصال…"
        intentionalDisconnect = true
        central.cancelPeripheralConnection(connectedPeripheral)
    }

    /// Sends only a fixed diagnostic "ping" frame. Private data is blocked until
    /// an authenticated encrypted transport is implemented and explicitly enabled.
    func sendDiagnosticPing() {
        guard let peripheral = connectedPeripheral,
              let rx = rxCharacteristic,
              protocolVersion == String(supportedProtocolVersion),
              txNotificationsReady,
              !writeInProgress,
              writeQueue.isEmpty else {
            status = "مسیر آزمایشی ارسال هنوز آماده نیست."
            return
        }
        do {
            let frame = try FrameCodec.encode(
                WireFrame(type: 5, sequence: 43, payload: Data("ping".utf8))
            )
            let maximum = peripheral.maximumWriteValueLength(for: .withResponse)
            guard maximum > 0 else {
                status = "اندازه مجاز بسته Bluetooth نامعتبر است."
                return
            }
            writeQueue = stride(from: 0, to: frame.count, by: maximum).map { start in
                frame.subdata(in: start..<min(start + maximum, frame.count))
            }
            status = "در حال ارسال فریم آزمایشی به Android…"
            writeNextChunk()
        } catch {
            status = "ساخت فریم آزمایشی ناموفق بود."
        }
    }

    private func writeNextChunk() {
        guard let peripheral = connectedPeripheral,
              let rx = rxCharacteristic,
              !writeQueue.isEmpty else {
            writeInProgress = false
            return
        }
        writeInProgress = true
        let chunk = writeQueue.removeFirst()
        peripheral.writeValue(chunk, for: rx, type: .withResponse)
    }

    private func failCurrentConnection(_ message: String) {
        status = message
        protocolVersion = nil
        canSendDiagnosticPing = false
        if let connectedPeripheral { central.cancelPeripheralConnection(connectedPeripheral) }
    }

    private func resetTransportState() {
        rxCharacteristic = nil
        txCharacteristic = nil
        txNotificationsReady = false
        canSendDiagnosticPing = false
        frameStream.reset()
        writeQueue.removeAll()
        writeInProgress = false
    }

    private func clearConnection(notifyIfUnexpected: Bool = false) {
        let hadConnection = connectedPeripheral != nil
        connectedPeripheral?.delegate = nil
        connectedPeripheral = nil
        protocolVersion = nil
        resetTransportState()
        if notifyIfUnexpected && hadConnection && !intentionalDisconnect {
            DisconnectNotification.shared.notifyDisconnected()
        }
        intentionalDisconnect = false
    }
}

extension BluetoothCentral: CBCentralManagerDelegate {
    func centralManagerDidUpdateState(_ central: CBCentralManager) {
        switch central.state {
        case .poweredOn:
            status = "Bluetooth آماده است. گوشی اندرویدی را جست‌وجو کن."
        case .poweredOff:
            central.stopScan()
            clearConnection(notifyIfUnexpected: true)
            status = "Bluetooth خاموش است."
        case .unauthorized:
            central.stopScan()
            clearConnection(notifyIfUnexpected: true)
            status = "دسترسی Bluetooth برای برنامه مجاز نیست."
        case .unsupported:
            central.stopScan()
            clearConnection(notifyIfUnexpected: true)
            status = "این دستگاه از Bluetooth LE پشتیبانی نمی‌کند."
        case .resetting:
            clearConnection(notifyIfUnexpected: true)
            status = "Bluetooth در حال راه‌اندازی مجدد است."
        case .unknown:
            status = "وضعیت Bluetooth نامشخص است."
        @unknown default:
            status = "وضعیت Bluetooth پشتیبانی‌نشده است."
        }
    }

    func centralManager(_ central: CBCentralManager, willRestoreState state: [String: Any]) {
        guard let peripherals = state[CBCentralManagerRestoredStatePeripheralsKey] as? [CBPeripheral],
              let peripheral = peripherals.first(where: { $0.state == .connected }) else { return }
        connectedPeripheral = peripheral
        intentionalDisconnect = false
        protocolVersion = nil
        resetTransportState()
        peripheral.delegate = self
        status = "اتصال قبلی بازیابی شد؛ در حال بررسی سرویس و نسخه پروتکل…"
        peripheral.discoverServices([serviceUUID])
    }

    func centralManager(
        _ central: CBCentralManager,
        didDiscover peripheral: CBPeripheral,
        advertisementData: [String: Any],
        rssi RSSI: NSNumber
    ) {
        guard !devices.contains(where: { $0.identifier == peripheral.identifier }) else { return }
        devices.append(peripheral)
        status = "گوشی پیدا شد. برای اتصال انتخابش کن."
    }

    func centralManager(_ central: CBCentralManager, didConnect peripheral: CBPeripheral) {
        guard peripheral.identifier == connectedPeripheral?.identifier else {
            central.cancelPeripheralConnection(peripheral)
            return
        }
        status = "اتصال Bluetooth برقرار شد؛ در حال بررسی سرویس و نسخه پروتکل…"
        peripheral.delegate = self
        peripheral.discoverServices([serviceUUID])
    }

    func centralManager(
        _ central: CBCentralManager,
        didFailToConnect peripheral: CBPeripheral,
        error: Error?
    ) {
        guard peripheral.identifier == connectedPeripheral?.identifier else { return }
        connectedPeripheral = nil
        protocolVersion = nil
        resetTransportState()
        status = "اتصال برقرار نشد: \(error?.localizedDescription ?? "خطای نامشخص")"
    }

    func centralManager(
        _ central: CBCentralManager,
        didDisconnectPeripheral peripheral: CBPeripheral,
        error: Error?
    ) {
        guard peripheral.identifier == connectedPeripheral?.identifier else { return }
        peripheral.delegate = nil
        connectedPeripheral = nil
        protocolVersion = nil
        resetTransportState()
        let wasIntentional = intentionalDisconnect
        intentionalDisconnect = false
        if !wasIntentional { DisconnectNotification.shared.notifyDisconnected() }
        status = error.map { "اتصال قطع شد: \($0.localizedDescription)" } ?? "اتصال قطع شد."
    }
}

extension BluetoothCentral: CBPeripheralDelegate {
    func peripheral(_ peripheral: CBPeripheral, didDiscoverServices error: Error?) {
        guard peripheral.identifier == connectedPeripheral?.identifier else { return }
        guard error == nil,
              let service = peripheral.services?.first(where: { $0.uuid == serviceUUID }) else {
            failCurrentConnection("سرویس Matin Phone پیدا نشد.")
            return
        }
        peripheral.discoverCharacteristics([versionUUID, rxUUID, txUUID], for: service)
    }

    func peripheral(
        _ peripheral: CBPeripheral,
        didDiscoverCharacteristicsFor service: CBService,
        error: Error?
    ) {
        guard peripheral.identifier == connectedPeripheral?.identifier else { return }
        guard service.uuid == serviceUUID, error == nil,
              let characteristics = service.characteristics,
              let version = characteristics.first(where: { $0.uuid == versionUUID }),
              version.properties.contains(.read),
              let rx = characteristics.first(where: { $0.uuid == rxUUID }),
              rx.properties.contains(.write),
              let tx = characteristics.first(where: { $0.uuid == txUUID }),
              tx.properties.contains(.notify) else {
            failCurrentConnection("مشخصه‌های RX/TX یا نسخه پروتکل معتبر نیستند.")
            return
        }
        rxCharacteristic = rx
        txCharacteristic = tx
        peripheral.setNotifyValue(true, for: tx)
        peripheral.readValue(for: version)
    }

    func peripheral(
        _ peripheral: CBPeripheral,
        didUpdateValueFor characteristic: CBCharacteristic,
        error: Error?
    ) {
        guard peripheral.identifier == connectedPeripheral?.identifier,
              characteristic.service?.uuid == serviceUUID else { return }

        if characteristic.uuid == versionUUID {
            guard error == nil, let data = characteristic.value, data.count == 1 else {
                failCurrentConnection("پاسخ نسخه پروتکل نامعتبر است.")
                return
            }
            let receivedVersion = data[0]
            guard receivedVersion == supportedProtocolVersion else {
                failCurrentConnection("نسخه پروتکل پشتیبانی نمی‌شود: \(receivedVersion)")
                return
            }
            protocolVersion = String(receivedVersion)
            status = txNotificationsReady
                ? "مسیر BLE دوطرفه آماده است؛ فقط فریم آزمایشی، بدون داده شخصی."
                : "نسخه پروتکل تأیید شد؛ در انتظار فعال‌شدن کانال دریافت…"
            canSendDiagnosticPing = txNotificationsReady
            return
        }

        guard characteristic.uuid == txUUID else { return }
        guard error == nil, let data = characteristic.value else {
            status = "دریافت اعلان BLE ناموفق بود."
            return
        }
        do {
            let frames = try frameStream.append(data)
            if !frames.isEmpty {
                // Do not surface or process unauthenticated payload bytes.
                status = "فریم آزمایشی از Android دریافت شد؛ محتوای آن به‌دلیل نبود رمزنگاری دور ریخته شد."
            }
        } catch {
            frameStream.reset()
            failCurrentConnection("جریان فریم BLE خراب بود؛ اتصال برای ایمنی قطع می‌شود.")
        }
    }

    func peripheral(
        _ peripheral: CBPeripheral,
        didUpdateNotificationStateFor characteristic: CBCharacteristic,
        error: Error?
    ) {
        guard peripheral.identifier == connectedPeripheral?.identifier,
              characteristic.service?.uuid == serviceUUID,
              characteristic.uuid == txUUID else { return }
        guard error == nil, characteristic.isNotifying else {
            failCurrentConnection("فعال‌سازی کانال اعلان TX ناموفق بود.")
            return
        }
        txNotificationsReady = true
        canSendDiagnosticPing = protocolVersion == String(supportedProtocolVersion)
        status = "مسیر BLE دوطرفه آماده است؛ فقط فریم آزمایشی، بدون داده شخصی."
    }

    func peripheral(
        _ peripheral: CBPeripheral,
        didWriteValueFor characteristic: CBCharacteristic,
        error: Error?
    ) {
        guard peripheral.identifier == connectedPeripheral?.identifier,
              characteristic.service?.uuid == serviceUUID,
              characteristic.uuid == rxUUID else { return }
        guard error == nil else {
            writeQueue.removeAll()
            writeInProgress = false
            status = "ارسال فریم آزمایشی ناموفق بود."
            return
        }
        if writeQueue.isEmpty {
            writeInProgress = false
            status = "فریم آزمایشی به Android ارسال شد؛ این نسخه هنوز داده شخصی را منتقل نمی‌کند."
        } else {
            writeNextChunk()
        }
    }
}

private final class DisconnectNotification: NSObject, UNUserNotificationCenterDelegate {
    static let shared = DisconnectNotification()
    private let center = UNUserNotificationCenter.current()

    private override init() {
        super.init()
        center.delegate = self
    }

    func requestAuthorization() {
        center.requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in }
    }

    func notifyDisconnected() {
        let content = UNMutableNotificationContent()
        content.title = "Matin Phone"
        content.body = "اتصال به گوشی اندرویدی قطع شد."
        content.sound = .default
        let request = UNNotificationRequest(
            identifier: UUID().uuidString,
            content: content,
            trigger: nil
        )
        center.add(request)
    }

    func userNotificationCenter(
        _ center: UNUserNotificationCenter,
        willPresent notification: UNNotification,
        withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void
    ) {
        completionHandler([.banner, .sound, .list])
    }
}
