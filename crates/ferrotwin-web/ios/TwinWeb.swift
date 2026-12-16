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

/// The browsers' delegate: UIKit's, so the main actor's.
@MainActor
private final class Presenter: NSObject, SFSafariViewControllerDelegate, UIAdaptivePresentationControllerDelegate {
    static let shared = Presenter()

    /// Where each browser keeps its [Answer], which goes (and answers) when the browser does.
    private static var answerKey: UInt8 = 0

    func show(id: UInt64, url: String) {
        // Rust checked it's http(s); SFSafariViewController raises on any other scheme.
        guard let target = URL(string: url), let scheme = target.scheme, scheme == "https" || scheme == "http" else {
            return browseFailed(id: id, error: .notWeb)
        }
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
        while let presented = top?.presentedViewController { top = presented }
        // UIKit refuses to present from a controller that's going away or off screen, with only a
        // log line and no delegate call. (presentedViewController isn't set at once for a browser,
        // which runs out of process, so it can't tell afterwards: the Answer's deinit does.)
        guard let top, !top.isBeingDismissed, !top.isBeingPresented, top.viewIfLoaded?.window != nil else {
            return browseFailed(id: id, error: .unavailable)
        }
        let browser = SFSafariViewController(url: target)
        browser.delegate = self
        browser.dismissButtonStyle = .done
        let answer = Answer(id: id)
        objc_setAssociatedObject(browser, &Self.answerKey, answer, .OBJC_ASSOCIATION_RETAIN_NONATOMIC)
        // Swiped away as a sheet: not a Done tap.
        browser.presentationController?.delegate = self
        top.present(browser, animated: true) { answer.shown() }
    }

    /// Done.
    func safariViewControllerDidFinish(_ controller: SFSafariViewController) {
        Self.answer(of: controller)?.send(.closed)
    }

    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        if let browser = presentationController.presentedViewController as? SFSafariViewController {
            Self.answer(of: browser)?.send(.closed)
        }
    }

    private static func answer(of browser: SFSafariViewController) -> Answer? {
        objc_getAssociatedObject(browser, &answerKey) as? Answer
    }
}

/// The answer to one browser, sent once. If the browser goes without a delegate call, this goes
/// with it and answers: Closed if it was shown (a presenter dismissed under it), Unavailable if it
/// never was (a `present` UIKit refused). Rust's one-browser slot is never left taken.
private final class Answer: @unchecked Sendable {
    private let id: UInt64
    private var sent = false
    private var wasShown = false
    private let lock = NSLock()

    init(id: UInt64) { self.id = id }

    /// The browser is on screen: its presentation finished.
    func shown() {
        lock.lock()
        wasShown = true
        lock.unlock()
    }

    func send(_ closed: WebClosed) {
        guard take() else { return }
        browseFinished(id: id, closed: closed)
    }

    /// Whether this is the first answer.
    private func take() -> Bool {
        lock.lock()
        defer { lock.unlock() }
        let first = !sent
        sent = true
        return first
    }

    deinit {
        lock.lock()
        let showed = wasShown
        lock.unlock()
        guard take() else { return }
        if showed { browseFinished(id: id, closed: .closed) } else { browseFailed(id: id, error: .unavailable) }
    }
}
