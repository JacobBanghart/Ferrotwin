# ferrotwin-web

Web pages without leaving the app: the system's in-app browser, for terms, a help article or a
receipt. iOS's `SFSafariViewController`; Android's Custom Tabs (`androidx.browser`) in the user's
default browser if it has them, else in one that does, or the browser itself where none has them.

An embedded web view inside a screen, with a bridge to Rust, is planned
(docs/contributing/capabilities/web-view.md, part 2); this is part 1.

## Setting it up

```toml
# Cargo.toml
ferrotwin-web = { git = "https://github.com/JacobBanghart/ferrotwin", tag = "v0.5.0" }
```

No ferrotwin.toml keys, no permission on either platform. The crate's Android manifest declares
`<queries>` for the browsers that have Custom Tabs (it picks one of them) and for those that open
`https:` links (so it can tell whether the default browser is one), which Android 11 and later need
for the app to see them. It depends on `androidx.browser`.

## The API

```rust
use ferrotwin_web::{browse, WebClosed, WebError};

fn open_terms(&mut self) {
    browse("https://example.com/terms", |result| {
        AboutModel::shared().update(|s| s.read_terms = result.is_ok());
    });
}
```

| | |
|---|---|
| `browse(url, answer)` | shows the page; `answer` gets `Result<WebClosed, WebError>` on the UI thread, outside any action, never before `browse` returns |

How it ends, by platform:

| | Android | iOS |
|---|---|---|
| Shown | `Ok(HandedOff)` as the tab opens: Custom Tabs report no closing | — |
| Closed (Done, or swiped away) | — | `Ok(Closed)` |

Errors:
- `NotWeb`: not an `https:` or `http:` URL with a host.
- `Busy`: a browser from an earlier call is up (iOS), or on Android not yet opened (two calls in one
  action). It keeps its answer. Android's slot frees as the tab opens, so a double tap whose taps
  both land opens two tabs, one over the other.
- `Unavailable`: no platform installed, no screen in front to show it from (on Android, the app in
  the background too: Android starts nothing from there), or no browser on the phone.
- `Failed { message }`: anything else.

What Rust checks (the URL, a platform, one browser at a time) is answered at once, without a
browser. The URL is trimmed first, and its scheme lower-cased.

## Which to use: `browse` or ferrotwin-links' `open`

- `browse` keeps the user in the app: the page sits over the screen, and Done (iOS) or Back
  (Android) returns to it.
- `ferrotwin_links::open` hands a URL to the app the platform picks for it: the browser for a web
  page, the dialer for `tel:`, Mail for `mailto:`. The user leaves the app.

Sign-in is neither: it goes through an auth session, never a page shown here.

## What differs

- **Cookies and sign-ins:** Android's Custom Tab is the user's browser, with its cookies and saved
  sign-ins. iOS's `SFSafariViewController` has Safari's autofill and Reader, but its cookies and
  website data are its own, apart from Safari's (iOS 11 and later).
- **Look:** Android's toolbar follows the system's light or dark scheme and shows the page title.
  The app's theme colour isn't applied (spec deviation). iOS shows Done and the page's address.
- **No browser with Custom Tabs (Android):** the browser itself opens the page (`ACTION_VIEW`). It
  answers `HandedOff` all the same, and the user leaves the app.
- **A fresh phone's Chrome** asks about an account the first time a tab opens.

## What survives what

- The app in the background with the browser up: iOS answers `Closed` when the user comes back and
  closes it; Android answered as it opened.
- The process ended while the browser is up: the answer is lost with Rust's state (iOS), and
  nothing reports it after the restart. Android's answer came before.

## Store review and privacy

Nothing specific. The crate collects nothing; the pages shown are the app's choice, and the app's
privacy labels cover what they do.

## Testing an app that uses it

Install a fake platform in the model tests: it records each browser and answers with
`browse_finished(id, closed)` or `browse_failed(id, error)`.

```rust
struct Phone { browsers: Mutex<Vec<(u64, String)>> }

impl ferrotwin_web::WebPlatform for Phone {
    fn browse(&self, id: u64, url: String) {
        self.browsers.lock().unwrap().push((id, url));
    }
}
```

examples/capabilities has "Open a page" and "Open a file" (a `file:` URL, refused in Rust), in its
model tests (`tests/model.rs`) and in a Maestro flow (`flows/web.yaml`). The flow opens the page,
waits for the toolbar's address, goes back and checks the answer.
