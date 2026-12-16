//! The platform's share sheet: the app hands it text, a link or files, and the user picks where
//! they go (Messages, Mail, a chat app, Files, Copy). Android's chooser
//! (`Intent.createChooser` over `ACTION_SEND`), iOS's `UIActivityViewController`.
//!
//! ```ignore
//! ferrotwin_share::share(ShareItem::url("https://example.com/notes/42"), |shared| {
//!     NotesModel::shared().update(|s| s.shared = matches!(shared, Ok(ShareOutcome::Shared { .. })));
//! });
//! ```
//!
//! What the answer can say differs by platform, and the types show it:
//!
//! | | Android | iOS |
//! |---|---|---|
//! | A target chosen | `Shared { target: Some(package) }` | `Shared { target: Some(activity type) }` |
//! | Dismissed | `HandedOff` (Android doesn't say) | `Err(Cancelled)` |
//! | Its own Copy action | `Shared { target: Some("copy") }` from Android 15; `HandedOff` before | `Shared { target: Some("com.apple.UIKit.activity.CopyToPasteboard") }` |
//!
//! A target's name is the platform's: compare it only within one platform.
//!
//! Files are shared where they are, read-only, from the app's [data
//! directory](ferrotwin::platform::data_dir) or its cache (Android's `cacheDir`, iOS's
//! Library/Caches); anything else answers [`ShareError::NotShareable`] without a sheet.
//!
//! Lifecycle: the sheet belongs to the screen in front. When the user goes on to the chosen app,
//! Android answers as the choice is made and iOS when the target is done (its composer sent or
//! closed), with the app in the background or not. If the OS ends the process meanwhile (Android, behind a chat app), the answer is lost with Rust's
//! state, and nothing reports it after the restart: a share is not worth persisting.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// What to share. At least one of `text`, `url`, `files`.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Default)]
pub struct ShareItem {
    /// Text. On Android the text and the link go as one text, the link on its own line after
    /// the text; iOS hands them to the target as two items. Most targets show both.
    pub text: Option<String>,
    /// A link (`https://…`).
    pub url: Option<String>,
    /// Files in the app's data directory ([`ferrotwin::platform::data_dir`]) or its cache,
    /// shared read-only, for as long as the target needs them. Not copied: keep the file until
    /// the target is done with it.
    pub files: Vec<SharedFile>,
    /// The subject line where a target has one (Mail): Android's `EXTRA_SUBJECT`, iOS's
    /// `UIActivityItemSource` subject.
    pub subject: Option<String>,
}

impl ShareItem {
    /// Text alone.
    pub fn text(text: impl Into<String>) -> Self {
        Self { text: Some(text.into()), ..Self::default() }
    }

    /// A link alone.
    pub fn url(url: impl Into<String>) -> Self {
        Self { url: Some(url.into()), ..Self::default() }
    }

    /// One file.
    pub fn file(path: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self { files: vec![SharedFile { path: path.into(), mime_type: mime_type.into() }], ..Self::default() }
    }
}

/// A file to share.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct SharedFile {
    /// An absolute path, in the app's data directory or its cache.
    pub path: String,
    /// "image/jpeg", "application/pdf", "text/plain". Android picks the targets by it; iOS reads
    /// the file's extension instead.
    pub mime_type: String,
}

/// How a share ended, when it wasn't an error.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum ShareOutcome {
    /// The user chose a target. `target` is the platform's name for it where it says one: iOS's
    /// activity type ("com.apple.UIKit.activity.Message"), Android's chosen app's package
    /// ("com.google.android.gm"), or from Android 15 the chooser's own "copy" or "edit".
    Shared { target: Option<String> },
    /// The sheet closed and the platform didn't say whether anything was chosen. Android only:
    /// its chooser reports no dismissal, and before Android 15 not its own Copy action either.
    HandedOff,
}

