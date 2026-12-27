import CoreGraphics
import Testing

@testable import RemoteDisplay

@Suite("Phone display rotation")
@MainActor struct PhoneRotationTests {
  @Test func zoomedPointerStillTargetsTheSamePixelAfterRotation() throws {
    let portrait = CGSize(width: 390, height: 844)
    let landscape = CGSize(width: 844, height: 390)
    let pixel = CGPoint(x: 2640, y: 1600)
    var viewport = Viewport(
      viewSize: portrait, contentSize: CGSize(width: 2880, height: 1800), backingScale: 3)
    viewport.magnify(by: 4, around: CGPoint(x: 195, y: 422))
    viewport.pan(by: CGSize(width: -500, height: -65))

    for size in [portrait, landscape, portrait] {
      viewport.viewSize = size
      viewport.backingScale = 3
      // Match RemoteCanvasView.layoutSubviews and its pointer clearance.
      if size == landscape {
        #expect(!viewport.visibleRect.contains(viewport.viewPoint(for: pixel)))
      }
      viewport.reveal(pixel, margin: 36)
      let point = viewport.viewPoint(for: pixel)
      let safe = viewport.visibleRect.insetBy(dx: 36, dy: 36)
      #expect((safe.minX...safe.maxX).contains(point.x))
      #expect((safe.minY...safe.maxY).contains(point.y))
      let tapped = try #require(viewport.remotePoint(for: point, clamped: false))
      #expect(abs(tapped.x - pixel.x) < 1e-6)
      #expect(abs(tapped.y - pixel.y) < 1e-6)
      #expect(viewport.magnification == 4)
      let offset = viewport.offset
      viewport.reveal(pixel, margin: 36)
      #expect(viewport.offset == offset)
    }
  }
}
