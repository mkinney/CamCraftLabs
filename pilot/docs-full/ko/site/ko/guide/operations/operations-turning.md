+++
title = "선삭 작업"
description = "선삭 종류마다 한 절씩 용도, 주요 설정과 기본값, 사용하는 공구, 가장 자주 접하게 되는 거부 사항을 설명합니다."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

이 페이지는 [작업](@/guide/operations/_index.md) 리본의 **Turning** 그룹에 있는 종류, 즉 단면 가공(Facing), 프로파일 황삭(Profile Rough), 프로파일 정삭(Profile Finish), 홈 황삭(Groove Rough), 홈 정삭(Groove Finish), 절단(Part), 나사 가공(Threading), 모따기(Chamfer), 테이퍼(Taper), 다중 패스(Multi-Pass), 총형(Form), 보링(Bore)의 참조 문서입니다. 리본은 선반 또는 밀턴(라이브 툴링) 문서에서 이 종류들을 표시합니다. 탭 자체에 대해서는 해당 페이지를 참조하고, 거부의 일반적인 의미는 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

> **"밀턴(mill-turn)"의 두 가지 의미.**
>
> - **Mill-turn(라이브 툴링)**: 터릿의 구동 공구로 밀링도 하는 선반 또는 복합 선삭 센터이며, 보통 C축이 있고 Y축이 있는 경우도 있습니다. CamCraft에서 **Mill-turn**이라고 부르는 기계 종류가 이것입니다. 내장 `millturn.mch`(Multitasking 5-axis)과 기계 유형 **Mill-turning**가 해당합니다.
> - **밀링 머신에서의 선삭**: 밀링 머신을 선반으로 사용하는 것입니다. 부품은 밀링 스핀들에서 회전하고, 선반 공구는 테이블 위에 세워 고정하며, 각 공구에는 자체 공작물 좌표계 오프셋이 있습니다. 이 셋업 모드는 #2580의 연구에 따라 MCP를 통해 사용할 수 있습니다. 선삭과 중심 위치의 드릴(Drill) 작업은 허용하지만, 밀링과 교차 구멍 드릴 가공은 거부합니다. 전체 UI와 포스트 프로세서 출력 절차는 아직 제공되지 않습니다.
>
> 이 안내서에서 "밀턴"은 항상 라이브 툴링 방식을 뜻합니다.

길이 단위는 mm(인치 문서에서는 inch)이고, 이송 속도 단위는 mm/min(in/min)입니다. 아래 기본값은 새로 만든 작업의 초기값입니다. 이송 속도 1200, 플런지 이송 속도 300, 소재 상단 위 25의 안전 거리 높이, 모델 상단의 Top of Part Z(부품 상단 Z), 모델 하단의 낮은 높이(Bottom of Part Z 또는 Parting Plane Z(절단 평면 Z)), 공차 0.05입니다. 단면 가공(Facing)은 예외로, 소재 상단에서 시작하여 모델 상단까지 면을 가공합니다. 종류를 변경한 작업은 기존 수치를 그대로 유지합니다.

파란색은 작업의 이동, 주황색 점선은 접근과 후퇴, 회색은 공작물을 나타냅니다. 이 개략도는 생성된 NC 경로가 아니며 축척이 없습니다.

## 모든 선삭 종류의 공통 사항

**시작점과 종료점.** 선삭 종류는 모델을 축을 중심으로 회전시킨 형상을 기준으로 작동합니다. 한계는 두 높이 사이에서 읽은 회전 프로파일 자체의 실루엣이며, Boundary(경계) 설정은 적용되지 않습니다. 나사 가공(Threading)을 제외한 모든 종류는 Geometry 탭에서 **Start point**와 **Exit point**를 지정받으며, 각각은 선반 (Z, X) 평면의 점입니다(MCP: `picks`. 각 선택점은 `z`를 지정하며, 반경은 선삭 축을 기준으로 읽습니다). 첫 번째 패스는 시작점에서 시작하고 마지막 패스는 종료점에서 빠져나갑니다. 점을 지정하지 않으면 경로는 이전과 같습니다. 나사 가공(Threading)은 자체 시작 규칙을 유지합니다. 사용할 수 없는 점은 거부되며, 거부 메시지에 작업과 점의 이름이 표시됩니다.

