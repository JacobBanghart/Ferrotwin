//! Mistakes inside a crate's shared components (src/components.rs), and one at a use: each is
//! reported at its own line, in the file it's in. Pinned in ../component-errors.stderr
//! (tests/component_errors.rs builds this crate).

uniffi::setup_scaffolding!();

mod components;

/// Uses a component whose body names a text style the app doesn't have.
mod uses_badge {
    ferrotwin::screen! {
        pub struct UsesBadge { count: u32 }
        view { Column { Text("Contacts") Badge(words: "new") } }
    }
}

/// Uses a component whose body has an attribute no Text takes, inside a slot's chrome.
mod uses_section {
    ferrotwin::screen! {
        pub struct UsesSection { name: String }
        view { Column { Section(heading: "Profile") { Text(name) } } }
    }
}

/// A component that's fine, given a parameter it doesn't have: the use's line.
mod wrong_use {
    ferrotwin::screen! {
        pub struct WrongUse { name: String }
        view { Column { Fine(title: "Name", subtitle: "x") } }
    }
}

/// A screen that's fine beside them: no errors of its own.
mod fine {
    ferrotwin::screen! {
        pub struct FineScreen { name: String }
        view { Column { Fine(title: "Name") Text(name) } }
    }
}
