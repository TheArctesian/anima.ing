// swift-tools-version: 6.0

import PackageDescription

let package = Package(
    name: "rootshellVNC",
    defaultLocalization: "en",
    platforms: [
        .iOS(.v17),
        .macOS(.v14),
    ],
    products: [
        .library(name: "rootshellVNC", targets: ["rootshellVNC"]),
        .library(name: "RFBProtocol", targets: ["RFBProtocol"]),
        .library(name: "RFBTransport", targets: ["RFBTransport"]),
        .library(name: "RFBRendering", targets: ["RFBRendering"]),
    ],
    targets: [
        // MARK: - RFBProtocol (pure types, parsing, state machine — Foundation only)
        .target(
            name: "RFBProtocol",
            dependencies: [],
            swiftSettings: [.swiftLanguageMode(.v6)],
            linkerSettings: [.linkedLibrary("z")]
        ),

        // MARK: - RFBTransport (network I/O, crypto, auth)
        .target(
            name: "RFBTransport",
            dependencies: ["RFBProtocol"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),

        .testTarget(
            name: "ClipboardConversionTests",
            dependencies: ["RFBTransport"],
            path: "Tests"
        ),

        // MARK: - RFBRendering (VideoToolbox HEVC decode, framebuffer, display)
        .target(
            name: "RFBRendering",
            dependencies: ["RFBProtocol", "RFBRenderingC"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
        .target(
            name: "RFBRenderingC",
            dependencies: [],
            publicHeadersPath: "include"
        ),

        // MARK: - rootshellVNC (public API facade, SwiftUI views, input handling)
        .target(
            name: "rootshellVNC",
            dependencies: ["RFBProtocol", "RFBTransport", "RFBRendering"],
            swiftSettings: [.swiftLanguageMode(.v6)]
        ),
    ]
)
