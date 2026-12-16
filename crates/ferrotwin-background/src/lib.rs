//! Rust work while the app isn't open: sync, upload what's queued, clean a cache. The system runs
//! it at a time it chooses, under the conditions the job asks for (a network, a charger), with
//! the app's process started for it if need be. Android's WorkManager, iOS's BGTaskScheduler.
//!
//! ```ignore
//! // In ferrotwin.toml's `start`, so it's there when the system starts the app for a run:
//! ferrotwin_background::on_run("sync", |run| {
//!     let outcome = if sync_now(&run) { BackgroundOutcome::Done } else { BackgroundOutcome::Retry };
//!     run.finish(outcome);
//! });
//! // From a screen, once:
//! ferrotwin_background::schedule(BackgroundJob { repeat_every_ms: Some(HOUR), ..BackgroundJob::new("sync") })?;
//! ```
//!
//! What the platforms promise, and so what this does: **at some point after `earliest_in_ms`,
//! perhaps never on iOS** (iOS decides from how the user uses the app, and runs nothing for an app
//! the user force-quit, or with Background App Refresh off); a short job gets about 30 seconds, a
//! long one a few minutes ([`BackgroundRun::deadline_ms`] is the conservative figure). Android runs
//! it once its conditions hold, deferred by Doze and battery restrictions.
//!
//! Each job's name is declared in ferrotwin.toml, `[background] jobs = ["sync", "cleanup"]`: iOS
//! needs every task identifier in the app's Info.plist, and a name that isn't there is refused on
//! both platforms alike ([`BackgroundError::NotDeclared`]).
//!
//! **The handler runs on a thread of its own, not the UI thread**: there may be no screen, and
//! the work may block (a request, a database). It may update a screen's model if one exists in the
//! process (`…Model::shared().update(…)`).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// How long a run may take at most, on the stricter platform: a short job's (iOS refresh tasks get
/// about 30 seconds), and a long one's.
const SHORT_RUN_MS: i64 = 25_000;
const LONG_RUN_MS: i64 = 3 * 60_000;

/// A piece of work for the system to run.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct BackgroundJob {
    /// One of ferrotwin.toml's `[background] jobs`.
    pub name: String,
    /// Not before this long from now (ms).
    pub earliest_in_ms: u64,
    pub needs_network: bool,
    pub needs_charging: bool,
    /// A long job: iOS's processing task (minutes, often overnight, when the phone is idle)
    /// rather than a refresh task (about 30 seconds). A hint on Android, which gives either up to
    /// 10 minutes.
    pub long: bool,
    /// Run again this long after each run (ms). Android's periodic work, at least 15 minutes
    /// apart; on iOS the crate submits it again after each run. None: once.
    pub repeat_every_ms: Option<u64>,
}

impl BackgroundJob {
    /// A short job named `name`, as soon as the system allows, once, with no conditions.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), earliest_in_ms: 0, needs_network: false, needs_charging: false, long: false, repeat_every_ms: None }
    }
}

/// Why a job wasn't scheduled.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum BackgroundError {
    /// Not one of ferrotwin.toml's `[background] jobs`.
    NotDeclared { name: String },
    /// iOS: too many pending (one refresh task and ten processing tasks per app).
    TooMany,
    /// The user turned Background App Refresh off (iOS), the simulator (which runs none), or no
    /// platform installed.
    Unavailable,
    /// Anything else. The message is for the log.
    Failed { message: String },
}

impl fmt::Display for BackgroundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackgroundError::NotDeclared { name } => write!(f, "{name} isn't one of ferrotwin.toml's [background] jobs"),
            BackgroundError::TooMany => f.write_str("too many background jobs pending"),
            BackgroundError::Unavailable => f.write_str("no background work here"),
            BackgroundError::Failed { message } => write!(f, "scheduling failed: {message}"),
        }
    }
}

impl std::error::Error for BackgroundError {}

/// How a run ended.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackgroundOutcome {
    Done,
    /// Run it again later: Android with its backoff, iOS submitted again for 15 minutes on.
    Retry,
    Failed,
}

/// One run of a job, handed to its handler. Finish it when the work is done; one dropped
/// unfinished ends as [`BackgroundOutcome::Failed`].
pub struct BackgroundRun {
    name: String,
    id: u64,
    deadline_ms: i64,
    finished: bool,
}

impl BackgroundRun {
    pub fn name(&self) -> &str {
        &self.name
    }

