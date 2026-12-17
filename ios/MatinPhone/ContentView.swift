import SwiftUI

struct ContentView: View {
    @State private var status = "Not connected"

    var body: some View {
        VStack(spacing: 20) {
            Text("Matin Phone 📱").font(.largeTitle).bold()
            Text(status).foregroundStyle(.secondary)
            Button("Scan for Samsung") {
                status = "BLE central implementation pending"
            }
            .buttonStyle(.borderedProminent)
        }
        .padding()
    }
}
