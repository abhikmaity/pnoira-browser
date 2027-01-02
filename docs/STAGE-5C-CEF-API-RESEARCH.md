# Stage 5C — CEF multi-browser API verification

Status: research checkpoint; no multi-tab behavior is claimed as implemented.

## Current blocker

The native shell in `native/src/lib.rs` still stores exactly one browser in the thread-local `ACTIVE_BROWSER`. Its address, back, forward, reload, title, and close paths all target that singleton. The Stage 5B `TabManager` is only a tested state model and does not own CEF browser references or native child-window handles.

A correct implementation must replace the singleton rather than layer cosmetic tab buttons over it.

## Verified CEF 156 API contract

The project pins `cef = 156.7.0` (CEF 156.0.31). The matching `cef-dll-sys 156.7.0+156.0.31` documentation confirms:

- `cef_browser_host_create_browser_sync` creates a browser synchronously and is restricted to the browser-process UI thread.
- `cef_browser_host_create_browser` creates asynchronously and may be called from any browser-process thread; it returns whether creation was accepted, not the completed browser.
- Each browser has a unique identifier that should be used to map callbacks to the application tab.
- `BrowserHost::close_browser` begins a multi-stage close. The application must retain state until the corresponding `on_before_close` callback.
- `WindowInfo::set_as_child` supports independent CEF child windows parented to native host containers.

References:
- CEF 156.7.0 binding API: https://docs.rs/cef-dll-sys/156.7.0/cef_dll_sys/fn.cef_browser_host_create_browser_sync.html
- CEF window child API (binding docs): https://docs.rs/cef/latest/cef/struct.WindowInfo.html
- CEF browser lifecycle guidance: https://github.com/chromiumembedded/cef/blob/master/docs/general_usage.md

## Required implementation shape

1. Keep all browser/tab mutations on the CEF browser-process UI thread.
2. Replace `ACTIVE_BROWSER` with a UI-thread-owned registry keyed by CEF browser identifier.
3. Associate each pending application `TabId` with its own native host container and browser creation request.
4. In `on_after_created`, bind the returned browser identifier to the pending tab and retain the browser reference.
5. In title and address callbacks, resolve the tab by browser identifier; never update whichever tab happens to be selected.
6. On selection, show only the selected tab's host container and update the address field from that tab's current URL.
7. On close, request `close_browser`, mark the tab closing, and release its browser reference and UI only in `on_before_close`.
8. Close all browsers and wait for all close callbacks before CEF shutdown or destruction of the parent window.
9. Keep `no_sandbox: 0`; do not add certificate-validation bypasses.

## Next coding increment

Implement the browser registry and per-tab native host containers first. Then wire tab creation, selection, and closing controls in a separate increment. The full multi-tab acceptance test remains: open at least three pages, switch between them without losing page state, close one tab, and verify the others remain usable.
