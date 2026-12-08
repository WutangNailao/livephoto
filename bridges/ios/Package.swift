// swift-tools-version: 5.9

import PackageDescription

let package = Package(
    name: "LivePhotoKit",
    platforms: [
        .iOS(.v13)
    ],
    products: [
        .library(name: "LivePhotoKit", targets: ["LivePhotoKit"])
    ],
    targets: [
        .binaryTarget(
            name: "livephotoFFI",
            path: "Artifacts/livephotoFFI.xcframework"
        ),
        .target(
            name: "LivePhotoKit",
            dependencies: ["livephotoFFI"],
            path: "Sources/LivePhotoKit"
        )
    ]
)
