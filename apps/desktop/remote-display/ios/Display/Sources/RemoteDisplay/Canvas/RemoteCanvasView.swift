// From OpenScreens 1.6.5 `RemoteCanvas+iOS.swift` (MIT, Burak Goncu), without its keyboard, deck and hinge: the web view
// around the canvas has those.

#if os(iOS)
import QuartzCore
import RFBProtocol
import UIKit
import rootshellVNC

/// Hosts the engine's picture layer and turns touches, Apple Pencil, mouse and trackpad input into remote input. This
/// file owns the picture and the pointer drawn on it; `TouchInput` owns the gestures.
public final class RemoteCanvasView: UIView {
  let session: CanvasSession

  /// Keeps a zoomed picture inside the view.
  private let pictureLayer = CALayer()
  /// The pointer, drawn here so that it moves without waiting for the network.
  private let cursorLayer = CALayer()
  private var cursorHotspot = CGPoint.zero
  private var isTracking = false
  /// The parts that a menu or a dialog of the web view covers: not drawn, and touches go through to the web view.
  private var holes: [CGRect] = []

  // MARK: State shared with the gestures

  var pointerLocation = CGPoint.zero
  var hasPlacedPointer = false
  var buttons: PointerButtons = []
  var isHoveringWithPointer = false
  var trackpadPinchUnderWay = false
  var touchState = TouchState()
  var momentum: ScrollMomentum?
  var momentumLink: CADisplayLink?
  var momentumTimestamp: CFTimeInterval = 0
  var edgePanLink: CADisplayLink?
  var lastDragViewPoint: CGPoint?

  public init(session: CanvasSession) {
    self.session = session
    super.init(frame: .zero)
    backgroundColor = .black
    isMultipleTouchEnabled = true
    clipsToBounds = true
    isAccessibilityElement = true
    accessibilityLabel = "Remote display"
    accessibilityTraits = .allowsDirectInteraction

    pictureLayer.masksToBounds = true
    layer.addSublayer(pictureLayer)
    pictureLayer.addSublayer(session.engine.framebufferPresenter.layer)
    cursorLayer.zPosition = 10
    cursorLayer.shadowColor = UIColor.black.cgColor
    cursorLayer.shadowOpacity = 0.35
    cursorLayer.shadowRadius = 1.5
    cursorLayer.shadowOffset = CGSize(width: 0, height: 1)
    pictureLayer.addSublayer(cursorLayer)
    installGestures()
  }

  @available(*, unavailable)
  public required init?(coder: NSCoder) {
    fatalError("init(coder:) has not been implemented")
  }

  /// Puts the canvas over the web view's pane, with `holes` in the same coordinates.
  public func place(at frame: CGRect, holes: [CGRect]) {
    if self.frame != frame { self.frame = frame }
    let local = holes.map { $0.offsetBy(dx: -frame.minX, dy: -frame.minY).intersection(bounds) }.filter { !$0.isEmpty }
    guard local != self.holes else { return }
    self.holes = local
    applyHoles()
  }

  private func applyHoles() {
    guard !holes.isEmpty else {
      isAccessibilityElement = true
      layer.mask = nil
      return
    }
    let path = UIBezierPath(rect: bounds)
    // Two holes that overlap would fill each other again under the even-odd rule, so each cuts by itself.
    var shown = path.cgPath
    for hole in holes { shown = shown.subtracting(CGPath(rect: hole, transform: nil)) }
    // A web dialog may cover every pixel, including through overlapping panels.
    isAccessibilityElement = !shown.isEmpty
    let mask = CAShapeLayer()
    mask.path = shown
    layer.mask = mask
  }

  public override func point(inside point: CGPoint, with event: UIEvent?) -> Bool {
    super.point(inside: point, with: event) && !holes.contains { $0.contains(point) }
  }

  // The direct-interaction highlight must leave the same openings as the picture.
  // Convert on demand because the page can move without changing the local mask.
  public override var accessibilityPath: UIBezierPath? {
    get {
      guard let window, let mask = (layer.mask as? CAShapeLayer)?.path else { return super.accessibilityPath }
      let screen = window.screen.coordinateSpace
      let origin = convert(CGPoint.zero, to: screen)
      let x = convert(CGPoint(x: 1, y: 0), to: screen)
      let y = convert(CGPoint(x: 0, y: 1), to: screen)
      let path = UIBezierPath(cgPath: mask)
      path.apply(CGAffineTransform(a: x.x - origin.x, b: x.y - origin.y,
                                   c: y.x - origin.x, d: y.y - origin.y,
                                   tx: origin.x, ty: origin.y))
      return path
    }
    set { super.accessibilityPath = newValue }
  }

  // MARK: Life cycle

