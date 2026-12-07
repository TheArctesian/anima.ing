// swift-tools-version:5.3
// The iOS side of the phone-name plugin: the name the owner gave this iPhone.

import PackageDescription

let package = Package(
  name: "tauri-plugin-phone-name",
  platforms: [.iOS(.v13)],
  products: [
    .library(name: "tauri-plugin-phone-name", type: .static, targets: ["tauri-plugin-phone-name"])
  ],
  dependencies: [.package(name: "Tauri", path: "../.tauri/tauri-api")],
  targets: [
    .target(name: "tauri-plugin-phone-name", dependencies: [.byName(name: "Tauri")], path: "Sources")
  ]
)
