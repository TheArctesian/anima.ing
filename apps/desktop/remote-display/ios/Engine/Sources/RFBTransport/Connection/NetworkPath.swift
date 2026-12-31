import Foundation

public enum NetworkPathInterfaceKind: Sendable, Equatable {
    case cellular
    case wifi
    case wiredEthernet
    case loopback
    case other
}

public struct NetworkPathCharacteristics: Sendable, Equatable {
    public let interface: NetworkPathInterfaceKind
    public let usesOtherInterface: Bool
    public let isExpensive: Bool
    public let isConstrained: Bool

    public init(
        interface: NetworkPathInterfaceKind,
        usesOtherInterface: Bool,
        isExpensive: Bool,
        isConstrained: Bool
    ) {
        self.interface = interface
        self.usesOtherInterface = usesOtherInterface
        self.isExpensive = isExpensive
        self.isConstrained = isConstrained
    }
}
