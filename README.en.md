# StickPad

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-blue)
![Local](https://img.shields.io/badge/data-local%20only-green)

**Capture fast. Copy with a double-click. Stay in flow.**

StickPad is a minimal floating sticky panel for Windows: park temporary text, links, and snippets in an always-on-top list, then double-click to put them back on the clipboard. No account, no network, data stays on disk—filling the gap between a fleeting clipboard and a heavy notes app.

It is not a Notion / OneNote replacement, and not a clipboard history manager. It does one job well: **collect quickly, reuse anytime.**

[中文版 README](README.md) · [Download Releases](https://github.com/wswwjdr/StickPad/releases)

---

## Who it’s for

- Developers who re-paste the same commands, paths, tokens, or snippets
- Writers and office users who stash links, drafts, and one-line todos
- Anyone who doesn’t want an account, sync, and a full sidebar just to jot something down

Not for: cloud sync, multi-device collaboration, or long-form rich text—keep your existing notes app for that.

---

## Why try it

| Pain | What StickPad does |
|------|--------------------|
| Clipboard keeps only the last item | Manually save entries; list stays put; double-click to copy |
| Notes apps are too heavy | Borderless floating window + tray; closing the window doesn’t quit |
| No login, no cloud | Local SQLite next to the exe under `data/`; zero network |
| Screen clutter | Snap to screen edges as a 44×44 icon; hover to expand |

---

## 30-second start

1. Download the [portable `stickpad.exe`](https://github.com/wswwjdr/StickPad/releases) (or the installer)
2. Run it and check the system tray: left-click to show / hide the panel
3. Add text or a link → **double-click an entry** to copy
4. Drag to the top / left / right edge to dock and hide when you need the screen back

> If Releases has no binaries yet, see “Build from source” below.

| File | Description |
|------|-------------|
| `stickpad.exe` | Portable executable (recommended) |
| `StickPad_*_x64-setup.exe` | NSIS installer |

**Platform:** Windows 10/11 (WebView2, preinstalled on modern Windows)

---

## Preview

### Main view — floating list at a glance

![Main view (undocked)](docs/非吸附的主界面状态.png)

### Docked active — usable while edged

![Docked active](docs/吸附激活.png)

### Edge-hidden — shrinks to an icon, hover to expand

![Edge-hidden docked state](docs/吸附边缘隐藏状态.png)

---

## Features

- **System tray** — left-click to show/hide; closing the window does not quit
- **Borderless floating window** — always on top, draggable, remembers position and visibility
- **Quick copy** — double-click to clipboard, with sweep + “Copied” feedback
- **Manual ordering** — move up, move down, or jump to a position
- **Groups** — top tabs to filter; one group per note; new notes join the active group; batch-set group from the title bar
- **Dedup on add** — identical content moves to the top; optional remark overwrite
- **Sensitive flag** — masks list previews only (copy and backup stay plaintext; see below)
- **Edge docking** — top / left / right as a 44×44 icon; hover to expand
- **Dual themes** — warm paper / Raycast-inspired dark
- **Import & export** — JSON backup (`.stickpad.json`)
- **Configurable** — window size, window / dock icon opacity

---

## Build from source

### Requirements

- Node.js ≥ 18
- Rust ≥ 1.77
- Windows 10/11

### Development

```bash
npm install
npm run tauri dev
```

### Production build

```bash
npm run tauri build
```

Output: `src-tauri/target/release/`.

---

## Data & privacy

- All data lives at `{exe directory}/data/stickpad.db` — **no network, no cloud**
- The “sensitive” flag only masks list previews; **double-click copy and exported backups are plaintext**
- Importing a backup **merges** groups by id, then notes by id + created_at (updates matching rows, keeps both on conflict, keeps local-only extras) and **replaces** settings (confirmation dialog shown)

---

## License

[MIT](LICENSE) © 2026 [wswwjdr](https://github.com/wswwjdr)
