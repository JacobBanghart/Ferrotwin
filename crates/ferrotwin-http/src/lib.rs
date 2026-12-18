//! HTTP from Rust, through one of two clients behind the same calls:
//!
//! - [`Backend::Platform`], the default on the phone: its own client (HttpURLConnection on
//!   Android, URLSession on iOS) through the adapter, with the system's proxy, trust and
//!   cleartext rules. Every body crosses UniFFI as bytes (about 10 ms a megabyte).
//! - [`Backend::Rust`] (the `rust` feature), the default where no adapter is installed: ureq
//!   with rustls, in the app's library. The same code on both phones and on the host; Mozilla's
//!   roots, or with `platform-verifier` the phone's.
//!
//! ```ignore
//! ferrotwin_http::get("https://jsonplaceholder.typicode.com/posts", |result| match result {
//!     Ok(response) if response.ok() => FeedModel::shared().update(|feed| feed.show(&response.body)),
//!     Ok(response) => …, // a 404 is a response, not an error
//!     Err(error) => …,
//! });
//! ```
//!
//! The answer comes on a background thread (the Rust client's, the adapter's pool or URLSession's),
//! never the UI thread: update a screen with `…Model::shared().update`. When ferrotwin::task lands,
//! an `async fn fetch(request) -> Result<Response, HttpError>` wraps [`send`] with a oneshot.
//!
//! [`stream`] reads a response as it arrives (server-sent events, a model's reply): the head, then
//! each piece of the body, in order, on a thread of the stream's own. The Rust client streams; so
//! does Android's adapter. A platform without a streaming adapter (iOS for now) answers the whole
//! body as one piece.
//!
//! Certificate pins are platform config (ferrotwin.toml `[[http.pins]]`; see [`pins`]), and both
//! clients enforce them: a chain without a pinned key fails with [`HttpError::Pinning`], and so
//! does the Rust client's http: to a pinned host, which never leaves the phone.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock, mpsc};

pub mod pins;
#[cfg(feature = "rust")]
mod rust;

pub use pins::{PinScope, PinSet, install_http_pins};

uniffi::setup_scaffolding!();

/// A header, as sent or received. Names are compared without case.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Header {
    pub name: String,
    pub value: String,
}

/// What to ask a server.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Request {
    /// "GET", "POST", …
    pub method: String,
    pub url: String,
    pub headers: Vec<Header>,
    /// Empty for none.
    pub body: Vec<u8>,
    /// For the whole exchange, connect to last byte; 0 for the client's default.
    pub timeout_ms: u32,
}

impl Request {
    /// A GET of `url`, with a 30 s timeout.
    pub fn get(url: &str) -> Request {
        Request { method: "GET".into(), url: url.into(), headers: Vec::new(), body: Vec::new(), timeout_ms: 30_000 }
    }

    /// A POST of `body` to `url`, as `content_type`.
    pub fn post(url: &str, content_type: &str, body: Vec<u8>) -> Request {
        Request { method: "POST".into(), body, ..Request::get(url) }.header("Content-Type", content_type)
    }

    pub fn header(mut self, name: &str, value: &str) -> Request {
        self.headers.push(Header { name: name.into(), value: value.into() });
        self
    }
}

/// What the server answered, whatever the status: a 404 is a response, not an error.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<Header>,
    /// Decompressed (both clients undo gzip).
    pub body: Vec<u8>,
}

impl Response {
    /// A 2xx status.
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The first header called `name`, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|h| h.name.eq_ignore_ascii_case(name)).map(|h| h.value.as_str())
    }

    /// The body as text (UTF-8, invalid bytes replaced).
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Why there's no response. Both clients' errors map onto these.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum HttpError {
    /// No network, the name didn't resolve, or the server refused the connection.
    Unreachable { message: String },
    /// The request's `timeout_ms` passed.
    Timeout,
    /// The server's certificate wasn't trusted, or the handshake failed.
    Tls { message: String },
    /// The certificate was trusted, but none of the keys in its chain is one the host is pinned
    /// to (ferrotwin.toml `[[http.pins]]`): a server that changed its keys, or someone in between.
    /// Or the request was http: to a pinned host, and wasn't sent.
    Pinning { message: String },
    /// The platform refused the request: cleartext http: to a host it isn't allowed for (Android's
    /// network security config, iOS's App Transport Security). The Rust client's answer to a
    /// redirect from https: to http:.
    NotPermitted { message: String },
    /// A URL that isn't one, or anything else.
    Other { message: String },
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpError::Unreachable { message } => write!(f, "unreachable: {message}"),
            HttpError::Timeout => write!(f, "timed out"),
            HttpError::Tls { message } => write!(f, "TLS: {message}"),
            HttpError::Pinning { message } => write!(f, "certificate pinning: {message}"),
            HttpError::NotPermitted { message } => write!(f, "not permitted: {message}"),
            HttpError::Other { message } => write!(f, "{message}"),
        }
    }
}

