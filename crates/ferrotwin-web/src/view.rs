//! An embedded web view: `Native("TwinWebView", web: "article", height: 480)` in a screen's view,
//! and this module's functions, keyed by that name, for everything else (the controller pattern).
//! The settings and the content are kept here per name, so `configure` and `load` may come before
//! the view exists (from the app's `start` or a screen's `on_enter`); the adapter asks for them
//! when it makes the platform's view ([`web_attached`]), and keeps that view until [`release`], so a
//! rotation doesn't load the page again.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use crate::{platform, web_url, WebError};

/// How an embedded view behaves. Set with [`configure`]; [`WebSettings::default`] is JavaScript
/// on, no bridge, and only the first page's host.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct WebSettings {
    /// JavaScript on (most pages need it).
    pub javascript: bool,
    /// Origins (`https://example.com`, scheme, host and any port) whose pages, in the view's main
    /// frame, get the bridge: `window.ferrotwin`. Empty: no bridge.
    pub bridge_origins: Vec<String>,
    /// Hosts the view may go to; a link to any other (or another scheme) is handed to the system,
    /// the browser for a web page ([`WebEvent::LeftForBrowser`]). Empty: the loaded page's host.
    pub allowed_hosts: Vec<String>,
}

impl Default for WebSettings {
    fn default() -> Self {
        WebSettings { javascript: true, bridge_origins: Vec::new(), allowed_hosts: Vec::new() }
    }
}

/// What an embedded view shows.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum WebContent {
    /// A page from the web: an `https:` or `http:` URL.
    Url { url: String },
    /// HTML the app has, running as if it came from `base_url` (an `https:` or `http:` URL): its
    /// relative links, its origin for the bridge. Nothing is fetched for it.
    Html { html: String, base_url: String },
}

/// What happened in an embedded view, for its [`on_event`] handler.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum WebEvent {
    /// A page started loading in the main frame.
    Started { url: String },
    Finished { url: String, title: Option<String> },
    Failed { url: String, message: String },
    /// The page (main frame, an origin in `bridge_origins`) called `window.ferrotwin.postMessage`.
    Message { origin: String, message: String },
    /// A link the view didn't follow (not an allowed host, or not a web page), handed to the system.
    LeftForBrowser { url: String },
}

type Handler = Arc<dyn Fn(WebEvent) + Send + Sync>;

/// One embedded view, by name.
#[derive(Default)]
struct View {
    settings: WebSettings,
    content: Option<WebContent>,
    /// The platform has a view for it.
    attached: bool,
    /// The page in it: its URL once started, and whether it has finished loading.
    url: Option<String>,
    finished: bool,
    /// Messages for the page that came before it finished loading.
    waiting: Vec<String>,
    handler: Option<Handler>,
}

static VIEWS: Mutex<Option<HashMap<String, View>>> = Mutex::new(None);

fn with<R>(web: &str, f: impl FnOnce(&mut View) -> R) -> R {
    let mut views = VIEWS.lock().unwrap_or_else(PoisonError::into_inner);
    f(views.get_or_insert_with(HashMap::new).entry(web.to_owned()).or_default())
}

/// The view's settings, as the platform gets them: origins written one way (an entry that isn't
/// one dropped, and logged), and the content's host always among the allowed hosts.
fn effective(view: &View) -> WebSettings {
    let mut settings = view.settings.clone();
    settings.bridge_origins = settings
        .bridge_origins
        .iter()
        .filter_map(|o| {
            let normal = origin(o);
            if normal.is_none() {
                log::warn!("ferrotwin-web: {o:?} isn't an origin (https://host or https://host:port): no bridge for it");
            }
            normal
        })
        .collect();
    settings.allowed_hosts = settings.allowed_hosts.iter().map(|h| h.trim().to_ascii_lowercase()).filter(|h| !h.is_empty()).collect();
    let url = match &view.content {
        Some(WebContent::Url { url }) => Some(url.as_str()),
        Some(WebContent::Html { base_url, .. }) => Some(base_url.as_str()),
        None => None,
    };
    if let Some(content) = url.and_then(host)
        && !settings.allowed_hosts.contains(&content)
    {
        settings.allowed_hosts.push(content);
    }
    settings
}

/// A URL a view may load: a web URL whose host is a name (letters, digits, `-`, `.`; an
/// internationalized one in its `xn--` form) or an address, so it can be allowed and bridged.
fn page_url(url: &str) -> Result<String, WebError> {
    let url = web_url(url).ok_or(WebError::NotWeb)?;
    host(&url).map(|_| url).ok_or(WebError::NotWeb)
}

