//! Every example app's screens, as the CLI generates them (Compose and SwiftUI, the desktop's
//! GPUI view, and the theme's Tokens), held to golden files under tests/golden/examples/<app>/. An emitter change shows up
//! as a diff of what each real app gets, so it's reviewed as one, and an app upgrading ferrotwin can
//! read what changed in its generated code. `FERROTWIN_BLESS=1 cargo test -p ferrotwin-dsl` rewrites
//! them after an intended change; say why in the commit.

use std::path::{Path, PathBuf};

use syn::visit::Visit;

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// Every `screen!` in an app crate's src/, in file order, as the CLI finds them.
fn screens(app: &Path) -> Vec<ferrotwin_dsl::Screen> {
    let mut files = Vec::new();
    let mut dirs = vec![app.join("src")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    #[derive(Default)]
    struct Finder(Vec<proc_macro2::TokenStream>);
    impl<'a> Visit<'a> for Finder {
        fn visit_item_macro(&mut self, item: &'a syn::ItemMacro) {
            if item.mac.path.segments.last().is_some_and(|s| s.ident == "screen") {
                self.0.push(item.mac.tokens.clone());
            }
        }
    }
    let mut screens = Vec::new();
    for file in files {
        let syntax = syn::parse_file(&std::fs::read_to_string(&file).unwrap()).unwrap();
        let mut finder = Finder::default();
        finder.visit_file(&syntax);
        for tokens in finder.0 {
            screens.push(ferrotwin_dsl::parse_screen(tokens, Some(app)).unwrap_or_else(|e| panic!("{}: {e}", file.display())));
        }
    }
    screens
}

/// What the CLI passes the Kotlin emitter: the app id from ferrotwin.toml, the library's name.
fn kotlin_options(app: &Path) -> ferrotwin_dsl::KotlinOptions {
    let config: toml::Table = std::fs::read_to_string(app.join("ferrotwin.toml")).unwrap().parse().unwrap();
    let id = config["app"]["id"].as_str().unwrap().to_string();
    let manifest: toml::Table = std::fs::read_to_string(app.join("Cargo.toml")).unwrap().parse().unwrap();
    let lib = manifest["lib"]["name"].as_str().unwrap().replace('-', "_");
    ferrotwin_dsl::KotlinOptions { package: id, bindings_package: format!("uniffi.{lib}"), library: lib, views: Default::default() }
}

#[test]
fn every_example_screen_matches_its_golden() {
    let bless = std::env::var_os("FERROTWIN_BLESS").is_some();
    let mut differ = Vec::new();
    let mut apps: Vec<PathBuf> = std::fs::read_dir(examples()).unwrap().map(|e| e.unwrap().path()).filter(|p| p.join("ferrotwin.toml").is_file()).collect();
    apps.sort();
    assert!(apps.len() >= 4, "examples/ wasn't read: {apps:?}");
    for app in apps {
        let name = app.file_name().unwrap().to_string_lossy().into_owned();
        let goldens = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/examples").join(&name);
        let options = kotlin_options(&app);
        let theme = ferrotwin_dsl::theme::Theme::load(&app).unwrap();
        let mut outputs = vec![
            ("Tokens.kt".to_string(), ferrotwin_dsl::theme::emit_kotlin(&theme, &options.package)),
            ("Tokens.swift".to_string(), ferrotwin_dsl::theme::emit_swift(&theme)),
        ];
        for screen in screens(&app) {
            outputs.push((format!("{}Screen.kt", screen.name), ferrotwin_dsl::kotlin::emit(&screen, &options)));
            outputs.push((format!("{}Screen.swift", screen.name), ferrotwin_dsl::swift::emit(&screen)));
            let desktop = ferrotwin_dsl::desktop::emit(&screen, Some(&app), &options.library);
            let desktop = prettyplease::unparse(&syn::parse2(desktop).unwrap_or_else(|e| panic!("{name}'s {}: the desktop view isn't Rust: {e}", screen.name)));
            outputs.push((format!("{}Screen.desktop.rs", screen.name), desktop));
        }
        if bless {
            let _ = std::fs::remove_dir_all(&goldens);
            std::fs::create_dir_all(&goldens).unwrap();
        }
        for (file, actual) in &outputs {
            let path = goldens.join(file);
            if bless {
                std::fs::write(&path, actual).unwrap();
            } else if std::fs::read_to_string(&path).ok().as_deref() != Some(actual.as_str()) {
                differ.push(format!("{name}/{file}"));
            }
        }
        // A golden for a screen that's gone.
        for entry in std::fs::read_dir(&goldens).into_iter().flatten() {
            let file = entry.unwrap().file_name().to_string_lossy().into_owned();
            if !outputs.iter().any(|(f, _)| *f == file) {
                differ.push(format!("{name}/{file} (no such screen now)"));
            }
        }
    }
    assert!(
        differ.is_empty(),
        "the generated code differs from tests/golden/examples for:\n  {}\nIf intended: FERROTWIN_BLESS=1 cargo test -p ferrotwin-dsl, and git diff shows what each app gets",
        differ.join("\n  ")
    );
}
