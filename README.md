<p align="center">
  <b>한국어</b> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard 앱 아이콘" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>바탕화면에 붙여 두고 바로 적는 반투명 스티커 메모</b><br>
계정 없이 이 PC에 저장하고, 원할 때만 클라우드 폴더·ZIP 백업·AI(MCP)를 연결하는<br>
Windows 11 · Ubuntu Linux 데스크톱 메모 앱</p>

<div align="center">

| 항목 | 내용 |
| :---: | :---: |
| 최신 릴리스 | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| 플랫폼 | Windows 11 x64 · Linux (Ubuntu 24.04 / 26.04 LTS x64) |
| Windows 다운로드 | [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) |
| Linux 다운로드 | [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| 라이선스 | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## 왜 필요한가

할 일과 짧은 생각은 적을 자리가 멀면 그대로 잊힙니다. 무거운 노트 앱이나 브라우저 탭은 열기 번거롭고, 회원가입과 클라우드 계정을 먼저 요구하는 경우가 많습니다. **Pinboard는 바탕화면에 반투명 메모로 바로 떠 있어** 생각난 순간 적고, 필요할 때만 클라우드 폴더나 AI를 연결합니다.

## 화면

실제 Pinboard 인터페이스에서 설명용 예시 메모만으로 캡처한 화면입니다.

**메모** — 첫 줄이 제목처럼 표시되고, 입력 즉시 자동 저장됩니다. 위쪽 버튼으로 새 메모, 달력, 꾸미기, 고정 위치를 바로 바꿉니다.

![오늘 할 일을 적은 Pinboard 메모 화면](docs/images/guide/ko/note.png)

**메모 달력** — 작성한 날짜를 누르면 그날 만든 메모 목록이 열립니다. 여러 메모를 체크해 한 번에 지울 수도 있습니다.

![날짜를 선택하면 예시 메모 목록이 나타나는 달력](docs/images/guide/ko/calendar.png)

<details>
<summary>앱 화면 더 보기 (색과 투명도, 메모 위치, 일반 설정, ZIP 백업)</summary>

<div align="center">

| 색과 투명도 · 글꼴 | 메모 위치 |
| :---: | :---: |
| ![색과 투명도, 글꼴과 글자 크기를 고르는 화면](docs/images/guide/ko/appearance.png) | ![일반, 항상 위, 바탕화면 고정 방식 선택 화면](docs/images/guide/ko/pin.png) |

</div>

<div align="center">

| 일반 설정 (언어·화면 모드·단축키) | 동기화 및 ZIP 백업 |
| :---: | :---: |
| ![언어, 화면 모드, 자동 실행과 단축키를 바꾸는 일반 설정](docs/images/guide/ko/settings.png) | ![설정 및 메모 내보내기의 내보내기와 불러오기 버튼](docs/images/guide/ko/backup.png) |

</div>

모든 화면은 합성 예시 데이터만 사용했습니다. 단계별 안내는 [그림으로 보는 사용 가이드](docs/user-guide.md)에 있습니다.

</details>

## 사용 흐름

<div align="center">

| 언제 | Pinboard가 하는 일 |
| :---: | :---: |
| 첫 실행 | **현재 PC** 저장 모드로 열립니다. 회원가입·AI 설정 없이 바로 메모를 적을 수 있습니다 |
| 메모 작성 | 첫 줄을 제목처럼 꾸미고 입력 즉시 저장합니다. **＋**로 새 메모를 만들면 색·투명도·크기·배경 이미지를 이어받습니다 |
| 꾸미기·고정 | 6가지 색, 투명도, 글꼴, 배경 이미지를 고릅니다. 메모를 **일반**·**항상 위**·**바탕화면** 중 하나로 고정합니다 |
| 날짜로 찾기 | **메모 달력**에서 작성한 날짜를 눌러 메모를 바로 엽니다. 체크박스로 여러 메모를 선택해 지울 수 있습니다 |
| 백업·동기화·AI | 필요할 때만 **동기화**에서 ZIP 백업이나 클라우드 폴더를 연결하고, **AI 와 협업**에서 MCP 연결을 직접 켭니다 |

</div>

## 주요 기능

### 1. 바탕화면에 붙는 반투명 메모

메모마다 6가지 색상(**서리**, **세이지**, **라일락**, **호박**, **장미**, **먹**)과 **투명도**를 조절할 수 있습니다. Windows에서는 투명도가 70% 이상일 때 아크릴 블러를 끄고 글자에 얇은 윤곽선을 더해 가독성을 유지합니다.

<div align="center">

| 메모 위치 | 동작 |
| :---: | :---: |
| **일반** | 다른 창과 똑같이 겹칩니다 |
| **항상 위** | 다른 창보다 늘 앞에 둡니다 |
| **바탕화면** | 다른 창 뒤, 바탕화면에 붙여 둡니다 |

</div>

메모를 클릭해 포커스를 주면 잠시 앞으로 올라오고, 다른 창으로 넘어가면 선택한 고정 위치로 돌아갑니다.

### 2. 빠른 편집과 서식

- **자동 저장과 첫 줄 제목**: 저장 버튼 없이 입력 즉시 저장되며 첫 줄은 제목 스타일로 표시됩니다. 메모의 **×**(**숨기기**)는 삭제가 아니라 숨기기이며, 트레이 메뉴의 **모든 메모 보이기**로 다시 띄울 수 있습니다. 삭제(**메모 삭제**)는 두 번 눌러야 실행됩니다.
- **마크다운 목록과 링크**: 목록 문법과 `http://`, `https://`, `www.` 링크를 지원합니다. 링크를 클릭하면 기본 브라우저에서 열리고, 드래그나 방향키로 링크 안의 글자를 고칠 수 있습니다.
- **텍스트 선택 도구**: 글자를 드래그하면 **B / I / − / + / H** 도구 막대가 나타나 **볼드체**, **기울이기**, **글자 크기 조절**, **형광펜**(6가지 기본색 + 직접 색상 선택)을 적용합니다. 실행 취소·다시 실행·동기화를 모두 지원합니다.
- **글꼴과 배경 이미지**: **폰트 설정**에서 PC 기본 글꼴(기본값 Pretendard)이나 메모별 글꼴을 지정할 수 있습니다. **디자인** → **배경 이미지**에서 JPG·PNG·WebP 사진을 붙이면 비율을 유지해 가운데 채움으로 표시되며 **이미지 투명도**를 따로 조절할 수 있습니다.

### 3. 날짜별 메모 달력

- **메모 달력**은 메모를 **작성한 날짜** 기준으로 보여 주며, 날짜를 고르면 해당 날짜의 메모 미리보기를 표시합니다. 카드를 누르면 그 메모만 열립니다.
- 메모 카드 체크박스로 여러 항목을 고른 뒤 휴지통 버튼(**선택한 메모 삭제**)을 두 번 눌러 한꺼번에 삭제할 수 있으며, 삭제는 클라우드 동기화에도 반영됩니다.
- 달력 자체의 **달력 위치** 고정 방식도 이 PC에 별도로 기억됩니다.

### 4. 클라우드 동기화와 ZIP 백업

- 기본 저장 위치는 **현재 PC**이며 클라우드로 아무 데이터도 보내지 않습니다.
- 여러 PC에서 같은 메모를 쓰려면 **설정 → 동기화**에서 **외부 클라우드**를 선택해 공유 폴더(Windows: Google Drive for Desktop, Linux: rclone·Insync 등으로 동기화되는 폴더)를 연결하세요([클라우드 폴더 설정](docs/google-drive-setup.md)). 메모는 `Pinboard/notes`를 통해 동기화되고, 창 위치와 고정 방식은 PC마다 따로 유지됩니다.
- **충돌 보호**: 수정은 삭제보다 우선하며, 두 PC에서 동시에 고친 경우 다른 한쪽의 내용을 충돌 사본으로 따로 보관합니다.
- **ZIP 백업**: **설정 → 동기화 → 설정 및 메모 내보내기**의 **내보내기**는 메모·배경 이미지·서식·설정·창 위치를 Downloads 폴더에 `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`으로 저장합니다. **불러오기**는 기존 상태를 먼저 자동 백업한 뒤 복원합니다.

### 5. 선택형 AI 연결 (MCP)

- AI 연동은 기본값으로 꺼져 있으며 **이 PC에서 사용자가 직접 구축하고 허용해야만** 동작합니다. 앱 시작, 설정 열기, ZIP 불러오기는 MCP를 몰래 구축하거나 외부 AI 앱 설정을 바꾸지 않습니다.
- **설정 → AI 와 협업**에서 **ChatGPT**(Codex), **Claude**, **Gemini**(Antigravity)를 고르고 **자동 연결**을 누르면 **MCP 구축**, **MCP 연결 허용**, 선택한 AI 앱 설정 파일 등록까지 한 번에 진행합니다. 기존 설정 파일은 `*.pinboard.bak`으로 백업하며, 다른 항목과 TOML 주석을 보존합니다. **직접 설정하기**로 설정 텍스트만 복사할 수도 있습니다.
- 연결이 허용된 동안 AI 앱은 로컬 stdio MCP를 통해 5개 도구를 호출할 수 있습니다: `list_notes`, `read_note`, `create_note`, `update_note`, `delete_note`. 메모 밖의 파일이나 시스템 설정에는 접근하지 않습니다([AI 협업 계약](docs/ai-collaboration.md)).

### 6. 보안과 프라이버시

- 회원가입, 원격 계정, 사용 통계 수집, 크래시 업로드가 없습니다.
- **저장 실패 보호**: 저장 공간 부족이나 폴더 권한 오류로 저장이 실패하면 메모의 마지막 내용을 화면에 유지한 채 재시도할 수 있게 하며, 저장되기 전까지 숨기기·종료·ZIP 내보내기가 편집 내용을 조용히 버리지 않습니다.
- **6개 언어와 화면 모드**: **일반 → 언어 (Language Setting)**에서 한국어·English·简体中文·日本語·Français·Español을 즉시 전환할 수 있으며, 사용자가 작성한 메모는 번역하지 않습니다. **화면 모드**는 **시스템**, **라이트 모드**, **다크 모드**를 지원합니다.
- 메모와 ZIP 백업은 암호화되지 않은 일반 파일로 저장되므로 비밀번호나 민감한 자격 증명은 적지 마세요.

## 설치 및 실행

### Windows 11 x64

1. 설치형: [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe)를 내려받아 설치한 뒤 시작 메뉴에서 **Pinboard**를 실행합니다.
2. 포터블(무설치): [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip)의 압축을 푼 뒤 `Pinboard.exe`를 실행합니다(압축 파일 안에서 직접 실행하지 마세요).

### Linux (Ubuntu 24.04 / 26.04 LTS x64)

[`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb)를 내려받아 설치합니다.

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard
```

설정을 바로 열려면 `pinboard --settings`를 실행하세요. 이미 실행 중일 때 `pinboard`를 다시 실행하면 새 메모가 열립니다.

로그인 자동 실행(**일반 → 로그인하면 Pinboard 실행**)과 전역 단축키(**단축키 사용**)는 처음에는 꺼져 있으며 필요할 때 직접 켤 수 있습니다.

> 첫 공개 버전 0.1.0(`v0.1.0-r3`)은 코드 서명이 없어 Windows에서 알 수 없는 게시자 경고가 나올 수 있습니다. [공식 릴리스](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), [다운로드 확인 방법](docs/user-guide.md#download-safety), [파일 검증 안내 (English)](docs/download-verification.md)를 확인하고 Windows 보안 기능은 끄지 마세요.

**[그림으로 보는 사용 가이드 →](docs/user-guide.md)**

가이드 언어: [한국어](docs/user-guide.md) · [English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md)

## Windows와 Linux 차이

<div align="center">

| 기능 | Windows 11 x64 | Linux (Ubuntu 24.04 / 26.04 LTS) |
| :---: | :---: | :---: |
| 반투명 배경 | 반투명 + Windows 11 아크릴 블러 (투명도 70% 이상에서 블러 해제) | 반투명 지원 (아크릴 블러 미지원) |
| 창 이동·스냅 | 화면 가장자리 및 다른 메모에 자석 스냅, 크기 유지 | X11/XWayland 자유 이동·위치 복원 (자석 스냅 미지원, 순수 Wayland는 위치 복원 제한) |
| 창 크기 조절 | 기본 창 테두리 + 메모 오른쪽 아래 조절 핸들 | 테두리 없는 메모·달력·설정 창 모두 8방향(상·하·좌·우·4모서리) 조절 핸들 제공 |
| 전역 단축키 | 모든 앱에서 전역 동작 (Ctrl / Alt / Windows 키 조합) | X11/XWayland 포커스 창에서 동작; GNOME Wayland 전체에서는 시스템 사용자 지정 단축키에 `pinboard` 연결 |
| 트레이 아이콘 | 작업 표시줄 알림 영역 기본 표시 (우클릭 메뉴, 더블클릭 새 메모) | StatusNotifier/AppIndicator 사용 (Ubuntu GNOME 상단 바에는 AppIndicator 확장 필요) |
| 로그인 자동 실행 | Windows 사용자 로그인 자동 실행 등록 (선택형) | `~/.config/autostart/Pinboard.desktop` 생성 (선택형) |
| 자격 증명 저장소 | Windows 자격 증명 관리자 (`keyring`) | Linux Secret Service (`keyring`) |

</div>

## 소스에서 빌드

Node.js(20.19+ 또는 22.12+), npm, Rust stable(`package-lock.json` · `src-tauri/Cargo.lock` 호환 버전)이 필요합니다. Windows는 MSVC 도구 모음과 WebView2가 필요하고, Ubuntu Linux는 `scripts/setup-linux.sh`로 GTK3/WebKitGTK 개발 라이브러리를 설치할 수 있습니다.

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

`build-linux.sh`는 프런트엔드 빌드, 타사 고지 생성, 보안 및 GLib 백포트 검증(`node scripts/test-security.mjs`, `cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test glib_variant`)을 거쳐 `Pinboard_0.1.0_amd64.deb`를 생성합니다.

<div align="center">

| 항목 | 구성 |
| :---: | :---: |
| 데스크톱 셸·백엔드 | Tauri 2 · Rust (Edition 2021) |
| 프런트엔드·편집기 | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| 아이콘·기본 글꼴 | Lucide (`@lucide/svelte`) · Pretendard 1.3.9 |
| 기본 데이터 폴더 | Windows `%APPDATA%\dev.pinboard.notes` · Linux `~/.local/share/dev.pinboard.notes` (`PINBOARD_DATA_DIR`로 격리 가능) |

</div>

```text
src/
  lib/note/       메모 창 UI, CodeMirror 편집기, 서식·링크·저장 큐
  lib/calendar/   메모 달력 UI와 날짜 계산
  lib/settings/   일반·폰트·디자인·동기화·AI·정보 설정 UI
  lib/mcp/        AI 협업(MCP) UI와 클라이언트 설정 생성
  lib/locales/    6개 언어 카탈로그 (i18n.ts와 함께 ko·en·zh·ja·fr·es)

src-tauri/src/
  model.rs        메모 JSON 스키마와 하위 호환 동기화 해시
  store.rs        로컬 메모 저장소와 기기별 창 상태(local-state.json)
  sync/           3-way 폴더 동기화, 충돌 사본 보존, 워커·키링
  platform/       Windows(아크릴·스냅·고정) · Linux(X11/Wayland 힌트)
  windows.rs      메모·설정 창 생명주기와 PC별 배치
  transfer.rs     ZIP 내보내기·불러오기, 검증 및 자동 백업·롤백
  mcp/            로컬 stdio MCP 서버, 명시적 구축 및 AI 앱 자동 등록
```

## 알려진 제한

- **서명되지 않은 0.1.0 배포본**: 첫 공개 버전 0.1.0에는 Authenticode 코드 서명이 없어 Windows에서 게시자 확인 경고가 나올 수 있습니다. 코드 서명 적용 배포본은 `0.1.1` 이후 새 버전으로 발행합니다([코드 서명 정책](docs/code-signing-policy.md)).
- **GNOME Wayland 전역 단축키 범위**: Linux 기본 XWayland 세션에서 X11 전역 단축키(`XGrabKey`)는 XWayland 창에 포커스가 있을 때만 동작합니다. 모든 Wayland 앱에서 새 메모를 열려면 GNOME **설정 → 키보드 → 단축키 보기 및 사용자 지정 → 사용자 지정 단축키**에 `pinboard`를 등록하세요.
- **Linux 아크릴 블러 미지원**: Linux에서는 투명도는 동작하지만 Windows 11 아크릴 블러와 창 자석 스냅은 지원하지 않습니다. 순수 Wayland(`GDK_BACKEND=wayland`)에서는 컴포지터 정책상 창 위치 복원과 바탕화면 고정이 제한됩니다.
- **Ubuntu GNOME 상단 바 트레이 아이콘**: `.deb` 패키지가 AppIndicator 확장을 권장 패키지로 지정하지만, GNOME 세션에서 AppIndicator 확장(`ubuntu-appindicators@ubuntu.com` 등)이 꺼져 있으면 상단 바 트레이 아이콘이 보이지 않을 수 있습니다. 이 경우 `pinboard --settings` 명령으로 설정 창을 열 수 있습니다.

## 라이선스 및 문서

Pinboard 코드는 [MIT 라이선스](LICENSE)로 배포됩니다. 앱 아이콘은 이 프로젝트를 위해 직접 그린 픽셀 아트이며, UI 아이콘은 Lucide(ISC), 기본 글꼴은 Pretendard(OFL-1.1)를 사용합니다. 모든 오픈소스 라이선스 전문과 Linux GLib 백포트 수정 고지는 [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt)에 담겨 있습니다.

[사용 가이드](docs/user-guide.md) · [문제 알리기](https://github.com/CookiePiano/Pinboard/issues) · [기술 참고 문서 (English)](docs/technical-reference.md) · [Ubuntu Linux 안내 (English)](docs/linux-ubuntu-26.04.md)

[개인정보 안내 (English)](docs/privacy.md) · [보안 정책 (English)](SECURITY.md) · [코드 서명 정책 (English)](docs/code-signing-policy.md) · [MIT 라이선스](LICENSE) · [타사 고지](THIRD-PARTY-NOTICES.txt)

<details>
<summary>기존 상세 설명을 찾고 계신가요?</summary>

<a id="behavior-and-invariants"></a><a id="keyboard-shortcuts"></a><a id="development"></a><a id="source-map"></a><a id="data-and-synchronization"></a><a id="linux-ubuntu-2604"></a><a id="security"></a><a id="license"></a><a id="third-party-notices"></a>

기능의 자세한 동작, 데이터 저장, 개발 및 배포 계약은 [기술 참고 문서](docs/technical-reference.md)에 있습니다.

</details>
