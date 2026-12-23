+++
title = "5 轴联动"
description = "刀具轴运动时的侧刃铣、流线、轮廓铣削和粗加工：引导角、侧倾斜角和倾斜角限制。"
weight = 4
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

在 5 轴联动加工中，**刀具轴相对于零件运动**，直线轴随之跟动。机床可以转动主轴头、工件，或两者同时转动。CamCraft 为此提供八种工序：5 轴轮廓铣削、5 轴平行、5 轴流线、侧刃铣、高级侧刃铣、多轴粗加工、多轴轮廓铣削和多轴去毛刺，全部位于 **多轴** 组中。各工序的设置、默认值、引导角、侧倾斜角、最大倾斜角、柄部避让和拒绝情况，见[多轴工序](@/guide/multi-axis/operations-multiaxis.md)参考。本页介绍该参考未涵盖的内容：机床和后处理器必须具备的功能、各项检查，以及一个操作示例。

## 所需条件

- 可在两个方向倾斜的机床：`tilthead.mch` 是随附文件中唯一带两个倾斜回转轴的文件。示例摇篮式机床 `ac-trunnion-mach4.mch` 以 A 轴倾斜、以 C 轴转动零件，但其后处理器 `mach4.cps` 会拒绝联动运动。Doosan 和 microARC 4 的文件只有一个 A 轴工作台，其可达范围仅限于垂直于 A 轴的平面内的姿态；机床检查会拒绝超出可达范围的姿态。
- 能输出 TCP 的后处理器：`fanuc.cps` 或 `doosan-dnm.cps`。其他随附的后处理器均不支持这种 5 轴联动模式。Tormach 和 Haas 后处理器支持 A 绕 X 的连续加工，这是另一种模式。Mach4 后处理器仅支持 AC 分度加工。Haas 后处理器还可在 A B 摇篮式结构上不使用 TCP 输出联动程序段：它自行求解机床各轴的位置，并以 G93 反比时间方式输出（见[后置处理](@/guide/check-and-post/posting.md)）。

## 检查

见[检查](@/guide/multi-axis/checks.md)。简而言之：机床检查对照回转行程判定带姿态的运动，倾斜刀具的可达范围规则对照零件和夹具判定柄部和刀柄，而毛坯仿真不对带姿态的程序进行判定。

## 操作示例：用侧刃铣精加工直纹侧壁

1. 装载 `tilthead.mch`，并搭配 `fanuc.cps` 或 `doosan-dnm.cps`。
2. 导入一个带直纹侧壁（叶片状或带锥度的侧壁）的零件。
3. 使用球头刀具添加 **侧刃铣**。引导角和侧倾斜角保持为零，将最大倾斜角设为 90，并将 **步距** 留空，使其由残脊高度决定。
4. 运行该工序。如果模型是双曲率的，拒绝信息中会指明这一点；请改用 **五轴平行**。
5. 进行后置处理，然后在切削前阅读机床检查结果和所有警告。

## 尚未实现

- 针对任意机床结构的通用奇异点规避。受支持的 A/B 轴解算器会保持其先前状态，并拒绝切削中的分支翻转，但不会模拟每种数控系统的回转动态特性。
- 完整的机床本体碰撞仿真。已指定的主轴实体会参与夹具检查；但这并不能证明每个机床主轴头、工作台、电缆或其他部件都有足够的安全间隙。
- 在毛坯仿真中判定带姿态的程序。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