- 단면 가공(Facing), 프로파일 황삭(Profile Rough), 프로파일 정삭(Profile Finish), 모따기(Chamfer), 테이퍼(Taper), 다중 패스(Multi-Pass)(노즈 인서트 종류): 점은 소재에서 벗어난 빈 공간에 있어야 하고, 그 점을 오가는 급속 이송은 환봉을 가로지르면 안 되며, 그 점과 절삭 사이의 이송에서는 노즈가 부품에 닿지 않아야 합니다. 불가능한 점은 거부되며, 거부 메시지에 그 이름이 표시됩니다.
- 홈 황삭(Groove Rough)과 홈 정삭(Groove Finish): 날 검사 규칙은 원 하나가 아니라 날의 폭을 검사합니다. 다음은 모두 거부됩니다. 환봉 반경 안쪽에 있거나 환봉의 자유단보다 날 폭의 절반만큼 앞에 있는 점, 환봉을 가로지르는 급속 이송, 날이 지나가는 띠 영역이 부품과 정삭 여유에 닿는 이송(즉 날의 한쪽 측면이 홈 벽을 관통하게 되는 이송), 날의 길이 방향을 따라 들어오지 않는 이송, 원호가 있는 날 경로상의 점입니다.
- 절단(Part)은 커프(kerf) 중심, 날의 양쪽 측면, 선택한 조각을 유지합니다. 최종 커프 검사는 전체 경로에 대해 실행됩니다. 총형 선삭(Form Turning)은 크라운 프로파일과 각 골에서의 반경 방향 절삭을 유지하며, Z의 변화는 선택한 반경에서 빈 공간을 지나 이동합니다. 보링(Boring)은 중심에 맞춘 노즈와 벽 사이의 반경 방향 접근 또는 후퇴에서는 반경을 받고, 중심에 맞춘 노즈 반경에서는 축 방향 경로상의 Z를 받습니다. 보링(Boring)은 노즈, 헤드, 섕크를 부품, 원소재, 완료된 절삭에 대해 검사하며, 안전함을 입증할 수 없는 대각선 경로는 거부합니다. 전체 인서트 검사에는 고정된 고정구와 회전하는 조가 포함되며, 포스트 프로세서 출력 시 현재의 고정구 배치에 대해 이 검사를 반복합니다. 외경 종류의 안전 거리 영역은 보수적으로 잡혀 있으므로, 국부 단차 옆의 선택점은 거부될 수 있습니다.

**공구.** 각 종류는 공구 종류를 검사합니다. 단면 가공(Facing), 프로파일 황삭(Profile Rough), 프로파일 정삭(Profile Finish), 모따기(Chamfer), 테이퍼(Taper), 다중 패스(Multi-Pass)는 선삭 인서트를 사용합니다. 홈 황삭(Groove Rough), 홈 정삭(Groove Finish), 절단(Part)은 홈 가공 날을 사용합니다. 나사 가공(Threading)은 나사 인서트를, 총형(Form)은 총형 게이지를, 보링(Bore)은 보링 바를 사용합니다. 잘못된 공구는 거부되며, 거부 메시지에 그 이름이 표시됩니다("'<tool>' is a <kind>; a <operation> operation cuts with a ..."(해당 공구는 다른 종류이며, 이 작업은 지정된 공구로 절삭함)). 인서트의 노즈 반경, 날의 폭, 나사 인서트의 폭과 나사산 각도, 총형 게이지의 띠 폭과 크라운 반경은 작업이 아니라 공구에서 설정합니다.

