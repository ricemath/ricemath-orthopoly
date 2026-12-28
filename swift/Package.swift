// swift-tools-version:6.0
import PackageDescription

let package = Package(
    name: "RiceMathOrthopoly",
    products: [
        .library(name: "RiceMathOrthopoly", targets: ["RiceMathOrthopoly"]),
        .executable(name: "RiceMathOrthopolyExample", targets: ["RiceMathOrthopolyExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathOrthopoly"),
        .target(name: "RiceMathOrthopoly", dependencies: ["CRiceMathOrthopoly"]),
        .executableTarget(
            name: "RiceMathOrthopolyExample", dependencies: ["RiceMathOrthopoly"]),
        .testTarget(
            name: "RiceMathOrthopolyTests", dependencies: ["RiceMathOrthopoly"],
            path: "tests/RiceMathOrthopolyTests"),
    ],
    swiftLanguageModes: [.v6]
)
