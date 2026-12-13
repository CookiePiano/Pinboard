<p align="center">
  <a href="README.md">한국어</a> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <b>日本語</b> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard アプリアイコン" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>デスクトップに貼ってすぐ書ける半透明の付箋メモ</b><br>
アカウント不要でこの PC に保存し、必要なときだけクラウドフォルダー・ZIP バックアップ・AI (MCP) を連携できる<br>
Windows 11 · Ubuntu Linux デスクトップメモアプリ</p>

<div align="center">

| 項目 | 内容 |
| :---: | :---: |
| 最新リリース | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| 対応環境 | Windows 11 x64 · Linux (Ubuntu 24.04 / 26.04 LTS x64) |
| Windows ダウンロード | [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) |
| Linux ダウンロード | [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| ライセンス | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## なぜ必要か

ちょっとした予定や思いつきは、書く場所が遠いとそのまま忘れてしまいます。重たいノートアプリやブラウザタブは開くのが面倒で、先にアカウント登録を求められることも少なくありません。**Pinboard はデスクトップに半透明のメモとしてそのまま置いておける**ため、思いついた瞬間に書き留め、必要なときだけクラウドフォルダーや AI と連携できます。

## 画面

Pinboard の実際の画面を、架空のサンプルメモのみでキャプチャしています。

**メモ** — 1 行目がタイトル風に表示され、入力と同時に自動保存されます。上部ボタンから新しいメモ、カレンダー、見た目、表示位置をすぐ切り替えられます。

![今日の予定を書いた Pinboard のサンプルメモ](docs/images/guide/ja/note.png)

**メモカレンダー** — 作成日を選ぶとその日に作ったメモの一覧が表示されます。複数にチェックを入れてまとめて削除することもできます。

![選択した日付と、その日に作成したサンプルメモ](docs/images/guide/ja/calendar.png)

<details>
<summary>ほかの画面を見る（色と透明度、メモの表示位置、一般設定、ZIP バックアップ）</summary>

<div align="center">

| 色と透明度・フォント | メモの表示位置 |
| :---: | :---: |
| ![色、透明度、フォント、文字サイズの設定](docs/images/guide/ja/appearance.png) | ![通常、常に最前面、デスクトップの表示位置](docs/images/guide/ja/pin.png) |

</div>

<div align="center">

| 一般設定（言語・外観・ショートカット） | 同期と ZIP バックアップ |
| :---: | :---: |
| ![言語、外観、自動起動、ショートカットの一般設定](docs/images/guide/ja/settings.png) | ![同期設定のエクスポートとインポートボタン](docs/images/guide/ja/backup.png) |

</div>

すべての画像は架空のサンプルデータのみを使用しています。手順ごとの説明は [画像で見る使い方ガイド](docs/user-guide.ja.md) にあります。

</details>

## 使い方の流れ

<div align="center">

| タイミング | Pinboard の動作 |
| :---: | :---: |
| 初回起動 | **この PC** への保存モードで起動します。アカウントや AI 設定なしですぐ書き始められます |
| メモを書く | 1 行目をタイトル風に整え、入力内容を自動保存します。**＋** で作る新しいメモは色・透明度・サイズ・背景画像を引き継ぎます |
| 見た目と固定 | 6 色・透明度・フォント・背景写真を選び、メモを **通常**・**常に最前面**・**デスクトップ** のいずれかに固定します |
| 日付から探す | **メモカレンダー** で作成日を選んでメモを開きます。チェックボックスで複数メモの一括削除もできます |
| バックアップ・同期・AI | 必要なときだけ **同期** から ZIP バックアップやクラウドフォルダーをつなぎ、**AI と連携** で MCP を手動有効化します |

</div>

## 主な機能

### 1. デスクトップに貼れる半透明メモ

メモごとに 6 つの色（**フロスト**、**セージ**、**ライラック**、**アンバー**、**ローズ**、**インク**）と **透明度** を調整できます。Windows では透明度が 70% 以上になるとアクリルぼかしを自動でオフにし、文字に薄い縁取りを付けて視認性を保ちます。

<div align="center">

| メモの表示位置 | 動作 |
| :---: | :---: |
| **通常** | 通常のウィンドウと同じように重なります |
| **常に最前面** | 他のウィンドウより前に表示します |
| **デスクトップ** | 他のウィンドウの後ろでデスクトップに固定します |

</div>

メモをクリックしてフォーカスすると一時的に前面へ上がり、フォーカスが外れると選んだ固定モードに戻ります。

### 2. すばやい編集と書式

- **自動保存と 1 行目タイトル**：保存ボタンなしで入力即保存され、1 行目がタイトルとして表示されます。**×**（**非表示**）は削除ではなく一時非表示で、トレイメニューの **すべてのメモを表示** から戻せます。**メモを削除** は 2 回クリックで確定します。
- **Markdown リストとリンク**：箇条書きリストと `http://`・`https://`・`www.` リンクに対応しています。クリックで既定のブラウザが開き、ドラッグや矢印キーでリンク内の文字を編集できます。
- **テキスト選択ツール**：文字を選択すると **B / I / − / + / H** ツールバーが現れ、**太字**・**斜体**・**文字サイズの調整**・**蛍光ペン**（6 色プリセット＋色を指定、変更幅 pt 設定可）を適用できます。元に戻す・やり直し・同期にも対応します。
- **フォントと背景画像**：**フォント設定** でこの PC の既定フォント（既定は Pretendard）やメモごとのフォントを指定できます。**デザイン → 背景画像** では JPG・PNG・WebP 写真を縦横比のまま中央切り抜きで配置し、**画像の透明度** を個別に調整できます。

### 3. 作成日ごとのメモカレンダー

- **メモカレンダー** はメモを **作成日** ごとに件数表示・プレビューします。カードをクリックするとそのメモだけが開きます。
- 複数のメモカードにチェックを入れ、ごみ箱ボタン（**選択したメモを削除**）を 2 回押すと一括削除でき、クラウド同期にも反映されます。
- カレンダー自身の **カレンダーの表示位置** もこの PC に個別に保存されます。

### 4. クラウド同期と ZIP バックアップ

- 初期設定の保存先は **この PC** で、クラウド通信は一切行いません。
- 複数 PC で同じメモを使う場合は、**設定 → 同期** で **外部クラウド** を選び、同期フォルダー（Windows は Google Drive for Desktop、Linux は rclone や Insync など。[接続ガイド（英語）](docs/google-drive-setup.md)）を接続します。メモは `Pinboard/notes` 経由で同期され、ウィンドウ位置と固定方法は PC ごとに保持されます。
- **競合の保護**：編集は常に削除より優先され、2 台の PC で同時に編集した場合はもう一方の内容を競合コピーとして別に残します。
- **ZIP バックアップ**：**設定 → 同期 → 設定とメモのエクスポート** の **エクスポート** で、メモ・背景画像・書式・設定・ウィンドウ位置を Downloads フォルダーへ `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip` として保存します。**インポート** 時は元の状態を先に自動バックアップしてから復元します。

### 5. 選択式の AI 連携（MCP）

- 初期状態では無効で、**この PC でユーザーが明示的にセットアップし許可した場合のみ**動作します。起動、設定画面の表示、ZIP インポートが裏で MCP を構築したり外部 AI アプリの設定を書き換えたりすることはありません。
- **設定 → AI と連携** で **ChatGPT**（Codex）、**Claude**、**Gemini**（Antigravity）を選び、**自動で接続** を押すと **MCP をセットアップ**・**MCP 接続を許可**・選択アプリの設定ファイル登録まで一括で行います。既存の設定ファイルは `*.pinboard.bak` にバックアップされ、ほかの項目や TOML コメントは維持されます。**手動で設定** からコピーして登録することもできます。
- 接続許可中、AI アプリはローカル stdio MCP 経由で 5 つのツールを呼び出せます：`list_notes`、`read_note`、`create_note`、`update_note`、`delete_note`。メモ以外のファイルや設定にはアクセスしません（[AI 連携仕様（英語）](docs/ai-collaboration.md)）。

### 6. プライバシーと信頼性

- アカウント登録、サインイン、利用統計の送信、クラッシュ自動アップロードはありません。
- **保存失敗からの保護**：空き容量不足や権限エラーで保存に失敗しても、未保存テキストを画面に残したまま再試行でき、書き込めるまで非表示・終了・ZIP エクスポートで内容を失わないようにします。
- **6 言語対応と外観テーマ**：**一般 → 言語** で韓国語・English・简体中文・日本語・Français・Español を即時切り替えでき、メモ本文は翻訳されません。**外観** は **システム**・**ライトモード**・**ダークモード** に対応します。
- メモと ZIP バックアップは暗号化されないファイルとして保存されるため、パスワードなどの機密情報は書かないでください。

## インストールと実行

### Windows 11 x64

1. インストーラー版：[`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) を実行してインストールし、スタートメニューから **Pinboard** を開きます。
2. ポータブル版（インストール不要）：[`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) を展開して `Pinboard.exe` を実行します（ZIP 内から直接起動しないでください）。

### Linux (Ubuntu 24.04 / 26.04 LTS x64)

[`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) をダウンロードしてインストールします。

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard
```

`pinboard --settings` で設定画面を直接開けます。起動中に再度 `pinboard` を実行すると新しいメモが開きます。

初回起動時は韓国語で表示されます。メモの歯車から **일반 → 언어 (Language Setting) → 日本語** を選んで切り替えてください。自動起動（**一般 → サインイン時に Pinboard を起動**）とグローバルショートカット（**ショートカットを有効にする**）は初期状態ではオフです。

> 初回公開バージョン 0.1.0（`v0.1.0-r3`）はコード署名がないため、Windows に発行元不明の警告が表示される場合があります。[公式リリース](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3)、[ダウンロード時の確認事項](docs/user-guide.ja.md#download-safety)、[ファイル検証ガイド（英語）](docs/download-verification.md) を確認し、Windows のセキュリティ保護は有効なままにしてください。

**[画像で見る使い方ガイド →](docs/user-guide.ja.md)**

ガイドの言語：[한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)

## Windows と Linux の違い

<div align="center">

| 機能 | Windows 11 x64 | Linux (Ubuntu 24.04 / 26.04 LTS) |
| :---: | :---: | :---: |
| 半透明の背景 | 半透明＋Windows 11 アクリルぼかし（透明度 70% 以上でぼかし解除） | 半透明に対応（アクリルぼかし非対応） |
| ウィンドウ移動・スナップ | 作業領域の端や他メモへのマグネットスナップ（サイズ維持） | X11/XWayland で自由移動・位置復元（スナップなし、純粋な Wayland は位置復元制限） |
| ウィンドウのサイズ変更 | 標準フレーム＋メモ右下のサイズ変更ハンドル | 枠なしのメモ・カレンダー・設定ウィンドウすべてに 8 方向（4 辺＋4 角）ハンドルを提供 |
| グローバルショートカット | 全アプリでグローバル動作（Ctrl / Alt / Windows キー） | フォーカス中の X11/XWayland ウィンドウで動作。GNOME Wayland 全体ではカスタムショートカットに `pinboard` を割り当て |
| トレイアイコン | タスクバー通知領域に標準表示（右クリックでメニュー、ダブルクリックで新規メモ） | StatusNotifier/AppIndicator を使用（Ubuntu GNOME 上部バー表示には AppIndicator 拡張が必要） |
| サインイン自動起動 | Windows ユーザーサインイン自動起動登録（任意） | `~/.config/autostart/Pinboard.desktop` を作成（任意） |
| 資格情報ストレージ | Windows 資格情報マネージャー（`keyring`） | Linux Secret Service（`keyring`） |

</div>

## ソースからビルド

`package-lock.json` と `src-tauri/Cargo.lock` に対応する Node.js（20.19+ または 22.12+）、npm、Rust stable が必要です。Windows は MSVC ツールチェーンと WebView2、Ubuntu Linux は `bash scripts/setup-linux.sh` で GTK3/WebKitGTK 開発パッケージを用意します。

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

`build-linux.sh` はフロントエンドビルド、第三者通知の生成、セキュリティおよび GLib バックポート検証（`node scripts/test-security.mjs` と `cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test glib_variant`）を実行し、`Pinboard_0.1.0_amd64.deb` を出力します。

<div align="center">

| レイヤー | 構成 |
| :---: | :---: |
| デスクトップ基盤・バックエンド | Tauri 2 · Rust (Edition 2021) |
| フロントエンド・エディター | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| アイコン・既定フォント | Lucide (`@lucide/svelte`) · Pretendard 1.3.9 |
| 既定データフォルダー | Windows `%APPDATA%\dev.pinboard.notes` · Linux `~/.local/share/dev.pinboard.notes`（`PINBOARD_DATA_DIR` で分離可） |

</div>

```text
src/
  lib/note/       メモウィンドウ UI、CodeMirror エディター、書式・リンク・保存キュー
  lib/calendar/   メモカレンダー UI と日付処理
  lib/settings/   一般・フォント・デザイン・同期・AI・情報の設定パネル
  lib/mcp/        AI 連携（MCP）UI とクライアント設定生成
  lib/locales/    6 言語カタログ（i18n.ts と連携：ko・en・zh・ja・fr・es）

src-tauri/src/
  model.rs        メモ JSON スキーマと後方互換の同期ハッシュ
  store.rs        ローカルメモ保存とデバイス固有のウィンドウ状態（local-state.json）
  sync/           3-way フォルダー同期、競合コピー保護、ワーカー・キーリング
  platform/       Windows（アクリル・スナップ・固定）と Linux（X11/Wayland ヒント）
  windows.rs      メモ・設定ウィンドウのライフサイクルと PC ごとの配置
  transfer.rs     ZIP エクスポート・インポート、検証、自動バックアップ・ロールバック
  mcp/            ローカル stdio MCP サーバー、明示的構築、AI アプリ自動登録
```

## 既知の制限

- **未署名の 0.1.0 バイナリ**：初回公開版 0.1.0 は Authenticode 署名がないため、Windows で発行元不明の警告が出る場合があります。署名済みビルドは `0.1.1` 以降の新バージョンで配布予定です（[コード署名ポリシー（英語）](docs/code-signing-policy.md)）。
- **GNOME Wayland のグローバルショートカット範囲**：Linux 標準の XWayland セッションでは、X11 グローバルショートカット（`XGrabKey`）は XWayland ウィンドウにフォーカスがある間だけ反応します。すべてのネイティブ Wayland アプリから新規メモを開くには、GNOME の **設定 → キーボード → ショートカットの表示とカスタマイズ → 独自ショートカット** に `pinboard` を割り当ててください。
- **Linux のアクリルぼかし非対応**：Linux では透明度に対応していますが、Windows 11 のアクリルぼかしや端スナップは動作しません。純粋な Wayland（`GDK_BACKEND=wayland`）ではコンポジターの仕様により位置復元やデスクトップ固定が制限されます。
- **Ubuntu GNOME 上部バーのトレイアイコン**：`.deb` パッケージは AppIndicator 拡張を推奨パッケージとして指定していますが、GNOME セッション側で AppIndicator 拡張（`ubuntu-appindicators@ubuntu.com` など）が無効だとトレイアイコンが表示されない場合があります。その場合は `pinboard --settings` で設定画面を開けます。

## ライセンスとドキュメント

Pinboard 本体のコードは [MIT ライセンス](LICENSE) で公開しています。アプリアイコンは本プロジェクト向けに描き起こしたドット絵、UI アイコンは Lucide（ISC）、既定フォントは Pretendard（OFL-1.1）を使用しています。第三者ライセンス全文と Linux GLib バックポートの修正表示は [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) に収録しています。

[使い方ガイド](docs/user-guide.ja.md) · [問題を報告](https://github.com/CookiePiano/Pinboard/issues) · [技術リファレンス（英語）](docs/technical-reference.md) · [Ubuntu Linux ガイド（英語）](docs/linux-ubuntu-26.04.md)

[プライバシー（英語）](docs/privacy.md) · [セキュリティ（英語）](SECURITY.md) · [コード署名ポリシー（英語）](docs/code-signing-policy.md) · [MIT ライセンス](LICENSE) · [第三者に関する通知](THIRD-PARTY-NOTICES.txt)

<details>
<summary>以前の詳しい説明をお探しですか？</summary>

<a id="behavior-and-invariants"></a><a id="keyboard-shortcuts"></a><a id="development"></a><a id="source-map"></a><a id="data-and-synchronization"></a><a id="linux-ubuntu-2604"></a><a id="security"></a><a id="license"></a><a id="third-party-notices"></a>

動作の詳細、データ保存、開発および配布規約は [技術リファレンス（英語）](docs/technical-reference.md) にあります。

</details>
