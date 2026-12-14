//! Counts the crossings between the native stores and the screens' models, for the
//! batched-crossings spike (docs/spikes/batched-crossings.md). Off unless twinui is compiled with
//! `TWINUI_TRACE_CROSSINGS` set: every function here is then an empty inline one.
//!
//! What it logs (tag `twinui`, one line each, `crossings ` and key=value pairs):
//! - `ev=notify`: one change told to the stores. `cause` is the call that made it (an action, a
//!   setter, `update` from elsewhere, `refresh` for a new language); `callbacks` the observers
//!   called, `reads`/`patches` the getters and list patches the stores called back while they
//!   were told (on this thread), `us` the time from calling the first observer to the last one
//!   returning: the callback's crossing, the store's re-reads and its Compose state writes.
//! - `ev=loose`: reads and patches outside a notify (a store being made, a refresh posted from
//!   another thread), flushed when the screen is observed (`at=observe`: the store's
//!   construction) or before the next notify (`at=next`).

pub const ON: bool = option_env!("TWINUI_TRACE_CROSSINGS").is_some();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Read,
    Patch,
    Set,
    Action,
    Observe,
    Snapshot,
}

#[cfg(not(target_os = "android"))]
macro_rules! out {
    ($($t:tt)*) => { eprintln!($($t)*) };
}
#[cfg(target_os = "android")]
macro_rules! out {
    ($($t:tt)*) => { log::info!(target: "twinui", $($t)*) };
}

mod imp {
    use super::Kind;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    use std::time::Instant;

    #[derive(Default)]
    pub struct Loose {
        reads: u32,
        patches: u32,
        snapshots: u32,
        first: Option<Instant>,
        last: Option<Instant>,
    }

    pub static LOOSE: Mutex<BTreeMap<&'static str, Loose>> = Mutex::new(BTreeMap::new());

    thread_local! {
        pub static DEPTH: Cell<u32> = const { Cell::new(0) };
        pub static COUNTS: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
        pub static CAUSE: RefCell<&'static str> = const { RefCell::new("update") };
    }

    pub fn call(screen: &'static str, kind: Kind, name: &'static str) {
        match kind {
            Kind::Set | Kind::Action => CAUSE.with(|c| *c.borrow_mut() = name),
            Kind::Observe => flush(screen, "observe"),
            Kind::Read | Kind::Patch | Kind::Snapshot => {
                if DEPTH.with(Cell::get) > 0 {
                    COUNTS.with(|c| {
                        let (r, p) = c.get();
                        c.set(if kind == Kind::Patch { (r, p + 1) } else { (r + 1, p) });
                    });
                } else {
                    let now = Instant::now();
                    let mut loose = LOOSE.lock().unwrap();
                    let l = loose.entry(screen).or_default();
                    match kind {
                        Kind::Read => l.reads += 1,
                        Kind::Patch => l.patches += 1,
                        _ => l.snapshots += 1,
                    }
                    l.first.get_or_insert(now);
                    l.last = Some(now);
                }
            }
        }
    }

    pub fn flush(screen: &'static str, at: &str) {
        let taken: Vec<(&'static str, Loose)> = {
            let mut loose = LOOSE.lock().unwrap();
            if at == "observe" {
                loose.remove(screen).map(|l| vec![(screen, l)]).unwrap_or_default()
            } else {
                std::mem::take(&mut *loose).into_iter().collect()
            }
        };
        for (screen, l) in taken {
            let span = match (l.first, l.last) {
                (Some(a), Some(b)) => (b - a).as_micros(),
                _ => 0,
            };
            out!("crossings ev=loose at={at} screen={screen} reads={} patches={} snapshots={} span_us={span}", l.reads, l.patches, l.snapshots);
        }
    }
}

#[inline(always)]
pub fn call(screen: &'static str, kind: Kind, name: &'static str) {
    if ON {
        imp::call(screen, kind, name);
    }
}

/// Tells the stores (`f` calls each observer), counting what they call back meanwhile.
#[inline(always)]
pub fn notify<R>(screen: &'static str, changed: usize, callbacks: usize, f: impl FnOnce() -> R) -> R {
    if !ON {
        return f();
    }
    imp::flush(screen, "next");
    let cause = imp::CAUSE.with(|c| std::mem::replace(&mut *c.borrow_mut(), "update"));
    let saved = imp::COUNTS.with(|c| c.replace((0, 0)));
    imp::DEPTH.with(|d| d.set(d.get() + 1));
    let start = std::time::Instant::now();
    let r = f();
    let us = start.elapsed().as_nanos() as f64 / 1000.0;
    imp::DEPTH.with(|d| d.set(d.get() - 1));
    let (reads, patches) = imp::COUNTS.with(|c| c.replace(saved));
    out!("crossings ev=notify screen={screen} cause={cause} changed={changed} callbacks={callbacks} reads={reads} patches={patches} us={us:.1}");
    r
}

/// The language changed: the next notify's cause.
#[inline(always)]
pub fn cause(name: &'static str) {
    if ON {
        imp::CAUSE.with(|c| *c.borrow_mut() = name);
    }
}
