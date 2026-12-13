<p align="center">
  <b>한국어</b> | <a href="README.en.md">English</a> | <a href="README.zh.md">简体中文</a> | <a href="README.ja.md">日本語</a> | <a href="README.fr.md">Français</a> | <a href="README.es.md">Español</a>
</p>

<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Pinboard" width="112">
</p>

<h1 align="center">Pinboard</h1>

<p align="center"><b>바탕화면에 붙여 두고 바로 적는 반투명 스티커 메모</b><br>
계정 없이 로컬에 저장하고, 필요할 때만 클라우드 폴더·ZIP 백업·AI(MCP)를 연결하는<br>
Windows 11 · Ubuntu Linux 메모 앱</p>

<div align="center">

| 항목 | 내용 |
| :---: | :---: |
| 최신 릴리스 | [Pinboard 0.1.0 (v0.1.0-r3)](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3) |
| 플랫폼 | Windows 11 x64 · Ubuntu 24.04 / 26.04 LTS x64 |
| 다운로드 | [Windows 설치형](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) · [Windows 포터블](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) · [Ubuntu `.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) |
| 라이선스 | [MIT](LICENSE) · [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) |

</div>

## 왜 필요한가

짧은 메모는 앱을 여는 사이에 잊힙니다. 무거운 노트 앱은 번거롭고 로그인부터 요구하는 경우가 많습니다. **Pinboard는 바탕화면에 반투명 메모로 바로 떠 있어** 생각난 즉시 적고, 원할 때만 클라우드나 AI를 연결합니다.

## 화면

**메모** — 첫 줄이 제목처럼 표시되고 입력 즉시 저장됩니다.

![메모 화면](docs/images/guide/ko/note.png)

**메모 달력** — 작성한 날짜를 눌러 메모를 열거나 여러 메모를 한 번에 삭제합니다.

![메모 달력 화면](docs/images/guide/ko/calendar.png)

<details>
<summary>화면 더 보기 (색과 투명도 · 메모 위치 · 일반 설정 · ZIP 백업)</summary>

<div align="center">

| 색과 투명도 · 글꼴 | 메모 위치 |
| :---: | :---: |
| ![색과 투명도 · 글꼴](docs/images/guide/ko/appearance.png) | ![메모 위치](docs/images/guide/ko/pin.png) |

</div>

<div align="center">

| 일반 설정 | 동기화 · ZIP 백업 |
| :---: | :---: |
| ![일반 설정](docs/images/guide/ko/settings.png) | ![동기화 · ZIP 백업](docs/images/guide/ko/backup.png) |

</div>

</details>

## 주요 기능

### 1. 반투명 메모와 창 고정

메모마다 6가지 색상(**서리**, **세이지**, **라일락**, **호박**, **장미**, **먹**)과 **투명도**를 조절합니다. **＋**로 새 메모를 만들면 색·투명도·크기·배경 이미지를 그대로 이어받습니다.

<div align="center">

| 메모 위치 | 동작 |
| :---: | :---: |
| **일반** | 다른 창과 일반 순서로 겹침 |
| **항상 위** | 항상 다른 창 앞에 고정 |
| **바탕화면** | 다른 창 뒤, 바탕화면에 고정 |

</div>

### 2. 편집과 꾸미기

- **자동 저장**: 입력 즉시 저장됩니다. **×**(**숨기기**)는 트레이의 **모든 메모 보이기**로 다시 열며, **메모 삭제**는 두 번 눌러 실행합니다.
- **서식·링크**: 마크다운 목록과 `http://`·`https://`·`www.` 링크를 지원합니다. 텍스트를 선택하면 **볼드체**, **기울이기**, **글자 크기 조절**, **형광펜** 도구가 나타납니다.
- **글꼴·배경**: **폰트 설정**에서 기본 글꼴(Pretendard)과 메모별 글꼴을 바꾸고, **디자인 → 배경 이미지**에서 JPG·PNG·WebP 이미지와 **이미지 투명도**를 조절합니다.
- **언어·테마**: **일반 → 언어 (Language Setting)**에서 6개 언어를 즉시 전환하며, **화면 모드**는 **시스템**, **라이트 모드**, **다크 모드**를 지원합니다.

### 3. 메모 달력

**메모 달력**에서 작성한 날짜별로 메모를 조회·열기하며, 여러 항목을 체크해 **선택한 메모 삭제**(두 번 클릭)로 일괄 삭제합니다. **달력 위치** 고정 방식은 PC마다 따로 기억합니다.

### 4. 로컬 저장 · 클라우드 동기화 · ZIP 백업

- **로컬 기본**: 기본 모드는 **현재 PC**이며 계정이나 외부 전송 없이 로컬에만 저장합니다.
- **클라우드 폴더 동기화**: **설정 → 동기화**에서 **외부 클라우드** 폴더(Google Drive for Desktop, rclone, Insync 등)를 연결하면 `Pinboard/notes`로 내용을 동기화합니다([설정 안내](docs/google-drive-setup.md)). 창 위치·고정 방식은 PC별로 유지되며, 수정은 삭제보다 우선하고 동시 편집은 충돌 사본을 남깁니다.
- **ZIP 백업**: **설정 및 메모 내보내기**의 **내보내기**로 메모·이미지·서식·설정을 `Pinboard_YYYY-MM-DD_HH-mm-ss-SSS.zip`으로 저장합니다. **불러오기** 전 기존 상태를 자동 백업합니다.
- **저장 보호**: 저장 실패 시 편집 내용을 화면에 유지한 채 재시도할 수 있습니다. 메모와 ZIP은 암호화되지 않으므로 비밀번호 등 민감한 정보는 적지 마세요.

### 5. 선택형 AI 연결 (MCP)

기본 꺼짐 상태이며 **설정 → AI 와 협업**에서 직접 구축·허용할 때만 동작합니다. **ChatGPT**(Codex), **Claude**, **Gemini**(Antigravity)에 **자동 연결**(기존 설정 `*.pinboard.bak` 백업) 또는 **직접 설정하기**를 지원하며, 로컬 stdio MCP로 5개 도구(`list_notes`, `read_note`, `create_note`, `update_note`, `delete_note`)만 제공합니다([AI 협업 계약](docs/ai-collaboration.md)).

## 설치 및 실행

**Windows 11 x64**
- 설치형: [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe) 설치 후 시작 메뉴에서 **Pinboard** 실행
- 포터블: [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) 압축 해제 후 `Pinboard.exe` 실행

**Linux (Ubuntu 24.04 / 26.04 LTS x64)**

[`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) 다운로드 후 설치합니다.

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
pinboard          # 새 메모 (설정은 pinboard --settings)
```

로그인 자동 실행(**일반 → 로그인하면 Pinboard 실행**)과 **단축키 사용**은 기본 꺼짐 상태입니다.

> `0.1.0` (`v0.1.0-r3`)은 코드 서명이 없어 Windows에서 알 수 없는 게시자 경고가 표시될 수 있습니다. [공식 릴리스](https://github.com/CookiePiano/Pinboard/releases/tag/v0.1.0-r3), [다운로드 확인](docs/user-guide.md#download-safety), [파일 검증 (English)](docs/download-verification.md)을 참고하세요.

**[사용 가이드 →](docs/user-guide.md)** ([English](docs/user-guide.en.md) · [简体中文](docs/user-guide.zh.md) · [日本語](docs/user-guide.ja.md) · [Français](docs/user-guide.fr.md) · [Español](docs/user-guide.es.md))

## Windows · Linux 차이

<div align="center">

| 항목 | Windows 11 x64 | Ubuntu 24.04 / 26.04 LTS x64 |
| :---: | :---: | :---: |
| 반투명 | 반투명 + 아크릴 블러 (투명도 70% 이상 해제) | 반투명 (아크릴 블러 미지원) |
| 창 이동·스냅 | 화면 가장자리·메모 간 자석 스냅 | X11/XWayland 자유 이동·위치 복원 (스냅 미지원) |
| 크기 조절 | 기본 테두리 + 우하단 핸들 | 모든 창 8방향 테두리 핸들 |
| 전역 단축키 | 모든 앱에서 전역 동작 | XWayland 포커스 창 동작 (Wayland 전체는 시스템 단축키에 `pinboard` 등록) |
| 트레이 아이콘 | 알림 영역 기본 표시 | AppIndicator 확장 필요 (미표시 시 `pinboard --settings`) |
| 자동 실행 | Windows 로그인 자동 실행 | `~/.config/autostart/Pinboard.desktop` |
| 데이터 폴더 | `%APPDATA%\dev.pinboard.notes` | `~/.local/share/dev.pinboard.notes` |

</div>

> 순수 Wayland(`GDK_BACKEND=wayland`)에서는 컴포지터 정책상 창 위치 복원과 바탕화면 고정이 제한됩니다.

## 소스에서 빌드

Node.js(20.19+ 또는 22.12+), npm, Rust stable이 필요합니다. Windows는 MSVC·WebView2가 필요하며, Ubuntu는 `scripts/setup-linux.sh`로 GTK3/WebKitGTK 의존성을 설치합니다.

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

| 영역 | 기술 스택 |
| :---: | :---: |
| 데스크톱·백엔드 | Tauri 2 · Rust (Edition 2021) |
| 프런트엔드·편집기 | Svelte 5 · TypeScript · Vite 8 · CodeMirror 6 |
| 아이콘·기본 글꼴 | Lucide · Pretendard 1.3.9 |

</div>

```text
src/lib/        note(편집기·서식·저장 큐) · calendar · settings · mcp · locales(6개 언어)
src-tauri/src/  model · store · sync · platform(Windows/Linux) · windows · transfer · mcp
```

## 문서 및 라이선스

[MIT 라이선스](LICENSE)로 배포되며, 타사 라이선스와 Linux GLib 백포트 고지는 [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt)에 있습니다.

[사용 가이드](docs/user-guide.md) · [문제 알리기](https://github.com/CookiePiano/Pinboard/issues) · [기술 참고 (English)](docs/technical-reference.md) · [Ubuntu 안내 (English)](docs/linux-ubuntu-26.04.md) · [개인정보](docs/privacy.md) · [보안](SECURITY.md) · [코드 서명 정책](docs/code-signing-policy.md)
