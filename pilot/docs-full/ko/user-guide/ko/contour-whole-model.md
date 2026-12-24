> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 모델 전체에 대한 2D Contour(윤곽) 가공

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

면이나 모서리를 선택하지 않은 **2D Contour**는 부품 전체의 둘레를 절삭합니다. 부품이 Top Z 아래에서 바깥쪽으로 넓어지면(어깨, 단, 모따기), 윤곽 가공은 더 낮고 더 넓은 각 윤곽을 따라 Bottom Z까지 내려갑니다.

## 새 윤곽은 Top Z부터 단계적으로 내려갑니다

윤곽 가공은 소재의 윤곽을 알지 못합니다. 부품 바깥의 재료가 Top Z까지, 또는 소재 윗면이 Top Z보다 높을 때는 소재 윗면까지 솟아 있다고 간주합니다. 앞서 절삭한 모든 패스의 바깥까지 뻗는 윤곽은 Top Z부터 아래로 한 번에 절입 깊이 하나씩 절삭합니다. 새 윤곽의 첫 패스는 그 윤곽이 나타나는 높이에서 재료에 깊이 파묻힌 채 절삭하는 일이 없습니다.

## 완만하게 넓어지는 모따기의 얇은 띠

앞서 절삭한 패스보다 바깥으로 0.05 mm 미만만 뻗는 윤곽은 Top Z부터 단계적으로 내려가지 않습니다. 그 윤곽은 자체 높이에서만 절삭합니다. 이 패스는 이전 패스 바깥의 얇은 띠도 Top Z부터 패스 높이까지의 전체 높이에 걸쳐 한 번의 절삭으로 함께 절삭합니다.

이런 일은 완만하게 넓어지는 모따기나 약간의 구배에서 발생합니다. 이때는 각 깊이 구간이 0.05 mm 미만씩 넓어집니다. 측정 사례: 깊이 mm당 0.02 mm씩 넓어지는 원형 모따기를 절입 깊이 2 mm로 가공하면 폭 0.04 mm의 띠가 남습니다. 마지막 구간에서는 Top Z부터 Bottom Z까지 높이 20 mm의 띠를 절삭합니다.

이러한 절삭의 반경 방향 공구 물림은 가벼운 정삭 패스처럼 0.05 mm 미만이지만, 절삭에 들어간 날 길이 전체에 걸쳐 발생합니다. 공구나 재료가 이를 견딜 수 없으면 절입 깊이를 더 작게 하거나, 모따기를 별도의 작업으로 절삭하십시오.

## 윤곽 가공이 표시하는 알림

- "the outline changes between Z a and Z b but has no floor level there"(윤곽이 Z a와 Z b 사이에서 바뀌지만 그곳에 바닥면 높이가 없음): 두 깊이 구간 사이의 벽에 공구가 부품에 닿지 않고 설 수 있는 높이가 없습니다. 그 벽은 절삭되지 않습니다. 절입 깊이를 더 작게 하십시오.
- "the ring at (x, y) has no floor level between Z a and Z b"((x, y)의 링은 Z a와 Z b 사이에 바닥면 높이가 없음): 다른 윤곽은 절삭하는 구간에서 한 윤곽에 대해 같은 상황이 발생한 것입니다.
- "stock stays near (x, y) between the sweeps of two outlines"(두 윤곽의 스윕 사이 (x, y) 부근에 소재가 남음): 윤곽 가공은 두 윤곽 둘레의 패스 사이에 있는 소재를 제거하지 않습니다.
- "levels below skipped"(아래 높이를 건너뜀): 윤곽이 부품의 솔리드 재료 위에서 끝나고, 이후의 어떤 구간도 그 아래 높이를 절삭하지 않습니다. 부품의 단면을 만들 수 없는 곳에서는 대신 윤곽 가공이 해당 대상의 이름을 알려 주며 그곳에서 중단됩니다. 아래로 갈수록 좁아지는 구멍에는 이런 알림이 없습니다. 더 좁은 구멍은 다음 구간에서 절삭됩니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
