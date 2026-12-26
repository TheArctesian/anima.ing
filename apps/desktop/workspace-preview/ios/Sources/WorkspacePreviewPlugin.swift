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
      let page = PreviewPage(url: url, token: args.token)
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

private final class PreviewPage: UIViewController, WKNavigationDelegate {
  private let destination: URL
  private var token: String?
  private var browser: WKWebView?
  private var failure: UIScrollView?
  private var committedPreview = false
  var dismissPreview: (() -> Void)?
  init(url: URL, token: String) { destination = url; self.token = token; super.init(nibName: nil, bundle: nil) }
  required init?(coder: NSCoder) { fatalError("not supported") }
  override func viewDidLoad() {
    super.viewDidLoad(); title = "Workspace preview"
    navigationItem.leftBarButtonItem = UIBarButtonItem(barButtonSystemItem: .done, target: self, action: #selector(done))
    navigationItem.rightBarButtonItem = UIBarButtonItem(barButtonSystemItem: .refresh, target: self, action: #selector(refresh))
    view.backgroundColor = .systemBackground
    navigationItem.leftBarButtonItem?.accessibilityLabel = "Done"
    navigationItem.rightBarButtonItem?.accessibilityLabel = "Reload preview"
    navigationItem.rightBarButtonItem?.isEnabled = false
    let configuration = WKWebViewConfiguration()
    configuration.websiteDataStore = .nonPersistent()
    let web = WKWebView(frame: .zero, configuration: configuration)
    web.navigationDelegate = self; web.translatesAutoresizingMaskIntoConstraints = false
    view.addSubview(web)
    NSLayoutConstraint.activate([web.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor), web.bottomAnchor.constraint(equalTo: view.bottomAnchor), web.leadingAnchor.constraint(equalTo: view.leadingAnchor), web.trailingAnchor.constraint(equalTo: view.trailingAnchor)])
    browser = web
    var request = URLRequest(url: destination); request.httpMethod = "POST"
    request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
    request.setValue(origin(destination), forHTTPHeaderField: "Origin")
    request.httpBody = ("token=" + (token ?? "")).data(using: .utf8); token = nil
    web.load(request)
  }
  @objc private func done() { dismissPreview?() }
  // The first request spends a one-use grant. Never reload it, even after a connection error.
  private var canReload: Bool {
    guard committedPreview, let url = browser?.url else { return false }
    return url.scheme == "https" && origin(url) == origin(destination) && url.path != destination.path
  }
  @objc private func refresh() {
    guard canReload else { return }
    browser?.reload()
  }

  func webView(_ webView: WKWebView, didCommit navigation: WKNavigation!) {
    committedPreview = webView.url.map { $0.path != destination.path } ?? false
    navigationItem.rightBarButtonItem?.isEnabled = canReload
    failure?.removeFromSuperview()
    failure = nil
    webView.isHidden = false
  }

  func webView(_ webView: WKWebView, decidePolicyFor response: WKNavigationResponse, decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void) {
    if response.isForMainFrame, let http = response.response as? HTTPURLResponse,
       http.url?.path == destination.path, !(200..<300).contains(http.statusCode) {
      committedPreview = false
      decisionHandler(.cancel)
      showFailure()
      return
    }
    decisionHandler(.allow)
  }

  func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
    showFailure(error)
  }

  func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
    showFailure(error)
  }

  func webViewWebContentProcessDidTerminate(_ webView: WKWebView) { showFailure() }

  private func showFailure(_ error: Error? = nil) {
    if let error = error as? URLError, error.code == .cancelled { return }
    guard let web = browser else { return }
    navigationItem.rightBarButtonItem?.isEnabled = canReload
    failure?.removeFromSuperview()
    web.isHidden = true
    let (scroll, heading) = PreviewFailure.install(in: view, canReload: canReload)
    failure = scroll
    UIAccessibility.post(notification: .screenChanged, argument: heading)
  }

  func stop() { browser?.stopLoading(); browser?.navigationDelegate = nil; browser?.removeFromSuperview(); browser = nil; token = nil }
  func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
    guard let url = action.request.url, url.scheme == "https", origin(url) == origin(destination) else { decisionHandler(.cancel); return }
    decisionHandler(.allow)
  }
  private func origin(_ url: URL) -> String { "https://" + (url.host ?? "") + (url.port.map { ":\($0)" } ?? "") }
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
