# ferrotwin-apps

The other apps on the phone: whether one is installed, its name, the apps with a launcher icon,
and starting one. iOS can't list or start other apps by id.

**Android only.** An iOS build that depends on it stops with a compile error. An app for both
platforms takes it under `[target.'cfg(not(target_os = "ios"))'.dependencies]` and calls it under
`#[cfg(not(target_os = "ios"))]` ([using-ferrotwin.md](../using-ferrotwin.md#android-only-capabilities)).

## Setting it up

No ferrotwin.toml keys. The crate's manifest declares a `<queries>` intent for launcher activities
(Android 11+ package visibility), so every app with a launcher icon is visible without
`QUERY_ALL_PACKAGES`. An app without one reads as not installed.

## The API

| | |
|---|---|
| `installed(package) -> Option<InstalledApp>` | `package_name` and `label` (the launcher's name) |
| `label(package) -> Option<String>` | the name alone |
| `launcher_apps() -> Vec<InstalledApp>` | every launcher app, this one included, sorted by label |
| `launch(package) -> Result<(), AppsError>` | its launcher activity in a new task (`getLaunchIntentForPackage`) |
| `view(url, package) -> Result<(), AppsError>` | `ACTION_VIEW` in a new task, restricted to `package` when given |

Errors: `NotFound` (no app, no launcher activity, nothing handles the link), `Denied`,
`Unavailable`, `Failed { message }`.

## Starting from the background

Android lets a background app start an activity only with a bound accessibility service, the
assistant role or a visible window; otherwise it can drop the start without an error.
