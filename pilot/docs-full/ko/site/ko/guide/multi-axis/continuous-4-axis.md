+++
title = "연속 4축: 로터리 작업"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided: 로터리에서의 정삭과 황삭 작업."
weight = 3
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

연속 4축 가공에서는 공구가 절삭하는 동안 로터리가 회전합니다. CamCraft에서는 Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided의 다섯 가지 **Rotary** 작업이 이에 해당합니다. 처음 세 가지는 축이나 캠 소재 같은 회전체 형상을 가공합니다. Rotary Flow는 선택한 가이드 체인 사이의 띠 영역을 가공하고, Rotary Guided는 선택한 가이드 체인을 따라 조향되는 패스를 부품 길이 방향으로 수행합니다. 각 작업의 설정, 기본값, 거부 조건은 [다중 축 작업](@/guide/multi-axis/operations-multiaxis.md) 참조 문서에 있습니다. 이 페이지에서는 참조 문서에서 다루지 않는 내용, 즉 축과 기계의 관계, 이송 속도, 포스트 프로세서, 실습 예제를 설명합니다.

## 축을 찾는 방법

Passes 탭의 **Rotation axis**는 작업의 축 방향을 지정합니다. 작업 축이 없으면 CamCraft는 장착된 기계의 로터리 축선이 공작물 좌표계 오프셋을 지나는 것으로 사용합니다. 둘 다 지정되지 않으면 메시에서 축을 추정합니다. 모델은 결정된 축과 일치해야 합니다. 일치하지 않으면 이름을 밝히며 거부됩니다.

공작물 좌표계 오프셋을 로터리 중심선 위에 두십시오. X 둘레로 회전하는 A 테이블에서는 축이 X 방향으로 놓입니다. 출력되는 축 문자는 장착된 기계에 따라 정해집니다. Doosan DNM, microARC 4 또는 HRT210에서는 A이고, `millturn.mch`에서는 C입니다. 포스트 프로세서 실행 시의 기계 검사는 여전히 도달 범위와 이동 거리를 판정합니다.

## 로터리 이동의 이송 속도

`tormach.cps`은 X 둘레의 A 동시 이동에 인버스 타임 이송 속도(`G93`)를 사용합니다. 이동 시간은 두 가지 중 더 긴 쪽입니다. 공구가 작업의 이송 속도로 출력된 궤적을 따라가는 시간과, A가 기계 파일에 지정된 속도로 회전하는 시간입니다. A만 회전하는 이동은 F를 분당 도 단위로 하여 `G94`를 유지합니다. `G93` 이송이 아닌 각 이동 앞과 섹션 끝에서는 `G94`가 다시 나옵니다. 기계 파일에는 A 속도(`max_normal_speed`)가 지정되어 있어야 하며, 그렇지 않으면 포스트 프로세서가 거부합니다. [첫 연속 4축 프로그램](@/guide/getting-started/first-continuous-4axis-part.md)에서는 이러한 프로그램을 한 줄씩 읽어 봅니다.

`haas.cps`은 X 둘레의 A에 같은 시간 법칙을 사용하지만, Haas 설명서에 따른 세 가지 차이가 있습니다. A만 회전하는 이동도 `G93` 이동입니다. `G94`에서는 컨트롤이 Setting 34(부품 지름)를 통해 F를 A 속도로 변환하는데, 포스트 프로세서는 이 설정을 볼 수 없습니다. A를 회전시키는 급속 이송은 `G0`이 아니라 기계에 지정된 가장 빠른 직선 이송 속도의 `G93 G1`입니다. 급속 이송에서는 Haas의 축들이 서로 다른 시점에 도착하기 때문입니다. F 워드는 최대 45000이며, 이는 Haas NGC 설명서가 허용하는 가장 큰 `G93` F입니다. **Use rotary brake codes** 옵션을 사용하면 M11은 첫 번째 `G93` 이동 앞에, M10은 `G94` 뒤에 옵니다.

