import UIKit
import WebKit

final class PreviewPage: UIViewController, WKNavigationDelegate {
  private var preview: PreviewNavigation
  private var browser: WKWebView?
  private var failure: (scroll: UIScrollView, recovery: PreviewNavigation.Recovery)?
  private var readingFraction: CGFloat?
  var dismissPreview: (() -> Void)?
  init(preview: PreviewNavigation, browser: WKWebView) {
    self.preview = preview
    self.browser = browser
    super.init(nibName: nil, bundle: nil)
  }
  required init?(coder: NSCoder) { fatalError("not supported") }
  override func viewDidLoad() {
    super.viewDidLoad(); title = "Workspace preview"
    navigationItem.leftBarButtonItem = UIBarButtonItem(barButtonSystemItem: .done, target: self, action: #selector(done))
    navigationItem.rightBarButtonItem = UIBarButtonItem(barButtonSystemItem: .refresh, target: self, action: #selector(refresh))
    view.backgroundColor = .systemBackground
    navigationItem.leftBarButtonItem?.accessibilityLabel = "Done"
    navigationItem.rightBarButtonItem?.accessibilityLabel = "Reload preview"
    navigationItem.rightBarButtonItem?.isEnabled = false
    guard let web = browser else { return }
    web.navigationDelegate = self; web.translatesAutoresizingMaskIntoConstraints = false
    view.addSubview(web)
    NSLayoutConstraint.activate([web.topAnchor.constraint(equalTo: view.safeAreaLayoutGuide.topAnchor), web.bottomAnchor.constraint(equalTo: view.bottomAnchor), web.leadingAnchor.constraint(equalTo: view.leadingAnchor), web.trailingAnchor.constraint(equalTo: view.trailingAnchor)])
  }

  // A taller viewport can clamp the old offset to zero before the narrower labels reflow.
  override func viewWillLayoutSubviews() {
    super.viewWillLayoutSubviews()
    guard let scroll = failure?.scroll, scroll.bounds.width != view.safeAreaLayoutGuide.layoutFrame.width else { return }
    let distance = scroll.contentSize.height - scroll.bounds.height
    if distance > 0, scroll.contentOffset.y > 0 {
      readingFraction = min(1, scroll.contentOffset.y / distance)
    }
  }

  override func viewDidLayoutSubviews() {
    super.viewDidLayoutSubviews()
    guard let fraction = readingFraction else { return }
    readingFraction = nil
    guard let scroll = failure?.scroll else { return }
    scroll.layoutIfNeeded()
    let distance = max(0, scroll.contentSize.height - scroll.bounds.height)
    scroll.setContentOffset(CGPoint(x: 0, y: distance * fraction), animated: false)
  }

  @objc private func done() { dismissPreview?() }
  @objc private func refresh() {
    guard let browser, preview.canReload(browser.url) else { return }
    // A refused reload starts no navigation, so no delegate callback will replace the recovery message.
    if browser.reload() == nil, failure != nil {
      preview.commit(nil)
      showFailure()
    }
  }

  func webView(_ webView: WKWebView, didCommit navigation: WKNavigation!) {
    preview.commit(webView.url)
    navigationItem.rightBarButtonItem?.isEnabled = preview.canReload(browser?.url)
    failure?.scroll.removeFromSuperview()
    failure = nil
    webView.isHidden = false
  }

  func webView(_ webView: WKWebView, decidePolicyFor response: WKNavigationResponse, decisionHandler: @escaping (WKNavigationResponsePolicy) -> Void) {
    if preview.shouldCancel(response.response, isMainFrame: response.isForMainFrame) {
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
    guard let web = browser, let recovery = preview.recovery(at: web.url, error: error) else { return }
    // Hiding WKWebView alone leaves its content view holding keyboard focus.
    web.endEditing(true)
    // Preserve the reading position and VoiceOver focus if WebKit reports the same failure twice.
    guard failure?.recovery != recovery else { return }
    let canReload = recovery == .reload
    navigationItem.rightBarButtonItem?.isEnabled = canReload
    failure?.scroll.removeFromSuperview()
    web.isHidden = true
    let (scroll, heading) = PreviewFailure.install(in: view, canReload: canReload)
    failure = (scroll, recovery)
    UIAccessibility.post(notification: .screenChanged, argument: heading)
  }

  func stop() { browser?.stopLoading(); browser?.navigationDelegate = nil; browser?.removeFromSuperview(); browser = nil }
  func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, decisionHandler: @escaping (WKNavigationActionPolicy) -> Void) {
    guard let url = action.request.url, preview.allows(url) else { decisionHandler(.cancel); return }
    decisionHandler(.allow)
  }
}
