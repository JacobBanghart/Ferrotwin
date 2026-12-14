//! A benchmark app for the batched-crossings spike (docs/spikes/batched-crossings.md): one screen
//! the size and shape of a real app's busier screens (24 shown values and a list of records),
//! and on-device probes (android/kotlin/CrossingsBench.kt) that time what its store costs: being
//! made, an action that changes nothing, one value or eight, a keystroke, and list changes.
//! Built twice, re-reading value by value (the default) and with `TWINUI_CROSSINGS=frames`.

uniffi::setup_scaffolding!();

twinui::screen! {
    pub struct Crossings {
        title: String,
        subtitle: String,
        name: String,
        phone: String,
        email: String,
        street: String,
        city: String,
        note: String,
        hint: Option<String>,
        error: Option<String>,
        badge: Option<String>,
        active: bool,
        muted: bool,
        expanded: bool,
        count: i32,
        level: f64,
        draft: String,
        rows: Vec<Row>,
        made: u32,
        ticks: u32,
    }

    /// One contact-like row.
    pub struct Row {
        pub id: String,
        pub name: String,
        pub phone: String,
        pub relation: Option<String>,
        pub primary: bool,
    }

    impl Crossings {
        /// An action that changes nothing the view shows (a lifecycle hook, a timer's tick).
        fn nothing(&mut self) {
            self.ticks += 1;
        }

        /// One String changes.
        fn bump_one(&mut self) {
            self.ticks += 1;
            self.title = format!("Title {}", self.ticks);
        }

        /// Two Strings change.
        fn bump_two(&mut self) {
            self.ticks += 1;
            self.title = format!("Title {}", self.ticks);
            self.subtitle = format!("Subtitle {}", self.ticks);
        }

        /// Eight values change: five Strings, an Option, a bool and a number.
        fn bump_eight(&mut self) {
            self.ticks += 1;
            let t = self.ticks;
            self.title = format!("Title {t}");
            self.subtitle = format!("Subtitle {t}");
            self.name = format!("Name {t}");
            self.phone = format!("+1 555 {:04}", t % 10_000);
            self.city = format!("City {t}");
            self.hint = Some(format!("Hint {t}"));
            self.active = !self.active;
            self.count = t as i32;
        }

        fn rows_10(&mut self) {
            self.load(10);
        }

        fn rows_100(&mut self) {
            self.load(100);
        }

        fn rows_1k(&mut self) {
            self.load(1_000);
        }

        fn load(&mut self, n: u32) {
            self.rows = (self.made..self.made + n).map(row).collect();
            self.made += n;
        }

        /// One row changes.
        fn toggle(&mut self, index: u32) {
            if let Some(row) = self.rows.get_mut(index as usize) {
                row.primary = !row.primary;
            }
        }

        fn greeting(&self) -> String {
            format!("Hello, {}", self.name)
        }

        fn summary(&self) -> String {
            format!("{} rows", self.rows.len())
        }

        fn status(&self) -> String {
            if self.active { "Active".into() } else { "Idle".into() }
        }

        fn draft_length(&self) -> String {
            format!("{} characters", self.draft.chars().count())
        }
    }

    view {
        List(rows, key: id) |row, index| {
            header(gap: 4) {
                Text(title, style: headline)
                Text(subtitle)
                Text(name)
                Text(phone)
                Text(email)
                Text(street)
                Text(city)
                TextField(note, placeholder: "Note")
                Text(hint)
                Text(error)
                Text(badge)
                Toggle("Active", bind: active)
                Toggle("Muted", bind: muted)
                Toggle("Expanded", bind: expanded)
                Text(count)
                Text(level)
                TextField(draft, placeholder: "Type")
                Text(greeting)
                Text(summary)
                Text(status)
                Text(draft_length)
                Row(gap: 4) {
                    Button("Nothing", action: nothing, style: plain)
                    Button("One", action: bump_one, style: plain)
                    Button("Two", action: bump_two, style: plain)
                    Button("Eight", action: bump_eight, style: plain)
                    Button("10", action: rows_10, style: plain)
                    Button("100", action: rows_100, style: plain)
                    Button("1k", action: rows_1k, style: plain)
                }
                Native("CrossingsBench")
            }
            Text(row.name, fill: true)
            Text(row.phone)
            Text(row.relation)
            if row.primary {
                Text("★")
            }
            Button("★", action: toggle(index), style: plain, label: "Primary")
        }
    }
}

/// The `n`th row ever made.
pub fn row(n: u32) -> Row {
    Row {
        id: format!("row-{n:06}"),
        name: format!("Contact number {n}"),
        phone: format!("+1 555 {:04}", n % 10_000),
        relation: (n % 3 != 0).then(|| "Friend".to_string()),
        primary: n % 7 == 0,
    }
}