/// The most messages kept for a page that hasn't loaded.
const MAX_WAITING: usize = 64;

/// The page finished loading (or stopped, failing): what waited for it, if its origin is one the
/// bridge may talk to, else nothing (and the rest dropped, logged).
fn page_done(web: &str, view: &mut View, url: &str) -> Vec<String> {
    view.url = Some(url.to_owned());
    view.finished = true;
    let allowed = effective(view).bridge_origins;
    let waiting = std::mem::take(&mut view.waiting);
    if origin(url).is_some_and(|o| allowed.contains(&o)) {
        waiting
    } else {
        if !waiting.is_empty() {
            log::warn!("ferrotwin-web: {} messages for {web} dropped: {url} isn't one of its bridge_origins", waiting.len());
        }
        Vec::new()
    }
}

/// How the view named `web` behaves, from now on; the page it shows keeps its JavaScript setting
/// until it loads again.
pub fn configure(web: &str, settings: WebSettings) {
    let send = with(web, |view| {
        view.settings = settings;
        view.attached.then(|| effective(view))
    });
    if let (Some(settings), Some(platform)) = (send, platform()) {
        platform.configure(web.to_owned(), settings);
    }
}

/// Shows `content` in the view named `web`, now if it's on screen, else when it appears.
/// [`WebError::NotWeb`] for a URL (or base URL) that isn't `https:` or `http:` with a host.
pub fn load(web: &str, content: WebContent) -> Result<(), WebError> {
    let content = match content {
        WebContent::Url { url } => WebContent::Url { url: page_url(&url)? },
        WebContent::Html { html, base_url } => WebContent::Html { html, base_url: page_url(&base_url)? },
    };
    let send = with(web, |view| {
        view.content = Some(content.clone());
        // A new page: a message from now on is for it, once it has loaded.
        view.url = None;
        view.finished = false;
        view.attached.then(|| effective(view))
    });
    if let (Some(settings), Some(platform)) = (send, platform()) {
        platform.configure(web.to_owned(), settings);
        platform.load(web.to_owned(), content);
    }
    Ok(())
}

pub fn reload(web: &str) {
    let attached = with(web, |view| {
        view.finished = false;
        view.attached
    });
    if attached && let Some(platform) = platform() {
        platform.reload(web.to_owned());
    }
}

/// Back within the view's history: false at its start, or with no view (a screen's `on_back`
/// goes back itself then). On the UI thread.
pub fn go_back(web: &str) -> bool {
    with(web, |view| view.attached) && platform().is_some_and(|platform| platform.go_back(web.to_owned()))
}

/// Sends `message` to the page's `window.ferrotwin.onmessage`, if its origin is in
/// `bridge_origins`; false (and logged) if not. A message for a page still loading waits for it
/// to finish.
pub fn post_message(web: &str, message: &str) -> bool {
    enum Then {
        Send,
        Wait,
        Refuse(String),
    }
    let then = with(web, |view| {
        let page = view.url.clone().or_else(|| match &view.content {
            Some(WebContent::Url { url }) => Some(url.clone()),
            Some(WebContent::Html { base_url, .. }) => Some(base_url.clone()),
            None => None,
        });
        let allowed = effective(view).bridge_origins;
        match page.as_deref().and_then(origin) {
            Some(o) if allowed.contains(&o) => {
                if view.attached && view.finished {
                    Then::Send
                } else if view.waiting.len() < MAX_WAITING {
                    view.waiting.push(message.to_owned());
                    Then::Wait
                } else {
                    Then::Refuse(format!("{o}, still loading with {MAX_WAITING} messages waiting,"))
                }
            }
            o => Then::Refuse(o.unwrap_or_else(|| "no page".into())),
        }
    });
    match then {
        Then::Send => {
            if let Some(platform) = platform() {
                platform.post_message(web.to_owned(), message.to_owned());
            }
            true
        }
        Then::Wait => true,
        Then::Refuse(o) => {
            log::warn!("ferrotwin-web: a message for {web} dropped: {o} isn't one of its bridge_origins");
            false
        }
    }
}

/// Events for the view named `web`, on the UI thread, outside any action; replaces an earlier
/// handler for the name.
pub fn on_event(web: &str, handler: impl Fn(WebEvent) + Send + Sync + 'static) {
    with(web, |view| view.handler = Some(Arc::new(handler)));
}

