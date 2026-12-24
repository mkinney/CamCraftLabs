+++
title = "일반적인 작업 흐름"
description = "블록 페이스 가공부터 다른 기계용으로 포스트 프로세서를 다시 실행하는 것까지의 작업 방법."
weight = 4
aliases = ["guide/workflows/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

작업별로 하나씩 정리한 짧은 사용 방법입니다. 참조 문서가 아니며, 각 방법에는 해당 화면을 자세히 설명하는 페이지가 링크되어 있습니다. 모든 방법은 같은 순서로 끝납니다. {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, 그다음 {{ <icon name="act-post" /> }} **Post**입니다. 이 마지막 단계는 안전하지 않은 것이 있으면 해당 항목의 이름을 밝히며 거부합니다([거부 메시지 읽기](@/guide/reference/refusals.md) 참조). 포스트 프로세서를 통과했다고 해서 안전이 보장되는 것은 아닙니다. 프로그램을 읽어 보고 드라이 런을 하십시오([포스팅](@/guide/check-and-post/posting.md)).

이 작업 방법들은 샘플 부품 하나를 사용합니다. 저장소에 있는 작은 STEP 모델인 `testdata/models/Milling-test.step`입니다. 사용자의 STEP 부품도 같은 방식으로 작업할 수 있습니다.

모든 작업 방법은 같은 순서로 시작합니다. {{ <icon name="folder-open" /> }} **Model**로 부품을 가져오고, {{ <icon name="tree-stock" /> }} **Stock**로 블록을 정의하고, {{ <icon name="tree-wcs" /> }} **Origin**로 공작물 좌표계 오프셋을 배치하고, {{ <icon name="tools" /> }} **Tools** > **New tool…** 항목으로 커터를 만듭니다([첫 실행](@/guide/getting-started/first-run.md)).

## 소재 윗면 페이스 가공

1. **Stock** 페이지에서 Box를 선택하고, 블록이 부품을 덮도록 **Fit to Models**를 사용합니다. Fit to Models는 먼저 페이지에서 입력해 둔 소재의 축, 형상, 위치, 회전을 적용하므로 그 전에 Apply를 클릭할 필요가 없습니다. 상자의 각 면에는 자체 여유량이 있습니다. 윗면에는 페이스 가공으로 깎아낼 추가 재료만큼을 지정합니다.
2. **Tools** > **New tool…** 항목에서 원하는 패스 폭보다 큰 플랫 엔드밀 또는 페이스 밀을 만듭니다.
3. **2D** 탭에서 **Face**를 추가합니다. 이 작업은 소재 윗면에서 부품 윗면까지 0.5 mm 단위로 절삭합니다. 이를 변경하려면 **Cut Z**를 사용하고, **Heights**의 **Levels** 아래에 있는 **Stepdown**를 사용합니다. **Passes**에서 **Stepover (Y spacing)** 값을 설정합니다.
4. **Generate**를 클릭한 다음 **Simulate**를 클릭합니다. 공구가 소재 윗면 전체를 빠짐없이 가공해야 합니다. **Deviate**는 남아 있는 재료를 보여 줍니다.

자세히 보기: [작업](@/guide/operations/_index.md).

## 두 번의 셋업으로 블록 직각 가공

1. 위와 같이 첫 번째 면을 셋업합니다. **Face**를 추가한 다음 바깥 둘레에 **Contour**를 추가하되, 마지막 패스를 위해 남기려는 소재는 남겨 둡니다.
2. Setup(셋업) > **Setups** > **New setup**를 선택하고 **Carry stock and WCS over**에 체크합니다. 새 셋업은 첫 번째 셋업의 소재와 공작물 좌표계 오프셋을 복사한 상태에서 시작합니다.
3. 뒤집은 블록에 맞게 소재와 공작물 좌표계 오프셋을 다시 배치합니다(셋업의 Settings 페이지에 **Flip over X** 같은 뒤집기를 포함한 정렬 기능이 있습니다).
4. 새 셋업의 Settings 페이지에서 소재 원본을 첫 번째 셋업 가공 후 남는 형상으로 설정하여, 검증 시 페이스 가공과 윤곽 가공을 마친 블록이 반영되도록 합니다.
5. 최종 두께까지 가공하는 **Face**를 추가합니다. **Generate**, **Simulate**를 차례로 실행합니다.
6. **Post**는 각 셋업의 프로그램을 작성합니다. CamCraft는 서로 다른 기계의 셋업 사이처럼 검증할 수 없는 이월 소재는 거부합니다.

자세히 보기: [셋업](@/guide/set-up/setups.md).

## 2D 부품의 포켓 및 윤곽 가공

1. STEP 모델을 가져오고 위와 같이 소재를 설정합니다.
2. **2D** 탭에서 **Pocket**을 추가합니다. **Geometry**에서 뷰포트의 포켓 바닥면 또는 그 루프를 선택합니다(한 번 클릭하면 면 전체가 선택됩니다).
3. **Heights**에서 **Bottom Z**를 포켓 바닥면에 설정하고, **Levels** 아래의 **Stepdown**을 설정합니다. **Passes**에서는 황삭이 정삭 패스용 재료를 남기도록 **Stepover**와 **Stock to leave**를 설정합니다.
4. **Generate**를 클릭합니다. 정삭 패스를 위해 같은 형상에 **Stock to leave** 값을 영으로 설정한 두 번째 **Pocket** 또는 **Contour**를 추가하고, 바깥 둘레에도 같은 방식으로 **Contour**(윤곽 작업)를 추가합니다. 공구 하나로 벽을 정삭하는 경우에는 두 번째 작업을 추가하는 대신 **2D Contour**에서 **Finish in this operation**을 켤 수도 있습니다(**Passes** -> **Finish allowance**, **Finishing passes**, **Spring passes**). 다른 공구, 다른 진입 전략 또는 별도의 **Pocket** 정삭 패스가 필요한 경우에는 황삭 작업과 정삭 작업을 따로 유지하십시오.
5. **Simulate**와 **Deviate**를 실행합니다. **Frame gouge** 및 **Frame rest** 버튼은 뷰를 가장 문제가 큰 위치로 이동합니다.

## 구멍 패턴 드릴 및 탭 가공

1. **Drill** 탭에서 **Drill**을 추가합니다. **Detect holes**를 클릭하여 모델의 구멍을 찾거나 직접 구멍을 선택합니다. Geometry 탭에서 **Pick holes**를 클릭한 다음, 뷰에서 구멍의 벽이나 원형 모서리를 클릭하여 추가하고, 목록에 있는 구멍을 클릭하여 제외합니다. 선택할 때마다 실행 취소 단계 하나가 생깁니다. 이 클릭은 기본 Models 선택 모드에서 작동하며, 더블 클릭의 두 번째 클릭은 구멍을 다시 제외하지 않습니다. 완료하면 **Stop picking holes**를 클릭합니다. Bore(보링)와 Thread(나사)에도 같은 버튼이 있으며, MCP에서는 `add_picked_hole`와 `remove_picked_hole`가 같은 기능을 합니다.
2. 사이클(**Cycle**)을 선택합니다: spot, drill(드릴), peck(펙 드릴), deep 또는 tap(탭). peck의 경우 **Peck depth**를 설정합니다.
3. 공구마다 작업을 하나씩 추가하십시오. 먼저 스폿 드릴, 다음에 드릴, 그다음에 탭(또는 나사 밀링을 하려면 **2D** 탭의 **Thread** 작업)을 추가합니다.
4. 각각 **Generate**를 실행하고 **Simulate**, **Post**를 차례로 실행하십시오. 리지드 태핑에는 이를 지원한다고 명시한 기계가 필요합니다. 지원하지 않는 기계는 해당 기계의 이름을 알려 주며 거부됩니다.

## 모서리 모따기 및 디버링

1. 직접 선택한 모서리에는 **2D** 탭에서 **Chamfer**를 추가하고, 모든 모서리를 다듬으려면 **3D** 탭에서 **Deburr**를 추가하십시오.
2. 모따기 공구나 작은 볼 밀을 사용하고, **Tools**에서 그 크기를 설정하십시오.
3. **Generate**를 실행한 다음 **Deviate**로 모서리를 다듬은 상태를 모델과 비교하여 확인하십시오.

## 표면 3D 황삭 및 정삭

1. **2D** 탭에서 **Adaptive**를 추가하거나 **3D Pocket**에서 3D 황삭 전략을 추가하고, 정삭을 위해 **Passes**에서 **Stock to leave**를 지정하십시오.
2. **3D Finish**를 추가하고 전략(평행, 스캘럽, 워터라인, 펜슬 등)을 선택하십시오. 볼 밀을 사용하십시오.
3. 잔삭 가공에는 황삭 작업에서 **Rest roughing** 설정을 사용하여, 이전 작업이 남긴 부분을 가공하도록 하십시오.
4. 각각 **Generate**를 실행하고 **Simulate**, **Deviate**를 실행하십시오. 먼저 과절삭을 확인하고, 그다음 미절삭 잔량을 확인하십시오.

## 선반에서 간단한 부품 선삭하기

1. 리본 탭 옆의 기계 모드 버튼을 클릭하고 **Turning**을 선택하십시오. 이제 리본에 **Turn** 탭이 나타납니다.
2. 소재를 원통으로 설정하고, 공작물 좌표계 오프셋을 척 또는 끝면에 설정하십시오.
3. **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading**, **Part**를 이 순서대로 추가하고, 각각에 고유한 공구를 지정하십시오.
4. 순서대로 각각 **Generate**를 실행하고 **Simulate**를 실행한 다음, Fanuc Lathe 포스트 프로세서로 **Post**를 실행하십시오.

## 시트 부품 절단하기

라우터의 경우: [첫 번째 라우터 부품](@/guide/getting-started/first-router-part.md)의 전체 과정을 따라 하십시오(Sienci AltMill 4x4, grblHAL, 모서리 `G54`, `Drill`, `2D Pocket`, 그리고 홀딩 탭을 사용하는 `2D Contour` — **Passes** 아래의 **Tab count**, **Tab width**, **Tab height** — 및 RichAuto DSP A11 작업장용 라우터 참고 사항).

플라스마 테이블의 경우: 기계 모드 버튼을 클릭하여 **Plasma cutting**을 선택하고, **Plasma Profile**을 추가한 다음, 해당 페이지에서 **Compensation**과 **Direction**을 설정하십시오. **Kerf width**를 지정하여 토치 공구를 만드십시오. **Pierce height**는 해당 작업의 페이지에 있습니다.

평소와 같이 **Simulate**와 **Post**를 실행하십시오.

## 다른 기계용으로 작업 다시 포스트 처리하기

1. 셋업의 **Machine** 페이지를 열어 **Load machine (.mch)** 항목을 실행하거나 다른 기계를 선택한 다음, **Post** 페이지에서 해당 기계의 포스트 프로세서를 선택하십시오.
2. 오래된 상태의 작업을 다시 생성하십시오(**Regenerate all stale**, 또는 각 작업에서 **Generate**).
3. **Post**를 실행하십시오. 거부된 내용을 읽으십시오. 기계 한계로 인한 거부 메시지는 해당 축 또는 설정 항목과 그 한계를 알려 줍니다. 한계가 아니라 셋업을 수정하십시오.

## 공구 라이브러리 사용하기

**Tools**에서는 라이브러리를 내보낼 수 있고(**Export library…**) **Import library…** 항목으로 다시 읽어 올 수 있으므로, 여러 작업에서 공구를 재사용할 수 있습니다.

## 패널 배치 저장하기

패널을 배치한 후 **View > Panels > Panel setups...** 항목을 여십시오. 이름을 입력하고 **Save current setup**를 선택하십시오. 저장한 배치를 복원하려면 그 옆의 **Load**를 선택하고, 제거하려면 **Delete**를 선택하십시오. **Reset layout**은 기본 배치로 되돌립니다.

저장한 배치에는 열린 패널, 분할 크기, 탭 순서, 활성 탭, 접힌 패널, 부동 창 위치가 보존됩니다.

패널을 놓아둔 위치에 그대로 유지하기 위해 설정을 저장할 필요는 없습니다. CamCraft는 종료할 때 그 시점의 배치를 보존하며, 다음에 시작하면 그 배치로 열립니다. 왼쪽의 Browser 아래로 옮긴 Properties 창은 그대로 그 자리에 있습니다. **Open with the panels as they were at the last close**는 기본적으로 켜져 있습니다. 기본 레이아웃으로 시작하려면 끄십시오. 종료하기 전에 초기화(**Reset layout** 또는 이 창의 **Reset to default**)하면 다음에 시작할 때 기본 레이아웃이 됩니다. 마지막으로 종료할 때의 배치를 읽을 수 없으면 마지막으로 저장하거나 불러온 설정이 사용되고, 그것도 없으면 기본 레이아웃이 사용되며, 상태 표시줄에 그 이유가 표시됩니다.

패널 설정은 프로젝트와는 별도로 `panel-setups.json`에 저장되는 애플리케이션 설정입니다. 배치를 불러오면 뷰 상태가 바뀌며, 실행 취소 기록에는 남지 않습니다.

## 아직 지원되지 않는 항목

다른 시스템의 공구 라이브러리 가져오기와 라우터 기계 모드(탭은 현재 밀의 윤곽 작업에서 동작합니다)는 아직 `main`에 없으므로 여기에서 설명하지 않습니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
