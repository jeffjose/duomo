# Duomo — Roadmap

A keyboard-driven launcher for Linux. Fast, beautiful, extensible.

**Stack:** Tauri v2 + Svelte + Rust, shadcn-svelte aesthetic

---

## Phase 1 — Foundation

Get a window on screen, type something, launch an app. Nothing else.

- [ ] Scaffold Tauri v2 + Svelte project
- [ ] Global hotkeys to show/hide the launcher (Super+Space and Super+D, settle on one later)
- [ ] Single input field with autofocus
- [ ] Index installed apps from XDG desktop entries
- [ ] Fuzzy search over app names
- [ ] Show results as a list, keyboard-navigable (arrow keys + enter)
- [ ] Launch the selected app and dismiss the window
- [ ] Dismiss on Escape or focus loss
- [ ] Basic shadcn-inspired styling — rounded container, clean typography, subtle border

**Goal:** Usable as an actual app launcher for daily use.

---

## Phase 2 — Polish & Core UX

Make it feel good. Fast transitions, visual feedback, keyboard fluency.

- [ ] Smooth show/hide animation (fade + slight scale)
- [ ] Result item icons (from desktop entry icons / hicolor theme)
- [ ] Frecency-based sorting (frequently + recently launched apps rank higher)
- [ ] Persist frecency data across sessions
- [ ] Keyboard shortcut hints in the UI
- [ ] Scrollable results with visible scroll indicator
- [ ] "No results" empty state
- [ ] Autostart on login (systemd user service or XDG autostart)
- [ ] Settings: configurable hotkey

---

## Phase 3 — Actions & Commands

Move beyond app launching. Type a prefix or keyword to trigger built-in actions.

- [ ] Command prefix system (e.g., `>` for commands, `=` for calculator)
- [ ] **Calculator** — inline math evaluation, result displayed in-place, enter to copy
- [ ] **Clipboard history** — search and paste from recent clipboard entries
- [ ] **Screenshot** — capture full screen, region, or window; save or copy to clipboard
- [ ] **Color picker** — pick a color from screen, display hex/rgb/hsl, enter to copy
- [ ] Action subtitles / metadata shown per result item
- [ ] Result type indicators (app, command, calculation, etc.)

---

## Phase 4 — File & System

Search beyond apps — find files, control the system.

- [ ] File search (indexed home directory, configurable paths)
- [ ] File preview (name, size, type, thumbnail for images)
- [ ] Open file with default app or choose app
- [ ] System commands — lock, logout, shutdown, restart, suspend
- [ ] Wi-Fi toggle, Bluetooth toggle, Do Not Disturb
- [ ] Volume / brightness quick adjust
- [ ] Emoji picker — search and insert

---

## Phase 5 — Notes & Scratch

Quick capture without leaving flow.

- [ ] **Scratchpad** — open a quick note from the launcher, persisted locally
- [ ] Markdown support in notes
- [ ] Search across saved notes
- [ ] Pin notes for quick access
- [ ] **Screenshot gallery** — browse recent screenshots taken via Duomo
- [ ] Copy / open / delete screenshots from the gallery

---

## Phase 6 — Terminal & Dev Tools

Hooks for terminal-heavy workflows.

- [ ] Run a shell command directly from the launcher, show output inline
- [ ] Bookmarked commands (user-defined, with aliases)
- [ ] SSH quick-connect — list saved hosts, connect in default terminal
- [ ] Project launcher — scan ~/code (configurable) for git repos, open in editor/terminal
- [ ] Process viewer — search running processes, kill from launcher
- [ ] Tailored actions per dev tool (e.g., "open in VS Code", "open in terminal")

---

## Phase 7 — Color Palettes & Theming

Visual identity and customization.

- [ ] User-defined color palettes (specify hex values, name them)
- [ ] Quick palette switcher — browse palettes, copy individual colors
- [ ] Theme support for the launcher itself (light/dark/custom)
- [ ] Accent color derived from active palette
- [ ] Export palette as CSS variables / Tailwind config / JSON

---

## Phase 8 — Extensions

Let others build on it.

- [ ] Extension API — define new commands/actions in Rust or JS
- [ ] Extension manifest format
- [ ] Community extension directory
- [ ] Per-extension settings UI
- [ ] Extension sandboxing

---

## Non-Goals (for now)

- Web search (keep it local-first)
- AI/LLM integration (maybe later, not core)
- Window management / tiling
- Full file manager
