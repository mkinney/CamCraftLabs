+++
title = "모델에서 기계까지"
description = "부품이 3D 모델에서 움직이는 기계까지 가는 과정: CAD, CAM, 포스트 프로세서, 컨트롤, 기계, 그리고 기계 파일(.mch)과 포스트 프로세서(.cps)가 어디에 해당하는지 설명합니다."
weight = 0
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지에서는 새 사용자가 가장 먼저 묻는 질문에 답합니다. 포스트 프로세서란 무엇입니까? 기계 파일과는 어떻게 다릅니까? 내 컨트롤에는 어떤 포스트 프로세서가 맞습니까? CAD 프로그램에서 어떤 파일을 가져와야 합니까? 3D 프린팅은 어디에 해당합니까? 각 절에는 자세한 내용이 있는 페이지로 가는 링크가 있습니다.

<a id="the-five-steps"></a>

## 다섯 단계

부품은 다섯 단계를 거칩니다. 각 단계는 다음 단계에 한 가지를 넘겨줍니다.

| 단계 | 기능 | 예 | 넘겨주는 것 |
|---|---|---|---|
| 1. **CAD** | 형상을 그립니다. 공구나 기계에 대해서는 아무것도 모릅니다. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | 소재, 공작물 고정, 공구, 작업을 설정합니다. 툴패스를 생성한 다음 과절삭과 충돌을 검사합니다. | CamCraft | CL 데이터(프로젝트 내부), `.cc`로 저장 |
| 3. **Post** | 중립 툴패스를 특정 컨트롤의 G-code 방언으로 변환합니다: 워드, 숫자 형식, 헤더, 공구 교환, 절삭유. | CamCraft에 포함되어 제공되는 `.cps` 포스트 프로세서 | G-code(`.nc` 및 기타 확장자) |
| 4. **컨트롤** | G-code를 한 줄씩 읽고 모터를 구동합니다. 브랜드마다 고유한 방언을 사용하며, 알지 못하는 것은 거부합니다. | PathPilot, Mach3 및 Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | 작업자가 설정한 오프셋이 적용된 실행 중인 프로그램 |
| 5. **Machine** | 축, 스핀들 또는 와이어, 자동 공구 교환 장치, 로터리 테이블. 기계의 크기와 한계가 무엇이 가능한지를 결정합니다. | Tormach, Sienci AltMill, Haas | 칩(또는 스파크) |

CamCraft는 2단계와 3단계를 담당합니다. CAD 프로그램은 1단계를 담당합니다. 4단계와 5단계는 작업장의 몫입니다. 컨트롤은 기계와 함께 제공됩니다.

포스트 프로세서는 번역기일 뿐 그 이상은 아닙니다. 툴패스가 잘못되면 포스트 프로세서는 잘못된 코드를 그대로 충실하게 작성합니다. 그래서 CamCraft는 포스트 처리하기 전에 프로그램을 검사합니다. [포스트 처리](@/guide/check-and-post/posting.md) 및 [포스트 프로세서와 기계의 특이 사항](@/guide/fundamentals/post-and-machine.md)을 참조하십시오.

## 대화형: 기계에서 바로 하는 지름길

**대화형 프로그래밍**은 1~3단계를 건너뜁니다. 작업자가 컨트롤에서 간단한 작업(블록 페이스 가공, 사각형 포켓 가공, 볼트 서클 드릴 가공, 나사 절삭)의 양식을 채우면 컨트롤이 직접 G-code를 작성합니다. CAD 모델도, CAM도, 포스트 프로세서도 없습니다.

- **적합한 경우:** 빠르게 만드는 단품과 단순한 형상. 기계에서 빠르게 할 수 있으며 컴퓨터가 필요 없습니다.
- **대신 CAD와 CAM을 사용할 경우:** 실제 3D 형상, 많은 작업, 반복 생산 부품, 그리고 절삭하기 전에 시뮬레이션하고 과절삭을 검사하려는 모든 경우.

