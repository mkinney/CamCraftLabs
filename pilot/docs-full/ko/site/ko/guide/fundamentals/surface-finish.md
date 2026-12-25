+++
title = "표면 조도와 공차"
description = "스텝 오버와 커습 높이, 정삭 여유량, 공차 설정, 그리고 여러 셋업에 걸친 치수 유지."
weight = 6
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 원칙

**커습 높이.** 볼 공구나 끝에 둥글기가 있는 공구가 곡면 위를 스텝 오버하며 이동하면 패스 사이에 능선이 남습니다. 반경 `R`인 볼과 스텝 오버 `s`에서 능선 높이는 `h = R - sqrt(R^2 - (s/2)^2)`이며, 약 `s^2 / (8R)`입니다. 목표 높이를 맞추려면 스텝 오버를 약 `sqrt(8 R h)`로 합니다. 스텝 오버를 절반으로 줄이면 능선은 사분의 일로 줄고, 절삭 시간은 두 배가 됩니다. 평평한 바닥면을 플랫 엔드밀로 가공하면 스텝 오버로 인한 능선은 남지 않지만, 그래도 경로는 겹쳐야 합니다.

**정삭 여유량.** 정삭 패스를 위해 얇고 균일한 층을 남기고, 가볍고 일정한 부하로 절삭하십시오. 너무 적으면 정삭 공구가 고르지 않은 황삭면에서 문질러지고, 너무 많으면 공구가 휩니다.

**모델의 공차와 툴패스의 공차.** 모델에는 치수 공차(도면이 허용하는 범위)가 있습니다. 툴패스에는 자체 공차가 있는데, 곡선을 짧은 이동으로 근사할 때 생기는 최대 오차입니다. 툴패스 공차는 부품 공차보다 충분히 작게, 예를 들어 그 몇 분의 일로 유지하십시오. 값을 더 엄격하게 하면 프로그램이 커지고 기계의 움직임이 느려집니다.

**여러 셋업에 걸친 공차 유지.** 다시 클램핑할 때마다 위치 오차가 더해집니다. 서로 간의 관계를 엄격하게 유지해야 하는 피처는 같은 셋업에서 절삭하거나, 보링한 구멍이나 가공한 면 같은 공통 데이텀을 기준으로 위치를 잡는 것이 가장 좋습니다.

## CamCraft가 하는 일

- **Cusp height**는 밀링 작업의 설정입니다. 3D 정삭 종류에서는 이 값이 정삭의 허용 한도입니다. 라인과 레벨의 간격이 이 값으로 정해지므로, 커습은 대략 커습 높이가 됩니다(커습 높이가 거친 값이면 조금 더 큽니다). 스텝 오버가 **Auto**이면 CamCraft는 커습 높이와 공구로부터 커습 공식에 따라 스텝 오버를 계산합니다. 스텝 오버를 직접 지정하면 그 값이 우선합니다.
- **Chord tolerance**(현 공차)는 피팅된 직선과 원호를 제공하는 3D 정삭 패턴에서 사용할 수 있습니다. 이러한 이동이 모델을 따라갈 때의 현 오차를 제한합니다. **Auto**는 커습 높이의 사분의 일을 사용합니다. 이 값은 패스 사이의 능선 높이와는 별개로 곡선 근사를 제어합니다.
- 3D 정삭의 **커습 검사**는 공차를 벗어나 솟은 능선을 보고합니다. 이 결과는 작업에 표시되고 이름이 명시되지만, 품질에 관한 참고 사항일 뿐이며 포스트 프로세서 출력을 막는 일은 없습니다(과절삭도 충돌도 아닙니다).
- **Stock to leave**은 정삭 여유량입니다.
- **Setups**은 셋업 사이에서 소재와 공작물 좌표계 오프셋을 넘겨주며(**Carry stock and WCS over**), 이후 셋업에서는 이전 셋업이 남긴 재료를 볼 수 있습니다. [셋업](@/guide/set-up/setups.md)을 참조하십시오.

CamCraft는 모델에서 공차를 읽지 않으며, 프로그램에 지령된 치수를 도면과 대조하여 검사하지도 않습니다. 프로그램은 모델의 형상을 향해 가는 경로이며, 부품이 도면을 만족하는지는 부품을 측정해서 판정합니다. 다시 클램핑할 때의 셋업 정확도는 사용자의 공작물 고정과 터치오프에 달려 있으며, CamCraft가 검증할 수 있는 것이 아닙니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
