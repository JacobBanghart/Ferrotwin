// ferrotwin-web on iOS: SFSafariViewController, presented from the view controller in front, with
// Safari's autofill, Reader and a Done button. Its cookies and website data are its own, apart
// from Safari's (iOS 11 and later).

import SafariServices
import UIKit

// Every browser is answered exactly once, however it ends: Rust shows one at a time, and a lost
// answer would leave every later browse answered Busy.
final class TwinWeb: WebPlatform, @unchecked Sendable {
    private static let shared = TwinWeb()

    static func install() {
        installWebPlatform(platform: shared)
    }

    func browse(id: UInt64, url: String) {
        DispatchQueue.main.async {
            MainActor.assumeIsolated { Presenter.shared.show(id: id, url: url) }
        }
    }
}

/// The browser that's up, and its delegate: UIKit's, so the main actor's.
@MainActor
private final class Presenter: NSObject, SFSafariViewControllerDelegate, UIAdaptivePresentationControllerDelegate {
    static let shared = Presenter()

    /// The browser that's up, and its id.
    private var showing: (id: UInt64, controller: SFSafariViewController)?

    func show(id: UInt64, url: String) {
        // Rust checked it's http(s); SFSafariViewController raises on any other scheme.
        guard let target = URL(string: url), let scheme = target.scheme?.lowercased(), scheme == "https" || scheme == "http" else {
            return browseFailed(id: id, error: .notWeb)
        }
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
        while let presented = top?.presentedViewController { top = presented }
        // A controller on its way out, or not in a window, presents nothing and calls nothing.
        guard let top, !top.isBeingDismissed, !top.isBeingPresented, top.viewIfLoaded?.window != nil else {
            return browseFailed(id: id, error: .unavailable)
        }
        let browser = SFSafariViewController(url: target)
        browser.delegate = self
        browser.dismissButtonStyle = .done
        showing = (id, browser)
        // Swiped away: not a Done tap, and safariViewControllerDidFinish isn't called.
        browser.presentationController?.delegate = self
        top.present(browser, animated: true)
        // UIKit refused it with only a log line, and no delegate call will come: answer now, not never.
        if top.presentedViewController !== browser { finish(browser, .failed(.unavailable)) }
    }

    /// Done.
    func safariViewControllerDidFinish(_ controller: SFSafariViewController) {
        finish(controller, .closed)
    }

    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        if let browser = presentationController.presentedViewController as? SFSafariViewController {
            finish(browser, .closed)
        }
    }

    private enum End {
        case closed
        case failed(WebError)
    }

    /// Answers the browser `controller`, once: a second end for it, or one for a browser that
    /// isn't up, does nothing.
    private func finish(_ controller: SFSafariViewController, _ end: End) {
        guard let (id, up) = showing, up === controller else { return }
        showing = nil
        switch end {
        case .closed: browseFinished(id: id, closed: .closed)
        case let .failed(error): browseFailed(id: id, error: error)
        }
    }
}
