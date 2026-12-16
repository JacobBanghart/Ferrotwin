// ferrotwin-web's embedded view on iOS: a WKWebView in a screen, `Native("TwinWebView", web:
// "article", height: 480)`. What it shows and how it behaves come from Rust (ferrotwin_web::load,
// configure), keyed by `web`.

import SwiftUI
import UIKit
import WebKit

/// No label of its own: VoiceOver reads the page, which its title names.
struct TwinWebView: View {
    let web: String
    var height: Double = 320

    var body: some View {
        Host(web: web)
            .frame(maxWidth: .infinity, minHeight: height, maxHeight: height)
    }
}

/// A plain container the named web view moves into: a new screen (or the same one rebuilt) gets
/// the same WKWebView back, its page and history as they were.
private struct Host: UIViewRepresentable {
    let web: String

    func makeUIView(context: Context) -> UIView {
        let container = UIView()
        WebViews.shared.show(web, in: container)
        return container
    }

    func updateUIView(_ container: UIView, context: Context) {
        WebViews.shared.show(web, in: container)
    }
}

extension TwinWeb {
    func configure(web: String, settings: WebSettings) {
        Self.onMain { WebViews.shared.configure(web, settings) }
    }

    func load(web: String, content: WebContent) {
        Self.onMain { WebViews.shared.load(web, content) }
    }

    func reload(web: String) {
        Self.onMain { WebViews.shared.held(web)?.view.reload() }
    }

    /// Rust calls it on the UI thread; anywhere else it doesn't go back.
    func goBack(web: String) -> Bool {
        guard Thread.isMainThread else { return false }
        return MainActor.assumeIsolated {
            guard let view = WebViews.shared.held(web)?.view, view.canGoBack else { return false }
            view.goBack()
            return true
        }
    }

    func postMessage(web: String, message: String) {
        Self.onMain { WebViews.shared.post(web, message) }
    }

    func release(web: String) {
        Self.onMain { WebViews.shared.release(web) }
    }

    /// In order, after what's already queued for the main thread.
    private static func onMain(_ block: @escaping @MainActor @Sendable () -> Void) {
        DispatchQueue.main.async { MainActor.assumeIsolated(block) }
    }
}

/// The views, one per name, kept until Rust releases them; the delegate of all of them.
@MainActor
private final class WebViews: NSObject, WKNavigationDelegate, WKScriptMessageHandler {
    static let shared = WebViews()

    /// The script message handler's name: window.webkit.messageHandlers.ferrotwinBridge.
    private static let bridge = "ferrotwinBridge"

    final class Held {
        let view: WKWebView
        var settings = WebSettings(javascript: true, bridgeOrigins: [], allowedHosts: [])
        /// What load asked for, which goes whatever allowed_hosts says.
        var expected: URL?

        init(view: WKWebView) { self.view = view }
    }

    private var views: [String: Held] = [:]

    func held(_ web: String) -> Held? { views[web] }

    func show(_ web: String, in container: UIView) {
        let held: Held
        if let known = views[web] {
            held = known
        } else {
            let configuration = WKWebViewConfiguration()
            configuration.userContentController.add(self, contentWorld: .page, name: Self.bridge)
            let view = WKWebView(frame: .zero, configuration: configuration)
            view.navigationDelegate = self
            held = Held(view: view)
            views[web] = held
            // The settings and the page, now that there's a view for them.
            webAttached(web: web)
        }
        guard held.view.superview !== container else { return }
        held.view.removeFromSuperview()
        held.view.frame = container.bounds
        held.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        container.addSubview(held.view)
    }

    func configure(_ web: String, _ settings: WebSettings) {
        guard let held = views[web] else { return }
        held.settings = settings
        let content = held.view.configuration.userContentController
        content.removeAllUserScripts()
        guard !settings.bridgeOrigins.isEmpty else { return }
        // window.ferrotwin in the main frame, for the listed origins only; the handler checks again.
        content.addUserScript(WKUserScript(source: Self.shim(settings.bridgeOrigins), injectionTime: .atDocumentStart, forMainFrameOnly: true))
    }

    func load(_ web: String, _ content: WebContent) {
        guard let held = views[web] else { return }
        switch content {
        case let .url(url):
            guard let target = URL(string: url) else { return }
            held.expected = target
            held.view.load(URLRequest(url: target))
        case let .html(html, baseUrl):
            let base = URL(string: baseUrl)
            held.expected = base
            held.view.loadHTMLString(html, baseURL: base)
        }
    }

    func post(_ web: String, _ message: String) {
        guard let held = views[web] else { return }
        // Rust checked the page's origin; the page may have moved on since.
        guard let page = held.view.url, let origin = Self.origin(page), held.settings.bridgeOrigins.contains(origin) else {
            return NSLog("ferrotwin: a message for %@ dropped: its page isn't one of its bridge_origins", web)
        }
        guard let data = try? JSONSerialization.data(withJSONObject: message, options: .fragmentsAllowed),
              let quoted = String(data: data, encoding: .utf8) else { return }
        let script = "window.ferrotwin && typeof window.ferrotwin.onmessage === 'function' && window.ferrotwin.onmessage(\(quoted))"
        held.view.evaluateJavaScript(script, in: nil, in: .page) { _ in }
    }

