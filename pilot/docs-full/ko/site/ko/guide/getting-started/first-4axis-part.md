+++
title = "첫 4축 부품"
description = "Tormach 770MX와 microARC 4를 사용하여, 한 번에 한 면씩 인덱싱하면서(3+1) 환봉에 평면 네 개와 가로 슬롯 하나를 절삭합니다."
weight = 6
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 가이드에서는 **microARC 4** 로터리 테이블이 있는 **Tormach 770MX**에서 작은 부품 하나를 처음부터 끝까지 만듭니다. 이 부품은 네 면에 각각 평면이 하나씩 있고 그중 한 면에 가로 슬롯이 있는 환봉입니다. 이 가공은 *인덱스* 가공이며 3+1이라고도 합니다. A축이 환봉을 어떤 각도로 돌린 뒤 멈추고, 그다음 일반적인 3축 절삭을 실행합니다. 절삭 중에는 A축이 절대 회전하지 않습니다.

기계 파일 `tormach-770mx-microarc4.mch`와 포스트 프로세서 `tormach.cps`가 필요합니다. 둘 다 CamCraft에 기계 `Tormach 770MX + microARC 4`와 포스트 프로세서 `Tormach PathPilot`로 함께 제공됩니다.

저장소에 있는 관련 파일:

- `examples/first-4axis-part.camproj`: 완성된 프로젝트.
- `examples/models/first-4axis-part.obj`: 완성된 부품의 모델.
- `examples/first-4axis-part.nc`: 이 프로젝트에서 포스트 프로세서로 출력한 프로그램. 이 페이지의 G 코드 발췌는 모두 이 파일에서 복사한 것입니다.

앱에서 **Open**으로 프로젝트를 열거나, [명령줄](@/guide/automate/cli.md)에서 포스트 프로세서로 출력하십시오:

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

