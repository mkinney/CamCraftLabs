+++
title = "작업"
description = "작업 종류, 설정 탭, 툴패스 생성."
sort_by = "weight"
weight = 3
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

작업은 하나의 가공 단계로, 공구, 절삭할 영역, 절삭 방법으로 이루어집니다. 리본에는 장착된 기계가 실행할 수 있는 작업 그룹이 표시되므로, 밀 문서에는 선삭 작업이 없고 선반 문서에는 3D 밀링이 없습니다. 밀턴(라이브 툴링이 있는 선반)에는 둘 다 표시됩니다.

## 작업 종류

| 그룹 | 작업 |
|---|---|
| 밀링 2D | 페이스(Face), 윤곽(Contour), 포켓(Pocket), 슬롯(Slot), 트로코이드 슬롯(Trochoidal slot), 슬롯 언더컷(Slot Undercut), 트레이스(Trace), 어댑티브(Adaptive), 오프셋(Offset), 각인(Engrave), V-Carve, 모따기(Chamfer), 원형(Circular), 나사(Thread) |
| 밀링 3D | 3D Pocket(포켓), 3D Finish(정삭), 디버링(Deburr) |
| 구멍 가공 | 드릴, 보링, 프로브 |
| 다중 축 | 5-Axis Contour(윤곽), 5-Axis Parallel(평행), Swarf, Adv. Swarf, 로터리 윤곽(Rotary Contour), 로터리 평행(Rotary Parallel), 로터리 오프셋(Rotary Offset), 로터리 플로우(Rotary Flow), 로터리 가이드(Rotary Guided), 다중 축 황삭(Multi-Axis Rough), 5-Axis Flow(플로우), 다중 축 윤곽(Multi-Axis Contour), 다중 축 디버링(Multi-Axis Deburr) |
| 선삭 | 단면 가공(Facing), 프로파일 황삭(Profile Rough), 프로파일 정삭(Profile Finish), 홈 황삭(Groove Rough), 홈 정삭(Groove Finish), 절단(Part), 나사 가공(Threading), 모따기(Chamfer), 테이퍼(Taper), 다중 패스(Multi-Pass), 총형(Form), 보링(Bore) |
| 플라즈마 | 플라즈마 프로파일, 센터 펀치 |
| 와이어 EDM | 와이어 윤곽(Wire Contour) |
| 형조 EDM | 싱커 방전(Sinker Burn), 측면 방전(Side Burn) |
| 워터젯 | 워터젯 프로파일 |
| 레이저 | 레이저 프로파일 |

각 3D 밀링 종류는 [3D 밀링 작업](@/guide/operations/operations-3d.md)에 설정, 기본값, 흔한 거부 사례를 담은 별도의 섹션이 있습니다.

일부 종류에는 여러 전략이 있습니다. 3D 종류에는 레벨별 어댑티브 황삭, 워터라인, 평행, 스캘럽, 방사형, 나선, 모프, 플로우, 펜슬, 급경사/완경사 정삭이 포함됩니다. 드릴에는 스폿, 드릴, 펙 드릴, 심공, 탭, 보링 사이클이 포함되며, **Detect holes**가 모델의 구멍을 자동으로 찾아 줍니다. 틸팅이 가능한 기계에서는 밀링 작업을 기울어진 평면으로 인덱스(3+2)할 수도 있습니다.

각 2D 밀링 및 구멍 가공 종류는 [2D 밀링 작업](@/guide/operations/operations-2d.md)에 설정, 기본값, 흔한 거부 사례를 담은 별도의 섹션이 있습니다.

<a id="the-settings-tabs"></a>

## 설정 탭

