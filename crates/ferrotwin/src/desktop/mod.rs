//! ferrotwin on the desktop (the `unstable-desktop` feature): every `screen!` drawn with GPUI, Zed's
//! GPU-accelerated UI framework, in the app's own process. Linux (X11 and Wayland), macOS and
//! Windows, where GPUI runs.
//!
//! There's no other language here, so nothing crosses a boundary: `ferrotwin build desktop` builds
//! the app crate with `FERROTWIN_DESKTOP` set, each `screen!` then also expands to its view as GPUI
//! elements (ferrotwin-dsl's desktop.rs), and the generated binary
//! (target/ferrotwin/<app>/desktop) opens a window with [`run`]. The view reads the model as the
//! SwiftUI and Compose stores do, through its methods; any change re-renders the window.
//!
//! This module is the runtime those views call: the host the Rust side asks for the UI thread,
//! the navigation and dialogs ([`run`]), and the controls ([`Ui`]).

mod input;

use std::any::Any;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

pub use gpui;
use gpui::prelude::*;
use gpui::{AnyElement, App, Bounds, ClickEvent, Context, Entity, Focusable as _, Hsla, Rgba, SharedString, Window, WindowAppearance, WindowBounds, WindowOptions, div, px, rgba, size};
pub use input::TextInput;

use crate::dialog::{DateRequest, DialogPresenter, DialogRequest};
use crate::navigation::{NavigationHost, NavigationState};
use crate::task::MainLoop;

// ── The app ─────────────────────────────────────────────────────────────────────────────────

/// What makes a screen's view: the function its `screen!` exported.
pub type MakeScreen = fn() -> Screen;

/// What the generated binary knows of the app (its ferrotwin.toml).
pub struct AppInfo {
    pub name: &'static str,
    pub id: &'static str,
    pub version: &'static str,
    pub build: &'static str,
    /// The screen it opens on.
    pub root: &'static str,
    /// Each tab screen and the screens at the root of its tabs.
    pub tabs: &'static [(&'static str, &'static [&'static str])],
    /// Every screen, by name: the function its `screen!` exported for the desktop.
    pub screens: &'static [(&'static str, MakeScreen)],
    /// ferrotwin.toml's `start`, before the first screen.
    pub start: Option<fn()>,
    /// The window's background before a screen draws: the theme's `background`, light and dark.
    pub background: (u32, u32),
}

/// Opens the app's window and runs until it's closed.
pub fn run(app: AppInfo) {
    gpui_platform::application().run(move |cx: &mut App| {
        input::bind_keys(cx);
        let dark = cx.window_appearance().is_dark();
        crate::platform::platform_started(data_dir(app.id).to_string_lossy().into_owned(), locale(), dark, utc_offset_minutes(), cfg!(debug_assertions));
        crate::platform::platform_app(app.version.into(), app.build.into());
        crate::task::task_main_loop(Arc::new(Host));
        crate::dialog::dialog_presenter(Arc::new(Host));
        crate::navigation::navigation_host(Arc::new(Host));
        // The UI thread's side of `Host`: each message from any thread, here, in order.
        let (sender, receiver) = async_channel::unbounded::<Message>();
        let _ = SENDER.set(sender);
        cx.spawn(async move |cx| {
            while let Ok(message) = receiver.recv().await {
                if matches!(message, Message::Wake) {
                    crate::task::task_run_main();
                }
                // What came meanwhile rides on this one frame.
                while let Ok(more) = receiver.try_recv() {
                    if matches!(more, Message::Wake) {
                        crate::task::task_run_main();
                    }
                }
                cx.update(|cx| cx.refresh_windows());
            }
        })
        .detach();
        if let Some(start) = app.start {
            start();
        }
        for (screen, tabs) in app.tabs {
            crate::navigation::navigation_declare_tabs((*screen).into(), tabs.iter().map(|t| (*t).into()).collect());
        }
        crate::navigation::navigation_start(app.root.into());
        let bounds = Bounds::centered(None, size(px(420.), px(820.)), cx);
        let options = WindowOptions { window_bounds: Some(WindowBounds::Windowed(bounds)), ..Default::default() };
        let screens: HashMap<&'static str, MakeScreen> = app.screens.iter().copied().collect();
        let background = app.background;
        // Back, as Android's system back: the screen's `on_back`, else the stack's previous. The
        // screens draw their own Back, as on iOS, where the navigation bar is hidden.
        cx.observe_keystrokes(|event, _, _| {
            if event.keystroke.key == "escape" {
                crate::navigation::navigation_system_back();
            }
        })
        .detach();
        let font = font(cx);
        cx.open_window(options, move |window, cx| {
            window.set_window_title(app.name);
            cx.new(|_| Root { screens, shown: HashMap::new(), background, font })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

/// Where the app keeps its files: the platform's data directory, under the app's id.
fn data_dir(id: &str) -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or(home)
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".local/share"))
    };
    let dir = base.join(id);
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// The user's language, as a BCP 47 tag (`en-US`), from the environment's POSIX locale.
fn locale() -> String {
    let posix = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty())).unwrap_or_default();
    let tag = posix.split(['.', '@']).next().unwrap_or_default().replace('_', "-");
    if tag.is_empty() || tag == "C" || tag == "POSIX" { "en-US".into() } else { tag }
}

