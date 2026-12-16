//! Web pages without leaving the app. [`browse`]: the system's in-app browser, with the browser's
//! autofill and saved passwords and a way back to the app. [`load`] and the rest: a web view
//! embedded in a screen (`Native("TwinWebView", web: "name", height: 480)`), with a bridge to the
//! page's script for origins the app lists (the [`view`] module).
//!
//! The in-app browser: iOS's `SFSafariViewController` (its cookies its own,
//! apart from Safari's), Android's Custom Tabs (`androidx.browser`, the browser's cookies and
//! sign-ins), or the browser itself where no browser has Custom Tabs.
//!
//! ```ignore
//! ferrotwin_web::browse("https://example.com/terms", |closed| {
//!     AboutModel::shared().update(|s| s.read_terms = closed.is_ok());
//! });
//! ```
//!
//! [`browse`] keeps the user in the app: terms, a help article, a receipt. ferrotwin-links'
//! `open` hands a URL to whatever app the platform picks for it (the browser for a web page, the
//! dialer for `tel:`) and leaves the app. Sign-in is neither: an auth session, never a page shown
//! here.
//!
//! What the answer can say differs by platform:
//!
//! | | Android | iOS |
//! |---|---|---|
//! | Shown | `Ok(HandedOff)` as it opens (Custom Tabs report no closing) | — |
//! | Closed (Done, or swiped away) | — | `Ok(Closed)` |
//!
//! One browser at a time from here: a second [`browse`] while iOS's is up answers
//! [`WebError::Busy`]. Android's answers as it opens, so only calls made before it has (two in
//! one action) are busy; a double tap that lands twice opens two tabs, one over the other.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

pub mod view;
pub use view::{configure, go_back, load, on_event, post_message, release, reload, web_attached, web_event, WebContent, WebEvent, WebSettings};

uniffi::setup_scaffolding!();

/// How a page shown with [`browse`] ended, when it wasn't an error.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebClosed {
    /// The user closed the browser and is back in the app (iOS).
    Closed,
    /// The page opened, and the platform won't say when it's closed (Android).
    HandedOff,
}

/// Why a page wasn't shown.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum WebError {
    /// No platform installed (a host test without a fake), nothing to show the browser from (no
    /// activity or window in front), or no browser on the phone.
    Unavailable,
    /// Not an `https:` or `http:` URL with a host. iOS's browser shows nothing else.
    NotWeb,
    /// A browser from an earlier call is still up (iOS); it keeps its answer, and this one showed
    /// nothing.
    Busy,
    /// Anything else. The message is for the log.
    Failed { message: String },
}

impl fmt::Display for WebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WebError::Unavailable => f.write_str("no in-app browser here"),
            WebError::NotWeb => f.write_str("not an https: or http: URL"),
            WebError::Busy => f.write_str("an in-app browser is showing already"),
            WebError::Failed { message } => write!(f, "the in-app browser failed: {message}"),
        }
    }
}

impl std::error::Error for WebError {}

/// The native side: ferrotwin-web's Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait WebPlatform: Send + Sync {
    /// Shows `url` (an http or https URL, checked) in the in-app browser; the answer comes back
    /// through [`browse_finished`] or [`browse_failed`] with `id`, exactly once.
    fn browse(&self, id: u64, url: String);

    // The embedded view named `web`, on the main thread (the adapter posts there). Each is sent
    // only while the adapter has a view for the name (after [`web_attached`]).

    /// The view's settings (`allowed_hosts` filled in, `bridge_origins` normalized).
    fn configure(&self, web: String, settings: WebSettings);
    /// Shows `content` (URLs checked).
    fn load(&self, web: String, content: WebContent);
    fn reload(&self, web: String);
    /// Back in the view's history: false at its start. Called on the UI thread, answered there.
    fn go_back(&self, web: String) -> bool;
    /// To the page's `window.ferrotwin.onmessage`, its origin checked here first.
    fn post_message(&self, web: String, message: String);
    /// The view and its page go.
    fn release(&self, web: String);
}

fn platform() -> Option<Arc<dyn WebPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

type Answer = Box<dyn FnOnce(Result<WebClosed, WebError>) + Send>;

