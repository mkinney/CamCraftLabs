+++
title = "5축 동시"
description = "공구축이 움직이는 Swarf, 플로우, 윤곽, 황삭: 리드, 측면 틸팅, 틸팅 한계."
weight = 4
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

동시 5축 가공에서는 선형 축이 따라 움직이는 동안 **공구축이 부품에 대해 상대적으로 움직입니다**. 기계는 헤드나 공작물, 또는 둘 다를 회전시킬 수 있습니다. CamCraft에는 이를 위한 작업이 여덟 가지 있습니다. 5-Axis Contour(윤곽), 5-Axis Parallel(평행), 5-Axis Flow(플로우), Swarf, Advanced Swarf, 다중 축 황삭(Multi-Axis Rough), 다중 축 윤곽(Multi-Axis Contour), 다중 축 디버링(Multi-Axis Deburr)이며, 모두 **Multi-axis** 그룹에 있습니다. 각 작업의 설정, 기본값, 리드, 측면 틸팅, 최대 틸팅, 섕크 회피, 거부 조건은 [다중 축 작업](@/guide/multi-axis/operations-multiaxis.md) 참조 문서에 있습니다. 이 페이지에서는 그 참조 문서에서 다루지 않는 내용, 즉 기계와 포스트 프로세서가 갖춰야 할 기능, 검사, 레시피를 설명합니다.

## 필요한 사항

- 두 방향으로 틸팅하는 기계: 제공되는 파일 중 틸팅 로터리 축이 두 개인 것은 `tilthead.mch`뿐입니다. 예제 트러니언 `ac-trunnion-mach4.mch`는 A로 틸팅하고 C로 부품을 회전시키지만, 그 포스트 프로세서 `mach4.cps`는 동시 이동을 거부합니다. Doosan 및 microARC 4 파일에는 A 테이블 하나만 있어 A에 수직인 평면 안의 자세에만 도달할 수 있습니다. 기계 검사는 도달할 수 없는 자세를 거부합니다.
- TCP를 출력하는 포스트 프로세서: `fanuc.cps` 또는 `doosan-dnm.cps`. 제공되는 그 밖의 모든 포스트 프로세서에는 이 동시 5축 모드가 없습니다. Tormach 및 Haas 포스트 프로세서는 연속 A-about-X 가공을 지원하는데, 이는 다른 모드입니다. Mach4 포스트 프로세서는 인덱스 AC 가공만 지원합니다. Haas 포스트 프로세서는 TCP 없이 A B 트러니언에서 동시 가공 구간도 출력합니다. 조인트 위치를 직접 계산하여 G93 역시간 이송으로 출력합니다([포스트 프로세싱](@/guide/check-and-post/posting.md) 참조).

## Checks

[검사](@/guide/multi-axis/checks.md)를 참조하십시오. 요약하면, 기계 검사는 자세가 지정된 이동을 로터리 축 이동 범위에 대해 판정하고, 기울어진 공구의 도달 규칙은 섕크와 공구 홀더를 부품 및 고정구에 대해 판정하며, 소재 시뮬레이션은 자세가 지정된 프로그램을 판정하지 않습니다.

## 레시피: Swarf로 룰드 벽 정삭하기

1. `tilthead.mch`를 `fanuc.cps` 또는 `doosan-dnm.cps`와 함께 장착합니다.
2. 룰드 벽(블레이드형 또는 테이퍼형 측벽)이 있는 부품을 가져옵니다.
3. 볼 커터 공구로 **Swarf**를 추가합니다. 리드와 측면 틸팅은 영으로 두고, Max tilt는 90으로 설정하며, **Stepover**는 비워 두어 Cusp height에 따라 정해지게 합니다.
4. 실행합니다. 모델이 이중 곡면이면 거부 메시지에 해당 모델이 지목됩니다. 이 경우 대신 **5-Axis Parallel**을 사용하십시오.
5. 포스트 프로세서를 실행한 다음, 절삭하기 전에 기계 검사 결과와 모든 경고를 읽으십시오.

## 구현되지 않은 기능

- 임의의 기계 구성에 대한 일반적인 특이점 회피. 지원되는 A/B 조인트 솔버는 이전 상태를 유지하고 절삭 중의 분기 전환을 거부하지만, 모든 컨트롤의 로터리 축 동특성을 모델링하지는 않습니다.
- 기계 바디 전체의 충돌 시뮬레이션. 지정된 스핀들 바디는 고정구 검사에 포함되지만, 이것이 모든 기계 헤드, 테이블, 케이블 또는 기타 구성 요소에 간섭이 없음을 증명하지는 않습니다.
- 소재 시뮬레이션에서 자세가 지정된 프로그램 판정.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