/// The local time's offset from UTC. Without a time zone database here: UTC.
fn utc_offset_minutes() -> i32 {
    0
}

// ── The host: what Rust asks of the UI thread ───────────────────────────────────────────────

enum Message {
    /// `task::on_main` has work queued.
    Wake,
    /// Something the window shows changed.
    Refresh,
}

static SENDER: OnceLock<async_channel::Sender<Message>> = OnceLock::new();

fn send(message: Message) {
    if let Some(sender) = SENDER.get() {
        let _ = sender.try_send(message);
    }
}

/// From any thread: the window draws again soon. A screen's observer calls it on every change.
pub fn refresh() {
    send(Message::Refresh);
}

struct Host;

impl MainLoop for Host {
    fn wake(&self) {
        send(Message::Wake);
    }
}

static NAVIGATION: Mutex<Option<NavigationState>> = Mutex::new(None);
static DIALOG: Mutex<Option<DialogRequest>> = Mutex::new(None);

impl NavigationHost for Host {
    fn navigated(&self, state: NavigationState) {
        *NAVIGATION.lock().unwrap_or_else(PoisonError::into_inner) = Some(state);
        refresh();
    }
}

impl DialogPresenter for Host {
    fn present(&self, request: DialogRequest) {
        *DIALOG.lock().unwrap_or_else(PoisonError::into_inner) = Some(request);
        refresh();
    }

    fn present_date(&self, _request: DateRequest) {
        // No date picker on the desktop yet: as if it were cancelled.
        crate::dialog::dialog_date_answered(None);
    }
}

// ── The window ──────────────────────────────────────────────────────────────────────────────

/// GPUI's text on Linux is IBM Plex Sans, which Zed bundles: where it isn't installed, a sans
/// that is, so the weights the screens ask for are there (the fallback face has one).
fn font(cx: &App) -> Option<SharedString> {
    if !cfg!(any(target_os = "linux", target_os = "freebsd")) {
        return None;
    }
    let names = cx.text_system().all_font_names();
    let installed = |family: &str| names.iter().any(|name| name == family);
    if installed("IBM Plex Sans") {
        return None;
    }
    ["Noto Sans", "Cantarell", "Ubuntu", "DejaVu Sans", "Liberation Sans"].into_iter().find(|f| installed(f)).map(SharedString::new_static)
}

/// The window's view: the screen on top of the navigation, with a tab bar under a tab screen's,
/// and a dialog over it.
struct Root {
    screens: HashMap<&'static str, MakeScreen>,
    /// Each entry's screen as it was made, kept while the entry is in the navigation, so what's
    /// typed in a field stays.
    shown: HashMap<String, (Screen, Ui)>,
    background: (u32, u32),
    /// The text's family where the platform's default isn't installed ([`font`]).
    font: Option<SharedString>,
}

