<p align="center">
  <a href="README.md">한국어</a> | <b>English</b> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard app icon" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>Translucent sticky notes that stay on your desktop</b><br>
Saved locally with no account required, with optional cloud-folder sync, ZIP backup and AI (MCP) integration<br>
for Windows 11 and Ubuntu Linux</p>

<div align="center">

| Item | Details |
| :---: | :---: |
| Latest release | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| Platforms | Windows 11 x64 · Linux (Ubuntu 24.04 / 26.04 LTS x64) |
| Windows download | [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) |
| Linux download | [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| License | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## Why Pinboard

Quick tasks and passing thoughts disappear when the place to write them is two clicks away. Heavy note apps and browser tabs get in the way, and most ask for an account before you can type a word. **Pinboard stays right on your desktop as a translucent note**, saves to this PC by default, and connects to a cloud folder or AI only when you turn it on.

## Screens

Captured directly from the Pinboard interface using synthetic example notes only.

**Note** — The first line styles as a title and edits save automatically. Top controls open a new note, calendar, appearance and pin mode.

![A Pinboard note with example plans for the day](docs/images/guide/en/note.png)

**Note calendar** — Pick a creation date to preview notes from that day, open one directly, or select multiple cards to delete together.

![A selected calendar date and its example notes](docs/images/guide/en/calendar.png)

<details>
<summary>More screens (Color and transparency, Note position, General settings, ZIP backup)</summary>

<div align="center">

| Color and transparency · Font | Note position |
| :---: | :---: |
| ![The color, transparency, font and text-size controls](docs/images/guide/en/appearance.png) | ![Normal, Always on top and Desktop position choices](docs/images/guide/en/pin.png) |

</div>

<div align="center">

| General settings (Language · Appearance · Shortcuts) | Sync and ZIP backup |
| :---: | :---: |
| ![General settings with language, appearance, startup and shortcut choices](docs/images/guide/en/settings.png) | ![The Export and Import buttons in Sync settings](docs/images/guide/en/backup.png) |

</div>

All screenshots use synthetic example data only. Step-by-step instructions are in the [illustrated user guide](docs/user-guide.en.md).

</details>

## How it works

<div align="center">

| When | What Pinboard does |
| :---: | :---: |
| First launch | Opens in **This PC** mode with no sign-in or AI setup so you can start typing immediately |
| Writing | Styles the first line as a title and saves automatically. Clicking **＋** inherits the note's tint, transparency, size and background image |
| Styling & pinning | Picks from 6 tints, transparency, fonts and photo backgrounds, and pins each note as **Normal**, **Always on top** or **Desktop** |
| Finding by date | Opens **Note calendar** to browse notes by creation date and delete multiple checked notes at once |
| Backup, sync & AI | Connects a ZIP backup or shared cloud folder under **Sync**, and enables local MCP under **Work with AI** only when you ask |

</div>

## Core features

### 1. Translucent desktop notes

Choose from six tints (**Frost**, **Sage**, **Lilac**, **Amber**, **Rose**, **Ink**) and adjust **Transparency** per note. On Windows, blur turns off at 70% transparency or higher and text gains a subtle outline to stay readable.

<div align="center">

| Note position | Behavior |
| :---: | :---: |
| **Normal** | Overlaps like any other window |
| **Always on top** | Stays above other windows |
| **Desktop** | Stays on the desktop, behind other windows |

</div>

Clicking a note temporarily raises it while focused; losing focus restores its selected pin mode.

### 2. Fast editing and formatting

- **Auto-save and first-line titles**: Changes save as you type with no Save button, and the first line formats as a title. Clicking **×** (**Hide**) hides a note without deleting it (bring it back via tray → **Show all notes**); **Delete note** requires a second click.
- **Markdown lists and clickable links**: Supports Markdown lists and underlined `http://`, `https://` and `www.` links that open in your default browser on click. Drag or use arrow keys to edit text inside a link.
- **Text selection tools**: Selecting text opens the **B / I / − / + / H** toolbar for **Bold**, **Italic**, **Adjust font size** and **Highlighter** (6 presets plus a custom picker, configurable pt step). Formatting works with undo, redo and sync.
- **Fonts and photo backgrounds**: Set a default font (Pretendard by default) in **Font settings** or override per note. Attach JPG, PNG or WebP images under **Design → Background image**; images keep their aspect ratio, fill from the center and support independent **Image transparency**.

### 3. Note calendar by creation date

- **Note calendar** counts and previews notes by the **date you created them**. Clicking a preview card opens only that note.
- Check multiple note cards and click the trash button (**Delete selected notes**) twice to delete them together; deletions sync just like note-window deletions.
- The calendar's own **Calendar position** pin mode is saved separately on this PC.

### 4. Cloud sync and ZIP backup

- Notes default to **This PC** with zero cloud traffic.
- Switch **Settings → Sync** to **External cloud** to connect a synced folder (Google Drive for Desktop on Windows; rclone, Insync or similar on Linux — see [cloud folder setup](docs/google-drive-setup.md)). Notes sync through `Pinboard/notes` while window positions and pin modes stay PC-local.
- **Conflict protection**: An edit always wins over a deletion, and simultaneous live edits across devices keep the other version as a separate conflict copy.
- **ZIP export and import**: **Settings → Sync → Export settings and notes** (**Export** / **Import**) bundles notes, background images, formatting, settings and window positions into `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip` in Downloads. Importing backs up your previous state automatically before restoring.

### 5. Opt-in AI collaboration (MCP)

- Disabled by default and strictly PC-local (**Set up MCP** → **Allow MCP connections**). Startup, opening settings and ZIP import never silently provision MCP or edit external AI client configs.
- Under **Settings → Work with AI**, select **ChatGPT** (Codex), **Claude** or **Gemini** (Antigravity) and click **Connect automatically** to provision MCP, allow connections and register `pinboard` in one click. Existing config files are backed up as `*.pinboard.bak` while preserving other settings and TOML comments; **Set up manually** provides a copy-and-paste fallback.
- While connections are allowed, AI apps can call five local stdio MCP tools: `list_notes`, `read_note`, `create_note`, `update_note` and `delete_note`. It cannot access files or settings outside your notes ([AI collaboration](docs/ai-collaboration.md)).

### 6. Privacy and reliability

- No account, sign-in, telemetry, analytics or crash uploads.
- **Failed-save protection**: If disk space or folder permissions cause a save error, the note keeps unsaved text visible for retry and blocks silent hide, quit or ZIP export until the edit flushes cleanly.
- **Six UI languages and themes**: Switch between Korean, English, Simplified Chinese, Japanese, French and Spanish immediately in **General → Language** without translating note content. **Appearance** supports **System**, **Light mode** and **Dark mode**.
- Notes and ZIP backups are stored as unencrypted files; do not use Pinboard as a password vault.

## Install and run

### Windows 11 x64

1. Installer: download and run [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe), then open **Pinboard** from the Start menu.
2. Portable (no install): extract [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) and run `Pinboard.exe` (do not run it from inside the ZIP).

### Linux (Ubuntu 24.04 / 26.04 LTS x64)

Download [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) and install:

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard
```

Run `pinboard --settings` to open Settings directly; running `pinboard` while an instance is active opens a new note.

Pinboard starts in Korean on first launch. To switch to English, click the gear on a note, then **일반 (General) → 언어 (Language Setting) → English**. Login startup (**General → Launch Pinboard at sign-in**) and global shortcuts (**Enable shortcuts**) are off by default.

> The initial 0.1.0 release (`v0.1.0-r3`) is not Authenticode-signed, so Windows may show an unknown-publisher warning. Check the [official release](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), [download guidance](docs/user-guide.en.md#download-safety) and [download verification guide](docs/download-verification.md), and keep Windows security protections enabled.

**[See the illustrated user guide →](docs/user-guide.en.md)**

Guide languages: [한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)

## Windows vs. Linux differences

<div align="center">

| Capability | Windows 11 x64 | Linux (Ubuntu 24.04 / 26.04 LTS) |
| :---: | :---: | :---: |
| Translucent backdrop | Translucent + Windows 11 acrylic blur (blur disables at ≥70% transparency) | Translucent without acrylic blur |
| Window drag & snap | Magnetic snapping to work-area edges and other notes while preserving size | Free drag and position restore on X11/XWayland (no magnetic snap; pure Wayland restricts position restore) |
| Window resizing | Native window frame + bottom-right resize handle on notes | 8-direction resize handles (4 edges + 4 corners) on frameless note, calendar and settings windows |
| Global shortcuts | Works globally across all apps (Ctrl / Alt / Windows key) | Works in focused X11/XWayland windows; on GNOME Wayland, bind a custom system shortcut to `pinboard` |
| Tray icon | Native taskbar notification area (right-click menu, left double-click new note) | StatusNotifier/AppIndicator (Ubuntu GNOME top bar requires an AppIndicator extension) |
| Login autostart | Windows user sign-in startup entry (opt-in) | `~/.config/autostart/Pinboard.desktop` (opt-in) |
| Credential storage | Windows Credential Manager (`keyring`) | Linux Secret Service (`keyring`) |

</div>

## Build from source

Requires Node.js (20.19+ or 22.12+), npm and Rust stable compatible with `package-lock.json` and `src-tauri/Cargo.lock`. Windows requires the MSVC toolchain and WebView2; Ubuntu Linux dependencies can be installed via `bash scripts/setup-linux.sh`.

**Windows (PowerShell)**

```powershell
npm ci
npm run check
node scripts/test-links.mjs
node scripts/test-formatting.mjs
node scripts/test-calendar-dates.mjs
node scripts/test-i18n.mjs
node scripts/test-save-queue.mjs
node scripts/test-shortcut-capture.mjs
node scripts/test-window-drag.mjs
cargo test --manifest-path src-tauri/Cargo.toml --lib --locked
npm run tauri build
```

**Linux (Ubuntu 24.04 / 26.04 LTS)**

```bash
bash scripts/setup-linux.sh
bash scripts/build-linux.sh
```

`build-linux.sh` builds the frontend and notices, runs security and GLib backport checks (`node scripts/test-security.mjs` and `cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test glib_variant`), and packages `Pinboard_0.1.0_amd64.deb`.

<div align="center">

| Layer | Stack |
| :---: | :---: |
| Desktop shell & backend | Tauri 2 · Rust (Edition 2021) |
| Frontend & editor | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| Icons & default font | Lucide (`@lucide/svelte`) · Pretendard 1.3.9 |
| Default data directory | Windows `%APPDATA%\dev.pinboard.notes` · Linux `~/.local/share/dev.pinboard.notes` (override with `PINBOARD_DATA_DIR`) |

</div>

```text
src/
  lib/note/       Note window UI, CodeMirror editor, formatting, links and save queue
  lib/calendar/   Note calendar UI and date logic
  lib/settings/   General, Font, Design, Sync, AI and About settings panels
  lib/mcp/        AI collaboration (MCP) UI and client configuration generation
  lib/locales/    Six-language catalogs (with i18n.ts: ko, en, zh, ja, fr, es)

src-tauri/src/
  model.rs        Note JSON schema and backward-compatible sync hashes
  store.rs        Local note storage and device-local window state (local-state.json)
  sync/           Three-way folder sync, conflict copies, worker and OS keyring
  platform/       Windows (acrylic, snapping, pinning) and Linux (X11/Wayland hints)
  windows.rs      Note and settings window lifecycle and per-PC placement
  transfer.rs     ZIP export/import, validation and automatic backup/rollback
  mcp/            Local stdio MCP server, explicit provisioning and AI client registration
```

## Known limitations

- **Unsigned 0.1.0 binaries**: The first public release (`0.1.0`) is not Authenticode-signed, so Windows may display an unknown-publisher warning. Signed releases will ship under `0.1.1` or later ([code signing policy](docs/code-signing-policy.md)).
- **GNOME Wayland global-shortcut scope**: Under Linux's default XWayland session, X11 global shortcuts (`XGrabKey`) fire only while an XWayland window has focus. To create a note from any GNOME Wayland app, bind a GNOME Custom Shortcut (**Settings → Keyboard → View and Customize Shortcuts → Custom Shortcuts**) to `pinboard`.
- **No acrylic blur on Linux**: Linux supports transparency without Windows 11 acrylic blur or magnetic edge snapping. Pure Wayland (`GDK_BACKEND=wayland`) also restricts window position restoration and desktop pinning by compositor policy.
- **Ubuntu GNOME top-bar tray icon**: The `.deb` package recommends AppIndicator support, but the tray icon will not appear on GNOME's top bar if the AppIndicator extension (`ubuntu-appindicators@ubuntu.com` or equivalent) is disabled. Run `pinboard --settings` to open Settings directly.

## License and documentation

Pinboard's own source code is released under the [MIT License](LICENSE). The app icon is original pixel art drawn for this project; UI icons use Lucide (ISC) and the default font is Pretendard (OFL-1.1). Full third-party notices and the Linux GLib backport notice are included in [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt).

[User guide](docs/user-guide.en.md) · [Report an issue](https://github.com/CookiePiano/Pinboard/issues) · [Technical reference](docs/technical-reference.md) · [Ubuntu Linux guide](docs/linux-ubuntu-26.04.md)

[Privacy](docs/privacy.md) · [Security](SECURITY.md) · [Code signing policy](docs/code-signing-policy.md) · [MIT License](LICENSE) · [Third-party notices](THIRD-PARTY-NOTICES.txt)

<details>
<summary>Looking for the previous detailed reference?</summary>

<a id="behavior-and-invariants"></a><a id="keyboard-shortcuts"></a><a id="development"></a><a id="source-map"></a><a id="data-and-synchronization"></a><a id="linux-ubuntu-2604"></a><a id="security"></a><a id="license"></a><a id="third-party-notices"></a>

Detailed behavior, storage and build instructions are in the [technical reference](docs/technical-reference.md).

</details>
