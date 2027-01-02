# PNOIRA Stage 0 — Repository and Architecture Audit

**Date:** 2027-01-02  
**Working branch:** `pnoira-rust-cef-clean`  
**Baseline commit:** `9c3354c67b9240e0844a38f7730147558c10dc30`

## 1. Repository state

The repository is intact. The following branches were present during the audit:

- `main` — existing Electron prototype baseline.
- `pnoira-rust-cef-clean` — isolated restart branch.
- `rust-cef-foundation` — historical Rust/CEF experiment.

No branch, file, or branding asset was deleted or force-pushed during this restart.

The clean branch contains the Electron prototype and its assets because it was branched from `main`. It does not yet contain Rust application code or a CEF runtime.

## 2. Inventory

| Area | Current contents | Audit result |
|---|---|---|
| Branding | Official SVG logo, symbol and app icon under `assets/branding/` | Preserve and reuse |
| Desktop prototype | Electron main/preload/renderer, HTML and CSS under `src/` | Reference only; not the target runtime |
| Package setup | Electron 35.2.1, electron-builder 26.0.12 | Legacy Node build; not used for Rust/CEF |
| CI | Windows Electron installer workflow | Legacy workflow; push trigger currently targets `main` only |
| Rust | No Rust workspace, toolchain file or Rust source on this branch | Must be introduced in Stage 1 |
| CEF | No CEF headers, libraries, binaries or runtime bundle | Must be acquired and pinned in Stage 1 |
| Dependencies | No `Cargo.lock` or `package-lock.json` in the audited tree | Rust lockfile must be committed with the first Rust workspace |
| Documentation | Restart plan and branding notes | Keep |

The existing Electron prototype is useful as a visual/interaction reference, but its code is not evidence that the Rust/CEF browser works.

## 3. Target architecture

- **Application language:** Rust.
- **Web engine:** Chromium Embedded Framework (CEF), not a simulated web view.
- **Platform:** Windows 10/11 x64.
- **UI direction:** original PNOIRA interface; compact, keyboard-friendly, low visual clutter; dark and light themes.
- **Security baseline:** CEF sandbox enabled; HTTPS certificate validation retained; web content isolated from privileged native commands; narrow, typed IPC/command boundary.
- **Performance rule:** measure startup, idle memory and multi-tab memory on the target laptop. Rust does not make Chromium's renderer memory use disappear.

## 4. CEF findings and constraints

The official CEF project distributes standalone binary packages and recommends release branches for production rather than the moving master branch. CEF follows Chromium releases, so browser security updates require keeping the embedded CEF/Chromium version current.

The current Rust `cef` crate documentation exposes a Rust binding to CEF, but the crate version alone is not sufficient to prove that a matching Windows runtime, headers, import libraries and bootstrap binaries are available. Stage 1 must pin a matching set and compile against the real distribution.

CEF's Windows sandbox/bootstrap model changed at CEF/Chromium M138. The implementation must follow the matching version's official bootstrap and sandbox integration instructions. Do not reuse the old placeholder DLL approach and do not disable sandboxing to make startup succeed.

**Version status:** no CEF version is pinned by this audit. A version will be selected only after Stage 1 verifies the official Windows x64 distribution, Rust binding compatibility, runtime files, bootstrap contract and checksums.

## 5. CI findings

The existing workflow is named for the legacy Electron build and installs Node dependencies before producing an Electron installer. Its push filter only includes `main`; it will not automatically validate work pushed to `pnoira-rust-cef-clean`. Stage 1 must add a separate Rust/CEF Windows CI workflow with explicit branch coverage and reproducible dependency locking.

## 6. Stage 0 decisions

1. Keep the GitHub repository and all existing branches.
2. Keep official PNOIRA branding assets.
3. Preserve the Electron prototype as a reference; do not extend it as the target architecture.
4. Build the Rust/CEF foundation on `pnoira-rust-cef-clean`.
5. Do not pin a CEF release until the exact Windows binary and Rust compatibility are verified.
6. Never trade away Chromium sandboxing or certificate validation to get a green build.

## 7. Stage 0 exit result

**Audit complete.** The repository baseline, preserved assets, legacy build boundary, target architecture and security constraints are documented.

**Next:** Stage 1 — reproducible Rust/CEF toolchain spike. This stage must prove a real CEF-linked Windows x64 build in CI before any browser UI is built.

## References

- CEF project and binary distribution overview: https://github.com/chromiumembedded/cef
- CEF release branches and build guidance: https://chromiumembedded.github.io/cef/branches_and_building.html
- CEF Windows sandbox/bootstrap guidance: https://github.com/chromiumembedded/cef/blob/master/docs/sandbox_setup.md
- Rust `cef` crate documentation: https://docs.rs/cef/latest/cef/
