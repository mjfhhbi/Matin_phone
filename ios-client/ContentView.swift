import SwiftUI
import CoreBluetooth

struct ContentView: View {
    @StateObject private var bluetooth = BluetoothCentral()

    var body: some View {
        NavigationView {
            VStack(spacing: 18) {
                Text("Matin Phone")
                    .font(.largeTitle.bold())

                Text(bluetooth.status)
                    .font(.body)
                    .multilineTextAlignment(.center)
                    .foregroundColor(.secondary)

                if let version = bluetooth.protocolVersion {
                    Text("نسخه پروتکل گوشی: \(version)")
                        .font(.headline)
                }

                Button("جست‌وجوی گوشی اندرویدی") {
                    bluetooth.startScan()
                }
                .buttonStyle(.borderedProminent)
                .disabled(!bluetooth.canScan || bluetooth.hasConnection)

                if bluetooth.hasConnection {
                    Button("ارسال پیام آزمایشی به Android") {
                        bluetooth.sendDiagnosticPing()
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(!bluetooth.canSendDiagnosticPing)

                    Button("قطع اتصال") {
                        bluetooth.disconnect()
                    }
                    .buttonStyle(.bordered)
                }

                List(bluetooth.devices, id: \.identifier) { device in
                    Button {
                        bluetooth.connect(to: device)
                    } label: {
                        VStack(alignment: .leading, spacing: 4) {
                            Text(device.name ?? "Matin Phone Sender")
                                .foregroundColor(.primary)
                            Text(device.identifier.uuidString)
                                .font(.caption2)
                                .foregroundColor(.secondary)
                        }
                    }
                    .disabled(bluetooth.hasConnection)
                }
                .listStyle(.plain)
            }
            .padding()
            .navigationBarHidden(true)
        }
    }
}
