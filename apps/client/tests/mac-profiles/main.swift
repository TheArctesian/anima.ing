import AppKit
import WebKit

// An isolated component fixture. Never enter the desktop app or install a command bridge.
final class LocalPage: NSObject, WKNavigationDelegate, WKURLSchemeHandler {
    // No file grants to the web content process. Serve exactly three bundled assets.
    func webView(_ webView: WKWebView, start task: WKURLSchemeTask) {
        let types = ["/index.html": "text/html", "/app.css": "text/css", "/app.js": "text/javascript"]
        guard let url = task.request.url, url.host == "local", let type = types[url.path],
              let resource = Bundle.main.url(forResource: url.lastPathComponent, withExtension: nil),
              let data = try? Data(contentsOf: resource) else {
            task.didFailWithError(URLError(.resourceUnavailable))
            return
        }
        task.didReceive(URLResponse(url: url, mimeType: type, expectedContentLength: data.count, textEncodingName: "utf-8"))
        task.didReceive(data)
        task.didFinish()
    }

    func webView(_ webView: WKWebView, stop task: WKURLSchemeTask) {}

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction,
                 decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
        guard action.targetFrame?.isMainFrame == true, let destination = action.request.url,
              destination.scheme == "profiles-fixture", destination.host == "local", destination.path == "/index.html" else {
            decisionHandler(.cancel)
            return
        }
        decisionHandler(.allow)
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        guard testing else { return }
        Task { @MainActor in
            do {
                try await capture(webView, task: task)
                exit(0)
            } catch {
                print("Self-test failed", error, (error as NSError).userInfo)
                exit(1)
            }
        }
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!,
                 withError error: Error) {
        print("Fixture navigation failed", error)
        exit(1)
    }
}

let arguments = CommandLine.arguments
let testing = arguments.count == 3 && arguments[1] == "--self-test"
let task = arguments.last ?? ""
let variant = testing && ["type", "city", "backup"].contains(task) ? "sample" : task
guard testing || arguments.count == 2,
      ["offline", "sample", "unavailable", "missing-key", "paused", "locked"].contains(variant),
      let entry = URL(string: "profiles-fixture://local/index.html#" + variant) else {
    print("Use one named fixture variant in a complete test bundle")
    exit(2)
}

let app = NSApplication.shared
guard app.setActivationPolicy(testing ? .prohibited : .regular) else { exit(2) }
let frame = NSRect(x: 0, y: 0, width: 1280, height: 800)
let window = NSWindow(contentRect: frame, styleMask: [.titled, .closable], backing: .buffered, defer: false)
let configuration = WKWebViewConfiguration()
configuration.websiteDataStore = .nonPersistent()
let policy = LocalPage()
configuration.setURLSchemeHandler(policy, forURLScheme: "profiles-fixture")
let browser = WKWebView(frame: frame, configuration: configuration)
browser.navigationDelegate = policy
window.title = "Synthetic VPN Profiles • " + arguments[1]
window.contentView = browser
if testing {
    DispatchQueue.main.asyncAfter(deadline: .now() + 30) {
        print("Offscreen self-test timed out")
        exit(1)
    }
} else {
    window.center()
    window.makeKeyAndOrderFront(nil)
}
let close = NotificationCenter.default.addObserver(forName: NSWindow.willCloseNotification,
                                                    object: window, queue: .main) { _ in
    NSApplication.shared.terminate(nil)
}
browser.load(URLRequest(url: entry))
app.run()
