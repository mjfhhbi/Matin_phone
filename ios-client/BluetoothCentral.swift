import Foundation
import Combine
import CoreBluetooth

final class BluetoothCentral: NSObject, ObservableObject {
    @Published private(set) var status = "در حال آماده‌سازی Bluetooth…"
    @Published private(set) var devices: [CBPeripheral] = []
    @Published private(set) var protocolVersion: String?

    private var central: CBCentralManager!
    private var connectedPeripheral: CBPeripheral?

    private let serviceUUID = CBUUID(string: "6d617469-6e70-686f-6e65-000000000001")
    private let versionUUID = CBUUID(string: "6d617469-6e70-686f-6e65-000000000002")

    var canScan: Bool { central?.state == .poweredOn }

    override init() {
        super.init()
        central = CBCentralManager(delegate: self, queue: .main)
    }

    func startScan() {
        guard central.state == .poweredOn else {
            status = "Bluetooth آیفون روشن و آماده نیست."
            return
        }
        devices.removeAll()
        protocolVersion = nil
        status = "در حال جست‌وجوی Matin Phone Sender…"
        central.scanForPeripherals(withServices: [serviceUUID], options: [
            CBCentralManagerScanOptionAllowDuplicatesKey: false
        ])
    }

    func connect(to peripheral: CBPeripheral) {
        central.stopScan()
        connectedPeripheral = peripheral
        status = "در حال اتصال به گوشی اندرویدی…"
        central.connect(peripheral, options: nil)
    }
}

extension BluetoothCentral: CBCentralManagerDelegate {
    func centralManagerDidUpdateState(_ central: CBCentralManager) {
        switch central.state {
        case .poweredOn:
            status = "Bluetooth آماده است. گوشی اندرویدی را جست‌وجو کن."
        case .poweredOff:
            status = "Bluetooth خاموش است."
        case .unauthorized:
            status = "دسترسی Bluetooth برای برنامه مجاز نیست."
        case .unsupported:
            status = "این دستگاه از Bluetooth LE پشتیبانی نمی‌کند."
        case .resetting:
            status = "Bluetooth در حال راه‌اندازی مجدد است."
        case .unknown:
            status = "وضعیت Bluetooth نامشخص است."
        @unknown default:
            status = "وضعیت Bluetooth پشتیبانی‌نشده است."
        }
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
        status = "اتصال Bluetooth برقرار شد؛ در حال بررسی نسخه پروتکل…"
        peripheral.delegate = self
        peripheral.discoverServices([serviceUUID])
    }

    func centralManager(
        _ central: CBCentralManager,
        didFailToConnect peripheral: CBPeripheral,
        error: Error?
    ) {
        status = "اتصال برقرار نشد: \(error?.localizedDescription ?? "خطای نامشخص")"
    }

    func centralManager(_ central: CBCentralManager, didDisconnectPeripheral peripheral: CBPeripheral, error: Error?) {
        protocolVersion = nil
        status = "اتصال قطع شد."
    }
}

extension BluetoothCentral: CBPeripheralDelegate {
    func peripheral(_ peripheral: CBPeripheral, didDiscoverServices error: Error?) {
        guard error == nil,
              let service = peripheral.services?.first(where: { $0.uuid == serviceUUID }) else {
            status = "سرویس Matin Phone پیدا نشد."
            return
        }
        peripheral.discoverCharacteristics([versionUUID], for: service)
    }

    func peripheral(
        _ peripheral: CBPeripheral,
        didDiscoverCharacteristicsFor service: CBService,
        error: Error?
    ) {
        guard error == nil,
              let characteristic = service.characteristics?.first(where: { $0.uuid == versionUUID }) else {
            status = "مشخصه نسخه پروتکل پیدا نشد."
            return
        }
        peripheral.readValue(for: characteristic)
    }

    func peripheral(
        _ peripheral: CBPeripheral,
        didUpdateValueFor characteristic: CBCharacteristic,
        error: Error?
    ) {
        guard error == nil,
              characteristic.uuid == versionUUID,
              let data = characteristic.value,
              let firstByte = data.first else {
            status = "خواندن نسخه پروتکل ناموفق بود."
            return
        }
        protocolVersion = String(firstByte)
        status = "اتصال آزمایشی موفق شد. انتقال پیامک و تماس هنوز فعال نیست."
    }
}
