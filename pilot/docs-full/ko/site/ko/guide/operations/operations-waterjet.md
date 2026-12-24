+++
title = "워터젯 절단"
description = "Waterjet Profile(워터젯 프로파일) 작업: 커프, 절단 방향, 리드, 탭, 이 작업에 필요한 워터젯 기계와 포스트 프로세서, 그리고 가장 자주 보게 되는 거부 메시지."
weight = 7
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지는 **워터젯 프로파일**(워터젯 프로파일)의 참조 문서입니다. 이는 [작업](@/guide/operations/_index.md) 리본의 **Waterjet** 그룹에 있는 유일한 작업 종류입니다. 탭 자체와 클릭으로 무엇이 선택되는지는 해당 페이지를 참조하고, 거부의 일반적인 의미는 [거부 메시지 읽는 법](@/guide/reference/refusals.md)을 참조하십시오.

길이 단위는 mm(인치 문서에서는 inch), 이송 속도는 mm/min(in/min), 시간은 초입니다.

파란색은 작업의 이동, 주황색 점선은 접근과 후퇴, 회색은 공작물을 나타냅니다. 이 개략도는 생성된 NC 경로가 아니며 축척이 없습니다.

## 기계, 공구, 포스트 프로세서

**워터젯 기계.** Waterjet Profile(워터젯 프로파일)에는 기계가 워터젯인 셋업이 필요합니다([기계](@/guide/check-and-post/machines.md) 참조).

**노즐.** 공구는 **Waterjet nozzle**이며, 그 직경이 커프 폭입니다. 다른 공구 종류는 거부됩니다("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width"(워터젯 프로파일에는 다른 공구가 아닌 워터젯 노즐을 장착함 - 그 직경이 커프 폭임)).

**워터젯 포스트 프로세서.** 범용 ISO 연마재 워터젯 포스트 프로세서(`waterjet-iso.cps`)는 워터젯 기계에만 사용할 수 있습니다. 윤곽마다 제트를 켜고 끄며, G2/G3가 없는 컨트롤을 위해 원호를 직선으로 출력할 수 있습니다. 제트 훅이 없는 포스트 프로세서가 워터젯 구간을 만나면 포스트 프로세서 경고에 그 이름이 표시됩니다("... does not define onJetOn / onJetOff - use a waterjet post"(onJetOn / onJetOff를 정의하지 않음 - 워터젯 포스트 프로세서를 사용하십시오)).

## 워터젯 프로파일

