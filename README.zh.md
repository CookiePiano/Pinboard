<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <b>简体中文</b> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>贴在桌面上的半透明便签</b><br>
无需账号、默认本地保存，按需连接云端文件夹、ZIP 备份与 AI (MCP) 的<br>
Windows 11 · Ubuntu Linux 便签应用</p>

<div align="center">

| 项目 | 内容 |
| :---: | :---: |
| 最新发布 | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| 平台 | Windows 11 x64 · Ubuntu 24.04 / 26.04 LTS x64 |
| 下载 | [Windows 安装版](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [Windows 便携版](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) · [Ubuntu `.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| 许可证 | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## 为什么需要 Pinboard

临时想法在打开应用的空隙里就容易忘记。厚重的笔记软件打开麻烦，还常常要求先登录。**Pinboard 以半透明便签直接停留在桌面上**，想到就能立刻记下，仅在需要时开启云同步或 AI 协作。

## 界面一览

**便签** — 第一行显示为标题，输入即自动保存。

![便签界面](docs/images/guide/zh/note.png)

**便签日历** — 按创建日期打开当天便签，或勾选多条批量删除。

![便签日历界面](docs/images/guide/zh/calendar.png)

<details>
<summary>查看更多界面（颜色与透明度 · 便签位置 · 常规设置 · ZIP 备份）</summary>

<div align="center">

| 颜色与透明度 · 字体 | 便签位置 |
| :---: | :---: |
| ![颜色与透明度 · 字体](docs/images/guide/zh/appearance.png) | ![便签位置](docs/images/guide/zh/pin.png) |

</div>

<div align="center">

| 常规设置 | 同步 · ZIP 备份 |
| :---: | :---: |
| ![常规设置](docs/images/guide/zh/settings.png) | ![同步 · ZIP 备份](docs/images/guide/zh/backup.png) |

</div>

</details>

## 主要功能

### 1. 半透明便签与固定方式

每条便签可选 6 种配色（**霜白**、**鼠尾草绿**、**丁香紫**、**琥珀黄**、**玫瑰红**、**墨黑**）并调节 **透明度**。点击 **＋** 新建便签时会继承当前颜色、透明度、大小与背景图片。

<div align="center">

| 便签位置 | 行为 |
| :---: | :---: |
| **普通** | 按普通窗口顺序叠放 |
| **始终置顶** | 始终显示在其他窗口前方 |
| **桌面** | 固定在桌面上，位于其他窗口后方 |

</div>

### 2. 编辑与外观

- **自动保存**：输入即保存。**×**（**隐藏**）可通过托盘 **显示所有便签** 找回；**删除便签** 需点击两次。
- **格式与链接**：支持 Markdown 列表及 `http://`、`https://`、`www.` 链接。选中文字后显示 **粗体**、**斜体**、**调整字号**、**荧光笔** 工具栏。
- **字体与背景**：在 **字体设置** 指定默认字体（Pretendard）或单条便签字体，在 **设计 → 背景图片** 添加 JPG/PNG/WebP 图片并调节 **图片透明度**。
- **语言与主题**：在 **常规 → 语言** 即时切换 6 种语言，**外观** 支持 **跟随系统**、**浅色模式**、**深色模式**。

### 3. 便签日历

在 **便签日历** 中按创建日期浏览并打开便签，也可勾选多条后双击 **删除所选便签** 批量删除。**日历位置** 按电脑独立记忆。

### 4. 本地保存 · 云端同步 · ZIP 备份

- **默认本地**：默认模式为 **此电脑**，无需账号，不产生云端流量。
- **云端文件夹同步**：在 **设置 → 同步** 切换到 **外部云存储** 并连接同步文件夹（Google Drive for Desktop、rclone、Insync 等），通过 `Pinboard/notes` 同步内容（[设置说明](docs/google-drive-setup.md)）。窗口位置和固定模式各设备独立，编辑优先于删除，同时修改会保留冲突副本。
- **ZIP 备份**：**导出设置和便签** 中的 **导出** 会将便签、图片、格式与设置打包为 `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`，**导入** 前自动备份当前状态。
- **保存保护**：写入失败时会保留编辑内容以便重试。便签与 ZIP 未加密，请勿存放密码等敏感信息。

### 5. 可选 AI 协作（MCP）

默认关闭，仅在 **设置 → 与 AI 协作** 中手动配置并允许后启用。支持为 **ChatGPT**（Codex）、**Claude**、**Gemini**（Antigravity）一键 **自动连接**（原配置备份为 `*.pinboard.bak`）或 **手动设置**，通过本地 stdio MCP 提供 5 个工具（`list_notes`、`read_note`、`create_note`、`update_note`、`delete_note`）（[AI 协作说明](docs/ai-collaboration.md)）。

## 安装与运行

**Windows 11 x64**
- 安装版：运行 [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe)，从开始菜单打开 **Pinboard**
- 便携版：解压 [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) 后运行 `Pinboard.exe`

**Linux (Ubuntu 24.04 / 26.04 LTS x64)**

下载 [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) 并安装：

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard          # 新建便签（打开设置：pinboard --settings）
```

首次启动为韩语界面（**일반 → 언어 (Language Setting) → 简体中文** 切换）。**常规 → 登录时启动 Pinboard** 与 **启用快捷键** 默认关闭。

> `0.1.0`（`v0.1.0-r3`）尚未签名，Windows 可能提示未知发布者。详见 [官方发布](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3)、[下载说明](docs/user-guide.zh.md#download-safety) 与 [文件验证（英文）](docs/download-verification.md)。

**[使用指南 →](docs/user-guide.zh.md)**（[한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)）

## Windows · Linux 差异

<div align="center">

| 项目 | Windows 11 x64 | Ubuntu 24.04 / 26.04 LTS x64 |
| :---: | :---: | :---: |
| 半透明 | 半透明 + 亚克力模糊（透明度 ≥70% 关闭） | 半透明（无亚克力模糊） |
| 拖动与吸附 | 屏幕边缘与便签间磁力吸附 | X11/XWayland 自由拖动与位置恢复（无吸附） |
| 窗口缩放 | 原生边框 + 右下角手柄 | 所有窗口 8 方向边框手柄 |
| 全局快捷键 | 所有应用全局生效 | XWayland 聚焦窗口生效（Wayland 全局请将系统快捷键绑定到 `pinboard`） |
| 托盘图标 | 通知区域原生显示 | 需 AppIndicator 扩展（未显示时运行 `pinboard --settings`） |
| 登录自启 | Windows 登录自启项 | `~/.config/autostart/Pinboard.desktop` |
| 数据目录 | `%APPDATA%\dev.pinboard.notes` | `~/.local/share/dev.pinboard.notes` |

</div>

> 纯 Wayland（`GDK_BACKEND=wayland`）受合成器策略限制，不支持窗口位置恢复与桌面固定。

## 从源码构建

需要 Node.js（20.19+ 或 22.12+）、npm 与 Rust stable。Windows 需 MSVC 与 WebView2；Ubuntu 可通过 `scripts/setup-linux.sh` 安装 GTK3/WebKitGTK 依赖。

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

| 层级 | 技术栈 |
| :---: | :---: |
| 桌面与后端 | Tauri 2 · Rust (Edition 2021) |
| 前端与编辑器 | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| 图标与默认字体 | Lucide · Pretendard 1.3.9 |

</div>

```text
src/lib/        note（编辑器·格式·保存队列）· calendar · settings · mcp · locales（6 种语言）
src-tauri/src/  model · store · sync · platform（Windows/Linux）· windows · transfer · mcp
```

## 文档与许可证

基于 [MIT 许可证](LICENSE) 发布，第三方许可与 Linux GLib 补丁说明见 [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt)。

[使用指南](docs/user-guide.zh.md) · [报告问题](https://github.com/CookiePiano/Pinboard/issues) · [技术参考（英文）](docs/technical-reference.md) · [Ubuntu 指南（英文）](docs/linux-ubuntu-26.04.md) · [隐私](docs/privacy.md) · [安全](SECURITY.md) · [代码签名政策](docs/code-signing-policy.md)
