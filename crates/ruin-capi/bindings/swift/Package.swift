// swift-tools-version: 5.10
// Ruin for Swift: its C API, and an element of a page with everything on it (docs/swift.md). It's linked to the library
// ruin_capi, whose folder is given to the build: swift build -Xlinker -L../../../../target/release
import PackageDescription

let package = Package(
    name: "Ruin",
    products: [.library(name: "Ruin", targets: ["Ruin"])],
    targets: [
        .systemLibrary(name: "CRuin"),
        .target(name: "Ruin", dependencies: ["CRuin"]),
        .testTarget(name: "RuinTests", dependencies: ["Ruin"]),
    ]
)
