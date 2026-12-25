+++
title = "사용자 가이드"
description = "CamCraft를 설치하고, 작업을 설정하고, 가공 작업을 추가하고, 포스트 프로세서로 G코드를 출력합니다."
sort_by = "weight"
weight = 1
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

여기서 시작하세요: [설치](@/guide/getting-started/install.md) → [첫 실행](@/guide/getting-started/first-run.md) → [셋업](@/guide/set-up/setups.md) → [작업](@/guide/operations/_index.md) → [검사](@/guide/check-and-post/_index.md) → [포스트 프로세서](@/guide/check-and-post/posting.md).

CNC가 처음이거나 어떤 파일이나 포스트 프로세서가 필요한지 잘 모르겠습니까? 먼저 [모델에서 기계까지](@/guide/model-to-machine.md)를 읽으세요. CAD에서 기계까지의 다섯 단계와, 기계 파일과 포스트 프로세서가 어떻게 다른지 보여 줍니다.

아래 항목들은 첫 모델부터 NC 프로그램까지 작업의 흐름을 따라갑니다. 가이드 탐색 메뉴에서 작업 단계나 참조 페이지를 찾으세요.

[CAM 기초](@/guide/fundamentals/_index.md) 항목에서는 이 단계들의 바탕이 되는 가공 원리를 설명합니다: 이송 속도와 회전 속도, 공구, 가공 전략, 강성, 칩, 표면 다듬질, 시험 가공, 포스트 프로세서.

작업별 따라 하기(페이싱, 두 번의 셋업으로 직각 가공, 포켓, 구멍, 선반, 포스트 프로세서 재출력)는 [일반적인 작업 흐름](@/guide/getting-started/workflows.md)을 참조하세요.

[공구와 공구 라이브러리](@/guide/set-up/tools.md)에서는 공구 생성, 홀더, 모듈식 바디, 컨트롤러 번호, 라이브러리 가져오기와 내보내기를 다룹니다.

[CamCraft에서 AI 사용](@/guide/automate/ai.md)에서는 제공업체 설정, 외부 에이전트, CAM 작업 예제, 턴 실행 취소, 포스트 프로세서 출력 승인을 설명합니다.

[용어집](@/guide/reference/glossary.md)은 셋업, 공작물 좌표계 오프셋, 오래된 상태(stale), 과절삭(gouge), 거부(refusal) 등 CamCraft에서 쓰는 용어를 정의하고 각 용어를 해당 페이지로 연결합니다.

[다중 축](@/guide/multi-axis/_index.md) 항목에서는 인덱스 방식의 3+1 및 3+2, 연속 4축, 동시 5축, TCP와 각각의 검사를 다룹니다.

메시지 때문에 막혔습니까? [문제 해결](@/guide/reference/troubleshooting.md)을 참조하세요.

프로젝트를 후원하고 싶으십니까? FAQ의 [CamCraft 후원 항목](@/guide/reference/faq.md#support-camcraft)을 참조하세요.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2F_index.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2F_index.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