**스핀들 축.** 선반은 공작물 좌표계 오프셋을 통해 모든 지름을 월드 Z를 중심으로 프로그램합니다. 부품의 축이 포스트 프로세서가 출력할 수 있는 범위를 넘어 월드 Z에서 기울어져 있거나 원점에서 벗어나 있으면, 그 부품은 생성 전에 거부되고 포스트 프로세서에서도 다시 거부됩니다: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it"(부품의 회전축이 선반 스핀들이 아님: 월드 Z에서 기울어져 있음. 부품의 축을 월드 Z에 정렬하고 공작물 좌표계 오프셋을 그 위로 옮길 것).

**절삭 속도와 회전당 이송 속도.** 선삭 인서트, 홈 가공 날, 총형 게이지, 보링 바는 공구 페이지에서 선삭 데이터인 **Surface speed**(m/min, 인치 문서에서는 ft/min), **Feed per rev**(mm/rev), 자체 **Max rpm**을 지정할 수 있습니다. 이를 지정하면 나사 가공(Threading)을 제외한 모든 선삭 종류에서 포스트 프로세서가 주속 일정 제어(G96)를 출력합니다. 지정하지 않으면 공구의 rpm이 출력됩니다(G97). 나사 가공(Threading)은 항상 일정한 rpm으로 실행됩니다. 동기 패스에는 일정한 rpm이 필요하기 때문입니다. Feeds 탭의 추천값은 소재의 스윙 지름을 읽습니다. 추천값을 적용하면, 표의 회전당 이송 속도로 포스트 프로세서에서 출력되는 mm/min 이송 속도가 설정됩니다.

**rpm 상한.** 셋업에는 척 또는 콜릿의 정격 최대 rpm을 지정할 수 있습니다(Setups 페이지의 공작물 고정 행). 일정 절삭 속도 제어의 회전수는 기계의 한계, 공구의 한계, 이 정격 한계 중 가장 낮은 값으로 제한됩니다. 이 한계를 넘는 일정 rpm 구간은 포스트 프로세서에서 거부되며, 알리지 않고 값을 낮추는 일은 절대 없습니다: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (작업이 공작물을 셋업의 공작물 고정 최대값을 넘는 회전수로 돌리므로, 공구의 rpm을 낮추거나 척의 실제 정격을 지정해야 한다는 뜻).

**공구 홀더.** 선반에 고정된 공구의 바디는 모든 이동에서 그 순간의 소재 상태를 기준으로 검사합니다. 절삭하는 날 부분의 풋프린트만 재료에 닿을 수 있습니다.