impl Root {
    fn entry(&mut self, key: &str, window: &mut Window, cx: &mut App) -> AnyElement {
        let name = key.split('#').next().unwrap_or(key);
        if !self.shown.contains_key(key) {
            let Some(make) = self.screens.get(name) else {
                return div().p(px(16.)).child(format!("No screen named {name}")).into_any_element();
            };
            self.shown.insert(key.to_owned(), (make(), Ui::new(window)));
        }
        let (screen, ui) = self.shown.get_mut(key).expect("made above");
        ui.dark = window.appearance().is_dark();
        (screen.render)(ui, window, cx)
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = window.appearance().is_dark();
        let state = NAVIGATION.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let mut content: Vec<AnyElement> = Vec::new();
        let mut tab_bar = None;
        if let Some(state) = &state {
            // Entries that left the navigation leave with their fields.
            let live: Vec<String> = state.stack.iter().cloned().chain(state.tabs.iter().flat_map(|t| t.stacks.iter().flatten().cloned())).collect();
            self.shown.retain(|key, _| live.contains(key));
            content.push(self.entry(&state.top, window, cx));
            // A tab screen in the stack: its bar, for the one on top.
            if let Some(tabs) = state.tabs.iter().find(|t| state.stack.last() == Some(&t.key)) {
                tab_bar = Some(self.tab_bar(tabs, window, cx));
            }
        }
        let dialog = DIALOG.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let text = if dark { 0xFFF2F2F7 } else { 0xFF1C1B1F };
        div()
            .size_full()
            .flex()
            .flex_col()
            .when_some(self.font.clone(), |root, font| root.font_family(font))
            // The mouse's back button is the system's back (as is Escape, in `run`).
            .on_mouse_down(gpui::MouseButton::Navigate(gpui::NavigationDirection::Back), |_, _, _| {
                crate::navigation::navigation_system_back();
            })
            .bg(argb(if dark { self.background.1 } else { self.background.0 }))
            .text_color(argb(text))
            .child(div().flex_1().flex().flex_col().min_h_0().children(content))
            .children(tab_bar)
            .children(dialog.map(|dialog| dialog_overlay(dialog, dark)))
    }
}

impl Root {
    fn tab_bar(&mut self, tabs: &crate::navigation::NavigationTabs, window: &mut Window, _cx: &mut App) -> AnyElement {
        let dark = window.appearance().is_dark();
        let mut bar = div().flex().flex_row().w_full().border_t_1().border_color(argb(if dark { 0xFF3A3A3C } else { 0xFFD1D1D6 }));
        for (index, stack) in tabs.stacks.iter().enumerate() {
            let name = stack.first().map(|k| k.split('#').next().unwrap_or(k).to_owned()).unwrap_or_default();
            let selected = index as u32 == tabs.selected;
            let key = tabs.key.clone();
            bar = bar.child(
                div()
                    .id(SharedString::from(format!("tab-{index}")))
                    .flex_1()
                    .py(px(12.))
                    .flex()
                    .justify_center()
                    .cursor_pointer()
                    .role(gpui::Role::Tab)
                    .aria_label(SharedString::from(name.clone()))
                    .when(selected, |d| d.font_weight(gpui::FontWeight::BOLD))
                    .child(name)
                    .on_click(move |_, _, _| crate::navigation::navigation_select_tab(key.clone(), index as u32)),
            );
        }
        bar.into_any_element()
    }
}

fn dialog_overlay(dialog: DialogRequest, dark: bool) -> AnyElement {
    let mut buttons = div().flex().flex_row().justify_end().gap(px(8.)).mt(px(16.));
    for (index, button) in dialog.buttons.iter().enumerate() {
        let destructive = button.role == "destructive";
        buttons = buttons.child(
            div()
                .id(SharedString::from(format!("dialog-button-{index}")))
                .px(px(12.))
                .py(px(8.))
                .cursor_pointer()
                .role(gpui::Role::Button)
                .aria_label(SharedString::from(button.label.clone()))
                .text_color(argb(if destructive { 0xFFB3261E } else if dark { 0xFFC4B5FD } else { 0xFF4C2A85 }))
                .child(button.label.clone())
                .on_click(move |_, _, _| {
                    *DIALOG.lock().unwrap_or_else(PoisonError::into_inner) = None;
                    crate::dialog::dialog_answered(index as u32);
                    refresh();
                }),
        );
    }
    div()
        .absolute()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgba(0x00000080))
        // What's under the scrim takes no clicks while the dialog is up.
        .occlude()
        .child(
            div()
                .id("dialog")
                .role(gpui::Role::AlertDialog)
                .aria_label(SharedString::from(dialog.title.clone()))
                .w(px(320.))
                .p(px(24.))
                .rounded(px(16.))
                .bg(argb(if dark { 0xFF2B2930 } else { 0xFFFFFFFF }))
                .flex()
                .flex_col()
                .gap(px(8.))
                .when(!dialog.title.is_empty(), |d| d.child(div().text_size(px(20.)).font_weight(gpui::FontWeight::SEMIBOLD).child(dialog.title.clone())))
                .when(!dialog.message.is_empty(), |d| d.child(dialog.message.clone()))
                .child(buttons),
        )
        .into_any_element()
}

