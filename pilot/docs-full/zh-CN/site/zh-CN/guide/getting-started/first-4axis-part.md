+++
title = "第一个 4 轴零件"
description = "使用 Tormach 770MX 和 microARC 4 在圆棒料上切削四个扁平面和一条横向槽，每次分度加工一个面（3+1）。"
weight = 6
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本指南在配有 **microARC 4** 回转工作台的 **Tormach 770MX** 上从头到尾制作一个小零件：一根圆棒料，四个面上各有一个扁平面，其中一个面上有一条横向槽。这种加工是*分度*加工，也称为 3+1：A 轴将棒料转到某一角度后停止，然后执行普通的 3 轴切削。切削过程中 A 轴绝不转动。

需要机床文件`tormach-770mx-microarc4.mch`和后处理器`tormach.cps`。两者均随 CamCraft 提供，分别为机床`Tormach 770MX + microARC 4`和后处理器`Tormach PathPilot`。

代码仓库中的配套文件：

- `examples/first-4axis-part.camproj`：完成的项目。
- `examples/models/first-4axis-part.obj`：成品零件的模型。
- `examples/first-4axis-part.nc`：该项目经后处理输出的程序。本页的每段 G 代码摘录均复制自此文件。

在应用中用**打开**打开该项目，或者从[命令行](@/guide/automate/cli.md)对其进行后处理：

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

