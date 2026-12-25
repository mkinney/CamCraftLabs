+++
title = "3D 밀링 작업"
description = "3D 밀링 종류별로 한 절씩, 용도, 주요 설정과 기본값, 선택 대상, 가장 자주 접하게 될 거부 메시지를 설명합니다."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지는 [작업](@/guide/operations/_index.md) 리본의 **Milling 3D** 그룹에 있는 종류인 3D Pocket(포켓), 3D Finish(정삭), 디버링(Deburr)에 대한 참조 문서입니다. 탭 자체와 클릭으로 무엇이 선택되는지는 해당 페이지를 참조하고, 거부 메시지의 일반적인 의미는 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

길이 단위는 mm(인치 문서에서는 인치)이고, 이송 속도 단위는 mm/min(in/min)입니다. 아래 기본값은 새로 만든 작업의 초기값입니다. 이송 속도 1200, 플런지 이송 속도 300, 하향 절삭 켜짐, 안전 거리 높이는 소재 상단 위 25, 가공 상단은 모델 상단, 가공 하단은 모델 하단, 절입 깊이 5, 스텝 오버 3. 종류를 변경한 작업은 기존의 수치를 그대로 유지합니다. 공구를 지정하여 새로 만든 3D Pocket(포켓)은 진입 헬리컬 크기를 0.4 x 공구 반경으로 정하며, 0.01 mm 단위로 반올림하고 공구 반경 이하로 제한합니다. 공구가 없으면 초기 헬리컬 반경은 1입니다.

세 가지 종류는 모두 모델 자체를 기준으로 작동합니다. 가공 영역은 위에서 본 모델의 그림자이며, 레벨, 표면, 모서리는 모델의 패싯에서 얻습니다. 디버링(Deburr)은 아래에 설명한 대로 체인을 선택하여 대상 모서리를 좁힐 수 있습니다. 3D 포켓과 3D Finish(정삭)은 Geometry 탭의 경계 설정(containment, 오프셋, 추가 경계)을 사용하여 더 작은 영역을 가공할 수 있습니다. **3D Pocket**은 **Do not touch**로 지정한 보호 면과 모서리도 지원합니다(모든 절삭, 진입, 쉘 리프트, 잔삭 패스, 급속 이송 연결에서 설정된 **Clearance**에 **Stock to leave**를 더한 간격만큼 날 홈, 섕크, 공구 홀더가 떨어지도록 유지하며, 선택되어 있는 동안 뷰포트에 강조 표시됩니다). 디버링에는 경계로 제한할 영역이 없습니다.

**호환되지 않는 파일 변경:** Do not touch 보호는 프로젝트 형식 버전 73을 사용합니다. 버전 72 이하만 읽는 빌드는 보호를 버리고 여는 대신 새 파일을 거부합니다. 이전 프로젝트는 보호 항목이 비어 있는 상태로 열립니다. 이전 빌드가 필요하면 이전 사본을 보관해 두십시오.

부품 정렬 밀링 셋업에서는 **3D Pocket**, **3D Adaptive**, **3D Finish**가 모델, 높이, 영역 설정 항목을 해당 셋업의 좌표계에서 읽습니다. 여기에서는 선택한 원본 면과 경계 설정 항목이 지원됩니다. 이것이 작업 평면 틸팅이나 그 밖의 검증되지 않은 종류를 사용할 수 있게 하는 것은 아닙니다. 이러한 항목은 여전히 해당 항목을 명시한 거부 메시지가 표시됩니다. [셋업](@/guide/set-up/setups.md)을 참조하십시오.

모든 종류는 공구를 검사합니다. 3D Pocket(포켓)은 플랫 엔드밀, 볼 커터 또는 불노즈로 절삭하고, 3D Finish(정삭)은 볼 커터로(또는 Waterline 패턴에서만 플랫 엔드밀이나 불노즈로), 디버링(Deburr)은 모따기 커터로 절삭합니다. 잘못된 공구는 그 이름을 명시한 메시지("'<tool>' is a <kind>; a <operation> operation cuts with a ...")와 함께 거부되며, 적합한 공구가 없는 문서에는 공구 라이브러리에 공구를 추가하라는 안내가 표시됩니다.

파란색은 작업의 이동, 주황색 점선은 접근과 후퇴, 회색은 공작물을 나타냅니다. 이 개략도는 생성된 NC 경로가 아니며 축척이 없습니다.

<a id="3d-pocket"></a>

## 3D Pocket(포켓)