/// Why a share didn't happen.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum ShareError {
    /// The user dismissed the sheet (iOS; Android answers [`ShareOutcome::HandedOff`]).
    Cancelled,
    /// A sheet from an earlier call is still up; it keeps its answer, and this one showed nothing.
    Busy,
    /// No platform installed (a host test without a fake), or nothing to show the sheet from
    /// (no activity or window in front).
    Unavailable,
    /// A file that isn't there, or outside the app's data directory and cache.
    NotShareable { path: String },
    /// Anything else, including nothing to share. The message is for the log.
    Failed { message: String },
}

impl fmt::Display for ShareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShareError::Cancelled => f.write_str("the share sheet was dismissed"),
            ShareError::Busy => f.write_str("a share sheet is showing already"),
            ShareError::Unavailable => f.write_str("no share sheet here"),
            ShareError::NotShareable { path } => write!(f, "{path} isn't a file in the app's data directory or cache"),
            ShareError::Failed { message } => write!(f, "sharing failed: {message}"),
        }
    }
}

impl std::error::Error for ShareError {}

/// The native side: ferrotwin-share's Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait SharePlatform: Send + Sync {
    /// Shows the sheet; the answer comes back through [`share_finished`] or [`share_failed`]
    /// with `id`, exactly once. The files are checked already, and their paths canonical.
    fn show_share_sheet(&self, id: u64, item: ShareItem);
    /// The app's cache directory, whose files may be shared too: Android's `cacheDir`, iOS's
    /// Library/Caches. Returns at once.
    fn cache_dir(&self) -> String;
}

type Answer = Box<dyn FnOnce(Result<ShareOutcome, ShareError>) + Send>;

