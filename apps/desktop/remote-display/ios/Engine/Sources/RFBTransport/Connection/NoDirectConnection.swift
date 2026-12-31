import Foundation
import RFBProtocol

/// Stands where the engine would dial a host itself. Anima gives it a tunnel through the hub, always.
public struct NoDirectConnection: RFBConnection {
    private static let refusal = VNCProtocolError.connectionClosed

    public init() {}

    public func connect() async throws { throw Self.refusal }
    public func read(exactly count: Int) async throws -> Data { throw Self.refusal }
    public func read(upTo maxCount: Int) async throws -> Data { throw Self.refusal }
    public func send(_ data: Data) async throws { throw Self.refusal }
    public func close() async {}
    public func setDisconnectHandler(_ handler: (@Sendable (VNCProtocolError) -> Void)?) async {}
}
