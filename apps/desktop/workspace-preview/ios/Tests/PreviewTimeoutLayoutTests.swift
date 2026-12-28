import Testing
import UIKit
import WebKit
@testable import tauri_plugin_workspace_preview

// Drive the native delegate directly. The separate recovery test exercises real document commits.
@MainActor
private final class TimeoutPreview: WKWebView {
  var committedURL: URL?
  override var url: URL? { committedURL }
}

@MainActor
struct PreviewTimeoutLayoutTests {
  @available(iOS 17, *)
  @Test func timeoutKeepsGuidanceAndToolbarReachableThroughRotation() throws {
    let destination = try #require(URL(string: "https://preview.invalid/.anima/handoff"))
    let configuration = WKWebViewConfiguration()
    configuration.websiteDataStore = .nonPersistent()
    let web = TimeoutPreview(frame: .zero, configuration: configuration)
    let page = PreviewPage(preview: PreviewNavigation(destination: destination), browser: web)
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 320, height: 568))
    // Hostless simulators render the mounted navigation view without a scene compositor.
    let navigation = UINavigationController(rootViewController: page)
    navigation.overrideUserInterfaceStyle = .light
    page.traitOverrides.preferredContentSizeCategory = .large
    window.addSubview(navigation.view)
    navigation.view.frame = window.bounds
    window.makeKeyAndVisible()
    defer { page.stop(); window.isHidden = true }
    page.traitOverrides.preferredContentSizeCategory = .accessibilityExtraExtraExtraLarge
    window.layoutIfNeeded()
    navigation.view.layoutIfNeeded()
    let view = try #require(page.view)
    web.committedURL = URL(string: "https://preview.invalid/app/")
    page.webView(web, didCommit: nil)
    try #require(!web.isHidden && page.navigationItem.rightBarButtonItem?.isEnabled == true)
    page.webView(web, didFailProvisionalNavigation: nil, withError: URLError(.timedOut))
    view.layoutIfNeeded()
    try #require(web.isHidden)
    let scroll = try #require(view.subviews.compactMap { $0 as? UIScrollView }.first)
    try checkTimeout(page, scroll, in: window, navigation: navigation)
  }
}

@available(iOS 17, *)
@MainActor
private func checkTimeout(_ page: PreviewPage, _ scroll: UIScrollView, in window: UIWindow, navigation: UINavigationController) throws {
  let content = try #require(page.view)
  let bar = navigation.navigationBar
  let stack = try #require(scroll.subviews.compactMap { $0 as? UIStackView }.first)
  let labels = stack.arrangedSubviews.compactMap { $0 as? UILabel }
  let heading = try #require(labels.first)
  let detail = try #require(labels.last)
  try #require(heading.accessibilityTraits.contains(.header))
  try #require(detail.text == "Check your connection and try Reload.")

  func capture(_ state: String) -> UIImage {
    // The hostless simulator does not composite the window or transition container.
    // Render its mounted content and navigation bar at their actual window coordinates.
    let image = UIGraphicsImageRenderer(bounds: window.bounds).image { context in
      for child in [content, bar] {
        let frame = child.convert(child.bounds, to: window)
        let layer = UIGraphicsImageRenderer(bounds: child.bounds).image { child.layer.render(in: $0.cgContext) }
        layer.draw(in: frame)
      }
    }
    Attachment.record(image, named: "timeout-\(state).png")
    return image
  }

  let portrait = window.bounds.size
  for (name, size) in [("portrait", portrait), ("landscape", CGSize(width: portrait.height, height: portrait.width)), ("returned", portrait)] {
    // Resize the same mounted controller while the reader is partway through the message.
    window.frame.size = size
    navigation.view.frame = window.bounds
    window.layoutIfNeeded()
    navigation.view.layoutIfNeeded()
    page.view.layoutIfNeeded()
    try #require(scroll.window === window && bar.window === window)
    let area = scroll.convert(scroll.bounds, to: window)
    let controls = bar.convert(bar.bounds, to: window)
    #expect(window.bounds.contains(controls) && !controls.isEmpty && !bar.isHidden)
    #expect(area.minY >= controls.maxY && window.bounds.contains(area))
    #expect(bar.topItem === page.navigationItem)
    for (item, label) in [(bar.topItem?.leftBarButtonItem, "Done"), (bar.topItem?.rightBarButtonItem, "Reload preview")] {
      #expect(item?.accessibilityLabel == label && item?.isEnabled == true)
    }
    #expect(detail.font.pointSize > 35)
    #expect(scroll.contentSize.width == scroll.bounds.width)
    let end = scroll.contentSize.height - scroll.bounds.height
    try #require(end > 0)
    if name != "portrait" {
      #expect(scroll.contentOffset.y > 0 && scroll.contentOffset.y <= end + 1)
      #expect(abs(scroll.contentOffset.y - end / 2) <= 1)
      #expect(area.intersects(detail.convert(detail.bounds, to: window)))
    }
    if name == "portrait" {
      let body = UIGraphicsImageRenderer(bounds: content.bounds).image { content.layer.render(in: $0.cgContext) }
      Attachment.record(body, named: "body.png")
      let controls = UIGraphicsImageRenderer(bounds: bar.bounds).image { bar.layer.render(in: $0.cgContext) }
      Attachment.record(controls, named: "controls.png")
    }
    let before = capture(name)
    scroll.setContentOffset(CGPoint(x: 0, y: end), animated: false)
    let finalLine = detail.convert(detail.bounds, to: window)
    #expect(area.contains(finalLine))
    let bottom = capture(name + "-end")
    #expect(before.pngData() != bottom.pngData(), "Scrolled captures should show different message lines")
    scroll.setContentOffset(CGPoint(x: 0, y: end / 2), animated: false)
  }

  page.traitOverrides.preferredContentSizeCategory = .large
  page.view.layoutIfNeeded()
  #expect(scroll.contentOffset == .zero)
  for label in labels { #expect(scroll.bounds.contains(label.convert(label.bounds, to: scroll))) }
  _ = capture("standard")
}
