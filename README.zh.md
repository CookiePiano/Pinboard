<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <b>简体中文</b> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard 应用图标" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>贴在桌面上的半透明便签</b><br>
无需账号、默认本地保存，仅在需要时连接云端文件夹、ZIP 备份与 AI (MCP) 的<br>
Windows 11 · Ubuntu Linux 桌面便签应用</p>

<div align="center">

| 项目 | 内容 |
| :---: | :---: |
| 最新发布 | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| 支持平台 | Windows 11 x64 · Linux (Ubuntu 24.04 / 26.04 LTS x64) |
| Windows 下载 | [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) |
| Linux 下载 | [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| 许可证 | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## 为什么需要 Pinboard

临时待办和一闪而过的念头，如果记下来的地方太远，转眼就会忘记。厚重的笔记应用或浏览器标签打开麻烦，大多还要先登录账号。**Pinboard 以半透明便签直接停留在桌面上**，想到就能立刻记下，只在你需要时才开启云端文件夹同步或 AI 协作。

## 界面一览

以下截图直接截取自 Pinboard 界面，全部使用虚构示例便签。

**便签** — 第一行自动呈现为标题，输入即自动保存。顶部按钮可直接新建便签、打开日历、调整外观与固定位置。

![写着日常计划的 Pinboard 示例便签](docs/images/guide/zh/note.png)

**便签日历** — 按创建日期预览当天的便签，点击卡片直接打开，也可勾选多条便签一次删除。

![选中的日历日期及当天创建的示例便签](docs/images/guide/zh/calendar.png)

<details>
<summary>查看更多界面（颜色与透明度、便签位置、常规设置、ZIP 备份）</summary>

<div align="center">

| 颜色与透明度 · 字体 | 便签位置 |
| :---: | :---: |
| ![颜色、透明度、字体和字号设置](docs/images/guide/zh/appearance.png) | ![普通、始终置顶和桌面三种位置选项](docs/images/guide/zh/pin.png) |

</div>

<div align="center">

| 常规设置（语言·外观·快捷键） | 同步与 ZIP 备份 |
| :---: | :---: |
| ![包含语言、外观、启动和快捷键选项的常规设置](docs/images/guide/zh/settings.png) | ![同步设置中的导出和导入按钮](docs/images/guide/zh/backup.png) |

</div>

所有截图均仅使用合成示例数据。分步说明请见 [图文使用指南](docs/user-guide.zh.md)。

</details>

## 使用流程

<div align="center">

| 时机 | Pinboard 做的事 |
| :---: | :---: |
| 首次启动 | 默认以 **此电脑** 模式打开，无需注册账号或配置 AI 即可立刻记录 |
| 书写便签 | 第一行显示为标题并自动保存。点击 **＋** 新建便签时会继承颜色、透明度、大小和背景图片 |
| 外观与固定 | 挑选 6 种颜色、透明度、字体和照片背景，并将便签设为 **普通**、**始终置顶** 或 **桌面** |
| 按日期查找 | 打开 **便签日历** 按创建日期查看便签，并支持勾选多条批量删除 |
| 备份·同步·AI | 仅在需要时于 **同步** 中导出 ZIP 或连接云端文件夹，或在 **与 AI 协作** 中手动开启 MCP |

</div>

## 主要功能

### 1. 贴在桌面上的半透明便签

每条便签都可选用 6 种配色（**霜白**、**鼠尾草绿**、**丁香紫**、**琥珀黄**、**玫瑰红**、**墨黑**）并调节 **透明度**。在 Windows 上，当透明度达到 70% 及以上时会自动关闭亚克力模糊并为文字加上柔和描边，保持清晰易读。

<div align="center">

| 便签位置 | 行为 |
| :---: | :---: |
| **普通** | 像普通窗口一样叠放 |
| **始终置顶** | 始终显示在其他窗口上方 |
| **桌面** | 固定在桌面上，位于其他窗口后方 |

</div>

点击便签获得焦点时会暂时浮到前方，失去焦点后恢复所选的固定模式。

### 2. 快速编辑与文本格式

- **自动保存与首行标题**：无需保存按钮，输入即保存，第一行以标题样式呈现。点击 **×**（**隐藏**）只会隐藏而不删除（可通过托盘菜单 → **显示所有便签** 找回）；**删除便签** 需二次点击确认。
- **Markdown 列表与可点击链接**：支持列表语法以及 `http://`、`https://`、`www.` 链接，点击在默认浏览器中打开，拖动或使用方向键即可编辑链接文字。
- **文本选择工具**：选中文字后弹出 **B / I / − / + / H** 工具栏，支持 **粗体**、**斜体**、**调整字号**、**荧光笔**（6 种预设色 + 自定义颜色，可调步长 pt），且完整支持撤销、重做与同步。
- **字体与背景图片**：可在 **字体设置** 中指定本机默认字体（默认 Pretendard）或为单条便签单独设置。在 **设计 → 背景图片** 可添加 JPG、PNG、WebP 照片，按原比例居中裁剪填充并单独调节 **图片透明度**。

### 3. 按创建日期查看的便签日历

- **便签日历** 按 **创建日期** 统计并预览便签，点击预览卡片只打开该条便签。
- 勾选多条便签卡片后，双击垃圾桶按钮（**删除所选便签**）即可批量删除，删除同样会同步到其他设备。
- 日历本身的 **日历位置** 固定模式会在此电脑上单独记住。

### 4. 云端同步与 ZIP 备份

- 默认保存位置为 **此电脑**，不产生任何云端流量。
- 如需在多台电脑共享便签，可在 **设置 → 同步** 切换到 **外部云存储**，连接本地同步文件夹（Windows 使用 Google Drive for Desktop；Linux 可使用 rclone、Insync 等工具，详见 [云端文件夹设置（英文）](docs/google-drive-setup.md)）。便签通过 `Pinboard/notes` 同步，窗口位置与固定模式则在每台电脑上独立保存。
- **冲突保护**：编辑始终优先于删除；两台设备同时编辑同一便签时，另一份修改会保留为独立的冲突副本。
- **ZIP 备份与迁移**：在 **设置 → 同步 → 导出设置和便签** 中点击 **导出**，可将便签、背景图片、格式、设置与窗口位置打包为 Downloads 文件夹中的 `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`；**导入** 前会自动备份当前状态。

### 5. 可选的 AI 协作（MCP）

- 默认关闭且仅限本机生效（**设置 MCP** → **允许 MCP 连接**）。应用启动、打开设置和 ZIP 导入绝不会静默配置 MCP 或修改外部 AI 客户端配置。
- 在 **设置 → 与 AI 协作** 中选择 **ChatGPT**（Codex）、**Claude** 或 **Gemini**（Antigravity），点击 **自动连接** 即可一键完成 MCP 设置、允许连接及客户端配置写入。已有配置文件会自动备份为 `*.pinboard.bak`，保留其他配置项和 TOML 注释；也可通过 **手动设置** 复制配置。
- 允许连接后，AI 应用可通过本地 stdio MCP 调用 5 个工具：`list_notes`、`read_note`、`create_note`、`update_note`、`delete_note`，无法访问便签以外的文件或系统设置（详见 [AI 协作说明（英文）](docs/ai-collaboration.md)）。

### 6. 隐私与可靠性

- 无需账号或登录，无统计遥测，无崩溃自动上传。
- **保存失败保护**：遇到磁盘空间不足或目录权限异常导致保存失败时，便签会保留未保存文本等待重试，在成功写入前阻止静默隐藏、退出或 ZIP 导出，避免丢稿。
- **6 种界面语言与主题**：在 **常规 → 语言** 中可即时切换韩语、English、简体中文、日本語、Français、Español，不会翻译你写下的便签内容；**外观** 支持 **跟随系统**、**浅色模式**、**深色模式**。
- 便签与 ZIP 备份以未加密文件存储，请勿用于存放密码等敏感凭据。

## 安装与运行

### Windows 11 x64

1. 安装版：下载并运行 [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe)，安装后从开始菜单打开 **Pinboard**。
2. 便携版（免安装）：解压 [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) 后运行 `Pinboard.exe`（请勿在压缩包内直接运行）。

### Linux (Ubuntu 24.04 / 26.04 LTS x64)

下载 [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) 并安装：

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard
```

运行 `pinboard --settings` 可直接打开设置窗口；应用已在运行时再次执行 `pinboard` 会新建一条便签。

首次启动时界面默认为韩语，点击便签上的齿轮并选择 **일반 → 언어 (Language Setting) → 简体中文** 即可切换。开机自启（**常规 → 登录时启动 Pinboard**）与全局快捷键（**启用快捷键**）默认关闭，按需开启。

> 首个公开版本 0.1.0（`v0.1.0-r3`）尚未进行代码签名，Windows 可能提示未知发布者。请核对 [官方发布页面](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3)、[下载说明](docs/user-guide.zh.md#download-safety) 与 [文件验证指南（英文）](docs/download-verification.md)，切勿关闭 Windows 安全防护。

**[查看图文使用指南 →](docs/user-guide.zh.md)**

指南语言：[한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)

## Windows 与 Linux 差异

<div align="center">

| 功能 | Windows 11 x64 | Linux (Ubuntu 24.04 / 26.04 LTS) |
| :---: | :---: | :---: |
| 半透明背景 | 半透明 + Windows 11 亚克力模糊（透明度 ≥70% 自动关闭模糊） | 支持半透明（不支持亚克力模糊） |
| 窗口拖动与吸附 | 吸附到屏幕工作区边缘及其他便签，保持窗口大小 | X11/XWayland 自由拖动并恢复位置（无磁力吸附；纯 Wayland 限制位置恢复） |
| 窗口缩放 | 原生窗口边框 + 便签右下角缩放手柄 | 无边框便签、日历、设置窗口均提供 8 方向（四边 + 四角）缩放手柄 |
| 全局快捷键 | 在所有应用中全局生效（Ctrl / Alt / Windows 键组合） | 在获得焦点的 X11/XWayland 窗口中生效；GNOME Wayland 全局使用需将系统自定义快捷键绑定到 `pinboard` |
| 托盘图标 | 任务栏通知区域原生显示（右键菜单、左键双击新建便签） | StatusNotifier/AppIndicator（Ubuntu GNOME 顶栏需启用 AppIndicator 扩展） |
| 登录自动启动 | Windows 用户登录自启项（可选） | 生成 `~/.config/autostart/Pinboard.desktop`（可选） |
| 凭据存储 | Windows 凭据管理器（`keyring`） | Linux Secret Service（`keyring`） |

</div>

## 从源码构建

需要与 `package-lock.json` 和 `src-tauri/Cargo.lock` 兼容的 Node.js（20.19+ 或 22.12+）、npm 和 Rust stable。Windows 需 MSVC 工具链与 WebView2；Ubuntu Linux 可运行 `bash scripts/setup-linux.sh` 安装 GTK3/WebKitGTK 开发依赖。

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

`build-linux.sh` 会构建前端并生成第三方声明、执行安全与 GLib 补丁校验（`node scripts/test-security.mjs` 与 `cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test glib_variant`），最终生成 `Pinboard_0.1.0_amd64.deb`。

<div align="center">

| 层级 | 技术栈 |
| :---: | :---: |
| 桌面外壳与后端 | Tauri 2 · Rust (Edition 2021) |
| 前端与编辑器 | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| 图标与默认字体 | Lucide (`@lucide/svelte`) · Pretendard 1.3.9 |
| 默认数据目录 | Windows `%APPDATA%\dev.pinboard.notes` · Linux `~/.local/share/dev.pinboard.notes`（可用 `PINBOARD_DATA_DIR` 隔离） |

</div>

```text
src/
  lib/note/       便签窗口 UI、CodeMirror 编辑器、格式、链接与保存队列
  lib/calendar/   便签日历 UI 与日期计算
  lib/settings/   常规、字体、设计、同步、AI 与关于设置面板
  lib/mcp/        AI 协作（MCP）UI 与客户端配置生成
  lib/locales/    6 种语言文案目录（配合 i18n.ts：ko、en、zh、ja、fr、es）

src-tauri/src/
  model.rs        便签 JSON 结构与向后兼容的同步哈希
  store.rs        本地便签存储与按设备保存的窗口状态（local-state.json）
  sync/           三方文件夹同步、冲突副本保留、工作线程与系统凭据库
  platform/       Windows（亚克力、吸附、置顶/桌面）与 Linux（X11/Wayland 提示）
  windows.rs      便签与设置窗口生命周期及本机位置管理
  transfer.rs     ZIP 导出/导入、校验及自动备份与回滚
  mcp/            本地 stdio MCP 服务、显式配置与 AI 客户端一键注册
```

## 已知限制

- **0.1.0 尚未代码签名**：首个公开版本 0.1.0 不含 Authenticode 签名，Windows 可能弹出发布者未知提示。带签名的版本将自 `0.1.1` 及之后的新版本发布（见 [代码签名政策（英文）](docs/code-signing-policy.md)）。
- **GNOME Wayland 全局快捷键范围**：在 Linux 默认的 XWayland 会话中，X11 全局快捷键（`XGrabKey`）仅在 XWayland 窗口聚焦时触发。若要在所有原生 Wayland 应用中新建便签，请在 GNOME **设置 → 键盘 → 查看和自定义快捷键 → 自定义快捷键** 中将命令绑定到 `pinboard`。
- **Linux 无亚克力模糊**：Linux 支持半透明，但不支持 Windows 11 亚克力模糊与边缘磁力吸附。在纯 Wayland（`GDK_BACKEND=wayland`）下，受合成器限制无法恢复窗口位置或固定到桌面层。
- **Ubuntu GNOME 顶栏托盘图标**：`.deb` 包已将 AppIndicator 扩展列为推荐依赖，但若当前 GNOME 会话未启用 AppIndicator 扩展（如 `ubuntu-appindicators@ubuntu.com`），顶栏可能不显示托盘图标。此时可直接运行 `pinboard --settings` 打开设置。

## 许可证与文档

Pinboard 自身源码基于 [MIT 许可证](LICENSE) 发布。应用图标为本项目原创像素画，界面图标使用 Lucide（ISC），默认字体为 Pretendard（OFL-1.1）。完整的第三方声明与 Linux GLib 补丁修改说明收录在 [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) 中。

[使用指南](docs/user-guide.zh.md) · [报告问题](https://github.com/CookiePiano/Pinboard/issues) · [技术参考（英文）](docs/technical-reference.md) · [Ubuntu Linux 指南（英文）](docs/linux-ubuntu-26.04.md)

[隐私说明（英文）](docs/privacy.md) · [安全政策（英文）](SECURITY.md) · [代码签名政策（英文）](docs/code-signing-policy.md) · [MIT 许可证](LICENSE) · [第三方声明](THIRD-PARTY-NOTICES.txt)

<details>
<summary>在找之前的详细说明？</summary>

<a id="behavior-and-invariants"></a><a id="keyboard-shortcuts"></a><a id="development"></a><a id="source-map"></a><a id="data-and-synchronization"></a><a id="linux-ubuntu-2604"></a><a id="security"></a><a id="license"></a><a id="third-party-notices"></a>

功能的详细行为、数据存储、开发与发布规范见 [技术参考文档（英文）](docs/technical-reference.md)。

</details>
