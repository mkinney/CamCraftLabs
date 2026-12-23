+++
title = "激光切割"
description = "激光轮廓（Laser Profile）工序：割缝、切削方向、引导、连接筋、功率、所需的激光切割机，以及最可能遇到的拒绝信息。"
weight = 8
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页是 **激光轮廓**（激光轮廓）的参考说明，它是[工序](@/guide/operations/_index.md)功能区 **Laser** 组中唯一的工序类型。关于各选项卡本身以及单击会拾取什么，请参见该页面；关于拒绝信息的一般含义，请参见[解读拒绝信息](@/guide/reference/refusals.md)。

长度单位为 mm（英制文档中为英寸），进给单位为 mm/min（in/min），时间单位为秒，功率以激光源最大功率的百分比表示。

蓝色表示工序的行程；灰色表示工件。该示意图不是生成的 NC 刀具路径，也没有比例。

## 机床、刀具和后置处理器

**激光切割机。** 激光轮廓（Laser Profile）要求装夹所用的机床是激光切割机（机床类型 `laser`，参见[机床](@/guide/check-and-post/machines.md)）。

**激光头。** 刀具是 **Laser head**（激光头），其直径即割缝宽度。初始目录中有 `LZ-KERF-020`（0.2 mm 割缝）。其他刀具类型会被拒绝（"a laser profile mounts a laser head, not a ... - its diameter is the kerf width"，即激光轮廓工序安装的是激光头而不是 ...——其直径即割缝宽度）。

**Grbl 1.1 Laser 后置处理器。** 随附的机床模板 `Grbl laser cutter (template)`（**Laser cutting** 机床模式）指定后置处理器 `Grbl 1.1 Laser`，它也是激光切割机唯一可用的后置处理器。对每次切削，它依次写出：到穿孔点的快速移动；恒定功率穿孔（`M3`，并用 `G4` 按穿孔时间暂停，穿孔时间为 0 时不暂停）；然后以动态功率（`M4`）切削；并在下一次快速移动之前输出 `M5`。S 指令字表示功率：除非更改后置处理器选项 `maxPower`，否则满功率为 S1000。程序头会提示在运行前于数控系统上设置 `$32=1`（激光模式），并将 `$30` 设为该值。

后置处理器会拒绝以下各项，并在信息中指明被拒绝的项目：没有激光功率的区段（铣削、等离子或水射流刀具路径）、不是激光切割机的机床、主轴转速、冷却液、**In control** 补偿（G41/G42）、改变 Z 的切削、固定循环，以及超出声明行程的切削。在激光切割机上使用其他后置处理器会被拒绝，信息中会指明其名称。毛坯仿真不对激光去除进行判定。

## 激光轮廓

{{ <icon name="op-laser-profile" /> }} ![俯视图：光束先从孔内的穿孔点切出孔，再从废料上的穿孔点切出板材外轮廓。](../../../operation-paths.svg#LaserProfile)

**用途：** 用激光束从平板材上切出零件：每个轮廓做一次贯穿切削，割缝向废料侧偏置，引导从废料中开始，并且先切孔，再切使零件脱离板材的外形轮廓。切削遵循与[水射流轮廓](@/guide/operations/operations-waterjet.md)相同的规则。

**拾取：** 在 Geometry 选项卡上拾取要切削的封闭轮廓和开放路径。如果不拾取，则切削模型的贯穿外形轮廓。整个已放置的 DXF 轮廓也可以用作来源：草图中的每条链都按其放置位置读取，割缝位于废料侧（外形轮廓之外、孔之内），并且先切孔。无效的环会被拒绝，并指明该环。从 DXF 轮廓中拾取的链目前仍会被拒绝，并指明该链。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 几何 | 割缝宽度 | 激光头：激光头的直径 |
| 几何 | 补偿 | 在计算机中（偏置刀路）；或在数控系统中（G41/G42） |
| 几何 | 方向 | 外轮廓顺时针、孔逆时针；或反向：外轮廓逆时针、孔顺时针 |
| 几何 | 开放路径的割缝侧 | 在中心线上 |
| 几何 | 将圆弧作为直线输出 | 关（开启时直线公差为 0.01） |
| 高度 | 安全距离（光束关闭）/ 板材顶面 / 板材底面 | 取自装夹 |
| 走刀次数 | 用连接筋固定 | 关 |
| 进刀 / 退刀 | 引导形状 | 圆弧 |
| 进刀 / 退刀 | 导入长度 / 导出长度 | 2 / 1 |
| 进给 | 切削进给 | 600 |
| 进给 | 功率 | 50 % |
| 进给 | 穿孔时间 | 0.5 |

**割缝。** 刀具路径是光束中心：每个切削移动都在废料侧偏离零件半个割缝宽度。在板材顶面做一次贯穿切削；没有深度分层。

**连接筋。** **用连接筋固定** 会留下 **连接筋宽度** 的未切间断，将零件固定在板材中。**Automatic tabs** 按指定数量，或按指定间距逐个，在每个外轮廓上均匀布置连接筋，并避开尖角。指定间距时，两个连接筋之间的切削长度都不超过该间距：如果某个连接筋必须移离拐角，CamCraft 会再增加一个连接筋。连接筋位置作用于距其 X、Y 最近的轮廓。轮廓覆盖设置使距其指定点最近的轮廓采用单独的自动连接筋设置，或不设自动连接筋。**Suppress an automatic tab**（Passes（走刀）选项卡）会去掉距指定点最近的自动连接筋，该点须在连接筋宽度加割缝半径的范围内；其他连接筋保持原位。没有指向任何自动连接筋的点，或指向同一连接筋的两个点，会被拒绝，并指明该点。MCP `edit_operation` 用 `{"tabs": {"suppress": [[x, y]]}}` 设置该列表。**Automatic tabs start offset**（Passes 选项卡）将每个轮廓的第一个自动连接筋从其最长边的中点沿切削方向移动该距离；其他连接筋随之移动，数量保持不变，偏移量沿轮廓循环计算。0（默认值）表示连接筋布置在原来的位置。MCP `edit_operation` 用 `{"tabs": {"start_offset": 10}}` 设置它。

**拐角环和过切。** 与[等离子仿形（轮廓）](@/guide/operations/operations-plasma.md)一样，使切削方向转过指定角度或更大角度的外拐角，可以在废料中加一个三角形或圆弧环；**过切**则使每个封闭轮廓越过起点继续切削。两者通过 MCP 设置（`corner_loops` 和 `overcut`），在使用 **In control** 补偿时会被拒绝，并计入割缝对照零件及其相邻零件进行检查。没有足够空间的环会被缩短，或被拒绝并指明该环。

**功率。** 功率是激光源最大功率的百分比：大于 0 且最大为 100。超出该范围的功率会在页面上指出，命令也会拒绝它。

**进给。** 请根据激光源的切削数据，按材料和板材厚度给定功率和进给。默认值仅作为起点。

**常见的拒绝信息：** "laser profile: no contour to cut"（激光轮廓：没有要切削的轮廓）；"laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)"（激光轮廓：功率必须大于零且不超过激光源最大功率（当前为 ...））；"laser profile: the kerf width must be a positive number (it is ...)"（激光轮廓：割缝宽度必须为正数（当前为 ...））；"laser profile: the sheet's bottom (...) stands above its top (...)"（激光轮廓：板材底面（...）高于其顶面（...））。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
