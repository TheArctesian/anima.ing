// swift-tools-version:5.3

import PackageDescription

let package = Package(
  name: "tauri-plugin-workspace-preview",
  platforms: [.iOS(.v13)],
  products: [
    .library(name: "tauri-plugin-workspace-preview", type: .static, targets: ["tauri-plugin-workspace-preview"])
  ],
  dependencies: [.package(name: "Tauri", path: "../.tauri/tauri-api")],
  targets: [
    .target(name: "tauri-plugin-workspace-preview", dependencies: [.byName(name: "Tauri")], path: "Sources"),
    .testTarget(name: "WorkspacePreviewTests", dependencies: [.target(name: "tauri-plugin-workspace-preview")], path: "Tests")
  ]
)
