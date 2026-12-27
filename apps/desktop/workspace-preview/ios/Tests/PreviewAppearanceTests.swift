import Testing
import UIKit
import WebKit
@testable import tauri_plugin_workspace_preview

@MainActor
struct PreviewAppearanceTests {
  @available(iOS 17, *)
  @Test func appearanceChangesPreserveEnlargedRestartGuidance() throws {
    let destination = try #require(URL(string: "https://preview.invalid/.anima/handoff"))
    let configuration = WKWebViewConfiguration()
    configuration.websiteDataStore = .nonPersistent()
    let web = WKWebView(frame: .zero, configuration: configuration)
    let page = PreviewPage(preview: PreviewNavigation(destination: destination), browser: web)
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 568, height: 320))
    window.rootViewController = page
    window.makeKeyAndVisible()
    defer { page.stop(); window.isHidden = true }
    let view = try #require(page.view)
    page.additionalSafeAreaInsets = UIEdgeInsets(top: 44, left: 44, bottom: 20, right: 44)
    page.overrideUserInterfaceStyle = .light
    page.traitOverrides.preferredContentSizeCategory = .large
    // An early termination cannot replay the one-use handoff. No URL is loaded.
    page.webViewWebContentProcessDidTerminate(web)
    page.traitOverrides.preferredContentSizeCategory = .accessibilityExtraExtraExtraLarge
    view.layoutIfNeeded()
    let scroll = try #require(view.subviews.compactMap { $0 as? UIScrollView }.first)
    let stack = try #require(scroll.subviews.compactMap { $0 as? UIStackView }.first)
    let heading = try #require(stack.arrangedSubviews.compactMap { $0 as? UILabel }.first)
    let detail = try #require(stack.arrangedSubviews.last as? UILabel)
    let end = scroll.contentSize.height - scroll.bounds.height
    try #require(end > 0 && detail.font.pointSize > 35)
    scroll.setContentOffset(CGPoint(x: 0, y: end), animated: false)

    for (name, style) in [("light", UIUserInterfaceStyle.light), ("dark", .dark), ("return", .light)] {
      page.overrideUserInterfaceStyle = style
      page.traitOverrides.accessibilityContrast = name == "light" ? .normal : .high
      page.webViewWebContentProcessDidTerminate(web)
      view.layoutIfNeeded()
      #expect(view.subviews.compactMap { $0 as? UIScrollView }.first === scroll)
      #expect(heading.accessibilityTraits.contains(.header))
      #expect(detail.text == "Return to Code and prepare a new preview.")
      #expect(web.isHidden && page.navigationItem.rightBarButtonItem?.isEnabled == false)
      #expect(page.navigationItem.leftBarButtonItem?.isEnabled == true)
      #expect(abs(scroll.contentOffset.y - end) <= 1 / window.screen.scale)
      #expect(detail.convert(detail.bounds, to: view).maxY <= scroll.frame.maxY + 1)
      #expect(scroll.frame == view.safeAreaLayoutGuide.layoutFrame)
      let traits = detail.traitCollection
      #expect(traits.userInterfaceStyle == style)
      if name != "light" { #expect(traits.accessibilityContrast == .high) }
      let background = try #require(view.backgroundColor)
      for label in [heading, detail] {
        let ink = try brightness(label.textColor, traits)
        let paper = try brightness(background, traits)
        #expect((max(ink, paper) + 0.05) / (min(ink, paper) + 0.05) >= 7)
      }
      let image = UIGraphicsImageRenderer(bounds: view.bounds).image { view.layer.render(in: $0.cgContext) }
      Attachment.record(image, named: "recovery-\(name).png")
    }
  }

  private func brightness(_ color: UIColor, _ traits: UITraitCollection) throws -> CGFloat {
    var white: CGFloat = 0
    var alpha: CGFloat = 0
    try #require(color.resolvedColor(with: traits).getWhite(&white, alpha: &alpha))
    try #require(alpha == 1)
    return white <= 0.04045 ? white / 12.92 : pow((white + 0.055) / 1.055, 2.4)
  }
}
