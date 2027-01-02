# PNOIRA UI direction — Zen-inspired, original implementation

## Product decision

Use a Zen-inspired browsing layout as the first PNOIRA shell. This is a design direction, not a pixel-for-pixel copy of Zen Browser. Preserve PNOIRA's own brand, iconography, spacing and interaction details.

## Visual system

- Default theme: dark.
- Background: #101114.
- Sidebar/surface: #191B20.
- Main text: #F5F5F5.
- Secondary text: #9298A3.
- Accent: #438BFF.
- Border: #292D35.
- Light theme remains supported with neutral surfaces and the same blue accent.
- Compact controls, restrained borders, rounded address field and subtle hover/focus states.
- Avoid heavy blur, excessive gradients, oversized controls and decorative animations. Prioritize responsiveness on Intel UHD 620 / 8 GB RAM hardware.

## Initial layout

1. Slim top/title region with PNOIRA symbol and native Windows window controls.
2. Collapsible left vertical tab rail with a new-tab control and compact tab entries.
3. Navigation controls near the top of the content area: back, forward, reload/stop.
4. Centered address/search field with clear focus state and HTTPS/security indicator.
5. Browser content fills all remaining space.
6. Optional bottom status hint only when useful; no permanent clutter.

## Functional requirements

- Address field accepts URLs and plain-text searches.
- Enter navigates; Ctrl+L focuses/selects the address field.
- Back, forward, reload and stop call the real CEF Browser APIs.
- Tab entries map to actual CEF browser instances; no fake UI-only tabs.
- Window resize updates the CEF child view bounds.
- New tab opens the configured new-tab page.
- Loading and navigation state are updated from CEF callbacks.
- Keep sandbox enabled and HTTPS certificate validation intact.

## Implementation order

### 3B.1 Native shell and single browser
- Create a Win32 host window and branded toolbar.
- Embed one Alloy CEF browser as a child window beneath the toolbar.
- Wire address navigation and back/forward/reload/stop.
- Resize the CEF child view with the host window.

### 3B.2 Tabs
- Add real multi-tab browser instances and tab switching.
- Add close/new tab and active-tab state.

### 3B.3 Polish
- Dark/light theme, icons, focus/hover states, loading progress and secure indicator.
- Keyboard shortcuts and accessibility labels.

## Acceptance

Do not call the shell complete until it builds on Windows, the user can navigate using the PNOIRA address bar, toolbar controls work, and CEF page rendering remains visible in the child area.
