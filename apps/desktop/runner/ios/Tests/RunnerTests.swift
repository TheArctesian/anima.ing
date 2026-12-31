#if targetEnvironment(simulator)
import CoreLocation
import Tauri
import Testing
import UIKit
@testable import tauri_plugin_runner

// Exercise the plugin without attaching a web view, starting the path monitor or requesting a location.
@Suite("Runner before location consent", .serialized)
@MainActor struct RunnerTests {
  private func reply(_ plugin: RunnerPlugin, _ command: String, _ data: String, code: UInt64) async throws -> [String: Any] {
    var responses: [(UInt64, String?)] = []
    let request = Invoke(command: command, callback: 0, error: 1, sendResponse: { result, payload in
      responses.append((result, payload))
    }, sendChannelData: { _, _ in }, data: data)
    if command == "location" {
      plugin.location(request)
    } else {
      plugin.readCapabilities(request)
    }
    // The plugin posts each command to the main queue. Drain it before checking for duplicate replies.
    await withCheckedContinuation { done in DispatchQueue.main.async { done.resume() } }
    try #require(responses.count == 1)
    #expect(responses[0].0 == code)
    let payload = try #require(responses[0].1)
    let object = try JSONSerialization.jsonObject(with: Data(payload.utf8))
    return try #require(object as? [String: Any])
  }

  private func expectDisabled(_ plugin: RunnerPlugin) async throws {
    let result = try await reply(plugin, "location", #"{"action":"read"}"#, code: 1)
    #expect(result["message"] as? String == "Location disabled.")
    #expect(result["latitude"] == nil)
    #expect(result["longitude"] == nil)
  }

  @Test func repeatedStopKeepsReadsDisabled() async throws {
    let plugin = RunnerPlugin()
    try await expectDisabled(plugin)
    for _ in 0..<2 {
      let stopped = try await reply(plugin, "location", #"{"action":"stop"}"#, code: 0)
      #expect(stopped.isEmpty)
      try await expectDisabled(plugin)
    }
  }

  @Test func invalidActionsDoNotEnableLocation() async throws {
    let plugin = RunnerPlugin()
    for data in ["{}", #"{"action":42}"#, #"{"action":"resume"}"#] {
      let result = try await reply(plugin, "location", data, code: 1)
      #expect(result["message"] as? String == "Invalid location action.")
    }
    try await expectDisabled(plugin)
  }

  @Test func lateFixAfterDenialCannotLeakCoordinates() throws {
    let positions = Positions()
    // Only deliver callbacks. Neither manager requests permission or starts updates.
    let sender = CLLocationManager()
    positions.locationManager(sender, didChangeAuthorization: .denied)
    let late = CLLocation(coordinate: .init(latitude: 12.5, longitude: -45.25), altitude: 0,
      horizontalAccuracy: 2, verticalAccuracy: 2, timestamp: Date(timeIntervalSince1970: 123))
    positions.locationManager(sender, didUpdateLocations: [late])
    var replies: [(UInt64, String?)] = []
    positions.command(Invoke(command: "location", callback: 0, error: 1,
      sendResponse: { id, data in replies.append((id, data)) },
      sendChannelData: { _, _ in Issue.record("Unexpected location channel data") },
      data: #"{"action":"read"}"#))
    try #require(replies.count == 1)
    #expect(replies[0].0 == 1)
    let json = try #require(replies[0].1)
    let error = try JSONDecoder().decode([String: String].self, from: Data(json.utf8))
    #expect(error == ["message": "Location disabled."])
  }

  @Test func queuedLocationCommandsKeepTheirOwnCallbacks() async throws {
    let plugin = try #require(initPlugin() as? RunnerPlugin)
    var responses: [(UInt64, String?)] = []
    // Queue the whole batch before yielding, as a web view can during teardown.
    // Distinct callback IDs catch cross-wired responses even when both calls fail.
    for (index, action) in ["read", "stop", "resume", "read"].enumerated() {
      let success = UInt64(100 + 2 * index)
      let request = Invoke(command: "location", callback: success, error: success + 1,
        sendResponse: { id, data in responses.append((id, data)) },
        sendChannelData: { _, _ in Issue.record("Location should not open a channel") },
        data: #"{"action":"\#(action)"}"#)
      plugin.location(request)
    }
    await withCheckedContinuation { done in DispatchQueue.main.async { done.resume() } }
    try #require(responses.map { $0.0 } == [101, 102, 105, 107])
    let payloads = try responses.map { _, data in
      let json = try #require(data)
      return try JSONDecoder().decode([String: String].self, from: Data(json.utf8))
    }
    #expect(payloads == [
      ["message": "Location disabled."], [:],
      ["message": "Invalid location action."], ["message": "Location disabled."],
    ])
  }

  @Test func simulatedReportPreservesBatteryMonitoringAndLocationState() async throws {
    let plugin = RunnerPlugin()
    let initial = UIDevice.current.isBatteryMonitoringEnabled
    let report = try await reply(plugin, "readCapabilities", "{}", code: 0)
    #expect(UIDevice.current.isBatteryMonitoringEnabled == initial)
    #expect(report["platform"] as? String == "ios")
    #expect(report["schemaVersion"] as? Int == 1)
    #expect(report["simulated"] as? Bool == true)
    #expect(report["availableProcessBytes"] == nil)
    #expect(report["latitude"] == nil)
    #expect(report["longitude"] == nil)
    try await expectDisabled(plugin)
  }
}
#endif
