import Foundation

/// The X11 keysyms that the session types by itself.
public enum KeyboardInputHandler {
    public nonisolated static let keysymBackspace:  UInt32 = 0xFF08
    public nonisolated static let keysymTab:        UInt32 = 0xFF09
    public nonisolated static let keysymReturn:     UInt32 = 0xFF0D
    public nonisolated static let keysymEscape:     UInt32 = 0xFF1B
    public nonisolated static let keysymDelete:     UInt32 = 0xFFFF
    public nonisolated static let keysymHome:       UInt32 = 0xFF50
    public nonisolated static let keysymLeft:       UInt32 = 0xFF51
    public nonisolated static let keysymUp:         UInt32 = 0xFF52
    public nonisolated static let keysymRight:      UInt32 = 0xFF53
    public nonisolated static let keysymDown:       UInt32 = 0xFF54
    public nonisolated static let keysymPageUp:     UInt32 = 0xFF55
    public nonisolated static let keysymPageDown:   UInt32 = 0xFF56
    public nonisolated static let keysymEnd:        UInt32 = 0xFF57
    public nonisolated static let keysymInsert:     UInt32 = 0xFF63
    public nonisolated static let keysymPause:      UInt32 = 0xFF13
    public nonisolated static let keysymScrollLock: UInt32 = 0xFF14
    public nonisolated static let keysymPrint:      UInt32 = 0xFF61
    public nonisolated static let keysymNumLock:    UInt32 = 0xFF7F
    public nonisolated static let keysymF1:         UInt32 = 0xFFBE
    public nonisolated static let keysymF2:         UInt32 = 0xFFBF
    public nonisolated static let keysymF3:         UInt32 = 0xFFC0
    public nonisolated static let keysymF4:         UInt32 = 0xFFC1
    public nonisolated static let keysymF5:         UInt32 = 0xFFC2
    public nonisolated static let keysymF6:         UInt32 = 0xFFC3
    public nonisolated static let keysymF7:         UInt32 = 0xFFC4
    public nonisolated static let keysymF8:         UInt32 = 0xFFC5
    public nonisolated static let keysymF9:         UInt32 = 0xFFC6
    public nonisolated static let keysymF10:        UInt32 = 0xFFC7
    public nonisolated static let keysymF11:        UInt32 = 0xFFC8
    public nonisolated static let keysymF12:        UInt32 = 0xFFC9
    public nonisolated static let keysymShiftL:     UInt32 = 0xFFE1
    public nonisolated static let keysymShiftR:     UInt32 = 0xFFE2
    public nonisolated static let keysymControlL:   UInt32 = 0xFFE3
    public nonisolated static let keysymControlR:   UInt32 = 0xFFE4
    public nonisolated static let keysymCapsLock:   UInt32 = 0xFFE5
    public nonisolated static let keysymMetaL:      UInt32 = 0xFFE7
    public nonisolated static let keysymMetaR:      UInt32 = 0xFFE8
    public nonisolated static let keysymAltL:       UInt32 = 0xFFE9   // Option/Alt
    public nonisolated static let keysymAltR:       UInt32 = 0xFFEA
    public nonisolated static let keysymSuperL:     UInt32 = 0xFFEB   // Command
    public nonisolated static let keysymSuperR:     UInt32 = 0xFFEC

    public nonisolated static func keysymForCharacter(_ char: Character) -> UInt32 {
        guard let scalar = char.unicodeScalars.first else {
            return 0
        }

        let codePoint = scalar.value

        // ASCII printable range: keysym == code point
        if codePoint >= 0x0020 && codePoint <= 0x007E {
            return codePoint
        }

        // Latin-1 supplement: keysym == code point
        if codePoint >= 0x00A0 && codePoint <= 0x00FF {
            return codePoint
        }

        // Special cases for control characters
        switch codePoint {
        case 0x08: return keysymBackspace
        case 0x09: return keysymTab
        case 0x0D, 0x0A: return keysymReturn
        case 0x1B: return keysymEscape
        case 0x7F: return keysymDelete
        default: break
        }

        // Unicode keysym: add 0x01000000 to the code point
        // This is the standard X11 convention for Unicode keysyms
        if codePoint > 0x00FF {
            return 0x01000000 | codePoint
        }

        return codePoint
    }
}
