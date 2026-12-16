//! Where the phone is: one fix ([`current`]), or fixes while a screen shows them ([`watch`]), in
//! the foreground. Android's fused location provider (Google Play services), iOS's Core Location.
//! The user is asked "while using the app" when the app calls [`request_permission`], never
//! before, and may answer "approximate".
//!
//! ```ignore
//! fn where_am_i(&mut self) {
//!     ferrotwin_location::request_permission(LocationAccuracy::Precise, |permission| {
//!         if !permission.allowed() { return; }
//!         ferrotwin_location::current(LocationRequest::default(), |fix| {
//!             MapModel::shared().update(|s| s.here = fix.ok());
//!         });
//!     });
//! }
//! ```
//!
//! A screen that follows the phone keeps a [`LocationUpdates`] in a field, starts it in
//! `on_start` and drops it in `on_stop`.
//!
//! What survives what: fixes stop while the app is in the background and start again when it
//! comes back (both platforms). A process death ends every watch and loses a `current` in
//! flight; the screen asks again when it starts. The permission is the system's and stays.

use std::collections::HashMap;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// How close a fix should be.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LocationAccuracy {
    /// Within a few metres where the phone can: GPS, more battery. Android's high accuracy,
    /// iOS's best.
    #[default]
    Precise,
    /// About a kilometre or more (Android's coarse, iOS's reduced accuracy): less battery, and all
    /// the user may allow.
    Approximate,
}

/// What the user allowed.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocationPermission {
    /// Never asked: [`request_permission`] shows the system's prompt.
    NotAsked,
    /// Refused, or restricted (parental controls, MDM). After this, [`request_permission`]
    /// doesn't prompt again on iOS, and at most once more on Android (which stops after a second
    /// refusal): send the user to [`open_settings`].
    Denied,
    /// While the app is in use; `precise: false` when the user chose approximate.
    WhileUsing { precise: bool },
    /// In the background too, which this crate doesn't ask for (the user granted it in the
    /// system's settings, or another library asked).
    Always { precise: bool },
}

impl LocationPermission {
    /// Whether the app may ask where the phone is.
    pub fn allowed(self) -> bool {
        matches!(self, LocationPermission::WhileUsing { .. } | LocationPermission::Always { .. })
    }
}

/// Where the phone was.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct LocationFix {
    pub latitude: f64,
    pub longitude: f64,
    /// The radius in metres the phone is within: Android's `Location.getAccuracy` (68%
    /// confidence), iOS's `horizontalAccuracy`. Treat both as "about".
    pub accuracy_m: f64,
    pub altitude_m: Option<f64>,
    pub speed_mps: Option<f64>,
    pub heading_deg: Option<f64>,
    /// When the fix was taken (ms since the Unix epoch), not when it arrived.
    pub at_ms: i64,
}

/// One fix: how close, how old it may be, how long to wait.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct LocationRequest {
    pub accuracy: LocationAccuracy,
    /// A fix at most this old is good enough (0: a fresh one).
    pub max_age_ms: u32,
    /// How long to wait for one before [`LocationError::Timeout`].
    pub timeout_ms: u32,
}

impl Default for LocationRequest {
    /// Precise, up to a minute old, within 30 seconds.
    fn default() -> Self {
        Self { accuracy: LocationAccuracy::Precise, max_age_ms: 60_000, timeout_ms: 30_000 }
    }
}

/// Fixes as the phone moves.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct LocationWatch {
    pub accuracy: LocationAccuracy,
    /// Only after moving this far: iOS's `distanceFilter`, Android's
    /// `setMinUpdateDistanceMeters`.
    pub min_distance_m: f64,
    /// A hint for how often, Android's interval. iOS has no time interval and ignores it.
    pub interval_ms: u32,
}

impl Default for LocationWatch {
    /// Precise, every 10 m, about every 5 s on Android.
    fn default() -> Self {
        Self { accuracy: LocationAccuracy::Precise, min_distance_m: 10.0, interval_ms: 5_000 }
    }
}