// ── A screen ────────────────────────────────────────────────────────────────────────────────

type Draw = dyn Fn(&mut Ui, &mut Window, &mut App) -> AnyElement;

/// A screen's view: what its `screen!` exported for the desktop makes.
pub struct Screen {
    render: Box<Draw>,
}

impl Screen {
    pub fn new(render: impl Fn(&mut Ui, &mut Window, &mut App) -> AnyElement + 'static) -> Screen {
        Screen { render: Box::new(render) }
    }
}

/// What a screen's view keeps between frames, and the controls it draws with.
pub struct Ui {
    fields: HashMap<String, Entity<TextInput>>,
    /// The window is dark: the theme's dark colors.
    pub dark: bool,
    /// What a screen keeps of its own (a scroll position).
    pub kept: HashMap<String, Box<dyn Any>>,
}

impl Ui {
    fn new(window: &Window) -> Ui {
        Ui { fields: HashMap::new(), dark: window.appearance().is_dark(), kept: HashMap::new() }
    }

    /// A theme color: its light or its dark value, as the window is.
    pub fn color(&self, (light, dark): (u32, u32)) -> Hsla {
        argb(if self.dark { dark } else { light })
    }

    /// A TextField: one line, bound to the model's field (`value`, `set`), with `submit` on Return.
    #[allow(clippy::too_many_arguments)]
    pub fn text_field(
        &mut self,
        id: &str,
        value: String,
        placeholder: &str,
        set: impl Fn(String) + 'static,
        submit: Option<Box<dyn Fn()>>,
        look: &FieldLook,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let input = self.fields.entry(id.to_owned()).or_insert_with(|| cx.new(TextInput::new)).clone();
        let placeholder = SharedString::from(placeholder.to_owned());
        let set: input::Changed = Rc::new(move |text: &str, _: &mut App| set(text.to_owned()));
        let submit: Option<input::Submitted> = submit.map(|submit| Rc::new(move |_: &mut App| submit()) as input::Submitted);
        input.update(cx, |input, cx| {
            input.placeholder = placeholder.clone();
            input.on_change = Some(set);
            input.on_submit = submit;
            input.set_content(&value, cx);
        });
        let focused = input.read(cx).focus_handle(cx).is_focused(window);
        div()
            .id(SharedString::from(id.to_owned()))
            .role(gpui::Role::TextInput)
            .aria_label(placeholder)
            .w_full()
            .min_w(px(200.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(self.color(if focused { look.accent } else { look.border }))
            .bg(self.color(look.fill))
            .line_height(px(22.))
            .text_size(px(16.))
            .child(input)
            .into_any_element()
    }

    /// A Button: its title, tappable.
    pub fn button(&self, id: &str, title: SharedString, kind: ButtonKind, look: &ButtonLook, on_click: impl Fn(&mut App) + 'static) -> gpui::Stateful<gpui::Div> {
        let (fill, ink) = match kind {
            ButtonKind::Prominent => (Some(self.color(look.accent)), self.color(look.on_accent)),
            ButtonKind::Plain => (None, self.color(look.accent)),
            ButtonKind::Destructive => (None, self.color(look.destructive)),
        };
        div()
            .id(SharedString::from(id.to_owned()))
            .role(gpui::Role::Button)
            .aria_label(title.clone())
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .px(px(12.))
            .py(px(8.))
            .min_w(px(58.))
            .min_h(px(40.))
            .rounded(px(20.))
            .when_some(fill, |d, fill| d.bg(fill))
            .text_color(ink)
            .font_weight(gpui::FontWeight::MEDIUM)
            .hover(|d| d.opacity(0.85))
            .child(title)
            .on_click(move |_: &ClickEvent, _, cx| on_click(cx))
    }

    /// A Toggle: its title, then a switch; the whole row toggles.
    pub fn toggle(&self, id: &str, title: SharedString, on: bool, look: &ButtonLook, set: impl Fn(bool) + 'static) -> AnyElement {
        let track = if on { self.color(look.accent) } else { self.color(look.border) };
        div()
            .id(SharedString::from(id.to_owned()))
            .role(gpui::Role::Switch)
            .aria_label(title.clone())
            .aria_toggled(if on { gpui::Toggled::True } else { gpui::Toggled::False })
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.))
            .w_full()
            .py(px(6.))
            .child(div().flex_1().child(title))
            .child(
                div()
                    .w(px(44.))
                    .h(px(24.))
                    .rounded_full()
                    .bg(track)
                    .child(div().size(px(20.)).mt(px(2.)).ml(px(if on { 22. } else { 2. })).rounded_full().bg(gpui::white())),
            )
            .on_click(move |_, _, _| set(!on))
            .into_any_element()
    }