static PLATFORM: RwLock<Option<Arc<dyn SharePlatform>>> = RwLock::new(None);
/// The sheet that's up: its id and its answer.
static SHOWING: Mutex<Option<(u64, Answer)>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_share_platform(platform: Arc<dyn SharePlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Shows the share sheet with `item`. `answer` gets how it ended, on the UI thread, outside any
/// action, never before this returns, so it may update a screen.
///
/// Answered at once, without a sheet: nothing to share ([`ShareError::Failed`]), no platform
/// ([`ShareError::Unavailable`]), a file missing or outside the data directory and cache
/// ([`ShareError::NotShareable`]), or a sheet up already ([`ShareError::Busy`]; that one keeps
/// its answer).
///
/// Sharing files reads [`ferrotwin::platform::data_dir`]: a host test that shares files calls
/// [`ferrotwin::platform::platform_started`] first.
pub fn share(item: ShareItem, answer: impl FnOnce(Result<ShareOutcome, ShareError>) + Send + 'static) {
    let refuse = |error: ShareError, answer: Box<dyn FnOnce(Result<ShareOutcome, ShareError>) + Send>| {
        log::warn!("ferrotwin-share: {error}");
        ferrotwin::task::on_main(move || answer(Err(error)));
    };
    let answer: Answer = Box::new(answer);
    let empty = |s: &Option<String>| s.as_deref().is_none_or(str::is_empty);
    if empty(&item.text) && empty(&item.url) && item.files.is_empty() {
        return refuse(ShareError::Failed { message: "nothing to share: no text, link or file".into() }, answer);
    }
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    let Some(platform) = platform else {
        return refuse(ShareError::Unavailable, answer);
    };
    let mut item = item;
    if !item.files.is_empty() {
        let roots: Vec<PathBuf> =
            [ferrotwin::platform::data_dir(), PathBuf::from(platform.cache_dir())].iter().filter_map(|root| root.canonicalize().ok()).collect();
        for file in &mut item.files {
            match shareable(&file.path, &roots) {
                Some(path) => file.path = path.to_string_lossy().into_owned(),
                None => return refuse(ShareError::NotShareable { path: file.path.clone() }, answer),
            }
        }
    }
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    {
        let mut showing = SHOWING.lock().unwrap_or_else(PoisonError::into_inner);
        if showing.is_some() {
            drop(showing);
            return refuse(ShareError::Busy, answer);
        }
        *showing = Some((id, answer));
    }
    platform.show_share_sheet(id, item);
}

/// The file's canonical path, if it's a file under one of `roots` (canonical themselves).
fn shareable(path: &str, roots: &[PathBuf]) -> Option<PathBuf> {
    let path = Path::new(path);
    if !path.is_absolute() {
        return None;
    }
    let path = path.canonicalize().ok()?;
    (path.is_file() && roots.iter().any(|root| path.starts_with(root))).then_some(path)
}

/// The native adapter, when the sheet with `id` closed with an outcome.
#[uniffi::export]
pub fn share_finished(id: u64, outcome: ShareOutcome) {
    answer(id, Ok(outcome));
}

/// The native adapter, when the sheet with `id` couldn't show or ended with an error.
#[uniffi::export]
pub fn share_failed(id: u64, error: ShareError) {
    answer(id, Err(error));
}

fn answer(id: u64, result: Result<ShareOutcome, ShareError>) {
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
        None => log::warn!("ferrotwin-share: an answer for sheet {id}, which isn't showing: {result:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The platform is global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// A phone whose sheet stays up until the test answers, as a person choosing does.
    struct Phone {
        shown: Mutex<Vec<(u64, ShareItem)>>,
        cache: PathBuf,
    }

    impl SharePlatform for Phone {
        fn show_share_sheet(&self, id: u64, item: ShareItem) {
            self.shown.lock().unwrap().push((id, item));
        }
        fn cache_dir(&self) -> String {
            self.cache.to_string_lossy().into_owned()
        }
    }

    /// A data directory and a cache, with a file in each, and a phone using them.
    fn phone() -> (Arc<Phone>, PathBuf) {
        let base = std::env::temp_dir().join(format!("ferrotwin-share-test-{}", std::process::id()));
        let (data, cache) = (base.join("data"), base.join("cache"));
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(data.join("note.txt"), "a note").unwrap();
        std::fs::write(cache.join("photo.jpg"), "a photo").unwrap();
        std::fs::write(base.join("outside.txt"), "not the app's").unwrap();
        ferrotwin::platform::platform_started(data.to_string_lossy().into_owned(), "en".into(), false, 0, true);
        let phone = Arc::new(Phone { shown: Mutex::new(Vec::new()), cache });
        install_share_platform(phone.clone());
        // A sheet an earlier test left up.
        SHOWING.lock().unwrap_or_else(PoisonError::into_inner).take();
        (phone, base)
    }

    type Got = Arc<Mutex<Vec<Result<ShareOutcome, ShareError>>>>;

    fn ask(item: ShareItem) -> Got {
        let got: Got = Arc::default();
        let seen = got.clone();
        share(item, move |r| seen.lock().unwrap().push(r));
        got
    }

    fn last_id(phone: &Phone) -> u64 {
        phone.shown.lock().unwrap().last().unwrap().0
    }

    #[test]
    fn text_and_links_reach_the_sheet_and_the_answer_waits() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let (phone, _) = phone();
        let got = ask(ShareItem { subject: Some("Notes".into()), ..ShareItem::url("https://example.com/n/1") });
        let (id, item) = phone.shown.lock().unwrap()[0].clone();
        assert_eq!(item.url.as_deref(), Some("https://example.com/n/1"));
        assert_eq!(item.subject.as_deref(), Some("Notes"));

        // The adapter answers from another thread, as both do.
        std::thread::spawn(move || share_finished(id, ShareOutcome::Shared { target: Some("com.example.chat".into()) })).join().unwrap();
        assert!(got.lock().unwrap().is_empty(), "the answer waits for the UI thread");
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Ok(ShareOutcome::Shared { target: Some("com.example.chat".into()) })]);
    }

    /// Answered inside an action, an answer that ran at once would panic on update(): it never
    /// comes before share returns, even when it's an error found in Rust.
    #[test]
    fn errors_wait_for_the_action_to_end_too() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        phone();
        let got = ask(ShareItem::default());
        assert!(got.lock().unwrap().is_empty());
        ferrotwin::task::settle();
        assert!(matches!(got.lock().unwrap()[..], [Err(ShareError::Failed { .. })]), "nothing to share");

        let got = ask(ShareItem { text: Some(String::new()), ..ShareItem::default() });
        ferrotwin::task::settle();
        assert!(matches!(got.lock().unwrap()[..], [Err(ShareError::Failed { .. })]), "empty text is nothing");
    }

    #[test]
    fn files_in_the_data_directory_and_cache_are_shared_others_are_not() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let (phone, base) = phone();
        let data = ferrotwin::platform::data_dir();
        let note = data.join("note.txt").to_string_lossy().into_owned();
        let photo = base.join("cache/photo.jpg").to_string_lossy().into_owned();
        ask(ShareItem {
            files: vec![SharedFile { path: note.clone(), mime_type: "text/plain".into() }, SharedFile { path: photo, mime_type: "image/jpeg".into() }],
            ..ShareItem::default()
        });
        let (id, item) = phone.shown.lock().unwrap()[0].clone();
        assert_eq!(item.files.len(), 2);
        assert!(item.files[0].path.ends_with("note.txt") && Path::new(&item.files[0].path).is_absolute());
        share_finished(id, ShareOutcome::HandedOff);
        ferrotwin::task::settle();

        for path in [
            base.join("outside.txt").to_string_lossy().into_owned(),
            data.join("missing.txt").to_string_lossy().into_owned(),
            data.join("../outside.txt").to_string_lossy().into_owned(),
            "note.txt".to_owned(),
            data.to_string_lossy().into_owned(),
        ] {
            let got = ask(ShareItem { text: Some("with a file".into()), ..ShareItem::file(path.clone(), "text/plain") });
            ferrotwin::task::settle();
            assert_eq!(*got.lock().unwrap(), [Err(ShareError::NotShareable { path: path.clone() })], "{path}");
        }
        assert_eq!(phone.shown.lock().unwrap().len(), 1, "no sheet for a file that can't be shared");
    }

    /// A double tap on Share: one sheet; the second answers Busy at once, and the first gets
    /// how its sheet ended.
    #[test]
    fn a_second_share_while_one_is_up_is_busy() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let (phone, _) = phone();
        let first = ask(ShareItem::text("first"));
        let second = ask(ShareItem::text("second"));
        assert_eq!(phone.shown.lock().unwrap().len(), 1, "one sheet");
        ferrotwin::task::settle();
        assert_eq!(*second.lock().unwrap(), [Err(ShareError::Busy)]);
        assert!(first.lock().unwrap().is_empty(), "the sheet that's up keeps its answer");

        // An answer for a sheet that isn't the one up is dropped, and doesn't free the slot.
        share_finished(last_id(&phone) + 100, ShareOutcome::HandedOff);
        share_failed(last_id(&phone), ShareError::Cancelled);
        ferrotwin::task::settle();
        assert_eq!(*first.lock().unwrap(), [Err(ShareError::Cancelled)]);

        // Answered: the next share shows a sheet again.
        let third = ask(ShareItem::text("third"));
        assert_eq!(phone.shown.lock().unwrap().len(), 2);
        share_finished(last_id(&phone), ShareOutcome::HandedOff);
        share_finished(last_id(&phone), ShareOutcome::HandedOff);
        ferrotwin::task::settle();
        assert_eq!(*third.lock().unwrap(), [Ok(ShareOutcome::HandedOff)], "answered once");
    }

    #[test]
    fn no_platform_answers_unavailable() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        PLATFORM.write().unwrap_or_else(PoisonError::into_inner).take();
        let got = ask(ShareItem::text("hello"));
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Err(ShareError::Unavailable)]);
    }
}
