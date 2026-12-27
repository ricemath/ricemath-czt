// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathCzt",
    products: [
        .library(name: "RiceMathCzt", targets: ["RiceMathCzt"]),
        .executable(name: "RiceMathCztExample", targets: ["RiceMathCztExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathCzt", path: "Sources/CRiceMathCzt"),
        .target(name: "RiceMathCzt", dependencies: ["CRiceMathCzt"]),
        .executableTarget(name: "RiceMathCztExample", dependencies: ["RiceMathCzt"]),
        .testTarget(
            name: "RiceMathCztTests",
            dependencies: ["RiceMathCzt"],
            path: "tests/RiceMathCztTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
