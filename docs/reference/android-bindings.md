# Android bindings: JNA or JNI

Kotlin reaches an app's Rust through UniFFI's generated bindings. ferrotwin generates one of two
kinds, per app:

```toml
# ferrotwin.toml
[android]
bindings = "jna"   # or "jni", the default
```

`FERROTWIN_ANDROID_BINDINGS=jna|jni` in the environment overrides it for one command (to try an app,
or every example, on the other kind without editing it). iOS is the same either way.

| | `jni` (default) | `jna` |
|---|---|---|
| Generator | `uniffi-bindgen-kotlin-jni` (experimental upstream), from the crates' Rust sources | UniFFI's Kotlin bindings, from the built library's metadata |
| A call into Rust | an `external` function bound by `System.loadLibrary`, nothing registered at launch | through JNA: a `Native.register` of every function of a component the first time the app uses it |
| Rust calling Kotlin (a capability's platform, an observer) | JNI, with the class and method found once and kept | JNA callbacks; a Rust thread is attached and detached on every call |
| What the APK carries | no JNA; R8 keeps the classes Rust finds by name | JNA (`libjnidispatch.so` and its classes), R8 rules for its reflection |
| The app's library | the app crate's cdylib, with the JNI scaffolding (`Java_…` functions) compiled into it | the app crate's cdylib |

docs/spikes/uniffi-jni.md has what each costs (per call, startup, size, memory) and how they
compare with a hand-written Kotlin app. JNI is the default: a call is 5–9× cheaper, one carrying a
String 30–100×, a callback 50–150×; the app starts sooner with less memory, and in one app's flows
its stores spent a third of JNA's time on the main thread (the batched-crossings spike, #8). What it costs: the APK is ~350 KB bigger (UniFFI's C
scaffolding stays in beside the JNI one), and a list of 100 or more records lifts 20–30% slower.
JNA is there for an app JNI can't build yet (below).

## What JNI asks of an app

The JNI generator parses the crates' sources rather than reading the compiled library, so:

- **Exports are written out, or come from `screen!`.** An item a macro or a build script makes
  (`include!(concat!(env!("OUT_DIR"), …))`, a `macro_rules!` that writes a `#[uniffi::export]`)
  isn't seen; the build fails naming the type it couldn't find. `screen!` is the exception: the
  CLI expands every `screen!` for the generator (`target/ferrotwin/<app>/jni/expanded/`). A build script
  that generates a UniFFI type writes it into `src/` instead (ignored by git) and the crate declares
  it as a module.
- **The app crate depends on every UniFFI crate in it directly**: the scaffolding names their
  types, and it's compiled in the app crate. Capability crates the app uses are direct
  dependencies already; the CLI names any that isn't.
- **Each exported item is `pub`.** Modules may be private (`mod contacts;`): the scaffolding is
  inside the crate.

## How it's built

`ferrotwin build android` with JNI bindings:

1. builds the host library (for iOS's Swift bindings, as always);
2. runs the JNI generator on the app crate (with its `screen!`s expanded) and every UniFFI crate
   under it, writing the Kotlin bindings into the `:bindings` module and the Rust scaffolding to
   `target/ferrotwin/<app>/jni/scaffolding.rs`. Every crate's bindings load the app's library,
   whatever its uniffi.toml's `cdylib_name`;
3. builds the app's library with `FERROTWIN_JNI_SCAFFOLDING` naming that file; the app's root
   `screen!` (ferrotwin.toml's `root`) includes it. The scaffolding's runtime comes through `ferrotwin`,
   which also finds the app's classes from threads Rust started (the generator's runtime 0.33.0
   can't: a capability answering from a Rust thread would panic);
4. writes the Gradle project without JNA, with R8 rules for what Rust finds by name.