static PLATFORM: RwLock<Option<Arc<dyn WebPlatform>>> = RwLock::new(None);
/// The browser that's up: its id and its answer.
static SHOWING: Mutex<Option<(u64, Answer)>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_web_platform(platform: Arc<dyn WebPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Shows the page at `url` in the system's in-app browser. `answer` gets how it ended, on the UI
/// thread, outside any action, never before this returns, so it may update a screen: iOS answers
/// [`WebClosed::Closed`] when the user closes it, Android [`WebClosed::HandedOff`] as it opens.
///
/// Answered at once, without a browser: a URL that isn't `https:` or `http:` with a host
/// ([`WebError::NotWeb`]), no platform ([`WebError::Unavailable`]), or a browser up already
/// ([`WebError::Busy`]; that one keeps its answer).
pub fn browse(url: &str, answer: impl FnOnce(Result<WebClosed, WebError>) + Send + 'static) {
    let refuse = |error: WebError, answer: Answer| {
        log::warn!("ferrotwin-web: {error}");
        ferrotwin::task::on_main(move || answer(Err(error)));
    };
    let answer: Answer = Box::new(answer);
    let Some(url) = web_url(url) else {
        return refuse(WebError::NotWeb, answer);
    };
    let Some(platform) = platform() else {
        return refuse(WebError::Unavailable, answer);
    };
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    {
        let mut showing = SHOWING.lock().unwrap_or_else(PoisonError::into_inner);
        if showing.is_some() {
            drop(showing);
            return refuse(WebError::Busy, answer);
        }
        *showing = Some((id, answer));
    }
    platform.browse(id, url);
}

/// `url` trimmed, if it's `https://host…` or `http://host…` with nothing a URL can't hold (no
/// whitespace or control characters), with its scheme in lower case: Android matches a scheme
/// case by case, and iOS's browser refuses any but these two.
fn web_url(url: &str) -> Option<String> {
    let url = url.trim();
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "https" && scheme != "http" {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    // The host, after any user info and before any port: an IPv6 address in brackets, closed.
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let host = if host.starts_with('[') { host.find(']').map(|end| &host[..=end])? } else { host.split(':').next().unwrap_or("") };
    (!host.is_empty() && host != "[]" && !url.chars().any(|c| c.is_whitespace() || c.is_control())).then(|| format!("{scheme}://{rest}"))
}

/// The native adapter, when the browser with `id` closed (iOS) or opened (Android).
#[uniffi::export]
pub fn browse_finished(id: u64, closed: WebClosed) {
    answer(id, Ok(closed));
}

/// The native adapter, when the browser with `id` couldn't show.
#[uniffi::export]
pub fn browse_failed(id: u64, error: WebError) {
    answer(id, Err(error));
}

fn answer(id: u64, result: Result<WebClosed, WebError>) {
    let answer = {
        let mut showing = SHOWING.lock().unwrap_or_else(PoisonError::into_inner);
        match showing.take() {
            Some((showing_id, answer)) if showing_id == id => Some(answer),
            other => {
                *showing = other;
                None
            }
        }
    };
    match answer {
        Some(answer) => ferrotwin::task::on_main(move || answer(result)),
        None => log::warn!("ferrotwin-web: an answer for browser {id}, which isn't showing: {result:?}"),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The platform is global: one test at a time (the view's tests too).
    pub(crate) static SERIAL: Mutex<()> = Mutex::new(());

    /// A phone whose browser stays up until the test answers, as a person reading does.
    #[derive(Default)]
    struct Phone {
        shown: Mutex<Vec<(u64, String)>>,
    }

    impl WebPlatform for Phone {
        fn browse(&self, id: u64, url: String) {
            self.shown.lock().unwrap().push((id, url));
        }
        fn configure(&self, _: String, _: WebSettings) {}
        fn load(&self, _: String, _: WebContent) {}
        fn reload(&self, _: String) {}
        fn go_back(&self, _: String) -> bool {
            false
        }
        fn post_message(&self, _: String, _: String) {}
        fn release(&self, _: String) {}
    }

    fn phone() -> Arc<Phone> {
        let phone = Arc::new(Phone::default());
        install_web_platform(phone.clone());
        // A browser an earlier test left up.
        SHOWING.lock().unwrap_or_else(PoisonError::into_inner).take();
        phone
    }

    type Got = Arc<Mutex<Vec<Result<WebClosed, WebError>>>>;

    fn ask(url: &str) -> Got {
        let got: Got = Arc::default();
        let seen = got.clone();
        browse(url, move |r| seen.lock().unwrap().push(r));
        got
    }

    #[test]
    fn a_page_is_shown_and_the_answer_waits_for_the_ui_thread() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        let got = ask("  https://example.com/terms?lang=en#top ");
        let (id, url) = phone.shown.lock().unwrap()[0].clone();
        assert_eq!(url, "https://example.com/terms?lang=en#top", "trimmed");

        // The adapter answers from another thread, as both do.
        std::thread::spawn(move || browse_finished(id, WebClosed::Closed)).join().unwrap();
        assert!(got.lock().unwrap().is_empty(), "the answer waits for the UI thread");
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Ok(WebClosed::Closed)]);
    }

    #[test]
    fn only_web_urls_are_shown() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        for url in [
            "",
            "example.com",
            "ftp://example.com",
            "file:///etc/hosts",
            "javascript:alert(1)",
            "mailto:a@example.com",
            "https://",
            "https:///path",
            "https://user@/path",
            "https://:443/",
            "https://[]/",
            "https://exa mple.com",
            "https://example.com/\npath",
            "intent://example.com#Intent;end",
            "https://[::1/x",
        ] {
            let got = ask(url);
            assert!(got.lock().unwrap().is_empty(), "{url:?}: the refusal waits for the action to end too");
            ferrotwin::task::settle();
            assert_eq!(*got.lock().unwrap(), [Err(WebError::NotWeb)], "{url:?}");
        }
        assert!(phone.shown.lock().unwrap().is_empty());

        for (url, shown) in [
            ("https://example.com", "https://example.com"),
            ("HTTP://example.com:8080/a", "http://example.com:8080/a"),
            ("https://user:pw@example.com/", "https://user:pw@example.com/"),
            ("https://[::1]:8443/x", "https://[::1]:8443/x"),
            ("http://10.0.2.2/", "http://10.0.2.2/"),
        ] {
            let got = ask(url);
            let (id, given) = phone.shown.lock().unwrap().last().unwrap().clone();
            assert_eq!(given, shown, "the scheme in lower case");
            browse_finished(id, WebClosed::HandedOff);
            ferrotwin::task::settle();
            assert_eq!(*got.lock().unwrap(), [Ok(WebClosed::HandedOff)], "{url}");
        }
    }

    /// A double tap on a link: one browser; the second answers Busy at once, and the first gets
    /// how its browser ended.
    #[test]
    fn a_second_browse_while_one_is_up_is_busy() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        let first = ask("https://example.com/1");
        let second = ask("https://example.com/2");
        assert_eq!(phone.shown.lock().unwrap().len(), 1, "one browser");
        ferrotwin::task::settle();
        assert_eq!(*second.lock().unwrap(), [Err(WebError::Busy)]);
        assert!(first.lock().unwrap().is_empty(), "the browser that's up keeps its answer");

        // An answer for a browser that isn't the one up is dropped, and doesn't free the slot.
        let id = phone.shown.lock().unwrap()[0].0;
        browse_finished(id + 100, WebClosed::Closed);
        browse_failed(id, WebError::Unavailable);
        browse_finished(id, WebClosed::Closed);
        ferrotwin::task::settle();
        assert_eq!(*first.lock().unwrap(), [Err(WebError::Unavailable)], "answered once");

        let third = ask("https://example.com/3");
        assert_eq!(phone.shown.lock().unwrap().len(), 2, "free again");
        browse_finished(phone.shown.lock().unwrap()[1].0, WebClosed::Closed);
        ferrotwin::task::settle();
        assert_eq!(*third.lock().unwrap(), [Ok(WebClosed::Closed)]);
    }

    #[test]
    fn no_platform_answers_unavailable() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        PLATFORM.write().unwrap_or_else(PoisonError::into_inner).take();
        let got = ask("https://example.com");
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Err(WebError::Unavailable)]);
    }
}
