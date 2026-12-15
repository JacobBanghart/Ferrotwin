//! A change the view doesn't show (a timer's tick, a lifecycle hook) crosses nothing back to the
//! stores: they're told only when something they show changed. (A screen with a canvas is told
//! every change, since its shader may read anything: examples/notes/tests/model.rs.)

use std::sync::{Arc, Mutex};

// What `screen!` exports against (see tests/panics.rs).
#[doc(hidden)]
pub struct UniFfiTag;

ferrotwin::screen! {
    pub struct Quiet { count: i32, ticks: i32 }

    impl Quiet {
        fn bump(&mut self) { self.count += 1; }
        fn tick(&mut self) { self.ticks += 1; }
        fn nothing(&mut self) {}
    }

    view {
        Column {
            Text(count)
            Button("Bump", action: bump)
            Button("Tick", action: tick)
            Button("Nothing", action: nothing)
        }
    }
}

#[derive(Default)]
struct Store(Mutex<Vec<Vec<String>>>);

impl QuietObserver for Store {
    fn changed(&self, names: Vec<String>) {
        self.0.lock().unwrap().push(names);
    }
}

#[test]
fn only_a_shown_change_is_told() {
    let model = QuietModel::new();
    let store = Arc::new(Store::default());
    model.observe(store.clone());

    model.tick();
    model.nothing();
    model.update(|state| state.ticks += 1);
    assert!(store.0.lock().unwrap().is_empty(), "nothing shown changed: {:?}", store.0.lock().unwrap());

    model.bump();
    model.tick();
    // The count as the view shows it, formatted in Rust.
    assert_eq!(*store.0.lock().unwrap(), [["expr_count"]]);
}

// A list's rows that a language doesn't change: a new language re-sends nothing.
ferrotwin::screen! {
    pub struct Rows { items: Vec<String> }

    impl Rows {
        fn fill(&mut self) { self.items = vec!["one".into(), "two".into()]; }
    }

    view {
        Column {
            for item in items { Text(item) }
            Button("Fill", action: fill)
        }
    }
}

#[derive(Default)]
struct RowsStore(Mutex<Vec<Vec<String>>>);

impl RowsObserver for RowsStore {
    fn changed(&self, names: Vec<String>) {
        self.0.lock().unwrap().push(names);
    }
}

#[test]
fn a_language_that_changes_no_row_is_not_told() {
    use ferrotwin::i18n::{Catalog, install, set_language};
    install(Catalog::build("en", &["en", "es"], &[("en", &[("t:a", "a")]), ("es", &[("t:a", "a")])]));
    set_language(Some("en"));
    let model = RowsModel::shared();
    model.fill();
    let store = Arc::new(RowsStore::default());
    model.observe(store.clone());

    set_language(Some("es"));

    assert!(store.0.lock().unwrap().is_empty(), "no row changed: {:?}", store.0.lock().unwrap());
}