/// Drops the platform's view for `web` and the page in it (the screen's `on_exit`): the next one
/// starts from what `load` gives it. The settings and the handler stay.
pub fn release(web: &str) {
    let attached = with(web, |view| {
        view.content = None;
        view.url = None;
        view.finished = false;
        view.waiting.clear();
        std::mem::replace(&mut view.attached, false)
    });
    if attached && let Some(platform) = platform() {
        platform.release(web.to_owned());
    }
}

/// The adapter made the platform's view for `web`: it gets the settings and the content now.
#[uniffi::export]
pub fn web_attached(web: String) {
    let send = with(&web, |view| {
        view.attached = true;
        view.url = None;
        view.finished = false;
        (effective(view), view.content.clone())
    });
    if let Some(platform) = platform() {
        platform.configure(web.clone(), send.0);
        if let Some(content) = send.1 {
            platform.load(web, content);
        }
    }
}

/// The adapter, for each event in the view named `web` (any thread).
#[uniffi::export]
pub fn web_event(web: String, event: WebEvent) {
    let (handler, flush) = with(&web, |view| {
        let mut flush = Vec::new();
        match &event {
            WebEvent::Started { url } => {
                view.url = Some(url.clone());
                view.finished = false;
            }
            WebEvent::Finished { url, .. } => flush = page_done(&web, view, url),
            // The page showing stopped loading: done, as far as it goes. (A page that failed
            // before it showed, the one before it still there, changes nothing.)
            // (Its URL as Started gave it: Failed's may be written differently.)
            WebEvent::Failed { .. } if !view.finished && view.url.is_some() => {
                let url = view.url.clone().unwrap_or_default();
                flush = page_done(&web, view, &url);
            }
            _ => {}
        }
        (view.handler.clone(), flush)
    });
    if !flush.is_empty()
        && let Some(platform) = platform()
    {
        for message in flush {
            platform.post_message(web.clone(), message);
        }
    }
    match handler {
        Some(handler) => ferrotwin::task::on_main(move || handler(event)),
        None => log::debug!("ferrotwin-web: {web}: {event:?} (no handler)"),
    }
}