대화형 컨트롤의 예로는 PathPilot conversational(Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS, 그리고 Sodick 와이어 컨트롤의 대화형 기능이 있습니다. 많은 작업장에서 두 가지를 모두 사용합니다. 빠른 작업에는 대화형을, 나머지에는 CAM을 사용합니다. CamCraft는 대화형 컨트롤을 대체하지 않습니다.

## CNC 기계의 종류

다섯 단계는 모든 종류의 기계에서 동일합니다. 달라지는 것은 기계가 재료를 제거하는 방식이며, 그에 따라 필요한 작업, 기계 파일, 포스트 프로세서도 달라집니다. [기계 유형](@/guide/check-and-post/machines.md)에는 각 종류에서 허용되는 항목이 나열되어 있습니다.

| 종류 | 재료 제거 방식 | 기계 예 | CamCraft 지원 |
|---|---|---|---|
| 밀(3축) | 회전하는 커터, 부품은 고정 | Tormach 770MX 및 1100MX, Haas VF-2, Makera Carvera, LinuxCNC 밀 | 예 |
| 4번째 또는 5번째 축이 있는 밀 | 커터와 로터리 테이블 또는 틸팅 헤드 | microARC 4를 장착한 Tormach | 예: 3+1, 4축, 5축([다중 축](@/guide/multi-axis/_index.md) 참조) |
| 라우터 | 넓은 평면 테이블 위의 고속 스핀들 | Sienci AltMill, Tormach 24R | 예 |
| 선반 | 고정된 공구, 부품이 회전 | Tormach 8L, 15L, 15LX | 예: 선삭([선삭](@/guide/operations/operations-turning.md) 참조) |
| 플라즈마 | 판금을 관통하는 전기 아크 | Tormach 1300PL | 예([플라스마](@/guide/operations/operations-plasma.md) 참조) |
| 워터젯 | 고압의 물과 연마재 분사 | 사용자가 직접 작성하는 워터젯 기계 파일 | Waterjet Profile 작업과 `waterjet-iso.cps` 포스트 프로세서. 워터젯 기계 파일은 제공되지 않습니다. [워터젯](@/guide/operations/operations-waterjet.md)을 참조하십시오. |
| 와이어 EDM | 가는 와이어에서 나오는 스파크, 부품은 물속에 있음 | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | 예: Wire Contour. 와이어용 포스트 프로세서는 [포스트 처리](@/guide/check-and-post/posting.md#post-processors)에 나열되어 있습니다. [EDM](@/guide/operations/operations-edm.md)을 참조하십시오. |
| 형조 EDM | 성형 전극에서 나오는 스파크 | ISO 방식 워드를 사용하는 모든 형조 방전 가공기 | 범용 `sinker-edm.mch` 템플릿과 `sinker-iso.cps` 포스트 프로세서. EDM 코드는 사용자가 채워 넣습니다. |

## 3D 프린팅은 다른 경로입니다

부품을 절삭하는 대신 **프린트**하려면, 그 흐름은 **CAD, 다음 STL(또는 3MF), 다음 슬라이서, 다음 프린터**입니다. 슬라이서는 모델을 층으로 자르고 프린터용 G-code를 작성합니다. 이는 **CamCraft의 범위 밖**입니다. CamCraft는 절삭용 툴패스를 만들며, 프린팅용 층은 만들지 않습니다.

- **오픈 소스 슬라이서:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **상용 슬라이서:** Simplify3D. 레진 프린터용: Lychee Slicer 및 Chitubox.

대부분의 프린터 제조사는 이 중 하나를 안내합니다. 사용 중인 프린터의 프로파일이 있는 것을 사용하십시오.

<a id="design-files-native-and-neutral"></a>

## 설계 파일: 네이티브와 중립

각 CAD 프로그램은 고유한 **네이티브** 파일을 저장합니다. 이 파일에는 전체 피처 이력(계속 편집할 수 있는 스케치, 돌출, 필렛)이 담겨 있습니다. STEP과 같은 **중립** 파일에는 최종 형상만 담겨 있으므로 어떤 프로그램에서도 읽을 수 있습니다.

| 파일 | 출처 | 종류 | CamCraft에서 열립니까? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | 네이티브 | 예, 직접 열림 |
| `.step`, `.stp` | 모든 CAD 프로그램(내보내기) | 중립, 형상만 | 예, 직접 열림 |
| `.f3d` | Fusion | 네이티브 | 아니요. CamCraft는 해당 파일의 이름을 알려 주며 거부합니다. STEP으로 내보내거나 Dutchman으로 변환하십시오. |
| `.sldprt`, `.sldasm` | SolidWorks | 네이티브 | 아니요. STEP으로 내보내거나 Dutchman으로 변환하십시오. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | 네이티브 | 아니요. STEP으로 내보내거나 Dutchman으로 변환하십시오. |
| `.stl`, `.obj` | 3D 프린팅, 스캔 | 삼각형만 | 예, 하지만 진정한 곡선이나 면은 없습니다. [첫 실행](@/guide/getting-started/first-run.md)을 참조하십시오. |
| `.dxf` | 2D 도면 | 2D 프로파일 | 예, 소재 위의 프로파일로 열립니다. [DXF 프로파일 배치](@/guide/set-up/setups.md#place-a-dxf-profile)를 참조하십시오. |
| `.svg` | Inkscape, Illustrator, 로고, 간판 | 2D 벡터 아트 | 예. MCP 및 스크립트의 `import_svg` 명령을 통해 소재 위의 프로파일로 엽니다. 데스크톱 창에는 아직 SVG 메뉴 항목이 없습니다. |

다른 사람이 사용하는 CAD 프로그램에서 가져오는 방법은 두 가지입니다.

- **STEP으로 내보내기.** 형상만 유지되며, 어디에서나 사용할 수 있습니다.
- **Dutchman으로 변환하기.** SolidCraft에서 편집 가능한 이력이 유지됩니다.

**Dutchman**은 네이티브 CAD 파일을 SolidCraft 설계로 변환하는 별도의 변환기입니다. 여러 CAD 프로그램의 네이티브 파일을 읽어 SolidCraft 설계(`.sc`)를 작성합니다. 대응시킬 수 있는 부분은 편집 가능한 피처로 유지하고, 대응시킬 수 없는 부분은 최종 형상을 유지합니다. 그런 다음 SolidCraft에서 설계를 편집하고 CamCraft에서 가공합니다. Dutchman은 초기 개발 단계이므로, 결과에서 무엇이 넘어왔는지 확인하세요. Dutchman은 CamCraft의 일부가 아닙니다.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## 각 단계를 담당하는 소프트웨어와 장비

| 제품군 | CAD | CAM | 포스트 프로세서 실행 | 컨트롤 | 기계 | 비고 |
|---|---|---|---|---|---|---|
| SolidCraft 및 CamCraft | 예 | 예 | 예 | | | 앱 두 개. CamCraft는 `.sc` 및 STEP을 직접 열며 자체 포스트 프로세서를 함께 제공합니다. |
| Fusion | 예 | 예 | 예 | | | 설계, CAM, 포스트 프로세서를 위한 하나의 앱. |
| SolidWorks와 CAM 애드인 | 예 | 예 | 예 | | | CAD는 SolidWorks가 담당합니다. CAM과 포스트 프로세서는 애드인이 담당합니다. |
| Tormach와 PathPilot | | | | 예 | 예 | 기계 제조사가 컨트롤을 함께 제공합니다. PathPilot은 LinuxCNC를 기반으로 합니다. |
| Mach3 또는 Mach4 | | | | 예 | | 여러 취미용 기계와 개조 기계를 위한 PC 컨트롤 프로그램입니다. 모션 보드가 필요합니다. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## 기계 파일과 포스트 프로세서: 각각이 답하는 질문

두 파일 모두 기계 쪽을 설명하지만, 읽는 대상이 다릅니다. **기계 파일**은 CamCraft를 위한 것입니다. **포스트 프로세서**는 컨트롤을 위한 것입니다.

**기계 파일(`.mch`): "이 기계는 물리적으로 무엇을 할 수 있는가?"**

- 축 이동 거리와 한계(X, Y, Z, 로터리 A 및 B, 와이어 U 및 V).
- 기구학: 로터리 축이 어디에 있고 어느 방향으로 회전하는지.
- 주축 회전수 범위와 출력, 이송 속도 한계.
- 공구 교환기 크기.
- 와이어 EDM의 경우: 해당 EDM 코드와 와이어 데이터.
- 파일에 명시되어 있는 경우, CamCraft가 이 장비에 제안하는 포스트 프로세서.

CamCraft는 이 파일을 사용해 계획하고 검사합니다. 기계가 도달할 수 없는 경로는 거부합니다. **Show work envelope**는 뷰에 기계 이동 거리를 윤곽선으로 그립니다. 예로 `assets/machines/tormach-770mx-microarc4.mch`가 있습니다. [기계 유형](@/guide/check-and-post/machines.md)을 참조하세요.

**포스트 프로세서(`.cps`): "이 컨트롤은 어떻게 작성된 것을 원하는가?"**

- G, M, T 워드와 그중 컨트롤이 받아들이는 것.
- 숫자 형식(소수점, 자릿수, 인치 또는 mm).
- 프로그램 헤더, 공구 교환, 절삭유, 프로그램 종료.
- 원호(I/J 또는 R), 고정 사이클, 공작물 좌표계 오프셋.
- Heidenhain Klartext와 DIN/ISO의 차이 같은 방언의 세부 사항.

예로 `assets/posts/tormach.cps`가 있습니다. [포스팅](@/guide/check-and-post/posting.md#post-processors)을 참조하세요.

하나의 포스트 프로세서를 여러 기계에 사용할 수 있습니다. 예를 들어 여러 기계 파일이 Tormach PathPilot 포스트 프로세서를 공유합니다. 각 기계에는 해당 컨트롤의 언어에 맞는 포스트 프로세서가 필요합니다. 기계 파일이 있다는 것만으로 그에 맞는 포스트 프로세서가 있다는 뜻은 아닙니다.

## 공구: 포스트 프로세서에 필요한 세 번째 요소

CAM에는 부품과 기계 외에도 **절삭 공구** 정보가 필요합니다: 직경, 날 수, 코너 반경, 길이, 공구 홀더. 컨트롤에는 자체 **공구 테이블**이 있으며, 여기에는 포켓 번호와 컨트롤이 측정한 길이 및 직경이 들어 있습니다. 공구 **번호**가 이 둘을 연결합니다. 포스트 프로세서가 `T5 M6`를 출력하면 컨트롤은 공구 5를 조회합니다.

| CamCraft 지원 | 가져오기 및 내보내기 |
|---|---|
| 선택해서 쓸 수 있는 일반 공구의 내장 **카탈로그** | `.camtools`: 공구 홀더를 포함하는 CamCraft 자체 라이브러리 |
| 사용자 **라이브러리**: 공구를 저장하고 여러 프로젝트에서 재사용 | `.csv`: Tormach PathPilot 공구 테이블 |
| **공구 홀더**: 홀더 라이브러리에서 선택하거나 홀더 프로파일을 직접 그리기 | `.TCM`: Hurco WinMax 공구 라이브러리 |
| 기계의 포켓에 맞게 설정하는 **공구 번호** | |

컨트롤러 테이블을 가져오면 공구 번호도 함께 가져오므로, 포스트 처리된 프로그램이 올바른 공구를 호출합니다. 절차, 가져오기 모드, 제한 사항은 [공구 및 공구 라이브러리](@/guide/set-up/tools.md)를 참조하세요.

## CamCraft의 입력과 출력

| | 가져오기 | 내보내기 |
|---|---|---|
| **부품 모델** | STEP, `.sc`, STL, OBJ | 프로젝트에 유지됨 |
| **프로파일** | DXF, SVG | 프로젝트에 유지됨 |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, 공구 바디 모델 | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch` 기계 파일 | 프로젝트에서 편집하고 저장 |
| **Fixtures** | 바이스 및 고정구 모델. [공작물 고정](@/guide/set-up/workholding.md)을 참조하세요. | |
| **Program** | | 선택한 포스트 프로세서를 통해 출력한 G-code와 셋업 시트 |
| **프로젝트** | `.cc`(이전 파일: `.camproj`) | `.cc`(위의 모든 항목을 파일 하나에 저장. `.camproj` 파일도 계속 열 수 있음) |

## 기계와 포스트 프로세서 조합

다음 기계 파일과 포스트 프로세서는 CamCraft에 기본 제공됩니다. 기계 파일은 출발점일 뿐입니다. 그 이동 거리, 공구, 안전 거리를 사용자의 기계와 대조해 확인하세요. 전체 목록은 [포스팅](@/guide/check-and-post/posting.md#post-processors)에 있습니다.

| 기계 | 컨트롤 | 기계 파일 | 포스트 프로세서 실행 | 상태 |
|---|---|---|---|---|
| Tormach 770MX, microARC 4 장착 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | 기본 제공 |
| Tormach 1300PL 플라즈마 | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | 기본 제공 |
| Sienci AltMill 2x4, 4x4, 4x8 | grblHAL | `sienci-altmill-4x4.mch` 및 나머지 두 가지 크기 | `grblhal.cps` | 기본 제공 |
| Haas 밀링 머신 | Haas | `haas-vf2.mch` 및 기타 | `haas.cps` | 기본 제공 |
| Heidenhain 컨트롤을 사용하는 밀링 머신 | Heidenhain TNC(DIN/ISO) | 전용 파일 없음 | `heidenhain.cps` | 기본 제공 |
| Fehlmann Picomax 55 | iTNC 530(Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | 기본 제공 |
| LinuxCNC 밀링 머신 | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | 기본 제공 |
| Mach3 밀링 머신 | Mach3 | Mach3 시대의 템플릿: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | 기본 제공. 포스트 프로세서를 수동으로 선택하고 설치된 컨트롤을 확인하세요. |
| Mach4 밀링 머신 | Mach4 | 전용 파일 없음 | `mach4.cps` | 기본 제공 |
| Sodick ALC400G 와이어 EDM | **확인되지 않음.** 포스트 프로세서는 Mark 21 / EX21용으로 작성되었습니다. | `sodick-alc400g.mch` | `sodick-wire.cps` | 기본 제공. 포스트 프로세서를 수동으로 선택하세요. ALC400G 컨트롤이 Mark 21 포스트 프로세서에 맞는지는 확인되지 않았습니다. |
| Sodick LN2W 와이어 EDM(AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | 기본 제공. 밀리미터 전용. 절단하기 전에 예시 기술 값(가공 조건, 가이드 높이)을 사용하는 컨트롤의 값으로 바꾸세요. |
| Brother HS-70A 와이어 EDM | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | 초안 상태이며, 컨트롤에서 검증되지 않았습니다. 이동 거리를 입력하고 예시 가공 조건을 바꾸세요. 첫 절단 전에 `docs/user-guide/brother-hs70a-first-test.md`를 읽으세요. |

## 어떤 포스트 프로세서를 선택해야 합니까?

1. **사용 중인 컨트롤을 확인하세요.** 컨트롤의 시작 화면이나 명판에서 제조사와 모델을 확인하세요. 예: Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL, Sodick LN2W. 기계 브랜드만으로는 충분하지 않습니다. 같은 라우터 모델이 서로 다른 컨트롤과 함께 출하될 수 있습니다.
2. **정확히 일치하는 것을 사용하세요.** CamCraft에 해당 컨트롤용 포스트 프로세서가 있으면 그것을 사용하세요. 맞는 기계 파일이 있으면 함께 사용하세요.
3. **없으면 가장 가까운 방언을 선택하세요.** 대부분의 Fanuc 방식 밀링 머신은 Fanuc 포스트 프로세서의 출력을 읽습니다. LinuxCNC와 PathPilot은 가까운 계열입니다. Siemens와 Heidenhain에는 각각 자체 포스트 프로세서가 있습니다.
4. **먼저 에어컷(절삭 없는 시험)부터.** 포스트 프로세서를 처음 시험할 때는 에어컷을 하세요(스핀들 정지, Z를 올린 상태). 컨트롤이 거부하거나 경고하는 줄을 모두 기록하세요.
5. **여전히 맞는 것이 없습니까?** [CamCraft Discord](https://discord.gg/bBWjkAgX5)에 문의하거나 이슈를 등록하세요. 컨트롤 모델과 컨트롤이 표시하는 메시지를 알려 주세요. 컨트롤이 무엇을 요구하는지 설명하세요. 다른 CAM 소프트웨어로 만든 프로그램은 보내지 마세요.

<a id="at-the-machine"></a>

## 기계 앞에서

프로그램이 작성되었습니다. 금속을 절삭하기 전에 컨트롤에서 세 가지 작업을 합니다.

1. **프로그램을 불러오세요.** USB 메모리, 네트워크 공유 또는 DNC를 사용하세요. 일부 기계는 SD 카드를 사용합니다. PathPilot, Mach4, LinuxCNC는 파일을 직접 엽니다. 산업용 컨트롤은 프로그램 번호나 정해진 파일 이름이 필요할 수 있습니다.
2. **공작물 좌표계 오프셋과 공구 길이를 설정하세요.**
   - **공작물 좌표계 오프셋**(`G54` 등)은 부품 원점의 위치를 지정합니다. 에지 파인더나 프로브로 원점을 찾으세요.
   - **공구 길이**는 터치오프하거나 공구 세터로 측정한 다음, 컨트롤의 공구 테이블에 각 공구 번호별로 저장합니다.
   - CamCraft 셋업 시트에는 프로그램이 전제하는 원점과 공구가 표시됩니다. [셋업 시트](@/guide/set-up/setups.md#setup-sheets)를 참조하세요.
3. **검증하세요.** 부품 위에서 **에어컷**(절삭 없는 드라이 런)을 실행하세요. 그런 다음 처음 몇 번의 이동은 **이송 속도 오버라이드**를 낮추고 **싱글 블록**으로 실행하며, 한 손은 피드 홀드 가까이에 두세요. 프로그램을 계속 실행시키기 전에 첫 플런지와 모든 공구 교환을 확인하세요. [시험 가공](@/guide/fundamentals/proving-out.md)을 참조하세요.

## CamCraft가 사용자의 기계를 지원하도록 돕는 방법

새로 추가되는 기계와 포스트 프로세서의 대부분은 자신의 컨트롤이 어떻게 동작하는지 알려 주는 기계 소유자로부터 나옵니다. 실제 기계에서 확인한 결과는 저희가 얻을 수 있는 가장 좋은 근거입니다.

**공유해 주세요:**

- **기계와 컨트롤:** 제조사, 모델, 컨트롤 모델, 소프트웨어 버전. 시작 화면이나 명판에 표시된 정보를 알려 주세요.
- **제조사 설명서:** 기계 또는 컨트롤 제조사의 프로그래밍 설명서나 조작 설명서, G, M, T 코드 목록. PDF나 링크로 보내 주세요.
- **컨트롤이 무엇을 받아들이는지**를 직접 설명해 주세요. 예: "G21에서 알람이 발생한다", "나사 가공 전에 Z0이 있어야 한다", "원호에는 I/J가 아니라 R이 필요하다".
- **정확한 알람 메시지**와 각 알람을 일으킨 줄.
- 저희가 보내 드리는 CamCraft 프로그램의 **에어컷 및 드라이 런 결과**.
- **기계의 수치:** 이동 거리, 스핀들 회전수 범위, 공구 교환기 크기, 로터리 축 배치, 가이드 높이.

**다음은 공유하지 마세요:**

- 다른 CAM 소프트웨어로 만든 프로그램.
- 다른 CAM 제품의 포스트 프로세서 파일.
- 다른 CAM 소프트웨어의 스크린샷이나 문서.
- NDA의 적용을 받는 모든 자료, 또는 다른 사람에게 전달할 권한이 없는 파일.

CamCraft는 클린룸 방식으로 개발됩니다. 기계 제조사의 문서와 사용자 기계의 동작에서는 배울 수 있습니다. 다른 CAM 제품의 코드나 출력에서는 절대 배우지 않습니다.

자료는 [CamCraft Discord](https://discord.gg/bBWjkAgX5)로 보내거나 [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues)에 이슈를 등록하세요.

## 자주 듣게 될 용어

이 용어들은 [용어집](@/guide/reference/glossary.md)에도 있습니다.

| 용어 | 의미 |
|---|---|
| **STEP**(`.step`, `.stp`) | 대부분의 CAD 및 CAM 프로그램이 읽는 중립 3D 모델 형식. |
| **네이티브 파일**(`.f3d`, `.sldprt`) | CAD 프로그램의 자체 파일로, 편집 가능한 피처 이력이 들어 있습니다. |
| **Dutchman** | 네이티브 CAD 파일을 SolidCraft 설계로 변환하는 변환기. |
| **`.sc`** | SolidCraft 설계 파일. CamCraft에서 직접 엽니다. |
| **CL 데이터** | 커터 위치(Cutter Location): 포스트 프로세서를 거치기 전에 CAM이 만드는 중립 형식의 공구 위치 목록. |
| **G-code** | 컨트롤이 실행하는 텍스트 프로그램으로, 한 줄에 이동 또는 명령 하나가 들어갑니다. |
| **방언** | 특정 컨트롤 고유의 G-code 방식. 두 컨트롤이 같은 워드를 서로 다르게 해석할 수 있습니다. |
| **Work offset**(`G54` 등) | 테이블에서 부품 원점이 있는 위치이며, 작업자가 기계에서 설정합니다. |
| **공구 오프셋** (`H`, `D`) | 측정한 공구의 길이와 반경이며, 컨트롤에 해당 공구 번호로 저장됩니다. |
| **포켓 번호 또는 공구 번호** | 프로그램이 호출하는 `T` 번호입니다. 기계의 해당 위치에 장착된 공구와 일치해야 합니다. |
| **싱글 블록** | 컨트롤이 한 줄을 실행한 다음 대기합니다. 새 프로그램을 한 단계씩 실행해 보는 안전한 방법입니다. |
| **드라이 런 또는 에어컷** | 절삭하지 않고 프로그램을 실행하여 알람과 잘못된 이동을 안전하게 찾아냅니다. |

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
