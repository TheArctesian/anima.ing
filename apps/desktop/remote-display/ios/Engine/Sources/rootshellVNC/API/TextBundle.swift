import Foundation

extension Bundle {
    /// The engine is linked into the app as one static library, which carries no resource bundle. Its
    /// texts are then their English keys.
    static var module: Bundle { .main }
}
