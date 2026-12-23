// From OpenScreens 1.6.5 `RemoteSession.swift` (MIT, Burak Goncu): the pointer and gesture half, for one Mac.

import Foundation
import Observation
import RFBProtocol
import RFBTransport
import rootshellVNC

/// One session on a Mac through the hub: the engine, the zoom, and what the fingers send.
@Observable
public final class CanvasSession {
  let engine: VNCSession
  var viewport = Viewport()
  @ObservationIgnored private let tunnel: HubTunnel
  @ObservationIgnored private var scrollRemainder = FractionAccumulator()
  @ObservationIgnored private var pinchScale: CGFloat = 1
  @ObservationIgnored private var pinchStepsSent = 0

  /// The Mac copied `text`. The web view decides whether this phone takes it (RA-033).
  @ObservationIgnored public var onCopied: ((String) -> Void)? {
    get { engine.onServerClipboardText }
    set { engine.onServerClipboardText = newValue }
  }

  public init(tunnel: HubTunnel) {
    self.tunnel = tunnel
    var configuration = VNCConfiguration(
      enableHighPerformanceMode: false,
      videoQualityMode: .standard,
      displaySizingMode: .remoteDisplay,
      enableRemoteAudio: false,
      framebufferPresentation: .layer,
      // The hub's tries make a new session with a new ticket (RA-054).
      reconnectionPolicy: VNCReconnectionPolicy(isEnabled: false),
      transportProvider: { _, _ in tunnel })
    configuration.viewerName = "Anima.ing"
    configuration.virtualDisplayName = "Anima.ing Display"
    engine = VNCSession(configuration: configuration)
  }

  /// Starts the engine on the stream. The gateway signed in, so there is no password here (SEC-005).
  public func start() async throws {
    try await engine.connect(credentials: VNCCredentials(host: "hub", password: ""))
  }

  public func stop() {
    engine.disconnect()
  }

  public var isConnected: Bool { engine.connectionState.isConnected }
  /// The size of the Mac's screen, in its pixels.
  public var remoteSize: CGSize { engine.presentedFramebufferSize }
  public var hasFailed: Bool {
    if case .failed = engine.connectionState { return true }
    return false
  }

  /// A desktop with a Retina class width has two pixels to a point.
  var remotePixelsPerPoint: CGFloat { remoteSize.width >= 2400 ? 2 : 1 }

  /// A key of the web view's keyboard, as the X11 keysym that Guacamole sends.
  public func key(keysym: UInt32, isDown: Bool) {
    guard isConnected else { return }
    engine.sendKeyEvent(downFlag: isDown, key: keysym)
  }

  /// Sets the Mac's clipboard. The web view sends this only while paste is on; the gateway ends a session that does it
  /// while paste is off (RA-033).
  public func setClipboard(_ text: String) {
    engine.sendClipboardText(text)
  }

  /// Asks the Mac to say when it copies something, once it told that it can.
  public func hearCopies() {
    if engine.supportsRemoteSharedClipboardControl { engine.setRemoteSharedClipboardEnabled(true) }
  }

  /// A hidden picture is not drawn.
  public var isHidden: Bool {
    get { engine.suspendsDisplayPresentation }
    set { if engine.suspendsDisplayPresentation != newValue { engine.suspendsDisplayPresentation = newValue } }
  }

  // MARK: Pointer

  private func wirePoint(_ point: CGPoint) -> (x: UInt16, y: UInt16) {
    let origin = engine.presentedFramebufferRegion?.origin ?? .zero
    return (
      UInt16(clamping: Int((point.x + origin.x).rounded(.down))),
      UInt16(clamping: Int((point.y + origin.y).rounded(.down))))
  }

  func pointer(buttons: PointerButtons, at point: CGPoint) {
    guard isConnected else { return }
    let wire = wirePoint(point)
    engine.sendPointerEvent(buttonMask: buttons.rawValue, x: wire.x, y: wire.y)
  }

  func click(_ button: PointerButtons, at point: CGPoint) {
    pointer(buttons: [], at: point)
    pointer(buttons: button, at: point)
    pointer(buttons: [], at: point)
  }

  /// One sample of a continuous scroll, in points; positive values move the content right and down.
  func scroll(
    by delta: CGSize, at point: CGPoint,
    phase: AppleScrollEvent.Phase = .none, momentum: AppleScrollEvent.MomentumPhase = .none
  ) {
    guard isConnected else { return }
    let moved = scrollRemainder.consume(deltaX: delta.width, deltaY: delta.height)
    if phase == .ended || phase == .cancelled || momentum == .ended { scrollRemainder = FractionAccumulator() }
    guard moved.x != 0 || moved.y != 0 || phase != .none || momentum != .none else { return }
    let wire = wirePoint(point)
    engine.sendScrollEvent(AppleScrollEvent(
      deltaX: ScrollUnits.lines(moved.x), deltaY: ScrollUnits.lines(moved.y),
      fixedDeltaX: ScrollUnits.fixed(moved.x), fixedDeltaY: ScrollUnits.fixed(moved.y),
      pointDeltaX: moved.x, pointDeltaY: moved.y,
      scrollPhase: phase, momentumPhase: momentum,
      flags: [.continuous, .directionInvertedFromDevice],
      x: wire.x, y: wire.y))
  }

  /// A notched mouse wheel; positive lines scroll up.
  func scrollWheel(lines: Int, at point: CGPoint) {
    guard isConnected, lines != 0 else { return }
    let wire = wirePoint(point)
    engine.sendScrollEvent(AppleScrollEvent(
      deltaX: 0, deltaY: Int16(clamping: lines),
      fixedDeltaX: 0, fixedDeltaY: Int32(clamping: lines << 16),
      pointDeltaX: 0, pointDeltaY: Int32(clamping: lines * 10),
      x: wire.x, y: wire.y))
  }