작업 페이지는 설정을 탭으로 묶어 보여 줍니다. 각 종류에는 설정 항목이 있는 탭만 표시됩니다. 2D Contour(윤곽)은 예외입니다. 이 페이지는 접이식 그룹으로 된 한 개의 열이며 맨 위에 상태 띠가 있습니다([2D 윤곽](@/guide/operations/operations-2d.md#2d-contour) 참조).

탭은 다음과 같습니다.

- **Geometry:** 공구와 절삭 대상. 뷰포트에서 면, 모서리 또는 루프를 선택한 다음, 해당 종류에 영역이 있는 경우 영역 제한, 오프셋, 연장, 추가 경계나 열린 경계를 설정합니다. **Source**를 Selection으로 설정하면, **Align WCS (3-2-1)** 버튼은 데이텀 선택(평면인 면 하나와 직선 모서리 체인 하나, 그리고 꼭짓점이나 구멍 중 하나)을 받는 종류에만 표시됩니다. 로터리 플로우(Rotary Flow), 로터리 가이드(Rotary Guided), 다중 축 윤곽(Multi-Axis Contour), 와이어 윤곽(Wire Contour), 싱커 방전(Sinker Burn), 싱커 측면 방전(Sinker Side Burn)은 이러한 선택을 받지 않으므로 버튼이 표시되지 않습니다.
- **Heights:** 안전 거리 높이, 후퇴 높이, 상단 및 하단 높이, 그리고 각 높이의 측정 기준.
- **Passes:** 스텝 오버, 절입 깊이, 정삭 여유(Stock to leave), 그리고 해당 종류 고유의 전략 설정.
- **Lead in / Lead out:** (리드 인 / 리드 아웃) 공구가 절삭에 진입하고, 레벨 사이를 이동하고, 절삭에서 빠져나가는 방식과 절삭 사이의 연결.
- **Feeds:** 주축 회전수와 이송 속도.
- **Machine:** 자체 기계 기능을 구동하는 일부 종류에만 있습니다.

페이지에서 편집한 내용은 **Apply** 또는 {{ <icon name="act-generate" /> }} **Generate**를 클릭할 때까지 보류 상태입니다. **Close**를 클릭하거나 다른 페이지로 이동해도 편집 내용이 적용되며, 페이지의 더 보기 메뉴에 있는 **Discard edits**는 편집 내용을 버립니다. 적용한 편집은 Ctrl+Z(macOS에서는 Cmd+Z)로 실행 취소할 수 있습니다.

각 선삭 종류는 [선삭 작업](@/guide/operations/operations-turning.md)에 설정, 기본값, 흔한 거부 사례를 담은 별도의 섹션이 있습니다.

## 클릭으로 선택되는 대상

**Pick** 버튼은 대기 상태에서 옅은 선택 색조를 띱니다. 활성화된 버튼은 진한 선택 색상과 윤곽선을 사용합니다. 이는 현재 선택을 받는 대상을 표시합니다. 뷰포트에서 선택한 면, 모서리 또는 코너에 마우스를 올리면 Geometry 탭의 해당 행이 강조 표시됩니다.

뷰포트에서 선택을 받는 모든 페이지(작업 형상, 경계, 셋업 정렬, 고정구 메이트, 공작물 원점)는 같은 규칙을 따릅니다.

- **면은 면 전체입니다.** 평평한 면이나 매끄러운 곡면 벽의 어느 곳을 클릭해도 전체가 선택되며, 모델을 그리는 데 쓰인 삼각형 하나가 선택되는 일은 없습니다.
- **한 번 클릭하면 면 하나가, 더블 클릭하면 접선으로 이어진 면들이 선택됩니다.** 일반 클릭은 커서 아래의 면 하나를 선택합니다. 더블 클릭은 그 면에서 꺾임 없이 이어지는 면들(필렛과 그 필렛이 이어 주는 벽)을 추가하며, 첫 번째 클릭과 같은 실행 취소 단계에 포함됩니다. Face 모드 힌트에도 "Click: one face · Double-click: tangent faces"(클릭: 면 하나 · 더블 클릭: 접선 면)라고 나옵니다. 상자 선택은 평면이든 곡면이든 면마다 항목 하나를 선택합니다. **Do not touch**도 같은 규칙을 따릅니다. 클릭하면 면 하나가 보호되고, 더블 클릭하면 접선으로 이어진 띠 전체가 보호됩니다.
- **모서리는 실제 모델 모서리입니다:** 두 면이 꺾이며 만나는 곳 또는 시트의 열린 경계입니다. 면 내부나 매끄러운 벽 둘레에 있는 삼각형 사이의 선은 절대 선택할 수 없습니다.
- **점은 코너입니다.** 즉 모델 모서리들이 만나는 곳 또는 열린 모서리의 끝입니다. 면 내부나 둥근 모서리 중간에 있는 정점은 점이 아닙니다.
- **보이는 것만 선택됩니다.** 클릭하면 앞쪽에 있는 표면이 선택되며, 모서리나 코너는 그 위치에서 보일 때만 선택됩니다. 부품 뒤에 있는 것은 부품을 관통해 선택되지 않습니다. 뷰를 돌려 해당 위치가 보이게 하십시오.
- **페이지가 요구하는 것만 선택됩니다.** 피처 근처에서는 코너가 모서리보다, 모서리가 면보다 우선하지만, 페이지가 받는 종류 안에서만 그렇습니다. 평면은 면으로 선택하므로 모서리에 스냅되는 일이 없습니다.

Edge 모드에서는 커서 아래에 모서리가 없으면 모서리들 사이의 면을 선택합니다. Alt+클릭(macOS에서는 Option+클릭)은 전체 체인 대신 모서리 세그먼트 하나를 선택합니다. AI 에이전트가 MCP를 통해 피처 ID로 선택할 때도 같은 규칙이 적용됩니다. 클릭으로는 선택할 수 없었을 ID는 해당 ID를 명시하여 거부됩니다.

## 순서

작업은 브라우저에 나열된 순서대로 포스트 프로세서를 거쳐 출력됩니다. 어떤 순서를 선택해야 하는지와 그 이유는 [작업 순서](@/guide/check-and-post/order-of-operations.md)에서 설명합니다.

## 절삭 레시피

절삭 레시피는 절삭 결과가 좋았던 작업의 설정을 보관하여 다른 형상에 다시 사용할 수 있게 합니다. 레시피에는 작업의 종류, 공구, 모든 매개변수(깊이, 절입 깊이, 이송 속도, 탭, 리드, 램프)와 적용 중인 공작물 재질이 담깁니다. 레시피는 문서가 아니라 사용자의 레시피 라이브러리에 보관됩니다.

- **저장:** 브라우저에서 작업을 마우스 오른쪽 버튼으로 클릭하고 **Save as Cut Recipe**를 선택합니다. **Recipe name**을 입력하고 **Save**를 클릭합니다. 라이브러리에 이미 있는 이름이면 해당 레시피를 교체하기 전에 확인을 요청합니다.
- **적용:** **Operations** 행을 마우스 오른쪽 버튼으로 클릭하고 **Apply Cut Recipe…** 항목을 선택합니다. 레시피를 고른 다음, 목록을 열기 전에 선택한 모델 또는 형상에 작업을 추가하려면 **Apply to Current Pick**을 클릭하고, 그렇지 않으면 **Apply to Stock**을 클릭합니다. 새 작업은 하나의 실행 취소 단계이며, 사용자가 생성하기 전에는 생성되지 않습니다.

레시피의 공구가 더 이상 문서에 없거나 레시피의 재질이 적용 중인 재질과 다르면, 해당 레시피의 이름을 명시하여 거부됩니다. 새 작업에 대한 모든 검사도 똑같이 적용됩니다. MCP에서는 `save_cut_recipe`, `list_cut_recipes`, `apply_cut_recipe`가 같은 일을 합니다. 열려 있는 창에서는 에이전트의 `save_cut_recipe`, `rename_cut_recipe` 또는 `delete_cut_recipe`가 사용자가 파일 쓰기를 허용할 때까지 대기합니다.

이 레시피는 [Machines](@/guide/check-and-post/machines.md) 페이지에 있는 워터젯 또는 레이저 공구의 절단 데이터(재질 및 두께별)와는 다른 것입니다.

<a id="generating"></a>

## 생성

{{ <icon name="act-generate" /> }} **Generate**는 툴패스를 계산하고 검사합니다. 작업은 다음 세 가지 상태 중 하나일 수 있습니다(브라우저 아이콘으로 표시됨).

- {{ <icon name="badge-never" /> }} **Never generated:** 한 번도 생성된 적이 없습니다.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** 작업이 의존하는 항목(모델, 소재, 공구, 공작물 좌표계 오프셋 또는 작업 자체의 설정)이 생성 이후에 변경되었습니다. 다시 생성하십시오.
- {{ <icon name="badge-ok" /> }} **Up to date:** 캐시된 툴패스가 입력과 일치합니다.

데스크톱 앱에서는 툴패스가 백그라운드에서 생성됩니다. 생성 중에는 뷰포트 상단 중앙의 카드에 **생성**과 함께 작업 이름, 다른 작업이 차례를 기다릴 때는 "(2 of 5)", 실행된 시간(초), 진행 막대, **Cancel generation** 버튼이 표시됩니다. 툴패스가 완성되거나, 생성이 거부되거나(이유는 **Issues** 카드에 남음), 사용자가 취소하면 카드가 사라집니다. Cancel은 이전 툴패스를 유지하고 대기 중인 작업을 버립니다.

그동안에도 창은 계속 사용할 수 있습니다. 뷰를 돌리고, 선택하고, 편집할 수 있습니다. 작업이 생성되는 동안 그 작업을 편집, 실행 취소 또는 삭제하면 결과는 폐기되고 다시 생성하라는 메시지가 표시되므로, 이전 결과가 더 새로운 설정을 덮어쓰는 일은 없습니다. **Regenerate all stale**은 같은 백그라운드 워커와 진행 카드를 사용합니다. 일괄 생성 결과는 실행 취소할 수 있는 한 단계로 반영됩니다. **Cancel generation**은 이전 툴패스를 교체하지 않고 일괄 생성을 중지합니다. 그동안 시작한 개별 Generate는 일괄 생성이 끝날 때까지 대기합니다.

CamCraft가 작업 {{ <icon name="badge-warning" /> }}의 일부에 대해 안전한 경로를 계산할 수 없으면, 부분적이거나 추측한 경로를 내놓지 않습니다. 문제가 있는 설정이나 형상을 알려 주는 메시지와 함께 생성이 중지됩니다. 검사에서 안전하지 않다고 표시한 이동은 뷰포트에 마킹되며, 위치를 알려 주는 메시지는 클릭하면 해당 위치를 화면에 맞춰 보여 줍니다.

### Failed 상태, 진행률 및 Cancel

생성이 거부되면 네 번째 상태인 **Failed**가 됩니다. 작업은 이유와 위치를 저장하고, 작업 상태를 표시하는 곳에 이유를 표시하며, 포스트 프로세서로 절대 출력되지 않습니다. 이 상태를 해제하는 방법은 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

처리가 실행되는 동안 작업 페이지와 진행 카드에 진행 정도가 표시됩니다. 3D 작업은 백분율을 표시하며, 단계만 셀 때는 "step 7"을 표시합니다. 2D 작업은 백분율을 표시하지 않습니다. 뷰 상단의 카드에는 작업, 실행된 시간(초), 빈 막대가 표시되고, 작업 페이지의 상태 줄에는 "Generating"만 표시됩니다. 생성기가 전체 분량을 알 때만 막대가 채워지고 백분율이 표시됩니다. 백분율은 절대 뒤로 가지 않으며, 툴패스가 완성될 때만 100 %가 됩니다.

오버레이의 **Cancel generation**은 워커를 다음 검사 지점에서 중지합니다. 취소된 처리는 툴패스도 이력 항목도 기록하지 않으므로, 한 번도 생성되지 않은 작업은 그 상태로 남고, 이전 툴패스는 최신 또는 오래됨 상태를 그대로 유지합니다. Cancel은 대기열에서 기다리는 처리와 Regenerate All 실행 회차도 지웁니다. 2D 생성기는 두 번의 검사 지점에서만 중지됩니다. 두 번째 검사 이후에 취소하면 결과는 버려지지만, 계산은 백그라운드에서 끝까지 진행될 수 있습니다. 실패한 작업을 포함하여 작업의 미해결 문제는 [Issues 카드](@/guide/getting-started/first-run.md)에도 표시됩니다.

<a id="checking"></a>

## 확인

- {{ <icon name="act-show-paths" /> }} **Paths**(숨김 상태일 때는 {{ <icon name="act-hide-paths" /> }})는 캐시된 모든 툴패스를 한 번에 표시합니다.
- {{ <icon name="act-simulate" /> }} **Simulate**는 소재를 대상으로 프로그램을 재생합니다. 뷰 하단의 재생 카드에는 뒤로, 재생 또는 일시 정지, 앞으로 버튼, 작업마다 이름이 붙은 구간이 하나씩 있는 타임라인, 시간, 속도, 그리고 시뮬레이션을 종료하는 **Stop**이 있습니다. 타임라인을 클릭하거나 드래그하면 재생 헤드가 이동하고, 작업 이름을 클릭하면 해당 작업의 시작 지점으로 갑니다. 타임라인에서 작업의 구간 위에 마우스를 올려 두면 이름, 시간, 시작과 끝을 읽을 수 있습니다. 모든 작업 시간의 합이 총 시간입니다. 타임라인은 공구 교환, 일시 정지, 셋업 변경을 계산에 넣지 않습니다. 이 값은 시뮬레이션 시간입니다. 기계의 속도를 사용하며, 작업으로 가는 급속 이송은 해당 작업에 포함됩니다. 공구 목록, 작업 페이지, 셋업 시트, MCP의 예상 시간과는 다릅니다. 이 예상 시간은 각 작업 자체의 경로를 100 mm/s의 급속 이송으로 계산하고 공구 교환마다 20 s를 더합니다. 창 높이가 카드를 표시하기에 부족하면 Pause와 Stop은 뷰 오른쪽 아래의 작은 띠에 남습니다. **Next op**(Page Down)와 **Previous op**(Page Up)는 이전 작업들이 남긴 소재 상태로, 작업 시작 지점에서 재생을 일시 정지합니다. 판독 표시에는 작업과 절삭하는 공구가 T 번호와 함께 표시됩니다. 타임라인의 가는 표시는 각 공구 교환을 나타내며, 각 구간의 팁에는 해당 작업의 T 번호가 표시됩니다. 창 높이가 재생 컨트롤을 표시하기에 부족하면 뷰 오른쪽 아래의 작은 띠에 **Pause**(또는 **Play**)와 **Stop**이 남으므로 언제든지 재생을 중지할 수 있습니다.
- {{ <icon name="tree-stock" /> }} **Deviate**는 가공된 소재를 모델과 비교하여, 재료가 남은 곳이나 프로그램이 부품을 파고들어 절삭한 곳을 색으로 표시합니다. **Frame rest**와 **Frame gouge**는 각각 가장 심한 지점으로 뷰를 이동합니다.

다중 축 작업 종류, Probe, Plasma Profile, Waterjet Profile, Laser Profile, EDM 작업 종류(Wire Contour, Sinker Burn, Sinker Side Burn)는 각각 설정, 기본값, 흔한 거부 사례를 담은 별도의 참조 문서가 있습니다: [다중 축 작업](@/guide/multi-axis/operations-multiaxis.md), [프로브 측정](@/guide/operations/operations-probing.md), [플라즈마 절단](@/guide/operations/operations-plasma.md), [워터젯 절단](@/guide/operations/operations-waterjet.md), [레이저 절단](@/guide/operations/operations-laser.md), [와이어 및 형조 방전 가공](@/guide/operations/operations-edm.md).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ko&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