  public override func didMoveToWindow() {
    super.didMoveToWindow()
    if window != nil {
      guard !isTracking else { return }
      isTracking = true
      track(.layout)
      track(.cursor)
    } else {
      isTracking = false
      releaseAllInput()
    }
  }

  private enum Tracked: Sendable {
    case layout, cursor
  }

  /// Runs one of the update passes again when something that it read changes.
  private func track(_ subject: Tracked) {
    guard isTracking else { return }
    withObservationTracking {
      switch subject {
      case .layout: applyLayout()
      case .cursor: applyCursor()
      }
    } onChange: { [weak self] in
      Task { @MainActor [weak self] in self?.track(subject) }
    }
  }

  // MARK: Layout

  private var displayScale: CGFloat { window?.screen.scale ?? traitCollection.displayScale }

  public override func layoutSubviews() {
    super.layoutSubviews()
    session.viewport.viewSize = bounds.size
    session.viewport.backingScale = displayScale
    applyLayout()
    applyHoles()
    if hasPlacedPointer { revealPointer() }
  }

  private func applyLayout() {
    let size = session.remoteSize
    if session.viewport.contentSize != size { session.viewport.contentSize = size }
    if size.width > 0 {
      pointerLocation = hasPlacedPointer
        ? CGPoint(x: min(max(0, pointerLocation.x), size.width - 1), y: min(max(0, pointerLocation.y), size.height - 1))
        : CGPoint(x: size.width / 2, y: size.height / 2)
      hasPlacedPointer = true
    }
    let area = session.viewport.usableRect
    let framebuffer = session.engine.framebufferPresenter.layer
    withoutAnimation {
      pictureLayer.bounds = area
      pictureLayer.position = CGPoint(x: area.midX, y: area.midY)
      framebuffer.contentsScale = displayScale
      framebuffer.frame = session.viewport.contentRect
    }
    positionCursor()
  }

  private func withoutAnimation(_ change: () -> Void) {
    CATransaction.begin()
    CATransaction.setDisableActions(true)
    change()
    CATransaction.commit()
  }

  // MARK: Pointer

  private var drawsCursor: Bool {
    session.isConnected && session.engine.activeCursorRendering == .client
      && session.engine.remoteCursorPresence != .hidden
  }

  private func applyCursor() {
    _ = session.viewport.scale
    guard drawsCursor else {
      cursorLayer.isHidden = true
      return
    }
    let cursor = session.engine.remoteCursor
    let image = cursor?.image ?? Self.fallbackArrow
    let hotspot = cursor.map { CGPoint(x: $0.hotspotX, y: $0.hotspotY) } ?? CGPoint(x: 4, y: 3)
    // Its size on the remote screen, but large enough to follow when the desktop is scaled down to a phone.
    let height = min(max(CGFloat(image.height) * session.viewport.scale, 20), 72)
    let factor = height / CGFloat(max(1, image.height))
    cursorHotspot = CGPoint(x: hotspot.x * factor, y: hotspot.y * factor)
    withoutAnimation {
      cursorLayer.contents = image
      cursorLayer.contentsScale = displayScale
      cursorLayer.anchorPoint = .zero
      cursorLayer.bounds = CGRect(x: 0, y: 0, width: CGFloat(image.width) * factor, height: height)
      cursorLayer.isHidden = false
    }
    positionCursor()
  }

  func positionCursor() {
    guard !cursorLayer.isHidden else { return }
    let point = session.viewport.viewPoint(for: pointerLocation)
    withoutAnimation {
      cursorLayer.position = CGPoint(x: point.x - cursorHotspot.x, y: point.y - cursorHotspot.y)
    }
  }

  func refreshCursorVisibility() {
    applyCursor()
  }

  /// Moves a zoomed picture so that the pointer is on the screen.
  @discardableResult
  func revealPointer() -> Bool {
    session.viewport.reveal(pointerLocation, margin: 36)
  }

  /// An arrow for the time before the Mac described its pointer.
  private static let fallbackArrow: CGImage = {
    let image = UIGraphicsImageRenderer(size: CGSize(width: 28, height: 40)).image { context in
      let path = UIBezierPath()
      path.move(to: CGPoint(x: 4, y: 3))
      path.addLine(to: CGPoint(x: 4, y: 31))
      path.addLine(to: CGPoint(x: 11, y: 25))
      path.addLine(to: CGPoint(x: 16, y: 36))
      path.addLine(to: CGPoint(x: 20.5, y: 34))
      path.addLine(to: CGPoint(x: 15.5, y: 23.5))
      path.addLine(to: CGPoint(x: 24, y: 23.5))
      path.close()
      context.cgContext.setLineJoin(.round)
      UIColor.white.setStroke()
      path.lineWidth = 3
      path.stroke()
      UIColor.black.setFill()
      path.fill()
    }
    return image.cgImage!
  }()
}
#endif
