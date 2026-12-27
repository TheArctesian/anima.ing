import Testing
import UIKit
@testable import tauri_plugin_workspace_preview

// Install only the production failure view. No web view, grant or network access.
@Suite("Workspace preview recovery")
@MainActor
struct PreviewFailureTests {
  @Test func initialFailureExplainsHowToRecoverAfterRotation() throws {
    try exercise(canReload: false, largeText: false)
    try exercise(canReload: false, largeText: true)
  }

  @Test func reloadRemainsReadableWithLargestTextAfterRotation() throws {
    try exercise(canReload: true, largeText: false)
    try exercise(canReload: true, largeText: true)
  }

  @available(iOS 17, *)
  @Test func resizingTextWhileReadingTheRecoveryMessageKeepsItReachable() throws {
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 568, height: 320))
    let host = UIViewController()
    let view = try #require(host.view)
    window.addSubview(view)
    view.frame = window.bounds
    host.additionalSafeAreaInsets = UIEdgeInsets(top: 44, left: 44, bottom: 20, right: 44)
    host.overrideUserInterfaceStyle = .light
    view.backgroundColor = .systemBackground
    host.traitOverrides.preferredContentSizeCategory = .large
    let (scroll, heading) = PreviewFailure.install(in: view, canReload: true)
    let stack = try #require(heading.superview as? UIStackView)
    let detail = try #require(stack.arrangedSubviews.last as? UILabel)
    view.layoutIfNeeded()
    let initialSize = detail.font.pointSize
    let initialHeading = heading.font.pointSize
    func capture(_ name: String) {
      let image = UIGraphicsImageRenderer(bounds: view.bounds).image { view.layer.render(in: $0.cgContext) }
      Attachment.record(image, named: "live-\(name).png")
    }
    capture("start")
    host.traitOverrides.preferredContentSizeCategory = .accessibilityExtraExtraExtraLarge
    view.layoutIfNeeded()
    #expect(detail.font.pointSize > initialSize)
    #expect(heading.font.pointSize > initialHeading)
    #expect(scroll.contentSize.height > scroll.bounds.height)
    #expect(scroll.contentSize.width == scroll.bounds.width)
    let bottom = scroll.contentSize.height - scroll.bounds.height
    let steps = max(1, Int(ceil(bottom / (scroll.bounds.height * 0.75))))
    for index in 0...steps {
      let y = bottom * CGFloat(index) / CGFloat(steps)
      scroll.setContentOffset(CGPoint(x: 0, y: y), animated: false)
      #expect(abs(scroll.contentOffset.y - y) <= 1 / window.screen.scale)
      capture("enlarged-\(index)")
    }
    #expect(scroll.contentOffset.y > 0)
    #expect(detail.convert(detail.bounds, to: view).maxY <= scroll.frame.maxY + 1)

    // Shrink in place while at the end. An obsolete offset would leave a blank page.
    host.traitOverrides.preferredContentSizeCategory = .large
    view.layoutIfNeeded()
    #expect(detail.font.pointSize == initialSize)
    #expect(heading.font.pointSize == initialHeading)
    #expect(scroll.contentOffset == .zero)
    #expect(scroll.frame == view.safeAreaLayoutGuide.layoutFrame)
    for label in [heading, detail] {
      #expect(label.window === window)
      #expect(scroll.frame.contains(label.convert(label.bounds, to: view)))
    }
    capture("restored")
  }

  private func exercise(canReload: Bool, largeText: Bool) throws {
    let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 320, height: 568))
    let host = UIViewController()
    let view = try #require(host.view)
    window.addSubview(view)
    view.backgroundColor = .systemBackground
    host.overrideUserInterfaceStyle = largeText ? .dark : .light
    let size: UIContentSizeCategory = largeText ? .accessibilityExtraExtraExtraLarge : .large
    if #available(iOS 17, *) { host.traitOverrides.preferredContentSizeCategory = size }
    var result: (UIScrollView, UILabel)?
    UITraitCollection(preferredContentSizeCategory: size).performAsCurrent {
      result = PreviewFailure.install(in: view, canReload: canReload)
    }
    let (scroll, heading) = try #require(result)
    let stack = try #require(heading.superview as? UIStackView)
    let detail = try #require(stack.arrangedSubviews.last as? UILabel)
    #expect(heading.accessibilityTraits.contains(.header))
    #expect(heading.text == "Couldn’t load the preview")
    let expected = canReload ? "Check your connection and try Reload." : "Return to Code and prepare a new preview."
    #expect(detail.text == expected)
    #expect(stack.arrangedSubviews.first?.isAccessibilityElement == false)
    let expectedFont = UIFont.preferredFont(
      forTextStyle: .body, compatibleWith: UITraitCollection(preferredContentSizeCategory: size))

    for landscape in [false, true] {
      window.frame.size = landscape ? CGSize(width: 568, height: 320) : CGSize(width: 320, height: 568)
      view.frame = window.bounds
      let side: CGFloat = landscape ? 44 : 0
      host.additionalSafeAreaInsets = UIEdgeInsets(top: 44, left: side, bottom: 20, right: side)
      view.layoutIfNeeded()
      // UIKit propagates inherited traits to the labels during layout.
      #expect(detail.font.pointSize == expectedFont.pointSize)
      if largeText { #expect(detail.font.pointSize > 35) }
      #expect(scroll.frame == view.safeAreaLayoutGuide.layoutFrame)
      #expect(scroll.frame.minY >= 44)
      #expect(scroll.frame.minX >= side)
      #expect(scroll.frame.maxX <= view.bounds.width - side)
      #expect(scroll.contentSize.width == scroll.bounds.width)
      #expect(stack.frame.minX >= 24 && stack.frame.maxX <= scroll.bounds.width - 24)
      // A centered stack can straddle a physical pixel. Check both insets at screen precision.
      let scale = window.screen.scale
      let topInset = stack.frame.minY
      let bottomInset = scroll.contentSize.height - stack.frame.maxY
      #expect((topInset * scale).rounded() >= 24 * scale, "Top inset \(topInset)")
      #expect((bottomInset * scale).rounded() >= 24 * scale, "Bottom inset \(bottomInset)")
      #expect(abs(topInset - bottomInset) <= 1 / scale + 0.001)
      for label in [heading, detail] {
        #expect(label.adjustsFontForContentSizeCategory)
        #expect(label.bounds.width > 0 && label.bounds.width <= stack.bounds.width)
        let fit = label.sizeThatFits(CGSize(width: label.bounds.width, height: CGFloat.greatestFiniteMagnitude))
        #expect(label.bounds.height + 1 >= fit.height)
      }
      let bottom = scroll.contentSize.height - scroll.bounds.height
      if largeText && landscape { #expect(bottom > 0) }
      if !largeText && !landscape { #expect(bottom == 0) }
      // Inspect overlapping viewports so no lines disappear between the top and the end.
      let steps = Int(ceil(bottom / (scroll.bounds.height * 0.75)))
      for index in 0...steps {
        let y = bottom * CGFloat(index) / CGFloat(max(1, steps))
        scroll.setContentOffset(CGPoint(x: 0, y: y), animated: false)
        #expect(abs(scroll.contentOffset.y - y) <= 1 / scale)
        if index == steps { #expect(detail.convert(detail.bounds, to: view).maxY <= scroll.frame.maxY) }
        let image = UIGraphicsImageRenderer(bounds: view.bounds).image { view.layer.render(in: $0.cgContext) }
        let name = [canReload ? "reload" : "initial", largeText ? "largest" : "standard",
                    landscape ? "landscape" : "portrait", "page-\(index)"]
        Attachment.record(image, named: name.joined(separator: "-") + ".png")
      }
    }
  }
}