/// Why there's no fix.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum LocationError {
    /// The user hasn't allowed it (or was never asked: call [`request_permission`] first).
    Denied,
    /// Location is off for the whole phone (Settings › Location).
    ServicesOff,
    /// No fix within the request's timeout.
    Timeout,
    /// No location provider: an Android phone without Google Play services, or no platform
    /// installed.
    Unavailable,
    /// Anything else, with the platform's words for the log.
    Failed { message: String },
}

impl fmt::Display for LocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LocationError::Denied => f.write_str("location isn't allowed"),
            LocationError::ServicesOff => f.write_str("location is off on this phone"),
            LocationError::Timeout => f.write_str("no location in time"),
            LocationError::Unavailable => f.write_str("no location provider here"),
            LocationError::Failed { message } => write!(f, "location failed: {message}"),
        }
    }
}

impl std::error::Error for LocationError {}

/// The native side: ferrotwin-location's Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait LocationPlatform: Send + Sync {
    /// The permission now, at once (iOS answers from a cache).
    fn permission(&self) -> LocationPermission;
    /// Whether location is on for the whole phone, at once (iOS answers from a cache). iOS reads
    /// the permission as denied while it's off, so Rust asks before it answers `Denied`.
    fn services_enabled(&self) -> bool;
    /// Shows the prompt; the answer comes back through [`location_permission_answered`].
    fn request_permission(&self, precise: bool);
    /// Opens this app's page in the system's settings; false if nothing opened.
    fn open_settings(&self) -> bool;
    /// One fix, through [`location_fixed`] or [`location_failed`] with `id`, exactly once.
    fn current(&self, id: u64, request: LocationRequest);
    /// Fixes through [`location_fixed`] with `id` until [`LocationPlatform::stop_updates`], paused
    /// while the app is in the background.
    fn start_updates(&self, id: u64, request: LocationWatch);
    fn stop_updates(&self, id: u64);
}

type Answer = Box<dyn FnOnce(Result<LocationFix, LocationError>) + Send>;
type Handler = Arc<dyn Fn(Result<LocationFix, LocationError>) + Send + Sync>;

static PLATFORM: RwLock<Option<Arc<dyn LocationPlatform>>> = RwLock::new(None);
static PERMISSION_ANSWER: Mutex<Option<Box<dyn FnOnce(LocationPermission) + Send>>> = Mutex::new(None);
/// What's waiting for one fix, and the watches running, by id.
static CURRENT: Mutex<Option<HashMap<u64, Answer>>> = Mutex::new(None);
static WATCHES: Mutex<Option<HashMap<u64, Handler>>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_location_platform(platform: Arc<dyn LocationPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Option<Arc<dyn LocationPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// What the user allowed, now. Never prompts. `NotAsked` with no platform.
pub fn permission() -> LocationPermission {
    platform().map_or(LocationPermission::NotAsked, |p| p.permission())
}

/// Asks "while using the app". `Precise` asks for precise and approximate, so the user can pick
/// approximate (Android 12+, iOS 14+); `Approximate` asks for approximate only (Android; iOS has
/// one prompt). `answer` gets the permission after the prompt, or the permission now when nothing
/// was asked (already answered, or denied for good), on the UI thread and outside any action. A
/// second call while the prompt is up shows nothing and answers the permission now.
pub fn request_permission(accuracy: LocationAccuracy, answer: impl FnOnce(LocationPermission) + Send + 'static) {
    {
        let mut waiting = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
        if waiting.is_some() {
            drop(waiting);
            log::warn!("ferrotwin-location: the prompt is showing already; this request answers permission()");
            let now = permission();
            return ferrotwin::task::on_main(move || answer(now));
        }
        *waiting = Some(Box::new(answer));
    }
    match platform() {
        Some(p) => p.request_permission(accuracy == LocationAccuracy::Precise),
        None => location_permission_answered(LocationPermission::NotAsked),
    }
}

/// The native adapter, with the permission after the prompt.
#[uniffi::export]
pub fn location_permission_answered(permission: LocationPermission) {
    let answer = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        ferrotwin::task::on_main(move || answer(permission));
    }
}

