// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFftlog",
    products: [
        .library(name: "RiceMathFftlog", targets: ["RiceMathFftlog"]),
        .executable(name: "RiceMathFftlogExample", targets: ["RiceMathFftlogExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFftlog", path: "Sources/CRiceMathFftlog"),
        .target(name: "RiceMathFftlog", dependencies: ["CRiceMathFftlog"]),
        .executableTarget(name: "RiceMathFftlogExample", dependencies: ["RiceMathFftlog"]),
        .testTarget(name: "RiceMathFftlogTests", dependencies: ["RiceMathFftlog"], path: "tests/RiceMathFftlogTests"),
    ],
    swiftLanguageModes: [.v6]
)
