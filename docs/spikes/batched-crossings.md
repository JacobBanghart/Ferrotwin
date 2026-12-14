# Spike: fewer, bigger crossings (batched frames)

Discord's Rust mobile client (Phoenix) drives native views from a Rust core through a few entry
points that carry batched binary frames, with integer ids from a generated name table instead of
names. This spike asks whether that idea pays in twinui, which crosses more often
with smaller calls, and where. It keeps what twinui is: generated Compose and SwiftUI (no view tree
at run time), synchronous change propagation on the UI thread (so a TextField keeps its IME
composition), and types checked at compile time.

Android only. iOS's stores weren't touched (the Mac was offline); they keep re-reading.

## TL;DR

- **Batching works on counts:** sending each change as one frame of the values that changed,
  and making a store from one frame, takes the production app's crossings from 5,326 to 2,101
  over its 14 flows (−61%). Half of today's callbacks carry nothing (a change nothing on screen
  shows) and 27% of the crossings are re-reads while stores are made.
- **In the app it halves the time spent telling stores, on both bindings.** Four of the app's
  flows, release builds: the main thread's time in change callbacks (callback, re-reads, state
  writes) falls from 173 to 89 ms on JNA and from 60 to 22 ms on JNI. A change that shows
  something: median 428 → 352 µs on JNA, 156 → 79 µs on JNI. A change that shows nothing (half of
  them) costs 252 µs on JNA and 18 µs on JNI today, and nothing with frames.
- **Still microseconds per tap.** The biggest single saving is ~250 µs on JNA; a 60 Hz frame is
  16,700 µs. On the store bench (hot loops) JNI's costs were already 2–15 µs, and frames take
  1–8 µs off; the app's per-crossing costs are ~10× the bench's, since each tap finds JNA and the
  JIT cold.
- **Lists are where it's closest to visible, and it's JNI's:** a list of records crosses ~30%
  faster in a frame (1,000 rows 2,017 → 1,379 µs), which removes JNI's one regression against JNA
  (uniffi-jni.md) and leaves JNI ahead of JNA on every probe.
- **No startup change shows** in the app (30 interleaved cold launches per variant; every 95%
  interval straddles zero). Frames remove 206 natives and 15 KB from the APK.
- **The one measured loss** (a keystroke on JNA, +15 µs on the bench) turned out to be the
  benchmark's order (JNA warming up), not a steady cost; the same keystroke later in the process
  is 12% faster.
- **Recommendation:** take the cheap half now: no callback when nothing shown changed (a third of
  JNA's time telling stores, a quarter of JNI's; works for Swift too, no wire format). Switch the
  default to JNI (worth ~50 ms at launch here, and 3× less time telling stores). Hold full frames
  until a screen needs them, or do them with Swift in one go. See the end.

## How twinui crosses today

A screen is a UniFFI object (`<Screen>Model`). Its Compose store (generated) mirrors every value the
view shows in snapshot state:

- **Store made** (a screen pushed, the app launched): one getter call per value the view shows,
  one `<list>_patch` per list, then `observe`.
- **An action or a setter** (a tap, a keystroke): one call into Rust. Rust snapshots the shown
  values before and after, and calls the store's observer back with the names that changed
  (`changed(names: List<String>)`), even when none did. The store then calls one getter per name,
  and one `_patch` per list that changed.
