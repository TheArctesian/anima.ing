#if targetEnvironment(simulator)
import Foundation
import Tauri
import Testing
@testable import tauri_plugin_haptics

// The simulator exercises the bridge and UIKit calls. Feeling the patterns still needs HT-195.
@Suite("Haptic feedback commands", .serialized)
@MainActor struct HapticsTests {
  private final class Replies {
    var ids: [UInt64] = []

    func request(_ id: UInt64, _ data: String) -> Invoke {
      Invoke(command: "play", callback: id, error: id + 1, sendResponse: { callback, payload in
        #expect(Thread.isMainThread)
        #expect(payload == nil)
        self.ids.append(callback)
      }, sendChannelData: { _, _ in Issue.record("Feedback does not open a channel") }, data: data)
    }
  }

  private func drainMainQueue() async {
    await withCheckedContinuation { done in DispatchQueue.main.async { done.resume() } }
  }

  @Test func wheelTicksAndSessionResultsResolveOnceInOrder() async throws {
    let plugin = HapticsPlugin()
    let replies = Replies()
    for (index, feel) in ["selection", "selection", "success", "error", "selection"].enumerated() {
      let request = replies.request(UInt64(2 * index), #"{"feel":"\#(feel)"}"#)
      try plugin.play(request)
    }
    #expect(replies.ids.isEmpty)
    await drainMainQueue()
    #expect(replies.ids == [0, 2, 4, 6, 8])
  }

  @Test func invalidFeedbackThrowsWithoutQueuingAReply() async throws {
    let plugin = HapticsPlugin()
    let replies = Replies()
    for data in ["{}", #"{"feel":null}"#, #"{"feel":1}"#, #"{"feel":"warning"}"#] {
      let request = replies.request(10, data)
      #expect(throws: DecodingError.self) { try plugin.play(request) }
    }
    try plugin.play(replies.request(12, #"{"feel":"selection"}"#))
    await drainMainQueue()
    #expect(replies.ids == [12])
  }
}
#endif