    func release(_ web: String) {
        guard let held = views.removeValue(forKey: web) else { return }
        held.view.stopLoading()
        held.view.navigationDelegate = nil
        held.view.configuration.userContentController.removeAllScriptMessageHandlers()
        held.view.removeFromSuperview()
    }

    private func name(of view: WKWebView) -> String? {
        views.first(where: { $0.value.view === view })?.key
    }

    // MARK: Navigation

    func webView(_ webView: WKWebView, decidePolicyFor action: WKNavigationAction, preferences: WKWebpagePreferences,
                 decisionHandler: @escaping @MainActor @Sendable (WKNavigationActionPolicy, WKWebpagePreferences) -> Void) {
        guard let web = name(of: webView), let held = views[web] else { return decisionHandler(.cancel, preferences) }
        preferences.allowsContentJavaScript = held.settings.javascript
        // A frame's own loads (an iframe's srcdoc, about:blank) stay in it.
        if let frame = action.targetFrame, !frame.isMainFrame { return decisionHandler(.allow, preferences) }
        guard let url = action.request.url else { return decisionHandler(.cancel, preferences) }
        if url == held.expected {
            held.expected = nil
            return decisionHandler(.allow, preferences)
        }
        let scheme = url.scheme?.lowercased()
        let allowed = (scheme == "https" || scheme == "http") && url.host.map { held.settings.allowedHosts.contains($0.lowercased()) } == true
        if allowed {
            // target="_blank" (no frame): here, in this view, which has no windows.
            if action.targetFrame == nil {
                webView.load(action.request)
                return decisionHandler(.cancel, preferences)
            }
            return decisionHandler(.allow, preferences)
        }
        // Elsewhere: the system's app for it (Safari for a web page), outside this view.
        UIApplication.shared.open(url)
        webEvent(web: web, event: .leftForBrowser(url: url.absoluteString))
        decisionHandler(.cancel, preferences)
    }

    func webView(_ webView: WKWebView, didStartProvisionalNavigation navigation: WKNavigation!) {
        guard let web = name(of: webView) else { return }
        webEvent(web: web, event: .started(url: webView.url?.absoluteString ?? ""))
    }

    func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
        guard let web = name(of: webView) else { return }
        let title = webView.title.flatMap { $0.isEmpty ? nil : $0 }
        webEvent(web: web, event: .finished(url: webView.url?.absoluteString ?? "", title: title))
    }

    func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
        failed(webView, error)
    }

    func webView(_ webView: WKWebView, didFailProvisionalNavigation navigation: WKNavigation!, withError error: Error) {
        failed(webView, error)
    }

    /// The page's process died (memory, most often): the page again.
    func webViewWebContentProcessDidTerminate(_ webView: WKWebView) {
        webView.reload()
    }

    private func failed(_ webView: WKWebView, _ error: Error) {
        // Cancelled: a link handed to the system, or a new load over this one; not a failure.
        let error = error as NSError
        if error.domain == NSURLErrorDomain && error.code == NSURLErrorCancelled { return }
        guard let web = name(of: webView) else { return }
        let url = (error.userInfo[NSURLErrorFailingURLErrorKey] as? URL)?.absoluteString ?? webView.url?.absoluteString ?? ""
        webEvent(web: web, event: .failed(url: url, message: error.localizedDescription))
    }

    // MARK: Bridge

    func userContentController(_ userContentController: WKUserContentController, didReceive message: WKScriptMessage) {
        guard message.frameInfo.isMainFrame, let view = message.webView, let web = name(of: view), let held = views[web],
              let text = message.body as? String else { return }
        let origin = Self.origin(message.frameInfo.securityOrigin)
        guard held.settings.bridgeOrigins.contains(origin) else { return }
        webEvent(web: web, event: .message(origin: origin, message: text))
    }

    /// window.ferrotwin over the message handler, the same in the page on both platforms:
    /// postMessage(string), and onmessage(string) for what the app sends.
    private static func shim(_ origins: [String]) -> String {
        let list = (try? JSONSerialization.data(withJSONObject: origins)).flatMap { String(data: $0, encoding: .utf8) } ?? "[]"
        return """
        (function () {
          if (\(list).indexOf(location.origin) < 0 || window.ferrotwin) return;
          var handler = window.webkit.messageHandlers.\(bridge);
          var api = { onmessage: null, postMessage: function (m) { handler.postMessage(String(m)); } };
          Object.defineProperty(window, 'ferrotwin', { value: api });
        })();
        """
    }

    private static func origin(_ origin: WKSecurityOrigin) -> String {
        let scheme = origin.protocol.lowercased()
        let standard = (scheme == "https" && origin.port == 443) || (scheme == "http" && origin.port == 80)
        let port = origin.port == 0 || standard ? "" : ":\(origin.port)"
        return "\(scheme)://\(origin.host.lowercased())\(port)"
    }

    /// The origin of a page's URL, as ferrotwin_web writes them.
    private static func origin(_ url: URL) -> String? {
        guard let scheme = url.scheme?.lowercased(), let host = url.host?.lowercased() else { return nil }
        let standard = url.port == nil || (scheme == "https" && url.port == 443) || (scheme == "http" && url.port == 80)
        return "\(scheme)://\(host)\(standard ? "" : ":\(url.port!)")"
    }
}
