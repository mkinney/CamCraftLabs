+++
title = "CAM 基础"
description = "编出优良程序所要应对的核心加工难题，以及 CamCraft 针对每一项所做的处理。"
sort_by = "weight"
weight = 8
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

刀具轨迹的好坏取决于其背后的加工决策。这些页面用通用的加工术语讲解每个 CAM 任务都会遇到的难题，然后直接说明 CamCraft 对每一项的处理方式：由哪项设置控制、程序关卡检查什么，以及哪些需要在机床上自行把关。

这些原则属于通用的加工知识：标准公式和车间代代相传的习惯做法。它们不是进给和转速参数表。CamCraft 不了解所用的机床、材料批次或夹具，因此页面中写“检查”之处，需要自行检查。如果 CamCraft 对某事项没有相应功能，页面会予以说明。

1. [进给与转速](@/guide/fundamentals/feeds-and-speeds.md)
2. [刀具选择与可达范围](@/guide/fundamentals/tool-selection.md)
3. [刀具轨迹策略](@/guide/fundamentals/toolpath-strategy.md)
4. [刚性、颤振与让刀](@/guide/fundamentals/rigidity.md)
5. [排屑与冷却液](@/guide/fundamentals/chips-and-coolant.md)
6. [表面质量与公差](@/guide/fundamentals/surface-finish.md)
7. [程序的试切验证](@/guide/fundamentals/proving-out.md)
8. [后处理与机床的特殊之处](@/guide/fundamentals/post-and-machine.md)

## 相关指南页面

以下主题有各自的专门页面。基础知识页面只做概述并提供链接，不再重复：

- [工序顺序](@/guide/check-and-post/order-of-operations.md)
- [装夹与夹具](@/guide/set-up/workholding.md)
- [机床类型](@/guide/check-and-post/machines.md)
- [多轴工序](@/guide/multi-axis/operations-multiaxis.md)
- [单位与坐标](@/guide/reference/units-and-coordinates.md)
- [常见工作流程](@/guide/getting-started/workflows.md)
- [故障排除](@/guide/reference/troubleshooting.md)
- [术语表](@/guide/reference/glossary.md)
- [工序](@/guide/operations/_index.md)、[装夹](@/guide/set-up/setups.md)、[后处理](@/guide/check-and-post/posting.md)和[解读拒绝信息](@/guide/reference/refusals.md)

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
