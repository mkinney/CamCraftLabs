+++
title = "강성, 채터, 처짐"
description = "긴 공구, 얇은 벽, 느슨한 셋업에서 절삭이 나빠지는 이유와 바꿔야 할 점."
weight = 4
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 원칙

**공구 길이 대 지름.** 공구는 외팔보처럼 휩니다. 처짐은 돌출 길이의 세제곱에 비례해 커지고 지름의 네제곱에 반비례해 줄어듭니다. 돌출 길이가 지름의 대략 네 배를 넘으면 더 가볍게 절삭해야 하고, 여섯 배 정도를 넘으면 훨씬 더 가볍게 절삭해야 합니다. 휜 공구는 테이퍼진 벽을 절삭하여, 부품의 아래쪽이 위쪽보다 넓게 남습니다.

**얇은 벽과 바닥면.** 얇은 벽은 공구에서 멀어지는 쪽으로 휘었다가 되튀어 다시 절삭되며, 이 때문에 채터, 치수 불량, 거친 다듬질면이 생깁니다. 얇은 바닥면은 축 방향 하중을 받을 때 같은 현상을 보입니다.

**강성을 위해 소재를 남기고, 마지막에 정삭하십시오.** 부품이 아직 두껍고 강성이 높은 블록일 때 황삭하십시오. 정삭 여유량을 남기고, 얇은 피처는 마지막의 가벼운 패스에서 치수대로 절삭하십시오. 이때 되도록 얕은 패스 여러 번으로 나누어 공구 아래의 절삭되지 않은 재료가 벽을 받쳐 주게 하는 것이 이상적입니다.

**부품의 변형.** 절삭하면 재료의 응력이 풀리고, 클램핑은 얇은 부품을 변형시킬 수 있습니다. 어느 한쪽을 정삭하기 전에 양면을 모두 황삭하는 것, 그리고 정삭 패스 전에 클램프를 풀었다가 가볍게 다시 조이는 것은 부품이 안정되게 하는 일반적인 방법입니다.

**채터가 발생할 때.** 채터는 자려 진동으로, 일정한 피치와 물결 모양의 표면이 나타납니다. 한 번에 한 가지씩 바꾸십시오. 반경 방향 공구 물림을 줄이고, 돌출 길이를 줄이고, 공작물 고정을 확인한 다음, 주축 회전수를 조금 올리거나 내리십시오(공진을 피하는 회전수는 시험해 보며 찾습니다). 회전수를 그대로 두고 이송 속도를 낮추면 칩이 너무 얇아져 대개 더 나빠집니다.

## CamCraft가 하는 일

- Passes 탭의 **Stock to leave**는 정삭 여유량입니다. 황삭은 모델에서 그만큼 못 미친 곳에서 멈추고, 이후의 작업이 이를 정삭합니다. 정삭은 마지막 순서에 두십시오. [작업 순서](@/guide/check-and-post/order-of-operations.md)를 참조하십시오.
- **윤곽 탭**(탭 개수, 너비, 높이)은 윤곽 가공하는 부품의 윤곽을 절삭하는 동안 부품이 소재에 붙어 있게 합니다.
- **스텝 오버, 절입 깊이, 공구 물림**은 작업별로 정하므로, 얇은 벽의 가벼운 정삭 패스는 자체 설정을 가진 별도의 작업이 됩니다.
- **공구 홀더와 돌출 길이**는 공구에 저장되며, 이들과의 충돌을 검사합니다([공구 선택](@/guide/fundamentals/tool-selection.md)).
- **Workholding**과 고정구는 셋업에 속하며, 고정구 충돌을 검사합니다. [공작물 고정](@/guide/set-up/workholding.md)을 참조하십시오.

CamCraft는 공구 처짐, 부품의 휨, 채터를 모델링하지 않습니다. 어떤 절삭에 벽이 너무 얇거나 공구가 너무 길다고 경고할 수 없습니다. 그 판단과 첫 절삭 확인은 사용자의 몫입니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
