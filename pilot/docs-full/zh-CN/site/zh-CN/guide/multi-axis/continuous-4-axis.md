+++
title = "连续 4 轴：回转工序"
description = "Rotary Contour、Rotary Parallel、Rotary Offset、Rotary Flow 和 Rotary Guided：回转轴上的精加工和粗加工。"
weight = 3
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

在连续 4 轴加工中，刀具切削的同时回转轴转动。在 CamCraft 中，这包括五种 **Rotary** 工序：Rotary Contour、Rotary Parallel、Rotary Offset、Rotary Flow 和 Rotary Guided。前三种加工回转体形状，例如轴或凸轮坯料。Rotary Flow 加工所拾取的引导链之间的带状区域；Rotary Guided 沿零件全长走刀，走刀方向由所拾取的引导链控制。它们的设置、默认值和拒绝条件见[多轴工序](@/guide/multi-axis/operations-multiaxis.md)参考页；本页介绍参考页未涵盖的内容：轴线如何与机床对应、进给、后置处理以及一个完整的操作示例。

## 如何确定轴线

在 Passes 选项卡上，**Rotation axis** 声明该工序的轴线方向。如果工序没有指定轴线，CamCraft 使用已装载机床的回转轴线，并使其通过工件坐标系原点。如果两者都未声明，则根据网格拟合轴线。模型必须与最终确定的轴线一致。不一致时会被拒绝，并在消息中指明。

将工件坐标系原点置于回转中心线上。在绕 X 的 A 轴工作台上，轴线沿 X 方向。后置处理输出的轴字母取决于已装载的机床：Doosan DNM、microARC 4 或 HRT210 上为 A，`millturn.mch` 上为 C。后置处理时的机床检查仍会判定可达范围和行程。

## 回转运动的进给

`tormach.cps` 对绕 X 的 A 轴联动运动使用反比时间进给（`G93`）。运动时间取以下两者中较长的一个：刀具按工序进给速度沿后置处理输出的轨迹移动所需的时间，以及 A 轴按机床文件声明的速率转动所需的时间。仅转动 A 轴的运动保持 `G94`，F 以度/分钟为单位。在每个非 `G93` 进给的运动之前以及本节结束处，会恢复 `G94`。机床文件必须声明 A 轴速率（`max_normal_speed`），否则后处理器拒绝输出。[第一个连续 4 轴程序](@/guide/getting-started/first-continuous-4axis-part.md)逐行解读了这样一个程序。

对绕 X 的 A 轴，`haas.cps` 使用相同的时间规则，但有三处差异源自 Haas 手册。仅转动 A 轴的运动也是 `G93` 运动：在 `G94` 下，数控系统通过 Setting 34（零件直径）将 F 换算为 A 轴速率，而后处理器无法读取该设置。转动 A 轴的快速移动是以机床声明的最快直线进给执行的 `G93 G1`，而不是 `G0`：快速移动时，Haas 各轴到达时间不同。F 指令值最大为 45000，即 Haas NGC 手册允许的最大 `G93` F 值。启用 **Use rotary brake codes** 选项时，M11 位于第一个 `G93` 运动之前，M10 位于 `G94` 之后。

随附的其他后处理器对转动回转轴的运动输出普通的 F 指令值，不做反比时间或度/分钟换算。当机床文件声明了回转轴速率时，机床检查会据此判定该运动；当机床未声明 C 轴速率时，`fanuc-lathe.cps` 会拒绝 C 轴快速移动。对于这些后处理器，要求联动运动使用反比时间进给的数控系统无法直接使用后置处理输出的程序。

## 用于连续回转运动的后处理器

带 TCP 输出的后处理器可以输出在切削过程中变化的回转轴：`fanuc.cps` 和 `doosan-dnm.cps`。`tormach.cps` 可在不使用 TCP 的情况下输出在工序内变化的绕 X 的 A 轴：它自行将每个点变换到工作台坐标系中，使 A 轴计数超过 360 后继续累加（PathPilot 不会让 A 轴计数翻转归零），并以反比时间（`G93`）输出转动 A 轴的运动，同时受进给速度和机床声明的 A 轴速率限制。`haas.cps` 也可在不使用 TCP 的情况下输出绕 X 的 A 轴连续运动，进给规则如上。不支持该模式的后处理器会拒绝输出。参见[机床、运动学与 TCP](@/guide/multi-axis/machines-and-tcp.md)。

## 检查

回转工序会执行径向场检查：将刀具的带状区域与拟合的表面、毛坯和零件进行比对，以查找过切。如果导入的网格比承诺的精度粗糙，超出的偏差会从加工余量中扣回；超过余量时，该工序会被拒绝。毛坯为该装夹的毛坯实体。

## 端面与卡盘