/// Which client sends requests.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// ureq + rustls in the app's library (the `rust` feature).
    Rust,
    /// The adapter: HttpURLConnection on Android, URLSession on iOS (and a fake in tests).
    Platform,
}

/// The native side: ferrotwin-http's Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait HttpPlatform: Send + Sync {
    /// Starts `request` and returns; answers exactly once through `answer`, from any thread.
    fn send(&self, request: Request, answer: Arc<HttpAnswer>);
}

type Answer = Box<dyn FnOnce(Result<Response, HttpError>) + Send>;

/// Where a platform request's answer goes: the adapter calls [`HttpAnswer::respond`] or
/// [`HttpAnswer::fail`] once; later calls do nothing.
#[derive(uniffi::Object)]
pub struct HttpAnswer(Mutex<Option<Answer>>);

#[uniffi::export]
impl HttpAnswer {
    pub fn respond(&self, response: Response) {
        self.finish(Ok(response));
    }

    pub fn fail(&self, error: HttpError) {
        self.finish(Err(error));
    }
}

impl HttpAnswer {
    fn new(answer: Answer) -> Arc<HttpAnswer> {
        Arc::new(HttpAnswer(Mutex::new(Some(answer))))
    }

    fn finish(&self, result: Result<Response, HttpError>) {
        let answer = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(answer) = answer {
            later(answer, result);
        }
    }
}

impl Drop for HttpAnswer {
    /// An adapter that dropped the request without answering: the caller still hears.
    fn drop(&mut self) {
        if let Some(answer) = self.0.get_mut().unwrap_or_else(PoisonError::into_inner).take() {
            later(answer, Err(HttpError::Other { message: "the platform dropped the request".into() }));
        }
    }
}

thread_local! {
    /// Set while this thread is inside [`send_with`].
    static SENDING: Cell<bool> = const { Cell::new(false) };
}

/// Runs `answer` now, or on a thread of its own if this thread is still inside [`send_with`]: a
/// screen's action that sends holds its state, and the answer usually updates that screen.
fn later(answer: Answer, result: Result<Response, HttpError>) {
    if !SENDING.get() {
        return answer(result);
    }
    if let Err(e) = std::thread::Builder::new().name("ferrotwin-http".into()).spawn(move || answer(result)) {
        log::error!("ferrotwin-http: no thread for an answer: {e}");
    }
}

static PLATFORM: RwLock<Option<Arc<dyn HttpPlatform>>> = RwLock::new(None);
/// The app's choice, if it made one.
static BACKEND: RwLock<Option<Backend>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_http_platform(platform: Arc<dyn HttpPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Which client [`send`] and [`get`] use from now on, instead of the default (see [`backend`]).
pub fn set_backend(backend: Backend) {
    *BACKEND.write().unwrap_or_else(PoisonError::into_inner) = Some(backend);
}

/// The client [`send`] and [`get`] use: the app's choice; otherwise the platform's where one is
/// installed (on the phone), and the Rust client where none is (tests, tools on the host).
pub fn backend() -> Backend {
    if let Some(chosen) = *BACKEND.read().unwrap_or_else(PoisonError::into_inner) {
        return chosen;
    }
    let installed = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).is_some();
    if installed || cfg!(not(feature = "rust")) { Backend::Platform } else { Backend::Rust }
}

/// GETs `url`; `answer` gets the response or why there's none, on a background thread.
pub fn get(url: &str, answer: impl FnOnce(Result<Response, HttpError>) + Send + 'static) {
    send(Request::get(url), answer);
}

