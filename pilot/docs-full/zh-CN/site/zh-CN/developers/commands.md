+++
title = "命令与撤销"
description = "对文档的每一项更改都是一个可撤销的命令。"
weight = 2
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 一切皆命令

对文档的更改绝不是由 UI 直接写入字段。它是一个**命令**：一个知道如何把自身应用到 ECS world、又如何精确地反转自身的值。

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

历史记录（`crates/app/src/commands/mod.rs` 中的 `History`）是一个由已执行命令组成的线性撤销/重做栈，撤销（Ctrl+Z，macOS 上为 Cmd+Z）和重做（Ctrl+Y，macOS 上为 Cmd+Y）能做什么，完全以它为唯一依据。执行新命令会清空重做栈。历史记录还会记下上次保存时的栈深度，因此撤销回到保存点后，文档会重新变为未修改状态。

示例：`CreateOperation`、`DeleteOperation`、`ChangeTool`、`EditOperationParams`、`SetStock`、`SelectEntity`、`ActivateSetup`、`LoadMachine`、`SetUnits`。临时的视图状态（悬停、相机、拖动预览、仿真的播放位置）采用即时模式，不可撤销。

## 在构造时校验

命令在构造时检查其输入，而不是在运行时检查。格式错误的毛坯、空的装夹名称或不产生任何变化的更改会被拒绝，并返回一个指明问题所在的 `CommandError`，因此错误输入绝不会进入历史记录，而 `apply` / `invert` 只是不会中途失败的简单写入。

## 命令随附 MCP 工具

`camcraft-cli mcp` 运行一个 Model Context Protocol 服务器，让 AI 代理可以驱动 CamCraft；它的工具（位于 `crates/app/src/mcp/`）调用的可撤销命令与 GUI 使用的相同。运行和使用方法见[AI 代理（MCP）指南](@/guide/automate/mcp.md)。添加面向用户命令的拉取请求，要同时添加对应的 MCP 工具，或者为其提交一个后续 issue。

## 删除即释放全部资源

删除一个实体会释放附加在它上面的所有资源，例如被删除工序的缓存刀具轨迹和残料网格。资源泄漏按严重缺陷处理。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
