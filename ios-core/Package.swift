// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "MatinPhoneProtocol",
    platforms: [.iOS(.v15), .macOS(.v13)],
    products: [.library(name: "MatinPhoneProtocol", targets: ["MatinPhoneProtocol"])],
    targets: [
        .target(name: "MatinPhoneProtocol"),
        .testTarget(name: "MatinPhoneProtocolTests", dependencies: ["MatinPhoneProtocol"])
    ]
)
