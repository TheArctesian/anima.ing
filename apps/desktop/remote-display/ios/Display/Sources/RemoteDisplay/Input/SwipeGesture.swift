import CoreGraphics

/// Which way a movement of the fingers across the screen went.
public enum SwipeDirection: String, Codable, CaseIterable, Identifiable, Sendable {
    case up, down, left, right

    public var id: Self { self }

    /// The direction a movement counts as, when it counts as one at all.
    ///
    /// A swipe is what someone meant when the hand went one way a good deal
    /// more than the other, so a movement near the diagonal is not a swipe in
    /// any direction, and neither is one too short to have been anything but
    /// a slip.
    ///
    /// - Parameter translation: How far the fingers travelled, in a view's own
    ///   coordinates, where a negative y is a movement up the screen.
    public static func resolve(
        translation: CGPoint,
        minimumTravel: CGFloat = 40,
        straightness: CGFloat = 1.5
    ) -> SwipeDirection? {
        let x = abs(translation.x)
        let y = abs(translation.y)
        guard max(x, y) >= minimumTravel else { return nil }
        guard max(x, y) >= min(x, y) * straightness else { return nil }
        if x > y { return translation.x > 0 ? .right : .left }
        return translation.y > 0 ? .down : .up
    }
}
