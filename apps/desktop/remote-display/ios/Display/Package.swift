// swift-tools-version: 6.2
// The remote display of a Mac: the canvas and touch input of OpenScreens 1.6.5 on its engine, over the hub's tunnel.
// It is a package of its own, so it builds and runs its tests without Tauri.

import PackageDescription

let package = Package(
  name: "RemoteDisplay",
  platforms: [.iOS(.v17), .macOS(.v14)],
  products: [.library(name: "RemoteDisplay", targets: ["RemoteDisplay"])],
  dependencies: [.package(name: "rootshellVNC", path: "../Engine")],
  targets: [
    .target(
      name: "RemoteDisplay",
      dependencies: [
        .product(name: "rootshellVNC", package: "rootshellVNC"),
        .product(name: "RFBProtocol", package: "rootshellVNC"),
        .product(name: "RFBTransport", package: "rootshellVNC"),
      ],
      swiftSettings: [.swiftLanguageMode(.v6), .defaultIsolation(MainActor.self)]
    ),
    .testTarget(
      name: "RemoteDisplayTests",
      dependencies: ["RemoteDisplay", .product(name: "rootshellVNC", package: "rootshellVNC")],
      path: "Tests"
    ),
  ]
)
