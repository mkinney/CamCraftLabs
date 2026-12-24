+++
title = "探测"
description = "测头工序：它查找什么、它的设置和默认值、它写入程序的内容，以及围绕测针的防护措施。"
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页是 **测头** 的参考说明，它位于[工序](@/guide/operations/_index.md)功能区的 **钻孔** 组中。关于各选项卡本身以及单击会拾取什么，请参见该页面；关于拒绝消息的一般含义，请参见[解读拒绝消息](@/guide/reference/refusals.md)。

长度单位为 mm（英制文档中为英寸），进给单位为 mm/min（in/min）。

蓝色表示工序的行程；橙色虚线表示接近和退刀；灰色表示工件。这些示意图不是生成的 NC 刀路，也没有比例。

## 测头

<!-- catalog:examples:start -->
**示例案例**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![视图：测头接近一个表面、进行测量并回退。](../../../operation-paths.svg#Probe)

**用途：**用主轴接触式测头在机床上测量零件，然后根据测得结果设置工件坐标系，或对照模型检查零件。它不做任何切削，也不去除任何毛坯材料。

**刀具。**接触式测头；其他任何刀具都会被拒绝："a probe operation mounts a touch probe, not a ..."（测头工序应安装接触式测头，而不是其他刀具）。测针球头的直径即刀具直径。

**拾取。**Geometry 选项卡上的一个特征用于初始化该工序；拾取操作会写入模式、方向和预期接触点，撤销一次即可全部还原：

- 平面：沿其外法线反方向进行 **面铣**（此处指“查找”设置中的“面”模式，不是铣削）触测；
- 直边：在其下方的侧面上进行 **Edge** 触测；
- 拐角：**外角**，一次 X 向触测和一次 Y 向触测；
- 圆形竖直侧壁或圆形边缘：**孔中心** 或 **凸台中心**。

测头无法如实触测的对象会被拒绝："the picked face is not planar - a face touch needs a flat face"（拾取的面不是平面，面触测需要平面）；"the picked face looks down - the stylus only descends in Z; probe it from a side"（拾取的面朝下，测针只能沿 Z 向下降，请从侧面探测）；"the picked face stands ... off X, Y and Z - a probe touches along an axis"（拾取的面偏离 X、Y 和 Z 轴，测头只能沿坐标轴触测）；"the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall"（拾取的侧壁不竖直（圆锥面、圆角或倾斜侧壁），内孔或凸台中心只能在竖直的圆形侧壁上查找）。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 几何 | 查找 | 面（边、外角、内孔中心、凸台中心、矩形凸台 / 腹板、矩形型腔 / 槽） |
| 几何 | 触测方向 | -Z（拐角：X 和 Y 触测方向，Y 向为 +Y） |
| 几何 | 半径（内孔 / 凸台） | 10 |
| 几何 | X 向长度 / Y 向宽度（矩形） | 0 / 0（0 表示跳过该轴） |
| 几何 | 预期接触点 X / Y / Z | 0, 0, 0（由拾取设定） |
| 高度 | 安全距离（安全平面） | 毛坯顶面上方 25 |
| 走刀次数 | 接近安全间隙 | 5 |
| 走刀次数 | 测头探测距离 | 1 |
| 走刀次数 | 回退量 | 1 |
| 走刀次数 | 边缘下方深度 / 拐角内缩量 | 3 / 5 |
| 进给 | 寻找进给 / 测量进给 | 300 / 30 |
| 机床 | 结果 | 设置 G54（报告并停止、设置 G54 至 G59） |
| 机床 | 公差 | 0.5 |

每次触测包括一次快速寻找、一次回退和一次慢速测量复测；中心取相对两侧壁触测结果的平均值。**矩形凸台**（或腹板）从外侧向内触测，X 向两次、Y 向两次；**矩形型腔**（或槽）从其中心进入并向外触测。尺寸为 0 时跳过对应的轴，因此腹板或槽只在一个轴上探测。矩形还会给出每个被探测轴的尺寸误差：两个触发点之间的距离减去名义距离（测针球头的影响相互抵消）。正值表示特征偏大。尺寸误差仅作报告；**公差** 适用于中心。**探测距离** 是越过预期接触点后的搜索限值，而不是目标位置：测头在接触处停止，如果到该限值仍未触发则报警。

**写入内容。**后置处理器将每次触测写为探测（跳转）移动，将回退写为从测针实际触发位置开始的增量移动，并将各次触测之间的移动写为遇到意外接触即停止的保护移动。然后处理结果：选择 **Set G54..G59** 时，测得的位置写入该工件坐标系；选择 **报告并停止** 时，不设置任何值。无论哪种情况，如果测得的位置与模型的偏差超过 **公差**，程序会停止并显示消息；未接触到任何物体的触测会报警。

**Tormach（PathPilot）程序报告的值。**所有值均采用程序的单位（G20 程序中为 inch，G21 程序中为 mm）。每个值在状态显示区中都有一行注明单位的 `DEBUG` 信息；程序不会因此停止。

| 参数 | 查找 | 值 |
|---|---|---|
| `#190`, `#191` | 所有模式 | 每个已找到轴的偏差，按 X、Y、Z 的顺序：找到的位置减去预期位置。内孔或凸台给出 X 方向（`#190`）和 Y 方向（`#191`）的中心误差 |
| `#192` | 内孔中心、凸台中心、在 X 和 Y 方向探测的矩形 | X 直径（或尺寸）误差：X 方向两次触测测得的直径减去两倍的**半径**；对于矩形，则为测得的长度减去 **Length in X** |
| `#193` | 内孔中心、凸台中心、在 X 和 Y 方向探测的矩形 | Y 直径（或尺寸）误差，计算方法相同，但针对 Y 方向的触测 |

直径误差为正值，表示内孔或凸台大于其公称尺寸。直径等于两个相对触发位置之间的距离加上测针球直径（内孔）或减去测针球直径（凸台）。球直径即测头刀具的直径。直径误差仅作报告：不对其应用公差，它也绝不会更改工件坐标系。矩形的尺寸误差是其两次相对触测之间的同类数值，其 `DEBUG` 行同样显示 `DIA ERROR`。只在一个轴向探测的矩形（腹板或槽）只有一个已找到轴：其偏差为 `#190`，尺寸误差为 `#191`。

Fanuc、Haas、Sinumerik、Mazak、Doosan DNM 和 Tormach 后处理器可写出探测代码。Heidenhain 和 Carvera 后处理器拒绝探测。无法写出探测移动的后处理脚本会被拒绝，提示信息中会点名指出（"probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"，即：该后处理脚本未定义 onProbeMove，无法写出探测（跳步）移动，因此拒绝该测头工序）。Tormach 后处理器报告内孔、凸台和矩形的尺寸误差。其他后处理器只设置或检查中心。

**保护检查。**

- 测针的每次移动都对照模型进行判断：在预期接触点之前或之后的任何位置，如果测球与零件的距离小于测球半径，即视为测针被驱动贯穿材料，会标记为过切，并阻止后处理。已建模的测头实体在测针以上的部分也同样接受判断。
- 超过 2 mm 的测头探测距离会被标记（"probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)"（某次移动的测头探测距离：寻找移动可能越过预期接触点这么远，超出测针可信的超程量；后处理不会被阻止））。

**常见拒绝信息：**"the back-off must not exceed the approach clearance"（回退距离不得超过接近安全距离）；"probe feeds must be positive and the measuring feed no faster than the seek"（测头进给必须为正值，且测量进给不得快于寻找进给）；"an edge is probed along X or Y, not Z"（边沿沿 X 或 Y 方向探测，而不是 Z 方向）；"a corner takes one X touch and one Y touch"（一个角需要一次 X 向触测和一次 Y 向触测）；"a bore of radius ... mm has no room for a ... mm stylus ball and its back-off"（该半径的内孔容不下测针球及其回退）；"a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)"（矩形凸台或凹槽需要给出 X 或 Y 方向的尺寸；设为零则跳过一个轴）；"a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off"（该 X 向宽度的凹槽容不下测针球及其回退）；"the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach"（安全平面高出被探测特征顶部的量不足以容纳测针球和接近距离）；"the probe tolerance must be positive"（测头公差必须为正值）；"the work offset to set must be one of G54..G59"（要设置的工件坐标系超出允许范围）。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
