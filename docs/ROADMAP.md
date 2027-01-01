# PNOIRA Development Roadmap

This roadmap is the delivery contract for the Rust + CEF branch. Work proceeds one stage at a time. Each stage must pass its stated checks before the next begins. A failed check is reported with the actual log and is fixed before advancing.

## Product target

PNOIRA should balance three qualities rather than maximizing only one:

- **Zen-like clarity:** calm, compact chrome, thoughtful tab organization, keyboard-first navigation and minimal distraction.
- **Helium-like restraint:** lean interface, sensible defaults, no unnecessary panels, promotions or background services.
- **Full browser capability:** Chromium compatibility, useful search, privacy controls, downloads, bookmarks, history, profiles/session restore and reliable everyday browsing.

The design must be original and use the official assets under assets/branding/. Visual polish must not come at the expense of browser correctness or accessibility.

## Architecture

- Rust owns the application lifecycle, browser model, policy, storage and native integrations.
- CEF supplies Chromium page rendering and its multi-process architecture.
- A trusted browser-chrome surface communicates with Rust through a narrow, typed command/event boundary.
- Untrusted websites never receive native filesystem, process or unrestricted application APIs.
- CEF and its matching Rust bindings are pinned together; Chromium security updates are treated as release-critical.
- On Windows, use the CEF 138+ bootstrap/DLL model to retain Chromium sandbox support. Do not disable the sandbox to simplify development.

## Delivery stages

| Stage | Scope | Exit criteria |
|---|---|---|
| 0. Repository and architecture audit | Preserve existing Electron prototype and official brand files; document the Rust/CEF decision and risks. | Branch and architecture record verified. |
| 1. Rust/CEF compatibility spike | Pin Rust CEF binding, create a Windows x64 Rust crate, automate dependency/build checks in Windows CI. | CI compiles the crate on Windows; dependency/CEF distribution pairing recorded. |
| 2. Native window + CEF lifecycle | Windows bootstrap executable + Rust client DLL, native host window, sandboxed CEF subprocess handling, initialization, one real HTTPS page and clean shutdown. | Downloadable package launches through the supported bootstrap, renders a real site with normal certificate validation and shuts down cleanly. |
| 3. Browser shell | PNOIRA tab strip, address/search field, navigation controls, loading/title/security state, official branding. | Working address/search/navigation against the CEF page. |
| 4. Tabs and navigation quality | Multiple CEF browser instances, focus/visibility, new/close/duplicate/pin, popup policy, keyboard shortcuts. | Multi-tab lifecycle and cleanup tests pass. |
| 5. Search and new tab | Search-provider selection, search suggestions with privacy-respecting defaults, shortcuts, clock/date and customization. | Search and new-tab workflows work; no fake controls. |
| 6. Bookmarks and history | Persistent bookmark store, toolbar/folders, history/search records, deletion and clear controls. | Data survives restart and deletion works. |
| 7. Downloads and files | Progress, destination choice, pause/cancel where CEF supports it, open/show-in-folder, safe handling. | Download tests cover success, cancel, failure and unsafe destinations. |
| 8. Privacy and security | Permission prompts, cookie/site-data controls, HTTPS indicators, safe browsing policy, popup/external protocol handling, renderer isolation. | Security checklist and regression tests pass. |
| 9. Settings and profiles | Themes, search engine, startup behaviour, homepage, downloads, profiles and session restore. | Settings persist; restore is reliable and user-controlled. |
| 10. Visual refinement | Zen-inspired calm layout and Helium-inspired simplicity without copying either; light/dark themes, spacing, icons, motion and accessibility. | UI review at common Windows display sizes and keyboard-only pass. |
| 11. Performance and reliability | Startup/idle/tab memory measurements, tab discard strategy if safe, crash handling, logging, storage resilience. | Baselines recorded on target hardware; no regressions in core browser tests. |
| 12. Release engineering | Versioning, CEF runtime packaging, installer, update strategy, license notices, clean-machine install/uninstall. | Signed-ready Windows installer and release checklist. |

## Stage 1 result

The Windows CI compatibility spike passed formatting, dependency checking and Rust tests for the initial crate. The test binary at that point was only a placeholder; this is not evidence of a running browser or CEF runtime initialization.

## Stage 2 currently in progress

The first Stage 2 audit identified an important Windows requirement: CEF 138 and newer use a bootstrap executable plus a client DLL for sandboxed third-party applications. The Rust client must receive the bootstrap-provided sandbox pointer and pass it to both CEF process entry points. The implementation must follow this model rather than silently disabling the sandbox.

### Automated checks

- Windows x64 GitHub Actions runner.
- Rust stable toolchain and formatting.
- Build the Rust client DLL.
- Verify exported bootstrap entry point and runtime bundle contents.
- Package matching CEF runtime files and license notices.

### User involvement

No local setup is needed while the bootstrap/DLL and packaging checks are automated. When a runnable package is ready, the user must launch it on Windows and confirm that the window appears and a real HTTPS site renders. Runtime, GPU-driver and interactive behaviour cannot be honestly verified from source access alone.

## Quality rules

- No placeholder buttons counted as features.
- No feature marked complete until exercised.
- No browser security switches disabled to make tests pass.
- No unverified performance claims.
- Keep the Electron baseline until the Rust/CEF build passes its migration acceptance gates.
- Every stage ends with a summary: implemented, verified, failures, and exactly what the user must do next.
