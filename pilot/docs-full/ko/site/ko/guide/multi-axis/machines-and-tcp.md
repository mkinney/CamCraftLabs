+++
title = "기계, 기구학 및 TCP"
description = "테이블-테이블, 헤드-헤드, 틸트 헤드 기계, 적용되는 축 한계, 그리고 각 포스트 프로세서가 틸트 이동을 처리하는 방식."
weight = 1
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 기계 파일이 CamCraft에 알려 주는 정보

기계 파일의 `parts` 트리는 모든 축을 움직이는 순서대로 기술합니다. 로터리 파트에는 `axis` 방향(회전 중심이 되는 선), 도 단위의 `travel`, 그리고 그 아래의 파트가 있습니다. 여기에서 세 가지가 결정됩니다.

- **기계가 공구를 기울입니까?** CamCraft는 이를 기하학적으로 판단합니다. 어떤 로터리가 수직 Z축 방향이 아닌 방향을 명시하면 그 기계는 틸트할 수 있습니다. C 테이블(Z 방향의 축)은 아무것도 기울이지 않습니다. 방향이 명시되지 않은 로터리는 아무것도 기울이지 않는 것으로 간주합니다. 기능은 명시해야 인정되며 결코 추정하지 않습니다.
- **로터리가 공작물을 돌립니까, 공구를 돌립니까?** 트리에서 아래에 헤드가 있는 로터리는 공구를 돌리고, 헤드가 없는 로터리는 공작물을 돌립니다. [인덱스 스윙 검사](@/guide/multi-axis/checks.md)는 공작물을 돌리는 로터리에만 적용됩니다.
- **어떤 한계가 적용됩니까?** 각 로터리의 이동 거리는 이동마다 판정하며, 직선 축은 각 축의 스트로크를 기준으로 판정합니다.

## 테이블, 헤드 및 틸트 헤드 기계

- **테이블-테이블 또는 테이블 전용(트러니언 또는 4축 테이블).** 로터리가 공작물을 돌립니다. 함께 제공되는 `doosan-dnm.mch`, `tormach-770mx-microarc4.mch`, `haas-vf2-hrt210.mch`에는 각각 X축 둘레의 A 테이블이 하나 있습니다. 예제 트러니언 `ac-trunnion-mach4.mch`에는 C 플래터를 싣는 X축 둘레의 A가 있으며, 그 수치는 임의로 정한 것입니다. 부품이 로터리 위에 놓이므로 공작물 좌표계 오프셋은 로터리의 중심선 위에 있어야 합니다([인덱스 가공](@/guide/multi-axis/indexed.md) 참조).
- **헤드-헤드 또는 틸트 헤드.** 로터리가 스핀들을 싣고 있으므로 부품은 움직이지 않습니다. `tilthead.mch`가 이 유형입니다. X축 둘레의 A, 그다음 Y축 둘레의 B, 그다음 헤드 순이며, A와 B는 각각 -120..120도로 제한됩니다.
- **밀턴(라이브 툴링).** `millturn.mch`에는 Z축 둘레의 C축이 있습니다. 이는 라이브 툴 및 로터리 작업용 스핀들 로터리이며, 틸트가 아닙니다.

이것이 중요한 이유:

- **도달 범위.** 기계 검사는 계산된 로터리 각도를 각 이동 거리에 대해, 직선 이동을 각 스트로크에 대해 판정합니다.
- **어떤 한계가 적용되는가.** 유일한 로터리가 X축 둘레인 기계는 공구축을 통해 판정합니다. A0 B180과 같이 지정한 자세는 그에 해당하는 A180으로 해석됩니다. 지원되는 X축 둘레의 A와 Y축 둘레의 B 체인에서는 CamCraft가 기계 파일에 명시된 순서대로 관절 각도를 계산합니다. 포스트 프로세서, 이동 거리 검사, 재생은 같은 계산 결과를 사용합니다.
- **특이점과 분기 변경.** 지원되는 A/B 솔버는 이전 관절 상태를 유지하며, 분기 전환이 필요한 절삭 이동은 거부합니다. 이는 모든 컨트롤의 로터리 동특성을 모델링한 것이 아닙니다. 컨트롤의 시뮬레이션에서 프로그램을 검증하고 실제 기계 한계를 확인하십시오.

## TCP, RTCP 및 TCP 없음