함께 제공되는 그 밖의 포스트 프로세서는 회전 이동에 대해 인버스 타임이나 분당 도 변환 없이 일반 F 워드를 출력합니다. 기계 파일에 로터리의 속도가 지정되어 있으면 기계 검사가 그 속도를 기준으로 이동을 판정하며, `fanuc-lathe.cps`은 기계에 C 속도가 지정되어 있지 않으면 C축 급속 이송을 거부합니다. 이러한 포스트 프로세서의 경우, 동시 이동에 인버스 타임 이송 속도가 필요한 컨트롤에서는 출력된 프로그램을 그대로 사용할 수 없습니다.

## 연속 로터리 이동용 포스트 프로세서

TCP 출력을 지원하는 포스트 프로세서인 `fanuc.cps`와 `doosan-dnm.cps`는 절삭 중에 변하는 로터리 값을 출력합니다. `tormach.cps`은 TCP 없이 작업 내에서 변하는 X 둘레의 A를 출력합니다. 각 점을 직접 테이블 좌표계로 변환하고, A가 360을 넘어도 계속 누적하며(PathPilot은 A를 롤오버하지 않음), A를 회전시키는 이동을 인버스 타임(`G93`)으로 출력하되 이송 속도와 기계에 지정된 A 속도를 넘지 않게 합니다. `haas.cps`도 위의 이송 속도 규칙에 따라 TCP 없이 X 둘레의 A 연속 이동을 출력합니다. 이 모드를 지원하지 않는 포스트 프로세서는 거부합니다. [기계, 기구학 및 TCP](@/guide/multi-axis/machines-and-tcp.md)를 참조하십시오.

## Checks

로터리 작업은 방사 방향 필드 검사를 실행합니다. 커터의 띠 영역을 피팅된 스킨, 소재, 부품과 대조하여 과절삭을 확인합니다. 약속된 것보다 거칠게 가져온 메시는 그 초과분만큼 여유량에서 차감되며, 초과분이 여유량을 넘으면 작업이 거부됩니다. 소재는 셋업의 소재 솔리드입니다.

## 끝면과 척

Rotary Parallel은 모델 전체를 정삭하며, 여기에는 축까지 내려가는 양쪽 두 끝면도 포함됩니다. 로터리에 장착한 환봉은 한쪽 끝에서 고정됩니다. 환봉이 척 안으로 이어지는 위치에서 모델이 끝나면, 그 끝면의 패스는 환봉을 관통해 자르는 절삭이 됩니다. 따라서 Rotary Parallel은 소재를 읽습니다. 소재가 모델의 한쪽 끝을 공구 지름 하나보다 더 넘어 이어지면 볼 중심은 그 끝을 넘어가지 않습니다. 끝면은 남겨지며, 작업의 메모에 해당 끝이 표시됩니다. 소재가 모델과 함께 끝나거나 공구 지름 하나 이하만큼 더 이어지면 끝면은 축까지 절삭됩니다. CamCraft가 실제로 있는 재료를 인식하도록 소재를 실제 환봉 길이만큼 만들고, 에어컷으로 프로그램을 검증하십시오. 이 규칙을 바꾸는 설정은 없습니다.

Rotary Offset은 절삭하는 각 레벨마다 로터리를 두 바퀴 회전시킵니다. 함께 제공되는 microARC 4 파일은 A 이동 거리 제한을 지정하지 않으며 A의 연속 누적을 허용합니다. 이전의 -360..360 이동 거리 거부는 더 이상 적용되지 않습니다. 사용자 정의 기계 파일에는 A 이동 거리를 지정할 수 있으며, 포스트 프로세서는 그 제한을 넘는 누적값을 거부합니다. 이는 실제 기계의 컨트롤 설정, 케이블 또는 고정구를 검증하지 않습니다.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## 테이블 오른쪽에 설치한 로터리

