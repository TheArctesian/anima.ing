import Foundation
import Testing
@testable import tauri_plugin_workspace_preview

@Suite("Workspace preview navigation")
struct PreviewNavigationTests {
  private let handoff = URL(string: "https://preview.invalid:8443/.anima/handoff")!
  private let page = URL(string: "https://preview.invalid:8443/app/")!

  @Test func failuresBeforeCommitRequireANewPreview() throws {
    var preview = PreviewNavigation(destination: handoff)
    #expect(preview.requestOrigin == "https://preview.invalid:8443")
    #expect(preview.allows(handoff))
    let cancel = try preview.shouldCancel(http(handoff, 204), isMainFrame: true)
    #expect(!cancel)
    #expect(!preview.canReload(page))
    #expect(preview.recovery(at: nil, error: URLError(.notConnectedToInternet)) == .restart)
    #expect(preview.recovery(at: handoff, error: URLError(.serverCertificateUntrusted)) == .restart)
    // A redirect target may already be visible as the current URL before didCommit.
    #expect(preview.allows(page))
    #expect(preview.recovery(at: page, error: URLError(.timedOut)) == .restart)
    preview.commit(handoff)
    #expect(!preview.canReload(page))
  }

  @Test func committedRedirectCanReloadAfterFailureOrTermination() throws {
    var preview = PreviewNavigation(destination: handoff)
    preview.commit(page)
    #expect(preview.canReload(page))
    #expect(preview.recovery(at: page, error: URLError(.networkConnectionLost)) == .reload)
    #expect(preview.recovery(at: page, error: nil) == .reload)
    #expect(!preview.canReload(nil))
    #expect(!preview.canReload(handoff))
    let retry = try #require(URL(string: "?retry=1", relativeTo: handoff)?.absoluteURL)
    #expect(retry.path == handoff.path)
    #expect(!preview.canReload(retry))
    preview.commit(nil)
    #expect(!preview.canReload(page))
  }

  @Test func navigationAndReloadRequireTheOriginalHTTPSOrigin() throws {
    var preview = PreviewNavigation(destination: handoff)
    preview.commit(page)
    for other in ["http://preview.invalid:8443/app/", "https://preview.invalid/app/",
                  "https://preview.invalid:8080/app/", "https://other.invalid:8443/app/"] {
      let url = try #require(URL(string: other))
      #expect(!preview.allows(url))
      #expect(!preview.canReload(url))
    }
  }

  @Test func cancellationDoesNotReplaceTheCurrentView() {
    var preview = PreviewNavigation(destination: handoff)
    let cancelled = URLError(.cancelled)
    #expect(preview.recovery(at: handoff, error: cancelled) == nil)
    preview.commit(page)
    #expect(preview.recovery(at: page, error: cancelled as NSError) == nil)
    #expect(preview.canReload(page))
  }

  @Test func rejectedMainFrameHandoffResetsReloadEvenWithAStalePageURL() throws {
    var preview = PreviewNavigation(destination: handoff)
    for status in [199, 300, 401, 410, 503] {
      let response = try http(handoff, status)
      preview.commit(page)
      let cancel = preview.shouldCancel(response, isMainFrame: true)
      #expect(cancel)
      #expect(preview.recovery(at: page, error: nil) == .restart)
      #expect(!preview.canReload(page))
    }
  }

  @Test func successSubframesAndOrdinaryPageResponsesDoNotResetReload() throws {
    var preview = PreviewNavigation(destination: handoff)
    preview.commit(page)
    for (url, status, main) in [(handoff, 200, true), (handoff, 299, true),
                                (handoff, 403, false), (page, 503, true)] {
      let cancel = try preview.shouldCancel(http(url, status), isMainFrame: main)
      #expect(!cancel)
      #expect(preview.canReload(page))
    }
  }

  private func http(_ url: URL, _ status: Int) throws -> HTTPURLResponse {
    try #require(HTTPURLResponse(url: url, statusCode: status, httpVersion: nil, headerFields: nil))
  }
}
