# Stage 5B — Tab State Model

## Implemented

- Added `native/src/tabs.rs` with a UI-thread-owned ordered tab collection.
- Added stable application tab IDs, pending-tab state, CEF browser-ID binding, selection, closing state, and post-`OnBeforeClose` removal.
- Selection after close prefers the tab to the left, then the first remaining tab.
- Added four unit tests covering ordering/selection, browser-ID mapping, close lifecycle, and invalid operations.
- Registered the module from `native/src/lib.rs`.

## Deliberate boundary

This is the tested state-model layer only. It does **not** create additional CEF Browser instances or add working tab buttons yet. The existing application still launches one CEF browser. Stage 5C must connect this model to CEF's browser lifecycle and native controls.

## Verification status

The files were committed to `pnoira-rust-cef-clean`. A workflow run has not yet been recorded for these commits, so compilation and unit-test status remain **unverified**. Trigger the existing `PNOIRA Rust + CEF foundation` workflow manually from GitHub Actions on branch `pnoira-rust-cef-clean`, then confirm that the run completes successfully before treating Stage 5B as verified.