따라 하기 예제([인덱스](@/guide/getting-started/first-4axis-part.md) 및 [연속](@/guide/getting-started/first-continuous-4axis-part.md))에서는 척을 -X 끝에 둡니다. X0은 환봉의 자유단 끝면에 있고 환봉은 -X 방향으로 뻗습니다. microARC 4는 테이블 오른쪽에 설치할 수도 있습니다. 이 경우 척은 +X 끝에 있고 환봉은 X0에서 +X 방향으로 뻗습니다. 달라지는 점은 다음과 같습니다.

1. **기계 파일.** 로터리 `axis` 벡터의 부호는 A의 방향(회전 감각)입니다(`assets/machines/AGENTS.md`). 오른쪽에 설치하면 유닛의 양 끝이 뒤바뀌므로, 양의 A는 기계 +X를 기준으로 부품을 반대 방향으로 회전시킵니다. **Tormach 770MX + microARC 4 (right side)**(`tormach-770mx-microarc4-right.mch`)를 장착하십시오. 이 파일은 왼쪽용 파일 `tormach-770mx-microarc4.mch`에서 `arc4` 부품에 `"axis": [-1.0, 0.0, 0.0]`를 지정한 것입니다. Tormach 포스트 프로세서는 이 파일에 대해 A 워드의 부호를 반전합니다. 90도 틸팅은 `G0 A-90`으로 출력됩니다(`crates/app/tests/tormach_fourth_axis.rs`의 `a_reversed_a_vector_posts_the_angle_negated`으로 고정됨). 테이블의 어느 쪽에 있는지만으로 결정하지 마십시오. 아래의 MDI 확인으로 결정하십시오.
2. **부품 방향.** 환봉의 자유단 면을 G54 X0에 두고 척 쪽 끝을 +X에 둡니다. Y0과 Z0은 이전과 같이 A 중심선 위에 그대로 둡니다. 모델과 소재는 기계에 놓인 그대로 환봉이 X0에서 +X 방향으로 뻗도록 배치합니다. 소재가 모델의 척 쪽 끝면(이제 +X 끝)을 지나 공구 지름 하나보다 더 길게 이어지면 Rotary Parallel은 그 끝면을 남겨 두며, 작업의 메모에 어느 끝인지 표시됩니다. 소재는 실제 환봉과 같은 길이로 만드십시오.
3. **기계에서 A 방향을 확인하십시오.** MDI에서 공구를 충분히 떨어뜨린 상태로 A0에서 `G0 A90`을 실행합니다. 기계 앞쪽(-Y)을 향한 면이 위로 올라오면 `tormach-770mx-microarc4.mch`를 사용합니다. 뒤쪽(+Y)이 올라오면 오른쪽용 파일을 사용합니다. 변경한 후에는 포스트 프로세서를 다시 실행합니다. 이 확인을 통과하기 전에는 프로그램을 실행하지 마십시오.

**포스트 프로세서의 출력 결과.** [인덱스 가공 따라하기](@/guide/getting-started/first-4axis-part.md)의 부품을 좌우 끝을 뒤바꿔 오른쪽에 놓고 오른쪽용 파일을 사용하면, 왼쪽용 프로그램에서 각 X, Y, I, J 워드의 부호가 바뀐 프로그램이 출력됩니다. Z 워드는 바뀌지 않습니다. 왼쪽용 A 워드는 `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`입니다. 오른쪽에서도 동일하지만, 환봉 아래쪽 면은 `G0 A-180`로 출력됩니다. 이는 A180과 같은 위치이지만, A90에서 출발하면 로터리가 90도가 아니라 반대 방향으로 270도 회전합니다. 각 인덱스 전에 Z는 `G53 G0 Z0` 위치에 있습니다. 테스트 `the_first_4axis_part_on_the_right_side_posts_the_turned_program`(`crates/app/tests/first_4axis_part_right_side.rs`)가 이를 고정합니다.

