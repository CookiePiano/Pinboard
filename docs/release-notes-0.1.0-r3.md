**Windows 11 x64**와 **Linux (Ubuntu 24.04 / 26.04 LTS x64)**를 함께 지원하는 **Pinboard 0.1.0** 통합 공개 배포판(`v0.1.0-r3`)입니다.

### 다운로드 및 설치

- **Windows 11 x64**: **[Setup 다운로드](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe)**로 설치하거나, 설치 없이 쓰려면 **[포터블 ZIP](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip)**을 풀고 `Pinboard.exe`를 실행하세요.
- **Linux (Ubuntu 24.04 / 26.04 LTS x64)**: **[Debian 패키지(.deb) 다운로드](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb)** 후 터미널에서 다음 명령으로 설치하세요.

```bash
sudo apt install ./Pinboard_0.1.0_amd64.deb
```

### `v0.1.0-r2` 이후 주요 변경 사항

- **Ubuntu 24.04 / 26.04 LTS x64 공식 `.deb` 배포**: 네이티브 Linux 바이너리, 런타임 의존성, 데스크톱 런처, `THIRD-PARTY-NOTICES.txt`를 포함한 Debian 패키지를 함께 배포합니다.
- **X11 · Wayland · HiDPI · WebKitGTK 수정**: X11/XWayland 기본 선택과 Wayland 위치 보호, `0x0` 모니터·작업 영역 배치 보정, `SIGINT`/`SIGTERM` 정상 종료, WebKitGTK 배경 이미지 인코딩 폴백, 설정 창 드래그·클립보드 안정화를 적용했습니다.
- **프레임 없는 Linux 창 8방향 크기 조절**: 메모·달력·설정 창의 모든 모서리와 테두리에서 크기를 조절할 수 있습니다.
- **다크 모드 대비 및 한국어 IME 입력 수정**: 다크 테마 시인성을 개선하고 한글 조합(IME) 중 편집 충돌을 방지합니다.
- **Rust 보안 의존성 10개 크레이트 업데이트**: 검토된 vendored `glib` 0.18.5 패치를 유지하면서 취약·철회된 크레이트 10건을 갱신했습니다.
- **크로스플랫폼 `THIRD-PARTY-NOTICES.txt`**: Windows와 Linux 잠금 파일의 의존성을 결정론적으로 집계해 두 OS에서 동일한 고지 파일을 생성합니다.

Windows 설치는 현재 사용자에게만 적용되며, 자동 실행은 직접 켤 수 있고 앱을 제거해도 메모는 기본적으로 보존됩니다. Linux에서는 `$XDG_DATA_HOME/dev.pinboard.notes`(기본 `~/.local/share/dev.pinboard.notes`)에 데이터가 저장됩니다. 메모와 내보낸 파일은 암호화되지 않습니다. AI 연결은 사용자가 직접 설정하고 활성화한 경우에만 메모에 접근할 수 있습니다.

[한국어 가이드](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/user-guide.md) · [English](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/user-guide.en.md) · [简体中文](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/user-guide.zh.md) · [日本語](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/user-guide.ja.md) · [Français](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/user-guide.fr.md) · [Español](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/user-guide.es.md)

**이번 0.1.0 배포판은 코드 서명이 없습니다.** Windows가 알 수 없는 게시자 경고를 표시할 수 있으며, Linux `.deb` 패키지에도 별도 GPG 서명이 없습니다. 공식 다운로드와 체크섬·GitHub 증명을 확인하고, Windows 보안 기능은 끄지 마세요.

[다운로드 검증](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/download-verification.md) · [개인정보 안내](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/privacy.md) · [코드 서명 정책](https://github.com/CookiePiano/Pinboard/blob/v0.1.0-r3/docs/code-signing-policy.md) · [보안 정책](https://github.com/CookiePiano/Pinboard/security/policy)

<details>
<summary>English</summary>

Unified public release of **Pinboard 0.1.0** (`v0.1.0-r3`) for **Windows 11 x64** and **Linux (Ubuntu 24.04 / 26.04 LTS x64)**.

- **Windows 11 x64**: Install with [`Pinboard_0.1.0_x64-setup.exe`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_x64-setup.exe), or extract [`Pinboard_0.1.0_windows-x64-portable.zip`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_windows-x64-portable.zip) and run `Pinboard.exe`.
- **Linux (Ubuntu 24.04 / 26.04 LTS x64)**: Download [`Pinboard_0.1.0_amd64.deb`](https://github.com/CookiePiano/Pinboard/releases/download/v0.1.0-r3/Pinboard_0.1.0_amd64.deb) and install with `sudo apt install ./Pinboard_0.1.0_amd64.deb`.

Key changes since `v0.1.0-r2`:

- Official Ubuntu 24.04 / 26.04 LTS x64 desktop `.deb` release.
- Linux X11, Wayland, HiDPI, and WebKitGTK fixes (X11/XWayland default selection, Wayland position guards, `0x0` monitor/work-area placement handling, clean `SIGINT`/`SIGTERM` shutdown, WebKitGTK background-image encoding fallback, and Settings drag/clipboard stabilization).
- 8-direction frameless window resizing on Linux across note, calendar, and settings windows.
- Dark-mode contrast improvements and Korean IME composition guards.
- 10-crate Rust security dependency updates while preserving the reviewed vendored `glib` 0.18.5 patch.
- Deterministic cross-platform `THIRD-PARTY-NOTICES.txt` covering both Windows and Linux locked dependencies.

Windows installation is per-user with opt-in startup and notes preserved by default on uninstall. Linux stores data under `$XDG_DATA_HOME/dev.pinboard.notes` (default `~/.local/share/dev.pinboard.notes`). Notes and exported files are not encrypted. AI connections access notes only after you explicitly set them up and enable them.

This 0.1.0 release is not Authenticode-signed (Windows) or GPG-signed (Linux `.deb`). Verify the official download, checksums, and GitHub attestations; keep Windows security protections enabled. Future signed releases will use application version `0.1.1` or later.

</details>

<details>
<summary>빌드 정보 · Build provenance</summary>

Source tag: [`v0.1.0-r3`](https://github.com/CookiePiano/Pinboard/tree/v0.1.0-r3)

Official release assets (8 files):

- `Pinboard_0.1.0_x64-setup.exe` — Windows 11 x64 per-user installer
- `Pinboard_0.1.0_windows-x64-portable.zip` — Windows 11 x64 portable archive
- `Pinboard_0.1.0_amd64.deb` — Linux Ubuntu 24.04 / 26.04 LTS x64 Debian package
- `release-manifest.json` — Windows build manifest (exact commit SHA, workflow run URL, artifact and source hashes)
- `release-manifest-linux.json` — Linux build manifest (exact commit SHA, workflow run URL, artifact and source hashes)
- `SHA256SUMS.txt` — Windows artifact SHA-256 checksums
- `SHA256SUMS-linux.txt` — Linux artifact SHA-256 checksums
- `sbom.spdx.json` — SPDX source dependency inventory

Both `release-manifest.json` (from `.github/workflows/release.yml`) and `release-manifest-linux.json` (from `.github/workflows/release-linux.yml`) record the exact source commit, workflow run, and input hashes. The SPDX SBOM inventories source dependencies. Published files and their GitHub build/release attestations remain immutable.

MIT permits modification and redistribution. Only releases from `CookiePiano/Pinboard` are official CookiePiano builds. This release supports Windows 11 x64 and Linux Ubuntu 24.04 / 26.04 LTS x64.

</details>
