+++
title = "크레이트 지도"
description = "워크스페이스의 크레이트와 크레이트 간 의존 관계."
weight = 1
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

CamCraft는 Cargo 워크스페이스입니다. 각 크레이트는 하나의 관심사를 담당합니다.

| 크레이트 | 패키지 | 역할 |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | 메시, 슬라이싱, 2D 영역, 메시 복구 |
| `crates/cl` | `camcraft-cl` | 커터 위치(CL) 이동 스트림 |
| `crates/tools` | `camcraft-tools` | 공구 라이브러리와 공구 법칙 |
| `crates/motion` | `camcraft-motion` | 툴패스 생성기: 2D, 3D, 드릴링, 다중 축, 선삭 |
| `crates/sim` | `camcraft-sim` | 소재 시뮬레이션과 검증기 |
| `crates/simview` | `camcraft-simview` | 독립 실행형 `camcraft-sim` 바이너리: `cl`은 소재 상자 안에서 CLFile을 절삭하고, `check`는 포스트 프로세서에서 출력한 3축 G코드 파일을 기계 파일, 포스트 프로세서, 소재에 대조하여 판정합니다. `window` 기능을 켜면 `camcraft-sim-window`이 추가되며, 이 바이너리는 해당 검사를 프로그램 옆에 함께 표시합니다 |
| `crates/post` | `camcraft-post` | `.cps` 포스트 프로세서 엔진과 독립 실행형 `post` 바이너리 |
| `crates/kernel` | `camcraft-kernel` | B-rep 커널 경계면: 얇은 `Kernel` 트레이트(기본 도형, 불리언, 오프셋, 블렌드, 측정)와 후보 엔진을 비교하는 벤치 |
| `crates/gcode` | `camcraft-gcode` | 3축 밀링 G코드(RS-274/NGC, ISO 6983)를 CL 툴패스로 변환하는 파서 |
| `crates/nclint` | `camcraft-nclint` | 포스트 프로세서에서 출력한 G코드를 컨트롤 방언 규칙(컨트롤 설명서를 인용한 JSON 데이터)에 따라 검사합니다. 타입이 지정된 린트 명령과 `nclint` CLI 바이너리 |
| `crates/pathkernel` | `camcraft-pathkernel` | 하나의 2D 경로 계획기를 이루는 단계 타입(영역, 가이드 곡선, 부하 제어, 순서, 연결, 진입과 이탈)과 그 법칙 |
| `crates/gpu` | `camcraft-gpu` | 헤드리스 GPU 연산 경계면: 장치 정책, 기능 탐지, CPU 대체 실행 |
| `crates/i18n` | `camcraft-i18n` | 인터페이스 언어: 카탈로그, 카탈로그 파서, `tr!` 조회 경계면 |
| `crates/ui-kit` | `camcraft-ui-kit` | 애플리케이션 셸의 디자인 시스템: 테마 토큰과 파일, 대비 검사, `ui-kit-gallery` 바이너리 |
| `crates/app` | `camcraft-app` | Flecs ECS 월드 기반의 문서 모델, 실행 취소/다시 실행을 지원하는 명령, 작업, 포스팅, `camcraft-cli` 바이너리와 그 MCP 서버 |
| `crates/ui` | `camcraft-ui` | egui 데스크톱 인터페이스 |
| `xtask` | `xtask` | 프로젝트 도구: 테스트 게이트, 패키징 및 릴리스 단계 |

`assets/`에는 포스트 프로세서(`assets/posts/*.cps`), 기계 정의(`assets/machines/*.mch`), UI 아이콘, 글꼴, 테마가 있습니다. `testdata/`에는 테스트 모델이 있습니다.

## 계층 구조

계층 구조는 엄격합니다: **ui → app → flecs**. UI 패널, 위젯, 대화 상자는 ECS 월드를 직접 건드리지 않습니다. 이들은 명령을 대기열에 넣으며, app 계층의 명령과 시스템만 Flecs를 직접 호출합니다. ECS 구성 요소는 `crates/app/src/schema.rs` 한곳에서 선언하며, 모든 바이너리에서 시작 시 등록합니다.

## 코드 구성

- 소스 파일은 약 400줄 미만으로 유지합니다. 커지는 파일은 도메인 경계를 따라 분할합니다. 포스트 프로세서 스크립트는 예외입니다. `.cps` 파일은 포스트 프로세서 엔진이 통째로 실행하는 하나의 스크립트입니다.
- 모든 모듈은 한 줄짜리 출처 주석으로 시작합니다: 무엇을 구현하는지, 어떤 공개 자료를 바탕으로 작성했는지를 적습니다.
- 핵심 코드에는 특정 플랫폼을 전제한 가정을 두지 않습니다. 동일한 소스가 Windows, Linux, macOS에서 빌드됩니다.

## 절대 비정상 종료하지 않고, 절대 과절삭하지 않기

프로젝트의 첫 번째 규칙: 출력은 정확해야 하며, 그렇지 않으면 진단 메시지와 함께 거부합니다. `unwrap()`, `expect()`, `panic!()`는 테스트 외부에서 사용하지 않으며, 오류는 처리하거나 상위로 전달합니다. 비정상 입력(넓이가 없는 삼각형, 손상된 STEP 파일, 말이 안 되는 공차)에는 비정상 종료나 멈춤이 아니라 명확한 오류를 냅니다. 충돌 검사나 시뮬레이션에서 안전하지 않다고 표시한 것이 있으면 포스트 프로세서 출력이 차단됩니다.

## 클린 룸

CamCraft는 공개 문서, G코드 표준(RS-274, ISO 6983), 가공 핸드북을 바탕으로 사용자에게 보이는 동작(작업 유형, 매개변수, 작업 흐름)을 다시 구현합니다. 공급업체의 코드, 텍스트, 아이콘, 공구 라이브러리, 포스트 프로세서는 읽거나 복사하지 않으며, 새로운 툴패스 알고리즘은 발표된 기술 문헌을 바탕으로 작성합니다. 전체 절차는 `AGENTS.md`에 있습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
