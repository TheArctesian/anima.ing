import CoreGraphics
import Foundation
import Testing
@testable import RemoteDisplay

@Suite("Swipe direction")
@MainActor struct SwipeDirectionTests {

    @Test func aFlickUpTheScreenIsUp() {
        // A view's own coordinates, where going up the screen is negative.
        #expect(SwipeDirection.resolve(translation: CGPoint(x: 4, y: -120)) == .up)
        #expect(SwipeDirection.resolve(translation: CGPoint(x: -4, y: 120)) == .down)
        #expect(SwipeDirection.resolve(translation: CGPoint(x: 120, y: 4)) == .right)
        #expect(SwipeDirection.resolve(translation: CGPoint(x: -120, y: -4)) == .left)
    }

    @Test func aMovementTooShortToHaveMeantAnythingIsNotASwipe() {
        #expect(SwipeDirection.resolve(translation: CGPoint(x: 0, y: -30)) == nil)
        #expect(SwipeDirection.resolve(translation: .zero) == nil)
    }

    @Test func aMovementNearTheDiagonalIsNotASwipeEither() {
        // Three fingers that went up and to the side said neither.
        #expect(SwipeDirection.resolve(translation: CGPoint(x: -90, y: -90)) == nil)
        #expect(SwipeDirection.resolve(translation: CGPoint(x: 70, y: -100)) == nil)
        // Past the ratio, and the longer way decides.
        #expect(SwipeDirection.resolve(translation: CGPoint(x: 60, y: -100)) == .up)
    }

    @Test func theRatioCanBeAskedFor() {
        let translation = CGPoint(x: 70, y: -100)
        #expect(SwipeDirection.resolve(translation: translation) == nil)
        #expect(SwipeDirection.resolve(translation: translation, straightness: 1.2) == .up)
    }
}
