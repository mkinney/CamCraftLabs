+++
title = "설치"
description = "사용 중인 컴퓨터에 맞는 파일 하나를 내려받아 단계별로 설치합니다."
weight = 1
aliases = ["guide/install/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

CamCraft는 1.0 이전 버전의 테스트용 소프트웨어입니다. 금속을 절삭하기 전에 모든 프로그램을 사용하는 기계 자체의 시뮬레이션에서 확인하고, 스핀들을 끄고 Z축을 올린 상태로 드라이런하십시오.

다운로드하는 데 GitHub 계정은 필요하지 않습니다. [최신 릴리스](https://github.com/NeoTech/Camcraft/releases/latest)를 열고 **Assets** 목록까지 아래로 스크롤한 다음 파일 하나를 클릭합니다. 이름이 **Source code**인 두 파일은 무시합니다. 프로그래머용 파일입니다.

## 어떤 파일을 다운로드해야 합니까?

| 사용 중인 컴퓨터 | 다운로드할 파일 | 다음 단계 |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, 예: `camcraft-0.30.0-win-x64-setup.exe` | 파일을 두 번 클릭하고 설치 프로그램의 안내를 따릅니다. |
| Apple Silicon Mac(M1 이상) | `camcraft-<version>-macos-arm64.dmg`, 예: `camcraft-0.30.0-macos-arm64.dmg` | 파일을 열고 CamCraft를 Applications로 끌어다 놓습니다. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, 예: `camcraft-0.30.0-linux-x86_64.AppImage`, 또는 Ubuntu나 Debian에서는 `.deb` | 아래의 Linux 설치 단계를 참조하십시오. |

`<version>`은 `0.30.0`과 같은 릴리스 번호를 뜻합니다. 다운로드하는 파일의 이름에는 이 번호가 들어 있습니다.

Intel Mac: 바로 사용할 수 있는 다운로드 파일은 아직 없습니다. [Discord](https://discord.gg/bBWjkAgX5)에서 문의하십시오.

## Windows

1. `camcraft-<version>-win-x64-setup.exe` 파일을 다운로드합니다.
2. 파일을 두 번 클릭합니다. 현재 사용자용으로만 설치되며 관리자 암호를 요구하지 않습니다.
3. 설치 프로그램이 새로 나온 것이고 다운로드된 횟수가 많지 않아서 Windows가 파란색 **Windows protected your PC**(SmartScreen) 상자를 표시할 수 있습니다. **More info**를 클릭한 다음 **Run anyway**를 클릭합니다. CamCraft 릴리스 페이지에서 다운로드한 경우에만 실행하십시오.
4. 시작 메뉴에서 **CamCraft**를 실행합니다.

앱이 시작할 때 종료되거나 화면이 멈추는 경우, 또는 문제를 신고해야 하는 경우에는 [Windows 문제 해결](@/guide/reference/windows-troubleshooting.md)을 참조하십시오.

## macOS

1. `camcraft-<version>-macos-arm64.dmg` 파일을 다운로드합니다. Apple Silicon Mac(M1 이상)용입니다.
2. 파일을 열고 `CamCraft.app`을 Applications로 끌어다 놓습니다.
3. Applications에서 CamCraft를 엽니다. macOS에서 앱을 확인할 수 없다고 하거나 앱을 차단하면, 먼저 앱을 한 번 열어 보십시오. 다운로드한 파일을 신뢰하는 경우에는 **System Settings → Privacy & Security**로 이동하여 아래로 스크롤한 다음 **Open Anyway**를 선택합니다. [Apple의 첫 실행 안내](https://support.apple.com/en-us/102445)를 참조하십시오.

Developer ID 자격 증명으로 빌드한 릴리스는 서명되고 공증됩니다. 그 밖의 빌드는 임시(ad hoc) 서명을 사용하므로 macOS 15 이상에서는 위 단계를 요구할 수 있습니다.

## Linux

AppImage(모든 배포판에서 사용 가능, 아무것도 설치되지 않음):

1. `.AppImage` 파일을 다운로드합니다.
2. 파일 관리자에서 파일을 마우스 오른쪽 버튼으로 클릭하고 **Properties**, **Permissions**를 차례로 선택한 다음 파일을 프로그램으로 실행할 수 있도록 허용합니다(문구는 데스크톱 환경마다 다릅니다). 터미널에서 파일에 `chmod +x`를 실행해도 결과는 같습니다.
3. 파일을 두 번 클릭하거나 터미널에서 실행합니다.

Ubuntu 또는 Debian: `.deb` 파일을 다운로드하고 소프트웨어 설치 프로그램으로 열거나 패키지 도구로 설치한 다음, 애플리케이션 메뉴에서 **CamCraft**를 실행하거나 `camcraft` 명령을 실행합니다.

## 기타 형식

- **Windows 포터블 zip:** 원하는 위치에 압축을 풀고 `camcraft-ui.exe`를 실행합니다.
- **Linux DEB 또는 RPM:** 패키지를 설치하고 애플리케이션 메뉴에서 **CamCraft**를 실행하거나 `camcraft` 명령을 실행합니다.
- **Linux TAR.GZ:** 압축을 풀고 압축을 푼 폴더에서 `./camcraft-ui`를 실행합니다.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`을 실행한 다음 `camcraft`를 실행합니다.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`을 실행한 다음 `flatpak run io.github.NeoTech.Camcraft`를 실행합니다. 처음에는 Freedesktop 런타임이 별도로 다운로드됩니다.
- **Arch Linux:** 릴리스의 `pkg.tar.zst` 파일을 설치하거나, 저장소의 `aur/` 폴더에 있는 레시피를 `makepkg -si`로 빌드합니다.
- **macOS ZIP:** DMG를 사용하는 대신 압축을 풉니다. 앱은 `CamCraft.app/Contents/MacOS/camcraft-ui`에서 실행되며, 명령줄 도구(`camcraft-cli`)와 포스트 프로세서(`post`)는 같은 `MacOS` 폴더에 있습니다. 파일 이름은 `camcraft-<version>-macos-arm64.zip`입니다.
- 다운로드한 파일을 검증하려는 경우를 위해 `SHA256SUMS.txt`에 각 파일의 체크섬이 나와 있습니다.

## 압축 파일의 내용

포터블 압축 파일에는 데스크톱 앱(`camcraft-ui`), 명령줄 도구(`camcraft-cli`), 독립 실행형 포스트 프로세서(`post`), 그리고 앱에 필요한 에셋인 포스트 프로세서, 기계 정의, 아이콘, 글꼴, 테마가 들어 있습니다. 각 압축 파일의 `TESTING.md`에는 수동 테스트 점검 항목이 나와 있습니다.

## 소스에서 빌드하기

Rust 1.95 이상이 필요합니다.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

명령줄은 [명령줄](@/guide/automate/cli.md)에 실행 가능한 예제와 함께 설명되어 있습니다.

다음: [첫 실행](@/guide/getting-started/first-run.md)에서 첫 부품을 만들어 봅니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
