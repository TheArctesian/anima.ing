import Testing
import UIKit
import WebKit
@testable import tauri_plugin_workspace_preview

@MainActor
struct PreviewTerminationTests {
  private func responder(in view: UIView) -> UIView? {
    if view.isFirstResponder { return view }
    for child in view.subviews {
      if let found = responder(in: child) { return found }
    }
    return nil
  }

  @available(iOS 17, *)
  @Test func terminationReleasesInputAndPreservesTheRecoveryReadingPosition() async throws {
    let destination = try #require(URL(string: "https://preview.invalid/.anima/handoff"))
    let local = try #require(URL(string: "https://preview.invalid/app/"))
    let configuration = WKWebViewConfiguration()
    configuration.websiteDataStore = .nonPersistent()
    let web = WKWebView(frame: .zero, configuration: configuration)
    let page = PreviewPage(preview: PreviewNavigation(destination: destination), browser: web)
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 568, height: 320))
    window.rootViewController = page
    window.makeKeyAndVisible()
    defer { page.stop(); window.isHidden = true }
    let view = try #require(page.view)
    let reload = try #require(page.navigationItem.rightBarButtonItem)
    page.webViewWebContentProcessDidTerminate(web)
    #expect(!reload.isEnabled)
    #expect(web.isHidden)

    // A local document with no subresources. Do not open a grant or contact a server.
    let html = #"<meta http-equiv="Content-Security-Policy" content="default-src 'none'"><input aria-label="Draft">"#
    web.loadHTMLString(html, baseURL: local)
    for _ in 0..<200 {
      if !web.isLoading && reload.isEnabled { break }
      try await Task.sleep(nanoseconds: 50_000_000)
    }
    try #require(reload.isEnabled)
    #expect(!web.isHidden)
    #expect(view.subviews.compactMap { $0 as? UIScrollView }.isEmpty)
    let active = try await web.evaluateJavaScript("document.querySelector('input').focus(); document.activeElement.tagName")
    try #require(active as? String == "INPUT")
    web.becomeFirstResponder()
    try #require(responder(in: web) != nil)

    page.traitOverrides.preferredContentSizeCategory = .accessibilityExtraExtraExtraLarge
    page.webViewWebContentProcessDidTerminate(web)
    view.layoutIfNeeded()
    #expect(web.isHidden)
    #expect(responder(in: web) == nil)
    #expect(reload.isEnabled)
    let message = try #require(view.subviews.compactMap { $0 as? UIScrollView }.first)
    let end = message.contentSize.height - message.bounds.height
    try #require(end > 0)
    message.setContentOffset(CGPoint(x: 0, y: end), animated: false)
    let readingPosition = message.contentOffset.y
    try #require(abs(readingPosition - end) <= 1 / window.screen.scale)
    // A repeated notification must not snap the reader back to the heading.
    page.webViewWebContentProcessDidTerminate(web)
    view.layoutIfNeeded()
    let visible = view.subviews.compactMap { $0 as? UIScrollView }
    #expect(visible.count == 1)
    #expect(visible.first?.contentOffset.y == readingPosition)
    let headings = visible.flatMap { $0.subviews }.flatMap { $0.subviews }.compactMap { $0 as? UILabel }
      .filter { $0.accessibilityTraits.contains(.header) }
    #expect(headings.map(\.text) == ["Couldn’t load the preview"])
    let image = UIGraphicsImageRenderer(bounds: view.bounds).image { view.layer.render(in: $0.cgContext) }
    Attachment.record(image, named: "after-termination.png")
  }
}
