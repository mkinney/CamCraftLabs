+++
title = "테스트 게이트"
description = "세 단계의 게이트 등급, cargo xtask gate로 로컬에서 실행."
weight = 3
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

테스트는 어떤 OS에서든 워크스페이스의 `xtask/` 크레이트가 제공하는 하나의 명령 `cargo xtask gate <tier>`으로 로컬에서 실행합니다. 등급이 세 가지이므로 변경 사항이 관련 없는 몇 시간짜리 테스트 때문에 지체되는 일이 없습니다. 별도의 라이트 레인은 검토용입니다.

| 등급 | 시점 | 실행 대상 | 목표 시간 |
|---|---|---|---|
| `quick` | 모든 변경 | diff가 건드리는 테스트 바이너리와 테스트 함수만, 디버그 모드로 | 5 분 이내 |
| `batch` | 커밋 묶음을 올리기 전 | 느린 것을 제외한 모든 디버그 스위트, UI 스위트, clippy | 20 분 이내 |
| `release` | 릴리스 컷 시 | 릴리스 모드로 실행하는 무시 처리된 무거운 레인까지 포함한 전부 | 걸리는 만큼 |

`cargo xtask gate light`는 검토와 병합 시점에 무거운 테스트의 라이트 버전(더 작은 픽스처 또는 축소한 세트)을 릴리스 모드로 실행합니다.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

로그는 `gate-logs/<tier>-<timestamp>/`에 저장됩니다. 스크립트 `scripts/gate.ps1`(PowerShell)와 `scripts/gate.sh`(bash)는 `cargo xtask gate`로 전달하는 얇은 래퍼입니다. `cargo xtask gate` 명령 자체는 Windows, macOS, Linux에서 동일합니다.

## 전부가 아니라 변경 사항을 테스트하기

수정 사항은 이를 고정하는 테스트를 하나씩 실행하여 입증합니다. 스위트 전체는 변경 사항이 해당 스위트가 다루는 부분을 건드릴 때만 실행합니다. 각 스위트의 헤더에는 다루는 모듈(게이트 맵)이 적혀 있으며, `quick`는 이 맵을 보고 스위트를 고릅니다.

## 테스트 위치

- `crates/app/tests/`: app 및 명령 테스트, 공유 픽스처는 `tests/common/`에 있습니다.
- `crates/ui/tests/`: 실제 앱을 시작하는 UI 테스트입니다. 작업 디렉터리를 `crates/ui`로 하여 실행합니다.
- 그 밖의 각 크레이트는 자체 테스트를 가지고 있습니다. 기준(golden) 툴패스와 G코드 출력은 `tests/golden/` 아래에 있습니다.
- 디버그 모드에서 약 일 분 넘게 걸리는 테스트는 해당 무거운 레인 이름을 명시하여 `#[ignore]`로 표시하고, 릴리스 등급에서 실행합니다.
- UI 픽셀 스냅샷은 릴리스 등급에서만 실행합니다. 풀 리퀘스트는 스냅샷 PNG를 절대 변경하지 않습니다. 구조 테스트는 각 스냅샷이 보호하는 내용을 모든 OS에서 성립하는 텍스트로 단언합니다.

## GitHub Actions

Actions 사용 시간(분)은 예산이 정해져 있으며, 풀 리퀘스트는 그 자체로는 어떤 실행도 시작하지 않습니다. `main`에 푸시할 때마다 자체 호스팅 러너에서 batch 등급이 실행됩니다(`post-merge.yml`). `release.yml`은 `vX.Y.0` 태그로부터 릴리스(및 이 사이트)를 빌드하고 게시합니다. 브랜치에서 수동으로 시작한 일반 실행은 확인용으로 빌드만 하고 아무것도 게시하지 않습니다. `vX.Y.0` 태그에서 수동으로 시작한 실행은 `cut.yml` 태그 단계와 마찬가지로 게시합니다. `site/*` 브랜치에서의 `site_only` 실행은 릴리스 없이 사이트를 배포합니다. 컷 워크플로(`cut.yml`)와 풀 리퀘스트 테스트 러너(`pr-test.yml`)는 수동으로 시작하며 자체 호스팅 러너를 사용합니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
