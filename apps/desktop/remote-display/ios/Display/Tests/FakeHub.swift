import Foundation
import Network

/// The hub's side of one WebSocket on this computer.
final class FakeHub: @unchecked Sendable {
  private let listener: NWListener
  private let queue = DispatchQueue(label: "fake-hub")
  private let arrivals = AsyncStream.makeStream(of: (NWProtocolWebSocket.Opcode, Data).self)
  private let connections = AsyncStream.makeStream(of: NWConnection.self)
  let asked = AsyncStream.makeStream(of: [String].self)

  init() throws {
    let socket = NWProtocolWebSocket.Options()
    let asked = asked
    socket.setClientRequestHandler(queue) { protocols, _ in
      asked.continuation.yield(protocols)
      return NWProtocolWebSocket.Response(status: .accept, subprotocol: protocols.first)
    }
    let parameters = NWParameters.tcp
    parameters.requiredInterfaceType = .loopback
    parameters.defaultProtocolStack.applicationProtocols.insert(socket, at: 0)
    listener = try NWListener(using: parameters, on: .any)
  }

  func start() async -> URL {
    listener.newConnectionHandler = { [self] connection in
      // A newly accepted TCP socket is not a WebSocket until the upgrade finishes.
      connection.stateUpdateHandler = { [weak connection, connections] state in
        guard case .ready = state, let connection else { return }
        connection.stateUpdateHandler = nil
        connections.continuation.yield(connection)
      }
      connection.start(queue: queue)
      receive(on: connection)
    }
    await withCheckedContinuation { ready in
      listener.stateUpdateHandler = { if case .ready = $0 { ready.resume() } }
      listener.start(queue: queue)
    }
    return URL(string: "ws://127.0.0.1:\(listener.port!.rawValue)/tunnel?token=t")!
  }

  private func receive(on connection: NWConnection) {
    connection.receiveMessage { [self] content, context, _, error in
      let metadata = context?.protocolMetadata(definition: NWProtocolWebSocket.definition)
      guard error == nil, let metadata = metadata as? NWProtocolWebSocket.Metadata else { return }
      arrivals.continuation.yield((metadata.opcode, content ?? Data()))
      receive(on: connection)
    }
  }

  func connection() async -> NWConnection {
    for await connection in connections.stream { return connection }
    fatalError("the listener stopped")
  }

  func messages(_ count: Int) async -> [(NWProtocolWebSocket.Opcode, Data)] {
    var heard: [(NWProtocolWebSocket.Opcode, Data)] = []
    for await message in arrivals.stream {
      heard.append(message)
      if heard.count == count { break }
    }
    return heard
  }

  /// The bytes of the binary messages, once there are `count` or more.
  func bytes(_ count: Int) async -> Data {
    var heard = Data()
    for await (opcode, content) in arrivals.stream where opcode == .binary {
      heard.append(content)
      if heard.count >= count { break }
    }
    return heard
  }

  static func send(_ data: Data, as opcode: NWProtocolWebSocket.Opcode, on connection: NWConnection, code: UInt16? = nil) {
    let metadata = NWProtocolWebSocket.Metadata(opcode: opcode)
    if let code { metadata.closeCode = .privateCode(code) }
    connection.send(
      content: data, contentContext: .init(identifier: "m", metadata: [metadata]), completion: .contentProcessed { _ in })
  }
}