TCP(RTCP 또는 TCPM이라고도 함)는 프로그램된 점이 공구 끝점이고, 로터리가 회전하는 동안 컨트롤이 직선 축을 움직여 끝점을 경로 위에 유지하는 컨트롤 모드입니다. 이 모드가 없으면 프로그램에 보정 직선 이동이 포함되어야 합니다. `tormach.cps`와 `haas.cps`는 X축 둘레의 A 테이블에 대해 이 이동을 계산합니다. `mach4.cps`는 인덱스 방식의 AC 트러니언 작업을 지원하며, 로터리 축의 동시 운동은 거부합니다.

포스트 프로세서는 기계 파일에서 `machine.rtcp` 값(로터리 축이 Z를 벗어난 방향을 명시하면 true)을 읽고 다음과 같이 처리합니다.

| 포스트 프로세서 실행 | 틸팅 이동 |
|---|---|
| `fanuc.cps` | `machine.rtcp` 값이 true이면 공구당 한 번 `G43.4 H<tool>` 코드를 활성화하고 로터리 워드를 모달 방식으로 씁니다. 틸팅 로터리 축이 없는 기계의 틸팅, 기계에 해당 로터리 축이 명시되지 않은 축 문자, 고정 사이클 그룹 안의 틸팅, -X 방향으로 명시된 단독 로터리 축은 거부합니다(경고 건수에 포함되며 포스트 프로세서 출력이 차단됨). |
| `doosan-dnm.cps` | `machine.rtcp` 값이 true이면 동일한 `G43.4` 경로를 사용합니다. false이면 TCP를 사용하지 않는 경로에서 A 테이블만 인덱싱합니다. 이 경로에는 기계 또는 포스트 프로세서 옵션에 선언된 로터리 클램프 및 언클램프 코드가 필요하며, B 또는 C 워드는 거부합니다. |
| `tormach.cps` | TCP 없음. X축을 중심으로 도는 A 테이블은 작업 사이에 인덱싱합니다. 작업 중에 회전하는 A축은 포스트 프로세서가 계산한 X Y Z 이동과 함께 `G93` 모드로 작성됩니다. [인덱스 가공](@/guide/multi-axis/indexed.md) 및 [연속 4축](@/guide/multi-axis/continuous-4-axis.md)을 참조하십시오. |
| `haas.cps` | TCP 없음. X축을 중심으로 도는 A 테이블은 작업 사이에 인덱싱합니다. 작업 중에 회전하는 A축은 포스트 프로세서가 계산한 X Y Z 이동과 함께 `G93` 모드로 작성됩니다. 그 밖의 틸팅은 모두 거부됩니다. [인덱스 가공](@/guide/multi-axis/indexed.md) 및 [연속 4축](@/guide/multi-axis/continuous-4-axis.md)을 참조하십시오. |
| `mach4.cps` | TCP 없음. 측정한 피벗 데이터를 사용하여 AC 테이블-테이블 트러니언을 인덱싱합니다. 로터리 축의 동시 동작은 거부합니다. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | 모든 틸팅 이동을 거부합니다. 이 포스트 프로세서들에는 RTCP 출력이 없습니다. |
| `carvera.cps` | 모든 틸팅 이동을 거부합니다. 이 포스트 프로세서는 3축용입니다. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | 선반용 포스트 프로세서입니다. `fanuc-lathe.cps` 파일은 C축 라이브 툴 구간을 처리하며, A/B 워드는 거부합니다. |

거부된 틸팅은 건수에 포함되는 경고이며 포스트 프로세서 출력을 차단하므로, 모르는 사이에 파일에 섞여 들어갈 수 없습니다.

### 컨트롤에 TCP가 없는 경우

기계의 실제 구성을 지원하는 포스트 프로세서를 사용하십시오. TCP가 없는 경우 `tormach.cps` 및 `haas.cps` 파일은 X축을 중심으로 하는 A축의 연속 가공을 지원하지만, `mach4.cps` 파일은 AC 인덱스 가공만 지원합니다. 이 방식들을 다른 로터리 축 배치에 확대 적용하지 마십시오.

`doosan-dnm.cps` 파일의 TCP를 사용하지 않는 경로에서는 공구 교환 후를 포함하여 첫 번째 인덱스가 A0이더라도 명시적으로 출력됩니다. 이 포스트 프로세서에는 선언된 로터리 클램프 및 언클램프 코드가 필요합니다. 선택한 포스트 프로세서의 출력을 사용하기 전에 해당 요구 사항을 확인하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
