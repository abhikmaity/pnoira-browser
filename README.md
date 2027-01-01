# PNOIRA Browser

**Breathe. Browse. Discover.**

PNOIRA is an independent Windows desktop browser. Its first foundation uses Electron and bundled Chromium to render real websites in isolated browser tabs.

## Current foundation

- Electron desktop window for Windows 10/11.
- Chromium-backed website rendering through Electron WebContentsView.
- Address bar with HTTPS URL and Google search handling.
- Back, forward, reload and home navigation.
- Multiple tabs, close, duplicate and keyboard shortcuts.
- Website content runs with Node integration disabled, context isolation and sandbox enabled, and Chromium web security retained.
- Official PNOIRA SVG logo integrated into the new-tab experience.

## Requirements

- Windows 10 or 11 (64-bit).
- Node.js 22 or later and npm.

## Run in development

```bash
npm install
npm start
```

## Build a Windows installer

```bash
npm install
npm run build
```

The installer is written to release/. GitHub Actions also builds the installer on a Windows runner when relevant source files are pushed, or when manually dispatched.

## Architecture

Electron supplies Chromium and native desktop integration. The browser chrome runs in a sandboxed renderer with a narrow preload bridge. Website content runs in separate WebContentsView instances with Node integration disabled, context isolation enabled, sandboxing enabled and web security retained.

Bookmarks, history, downloads, settings, session persistence and further security/performance hardening are planned for later milestones.

## Branding

Official PNOIRA artwork is stored under assets/branding/. The application references the supplied SVG logo and icon.
