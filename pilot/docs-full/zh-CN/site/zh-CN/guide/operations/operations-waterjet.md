+++
title = "水射流切割"
description = "Waterjet Profile（水射流轮廓）工序：割缝、切削方向、引导线、连接筋、所需的水射流机床和后处理器，以及最常遇到的拒绝信息。"
weight = 7
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页是 **水射流轮廓**（水射流轮廓）的参考页，它是[工序](@/guide/operations/_index.md)功能区 **水刀** 组中唯一的类型。有关各选项卡本身以及单击会拾取什么，请参阅该页面；有关拒绝信息的一般含义，请参阅[解读拒绝信息](@/guide/reference/refusals.md)。

长度单位为 mm（英寸文档中为英寸），进给单位为 mm/min（in/min），时间单位为秒。

蓝色表示工序的行程；橙色虚线表示接近和退刀；灰色表示工件。这些示意图不是生成的 NC 刀路，也没有比例。

## 机床、刀具和后置处理器

**水射流机床。**Waterjet Profile（水射流轮廓）需要一个机床为水射流机床的装夹（参阅[机床](@/guide/check-and-post/machines.md)）。

**喷嘴。**所用刀具为**水射流喷嘴**，其直径即割缝宽度。其他类型的刀具会被拒绝（"a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width"（水射流轮廓工序安装的是水射流喷嘴，而不是其他刀具；喷嘴直径即割缝宽度））。

**水射流后处理器。**通用 ISO 磨料水射流后处理器（`waterjet-iso.cps`）仅适用于水射流机床。它为每个轮廓开启和关闭射流，并且可以为不支持 G2/G3 的数控系统将圆弧按直线段输出。当不带射流钩子函数的后处理器遇到水射流加工部分时，后处理警告会指出该后处理器的名称（"... does not define onJetOn / onJetOff - use a waterjet post"（未定义射流开启/关闭钩子函数；请使用水射流后处理器））。

## 水射流轮廓

{{ <icon name="op-waterjet-profile" /> }} ![射流行程的俯视图：从废料中的穿孔点出发，沿圆弧引导线进入，再绕板材外轮廓运动。](../../../operation-paths.svg#WaterjetProfile)

**用途：**从平整板材上切出零件：每个轮廓一次切穿，割缝向废料侧偏置，引导线从废料中起始，并且孔要先于使零件脱离板材的外形轮廓进行切削。

**拾取对象：**在 Geometry 选项卡上拾取要切削的封闭轮廓和开放线段。如果未拾取，则切削模型的贯穿投影轮廓。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 几何 | 割缝宽度 | 喷嘴：喷嘴直径 |
| 几何 | 补偿 | 在计算机中（偏置刀路）；或在数控系统中（G41/G42） |
| 几何 | 方向 | 外轮廓顺时针、孔逆时针；或反向：外轮廓逆时针、孔顺时针 |
| 几何 | 开放路径的割缝侧 | 在中心线上 |
| 几何 | 将圆弧作为直线输出 | 关（开启时直线公差为 0.01） |
| 高度 | 安全距离（射流关闭）/ 板材顶面 / 板材底面 | 取自装夹 |
| 走刀次数 | 用连接筋固定 | 关 |
| 进刀 / 退刀 | 引导形状 | 圆弧 |
| 进刀 / 退刀 | 导入长度 / 导出长度 | 3 / 2 |
| 进给 | 切削进给 | 100 |
| 进给 | 穿孔时间 / 磨料延迟 | 1 / 0 |

**割缝。**刀具路径即射流中心：每个切削运动都在废料侧偏离零件半个割缝宽度。在板材顶面处一次切穿；不分层切深。

**连接筋。** **用连接筋固定** 会留下 **连接筋宽度** 的未切间断，将零件固定在板材中。**Automatic tabs** 按指定数量，或按指定间距逐个，在每个外轮廓上均匀布置连接筋，并避开尖角。指定间距时，两个连接筋之间的切削长度都不超过该间距：如果某个连接筋必须移离拐角，CamCraft 会再增加一个连接筋。连接筋位置作用于距其 X、Y 最近的轮廓。轮廓覆盖设置使距其指定点最近的轮廓采用单独的自动连接筋设置，或不设自动连接筋。**Suppress an automatic tab**（Passes（走刀）选项卡）会去掉距指定点最近的自动连接筋，该点须在连接筋宽度加割缝半径的范围内；其他连接筋保持原位。没有指向任何自动连接筋的点，或指向同一连接筋的两个点，会被拒绝，并指明该点。MCP `edit_operation` 用 `{"tabs": {"suppress": [[x, y]]}}` 设置该列表。**Automatic tabs start offset**（Passes 选项卡）将每个轮廓的第一个自动连接筋从其最长边的中点沿切削方向移动该距离；其他连接筋随之移动，数量保持不变，偏移量沿轮廓循环计算。0（默认值）表示连接筋布置在原来的位置。MCP `edit_operation` 用 `{"tabs": {"start_offset": 10}}` 设置它。

**拐角环和过切。** 与[等离子仿形（轮廓）](@/guide/operations/operations-plasma.md)一样，使切削方向转过指定角度或更大角度的外拐角，可以在废料中加一个三角形或圆弧环；**过切**则使每个封闭轮廓越过起点继续切削。两者通过 MCP 设置（`corner_loops` 和 `overcut`），在使用 **In control** 补偿时会被拒绝，并计入割缝对照零件及其相邻零件进行检查。没有足够空间的环会被缩短，或被拒绝并指明该环。

**引导线。**穿孔在废料中进行。如果零件旁没有足够空间，引导线会缩短；狭小的孔则在其中心穿孔。

**进给。**请根据喷嘴的工艺配方，为相应的材料和板材厚度给定切削参数。默认进给和穿孔时间仅是一个安全的起始值。

**常见拒绝信息：**"waterjet profile: no contour to cut"（水射流轮廓：没有可切削的轮廓）；"waterjet profile: the sheet's bottom (...) stands above its top (...)"（水射流轮廓：板材底面高于其顶面）；"the kerf width must be a positive number (it is ...)"（割缝宽度必须为正数）；"the cut feed must be a positive number (it is ...)"（切削进给必须为正数）。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
