#if os(iOS)
import Foundation
import Observation
import UIKit

/// What the web view hears of one remote screen.
public enum ScreenEvent: Sendable {
  case tunnel(TunnelEvent)
  /// The Mac's screen has this size, in its pixels; the first one comes when the picture starts.
  case size(width: Int, height: Int)
  case copied(String)
}

/// One session of the web view on a Mac: its tunnel, and the canvas once the gateway passes the picture.
public final class RemoteScreen {
  /// The engine could not go on: as when the hub loses the device (K4 Section 5).
  private static let engineFailed = 1011

  private let tunnel: HubTunnel
  private let events: @Sendable (ScreenEvent) -> Void
  private let session: CanvasSession
  private let canvas: RemoteCanvasView
  private var reported = CGSize.zero
  private var isClosed = false

  public init(url: URL, events: @escaping @Sendable (ScreenEvent) -> Void) {
    self.events = events
    let passed = AsyncStream.makeStream(of: Void.self)
    tunnel = HubTunnel(url: url) { event in
      if case .passed = event { passed.continuation.finish() }
      events(.tunnel(event))
    }
    session = CanvasSession(tunnel: tunnel)
    canvas = RemoteCanvasView(session: session)
    canvas.isHidden = true
    session.onCopied = { events(.copied($0)) }
    Task { [weak self] in
      await self?.tunnel.open()
      for await _ in passed.stream {}
      await self?.startEngine()
    }
  }

  private func startEngine() async {
    guard !isClosed else { return }
    follow()
    do {
      try await session.start()
    } catch {
      await tunnel.end(code: Self.engineFailed)
    }
  }

  /// Reports the size and the failure of the engine as they change.
  private func follow() {
    guard !isClosed else { return }
    withObservationTracking {
      let size = session.remoteSize
      if session.isConnected, size.width > 0, size.height > 0, size != reported {
        reported = size
        events(.size(width: Int(size.width), height: Int(size.height)))
      }
      if session.isConnected { session.hearCopies() }
      if session.hasFailed { Task { [tunnel] in await tunnel.end(code: Self.engineFailed) } }
    } onChange: { [weak self] in
      Task { @MainActor [weak self] in self?.follow() }
    }
  }

  public func send(text: String) { tunnel.send(text: text) }
  public func key(keysym: UInt32, isDown: Bool) { session.key(keysym: keysym, isDown: isDown) }
  public func setClipboard(_ text: String) { session.setClipboard(text) }

  /// Shows the canvas above `page` at `frame`, a rectangle of the page; no frame hides it.
  public func place(over page: UIView, at frame: CGRect?, holes: [CGRect]) {
    guard !isClosed else { return }
    guard let frame, let parent = page.superview else {
      // Switching tabs hides the canvas without removing it from its window.
      if !canvas.isHidden { canvas.releaseAllInput() }
      canvas.isHidden = true
      session.isHidden = true
      return
    }
    session.isHidden = false
    canvas.isHidden = false
    if canvas.superview !== parent { parent.insertSubview(canvas, aboveSubview: page) }
    canvas.place(at: page.convert(frame, to: parent), holes: holes.map { page.convert($0, to: parent) })
  }

  public func close() {
    guard !isClosed else { return }
    isClosed = true
    canvas.removeFromSuperview()
    session.stop()
    Task { [tunnel] in await tunnel.end() }
  }
}
#endif
