#if os(iOS)
import Testing
import UIKit

@testable import RemoteDisplay

@Suite("Phone remote display", .serialized)
@MainActor struct NativeCanvasTests {
  private func makeCanvas() throws -> RemoteCanvasView {
    // The view needs a session, but these UIKit interactions never open the tunnel.
    let url = try #require(URL(string: "ws://127.0.0.1:47101"))
    let tunnel = HubTunnel(url: url) { _ in }
    return RemoteCanvasView(session: CanvasSession(tunnel: tunnel))
  }

  @Test func controlsReceiveTouchesThroughOverlappingHolesAfterResizing() throws {
    let canvas = try makeCanvas()
    let parent = UIView(frame: CGRect(x: 0, y: 0, width: 900, height: 900))
    let controls = UIView(frame: parent.bounds)
    parent.addSubview(controls)
    parent.addSubview(canvas)
    #expect(canvas.isAccessibilityElement)
    #expect(canvas.accessibilityLabel == "Remote display")
    #expect(canvas.accessibilityTraits.contains(.allowsDirectInteraction))

    let menus = [CGRect(x: 10, y: 48, width: 120, height: 88), CGRect(x: 100, y: 80, width: 94, height: 86)]
    for size in [CGSize(width: 320, height: 600), CGSize(width: 600, height: 320)] {
      let origin = CGPoint(x: 30, y: 60)
      canvas.place(at: CGRect(origin: origin, size: size), holes: menus)
      canvas.layoutIfNeeded()
      let mask = try #require((canvas.layer.mask as? CAShapeLayer)?.path)
      for point in [CGPoint(x: 32, y: 62), CGPoint(x: 110, y: 100), CGPoint(x: 165, y: 144)] {
        #expect(parent.hitTest(point, with: nil) === controls)
        #expect(!mask.contains(canvas.convert(point, from: parent)))
      }
      let corner = CGPoint(x: canvas.frame.maxX - 2, y: canvas.frame.maxY - 2)
      #expect(parent.hitTest(corner, with: nil) === canvas)
      #expect(mask.contains(canvas.convert(corner, from: parent)))
      #expect(canvas.session.viewport.viewSize == size)
    }
    canvas.place(at: canvas.frame, holes: [])
    #expect(canvas.layer.mask == nil)
    #expect(parent.hitTest(CGPoint(x: 110, y: 100), with: nil) === canvas)
  }

  @Test func directInteractionFollowsVisiblePixelsWhenMenusMove() throws {
    let canvas = try makeCanvas()
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 640, height: 640))
    let page = UIView(frame: CGRect(x: 9, y: 17, width: 620, height: 620))
    window.addSubview(page)
    page.addSubview(canvas)
    // A menu and its submenu overlap. Translate both with the canvas, then rotate.
    let frames = [
      CGRect(x: 0, y: 0, width: 320, height: 568),
      CGRect(x: 32, y: 40, width: 320, height: 568),
      CGRect(x: 16, y: 8, width: 568, height: 320),
    ]
    for (index, frame) in frames.enumerated() {
      let menu = CGRect(x: frame.minX + 24, y: frame.minY + 48, width: 164, height: 96)
      let submenu = menu.offsetBy(dx: 100, dy: 56)
      canvas.place(at: frame, holes: [menu, submenu])
      canvas.layoutIfNeeded()
      let path = try #require(canvas.accessibilityPath)
      for local in [CGPoint(x: 36, y: 60), CGPoint(x: 146, y: 130),
                    CGPoint(x: 256, y: 180), CGPoint(x: 8, y: 8),
                    CGPoint(x: frame.width - 4, y: frame.height - 4)] {
        let screen = canvas.convert(local, to: window.screen.coordinateSpace)
        #expect(path.contains(screen) == canvas.point(inside: local, with: nil))
      }
      // Draw the direct-interaction region in screen coordinates, with the menu cutouts.
      let image = UIGraphicsImageRenderer(bounds: window.bounds).image { context in
        UIColor.systemBackground.setFill()
        context.fill(window.bounds)
        UIColor.systemTeal.setFill()
        path.fill()
      }
      Attachment.record(image, named: "direct-interaction-\(index).png")
    }
    canvas.place(at: canvas.frame, holes: [])
    #expect(canvas.accessibilityPath == nil)
    #expect(canvas.point(inside: CGPoint(x: 36, y: 60), with: nil))
  }

  @Test func aCoveredCanvasLeavesAccessibilityUntilPixelsReturn() throws {
    let canvas = try makeCanvas()
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 640, height: 640))
    window.addSubview(canvas)
    let frame = CGRect(x: 12, y: 32, width: 320, height: 568)
    let top = CGRect(x: 0, y: 0, width: 360, height: 320)
    let bottom = CGRect(x: 0, y: 310, width: 360, height: 320)
    for covers in [[frame], [top, bottom]] {
      canvas.place(at: frame, holes: covers)
      canvas.layoutIfNeeded()
      #expect(!canvas.isAccessibilityElement)
      #expect(!canvas.point(inside: CGPoint(x: 16, y: 16), with: nil))

      canvas.place(at: frame, holes: [top])
      #expect(canvas.isAccessibilityElement)
      #expect(canvas.accessibilityTraits.contains(.allowsDirectInteraction))
      #expect(canvas.point(inside: CGPoint(x: 16, y: 400), with: nil))
    }
    canvas.place(at: frame, holes: [frame])
    #expect(!canvas.isAccessibilityElement)
    canvas.place(at: frame, holes: [])
    #expect(canvas.isAccessibilityElement)
    #expect(canvas.point(inside: CGPoint(x: 16, y: 16), with: nil))
  }

  @Test func aDragAndPinchCannotResumeWhenTheCanvasReturns() throws {
    let canvas = try makeCanvas()
    let window = UIWindow()
    window.addSubview(canvas)
    #expect(canvas.window === window)
    canvas.buttons = .left
    canvas.touchState.isDragging = true
    canvas.lastDragViewPoint = CGPoint(x: 32, y: 70)
    canvas.removeFromSuperview()
    #expect(canvas.buttons.isEmpty)
    #expect(!canvas.touchState.isDragging)
    #expect(canvas.lastDragViewPoint == nil)

    window.addSubview(canvas)
    canvas.touchState.twoFingerStarted = true
    canvas.touchState.twoFingerMode = .zoom
    canvas.removeFromSuperview()
    window.addSubview(canvas)
    #expect(!canvas.touchState.twoFingerStarted)
    #expect(canvas.touchState.twoFingerMode == .undecided)
    canvas.trackpadPinchUnderWay = true
    canvas.isHoveringWithPointer = true
    canvas.removeFromSuperview()
    #expect(!canvas.trackpadPinchUnderWay)
    #expect(!canvas.isHoveringWithPointer)
  }

  @Test func leavingTheWindowDiscardsAnUndeliveredTap() throws {
    let canvas = try makeCanvas()
    let window = UIWindow()
    window.addSubview(canvas)
    canvas.touchState.awaitedTap = .init(fingers: 1, viewPoint: .zero, time: 1)
    canvas.removeFromSuperview()
    #expect(canvas.touchState.awaitedTap == nil)
    window.addSubview(canvas)
    #expect(canvas.touchState.awaitedTap == nil)
  }
}
#endif
