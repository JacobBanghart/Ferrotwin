# Spike: the desktop, with GPUI (2026-12-15)

Can a `screen!` run on the desktop the way it runs on Android and iOS, from the same source and
with no change to the app? This spike draws every screen with [GPUI](https://www.gpui.rs) (Zed's
UI framework, 0.3 on crates.io), in a window on Linux. macOS and Windows should work the same way
but haven't been tried.

```sh
ferrotwin run desktop --app examples/notes
```

## TL;DR

- **It works for real apps.** examples/notes and examples/navigation run unchanged, as does the
  gallery, which uses every element. Typing, buttons, toggles, sliders, lists, the navigation stack,
  tabs (each with its own stack), lifecycle hooks, the theme's colors and text tokens, and assets
  all work. Dialogs work too, though no example shows one: they were tried with a test change
  that made notes' Clear confirm first. Dark mode is wired to the window's appearance but hasn't
  been looked at.
- **Nothing is translated.** On Android and iOS a screen's view is Kotlin or Swift and its model is
  Rust behind UniFFI. On the desktop the view is Rust too: each `screen!` also expands to a function
  that builds GPUI elements and reads the model through its own methods, in the same process.
  Nothing crosses a boundary, so there are no bindings and no FFI cost.
- **The same seams as the other platforms.** The desktop runtime (`ferrotwin::desktop`) implements
  the same host traits Kotlin and Swift do: `MainLoop`, `NavigationHost` and `DialogPresenter`.
  `ferrotwin::navigation`, `task` and `dialog` don't know which platform they're on.
- **Not drawn yet:** Canvas, Native, Photo, Modal, components with children, and the Picker,
  Segmented and DatePicker inputs. Each shows a placeholder that names it. Layout also needs
  more work (see below).
- **GPUI needs Rust 1.100**, which ferrotwin pins now. The desktop builds with the app's own Rust
  in the app's target directory, and says so plainly if an app's pin is older. The feature is
  `unstable-desktop`, so `cargo test --workspace` and cargo-semver-checks never build GPUI.

| Notes | A note | Navigation: a message | Navigation: a tab | The gallery |
|---|---|---|---|---|
| ![](desktop/notes.png) | ![](desktop/notes-detail.png) | ![](desktop/navigation-message.png) | ![](desktop/navigation-settings.png) | ![](desktop/gallery.png) |

## How it fits together

1. **ferrotwin-dsl's `desktop.rs`** prints the lowered tree (`lower::Lowered`, the same tree
   swift.rs and kotlin.rs print) as Rust that builds GPUI elements:
   - Column and Row become flex divs.
   - `if` and `for` become Rust's own `if` and `for`, pushing children.
   - Fill, padding, margin, size, radius, border, background, opacity, shadow and taps become
     chained style calls.
   - Labels, values and headings become AccessKit roles and labels (GPUI 0.3 has them).
   - Theme colors are baked in as (light, dark) ARGB pairs, as Tokens.kt and Tokens.swift bake them.
2. **The `screen!` macro** always writes that function, inside `ferrotwin::__gpui_view! { … }`.
   With ferrotwin's `unstable-desktop` feature the macro keeps it; without it, the macro drops it.
   So the feature is the one switch: an Android or iOS build never holds a GPUI view, whatever its
   environment, and a build for any OS with the feature has every screen's (what GPUI on iOS would
   need). Cargo rebuilds the app when the feature changes, as for any feature. The function is
   exported by symbol (`__ferrotwin_desktop_<crate>_<Screen>`) because apps declare
   screens in private modules, where no path from outside reaches them.
3. **ferrotwin-cli's `desktop.rs`** writes a binary crate at `target/ferrotwin/<app>/desktop`:
   - It depends on the app crate, and on the very `ferrotwin` package the app resolved, with
     `unstable-desktop` on.
   - It copies in the app's Cargo.lock.
   - Its `main.rs` declares each screen's symbol and calls `ferrotwin::desktop::run` with what
     ferrotwin.toml says: the root, the tabs, `start`, the name and id.
4. **`ferrotwin::desktop`** opens the window:
   - It shows the entry on top of the navigation, keeping each entry's view (and what's typed in
     its fields) while the entry is in a stack.
   - It draws the tab bar under a tab screen and the dialog over everything.
   - Any model change reaches the window through the screen's observer, which asks for a frame.
     Changes that arrive together share one frame.
   - Escape and the mouse's back button are the system back. The screens draw their own Back, as
     on iOS, where ferrotwin hides the navigation bar.

The goldens hold the generated views too: `tests/golden/examples/<app>/<Screen>Screen.desktop.rs`
(formatted by prettyplease), beside the Kotlin and Swift.

## What's missing

- **Canvas.** GPUI on Linux renders through wgpu, as the Canvas does, so a canvas could share the
  window's device. That's the biggest piece, and the notes example's orbit shows only its
  placeholder.
- **Layout fidelity.** The gallery shows the gaps:
  - A Row with a field that fills it overflows the window.
  - A narrow Box wraps its text one letter per line.
  - Box overlays don't lie over the first child yet.
  Compose and SwiftUI each settle these differently, and the desktop needs its own decisions.
- **Controls GPUI doesn't ship.** Picker, Segmented and DatePicker need a menu and a calendar.
  The text field is GPUI's input example, adapted (Apache-2.0); it has no IME composition window,
  word motion or undo yet.
- **Capabilities.** None has a desktop side yet. With no host registered, a capability answers as
  it does on a phone without the feature: notes' Call says "No dialer on this phone".
- **Fonts.** GPUI on Linux asks for IBM Plex Sans, which Zed bundles. Where it isn't installed,
  the runtime picks an installed sans (Noto Sans, Cantarell, …), because the fallback face has only
  one weight and nothing would be bold.

## Running it headless

On a machine with no display (CI, a container), Xvfb and Mesa's lavapipe Vulkan driver are enough
for GPUI to render:

```sh
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json WAYLAND_DISPLAY= \
  xvfb-run -a -s "-screen 0 900x900x24" target/ferrotwin-desktop/debug/notes-desktop
```

The screenshots above were taken that way, with xdotool typing, clicking and dragging.

On Debian or Ubuntu, GPUI's build needs these packages:

```sh
apt install pkg-config libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libx11-xcb-dev \
  libx11-dev libwayland-dev libfontconfig-dev libfreetype-dev libvulkan-dev libzstd-dev
```
