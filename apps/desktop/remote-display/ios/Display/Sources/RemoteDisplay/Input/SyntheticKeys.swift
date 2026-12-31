import Foundation

/// A key going down or up on the remote computer.
public struct KeyTransition: Equatable, Sendable {
    public var keysym: UInt32
    public var isDown: Bool
    /// The macOS virtual key code of the key, for a server that takes keys by
    /// position. `nil` sends the keysym alone.
    public var keyCode: UInt16?

    public init(keysym: UInt32, isDown: Bool, keyCode: UInt16? = nil) {
        self.keysym = keysym
        self.isDown = isDown
        self.keyCode = keyCode
    }

    /// The same key, released.
    var released: KeyTransition {
        KeyTransition(keysym: keysym, isDown: false, keyCode: keyCode)
    }
}

/// One of the eight modifier keys on a keyboard.
public enum ModifierKey: Hashable, Sendable, CaseIterable {
    case leftShift, rightShift
    case leftControl, rightControl
    case leftOption, rightOption
    case leftCommand, rightCommand

    public var modifier: KeyModifiers {
        switch self {
        case .leftShift, .rightShift: .shift
        case .leftControl, .rightControl: .control
        case .leftOption, .rightOption: .option
        case .leftCommand, .rightCommand: .command
        }
    }

    /// The key's X11 keysym before any remapping for the remote system:
    /// Option is Alt and Command is Super.
    public var keysym: UInt32 {
        switch self {
        case .leftShift: Keysym.shiftLeft
        case .rightShift: Keysym.shiftRight
        case .leftControl: Keysym.controlLeft
        case .rightControl: Keysym.controlRight
        case .leftOption: Keysym.altLeft
        case .rightOption: Keysym.altRight
        case .leftCommand: Keysym.superLeft
        case .rightCommand: Keysym.superRight
        }
    }

    /// The key's macOS virtual key code.
    public var macKeyCode: UInt16 {
        switch self {
        case .leftShift: 56
        case .rightShift: 60
        case .leftControl: 59
        case .rightControl: 62
        case .leftOption: 58
        case .rightOption: 61
        case .leftCommand: 55
        case .rightCommand: 54
        }
    }

    public init?(macKeyCode: UInt16) {
        guard let key = Self.allCases.first(where: { $0.macKeyCode == macKeyCode }) else { return nil }
        self = key
    }

    /// A modifier key from its USB HID keyboard usage (`0xE0`–`0xE7`).
    public init?(hidUsage: Int) {
        switch hidUsage {
        case 0xE0: self = .leftControl
        case 0xE1: self = .leftShift
        case 0xE2: self = .leftOption
        case 0xE3: self = .leftCommand
        case 0xE4: self = .rightControl
        case 0xE5: self = .rightShift
        case 0xE6: self = .rightOption
        case 0xE7: self = .rightCommand
        default: return nil
        }
    }
}

// MARK: - Keys pressed for the user

/// Key events for input that does not come from a physical keyboard: toolbar
/// shortcuts, the key bar above the on-screen keyboard, typed text.
public enum SyntheticKeys {

    /// The events that press a key with modifiers held, and the events that
    /// let everything go again.
    ///
    /// A Mac cancels held Shift and Option when they would change the
    /// character it was asked for, so there a combination has to be put the
    /// way the Mac will keep it: an upper-case letter for Shift, and the key
    /// by position for Option.
    public static func combination(
        keysym: UInt32,
        modifiers: KeyModifiers,
        remoteIsMac: Bool,
        takesKeyCodes: Bool,
        convention: ModifierConvention
    ) -> (press: [KeyTransition], release: [KeyTransition]) {
        var modifiers = modifiers
        var key = KeyTransition(keysym: keysym, isDown: true)

        let isCharacter = keysym < 0xFF00 || keysym >= 0x0100_0000
        if isCharacter, modifiers.contains(.shift), let upper = uppercased(keysym) {
            // Shift and a letter is the capital letter, everywhere.
            key.keysym = upper
        } else if remoteIsMac, isCharacter, !modifiers.contains(.command),
                  !modifiers.isDisjoint(with: [.shift, .option]),
                  takesKeyCodes, let macKey = KeyCodes.macKey(forKeysym: keysym) {
            key.keyCode = macKey.code
            if macKey.needsShift {
                modifiers.insert(.shift)
            }
        }

        let modifierKeys = convention.keysyms(for: modifiers).map {
            KeyTransition(
                keysym: $0, isDown: true,
                keyCode: key.keyCode == nil ? nil : KeyCodes.macKey(forKeysym: $0)?.code)
        }
        return (
            press: modifierKeys + [key],
            release: [key.released] + modifierKeys.reversed().map(\.released))
    }

    private static func uppercased(_ keysym: UInt32) -> UInt32? {
        let value = keysym >= 0x0100_0000 ? keysym & 0x00FF_FFFF : keysym
        guard let scalar = Unicode.Scalar(value), scalar.properties.isAlphabetic else { return nil }
        let upper = String(scalar).uppercased()
        guard upper.unicodeScalars.count == 1, let result = upper.unicodeScalars.first else { return nil }
        return Keysym.scalar(result)
    }
}
