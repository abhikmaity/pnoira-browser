# ADR 0001: Rust + CEF desktop architecture

- Status: Accepted for the migration prototype; production adoption is gated by a Windows proof of concept.
- Date: 2027-01-01
- Branch: `rust-cef-foundation`

## Context

The existing `main` branch is an Electron 35 application using Chromium through Electron's `WebContentsView`. The repository also contains the official PNOIRA SVG logo, symbol and application icon. The requested target is a Rust-led Windows desktop browser using a real Chromium engine.

The development machine has an 8th-generation Intel Core i5, Intel UHD 620, 8 GB RAM and an SSD. A full Chromium/CEF source build is not an appropriate local build target for this machine.

## Decision

Prototype a native Rust Windows host with the Rust `cef` bindings (the cef-rs project) and prebuilt CEF binary distributions. CEF remains the page-rendering engine; Rust owns the desktop process, browser lifecycle, navigation policy, tab model, persistence and privileged services.

The browser chrome will initially be a trusted local UI surface. Web content must live in separate CEF browser instances and must never receive privileged Rust capabilities. The initial Windows host should use a native HWND and CEF windowed child browsers. This avoids adding a second embedded browser runtime just to host the chrome. A richer chrome renderer can be evaluated after the CEF lifecycle and input/focus model are stable.

## Why this choice

- CEF is a Chromium embedding framework with multi-process rendering, browser clients/handlers, navigation callbacks and binary distributions.
- Rust can provide explicit ownership boundaries around tabs, downloads, permissions and persistence.
- Prebuilt CEF binaries avoid compiling Chromium from source on the target 8 GB development machine.
- A native Windows host keeps the initial process/window integration direct and avoids introducing Electron or WebView2 as another browser runtime.

## Important constraints and risks

1. **CEF is not a small rendering dependency.** It ships `libcef.dll`, subprocess/runtime files, resource packs and locale data. Installer size and memory use will remain Chromium-like.
2. **Rust bindings are an external integration.** The `cef` crate exposes CEF APIs but is not the upstream CEF project. Pin a tested crate/CEF pair after the first Windows build; do not blindly track latest.
3. **CEF version and binary compatibility are coupled.** Keep the Rust binding and CEF binary distribution on the exact compatible release line. Update deliberately for Chromium security fixes.
4. **Threading is strict.** CEF callbacks have process/thread requirements. Keep CEF calls on valid CEF threads and send application commands through a controlled command queue.
5. **Windows toolchain requirements matter.** Use a supported MSVC toolchain and Windows SDK. CI must build on Windows; a successful Linux check is not proof of a working Windows executable.
6. **8 GB RAM is a constraint.** Do not build Chromium locally. Use prebuilt CEF artifacts and test with one tab first, then measure idle and multi-tab memory before tuning.
7. **Security is not inherited automatically.** Preserve Chromium certificate validation, site isolation/process separation where supported, sandboxing, safe external protocol handling and strict permission defaults. Do not expose arbitrary native functions to page JavaScript.

## Target repository layout

```text
/
├── assets/
│   └── branding/                 # Existing official SVGs; preserve unchanged
├── docs/
│   └── architecture/
│       └── adr-0001-rust-cef.md
├── native/
│   └── pnoira/
│       ├── Cargo.toml
│       ├── build.rs
│       └── src/
│           ├── main.rs
│           ├── app.rs
│           ├── cef_runtime.rs
│           ├── window.rs
│           ├── browser/
│           │   ├── mod.rs
│           │   ├── tab.rs
│           │   └── handlers.rs
│           ├── navigation.rs
│           ├── security.rs
│           └── storage/
└── src/                           # Existing Electron prototype; retained during migration
```

The layout is a target, not a claim that these Rust modules already exist.

## Migration sequence and acceptance gates

### Gate 0 — Compatibility spike

- Select a supported CEF binary release and its matching `cef` Rust binding.
- Build a minimal Windows x64 Rust executable in GitHub Actions using prebuilt CEF files.
- Initialize CEF, create one native window and render a known HTTPS test page.
- Confirm CEF subprocess launch, resource loading, clean shutdown and no certificate bypass.
- Record runtime bundle size and basic memory measurements.

**Do not proceed to a full rewrite unless this gate passes.**

### Gate 1 — Browser host

- Add a Rust workspace and native Windows host.
- Integrate official PNOIRA icon and logo by referencing existing SVG files; do not redraw them.
- Implement one CEF browser instance, address navigation, back, forward, reload and loading/title callbacks.
- Add a minimal local chrome surface and a narrow command interface.

### Gate 2 — Multi-tab lifecycle

- Add a tab registry with stable IDs.
- Create and destroy CEF browser instances safely.
- Implement active-tab visibility/focus, popup routing, keyboard commands and session shutdown.
- Test that closing a tab releases its browser resources.

### Gate 3 — Product features

- Add bookmarks, history, downloads, settings and session persistence behind Rust-owned services.
- Add permission prompts, download policy, external protocol handling and site data controls.
- Keep web page renderers isolated from privileged services.

### Gate 4 — Release

- Pin and document the tested CEF distribution.
- Package all required CEF DLLs, resources, locales and subprocess/runtime files.
- Produce a signed-ready Windows installer configuration and verify clean-machine installation.
- Establish a Chromium/CEF security update process.

## Current migration status

- Repository inspected; current Electron implementation and original branding preserved.
- `rust-cef-foundation` branch created from `main`.
- This ADR is the first change on the migration branch.
- No Electron files or branding assets have been removed or modified.
- No claim is made yet that a Rust/CEF executable builds or launches. The next implementation task is Gate 0.