**작업 스핀들에서 가공할 수 없는 경우.** 선반 포스트 프로세서는 선삭 작업 종류와 스핀들 축상의 드릴 작업에서 공작물을 회전시킵니다. 선반 포스트 프로세서로 보낸 밀링 작업 종류는 거부됩니다("a <kind> operation would be posted on the work spindle
- ..."). 단, 해당 경로에 C 각도가 지정되어 있으면 예외입니다. 이는 라이브 툴 작업으로, 공구가 회전하고 공작물은 C축에서 고정됩니다.

## 페이싱

<!-- catalog:examples:start -->
**예제 사례**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![회전하는 환봉의 끝면을 페이싱하는 반경 방향 패스의 측면 뷰.](../../../operation-paths.svg#Facing)

**용도:** 환봉 끝을 축에 직각으로 페이싱하며, 부품 상단에서 페이싱 평면까지 단계적으로 들어갑니다. 프로파일 가공 전에 끝면을 정리할 때 선택하십시오. 프로파일 작업 종류는 환봉을 따라 선삭하며, 끝면을 가로질러 가공하지 않습니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 페이싱 평면 Z | 소재 상단 위 25 / 소재 상단 / 모델 상단 |
| 높이 | 절입 깊이(단마다의 축 방향 진입) | 0.5 |
| 패스 | 공차 | 0.05 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

절입 깊이는 인서트 노즈 반경의 두 배 미만이어야 합니다. 그렇지 않으면 단 사이에 산이 남습니다.

**일반적인 거부 메시지:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (절입 깊이가 노즈가 미치는 범위를 넘으므로 절입 깊이를 줄여야 함); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (페이싱은 선이 아니라 원호가 필요함. 이 노즈 반경은 수학적인 점이며 점으로는 페이싱할 수 없음); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (페이싱할 대상이 없음. 페이싱 평면이 부품과 소재 양쪽의 상단 높이 이상에 있음); "the facing ladder would run ... stations - the stepdown is far too fine ..." (페이싱 단계 수가 지나치게 많음. 절입 깊이가 너무 작음).

## 프로파일 황삭(Profile Rough)

<!-- catalog:examples:start -->
**예제 사례**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![선삭 프로파일 바깥쪽의 연속 황삭 패스의 측면 뷰.](../../../operation-paths.svg#ProfileRough)

**용도:** 반경 방향의 단을 차례로 내려가며 외경 프로파일을 황삭하고, 정삭 패스를 위한 얇은 여유층을 남깁니다. 프로파일 정삭(Profile Finish) 전에 선택하십시오. 황삭과 정삭을 한 작업에서 하려면 멀티 패스를 선택하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 높이 | 절입 깊이(단마다의 반경 방향 쉘) | 0.5 |
| 높이 | 정삭 여유 | 0.25 |
| 패스 | 공차 | 0.05 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

공구는 윈도우의 한쪽 끝에서 플런지하여 들어가고 다른 쪽 끝으로 빠져나옵니다.

프로파일 황삭(Profile Rough)은 원뿔과 직각 숄더가 있는 회전체 부품을 받아들입니다. 법선들이 공통 회전축을 갖지 않는다는 이유로 이러한 모델을 거부하던 생성 과정은, 이제 패싯 법선의 공통점을 통상의 거리 공차 이내에서 다시 맞추고, 원래의 모든 접점이 그 공차 이내에 있을 때에만 다시 맞춘 결과를 사용합니다. 접촉 검사와 거부 검사의 한계값은 그대로이며, 축에서 벗어난 큰 덩어리가 있는 부품은 여전히 해당 이름을 밝히며 거부됩니다.

**일반적인 거부 메시지:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (절입 깊이가 노즈가 미치는 범위를 넘음. 해당 반경의 볼이 제거할 수 있는 쉘 두께에 한계가 있으므로 절입 깊이를 줄여야 함); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (이 정삭 여유 값은 소재를 더 제거하라는 뜻이 됨. 프로파일 자체는 정삭 패스가 담당함); "nothing to turn - the height window holds no length of the bar" (선삭할 대상이 없음. 높이 윈도우에 환봉 길이가 전혀 들어 있지 않음); "the roughing ladder holds no rung" (황삭 단계에 단이 하나도 없음); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (황삭의 반경 방향 단 수가 지나치게 많음. 절입 깊이 문제).

## 프로파일 정삭(Profile Finish)

<!-- catalog:examples:start -->
**예제 사례**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![선삭 프로파일을 따라가는 정삭 패스 한 번의 측면 뷰.](../../../operation-paths.svg#ProfileFinish)

**용도:** 인서트의 노즈가 완성 프로파일을 따라 한 번 주행합니다. 프로파일 황삭(Profile Rough) 후에(또는 소재가 이미 완성 형상에 가까운 경우에) 선택하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

절입 깊이는 없습니다. 한 번의 주행이 곧 패턴입니다.

**일반적인 거부 메시지:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (프로파일 가공은 선이 아니라 원호가 필요함. 이 노즈 반경은 수학적인 점이며 점으로는 프로파일을 따라 주행할 수 없음); "nothing to turn - the height window holds no length of the bar" (선삭할 대상이 없음. 높이 윈도우에 환봉 길이가 전혀 들어 있지 않음); "the turned profile has nothing to ride" (선삭 프로파일에 따라 주행할 대상이 없음).

## 홈 황삭

<!-- catalog:examples:start -->
**예제 사례**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![홈을 가로지르는 연속적인 블레이드 플런지의 측면 뷰.](../../../operation-paths.svg#GrooveRough)

**용도:** 홈 가공 블레이드로 플런지를 반복하여 홈을 파 내려가며, 벽과 바닥면에 얇은 여유층을 남깁니다. 프로파일에 언더컷(노즈 인서트가 닿을 수 없는 홈)이 있는 곳에서는 프로파일 황삭(Profile Rough) 대신 선택하십시오. 홈 정삭으로 마무리하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 높이 | 절입 깊이 | 0.5 |
| 높이 | 정삭 여유 | 0.25 |
| 패스 | 공차 | 0.05 |
| 이송 속도 | 플런지 이송 속도 | 300 |

블레이드의 폭이 곧 절단 폭(커프)입니다. 홈은 윈도우를 가로지르는 중심 위치들을 따라 절삭됩니다.

**일반적인 거부 메시지:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (윈도우가 블레이드 폭보다 좁아 요청한 위치에 홈이 들어갈 수 없음); "a blade of width ... cuts no band ..." (이 폭의 블레이드는 띠 모양 영역을 절삭하지 못함); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (이 정삭 여유 값은 소재를 더 제거하라는 뜻이 됨. 바닥면은 바닥면이며 음수 여유는 있을 수 없음); "grooving needs a positive stepdown" (홈 가공에는 양수의 절입 깊이가 필요함); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (중심 스윕의 패스 수가 지나치게 많음. 블레이드가 윈도우에 비해 너무 좁음).

## 홈 정삭

<!-- catalog:examples:start -->
**예제 사례**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![완성된 홈 바닥면까지의 블레이드 플런지의 측면 뷰.](../../../operation-paths.svg#GrooveFinish)

**용도:** 중심 위치마다 홈의 바닥면까지 플런지를 한 번씩 하며, 여유를 남기지 않습니다. 홈 황삭 후에 선택하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 이송 속도 | 플런지 이송 속도 | 300 |

**일반적인 거부 메시지:** 홈 황삭의 윈도우 및 블레이드 관련 거부 메시지, 그리고 "nothing to groove - the height window holds no length of the bar" (홈을 가공할 대상이 없음. 높이 윈도우에 환봉 길이가 전혀 들어 있지 않음).

## 절단

<!-- catalog:examples:start -->
**예제 사례**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![스핀들 축을 향하는 반경 방향 절단 경로 하나의 측면 뷰.](../../../operation-paths.svg#Part)

**용도:** 홈 가공 블레이드로 절단 평면에서 완성된 부품을 환봉에서 잘라 냅니다. 단계는 환봉의 전체 높이를 관통하며 내려가고, 마지막 단에서 날끝이 축에 도달합니다. 마지막 작업으로 선택하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 절단 평면 Z | 소재 상단 위 25 / 모델 하단 |
| 높이 | 절입 깊이(단마다의 반경 방향 진입) | 0.5 |
| 패스 | 공차 | 0.05 |
| 패스 | 부품으로 삼을 쪽 | 절단 조각 |
| 패스 | 후면 소재 | 0 |
| 이송 속도 | 플런지 이송 속도 | 300 |
| 환봉 피더 | 절단 전 환봉 로드 / 환봉 전진 | 꺼짐 / 피더 스토퍼 |
| 환봉 피더 | 절단 후 부품 언로드 / 서브 스핀들로 이송 | 끔 / 끔 |
| 환봉 피더 | 프로브 허용 한도 | 꺼짐 |

**The part is**는 어느 조각이 완성 부품인지 선택합니다. **Cut-off piece**는 자유단에서 절단되어 나온 조각을 남깁니다. **Chuck piece**는 척에 물린 조각을 남기고 자유단에서 자투리를 잘라 냅니다. 절단 폭(커프) 전체는 절단 평면의 스크랩 쪽에 놓입니다.

**Back stock**은 절단 폭(커프) 전체를 절단 평면에서 떨어진 쪽으로 옮깁니다. 부품의 끝면에는 나중의 페이싱 패스를 위해 이만큼의 재료가 남습니다. 영이면 블레이드의 측면이 평면에 놓입니다.

환봉 피더 탭은 툴패스의 형상을 바꾸지 않습니다. 이 탭은 포스트 처리된 프로그램이 절단 전후에 어떤 신호를 내는지를 정합니다. 두 번째 스핀들이 지정되어 있지 않은 기계에서는 **Transfer to sub-spindle** 옵션이 프로그램 게이트에서 거부됩니다. **Probe budget**를 지정하면 포스트 프로세서가 완성 부품의 측정을 출력하며, 재료가 모델 위로 이 한도를 넘어 남아 있으면 포스트 프로세서 출력을 보류합니다.

**일반적인 거부 메시지:** "nothing to part - the parting plane stands off the end of the bar" (절단할 대상이 없음. 절단 평면이 환봉 끝을 벗어나 있음); "nothing to part - the parting plane stands in the air past the bar's top" (절단할 대상이 없음. 절단 평면이 환봉 상단 너머의 빈 공간에 있음); "parting needs a positive stepdown" (절단에는 양수의 절입 깊이가 필요함).

## 나사 가공

<!-- catalog:examples:start -->
**예제 사례**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![회전하는 환봉에서 동기화된 헬리컬 나사 가공 패스의 뷰.](../../../operation-paths.svg#Threading)

**용도:** 모델링된 나사(회전체 V 단면)를 나사 가공 인서트로 일산식(single-point) 나사 가공하며, 패스마다 깊이가 증가합니다. 모든 패스는 척 쪽으로 진행합니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 패스 | 피치 | 2 |
| 패스 | 깊이 | 1.08 |
| 패스 | 진입 | 0.4 |
| 패스 | 나사 방향 | 오른나사 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

V의 각도는 작업이 아니라 공구(공구의 형상 각도)에서 정해집니다. 오른나사는 포스트 프로세서가 M03으로 출력하고, 왼나사는 M04로 출력하며 이때 인서트는 역회전용으로 장착합니다. 나사 가공에서는 포스트 프로세서가 일정 rpm(G97)을 출력합니다.

**Repeat each depth** 옵션은 Passes에서 기본적으로 꺼져 있으며, 각 황삭 패스를 같은 깊이, 같은 나사산 플랭크, 같은 나선 위상으로 반복합니다. 정삭 패스나 골 스프링 패스는 반복하지 않습니다. G32/G33 출력에는 이 반복 패스가 포함됩니다. Fanuc과 Tormach PathPilot의 G76 사이클은 각 황삭 깊이를 한 번만 절삭하므로 이 옵션을 거부합니다.

Fanuc **G76** 포스트 프로세서 옵션을 사용하면 정삭 여유량과 스프링 패스 횟수가 검증된 패스를 기술합니다. 기본 미터 나사는 이제 전체 깊이 패스가 한 번 더 생기지 않도록 `R0` 대신 `R0.4`를 씁니다. G32는 계속 기본 출력입니다. G76은 교호 진입, 패스가 하나뿐인 나사, 또는 나사산 플랭크 각의 두 배 값이 0, 29, 30, 55, 60, 80도가 아닌 경우를 거부합니다. 또한 반올림된 워드로는 검증된 패스 수와 일치시킬 수 없는 스케줄도 거부합니다. 이는 소프트웨어 검사입니다. Fanuc의 플랭크 진입 G76 동작은 여전히 컨트롤에서 실행하여 확인해야 합니다. 가공 전에 프로그램을 읽고 컨트롤의 사이클을 확인하십시오.

나사 커널은 유한한 양수가 아닌 피치, 깊이 또는 진입 값과, 유한하지 않은 이송 속도 또는 플런지 이송 속도를 해당 항목의 이름을 밝히며 거부합니다. 이러한 값에 대해서는 이동을 출력하지 않습니다.

**자주 나오는 거부 메시지:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..."(나사 가공할 대상 없음 - 환봉 표면에서 아래로 내려가는 골이 구간에 없음: 나사 가공은 모델링된 나사를 절삭함); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..."(이 폭의 인서트는 해당 피치에 맞지 않음 - V가 절삭하도록 지정된 홈보다 넓음); "a thread ... deep on a bar of ... crest radius runs past the axis ..."(해당 산마루 반경의 환봉에서 이 깊이의 나사는 축을 넘어감); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance"(자체 공차 이내 깊이의 나사는 산마루와 구별할 수 있는 골이 없음 - 나사를 더 깊게 하거나 공차를 더 좁히십시오); "the bar's axis stands ... degrees off the spindle ..."(환봉의 축이 스핀들에서 해당 각도만큼 벗어나 있음); "the thread would run more than ... turns ..."(나사가 해당 회전수를 넘게 됨); "threading needs a positive pitch"(나사 가공에는 양수의 피치가 필요함)(깊이 또는 진입도 마찬가지).

## 모따기

<!-- catalog:examples:start -->
**예제 사례**

- [선삭/윤곽 정삭](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![모델링된 모따기를 가로지르는 선삭 패스의 측면 뷰.](../../../operation-paths.svg#Chamfering)

**용도:** 모델에 이미 있는 모따기를 지정한 각도에서 선삭 인서트로 따라가며 가공합니다. 모델링된 원뿔 하나만 좁은 구간 안에서 따로 절삭하려면 Profile Finish(프로파일 정삭) 대신 이 작업을 선택하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 패스 | 원통 기준 각도 | 45° |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

**자주 나오는 거부 메시지:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it"(이 구간의 모델은 해당 각도의 모따기가 아님 - 해당 스테이션에서 모델 외피가 지정한 원뿔에서 벗어나 있음. 면을 모델링하거나 구간을 그 면에 맞게 좁히십시오); "a chamfer of ... degrees is a face - facing is its own kind"(이 각도의 모따기는 면임 - 단면 가공은 별도의 작업 종류임); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..."(이 각도의 모따기는 원통임 - 이 작업 종류는 원뿔만 다룸).

## 테이퍼

<!-- catalog:examples:start -->
**예제 사례**

- [선삭/테이퍼 정삭](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![모델링된 테이퍼를 따라가는 선삭 패스의 측면 뷰.](../../../operation-paths.svg#TaperTurning)

**용도:** 지정한 두 직경 사이의 모델링된 테이퍼를 선삭 인서트로 따라가며 가공합니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 패스 | 하단 직경 / 상단 직경 | 20 / 16 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

이 직경들은 모델이 공차 안에서 반드시 지켜야 하는 약속입니다.

**자주 나오는 거부 메시지:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model"(모델이 지정한 원뿔이 아님 - 해당 스테이션에서 모델 외피가 테이퍼 선에서 벗어나 있음. 환봉을 그에 가깝게 황삭하거나 원뿔 프로파일을 모델에 만들어 넣으십시오); "a diameter of ... is not a size - the taper's ends stand on the axis or ..."(해당 직경은 치수가 아님 - 테이퍼의 끝이 축 위에 있거나 ...); "a taper that stands on the axis at both ends is a line, not a part ..."(양 끝이 모두 축 위에 있는 테이퍼는 선이지 부품이 아님).

## 다중 패스

<!-- catalog:examples:start -->
**예제 사례**

- [선삭/윤곽 정삭](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![선삭한 프로파일을 따라가는 황삭 패스와 정삭 패스의 측면 뷰.](../../../operation-paths.svg#MultiPassTurning)

**용도:** 외경 프로파일의 황삭과 정삭을 한 작업으로 수행합니다. 먼저 Profile Rough(프로파일 황삭)의 단계별 절삭을 하고, 이어서 황삭에서 남긴 여유를 정삭 패스들이 나누어 절삭합니다. 공구 하나로 둘 다 가공할 때는 Profile Rough와 Profile Finish(프로파일 정삭)를 짝지어 쓰는 대신 이 작업을 선택하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 패스 | 절입 깊이 | 0.5 |
| 패스 | 정삭 여유 | 0.25 |
| 패스 | 정삭 패스 | 3 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

**자주 나오는 거부 메시지:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile"(정삭 패스가 없는 다중 패스 선삭은 소재를 남김 - 프로파일은 정삭이 담당함); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64"(해당 횟수의 정삭 패스는 연마 순서이지 선삭 프로그램이 아님 - 이 작업 종류는 단계 수에 상한을 둠); 그리고 Profile Rough(프로파일 황삭)의 절입 깊이 및 정삭 여유 관련 거부 메시지.

## 총형

<!-- catalog:examples:start -->
**예제 사례**

- [선삭/부싱](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![총형 공구가 곡면 홈으로 플런지하는 모습의 측면 뷰.](../../../operation-paths.svg#FormTurning)

**용도:** 모델링된 총형 형상(바닥면이 곡면인 회전 홈)을, 연삭한 크라운이 그 형상과 일치하는 총형 게이지로 파 넣습니다. 바닥면이 게이지에 있는 원호일 때는 Groove Rough(홈 황삭) 대신 이 작업을 선택하십시오.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

설정할 깊이는 없습니다. 깊이는 모델이 정하고, 크라운은 공구에서 가져옵니다.

**자주 나오는 거부 메시지:** "nothing to form - no surface stands ... down from the bar in this window ..."(총형 가공할 대상 없음 - 이 구간에는 환봉에서 아래로 해당 거리만큼 내려간 표면이 없음); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..."(해당 반경의 크라운은 원호라고 할 수 없음 - 평평한 바닥면은 폭이 넓은 블레이드의 작업임); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower"(해당 폭의 밴드가 자체 크라운이 미치는 범위를 넘어 연삭되어 있음 - 더 좁게 연삭하거나 크라운을 더 얕게 하십시오); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window"(구간의 총형 표면 수가 이 커널이 한 작업에서 프로그램하는 한도를 넘음. 구간을 분할하십시오); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work"(해당 스테이션의 골에 맞는 크라운이 축 위에 있거나 축을 관통함 - 이는 구멍이며, 구멍은 보링 작업임).

## 보링

<!-- catalog:examples:start -->
**예제 사례**

- [선삭/부싱](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![기존 구멍의 벽을 따라가는 보링 바의 측면 뷰.](../../../operation-paths.svg#BoringTurning)

**용도:** 부품에 이미 있는 구멍의 안쪽 벽을, 노즈로 벽을 따라가는 보링 바로 선삭합니다. 모델에 있는 내경을 가공할 때 선택하십시오. 모델이 축 위에서 솔리드인 곳에서는 작업이 거부됩니다. 보링은 드릴 가공을 하지 않기 때문입니다.

| 탭 | 설정 | 기본값 |
|---|---|---|
| 높이 | 안전 거리 Z / 부품 상단 Z / 부품 하단 Z | 소재 상단 위 25 / 모델 상단 / 모델 하단 |
| 패스 | 공차 | 0.05 |
| 이송 속도 | 이송 속도 / 플런지 이송 속도 | 1200 / 300 |

보링한 구멍이 유지하는 치수는 공구에 설정한 보링 바의 노즈 반경에서 나옵니다.

**자주 나오는 거부 메시지:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise"(보링할 대상 없음 - 구간에 열려 있는 구멍의 빈 공간이 없음: 해당 스테이션에서 축 위치가 속이 찬 금속이며, 드릴 가공은 이 작업이 맡는 일이 아님); "the window's bottom stands within the nose's reach of the hole's floor ..."(구간의 하단이 노즈가 구멍 바닥면에 닿는 범위 안에 있음); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..."(구간의 상단이 노즈가 천장면에 닿는 범위 안에 있음. 상단 Z를 해당 값 이하로 낮추십시오); "nothing to bore - the window holds no wall off the axis"(보링할 대상 없음 - 구간에 축에서 떨어진 벽이 없음).

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
