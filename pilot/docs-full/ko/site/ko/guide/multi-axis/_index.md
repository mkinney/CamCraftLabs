+++
title = "다중 축"
description = "인덱스 및 동시 다중 축 가공: CamCraft가 각 방식에서 하는 일, 설정 방법, 점검 항목."
sort_by = "weight"
weight = 5
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

다중 축 가공은 세 개의 직선 축에 로터리 축을 더합니다. 이 절에서는 네 가지 다중 축 가공 방식, 각 방식에서 CamCraft가 하는 일, 사용자가 설정하는 것, 프로그램을 포스트 프로세서로 출력하기 전에 CamCraft가 점검하는 것을 다룹니다. `main`에 있는 프로그램을 기준으로 설명하며, 아직 없는 기능은 없다고 분명히 밝힙니다.

| 종류 | 로터리 축 | CamCraft에서 부르는 이름 | 페이지 |
|---|---|---|---|
| 4축 인덱스(3+1) | 로터리 하나가 고정 각도로 회전한 다음 3축 절삭 | A 각도만 사용하는 경사 평면(3+2) | [인덱스 가공](@/guide/multi-axis/indexed.md) |
| 5축 인덱스(3+2) | 로터리 두 개가 고정된 방향을 유지한 채 3축 절삭 | A와 B를 사용하는 경사 평면(3+2) | [인덱스 가공](@/guide/multi-axis/indexed.md) |
| 4축 연속 | 절삭하는 동안 로터리 하나가 회전 | Rotary Contour(로터리 윤곽), Rotary Parallel(로터리 평행), Rotary Offset(로터리 오프셋), Rotary Flow(로터리 플로우), Rotary Guided(로터리 가이드) | [4축 연속 가공](@/guide/multi-axis/continuous-4-axis.md) |
| 5축 동시 | 모든 축이 함께 이동 | 5-Axis Contour(윤곽), 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough(다중 축 황삭), Multi-Axis Contour(다중 축 윤곽), Multi-Axis Deburr(다중 축 디버링) | [5축 동시 가공](@/guide/multi-axis/simultaneous-5-axis.md) |

[기계, 기구학 및 TCP](@/guide/multi-axis/machines-and-tcp.md)를 먼저 읽으십시오. 어떤 기계 파일을 장착하느냐에 따라 허용되는 것이 정해지고, 어떤 포스트 프로세서를 선택하느냐에 따라 기울인 이동이 출력되기는 하는지가 정해집니다. [점검](@/guide/multi-axis/checks.md) 목록에서는 무엇이 거부되고 무엇이 경고에 그치는지 설명합니다.

## 로터리 축을 갖추고 제공되는 기계

`assets/machines/`에 있는 기계 파일 가운데 여섯 개에 로터리 축이 명시되어 있습니다. 함께 제공되는 그 밖의 모든 기계는 3축(또는 선반)입니다.

| 기계 파일 | 로터리 축 | 비고 |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + 로터리 테이블) | A는 X 중심, 이동 거리 -360000~360000도, `nose_to_axis` 없음 | A 테이블. `doosan-dnm.cps`와 짝을 이룹니다. 카탈로그에 노즈-축 거리 값이 없으므로, 셋업에 자체 값을 명시(`SetSetupNoseToAxis`)하기 전까지는 모든 작업이 거부됩니다. 일반 3축 기계는 `doosan-dnm-3axis.mch`(Doosan DNM 5700)입니다. |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A는 X 중심, 명시된 A 이동 한계 없음, `nose_to_axis` 10.6 inches | A 테이블. `tormach.cps`와 짝을 이룹니다. 이 포스트 프로세서는 A를 인덱싱하며, 작업 중에 회전하는 A(`G93`)도 출력합니다. 파일에는 A 속도가 분당 360도로 명시되어 있습니다. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A는 X 중심(`table_rh`), 명시된 A 이동 한계 없음, `nose_to_axis` 457.6 mm | A 테이블. `haas.cps`와 짝을 이룹니다. 이 포스트 프로세서는 A를 인덱싱하며, 작업 중에 회전하는 A(`G93`)도 출력합니다. 파일에는 A 속도가 분당 4500도로 명시되어 있습니다. 일반 3축 기계는 `haas-vf2.mch`(Haas VF-2)입니다. |
| `tilthead.mch` (틸트 헤드 5축) | A는 X 중심, B는 Y 중심, 각각 -120~120도, 헤드를 움직임 | 헤드-헤드 틸트. 이 모음에 있는 5축 기계입니다. |
| `ac-trunnion-mach4.mch` (AC 트러니언 5축(Mach4, 예제)) | A는 X 중심, -120~30도이며, Z 중심의 C(-720~720도)를 싣고 있음 | `mach4.cps`용 테이블-테이블 트러니언이며, 공구 끝점 제어 기능은 없습니다. 예제입니다. 모든 수치는 임의로 만든 것이므로, 이동 거리, A 피벗, C 오프셋을 사용 중인 기계의 실측값으로 바꾸십시오. |
| `millturn.mch` (복합 가공 5축) | C는 Z 중심, -360~360도 | 밀턴(구동 공구). C축은 아무것도 기울이지 않습니다. |

사용 중인 기계 파일에 로터리를 추가하려면 [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)의 안내를 따르십시오. 로터리 부품을 `axis` 방향, 도 단위의 `travel`, 그리고 (공작물을 회전시키는 테이블의 경우) `nose_to_axis`와 함께 명시하십시오.

## 관련 페이지

- Tormach 770MX와 microARC 4에서 모델부터 포스트 프로세서로 출력한 프로그램까지 이어지는 전체 인덱스 가공 예제는 [첫 번째 4축 부품](@/guide/getting-started/first-4axis-part.md)에 있습니다.
- 같은 기계에서 모델부터 포스트 프로세서로 출력한 프로그램과 에어컷까지 이어지는 연속 가공 예제는 [첫 번째 4축 연속 프로그램](@/guide/getting-started/first-continuous-4axis-part.md)에 있습니다.
- 다중 축 작업의 작업별 참조 설명은 [다중 축 작업](@/guide/multi-axis/operations-multiaxis.md)에 있습니다.
- 각 기계 유형이 셋업과 작업에서 어떤 의미인지는 [기계 유형](@/guide/check-and-post/machines.md)에서 설명합니다.
- 포스트 프로세서 출력이 거부되면 [거부 메시지 읽기](@/guide/reference/refusals.md)를 참조하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