이 페이지에는 아직 오른쪽용 프로그램의 시뮬레이터 판독 결과가 없으며, A를 반전시키는 PathPilot 설정에 대한 판독 결과도 없습니다. 컨트롤에서 그런 설정을 하면 A가 두 번 반전되므로(포스트 프로세서에서 한 번, 컨트롤에서 한 번), 둘 중 하나만 사용하고 위의 MDI 확인과 에어컷 절삭으로 검증하십시오.

## 레시피: A축 테이블에서 축 정삭하기

1. Doosan DNM 또는 microARC 4 기계와 해당 포스트 프로세서를 장착합니다.
2. 축(shaft)의 축선이 X를 따르도록 가져오고, 공작물 좌표계 오프셋을 로터리의 중심선 위에 둡니다.
3. 황삭용으로 **Rotary Offset**을 추가하고, 반경 방향 **Stepdown**과 상단 및 하단 스테이션을 설정합니다.
4. 볼 공구로 **Rotary Parallel**을 추가하고, Cusp height는 0.05, 리드 틸트와 측면 틸트는 영으로 설정합니다.
5. 둘 다 실행하고, 거부 메시지가 있으면 읽습니다. Doosan 포스트 프로세서로 출력합니다.

부품을 정삭하는 것과 같은 패스로 황삭하려면, Rotary Offset 대신 Rotary Parallel의 Passes 탭에서 **Stepdown (radial)** 값을 설정하고 정삭용으로 **Stock to leave**를 지정합니다. 그러면 소재의 바깥 반경에서 정삭 여유까지 레벨별로 나누어 패스를 절삭하며, 에어컷만 하게 되는 이동은 건너뜁니다. 절입 깊이를 지정하지 않은 두 번째 Rotary Parallel로 마무리합니다. [Rotary Parallel의 절입 깊이](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel)를 참조하십시오.

<a id="rotary-flow"></a>

## Rotary Flow

