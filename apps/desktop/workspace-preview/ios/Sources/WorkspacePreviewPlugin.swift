import SwiftRs
import Tauri
import UIKit
import WebKit

struct PreviewArgs: Decodable { let id: String; let action: String; let token: String }
struct CloseArgs: Decodable { let id: String }

final class WorkspacePreviewPlugin: Plugin, UIAdaptivePresentationControllerDelegate {
  private var shown: UINavigationController?
  private var owner: String?

  @objc public func open(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(PreviewArgs.self)
    guard let url = URL(string: args.action), url.scheme == "https", url.path == "/.anima/handoff",
      url.user == nil, url.password == nil, url.query == nil, url.fragment == nil,
      args.token.range(of: "^[A-Za-z0-9_-]{43}$", options: .regularExpression) != nil else { invoke.reject("invalid"); return }
    DispatchQueue.main.async { [self] in
      guard self.shown == nil, let presenter = self.manager.viewController, presenter.presentedViewController == nil else { invoke.reject("busy"); return }
      let preview = PreviewNavigation(destination: url)
      let configuration = WKWebViewConfiguration()
      configuration.websiteDataStore = .nonPersistent()
      let web = WKWebView(frame: .zero, configuration: configuration)
      let page = PreviewPage(preview: preview, browser: web)
      page.loadViewIfNeeded()
      // Only this one initial request may carry the handoff. The page holds no token.
      var request = URLRequest(url: preview.destination); request.httpMethod = "POST"
      request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
      request.setValue(preview.requestOrigin, forHTTPHeaderField: "Origin")
      request.httpBody = ("token=" + args.token).data(using: .utf8)
      web.load(request)
      let navigation = UINavigationController(rootViewController: page)
      page.dismissPreview = { [weak self] in self?.finish() }
      navigation.modalPresentationStyle = .fullScreen
      self.shown = navigation; self.owner = args.id
      presenter.present(navigation, animated: true) { invoke.resolve() }
      navigation.presentationController?.delegate = self
    }
  }
  @objc public func close(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(CloseArgs.self)
    DispatchQueue.main.async { if self.owner == args.id { self.finish() }; invoke.resolve() }
  }
  private func finish() {
    (shown?.viewControllers.first as? PreviewPage)?.stop()
    shown?.dismiss(animated: true); shown = nil; owner = nil
  }
  func presentationControllerDidDismiss(_ presentationController: UIPresentationController) { finish() }
}

@MainActor
enum PreviewFailure {
  static func install(in view: UIView, canReload: Bool) -> (UIScrollView, UILabel) {
    let scroll = UIScrollView()
    scroll.translatesAutoresizingMaskIntoConstraints = false
    let icon = UIImageView(image: UIImage(systemName: "exclamationmark.circle", withConfiguration: UIImage.SymbolConfiguration(pointSize: 30)))
    icon.tintColor = .secondaryLabel
    icon.isAccessibilityElement = false
    let heading = UILabel()
    heading.text = "Couldn’t load the preview"
    heading.font = .preferredFont(forTextStyle: .title2)
    heading.accessibilityTraits.insert(.header)
    let detail = UILabel()
    detail.text = canReload ? "Check your connection and try Reload." : "Return to Code and prepare a new preview."
    detail.font = .preferredFont(forTextStyle: .body)
    detail.textColor = UIColor { $0.userInterfaceStyle == .dark ? .lightGray : .darkGray }
    for label in [heading, detail] {
      label.numberOfLines = 0
      label.textAlignment = .center
      label.adjustsFontForContentSizeCategory = true
    }
    let stack = UIStackView(arrangedSubviews: [icon, heading, detail])
    stack.axis = .vertical
    stack.spacing = 10
    stack.alignment = .center
    stack.translatesAutoresizingMaskIntoConstraints = false
    view.addSubview(scroll)
    scroll.addSubview(stack)
    let area = view.safeAreaLayoutGuide
    let content = scroll.contentLayoutGuide
    let frame = scroll.frameLayoutGuide
    let fit = content.heightAnchor.constraint(equalTo: frame.heightAnchor)
    fit.priority = .defaultLow
    NSLayoutConstraint.activate([
      scroll.topAnchor.constraint(equalTo: area.topAnchor), scroll.bottomAnchor.constraint(equalTo: area.bottomAnchor),
      scroll.leadingAnchor.constraint(equalTo: area.leadingAnchor), scroll.trailingAnchor.constraint(equalTo: area.trailingAnchor),
      content.widthAnchor.constraint(equalTo: frame.widthAnchor),
      content.heightAnchor.constraint(greaterThanOrEqualTo: frame.heightAnchor), fit,
      stack.centerYAnchor.constraint(equalTo: content.centerYAnchor),
      stack.topAnchor.constraint(greaterThanOrEqualTo: content.topAnchor, constant: 24),
      stack.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 24),
      stack.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -24)
    ])
    return (scroll, heading)
  }
}

@_cdecl("init_plugin_workspace_preview")
public func initPlugin() -> Plugin { WorkspacePreviewPlugin() }
