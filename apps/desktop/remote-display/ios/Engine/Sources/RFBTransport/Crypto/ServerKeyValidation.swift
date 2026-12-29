import CryptoKit
import Foundation
import RFBProtocol

/// The key an RSA-AES server proves it is the same server with.
///
/// Nothing vouches for the key but the person connecting: the host is asked,
/// and is expected to remember the answer.
public struct VNCServerKeyValidationRequest: Sendable {
    public let host: String
    public let port: UInt16
    public let keyBits: Int
    /// The key as the server sent it: its length in bits, its modulus and
    /// its exponent.
    public let keyData: Data

    public init(host: String, port: UInt16, keyBits: Int, keyData: Data) {
        self.host = host
        self.port = port
        self.keyBits = keyBits
        self.keyData = keyData
    }

    /// What RealVNC Server shows as its signature and TigerVNC as a
    /// fingerprint: the first eight bytes of the key's SHA-1, in hexadecimal.
    public var signature: String {
        Insecure.SHA1.hash(data: keyData).prefix(8)
            .map { String(format: "%02x", $0) }
            .joined(separator: "-")
    }

    /// The whole of the key's SHA-256, for telling one key from another.
    public var sha256: Data {
        Data(SHA256.hash(data: keyData))
    }
}

public typealias VNCServerKeyValidationHandler = @Sendable (
    VNCServerKeyValidationRequest
) async -> VNCCertificateValidationResult
