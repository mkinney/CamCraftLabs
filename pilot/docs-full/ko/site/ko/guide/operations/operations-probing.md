+++
title = "프로빙"
description = "프로브 작업: 무엇을 찾는지, 설정과 기본값, 프로그램에 기록하는 내용, 스타일러스를 보호하는 안전장치."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지는 [작업](@/guide/operations/_index.md) 리본의 **Drilling** 그룹에 있는 **Probe**에 대한 참조 문서입니다. 탭 자체와 클릭으로 선택되는 대상은 해당 페이지를 참조하고, 거부가 일반적으로 무엇을 의미하는지는 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하세요.

길이 단위는 mm(인치 문서에서는 인치), 이송 속도는 mm/min(in/min)입니다.

파란색은 작업의 이동, 주황색 점선은 접근과 후퇴, 회색은 공작물을 나타냅니다. 이 개략도는 생성된 NC 경로가 아니며 축척이 없습니다.

## 프로브

<!-- catalog:examples:start -->
**예제 사례**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![프로브가 표면에 접근하여 측정한 뒤 후퇴하는 뷰.](../../../operation-paths.svg#Probe)

**용도:** 스핀들 터치 프로브로 기계 위의 부품을 측정하여, 찾은 값으로 공작물 좌표계 오프셋을 설정하거나 부품을 모델과 비교해 검사합니다. 아무것도 절삭하지 않으며 소재를 제거하지 않습니다.

**공구.** 터치 프로브를 사용하며, 그 밖의 것은 거부됩니다: "a probe operation mounts a touch probe, not a ..."(프로브 작업에는 터치 프로브를 장착해야 합니다). 스타일러스 볼의 지름이 공구의 지름입니다.

**선택.** Geometry 탭에서 피처 하나를 선택하면 작업의 초깃값이 정해집니다. 선택하면 모드, 방향, 예상 접촉점이 기록되며, 실행 취소 한 번으로 모두 되돌립니다:

- 평평한 면: 면의 바깥쪽 법선을 마주 보는 방향으로 **Face** 터치;
- 직선 모서리: 모서리 아래의 측면에 **Edge** 터치;
- 코너: **Outside corner**, X 터치 한 번과 Y 터치 한 번;
- 둥근 수직 벽 또는 림: **Bore centre** 또는 **Boss centre**.

프로브가 제대로 터치할 수 없는 대상은 거부됩니다: "the picked face is not planar - a face touch needs a flat face"(선택한 면이 평면이 아닙니다. 면 터치에는 평평한 면이 필요합니다); "the picked face looks down - the stylus only descends in Z; probe it from a side"(선택한 면이 아래를 향합니다. 스타일러스는 Z 방향으로 내려가기만 하므로 측면에서 프로빙하세요); "the picked face stands ... off X, Y and Z - a probe touches along an axis"(선택한 면이 X, Y, Z에서 벗어나 있습니다. 프로브는 축을 따라 터치합니다); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall"(선택한 벽이 수직이 아닙니다(원뿔, 필렛 또는 기울어진 벽). 구멍이나 보스의 중심은 둥근 수직 벽에서 찾습니다).

| 탭 | 설정 | 기본값 |
|---|---|---|
| 형상 | 찾기 | 면(모서리, 바깥쪽 코너, 구멍 중심, 보스 중심, 직사각형 보스 / 웨브, 직사각형 포켓 / 슬롯) |
| 형상 | 터치 방향 | -Z (코너: X 및 Y 터치 방향, Y는 +Y) |
| 형상 | 반경(구멍 / 보스) | 10 |
| 형상 | X 방향 길이 / Y 방향 폭(직사각형) | 0 / 0 (0이면 해당 축을 건너뜀) |
| 형상 | 예상 접촉점 X / Y / Z | 0, 0, 0 (선택 시 설정됨) |
| 높이 | 안전 거리 높이(안전 평면) | 소재 상면 위 25 |
| 패스 | 접근 안전 거리 | 5 |
| 패스 | 프로브 거리 | 1 |
| 패스 | 후퇴 거리 | 1 |
| 패스 | 모서리 아래 깊이 / 코너 안쪽 거리 | 3 / 5 |
| 이송 속도 | 탐색 이송 속도 / 측정 이송 속도 | 300 / 30 |
| 기계 | 결과 | G54 설정(보고 후 정지, G54~G59 설정) |
| 기계 | 공차 | 0.5 |

각 터치는 빠른 탐색, 후퇴, 느린 측정용 재프로빙으로 이루어집니다. 중심은 마주 보는 벽 터치들의 평균입니다. **직사각형 보스**(또는 웨브)는 바깥에서 안쪽으로 X 방향 두 번, Y 방향 두 번 터치합니다. **직사각형 포켓**(또는 슬롯)은 중심으로 진입하여 바깥쪽으로 터치합니다. 크기가 0이면 해당 축을 건너뛰므로, 웨브나 슬롯은 한 축으로만 프로빙합니다. 직사각형에서는 프로빙한 각 축의 크기 오차도 얻습니다. 크기 오차는 두 트립 위치 사이의 거리에서 공칭 거리를 뺀 값입니다(스타일러스 볼의 영향은 상쇄됨). 양의 값은 피처가 더 크다는 뜻입니다. 크기 오차는 보고만 하며, **Tolerance**는 중심에 적용됩니다. **Probe distance**는 목적지가 아니라 예상 접촉점을 지나 탐색하는 한계입니다. 프로브는 접촉한 곳에서 정지하며, 그때까지 트립되지 않으면 알람이 발생합니다.

**기록하는 내용.** 포스트 프로세서는 각 터치를 프로빙(스킵) 이동으로, 후퇴를 스타일러스가 트립된 위치에서의 증분 이동으로, 터치 사이의 이동을 예상치 못한 접촉 시 정지하는 보호 이동으로 출력합니다. 그다음은 결과입니다. **Set G54..G59**를 사용하면 찾은 위치가 해당 공작물 좌표계 오프셋에 기록되고, **Report and stop**을 사용하면 아무것도 설정되지 않습니다. 어느 경우든 찾은 위치가 모델에서 **Tolerance**보다 더 벗어나면 프로그램이 메시지와 함께 정지하며, 아무것도 찾지 못한 터치는 알람을 발생시킵니다.

**Tormach(PathPilot) 프로그램이 보고하는 값.** 모든 값은 프로그램의 단위로 표시됩니다(G20 프로그램에서는 inch, G21 프로그램에서는 mm). 각 값에는 상태 표시에 단위를 알려 주는 `DEBUG` 줄이 있으며, 이 때문에 프로그램이 정지하지는 않습니다.

| 파라미터 | 찾기 | 값 |
|---|---|---|
| `#190`, `#191` | 모든 모드 | 검출된 각 축의 편차이며 X, Y, Z 순서입니다. 편차는 검출 위치에서 예상 위치를 뺀 값입니다. 구멍이나 보스는 X의 중심 오차(`#190`)와 Y의 중심 오차(`#191`)를 제공합니다 |
| `#192` | 구멍 중심(Bore centre), 보스 중심(Boss centre), X와 Y에서 프로빙한 직사각형 | X 지름(또는 크기) 오차: X 방향 터치로 측정한 지름에서 **Radius**의 두 배를 뺀 값이며, 직사각형은 측정한 길이에서 **Length in X**를 뺀 값입니다 |
| `#193` | 구멍 중심(Bore centre), 보스 중심(Boss centre), X와 Y에서 프로빙한 직사각형 | Y 지름(또는 크기) 오차이며, Y 방향 터치에 대해 같은 방식으로 구합니다 |

지름 오차가 양수이면 구멍이나 보스가 호칭 치수보다 큰 것입니다. 지름은 서로 마주 보는 두 트리거 위치 사이의 거리에 스타일러스 볼 지름을 더한 값(구멍) 또는 뺀 값(보스)입니다. 볼 지름은 프로브 공구의 지름입니다. 지름 오차는 보고만 합니다. 지름 오차에는 공차가 적용되지 않으며, 지름 오차 때문에 공작물 좌표계 오프셋이 바뀌는 일은 없습니다. 직사각형의 크기 오차는 마주 보는 두 터치에 걸친 같은 값이며, 해당 `DEBUG` 줄에도 `DIA ERROR`라고 표시됩니다. 한 축에서만 프로빙한 직사각형(웹 또는 슬롯)은 검출 축이 하나입니다. 편차는 `#190`이고 크기 오차는 `#191`입니다.

Fanuc, Haas, Sinumerik, Mazak, Doosan DNM, Tormach 포스트 프로세서는 프로빙을 출력합니다. Heidenhain과 Carvera 포스트 프로세서는 프로빙을 거부합니다. 프로빙 이동을 출력할 수 없는 포스트 스크립트는 거부되며, 거부 메시지에 그 이름이 표시됩니다("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"(프로빙: 이 포스트 스크립트는 onProbeMove를 정의하지 않아 프로빙(스킵) 이동을 출력할 수 없으므로 프로브 작업이 거부됨)). Tormach 포스트 프로세서는 구멍, 보스, 직사각형의 크기 오차를 보고합니다. 다른 포스트 프로세서는 중심만 설정하거나 확인합니다.

**안전 검사.**

- 모든 스타일러스 이동은 모델을 기준으로 검사합니다. 예상 접촉점 앞이나 뒤의 어느 위치에서든 볼이 부품에 볼 반경보다 가까워지면 스타일러스가 재료를 관통해 구동되는 것이므로, 파고듦(gouge)으로 표시되고 포스트 프로세서 출력이 보류됩니다. 모델링된 프로브 바디는 스타일러스 위쪽 부분도 검사합니다.
- 2 mm를 초과하는 프로브 거리는 경고로 표시됩니다("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)"(해당 이동의 프로브 거리: 탐색이 예상 접촉점을 지나 그 거리만큼 진행할 수 있으며, 이는 스타일러스의 신뢰할 수 있는 오버트래블을 넘음. 포스트 프로세서 출력은 보류되지 않음)).

**자주 발생하는 거부:** "the back-off must not exceed the approach clearance"(후퇴 거리는 접근 안전 거리를 초과할 수 없음); "probe feeds must be positive and the measuring feed no faster than the seek"(프로브 이송 속도는 양수여야 하며 측정 이송 속도는 탐색 이송 속도보다 빠를 수 없음); "an edge is probed along X or Y, not Z"(모서리는 Z가 아니라 X 또는 Y 방향으로 프로빙함); "a corner takes one X touch and one Y touch"(코너에는 X 터치 한 번과 Y 터치 한 번이 필요함); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off"(해당 반경의 구멍에는 스타일러스 볼과 후퇴를 위한 공간이 없음); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)"(직사각형 보스나 포켓에는 X 또는 Y 크기가 필요함. 값이 영이면 해당 축을 건너뜀); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off"(X 방향 폭이 해당 값인 포켓에는 스타일러스 볼과 후퇴를 위한 공간이 없음); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach"(안전 평면 Z가 프로빙 대상 피처의 상단에서 스타일러스 볼과 접근 거리만큼 떨어져 있지 않음); "the probe tolerance must be positive"(프로브 공차는 양수여야 함); "the work offset to set must be one of G54..G59"(설정할 공작물 좌표계 오프셋은 지정 범위 중 하나여야 함).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
