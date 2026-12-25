// The remote display of a Mac on the iPhone (RA-084): the web view opens a screen, places it over its pane and sends it
// text, keys and pastes; the picture never enters the web view. The URL holds the ticket token, so no call is logged.

import RemoteDisplay
import SwiftRs
import Tauri
import UIKit
import WebKit

struct OpenArgs: Decodable {
  let id: UInt32
  let url: String
  let onEvent: Channel
}

struct SendArgs: Decodable {
  let id: UInt32
  let messages: [Message]
}

/// One thing that the web view sends, in the order of the calls.
enum Message: Decodable {
  case text(String)
  case key(keysym: UInt32, pressed: Bool)
  case paste(String)

  private enum Keys: String, CodingKey {
    case kind, text, keysym, pressed
  }

  init(from decoder: Decoder) throws {
    let fields = try decoder.container(keyedBy: Keys.self)
    switch try fields.decode(String.self, forKey: .kind) {
    case "text": self = .text(try fields.decode(String.self, forKey: .text))
    case "key":
      self = .key(
        keysym: try fields.decode(UInt32.self, forKey: .keysym), pressed: try fields.decode(Bool.self, forKey: .pressed))
    case "paste": self = .paste(try fields.decode(String.self, forKey: .text))
    default: throw DecodingError.dataCorruptedError(forKey: .kind, in: fields, debugDescription: "unknown kind")
    }
  }
}

struct Area: Decodable {
  let x: Double
  let y: Double
  let width: Double
  let height: Double

  var rect: CGRect { CGRect(x: x, y: y, width: width, height: height) }
}

struct PlaceArgs: Decodable {
  let id: UInt32
  let frame: Area?
  let holes: [Area]
}

struct CloseArgs: Decodable {
  let id: UInt32
}

class RemoteDisplayPlugin: Plugin {
  private weak var page: WKWebView?
  /// Used on the main thread only.
  private var screens: [UInt32: RemoteScreen] = [:]

  @objc public override func load(webview: WKWebView) {
    page = webview
  }

  @objc public func open(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(OpenArgs.self)
    guard let url = URL(string: args.url), url.scheme == "wss" || url.scheme == "ws" else {
      invoke.reject("The address of the tunnel is not valid.")
      return
    }
    DispatchQueue.main.async {
      self.screens[args.id]?.close()
      self.screens[args.id] = RemoteScreen(url: url) { event in args.onEvent.send(Self.message(of: event)) }
      invoke.resolve()
    }
  }

  @objc public func send(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(SendArgs.self)
    DispatchQueue.main.async {
      if let screen = self.screens[args.id] {
        for message in args.messages {
          switch message {
          case .text(let text): screen.send(text: text)
          case .key(let keysym, let pressed): screen.key(keysym: keysym, isDown: pressed)
          case .paste(let text): screen.setClipboard(text)
          }
        }
      }
      invoke.resolve()
    }
  }

  @objc public func place(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(PlaceArgs.self)
    DispatchQueue.main.async {
      if let page = self.page {
        self.screens[args.id]?.place(over: page, at: args.frame?.rect, holes: args.holes.map(\.rect))
      }
      invoke.resolve()
    }
  }

  @objc public func close(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(CloseArgs.self)
    DispatchQueue.main.async {
      self.screens.removeValue(forKey: args.id)?.close()
      invoke.resolve()
    }
  }

  private static func message(of event: ScreenEvent) -> JsonObject {
    switch event {
    case .tunnel(.opened): ["kind": "opened"]
    case .tunnel(.text(let text)): ["kind": "text", "text": text]
    case .tunnel(.passed): ["kind": "passed"]
    case .tunnel(.closed(let code)): ["kind": "closed", "code": code]
    case .size(let width, let height): ["kind": "size", "width": width, "height": height]
    case .copied(let text): ["kind": "copied", "text": text]
    }
  }
}

@_cdecl("init_plugin_remote_display")
public func initPlugin() -> Plugin {
  return RemoteDisplayPlugin()
}
