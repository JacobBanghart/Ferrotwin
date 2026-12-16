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
            if let url = item.url.flatMap(URL.init(string:)) {
                items.append(items.isEmpty ? Subject(url, subject: item.subject) : url)
            }
            for file in item.files {
                let url = URL(fileURLWithPath: file.path)
                items.append(items.isEmpty ? Subject(url, subject: item.subject) : url)
            }
            guard !items.isEmpty else {
                return shareFailed(id: id, error: .failed(message: "nothing to share: the link isn't a URL"))
            }
            let sheet = UIActivityViewController(activityItems: items, applicationActivities: nil)
            // Saving to Photos needs NSPhotoLibraryAddUsageDescription, and iOS ends an app that
            // saves there without one: not offered until an app can give that reason.
            sheet.excludedActivityTypes = [.saveToCameraRoll]
            sheet.completionWithItemsHandler = { activity, completed, _, error in
                if let error {
                    shareFailed(id: id, error: .failed(message: error.localizedDescription))
                } else if completed {
                    shareFinished(id: id, outcome: .shared(target: activity?.rawValue))
                } else {
                    shareFailed(id: id, error: .cancelled)
                }
            }

            let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
            var top = scenes.flatMap(\.windows).first(where: \.isKeyWindow)?.rootViewController
            while let presented = top?.presentedViewController { top = presented }
            // A controller on its way out, or not in a window, presents nothing and calls nothing.
            guard let top, !top.isBeingDismissed, let view = top.viewIfLoaded, view.window != nil else {
                return shareFailed(id: id, error: .unavailable)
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