절삭 중에 A축이 회전하는 연속 4축 가공은 다른 종류의 작업이며, 여기서는 다루지 않습니다. 이 가공은 `tormach.cps`로 포스트 프로세서 출력을 합니다. PathPilot 시뮬레이터에서 손으로 작성한 동작 테스트 네 건으로 컨트롤의 동작을 확인했습니다. 포스트 프로세서로 출력한 연속 가공 프로그램은 아직 시뮬레이터 실행과 하드웨어 확인이 필요합니다. [첫 연속 4축 프로그램](@/guide/getting-started/first-continuous-4axis-part.md), [연속 4축](@/guide/multi-axis/continuous-4-axis.md) 및 아래의 [포스트 프로세서가 거부하는 항목](#what-the-post-refuses)을 참조하십시오.

이 단계별 안내에서는 척을 테이블 왼쪽에 둡니다. 로터리를 오른쪽에 두는 경우에는 [테이블 오른쪽의 로터리](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table)를 참조하십시오.

## 부품과 고정 방법

소재는 6061 알루미늄의 3/4 in 둥근 환봉이며, 길이는 최소 2.5 in입니다. 1.5 in가 조 밖으로 나오도록 microARC 4 척에 고정하십시오. 각 절삭은 얕으므로 첫 실행의 위험이 작습니다.

| 작업 | 인덱스 | 도구 | 절삭 |
|---|---|---|---|
| Flat A-90 | `G0 A-90` | T1, 1/4 in 플랫 엔드밀 | 환봉 표면에서 0.020 in 아래의 평탄면 |
| Flat A0 | `G0 A0` | T1 | 윗면에서 표면보다 0.015 in 아래의 평탄면 |
| Flat A90 | `G0 A90` | T1 | A-90의 반대쪽에서 표면보다 0.018 in 아래의 평탄면 |
| Flat A180 | `G0 A180` | T1 | A0의 반대쪽에서 표면보다 0.021 in 아래의 평탄면 |
| Cross slot A0 (가로 슬롯) | `G0 A0` | T2, 1/8 in 플랫 엔드밀 | 윗면 평탄면을 가로지르는 폭 1/8 in의 슬롯. 자유단에서 1/2 in 위치에 있고 환봉 표면에서 0.030 in 아래 |

가로 슬롯은 A0에서 위를 향했던 면을 표시합니다.

각 평탄면은 1/4 in 공구가 환봉을 따라 한 번의 패스로 가공하므로 끝이 둥급니다. 평탄면의 중심선에서 각 끝은 공구 중심이 이동하는 구간보다 0.125 in 더 연장됩니다. 모델 `first-4axis-part.obj`에는 이 둥근 끝이 포함되어 있습니다.

CamCraft는 각도마다 셋업을 하나씩 만들지 않습니다. 하나의 셋업에 다섯 개의 작업이 모두 들어 있으며, 각 작업은 자체 인덱스를 가집니다. 이 페이지의 바탕이 되는 규칙은 [인덱스 가공](@/guide/multi-axis/indexed.md)을 참조하십시오.

## 기계, 포스트 프로세서, 단위

1. **기계를 장착하십시오.** 브라우저에서 **Machine** 행을 클릭하십시오. **Library** 목록에서 `Tormach 770MX + microARC 4`를 선택하십시오. 기계가 바로 장착됩니다. 기계 파일에는 X축을 중심으로 회전하며 이동 거리 제한이 없는 A라는 이름의 로터리 축이 지정되어 있습니다(PathPilot은 A를 소프트 리밋이 없는 연속 축으로 취급합니다). 또한 `nose_to_axis` 10.6도 지정되어 있습니다(인치 단위, Z가 최상단일 때 스핀들 노즈에서 A 중심선까지의 거리). [인덱스 스윙 검사](@/guide/multi-axis/checks.md)에서 이 값을 사용합니다.
2. **포스트 프로세서를 선택하십시오.** 브라우저에서 **Post** 행을 클릭하고 목록에서 `Tormach PathPilot`을 선택하십시오.
3. **단위를 설정하십시오.** 같은 페이지의 **Program units** 행에서 **Inches**를 선택하십시오. 문서 단위는 포스트 처리된 프로그램의 단위이기도 하므로, 이 프로그램은 `G20`으로 시작합니다.

## 모델, 소재, 공작물 좌표계 오프셋

1. **모델을 가져오십시오.** **File** > **Import model…** 항목을 선택하고 `examples/models/first-4axis-part.obj`를 고르십시오. OBJ 파일에는 단위가 없으며 CamCraft는 그 숫자를 밀리미터로 읽습니다. Stock(소재) 페이지에 모델 크기 1.5 x 0.75 x 0.75 in가 표시됩니다. 환봉 축은 X축입니다. 자유단은 X 0에 있고 축은 Y 0, Z 0을 관통합니다.
2. **소재를 모델에 맞추십시오.** **Setup** 그룹의 메뉴를 열고(버튼 아래에 있는 그룹 이름을 클릭) {{ <icon name="tree-stock" /> }} **Stock**을 선택하십시오. **Box**와 **Around the model**을 선택하고 **Add sides**, **Add top**, **Add bottom**을 0으로 설정하십시오. 각 값은 해당 필드를 벗어날 때 적용됩니다. 이제 소재는 둥근 환봉이 딱 들어가는 상자가 됩니다. **Length (X)** 값은 1.5, **Width (Y)** 값은 0.75, **Height (Z)** 값은 0.75이고, **Position and rotation** 아래의 **X center**는 -0.75, **Y center**는 0, **Z bottom**은 -0.375입니다. Cylinder 소재는 항상 Z 방향으로 서 있으므로 X 방향의 환봉이 될 수 없습니다. 상자는 이 가공에서 절삭하는 네 면에서 환봉에 닿습니다.
3. **공작물 좌표계 오프셋을 확인하십시오.** {{ <icon name="tree-wcs" /> }} **Origin**을 클릭하십시오. **X origin**, **Y origin**, **Z origin**은 0으로 두십시오. 그러면 공작물 좌표계 오프셋 G54는 환봉의 자유단에서 A 중심선 위에 놓입니다.

공작물 좌표계 오프셋은 A 중심선 위에 있어야 합니다. `tormach.cps`는 각 인덱스 절삭을 회전된 부품의 좌표계로 출력하며, 이는 G54 Y0과 Z0이 부품의 회전 중심선 위에 있을 때만 올바릅니다. 기계에서 다음과 같이 하십시오.

- G54 X0을 환봉의 자유단 면에 설정하십시오.
- G54 Y0을 중심선에 설정하십시오. 환봉의 양 측면을 인디케이터로 측정하여 그 중간을 잡으십시오.
- G54 Z0을 중심선에 설정하십시오. 환봉의 윗부분에 터치한 다음 반지름 0.375 in를 빼십시오. Z0은 환봉의 윗면이 아니라 중심입니다.
- A0에서 환봉 윗부분에 선을 표시하십시오. 가로 슬롯은 그 선을 절삭해야 합니다.

## 도구

{{ <icon name="tools" /> }} **Tools**를 클릭한 다음 **New...** 항목과 **New tool…** 항목을 차례로 클릭하십시오. 편집기는 엔드밀이 선택된 상태로 시작합니다. 공구 두 개를 만드십시오.

| 항목 | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| 이송 속도 (in/min) | 15 | 8 |

T1은 1/4 in 플랫 엔드밀입니다. 평평한 끝날로 각 얕은 평탄면을 한 번의 패스로 가공합니다. T2는 1/8 in 플랫 엔드밀입니다. 지름이 가로 슬롯의 폭과 같습니다. 위 표의 저장 이름 `EM 1/4`와 `EM 1/8`을 그대로 두십시오.

각 공구마다 **Add tool**를 선택하십시오. 공구는 목록 순서대로 T1과 T2로 포스트 프로세서에서 출력됩니다. 기계의 공구 테이블이 다른 번호를 사용하면 각 공구의 **Tool number**를 설정하십시오(0이면 사용하지 않은 다음 번호가 지정됩니다). [공구와 공구 라이브러리](@/guide/set-up/tools.md)를 참조하십시오.

## 다섯 개의 작업

각 작업은 리본의 **2D** 그룹에 있는 {{ <icon name="op-slot" /> }} **Slot**으로, 입력한 두 점 사이를 지나는 하나의 직선 패스입니다. 아래 표의 각 행에 대해 다음과 같이 하십시오.

1. **Slot**을 추가하십시오. **Tool**을 설정하고 **Source**는 Stock(소재)으로 두십시오.
2. **Rename**을 클릭하고 이름을 입력한 다음 **Apply name**을 선택하십시오.
3. **Geometry** 탭에서 **Manual** 섹션에 두 끝점(**A X**, **A Y**, **B X**, **B Y**)을 입력하고 **Slot width**를 입력하십시오.
4. **Heights** 탭에서 세 가지 높이와 **Stepdown**을 설정하십시오. 각 높이마다 **From**을 **Top of stock**(소재 윗면)으로 설정하고 **Offset**을 입력하십시오.
5. **Heights** 탭에서 인덱스 면에는 **Tilted plane (3+2)** 옵션을 선택 표시하고 **Tool axis A**와 **Tool axis B**를 입력하십시오. **Plane origin X**, **Plane origin Y**, **Plane origin Z**는 0으로 두십시오. 그러면 평면 원점이 A 중심선 위에 놓입니다. A0의 평탄면과 가로 슬롯은 틸팅이 필요 없습니다.
6. **Feeds** 탭에서 **Feed**와 **Plunge feed**를 입력하십시오.
7. {{ <icon name="act-generate" /> }} **Generate**를 클릭하십시오.

각 작업의 인덱스:

| 작업 | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Flat A-90 | EM 1/4 | 켜짐 | -90 | 0 |
| Flat A0 | EM 1/4 | 꺼짐 | | |
| Flat A90 | EM 1/4 | 켜짐 | 90 | 0 |
| Flat A180 | EM 1/4 | 켜짐 | 0 | 180 |
| Cross slot A0 (가로 슬롯) | EM 1/8 | 꺼짐 | | |

각 작업의 절삭(인치):

| 작업 | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Flat A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Flat A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Flat A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Flat A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Cross slot A0 (가로 슬롯) | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

나머지 설정은 기본값으로 두십시오. 새 작업은 **Coolant**가 Flood로 설정되어 있으므로 프로그램에 `M8`이 출력됩니다.

다음 세 가지 사실이 이 값들을 설명합니다.

- **소재 윗면은 모든 면에서 같습니다.** 틸팅 작업은 평면 원점에서 공구축을 따라 높이를 측정합니다. 평면 원점은 A 중심선 위에 있고 소재 상자는 그 중심선을 중심으로 놓여 있으므로, 네 면 모두에서 소재 윗면은 중심선으로부터 0.375 in입니다. 각 평탄면은 서로 다른 바닥 오프셋을 사용합니다.
- **슬롯 끝점은 틸팅 평면에서 입력합니다.** A-90, A90, A 0 B 180에서 평면의 X는 환봉 방향인 기계의 X입니다. 해당 면의 X 구간을 사용하고 양 끝의 Y 값은 모두 영으로 입력하십시오.
- **윗면의 반대쪽 면은 A 0, B 180입니다.** 이 페이지에서 **Tool axis A**는 -90부터 90까지만 입력할 수 있습니다. `-90..90` 범위를 벗어난 각도는 해당 항목의 이름을 명시한 메시지와 함께 거부되며, 이 메시지는 A 0, B 180을 안내합니다. 그 면에는 A 0과 B 180을 입력하십시오. 기계 검사와 포스트 프로세서는 이 자세를 A180으로 읽습니다.

틸팅 작업에는 직접 입력한 형상이나 모델 전체를 사용합니다. 선택한 면이나 모서리는 거부합니다: "a tilted plane cannot yet index a picked selection - pick a whole model instead"(틸팅 평면은 아직 선택한 요소를 인덱스할 수 없으므로 대신 모델 전체를 선택하라는 뜻). 그래서 이 부품에는 좌표를 입력하는 슬롯을 사용합니다.

<a id="check-it"></a>

## 검사하기

{{ <icon name="act-show-paths" /> }} **Paths**를 클릭하고 각 툴패스를 확인하십시오. 네 면 각각을 따라 패스가 하나씩 있고, 윗면을 가로지르는 패스가 하나 있습니다.

포스트 프로세서로 출력할 때 CamCraft는 인덱스 프로그램에 대해 다음 검사를 실행합니다.

- **기계 검사.** 각 A 각도는 기계 파일에 지정된 이동 거리 안에 있어야 합니다.
- **인덱스 스윙.** 각 인덱스 전에 프로그램은 Z를 이동 거리의 최상단까지 올립니다. 이 검사는 A가 회전할 때 소재와 부품이 스윕하는 반경을 공구 끝이 5 mm의 여유를 두고 벗어나는지 확인합니다. 검사에는 기계 파일의 `nose_to_axis`를 사용합니다. 이 검사는 사용자의 척이나 그 조는 알지 못합니다. 또한 A 중심선을 기준으로 G54가 어디에 있는지 알아야 합니다. 셋업의 **Machine** 행을 클릭하고 **This setup states its WCS origin from the rotary pivot**를 선택 표시하십시오. X, Y, Z는 0에서 시작합니다. 이 가공에서는 G54 Y0 Z0이 A 중심선 위에 있으므로 그대로 두십시오. 이 설정이 없으면 포스트 프로세서 출력이 거부됩니다(`rotary pivot not stated`).
- **섕크와 공구 홀더.** 틸팅된 이동 경로 전체에서 공구의 섕크와 공구 홀더를 소재 및 부품과 대조하여 확인합니다.

소재 화면에는 틸팅된 공구에 의한 재료 제거를 표시할 수 있습니다. 소재 판정은 틸팅 프로그램을 판정하지 않습니다. {{ <icon name="act-simulate" /> }} **Simulate**로 만든 그림은 가우지(과절삭) 검사가 아닙니다. **Deviate**와 포스트 프로세서 결과는 소재가 판정되지 않았다고 알립니다. 포스트 프로세서 결과의 내용은 다음과 같습니다.

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

이는 소재가 판정되지 않았다는 뜻의 문구입니다. 합격 판정이 아닙니다. 프로그램은 그래도 포스트 프로세서에서 출력됩니다. 이 부품의 검증은 아래에 설명하는 PathPilot 시뮬레이터와 에어컷으로 합니다. [검사](@/guide/multi-axis/checks.md)를 참조하십시오.

## 프로그램을 포스트 프로세서로 출력하기

{{ <icon name="act-post" /> }} **Post**를 클릭하고 `first-4axis-part.nc`를 저장하십시오. 상태 표시줄에 다섯 개의 작업이 보고되고 "did not judge"(판정하지 않음) 경고가 다시 표시됩니다. 각 블록에 주석을 넣으려면 먼저 Post(포스트 프로세서) 페이지에서 **Explain G-code (add a comment to each block)** 항목을 선택 표시하십시오.

프로그램은 인치 단위로 시작하여 T1로 교환하고 첫 번째 인덱스를 수행합니다.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

다음 순서로 읽으십시오.

- **인덱스.** `G53 G0 Z0`이 Z를 이동 거리의 최상단까지 올립니다. 그런 다음 `G0 A-90`이 테이블을 회전시키며, 이 명령은 한 줄에 단독으로 있습니다. 절삭 이동에는 A 워드가 없습니다.
- 첫 번째 인덱스 앞의 **두 개의 주석**은 G54가 어디에 있어야 하는지, 그리고 프로그램이 클램프 코드를 출력하지 않는다는 것을 작업자에게 알려 줍니다. microARC 4에는 클램프가 없습니다.
- **절삭.** 인덱싱 후의 Z는 중심선으로부터의 거리입니다. A-90에서 공구 중심은 Z0.355에서 X-0.9부터 X-0.4까지 이동합니다. Z0.375의 환봉 표면이 소재의 윗면입니다.
- 스핀들은 계속 켜져 있습니다. 네 개의 평면은 T1을 6000 rpm으로 사용합니다. 평면 사이에서 프로그램은 `M5`, 새 `S6000 M3`, `M9` 중 어느 것도 출력하지 않습니다. 인덱싱할 때만 Z가 이동 거리의 최상단까지 올라갑니다.

인덱싱할 때마다 해당 면이 공구 쪽으로 옵니다. 각 평면의 `G1` 두 줄에서 X 끝점과 Z 높이를 비교하십시오. 각 패스는 해당 면의 가운데를 따라가므로 Y는 영점에 머뭅니다. A 0, B 180 자세는 포스트 프로세서가 A180으로 출력합니다.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

가로 슬롯에서는 T2로 바뀝니다. 공구 교환은 `G30`으로 시작하며, 축 워드가 없는 `G30`은 A를 포함한 각 축을 저장된 G30 위치로 이동시킵니다. 따라서 이 작업은 공구 교환 후에 인덱스를 다시 지정합니다:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

슬롯은 0.010 in씩 단계적으로 Z0.345까지 내려가며, 프로그램은 Z가 이동 거리의 최상단에 있는 상태로 끝납니다. 끝에서는 `G30`도 A 이동도 출력하지 않습니다. 마지막 작업이 A0에 있으므로 테이블은 A0에 남습니다:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## PathPilot 시뮬레이터에서 검증하기

CamCraft의 소재 시뮬레이션은 이 프로그램을 판정하지 않으므로, 기계에서 실행하기 전에 PathPilot 시뮬레이터에서 실행하십시오. Tormach의 PathPilot HUB에는 770MX 시뮬레이터가 있습니다.

1. 770MX 시뮬레이터를 시작하십시오. PathPilot 설정에서 microARC 4를 4번째 축으로 선택하십시오. 절차는 Tormach의 microARC 4 문서에 나와 있습니다.
2. 공구 테이블에 T1과 T2를 각각의 길이와 함께 입력하십시오.
3. 프로그램에 여유 공간이 있도록 G54를 설정하십시오. Z0은 환봉의 중심이며, 절삭은 약 Z0.36에서 이루어집니다.
4. `first-4axis-part.nc` 파일을 불러와 실행하십시오.

다음 사항을 확인하십시오:

- 프로그램이 오류 없이 로드되고 `M30`까지 실행됩니다.
- 인덱스 줄은 다섯 개이며 순서는 다음과 같습니다: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- 각 인덱스 앞 줄은 `G53 G0 Z0`이며, A가 회전할 때 Z는 이동 거리의 최상단에 있습니다.
- A는 자체 줄에서만 회전합니다. `G1` 이동 중에는 A 위치가 바뀌지 않습니다.
- 각 A 각도에서 평면은 해당 면의 X 구간과 Z 높이를 따릅니다.

## 기계에서

시뮬레이터는 사용자의 척, 공구 길이, 테이블이 회전하는 방향을 보여 주지 않습니다. 다음 단계를 순서대로 수행하십시오:

1. **A 방향을 확인하십시오.** MDI에서 공구를 충분히 떨어뜨린 상태로 A0에서 `G0 A90`을 실행하십시오. 작업자를 향하고 있던 환봉의 옆면(앞쪽)이 위로 와야 합니다. 뒤쪽이 위로 올라오면 중지하십시오. 이 포스트 프로세서의 방향이 반대인 것입니다. 프로그램을 실행하지 마십시오.
2. **콜릿 너트와 척의 간섭을 확인하십시오.** A90 평면이 척 쪽으로 가장 멀리 들어갑니다. 이때 공구 중심은 Z0.357에서 X-1에 도달합니다. 환봉을 조 밖으로 1.5 in 낸 상태에서 이 위치의 너트 안전 거리를 확인하십시오.
3. **Z 최상단에서 스윙을 확인하십시오.** Z를 최상단(`G53 G0 Z0`)으로 조그 이동하고, A가 한 바퀴 완전히 회전하는 동안 공구 끝과 너트가 환봉, 척, 조에 닿지 않는지 확인하십시오. 인덱스 스윙 검사는 소재와 부품만 알고 있습니다.
4. **G30 위치를 파악하십시오.** 공구 교환 때마다 저장된 G30 위치로 이동하며, 그 위치에서 A가 회전할 수 있습니다. 저장된 G30의 Z는 이동 거리의 최상단으로 유지하고, 저장된 A에서 공구가 부품에 닿지 않는지 확인하십시오.
5. **먼저 에어컷을 하십시오.** G54 Z를 1 in 위로 옮기고, 이송 속도와 급속 이송 오버라이드를 낮춘 상태에서 싱글 블록으로 프로그램을 실행하십시오. 각 `G0 A` 줄을 주의 깊게 지켜보십시오.
6. **절삭하십시오.** 그런 다음 G54 Z를 원래대로 되돌리고 부품을 절삭하십시오. 피드 홀드에 손을 올려 두십시오. X-0.68 in에서 A-90 평면과 A90 평면 사이를 재면 0.712 in여야 합니다. X-0.35 in에서 A0 평면과 A180 평면 사이를 재면 0.714 in여야 합니다.

<a id="what-the-post-refuses"></a>

## 포스트 프로세서가 거부하는 경우

`tormach.cps` 포스트 프로세서는 작업 사이에서 A를 인덱싱합니다. 절삭 중에 A를 회전시키는 작업(연속 4축, 예: Rotary Parallel)도 출력합니다. 이때 A는 360을 넘어 계속 누적되며, A를 회전시키는 이동은 `G93`으로 실행됩니다. 다음 경우에는 해당 사유를 명시하여 거부하고 파일을 쓰지 않습니다:

| 경우 | 거부 메시지에 포함되는 내용 |
|---|---|
| 하나의 작업 안에서 A가 바뀌지만 기계 파일에 A 속도가 명시되어 있지 않음 | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A가 한 방향으로 계속 회전하여 A 이동 거리를 넘음(A 값은 계속 누적되며, PathPilot은 이 값을 처음으로 되돌리지 않음) | `A counts on through 360` |
| X축을 중심으로 도는 A로는 만들 수 없는 틸팅(B 또는 C 방향 기울기) | `the A axis about X cannot reach it` |
| 기계 파일의 이동 거리를 벗어난 A 각도 | `is beyond the A axis travel` |
| 인덱싱 작업 안의 원호 | `arc on an indexed A` ... `the indexed frame posts lines only` |

microARC 4용 연속 4축 출력은 지원됩니다. PathPilot 시뮬레이터에서 직접 작성한 네 가지 동작 테스트로 컨트롤의 동작을 확인했습니다. 포스트 프로세서가 출력한 연속 프로그램은 여전히 시뮬레이터 실행과 하드웨어 점검이 필요합니다. 연속 프로그램으로 절삭하기 전에 천천히 에어컷을 하십시오.

현재 인덱싱 가공의 기타 제한 사항:

- 드릴은 틸팅을 지원하지 않으므로, 측면에 있는 구멍은 드릴링 사이클로 가공되지 않습니다. [인덱싱 가공](@/guide/multi-axis/indexed.md)을 참조하십시오.
- 소재 시뮬레이션은 틸팅된 프로그램을 판정하지 않습니다(위 참조).

## 추가할 이미지

헤드리스 UI 캡처를 사용할 수 있습니다. 다음 가이드 이미지는 아직 캡처하고 확인해야 합니다:

- 환봉, 소재 상자, A 중심선 위의 공작물 좌표계 오프셋.
- Flat A90에 대해 **Tilted plane (3+2)** 항목이 선택된 Heights 탭.
- **Paths** 표시를 켠 상태의 다섯 개 툴패스.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
