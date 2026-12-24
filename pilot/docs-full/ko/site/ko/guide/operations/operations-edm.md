+++
title = "와이어 EDM 및 형조 EDM"
description = "Wire Contour, Sinker Burn, Sinker Side Burn 작업: 필요한 EDM 기계와 가공 조건, 설정과 기본값, 가장 자주 접하게 되는 거부 사항."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지는 [작업](@/guide/operations/_index.md) 리본의 EDM 종류에 대한 참조 문서입니다. **Wire EDM** 그룹의 유일한 종류인 **Wire Contour**, 그리고 **Sinker EDM** 그룹의 두 종류인 **Sinker Burn**과 **Sinker Side Burn**(표시 이름 **Side Burn**)을 다룹니다. 탭 자체와 클릭으로 선택되는 대상은 해당 페이지를 참조하고, 거부의 일반적인 의미는 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

길이 단위는 mm(인치 문서에서는 inch)이고, 이송 속도 단위는 mm/min입니다. 와이어 종류를 먼저 설명하고, 싱커 종류는 [Sinker EDM](#sinker-edm)부터 설명합니다.

파란색은 작업의 이동, 주황색 점선은 접근과 후퇴, 회색은 공작물을 나타냅니다. 이 개략도는 생성된 NC 경로가 아니며 축척이 없습니다.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## 와이어 EDM: 기계, 와이어, 포스트 프로세서

**와이어 EDM 기계.** Wire Contour에는 기계 파일에 `wire_edm` 종류가 선언된 셋업이 필요합니다. 라이브러리에는 **Sodick ALC400G**가 포함되어 있으며, 이동 거리와 테이퍼 한계가 명시되어 있습니다. 또한 예제 시작 세트로 세 가지 조건, 가이드 높이, 자동 와이어 삽입을 함께 제공합니다(아래의 **조건** 참조). 이 예제를 사용하면 첫 Wire Contour를 생성하여 포스트 프로세서로 출력할 수 있습니다. 이 값은 Sodick의 수치가 아니므로 절단하기 전에 교체하십시오. 다른 기계를 사용하려면 해당 기계의 데이터가 담긴 파일을 제공하십시오(키는 [기계 유형](@/guide/check-and-post/machines.md)에 있습니다). **Wire EDM** 리본 그룹은 이러한 기계가 장착된 경우에만 표시됩니다. 다른 기계에서는 작업이 거부되며("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"(Wire Contour 작업은 와이어 EDM 가공이므로 먼저 와이어 EDM을 장착할 것)), 반대로 와이어 EDM은 다른 종류를 받지 않습니다("... - a wire EDM cuts only wire EDM operations (a Wire Contour)"(와이어 EDM은 와이어 EDM 작업만 절단함)).

**라이브러리 공구 없음.** 와이어는 공구 라이브러리의 공구가 아닙니다. 와이어 지름과 방전 갭은 기계의 EDM **조건**에서 가져오며, 이것이 두 값의 유일한 출처입니다. 공구를 지정한 작업은 거부됩니다("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')"(Wire Contour 작업은 라이브러리 공구를 장착하지 않음. 와이어는 기계의 EDM 조건이므로 공구를 비워 둘 것)).

**조건.** 기계 파일은 `edm.conditions` 아래에 조건을 나열하며, 각 조건에는 `id`가 있고 와이어 절단용 조건에는 `gap`(한쪽당)과 `wire_diameter`도 있습니다. 이 값은 사용하는 기계의 설명서에서 가져옵니다. CamCraft는 이 두 수치만 읽습니다. 방전 출력과 플러싱은 컨트롤이 관리하며, 컨트롤은 조건의 id로 이를 선택합니다.

**Sodick ALC400G** 파일에는 0.25 mm 와이어용 예제 조건 세 개가 들어 있습니다: `C110`(황삭, 갭 0.04 mm), `C120`(스킴, 갭 0.02 mm), `C130`(정삭, 갭 0.01 mm). 각 조건에는 "EXAMPLE - not a Sodick figure"(예제이며 Sodick의 수치가 아님)라는 메모가 있습니다. 파일에는 예제 가이드 높이(`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm)와 `edm.awt: true`도 명시되어 있으므로 Sodick 포스트 프로세서가 T91 / T90을 출력합니다. 예제를 교체하려면 다음과 같이 하십시오.

1. `sodick-alc400g.mch`를 복사하고 사본에 고유한 모델 이름을 지정합니다.
2. `edm.conditions`에 컨트롤의 조건표에 있는 각 조건마다 한 행씩 작성합니다. C 번호는 `id`로, 한쪽당 방전 갭은 `gap`으로, 와이어는 `wire_diameter`로 입력합니다.
3. 조건표에 없는 예제 행은 삭제합니다.
4. `edm.lower_guide_z`와 `edm.upper_guide_z`를 사용하는 가이드 높이로 설정합니다. 기계에 자동 와이어 삽입 장치가 없으면 `edm.awt`를 `false`로 설정합니다.
5. 사본을 셋업에 장착합니다. 삭제된 예제 id를 지정한 작업은 해당 id의 이름을 표시하며 거부됩니다.

**포스트 처리와 검사.** 내장된 **Generic ISO Wire EDM** 및 **Sodick Wire EDM (Mark 21)** 포스트 프로세서는 와이어 기계용입니다. 사용자 `.cps` 포스트 프로세서는 `wireEdm = true`를 선언할 수 있으며, 포스트 처리하기 전에 해당 매니페스트와 기계 지원 여부가 검사됩니다. [포스트 처리](@/guide/check-and-post/posting.md)를 참조하십시오. 기계의 EDM 코드와 조건은 실제 컨트롤의 설명서에서 가져와야 합니다. 프로그램은 와이어의 커프, 프로파일, 와이어 삽입 지점, 분리 계획, 명시된 기계 한계를 검사합니다. Simulate는 와이어 가공에서 소재를 제거하지 않으며, 와이어 검사가 이를 판정합니다.

Sodick 포스트 프로세서는 수직 2축 절단만 지원합니다. 테이퍼, 4축 프로파일, 지원되지 않는 각도 워드 이동, 컨트롤 측 G41/G42 H 레지스터 오프셋은 작업 이름을 표시하며 거부합니다. CamCraft는 자신이 생성한 와이어 중심 경로를 검증하며, 컨트롤에서 별도로 선택한 오프셋은 검증하지 않습니다. 동일 경로 스킴 오프셋은 지원되지 않습니다. 와이어 기계의 **Tank**(침수 또는 비침수)와 **Flushing**(고압 또는 저압)이 기계 편집기에 명시되어 있으면 Sodick 포스트 프로세서는 각 와이어 삽입 후, 조건 워드 앞에 T94 / T89와 T84 / T85를 출력합니다. 명시하지 않으면 프로그램에 출력되지 않으며 컨트롤에서 설정합니다. 탱크 급수, 배수, 플러싱 펌프, 와이어 구동 워드는 출력하지 않습니다. Sodick 출력은 아직 실제 컨트롤에서 검증되지 않았습니다.

<a id="wire-contour"></a>

## 와이어 윤곽(Wire Contour)

<!-- catalog:examples:start -->
**예제 사례**

아직 카탈로그 사례가 없습니다.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![시작 구멍에서 다이 프로파일 둘레를 따라 이동하는 와이어를 위에서 본 뷰.](../../../operation-paths.svg#WireContour)

**용도:** 수직 또는 테이퍼 와이어로 공작물을 관통하여 하나의 프로파일을 절단합니다. **다이**는 개구부를 남기고(와이어가 프로파일 안쪽을 지나며 슬러그가 떨어져 나감), **펀치**는 부품을 남깁니다(와이어가 프로파일 바깥쪽을 지남). 절단은 시작 구멍에서 시작하여 경로까지 직선으로 리드 인하고, 프로파일을 반시계 방향으로 한 바퀴 돈 다음, 들어온 길을 따라 다시 리드 아웃합니다.

**선택:** Geometry 탭에서 절단할 닫힌 프로파일 하나를 선택합니다. 선택하지 않으면 모델의 관통 실루엣을 절단하며, 이때 실루엣은 단일 윤곽이어야 합니다. 개방형 절단에는 양쪽 끝이 소재 가장자리에 닿는 개방 구간 하나와 **Left** 또는 **Right** 쪽을 사용합니다. **Run-out clearance**는 와이어 삽입 지점과 런아웃이 소재 바깥으로 얼마나 떨어져 있는지를 지정합니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 형상 | 가공 측 | 다이 - 와이어가 프로파일 안쪽을 지남; 또는 펀치 - 와이어가 프로파일 바깥쪽을 지남 |
| 형상 | 시작 구멍 지정 | 꺼짐 |
| 형상 | 시작 구멍 X / 시작 구멍 Y | 처음 체크하면 0 / 0 |
| 형상 | 와이어 반경의 날카로운 내측 코너 | 기본값은 꺼짐 |
| 형상 | 테이퍼 각도 | 0도(수직) |
| 형상 | 4축(상부 및 하부 프로파일) | 꺼짐 |
| 높이 | 공작물 상단 | 모델 상단 |
| 높이 | 공작물 하단 | 모델 하단 |
| 패스 | 조건 | (선택 안 함) |

Lead in / Lead out(리드 인 / 리드 아웃) 탭과 Feeds(이송 속도) 탭은 없습니다. 리드는 시작 구멍에서 그은 직선이며, 절단 속도는 컨트롤의 제너레이터가 조건에 따라 설정합니다.

**커프.** 경로는 와이어 중심입니다. 경로는 지정한 쪽으로 프로파일에서 와이어 반경 + 스파크 갭만큼 떨어집니다. 쪽은 형상으로부터 추측하지 않습니다. 생성된 경로의 노트에는 쪽, 오프셋과 그 두 구성 항, 커프 폭(오프셋의 두 배), 시작 구멍이 표시됩니다.

**보정.** Wire Contour에는 보정 모드가 있습니다: 컴퓨터, 컨트롤 또는 마모. 컴퓨터 보정에서는 포스트 프로세서가 와이어 중심 경로를 출력합니다. 컨트롤 보정에서는 이를 지원하는 포스트 프로세서(Sodick LN2W 포스트 프로세서)가 부품 윤곽을 출력하고, 컨트롤이 G41 / G42로 와이어 오프셋을 적용하게 합니다. 와이어 규칙은 어느 모드에서나 여전히 와이어 중심 경로를 판정합니다. 컨트롤 오프셋을 출력할 수 없는 포스트 프로세서는 컨트롤 오프셋을 그 이름을 밝히며 거부합니다.

**가이드 도달 범위.** 원점이 부품 바닥에 있는 부품은 하부 가이드가 Z0에 있을 때 포스트 프로세서에서 출력됩니다. 가이드 도달 범위 검사는 부동소수점 반올림 오차를 틈으로 판단하지 않으며, 검사 메시지에는 "-0.000"이 절대 표시되지 않습니다.

**시작 구멍.** X와 Y를 직접 입력합니다. 뷰포트에서 선택하는 것이 아닙니다. 다이의 경우에는 프로파일 안쪽의 슬러그에 있는 구멍이고, 펀치의 경우에는 프로파일 바깥의 구멍 또는 소재의 모서리입니다. 어느 경우든 프로파일에서 커프 오프셋보다 더 멀리 떨어져 있어야 합니다.

**높이.** 공작물을 관통하는 패스 한 번입니다. 프로파일은 윗면에서 읽고, 경로는 아래 평면에 프로그래밍됩니다. 아래 평면은 윗면보다 낮아야 합니다.

**조건.** Condition 목록에는 장착된 기계에 명시된 조건이 표시됩니다. 기계에 더 이상 명시되어 있지 않은 조건은 다른 조건을 선택할 때까지 "... (not stated by the machine)"(기계에 명시되지 않음)으로 계속 표시됩니다.

**패스와 분리.** **Add skim**은 황삭 절단 뒤에 패스를 추가합니다. 각 스킴의 조건, 역방향 플래그, 목록 순서를 선택합니다. 순서를 바꾸려면 이동 및 제거 버튼을 사용합니다. 스킴은 테이퍼, 4축, 탭 또는 번아웃과 함께 사용할 수 없습니다. **Freed piece captured**는 받이, 자석 또는 기계의 고정 장치가 분리된 조각을 잡아 준다는 것을 명시합니다. 그 대신 **Hold with tabs**를 사용하려면 개수, 폭, 프로파일상의 위치, **Tab cut-off condition**을 명시적으로 지정해야 합니다. **Burn out the pocket (no core)** 옵션은 오프셋 링으로 내부를 제거합니다. **Wall clearance**는 커프 오프셋 이상이어야 합니다. 불완전한 분리 계획은 거부됩니다.

**Closing overlap**(닫힌 프로파일)은 리드 아웃 전에 지정한 길이만큼 이음매를 지나 절단을 계속하므로 시작점에 흔적이 남지 않습니다. 스킴에도 같은 오버랩이 적용됩니다. 탭이 있는 경우, 열린 런인 경우, 길이가 음수인 경우에는 거부됩니다. 열린 런에서 **Centre** 쪽을 선택하면 런의 선을 따라 슬릿을 절단합니다. 커프가 양쪽을 모두 태우며 어느 쪽도 남기는 쪽이 아닙니다. 스킴은 열린 런에서도 작동합니다. 각 스킴은 런의 시작 끝에서 소재가 없는 빈 곳으로부터 다시 진입합니다. 열린 런의 역방향 스킴은 그 이름을 밝히며 거부됩니다.

**테이퍼.** 양의 **Taper angle**는 상단 평면에서 아래쪽으로 갈수록 프로파일을 넓히고, 음의 값은 좁힙니다. 기계에는 최대 테이퍼가 명시되어 있어야 합니다. `edm.max_taper_deg`가 없거나, 각도가 이 값을 초과하거나, U/V 기계에 가이드 평면이 없으면 영이 아닌 테이퍼 설정은 Apply에서 거부됩니다. U/V 기계는 가이드 형상을 사용합니다. 반면 각도 워드 컨트롤에는 `edm.taper_angle`에 명시적인 양의 각도 방향과 코너 규칙, 그리고 테이퍼 코드가 필요합니다. CamCraft는 `mitre` 및 `cone` 코너 규칙을 모델링합니다. 코너와 만나는 원뿔 리드 인은 거부됩니다. 이 경우 시작 구멍을 옮기십시오. 각도 워드 컨트롤은 상부와 하부가 서로 다른 프로파일을 절단할 수 없습니다.

**4축 프로파일.** 상단 평면에서 상부 프로파일 하나를, 하단 평면에서 하부 프로파일 하나를 선택합니다. 짝짓기 방식으로 호 길이 또는 **By sync points**를 선택하고 **Twist tolerance**를 설정합니다. 동기 쌍은 직접 입력하거나 **Pick sync points in the viewport**로 수집할 수 있습니다. 상부 프로파일의 꼭짓점을 클릭한 다음 하부 프로파일의 꼭짓점을 클릭합니다. **Apply**를 누르면 쌍이 저장됩니다. 부채꼴에서는 한 끝점을 고정한 채 다른 끝점이 한 구간을 이동할 수 있습니다. 순서가 교차하는 쌍, 동일한 룰링, 한 끝점에서 온전한 한 바퀴 회전이 모호한 경우는 거부됩니다. 분리된 열린 런들은 하나의 프로파일로 이어 붙이지 않습니다. 면 하나 또는 닫힌 모서리 체인 하나를 선택하십시오.

두 프로파일이 서로에 대해 비틀리는 곳에서는 직선 와이어가 두 프로파일 사이의 표면에 놓일 수 없으므로, 와이어는 최대 비틀림 공차만큼 떨어집니다. **Stand off**는 어디에서 떨어질지를 정합니다. **Only where the surface twists**(기본값)는 모든 직선 구간을 치수대로 절단하고, 비틀린 곳에서만 와이어를 띄웁니다. **The same all round**는 모든 구간을 가장 많이 필요한 구간만큼 띄웁니다. 공차보다 큰 값이 필요한 비틀림은 해당 위치에서 거부됩니다.

**Verify tolerance.** 포스트 프로세서 출력 전 검사는 모델의 패싯을 읽습니다. 로프트 모델의 패싯은 모델을 패싯화할 때 사용한 현 공차만큼까지 실제 표면보다 튀어나오므로, 올바른 4축 절단도 몇 마이크론의 과절삭으로 읽힐 수 있습니다. 이 공차를 해당 절단의 **Verify tolerance**로 지정하십시오. 그러면 검사는 커프가 패싯 안으로 정확히 그만큼까지만 들어가는 것을 허용하고, 보고서에는 통과시킨 가장 깊은 값이 표시됩니다. 0(기본값)은 패싯을 있는 그대로 검사합니다. 과절삭은 어느 높이에서든 항상 가장 깊은 값과 함께 거부되므로, 모델의 공차로 설명되는지 확인할 수 있습니다. 이 값은 커프 오프셋보다 작아야 하며 최대 0.25 mm입니다.

**Taper angle**가 있는 절단은 가져오기 기능이 자체적으로 보장하는 현 공차 0.005 mm를 기준으로 판정됩니다. 낮은 정밀도로 가져온 모델이라고 해서 이 공차가 넓어지는 일은 절대 없습니다. 거친 모델에서는 검사가 더 느슨해지는 것이 아니라 더 엄격해집니다. CamCraft가 정확도를 알 수 없는 모델(CamCraft가 메시 정밀도를 기록하기 전에 저장한 프로젝트)은 모델 이름을 밝히는 문구와 함께 거부됩니다. 검사에 알려진 정확도를 제공하려면 모델을 다시 가져오십시오.

**안쪽 코너.** **Geometry**에서 **Sharp inside corners at the wire radius**는 기본적으로 꺼져 있습니다. 커프가 도달할 수 없는 코너, 슬롯 또는 목 부분은 거부됩니다. 와이어 자체의 코너 반경을 허용할 수 있는 경우에만 켜십시오. 경로는 날카로운 안쪽 코너에서도 와이어 반경 + 스파크 갭을 유지하며, 노트에는 절단되지 않고 남는 가장 큰 잔여분과 그 위치가 표시됩니다. 예를 들어 0.25 mm 와이어와 0.02 mm 스파크 갭에서는 0.145 mm의 코너 반경이 남습니다. 이 허용 범위는 60도 이상의 날카로운 코너는 허용하지만, 임의의 좁은 슬롯이나 예각 코너는 허용하지 않습니다. "even with sharp inside corners stated"(날카로운 안쪽 코너를 지정해도)라는 거부 메시지는 남는 부분이 해당 와이어 반경 + 갭을 초과한다는 뜻입니다. 코너를 60도 이상으로 벌리거나, 모델에서 둥글기를 주거나, 더 가는 와이어 조건을 선택하십시오.

노트에는 좁은 노치도 표시됩니다. 폭이 (와이어 반경 + 갭)의 두 배보다 좁은 얕은 노치나 슬롯은 절단되지 않은 채 남으며, 노트는 그 폭과 함께 이를 알려 줍니다. 스킴 패스가 있으면 노트에는 마지막 패스 후에 남는 양이 표시됩니다. 어떤 패스도 마지막 패스보다 프로파일에 더 가까이 가지 않기 때문입니다. 이 노트는 "(after the last pass, skim N)"(마지막 패스 후, 스킴 N)으로 끝나며 황삭 패스의 노트를 대체합니다.

<a id="agie-wire-edm-agievision"></a>

## Agie 와이어 EDM (AgieVision)

**AGIECUT Classic 2S (template)** 기계를 장착하고 설치된 기계에 맞게 구성합니다. 기계의 **EDM** 설정에서 냉간 다이강(재질 0001)과 Berco Cut 0.25 mm 와이어용 황삭 조건 `AGIE_QN2`를 추가합니다. 미리 보기 갭을 0.005 mm로 설정합니다. 350 × 250 mm XY 스팬 이내의 직육면체 소재를 사용하고, 회전하지 않은 첫 번째 작업 원점을 소재 윗면에 둡니다. 미리 보기 갭은 CamCraft에서 와이어의 위치를 정합니다. 컨트롤은 자체 테크놀로지를 사용하여 공칭 윤곽을 오프셋합니다.

수직 **Wire Contour**를 생성하고 **Post**에서 **Agie 와이어 EDM (AgieVision)** 포스트 프로세서를 선택합니다. **One program**과 새 작업 디렉터리를 선택합니다. **Separation cut length (mm)** 값을 닫힌 절단에는 1.0, 열린 절단에는 0으로 설정합니다. 작업은 방전 가공 단계가 하나도 없는 상태로 열립니다. ISO, SBR, SBL 파일을 함께 보관하십시오. 적용되는 품질을 검토하고 컨트롤에서 그에 맞는 TECCUT 테크놀로지를 지정합니다. 절단하기 전에 FORMALCHECK와 GRAFICHECK에서 실제 데이텀, 이동 거리, 오프셋을 확인하십시오. 닫힌 절단에서는 분리되는 각 조각의 분리와 지지 상태를 확인하십시오.

### QN2 소재 두께와 오프셋

모델링한 펀치의 경우 QN2는 아래의 실측 소재 두께를 허용합니다. 다이, 직선 절단, 두 개짜리 펀치 그룹, DXF 원호 펀치에는 각각 20 mm 소재가 필요합니다. 표의 치수 단위는 밀리미터입니다.

| 소재 두께 | 황삭 | 트림 1 | 트림 2 | 트림 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft는 선택한 두께의 실측 황삭 오프셋을 사용하여 코너를 검사합니다. 직선 면 여유에는 와이어 반경이 포함되며, 이 두께들에서는 0.4 mm로 올림됩니다. 날카로운 바깥 코너에는 더 많은 공간이 필요할 수 있습니다. 포스트 프로세서는 표를 벗어난 두께를 거부합니다.

### 안쪽 코너가 있는 모델링한 펀치

소재 평면에 평평한 양 끝면이 있는 닫힌 수직 솔리드 하나를 사용합니다. 펀치 전체를 선택하고 **Side**를 **Punch**로 설정합니다. **Freed piece captured**를 확인합니다. 2 mm 와이어 삽입 구멍 전체를 소재 안의 버려지는 부분에 두십시오. 진입하는 면에 직각인 리드에는 구멍으로부터 최소 3 mm, 진입점 양쪽에 각각 최소 3 mm의 직선 면이 필요합니다.

안쪽으로 파인 노치는 황삭 오프셋이 각 공칭 코너에 0.002 mm 이내로 도달하면 통과할 수 있습니다. CamCraft는 또한 각 세그먼트에 해당 코너 연결부가 들어갈 수 있는지, 그리고 와이어가 지나가는 영역이 인접하지 않은 면에 닿지 않는지도 검사합니다. 너무 좁은 노치나, 바깥쪽 면에서 들어오는 장애 없는 리드가 없는 펀치는 거부합니다.

### 볼록 관통 개구부

**Geometry**에서 수직인 20 mm 판에 있는 볼록 관통 개구부 하나의 위쪽 테두리 전체를 선택하고 **Side**를 **Die**로 설정합니다. 셋업이 슬러그를 잡아 주는 경우 **Freed piece captured**를 확인합니다. CamCraft는 선택한 테두리를 전체 높이의 개구부와 대조하여 검사하며, 막힌 바닥면, 불완전한 테두리 또는 판의 바깥쪽 모서리는 거부합니다.

2 mm 와이어 삽입 구멍 전체를 개구부 안에 배치합니다. 리드는 개구부 안쪽에서 직선 벽에 도달해야 하며 다른 벽에는 닿지 않아야 합니다. CamCraft는 0.245 mm 황삭 오프셋을 적용하여 남는 판과 코너 도달 여부를 검사합니다. 직각 코너는 도달 검사를 통과하지 못합니다. 잡에 다이 쪽이 명시되므로 컨트롤은 개구부 안쪽으로 오프셋합니다.

### 직선 개방 컷오프

**Geometry**에서, 남는 전체 높이 솔리드의 X 또는 Y에 평행한 직선 모서리 중 20 mm 소재의 마주 보는 두 면에 닿는 것 하나를 선택합니다. **Left** 또는 **Right**를 선택하여 커프가 폐기 쪽에 오도록 하고 **Start hole stated**를 선택 해제합니다. **Run-out clearance**는 최대 3.6 mm로 설정합니다.

**Passes**에서 **Both pieces clamped through all passes**와 **Stock centered in installed XY travel**을 확인합니다. 포스트 프로세서는 절단을 양 끝에서 소재 바깥의 빈 공간으로 4 mm 연장하고, 폐기 쪽으로 3 mm 떨어진 위치에 별도의 진입점과 진출점을 둡니다. 황삭 오프셋과 와이어 반경을 적용하여 소재 코너와 이동 거리를 검사합니다. 셋업에는 선택한 쪽과 소재 바깥의 끝점 두 개가 기록되며, 분리 길이는 영입니다.

### 잡 하나에 펀치 두 개

동일한 20 mm 소재와 셋업에서 **Wire Contour** 작업 두 개를 사용합니다. 작업마다 서로 다른 완전한 펀치를 선택합니다. 동일한 와이어와 QN2 조건을 사용합니다. 각 펀치에 대해 와이어 삽입 구멍을 지정하고 포획을 확인합니다. 절단 영역 사이에는 X 또는 Y 방향으로 명확한 간격이 있어야 합니다. 각 영역에는 펀치, 그 구멍과 리드, 가장 먼 황삭 코너 및 와이어 반경이 포함됩니다. 두 축 중 어느 방향으로도 영역을 분리할 수 없으면 CamCraft는 잡 전체를 거부합니다.

잡 이름은 문자로 시작하는, 대문자 또는 숫자 최대 일곱 자로 지정합니다. 잡에는 ISO 객체 두 개, SBR 하나, SBL 하나가 있습니다. 컨트롤에서 각 work에 대해 테크놀로지를 지정하고 분리 순서를 확인합니다.

### DXF 원형 또는 레이스트랙 펀치

DXF를 가져와 소재 윗면에 배치하고, 포획되는 수직 **Punch**를 위해 **Geometry**에서 닫힌 체인 하나를 선택합니다. 20 mm 소재와 QN2를 사용합니다. 원은 반경이 6~15 mm여야 하며 수평 또는 수직의 반경 방향 리드가 필요합니다. 레이스트랙은 크기가 같은 접선 반원 두 개와 X 또는 Y에 평행한 직선 변 두 개가 필요하며, 각 직선 변의 길이는 최소 6 mm여야 합니다. 구멍은 프로파일에서 최소 3 mm 떨어지게 배치하고, 레이스트랙에는 진입점 양쪽에 각각 최소 3 mm의 직선 벽이 있는 직선 변을 지나 진입합니다.

포스트 프로세서는 중심, 반경, 끝점이 소수점 이하 다섯 자리의 ISO 그리드 위에 있어야 합니다. 황삭 절단이 도면의 나머지 부분에 닿지 않고 소재 안에 머무는지 검사합니다. 미리보기는 원호 주위의 다각형을 사용합니다. AgieVision ISO 객체는 증분 `I` 및 `J` 중심값을 사용하는 공칭 반시계 방향 `G03` 원호를 출력합니다.

### 펀치 하나에 CCB035 요청

Berco Cut 0.25 mm 와이어로 20 mm 강재에 닫힌 다각형 펀치 하나를 가공하려면, 동일한 0.005 mm 미리보기 갭을 가진 황삭 조건 `AGIE_BERCO_RA035`를 추가하고 **Passes**에서 선택합니다. 잡은 Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm, 속도 옵션 활성화로 **CCB035**를 요청합니다. 잡은 방전 단계가 하나도 없는 상태로 열립니다. 이 조건에서는 다른 두께, 다이 개구부, 개방 컷오프, 펀치 그룹, DXF 원호 펀치가 거부됩니다.

테크놀로지를 지정하기 전에 TECCUT에 `TYPE:VS`가 표시되고 `estbca25nsn060b035020`가 미리 선택되는지 확인합니다. 다섯 개의 오프셋을 순서대로 확인합니다: 0.234, 0.189, 0.154, 0.139, 0.129 mm. CamCraft는 황삭 간극 검사에 첫 번째 오프셋을 사용합니다. 테크놀로지나 오프셋이 다르면 중지하십시오. Ra 0.35 µm는 요청하는 표면 거칠기입니다.

### 40 mm 펀치 하나에 Cobra Cut D 0.25 mm 절단 와이어 요청하기

Cobra Cut D 0.25 mm 와이어로 40 mm 강재에 닫힌 다각형 펀치 하나를 가공하려면, 동일한 0.005 mm 미리보기 갭을 가진 황삭 조건 `AGIE_COBRA_RA030`(품질 **CCD030**, Ra 0.30 µm, 4 패스) 또는 `AGIE_COBRA_RA070`(품질 **CCD070**, Ra 0.70 µm, 3 패스)를 추가합니다. piece와 work 모두에 Cobra 와이어가 설정됩니다. 오프셋을 순서대로 확인합니다: CCD030은 0.250, 0.170, 0.145, 0.135 mm이고, CCD070은 0.245, 0.165, 0.140 mm입니다. 이 조건들에서는 다른 두께, 다이 개구부, 개방 컷오프, 펀치 그룹, DXF 원호 펀치가 거부됩니다.

### Classic Cut 2S 공칭 검사

**Setup → Post → Agie nominal inspection**을 사용하여 닫힌 DXF 개구부 하나에서 검사 셋업을 생성합니다. 윗면이 공작물 Z 원점인 10 mm 기준 소재와 0.25 mm 와이어 공구를 사용합니다. 개구부 안에 완전히 들어가는 3 mm 와이어 삽입 구멍의 중심을 지정합니다. 저장된 작업을 선택하고 **Export Agie inspection setup**을 사용합니다.

AgieVision 내보내기 결과에는 공칭 형상이 담기며 가공 단계는 하나도 없습니다. 컨트롤에서 형상을 검사하는 데 사용합니다. CLI 및 MCP 명령과 컨트롤의 검사 메시지는 [검사 내보내기 절차](@/guide/automate/mcp.md#agie-nominal-inspection)를 참조하십시오.

## Wire Contour(와이어 윤곽) 거부 메시지

**Apply** 또는 생성 시, 조건에 관한 메시지:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap"(Wire Contour 윤곽 작업에는 셋업에 장착된 와이어 방전가공기가 필요하며, 기계의 EDM 조건에 와이어 지름과 방전 갭이 명시됨);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)"(Wire Contour 윤곽 작업에 EDM 조건이 지정되지 않음) - Passes 탭에서 하나를 선택합니다. "it states none - add edm.conditions to the machine file"은 기계 파일에 조건이 하나도 없다는 뜻입니다.
- "machine ... states no EDM condition \"...\" (it states ...)" - 해당 id가 기계 파일에 없습니다.
- "machine ...: EDM condition \"...\" states no gap"(또는 "no wire_diameter") - 해당 조건에 누락된 숫자를 추가합니다.

**Generate** 시, 형상과 시작 구멍에 관한 메시지(각 메시지는 "wire contour:"(와이어 윤곽)로 시작함):

- "no profile to cut"(절단할 프로파일 없음);
- Die 또는 Punch 쪽으로 지정된 열린 프로파일: 지원되는 개방 절단에는 Left 또는 Right를 사용합니다. 닫힌 프로파일이 여러 개이면 각각 별도의 작업과 시작점이 필요합니다.
- "the profile crosses itself - a wire path cannot cross its own kerf"(프로파일이 자기 자신과 교차함 - 와이어 경로는 자신의 커프를 가로지를 수 없음);
- 면적이 없는 프로파일, 또는 커프가 허용하는 것보다 좁은 목, 슬롯, 안쪽 코너: 프로파일을 수정하거나 더 가는 와이어 조건을 사용합니다.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material"(시작 구멍이 지정되지 않음 - 닫힌 프로파일은 와이어 삽입점에서 절단을 시작하며, 와이어는 속이 찬 재료를 관통하여 끼울 수 없음) - **Start hole stated**를 선택하고 X와 Y를 입력합니다.
- 시작 구멍이 경로 위에 있거나 커프 오프셋 이내에 있는 경우: 구멍을 프로파일에서 더 멀리 옮깁니다. 다이는 슬러그 안쪽에서 와이어를 끼우고, 펀치는 남기는 부품 바깥쪽에서 와이어를 끼웁니다.
- "the workpiece's bottom (...) does not stand below its top (...)"(공작물의 아랫면이 윗면보다 아래에 있지 않음).

위치를 명시하는 메시지는 클릭하여 해당 위치를 화면에 표시할 수 있습니다. 그 밖의 메시지는 [문제 해결](@/guide/reference/troubleshooting.md)을 참조하십시오.

<a id="sinker-edm"></a>

## 형조 EDM

싱커(형조) 방전가공(die-sink EDM)은 성형된 전극을 Z 아래 방향으로 공작물에 이송하여 캐비티를 방전가공합니다. 전극의 면은 방전 갭만큼 더 크게 부품에 복사됩니다. CamCraft는 두 가지 싱커 작업 종류를 제공합니다: 깊이까지의 플런지(바닥면에서의 선택적 오비트(요동) 운동 포함)인 **Sinker Burn**, 그리고 같은 플런지 후에 옆 방향으로 한 번 이동하여 한쪽 벽을 바깥으로 밀어내는 **Sinker Side Burn**입니다.

**싱커 방전가공기.** 두 종류 모두 기계 파일에 `sinker_edm` 종류가 선언된 셋업이 필요하며, 그 파일에는 Z축이 명시되어 있어야 합니다("Z axis: required for a sinker EDM machine"(싱커 방전가공기에는 Z축이 필수)). 싱커 기계 파일은 제공되지 않습니다. **Sinker EDM** 리본 그룹은 이러한 기계가 장착된 경우에만 표시됩니다. 다른 기계에서는 작업이 거부되며("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"(Sinker Burn 작업은 싱커 방전가공 작업이므로 먼저 싱커 방전가공기를 장착해야 함)), 싱커 방전가공기는 밀링, 선삭, 플라즈마, 와이어 작업을 받지 않습니다.

**전극은 라이브러리 공구입니다.** 와이어와 달리 전극은 공구 라이브러리에 있는 **Sinker electrode** 종류의 공구입니다. 전극의 면은 모서리가 날카로운 직사각형 블록이거나, Z 방향으로 돌출한 닫힌 윤곽일 수 있습니다. MCP 명령 `electrode_from_faces`는 둥근 포켓, L자 형상, 회전된 직사각형을 포함한 캐비티 면에서 전극을 도출합니다. `list_features`를 사용하여 수평 바닥면과 모든 평면 수직 벽을 식별합니다. 이렇게 선택한 면들, `undersize` 또는 기계 `condition` id(둘 다는 안 됨), 홀더 `stub` 및 `pickup` 오프셋을 지정합니다. 선택 사항인 `orbit` 반경도 전극 윤곽을 줄입니다. 방전 검사는 도출된 면에 조건의 방전 갭을 적용합니다. 공구 페이지의 항목:

| 공구 필드 | 의미 |
|---|---|
| 전극 X 크기 | 방전가공하는 면의 X 방향 크기 |
| 전극 Y 크기 | 방전가공하는 면의 Y 방향 크기 |
| 날 길이 | 홀더 아래로 나온 전극의 길이: 홀더가 파묻히지 않고 방전가공할 수 있는 최대 깊이 |
| 섕크 길이 | 픽업 오프셋: 전극 윗면에서 위쪽으로, 컨트롤이 전극을 측정하는 기준이 되는 픽업까지의 거리 |

바디 전극에서 X와 Y는 윤곽의 최대 치수입니다. 프로젝트와 공구 라이브러리는 이 윤곽을 유지하며, 일치하는 윤곽 없이 크기를 변경하면 거부됩니다. 공구 미리보기는 직사각형 그대로이므로 바디의 실제 단면을 보여 주지 않습니다.

전극은 스핀들을 돌리지 않으므로 rpm은 0이고 코너 반경이 없습니다. 공구에 이와 다르게 지정되어 있으면 거부됩니다:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (싱커 전극은 스핀들을 돌리지 않으므로 rpm이 반드시 영이어야 함);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (싱커 전극은 Y 크기를 폭에 지정하며, 지름은 X 크기임);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (싱커 전극의 면은 모서리가 날카로우며, 코너 반경은 모델링되지 않음).

싱커 작업에는 싱커 전극만 장착되며, 다른 종류의 작업에는 싱커 전극이 장착되지 않습니다: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (공구에 싱커 전극이 없음. Sinker Burn 작업은 싱커 전극으로 절삭하므로 공구 라이브러리에 추가해야 함) 또는 "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (Sinker Burn 작업은 싱커 전극으로 절삭함).

**가공 조건.** 와이어 EDM과 마찬가지로 기계 파일은 `edm.conditions` 아래에 가공 조건을 나열합니다. 싱커 가공 조건은 `gap`(편측 방전 갭, 0보다 크고 최대 0.5 mm)을 지정하며, `undersize`(해당 조건이 요구하는 편측 전극 언더사이즈, 최대 1 mm, 갭보다 작으면 안 됨)도 지정할 수 있습니다. `wire_diameter`는 절대 지정하지 않습니다("wire_diameter is a wire field; this is a sinker EDM machine"). 방전 가공은 갭만 읽습니다. 전극 끝은 가공 바닥면에서 그 갭만큼 위에서 멈춥니다.

**오비트.** Sinker Burn은 바닥면에서 오비트 동작을 할 수 있습니다. 기계 파일은 `edm.orbits` 아래에 컨트롤이 제공하는 패턴(각각 `kind` - `circular`, `vector` 또는 `planetary` - 와 이에 대한 컨트롤 고유의 `word`)을 지정하고, `edm.max_orbit_radius`에 허용하는 최대 오비트 반경을 지정합니다. 어느 것도 임의로 가정하지 않습니다. 오비트를 하나도 나열하지 않은 기계는 오비트를 받지 않으며, 최댓값을 지정하지 않은 기계도 오비트를 받지 않습니다.

**포스트 프로세서 처리.** "Sinker EDM (ISO)" 포스트 프로세서는 싱커 EDM용이며, 싱커 EDM을 지원하는 유일한 포스트 프로세서입니다. 다른 포스트 프로세서는 "... does not serve ..., a sinker EDM machine" 메시지와 함께 중단됩니다. 이 포스트 프로세서는 모션 워드를 직접 출력하고, 모든 EDM 코드는 기계 파일의 `edm.codes`에서 가져옵니다. 즉 단위 워드(`metric` / `inch`), `pickup`(`{tool}`), `reference`(`{offset}`), `condition`(`{id}`), `depth`(`{z}`, 선택적으로 `{f}`), `end`입니다. 기계에 지정되지 않은 코드가 있으면 포스트 프로세서가 그 코드의 이름을 표시하며 중단됩니다. Sinker Burn은 직선 동작으로, Sinker Side Burn은 축에 평행한 측면 이송 이동으로 출력합니다. 측면 이송 이동은 일정한 Z와 양의 이송 속도 값을 유지해야 합니다. 기계는 `edm.codes.side`를 `{x}`, `{y}`, `{z}`, `{f}`와 함께 제공해야 합니다. 프로그램 분해능보다 작은 측면 이동은 거부됩니다. 기계의 `edm.conditions`에 없는 가공 조건은 거부되고, 오비트는 항상 거부되며, 메시지에 해당 항목의 이름이 명시됩니다. 실제 EDM 컨트롤에서는 시험되지 않았습니다.

**검증.** 프로그램 판정은 모든 이동에서 방전 갭만큼 키운 전극의 면으로 소재를 절삭합니다. 바디 전극은 실제 윤곽을 사용하고, 직사각형 전극은 박스를 사용합니다. 소재 뷰는 아직 싱커 전극을 그리지 않으며 다음과 같이 알립니다: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (소재 뷰에는 아직 싱커 전극 atom이 없으며, 프로그램 판정이 방전 가공을 평가함).

## Sinker Burn

<!-- catalog:examples:start -->
**예제 사례**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![전극이 캐비티 안으로 플런지한 뒤 후퇴하는 모습의 측면 뷰.](../../../operation-paths.svg#SinkerBurn)

**용도:** 전극의 면 형상대로 캐비티를 Z 방향으로 곧게 아래로 방전 가공합니다. 전극은 가공 지점 위의 접근 평면까지 급속 이동하고, 가공 깊이까지 이송 속도로 내려간 뒤(전극 끝은 가공 바닥면에서 방전 갭만큼 위), 선택에 따라 그 위치에서 오비트 동작을 하여 캐비티를 옆으로 넓히고, 급속으로 다시 올라옵니다. 밀링 커터가 닿을 수 없는 막힌 캐비티, 리브 또는 세부 형상에 선택하십시오. 작업 하나는 한 지점에서의 플런지 한 번입니다.

**선택 항목:** 가공 지점은 X와 Y로 입력하며, 이 지점은 전극 면의 중심입니다. 오비트에는 X 및 Y 좌표를 입력하는 선택 사항인 **Orbit start stated** 및 **Orbit exit stated** 행도 있습니다. Sinker Side Burn에는 **Side move start stated** 및 **Side move exit stated** 행이 있습니다. 이들은 뷰포트에서 선택하는 점이 아니라 입력하는 점입니다. 오비트가 없는 직선 플런지는 시작점이나 종료점을 받지 않습니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 형상 | 가공 위치 X / 가공 위치 Y | 0 / 0 |
| 형상 | EDM 가공 조건 | (비어 있음) - 기계의 가공 조건 id를 입력 |
| 높이 | 접근 평면 | 초안의 안전 거리 평면 |
| 높이 | 공작물 상면 | 모델 상단 |
| 높이 | 캐비티 바닥면 기준 | 모델 하단 |
| 패스 | 깊이 기준 | 공작물 상면(아래 방향 깊이), 또는 캐비티 바닥면(위 방향 이격량), 또는 전극 끝(접근 위치에서 아래 방향) |
| 패스 | 깊이 | 5 mm |
| 패스 | 회전 | 없음(단순 플런지), 또는 원형, 벡터, 유성(Planetary) |
| 패스 | 오비트 반경 | 패턴을 처음 선택하면 0.1 mm |
| 패스 | 벡터 수(벡터 전용) | 4, 범위 1~72 |
| 패스 | 바퀴 수(유성 전용) | 1, 범위 1~20 |
| 이송 속도 | 서보 이송 속도 | 50 mm/min |

리드 인/리드 아웃(Lead in / Lead out) 탭은 없습니다. 전극은 곧게 아래로 진입합니다.

**깊이.** 깊이는 선택한 기준에서 읽습니다. 공작물 상면에서 아래로, 캐비티 바닥면 기준에서 위로(기준 위에 남기는 이격량이며, 0이면 정확히 기준까지 가공), 또는 접근 평면에서 아래로 읽습니다. 어느 것을 선택하든 가공 바닥면은 캐비티 바닥면 기준이나 모델의 최저점을 넘어설 수 없으며, 공작물 상면보다 아래에 있어야 합니다.

**오비트.** 원형 오비트는 가공 바닥면에서 오비트 반경의 원을 한 바퀴 돕니다. 벡터 오비트는 지정한 개수의 등간격 방향을 따라 나갔다가 돌아옵니다. 유성 오비트는 지정한 바퀴 수만큼 나선으로 바깥쪽으로 나간 다음 원을 돕니다. 각 방식은 후퇴하기 전에 중심으로 돌아옵니다. 패턴은 기계에 나열된 것이어야 하고 반경은 기계의 최댓값 이내여야 합니다.

생성된 경로의 노트에는 깊이와 기준, 가공 바닥면과 전극 끝의 Z, 방전 갭과 캐비티 바닥면 기준, 그리고 오비트의 패턴, 반경, 이동 횟수가 표시됩니다.

**황삭 및 정삭 치수 설정.** **Electrode pass**는 단일 전극, 황삭(언더사이즈) 또는 정삭(치수대로)을 선택합니다. 황삭과 정삭에서는 **Finished cavity X/Y**도 지정합니다. 가공 조건의 언더사이즈가 전극 크기를 결정합니다. 크기 검사에는 방전 갭과 XY 오비트 반경의 합의 두 배가 포함됩니다. 황삭은 완성 캐비티 안쪽에 머물러야 하고, 정삭은 완성 치수에 도달해야 합니다. 전극 끝이 바닥면에서 떨어진 거리는 언더사이즈에서 오비트 반경을 뺀 값입니다. 정삭 벡터 오비트가 네 벽 모두에 도달하려면 방향 수가 넷의 배수여야 합니다. 과도하게 가공하거나 정삭이 치수에 미달하게 되는 오비트는 거부됩니다.

**레이어와 마모.** **Layer step**은 플런지를 여러 레이어로 나눌 수 있습니다. **Measured wear**와 **Measured over**는 방전 가공한 깊이에 대해 소모된 길이를 지정합니다. 두 값은 함께 입력해야 합니다. 측정 마모는 가공 조건의 마모율보다 우선하며, 둘 다 없으면 방전 가공은 보정되지 않습니다. 경로 노트에는 마모율, 레이어 간격, 지령된 가장 깊은 전극 끝 위치, 남은 전극 길이가 표시됩니다. 보정을 해도 바닥면 검사와 전극 길이 검사는 그대로 적용됩니다.

## Sinker Side Burn

<!-- catalog:examples:start -->
**예제 사례**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![전극이 플런지한 뒤 한쪽 벽을 향해 이동했다가 돌아오는 모습의 측면 뷰.](../../../operation-paths.svg#SinkerSideBurn)

**용도:** 플런지 후에 방전 가공한 캐비티의 한쪽 벽을 바깥쪽으로 조금 옮깁니다. 전극은 Sinker Burn과 같이 플런지한 다음, 지정한 양만큼 한 축을 따라 이송 속도로 옆으로 이동하고, 중심으로 돌아온 뒤 급속으로 올라옵니다. 언더사이즈로 제작한 전극으로 캐비티의 한쪽 면을 정삭하거나 치수를 맞출 때 선택하십시오. 모든 방향으로 균일하게 넓히려면 대신 Sinker Burn에 오비트를 사용하십시오.

Geometry, Heights, Feeds(이송 속도) 탭과 Passes 탭의 **Depth from** 및 **Depth**는 Sinker Burn의 것과 같으며 기본값도 같습니다. Passes 탭에는 오비트 대신 다음 항목이 있습니다:

| 탭 | 설정 | 기본값 |
|---|---|---|
| 패스 | 가공할 벽 | +X 벽, 또는 -X 벽, +Y 벽, -Y 벽 |
| 패스 | 벽 이동량 | 0.1 mm |
| 패스 | 전극 언더사이즈 | 0.2 mm(편측) |

**허용 이동량.** 전극은 완성 캐비티보다 각 측면에서 언더사이즈만큼 작으며, 방전 갭이 이미 그중 일부를 차지합니다. 따라서 벽의 이동량은 언더사이즈에서 가공 조건의 갭을 뺀 값을 넘을 수 없습니다. 이보다 큰 이동은 부품을 파고들어 가공하게 되므로 해당 항목의 이름을 명시하며 거부되고, 자동으로 줄여 주지 않습니다. 초기 수치는 편집해서 쓰는 초안이며, 사용자의 기계에 맞는 값이 아닙니다.

생성된 경로의 노트에는 이동량과 해당 벽, 가공 Z와 전극 끝 Z, 언더사이즈, 방전 갭, 남은 허용 이동량이 표시됩니다.

Side Burn에는 **Layer step**, **Measured wear**, **Measured over**도 있습니다. 측정한 축 방향 마모만 적용되며, 가공 조건의 마모율만으로는 측면 방전 가공이 보정되지 않습니다. 측면 이동과 복귀는 마지막으로 보정된 전극 끝 위치에서 실행됩니다. 측면 마모가 있어도 측면 이동이 길어지지는 않습니다.

## 싱커 거부 사항

**Apply** 시 또는 작업을 새로 만들 때 측면 방전 가공의 수치에 대해 표시되는 메시지(각각 "sinker side burn:"으로 시작):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (측면 이동량이 벽을 움직이지 않으므로 유한한 양수 값을 지정해야 함);
- "an electrode undersize of ... per side is not a finite, non-negative number" (편측 전극 언더사이즈가 음수가 아닌 유한한 수가 아님);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (측면 이동이 편측 전극 언더사이즈를 초과하여 부품을 파고들어 가공함);
- 가공 조건을 지정한 뒤에는 아래 Generate 항목에 나열된 가공 조건 및 허용 이동량 관련 거부 메시지도 표시됩니다.

**Generate** 시에 기계와 가공 조건에 대해 표시되는 메시지(측면 방전 가공의 메시지에는 "Sinker Side Burn"이라고 표시됨):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn은 싱커 EDM에서 가공하는데, 셋업의 기계가 다른 종류임);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)"(Sinker Burn에 EDM 조건이 지정되지 않았으므로 해당 기계의 조건 중 하나를 지정해야 하며, 그 조건의 스파크 갭이 전극 위치를 정합니다) - Geometry 탭에서 조건을 하나 입력하십시오.
- "machine ... states no EDM section, so no condition \"...\""(기계에 EDM 섹션이 없으므로 해당 조건도 없습니다) - 기계 파일에 `conditions`이 들어 있는 `edm` 섹션을 추가하십시오.
- "machine ... states no EDM condition \"...\""(기계에 해당 EDM 조건이 없습니다) - 그 id가 기계 파일에 없습니다.
- "machine ...: EDM condition \"...\" states no gap"(해당 EDM 조건에 갭이 지정되어 있지 않습니다) - 그 조건에 갭을 추가하십시오.

오비트(orbit, 전극의 요동 운동)에 관한 메시지(Sinker Burn만 해당):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers"(기계의 edm.orbits에 해당 오비트가 없습니다. 오비트 없이 방전 가공하거나 기계가 제공하는 패턴을 선택하십시오)
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it"(기계에 최대 오비트 반경이 지정되어 있지 않아 해당 오비트를 이 값과 대조해 검사할 수 없습니다)
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..."(오비트 반경이 기계의 최대 오비트 반경을 초과합니다)
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius"(해당 반경의 오비트는 아무것도 이동시키지 않습니다. 양수 반경을 지정하십시오).

깊이와 전극에 관한 메시지(각 메시지는 "sinker burn:"으로 시작합니다):

- "a depth of ... from the ... burns nothing - state a positive depth"(해당 깊이로는 아무것도 방전 가공되지 않습니다. 양수 깊이를 지정하십시오)
- "the servo feed ... must be positive"(서보 이송 속도는 양수여야 합니다)
- "the cavity floor datum (...) stands above the work top (...)"(캐비티 바닥면 데이텀이 공작물 상면보다 위에 있습니다)
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..."(해당 깊이가 캐비티 바닥면 데이텀을 넘어섭니다) - 덜 깊게 방전 가공하거나, 캐비티가 실제로 더 깊다면 데이텀을 낮추십시오.
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..."(해당 깊이가 모델의 바닥면을 넘어섭니다)
- "the burn floor Z ... does not enter the work (its top is Z ...)"(방전 가공 바닥면이 공작물 안으로 들어가지 않습니다)
- "the approach plane Z ... must stand above the work top Z ..."(접근 평면은 공작물 상면보다 위에 있어야 합니다) - Heights 탭에서 접근 평면을 높이십시오.
- 스파크 갭이 방전 가공 깊이만큼 큰 경우: 전극이 공작물 안으로 들어가도록 더 깊게 가공하거나 더 작은 갭을 선택하십시오.
- 전극 길이보다 깊은 방전 가공인 경우: 홀더가 공작물 위에 머물도록 더 긴 전극을 사용하거나 덜 깊게 가공하십시오.

측면 방전 가공의 허용 이동 여유량에 관한 메시지(각 메시지는 "sinker side burn:"으로 시작합니다):

- 갭이 전극 언더사이즈보다 큰 경우: 갭이 언더사이즈 이내인 조건을 선택하십시오.
- 이동량이 언더사이즈에서 갭을 뺀 값보다 큰 경우: 벽을 더 적게 이동하거나 언더사이즈가 더 큰 전극을 사용하십시오.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)"(Sinker Side Burn은 한 축을 따라 이동하며 오비트를 사용하지 않습니다. 오비트는 Sinker Burn으로 하십시오).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
