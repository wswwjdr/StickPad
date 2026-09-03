# StickPad

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
![Platform](https://img.shields.io/badge/platform-Windows-blue)

**A floating sticky-note panel for Windows** — save text and links manually, copy with a double-click, summon from the system tray, all data stays local.

[中文版 README](README.md)

---

## Preview

### Main view

![Main view (undocked)](docs/非吸附的主界面状态.png)

### Docked (active)

![Docked active](docs/吸附激活.png)

### Edge-hidden

![Edge-hidden docked state](docs/吸附边缘隐藏状态.png)

---

## Features

- **System tray** — left-click to show/hide; closing the window does not quit the app
- **Borderless floating window** — always on top, draggable, remembers position and visibility
- **Quick copy** — double-click an entry to write to the clipboard, with visual feedback
- **Manual ordering** — move up, move down, or jump to a specific position
- **Groups** — top tabs to filter; one group per note; new notes join the active group
- **Dedup on add** — identical content moves to the top; optional remark overwrite
- **Sensitive flag** — masks content in the list preview only (copy and backup remain plaintext; see below)
- **Edge docking** — snap to top/left/right screen edges as a 44×44 icon; hover to expand
- **Dual themes** — warm paper / Raycast-inspired dark
- **Import & export** — JSON backup (`.stickpad.json`) for migration
- **Configurable** — window size, opacity, item limit

---

## Download

> Before the first GitHub Release, build from source (see below).

After releases are published, download from [GitHub Releases](https://github.com/wswwjdr/StickPad/releases):

| File | Description |
|------|-------------|
| `stickpad.exe` | Portable executable (recommended) |
| `StickPad_*_x64-setup.exe` | NSIS installer |

---

## Platform

**Windows 10/11 only** (requires WebView2, preinstalled on modern Windows).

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

- All data is stored locally at `{exe directory}/data/stickpad.db` — **no network, no cloud**
- The “sensitive” flag only masks list previews; **double-click copy and exported backups are plaintext**
- Importing a backup **merges** groups by id, then notes by id + created_at (updates matching rows, keeps both on conflict, keeps local-only extras) and **replaces** settings (confirmation dialog shown)
- **Upgrading versions**: startup adds missing `group_id` column for older DBs; export a backup from Settings before larger schema changes

---

## License

[MIT](LICENSE) © 2026 [wswwjdr](https://github.com/wswwjdr)
