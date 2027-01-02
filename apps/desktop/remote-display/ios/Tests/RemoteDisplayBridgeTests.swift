#if targetEnvironment(simulator)
import Foundation
import Tauri
import Testing
@testable import tauri_plugin_remote_display

// RA-084. Exercise the iPhone bridge without a tunnel or a real session ticket.
@Suite("Remote screen commands", .serialized)
@MainActor struct RemoteDisplayBridgeTests {
  private final class Replies {
    var callbacks: [UInt64] = []
    var payloads: [String?] = []

    func request(_ id: UInt64, _ command: String, _ data: String) -> Invoke {
      Invoke(command: command, callback: id, error: id + 1, sendResponse: { callback, payload in
        #expect(Thread.isMainThread)
        self.callbacks.append(callback)
        self.payloads.append(payload)
      }, sendChannelData: { _, _ in Issue.record("An unopened screen must not deliver events") }, data: data)
    }
  }

  private func drainMainQueue() async {
    await withCheckedContinuation { done in DispatchQueue.main.async { done.resume() } }
  }

  @Test func rejectsNonTunnelAddressWithoutEchoingTicket() async throws {
    let plugin = RemoteDisplayPlugin()
    let replies = Replies()
    let data = #"{"id":1,"url":"about:blank?ticket=synthetic","onEvent":"__CHANNEL__:7"}"#
    try plugin.open(replies.request(10, "open", data))
    await drainMainQueue()
    #expect(replies.callbacks == [11])
    let response = try #require(replies.payloads.first ?? nil)
    let fields = try JSONDecoder().decode([String: String].self, from: Data(response.utf8))
    #expect(fields["message"] == "The address of the tunnel is not valid.")
    #expect(!response.contains("synthetic"))
  }

  @Test func closeThenLateCommandsResolveInOrder() async throws {
    let plugin = RemoteDisplayPlugin()
    let replies = Replies()
    let close = #"{"id":1}"#
    let keys = #"[{"kind":"key","keysym":13,"pressed":true},{"kind":"key","keysym":13,"pressed":false}]"#
    try plugin.close(replies.request(20, "close", close))
    try plugin.send(replies.request(22, "send", #"{"id":1,"messages":\#(keys)}"#))
    try plugin.place(replies.request(24, "place", #"{"id":1,"frame":null,"holes":[]}"#))
    try plugin.close(replies.request(26, "close", close))
    #expect(replies.callbacks.isEmpty)
    await drainMainQueue()
    #expect(replies.callbacks == [20, 22, 24, 26])
    #expect(replies.payloads.allSatisfy { $0 == nil })
  }

  @Test func malformedInputDoesNotAcknowledgeAPartialBatch() async throws {
    let plugin = RemoteDisplayPlugin()
    let replies = Replies()
    for malformed in [#"{"kind":"key","keysym":-1,"pressed":true}"#, #"{"kind":"paste"}"#, #"{"kind":"unknown"}"#] {
      let data = #"{"id":1,"messages":[{"kind":"text","text":"hello"},\#(malformed)]}"#
      let request = replies.request(30, "send", data)
      #expect(throws: DecodingError.self) { try plugin.send(request) }
    }
    let valid = #"{"id":1,"messages":[{"kind":"text","text":"é"},{"kind":"paste","text":"hello"}]}"#
    try plugin.send(replies.request(32, "send", valid))
    await drainMainQueue()
    #expect(replies.callbacks == [32])
  }
}
#endif