/// Sends `request` with the current [`backend`]; `answer` gets the response or why there's
/// none, on a background thread.
pub fn send(request: Request, answer: impl FnOnce(Result<Response, HttpError>) + Send + 'static) {
    send_with(backend(), request, answer);
}

/// Sends `request` with `backend`, whatever the current one is. `answer` never runs before this
/// returns, so an action can send and its answer update the same screen.
pub fn send_with(backend: Backend, request: Request, answer: impl FnOnce(Result<Response, HttpError>) + Send + 'static) {
    let url = request.url.clone();
    let answer: Answer = Box::new(move |result| {
        // Worth a line in the log whichever client saw it: it's either a server whose keys
        // changed under a shipped app, or an attack.
        if let Err(HttpError::Pinning { message }) = &result {
            log::error!("ferrotwin-http: {url}: certificate pinning failed with the {backend:?} client: {message}");
        }
        answer(result)
    });
    let outer = SENDING.replace(true);
    match backend {
        #[cfg(feature = "rust")]
        Backend::Rust => rust::send(request, answer),
        #[cfg(not(feature = "rust"))]
        Backend::Rust => later(answer, Err(HttpError::Other { message: "ferrotwin-http was built without the `rust` feature".into() })),
        Backend::Platform => {
            let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
            match platform {
                Some(platform) => platform.send(request, HttpAnswer::new(answer)),
                None => {
                    log::warn!("ferrotwin-http: no platform installed; not sending {}", request.url);
                    later(answer, Err(HttpError::Other { message: "no HTTP platform installed".into() }))
                }
            }
        }
    }
    SENDING.set(outer);
}

/// One piece of a streamed response, in order: the head once, the body's chunks as they arrive,
/// then `End`, or `Failed` at any point (a failure before the head means there's no response).
#[derive(Clone, Debug, PartialEq)]
pub enum StreamEvent {
    Head { status: u16, headers: Vec<Header> },
    Chunk(Vec<u8>),
    End,
    Failed(HttpError),
}

/// The native side's streaming client, beside [`HttpPlatform`]: Android's adapter implements it
/// and installs it with [`install_http_stream_platform`].
#[uniffi::export(with_foreign)]
pub trait HttpStreamPlatform: Send + Sync {
    /// Starts `request` and returns. Calls `sink.head` once, then `sink.chunk` as the body
    /// arrives, then `sink.end`, or `sink.fail` at any point, from any one thread. A `chunk` that
    /// answers false means nobody reads any more: stop and close the connection.
    fn stream(&self, request: Request, sink: Arc<HttpSink>);
}

/// Where a stream's pieces go (see [`HttpStreamPlatform::stream`]). After `end` or `fail`, or
/// once the reader is gone, every call does nothing and `chunk` answers false.
#[derive(uniffi::Object)]
pub struct HttpSink {
    events: Mutex<Option<mpsc::Sender<StreamEvent>>>,
    /// The reader still wants the body.
    reading: Arc<AtomicBool>,
}

#[uniffi::export]
impl HttpSink {
    pub fn head(&self, status: u16, headers: Vec<Header>) {
        self.put(StreamEvent::Head { status, headers });
    }

    /// One piece of the body; false when the reader stopped, so the adapter can too.
    pub fn chunk(&self, bytes: Vec<u8>) -> bool {
        self.put(StreamEvent::Chunk(bytes))
    }

    pub fn end(&self) {
        self.close(StreamEvent::End);
    }

    pub fn fail(&self, error: HttpError) {
        self.close(StreamEvent::Failed(error));
    }
}

impl HttpSink {
    fn put(&self, event: StreamEvent) -> bool {
        let events = self.events.lock().unwrap_or_else(PoisonError::into_inner);
        let sent = events.as_ref().is_some_and(|tx| tx.send(event).is_ok());
        sent && self.reading.load(Ordering::Acquire)
    }

    fn close(&self, event: StreamEvent) {
        if let Some(tx) = self.events.lock().unwrap_or_else(PoisonError::into_inner).take() {
            let _ = tx.send(event);
        }
    }
}