데스크톱의 **Multi-axis** 그룹에서 **Rotary Flow**를 선택하거나, MCP를 통해 `rotary_flow` 작업을 만듭니다. 볼 커터 공구를 사용하고 모델에서 가이드 체인을 선택합니다. 체인 두 개는 밴드 하나의 경계가 되고, 세 개 이상이면 연속된 밴드를 가공합니다. 나선형 체인 하나로 한 바퀴 전체를 정의할 수 있습니다. 이 작업은 볼이 쓸고 지나가는 영역을 부품과 대조해 검사합니다. 축 제어, 설정, 거부 조건은 [Rotary Flow 레퍼런스](@/guide/multi-axis/operations-multiaxis.md#rotary-flow)에 있습니다.

둥글지 않은 부품(타원형, 로브형 부품, 블레이드)을 환봉 소재에서 황삭하려면 Passes 탭에서 **Stepdown (radial)** 값을 설정합니다. 그러면 작업이 같은 패턴을 레벨별로 절삭하며, 각 레벨은 바로 위 레벨보다 절입 깊이 하나만큼 안쪽에 유지됩니다. 소재의 바깥 반경에서 정삭 여유까지 진행하고, 에어컷만 하게 되는 이동은 건너뜁니다. 밴드가 소재 전체를 덮지 않으면 그 옆에 벽이 남는데, 깊은 레벨에서 섕크가 이 벽에 부딪힐 수 있습니다. 이 경우 verify가 포스트 프로세서 출력을 차단합니다. 그런 다음 절입 깊이를 지정하지 않은 두 번째 Rotary Flow로 마무리합니다. [Rotary Flow의 절입 깊이](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow)를 참조하십시오.

<a id="rotary-guided"></a>

## Rotary Guided

데스크톱의 **Multi-axis** 그룹에서 Rotary Flow 옆에 있는 **Rotary Guided**를 선택하거나, MCP를 통해 `rotary_guided` 작업을 만듭니다. 볼 커터 공구를 사용하고, 비틀린 환봉의 플루트 모서리처럼 모델에서 가이드 체인을 하나 이상 선택합니다. 각 패스는 가이드처럼 휘어진 채 부품의 길이를 따라 한 방향으로 진행합니다. 가이드는 패스의 방향을 유도할 뿐 영역의 경계를 정하지는 않습니다. 패스는 부품의 둘레 전체를 덮으며, Passes 탭의 **Axial window**로 축 방향 범위를 제한합니다.

비틀림 방향이 바뀌는 환봉의 작업 예제 레시피:

1. Rotary Parallel에서와 같이 환봉을 A축에 장착하고, 그 위에 둥근 소재를 설정합니다.
2. 볼 공구(예: 6 mm 볼)로 **Rotary Guided**를 추가합니다.
3. Geometry 탭에서 플루트 하나의 모서리 체인을 선택합니다. 패스 방향으로 환봉을 따라 이어지는 모서리를 선택하고, 끝단 루프는 선택하지 않습니다(끝단 루프는 Rotary Flow에서 사용합니다). Ctrl+click으로 플루트 모서리의 각 조각을 추가하면 칩에 **Guide 1**이 표시됩니다. 첫 번째 체인이 축 방향으로 닿지 않는 구간이 있으면 **Guide 2**용으로 두 번째 체인을 선택합니다. 축 방향으로 겹치는 가이드는 같은 방식으로 비틀려야 하며, 그렇지 않으면 작업이 해당 가이드의 이름을 밝히며 거부합니다.
4. **Cusp height**(또는 직접 지정한 **Stepover**)를 설정하고, 길이의 일부만 가공하려면 **Axial window**를 설정합니다.
5. 생성합니다. 메모에는 비틀림 방향이 바뀌는 위치가 표시되며, A축은 그 위치에서 반전합니다. Tormach PathPilot 포스트 프로세서로 출력합니다. 이 종류의 골든 프로그램과 카탈로그 케이스가 고정하는 포스트 프로세서가 바로 이것입니다.

정삭 전에 같은 패스로 환봉을 황삭하려면, 첫 번째 Rotary Guided의 Passes 탭에서 **Stepdown (radial)** 값을 설정하고 정삭용으로 **Stock to leave**를 지정합니다. 이 작업은 소재의 바깥 반경부터 아래로 레벨별로 패스를 절삭하며, 각 레벨은 바로 위 레벨보다 절입 깊이 하나만큼 안쪽에 유지되고, 에어컷 구간은 건너뜁니다. 셋업의 소재와 센터 컷이 가능한 볼 공구가 필요합니다. 그런 다음 절입 깊이를 지정하지 않은 두 번째 Rotary Guided로 마무리합니다. [Rotary Guided의 절입 깊이](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided)를 참조하십시오.

축 방향으로 되돌아가는 끝단 루프나 다른 가이드, 한 스테이션에서 서로 어긋나는 두 가이드, 플랫 공구, 직접 지정한 리드 틸트 또는 측면 틸트는 해당 항목의 이름을 밝히며 거부됩니다. 설정과 전체 목록은 [Rotary Guided 레퍼런스](@/guide/multi-axis/operations-multiaxis.md#rotary-guided)에 있습니다.

## 구현되지 않은 기능

- 2D 도면(각인 텍스트 또는 패턴)을 원통 둘레에 감는 기능. Engrave(각인)와 Trace는 평평한 평면을 절삭하며, 도면을 로터리 위에 펼쳐 감는 작업은 없습니다.
- 임의의 로터리 구성에 대한 역시간 이송 속도. Tormach와 Haas의 연속 모드는 X를 중심으로 하는 A축 테이블을 지원합니다.
- Rotary Parallel의 축 방향 한계를 지정하는 설정. 어느 끝면을 남길지는 소재만으로 결정됩니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
