+++
title = "공작물 고정과 고정구"
description = "바이스, 판, 액세서리, 척, 가져온 고정구, 그리고 검사에서 이들을 처리하는 방식."
weight = 2
aliases = ["guide/workholding/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

고정구는 기계가 절대 부딪혀서는 안 되는 강재입니다. CamCraft는 고정구를 충돌 검사에 포함합니다. 포스트 프로세서 게이트가 고정구를 실시간으로 읽으므로, 바이스 조나 클램프에 부딪히게 되는 공구나 홀더는 어떤 것도 포스트 출력되기 전에 이름이 표시되며 거부됩니다. 공작물 고정을 모델링해야 검증을 신뢰할 만해집니다. 고정구는 절대 가공되지 않습니다. 소스가 고정구인 작업은 거부됩니다.

아래의 모든 항목은 브라우저에서 셋업의 {{ <icon name="tree-fixture" /> }} **Fixtures** 노드에 추가하며(각 셋업은 자체 항목을 가짐), 모든 배치나 편집은 실행 취소 한 단계입니다. 각 동작에는 MCP 도구도 있으며, 종류마다 그 이름을 적었습니다.

## 내장 바이스

**Add built-in vise…** 항목은 크기(조 폭) 목록과 **5-axis self-centering** 목록이 있는 대화 상자를 엽니다. 표준 바이스에는 고정 조와 이동 조가 있습니다. 셀프 센터링 바이스는 양쪽 조가 중심을 향해 닫히므로 소재가 중앙에 놓입니다. **Place**는 바이스를 셋업의 소재에 맞춰 기계에 배치합니다. 대화 상자는 배치하기 전에 바이스가 놓일 위치와 조가 벌어지는 양을 보여 주거나, 셋업에 아직 소재가 없다고 알립니다(이때 **Open the Stock page** 버튼을 제공합니다). **Fit to the stock**를 선택하면 **Turn about Z (yaw)** 값에 직각 단위의 회전값(`0`, `90`, `180` 또는 `270`도)을 입력할 수 있으며, 이에 따라 조가 Y 방향 또는 X 방향으로 클램핑합니다. 현재 회전각에서는 소재가 너무 넓지만 90도 회전하면 들어갈 수 있는 경우, 거부 메시지에 그 회전각이 표시됩니다.

바이스 행에서 **Jaw opening**과 **Set opening**으로 벌림량을 편집하고, **Open to stock**으로 이동 조를 소재에 닿도록 닫습니다. MCP: `add_builtin_vise`(`fit_to_stock`이 true이면 선택적으로 `turn_deg` 사용), `set_vise`.

## 액세서리

**Add accessory…** 항목은 패럴렐, 1-2-3 블록, 스텝 블록, 스트랩 클램프 또는 소프트 조를 추가합니다. 각 항목은 나중에 편집할 수 있는 몇 가지 치수로 생성됩니다. MCP: `add_accessory`, `set_accessory`.

소프트 조는 아홉 가지 표준 규격 프리셋 중 하나에서 시작할 수 있습니다. 4 x 2 x 1 및 4 x 1.5 x 1인 4 in 조, 5.2 x 2 x 1인 5 in 조, 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 및 6 x 2.5 x 1인 6 in 조, 8 x 3 x 1 및 8 x 3 x 1.5인 8 in 조입니다(길이 x 높이 x 두께, 인치 단위). 이 목록은 편의를 위한 것이며 공급업체 카탈로그가 아닙니다. 조에는 볼트 중심 거리, 나사(최대 40자의 일반 텍스트), 재질(`aluminum` 또는 `steel`)도 기록됩니다. 볼트 중심 거리는 양수이고 조 폭보다 작아야 합니다. 아직 재질을 읽어 사용하는 기능은 없습니다. MCP `add_accessory`는 `preset`을 받으며, `add_accessory`와 `set_accessory`는 `bolt_centres`, `screw`, `material`을 받습니다. 이전 프로젝트는 변경 없이 로드됩니다.

![패럴렐 위의 소재를 잡고 있는 내장 육 인치 바이스와, 조를 피해 가는 페이스 및 윤곽 툴패스](../../../images/guide/workholding-vise-toolpath.png)

같은 대화 상자에서 선반 척, 즉 3-jaw 척, 4-jaw 척 또는 콜릿 척을 추가합니다. **Fit to the stock**를 선택하면 척이 셋업의 원형 소재를 물고, 척의 면은 소재의 아랫면에 놓입니다. 소재가 원형이면 이 체크 상자는 선택된 상태로 열립니다. 조 척에는 선택 항목이 두 가지 더 있습니다.

- **Grip**: **Outside**(조가 공작물 바깥쪽을 닫아 잡음) 또는 **Inside (in a bore)**(조가 공작물의 구멍 안에서 벌어져 잡음. 그립 지름은 그 구멍의 지름이며 조는 거기서 안쪽으로 뻗음). 소재에는 구멍 정보가 없으므로, 내경 그립은 위치를 지정하여 배치합니다.
- **Step height**와 **Step depth**: 계단형 조. 공작물은 단 위에 놓이므로, 맞춰 놓은 척의 면은 소재보다 단 높이만큼 아래에 위치합니다. 일반 조는 두 값을 모두 0으로 둡니다.

## 고정구 판과 모듈 바이스

**Add fixture plate…** 항목은 그리드(툴링) 판을 추가합니다. 크기, 구멍 피치, 첫 번째 구멍의 오프셋, 나사를 지정합니다. 그리드상의 위치는 스프레드시트 셀처럼 이름이 붙습니다. 판 행에는 **Add mod vise pair…** 항목이 있습니다. 선택한 그리드 구멍에 볼트로 고정하는 고정 조 블록과 조절식 조 블록이며, **Place pair**으로 배치합니다. **Edit jaw block…** 항목에는 **Set figures**와 **Re-fit to stock**이 있습니다. 가져온 판은 그리드를 감지할 수 있습니다. 내장 판은 솔리드(구멍이 채워진 상태)로 그려지며, 이는 검사에서 안전한 쪽입니다. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## 가져온 고정구와 라이브러리

**Import fixture…** 항목은 메시 또는 STEP 파일을 고정구로 읽어 옵니다. 공급업체 모델에 대한 절차(단위 확인, 방향, 배치)는 [공급업체 고정구 페이지](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md)에 있습니다. **Save fixture to library…** 항목은 고정구를 보관하고(같은 이름의 항목을 교체하기 전에 확인을 요청함), **Insert from library…** 항목은 저장한 고정구를 다른 셋업이나 문서에 배치합니다. MCP: `add_fixture`.

라이브러리 창은 상단에 라이브러리 파일을 표시하고, 버튼은 고정된 하단 영역에 유지합니다. **Save fixture to library**에는 셋업의 각 고정구에 대한 체크 상자, **Placed by** 선택 항목(**Model origin** 또는 **Bottom centre**), 선택 사항인 **Note**가 있습니다. **Insert from library**는 저장된 고정구를 패싯 수와 메모와 함께 나열하고, 셋업에서 고정구를 놓을 데이텀(X, Y, Z와 세 개의 회전각)을 입력받습니다. **Replace in the library** 및 **Delete from the library** 확인 질문은 창 위에 열립니다. 삭제는 라이브러리 파일을 편집하며 실행 취소할 수 없습니다. Enter 키는 어느 질문에도 응답하지 않습니다. **Replace** 또는 **Delete**를 클릭하십시오. Cancel 또는 Escape는 창을 그대로 두고 질문만 닫습니다.

고정구 행에서 **Place…**(X, Y, Z와 요)를 사용하여 고정구를 배치하거나, 부품의 면 또는 꼭짓점을 고정구의 면 또는 꼭짓점에 메이트하는 **Locate part…** 항목을 사용하여 배치합니다(바닥면, 조, 스토퍼처럼 메이트 하나에서 세 개까지). 배치 결과 부품이나 소재가 고정구 내부에 놓이면, 둘의 이름과 겹침 부근의 한 점을 알려 주는 경고가 표시됩니다. 바이스는 공칭 부품에 맞춰 닫힌 상태로 그려지는 경우가 많으므로, 이는 거부가 아니라 경고입니다.

## 선삭 공작물 고정

척은 내장 액세서리(위 참조)이거나, 가져온 고정구 또는 라이브러리 고정구입니다. 부품과 함께 회전하는 척은 **Fixed (does not turn with the part)** 옵션을 선택 해제 상태로 두십시오. 심압대나 테이블처럼 로터리가 부품을 회전시키는 동안 정지해 있는 것은 선택하십시오. 이런 고정구는 기계 좌표계에서 검사됩니다.

선반 또는 밀턴(라이브 툴링) 셋업에는 Setups 페이지에 **Workholding max rpm**(**Apply rpm** / **Clear rpm**)도 있습니다. 이는 척 또는 콜릿의 정격 최대값입니다. 이 값은 다음과 같이 적용됩니다.

- 주속 일정 제어(G96)는 기계, 공구, 공작물 고정의 최대값 중 가장 낮은 값으로 제한됩니다.
- 이 값을 초과하는 회전수 일정(G97) 작업은 포스트 프로세서에서 거부되며, 알리지 않고 값을 낮추는 일은 없습니다. 절삭이 그 rpm으로 계획되었으므로 수정은 사용자가 해야 합니다.
- C축에서의 공작물 회전(라이브 툴링)은 기계의 C축 속도를 제한값과 비교하여 판정합니다.

MCP: `set_workholding_max_rpm`.

선반 홀더 바디도 셋업의 공작물 고정에 대해 판정합니다. 부품과 함께 회전하는 척 조, 그리고 심압대나 고정 방진구처럼 정지해 있는 강재가 대상입니다. 공작물을 X축 중심으로 회전시키는 제4축이 인덱싱할 때, 포스트 프로세서는 회전하는 공작물이 로터리가 볼트로 고정된 면과 그 축을 따라 있는 고정된 고정구에 닿지 않는지 검사합니다. 부딪히면 이름을 표시하며 포스트 출력을 거부하고, 스윙 검사가 읽을 수 없는 정지 강재는 이름을 표시하여 판정하지 않았다고 알립니다.

## 라우터와 플라즈마

CamCraft에는 진공 테이블이나 슬랫 모델이 없습니다. 라우터에서 평평한 시트를 가공할 때는 [Sheet job](@/guide/check-and-post/machines.md)에서 시트, Z 원점의 위치(시트 윗면 또는 스포일보드), 관통 절삭이 스포일보드 안으로 들어가도 되는 여유량, 클램프 안전 거리를 지정합니다. 고정구는 피해야 할 강재이므로 나사나 클램프는 가져온 고정구 또는 액세서리 고정구로 모델링할 수 있으며, 시트를 대신 잡아 주는 것은 없습니다.

## 서로 위에 놓이는 고정구

기계에서 블록이나 바이스는 그 아래에 있는 것 위에 놓입니다. 모델에서 부품 아래의 고정구와 그 밑의 고정구 사이에 틈이 보이면, 아래쪽 고정구가 기계에서는 모델보다 높이 있는 것이므로 절삭이 거기에 닿을 수 있습니다. 이 경우 포스트 프로세서 출력이 보류됩니다: "is modelled 2.000 mm over fixture ... and stands on nothing"(고정구 위에 틈을 두고 모델링되어 있으며 아무것도 딛고 있지 않음). **Issues**에도 같은 줄이 표시됩니다. **Place…** 항목으로 높이를 바로잡으십시오. 기계에도 그 틈이 있으면 **Gap is right**를 누르십시오. 이 응답은 이 거리에만 적용되며, 틈이 달라지면 다시 묻습니다. 메시의 면이 너무 많아 읽을 수 없으면, 메시지에 판정하지 못한 고정구의 이름이 각각 표시됩니다. 확인하기 전에 해당 높이를 기계와 비교하십시오. 가장 아래의 고정구는 기계 테이블 위에 놓이므로 응답이 필요 없습니다. 판에 매달려 있기만 한 핀, 볼트 또는 너트는 아무것도 받치지 않습니다. 이 경우 메시지에는 고정구가 그것 위에 "rests only on"(그 위에만 얹혀 있음), "which is not shown to stand"(그것이 딛고 서 있는지는 확인되지 않음)라고 표시됩니다. 평평하고 수평인 접촉만 인정됩니다. 환봉, V블록 또는 쐐기는 높이가 맞더라도 "touches ... on a line or a slope only"(선 또는 경사면에서만 접촉함)라고 표시되거나 거리가 표시됩니다. 기계와 비교한 후 **Gap is right**를 누르십시오. 아래가 떠 있는 클램프는 판정하지 않습니다. MCP: `confirm_fixture_gap`.

## 두 번째 셋업

**Carry stock and WCS over**를 선택한 상태의 **New setup**은 소재와 공작물 좌표계 오프셋을 복사합니다. 다시 클램핑한 상태를 나타내려면 복사본을 다시 배치하십시오. 소재 소스가 이전 셋업에서 남은 형상인 셋업은 그 이어받은 바디를 기준으로 고정구를 읽습니다. 이전 셋업이 남겨 둔 재료 내부에 놓인 바이스 조나 클램프는 거부됩니다. 해당 셋업의 고정구가 이전 셋업에 대해 "stands inside the stock carried from"(이어받은 소재 내부에 있음) 상태라고 표시되므로, 고정구를 옮기거나 고정 방법을 다시 확인하십시오.

**Fit to the stock**, **Open to stock**, 그리고 평행대, 척, mod vise 맞춤도 그 이어받은 바디를 사용합니다. 첫 번째 셋업에서 윗면을 정면 가공하고 두 번째 셋업에서 부품을 뒤집으면, 바이스는 정면 가공된 면 아래에 놓이고 조는 그 사이에 있는 것을 물게 됩니다. 이전 셋업의 작업 중 최신 상태가 아닌 것이 있으면 맞춤이 거부되며 해당 작업의 이름이 표시됩니다. 먼저 그 작업을 생성하거나, 위치를 지정하여 바이스를 배치하십시오.

이러한 셋업의 내장 바이스는 그 소재에 맞는 위치에 있어야 합니다. 부품은 바이스 바닥면이나 바닥면 위에 놓인 평행대에 올려져 있어야 하며, 양쪽 조가 부품에 닿아야 합니다. 그렇지 않으면 Issues 카드에 무엇이 얼마나 잘못되었는지 표시되고, Fixture 검사를 통과하지 못하며, 포스트 프로세서 출력이 보류됩니다. 해결 방법은 두 가지입니다.

- **Seat on the stock**는 바이스를 평행대와 함께 이동하고 조를 닫으며, 이는 실행 취소 한 단계로 처리됩니다. 누르기 전에는 아무것도 움직이지 않습니다.
- **Part hangs here**는 부품을 받치는 것이 없고 조가 이 높이에서 부품을 잡고 있음을 나타냅니다. 예를 들면 평행대를 빼낸 경우입니다. 이 선택은 높이에만 적용됩니다. 소재, 조, 평행대 또는 바이스가 변경되면 CamCraft가 다시 묻습니다.

바이스 없이 판, 블록 또는 평행대 위에 놓이는 부품은 그중 하나에 닿아 있어야 합니다. 판 위에 클램프나 스토퍼가 있어도 이 조건은 달라지지 않습니다. 소프트 조의 네스트 바닥면도 받침으로 인정됩니다. CamCraft는 고정구가 무엇 위에 서 있는지는 아직 검사하지 않습니다. 바이스나 블록이 판 위에 틈을 두고 있으면 포스트 프로세서가 해당 높이를 확인하라고 알려 줍니다.

이전 셋업에서 부품을 프레임에서 절단해 분리한 경우, 부품이 있는 조각만 고정됩니다. 프레임은 여전히 해당 셋업의 소재에 남아 있습니다. 프레임이 있던 위치에서 클램핑하려면 셋업에 자체 소재를 지정하십시오. 가져온 바이스의 안착 상태는 검사되지 않으며, 포스트 프로세서가 이를 알려 줍니다. 모델을 실제 기계와 비교한 후 **I checked the seat**를 누르십시오. 그러면 소재, 부품 또는 고정구가 변경될 때까지 해당 줄이 사라집니다. 눕혀 놓았고 이전 셋업에서 절삭된 환봉도 해결 방법이 같습니다. 둥근 옆면은 약 반 밀리미터 정밀도로만 파악되기 때문입니다. 그보다 더 벗어난 경우는 그 거리와 함께 보류됩니다. MCP: `seat_fixture`.

op 2용 소프트 조는 두 번째 셋업의 액세서리입니다. [Setups](@/guide/set-up/setups.md)를 참조하십시오.

## 자주 발생하는 거부

| 수행한 작업 | 표시되는 내용 | 해결 방법 |
|---|---|---|
| 공구 또는 공구 홀더가 고정구에 닿음 | 어느 이동인지와 어떤 강재에 부딪혔는지를 알려 주는 게이트의 문제 줄 `<operation>: <hit>` | 고정구를 옮기거나, 툴패스 또는 공구를 변경 |
| 고정구를 판정할 수 없음(열린 메시) | 고정구는 바운딩 박스로 판정되며, 이때 판정은 충돌 쪽으로 치우침 | 메시를 수리하거나, 바운딩 박스 판정을 그대로 받아들임 |
| 부품 또는 소재 안에 고정구를 배치함 | 경고: 부품이 "would sit inside the fixture"(고정구 안에 놓이게 됨), 또는 소재가 "would sink into the fixture"(고정구 속으로 파고들게 됨) | 다시 배치하거나 다시 메이트 |
| 이어받은 셋업의 소재 안에 척 조가 있음 | 고정구가 이전 셋업에 대해 "stands inside the stock carried from"(이어받은 소재 안에 있음) | 고정구를 옮김 |
| 고정구가 틈 위에 떠 있게 모델링됨 | 고정구 "is modelled N mm over fixture ... and stands on nothing"(고정구 위에 틈을 두고 모델링되어 있으며 아무것도 딛고 있지 않음) | 높이를 바로잡거나 Issues에서 **Gap is right**를 누르십시오 |
| 이전 셋업이 안착면 쪽을 정면 가공하기 전에 바이스를 맞춤 | "the stock that 'NAME' leaves starts N mm over its floor"('NAME'이 남기는 소재가 바닥면보다 N mm 위에서 시작함) | Issues의 해당 행에 있는 **Seat on the stock** |
| 이전 작업이 최신 상태가 아닌 셋업에서 맞춤 실행 | 이전 셋업이 남기는 소재가 "is not known"(알 수 없음) | 해당 작업을 생성한 다음 다시 맞춤 |
| 척 정격을 초과하는 G97 | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm"(공작물 회전수가 해당 셋업의 공작물 고정 최대 회전수를 초과함) | 공구의 rpm을 낮추거나, 척의 실제 정격을 지정 |
| C축 회전이 정격을 초과하거나, C 속도가 지정되지 않음 | "turns the work on the C axis ... over setup 'NAME''s workholding maximum"(C축에서 공작물을 회전하여 해당 셋업의 공작물 고정 최대값을 초과함), 또는 "the machine states no C rate"(기계에 C 속도가 지정되지 않음) | 척의 실제 정격 또는 기계의 C 속도를 지정 |
| 가져온 고정구의 벌림 폭을 편집함 | "is not a built-in vise (an imported fixture has a fixed shape)"(내장 바이스가 아니며, 가져온 고정구는 형상이 고정되어 있음) | 사용할 벌림 폭으로 모델링하거나, 내장 바이스를 사용 |
| 1 rpm 미만이거나 상한을 넘는 제한값 | "a workholding maximum must be at least 1 rpm" | 실제 정격을 입력 |

## 생략됨

CamCraft에는 소프트 조 가공과 심압대 센터를 위한 전용 모델이 없습니다. 돌출 길이가 바이스 깊이보다 짧은 경우는 별도의 메시지로 표시되지 않고, 공구 홀더나 공구가 조에 부딪히는 것으로만 나타납니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