Rotary Parallel 对整个模型进行精加工，其中包括两个端面，一直加工到轴线。回转轴上的棒料只在一端夹持。如果模型的端部正是棒料继续伸入卡盘的位置，在该端面上走刀就会切穿棒料。因此 Rotary Parallel 会读取毛坯。当毛坯超出模型某一端的长度大于一个刀具直径时，球头中心不会越过该端：该端面保留不加工，工序上的提示会指明是哪一端。当毛坯与模型端部齐平，或超出长度不超过一个刀具直径时，端面会一直切削到轴线。请将毛坯长度设为与实际棒料相同，使 CamCraft 能识别实际存在的材料，并通过空切验证程序。任何设置都不能改变此规则。

对每个发生切削的层，Rotary Offset 需要回转轴转两圈。随附的 microARC 4 文件未声明 A 轴行程限制，并允许 A 轴连续计数。以前超出 -360..360 行程即拒绝的做法不再适用。自定义机床文件可以声明 A 轴行程；计数超过该限制时，后处理器拒绝输出。这并不校验实际机床的数控系统设置、电缆或夹具。

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## 位于工作台右侧的回转轴

两个分步教程（[分度](@/guide/getting-started/first-4axis-part.md)和[连续](@/guide/getting-started/first-continuous-4axis-part.md)）都将卡盘置于 -X 端：X0 位于棒料的自由端面，棒料向 -X 方向延伸。microARC 4 也可以安装在工作台右侧。此时卡盘位于 +X 端，棒料从 X0 向 +X 方向延伸。变化如下：

1. **机床文件。**回转轴 `axis` 矢量的符号决定 A 轴的转向（`assets/machines/AGENTS.md`）。安装在右侧时，该装置首尾调换，因此正向的 A 会使零件绕机床 +X 反方向转动。请装载 **Tormach 770MX + microARC 4 (right side)**（`tormach-770mx-microarc4-right.mch`）。它就是左侧安装用的文件 `tormach-770mx-microarc4.mch`，但在 `arc4` 部件上设置了 `"axis": [-1.0, 0.0, 0.0]`。对于此文件，Tormach 后处理器会将 A 指令值取反：90 度倾斜输出为 `G0 A-90`（由 `crates/app/tests/tormach_fourth_axis.rs` 中的 `a_reversed_a_vector_posts_the_angle_negated` 测试固定此行为）。不要仅凭安装在工作台哪一侧来判断：请以下面的 MDI 检查为准。
2. **零件方向。** 将棒料的自由端面放在 G54 X0 处，卡盘侧端朝 +X。Y0 和 Z0 仍与之前一样位于 A 轴中心线上。放置模型和毛坯时，使棒料从 X0 向 +X 方向延伸，与它在机床上的实际摆放一致。当毛坯超出模型卡盘侧端面（此时为 +X 端）的长度大于一个刀具直径时，旋转平行会保留该端面不加工；工序上的备注会指明是哪一端。毛坯长度要设为与实际棒料一致。
3. **在机床上检查 A 的转向。** 在 MDI 中，使刀具远离工件，从 A0 执行 `G0 A90`。如果原来朝向机床前方（-Y）的那一面转到了顶部，使用 `tormach-770mx-microarc4.mch`。如果是后面（+Y）转到了上方，使用右侧用的文件。更改后要重新进行后处理。在此检查通过之前，不要运行程序。

**后处理的输出结果。** 将[分度加工演练](@/guide/getting-started/first-4axis-part.md)的零件调头放到右侧，使用右侧用的文件，后处理得到的程序就是左侧程序中每个 X、Y、I、J 字的符号取反。Z 字不变。左侧的 A 字依次为 `G0 A-90`、`G0 A0`、`G0 A90`、`G0 A180`、`G0 A0`。右侧的 A 字与之相同，但棒料下方的那个面后处理为 `G0 A-180`。它与 A180 是同一位置，但从 A90 出发时，回转轴会沿另一方向转 270 度，而不是转 90 度。每次分度前 Z 位于 `G53 G0 Z0`。测试 `the_first_4axis_part_on_the_right_side_posts_the_turned_program`（`crates/app/tests/first_4axis_part_right_side.rs`）锁定了这一行为。

本页目前还没有右侧程序的仿真器读数，也没有针对同样会使 A 反向的 PathPilot 设置的读数。如果在数控系统上启用了这样的设置，A 会被反向两次（后处理中一次，数控系统中一次），因此两者只能用其一，并通过上述 MDI 检查和一次空切削进行验证。

## 示例步骤：在 A 轴工作台上精加工轴

1. 挂载 Doosan DNM 或 microARC 4 机床及其后处理器。
2. 导入轴，使其轴线沿 X 方向，并将零点偏移设在回转轴的中心线上。
3. 添加 **旋转偏置** 进行粗加工：设置径向的 **每层切深** 以及顶部和底部站位。
4. 添加 **旋转平行**，使用球头刀具，Cusp height 为 0.05，引导倾斜角和侧向倾斜角均为零。
5. 运行这两个工序，如有拒绝信息，请阅读。使用 Doosan 后处理器进行后处理。

