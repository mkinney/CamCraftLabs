+++
title = "通过智能体全部重新生成"
description = "通过 MCP 重建程序的所有刀具路径，并作为一个撤销步骤。"
weight = 4
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

连接到 [MCP 服务器](@/guide/automate/mcp.md) 的智能体可以重建整个程序，就像应用中的 **Regenerate all** 一样：

```
generate { "all": true }
```

- 程序中的每个工序都按程序顺序重新生成，无论其是否已是最新。
- 整个调用是一个撤销步骤：执行一次 `undo` 即可恢复之前的所有结果。
- 某个工序被拒绝不会中止调用。错误信息会列出每个被拒绝工序的名称，每个占一行，然后是 `generated: A, B`，列出已生成的工序。
- `all` 不能与 `name` 同时给出。`all: false` 等同于不带参数的 `generate`，后者会跳过已是最新的工序。

在**无界面**模式（`camcraft-cli mcp`）下，调用在后台工作线程上运行，一次处理一个工序，在最后一个工序完成之前不写入任何内容：

- 针对该调用的 `notifications/cancelled` 会使文档保持原样。
- 调用运行期间进行编辑或撤销，会丢弃整个调用（`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`）。
- 运行期间发起的第二个 `generate` 会被拒绝。

在连接模式（`--connect`）下，调用同步运行。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