    /// When the platform may stop it (ms since the epoch): conservative, 25 s after the start for
    /// a short job, 3 minutes for a long one.
    pub fn deadline_ms(&self) -> i64 {
        self.deadline_ms
    }

    /// Whether the platform has asked it to stop (iOS's expiration, Android's onStopped): check
    /// between steps, and `finish(Retry)`.
    pub fn expired(&self) -> bool {
        EXPIRED.lock().unwrap_or_else(PoisonError::into_inner).as_ref().is_some_and(|e| e.contains(&self.id))
    }

    pub fn finish(mut self, outcome: BackgroundOutcome) {
        self.finished = true;
        finish(self.id, outcome);
    }
}

impl Drop for BackgroundRun {
    fn drop(&mut self) {
        if !self.finished {
            log::warn!("ferrotwin-background: {} dropped unfinished: Failed", self.name);
            finish(self.id, BackgroundOutcome::Failed);
        }
    }
}

impl fmt::Debug for BackgroundRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BackgroundRun").field("name", &self.name).field("id", &self.id).field("deadline_ms", &self.deadline_ms).finish()
    }
}

/// The native side: ferrotwin-background's Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait BackgroundPlatform: Send + Sync {
    /// Schedules `job`, replacing one of the same name; the error if it couldn't. Returns at once.
    fn submit(&self, job: BackgroundJob) -> Option<BackgroundError>;
    fn cancel(&self, name: String);
    /// The run `run_id` ended (exactly once per run).
    fn finished(&self, run_id: u64, outcome: BackgroundOutcome);
}

type Handler = Arc<dyn Fn(BackgroundRun) + Send + Sync>;

static PLATFORM: RwLock<Option<Arc<dyn BackgroundPlatform>>> = RwLock::new(None);
static HANDLERS: Mutex<Option<HashMap<String, Handler>>> = Mutex::new(None);
/// Runs that came before their handler: name, id, deadline.
static WAITING: Mutex<Vec<(String, u64, i64)>> = Mutex::new(Vec::new());
/// Runs the platform asked to stop, until they finish.
static EXPIRED: Mutex<Option<HashSet<u64>>> = Mutex::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_background_platform(platform: Arc<dyn BackgroundPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Option<Arc<dyn BackgroundPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// The work for the job `name`, replacing an earlier handler. Set it in ferrotwin.toml's `start`,
/// so it's there when the system starts the app for a run; a run that comes first waits for it,
/// until its deadline. Each run calls it on a thread of its own.
pub fn on_run(name: &str, handler: impl Fn(BackgroundRun) + Send + Sync + 'static) {
    let handler: Handler = Arc::new(handler);
    // HANDLERS, then WAITING, held together: a run either finds the handler or waits where this
    // drains (background_started takes them in the same order).
    let waiting: Vec<(String, u64, i64)> = {
        let mut handlers = HANDLERS.lock().unwrap_or_else(PoisonError::into_inner);
        handlers.get_or_insert_with(HashMap::new).insert(name.to_owned(), handler.clone());
        let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
        let (mine, others) = std::mem::take(&mut *waiting).into_iter().partition(|(n, _, _)| n == name);
        *waiting = others;
        mine
    };
    for (name, id, deadline_ms) in waiting {
        run(handler.clone(), name, id, deadline_ms);
    }
}

/// Schedules `job`, replacing one of the same name. Quick, fine on the UI thread.
pub fn schedule(job: BackgroundJob) -> Result<(), BackgroundError> {
    let platform = platform().ok_or(BackgroundError::Unavailable)?;
    match platform.submit(job) {
        None => Ok(()),
        Some(error) => {
            log::warn!("ferrotwin-background: {error}");
            Err(error)
        }
    }
}

/// Cancels the job `name`: its pending run, and its repeats. A run under way goes on on iOS; on
/// Android it's stopped (`expired()` turns true, and its `finish` changes nothing).
pub fn cancel(name: &str) {
    if let Some(platform) = platform() {
        platform.cancel(name.to_owned());
    }
}

/// The native adapter, when the system starts a run of the job `name`: the handler gets it on a
/// thread of its own, now or once it's set. (`long_run`, not `long`: UniFFI's C header names the
/// argument, and `long` is a C keyword.)
#[uniffi::export]
pub fn background_started(name: String, run_id: u64, long_run: bool) {
    let wait_ms = if long_run { LONG_RUN_MS } else { SHORT_RUN_MS };
    let deadline_ms = now_ms() + wait_ms;
    let handler = {
        let handlers = HANDLERS.lock().unwrap_or_else(PoisonError::into_inner);
        let handler = handlers.as_ref().and_then(|h| h.get(&name).cloned());
        if handler.is_none() {
            log::info!("ferrotwin-background: {name} started before its handler: waiting for on_run");
            WAITING.lock().unwrap_or_else(PoisonError::into_inner).push((name.clone(), run_id, deadline_ms));
        }
        handler
    };
    match handler {
        Some(handler) => run(handler, name, run_id, deadline_ms),
        // Not past its deadline: an app that never sets the handler (or a job it dropped) would
        // otherwise hold the platform's slot until it stops the run, again at every retry.
        None => {
            let waited = std::thread::Builder::new().name("ferrotwin-background wait".into()).spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(wait_ms as u64));
                give_up(run_id);
            });
            if waited.is_err() {
                give_up(run_id);
            }
        }
    }
}

