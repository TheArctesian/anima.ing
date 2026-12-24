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