impl Drop for HttpSink {
    /// An adapter that dropped the stream without ending it: the reader still hears.
    fn drop(&mut self) {
        self.close(StreamEvent::Failed(HttpError::Other { message: "the platform dropped the stream".into() }));
    }
}

static STREAM_PLATFORM: RwLock<Option<Arc<dyn HttpStreamPlatform>>> = RwLock::new(None);

/// Called by a native adapter that streams, at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_http_stream_platform(platform: Arc<dyn HttpStreamPlatform>) {
    *STREAM_PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Sends `request` with the current [`backend`] and reads the response as it arrives: `on` gets
/// each [`StreamEvent`] in order, on a thread of the stream's own (never this one), and answers
/// whether to go on reading: false closes the connection, and nothing more comes.
pub fn stream(request: Request, on: impl FnMut(StreamEvent) -> bool + Send + 'static) {
    stream_with(backend(), request, on);
}

/// [`stream`] with `backend`, whatever the current one is.
pub fn stream_with(backend: Backend, request: Request, mut on: impl FnMut(StreamEvent) -> bool + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    let reading = Arc::new(AtomicBool::new(true));
    let sink = Arc::new(HttpSink { events: Mutex::new(Some(tx)), reading: reading.clone() });
    let reader = std::thread::Builder::new().name("ferrotwin-http-stream".into()).spawn(move || {
        for event in rx {
            let last = matches!(event, StreamEvent::End | StreamEvent::Failed(_));
            if !on(event) || last {
                break;
            }
        }
        reading.store(false, Ordering::Release);
    });
    if let Err(e) = reader {
        log::error!("ferrotwin-http: no thread for a stream: {e}");
        return;
    }
    match backend {
        #[cfg(feature = "rust")]
        Backend::Rust => rust::stream(request, sink),
        #[cfg(not(feature = "rust"))]
        Backend::Rust => sink.fail(HttpError::Other { message: "ferrotwin-http was built without the `rust` feature".into() }),
        Backend::Platform => {
            let platform = STREAM_PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
            match platform {
                Some(platform) => platform.stream(request, sink),
                // No streaming adapter: the whole response, as one chunk.
                None => send_with(Backend::Platform, request, move |result| match result {
                    Ok(response) => {
                        sink.head(response.status, response.headers);
                        sink.chunk(response.body);
                        sink.end();
                    }
                    Err(error) => sink.fail(error),
                }),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// A platform that answers every request with its URL, from another thread.
    struct Echo;

    impl HttpPlatform for Echo {
        fn send(&self, request: Request, answer: Arc<HttpAnswer>) {
            std::thread::spawn(move || {
                answer.respond(Response { status: 200, headers: vec![], body: request.url.into_bytes() });
                // A second answer is ignored.
                answer.fail(HttpError::Timeout);
            });
        }
    }

    /// A platform that answers before `send` returns.
    struct Eager;

    impl HttpPlatform for Eager {
        fn send(&self, _request: Request, answer: Arc<HttpAnswer>) {
            answer.fail(HttpError::Other { message: "not a URL".into() });
        }
    }

    /// A platform that loses every request.
    struct Forgetful;

    impl HttpPlatform for Forgetful {
        fn send(&self, _request: Request, _answer: Arc<HttpAnswer>) {}
    }

    /// The platform and the pins are the process's: one test at a time.
    pub(crate) static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn the_platform_answers_once() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_platform(Arc::new(Echo));
        let (tx, rx) = mpsc::channel();
        send_with(Backend::Platform, Request::get("https://example.com/a"), move |r| tx.send(r).unwrap());
        let response = rx.recv().unwrap().unwrap();
        assert_eq!(response.text(), "https://example.com/a");
        assert!(rx.recv().is_err(), "answered once");
    }

    #[test]
    fn a_dropped_request_still_answers() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_platform(Arc::new(Forgetful));
        let (tx, rx) = mpsc::channel();
        send_with(Backend::Platform, Request::get("https://example.com"), move |r| tx.send(r).unwrap());
        assert!(matches!(rx.recv().unwrap(), Err(HttpError::Other { .. })));
    }

    #[test]
    fn an_eager_answer_waits_for_send_to_return() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_platform(Arc::new(Eager));
        let state = Arc::new(Mutex::new(0));
        let (tx, rx) = mpsc::channel();
        {
            // An action holding its screen's state while it sends.
            let mut held = state.lock().unwrap();
            let state = state.clone();
            send_with(Backend::Platform, Request::get("nope"), move |r| {
                *state.lock().unwrap() += 1;
                tx.send(r).unwrap();
            });
            *held += 10;
        }
        assert!(rx.recv().unwrap().is_err());
        assert_eq!(*state.lock().unwrap(), 11);
    }

    /// A streaming platform that sends the URL's bytes one at a time, then ends; remembers how
    /// many chunks the reader took before it stopped.
    struct Trickle(Arc<Mutex<Option<usize>>>);

    impl HttpStreamPlatform for Trickle {
        fn stream(&self, request: Request, sink: Arc<HttpSink>) {
            let taken = self.0.clone();
            std::thread::spawn(move || {
                sink.head(200, vec![Header { name: "Content-Type".into(), value: "text/event-stream".into() }]);
                let mut n = 0;
                for byte in request.url.into_bytes() {
                    if !sink.chunk(vec![byte]) {
                        *taken.lock().unwrap() = Some(n);
                        return; // dropped without an end: the reader is gone, so nobody hears
                    }
                    n += 1;
                    // Room for the reader's answer to land before the next chunk.
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                sink.end();
                *taken.lock().unwrap() = Some(n);
            });
        }
    }

    fn collect(backend: Backend, request: Request, stop_after: usize) -> Vec<StreamEvent> {
        let (tx, rx) = mpsc::channel();
        let mut chunks = 0;
        stream_with(backend, request, move |event| {
            chunks += usize::from(matches!(event, StreamEvent::Chunk(_)));
            tx.send(event).unwrap();
            chunks < stop_after
        });
        rx.iter().collect()
    }

    #[test]
    fn a_stream_comes_in_order_and_ends() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_stream_platform(Arc::new(Trickle(Arc::default())));
        let events = collect(Backend::Platform, Request::get("abc"), usize::MAX);
        assert!(matches!(&events[0], StreamEvent::Head { status: 200, .. }), "{events:?}");
        assert_eq!(&events[1..], [StreamEvent::Chunk(b"a".to_vec()), StreamEvent::Chunk(b"b".to_vec()), StreamEvent::Chunk(b"c".to_vec()), StreamEvent::End]);
    }

    #[test]
    fn a_reader_that_stops_stops_the_adapter() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let taken = Arc::new(Mutex::new(None));
        install_http_stream_platform(Arc::new(Trickle(taken.clone())));
        let events = collect(Backend::Platform, Request::get("abcdefghij"), 2);
        assert_eq!(events.len(), 3, "the head and two chunks: {events:?}");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while taken.lock().unwrap().is_none() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(taken.lock().unwrap().is_some_and(|n| n < 10), "the adapter stopped early: {taken:?}");
    }

    /// A streaming platform that loses every stream.
    struct ForgetfulStream;

    impl HttpStreamPlatform for ForgetfulStream {
        fn stream(&self, _request: Request, _sink: Arc<HttpSink>) {}
    }

    #[test]
    fn a_dropped_stream_still_ends() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_stream_platform(Arc::new(ForgetfulStream));
        let events = collect(Backend::Platform, Request::get("x"), usize::MAX);
        assert!(matches!(events[..], [StreamEvent::Failed(HttpError::Other { .. })]), "{events:?}");
    }

    #[test]
    fn without_a_streaming_adapter_the_body_comes_whole() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        *STREAM_PLATFORM.write().unwrap() = None;
        install_http_platform(Arc::new(Echo));
        let events = collect(Backend::Platform, Request::get("https://example.com/s"), usize::MAX);
        assert_eq!(events.len(), 3, "{events:?}");
        assert_eq!(events[1], StreamEvent::Chunk(b"https://example.com/s".to_vec()));
        assert_eq!(events[2], StreamEvent::End);
    }

    #[test]
    fn headers_ignore_case() {
        let request = Request::post("https://example.com", "application/json", b"{}".to_vec());
        assert_eq!(request.method, "POST");
        let response = Response { status: 201, headers: request.headers, body: vec![] };
        assert!(response.ok());
        assert_eq!(response.header("content-type"), Some("application/json"));
    }
}
