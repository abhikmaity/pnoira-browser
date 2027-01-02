# PNOIRA — Clean Rust + CEF Development Plan

## Reset point

This branch, `pnoira-rust-cef-clean`, starts from the current `main` branch. It preserves the existing Electron prototype and all official branding without carrying forward the earlier experimental Rust bootstrap implementation.

The earlier `rust-cef-foundation` branch is retained for historical reference. Nothing is deleted or force-pushed.

## Product direction

PNOIRA is an independent Windows browser with an original, restrained interface:

- Zen-inspired clarity, compact controls and keyboard-first navigation.
- Helium-inspired minimalism and low visual noise.
- Full browser capability built on real Chromium rendering.
- A polished interface with light and dark themes.
- Performance measured on the target Windows hardware rather than assumed.

## Architecture decision

**Rust + Chromium Embedded Framework (CEF)** remains the target architecture.

Before implementation, the project must verify a compatible, currently maintained CEF binary distribution and matching Rust bindings. The exact CEF version, Chromium version, runtime file set, license notices and Windows bootstrap model must be pinned together.

The Windows implementation must preserve Chromium sandboxing. No `no_sandbox` workaround, disabled certificate validation or unrestricted webpage-to-native bridge is acceptable.

## Staged gates

### Stage 0 — Clean audit and project reset
- Start from `main` on this isolated branch.
- Inventory current files and official branding.
- Record the old Electron prototype as a preserved reference.
- Identify toolchain, runtime distribution and Windows bootstrap requirements.
- Do not claim a browser exists.

**Exit:** audit and architecture constraints documented.

### Stage 1 — Reproducible Rust/CEF toolchain spike
- Pin Rust toolchain and compatible CEF bindings/runtime.
- Verify actual upstream Windows x64 binary availability and checksums.
- Build a minimal Rust DLL/client against the real CEF headers and libraries.
- CI validates the build and exports.

**Exit:** CI builds a real CEF-linked artifact, not only a Cargo crate or placeholder ABI.

### Stage 2 — Native Windows CEF host
- Implement supported Windows bootstrap integration and sandbox information forwarding.
- Create the native top-level window and CEF browser child.
- Implement subprocess dispatch and clean shutdown.

**Exit:** downloadable Windows package launches and renders a real HTTPS page with sandbox enabled.

### Stage 3 — Navigation shell
- Trusted PNOIRA chrome, address/search field, back, forward, reload, stop and loading/security state.
- Typed, restricted application-to-browser command boundary.

### Stage 4 — Tabs
- Multiple browser instances, tab focus/visibility, close, duplicate, pin, context menu and keyboard shortcuts.

### Stage 5 — Search and new tab
- Search provider settings, optional suggestions, shortcuts, clock/date and customization.

### Stage 6 — Bookmarks and history
- Persistent storage, folders, search, deletion and clear-history controls.

### Stage 7 — Downloads
- Progress, destination selection, cancellation, completion, open and show-in-folder.

### Stage 8 — Privacy and security
- Permission handling, popup/external protocol policy, cookies/site data, HTTPS status and renderer isolation.

### Stage 9 — Settings and sessions
- Appearance, startup, homepage, download location, profiles and session restore.

### Stage 10 — Visual refinement
- Original PNOIRA design system, light/dark themes, accessibility, responsive layout and interaction polish.

### Stage 11 — Performance and reliability
- Measure startup, idle and multi-tab memory on target Windows hardware.
- Test crash recovery, storage integrity and resource cleanup.

### Stage 12 — Release
- Package runtime, installer, version metadata, license notices, install/uninstall and release documentation.

## Working agreement

Each stage follows: inspect → implement → run checks → fix failures → review changed files → commit → report. The next stage does not start until the user says `continue`.

User involvement should be limited to interactive Windows tests that CI cannot perform, such as confirming a real browser window and GPU/driver behaviour.

## Current state

Only this reset plan has been added on the clean branch. No Rust code or CEF runtime is included yet. Stage 0 is awaiting a full audit and verification.