  /// Marks the start or the end of a trackpad gesture, so the Mac keeps the scroll on what is under the pointer.
  func gesture(_ kind: AppleGestureEvent.Kind, at point: CGPoint) {
    guard isConnected else { return }
    let wire = wirePoint(point)
    engine.sendGestureEvent(AppleGestureEvent(kind: kind, x: wire.x, y: wire.y))
  }

  // MARK: A trackpad's pinch and turn

  /// Whether the Mac takes pinches and turns as gestures of its own.
  var sendsNativeGestures: Bool {
    engine.serverCapabilities?.supportsServerCommand(AppleServerCapabilities.preciseScrollCommand) == true
  }

  /// The Mac's own pinch to zoom, or a step of ⌘+ and ⌘− for each quarter where the Mac does not take it.
  func magnify(by delta: CGFloat, phase: TrackpadPhase, at point: CGPoint) {
    guard isConnected, delta.isFinite else { return }
    if sendsNativeGestures {
      let wire = wirePoint(point)
      series(phase, at: wire) {
        engine.sendTrackpadGesture(.magnify(Double(delta), phase: phase.onWire, x: wire.x, y: wire.y))
      }
      return
    }
    if phase == .began { (pinchScale, pinchStepsSent) = (1, 0) }
    pinchScale *= max(0.01, 1 + delta)
    let steps = Int(log(pinchScale) / log(TwoFingerGesture.zoomStep))
    while pinchStepsSent != steps {
      let zoomsIn = steps > pinchStepsSent
      send(modifiers: .command, keysym: RemoteKey.character(zoomsIn ? "=" : "-").keysym)
      pinchStepsSent += zoomsIn ? 1 : -1
    }
  }

  func rotate(by degrees: CGFloat, phase: TrackpadPhase, at point: CGPoint) {
    guard isConnected, degrees.isFinite, sendsNativeGestures else { return }
    let wire = wirePoint(point)
    series(phase, at: wire) {
      engine.sendTrackpadGesture(.rotate(Double(degrees), phase: phase.onWire, x: wire.x, y: wire.y))
    }
  }

  /// A Mac drops a pinch or a turn that is not inside the series that two fingers open.
  private func series(_ phase: TrackpadPhase, at wire: (x: UInt16, y: UInt16), _ body: () -> Void) {
    func mark(_ kind: AppleGestureEvent.Kind) {
      engine.sendGestureEvent(AppleGestureEvent(kind: kind, sourceSubtype: .twoFingerSeries, x: wire.x, y: wire.y))
    }
    if phase == .began { mark(.began) }
    body()
    if phase == .ended || phase == .cancelled { mark(.ended) }
  }

  // MARK: Shortcuts

  /// Holds a shortcut briefly, so the Mac reads a combination and not a burst of keys.
  func send(_ shortcut: RemoteShortcut) {
    let keys = combination(modifiers: shortcut.modifiers, keysym: shortcut.key.keysym)
    emit(keys.press)
    Task { [weak self] in
      try? await Task.sleep(for: .milliseconds(75))
      self?.emit(keys.release)
    }
  }

  private func send(modifiers: KeyModifiers, keysym: UInt32) {
    let keys = combination(modifiers: modifiers, keysym: keysym)
    emit(keys.press)
    emit(keys.release)
  }

  private func combination(modifiers: KeyModifiers, keysym: UInt32) -> (press: [KeyTransition], release: [KeyTransition]) {
    SyntheticKeys.combination(
      keysym: keysym, modifiers: modifiers, remoteIsMac: true,
      takesKeyCodes: engine.serverTakesKeyCodes, convention: .apple)
  }

  private func emit(_ transitions: [KeyTransition]) {
    guard isConnected else { return }
    for transition in transitions {
      if let keyCode = transition.keyCode {
        engine.sendKeyEvent(downFlag: transition.isDown, key: transition.keysym, keyCode: keyCode)
      } else if transition.keysym != 0 {
        engine.sendKeyEvent(downFlag: transition.isDown, key: transition.keysym)
      }
    }
  }
}

extension TrackpadPhase {
  fileprivate var onWire: AppleScrollEvent.Phase {
    switch self {
    case .began: .began
    case .changed: .changed
    case .ended: .ended
    case .cancelled: .cancelled
    }
  }
}

/// Mouse buttons, in the bit layout of RFB.
struct PointerButtons: OptionSet, Sendable, Hashable {
  let rawValue: UInt8

  static let left = PointerButtons(rawValue: 0x01)
  static let middle = PointerButtons(rawValue: 0x02)
  static let right = PointerButtons(rawValue: 0x04)
}

/// The units of a Mac's own scroll event: ten points to a line.
private enum ScrollUnits {
  static func lines(_ points: Int32) -> Int16 { Int16(clamping: points / 10) }
  static func fixed(_ points: Int32) -> Int32 { Int32(clamping: Int64(points) * 65_536 / 10) }
}

/// Carries the fraction of a scroll to the next sample, so a slow scroll is not rounded away.
private struct FractionAccumulator {
  private var remainderX: CGFloat = 0
  private var remainderY: CGFloat = 0

  mutating func consume(deltaX: CGFloat, deltaY: CGFloat) -> (x: Int32, y: Int32) {
    guard deltaX.isFinite, deltaY.isFinite else { return (0, 0) }
    remainderX += deltaX
    remainderY += deltaY
    let x = remainderX.rounded(.towardZero)
    let y = remainderY.rounded(.towardZero)
    remainderX -= x
    remainderY -= y
    return (Int32(clamping: Int(x)), Int32(clamping: Int(y)))
  }
}
