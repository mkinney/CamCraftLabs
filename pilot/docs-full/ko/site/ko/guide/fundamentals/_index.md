+++
title = "CAM 기초"
description = "좋은 프로그램의 바탕이 되는 핵심 가공 과제와, 각 과제에 대해 CamCraft가 하는 일."
sort_by = "weight"
weight = 8
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

툴패스의 품질은 그 바탕이 되는 가공 판단에 달려 있습니다. 이 페이지들에서는 모든 CAM 작업에서 마주치는 과제를 일반적인 가공 용어로 설명한 다음, 각 과제에 대해 CamCraft가 하는 일을 분명하게 설명합니다. 어떤 설정이 이를 담당하는지, 프로그램 관문이 무엇을 검사하는지, 기계에서 사용자에게 남는 일이 무엇인지를 다룹니다.

여기의 원칙은 일반적인 가공 지식, 즉 표준 공식과 작업장에서 전해 내려오는 습관입니다. 이송 속도와 주축 회전수를 정리한 표가 아닙니다. CamCraft는 사용자의 기계, 재료 로트, 고정구를 알지 못하므로, 페이지에서 "확인"하라고 하면 그 확인은 사용자의 몫입니다. CamCraft에 어떤 사항에 대한 기능이 없으면 해당 페이지에 그렇게 적혀 있습니다.

1. [이송 속도와 주축 회전수](@/guide/fundamentals/feeds-and-speeds.md)
2. [공구 선택과 도달 범위](@/guide/fundamentals/tool-selection.md)
3. [툴패스 전략](@/guide/fundamentals/toolpath-strategy.md)
4. [강성, 채터, 처짐](@/guide/fundamentals/rigidity.md)
5. [칩 배출과 절삭유](@/guide/fundamentals/chips-and-coolant.md)
6. [표면 거칠기와 공차](@/guide/fundamentals/surface-finish.md)
7. [프로그램 시험 검증](@/guide/fundamentals/proving-out.md)
8. [포스트 프로세서와 기계의 특이 사항](@/guide/fundamentals/post-and-machine.md)

## 관련 가이드 페이지

다음 주제에는 별도의 페이지가 있습니다. 기초 페이지에서는 내용을 반복하지 않고 요약한 뒤 링크합니다.

- [작업 순서](@/guide/check-and-post/order-of-operations.md)
- [공작물 고정과 고정구](@/guide/set-up/workholding.md)
- [기계 유형](@/guide/check-and-post/machines.md)
- [다중 축 작업](@/guide/multi-axis/operations-multiaxis.md)
- [단위와 좌표](@/guide/reference/units-and-coordinates.md)
- [일반적인 작업 흐름](@/guide/getting-started/workflows.md)
- [문제 해결](@/guide/reference/troubleshooting.md)
- [용어집](@/guide/reference/glossary.md)
- [작업](@/guide/operations/_index.md), [셋업](@/guide/set-up/setups.md), [포스팅](@/guide/check-and-post/posting.md) 및 [거부 메시지 읽기](@/guide/reference/refusals.md)

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
