import Testing
import UIKit
import WebKit
@testable import tauri_plugin_workspace_preview

// Simulate WebKit declining to create a navigation. No handoff, token or network request.
@MainActor
private final class UnavailableReload: WKWebView {
  var committedURL: URL?
  override var url: URL? { committedURL }
  private(set) var attempts = 0
  override func reload() -> WKNavigation? {
    attempts += 1
    return nil
  }
}

@MainActor
struct PreviewReloadTests {
  // A hostless XCTest bundle has no app responder chain. Invoke the native item's target directly.
  private func activate(_ item: UIBarButtonItem) throws {
    let action = try #require(item.action)
    let target = try #require(item.target as? NSObject)
    try #require(item.isEnabled && target.responds(to: action))
    _ = target.perform(action)
  }

  @available(iOS 17, *)
  @Test func refusedReloadOffersANewPreviewAndDoneStillWorks() throws {
    let destination = try #require(URL(string: "https://preview.invalid/.anima/handoff"))
    let config = WKWebViewConfiguration()
    config.websiteDataStore = .nonPersistent()
    let web = UnavailableReload(frame: .zero, configuration: config)
    let page = PreviewPage(preview: PreviewNavigation(destination: destination), browser: web)
    var dismissed = false
    page.dismissPreview = { dismissed = true }
    let navigation = UINavigationController(rootViewController: page)
    navigation.overrideUserInterfaceStyle = .dark
    page.traitOverrides.preferredContentSizeCategory = .large
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 320, height: 568))
    window.addSubview(navigation.view)
    window.makeKeyAndVisible()
    defer { page.stop(); window.isHidden = true }
    let container = try #require(navigation.view)
    container.frame = window.bounds
    container.layoutIfNeeded()
    let view = try #require(page.view)
    let reload = try #require(page.navigationItem.rightBarButtonItem)
    let done = try #require(page.navigationItem.leftBarButtonItem)
    #expect(reload.accessibilityLabel == "Reload preview")
    #expect(done.accessibilityLabel == "Done")
    #expect(!reload.isEnabled)
    web.committedURL = URL(string: "https://preview.invalid/app/")
    page.webView(web, didCommit: nil)
    // An already visible page remains usable even if WebKit declines an ordinary refresh.
    try activate(reload)
    #expect(web.attempts == 1)
    #expect(!web.isHidden)
    page.webViewWebContentProcessDidTerminate(web)
    try #require(reload.isEnabled)
    try activate(reload)
    container.layoutIfNeeded()
    view.layoutIfNeeded()
    func capture(_ name: String) {
      let image = UIGraphicsImageRenderer(bounds: view.bounds).image { view.layer.render(in: $0.cgContext) }
      Attachment.record(image, named: name)
    }
    capture("reload-refused.png")
    #expect(web.attempts == 2)
    #expect(web.isHidden)
    #expect(!reload.isEnabled)
    let messages = view.subviews.compactMap { $0 as? UIScrollView }
    #expect(messages.count == 1)
    let labels = messages.flatMap { $0.subviews }.flatMap { $0.subviews }.compactMap { $0 as? UILabel }
    for label in labels {
      let frame = label.convert(label.bounds, to: view)
      #expect(!frame.isEmpty && view.bounds.contains(frame))
    }
    #expect(labels.map(\.text) == ["Couldn’t load the preview", "Return to Code and prepare a new preview."])
    page.traitOverrides.preferredContentSizeCategory = .accessibilityExtraExtraExtraLarge
    view.layoutIfNeeded()
    let scroll = try #require(messages.first)
    let detail = try #require(labels.last)
    let end = scroll.contentSize.height - scroll.bounds.height
    try #require(end > 0)
    scroll.setContentOffset(CGPoint(x: 0, y: end), animated: false)
    view.layoutIfNeeded()
    let frame = detail.convert(detail.bounds, to: view)
    #expect(!frame.isEmpty && view.bounds.contains(frame))
    capture("reload-largest.png")
    // A duplicate delegate notification with the old URL must not restore a dead action.
    page.webViewWebContentProcessDidTerminate(web)
    #expect(!reload.isEnabled)
    #expect(done.isEnabled)
    try activate(done)
    #expect(dismissed)
  }
}