- **A change from elsewhere** (another screen's action, finished background work): the same
  callback, posted to the main thread when it comes from another thread.

So a tap that changes eight values is 1 + 1 + 8 = 10 crossings, and making a store for a screen
with 25 values is 26 or 27.

## Where the crossings are (a production app's flows)

The production app twinui was proven on (13 screens, 205 shown values, twinui v0.4.0) was built
with a crossing tracer (`TWINUI_TRACE_CROSSINGS`, crates/twinui/src/crossings.rs: compiled out
unless set), and its 14 Maestro flows were run unchanged, each on a fresh emulator. Every crossing
between the stores and the models was counted; `scripts/spike/crossings-report` sums the log. The
last column is the same work as the prototype below would cross it.

| | count |
|---|---:|
| changes told to a store | 1,320 |
| … of them changing nothing the view shows | 652 |
| stores made (each flow restarts the app several times) | 128 |
| re-reads while stores were made | 1,425 |
| re-reads after changes | 1,154 |
| **crossings, today** | **5,326** |
| **crossings, with frames** | **2,101** (−61%) |

Per flow, crossings fell by 52% to 71%.

What that says:

- **Half the changes change nothing on screen** (652 of 1,320), and each still costs a callback.
  The commonest: a countdown's tick each second, the action a TextField runs after every
  keystroke (the setter is one change, the action a second, empty one), and lifecycle hooks
  (`on_enter` and the like).
- **Making stores is the biggest block of re-reads** (1,425, 27% of all crossings). A store is made
  once per process per screen (stores are shared and outlive activities), so this is launch and
  first visits. The app's stores take 1 to 39 reads to make; the first screen 22, the three
  largest 39, 34 and 32.
- **After a change, re-reads are few**: median 1, 90th percentile 1, the most 17 (the first
  screen's load on entering). Typing a character is a setter, its callback, one re-read, then the
  keystroke action and its empty callback: 5 crossings, 3 with frames.
- **Nothing in these flows changed a screen from another thread** (0 posted re-reads): every change
  came back on the UI thread, inside the call that made it.

Batching these as frames removes 61% of the crossings: all the re-reads, and the empty callbacks.
What's left is one call per action or setter and one callback per change that shows something.

## What they cost (examples/crossings)

`examples/crossings` is one screen shaped like the app's busier ones: 24 shown values (eight
Strings, three Options, three Toggles, two numbers, a TextField, four methods) and a List of
contact-like records. Its probes (android/kotlin/CrossingsBench.kt) run on the main thread, where
the app's stores live, each the median of 15 batches of ~20 ms, and time what the generated store
costs end to end: the call into Rust, the callback, the re-reads or the frame, and the store's
snapshot-state writes. Release builds with R8, the API 36 x86_64 emulator (twinui-pixel7) on the
host. Four builds of the same app: re-reading (`names`, today) or frames, on JNA (the default)
or JNI, installed in turn, interleaved, a fresh process each; the figure is the median of 5
processes' medians, in µs, with the range of the five.

| probe | names, JNA | frames, JNA | names, JNI | frames, JNI | frames vs names, JNA | frames vs names, JNI |
|---|---:|---:|---:|---:|---:|---:|
| store made (24 values, empty list) | 266.0 (247–547) | 29.2 (27–41) | 11.3 (10–13) | 9.7 (9–10) | −236.8 (−89%) | −1.5 (−14%) |
| action, nothing shown changes | 29.8 (29–47) | 2.0 (2–2) | 2.6 (3–3) | 1.5 (1–2) | −27.8 (−93%) | −1.1 (−42%) |
| action, one String | 50.2 (41–124) | 38.3 (35–40) | 4.3 (4–4) | 2.9 (3–3) | −11.9 (−24%) | −1.4 (−33%) |
| action, eight values | 196.2 (145–233) | 53.9 (39–57) | 14.8 (14–17) | 6.7 (6–8) | −142.4 (−73%) | −8.1 (−55%) |
| keystroke (setter; 2 values change) | 55.2 (52–104) | 69.8 (64–331) | 5.4 (5–6) | 4.1 (4–5) | **+14.6 (+26%)**, see below | −1.4 (−25%) |
| list replaced, 10 rows | 65.4 (54–128) | 59.5 (43–79) | 26.2 (26–30) | 18.7 (18–22) | −5.9 (−9%) | −7.5 (−29%) |
| list replaced, 100 rows | 208.3 (203–486) | 186.5 (177–280) | 205.4 (202–209) | 142.1 (139–170) | −21.8 (−10%) | −63.3 (−31%) |
| list replaced, 1,000 rows | 1,653 (1,618–3,188) | 1,604 (1,509–3,065) | 2,017 (1,994–2,036) | 1,379 (1,341–1,405) | −49 (−3%) | **−638 (−32%)** |
| one row of 1,000 toggled | 67.0 (64–112) | 58.2 (52–89) | 32.5 (32–36) | 28.3 (28–30) | −8.8 (−13%) | −4.2 (−13%) |

**The keystroke on JNA, the one loss.** It held over 11 rounds (median 54 → 70 µs) while a
one-value action won, so it was taken apart with three more probes, 6 rounds each: the same
keystroke run later in the process is faster with frames (52 → 46 µs), a setter that changes one
value too (55 → 45), an action that changes two (46 → 29), and the first keystroke probe came out
even (57 → 60). The first setter in a process pays for warming JNA's String-argument path, and
the frames process gets there colder: by then it has made thousands fewer JNA callbacks (its
"nothing" probe makes none). So it's an order effect of the benchmark, not a steady-state cost; a
keystroke in a real session is in the second group.

What the table says:

- **On JNA (the default) frames pay where there are many values:** making a store 9× cheaper
  (−237 µs for 24 values), a change of eight values 3.6× (−142 µs), and an action that changes
  nothing 15× (it no longer calls back at all). A one-value change saves less (−12 µs): the
  callback is now the whole cost.
- **On JNI everything was already cheap** (a store 11 µs, an eight-value change 15 µs). Frames
  take 1–8 µs off those: real, invisible.
- **Lists:** on JNI a list of records now crosses 30% faster than before, and faster than on JNA
  either way: 1,000 rows 2,017 → 1,379 µs, against JNA's 1,653. That removes JNI's one regression
  (uniffi-jni.md: "a list of 100 or more records lifts 20–30% slower with JNI"). On JNA lists gain
  little (3–10%): JNA's own lift was already a bulk read of one buffer, which is what a frame is.

## Options

Each keeps the compile-time model, the UI thread and the types; they differ in what crosses.

1. **One frame per change (prototyped).** Rust already holds the values that changed (it compares
   snapshots to name them). Instead of naming them and having the store call back for each, it
   writes them into one binary frame and passes that in the callback; the store reads them in
   order. Making a store is one call, `observeFrames`, that returns a frame of everything. A change
   is the action's call and one callback, however many values it touched.
2. **Lists in the same frame (prototyped, part of 1).** A list's splices and the rows they insert
   go in the frame, written by generated Rust and read by generated Kotlin, instead of a UniFFI
   record (`<Screen><List>Patch`) lifted by the bindings. This is where JNI's list lift was 25%
   slower than JNA's (uniffi-jni.md).
3. **A generated id table instead of a method per value (part of 1).** In a frame a value is its
   id: its place among the values the view shows, fields then methods, as the checker lists them.
   Rust's encoder and Kotlin's decoder are printed from the same checked `Screen`, so the two sides
   agree by construction, and a value's type decides how it's written and read, with no tag on the
   wire. The getters stay (Swift and tests use them); on Android, R8 drops the ones the store no
   longer calls, and their natives with them.
4. **No callback when nothing shown changed (prototyped).** In the app's flows most changes
   change nothing the view shows (a timer's tick, `on_enter`, the action a TextField runs after
   each keystroke), and each still costs a callback with an empty list. A frame is sent only when a
   value changed, or the screen has a Canvas (which is woken by any change).
5. **The action returns its frame (not prototyped).** The callback is the one crossing 1 keeps per
   change. An action could return the frame to the store that called it, and Rust would call back
   only the other observers. That's one crossing per tap instead of two. It needs the store to say
   which observer it is (or the model to know it has only one), and every action call site in the
   generated Kotlin changes. Worth it only on JNA, where a callback is ~14 µs; with JNI it's
   0.13 µs.
6. **Phoenix's shape: one entry point each way, every call a frame (rejected).** A single
   `dispatch(bytes)` for every action and setter, a generated id per action. Actions are already
   one crossing each, so this saves no crossings; it would replace UniFFI's typed calls with a
   hand-written ABI on both platforms, and with JNI a typed call costs 34–56 ns anyway.
7. **Asynchronous batches, posted to the UI thread (rejected).** Phoenix applies its op batches
   with an async Message, so the UI can be a frame behind Rust. twinui's TextField depends on the
   change coming back before the setter returns (IME composition), and its whole model is that
   the store is never behind Rust on the UI thread.

## The prototype: one frame per change

Behind a switch, so both stores can be built from the same Rust: the model always offers both
observers, and `TWINUI_CROSSINGS=frames` (read by the CLI) prints the frame store instead of the
re-reading one. Swift is untouched.

**Rust (rust.rs, generated per screen).** The snapshot's `changed_since` now returns ids, not
names; `NAMES` maps them back for the old observers. `encode` writes a frame from the snapshot
taken after the change (every value is already cloned there), and each list's patch from its
shadow (twinui::list) since the version before the change. New on the model:

- `observe_frames(observer) -> Vec<u8>`: a full frame and, under the same locks, the observer
  added, so it misses no change and gets none twice;
- `frame_snapshot() -> Vec<u8>`: a full frame, for a store that missed one;
- `<Screen>FrameObserver::changed(frame: Vec<u8>)`, a UniFFI callback interface.

Frames are numbered (`seq`) under the state's lock and sent outside it, like today's callback. Two
threads changing the same screen at once can send them out of order; a store that sees a gap
asks for `frame_snapshot()` and goes on from there.

**The wire (twinui::frame, TwinFrame.kt).** Little-endian: `seq: u64`, `full: u8`, then
`id: u16` and the value, to the end. A String is a `u32` length and UTF-8; an Option a `u8` and the
value; a list a patch: `reset: u8`, the splices (`count`, then `at`, `remove`, `insert`), the
items; a record its fields in order. No names, no type tags, no per-value allocation in Rust
beyond the one buffer.

**Kotlin (kotlin.rs `frame_store`).** The store's values start at their type's default and are
set from `observeFrames(this)` in `init`. `changed(frame)` applies at once on the main thread
(an action, a keystroke: the TextField keeps its composition) and is posted, in order, from any
other thread, as the names store's refresh is. `apply` is a generated `when (id)` that reads each
value with the reader its type needs; a list's patch is applied to the current list, so rows that
didn't change stay the same objects and Compose skips them.

What a store reads per change in a frame:

```
seq 0x2a  full 0 │ id 0  len 8 "Title 42"   │ id 11  01 │ id 15  reset 0  1 splice (3, 1, 1)  1 item: "row-000003" …
```

Tests: examples/crossings/tests/frames.rs reads frames back as the store does (a store made from
one full frame, each change one frame of exactly the ids that changed, nothing sent for a change
the view doesn't show, a list toggle as one splice); twinui's frame.rs has the byte layout.

## Results in the app

The production app, release builds with R8 for x86_64, four ways: re-reading or frames, JNA or
JNI (`scripts/spike/app-variants`).

**Size.** Frames drop 206 native methods from the dex in both bindings (the getters the stores no
longer call, which R8 now removes, and the list-patch records), and the app's library is the same
size (the Rust side has both paths; a real change would drop the getters' scaffolding too).

| | APK | dex | natives in the dex | app library |
|---|---:|---:|---:|---:|
| names, JNA (today) | 7,311,116 | 4,111,020 | 1,383 | 4,653,744 |
| frames, JNA | 7,296,156 (−15.0 KB) | 3,982,632 (−128 KB) | 1,177 (−206) | 4,655,152 (+1.4 KB) |
| names, JNI | 8,110,300 | 3,836,268 | 674 | 5,666,448 |
| frames, JNI | 8,093,916 (−16.4 KB) | 3,796,488 (−40 KB) | 468 (−206) | 5,666,448 (±0) |

**Startup.** `twinui bench`, cold launches to the first screen with its data (the app onboarded
with a contact), the four variants interleaved, 30 each, the OS's numbers (Perfetto: the launch
events, the main thread's CPU time). Medians and the bootstrap 95% CI of the difference:

| | TTFD | main-thread CPU |
|---|---:|---:|
| names, JNA | 671.0 ms | 276.3 ms |
| frames, JNA | 661.5 ms: −9.5 [−26, +23] | 274.9 ms: −1.4 [−12.6, +10.6] |
| names, JNI | 618.5 ms | 228.5 ms |
| frames, JNI | 625.5 ms: +7.0 [−15, +48] | 238.3 ms: +9.8 [−8.6, +23.8] |

No difference shows: every interval straddles zero. That's what the bench predicts: making the
first screen's store (22 values) saves ~0.2 ms on JNA and ~1 µs on JNI, and JNA binds ~206 fewer
natives (~5 µs each, uniffi-jni.md's start26 figure: ~1 ms), against launches that vary by ±20–40
ms on this emulator. What does show is the binding: JNI is ~50 ms sooner and ~45 ms less CPU than
JNA either way, as uniffi-jni.md found (there −16 ms on the Mac's arm64 emulator).

**Time on the main thread, in the app's flows.** The four variants, built with the tracer
(it times each callback from Rust: the callback, the store's re-reads or its frame, its state
writes; and each store's making, from Kotlin), each ran four of the app's flows (onboarding,
contacts, profile, settings) on a fresh emulator, one after another. All four variants passed
and failed the same: the profile flow fails at the same step in every release build, names or
frames (a release-only difference in that flow; it passes in debug), so its numbers run to that
step. One round each, so read the store medians loosely (n = 1 to 7 per screen); the change
numbers are 424 changes each.

| | names, JNA | frames, JNA | names, JNI | frames, JNI |
|---|---:|---:|---:|---:|
| changes that show something (219), median | 428 µs | 352 µs (−18%) | 156 µs | 79 µs (−50%) |
| … 90th percentile | 850 µs | 634 µs | 362 µs | 162 µs |
| changes that show nothing (205), median | 252 µs | none sent | 18 µs | none sent |
| **all callbacks, total** | **173 ms** | **89 ms (−49%)** | **60 ms** | **22 ms (−63%)** |
| … of which empty callbacks | 63 ms | 0 | 16 ms | 0 |
| stores made (38), total | 37.0 ms | 31.1 ms | 20.4 ms | 17.4 ms |
| the largest stores (Home ×7, Profile ×2), median | 2,069 / 3,236 µs | 657 / 728 µs | 1,124 / 914 µs | 674 / 536 µs |

Without frames, skipping the empty callbacks alone would leave ~110 ms on JNA and ~44 ms on JNI;
frames take that to 89 and 22. So in the app, frames' own share (re-reads folded into the
callback) is −20% on JNA and −50% on JNI, and the empty callbacks are most of what JNA gains.

These are ~10× the store bench's figures for the same kind of work (an empty callback 252 µs on
JNA here, 30 µs in the bench's hot loop): in the app each tap comes after a pause, with JNA's
callback path and the JIT cold, and other screens' stores observing too. Small stores came out
even or noisy (the first store of a process pays for loading classes either way); the large ones
gained 1.5–4.4× on JNA and 1.4–1.7× on JNI.

## What it costs

- **Code to own.** A wire format (twinui::frame, ~100 lines; TwinFrame.kt, ~80) that UniFFI used
  to own for these values, and ~150 lines of generated-code emitters. Both sides are printed from
  one checked screen, so a mismatch is a twinui bug rather than an app's, but it is twinui's to
  test: examples/crossings/tests/frames.rs reads frames back in Rust; the Kotlin reader is only
  exercised on a device (the gallery and the app's flows).
- **Swift.** iOS still re-reads. Doing it there means a Swift reader of the same frame and the
  same store change in swift.rs; the Rust side is already there. Until then the model carries both
  observers.
- **Debugging.** A store's state now arrives as bytes rather than as named getter calls you can
  break on. The generated `apply` is readable (`14 -> this.draft = f.string()`), and the getters
  remain for the debugger and for tests.
- **Ordering.** Today's store re-reads "what's current by then", which can't be wrong. A frame
  carries values as of its change, so the order of frames matters: they're numbered, and a store
  that sees a gap asks for a snapshot. A gap needs two threads changing one screen at once; the
  flows never had one.
- **Reserved names.** `observe_frames` and `frame_snapshot` join `observe`, `shared` and `new` as
  methods a screen's own names could collide with (an action called `frame_snapshot`). Real code
  would give them `__twinui_` names or check them.

## Recommendation

Owner's call; what the numbers support:

1. **Skip callbacks that carry nothing: yes, now.** Half of the app's changes show nothing, and
   each still crosses back. Not sending them is a few lines in the generated `__twinui_write`
   (send only when `changed` is non-empty, or the screen has a Canvas), needs no wire format, and
   helps Swift and both Android bindings: a third of JNA's time telling stores in the flows above,
   a quarter of JNI's. It is independent of frames and could ship alone.
2. **JNI as the default: still the biggest lever.** Against JNA it's ~50 ms sooner to the first
   screen with data on this emulator, ~3× less time telling stores, and with frames' list path
   its one regression (lists of records) is gone too. That decision is already pending; this
   spike only adds to it.
3. **Full frames: not yet.** They halve what's left on JNI and cut a fifth on JNA, but that's
   tens of µs per tap, invisible at 60 Hz even on the slower binding, and the price is a wire
   format twinui owns on two platforms (Swift isn't written) and stores that arrive as bytes.
   Worth revisiting when a screen with large lists of records is slow on JNI (the list half alone,
   rows in one buffer, takes ~30% off), or if twinui goes after per-tap latency on low-end
   phones, where these µs scale up. If adopted, do Swift in the same change so the model can
   drop the old observer and the getters' scaffolding.
4. **Keep the tracer.** `TWINUI_TRACE_CROSSINGS` compiles to nothing unless set, and it's what
   found the empty callbacks; it could stay as a diagnostic.

Not measured: iOS (the Mac was offline), a physical Android device, and frames beyond four of
the app's 14 flows (the gallery builds with frames on both bindings but its screenshot diff
wasn't run).

## Reproducing

```sh
# The frame path's tests (Rust side), and the generators'
cargo test -p crossings -p twinui-dsl -p twinui

# The store bench: four release builds of examples/crossings, then 5 interleaved rounds on a
# booted emulator (one process per variant per round; the bench starts itself)
for v in names-jna frames-jna names-jni frames-jni; do
  env $([ ${v%-*} = frames ] && echo TWINUI_CROSSINGS=frames) TWINUI_ANDROID_BINDINGS=${v#*-} \
    twinui build android --app examples/crossings --abis x86_64 --release
  cp target/twinui/crossings/android/app/build/outputs/apk/release/app-release.apk target/apks/crossings-$v.apk
done
SERIAL=emulator-5582 ROUNDS=5 scripts/spike/crossings-bench target/apks target/bench
scripts/spike/crossings-bench-table target/bench/results.txt

# An app's crossings: build it with the tracer, run its flows, sum the log (tag twinui)
TWINUI_TRACE_CROSSINGS=1 twinui build android --app <app>      # + TWINUI_CROSSINGS=frames
adb logcat -d -s twinui > flow.logcat.txt
scripts/spike/crossings-report *.logcat.txt

# An app's four release variants (its Cargo.toml patched to this checkout), sizes, startup
APP=<app> ID=<its id> OUT=target/apks/app scripts/spike/app-variants names-jna frames-jna names-jni frames-jni
scripts/spike/apk-natives target/apks/app/*.apk
ID=<its id> ONBOARD=<a flow that fills it> scripts/spike/app-startup target/apks/app target/startup names-jna frames-jna names-jni frames-jni
```

On a shared box, build with `GRADLE_OPTS=-Dorg.gradle.daemon=false`: a lingering Gradle daemon
(3–6 GB) beside two emulators was enough for the box's memory watchdog to stop the emulators
mid-flow, which is what three flows' first failures were.
