import Foundation

/// The initial POST spends a one-use grant. Only a committed page can be reloaded.
struct PreviewNavigation {
  enum Recovery { case restart, reload }

  let destination: URL
  private var committedPreview = false

  init(destination: URL) { self.destination = destination }

  private func origin(_ url: URL) -> String {
    "https://" + (url.host ?? "") + (url.port.map { ":\($0)" } ?? "")
  }

  var requestOrigin: String { origin(destination) }

  func allows(_ url: URL) -> Bool {
    url.scheme == "https" && origin(url) == requestOrigin
  }

  mutating func commit(_ url: URL?) {
    committedPreview = url.map { $0.path != destination.path } ?? false
  }

  func canReload(_ url: URL?) -> Bool {
    guard committedPreview, let url else { return false }
    return allows(url) && url.path != destination.path
  }

  mutating func shouldCancel(_ response: URLResponse, isMainFrame: Bool) -> Bool {
    guard isMainFrame, let http = response as? HTTPURLResponse,
          http.url?.path == destination.path, !(200..<300).contains(http.statusCode) else { return false }
    committedPreview = false
    return true
  }

  func recovery(at url: URL?, error: Error?) -> Recovery? {
    if let error = error as? URLError, error.code == .cancelled { return nil }
    return canReload(url) ? .reload : .restart
  }
}