<!-- catalog:examples:start -->
**예제 사례**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![3D 모델 주위의 연속된 레벨에서 수행하는 황삭 패스를 보여 주는 뷰.](../../../operation-paths.svg#Pocket3D)

**용도:** Top Z에서 Bottom Z까지 3D 부품을 레벨별로 황삭합니다. 각 레벨에서 공구는 그 위로 솟아 있는 재료의 주위를 제거하므로, 레벨은 하나의 평평한 바닥면이 아니라 모델의 형상을 따릅니다. 부품이 3D 형상이면 2D Pocket(포켓) 대신 이것을 선택하고, 3D Finish(정삭)에서 제거할 소재를 남겨 두십시오.

**선택 대상:** 필요 없습니다. 모델 전체의 주위를 황삭합니다. 프로그램에서 이 작업보다 앞에 있는 작업은 반영됩니다. 즉, 그 작업들의 재료가 아직 남아 있는 곳만 절삭합니다.

모델 전체 황삭 경로는 모델의 실루엣에서 멀리 벗어난 소재를 포함하여 소재 윤곽까지 제거합니다. 한쪽이 열린 노치에서는 공구 반경만큼의 돌출부가 남지 않도록 열린 모서리를 지나서까지 가공합니다. 다른 부품은 계속 보호되며, 다른 부품을 절삭하는 경로는 경고를 발생시키고 포스트 프로세서로 출력할 수 없습니다. 선택한 영역과 경계로 제어되는 영역은 지정된 한계를 유지합니다. **3D Adaptive**는 이와 동일한 황삭 경로를 적응형 전략으로 사용합니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 절입 깊이 | 5 |
| 높이 | 안전 거리 높이 아래에서 홉(후퇴 Z) | 꺼짐: 모든 연결 이동이 안전 거리 Z까지 상승 |
| 패스 | 스텝 오버 | 3 |
| 패스 | 정삭 여유 | 0 |
| 패스 | 전략 | Auto (Zigzag, Waterline, Adaptive, Offset rings(오프셋 링)) |
| 패스 | 패스 시작 위치 | Auto (Inside, Outside: Waterline, 오프셋 링, Adaptive 대체 레벨에서 읽음) |
| 패스 | 최적 부하(D의 %) | 약 14.6(Adaptive와 오프셋 링에서 사용) |
| 패스 | 방식(Adaptive만 해당) | 나선(트로코이드) |
| 패스 | 오프셋 쉘 | 꺼짐 |
| 패스 | 잔삭 황삭 | 꺼짐 |
| 패스 | 이송 속도 최적화 | 꺼짐 |
| 리드 인 / 리드 아웃 | 진입 | 헬리컬, 공구 크기에 맞춘 반경(공구가 없으면 1). 플런지, 램프, 원호도 사용 가능 |
| 리드 인 / 리드 아웃 | 패스 사이 / 레벨 사이 | 내린 상태 유지 / 안전 거리 평면 |

Adaptive는 각 레벨을 일정한 부하로 계획합니다. 플래너가 거부한 레벨은 오프셋 링으로 절삭되며, 경로에 이 사실이 표시됩니다. 이러한 레벨은 **Pass starts at**에서 지정한 위치(Inside 또는 Outside)에서 링을 시작합니다. Auto인 경우에는 오프셋 링의 순서를 유지하며, 경로 노트에 어느 쪽인지 표시됩니다. Adaptive에서는 **Method**로 나선 또는 트로코이드를 선택합니다. 트로코이드는 해당 레벨의 영역 안에 머무는 루프로 각 레벨을 제거합니다. 루프는 자체 보링 헬리컬로 진입하고 후퇴 평면 위에서 연결되므로, 트로코이드 레벨에서는 Entry 설정과 연결 설정을 읽지 않습니다. 루프로 절삭할 수 없는 레벨은 나선 계획으로 절삭되며, 경로에 해당 Z가 표시됩니다. 오프셋 쉘과 잔삭 황삭은 오프셋 링을 유지합니다. **Offset shells**를 사용하면 링이 레벨 사이에서 모델의 표면을 따라가므로, 가파른 벽이 계단 모양이 아니라 워터라인처럼 절삭됩니다. **Rest roughing**은 레벨 가공 후 남는 부분을 위해 절반 간격의 마무리 레벨들을 추가합니다. **Feed optimization**는 절삭 부하가 큰 구간의 속도를 프로그램된 이송 속도보다 낮춥니다(그보다 높이지는 않습니다).

**가장 넓은 스텝 오버.** 공구 끝이 깎아 내는 폭보다 넓은 스텝 오버를 사용하면 Zigzag와 Auto의 행 사이에 돌출부가 남거나, Waterline(등고선 가공)의 링 가운데에 기둥이 남습니다. 따라서 한계는 공구 끝의 형상에 따라 다르며, 링에서는 행에서의 스텝 오버의 절반까지만 허용됩니다.

| 도구 | Zigzag 및 Auto | Waterline(등고선 가공) |
|---|---|---|
| 직각 엔드밀 | 지름 | 직경의 절반 |
| 불노즈 | 평평한 부분(지름에서 코너 반경의 두 배를 뺀 값)과 지름의 0.6배 중 큰 값 | 그 값의 절반 |
| 볼 커터 | 지름의 0.6배 | 지름의 0.3배 |
| 리드각이 90도 미만인 인덱서블 밀 | 끝부분의 평평한 부분: 45도 페이스 밀의 경우 48.4 mm(표기 지름은 60 mm) | 끝부분의 평평한 부분의 절반: 24.2 mm |

볼 엔드밀이나 코너 반경이 큰 불노즈 엔드밀은 한계값에서 높이가 최대 자기 지름의 십분의 일인 돌출부를 남깁니다.

이보다 넓은 스텝 오버는 이를 명시한 메시지와 함께 거부됩니다("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (스텝 오버 때문에 공구가 닿지 못하는 띠가 남으며, 해당 전략에 허용되는 최댓값이 있음)). Rotary Offset(로터리 오프셋)과 Multi-Axis Rough(다중 축 황삭)에도 같은 한계가 적용됩니다.

**3D Adaptive**가 오프셋 링으로 대체되면 **Adaptive fell back to Offset rings** 경고가 발생하며, 대체된 레벨(및 영역)마다 하나씩 셉니다. 작업 페이지의 상태에는 경고 아래에 각 대체 노트가 나열됩니다. 노트에는 각 영역과 적응형 플래너가 그 영역을 절삭할 수 없었던 이유가 표시됩니다. 예를 들어 오프셋 쉘은 적응형 계획의 들어 올려 복귀하는 이동이 평면에서 검증되기 때문에 오프셋 링을 유지합니다. 이 대체 경고는 참고용입니다. 링은 여전히 검증을 거치므로 **포스트 프로세서 출력은 보류되지 않습니다**. 충돌 또는 과절삭(gouge) 경고는 여전히 포스트 프로세서 출력을 차단합니다. 계획을 변경하려면 표시된 영역을 확인하고 전략이나 파라미터를 조정한 다음 다시 생성하십시오.

**남은 소재 옆의 연결 이동.** 앞선 작업이 벽에 소재를 남긴 곳(예: 정삭 여유가 있거나, 공구가 너무 굵어 코너에 들어가지 못한 경우)에서는 그 벽 옆으로 내려가는 연결 이동이 남은 소재를 급속 이송으로 관통하지 않습니다. 남은 소재 바로 위까지 급속 이송으로 내려간 다음, 같은 직선상에서 플런지 이송 속도로 계속 내려갑니다. 볼 커터나 불노즈 공구에서는 공구의 코너도 함께 고려합니다. 둥근 코너가 벽 옆의 남은 소재를 스윕하며 지나가게 되는 급속 이송도 같은 방식으로 이송 속도를 적용해 이동합니다. 경로 주석에 이 내용이 표시되며, Verify는 이러한 소재를 관통하는 급속 이송이 프로그램에 아직 남아 있으면 그 이름을 명시하여 거부합니다.

**흔한 거부 메시지:** "nothing to cut: the model fills the pocket at every level"(절삭할 것이 없음: 모든 레벨에서 모델이 포켓을 채움); "nothing left to cut - the operations ahead in the program already machined this area"(절삭할 것이 남지 않음 - 프로그램의 앞선 작업이 이 영역을 이미 가공함); "helix radius must be positive and at most the tool radius"(헬리컬 반경은 양수이고 공구 반경 이하여야 함); "optimal load must be in (0, 50] % of the tool diameter"(최적 부하는 공구 지름 대비 허용 백분율 범위 안이어야 함); "retract plane sits inside the material"(후퇴 평면이 재료 내부에 있음).

공간은 남아 있지만 커터가 들어갈 수 없는 경우, 거부 메시지에 공구 지름과 정삭 여유가 표시됩니다. 작업에서 허용되는 경우에만 더 작은 공구를 사용하거나 여유량을 줄이십시오. 이는 모델이 모든 레벨을 채워 제거할 대상이 없는 경우와는 다릅니다.

직립 3D Pocket을 생성하기 전에 CamCraft는 더 굵은 섕크나 공구 홀더가 **Bottom of Part Z**에서 재료에 닿는지 확인합니다. 접촉만 해도 거부됩니다. 메시지에는 공구와 해당 섕크 또는 홀더 구간이 표시됩니다. Bottom of Part Z(파트 하단 Z)를 올리거나 유효장이 더 긴 공구를 사용하십시오. 이 보수적인 깊이 검사는 측면의 여유 공간이나 앞서 제거된 재료를 인정하지 않으므로, 깊은 가공은 측면에 안전 거리가 있어 보이는 곳에서도 거부될 수 있습니다.

3D Pocket은 시작점과 종료점을 지정할 수 있습니다. 각 레벨은 첫 번째 링에서 시작점에 가장 가까운 지점으로 하강합니다. 지그재그 행은 시작점에 더 가까운 끝에서 시작합니다. 작업은 마지막 링에서 종료점에 가장 가까운 지점에서 끝납니다. 불가능한 선택은 그 이름을 명시하여 거부됩니다. Adaptive와 Rest roughing(잔삭 황삭)은 이 점 선택을 그 이름을 명시하여 거부합니다.

Adaptive에서 원형 레벨은 짧은 나선 경로를 사용합니다. 윤곽의 오프셋 반올림 노이즈 때문에 계획이 세 배나 길어지는 일은 더 이상 없습니다.

잔삭 작업(3D Pocket, Multi-Axis Rough, 잔삭 2D Pocket 또는 2D Adaptive)은 백그라운드 작업에서 앞선 작업들을 시뮬레이션합니다. 작업이 준비되는 동안에도 GUI와 MCP 호출은 계속 응답합니다.

Retract Z(후퇴 Z) 또는 Clearance Z(안전 거리 Z)를 넘어 건너뛴 뒤 레벨 안에서 패스가 다시 시작될 때(예: 아일랜드 반대편), CamCraft는 그 깊이 또는 그보다 더 깊은 곳에서 앞서 실행된 직선 절삭 이동이 재시작점 위를 이미 지나가 공구 원판 전체가 비어 있음을 증명하는지 확인합니다(원호는 원판 전체가 비어 있음을 증명하지 않습니다). 원판 전체가 비어 있다고 증명되지 않고 **Entry**가 **Plunge**가 아니면, CamCraft는 앞선 이동을 가로지르거나 솔리드에 플런지하지 않으면서 다음 하강 방법을 순서대로 시도합니다. 위쪽 절삭 평면에서 시작하는 작업 자체의 **Entry**(**Helix**, **Ramp** 또는 **Arc**), 패스를 따라가는 지그재그 램프(주석 `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`), 직선 플런지(주석 `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). **Entry**가 **Plunge**이고 센터 커팅 공구를 사용하는 경우나 원판 전체가 비어 있다고 증명된 경우에는 재시작 시 주석 없이 플런지합니다.

공구의 **Centre cutting (may plunge into solid)** 설정이 꺼져 있으면, 레벨 안에서 패스를 다시 시작할 때 그 깊이 또는 그보다 더 깊은 곳의 앞선 절삭 이동이 공구의 중심부(재시작 축에서 공구 반경의 절반, 또는 공구 지름의 사분의 일 이내)를 비웠는지도 확인합니다. 중심부가 아직 솔리드 안에 있으면 CamCraft는 **Helix** 또는 첫 번째 절삭을 따라가는 지그재그 램프를 시도하고, 둘 다 들어가지 않으면 작업의 이름을 명시하여 거부합니다(`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). 앞선 절삭이 중심부를 비운 경우에도 CamCraft는 먼저 간섭 없는 **Helix** 또는 **Ramp**를 시도합니다. 둘 다 들어가지 않으면 작업을 거부하지 않고, 비워진 중심부 위로 플런지하며 다음 주석을 남깁니다: `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**선택한 면이 제거 영역을 제한합니다.** 면을 선택한 3D Pocket은 선택한 면의 투영 영역만 제거합니다. 이 투영 영역은 3D Finish가 찾는 것과 같은 방식으로 찾으며, 가공 영역을 벗어나는 부분은 제외됩니다. 제거 영역을 제한할 수 없는 선택은 모델 전체로 해석하지 않고 그 이름을 명시하여 거부합니다. 해당하는 경우는 면이 없는 경우, 공구축을 따라 볼 때 모서리만 보이는 벽, 여러 모델에 걸친 선택, 가공 영역 밖의 투영 영역입니다. 아무것도 선택하지 않았거나 객체 전체를 선택한 3D Pocket은 모델 전체를 제거합니다. 부품 가장자리로 열린 포켓은 2D Pocket처럼 열린 가장자리를 지나서까지 절삭합니다. 공구보다 좁은 노치는 그 이름을 명시하여 거부합니다.

**센터 커팅이 아닌 공구(페이스 밀).** CamCraft는 다음 순서로 각 레벨에 진입합니다. 부품에서 떨어진 빈 공간에서 내려간 뒤 옆에서 이송 속도로 진입하고, 그렇지 않으면 램프로 진입하며, 금속에는 절대 플런지하지 않습니다. 모델 전체를 가공하는 3D Pocket은 이러한 모든 공구에 대해 Adaptive 계획, 그리고 **Outside**에서 시작하는 Offset rings(오프셋 링)와 Waterline에서 소재 바깥의 빈 공간에 플런지하여 각 레벨에 진입합니다. **Stock to leave**는 이 빈 공간 띠를 넓히므로, 정삭 여유를 남기는 경우에도 레벨은 여전히 빈 공간에서 진입합니다. 레벨 안에서 들어올린 뒤 패스를 다시 시작할 때는, 먼저 앞선 직선 절삭의 끝점 중 공구 지름 하나 이내에서 가장 가깝고 원판 영역이 이미 비워진 곳으로 내려간 다음 거기서부터 이송 속도로 진입합니다. 그러한 끝점이 증명되지 않으면 위의 진입 규칙이 그대로 적용됩니다. 이음 또는 재시작 연결 이동은 해당 레벨 깊이에서 이미 이송 속도로 지나간 경로를 절대 가로지르지 않습니다. 또한 같은 프로그램의 앞선 작업(또는 작업 자체의 잔삭 구간의 거친 패스)이 공구 원판 아래를 모두 제거한 곳에서는 공구가 플런지할 수 있습니다. 따라서 황삭 후 정삭하는 페이스 밀은 황삭으로 소재가 제거된 곳에서 위에서부터 램프로 내려가지 않고 곧바로 내려갑니다.

**Outside**에서 시작하는 Offset rings(오프셋 링) 및 Waterline 레벨에서, 소재 옆의 빈 공간이 닿는 링은 옆에서 진입합니다. 공구는 램프나 헬리컬 대신 소재 옆의 빈 공간에서 내려간 다음, 가장 가까운 소재 가장자리에서 직선으로 리드인합니다. 이 리드는 소재 윤곽 전체에 대해 간섭이 없다고 증명되고 해당 레벨 자체의 절삭을 가로지르지 않는 경우에만 사용됩니다. 그렇지 않으면 링은 위의 진입 방식을 유지합니다. 이 레벨들의 링은 많은 짧은 직선이 아니라 피팅된 원호로 포스트 출력됩니다.

**Entry positions (pre-drilled)** 옵션을 켜면, 일반 레벨 단계의 각 레벨은 같은 셋업에서 앞서 실행되는 Drill 작업의 증명된 드릴 구멍으로 곧바로 플런지합니다. [사전 드릴 진입](@/guide/operations/operations-2d.md#pre-drilled-entry)을 참조하십시오.

![곡면 돔 표면 위의 소재를 제거하는 CamCraft 3D 포켓 황삭 워터라인 레벨](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**예제 사례**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![곡면을 따라가는 평행 정삭 패스의 뷰.](../../../operation-paths.svg#Finish3D)

**용도:** 볼 커터로 3D 표면을 명시된 공차까지 정삭합니다. 하나의 작업 종류에 모든 정삭 패턴이 들어 있으므로, 가공할 지형에 따라 패턴을 선택하십시오. 3D Pocket으로 부품을 황삭한 뒤에 사용하십시오.

**선택:** 필요 없습니다. 경로가 모델 전체를 덮습니다. Boundary(경계) 설정을 사용하면 모델 전체 경로가 해당 영역으로 잘리며, 안전 거리 평면을 거쳐 영역에서 빠져나갔다가 다시 진입합니다.

**Geometry > Boundary > Boundaries**의 **Do not touch**는 3D Finish에서 모델의 면이나 모서리 체인도 보호합니다. **Pick protected**를 선택하고, 항목을 선택한 다음, **Done**을 선택하고, **Clearance**를 설정한 뒤 **Apply**를 누르십시오. CamCraft는 전체 공구 어셈블리(날부, 섕크, 공구 홀더)가 절삭 깊이부터 안전 거리 평면까지 간섭 없이 유지되도록 정삭 영역을 제한합니다. Clearance(안전 거리)는 양수인 **Stock to leave**에 더해집니다. 최종 검사에는 절삭, 진입, 들어올리기, 급속 이송 연결이 포함됩니다. 안전하지 않은 경로는 거부되며 포스트 프로세서로 출력할 수 없습니다. 작업이 선택되어 있는 동안 보호 항목은 강조 표시된 상태로 유지됩니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 상단 Z / 하단 Z | 모델 상단 / 모델 하단: 첫 번째 링의 평면과 마지막 레벨의 평면 |
| 높이 | 안전 거리 높이 아래에서 홉(후퇴 Z) | 꺼짐 |
| 패스 | 패턴 | 평행 |
| 패스 | 커습 높이 | 0.05 |
| 패스 | 현 공차 | Auto: 커습 높이의 사분의 일 |
| 패스 | 스텝 오버 | Auto: 커습 높이와 공구로부터 커습 법칙에 따라 계산 |
| 패스 | 최소 스텝 | 자동 |
| 패스 | 라인 간 램프 / 링 진입 램프 | 끔 / 끔 |
| 패스 | 램프 각도(램프 사용 시) | 45° |
| 패스 | 급경사부 스텝 오버(Steep and shallow 전용) | 자동 |
| 패스 | 기준 볼(Pencil 전용) | None: 모든 오목한 코너 |
| 이송 속도 | 경계 패스 먼저(Parallel 전용) | 꺼짐 |
| 이송 속도 | 경계 이송 속도(경계 패스 사용 시) | Auto: 작업의 이송 속도 |

**Boundary pass first**는 Parallel 래스터의 라인을 가공하기 전에, 래스터 가장자리를 따라 **Boundary feed** 이송 속도로 한 번의 패스를 절삭합니다. 그러면 각 라인은 이 패스가 이미 절삭한 재료에서 시작하므로 자신의 스텝 오버만큼만 가공합니다. 이 패스는 래스터 라인을 둘러싼 직사각형을 따라갑니다. 다음과 같은 제한이 있습니다:

- Parallel 패턴에서만 작동합니다. 확인란이 켜져 있는 동안에는 다른 모든 패턴이 거부됩니다.
- 볼 공구가 필요합니다. 확인란이 켜져 있는 동안에는 플랫 엔드밀이나 불노즈가 거부됩니다.
- 직사각형은 라인이 절삭하는 영역의 가장자리여야 합니다. 원형 또는 L자형 영역이나, 영역의 변에서 틀어진 방향은 거부됩니다. 패스가 가장자리의 일부를 절삭하지 않은 채 남기게 되기 때문입니다. 메시지에는 패스가 도달하지 못하는 점이 표시됩니다.
- 확인란이 켜져 있는 동안에는 시작점과 종료점이 거부됩니다.
- 경계 설정, 선택한 면, **Do not touch** 항목은 다른 모든 이동과 마찬가지로 이 패스를 잘라 냅니다. 패스는 이들이 만드는 가장자리를 따라가지 않습니다. 이들이 래스터 안쪽까지 파고들면 확인란이 켜져 있는 동안에는 작업이 거부됩니다. 해당 제한을 완화하거나 확인란을 끄십시오.

이 패스 없이 작업을 생성하려면 확인란을 끄십시오.

**Chord tolerance**(현 공차)는 맞춰 넣은 직선과 원호가 모델을 따를 때의 오차를 제한합니다. 이는 패스 간격을 조절하는 **Cusp height**와는 별개입니다. Pencil, Corner, Geodesic은 이 설정을 사용하지 않으므로 이들에서는 해당 행이 숨겨집니다.

완만한 영역의 패스 다음에 벽 링을 추가하는 패턴에서는 **Passes > Steep flanks**의 기본값이 **Waterlines**입니다. 45°보다 가파른 측면의 링을 건너뛰려면 **Leave uncut**(`waterlines: false`)을 선택하십시오. 작업은 가파른 측면이 절삭되지 않은 채 남는다고 경고합니다. 다음 작업 전에 남은 소재를 확인하십시오. 완만한 영역의 절삭이 없으면 생성 시 작업이 거부됩니다. Waterline, Blend, Morph는 링이 반드시 필요합니다.

**Fill openings**는 기본값이 **Off**입니다. 경로는 구멍까지 포함하여 모델을 그대로 따릅니다. 폭을 지정하면, 그 폭의 원판이 들어갈 수 없는 닫힌 구멍과 포켓은 가장자리 높이에서 덮개로 덮이므로, 패스는 그 위를 지나가고 해당 벽은 절삭되지 않은 채 남습니다. 덮개는 개구부를 가로질러 주변 표면을 따라가므로 그 위에서 패스가 매끄럽게 유지됩니다. 가장자리가 너무 높거나 너무 넓거나 점이 너무 적어 그러한 피팅을 할 수 없으면 개구부에는 평평한 덮개가 유지되며, 경로 노트에 그런 개구부가 몇 개인지 표시됩니다. 과절삭 검사는 여전히 실제 모델을 사용합니다. Geodesic, Pencil, Corner는 개구부를 채울 수 없으며 해당 항목 이름을 명시한 메시지와 함께 거부됩니다. **Fill openings**를 해제하거나 다른 패턴을 선택하십시오.

**Ramp ring entries**가 켜져 있으면, 만들 수 없는 링 램프가 있을 때 작업이 거부됩니다. 직선 플런지로 대체하지 않는데, 그 플런지가 남은 소재를 피한다는 것을 입증할 수 없기 때문입니다. 거부 메시지에는 거부된 램프의 높이가 표시됩니다("ramp entry at z ... refused"). 간섭이 없음이 입증된 접근 방법이나 다른 정삭 전략을 사용하십시오.

**Gap link**(`gap_link`)는 3D Finish가 표면 가공 구간 사이의 틈을 건너는 방식을 선택합니다. 기본값인 **Jump**는 후퇴하여 뛰어넘는 동작을 유지합니다. **Straight**는 구간 끝의 공구 팁 높이에서 이송 속도로 잇는 연결을 시도하고, 볼이 쓸고 지나가는 형상을 모델과 대조하여 검사합니다. 그 직선이 모델을 절삭하게 되는 곳에서는 CamCraft가 Jump 연결을 유지합니다. 따라서 Straight는 모든 틈을 이송 속도로 끊김 없이 건너는 것을 보장하지 않습니다. 이 선택은 래스터 구간에 적용되며, 지오데식 링은 뛰어넘는 동작을 유지합니다. 이전 프로젝트는 Jump를 유지합니다.

**Hop below clearance (Retract Z)** 옵션이 켜져 있으면, 같은 레벨에 있는 두 링 사이의 연결은 후퇴 높이에서 이동합니다. CamCraft는 볼이 쓸고 지나가는 형상으로 그 연결을 모델과 대조하여 검사합니다. 연결이 모델에 닿게 되면 대신 안전 거리 높이에서 이동합니다. 그 연결의 높이만 바뀝니다. 모델에 닿지 않는 연결은 후퇴 높이를 유지합니다. 다음 링으로의 하강은 그 연결이 사용하는 높이에서부터 검사합니다.

볼 커터에는 절입 깊이가 없습니다. 레벨은 2 x sqrt(공구 반경 x Cusp height)만큼씩 내려가므로, 볼 아래의 커습은 대략 Cusp height가 됩니다(Cusp height가 거칠면 조금 더 큽니다).

**플랫 엔드밀 또는 불노즈(Waterline 전용).** Waterline 패턴을 선택하고 **Stepdown**을 지정하십시오. Top에서 Bottom까지의 모든 레벨은 커터의 실제 형상으로 계획한 직선 이동으로 부품을 한 바퀴 도는 완전한 루프로 절삭되므로, 레벨 사이의 완만한 영역에는 단차 자국이 남습니다. 공구는 모델과 소재의 상단 위 1 mm보다 낮은 곳에서는 급속 이송하지 않으며, 거기서부터는 이송 속도로 내려가고 올라옵니다. 레벨은 볼 커터의 경우와 마찬가지로 가져온 메시를 기준으로 계획하고 그 메시와 대조하여 검사합니다. 기본 STEP 메시는 실제 표면보다 최대 0.005 mm 안쪽에 있을 수 있으므로, 메시를 침범하지 않는 경로도 CAD 형상 안으로 최대 그만큼 들어갈 수 있습니다. Verify는 실제 커터로 이 절삭의 과절삭을 검사하고 남는 소재를 측정합니다. 레벨 사이의 단차 자국은 커습 노트로 표시되며 포스트 프로세서 출력을 막지 않으므로, 문제없는 Waterline은 포스트 프로세서로 출력됩니다. 커터보다 좁은 코너에 남는 소재는 메시지에 명시되며("... mm left near move <n> where the flat or bull-nose cannot form the model") 포스트 프로세서 출력을 막습니다. 반경이 코너에 맞는 공구를 사용하십시오. 그 밖의 모든 패턴은 이 공구들을 이름을 명시하여 거부합니다. Fill openings, 램프 진입, 직선 틈 연결, 직접 지정한 현 공차, 영역 컨트롤 항목, 선택한 면, 'Do not touch' 항목, 시작점 또는 종료점 선택도 이 공구들에서는 해당 항목 이름을 명시하여 거부됩니다.

![볼 커터로 구형 돔 위를 매끄럽게 지나가는 CamCraft 3D 평행 정삭 패스](../../../images/guide/op-3d-finish-parallel.png)

Pattern 목록 순서에 따른 패턴은 다음과 같습니다.

- **Waterline:** 벽에만 수평 링을 만듭니다.
- **Parallel**, **Parallel - multi**, **Scallop:** 먼저 평탄한 영역에 직선 패스를 만들고(한 축 방향, 두 축 방향 또는 대각선 방향), 그다음 링이 벽을 담당합니다. **Ramp**는 경사 진입이 항상 켜져 있는 Parallel입니다.
- **Radial**, **Spiral**, **Morphed spiral:** 각각 중심을 지나는 현, 안쪽으로 나선형으로 감겨 들어가는 하나의 곡선, 또는 아래쪽 경사에 따라 간격을 정한 그 곡선입니다.
- **Contour**, **Project:** 모델 윤곽의 동심 루프, 또는 그 윤곽을 모델 표면에 놓이도록 올려 투영한 것입니다.
- **Steep and shallow:** 링은 완만한 영역에 들어가지 않으며, 벽에는 별도의 간격(Steep stepover, 가파른 영역의 스텝 오버)이 적용됩니다.
- **Blend:** 직선 패스는 평탄한 영역을 맡고, 링은 30도를 넘는 영역의 모든 구간을 맡습니다. 따라서 45도까지의 띠 영역은 양쪽 모두가 절삭하며, 경계의 계단 모양은 깎여 없어집니다.
- **Flat:** 바닥면만 가공합니다.
- **Pencil**, **Corner:** 각 오목 코너를 따라가며, 더 굵은 기준 볼(Pencil) 또는 작업 자체의 볼(Corner)이 그곳에 남기는 부분을 정리합니다.
- **Geodesic:** 모델의 열린 가장자리에서 표면을 따라 바깥으로 진행하는 링입니다. 닫힌 솔리드에는 열린 가장자리가 없으므로 거부됩니다.
- **Morph:** 워터라인 링에 더해, 각 레벨 쌍의 중간에 가이드를 하나씩 추가합니다.
- **Flow:** 표면 자체의 결을 따라가는 라인 패스입니다. 결이 없는 영역에서는 직선 래스터가 됩니다.

**흔한 거부 메시지:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."(볼 커터 공구가 필요한데 해당 공구는 다른 종류임); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose"(플랫 엔드밀임: Parallel 패턴은 볼 커터로 절삭하므로, Waterline 패턴을 선택해 절입 깊이를 지정하거나 볼 커터를 사용해야 함); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown"(플랫 엔드밀을 사용하는 Waterline은 지정한 양만큼 내려가므로 절입 깊이를 설정해야 함); "3D finish tolerance ... mm reaches the scallop ceiling"(정삭 공차가 커습 상한에 도달함); "no surface reaches within one ball radius of the requested depths"(요청한 깊이에서 볼 반경 하나 이내에 닿는 표면이 없음); "... needs ... levels (cap ...): refine the spacing or the tolerance"(필요한 레벨 수가 상한과 관련됨: 간격이나 공차를 조정해야 함); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance"(래스터에 필요한 선 수가 상한과 관련됨: 스텝 오버나 공차를 넓혀야 함); "geodesic needs an open boundary to march from - this model is a closed shell"(지오데식은 출발할 열린 경계가 필요한데 이 모델은 닫힌 쉘임); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths"(평면 영역 정삭에서 프로그램한 깊이 안에 평탄도가 공차 이내인 바닥면을 찾지 못함); "pencil reference diameter ... does not exceed the op's ball"(pencil 기준 지름이 작업의 볼보다 크지 않음).

3D Finish에는 시작점과 종료점을 지정할 수 있습니다. 이 두 점은 절삭이 시작되는 Parallel 래스터의 코너와 마지막 패스가 끝나는 코너를 선택합니다. 래스터가 지킬 수 없는 선택은 해당 항목 이름을 명시하여 거부됩니다. 벽에서 끝나는 정삭 패스는 후퇴할 수 있습니다. 검사는 더 이상 그 후퇴를 부품 안에서의 급속 이송으로 판단하지 않습니다.

<a id="deburr"></a>

## 디버링(Deburr)

<!-- catalog:examples:start -->
**예제 사례**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![3D 모델의 노출된 모서리를 따라가는 툴패스의 뷰.](../../../operation-paths.svg#Deburr)

**용도:** 모따기 커터로 모델의 노출된 모서리를 따는 작업입니다. 대상은 열린 모델의 테두리, 또는 두 면이 만나는 볼록한 꺾임 모서리입니다. 커터의 원추면이 따낸 면에 놓입니다. 높이에 상관없이 모델 자체의 모서리를 가볍게 따려면 2D Chamfer보다 이 작업을 선택하고, 선택한 모서리에 지정한 폭과 각도의 모따기를 하려면 2D Chamfer를 선택하십시오.

**선택:** 모서리 체인을 선택하면 그 체인 위의 노출된 모서리만 선택됩니다. 전체 모델을 선택했거나 선택 항목에 모서리 체인이 없으면 디버링(Deburr)이 모서리를 자동으로 찾습니다. 면 선택은 모델을 지정할 뿐이며, 공구의 이동을 그 면으로 제한하지 않습니다. 경계 설정은 거부됩니다. 경계를 지정할 영역이 없기 때문입니다. 크기와 패스 수는 Geometry에서 설정합니다. 별도의 Passes 탭이나 Lead in / Lead out(리드 인 / 리드 아웃) 탭은 없습니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 형상 | 모서리 따기 모드 | Constant width(또는 Constant depth) |
| 형상 | 브레이크 폭 | 0.5; Constant width 모드에서 표시 |
| 형상 | 모서리 따기 깊이 | 0.25; Constant depth 모드에서 표시 |
| 형상 | 모서리 따기 프로파일 | Chamfer(모따기). 현재 모따기 커터에서는 Round(둥글기)가 거부됨 |
| 형상 | 패스 수 | 1 (1~100) |
| 형상 | 최소 모서리 각도 | 새 작업에서는 40도 |
| 형상 | 원형 구멍 건너뛰기 | 꺼짐; 최소 및 최대 구멍 지름은 선택 사항 |
| 형상 | 도달할 수 없는 모서리 | Skip with note(또는 Refuse) |
| 높이 | Window Top Z / Window Bottom Z | 모델 상단 / 모델 하단 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

**Geometry**에서 **Constant width**는 모서리를 가로지르는 모따기의 **현 폭**을 일정하게 유지합니다. **Constant depth**는 원래 모서리에서 모따기 면까지의 수직 깊이를 일정하게 유지합니다. 어느 쪽도 공구 끝의 Z 오프셋을 직접 지정하는 값이 아닙니다. CamCraft는 원추면이 인접한 두 면에 접촉하는 위치를 찾습니다. 열린 테두리에는 직교하는 가상의 두 번째 면을 사용합니다. 원추면이 유효하게 접촉할 수 없는 면은 근사 절삭을 지정하지 않고 거부합니다.

예를 들어 90도 모서리에서 0.5 mm 현의 수직 브레이크 깊이는 0.25 mm입니다. 크기 증분이 같은 두 단계로 얕은 크기부터 전체 크기까지 해당 브레이크에 접근하려면 **Number of passes**를 2로 설정하십시오. 각 패스는 다시 진입하기 전에 안전 거리 높이까지 후퇴합니다. **Constant width**는 30도보다 예리한 쐐기각을 건너뛰고, **Constant depth**는 150도보다 완만한 쐐기각을 건너뜁니다. 경로 노트에 이렇게 건너뛴 모서리가 보고됩니다.

**Window Top Z / Window Bottom Z** 평면은 모서리 자체가 아니라 공구 끝을 제한합니다. 범위를 벗어나는 모서리는 그 모서리의 선을 따라 잘립니다. 모든 패스가 범위 안에 들어와야 합니다. "a pass leaves the tip window"(패스가 공구 끝 허용 범위를 벗어남)는 범위를 넓히거나 패스 수를 줄이라는 뜻입니다. 뾰족한 원뿔형 모따기 커터에서는 **Round**(둥글기)를 여전히 사용할 수 없습니다: "a Round break profile needs a ball-tipped cutter"(Round(둥글기) 브레이크 프로파일에는 볼 팁 커터가 필요함). **Chamfer**를 선택하십시오.

**호환성이 깨지는 파일 변경:** 프로젝트 형식 버전 76은 새 브레이크 크기 지정 방식을 저장합니다. 버전 75 이하의 Deburr(디버링)를 불러오면 이전 폭에 sqrt(2)를 곱하여 90도 모서리에서의 이전 셋백을 현 폭으로 변환하고, Constant width Chamfer(모따기) 패스 하나를 선택합니다. 예를 들어 이전의 0.5 mm 폭은 약 0.7071 mm가 됩니다. 이전 빌드는 더 새로운 프로젝트 형식을 읽을 수 없습니다. 필요하면 이전 사본을 보관하고, 포스트 처리하기 전에 Deburr를 다시 생성하여 실제 면 접촉을 확인하십시오.

Geometry에서 **Exclude the picked edges**는 선택한 모서리 체인을 제외 목록에 추가합니다. 제외된 모서리는 절삭용으로도 선택한 경우를 포함하여 날카로운 상태로 남습니다. 제외 목록에 있는 체인을 찾을 수 없으면 해당 체인의 이름을 표시하며 거부됩니다.

최소 모서리 각도는 완만한 볼록 꺾임 모서리를 자동 모서리 집합에서 제거합니다. 구멍 필터는 지정한 지름 범위 안에 있는 인식된 원형 구멍의 가장자리를 그대로 남겨 둡니다. 이 두 필터는 명시적으로 선택한 모서리를 제거하지 않습니다. 건너뛴 각 그룹마다 툴패스 노트가 표시됩니다. 최소 각도가 없는 이전 파일은 영 도를 유지하므로 자동 모서리 집합이 바뀌지 않습니다. 저장된 모서리 체인 선택은 이제 해당 모서리만 절삭하며, 한 번 다시 생성해야 합니다.

**Unreachable edges**는 원뿔이 도달할 수 있는 것보다 가파른 모서리의 처리 방식을 정합니다. **Skip with note**는 해당 모서리를 남겨 두고 건너뛴 개수를 보고합니다. **Refuse**는 생성을 중지하고 개수를 알려 주며 툴패스를 남기지 않습니다. 높이 범위 밖의 모서리는 개수에 포함되지 않습니다. 포스트 처리하기 전에 노트를 읽으십시오.

**자주 발생하는 거부:** "Deburr rides its cone over the edge - it needs a chamfer mill"(디버링은 원뿔을 모서리에 태워 가공하므로 모따기 커터가 필요함); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute"(브레이크가 원뿔 측면을 따라 올라가는 길이와 해당 공구의 날 길이를 알림); "deburr found no exposed edge inside the programmed window"(디버링이 프로그램된 범위 안에서 노출된 모서리를 찾지 못함); "deburr clearance plane below the window top - the plunge would start inside the cut"(디버링 안전 거리 평면이 범위 상단보다 아래에 있어 플런지가 절삭 영역 안에서 시작됨).

Deburr(디버링)에는 시작점과 종료점을 지정할 수 있습니다. 시작점에 가장 가까운 체인을 그 체인의 가장 가까운 끝부터 먼저 절삭합니다. 종료점에 가장 가까운 체인은 마지막에 절삭합니다. 불가능한 선택은 해당 항목의 이름을 표시하며 거부됩니다. 다른 체인이 남아 있는데 시작점과 종료점을 한 체인에 지정한 경우도 여기에 해당합니다.

## 충실도가 낮은 모델의 경우

임포터가 보장하는 것보다 거칠게 가져온 STEP 모델은 충실도 낮음으로 표시됩니다. 3D Pocket과 3D Finish는 이 모델을 기준으로도 검사되며, 더 거친 정도만큼 공차가 더 엄격해집니다. 더 엄격해질 뿐 느슨해지는 일은 없습니다. 초과분이 공차 전체(3D Finish의 경우 자체 Cusp height)를 다 써 버리면 포스트 프로세서가 작업을 거부합니다: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget"(모델이 너무 거칠게 가져와져 검증할 수 없으므로 더 큰 STEP 패싯 예산으로 다시 가져올 것). Deburr(디버링)의 검사는 아직 초과분을 읽지 않으므로, 충실도가 낮은 모델에서는 항상 거부됩니다: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget"(이 종류의 작업은 해당 모델을 기준으로 검증할 수 없으므로 더 큰 STEP 패싯 예산으로 다시 가져올 것).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