/// Opens this app's page in the system's settings, where a user who denied location can allow
/// it; false if nothing opened. Read [`permission`] again when the screen resumes.
pub fn open_settings() -> bool {
    platform().is_some_and(|p| p.open_settings())
}

/// One fix. Never prompts: `Err(Denied)` when location isn't allowed. `answer` runs once, on the
/// UI thread, outside any action, never before this returns.
pub fn current(request: LocationRequest, answer: impl FnOnce(Result<LocationFix, LocationError>) + Send + 'static) {
    let Some(platform) = platform() else {
        return ferrotwin::task::on_main(move || answer(Err(LocationError::Unavailable)));
    };
    let permission = platform.permission();
    if !permission.allowed() {
        let error = refused(permission, &*platform);
        return ferrotwin::task::on_main(move || answer(Err(error)));
    }
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    CURRENT.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(id, Box::new(answer));
    platform.current(id, request);
}

/// Fixes as the phone moves, while the app is in the foreground, to `handler` on the UI thread,
/// until the returned [`LocationUpdates`] is dropped or stopped. Paused while the app is in the
/// background. An error that ends it (`Denied`, `ServicesOff`, `Unavailable`) is the handler's
/// last call; others (`Timeout`, `Failed`) leave it running. Never prompts.
pub fn watch(request: LocationWatch, handler: impl Fn(Result<LocationFix, LocationError>) + Send + Sync + 'static) -> LocationUpdates {
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let ended = |error: LocationError, handler: Handler| {
        ferrotwin::task::on_main(move || handler(Err(error)));
        LocationUpdates { id }
    };
    let handler: Handler = Arc::new(handler);
    let Some(platform) = platform() else {
        return ended(LocationError::Unavailable, handler);
    };
    let permission = platform.permission();
    if !permission.allowed() {
        return ended(refused(permission, &*platform), handler);
    }
    WATCHES.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(id, handler);
    platform.start_updates(id, request);
    LocationUpdates { id }
}

/// Why there's no fix without the permission: iOS reads denied for every app while location is
/// off for the whole phone, and the app's settings page can't turn it on. Not asked is Denied:
/// the app asks first.
fn refused(permission: LocationPermission, platform: &dyn LocationPlatform) -> LocationError {
    if permission == LocationPermission::Denied && !platform.services_enabled() {
        LocationError::ServicesOff
    } else {
        LocationError::Denied
    }
}

/// A running [`watch`]: dropping it, or [`LocationUpdates::stop`], stops it. A screen keeps it in
/// a field.
#[derive(Debug)]
pub struct LocationUpdates {
    id: u64,
}

impl LocationUpdates {
    pub fn stop(self) {}
}

impl Drop for LocationUpdates {
    fn drop(&mut self) {
        end_watch(self.id);
    }
}

/// Forgets a watch and stops its updates, if it was running; whether it was.
fn end_watch(id: u64) -> bool {
    let removed = WATCHES.lock().unwrap_or_else(PoisonError::into_inner).as_mut().and_then(|w| w.remove(&id)).is_some();
    if removed && let Some(platform) = platform() {
        platform.stop_updates(id);
    }
    removed
}

/// The native adapter, with a fix for `id`.
#[uniffi::export]
pub fn location_fixed(id: u64, fix: LocationFix) {
    deliver(id, Ok(fix));
}

/// The native adapter, when `id` has no fix.
#[uniffi::export]
pub fn location_failed(id: u64, error: LocationError) {
    deliver(id, Err(error));
}

