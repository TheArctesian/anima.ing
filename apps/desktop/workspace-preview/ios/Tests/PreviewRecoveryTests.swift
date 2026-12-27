import Testing
import UIKit
import WebKit
@testable import tauri_plugin_workspace_preview

// Keep WebKit's real navigation and commit callbacks, substituting local HTML for the reload request.
@MainActor
private final class OfflinePreview: WKWebView {
  private(set) var attempts = 0

  func show(_ title: String, at base: URL) -> WKNavigation? {
    let html = """
      <meta http-equiv="Content-Security-Policy" content="default-src 'none'">
      <meta name="viewport" content="width=device-width, initial-scale=1">
      <h1>\(title)</h1><label>Notes <input></label>
      """
    return loadHTMLString(html, baseURL: base)
  }

  override func reload() -> WKNavigation? {
    attempts += 1
    guard let url else { return nil }
    return show("Preview restored", at: url)
  }
}

@MainActor
struct PreviewRecoveryTests {
  private func activate(_ item: UIBarButtonItem) throws {
    let action = try #require(item.action)
    let target = try #require(item.target as? NSObject)
    try #require(item.isEnabled && target.responds(to: action))
    _ = target.perform(action)
  }

  private enum Failure: Error { case missingDocument(String) }

  @available(iOS 17, *)
  private func waitForDocument(_ title: String, in web: OfflinePreview) async throws {
    for _ in 0..<200 {
      if !web.isLoading && !web.isHidden,
         let heading = try? await web.evaluateJavaScript("document.querySelector('h1')?.textContent") as? String,
         heading == title { return }
      try await Task.sleep(nanoseconds: 50_000_000)
    }
    throw Failure.missingDocument(title)
  }

  @available(iOS 17, *)
  @Test func successfulReloadAndDoneAllowFreshPreviewInSameWindow() async throws {
    let destination = try #require(URL(string: "https://preview.invalid/.anima/handoff"))
    let local = try #require(URL(string: "https://preview.invalid/app/"))
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 320, height: 568))
    defer { window.isHidden = true }

    for (index, title) in ["First preview", "Second preview"].enumerated() {
      let configuration = WKWebViewConfiguration()
      configuration.websiteDataStore = .nonPersistent()
      let web = OfflinePreview(frame: .zero, configuration: configuration)
      let page = PreviewPage(preview: PreviewNavigation(destination: destination), browser: web)
      defer { page.stop() }
      let navigation = UINavigationController(rootViewController: page)
      // Hostless Swift tests have no UIApplication to drive modal transitions.
      // Mount both navigation controllers in the same window and exercise Done via its target.
      try #require(window.rootViewController == nil)
      var dismissed = false
      page.dismissPreview = { [weak page, weak window] in
        page?.stop()
        window?.rootViewController = nil
        dismissed = true
      }
      window.rootViewController = navigation
      window.makeKeyAndVisible()
      window.layoutIfNeeded()
      try #require(navigation.visibleViewController === page && page.view.window === window)
      let view = try #require(page.view)
      let reload = try #require(page.navigationItem.rightBarButtonItem)
      let done = try #require(page.navigationItem.leftBarButtonItem)
      try #require(!reload.isEnabled && web.url == nil && web.attempts == 0)
      try #require(web.show(title, at: local) != nil)
      try await waitForDocument(title, in: web)
      try #require(reload.isEnabled)

      if index == 0 {
        page.webView(web, didFailProvisionalNavigation: nil, withError: URLError(.timedOut))
        view.layoutIfNeeded()
        let message = try #require(view.subviews.compactMap { $0 as? UIScrollView }.first)
        try #require(web.isHidden && reload.isEnabled)
        let image = UIGraphicsImageRenderer(bounds: view.bounds).image { view.layer.render(in: $0.cgContext) }
        Attachment.record(image, named: "timeout.png")
        try activate(reload)
        try #require(web.attempts == 1)
        try await waitForDocument("Preview restored", in: web)
        #expect(message.superview == nil)
      }

      #expect(!web.isHidden && reload.isEnabled && web.url == local)
      #expect(view.subviews.compactMap { $0 as? UIScrollView }.isEmpty)
      let active = try await web.evaluateJavaScript("document.querySelector('input').focus(); document.activeElement.tagName")
      #expect(active as? String == "INPUT")
      try activate(done)
      #expect(web.navigationDelegate == nil && web.superview == nil)
      try #require(dismissed && window.rootViewController == nil)
      #expect(view.window == nil)
    }
  }

  @available(iOS 17, *)
  @Test func doneReleasesPreviewInputBeforeTheDraftResumes() async throws {
    // The hostless runner has no Tauri window. Keep an editable draft in the
    // same window and return to it through the preview's real Done action.
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 320, height: 568))
    defer { window.isHidden = true }
    let host = UIViewController()
    let draft = UITextView(frame: window.bounds)
    host.view.addSubview(draft)
    window.rootViewController = host
    window.makeKeyAndVisible()
    draft.text = "Review."
    try #require(draft.becomeFirstResponder())
    draft.selectedRange = NSRange(location: 6, length: 0)

    let configuration = WKWebViewConfiguration()
    configuration.websiteDataStore = .nonPersistent()
    let web = OfflinePreview(frame: .zero, configuration: configuration)
    let destination = try #require(URL(string: "https://preview.invalid/.anima/handoff"))
    let local = try #require(URL(string: "https://preview.invalid/app/"))
    let page = PreviewPage(preview: PreviewNavigation(destination: destination), browser: web)
    defer { page.stop() }
    page.dismissPreview = { [weak page, weak window] in
      page?.stop()
      window?.rootViewController = host
    }
    window.rootViewController = UINavigationController(rootViewController: page)
    window.layoutIfNeeded()
    try #require(web.show("Check input", at: local) != nil)
    try await waitForDocument("Check input", in: web)
    let active = try await web.evaluateJavaScript("document.querySelector('input').focus(); document.activeElement.tagName")
    try #require(active as? String == "INPUT")
    web.becomeFirstResponder()
    func ownsInput(_ view: UIView) -> Bool {
      view.isFirstResponder || view.subviews.contains(where: ownsInput)
    }
    try #require(ownsInput(web) && !draft.isFirstResponder)
    try activate(#require(page.navigationItem.leftBarButtonItem))
    try #require(window.rootViewController === host && web.superview == nil)
    #expect(!ownsInput(web))
    #expect(web.navigationDelegate == nil)
    try #require(draft.becomeFirstResponder())
    #expect(draft.selectedRange == NSRange(location: 6, length: 0))
    draft.insertText(" changes")
    #expect(draft.text == "Review changes.")
    #expect(!ownsInput(web))
  }
}