A 轴在切削过程中转动的连续 4 轴加工是另一类任务，本文不作逐步讲解。`tormach.cps`可对其进行后处理。在 PathPilot 仿真器中进行的四项手写运动测试确认了数控系统的行为。后处理输出的连续加工程序仍需在仿真器中运行并在实机上检查。请参阅[第一个连续 4 轴程序](@/guide/getting-started/first-continuous-4axis-part.md)、[连续 4 轴](@/guide/multi-axis/continuous-4-axis.md)以及下文的[后处理器拒绝的内容](#what-the-post-refuses)。

本教程将卡盘放在工作台左侧。如果回转工作台在右侧，请参阅[位于工作台右侧的回转工作台](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table)。

## 零件及其装夹方式

毛坯是一根直径 3/4 in 的 6061 铝圆棒料，长度至少 2.5 in。将其装夹在 microARC 4 卡盘中，伸出钳口 1.5 in。每次切削都很浅，因此首次运行的风险较小。

| 工序 | 分度 | 工具 | 切削 |
|---|---|---|---|
| Flat A-90 | `G0 A-90` | T1，1/4 in 平底立铣刀 | 比棒料表皮低 0.020 in 的扁位 |
| Flat A0 | `G0 A0` | T1 | 顶面上比表皮低 0.015 in 的扁位 |
| Flat A90 | `G0 A90` | T1 | 比表皮低 0.018 in 的扁位，与 A-90 相对 |
| Flat A180 | `G0 A180` | T1 | 比表皮低 0.021 in 的扁位，与 A0 相对 |
| Cross slot A0 | `G0 A0` | T2，1/8 in 平底立铣刀 | 横跨顶部扁位的 1/8 in 宽的槽，距自由端 1/2 in，比棒料表皮低 0.030 in |

横槽用于标记 A0 时朝上的那个面。

每个扁位的两端都是圆弧形，因为 1/4 in 刀具沿棒料一次走刀将其加工出来。在扁位的中心线上，每一端都超出刀具中心的行走范围 0.125 in。模型 `first-4axis-part.obj` 包含这些圆弧端。

CamCraft 不会为每个角度各建一个装夹。一个装夹包含全部五道工序，每道工序带有自己的分度角度。本页所依据的规则见[分度加工](@/guide/multi-axis/indexed.md)。

## 机床、后处理器和单位

1. **装载机床。**在浏览器中点击 **机床** 行。在 **Library** 列表中选择 `Tormach 770MX + microARC 4`。机床会立即装载。机床文件声明了一个名为 A、绕 X 轴的回转轴，没有行程限制（PathPilot 将 A 视为连续回转轴，没有软限位）。它还声明了 `nose_to_axis` 10.6（英寸，Z 轴位于顶端时主轴端面到 A 轴中心线的距离）。[分度摆动检查](@/guide/multi-axis/checks.md)使用该数值。
2. **选择后处理器。**在浏览器中点击 **后处理** 行，然后在列表中选择 `Tormach PathPilot`。
3. **设置单位。**在同一页面的 **Program units** 行中选择 **Inches**。文档单位也是后处理输出程序的单位，因此本程序以 `G20` 开头。

## 模型、毛坯和工件坐标系

1. **导入模型。**选择 **文件** > **Import model…** 并选取 `examples/models/first-4axis-part.obj`。OBJ 文件没有单位，CamCraft 将其中的数值按毫米读取。毛坯页面显示模型尺寸：1.5 x 0.75 x 0.75 in。棒料轴线即 X 轴。自由端位于 X 0，轴线通过 Y 0、Z 0。
2. **使毛坯贴合模型。**打开 **装夹** 组的菜单（单击按钮下方的组名），选择 {{ <icon name="tree-stock" /> }} **毛坯**。选择 **Box** 和 **Around the model**，并将 **Add sides**、**Add top** 和 **Add bottom** 设为 0。每个值在离开其字段时生效。此时毛坯就是能容纳圆棒料的方块：**长度（X）** 1.5、**宽度（Y）** 0.75、**高度（Z）** 0.75，并且（在 **位置与旋转** 下）**X center** 为 -0.75，**Y center** 为 0，**Z bottom** 为 -0.375。Cylinder 毛坯总是沿 Z 轴竖立，因此不能用作沿 X 轴的棒料。该方块在本任务要切削的四个面上与棒料相接触。
3. **检查工件坐标系。**点击 {{ <icon name="tree-wcs" /> }} **原点**。将 **X origin**、**Y origin** 和 **Z origin** 保持为 0。这样工件坐标系 G54 就位于棒料自由端的 A 轴中心线上。

工件坐标系必须位于 A 轴中心线上。`tormach.cps` 在转动后的零件坐标系中写出每个分度切削，只有当 G54 Y0 和 Z0 位于零件回转所绕的直线上时，这样做才正确。在机床上：

- 将 G54 X0 设在棒料自由端的端面上。
- 将 G54 Y0 设在中心线上：用百分表打棒料的两侧，取其中间位置。
- 将 G54 Z0 设在中心线上：碰触棒料顶部，再减去半径 0.375 in。Z0 是棒料的中心，而不是其顶部。
- 在 A0 位置于棒料顶部划一条线。横槽必须切过这条线。

## 工具

点击 {{ <icon name="tools" /> }} **刀具**，然后依次点击 **New...** 和 **新刀具…**。编辑器打开时默认是一把立铣刀。创建两把刀具：

| 字段 | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **刃长** | 0.75 | 0.375 |
| **刀柄直径** | 0.25 | 0.125 |
| **主轴转速** | 6000 | 8000 |
| 进给（in/min） | 15 | 8 |

T1 是 1/4 in 平底立铣刀。它的平底端一次走刀即可加工出每个浅扁位。T2 是 1/8 in 平底立铣刀。它的直径与横槽宽度一致。请在上表中保留保存的名称 `EM 1/4` 和 `EM 1/8`。

每把刀具都选择 **添加刀具**。刀具按列表顺序后处理为 T1 和 T2。如果机床的刀具表使用其他编号，请在每把刀具上设置 **刀具号**（0 表示取下一个未使用的编号）。参见[刀具和刀具库](@/guide/set-up/tools.md)。

## 五道工序

每道工序都是功能区 **2D** 组中的 {{ <icon name="op-slot" /> }} **槽**：在两个输入点之间做一次直线走刀。对下面各表格中的每一行：

1. 添加一个 **槽**。设置其 **刀具**，并将 **来源** 保持为毛坯。
2. 点击 **重命名**，输入名称，然后选择 **应用名称**。
3. 在 **几何** 选项卡上，在 **手动** 区域输入两个端点（**A X**、**A Y**、**B X**、**B Y**）以及 **槽宽**。
4. 在 **高度** 选项卡上，设置三个高度和 **每层切深**。对每个高度，将 **起始** 设为 **Top of stock**（毛坯顶面），并输入 **偏置**。
5. 在 **高度** 选项卡上，对分度加工的面勾选 **倾斜平面（3+2）**，并输入 **刀轴 A** 和 **刀轴 B**。将 **平面原点 X**、**平面原点 Y** 和 **平面原点 Z** 保持为 0：这样平面原点就位于 A 轴中心线上。A0 处的扁位和横槽无需倾斜。
6. 在 **进给** 选项卡上，输入 **进给** 和 **下刀进给**。
7. 点击 {{ <icon name="act-generate" /> }} **生成**。

每道工序的分度：

| 工序 | **刀具** | **倾斜平面（3+2）** | **刀轴 A** | **刀轴 B** |
|---|---|---|---|---|
| Flat A-90 | EM 1/4 | 开 | -90 | 0 |
| Flat A0 | EM 1/4 | 关 | | |
| Flat A90 | EM 1/4 | 开 | 90 | 0 |
| Flat A180 | EM 1/4 | 开 | 0 | 180 |
| Cross slot A0 | EM 1/8 | 关 | | |

每道工序的切削参数（英寸）：

| 工序 | **A X**, **A Y** | **B X**, **B Y** | **槽宽** | **安全高度 Z** | **顶部 Z** | **底部 Z** | **每层切深** | **进给** | **下刀进给** |
|---|---|---|---|---|---|---|---|---|---|
| Flat A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Flat A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Flat A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Flat A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Cross slot A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

其他设置保持默认值。新工序的 **冷却** 为 Flood，因此程序会写出 `M8`。

以下三点可解释这些数值：

- **每个面上的毛坯顶面都相同。**倾斜工序从平面原点起沿刀具轴测量其高度。平面原点位于 A 轴中心线上，毛坯方块以该中心线居中，因此在全部四个面上，毛坯顶面距中心线都是 0.375 in。各扁位使用不同的底部偏置。
- **槽的端点在倾斜平面中输入。**对于 A-90、A90 和 A 0 B 180，平面的 X 就是机床的 X，沿棒料方向。使用该面的 X 范围，两端的 Y 均设为零。
- **与顶面相对的面是 A 0、B 180。**该页面的 **刀轴 A** 只接受 -90 到 90；超出 `-90..90` 的角度会被拒绝，拒绝信息会指出该项的名称，并提示使用 A 0、B 180。对该面请输入 A 0 和 B 180。机床检查和后处理器将此姿态读作 A180。

倾斜工序接受输入的几何或整个模型。它拒绝拾取的面或边："a tilted plane cannot yet index a picked selection - pick a whole model instead"（倾斜平面尚不能对拾取的选择进行分度，请改为拾取整个模型）。因此本零件使用输入坐标的槽。

<a id="check-it"></a>

## 检查

点击 {{ <icon name="act-show-paths" /> }} **刀路**，查看每条刀具轨迹：四个面上各有一次走刀，横跨顶面还有一次走刀。

进行后处理时，CamCraft 会对分度程序执行以下检查：

- **机床检查。**每个 A 角度都必须在机床文件声明的行程内。
- **分度摆动。**每次分度前，程序将 Z 轴抬到行程顶端。该检查确保在 A 轴转动时，刀具刀尖避开毛坯和零件扫掠出的半径范围，并留有 5 mm 余量。它使用机床文件中的 `nose_to_axis`。它不了解您的卡盘或其钳口。它还需要知道 G54 相对于 A 轴中心线的位置。点击该装夹的 **机床** 行并勾选 **此装夹声明其工件坐标系原点相对回转枢轴的位置**。X、Y 和 Z 的初始值为 0：本任务中 G54 Y0 Z0 位于 A 轴中心线上，因此保留这些值。如果没有勾选这项声明，后处理会被拒绝（`rotary pivot not stated`）。
- **柄部和刀柄。**沿倾斜的移动路径，将刀具的柄部和刀柄与毛坯和零件进行比对检查。

毛坯显示可以呈现倾斜刀具的材料去除情况。毛坯判定不对倾斜程序作出评判。来自 {{ <icon name="act-simulate" /> }} **仿真** 的画面不是过切检查。**偏差** 和后处理结果会报告毛坯未经评判。后处理结果显示：

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

这条信息表明毛坯未经评判。它并不表示检查通过。程序仍会后处理输出。本零件的验证依据是下文的 PathPilot 模拟器运行和一次空切。参见[检查](@/guide/multi-axis/checks.md)。

## 后处理程序

点击 {{ <icon name="act-post" /> }} **后处理** 并保存 `first-4axis-part.nc`。状态栏会报告这五道工序，并重复显示 "did not judge"（未评判）警告。若要为每个程序段添加注释，请先在后处理页面上勾选 **Explain G-code (add a comment to each block)**。

程序以英寸为单位开始，换到 T1 并执行第一次分度：

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

按以下顺序阅读：

- **分度。**`G53 G0 Z0` 将 Z 轴抬到行程顶端。然后 `G0 A-90` 转动回转工作台，该指令单独占一行。任何切削移动上都没有 A 指令字。
- 第一次分度之前的**两条注释**告诉操作员 G54 必须位于何处，并说明程序不写出任何夹紧代码。microARC 4 没有夹紧装置。
- **切削。**分度之后，Z 是到中心线的距离。在 A-90 时，刀具中心在 Z0.355 处从 X-0.9 移动到 X-0.4（刀具行程）。Z0.375 处的棒料表皮就是毛坯顶面。
- 主轴保持旋转。四个平面都使用 T1，转速为 6000 rpm。在它们之间，程序不写 `M5`，不写新的 `S6000 M3`，也不写 `M9`。只有分度时才将 Z 抬到行程顶端。

每次分度都将对应的面转向刀具。请比较每个平面的两行 `G1` 中的 X 端点和 Z 高度。Y 保持为零，因为每次走刀都沿所在面的中间进行。A 0、B 180 的姿态经后置处理输出为 A180。

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

加工横槽时换为 T2 刀具。换刀以 `G30` 开始，而不带坐标轴字的 `G30` 会将每个轴移到存储的 G30 位置，A 轴也包括在内。因此，该工序在换刀后会再次指定其分度：

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

槽以 0.010 in 的步距向下加工到 Z0.345，程序结束时 Z 位于行程顶端。结尾处不写 `G30`，也没有 A 轴移动。最后一道工序在 A0，因此工作台停留在 A0：

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## 在 PathPilot 模拟器中验证

CamCraft 的毛坯仿真不对该程序作出判定，因此在上机床之前，请先在 PathPilot 模拟器中运行它。Tormach 的 PathPilot HUB 提供 770MX 模拟器。

1. 启动 770MX 模拟器。在 PathPilot 的设置中，选择 microARC 4 作为第 4 轴。具体步骤见 Tormach 的 microARC 4 文档。
2. 在刀具表中输入 T1 和 T2，并为每把刀具输入长度。
3. 设置 G54，使程序有足够的空间：Z0 是棒料的中心，切削位置约在 Z0.36。
4. 加载 `first-4axis-part.nc` 并运行。

检查以下各点：

- 程序加载时没有错误，并一直运行到 `M30`。
- 共有五行分度指令，顺序如下：`G0 A-90`、`G0 A0`、`G0 A90`、`G0 A180`、`G0 A0`。
- 每次分度之前的一行都是 `G53 G0 Z0`，并且 A 轴转动时 Z 位于行程顶端。
- A 轴只在单独的指令行上转动。在 `G1` 移动期间，A 位置不变。
- 在每个 A 角度下，平面的加工都符合该面的 X 跨度和 Z 高度。

## 在机床上

模拟器不显示您的卡盘、刀具长度，也不显示工作台的转动方向。请按顺序执行以下步骤：

1. **检查 A 轴方向。**在 MDI 中，让刀具远离工件，从 A0 执行 `G0 A90`。棒料原来朝向操作者的一面（正面）必须转到顶部。如果转到顶部的是背面，请停止：对于该后置处理器，方向是反的。不要运行程序。
2. **检查弹簧夹头螺母与卡盘之间的情况。**加工 A90 平面时，可达范围最靠近卡盘。该处刀具中心在 Z0.357 到达 X-1。在棒料伸出钳口 1.5 in 的情况下，检查该位置的螺母安全间隙。
3. **检查 Z 顶端处的回转空间。**将 Z 点动到顶端（`G53 G0 Z0`），确认在 A 轴转动完整一圈的过程中，刀具尖端和螺母都不会碰到棒料、卡盘和钳口。分度回转检查只知道毛坯和零件。
4. **了解您的 G30 位置。**每次换刀都会移到存储的 G30 位置，A 轴可能在该处转动。请将存储的 G30 Z 保持在行程顶端，并确认在存储的 A 角度下刀具不会碰到零件。
5. **先空切。**将 G54 Z 上移 1 in，以低进给和低快速移动倍率、单程序段方式运行程序。注意观察每一行 `G0 A`。
6. **切削。**然后将 G54 Z 移回原位，切削零件。手要一直放在进给保持按钮上。在 X-0.68 in 处，测量 A-90 与 A90 两平面之间的尺寸为 0.712 in。在 X-0.35 in 处，测量 A0 与 A180 两平面之间的尺寸为 0.714 in。

<a id="what-the-post-refuses"></a>

## 后置处理器拒绝的情况

`tormach.cps` 在工序之间对 A 轴分度。它也能后置处理在切削时转动 A 轴的工序（连续 4 轴，例如回转平行）：A 的计数超过 360 后继续累加，转动 A 轴的移动以 `G93` 方式运行。遇到以下情况时，它会拒绝处理，在消息中指明具体情况，并且不写出任何文件：

| 情况 | 拒绝消息包含 |
|---|---|
| A 在一道工序内发生变化，但机床文件未给出 A 轴速率 | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A 持续朝一个方向转动并超出 A 行程（A 的计数持续累加，PathPilot 不会将其回绕归零） | `A counts on through 360` |
| 绕 X 的 A 轴无法实现的倾斜（B 或 C 方向的倾角） | `the A axis about X cannot reach it` |
| 超出机床文件行程的 A 角度 | `is beyond the A axis travel` |
| 分度工序中的圆弧 | `arc on an indexed A` ... `the indexed frame posts lines only` |

支持 microARC 4 的连续 4 轴输出。在 PathPilot 模拟器中进行的四项手写运动测试确认了数控系统的行为。后置处理输出的连续加工程序仍需要在模拟器中运行并在硬件上检查。在用连续加工程序切削之前，请先慢速空切。

目前分度加工的其他限制：

- 钻孔工序不支持倾斜，因此侧面上的孔不能用钻孔循环加工。参见[分度加工](@/guide/multi-axis/indexed.md)。
- 毛坯仿真不对倾斜加工的程序作出判定（见上文）。

## 待添加的图片

可以进行无界面（headless）UI 截图。以下指南图片仍需截取并检查：

- 位于 A 中心线上的棒料、毛坯方框和工件坐标系。
- Flat A90 的高度选项卡，其中 **倾斜平面（3+2）** 已勾选。
- 开启 **刀路** 时的五条刀具轨迹。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