fn deliver(id: u64, result: Result<LocationFix, LocationError>) {
    let answer = CURRENT.lock().unwrap_or_else(PoisonError::into_inner).as_mut().and_then(|c| c.remove(&id));
    if let Some(answer) = answer {
        return ferrotwin::task::on_main(move || answer(result));
    }
    let handler = WATCHES.lock().unwrap_or_else(PoisonError::into_inner).as_ref().and_then(|w| w.get(&id).cloned());
    let Some(handler) = handler else { return };
    if matches!(result, Err(LocationError::Denied | LocationError::ServicesOff | LocationError::Unavailable)) {
        // Ended where the handler runs: a watch dropped before then hears nothing more.
        return ferrotwin::task::on_main(move || {
            if end_watch(id) {
                handler(result);
            }
        });
    }
    // A fix that comes after the watch was dropped (it was queued) isn't delivered.
    ferrotwin::task::on_main(move || {
        let running = WATCHES.lock().unwrap_or_else(PoisonError::into_inner).as_ref().is_some_and(|w| w.contains_key(&id));
        if running {
            handler(result);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The platform is global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[derive(Default)]
    struct Phone {
        allowed: Mutex<Option<LocationPermission>>,
        current: Mutex<Vec<u64>>,
        started: Mutex<Vec<u64>>,
        stopped: Mutex<Vec<u64>>,
        prompts: Mutex<Vec<bool>>,
        services_off: Mutex<bool>,
    }

    impl LocationPlatform for Phone {
        fn permission(&self) -> LocationPermission {
            self.allowed.lock().unwrap().unwrap_or(LocationPermission::NotAsked)
        }
        fn services_enabled(&self) -> bool {
            !*self.services_off.lock().unwrap()
        }
        fn request_permission(&self, precise: bool) {
            self.prompts.lock().unwrap().push(precise);
        }
        fn open_settings(&self) -> bool {
            true
        }
        fn current(&self, id: u64, _: LocationRequest) {
            self.current.lock().unwrap().push(id);
        }
        fn start_updates(&self, id: u64, _: LocationWatch) {
            self.started.lock().unwrap().push(id);
        }
        fn stop_updates(&self, id: u64) {
            self.stopped.lock().unwrap().push(id);
        }
    }

    fn phone(allowed: LocationPermission) -> Arc<Phone> {
        let phone = Arc::new(Phone::default());
        *phone.allowed.lock().unwrap() = Some(allowed);
        install_location_platform(phone.clone());
        PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
        phone
    }

    fn fix(latitude: f64) -> LocationFix {
        LocationFix { latitude, longitude: -122.0, accuracy_m: 5.0, altitude_m: None, speed_mps: None, heading_deg: None, at_ms: 1 }
    }

    type Got = Arc<Mutex<Vec<Result<LocationFix, LocationError>>>>;

    #[test]
    fn one_fix_answers_once_on_the_ui_thread() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone(LocationPermission::WhileUsing { precise: true });
        let got: Got = Arc::default();
        let seen = got.clone();
        current(LocationRequest::default(), move |r| seen.lock().unwrap().push(r));
        let id = phone.current.lock().unwrap()[0];
        // The adapter answers from its own thread.
        std::thread::spawn(move || location_fixed(id, fix(37.0))).join().unwrap();
        assert!(got.lock().unwrap().is_empty(), "waits for the UI thread");
        ferrotwin::task::settle();
        location_fixed(id, fix(38.0));
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Ok(fix(37.0))], "once");
    }

    /// Never a prompt from current or watch: Denied when not allowed, without the platform.
    #[test]
    fn without_permission_nothing_reaches_the_phone() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone(LocationPermission::NotAsked);
        let got: Got = Arc::default();
        let (a, b) = (got.clone(), got.clone());
        current(LocationRequest::default(), move |r| a.lock().unwrap().push(r));
        let _updates = watch(LocationWatch::default(), move |r| b.lock().unwrap().push(r));
        assert!(got.lock().unwrap().is_empty());
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Err(LocationError::Denied), Err(LocationError::Denied)]);
        assert!(phone.current.lock().unwrap().is_empty() && phone.started.lock().unwrap().is_empty());
        assert!(phone.prompts.lock().unwrap().is_empty());

        // Location off for the whole phone, which iOS reads as denied: ServicesOff. Not asked
        // stays Denied: the app asks first.
        *phone.services_off.lock().unwrap() = true;
        got.lock().unwrap().clear();
        let c = got.clone();
        current(LocationRequest::default(), move |r| c.lock().unwrap().push(r));
        *phone.allowed.lock().unwrap() = Some(LocationPermission::Denied);
        let c = got.clone();
        current(LocationRequest::default(), move |r| c.lock().unwrap().push(r));
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Err(LocationError::Denied), Err(LocationError::ServicesOff)]);
    }

    #[test]
    fn a_watch_delivers_until_dropped() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone(LocationPermission::WhileUsing { precise: false });
        let got: Got = Arc::default();
        let seen = got.clone();
        let updates = watch(LocationWatch::default(), move |r| seen.lock().unwrap().push(r));
        let id = phone.started.lock().unwrap()[0];
        location_fixed(id, fix(1.0));
        location_failed(id, LocationError::Timeout);
        location_fixed(id, fix(2.0));
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Ok(fix(1.0)), Err(LocationError::Timeout), Ok(fix(2.0))], "a timeout doesn't end it");

        // A fix queued before the drop isn't delivered after it.
        location_fixed(id, fix(3.0));
        drop(updates);
        ferrotwin::task::settle();
        location_fixed(id, fix(4.0));
        ferrotwin::task::settle();
        assert_eq!(got.lock().unwrap().len(), 3);
        assert_eq!(*phone.stopped.lock().unwrap(), [id]);
    }

    #[test]
    fn denied_or_location_off_ends_a_watch() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone(LocationPermission::WhileUsing { precise: true });
        let got: Got = Arc::default();
        let seen = got.clone();
        let updates = watch(LocationWatch::default(), move |r| seen.lock().unwrap().push(r));
        let id = phone.started.lock().unwrap()[0];
        location_failed(id, LocationError::ServicesOff);
        location_fixed(id, fix(1.0));
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Err(LocationError::ServicesOff)], "the last call");
        assert_eq!(*phone.stopped.lock().unwrap(), [id], "the platform's updates stopped");
        updates.stop();
        assert_eq!(phone.stopped.lock().unwrap().len(), 1, "stopped once");

        // Dropped before the ending error reaches the UI thread: nothing more.
        got.lock().unwrap().clear();
        let seen = got.clone();
        let updates = watch(LocationWatch::default(), move |r| seen.lock().unwrap().push(r));
        let id = phone.started.lock().unwrap()[1];
        location_failed(id, LocationError::Denied);
        drop(updates);
        ferrotwin::task::settle();
        assert!(got.lock().unwrap().is_empty(), "{:?}", got.lock().unwrap());
        assert_eq!(phone.stopped.lock().unwrap().len(), 2, "stopped once, by the drop");
    }

    #[test]
    fn the_prompt_answers_after_and_a_second_request_answers_now() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone(LocationPermission::NotAsked);
        let got = Arc::new(Mutex::new(Vec::new()));
        let (a, b) = (got.clone(), got.clone());
        request_permission(LocationAccuracy::Precise, move |p| a.lock().unwrap().push(("first", p)));
        request_permission(LocationAccuracy::Approximate, move |p| b.lock().unwrap().push(("second", p)));
        assert_eq!(*phone.prompts.lock().unwrap(), [true], "one prompt");
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [("second", LocationPermission::NotAsked)]);
        let answered = LocationPermission::WhileUsing { precise: false };
        std::thread::spawn(move || location_permission_answered(answered)).join().unwrap();
        ferrotwin::task::settle();
        assert_eq!(got.lock().unwrap()[1], ("first", answered));
    }

    #[test]
    fn no_platform() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        PLATFORM.write().unwrap_or_else(PoisonError::into_inner).take();
        PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
        assert_eq!(permission(), LocationPermission::NotAsked);
        assert!(!open_settings());
        let got: Got = Arc::default();
        let seen = got.clone();
        current(LocationRequest::default(), move |r| seen.lock().unwrap().push(r));
        let asked = Arc::new(Mutex::new(None));
        let seen = asked.clone();
        request_permission(LocationAccuracy::Precise, move |p| *seen.lock().unwrap() = Some(p));
        ferrotwin::task::settle();
        assert_eq!(*got.lock().unwrap(), [Err(LocationError::Unavailable)]);
        assert_eq!(*asked.lock().unwrap(), Some(LocationPermission::NotAsked));
    }
}
