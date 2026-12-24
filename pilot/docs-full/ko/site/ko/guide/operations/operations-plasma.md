+++
title = "플라즈마 절단"
description = "Plasma Profile(플라즈마 프로파일) 작업: 커프, 절단 방향, 리드, 작은 구멍, 필요한 플라즈마 테이블과 포스트 프로세서, 가장 자주 접하게 되는 거부 메시지."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지는 [작업](@/guide/operations/_index.md) 리본의 **Plasma** 그룹에 있는 **Plasma Profile** 및 **Center Punch**의 참조 문서입니다. 탭 자체와 클릭으로 선택되는 대상은 해당 페이지를 참조하고, 거부 메시지의 일반적인 의미는 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

길이 단위는 mm(인치 문서에서는 인치), 이송 속도는 mm/min(in/min)입니다.

파란색은 작업의 이동, 주황색 점선은 접근과 후퇴, 회색은 공작물을 나타냅니다. 이 개략도는 생성된 NC 경로가 아니며 축척이 없습니다.

## 기계, 공구, 포스트 프로세서

**플라즈마 테이블.** Plasma Profile에는 내장 **Tormach 1300PL**처럼 기계가 플라즈마 테이블인 셋업이 필요합니다. 밀링 머신, 선반 또는 밀턴(라이브 툴링) 기계는 거부됩니다("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). 반대로 플라즈마 테이블은 다른 종류의 작업을 받지 않습니다("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**토치.** 공구는 플라즈마 토치이며, 그 직경이 커프 폭입니다. 그 밖의 공구는 거부됩니다("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"). 토치에는 rpm을 지정하지 않습니다("a plasma torch turns no spindle - its rpm must be 0 ...").

**플라즈마 포스트 프로세서.** **Tormach PathPilot Plasma** 포스트 프로세서는 플라즈마 테이블용이며, 플라즈마 테이블에만 사용합니다. 기계 검사는 X/Y 이동 거리와 이송 속도를 테이블 기준으로 판정하고, 스핀들 워드, 기울이거나 회전한 이동, 테이블에 장착할 수 있는 수보다 많은 공구를 거부합니다. Z는 토치 승강축입니다. 피어싱 높이와 절단 높이는 컨트롤이 설정하므로 절삭 깊이와 Z 이동 거리는 판정하지 않으며, 토치에는 3D 소재 시뮬레이션이 실행되지 않습니다. 그 대신 관통 절단은 포스트 프로세서 게이트에서 플라즈마 규칙(아래)으로 판정합니다.

## Plasma Profile

<!-- catalog:examples:start -->
**예제 사례**

아직 카탈로그 사례가 없습니다.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![피어싱 지점에서 리드와 판 외곽 프로파일을 따라 이동하는 토치의 상면 뷰.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile은 시작점과 종료점을 받습니다. 피어싱은 시작점에 닿는 리드 인에서 이루어집니다. 리드 아웃과 토치 끄기는 종료점에서 이루어집니다. 플라즈마 규칙을 만족할 수 없는 선택 항목은 그 항목의 이름을 밝히며 거부합니다.

<a id="stored-torch-recipes"></a>

### 저장된 토치 레시피

플라즈마 토치에는 재료와 정확한 판 두께별로 절단 데이터 레시피를 저장할 수 있습니다. 각 레시피에는 절단 이송 속도와 커프를 지정합니다. 절단 높이, 피어싱 높이, 트랜스퍼 높이, 피어싱 지연, 퍼들 점프 비율과 정지 시간, 전류, 아크 전압, 피어싱 가능 두께, 에지 시작 플래그도 담을 수 있습니다. 선택 값을 비워 두면 컨트롤러 자체의 표를 따른다는 뜻입니다. 절단 조건표의 값은 제공하지도 추정하지도 않습니다.

레시피는 프로젝트, 공구 라이브러리 또는 MCP 공구 정의를 통해 입력합니다. 공구 편집기는 레시피를 보존하지만 아직 레시피 편집 기능은 없습니다. **저장된 레시피는 아직 작업 파라미터, 툴패스, 포스트 출력을 설정하지 않습니다.** 작업 또는 컨트롤러 표는 계속 직접 설정하십시오.

잘못된 레시피는 공구 이름을 밝히며 거부합니다. 두께, 커프, 이송 속도는 양수여야 합니다. 재료와 두께가 중복된 항목은 거부합니다. 지정된 피어싱 가능 두께보다 두꺼운 판은 에지 시작이 필요합니다. 재료만으로는 두께 레시피를 선택하지 않으며, 가장 가까운 두께를 대신 사용하지도 않습니다.

### 작업 설정

**용도:** 평판에서 부품을 잘라 내는 작업입니다. 윤곽마다 한 번의 관통 절단, 스크랩 쪽으로의 커프 오프셋, 원호 리드, 부품을 분리하는 외곽 윤곽보다 먼저 절단하는 구멍, 그리고 작은 구멍에는 중심에서 피어싱하는 더 느린 절단을 적용합니다.

**선택 대상:** Geometry 탭에서 지정하는, 절단할 닫힌 윤곽과 열린 구간입니다. 선택하지 않으면 모델의 관통 실루엣을 절단합니다. 닫힌 윤곽은 커프를 스크랩 쪽에 두고 절단합니다. 열린 구간은 중심선을 따라 절단하며, 커프 방향 쪽과 리드가 없습니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 형상 | 커프 폭 | 토치: 토치의 직경 |
| 형상 | 보정 | 컴퓨터에서(오프셋 경로), 또는 컨트롤에서(G41/G42) |
| 형상 | 방향 | 외곽 CW, 구멍 CCW; 또는 반대: 외곽 CCW, 구멍 CW |
| 높이 | 안전 거리 높이(토치 꺼짐) | 소재 상면 위 25 |
| 높이 | 판 상면 / 판 하면 | 모델 상단 / 모델 하단 |
| 높이 | 피어싱 높이 / 절단 높이 | 컨트롤러(비워 둠) |
| 패스 | 작은 구멍 기준(미만) | 32 |
| 패스 | 작은 구멍 이송 속도 | 65 % |
| 패스 | 오버번 | 0 |
| 패스 | 탭으로 고정 | 꺼짐 |
| 리드 인 / 리드 아웃 | 리드 인 길이 / 리드 아웃 길이 | 5 / 3 |
| 이송 속도 | 절단 이송 속도 / 피어싱 지연 | AutoFS(비워 두면 컨트롤러의 재료 표 사용) |

**커프.** 경로는 토치 중심의 경로입니다. 아크가 켜진 모든 이동은 스크랩 쪽에서 부품으로부터 커프의 절반만큼 떨어집니다. **In control**은 부품 윤곽을 G41/G42와 함께 포스트 프로세서로 출력하고 컨트롤이 오프셋하게 합니다. 이 방식에는 길이가 커프 반경 이상인 직선 리드가 필요합니다.

**방향.** 기본값은 외곽 윤곽을 시계 방향으로, 구멍을 반시계 방향으로 진행하므로 아크의 직각 에지는 부품 쪽에, 경사진 에지는 스크랩 쪽에 생깁니다. **Reversed**는 두 방향을 모두 바꾸며, 경로에 그 사실이 표시됩니다.

**리드.** 스크랩 쪽의 원호입니다. 부품 옆에 공간이 없는 리드는 짧아지며, 경로에 이를 명시합니다("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). 공간은 리드 전체를 현 단위로 검사하므로, 리드의 두 점 사이에 있는 인접 부품의 좁은 부분도 절대 가로지르지 않습니다. 리드를 짧게 하거나, 맞는 길이가 없으면 해당 항목의 이름을 밝히며 거부합니다. 워터젯 및 레이저 리드, 작은 구멍의 리드 인, 피어싱 선에도 같은 검사를 적용합니다.

**작은 구멍.** 지름이 **Small hole below** 미만이거나 판 두께의 1.5x 미만인 구멍은 중심 근처에서 리드 인하고, 리드 아웃 없이(대신 **Overburn**이 시작점을 지나 계속됨) 절단 이송 속도의 **Small hole feed** 비율로 절단합니다.

**탭.** **Hold with tabs** 설정은 **Tab width**만큼의 절단하지 않은 틈을 남겨 부품을 판에 붙잡아 두므로, 부품이 토치 쪽으로 들려 올라갈 수 없습니다. **Automatic tabs**는 날카로운 모서리를 피해 각 외곽 윤곽 둘레에 지정한 개수의 탭 또는 지정한 간격마다 탭을 고르게 배치합니다. 간격을 지정하면 두 탭 사이의 어떤 절단도 그 간격보다 길지 않습니다. 탭을 모서리에서 옮겨야 하면 CamCraft가 탭을 하나 더 추가합니다. 탭 위치는 지정한 X, Y에 가장 가까운 윤곽을 붙잡습니다. 윤곽 재정의는 지정한 점에 가장 가까운 윤곽에 별도의 자동 탭을 지정하거나 탭을 없앱니다. 탭이 있는 윤곽은 여러 구간으로 나누어 절단합니다. 각 탭에서 토치가 꺼지고 탭을 지난 뒤 다시 점화되며, 직선 리드를 사용합니다. 작은 구멍의 탭이나 시작점 또는 종료점이 있는 윤곽의 탭은 이름을 밝히며 거부합니다. 각 구간에는 리드 재정의를 포함하여 해당 윤곽의 리드 길이를 적용합니다. 탭 위를 지나가게 되는 리드 방식은 절단 방향에 직각으로 배치합니다. 에지 시작에서는 각 구간이 각각 판 가장자리 바깥에서 시작하며, 판 가장자리에서 어떤 직선 경로로도 닿을 수 없는 구간은 이름을 밝히며 거부합니다.

**자동 탭 하나 억제하기.** 윤곽에 자동 탭이 있으면 Passes 탭의 탭 행에 **Suppress an automatic tab**이 표시됩니다. 점을 지정하면, 틈의 중앙이 그 점에서 탭 폭에 커프 반경을 더한 거리 이내이면서 가장 가까운 자동 탭을 생략하고, 다른 탭은 제자리를 유지합니다. **Remove suppressed tab**은 그 점을 다시 삭제합니다. 어떤 자동 탭도 가리키지 않는 점, 같은 탭을 가리키는 두 점, 유한하지 않은 점, 자동 탭이 없는 작업에 지정한 억제는 이름을 밝히며 거부합니다. MCP `edit_operation`에서는 `{"tabs": {"suppress": [[x, y]]}}`로 목록을 설정하고, 빈 목록으로 지웁니다.

**자동 탭 이동하기.** **Automatic tabs start offset**(Passes 탭, 윤곽에 자동 탭이 있을 때 표시)은 각 윤곽의 첫 번째 자동 탭을 윤곽의 가장 긴 변의 중앙에서 절단선을 따라 반시계 방향으로 이 거리만큼 옮깁니다. 나머지 탭은 같은 피치로 뒤따르며 개수는 바뀌지 않습니다. 오프셋은 윤곽을 한 바퀴 돌아 이어지며, 각 탭은 이전과 마찬가지로 날카로운 모서리나 수동 탭을 피해 이동합니다. 0(기본값)이면 탭을 원래 위치에 배치합니다. 숫자가 아닌 값, 음수, 100000 mm를 초과하는 값, 자동 탭이 없는 상태의 오프셋은 이름을 밝히며 거부합니다. MCP `edit_operation`에서는 `{"tabs": {"start_offset": 10}}`로 설정합니다.

**코너 루프와 오버컷.** 절단 방향을 지정한 각도 이상 바꾸는 각 바깥 모서리에는 스크랩 안에 삼각형 또는 원호 형태의 루프를 둘 수 있습니다. 절단이 모서리를 지나 직진한 뒤 스크랩 안에서 방향을 바꾸어 다음 변으로 돌아오므로, 토치가 모서리의 부품 위에서 느려지거나 정지 시간이 생기지 않습니다. **오버컷**은 닫힌 윤곽마다 시작점을 지나서까지 계속 절단하며, 리드 아웃은 오버컷 끝에서 빠져나갑니다. 둘 다 MCP를 통해 설정합니다(`min_angle`, `size`, `shape`를 지정한 `corner_loops`, 그리고 mm 단위의 `overcut`). Passes 탭에는 표시되지 않습니다. 각 루프는 부품과 인접 부품을 커프 반경만큼 확장한 영역에 대해 검사합니다. 공간이 없는 루프는 짧게 줄이며(지정한 크기를 먼저 시도하여 모두 네 번), 경로 참고 사항에 이를 표시합니다. 어느 시도도 맞지 않으면 작업의 이름을 밝히며 거부합니다. 경로 참고 사항에는 배치된 루프가 가장 멀리 뻗는 거리가 표시되므로, 판 가장자리와 클램프에 대해 확인하십시오. **In control** 보정에서는 루프와 오버컷이 모두 거부됩니다. 탭이 있는 윤곽에는 루프와 오버컷을 적용하지 않으며, 작은 구멍에는 루프를 적용하지 않습니다(작은 구멍에는 **Overburn**이 그대로 적용됨). 플라즈마 종료점은 오버컷 끝이거나 그보다 뒤에 있어야 합니다.

**경로 규칙과 액션 포인트.** Passes 탭과 Lead in / Lead out 탭의 행에서 절단 중 이송 속도를 바꾸는 규칙을 확인하고 편집합니다. 각 규칙은 스위치 행이며, 해당 규칙의 행은 켜져 있을 때만 표시되고, 이송 속도 계수는 절단 이송 속도의 백분율로 표시됩니다.

- **Lock THC on small holes**는 작은 구멍에서 토치 높이 컨트롤을 고정합니다.
- **Corner rule:** 각도가 **Corner under angle** 미만인 코너는 코너 앞 **Corner before** 지점부터 코너를 지난 **Corner after** 지점까지 **Corner feed** 이송 속도로 절단하며, **Corner THC lock**을 선택적으로 사용할 수 있습니다. **Corner dwell**(기본값은 꺼짐)은 이러한 각 코너에서 점화된 토치를 **Corner dwell time** 동안 정지시키며, 그 시간은 0.001~60 s입니다. Tormach PathPilot 플라즈마 포스트 프로세서는 그 위치에 `G4 P<seconds>`을 출력합니다. 정지 시간을 출력할 수 없는 포스트 프로세서는 해당 항목의 이름을 밝히며 거부합니다. 코너 정지 시간은 코너 루프와 함께 사용할 수 없습니다.
- **Cut end rule:** 절단의 마지막 **Cut end distance** 구간은 **Cut end feed** 이송 속도로 진행하며, 잠금을 선택적으로 사용할 수 있습니다.
- **Lead-in rule**(리드 인 / 리드 아웃 탭): 리드 인은 **Lead-in feed**로 진행하며, 잠금을 선택적으로 사용할 수 있습니다.
- **Action points:** **Add action point**는 점(X, Y), 길이, 이송 속도 계수, THC 잠금, 선택 사항인 신호 이름(A-Z, 0-9, `_`)을 가진 항목을 추가합니다. 이 점은 자신의 위치에서 가장 가까운 절단 구간에 그 길이만큼 작용합니다. 점은 최대 256개까지 유지되며, **Remove action point**는 점 하나를 삭제합니다.

이 규칙에는 G41/G42가 아니라 컴퓨터에서 계산한 커프 오프셋이 필요합니다. Apply는 이 규칙들을 한 번에 실행 취소할 수 있는 하나의 편집으로 확정합니다.

**높이와 이송 속도.** 판 윗면에서 한 번의 관통 절단을 하며, 깊이 단계는 없습니다. 비워 둔 높이, 이송 속도, 피어싱 지연은 컨트롤러(AutoFS)에 맡깁니다. 값을 지정하는 경우에는 양수여야 합니다("a stated feed must be positive - leave it blank for the controller's"(지정한 이송 속도는 양수여야 합니다. 컨트롤러의 값을 사용하려면 비워 두세요)).

**플라즈마 규칙.** 생성 단계에서는 커프가 부품에 닿게 되는 점화 상태의 이동과, 커프가 결코 닿을 수 없는 가장자리를 모두 거부합니다. 포스트 프로세서 게이트에서 절단 순서와 절단 교차는 거부되고, 커프 교차와 팁업(tip-up)은 경고로 처리되며, 해당 줄에 이름이 표시됩니다:

- "contour C...: move ... would carry the kerf into the part near X... Y... (윤곽: 이 이동은 X... Y... 부근에서 커프를 부품 안으로 들여보내게 됨)
  - refused"(거부됨);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf"(윤곽: 토치가 X... Y... 부근의 부품 가장자리에 커프 거리 이내로 접근하지 못합니다. 커프보다 좁은 슬롯, 노치 또는 키홈은 오프셋이 건너뛰어 절단되지 않습니다. 커프보다 넓게 만들거나 더 좁은 커프를 사용하세요);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed"(절단 순서: 윤곽이 자신을 둘러싼 윤곽보다 나중에 절단됩니다. 외부 윤곽 다음에 구멍을(또는 구멍 다음에 아일랜드를) 절단하면 이미 분리된 부품을 절단하게 됩니다);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut"(절단 교차: 한 윤곽의 절단이 다른 윤곽의 절단과 교차합니다. 커프가 이미 절단된 부품을 관통하여 지나갑니다);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf"(커프 교차: 윤곽이 다른 윤곽의 절단에 커프 거리 이내로 접근합니다. 토치 높이 컨트롤이 열린 커프 속으로 내려갈 수 있습니다).

이 두 경고는 포스트 프로세서 출력을 보류시키지 않습니다. Verify는 각 경고를 `plasma_kerf_crossing` 또는 `plasma_tip_up` 종류의 발견 항목으로, `blocks_post: false`와 함께 나열합니다. 같은 문구가 작업의 경고에도 있습니다. 포스트 프로세서를 실행하기 전에 읽으세요. 검증 결과에 문제가 없다고 해서 플라즈마 경고가 없다는 뜻은 아닙니다.

**일반적인 거부 메시지:** "plasma profile: no contour to cut"(플라즈마 프로파일: 절단할 윤곽 없음); "picked contour ... crosses itself - a cut path cannot cross its own kerf"(선택한 윤곽이 자기 자신과 교차함. 절단 경로는 자신의 커프를 가로지를 수 없음); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around"(선택한 윤곽에 면적이 없음(길이가 영이거나 일직선상에 있는 고리). 둘레를 절단할 대상이 없음); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm"(컨트롤 보정에는 커프 반경 이상의 직선 리드 인이 필요함. 컨트롤은 그 구간에서 오프셋을 형성함); "the clearance plane (...) must stand above the cut plane (...)"(안전 거리 평면은 절단 평면보다 위에 있어야 함); "plasma profile: the plate's bottom (...) stands above its top (...)"(플라즈마 프로파일: 판의 아랫면이 윗면보다 위에 있음).

## Center Punch

<!-- catalog:examples:start -->
**예제 사례**

아직 카탈로그 사례가 없습니다.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![작은 원마다 그 중심에 헤드가 있고, 각 중심에 마크가 하나씩 있으며 큰 원에는 마크가 없는 상면 뷰.](../../../operation-paths.svg#CenterPunch)

Center Punch는 깨끗하게 피어싱하기에는 너무 작은 각 구멍의 중심에 마크를 찍습니다. 나중에 드릴이 이 마크를 따라 가공합니다. 이 작업은 아무것도 절단하지 않습니다.

- **Geometry.** 원을 선택하거나 모델을 사용합니다. 모델 윤곽의 닫힌 원은 각각 후보가 됩니다. **Minimum diameter**와 **Maximum diameter**가 범위를 이룹니다. 지름이 이 범위에 드는 원에는 중심에 마크 하나가 찍힙니다. 다른 원과 다른 윤곽에는 마크가 찍히지 않습니다. 범위에 드는 원이 하나도 없으면 작업은 이름이 명시되어 거부됩니다.
- **Dwell.** 각 마크의 정지 시간으로, 0.001 s부터 60 s까지입니다.
- **Mark with.** **Torch**는 정지 시간 동안 토치를 점화합니다. 포스트 프로세서는 `M200`, `M209 P<dwell>`, `G15`, `G16`, `M205`를 출력하며, 절단 이동은 없습니다. **Marking head**는 기계의 두 번째 헤드를 사용합니다. 그 헤드는 기계 파일에 명시되어 있습니다([기계](../../check-and-post/machines/) 참조). 포스트 프로세서는 토치를 마크 위치에서 헤드의 오프셋을 뺀 위치로 보내고, 헤드의 켜기 코드, `G4 P<dwell>`, 끄기 코드를 출력합니다. 토치는 점화되지 않습니다.

Center Punch는 해당 셋업의 절단 작업보다 앞에 두세요. 프로그램은 트리 순서대로 포스트 프로세서에서 출력됩니다. Plasma Profile 뒤에 있는 Center Punch는 포스트 프로세서 게이트에서 이름이 명시되어 거부됩니다. 절단으로 부품이 이미 분리되었으므로 그 뒤에 마크를 찍는 것은 안전하지 않습니다.

기계 검사는 헤드의 오프셋을 적용하여 각 마크에서 토치가 가는 위치를 판정합니다. 토치가 X 또는 Y 이동 거리를 벗어나게 하는 마크는 이름이 명시되어 거부됩니다. 기계 파일에 명시되지 않은 마킹 헤드도 이름이 명시되어 거부됩니다.

워터젯 및 레이저 셋업에는 아직 이 작업이 없습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
