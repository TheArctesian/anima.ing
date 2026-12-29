import Foundation
import Network
import RFBProtocol
import RFBTransport

/// What the web view hears of the tunnel. The text messages are the hub's Guacamole instructions (K4 Section 4).
public enum TunnelEvent: Sendable {
  case opened
  case text(String)
  /// The device's own bytes began to come: the gateway signed in.
  case passed
  case closed(code: Int)
}

/// The session's WebSocket. Its text messages belong to the web view; its binary messages are the device's VNC stream,
/// which the engine reads through `RFBConnection`. The URL holds the ticket token, so nothing here logs it (LOG-007).
public actor HubTunnel: RFBConnection {
  static let subprotocol = "anima-vnc"
  /// The hub takes at most 64 KiB in one message.
  private static let sendLimit = 32 * 1024
  /// With this much unread the socket is not read, so a slow phone slows the Mac.
  private static let unreadLimit = 1024 * 1024
  private static let abnormal = 1006

  private let connection: NWConnection
  private let events: @Sendable (TunnelEvent) -> Void
  private var unread = Data()
  private var reader: CheckedContinuation<Void, Never>?
  private var room: CheckedContinuation<Void, Never>?
  private var disconnected: (@Sendable (VNCProtocolError) -> Void)?
  private var hasPassed = false
  private var isClosed = false

  public init(url: URL, events: @escaping @Sendable (TunnelEvent) -> Void) {
    let socket = NWProtocolWebSocket.Options()
    socket.autoReplyPing = true
    socket.setSubprotocols([Self.subprotocol])
    let tcp = NWProtocolTCP.Options()
    tcp.noDelay = true
    let parameters = url.scheme == "wss" ? NWParameters(tls: .init(), tcp: tcp) : NWParameters(tls: nil, tcp: tcp)
    parameters.defaultProtocolStack.applicationProtocols.insert(socket, at: 0)
    connection = NWConnection(to: .url(url), using: parameters)
    self.events = events
  }

  public func open() {
    connection.stateUpdateHandler = { [weak self] state in
      Task { await self?.changed(to: state) }
    }
    connection.start(queue: DispatchQueue(label: "ing.anima.remote-display", qos: .userInteractive))
  }

  private func changed(to state: NWConnection.State) {
    switch state {
    case .ready:
      events(.opened)
      Task { await listen() }
    // `waiting` is a refused or unreachable hub: the web view tries again with a new ticket.
    case .failed, .waiting, .cancelled:
      finish(code: Self.abnormal)
    default:
      break
    }
  }

  private func listen() async {
    while !isClosed {
      guard let (metadata, content) = await message() else { return finish(code: Self.abnormal) }
      switch metadata.opcode {
      case .text:
        events(.text(String(decoding: content, as: UTF8.self)))
      case .binary:
        if !hasPassed {
          hasPassed = true
          events(.passed)
        }
        unread.append(content)
        reader?.resume()
        reader = nil
        if unread.count > Self.unreadLimit {
          await withCheckedContinuation { room = $0 }
        }
      case .close:
        return finish(code: Self.number(of: metadata.closeCode))
      default:
        break
      }
    }
  }

  private func message() async -> (NWProtocolWebSocket.Metadata, Data)? {
    await withCheckedContinuation { continuation in
      connection.receiveMessage { content, context, _, error in
        let metadata = context?.protocolMetadata(definition: NWProtocolWebSocket.definition)
        if error == nil, let metadata = metadata as? NWProtocolWebSocket.Metadata {
          continuation.resume(returning: (metadata, content ?? Data()))
        } else {
          continuation.resume(returning: nil)
        }
      }
    }
  }

  private static func number(of code: NWProtocolWebSocket.CloseCode) -> Int {
    switch code {
    case .protocolCode(let defined): Int(defined.rawValue)
    case .applicationCode(let value), .privateCode(let value): Int(value)
    @unknown default: abnormal
    }
  }

  private func finish(code: Int) {
    guard !isClosed else { return }
    isClosed = true
    connection.stateUpdateHandler = nil
    connection.cancel()
    reader?.resume()
    reader = nil
    room?.resume()
    room = nil
    disconnected?(.connectionClosed)
    events(.closed(code: code))
  }

  /// Sends one text message of the web view. Not isolated, so messages keep the order of the calls.
  public nonisolated func send(text: String) {
    let context = NWConnection.ContentContext(
      identifier: "text", metadata: [NWProtocolWebSocket.Metadata(opcode: .text)])
    // A failed send also fails the read, which reports the end.
    connection.send(content: Data(text.utf8), contentContext: context, completion: .contentProcessed { _ in })
  }

  /// Ends the session with the normal close of a browser; the hub's close is not waited for.
  public func end(code: Int = 1000) async {
    guard !isClosed else { return }
    let metadata = NWProtocolWebSocket.Metadata(opcode: .close)
    metadata.closeCode = .protocolCode(.normalClosure)
    let context = NWConnection.ContentContext(identifier: "close", metadata: [metadata])
    await withCheckedContinuation { (done: CheckedContinuation<Void, Never>) in
      connection.send(content: nil, contentContext: context, completion: .contentProcessed { _ in done.resume() })
    }
    finish(code: code)
  }

  private func send(_ content: Data, as opcode: NWProtocolWebSocket.Opcode) async throws {
    guard !isClosed else { throw VNCProtocolError.connectionClosed }
    let context = NWConnection.ContentContext(
      identifier: "message", metadata: [NWProtocolWebSocket.Metadata(opcode: opcode)])
    try await withCheckedThrowingContinuation { (done: CheckedContinuation<Void, any Error>) in
      connection.send(content: content, contentContext: context, completion: .contentProcessed { error in
        if error == nil { done.resume() } else { done.resume(throwing: VNCProtocolError.connectionClosed) }
      })
    }
  }

  // MARK: The device's stream

  /// The socket is open before the engine starts.
  public func connect() async throws {
    if isClosed { throw VNCProtocolError.connectionClosed }
  }

  public func read(exactly count: Int) async throws -> Data {
    var result = Data()
    result.reserveCapacity(count)
    while result.count < count {
      result.append(try await read(upTo: count - result.count))
    }
    return result
  }

  public func read(upTo maxCount: Int) async throws -> Data {
    while unread.isEmpty {
      guard !isClosed else { throw VNCProtocolError.connectionClosed }
      await withCheckedContinuation { reader = $0 }
    }
    let taken = Data(unread.prefix(maxCount))
    unread.removeFirst(taken.count)
    if unread.count <= Self.unreadLimit {
      room?.resume()
      room = nil
    }
    return taken
  }

  public func send(_ data: Data) async throws {
    var rest = data[...]
    while !rest.isEmpty {
      let piece = rest.prefix(Self.sendLimit)
      rest = rest.dropFirst(piece.count)
      try await send(Data(piece), as: .binary)
    }
  }

  public func close() async {
    await end()
  }

  public func setDisconnectHandler(_ handler: (@Sendable (VNCProtocolError) -> Void)?) async {
    disconnected = handler
  }
}