/// A run still waiting for its handler at its deadline ends Failed.
fn give_up(run_id: u64) {
    let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(at) = waiting.iter().position(|(_, id, _)| *id == run_id) else { return };
    let (name, ..) = waiting.remove(at);
    drop(waiting);
    log::error!("ferrotwin-background: no handler for {name} by its deadline: Failed (call on_run in the app's start)");
    finish(run_id, BackgroundOutcome::Failed);
}

/// The native adapter, when the platform asks the run to stop. One still waiting for its handler
/// ends as Retry.
#[uniffi::export]
pub fn background_expired(run_id: u64) {
    let waited = {
        let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
        let before = waiting.len();
        waiting.retain(|(_, id, _)| *id != run_id);
        waiting.len() != before
    };
    if waited {
        log::warn!("ferrotwin-background: run {run_id} expired before its handler was set: Retry");
        return finish(run_id, BackgroundOutcome::Retry);
    }
    EXPIRED.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(HashSet::new).insert(run_id);
}

fn run(handler: Handler, name: String, id: u64, deadline_ms: i64) {
    // The run is made on its thread: if there's no thread, there's no run to drop as Failed.
    let spawned = std::thread::Builder::new()
        .name(format!("ferrotwin-background {name}"))
        .spawn(move || handler(BackgroundRun { name, id, deadline_ms, finished: false }));
    if let Err(e) = spawned {
        log::error!("ferrotwin-background: no thread for run {id}: {e}");
        finish(id, BackgroundOutcome::Retry);
    }
}

