# Stage 4 — PNOIRA Zen-inspired UI plan

## Goal

Replace the temporary standard Win32 control strip with an original, compact browser interface inspired by Zen's calm spatial layout and Helium's restrained visual density. This is a design direction, not a clone.

## Visual system

- Dark default surface: near-black charcoal, not pure black.
- Light theme: warm neutral white/grey surfaces.
- One restrained blue accent for focus and active states.
- Thin low-contrast separators; rounded address field; compact icon controls.
- Consistent spacing and readable hit targets. No decorative animation that harms responsiveness.
- Respect Windows text scaling and high-contrast/accessibility settings where practical.

## Initial layout

1. Top tab row with a new-tab control and active tab.
2. Navigation row with back, forward, reload, and a centered flexible address/search field.
3. Main web content occupying all remaining client area.
4. Optional collapsible vertical tab/sidebar rail is deferred until the basic multi-tab model exists; do not fake it visually.
5. New-tab page is a later task and must be a local, bundled page, not a remote dependency.

## Interaction requirements

- Enter in the address field navigates.
- Ctrl+L focuses/selects the address field.
- Ctrl+R reloads; Alt+Left/Right navigate history.
- Window resize keeps the toolbar and CEF child correctly aligned.
- Focus indicators and keyboard navigation remain available.
- Navigation state and page title should eventually update from CEF callbacks; do not display invented state.

## Engineering constraints

- Keep CEF sandbox enabled and certificate validation intact.
- Do not expose privileged native APIs to web content.
- Avoid custom-drawn controls until their keyboard/accessibility behavior is covered.
- Keep the current smoke-testable CEF host as a fallback while the UI is developed.
- Verify on Windows x64 with CI and a local user test before marking visual work complete.

## Stage 4 acceptance criteria

- Dark and light chrome render consistently.
- Tab and navigation rows are visually distinct and compact.
- Address field remains usable at 1366x768 and with Windows scaling.
- CEF content fills the remaining client area without clipping.
- Keyboard shortcuts work.
- No regressions in sandbox bootstrap, HTTPS navigation, or runtime packaging.

## Current limitations

The Stage 3B host is a functional native shell with standard Windows controls and a single CEF browser instance. It is not yet a Zen-style interface, does not yet implement real multi-tab behavior, and should not be described as having vertical tabs or profiles.
