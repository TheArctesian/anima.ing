import AuthenticationServices
import Tauri
import Testing
import UIKit
@testable import tauri_plugin_account_session

// Run the real plugin on the simulator. Never present Safari or reach an account service.
private final class TestSession: ASWebAuthenticationSession {
  var allowed = true
  var starts = 0
  var cancellations = 0
  override func start() -> Bool { starts += 1; return allowed }
  override func cancel() { cancellations += 1 }
}

private final class Host: AccountSessionPlugin {
  var allowed = true
  var sessions: [TestSession] = []
  var callbacks: [ASWebAuthenticationSession.CompletionHandler] = []

  override func makeSession(url: URL, completion: @escaping ASWebAuthenticationSession.CompletionHandler) -> ASWebAuthenticationSession {
    let session = TestSession(url: url, callbackURLScheme: nil, completionHandler: completion)
    session.allowed = allowed
    sessions.append(session)
    callbacks.append(completion)
    return session
  }
}

private final class Replies {
  var results: [String] = []
  func invoke(_ command: String = "open") -> Invoke {
    Invoke(command: command, callback: 0, error: 1, sendResponse: { code, value in
      if code == 0 { self.results.append("done"); return }
      let data = Data((value ?? "").utf8)
      let payload = try? JSONSerialization.jsonObject(with: data) as? [String: String]
      self.results.append(payload?["message"] ?? "unrecognised")
    }, sendChannelData: { _, _ in }, data: #"{"url":"https://account.invalid/"}"#)
  }
}

@Suite("Phone account sheet", .serialized)
@MainActor struct AccountSessionTests {
  private func settle() async {
    await withCheckedContinuation { done in DispatchQueue.main.async { done.resume() } }
  }

  @Test func lateCancellationCannotCloseTheNextSheet() async throws {
    let host = Host()
    let first = Replies(), close = Replies(), next = Replies()
    try host.open(first.invoke())
    await settle()
    host.close(close.invoke("close"))
    await settle()
    #expect(first.results == ["done"])
    #expect(close.results == ["done"])
    #expect(host.sessions.first?.cancellations == 1)
    try host.open(next.invoke())
    await settle()
    try #require(host.callbacks.count == 2)
    host.callbacks[0](nil, nil)
    await settle()
    #expect(next.results.isEmpty)
    let busy = Replies()
    try host.open(busy.invoke())
    await settle()
    #expect(busy.results == ["busy"])
    host.callbacks[1](nil, nil)
    await settle()
    #expect(first.results == ["done"])
    #expect(next.results == ["done"])
  }

  @Test func refusesOverlapAndCompletesOnlyOnce() async throws {
    let host = Host()
    let first = Replies(), other = Replies(), close = Replies()
    try host.open(first.invoke())
    try host.open(other.invoke())
    await settle()
    let session = try #require(host.sessions.first)
    #expect(host.sessions.count == 1)
    #expect(session.starts == 1)
    #expect(session.presentationContextProvider === host)
    #expect(first.results.isEmpty)
    #expect(other.results == ["busy"])
    host.callbacks[0](nil, nil)
    host.callbacks[0](nil, nil)
    await settle()
    host.close(close.invoke("close"))
    await settle()
    #expect(first.results == ["done"])
    #expect(close.results == ["done"])
    #expect(session.cancellations == 0)
  }

  @Test func anchorsToThePresentingPhoneWindow() async throws {
    let host = Host()
    let previous = host.manager.viewController
    defer { host.manager.viewController = previous }
    let controller = UIViewController()
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 390, height: 844))
    window.addSubview(controller.view)
    host.manager.viewController = controller
    let open = Replies()
    try host.open(open.invoke())
    await settle()
    let session = try #require(host.sessions.first)
    #expect(host.presentationAnchor(for: session) === window)
    host.callbacks[0](nil, nil)
    await settle()
    #expect(open.results == ["done"])
  }

  @Test func failedStartCanBeRetried() async throws {
    let host = Host()
    let refused = Replies(), retry = Replies()
    host.allowed = false
    try host.open(refused.invoke())
    await settle()
    #expect(refused.results == ["failed"])
    host.allowed = true
    try host.open(retry.invoke())
    await settle()
    try #require(host.callbacks.count == 2)
    host.callbacks[0](nil, nil)
    await settle()
    #expect(retry.results.isEmpty)
    host.callbacks[1](nil, nil)
    await settle()
    #expect(retry.results == ["done"])
  }
}
