+++
title = "에이전트에서 모두 다시 생성"
description = "MCP를 통해 프로그램의 모든 툴패스를 하나의 실행 취소 단계로 다시 만듭니다."
weight = 4
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

[MCP 서버](@/guide/automate/mcp.md)에 연결된 에이전트는 앱의 **Regenerate all**처럼 전체 프로그램을 다시 만들 수 있습니다:

```
generate { "all": true }
```

- 프로그램의 모든 작업은 최신 상태인지와 관계없이 프로그램 순서대로 다시 생성됩니다.
- 호출 전체가 하나의 실행 취소 단계입니다. `undo` 한 번으로 이전 결과가 모두 되돌아옵니다.
- 거부된 작업이 있어도 호출은 중단되지 않습니다. 오류에는 거부된 작업의 이름이 한 줄에 하나씩 표시되고, 이어서 생성된 작업이 `generated: A, B` 형식으로 표시됩니다.
- `all`은 `name`과 함께 지정할 수 없습니다. `all: false`는 일반 `generate`와 같으며, 이미 최신 상태인 작업은 건너뜁니다.

**Headless** 모드(`camcraft-cli mcp`)에서 호출은 백그라운드 워커에서 한 번에 작업 하나씩 실행되며, 마지막 작업이 끝날 때까지 아무것도 기록하지 않습니다:

- 해당 호출에 `notifications/cancelled`를 보내면 문서는 이전 상태 그대로 남습니다.
- 호출이 실행되는 동안 편집이나 실행 취소를 하면 호출 전체가 폐기됩니다(`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- 실행 중에는 두 번째 `generate`가 거부됩니다.

연결 모드(`--connect`)에서는 호출이 동기적으로 실행됩니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ko&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
