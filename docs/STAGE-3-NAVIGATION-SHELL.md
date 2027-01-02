# Stage 3 — PNOIRA Navigation Shell

## Goal

Replace CEF's default Chromium browser chrome with a PNOIRA-owned Windows shell while retaining CEF as the web renderer.

## Stage 3A — runtime-style foundation

- [x] Switch CEF WindowInfo to `RuntimeStyle::ALLOY`.
- [x] Keep the sandbox enabled.
- [x] Compile and link on Windows x64.
- [x] Package the CEF runtime.
- [x] Verify bootstrap files and exported ABI.
- [x] Run the automated smoke-launch check.

CI run: [#15](https://github.com/abhikmaity/pnoira-browser/actions/runs/53274380885)

Artifact: `pnoira-windows-x64-cef-smoke`, 196,076,546 bytes.
SHA-256: `bc4b632c479fcc6a9688a4d94313ad53f7e67f69bc023e39ed22a64626024f31`.
Artifact expires 2027-01-09.

## Stage 3B — custom shell

Next implementation work:

1. Create a native PNOIRA top-level window and branded toolbar.
2. Embed the CEF browser view beneath the toolbar (child window, not popup).
3. Add an editable address/search field and Enter handling.
4. Add back, forward, reload and stop controls.
5. Add loading state and secure-connection indicator.
6. Add dark/light theme styling.
7. Keep navigation commands connected to the CEF browser host, not decorative controls.

## Acceptance gates

- Alloy build starts without CEF's default browser chrome.
- PNOIRA's own title bar/toolbar is visible.
- Address input navigates to HTTPS URLs and performs search for plain text.
- Back, forward, reload and stop work.
- Content remains sandboxed and certificate validation remains enabled.
- CI compilation/package checks pass and user confirms a local visual run.

## User action required now

Download the Stage 3A artifact from run #15, extract it, and launch `pnoira.exe`. Confirm whether the window now opens without Chromium's tabs and omnibox. This checks Alloy mode before custom toolbar integration.