fn finish(id: u64, outcome: BackgroundOutcome) {
    if let Some(expired) = EXPIRED.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
        expired.remove(&id);
    }
    match platform() {
        Some(platform) => platform.finished(id, outcome),
        None => log::warn!("ferrotwin-background: run {id} finished {outcome:?} with no platform"),
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    /// The platform and the handlers are global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// A phone that keeps what it's asked, with `declared` jobs.
    #[derive(Default)]
    struct Phone {
        declared: Vec<String>,
        submitted: Mutex<Vec<BackgroundJob>>,
        cancelled: Mutex<Vec<String>>,
        finished: Mutex<Vec<(u64, BackgroundOutcome)>>,
    }

    impl BackgroundPlatform for Phone {
        fn submit(&self, job: BackgroundJob) -> Option<BackgroundError> {
            if !self.declared.contains(&job.name) {
                return Some(BackgroundError::NotDeclared { name: job.name });
            }
            self.submitted.lock().unwrap().push(job);
            None
        }
        fn cancel(&self, name: String) {
            self.cancelled.lock().unwrap().push(name);
        }
        fn finished(&self, run_id: u64, outcome: BackgroundOutcome) {
            self.finished.lock().unwrap().push((run_id, outcome));
        }
    }

    fn phone() -> Arc<Phone> {
        let phone = Arc::new(Phone { declared: vec!["sync".into(), "cleanup".into()], ..Phone::default() });
        install_background_platform(phone.clone());
        HANDLERS.lock().unwrap_or_else(PoisonError::into_inner).take();
        WAITING.lock().unwrap_or_else(PoisonError::into_inner).clear();
        phone
    }

    /// Waits for the phone to hear `count` finished runs.
    fn finished(phone: &Phone, count: usize) -> Vec<(u64, BackgroundOutcome)> {
        for _ in 0..200 {
            let finished = phone.finished.lock().unwrap().clone();
            if finished.len() >= count {
                return finished;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("{count} runs never finished: {:?}", phone.finished.lock().unwrap());
    }

    #[test]
    fn a_declared_job_is_scheduled_and_an_undeclared_one_refused() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        let job = BackgroundJob { needs_network: true, repeat_every_ms: Some(3_600_000), ..BackgroundJob::new("sync") };
        assert_eq!(schedule(job.clone()), Ok(()));
        assert_eq!(*phone.submitted.lock().unwrap(), [job]);
        assert_eq!(schedule(BackgroundJob::new("upload")), Err(BackgroundError::NotDeclared { name: "upload".into() }));
        cancel("sync");
        assert_eq!(*phone.cancelled.lock().unwrap(), ["sync"]);

        PLATFORM.write().unwrap_or_else(PoisonError::into_inner).take();
        assert_eq!(schedule(BackgroundJob::new("sync")), Err(BackgroundError::Unavailable));
    }

    #[test]
    fn a_run_calls_its_handler_on_a_thread_of_its_own() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        on_run("sync", move |run| {
            let thread = std::thread::current().name().map(str::to_owned);
            tx.lock().unwrap().send((run.name().to_owned(), run.deadline_ms(), thread)).unwrap();
            run.finish(BackgroundOutcome::Done);
        });
        let started = now_ms();
        background_started("sync".into(), 7, false);
        let (name, deadline, thread) = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(name, "sync");
        assert!((started + SHORT_RUN_MS..=started + SHORT_RUN_MS + 5_000).contains(&deadline), "{deadline}");
        assert_eq!(thread.as_deref(), Some("ferrotwin-background sync"));
        assert_eq!(finished(&phone, 1), [(7, BackgroundOutcome::Done)]);
    }

    /// The system starts the process for a run before the app's start has set the handler.
    #[test]
    fn a_run_before_its_handler_waits_for_it() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        background_started("cleanup".into(), 8, true);
        background_started("sync".into(), 9, false);
        std::thread::sleep(Duration::from_millis(50));
        assert!(phone.finished.lock().unwrap().is_empty());
        on_run("cleanup", |run| {
            assert!(run.deadline_ms() - now_ms() > SHORT_RUN_MS, "a long job's deadline");
            run.finish(BackgroundOutcome::Retry);
        });
        assert_eq!(finished(&phone, 1), [(8, BackgroundOutcome::Retry)]);
        assert_eq!(WAITING.lock().unwrap().len(), 1, "sync still waits");

        // The platform stops it before a handler came: Retry, and it no longer waits.
        background_expired(9);
        assert_eq!(finished(&phone, 2)[1], (9, BackgroundOutcome::Retry));
        assert!(WAITING.lock().unwrap().is_empty());

        // Its deadline comes first (what the waiting thread does then): Failed, once.
        background_started("upload".into(), 12, false);
        give_up(12);
        give_up(12);
        background_expired(12);
        assert_eq!(finished(&phone, 3)[2], (12, BackgroundOutcome::Failed));
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(phone.finished.lock().unwrap().len(), 3);
    }

    #[test]
    fn dropped_unfinished_is_failed_and_expired_follows_the_platform() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = phone();
        on_run("cleanup", |_run| {});
        background_started("cleanup".into(), 10, false);
        assert_eq!(finished(&phone, 1), [(10, BackgroundOutcome::Failed)]);

        let (tx, rx) = mpsc::channel::<()>();
        let (seen_tx, seen_rx) = mpsc::channel::<(bool, bool)>();
        let (rx, seen_tx) = (Mutex::new(rx), Mutex::new(seen_tx));
        on_run("sync", move |run| {
            let before = run.expired();
            rx.lock().unwrap().recv().unwrap();
            let after = run.expired();
            seen_tx.lock().unwrap().send((before, after)).unwrap();
            run.finish(BackgroundOutcome::Retry);
        });
        background_started("sync".into(), 11, false);
        std::thread::sleep(Duration::from_millis(50));
        background_expired(11);
        tx.send(()).unwrap();
        assert_eq!(seen_rx.recv_timeout(Duration::from_secs(5)).unwrap(), (false, true));
        assert_eq!(finished(&phone, 2)[1], (11, BackgroundOutcome::Retry));
        assert!(!EXPIRED.lock().unwrap().as_ref().unwrap().contains(&11), "forgotten once finished");
    }
}
