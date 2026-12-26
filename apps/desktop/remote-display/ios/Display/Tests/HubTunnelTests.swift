import Foundation
import Network
import RFBProtocol
import Testing

@testable import RemoteDisplay

@Suite("The tunnel of a session", .timeLimit(.minutes(1)))
struct HubTunnelTests {
  private func opened() async throws -> (FakeHub, NWConnection, HubTunnel, AsyncStream<TunnelEvent>) {
    let hub = try FakeHub()
    let events = AsyncStream.makeStream(of: TunnelEvent.self)
    let tunnel = HubTunnel(url: await hub.start()) { events.continuation.yield($0) }
    await tunnel.open()
    return (hub, await hub.connection(), tunnel, events.stream)
  }

  @Test func itAsksForThePassedPicture() async throws {
    let (hub, _, _, _) = try await opened()
    for await protocols in hub.asked.stream {
      #expect(protocols == ["anima-vnc"])
      break
    }
  }

  @Test func textGoesToThePageAndBytesToTheEngine() async throws {
    let (_, connection, tunnel, events) = try await opened()
    FakeHub.send(Data("3.nop;".utf8), as: .text, on: connection)
    FakeHub.send(Data([1, 2, 3]), as: .binary, on: connection)
    FakeHub.send(Data([4, 5]), as: .binary, on: connection)
    var heard: [String] = []
    for await event in events {
      switch event {
      case .opened: heard.append("opened")
      case .text(let text): heard.append(text)
      case .passed: heard.append("passed")
      case .closed: heard.append("closed")
      }
      if heard.count == 3 { break }
    }
    #expect(heard == ["opened", "3.nop;", "passed"])
    #expect(try await tunnel.read(exactly: 4) == Data([1, 2, 3, 4]))
    #expect(try await tunnel.read(upTo: 9) == Data([5]))
  }

  @Test func textKeepsTheOrderOfTheCallsAndBytesStayWhole() async throws {
    let (hub, _, tunnel, events) = try await opened()
    for await _ in events { break }
    for number in 0..<20 { tunnel.send(text: "\(number)") }
    let texts = await hub.messages(20)
    #expect(texts.map { String(decoding: $0.1, as: UTF8.self) } == (0..<20).map(String.init))
    let bytes = Data((0..<70_000).map { UInt8(truncatingIfNeeded: $0) })
    try await tunnel.send(bytes)
    let pieces = await hub.messages(3)
    #expect(pieces.allSatisfy { $0.0 == .binary && $0.1.count <= 65_536 })
    #expect(pieces.reduce(Data()) { $0 + $1.1 } == bytes)
  }

  @Test func theHubsCloseCodeReachesThePageAndEndsTheEngine() async throws {
    let (_, connection, tunnel, events) = try await opened()
    // An upgrade refusal has no WebSocket close code. Check the connection before sending a close frame.
    var received = events.makeAsyncIterator()
    guard case .opened = await received.next() else {
      Issue.record("The tunnel did not open before the hub closed it.")
      return
    }
    FakeHub.send(Data(), as: .close, on: connection, code: 4002)
    guard case .closed(let code) = await received.next() else {
      Issue.record("The tunnel did not report the hub's close frame.")
      return
    }
    #expect(code == 4002)
    await #expect(throws: VNCProtocolError.self) { try await tunnel.read(exactly: 1) }
  }

  @Test func aHubThatIsNotThereClosesAsABrowserDoes() async {
    let events = AsyncStream.makeStream(of: TunnelEvent.self)
    let tunnel = HubTunnel(url: URL(string: "ws://127.0.0.1:9/")!) { events.continuation.yield($0) }
    await tunnel.open()
    for await event in events.stream {
      guard case .closed(let code) = event else { continue }
      #expect(code == 1006)
      break
    }
  }
}
