+++
title = "툴패스 전략"
description = "적응형 황삭과 일반 황삭, 하향 밀링과 상향 밀링, 정삭 전략 및 잔삭 가공입니다."
weight = 3
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 원칙

**일반 황삭**은 오프셋 링 또는 래스터 방식으로 포켓을 비웁니다. 코너에서 그리고 링이 닫힐 때 공구가 갑자기 더 많은 재료에 물리므로 부하가 급증합니다. 이송 속도와 깊이는 가장 불리한 지점에 맞춰 설정해야 합니다.

**적응형(일정 물림) 황삭**은 급격한 방향 전환 대신 원호를 사용하여, 공구 물림이 모든 곳에서 설정한 한계 근처를 유지하도록 경로를 만듭니다. 부하가 일정하므로 더 깊은 축 방향 절삭과 더 높은 이송 속도를 사용할 수 있으며, 마모가 날 길이 전체에 분산됩니다.

**하향 밀링과 상향 밀링의 비교.** 하향 밀링에서는 접촉점에서 공구가 이송 속도 방향과 같은 방향으로 회전하므로, 칩이 두껍게 시작해서 얇게 끝납니다. 일반적으로 다듬질면이 더 좋고 마찰이 적지만, 공구를 절삭 부위 쪽으로 끌어당기므로 백래시가 없는 기계가 필요합니다. 상향 밀링은 칩이 얇게 시작해서 두껍게 끝나며, 공구를 밀어냅니다. 단단한 표면 스케일이 있는 소재의 황삭에는 상향 밀링이 유리할 때가 있습니다. 보통은 하향 밀링이 기본값입니다.

**표면에 따른 정삭 전략 선택.** 가파른 벽에는 일정한 Z 레벨을 따라가는 패스(워터라인)가 적합합니다. 완만하고 평평한 영역에는 래스터 방식으로 표면을 따라가는 패스가 적합한데, 워터라인 패스는 표면이 평평해질수록 패스 간격이 넓어지기 때문입니다. 바닥면에는 한 번의 평면 패스가 적합합니다. 대부분의 3D 부품에는 두 가지가 모두 필요합니다. 경사에 따라 분할하여 각 전략이 잘하는 표면을 절삭하게 하십시오.

**잔삭 가공.** 큰 공구로 가공한 뒤에는 코너와 좁은 영역에 재료가 남습니다. 이후에 더 작은 공구를 사용하는 작업은 전체를 다시 절삭하는 대신 해당 영역으로만 제한할 수 있습니다.

## CamCraft가 하는 일

- **Adaptive**는 작업 종류의 하나(2D)입니다. **Method**에서 **Spiral** 또는 **Trochoidal**을 선택하며, Passes 탭에 **Optimal load**와 **Stock to leave**가 있습니다. Trochoidal 방식에는 **Max engagement**, **Loop width**, **Return**(**Auto**, **Microlift** 또는 **Retract**)도 있습니다. **Forward step**은 별도의 Trochoidal Slot(트로코이드 슬롯) 작업에 속합니다. 3D 포켓에도 레벨별 적응형 전략이 있습니다.
- **Climb milling**은 밀링 계열 작업의 Feeds 탭에 있는 체크 박스입니다.
- **3D Finish**는 Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph, Flow를 제공합니다. **Steep and shallow**는 경사에 따라 표면을 분할하며, 각 쪽에 대한 설정이 있습니다.
- **Rest roughing**은 3D 포켓에 있는 체크 박스입니다. 클로징 래더(closing ladder)가 레벨 가공에서 남은 부분을 절삭합니다. 셋업 간에는 이전 셋업의 소재를 넘겨받을 수 있으므로, 이후의 검사에서 이전 셋업이 남긴 상태를 볼 수 있습니다.
- 펜슬 정삭은 더 큰 기준 볼이 남기는 오목한 코너를 따라갑니다.

전체 작업 종류와 각 설정은 [작업](@/guide/operations/_index.md) 페이지에 있으며, 작업의 순서를 정하는 방법은 [작업 순서](@/guide/check-and-post/order-of-operations.md)에서 설명합니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
