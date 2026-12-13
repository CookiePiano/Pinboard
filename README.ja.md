<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <b>日本語</b> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>デスクトップに貼ってすぐ書ける半透明の付箋メモ</b><br>
アカウント不要でローカル保存し、必要なときだけクラウドフォルダー・ZIP バックアップ・AI (MCP) を連携できる<br>
Windows 11 · Ubuntu Linux メモアプリ</p>

<div align="center">

| 項目 | 内容 |
| :---: | :---: |
| 最新リリース | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| 対応環境 | Windows 11 x64 · Ubuntu 24.04 / 26.04 LTS x64 |
| ダウンロード | [Windows インストーラー](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [Windows ポータブル](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) · [Ubuntu `.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| ライセンス | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## なぜ必要か

ちょっとしたメモはアプリを開くあいだに忘れてしまいます。重たいノートアプリは手間がかかり、先にログインを求められることも多くあります。**Pinboard はデスクトップに半透明メモとして常駐し**、思いついた瞬間に書けて、必要なときだけクラウドや AI を接続できます。

## 画面

**メモ** — 1 行目がタイトル風に表示され、入力と同時に保存されます。

![メモ画面](docs/images/guide/ja/note.png)

**メモカレンダー** — 作成日からメモを開いたり、複数選んでまとめて削除したりできます。

![メモカレンダー画面](docs/images/guide/ja/calendar.png)

<details>
<summary>ほかの画面を見る（色と透明度 · メモの表示位置 · 一般設定 · ZIP バックアップ）</summary>

<div align="center">

| 色と透明度 · フォント | メモの表示位置 |
| :---: | :---: |
| ![色と透明度 · フォント](docs/images/guide/ja/appearance.png) | ![メモの表示位置](docs/images/guide/ja/pin.png) |

</div>

<div align="center">

| 一般設定 | 同期 · ZIP バックアップ |
| :---: | :---: |
| ![一般設定](docs/images/guide/ja/settings.png) | ![同期 · ZIP バックアップ](docs/images/guide/ja/backup.png) |

</div>

</details>

## 主な機能

### 1. 半透明メモと表示位置

6 色（**フロスト**、**セージ**、**ライラック**、**アンバー**、**ローズ**、**インク**）と **透明度** をメモごとに設定できます。**＋** で作る新しいメモは色・透明度・サイズ・背景画像を引き継ぎます。

<div align="center">

| メモの表示位置 | 動作 |
| :---: | :---: |
| **通常** | 通常のウィンドウと同様に重なる |
| **常に最前面** | 常に他ウィンドウより前に表示 |
| **デスクトップ** | 他ウィンドウの後ろ、デスクトップに固定 |

</div>

### 2. 編集と見た目

- **自動保存**：入力と同時に保存されます。**×**（**非表示**）はトレイの **すべてのメモを表示** で戻せ、**メモを削除** は 2 回クリックで実行します。
- **書式・リンク**：Markdown リストと `http://`・`https://`・`www.` リンクに対応。文字選択で **太字**・**斜体**・**文字サイズの調整**・**蛍光ペン** バーが表示されます。
- **フォント・背景**：**フォント設定** で既定フォント（Pretendard）やメモ別フォントを選び、**デザイン → 背景画像** で JPG/PNG/WebP 画像と **画像の透明度** を調整します。
- **言語・外観**：**一般 → 言語** で 6 言語を即時切替でき、**外観** は **システム**・**ライトモード**・**ダークモード** に対応します。

### 3. メモカレンダー

**メモカレンダー** で作成日ごとのメモを閲覧・開封でき、複数チェックして **選択したメモを削除**（2 回クリック）で一括削除できます。**カレンダーの表示位置** は PC ごとに保存します。

### 4. ローカル保存 · クラウド同期 · ZIP バックアップ

- **ローカル既定**：既定は **この PC** で、アカウントや外部送信なしでローカル保存します。
- **クラウドフォルダー同期**：**設定 → 同期** で **外部クラウド** フォルダー（Google Drive for Desktop、rclone、Insync など）を接続すると `Pinboard/notes` 経由で同期します（[設定ガイド](docs/google-drive-setup.md)）。ウィンドウ位置と固定方法は PC ごとに保持し、編集は削除に優先、同時編集は競合コピーを残します。
- **ZIP バックアップ**：**設定とメモのエクスポート** の **エクスポート** でメモ・画像・書式・設定を `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip` に保存します。**インポート** 前に現在の状態を自動バックアップします。
- **保存保護**：書き込み失敗時も未保存内容を保持して再試行できます。メモと ZIP は暗号化されないためパスワード等の機密情報は書かないでください。

### 5. 選択式の AI 連携（MCP）

既定でオフで、**設定 → AI と連携** から手動で有効化したときのみ動作します。**ChatGPT**（Codex）、**Claude**、**Gemini**（Antigravity）向けに **自動で接続**（既存設定を `*.pinboard.bak` に退避）と **手動で設定** を用意し、ローカル stdio MCP で 5 ツール（`list_notes`, `read_note`, `create_note`, `update_note`, `delete_note`）のみ公開します（[AI 連携仕様](docs/ai-collaboration.md)）。

## インストールと実行

**Windows 11 x64**
- インストーラー：[`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) を実行後、スタートメニューから **Pinboard** を起動
- ポータブル：[`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) を展開して `Pinboard.exe` を実行

**Linux (Ubuntu 24.04 / 26.04 LTS x64)**

[`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) をダウンロードしてインストールします。

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard          # 新規メモ（設定は pinboard --settings）
```

初回は韓国語で起動します（**일반 → 언어 (Language Setting) → 日本語** で切替）。**一般 → サインイン時に Pinboard を起動** と **ショートカットを有効にする** は既定でオフです。

> `0.1.0`（`v0.1.0-r3`）は未署名のため、Windows で発行元不明の警告が出る場合があります。[公式リリース](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3)・[ダウンロード確認](docs/user-guide.ja.md#download-safety)・[ファイル検証（英語）](docs/download-verification.md) をご確認ください。

**[使い方ガイド →](docs/user-guide.ja.md)**（[한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)）

## Windows · Linux の違い

<div align="center">

| 項目 | Windows 11 x64 | Ubuntu 24.04 / 26.04 LTS x64 |
| :---: | :---: | :---: |
| 半透明 | 半透明＋アクリルぼかし（透明度 70% 以上で解除） | 半透明（アクリルぼかし非対応） |
| 移動・スナップ | 画面端・メモ間へのマグネットスナップ | X11/XWayland 自由移動・位置復元（スナップなし） |
| サイズ変更 | 標準枠＋右下ハンドル | 全ウィンドウ 8 方向ハンドル |
| グローバルショートカット | 全アプリでグローバル動作 | XWayland フォーカス時動作（Wayland 全体はシステム設定で `pinboard` 登録） |
| トレイアイコン | 通知領域に標準表示 | AppIndicator 拡張が必要（非表示時は `pinboard --settings`） |
| 自動起動 | Windows サインイン自動起動 | `~/.config/autostart/Pinboard.desktop` |
| データフォルダー | `%APPDATA%\dev.pinboard.notes` | `~/.local/share/dev.pinboard.notes` |

</div>

> 純粋な Wayland（`GDK_BACKEND=wayland`）ではコンポジター仕様により位置復元とデスクトップ固定が制限されます。

## ソースからビルド

Node.js（20.19+ または 22.12+）、npm、Rust stable が必要です。Windows は MSVC・WebView2、Ubuntu は `scripts/setup-linux.sh` で GTK3/WebKitGTK 依存を導入します。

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

| レイヤー | 技術スタック |
| :---: | :---: |
| デスクトップ・バックエンド | Tauri 2 · Rust (Edition 2021) |
| フロントエンド・エディター | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| アイコン・既定フォント | Lucide · Pretendard 1.3.9 |

</div>

```text
src/lib/        note（エディター・書式・保存キュー）· calendar · settings · mcp · locales（6 言語）
src-tauri/src/  model · store · sync · platform（Windows/Linux）· windows · transfer · mcp
```

## ドキュメントとライセンス

[MIT ライセンス](LICENSE) で公開しています。第三者ライセンスと Linux GLib バックポート通知は [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) に収録しています。

[使い方ガイド](docs/user-guide.ja.md) · [問題を報告](https://github.com/CookiePiano/Pinboard/issues) · [技術リファレンス（英語）](docs/technical-reference.md) · [Ubuntu ガイド（英語）](docs/linux-ubuntu-26.04.md) · [プライバシー](docs/privacy.md) · [セキュリティ](SECURITY.md) · [コード署名ポリシー](docs/code-signing-policy.md)
