import Foundation
import RFBProtocol
import Testing

@testable import RemoteDisplay

/// What the gateway passes: its own greeting, then the init message of a Mac with a screen of 64 × 48.
private let macStream: Data = {
  var bytes = Data("RFB 003.889\n".utf8)
  bytes.append(contentsOf: [1, 1, 0, 0, 0, 0])
  bytes.append(contentsOf: [0, 64, 0, 48])
  bytes.append(contentsOf: [32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0])
  bytes.append(contentsOf: [0, 0, 0, 3])
  bytes.append(Data("Mac".utf8))
  return bytes
}()

@Suite("A session on a Mac through the hub", .timeLimit(.minutes(1)))
@MainActor struct CanvasSessionTests {
  @Test func theEngineRunsOnThePassedStreamAndSendsInputBack() async throws {
    let hub = try FakeHub()
    let passed = AsyncStream.makeStream(of: Void.self)
    let tunnel = HubTunnel(url: await hub.start()) { if case .passed = $0 { passed.continuation.finish() } }
    await tunnel.open()
    let connection = await hub.connection()
    FakeHub.send(macStream, as: .binary, on: connection)
    for await _ in passed.stream {}
    let session = CanvasSession(tunnel: tunnel)
    try await session.start()
    while !session.isConnected { try await Task.sleep(for: .milliseconds(10)) }
    #expect(session.remoteSize == CGSize(width: 64, height: 48))

    session.key(keysym: 0x61, isDown: true)
    session.pointer(buttons: .left, at: CGPoint(x: 10, y: 20))
    let key = ClientMessage.keyEvent(downFlag: true, key: 0x61).serialize()
    let click = ClientMessage.pointerEvent(buttonMask: 1, x: 10, y: 20).serialize()
    var heard = Data()
    while heard.range(of: click) == nil { heard += await hub.bytes(1) }
    // The answer that the gateway checks: Apple's version, no sign-in, and a shared session.
    #expect(heard.starts(with: Data("RFB 003.889\n".utf8) + [1]))
    #expect([0x01, 0x81].contains(heard[13]))
    let keyAt = try #require(heard.range(of: key)?.lowerBound)
    #expect(keyAt < heard.range(of: click)!.lowerBound)
    session.stop()
  }
}

#if os(iOS)
import UIKit

@Suite("iOS remote screen", .serialized, .timeLimit(.minutes(1)))
@MainActor struct NativeScreenTests {
  @Test func hidingTheScreenCancelsInputWithoutEndingTheSession() async throws {
    let hub = try FakeHub()
    let events = AsyncStream.makeStream(of: ScreenEvent.self)
    let screen = RemoteScreen(url: await hub.start()) { event in
      events.continuation.yield(event)
      if case .tunnel(.closed) = event { events.continuation.finish() }
    }
    defer { screen.close() }
    let connection = await hub.connection()
    FakeHub.send(macStream, as: .binary, on: connection)
    var passed = false
    var size: CGSize?
    for await event in events.stream {
      if case .tunnel(.passed) = event { passed = true }
      if case .size(let width, let height) = event {
        size = CGSize(width: width, height: height)
        break
      }
    }
    try #require(passed && size == CGSize(width: 64, height: 48))

    let parent = UIView(frame: CGRect(x: 0, y: 0, width: 360, height: 280))
    let page = UIView(frame: CGRect(x: 12, y: 24, width: 320, height: 240))
    parent.backgroundColor = .systemBackground
    page.backgroundColor = .systemTeal
    parent.addSubview(page)
    let controls = CGRect(x: 240, y: 12, width: 68, height: 44)
    screen.place(over: page, at: page.bounds, holes: [controls])
    let canvas = try #require(parent.subviews.last as? RemoteCanvasView)
    canvas.layoutIfNeeded()
    #expect(canvas.frame == page.frame)
    #expect(parent.hitTest(CGPoint(x: 260, y: 44), with: nil) === page)
    #expect(parent.hitTest(CGPoint(x: 64, y: 92), with: nil) === canvas)
    let image = UIGraphicsImageRenderer(bounds: parent.bounds).image { parent.layer.render(in: $0.cgContext) }
    Attachment.record(try #require(image.pngData()), named: "remote-screen-overlay.png")

    // UIKit can defer a tap until after the user switches tabs. It must not reach the hidden Mac.
    let tap = try #require(canvas.gestureRecognizers?.compactMap { $0 as? UITapGestureRecognizer }.first)
    try #require(canvas.gestureRecognizerShouldBegin(tap))
    try #require(canvas.touchState.awaitedTap != nil)
    screen.place(over: page, at: nil, holes: [])
    #expect(canvas.isHidden && canvas.session.isHidden)
    #expect(canvas.touchState.awaitedTap == nil)
    #expect(parent.hitTest(CGPoint(x: 64, y: 92), with: nil) === page)
    screen.place(over: page, at: page.bounds, holes: [])
    #expect(!canvas.isHidden && !canvas.session.isHidden)
    #expect(canvas.session.isConnected)
    #expect(parent.hitTest(CGPoint(x: 260, y: 44), with: nil) === canvas)
    screen.key(keysym: 0x61, isDown: true)
    screen.key(keysym: 0x61, isDown: false)
    let down = ClientMessage.keyEvent(downFlag: true, key: 0x61).serialize()
    let up = ClientMessage.keyEvent(downFlag: false, key: 0x61).serialize()
    var heard = Data()
    while heard.range(of: up) == nil { heard += await hub.bytes(1) }
    let downAt = try #require(heard.range(of: down)?.lowerBound)
    let upAt = try #require(heard.range(of: up)?.lowerBound)
    #expect(downAt < upAt)

    page.removeFromSuperview()
    screen.place(over: page, at: page.bounds, holes: [])
    #expect(canvas.isHidden && canvas.session.isHidden)
    screen.close()
    parent.addSubview(page)
    screen.place(over: page, at: page.bounds, holes: [])
    #expect(canvas.isHidden)
    #expect(parent.subviews == [page])
  }
}
#endif