    /// A Slider: a track from `min` to `max`, set by a click or a drag along it, in `step`s.
    #[allow(clippy::too_many_arguments)]
    pub fn slider(&self, id: &str, label: SharedString, value: f64, min: f64, max: f64, step: Option<f64>, words: String, look: &ButtonLook, set: impl Fn(f64) + 'static) -> AnyElement {
        let fraction = if max > min { ((value - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
        let set = Rc::new(set);
        let at = move |x: f32, width: f32| {
            let f = if width > 0.0 { (x / width).clamp(0.0, 1.0) as f64 } else { 0.0 };
            let mut v = min + f * (max - min);
            if let Some(step) = step.filter(|s| *s > 0.0) {
                v = min + ((v - min) / step).round() * step;
            }
            v.clamp(min, max)
        };
        let accent = self.color(look.accent);
        let track = self.color(look.border);
        // Where the track is, from its last frame: a click or a drag is a fraction of it.
        let bounds: Rc<std::cell::Cell<Bounds<gpui::Pixels>>> = Rc::default();
        let (seen, down_at, move_at) = (bounds.clone(), bounds.clone(), bounds);
        let (down, moved) = (set.clone(), set);
        let place = move |bounds: Bounds<gpui::Pixels>, x: gpui::Pixels| at(f32::from(x - bounds.left()), f32::from(bounds.size.width));
        div()
            .id(SharedString::from(id.to_owned()))
            .role(gpui::Role::Slider)
            .aria_label(label)
            .aria_numeric_value(value)
            .aria_min_numeric_value(min)
            .aria_max_numeric_value(max)
            .aria_value(SharedString::from(words))
            .relative()
            .w_full()
            .h(px(28.))
            .flex()
            .items_center()
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(4.))
                    .rounded_full()
                    .bg(track)
                    .child(div().absolute().h_full().w(gpui::relative(fraction as f32)).rounded_full().bg(accent))
                    .child(div().absolute().top(px(-8.)).left(gpui::relative(fraction as f32)).ml(px(-10.)).size(px(20.)).rounded_full().bg(accent)),
            )
            .child(gpui::canvas(move |bounds, _, _| seen.set(bounds), |_, _, _, _| {}).absolute().size_full())
            .on_mouse_down(gpui::MouseButton::Left, move |event, _, _| down(place(down_at.get(), event.position.x)))
            .on_mouse_move(move |event, _, _| {
                if event.dragging() {
                    moved(place(move_at.get(), event.position.x));
                }
            })
            .into_any_element()
    }
}

/// How a Button looks.
#[derive(Clone, Copy, Debug)]
pub enum ButtonKind {
    Prominent,
    Plain,
    Destructive,
}

/// The theme's colors the controls wear, light and dark (ARGB).
pub struct ButtonLook {
    pub accent: (u32, u32),
    pub on_accent: (u32, u32),
    pub destructive: (u32, u32),
    pub border: (u32, u32),
}

/// The theme's colors a TextField wears.
pub struct FieldLook {
    pub accent: (u32, u32),
    pub border: (u32, u32),
    pub fill: (u32, u32),
}

/// An ARGB color (theme.toml's, `0xAARRGGBB`).
pub fn argb(color: u32) -> Hsla {
    let [a, r, g, b] = color.to_be_bytes();
    Rgba { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: a as f32 / 255.0 }.into()
}

trait Dark {
    fn is_dark(&self) -> bool;
}

impl Dark for WindowAppearance {
    fn is_dark(&self) -> bool {
        matches!(self, WindowAppearance::Dark | WindowAppearance::VibrantDark)
    }
}

/// Something the desktop doesn't draw yet, in its place: says so, with what it is.
pub fn unsupported(what: &str, label: Option<String>, height: Option<f64>) -> AnyElement {
    let words = match label {
        Some(label) => format!("{what} ({label}): not on the desktop yet"),
        None => format!("{what}: not on the desktop yet"),
    };
    div()
        .w_full()
        .when_some(height, |d, h| d.h(px(h as f32)))
        .p(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_dashed()
        .border_color(rgba(0x8080807f))
        .text_size(px(12.))
        .text_color(rgba(0x808080ff))
        .child(words)
        .into_any_element()
}

