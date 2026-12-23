+++
title = "刀具选择与可达范围"
description = "选择可达范围满足要求的最短刀具，以及 CamCraft 如何检查可达范围和刀柄。"
weight = 2
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 原则

**可达范围够用的最短刀具。**刀具的刚度随其无支撑长度的立方下降。应使用最短的刀具和最小的伸出长度（从刀柄端面到刀尖的长度），同时其可达范围要能到最深的特征，并且刀柄留有安全间隙。请参阅[刚性](@/guide/fundamentals/rigidity.md)。

**直径与零件的关系。**刀具无法切削出比自身半径更尖锐的内角，因此最小内角圆角半径限制了精加工该内角所能使用的最大刀具。粗加工可以使用较大的刀具；再用较小的刀具清除剩余部分（残料加工，请参阅[刀具路径策略](@/guide/fundamentals/toolpath-strategy.md)）。在狭窄的型腔中，刀具还必须能进入最窄处，并留有移动空间。

**刃数与材料。**刃数少，留给切屑的空间就大，适合软而黏的材料和深槽。刃数多，可在相同的每齿进给量下使用更高的进给，并在较硬材料上获得更细的精加工表面。硬质合金比 HSS 转速更快、刚性更高，但受冲击时更容易崩刃。

**刀柄安全间隙。**刀柄比切削刀具宽。沿侧壁向下或伸入型腔时，刀柄或柄部可能比刀尖先碰到零件或夹具。

## CamCraft 的做法

刀具会存储其直径、刃长、柄部直径和长度、刀柄直径和长度、刃数、切削刃材料以及能否过中心切削。刀柄也可以是建模实体、网格或绘制的轮廓，此时各项检查读取该实体，而不是简单的圆柱体。

- **钻孔的可达范围在生成时检查。**钻头切入材料的深度不得超过其可用刃长，并且其刀柄在每一段移动中都必须避开毛坯。这两项检查不通过时，都会在刀具路径进入后处理之前予以拒绝，并指明对象名称。
- **铣削可达范围提示**会指出切削深度超过刀具刃长的型腔、自适应、偏置或 2D 轮廓工序。该提示本身并不阻止后处理；是否阻止由柄部和刀柄的干涉检查决定。
- **干涉在仿真后的程序上检查。**仿真会标记以下移动：柄部或刀柄贯穿材料的移动、使刀具穿过夹具的移动，以及快速移动穿过毛坯的情况。被标记的移动会在视口中标出，带有标记的程序不能进行后处理。每段移动都按其上各点的高度来判读，圆弧和螺旋线也包括在内：从孔底向上爬升的螺旋退刀或螺纹铣刀，若其柄部或刀柄在侧壁顶部以下经过侧壁，会在该处被指明；而圆弧若在已经越过侧壁之后才下降经过它，则不会被指明。
- 当已挂载的机床给出**机床刀具限制**（刀库可接受的刀具长度和直径）时，会对照该机床进行检查。

CamCraft 没有的是一份单独的报告，用来说明“本零件中最小内圆角半径与所用刀具的对比”。刀具对某个角来说过大时，只会在该处留下材料；**偏差**会显示剩余材料，可用较小的刀具做残料加工将其切除。

有关刀柄和伸出长度的术语，请参阅[工序](@/guide/operations/_index.md)和[术语表](@/guide/reference/glossary.md)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