{{ <icon name="op-waterjet-profile" /> }} ![스크랩의 피어싱 지점에서 원호 리드를 따라 진입해 시트의 바깥 프로파일을 도는 제트 이동의 평면 뷰.](../../../operation-paths.svg#WaterjetProfile)

**용도:** 평평한 시트에서 부품을 잘라냅니다. 윤곽마다 관통 절단을 한 번 하고, 커프는 버리는 쪽으로 오프셋하며, 리드는 스크랩에서 시작하고, 부품을 분리하는 외곽 윤곽보다 구멍을 먼저 절단합니다.

**선택:** Geometry 탭에서 절단할 닫힌 윤곽과 열린 경로를 선택합니다. 선택하지 않으면 모델의 관통 실루엣을 절단합니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 형상 | 커프 폭 | 노즐: 노즐의 직경 |
| 형상 | 보정 | 컴퓨터에서(오프셋 경로), 또는 컨트롤에서(G41/G42) |
| 형상 | 방향 | 외곽 CW, 구멍 CCW; 또는 반대: 외곽 CCW, 구멍 CW |
| 형상 | 열린 경로 구간의 커프 쪽 | 중심선 위 |
| 형상 | 원호를 직선으로 출력 | 꺼짐(켜면 직선 공차 0.01) |
| 높이 | 안전 거리 높이(제트 꺼짐) / 시트 상단 / 시트 하단 | 셋업에서 가져옴 |
| 패스 | 탭으로 고정 | 꺼짐 |
| 리드 인 / 리드 아웃 | 리드 형상 | 원호 |
| 리드 인 / 리드 아웃 | 리드 인 길이 / 리드 아웃 길이 | 3 / 2 |
| 이송 속도 | 절단 이송 속도 | 100 |
| 이송 속도 | 피어싱 시간 / 연마재 지연 | 1 / 0 |

**커프.** 경로는 제트의 중심입니다. 모든 절삭 이동은 부품에서 버리는 쪽으로 커프의 절반만큼 떨어져 있습니다. 관통 절단은 시트 상단 높이에서 한 번 하며, 깊이 단계는 없습니다.

**탭.** **Hold with tabs**는 부품을 시트에 붙잡아 두는 **Tab width**만큼의 절단하지 않은 틈을 남깁니다. **Automatic tabs**는 지정한 개수의 탭 또는 간격마다 하나의 탭을 각 외곽 윤곽 둘레에 날카로운 모서리를 피해 균등하게 배치합니다. 간격을 지정하면 두 탭 사이의 절단 길이는 그 간격을 넘지 않습니다. 탭을 모서리에서 옮겨야 하면 CamCraft가 탭을 하나 더 추가합니다. 탭 위치는 그 X, Y에 가장 가까운 윤곽에 적용됩니다. 윤곽 재정의는 그 점에 가장 가까운 윤곽에 별도의 자동 탭을 지정하거나 자동 탭을 없앱니다. **Suppress an automatic tab**(Passes 탭)은 지정한 점에서 탭 폭에 커프 반경을 더한 거리 이내에 있는, 그 점에 가장 가까운 자동 탭을 뺍니다. 나머지 탭은 제자리를 유지합니다. 어떤 자동 탭도 가리키지 않는 점, 또는 같은 자동 탭을 가리키는 두 점은 이름을 밝히며 거부합니다. MCP `edit_operation`은 `{"tabs": {"suppress": [[x, y]]}}`로 이 목록을 설정합니다. **Automatic tabs start offset**(Passes 탭)은 각 윤곽의 첫 번째 자동 탭을 윤곽의 가장 긴 변의 중간에서 절단을 따라 지정한 거리만큼 옮깁니다. 다른 탭은 그에 따라 이동하고, 개수는 그대로이며, 오프셋은 윤곽을 한 바퀴 돌아 이어집니다. 0(기본값)이면 탭은 원래 놓이던 위치에 배치됩니다. MCP `edit_operation`은 `{"tabs": {"start_offset": 10}}`로 이 값을 설정합니다.

**모서리 루프와 오버컷.** [Plasma Profile(플라즈마 프로파일)](@/guide/operations/operations-plasma.md)에서와 같이, 절단 방향이 지정한 각도 이상으로 꺾이는 외측 모서리에는 스크랩 안에 삼각형 또는 원호 루프를 넣을 수 있고, **overcut**은 닫힌 각 윤곽을 시작점을 지나 더 절단합니다. 이 기능은 MCP(`corner_loops` 및 `overcut`)로 설정하고, **In control** 보정에서는 거부되며, 커프를 고려하여 부품과 인접 부품을 기준으로 검사합니다. 공간이 없는 루프는 짧아지거나, 이름을 밝히며 거부합니다.

**리드.** 피어싱은 스크랩에서 합니다. 부품 옆에 공간이 없는 리드는 짧아지며, 좁은 구멍은 그 중심에서 피어싱합니다.

**이송 속도.** 노즐의 레시피에 따라 재질과 시트 두께에 맞는 절단 데이터를 지정하십시오. 기본 이송 속도와 피어싱 시간은 안전한 시작값일 뿐입니다.

**자주 나오는 거부 메시지:** "waterjet profile: no contour to cut"(워터젯 프로파일: 절단할 윤곽 없음); "waterjet profile: the sheet's bottom (...) stands above its top (...)"(워터젯 프로파일: 시트의 하단이 상단보다 위에 있음); "the kerf width must be a positive number (it is ...)"(커프 폭은 양수여야 함); "the cut feed must be a positive number (it is ...)"(절단 이송 속도는 양수여야 함).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
