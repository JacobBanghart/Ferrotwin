// ferrotwin-share on iOS: UIActivityViewController with the text, the link and the files, presented
// from the view controller in front; a popover anchored on the window's centre on iPad.

import UIKit

// Every sheet is answered exactly once, however it ends: Rust shows one sheet at a time, and a
// lost answer would leave every later share answered Busy.
final class TwinShare: SharePlatform, @unchecked Sendable {
    private static let shared = TwinShare()

    static func install() {
        installSharePlatform(platform: shared)
    }

    func cacheDir() -> String {
        FileManager.default.urls(for: .cachesDirectory, in: .userDomainMask)[0].path
    }

    func showShareSheet(id: UInt64, item: ShareItem) {
        DispatchQueue.main.async {
            var items: [Any] = []
            if let text = item.text, !text.isEmpty { items.append(Subject(text, subject: item.subject)) }
            if let link = item.url, !link.isEmpty {
                // A link URL can't read goes as text, as Android sends it.
                let url: Any = URL(string: link) ?? link
                items.append(items.isEmpty ? Subject(url, subject: item.subject) : url)
            }
            for file in item.files {
                let url = URL(fileURLWithPath: file.path)
                items.append(items.isEmpty ? Subject(url, subject: item.subject) : url)
            }
            guard !items.isEmpty else {
                return shareFailed(id: id, error: .failed(message: "nothing to share"))
            }
            let sheet = UIActivityViewController(activityItems: items, applicationActivities: nil)
            let answer = Answer(id: id)
            // Saving to Photos needs NSPhotoLibraryAddUsageDescription, and iOS ends an app that
            // saves there without one: not offered until an app can give that reason.
            sheet.excludedActivityTypes = [.saveToCameraRoll]
            sheet.completionWithItemsHandler = { activity, completed, _, error in
                if let error {
                    answer.send(.failed(.failed(message: error.localizedDescription)))
                } else if completed {
                    answer.send(.finished(.shared(target: activity?.rawValue)))
                } else {
                    answer.send(.failed(.cancelled))
                }
            }

            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
            while let presented = top?.presentedViewController { top = presented }
            // A controller on its way out, or not in a window, presents nothing and calls nothing.
            guard let top, !top.isBeingDismissed, !top.isBeingPresented, let view = top.viewIfLoaded, view.window != nil else {
                return answer.send(.failed(.unavailable))
            }
            // On iPad the sheet is a popover, and UIKit raises without an anchor.
            if let popover = sheet.popoverPresentationController {
                popover.sourceView = view
                popover.sourceRect = CGRect(x: view.bounds.midX, y: view.bounds.midY, width: 0, height: 0)
                popover.permittedArrowDirections = []
            }
            top.present(sheet, animated: true)
        }
    }

    /// The answer to one sheet, sent once. If the sheet goes away without its completion handler
    /// running (a `present` UIKit refused, a presenter dismissed under it), the handler and this
    /// go with it, and the answer is Cancelled: Rust's one-sheet slot is never left taken.
    private final class Answer: @unchecked Sendable {
        private let id: UInt64
        private var sent = false
        private let lock = NSLock()

        init(id: UInt64) { self.id = id }

        /// How the sheet ended (ShareError isn't a Swift Error, so not a Result).
        enum End {
            case finished(ShareOutcome)
            case failed(ShareError)
        }

        func send(_ end: End) {
            lock.lock()
            let first = !sent
            sent = true
            lock.unlock()
            guard first else { return }
            switch end {
            case let .finished(outcome): shareFinished(id: id, outcome: outcome)
            case let .failed(error): shareFailed(id: id, error: error)
            }
        }

        deinit { send(.failed(.cancelled)) }
    }

    /// The first item, which also gives the sheet's subject line (Mail's) when there is one.
    private final class Subject: NSObject, UIActivityItemSource {
        private let item: Any
        private let subject: String?

        init(_ item: Any, subject: String?) {
            self.item = item
            self.subject = subject
        }

        func activityViewControllerPlaceholderItem(_: UIActivityViewController) -> Any { item }

        func activityViewController(_: UIActivityViewController, itemForActivityType _: UIActivity.ActivityType?) -> Any? { item }

        func activityViewController(_: UIActivityViewController, subjectForActivityType _: UIActivity.ActivityType?) -> String {
            subject ?? ""
        }
    }
}
