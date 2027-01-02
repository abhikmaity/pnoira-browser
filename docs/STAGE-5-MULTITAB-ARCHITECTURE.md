# Stage 5 — Multi-tab architecture

## Objective

Replace the single-browser global slot with a real tab model. Each tab must own a distinct CEF Browser instance and native tab control. Switching tabs must show the selected browser and hide the others without destroying their state.

## Current verified baseline

The native host currently creates one CEF Browser and stores it in a thread-local `ACTIVE_BROWSER`. The visible tab label is updated from that browser's CEF title callback. This is a single-tab shell, not a multi-tab browser.

## Proposed model

- `BrowserTab`: stable internal tab ID, CEF browser reference, native tab button HWND, current title, current URL, loading state.
- `TabManager`: ordered collection of tabs and selected tab ID.
- Browser callbacks identify their tab by CEF browser identifier; callbacks must not assume that whichever browser is currently selected is the callback source.
- New tab: create a new CEF browser child using the same content host and secure browser settings.
- Select tab: hide the previous browser host and show the selected browser host; preserve page state.
- Close tab: request close for only that browser, remove its UI after `on_before_close`; if it was selected, select a neighboring tab. Closing the final tab follows an explicit app policy.
- Window resize: resize every browser child host, including hidden tabs, to the content rectangle.
- Title and URL callbacks update the matching tab, not a shared global label/address field.

## CEF lifecycle and threading

- Keep all CEF browser creation and UI operations on the CEF UI thread.
- Use stable tab IDs and browser identifiers; do not retain borrowed callback references.
- Avoid holding a Rust collection borrow while calling CEF methods that may synchronously re-enter callbacks.
- On shutdown, request close for all tabs and allow CEF lifecycle callbacks to complete before calling `cef::shutdown`.
- Preserve sandbox initialization and bootstrap-provided sandbox context unchanged.

## UI behavior

- Each tab button shows the page title, truncates long titles, and has a separate close affordance.
- A plus button creates a new tab.
- Clicking a tab selects it.
- Keyboard: Ctrl+T new tab, Ctrl+W close tab, Ctrl+Tab next tab, Ctrl+Shift+Tab previous tab, Ctrl+L focus/select address, Ctrl+R reload.
- Active tab has a restrained contrast change; inactive tabs remain legible.
- Keep horizontal tabs initially. Vertical tabs are a later layout option once the tab model is stable.

## Implementation order

1. Introduce TabManager and stable IDs without changing behavior.
2. Associate CEF callbacks with the correct tab.
3. Add create/select/close operations and tab buttons.
4. Add address and navigation state per selected tab.
5. Add keyboard shortcuts.
6. Add lifecycle and multi-tab regression tests.

## Acceptance criteria

- At least three tabs can be opened, switched and closed.
- Each tab retains its own navigation state when switching.
- Closing one tab does not close other tabs or the app.
- Titles and address display correspond to the selected tab only.
- Closing the selected tab selects a valid remaining tab.
- CEF sandbox and HTTPS validation remain enabled.
- CI build/package/smoke tests pass, followed by a local Windows multi-tab test.

## Non-goals for this stage

- Tab groups, split view, workspaces, sync, extensions, profiles or vertical tabs.
- Claiming full Zen parity.
