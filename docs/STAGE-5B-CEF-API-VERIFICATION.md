# Stage 5B — CEF API verification

Status: research checkpoint; no browser runtime code changed in this stage.

## Verified upstream patterns

The pinned CEF Rust binding follows the same high-level callback and browser-handle model used by the upstream `tauri-apps/cef-rs` example:

- A shared handler owns a collection of cloned `Browser` handles.
- `LifeSpanHandler::on_after_created` receives each new browser and records it.
- `LifeSpanHandler::on_before_close` removes the browser being closed.
- `DisplayHandler::on_title_change` receives the browser associated with the title update.
- A browser can be closed through `browser.host()?.close_browser(...)`.
- The upstream example routes handler state through a shared `Arc<Mutex<...>>` and gives callback wrappers a clone of that shared state.

Reference implementation (upstream):
- https://github.com/tauri-apps/cef-rs/blob/dev/examples/cefsimple/src/shared/simple_handler/mod.rs
- https://github.com/tauri-apps/cef-rs/blob/dev/examples/cefsimple/src/shared/simple_app.rs
- https://github.com/tauri-apps/cef-rs/blob/dev/examples/cefsimple/src/shared/simple_handler/win.rs

## PNOIRA implementation requirements

The existing PNOIRA implementation uses a single thread-local `ACTIVE_BROWSER` and a single static title control. That cannot safely represent multiple independent tabs.

The next native implementation must:

1. Replace the singleton browser slot with shared tab-manager state.
2. Give each tab a stable internal ID and its own CEF browser handle and native child host window.
3. Associate CEF callbacks with the correct tab; title/address updates must never update whichever tab happens to be selected.
4. Keep tab UI controls and CEF child host windows in a one-to-one mapping.
5. On selection, show the selected tab's host window and hide the others without destroying their browser state.
6. On close, request closure of only that browser; remove the tab after CEF confirms closure in `on_before_close`.
7. Resize every browser host when the main window changes size.
8. Close all remaining browsers before CEF shutdown.
9. Avoid holding a mutable borrow or mutex lock across CEF calls that can synchronously re-enter callbacks.
10. Preserve CEF sandboxing and HTTPS certificate validation.

## Scope of the first functional tab milestone

Included:
- New tab button
- Select tabs
- Close an individual tab
- Independent page state per tab
- Correct per-tab title and address updates
- Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+Shift+Tab
- CI compile/test/package/sandbox smoke checks

Not included yet:
- Tab groups, pinned tabs, vertical tabs, workspaces, profiles, sync, extensions, split view, or session restore.

## Verification boundary

The upstream example confirms the callback ownership/lifecycle pattern. It does not, by itself, prove that PNOIRA's custom Win32 child-window layout or tab switching is correct. The PNOIRA implementation must still be compiled in Windows CI and tested locally with multiple pages open simultaneously.