/// `scheme://host[:port]` of an `https:` or `http:` URL, in lower case; the default port left out.
pub(crate) fn origin(url: &str) -> Option<String> {
    let url = web_url(url)?;
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let hostport = authority.rsplit_once('@').map_or(authority, |(_, h)| h).to_ascii_lowercase();
    // A host name or an address, and a port of digits: no wildcard, which one platform would
    // read as a pattern and the other as text.
    let (host, port) = match hostport.strip_prefix('[') {
        Some(v6) => {
            let (address, after) = v6.split_once(']')?;
            (!address.is_empty() && address.chars().all(|c| c.is_ascii_hexdigit() || c == ':' || c == '.')).then_some(())?;
            (hostport[..address.len() + 2].to_owned(), after.strip_prefix(':'))
        }
        None => {
            let (host, port) = hostport.split_once(':').map_or((hostport.as_str(), None), |(h, p)| (h, Some(p)));
            (host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')).then_some(())?;
            (host.to_owned(), port)
        }
    };
    if let Some(port) = port {
        (!port.is_empty() && port.chars().all(|c| c.is_ascii_digit())).then_some(())?;
    }
    let hostport = match port {
        Some(p) if !((scheme == "https" && p == "443") || (scheme == "http" && p == "80")) => format!("{host}:{p}"),
        _ => host,
    };
    Some(format!("{scheme}://{hostport}"))
}

/// The host of an `https:` or `http:` URL, in lower case, without the port.
pub(crate) fn host(url: &str) -> Option<String> {
    let origin = origin(url)?;
    let hostport = origin.split_once("://")?.1;
    let host = if hostport.starts_with('[') { &hostport[..=hostport.find(']')?] } else { hostport.split(':').next()? };
    Some(host.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::SERIAL;
    use crate::{install_web_platform, WebPlatform};

    /// What the phone was asked, in order.
    #[derive(Debug, Clone, PartialEq)]
    enum Call {
        Configure(String, WebSettings),
        Load(String, WebContent),
        Reload(String),
        Back(String),
        Post(String, String),
        Release(String),
    }

    #[derive(Default)]
    struct Phone {
        calls: Mutex<Vec<Call>>,
        can_go_back: Mutex<bool>,
    }

    impl Phone {
        fn take(&self) -> Vec<Call> {
            std::mem::take(&mut *self.calls.lock().unwrap())
        }
    }

    impl WebPlatform for Phone {
        fn browse(&self, _: u64, _: String) {}
        fn configure(&self, web: String, settings: WebSettings) {
            self.calls.lock().unwrap().push(Call::Configure(web, settings));
        }
        fn load(&self, web: String, content: WebContent) {
            self.calls.lock().unwrap().push(Call::Load(web, content));
        }
        fn reload(&self, web: String) {
            self.calls.lock().unwrap().push(Call::Reload(web));
        }
        fn go_back(&self, web: String) -> bool {
            self.calls.lock().unwrap().push(Call::Back(web));
            *self.can_go_back.lock().unwrap()
        }
        fn post_message(&self, web: String, message: String) {
            self.calls.lock().unwrap().push(Call::Post(web, message));
        }
        fn release(&self, web: String) {
            self.calls.lock().unwrap().push(Call::Release(web));
        }
    }

    fn phone() -> Arc<Phone> {
        let phone = Arc::new(Phone::default());
        install_web_platform(phone.clone());
        VIEWS.lock().unwrap_or_else(PoisonError::into_inner).take();
        phone
    }

    fn page() -> WebContent {
        WebContent::Html { html: "<p>hi</p>".into(), base_url: "https://Example.invalid/app/".into() }
    }

    fn bridged() -> WebSettings {
        WebSettings { bridge_origins: vec!["https://example.invalid/".into()], ..WebSettings::default() }
    }

    /// The controller pattern: configure and load before the view exists, applied when it appears.
    #[test]
    fn settings_and_content_wait_for_the_view() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        configure("article", bridged());
        assert_eq!(load("article", page()), Ok(()));
        reload("article");
        assert!(!go_back("article"), "no view, no history");
        assert!(phone.take().is_empty(), "nothing before the view exists");

        web_attached("article".into());
        let settings = WebSettings {
            javascript: true,
            bridge_origins: vec!["https://example.invalid".into()],
            allowed_hosts: vec!["example.invalid".into()],
        };
        let content = WebContent::Html { html: "<p>hi</p>".into(), base_url: "https://Example.invalid/app/".into() };
        assert_eq!(phone.take(), [Call::Configure("article".into(), settings.clone()), Call::Load("article".into(), content)]);

        // Once it's there, each goes through as it comes.
        reload("article");
        *phone.can_go_back.lock().unwrap() = true;
        assert!(go_back("article"));
        configure("article", WebSettings { javascript: false, allowed_hosts: vec![" Docs.Example.com ".into()], ..bridged() });
        assert_eq!(
            phone.take(),
            [
                Call::Reload("article".into()),
                Call::Back("article".into()),
                // The content's host stays allowed: what load asks for always loads.
                Call::Configure("article".into(), WebSettings { javascript: false, allowed_hosts: vec!["docs.example.com".into(), "example.invalid".into()], ..settings }),
            ]
        );
        // Another name is another view.
        assert_eq!(load("other", WebContent::Url { url: "https://example.com".into() }), Ok(()));
        assert!(phone.take().is_empty());
    }

    #[test]
    fn only_web_urls_load() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        web_attached("v".into());
        phone.take();
        for content in [
            WebContent::Url { url: "file:///etc/hosts".into() },
            WebContent::Url { url: "javascript:alert(1)".into() },
            WebContent::Html { html: String::new(), base_url: "about:blank".into() },
            WebContent::Url { url: "https://my_svc.internal/".into() },
            WebContent::Url { url: "https://bücher.example/".into() },
        ] {
            assert_eq!(load("v", content.clone()), Err(WebError::NotWeb), "{content:?}");
        }
        assert!(phone.take().is_empty());
        assert_eq!(load("v", WebContent::Url { url: " HTTPS://example.com/a ".into() }), Ok(()));
        assert_eq!(phone.take()[1], Call::Load("v".into(), WebContent::Url { url: "https://example.com/a".into() }));
    }

    /// Events reach the name's own handler, on the UI thread; a message for the page waits for it
    /// to finish, and goes only to an origin the bridge lists.
    #[test]
    fn events_and_messages_go_to_their_view() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        let seen: Arc<Mutex<Vec<(String, WebEvent)>>> = Arc::default();
        for name in ["a", "b"] {
            let seen = seen.clone();
            on_event(name, move |e| seen.lock().unwrap().push((name.to_owned(), e)));
        }
        configure("a", bridged());
        load("a", page()).unwrap();
        web_attached("a".into());
        phone.take();

        assert!(post_message("a", "early"), "waits for the page");
        std::thread::spawn(|| web_event("a".into(), WebEvent::Started { url: "https://example.invalid/app/".into() })).join().unwrap();
        assert!(seen.lock().unwrap().is_empty(), "the handler waits for the UI thread");
        ferrotwin::task::settle();
        assert!(phone.take().is_empty(), "not before it finishes");
        web_event("a".into(), WebEvent::Finished { url: "https://example.invalid/app/".into(), title: Some("Hi".into()) });
        assert_eq!(phone.take(), [Call::Post("a".into(), "early".into())]);
        assert!(post_message("a", "now"));
        assert_eq!(phone.take(), [Call::Post("a".into(), "now".into())]);
        web_event("b".into(), WebEvent::Message { origin: "https://example.invalid".into(), message: "ping".into() });
        ferrotwin::task::settle();
        let names: Vec<_> = seen.lock().unwrap().iter().map(|(n, e)| (n.clone(), std::mem::discriminant(e))).collect();
        assert_eq!(names.len(), 3);
        assert_eq!(seen.lock().unwrap()[2], ("b".into(), WebEvent::Message { origin: "https://example.invalid".into(), message: "ping".into() }));

        // The page went elsewhere: messages stop there, and what waited is dropped.
        web_event("a".into(), WebEvent::Started { url: "https://other.example/".into() });
        assert!(!post_message("a", "secret"), "not a bridge origin");
        web_event("a".into(), WebEvent::Started { url: "https://example.invalid/2".into() });
        assert!(post_message("a", "waits"));
        web_event("a".into(), WebEvent::Finished { url: "https://other.example/".into(), title: None });
        assert!(phone.take().is_empty(), "the page that finished isn't one the bridge talks to");
        ferrotwin::task::settle();

        // No bridge origins: no messages at all.
        configure("c", WebSettings::default());
        load("c", page()).unwrap();
        assert!(!post_message("c", "x"));
    }

    /// After load or reload a message is for the new page, once it has loaded; a page that
    /// stops loading, failing, gets what waited (it's done, as far as it goes), and a page that
    /// failed before it showed changes nothing.
    #[test]
    fn a_new_page_and_a_failed_load() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        configure("a", bridged());
        load("a", page()).unwrap();
        web_attached("a".into());
        let url = "https://example.invalid/app/";
        web_event("a".into(), WebEvent::Started { url: url.into() });
        web_event("a".into(), WebEvent::Finished { url: url.into(), title: None });
        phone.take();

        load("a", page()).unwrap();
        assert!(post_message("a", "for the new page"));
        reload("a");
        assert!(post_message("a", "after the reload"));
        assert!(phone.take().iter().all(|call| !matches!(call, Call::Post(..))), "the old page gets neither");
        web_event("a".into(), WebEvent::Started { url: url.into() });
        web_event("a".into(), WebEvent::Failed { url: url.into(), message: "offline".into() });
        assert_eq!(phone.take(), [Call::Post("a".into(), "for the new page".into()), Call::Post("a".into(), "after the reload".into())]);

        // A link that failed before its page showed: the page before it is still there, done.
        web_event("a".into(), WebEvent::Failed { url: "https://example.invalid/b".into(), message: "offline".into() });
        assert!(post_message("a", "still here"));
        assert_eq!(phone.take(), [Call::Post("a".into(), "still here".into())]);
        ferrotwin::task::settle();
    }

    #[test]
    fn release_drops_the_page_and_a_new_view_starts_from_load() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        load("v", page()).unwrap();
        web_attached("v".into());
        phone.take();
        release("v");
        release("v");
        assert_eq!(phone.take(), [Call::Release("v".into())], "once");
        web_attached("v".into());
        assert!(matches!(phone.take()[..], [Call::Configure(..)]), "no page until load");
        load("v", page()).unwrap();
        assert!(matches!(phone.take()[..], [Call::Configure(..), Call::Load(..)]));
    }

    #[test]
    fn origins_and_hosts() {
        assert_eq!(origin("HTTPS://Example.com:443/a?b#c").as_deref(), Some("https://example.com"));
        assert_eq!(origin("http://example.com:80").as_deref(), Some("http://example.com"));
        assert_eq!(origin("https://u:p@example.com:8443/").as_deref(), Some("https://example.com:8443"));
        assert_eq!(origin("https://[::1]:8443/").as_deref(), Some("https://[::1]:8443"));
        assert_eq!(origin("file:///x"), None);
        assert_eq!(origin("https://*.example.com"), None);
        assert_eq!(origin("https://example.com:abc"), None);
        assert_eq!(origin("https://example.com:"), None);
        assert_eq!(host("https://Example.com:8443/a").as_deref(), Some("example.com"));
        assert_eq!(host("https://[::1]:8443/").as_deref(), Some("[::1]"));
    }
}