若要用与精加工零件相同的走刀进行粗加工，请用旋转平行代替旋转偏置，在其 Passes 选项卡上设置 **径向切深**，并设置供精加工用的 **留量**。这样它会分层走刀，从毛坯外半径向下切削至留量处，并跳过只会空切的移动。最后再用第二个不设每层切深的旋转平行进行精加工。参见[旋转平行的每层切深](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel)。

<a id="rotary-flow"></a>

## Rotary Flow

在桌面端的 **多轴** 组中选择 **Rotary Flow**，或通过 MCP 创建 `rotary_flow` 工序。使用球头刀具，并在模型上拾取引导链。两条链界定一个条带；三条或更多链则加工多个相继的条带。一条螺旋链即可定义一整圈。该工序会对照零件检查球头的扫掠体。其轴控制选项、设置和拒绝情形见 [Rotary Flow 参考](@/guide/multi-axis/operations-multiaxis.md#rotary-flow)。

若要从棒料粗加工非圆形零件（椭圆件、凸瓣形零件、叶片），请在 Passes 选项卡上设置 **径向切深**。该工序随后以相同的走刀样式分层切削，每一层比上一层向内一个每层切深，从毛坯外半径向下切削至留量处，并跳过只会空切的移动。未覆盖整个毛坯的条带会在其旁边留下一道侧壁，深层走刀时刀具柄部可能撞上它：此时校验会阻止后处理。然后再用第二个不设每层切深的 Rotary Flow 进行精加工。参见 [Rotary Flow 的每层切深](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow)。

<a id="rotary-guided"></a>

## Rotary Guided

在桌面端的 **多轴** 组中选择 Rotary Flow 旁边的 **Rotary Guided**，或通过 MCP 创建 `rotary_guided` 工序。使用球头刀具，并在模型上拾取一条或多条引导链，例如扭转棒料的一条刃槽边。每次走刀都沿同一方向走完零件全长，并按引导链的形状弯曲：引导链只控制走刀走向，不限定加工区域。走刀覆盖零件整个圆周；Passes 选项卡上的 **Axial window** 可沿轴向限制走刀范围。

针对扭转旋向发生改变的棒料的完整示例步骤：

1. 按旋转平行的方式将棒料装到 A 轴上，并在其外设置一个圆形毛坯。
2. 添加使用球头刀具的 **Rotary Guided**（例如 6 mm 球头刀）。
3. 在 Geometry 选项卡上，拾取一条刃槽的边链：即沿棒料、顺走刀方向延伸的边，而不是端部环（端部环由 Rotary Flow 使用）。Ctrl+click 可逐段添加刃槽边的各个部分，标签显示为 **Guide 1**。如果第一条链沿轴线方向的可达范围不够，请为 **Guide 2** 拾取第二条链；沿轴线方向重叠的引导链必须扭转方式一致，否则该工序会拒绝它们，并在提示信息中指明是哪些引导链。
4. 设置 **Cusp height**（或指定 **步距**）；若只加工零件长度的一部分，还需设置轴向范围 **Axial window**。
5. 生成刀路。备注会说明扭转旋向在何处改变；A 轴在该处反向。使用 Tormach PathPilot 后处理器进行后处理：这类工序的基准程序和目录用例锁定的正是该后处理器。

若要在精加工前用相同的走刀对棒料进行粗加工，请在第一个 Rotary Guided 的 Passes 选项卡上设置 **径向切深**，并设置供精加工用的 **留量**。它会分层走刀切削，每一层比上一层向内一个每层切深，从毛坯外半径向下进行，并跳过空切。它需要装夹的毛坯和一把过中心切削的球头刀。然后再用第二个不设每层切深的 Rotary Guided 进行精加工。参见 [Rotary Guided 的每层切深](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided)。

端部环或其他沿轴线方向折返的引导链、在同一站位处不一致的两条引导链、平底刀具，以及指定的引导倾斜角或侧向倾斜角，都会被拒绝，提示信息中会指明具体项目。设置项和完整列表见 [Rotary Guided 参考](@/guide/multi-axis/operations-multiaxis.md#rotary-guided)。

## 尚未实现

- 将 2D 绘图（雕刻文字或图案）缠绕到圆柱面上。雕刻和沿线工序只在平面上切削；没有任何工序能将绘图展开到回转轴上。
- 任意回转轴配置的反时限进给。Tormach 和 Haas 的连续模式支持绕 X 轴的 A 轴工作台。
- 用于设置旋转平行轴向限制的选项。保留哪个端面不加工，仅由毛坯决定。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
