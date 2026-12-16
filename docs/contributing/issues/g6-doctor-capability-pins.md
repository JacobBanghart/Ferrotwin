# CLI groundwork G6: capability pins in ferrotwin doctor, exact Swift package versions

**Done** in #30, except ferrotwin-posthog's exact pin, which waits for a Mac to build its adapter
against the current release.

**Labels:** `cli`, `size: S`, `good first issue`  
**Size:** S  
**Spec:** [docs/contributing/capabilities.md](../capabilities.md#what-the-cli-cant-express-yet), "What the CLI can't express yet", G6

## Summary

`ferrotwin doctor` prints what the CLI pins (AGP, Kotlin, Compose BOM, JNA…; `doctor.rs`) but not a capability's `android-dependencies` or `ios-packages`. And `ios-packages` takes `from = "3.56.0"`, which SwiftPM reads as "up to the next major", so an iOS SDK isn't pinned exactly. Recommended shape: doctor lists each capability's dependencies and packages, and `ios-packages` takes `exact = "…"` (XcodeGen's `exactVersion`).

Needed by: every capability with an SDK (ferrotwin-posthog today). It lands as its own PR, before the capability that needs it.

## Acceptance

- [x] `ferrotwin doctor` lists, per capability the app uses, its Maven dependencies (with those its enabled features add) and its Swift packages with their versions.
- [x] `ios-packages` takes `exact = "…"`, written as XcodeGen's `exactVersion`; `from` keeps working.
- [ ] ferrotwin-posthog's iOS SDK is pinned exactly. (Not yet: needs a Mac, see above.)
- [x] Tests for doctor's lines and for the generated project.yml.
- [ ] Tests beside the existing ones in `crates/ferrotwin-cli` (or `crates/ferrotwin-dsl`), `scripts/verify rust swift android` passing (and `scripts/verify ios` on a Mac for anything iOS), and a CHANGELOG entry under **Added** (or **Maintainers** if no app sees it). Apps that don't use it generate exactly what they did (the goldens and the examples' generated projects unchanged). (All but `scripts/verify ios`: no Mac.)
