<p align="center">
  <a href="README.md">한국어</a> | <b>English</b> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>Translucent sticky notes that stay on your desktop</b><br>
Local-first with no account required, plus optional cloud-folder sync, ZIP backup and AI (MCP) integration<br>
for Windows 11 and Ubuntu Linux</p>

<div align="center">

| Item | Details |
| :---: | :---: |
| Latest release | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| Platforms | Windows 11 x64 · Ubuntu 24.04 / 26.04 LTS x64 |
| Download | [Windows installer](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [Windows portable](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) · [Ubuntu `.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| License | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## Why Pinboard

Quick notes vanish while you wait for an app to open. Heavy note apps get in the way and ask for a sign-in first. **Pinboard stays right on your desktop as a translucent note** so you can type immediately and connect cloud sync or AI only if you want.

## Screens

**Note** — The first line styles as a title and edits save automatically.

![Note screen](docs/images/guide/en/note.png)

**Note calendar** — Pick a creation date to open notes from that day or delete selected notes together.

![Note calendar screen](docs/images/guide/en/calendar.png)

<details>
<summary>More screens (Color and transparency · Note position · General settings · ZIP backup)</summary>

<div align="center">

| Color and transparency · Font | Note position |
| :---: | :---: |
| ![Color and transparency · Font](docs/images/guide/en/appearance.png) | ![Note position](docs/images/guide/en/pin.png) |

</div>

<div align="center">

| General settings | Sync · ZIP backup |
| :---: | :---: |
| ![General settings](docs/images/guide/en/settings.png) | ![Sync · ZIP backup](docs/images/guide/en/backup.png) |

</div>

</details>

## Features

### 1. Translucent notes and pinning

Choose from six tints (**Frost**, **Sage**, **Lilac**, **Amber**, **Rose**, **Ink**) and adjust **Transparency** per note. Clicking **＋** creates a new note inheriting the current tint, transparency, size and background image.

<div align="center">

| Note position | Behavior |
| :---: | :---: |
| **Normal** | Overlaps like any other window |
| **Always on top** | Stays above other windows |
| **Desktop** | Stays on the desktop, behind other windows |

</div>

### 2. Editing and styling

- **Auto-save**: Saves as you type. **×** (**Hide**) hides the note (restore via tray → **Show all notes**), while **Delete note** requires a second click.
- **Formatting & links**: Supports Markdown lists and clickable `http://`, `https://` and `www.` links. Selecting text opens **Bold**, **Italic**, **Adjust font size** and **Highlighter**.
- **Fonts & backgrounds**: Set the default font (Pretendard) or per-note fonts in **Font settings**, and add JPG/PNG/WebP photos with independent **Image transparency** under **Design → Background image**.
- **Languages & themes**: Switch between six UI languages in **General → Language**, with **System**, **Light mode** and **Dark mode** under **Appearance**.

### 3. Note calendar

Browse and open notes by creation date in **Note calendar**, or check multiple cards and click **Delete selected notes** twice to remove them together. **Calendar position** is remembered per PC.

### 4. Local storage, cloud sync and ZIP backup

- **Local by default**: Stores everything on **This PC** with no account or remote traffic.
- **Cloud-folder sync**: Connect an **External cloud** folder (Google Drive for Desktop, rclone, Insync, etc.) under **Settings → Sync** to sync via `Pinboard/notes` ([setup guide](docs/google-drive-setup.md)). Window positions and pin modes stay PC-local; edits win over deletions and simultaneous edits preserve a conflict copy.
- **ZIP backup**: **Export** under **Export settings and notes** bundles notes, images, formatting and settings into `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`. **Import** automatically backs up the current state first.
- **Save safety**: Unsaved edits stay visible for retry if a write fails. Notes and ZIP backups are unencrypted, so do not store passwords or secrets.

### 5. Opt-in AI collaboration (MCP)

Off by default and runs only after explicit setup under **Settings → Work with AI**. Supports **Connect automatically** (backing up existing configs to `*.pinboard.bak`) or **Set up manually** for **ChatGPT** (Codex), **Claude** and **Gemini** (Antigravity), exposing five local stdio MCP tools (`list_notes`, `read_note`, `create_note`, `update_note`, `delete_note`) ([AI collaboration](docs/ai-collaboration.md)).

## Install and run

**Windows 11 x64**
- Installer: run [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe), then open **Pinboard** from Start
- Portable: extract [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) and run `Pinboard.exe`

**Linux (Ubuntu 24.04 / 26.04 LTS x64)**

Download [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) and install:

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard          # new note (use pinboard --settings for Settings)
```

First launch starts in Korean (**일반 → 언어 (Language Setting) → English** to switch). **General → Launch Pinboard at sign-in** and **Enable shortcuts** are off by default.

> `0.1.0` (`v0.1.0-r3`) is unsigned, so Windows may show an unknown-publisher warning. See the [official release](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), [download guidance](docs/user-guide.en.md#download-safety) and [download verification](docs/download-verification.md).

**[User guide →](docs/user-guide.en.md)** ([한국어](docs/user-guide.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md))

## Windows vs. Linux

<div align="center">

| Area | Windows 11 x64 | Ubuntu 24.04 / 26.04 LTS x64 |
| :---: | :---: | :---: |
| Translucency | Translucent + acrylic blur (blur off at ≥70%) | Translucent (no acrylic blur) |
| Drag & snap | Magnetic edge and note snapping | Free X11/XWayland drag & restore (no magnetic snap) |
| Resizing | Native frame + bottom-right handle | 8-direction border handles on all windows |
| Global shortcuts | Global across all apps | Focused XWayland windows (bind `pinboard` in system shortcuts for all Wayland apps) |
| Tray icon | Native notification area | Requires AppIndicator extension (fallback: `pinboard --settings`) |
| Sign-in autostart | Windows sign-in startup entry | `~/.config/autostart/Pinboard.desktop` |
| Data directory | `%APPDATA%\dev.pinboard.notes` | `~/.local/share/dev.pinboard.notes` |

</div>

> Pure Wayland (`GDK_BACKEND=wayland`) restricts window position restore and desktop pinning by compositor policy.

## Build from source

Requires Node.js (20.19+ or 22.12+), npm and Rust stable. Windows requires MSVC and WebView2; on Ubuntu, `scripts/setup-linux.sh` installs GTK3/WebKitGTK build dependencies.

**Windows (PowerShell)**

```powershell
npm ci
npm run check
cargo test --manifest-path src-tauri/Cargo.toml --lib --locked
npm run tauri build
```

**Linux (Ubuntu 24.04 / 26.04 LTS)**

```bash
bash scripts/setup-linux.sh
bash scripts/build-linux.sh
```

<div align="center">

| Layer | Stack |
| :---: | :---: |
| Desktop & backend | Tauri 2 · Rust (Edition 2021) |
| Frontend & editor | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| Icons & default font | Lucide · Pretendard 1.3.9 |

</div>

```text
src/lib/        note (editor, formatting, save queue) · calendar · settings · mcp · locales (6 languages)
src-tauri/src/  model · store · sync · platform (Windows/Linux) · windows · transfer · mcp
```

## Documentation and license

Released under the [MIT License](LICENSE). Third-party notices and the Linux GLib backport notice are in [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

[User guide](docs/user-guide.en.md) · [Report an issue](https://github.com/CookiePiano/Pinboard/issues) · [Technical reference](docs/technical-reference.md) · [Ubuntu Linux guide](docs/linux-ubuntu-26.04.md) · [Privacy](docs/privacy.md) · [Security](SECURITY.md) · [Code signing policy](docs/code-signing-policy.md)
