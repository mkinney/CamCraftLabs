+++
title = "명령과 실행 취소"
description = "문서에 대한 모든 변경은 실행 취소할 수 있는 명령입니다."
weight = 2
+++

> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

## 모든 것이 명령입니다

문서를 변경할 때 UI에서 필드에 직접 쓰는 일은 절대 없습니다. 변경은 **명령**입니다. 명령은 자신을 ECS 월드에 적용하는 방법과 자신을 정확히 되돌리는 방법을 아는 값입니다.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

히스토리(`crates/app/src/commands/mod.rs`의 `History`)는 실행된 명령을 담는 선형 실행 취소/다시 실행 스택이며, 실행 취소(Ctrl+Z, macOS에서는 Cmd+Z)와 다시 실행(Ctrl+Y, macOS에서는 Cmd+Y)으로 할 수 있는 일을 결정하는 단일 정보 원본입니다. 새 명령을 실행하면 다시 실행 스택이 비워집니다. 히스토리는 마지막 저장 시점의 스택 깊이도 추적하므로, 저장한 지점까지 실행 취소하면 문서가 다시 변경되지 않은 상태가 됩니다.

예: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. 일시적인 뷰 상태(마우스 오버, 카메라, 드래그 미리보기, 시뮬레이션의 재생 위치)는 즉시 모드(immediate mode)이며 실행 취소할 수 없습니다.

## 생성 시점에 검증하기

명령은 입력을 실행할 때가 아니라 생성할 때 검사합니다. 잘못된 형식의 소재, 비어 있는 셋업 이름, 아무것도 바꾸지 않는 변경은 문제를 알려 주는 `CommandError`와 함께 거부되므로 잘못된 입력은 이력에 절대 들어가지 않으며, `apply` / `invert`는 중간에 실패할 수 없는 단순한 쓰기입니다.

## 명령은 MCP 도구와 함께 제공합니다

`camcraft-cli mcp`는 AI 에이전트가 CamCraft를 조작할 수 있게 해 주는 Model Context Protocol 서버를 실행합니다. 이 서버의 도구(`crates/app/src/mcp/`에 있음)는 GUI가 사용하는 것과 동일한 실행 취소 가능 명령을 호출합니다. 실행 및 사용 방법은 [AI 에이전트(MCP) 가이드](@/guide/automate/mcp.md)에 있습니다. 사용자용 명령을 추가하는 풀 리퀘스트는 해당 MCP 도구도 함께 추가하거나, 이를 위한 후속 이슈를 등록합니다.

## 삭제하면 모두 해제됩니다

엔티티를 삭제하면 여기에 연결된 모든 리소스가 해제됩니다. 예를 들어 삭제한 작업의 캐시된 툴패스와 잔삭 소재 메시가 해제됩니다. 누수는 치명적 버그로 취급합니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ko%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ko%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ko&commit=e2ef5d822b9e0d76d27c03c2c00e5b5a09748d1f).
