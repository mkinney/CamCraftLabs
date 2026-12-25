+++
title = "거부 메시지 읽기"
description = "CamCraft가 거부한 이유와 해결 방법입니다."
weight = 3
aliases = ["guide/refusals/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/refusals.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/refusals.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

CamCraft는 추측하지 않고 거부합니다. 거부는 비정상 종료가 아닙니다. 문서는 변경되지 않으며 안전하지 않은 내용은 아무것도 기록되지 않았습니다. 모든 거부는 무엇이 잘못되었는지 알려 주며, 대개 어떻게 해야 하는지도 알려 줍니다.

## 거부가 표시되는 위치

- **거부된 포스트 프로세서 출력**은 이유가 표시된 **Post refused** 창을 엽니다. 이 창은 파일에 아무것도 기록되지 않았으며, 그 위치에 이미 있던 프로그램은 변경되지 않았다고 알려 줍니다. 상태 줄에도 같은 내용("nothing was written"(아무것도 기록되지 않음))이 표시되며, MCP `post` 오류와 스크립트의 포스트 프로세서 오류도 마찬가지입니다. 이 오류들은 대상을 명시합니다: "nothing was written; a file already at ... is unchanged"(아무것도 기록되지 않았으며, 해당 위치에 이미 있는 파일은 변경되지 않음), 또는 프로그램 폴더의 경우 "nothing was written to ..."(...에 아무것도 기록되지 않음). 창은 보이는 3D 뷰의 중앙 위에 열립니다. 같은 작업에 대한 동등한 발견 사항은 이동 범위와 개수와 함께 한 행을 공유하며, 뒷받침되는 원인(예: 절삭 깊이보다 짧은 날 길이)과 해결 방법 하나가 발견 사항 위에 표시됩니다. **Details**는 전체 게이트 진단 내용을 복사할 수 있도록 보관합니다. 창은 닫거나, 포스트 프로세서 출력에 성공하거나, 다른 문서를 열 때까지 유지됩니다. 창이 열려 있는 동안 문서를 편집하면 그 후 문서가 변경되었다고 알려 주므로, 다시 포스트 프로세서로 출력하여 확인하십시오.
- **거부된 변경**(편집, 새 셋업, 소재 변경)은 편집한 페이지나 상태 줄에 이유를 표시하며, 변경은 적용되지 않습니다.
- **거부된 생성**은 작업 페이지에 이유를 표시합니다. 이유에 부품의 위치가 언급되면 밑줄이 표시됩니다. 클릭하면 뷰포트에서 그 지점을 화면에 맞춰 보여 줍니다.
- **회색으로 비활성화된 버튼**은 사용할 수 없는 이유를 도구 설명에 표시합니다.

<a id="common-post-refusals"></a>

## 일반적인 포스트 프로세서 거부

| 메시지 내용 | 의미 | 조치 방법 |
|---|---|---|
| `<operation>: no toolpath yet - generate it first` | 작업이 한 번도 생성되지 않았습니다. | 작업을 선택하고 **Generate**를 클릭합니다. |
| `<operation>: inputs moved since generation - regenerate before posting` | 생성한 후에 모델, 소재, 공구, 공작물 좌표계 오프셋 또는 작업 설정이 변경되었습니다. | 다시 생성합니다. |
| `post blocked - <operation>: <n> warning(s): ...` | 작업 자체의 검사에서 안전하지 않은 부분이 발견되었습니다. | 경고를 읽으십시오. 표시된 이동은 뷰포트에 표시됩니다. 경고에 명시된 설정이나 형상을 수정하십시오. |
| `gouge: program cuts below the model ...` | 전체 프로그램을 시뮬레이션한 결과 부품에서 재료가 제거된 것이 발견되었습니다. | **Simulate**와 **Deviate**를 사용하여 위치를 찾은 다음, 그곳을 절삭하는 작업을 수정합니다. |
| `... - fix the tool before posting` | 작업의 공구가 없거나 해당 종류의 작업을 절삭할 수 없습니다. | 작업의 Geometry 탭에서 적합한 공구를 선택합니다. |
| `... violates 'Do not touch' ...` | 생성되었거나 수정된 툴패스가 날부, 섕크 또는 홀더를 보호된 면이나 모서리에 지정된 안전 거리보다 가깝게 접근시킵니다. | 안전 거리 공간, 후퇴 높이 또는 가공 경계를 늘리고 다시 생성합니다. 안전 거리가 확보될 때까지 포스트 프로세서가 NC 출력을 차단합니다. |
| `<operation>: its last generation failed (...) - fix the cause and generate it again` | 작업의 마지막 생성이 거부되었으며, 작업에 그 실패가 저장됩니다. 이전 툴패스는 참조용으로만 유지됩니다. | 이유에 명시된 원인을 해결하고 다시 생성합니다. |

기계 한계 거부는 해당 축 또는 설정과, 장착된 기계에 명시된 한계를 알려 줍니다. 프로그램이 실제로 기계의 범위를 벗어났거나(공작물 좌표계 오프셋이나 부품을 옮기거나 다른 기계를 선택하십시오), 기계 파일의 수치가 잘못된 것입니다(기계 설명서와 대조하여 확인하십시오).

이 표에 없는 메시지는 [문제 해결](@/guide/reference/troubleshooting.md) 페이지에서 화면에 보이는 증상으로 찾아보십시오.

## 실패한 작업

생성이 거부되면 CamCraft는 작업에 실패를 저장합니다. 저장되는 것은 이유, 이유에 위치가 언급된 경우 부품의 해당 지점, 그리고 읽어 들인 입력값입니다. 그러면 작업 상태를 표시하는 모든 위치, 즉 속성 밴드와 필, 브라우저 행과 필("1 failed"(실패)), Issues 카드에 작업이 **Failed**로 표시됩니다. 이유는 Issues 카드의 실패 행에 **Regenerate** 버튼과 함께 한 번만 표시됩니다. 생성에 실패하면 카드가 해당 행에서 열립니다. 속성 밴드에는 해당 행으로 가는 링크와 함께 "See Issues"(Issues 참조)가 표시되며, 브라우저 행의 빨간색 "failed"(실패) 글자를 눌러도 카드가 열립니다. 상태 표시줄은 이유를 반복해서 표시하지 않습니다. 실패는 프로젝트와 함께 저장되며, 거부된 생성을 실행 취소하거나 다시 실행하면 한 단계로 실패가 다시 나타나거나 제거됩니다.

- **이전 툴패스는 참조용으로 남습니다.** 밴드에는 "N moves from an earlier run, not current"(이전 실행의 이동 N개, 최신 아님)가 표시됩니다. 이 툴패스는 절대 포스트 프로세서로 출력되지 않습니다. 포스트 프로세서는 실패한 작업을 그 이유를 들어 거부합니다.
- **입력값을 편집하면 실패가 해제됩니다.** 그러면 작업은 오래됨 또는 생성된 적 없음으로 표시됩니다. 그 편집을 실행 취소하면 실패가 다시 나타납니다.
- **생성에 성공하면 실패가 제거됩니다.** 이를 실행 취소하면 실패가 다시 나타납니다.
- **프로그램의 앞선 부분에 관한 거부**(이전 작업 잔삭 모드)는 앞선 작업이 수정되면 해제됩니다.
- **입력값이 없으면 기록하지 않습니다.** 소재나 소스가 없어지면 아무것도 저장되지 않습니다. 거부가 표시되고, 툴패스는 오래됨으로 표시되며, 포스트 프로세서가 이를 거부합니다.
- **이전 버전 프로그램.** 실패가 포함된 파일은 이전 버전에서도 열립니다. 이전 버전은 툴패스를 오래됨으로 읽고 포스트 프로세서 출력을 거부합니다.

스크립트와 MCP는 실패한 작업에 대해 `"status": "failed"`와, 메시지와 지점이 담긴 `failure` 필드를 보고합니다.

## 형상과 생성

표에는 각 메시지를 식별하는 부분이 인용되어 있습니다. 전체 메시지에는 작업, 치수 또는 선택한 형상도 표시됩니다.

잘못된 수치 때문에 거부된 작업은 해당 필드와 그 규칙을 알려 줍니다. 예: "stepdown must be greater than 0 (got -3)"(절입 깊이는 영보다 커야 함). 명시된 필드를 수정하십시오.

| 메시지 내용 | 의미 | 조치 방법 |
|---|---|---|
| `the open area is too narrow for the ... tool and ... stock to leave at every level` | 3D Pocket(포켓)에서 공구 안전 거리와 여유량을 적용하면 커터 중심이 들어갈 공간이 없습니다. | 더 작은 공구를 사용하거나, 여유량을 검토하거나, 더 넓은 가공 가능 영역을 선택합니다. |
| `rest Adaptive cannot hold the optimal load at (X, Y), Z...: the lightest step still loads the tool to ...% of its diameter against ...%` | 잔삭 Adaptive 패스가 이 공구로 가공하기에는 너무 날카로운 코너나 너무 좁은 틈을 만납니다. 가장 작은 스텝에서도 공구 부하가 최적 부하를 초과합니다. | 부품에 더 큰 코너 반경을 적용하거나, 잔삭 패스에 **Waterline** 또는 **Offset rings**를 선택합니다. 더 작은 공구는 해결 방법으로 제시되지 않습니다. 작은 공구라고 항상 지나갈 수 있는 것은 아니기 때문입니다. |
| `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.` | 남기는 부품 재료 주위에서 소재를 소스로 하는 2D Pocket(포켓), 2D Adaptive 또는 2D Offset(오프셋)에 커터가 들어갈 공간이 없습니다. 직사각형 소재-부품 밴드에서는 메시지에 `minimum side width`도 표시되지만, 곡선형, 오목형 또는 여러 아일랜드가 있는 밴드에서는 그 폭이 생략됩니다. 모든 길이는 문서 단위를 사용합니다. | 더 작은 공구나 더 넓은 소재 여유폭을 사용하거나, **2D Contour**로 바깥쪽을 절삭합니다. 같은 작업의 다른 포켓을 아직 절삭할 수 있는 경우에는 생성이 성공하며, 대신 도달하지 못한 각 밴드가 노트에 나열됩니다. |
| `the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`(또는 `no tool fits - make the stock to leave smaller`) | 슬롯 편집이나 공구 변경으로 인해 공구가 `width - 2 * stock_to_leave`보다 넓어집니다. | 명시된 폭 이하의 공구를 선택하거나, 슬롯을 넓히거나, **Stock to leave**를 줄입니다. |
| `stock-source chamfer breaks into a part; chamfer with the part as source` | 소재에 대한 모따기 절삭이 남기는 부품을 가로지릅니다. | 부품을 모따기 소스로 설정하고 다시 생성합니다. |
| `the entry ramp angle must be 0 (one chord) or between 0 and 90 degrees` | 진입 각도가 허용 범위를 벗어났습니다. | 90도 미만의 유한한 진입 각도를 사용합니다. 영을 입력하면 현 하나를 요청합니다. |
| `the ramp angle must be between 0 and 90 degrees` | 링크 램프에는 90도보다 반드시 작은 양의 각도가 필요합니다. | 링크 각도를 수정합니다. 진입 설정과 링크 설정은 별개입니다. |
| 경계 체인이 서로 닿거나 교차함 | 선택한 모서리가 그 사이의 영역을 모호함 없이 정의하지 못합니다. | 서로 닿거나 교차하지 않는 별개의 경계 두 개를 선택합니다. |
| 열린 윤곽에 명확한 빈 공간 쪽이 없음 | 부품만으로는 열린 구간의 어느 쪽이 재료 바깥쪽인지 판정할 수 없습니다. | 선택한 모서리나 소스를 수정합니다. 구간 방향을 반대로 하면 안전해진다고 가정하지 마십시오. |
| 소재 모서리 윤곽에서 가공 측을 결정할 수 없음 | Inside/Outside는 구간 옆에 소재가 있어야 합니다. Auto는 모든 절삭 레벨에서 부품이 일관되게 한쪽에 있어야 합니다. | 소스와 Side를 확인합니다. 소재 구간은 공구 반경에 여유량을 더한 만큼 오프셋되며, 중심선 위를 절삭하지 않습니다. |
| 3D Pocket(포켓)이 Bottom Z에서 섕크 또는 홀더를 지목함 | 공구의 더 넓은 구간이 요청한 깊이에서 재료에 닿습니다. 접촉하는 경우도 거부됩니다. | **Bottom of Part Z**를 올리거나 도달 길이가 더 긴 공구를 사용합니다. 이 보수적인 검사는 측면 여유 공간이나 이전 절삭을 고려하지 않습니다. |
| 보링에 4,096개가 넘는 링이 필요함 | 구멍과 공구의 조합이 제한된 링 계획을 초과합니다. | 구멍 치수를 확인하고 적합한 더 큰 커터를 사용합니다. |
| `the ... mm hole at (...) is too wide for one helix with a ... mm cutter` | 헬리컬 보링 구멍이 헬리컬 하나로 중심까지 제거할 수 있는 폭, 즉 플랫 엔드밀의 경우 공구 지름의 두 배보다 넓습니다. 이대로 가공하면 코어가 바닥면에 남거나, 관통 구멍에서는 떨어져 나오게 됩니다. | Rings 전략 또는 더 큰 공구를 사용합니다. |
| `the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg` | 헬리컬 보링 구멍이 공구보다 약간만 넓어서, 헬리컬의 한 회전이 짧고 헬리컬이 거의 플런지처럼 하강합니다. | 절입 깊이(헬리컬 피치)를 메시지에 제시된 값으로 설정하거나, Rings 전략을 사용합니다. |
| `Side Auto cannot tell which side of the picked ring holds the material at Z ...` | Auto가 링 자체의 레벨에서 부품을 읽었는데 두 레벨의 결과가 일치하지 않거나, 재료가 양쪽에 있습니다. | **Side**를 직접 Inside 또는 Outside로 설정합니다. |
| `the picked ring at (x, y) meets its wall at no level below the part top Z ...` | 선택한 윤곽 링의 지정된 쪽이 모든 레벨에서 부품 안에 있으므로, 커터는 맨 위에서 에어컷만 하게 됩니다. | 링이 구멍의 경계이면 Side를 Inside로 설정하고, 그렇지 않으면 공구 영역 제한(containment)을 확인합니다. |
| `bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post` | Heidenhain, Grbl, TinyG 또는 Carvera에서 **Bore** 사이클을 사용하는 드릴입니다. 이들은 후퇴 전에 스핀들을 정지할 수 없습니다. | 다른 포스트 프로세서나 다른 사이클을 사용합니다. 일반 드릴 가공은 여전히 포스트 프로세서로 출력됩니다. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | 선택한 포스트 프로세서는 왼나사 태핑 사이클을 출력하지 않습니다. Haas 포스트 프로세서만 출력합니다(M04 상태의 G74). | Haas 포스트 프로세서를 사용하거나 오른나사 탭을 사용하십시오. |
| `operation <operation>: is a chip-break tap (a rigid tap with a peck), but this post script does not declare tapChipBreak ...` | 선택한 포스트 프로세서는 펙 드릴 동작 사이에 탭을 빼내는 태핑 사이클을 출력하지 않습니다. Fanuc 포스트 프로세서만 출력합니다(`M29 S` 다음의 `G84`에 `Q`). | Fanuc 포스트 프로세서를 **Rigid tap M29 before G84** 옵션을 켠 상태로 사용하거나, **Cycle**을 Tap (rigid)로 설정하십시오. |
| `canned cycle G84 (tap) with a chip-break peck ... - refused: Q on G84 is a peck only in rigid mode ...` | Fanuc 포스트 프로세서의 **Rigid tap M29 before G84** 옵션이 꺼져 있어 프로그램에 리지드 모드가 지정되지 않습니다. | 옵션을 켜거나 **Cycle**을 Tap (rigid)로 설정하십시오. |
| `chip-break tap at (x, y): state the peck depth ...` | **Tap (rigid, chip break)** 사이클(칩 절단)을 사용하는 드릴 작업에서 **Peck depth**가 Auto로 되어 있습니다. 탭에는 Auto 펙 드릴이 없습니다. | 펙 드릴 깊이를 입력하십시오. |
| `C rotary ... not along Z` | 기계 파일의 C축이 Z에서 기울어져 있거나, 축이 유한한 벡터가 아닙니다. | 기계 파일을 수정하십시오. -Z 축은 허용됩니다. |
| STEP 곡선 분할이 거부됨 | 모서리 또는 스윕 생성선이 불연속이거나, 유한하지 않거나, 계산 한도를 초과합니다. | STEP 형상을 복구하거나 다시 내보내십시오. 거부 메시지에 해당 모서리나 면이 표시됩니다. 불연속을 숨기려고 공차를 늘리지 마십시오. |
| `model '...' was imported incomplete` | STEP의 닫힌 쉘이 메시에서는 열린 상태가 되므로, 누락된 벽 때문에 신뢰할 수 있는 과절삭 검사를 할 수 없습니다. 이 모델의 모든 작업은 포스트 프로세서에서 거부됩니다. | 정상적인 모델을 다시 내보내거나 STL을 가져오십시오. 패싯 한도를 늘리는 것으로는 누락된 벽을 복구할 수 없습니다. |
| `mesh may have nested or overlapping shells` | 안쪽을 향하는 메시 쉘은 캐비티를 나타낼 수 있으므로 자동 방향 지정이 모호합니다. | 서로 겹치지 않는 분리된 솔리드로 다시 내보내십시오. 안쪽을 향하는 고립된 닫힌 STL 및 OBJ 솔리드는 가져올 때 수정되며 알림이 표시됩니다. |
| `'Do not touch' item ... is also in the operation's machining selection` | 같은 면, 패치 또는 모서리 체인이 절삭 선택과 **Do not touch** 양쪽에 모두 지정되었습니다. | 충돌하는 항목을 한쪽 목록에서 제거하십시오. |
| `the opening traverse from the tool-change position runs at Z ... over an unknown X/Y and can pass within ... mm of 'Do not touch' ... (top Z ...): raise the clearance height to at least Z ...` | 프로그램의 첫 이동은 X와 Y를 알 수 없는 공구 교환 위치에서 출발하여 작업의 시작 높이에서 이루어집니다. 보호 항목의 상단에 안전 거리를 더한 높이가 그보다 높으므로, 급속 이송이 항목에 너무 가깝게 지나갈 수 있습니다. 포스트 프로세서는 출력을 거부하며, 툴패스와 G-code는 절대 이동되지 않습니다. 기울였거나 자세를 지정한 셋업에서는 이송이 해당 항목보다 얼마나 아래로 지나가는지 메시지에 표시됩니다. | 작업의 안전 거리 높이를 메시지에 표시된 Z까지(또는 표시된 양만큼) 높이십시오. |
| `cannot cut clear of protected 'Do not touch' ...: no safe cutting room remains` | 보호 면이나 모서리 주위에서 공구 전체의 진입 금지 볼륨을 빼면 가공할 공간이 남지 않습니다. | **Clearance**를 줄이거나, 더 작은 공구/공구 홀더를 선택하거나, 보호 영역을 줄이십시오. |
| `cannot face down to Cut Z <z> clear of protected 'Do not touch' <items>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> ...` | 보호 항목 때문에 하나 이상의 아래쪽 레벨에 안전한 단면 가공 공간이 남지 않아, 페이스 작업이 **Cut Z**에 도달할 수 없습니다. | **Cut Z**를 보고된 깊이로 설정하거나, **Clearance**를 줄이거나, 보호 항목을 제거하십시오. |
| `control or wear compensation does not ride a Ramp or Helix entry or level transition - its descent runs on the lead-in and the ring before G41/G42 engages ...` | **In control (G41/G42)** 또는 **Wear (G41/G42)** 보정에서는 램프 또는 헬리컬이 G41/G42가 적용되기 전에 하강하므로, 공구 반경 또는 마모 레지스터가 적용되지 않아 벽을 절삭할 수 있습니다. | **Plunge** 또는 **Arc** 진입 및 레벨 전환을 선택하거나, **In computer** 보정으로 전환하십시오. |
| `... - the 'Do not touch' keep-out of ... takes part of the region` | 2D Adaptive에서 보호 항목을 피하고 남은 영역이 해당 방식에는 너무 좁습니다(Trochoidal의 경우: 레인을 위한 단일 채널이 없음). | **Method = Spiral**(나선)을 사용하거나, **Clearance**(안전 거리)를 줄이거나, 보호 영역을 줄이십시오. |
| `Rotary Guided: every pass comes within the ... mm clearance of 'Do not touch' ... - nothing is left to cut` (Rotary Parallel도 해당) | 로터리 정삭의 모든 패스가 보호 항목에 안전 거리보다 가깝게 접근하므로, 절삭할 것이 남지 않습니다. | **Clearance**를 줄이거나, 보호 항목을 제거하거나, 더 작은 공구를 사용하십시오. |
| `Rotary Guided: a link between passes comes within the ... mm clearance of 'Do not touch' ... - raise the retract (and clearance) radius` (Rotary Parallel도 해당) | 패스는 보호 항목 앞에서 멈췄지만, 공구를 그 위로 넘기는 연결 이동(Lift 또는 반경 방향 재연결)이 항목에 너무 가깝게 지나갑니다. | 연결 이동이 항목 위로 지나가도록 **Retract**(및 **Clearance**) 반경을 늘리거나, "Do not touch"의 **Clearance**를 줄이십시오. |
| `the bore '<port>' of the sleeve '<sleeve>' does not run along the sleeve's axis` | 선삭 공구 어셈블리가 VDI 슬리브에서 시작하는데, 슬리브의 구멍 좌표계가 슬리브 자체의 +Z 방향이 아닙니다(슬리브를 가로지르거나 뒤쪽을 향함). 이 경우 보링 바의 선반 스테이션을 알 수 없습니다. | 슬리브의 구멍 좌표계가 슬리브의 축을 따르도록 수정하십시오. 다른 선반 스테이션은 아직 사용할 수 없습니다. |
| `'<component>' has no lathe body, but another component of the stack has one` | 선삭 공구 어셈블리에서 한 구성 요소에는 선반 바디가 있고 다른 구성 요소(인서트 제외)에는 없습니다. 안전 거리는 모든 바디를 함께 놓고 판단하므로, 바디가 없는 구성 요소는 검사되지 않습니다. | 표시된 구성 요소에 선반 바디를 지정하거나, 스택의 모든 구성 요소에서 선반 바디를 제거하십시오. |
| `'<bar>' in the bore '<port>' of '<holder>' has no seat: ...` | 선삭 공구 어셈블리에서 원형 또는 Weldon 구멍에 들어간 바(또는 어댑터)의 구멍 내 위치를 알 수 없습니다. 이 구멍은 VDI 슬리브, 슬리브 안의 어댑터 또는 원형 섕크 어댑터에 있을 수 있습니다. 구멍이 있는 구성 요소에 구멍 스톱이 지정되지 않았고 바에 돌출 길이가 지정되지 않았거나, 바가 너무 깊이 들어가 절삭점이 구멍 안에 있습니다. 안착 위치가 없으면 바가 구멍에서 완전히 빠져나온 상태로 모델링되어 슬리브나 어댑터가 공구 끝에서 너무 멀어집니다. | 표시된 구멍의 구멍 스톱(바가 안착하는 깊이)이나 바의 돌출 길이를 지정하거나, 깊이를 수정하십시오. |
| `the overhang <n> mm of '<bar>' in the bore '<port>' of '<holder>' is refused: ...` | 선삭 공구 어셈블리에서 원형 또는 Weldon 구멍에 들어간 바(또는 어댑터)에 돌출 길이, 즉 구멍의 선단 면에서 절삭점까지의 거리가 지정되어 있습니다. 돌출 길이가 0 mm 이하이거나, 너무 길어 섕크의 어느 부분도 구멍 안에 남지 않거나, 너무 짧아 섕크가 구멍 스톱을 지나치게 됩니다. | 돌출 길이를 수정하십시오. 0 mm보다 크고, 바의 섕크 끝에서 절삭점까지의 거리보다 짧으며, 바가 구멍 스톱에 닿은 상태의 길이보다 짧지 않아야 합니다. |
| `'<bar>' does not run along the axis of '<root>'` | 선삭 공구 어셈블리에서 바가 루트(VDI 슬리브, 또는 원형이나 Weldon 섕크가 있는 루트. 예: 바를 구멍에 고정하거나 면 커플링에 고정하는 원형 섕크 어댑터)의 축 방향이 아닙니다. 예를 들어, 그 사이의 어댑터나 루트를 가로지르는 면 커플링 때문에 바가 축을 가로지르게 됩니다. 이 경우 바의 선반 스테이션을 알 수 없습니다. | 바가 루트의 축을 따르도록 어댑터의 구멍 좌표계를 수정하십시오. |
| `the cutting point of the insert '<insert>' stands <n> mm from the axis of '<bar>' in X, on the side that orientation <q> does not cut toward` | 선삭 공구 어셈블리에서 스핀들 방향으로 놓인 바의 절삭점이, 축을 기준으로 방향(orientation) 지정이 나타내는 쪽의 반대쪽에 있습니다. 여기서 축은 바가 들어 있는 구멍의 축이자 루트의 축입니다(바의 축에서 벗어난 헤드나 포트는 이를 바꾸지 않습니다). 대개는 바가 구멍 안에서 반 바퀴 돌아가 있습니다. 노즈 중심이 절삭점의 잘못된 쪽에 계산되고, 노즈 반경 보정도 잘못된 쪽을 사용하게 됩니다. 이 검사에는 선반 바디가 필요하지 않습니다. | 인서트가 방향(orientation) 지정 쪽을 향하도록 구멍 안에서 바의 회전 각도를 설정하거나, 인서트가 있는 쪽의 방향을 지정하십시오. |
| `the cutting point of the insert '<insert>' stands <n> mm off centre height` | 선삭 공구 어셈블리에서 인서트의 절삭점이 선삭 평면에서 0.01 mm 넘게 벗어나 있습니다. 예를 들어 바가 구멍 안에서 돌아가 있는 경우입니다. 부품이 잘못된 지름으로 선삭되고, 중심까지 페이스 가공하면 중심에 작은 돌기가 남습니다. | 인서트가 센터 높이에 오도록 구멍 안에서 바의 회전 각도를 설정하거나, 안착 좌표계를 수정하십시오. |

정밀도가 낮춰진 모델의 경우, Cross Drill 검사는 진입, 유효장, 홀더 및 부품의 안전 거리에 모델의 초과분을 포함합니다. 거부는 그 불확실성으로는 해당 검사가 안전 거리를 확인할 수 없다는 뜻입니다. 더 정확한 모델을 사용하거나 셋업을 변경하십시오. 검사 결과를 숨기려고 안전 거리를 줄이지 마십시오.

## EDM 및 컨트롤러 데이터

| 메시지 내용 | 의미 | 조치 방법 |
|---|---|---|
| `... has <n> closed rings (<m> openings) - a profile is one ring ...` | 와이어 프로파일 선택에 닫힌 링이 두 개 이상 있습니다. | 절단할 링 하나의 모서리 체인을 선택하거나, 개구부가 하나인 다이 면을 선택하십시오. |
| 4축 와이어 절단에서 홀딩 탭(tab) 또는 코어 없는(no-core) 전면 방전을 요청함 | 이 기능들은 프로파일이 하나인 절단에서만 지원됩니다. | 해당 기능을 제거하거나 프로파일이 하나인 윤곽을 사용하십시오. |
| 테이퍼 기계에 각도 또는 코너 규칙이 지정되어 있지 않음 | 컨트롤의 기울임 방식을 안전하게 판단할 수 없습니다. | 컨트롤 설명서를 참고하여 기계의 `edm.taper_angle` 데이터를 입력하십시오. |
| Sodick이 테이퍼 또는 4축 가공을 거부함 | 함께 제공되는 Sodick 포스트 프로세서는 2축 윤곽만 지원합니다. | 지원되는 수직 윤곽을 사용하거나, 사용하는 컨트롤과 절단 유형에 대해 검증된 포스트 프로세서를 사용하십시오. |
| 와이어 테이퍼 편집에서 한계값이나 가이드가 없다고 표시됨 | 기계에 `edm.max_taper_deg`가 없거나, 각도가 이 값을 초과하거나, U/V 기계에 가이드 평면이 없습니다. Apply가 편집을 거부합니다. | 테이퍼를 사용하지 않거나, 검증된 기계 데이터와 그 한계 이내의 각도를 입력하십시오. ALC400G의 테이퍼 수치만으로는 충분하지 않습니다. |
| Sodick이 지원하지 않는 컨트롤 측 보정을 지목함 | G41/G42 H 오프셋은 CamCraft의 검증 범위를 벗어나 와이어 중심 경로를 변경합니다. 해당 섹션의 절삭 블록은 출력되지 않습니다. | 생성되어 검증된 중심 경로를 사용하고, 검증되지 않은 컨트롤 측 오프셋을 추가하지 마십시오. |
| Heidenhain이 셋업 변경용 후퇴를 만들 수 없음 | 해당 섹션에는 소재 위의 안전한 작업 안전 거리가 없습니다. | 섹션의 높이를 수정하고 다시 생성하십시오. 셋업 변경 정지 전에는 먼저 공작물에서 벗어나야 합니다. |
| 형조 방전의 오버번 또는 불완전한 오비트(요동) 벡터 | 갭과 오비트(요동) 반경으로는 요청한 치수를 만들 수 없거나, 기계에 필요한 오비트 데이터가 없습니다. | 전극 치수, 조건, 오비트(요동) 및 기계 데이터를 검토하십시오. [와이어 및 형조 방전 가공](@/guide/operations/operations-edm.md)을 참조하십시오. |
| `first X/Y traverse with no clearance height stated` | grblHAL, Carvera, TinyG, Tormach 또는 Mazak은 안전 거리 평면이나 후퇴 평면 없이는 안전하게 위치 결정을 할 수 없습니다. | 작업 높이를 설정하고 다시 생성하십시오. 독립 실행형 CL 스트림의 경우에는 평면을 지정하십시오. |
| Tormach 선반에 소재 또는 안전 거리 평면이 없음 | 포스트 프로세서가 G30으로 접근하거나 벗어나는 안전한 단일 축 이동을 확정할 수 없습니다. | 소재와 필요한 높이를 지정하십시오. 컨트롤에서 저장된 G30 위치를 확인하십시오. |

공구 가져오기, 번호 지정 및 바디 배치에 대한 거부는 [공구와 공구 라이브러리](@/guide/set-up/tools.md)에서 설명합니다.

## 거부가 잘못되었다고 생각되는 경우

메시지와, 가능하면 프로젝트 파일을 첨부하여 [이슈 트래커](https://github.com/NeoTech/Camcraft/issues)에 보고하십시오. 안전한 프로그램을 차단하는 거부는 버그입니다. 과절삭이나 충돌을 일으킬 프로그램이 거부되지 **않은** 경우는 더 심각한 버그이므로, 그런 사례를 먼저 보고해 주십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Frefusals.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Frefusals.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Frefusals.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Frefusals.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
