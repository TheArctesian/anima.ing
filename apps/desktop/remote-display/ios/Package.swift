// swift-tools-version:5.9
// The iOS side of the remote display plugin (RA-084).

import PackageDescription

let package = Package(
  name: "tauri-plugin-remote-display",
  platforms: [.iOS(.v17)],
  products: [
    .library(name: "tauri-plugin-remote-display", type: .static, targets: ["tauri-plugin-remote-display"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api"),
    .package(name: "RemoteDisplay", path: "Display"),
  ],
  targets: [
    .target(
      name: "tauri-plugin-remote-display",
      dependencies: [.byName(name: "Tauri"), .product(name: "RemoteDisplay", package: "RemoteDisplay")],
      path: "Sources"),
    .testTarget(
      name: "RemoteDisplayBridgeTests",
      dependencies: [.target(name: "tauri-plugin-remote-display"), .byName(name: "Tauri")],
      path: "Tests")
  ]
)
