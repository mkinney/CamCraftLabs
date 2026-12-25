+++
title = "레이저 절단"
description = "Laser Profile(레이저 프로파일) 작업: 커프, 절단 방향, 리드, 탭, 출력, 필요한 레이저 절단기, 가장 자주 접하게 되는 거부 메시지."
weight = 8
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지는 [작업](@/guide/operations/_index.md) 리본의 **Laser** 그룹에 있는 유일한 종류인 **레이저 프로파일**(레이저 프로파일)의 참조 문서입니다. 탭 자체와 클릭으로 선택되는 대상은 해당 페이지를 참조하고, 거부 메시지의 일반적인 의미는 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

길이 단위는 mm(인치 문서에서는 인치), 이송 속도는 mm/min(in/min), 시간은 초, 출력은 레이저 소스 최대 출력에 대한 백분율입니다.

파란색은 작업의 이동을, 회색은 공작물을 나타냅니다. 이 개략도는 생성된 NC 경로가 아니며 축척이 없습니다.

## 기계, 공구, 포스트 프로세서

**레이저 절단기.** Laser Profile(레이저 프로파일)에는 기계가 레이저 절단기인 셋업이 필요합니다(기계 종류 `laser`, [기계](@/guide/check-and-post/machines.md) 참조).

**레이저 헤드.** 공구는 **Laser head**이며, 그 지름이 커프 폭입니다. 스타터 카탈로그에는 `LZ-KERF-020`(0.2 mm 커프)가 있습니다. 다른 공구 종류는 거부됩니다("a laser profile mounts a laser head, not a ... - its diameter is the kerf width"(레이저 프로파일에는 다른 것이 아닌 레이저 헤드를 장착하며, 그 지름이 커프 폭입니다)).

**Grbl 1.1 Laser 포스트 프로세서.** 기본 제공되는 기계 템플릿 `Grbl laser cutter (template)`(**Laser cutting** 기계 모드)은 포스트 프로세서 `Grbl 1.1 Laser`를 지정하며, 레이저 절단기에 제공되는 포스트 프로세서는 이것 하나뿐입니다. 이 포스트 프로세서는 절단마다 피어싱 지점까지의 급속 이송, 일정 출력의 피어싱(피어싱 시간만큼의 `G4` 정지 시간을 포함한 `M3`, 피어싱 시간이 0이면 정지 시간 없음), 이어서 동적 출력의 절단(`M4`), 다음 급속 이송 전의 `M5`을 출력합니다. S 워드는 출력입니다. 포스트 프로세서 옵션 `maxPower`를 변경하지 않으면 최대 출력은 S1000입니다. 프로그램 헤더는 실행 전에 컨트롤에서 `$32=1`(레이저 모드)을 설정하고 `$30`을 해당 값으로 설정하라고 안내합니다.

포스트 프로세서는 다음을 해당 항목의 이름을 밝히며 거부합니다. 레이저 출력이 없는 섹션(밀링, 플라즈마 또는 워터젯 경로), 레이저 절단기가 아닌 기계, 주축 회전수, 절삭유, **In control** 보정(G41/G42), Z가 바뀌는 절단, 고정 사이클, 명시된 이동 거리를 벗어나는 절단입니다. 레이저 절단기에 다른 포스트 프로세서를 사용하면 이름을 밝히며 거부합니다. 소재 시뮬레이션은 레이저에 의한 재료 제거를 검사하지 않습니다.

## 레이저 프로파일

