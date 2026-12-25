+++
title = "공구 선택과 도달 범위"
description = "도달 가능한 가장 짧은 공구를 선택하는 방법과 CamCraft가 도달 범위 및 홀더를 검사하는 방식입니다."
weight = 2
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 원칙

**도달 가능한 가장 짧은 공구.** 공구의 강성은 지지되지 않는 길이의 세제곱에 반비례하여 떨어집니다. 홀더에 안전 거리를 두고 가장 깊은 피처에 도달하는 가장 짧은 공구를 사용하고, 돌출 길이(홀더 면에서 날 끝까지의 길이)는 최소로 하십시오. [강성](@/guide/fundamentals/rigidity.md)을 참조하십시오.

**부품에 맞는 직경.** 공구는 자신의 반경보다 더 날카로운 안쪽 코너를 절삭할 수 없으므로, 가장 작은 안쪽 코너 반경이 그 코너를 정삭할 수 있는 공구의 최대 크기를 제한합니다. 황삭에는 더 큰 공구를 사용할 수 있으며, 그다음 더 작은 공구로 남은 부분을 정리합니다(잔삭 가공, [툴패스 전략](@/guide/fundamentals/toolpath-strategy.md) 참조). 좁은 포켓에서는 공구가 가장 좁은 폭에도 움직일 여유를 두고 들어갈 수 있어야 합니다.

**날 수와 재질.** 날 수가 적으면 칩이 빠질 공간이 넓어지므로, 연하고 끈적한 재질과 깊은 슬롯에 적합합니다. 날 수가 많으면 같은 날당 이송에서 더 높은 이송 속도를 사용할 수 있고, 단단한 재질에서 더 고운 다듬질면을 얻습니다. 초경은 HSS보다 빠르게 가공할 수 있고 강성이 높지만, 충격을 받으면 더 쉽게 치핑됩니다.

**홀더 안전 거리.** 홀더는 절삭 공구보다 폭이 넓습니다. 벽을 따라 내려가거나 포켓 안으로 들어갈 때, 날 끝보다 홀더나 섕크가 먼저 부품이나 클램프에 부딪힐 수 있습니다.

## CamCraft가 하는 일

공구에는 직경, 날 길이, 섕크 직경과 길이, 홀더 직경과 길이, 날 수, 날 재질, 중심까지 절삭할 수 있는지 여부가 저장됩니다. 홀더는 모델링한 바디, 메시 또는 작도한 프로파일로도 지정할 수 있으며, 이 경우 검사에서는 단순한 원통 대신 그 바디를 읽습니다.

- **드릴 가공의 도달 범위는 생성 시점에 검사됩니다.** 드릴은 유효 날 길이보다 더 깊이 재료에 들어갈 수 없으며, 드릴의 홀더는 모든 이동에서 소재와 닿지 않아야 합니다. 두 검사 모두 해당 항목의 이름을 밝히며 거부하므로, 그 경로는 포스트 프로세서에 도달할 수 없습니다.
- **밀링 도달 범위 알림**은 공구의 날 길이보다 깊게 절삭하는 포켓, Adaptive, 오프셋(Offset) 또는 2D 윤곽을 알려 줍니다. 이 알림만으로는 포스트 프로세서 출력이 보류되지 않으며, 보류 여부는 섕크와 홀더의 충돌 검사가 결정합니다.
- **충돌은 시뮬레이션한 프로그램에서 검사합니다.** 시뮬레이션은 섕크나 홀더가 재료를 관통하며 지나가는 이동, 공구가 고정구를 관통하게 되는 이동, 급속 이송이 소재를 관통하는 이동을 표시합니다. 표시된 이동은 뷰포트에 나타나며, 표시가 있는 프로그램은 포스트 프로세서로 출력되지 않습니다. 이동은 원호와 헬릭스를 포함하여 각 점의 높이에서 판정합니다. 구멍 바닥에서 올라오는 헬리컬 후퇴나 스레드 밀은 섕크나 홀더가 벽 상단보다 낮은 위치에서 벽을 지나는 곳에서 지목되며, 벽을 벗어난 다음에야 벽을 지나 내려오는 원호는 지목되지 않습니다.
- **공작 기계 공구 한계**(매거진이 수용하는 공구 길이와 직경)는 장착된 기계에 명시되어 있으면 그 기계를 기준으로 검사합니다.

CamCraft에는 "이 부품의 가장 작은 안쪽 반경과 사용자의 공구"를 비교하는 별도의 보고서가 없습니다. 코너에 비해 너무 큰 공구는 그곳에 재료를 남길 뿐입니다. **Deviate**에서 남은 재료를 확인할 수 있으며, 더 작은 공구를 사용하는 잔삭 가공으로 제거할 수 있습니다.

홀더와 돌출 길이에 관한 용어는 [작업](@/guide/operations/_index.md)과 [용어집](@/guide/reference/glossary.md)을 참조하십시오.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