{{ <icon name="op-laser-profile" /> }} ![빔이 먼저 구멍 안쪽의 피어싱 지점에서 구멍을 절단한 다음, 스크랩의 피어싱 지점에서 판 윤곽을 절단하는 모습의 상면 뷰.](../../../operation-paths.svg#LaserProfile)

**용도:** 평평한 시트에서 레이저 빔으로 부품을 절단합니다. 윤곽마다 관통 절단을 한 번 하고, 커프를 폐기 쪽으로 오프셋하며, 리드는 스크랩에서 시작하고, 부품을 분리하는 외곽 윤곽보다 구멍을 먼저 절단합니다. 절단은 [Waterjet Profile(워터젯 프로파일)](@/guide/operations/operations-waterjet.md)과 같은 규칙을 따릅니다.

**선택 대상:** Geometry 탭에서 절단할 닫힌 윤곽과 열린 경로 구간을 선택합니다. 선택하지 않으면 모델의 관통 실루엣을 절단합니다. 배치한 DXF 프로파일 전체도 원본으로 사용할 수 있습니다. 스케치의 모든 체인은 그 배치를 거쳐 읽히고, 커프는 폐기 쪽(외곽 윤곽의 바깥, 구멍의 안)에 놓이며, 구멍을 먼저 절단합니다. 유효하지 않은 링은 이름을 밝히며 거부합니다. DXF 프로파일에서 선택한 체인은 여전히 이름을 밝히며 거부합니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 형상 | 커프 폭 | 레이저 헤드: 레이저 헤드의 지름 |
| 형상 | 보정 | 컴퓨터에서(오프셋 경로), 또는 컨트롤에서(G41/G42) |
| 형상 | 방향 | 외곽 CW, 구멍 CCW; 또는 반대: 외곽 CCW, 구멍 CW |
| 형상 | 열린 경로 구간의 커프 쪽 | 중심선 위 |
| 형상 | 원호를 직선으로 출력 | 꺼짐(켜면 직선 공차 0.01) |
| 높이 | 안전 거리 높이(빔 꺼짐) / 시트 상면 / 시트 하면 | 셋업에서 가져옴 |
| 패스 | 탭으로 고정 | 꺼짐 |
| 리드 인 / 리드 아웃 | 리드 형상 | 원호 |
| 리드 인 / 리드 아웃 | 리드 인 길이 / 리드 아웃 길이 | 2 / 1 |
| 이송 속도 | 절단 이송 속도 | 600 |
| 이송 속도 | 출력 | 50 % |
| 이송 속도 | 피어싱 시간 | 0.5 |

**커프.** 경로는 빔 중심입니다. 각 절단 이동은 폐기 쪽에서 부품으로부터 커프의 절반만큼 떨어집니다. 관통 절단은 시트 상면에서 한 번 하며, 깊이 단계는 없습니다.

**탭.** **Hold with tabs**는 부품을 시트에 붙잡아 두는 **Tab width**만큼의 절단하지 않은 틈을 남깁니다. **Automatic tabs**는 지정한 개수의 탭 또는 간격마다 하나의 탭을 각 외곽 윤곽 둘레에 날카로운 모서리를 피해 균등하게 배치합니다. 간격을 지정하면 두 탭 사이의 절단 길이는 그 간격을 넘지 않습니다. 탭을 모서리에서 옮겨야 하면 CamCraft가 탭을 하나 더 추가합니다. 탭 위치는 그 X, Y에 가장 가까운 윤곽에 적용됩니다. 윤곽 재정의는 그 점에 가장 가까운 윤곽에 별도의 자동 탭을 지정하거나 자동 탭을 없앱니다. **Suppress an automatic tab**(Passes 탭)은 지정한 점에서 탭 폭에 커프 반경을 더한 거리 이내에 있는, 그 점에 가장 가까운 자동 탭을 뺍니다. 나머지 탭은 제자리를 유지합니다. 어떤 자동 탭도 가리키지 않는 점, 또는 같은 자동 탭을 가리키는 두 점은 이름을 밝히며 거부합니다. MCP `edit_operation`은 `{"tabs": {"suppress": [[x, y]]}}`로 이 목록을 설정합니다. **Automatic tabs start offset**(Passes 탭)은 각 윤곽의 첫 번째 자동 탭을 윤곽의 가장 긴 변의 중간에서 절단을 따라 지정한 거리만큼 옮깁니다. 다른 탭은 그에 따라 이동하고, 개수는 그대로이며, 오프셋은 윤곽을 한 바퀴 돌아 이어집니다. 0(기본값)이면 탭은 원래 놓이던 위치에 배치됩니다. MCP `edit_operation`은 `{"tabs": {"start_offset": 10}}`로 이 값을 설정합니다.

**모서리 루프와 오버컷.** [Plasma Profile(플라즈마 프로파일)](@/guide/operations/operations-plasma.md)에서와 같이, 절단 방향이 지정한 각도 이상으로 꺾이는 외측 모서리에는 스크랩 안에 삼각형 또는 원호 루프를 넣을 수 있고, **overcut**은 닫힌 각 윤곽을 시작점을 지나 더 절단합니다. 이 기능은 MCP(`corner_loops` 및 `overcut`)로 설정하고, **In control** 보정에서는 거부되며, 커프를 고려하여 부품과 인접 부품을 기준으로 검사합니다. 공간이 없는 루프는 짧아지거나, 이름을 밝히며 거부합니다.

**출력.** 출력은 소스 최대 출력에 대한 백분율이며, 0보다 크고 100 이하입니다. 페이지는 이 범위를 벗어난 출력을 알려 주고, 명령은 이를 거부합니다.

**이송 속도.** 소스의 절단 데이터에서 재질과 시트 두께에 맞는 출력과 이송 속도를 지정하십시오. 기본값은 시작점일 뿐입니다.

**자주 발생하는 거부 메시지:** "laser profile: no contour to cut"(레이저 프로파일: 절단할 윤곽이 없습니다); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)"(레이저 프로파일: 출력이 소스 최대 출력에 대한 허용 범위 안에 있어야 합니다); "laser profile: the kerf width must be a positive number (it is ...)"(레이저 프로파일: 커프 폭은 양수여야 합니다); "laser profile: the sheet's bottom (...) stands above its top (...)"(레이저 프로파일: 시트 하면이 상면보다 위에 있습니다).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
