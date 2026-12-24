+++
title = "车削工序"
description = "每种车削类型各占一节：用途、主要设置和默认值、所用刀具，以及最可能遇到的拒绝信息。"
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页是[工序](@/guide/operations/_index.md)功能区中**车削**组各类型的参考说明：端面车削、轮廓粗加工、轮廓精加工、切槽粗加工、切槽精加工、切断、螺纹切削、倒角、锥度、多次走刀、成形和镗孔。功能区在车床文档或车铣（动力刀具）文档中显示这些类型。选项卡本身的说明见该页面；拒绝信息的一般含义见[解读拒绝信息](@/guide/reference/refusals.md)。

> **“车铣”的两种含义。**
>
> - **车铣（动力刀具）**：车床或复合车削中心，同时还能用刀塔中的驱动刀具进行铣削，通常带 C 轴，有时还带 Y 轴。CamCraft 将这种机床类型称为 **Mill-turn**：即内置的 `millturn.mch`（Multitasking 5-axis）以及功能区上的**车铣**选项卡。
> - **在铣床上车削**：把铣床当作车床使用。零件在铣床主轴中旋转，车刀刀具立在工作台上，每把刀具都有自己的工件坐标系。根据 #2580 中的研究，该装夹模式可通过 MCP 使用。它允许车削和位于主轴轴线上的钻孔（Drill），但拒绝铣削和交叉孔钻孔。完整的界面和后处理工作流程尚不可用。
>
> 在本指南中，“车铣”始终指带动力刀具的那一类。

长度单位为 mm（英寸文档中为英寸），进给单位为 mm/min（in/min）。新建工序的初始默认值如下：进给 1200，下刀进给 300，安全距离为毛坯顶面以上 25，零件顶面 Z 位于模型顶部，低位高度（零件底面 Z 或切断平面 Z）位于模型底部，公差 0.05。端面车削是例外：它从毛坯顶面开始，向下车端面至模型顶部。更改过类型的工序保留原有的数值。

蓝色表示工序的行程；橙色虚线表示接近和退刀；灰色表示工件。这些示意图不是生成的 NC 刀路，也没有比例。

## 所有车削类型的共同点

**起点和退出点。**车削类型以模型绕其轴线回转后的形状为依据：其界限是两个高度之间读取的回转轮廓自身的外形轮廓，边界设置不适用。除螺纹切削外，每种类型在 Geometry 选项卡上都有一个**起点**和一个**退出点**，两者都是车床 (Z, X) 平面内的点（MCP：`picks`，其中每个拾取点给出其 `z`，半径则相对于车削轴线读取）。第一次走刀从起点开始，最后一次走刀在退出点离开。未指定点时，刀具路径与以前相同。螺纹切削保留其自身的起始规则。无法使用的点会被拒绝，提示信息中会指明工序和该点：

- 端面车削、轮廓粗加工、轮廓精加工、倒角、锥度和多次走刀（使用带刀尖刀片的类型）：该点必须位于空程区域，进出该点的快速移动不得穿越棒料，该点与切削之间的进给必须使刀尖避开零件。无法实现的点会被拒绝，提示信息中会指明该点。
- 切槽粗加工和切槽精加工：刀刃规则检查的是刀刃的整个宽度，而不是单个圆。以下情况均会被拒绝：位于棒料半径以内的点，或位于棒料自由端之前半个刀刃宽度处的点；穿越棒料的快速移动；进给扫过的带状区域触及零件加加工余量（即刀刃的一侧会贯穿沟槽侧壁）；不沿刀刃长度方向切入的进给；以及含圆弧的刀刃刀路上的点。
- 切断保持割缝中心、刀刃两侧面和选定的工件段；最终的割缝检查在整条刀路上进行。成形车削保持冠形轮廓以及每个谷底处的径向切削，Z 方向的变化在所选半径处以空程移动完成。镗孔可在居中刀尖与侧壁之间的径向切入或退出段上接受一个半径，并可在居中刀尖半径处沿轴向路线接受一个 Z 值。镗孔会对照零件、原始毛坯和已完成的切削检查刀尖、刀头和柄部，并拒绝无法证明其安全的斜向路线。对整个刀片的检查包括固定的夹具和旋转的卡爪，后处理时会按当前夹具位置再次检查。由于外部加工类型的安全间隙包络范围偏保守，局部台阶旁的拾取点可能会被拒绝。

**刀具。**每种类型都会检查其刀具类型：端面车削、轮廓粗加工、轮廓精加工、倒角、锥度和多次走刀使用车削刀片；切槽粗加工、切槽精加工和切断使用切槽刀刃；螺纹切削使用螺纹刀片；成形使用成形车刀；镗孔使用镗刀。错误的刀具会被拒绝，提示信息中会指明该刀具（"'<tool>' is a <kind>; a <operation> operation cuts with a ..."）。刀片的刀尖半径、刀刃宽度、螺纹刀片的宽度和牙型角，以及成形车刀的带宽和冠部半径，都在刀具上设置，而不是在工序上设置。

**主轴轴线。**车床程序通过工件坐标系，按绕世界 Z 轴的方式给出每个直径。如果零件的轴线相对世界 Z 轴倾斜，或偏离原点，且超出后处理器能够写出的范围，则会被拒绝，生成前拒绝一次，后处理时再次拒绝："the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it"（零件的回转轴线不是车床主轴：请将零件轴线与世界 Z 轴对齐，并把工件坐标系移到该轴线上）。

**线速度和每转进给。**车削刀片、切槽刀刃、成形车刀或镗刀可以在刀具页面上指定车削数据：**线速度**（m/min，英寸文档中为 ft/min）、**每转进给**（mm/rev）及其自身的**最大转速**。指定后，除螺纹切削外的所有车削类型在后处理时输出恒线速度 (G96)；未指定时，则输出刀具的转速 (G97)。螺纹切削始终以恒定转速运行：同步走刀需要恒定转速。Feeds 选项卡的建议值读取毛坯的回转直径；应用后，它会设置 mm/min 进给，这些进给在后处理时按表格中的每转进给输出。

**转速上限。** 装夹可以指定其卡盘或弹簧夹头的额定最高转速（“设置”页面上的装夹行）。恒定线速度会被限制在机床上限、刀具上限和该上限三者中的最低值。超过该值的恒转速段会在后处理时被拒绝，绝不会悄悄限幅："<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating"（工件的旋转转速超过了该装夹的装夹最高转速——请降低刀具转速，或填写卡盘的实际额定值）。

**刀柄。** 车床上夹持的刀具，其刀体在每次移动时都会对照毛坯在该时刻的状态进行检查；只有切削部分的占位区域可以接触材料。

**不在工件主轴上。** 对于车削类工序以及主轴轴线上的钻孔（Drill）工序，车床后处理器让工件旋转。发送到车床后处理器的铣削类工序会被拒绝（"a <kind> operation would be posted on the work spindle（该工序将被后处理到工件主轴上）
- ..."），除非其刀具路径指定了 C 角：这属于动力刀具加工，由刀具旋转，工件保持在 C 轴上。

## 端面

<!-- catalog:examples:start -->
**示例案例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![径向走刀车削旋转棒料端面的侧视图。](../../../operation-paths.svg#Facing)

**用途：** 车削与轴线成直角的棒料端面，从零件顶部逐级进刀到端面平面。用于在轮廓加工前清理端部；轮廓类工序沿棒料车削，而不是横过其端部。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 端面平面 Z | 毛坯顶部上方 25 / 毛坯顶部 / 模型顶部 |
| 高度 | 每层切深（每级的轴向进刀量） | 0.5 |
| 走刀次数 | 公差 | 0.05 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

每层切深必须保持小于刀片刀尖半径的两倍，否则各级之间会残留凸脊。

**常见拒绝信息：** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"（每层切深超出了刀尖的可达范围——请减小每层切深）；"facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"（端面加工靠的是圆弧而不是直线——该刀尖半径只是一个数学点，点无法车端面）；"nothing to face - the facing plane stands at or above the top of both the part and its stock"（没有可车的端面——端面平面位于零件及其毛坯两者的顶部处或之上）；"the facing ladder would run ... stations - the stepdown is far too fine ..."（端面分级将产生过多位置——每层切深过小）。

## 轮廓粗加工

<!-- catalog:examples:start -->
**示例案例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![车削轮廓外侧连续粗加工走刀的侧视图。](../../../operation-paths.svg#ProfileRough)

**用途：** 按逐级的径向分层向下粗加工外轮廓，留一层薄料供精加工走刀。应在轮廓精加工之前使用；若要在一个工序中完成粗加工和精加工，请选择多次走刀。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 高度 | 每层切深（每级的径向层厚） | 0.5 |
| 高度 | 留量 | 0.25 |
| 走刀次数 | 公差 | 0.05 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

刀具在窗口的一端下刀切入，在另一端滑出。

轮廓粗加工接受带锥面和直角台肩的回转零件。以前，此类模型若因法线没有公共旋转轴而在生成时被拒绝，现在会在常规距离公差内重新拟合各小面法线的公共点，并且仅当每个原始接触点都保持在该公差内时才采用重新拟合的结果。方位检查和拒绝检查的限制保持不变，带有较大偏轴凸块的零件仍会被拒绝，拒绝信息会指出其名称。

**常见拒绝信息：** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"（每层切深超出了刀尖的可达范围：该半径的球头只能清除一定厚度的料层——请减小每层切深）；"stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."（该加工余量意味着要切除材料——轮廓本身由精加工走刀负责）；"nothing to turn - the height window holds no length of the bar"（没有可车削的内容——高度窗口内不含任何一段棒料）；"the roughing ladder holds no rung"（粗加工分级中没有任何一级）；"the roughing ladder would run ... radial rungs - the stepdown is far too ..."（粗加工分级将产生过多径向级——每层切深极不合适）。

## 轮廓精加工

<!-- catalog:examples:start -->
**示例案例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![沿车削轮廓进行一次精加工走刀的侧视图。](../../../operation-paths.svg#ProfileFinish)

**用途：** 刀片刀尖沿成品轮廓走一次。应在轮廓粗加工之后使用（或在毛坯已接近成形时使用）。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

没有每层切深：走刀方式就是沿轮廓走一次。

**常见拒绝信息：** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"（轮廓加工靠的是圆弧而不是直线——该刀尖半径只是一个数学点，点无法沿轮廓走刀）；"nothing to turn - the height window holds no length of the bar"（没有可车削的内容——高度窗口内不含任何一段棒料）；"the turned profile has nothing to ride"（车削轮廓上没有可走刀的内容）。

## 切槽粗加工

<!-- catalog:examples:start -->
**示例案例**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![切槽刀在沟槽宽度上连续下刀的侧视图。](../../../operation-paths.svg#GrooveRough)

**用途：** 用切槽刀逐次下刀切出沟槽，在侧壁和底面上留一层薄料。当轮廓存在底切（超出带刀尖刀片可达范围的沟槽）时，应选用它而不是轮廓粗加工；之后用切槽精加工完成。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 高度 | 每层切深 | 0.5 |
| 高度 | 留量 | 0.25 |
| 走刀次数 | 公差 | 0.05 |
| 进给 | 下刀进给 | 300 |

刀宽即切缝宽度：沟槽按窗口内横向排布的各个中心位置进行切削。

**常见拒绝信息：** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"（窗口长度小于切槽刀宽度：指定位置容不下沟槽）；"a blade of width ... cuts no band ..."（该宽度的切槽刀切不出任何带状区域）；"stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"（该加工余量意味着要切除材料——底面就是底面；不存在负余量）；"grooving needs a positive stepdown"（切槽需要正的每层切深）；"the center sweep would run more than ... passes - the blade is far too narrow for the window ..."（中心扫掠的走刀次数将过多——对该窗口而言切槽刀过窄）。

## 切槽精加工

<!-- catalog:examples:start -->
**示例案例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![切槽刀下刀至成品沟槽底面的侧视图。](../../../operation-paths.svg#GrooveFinish)

**用途：** 在每个中心位置下刀一次至沟槽底面，不留余量。应在切槽粗加工之后使用。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 进给 | 下刀进给 | 300 |

**常见拒绝信息：** 切槽粗加工中有关窗口和切槽刀的拒绝信息，以及 "nothing to groove - the height window holds no length of the bar"（没有可切槽的内容——高度窗口内不含任何一段棒料）。

## 切断

<!-- catalog:examples:start -->
**示例案例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![朝主轴轴线进行的一条径向切断刀具路径的侧视图。](../../../operation-paths.svg#Part)

**用途：** 用切槽刀在切断平面处将成品零件从棒料上切下。分级向下贯穿棒料的整个高度，最后一级使刀尖到达轴线。应最后使用。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 切断平面 Z | 毛坯顶部上方 25 / 模型底部 |
| 高度 | 每层切深（每级的径向进刀量） | 0.5 |
| 走刀次数 | 公差 | 0.05 |
| 走刀次数 | 零件是 | 切断件 |
| 走刀次数 | 背面余量 | 0 |
| 进给 | 下刀进给 | 300 |
| 棒料送料器 | 切削前装载棒料 / 棒料推进 | 关闭 / 送料挡块 |
| 棒料送料器 | 切削后卸下零件 / 转移到副主轴 | 关 / 关 |
| 棒料送料器 | 探测预算（测头） | 关闭 |

**The part is** 用于选择哪一块是成品零件。**Cut-off piece** 保留从自由端切下的那一块。**Chuck piece** 保留卡盘中的那一块，并从自由端切除一段料头。整个切缝都位于切断平面的废料一侧。

**Back stock** 使整个切缝远离切断平面。零件的端面上会保留这么多材料，供以后的端面走刀使用。设为零时，切槽刀的侧面位于该平面上。

“棒料送料器”选项卡不影响刀具轨迹：它决定后处理输出的程序在切削前后发出哪些信号。在未指定第二主轴的机床上，**转移到副主轴**会在程序检查关口被拒绝。**探测预算**会在后处理输出中加入对成品零件的测量，当高出模型的材料超过该预算时，暂停后处理输出。

**常见拒绝信息：** "nothing to part - the parting plane stands off the end of the bar"（没有可切断的内容——切断平面位于棒料端部之外）；"nothing to part - the parting plane stands in the air past the bar's top"（没有可切断的内容——切断平面悬空位于棒料顶端之外）；"parting needs a positive stepdown"（切断需要正的每层切深）。

## 螺纹切削

<!-- catalog:examples:start -->
**示例案例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![旋转棒料上同步螺旋螺纹切削走刀的视图。](../../../operation-paths.svg#Threading)

**用途：** 用螺纹刀片对建模螺纹（回转的 V 形截面）进行单点螺纹切削，分多次走刀，深度逐次增加。每次走刀都朝向卡盘进行。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 走刀次数 | 螺距 | 2 |
| 走刀次数 | 深度 | 1.08 |
| 走刀次数 | 进刀 | 0.4 |
| 走刀次数 | 旋向 | 右旋 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

V 形的角度来自刀具（其牙型角），而不是来自工序。右旋按 M03 进行后处理输出；左旋按 M04 输出，刀片需按反转方向安装。螺纹切削以恒定转速（G97）进行后处理输出。

**每层重复**（在“走刀”中默认关闭）会以相同的深度、齿面和螺旋线相位重复每次粗加工走刀。它不重复精加工走刀或牙底光刀走刀。G32/G33 输出包含这些重复走刀；Fanuc 和 Tormach PathPilot 的 G76 循环会拒绝该选项，因为它们的循环对每个粗加工深度只切削一次。

使用 Fanuc **G76** 后处理选项时，精加工余量和光刀次数描述的是经过验证的走刀。默认的公制螺纹现在写入 `R0.4` 而不是 `R0`，以避免多出一次全深走刀。G32 仍为默认输出。G76 会拒绝交替进刀、单次走刀螺纹，以及两倍齿面角不是 0、29、30、55、60 或 80 度的情况。如果舍入后的指令字所给出的走刀安排无法与经过验证的走刀次数一致，它也会拒绝。这些只是软件检查；Fanuc G76 的齿面进刀行为仍需在数控系统上试运行验证。加工前请阅读程序并确认数控系统的循环。

螺纹内核会拒绝不是有限正数的螺距、深度或进刀量，以及不是有限值的进给或下刀进给，并在拒绝信息中指出是哪一项。它不会为这些值写入任何移动指令。

**常见拒绝信息：**"nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..."（没有可切削螺纹的部位：窗口内没有从棒料曲面向下的牙槽；螺纹切削加工的是已建模的螺纹）；"a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..."（该宽度的刀片与螺距无法配合：V 形比要切削的沟槽宽）；"a thread ... deep on a bar of ... crest radius runs past the axis ..."（在该牙顶半径的棒料上，这一深度的螺纹会越过轴线）；"a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance"（螺纹深度在其自身公差范围内，无法区分牙底与牙顶；请加深螺纹或收紧公差）；"the bar's axis stands ... degrees off the spindle ..."（棒料轴线与主轴偏离一定角度）；"the thread would run more than ... turns ..."（螺纹圈数将超过上限）；"threading needs a positive pitch"（螺纹切削需要正的螺距；也可能是深度或进刀量）。

## 倒角

<!-- catalog:examples:start -->
**示例案例**

- [车削/轮廓精加工（turning/contour-finishes）](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![车削走刀经过已建模倒角的侧视图。](../../../operation-paths.svg#Chamfering)

**用途：**用车削刀片按给定角度沿模型上已有的倒角走刀。如果要在一个狭窄的窗口内单独切削某一个已建模的锥面，请选用它而不是 Profile Finish（轮廓精加工）。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 走刀次数 | 与圆柱面的夹角 | 45° |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

**常见拒绝信息：**"the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it"（模型在此窗口内不是指定角度的倒角：其表面在某一位置偏离所设定的锥面；请将该面建模，或把窗口缩小到该面）；"a chamfer of ... degrees is a face - facing is its own kind"（该角度的倒角就是端面；端面加工是单独的工序类型）；"a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..."（该角度的倒角就是圆柱面；此类型只处理锥面）。

## 锥度

<!-- catalog:examples:start -->
**示例案例**

- [车削/锥度精加工（turning/taper-finish）](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![车削走刀沿已建模锥度运动的侧视图。](../../../operation-paths.svg#TaperTurning)

**用途：**用车削刀片沿两个给定直径之间的已建模锥度走刀。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 走刀次数 | 底部直径 / 顶部直径 | 20 / 16 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

这些直径是一项约定，模型必须在公差范围内与之相符。

**常见拒绝信息：**"the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model"（模型不是所设定的锥面：其表面在某一位置偏离锥度线；请将棒料粗加工到接近该处，或把锥面轮廓建到模型中）；"a diameter of ... is not a size - the taper's ends stand on the axis or ..."（该直径不是有效尺寸：锥度的两端应位于轴线上或轴线以外）；"a taper that stands on the axis at both ends is a line, not a part ..."（两端都位于轴线上的锥度是一条线，而不是零件）。

## 多次走刀

<!-- catalog:examples:start -->
**示例案例**

- [车削/轮廓精加工（turning/contour-finishes）](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![沿车削轮廓进行粗加工和精加工走刀的侧视图。](../../../operation-paths.svg#MultiPassTurning)

**用途：**在一个工序中完成外轮廓的粗加工和精加工：先按 Profile Rough 的阶梯式走刀，再用多次精加工走刀分摊余量。当一把刀具可以同时完成两者时，请选用它而不是 Profile Rough 加 Profile Finish 的组合。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 走刀次数 | 每层切深 | 0.5 |
| 走刀次数 | 留量 | 0.25 |
| 走刀次数 | 精加工走刀 | 3 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

**常见拒绝信息：**"multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile"（没有精加工走刀的多次走刀车削会把毛坯余量留在零件上；轮廓由精加工负责）；"... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64"（这么多次精加工走刀是抛光流程，而不是车削程序；此类型对阶梯数设有上限）；以及 Profile Rough 中关于每层切深和加工余量的拒绝信息（粗加工）。

## 成形

<!-- catalog:examples:start -->
**示例案例**

- [车削/衬套（turning/bushing）](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![成形刀具切入弧形沟槽的侧视图。](../../../operation-paths.svg#FormTurning)

**用途：**用磨出的冠形刃与已建模成形面（底面为弧形的回转沟槽）相吻合的成形刀，将该成形面切入到位。当底面是该成形刀所带的圆弧时，请选用它而不是 Groove Rough（沟槽粗加工）。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

无需设置深度：深度由模型给定，冠形则来自刀具。

**常见拒绝信息：**"nothing to form - no surface stands ... down from the bar in this window ..."（没有可成形的部位：此窗口内没有从棒料向下的曲面）；"a crown of radius ... is no arc at all - a flat floor is a wide blade ..."（该半径的冠形根本不是圆弧；平底面应使用宽刃刀）；"a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower"（该宽度的刃带磨得超出了其自身冠形的可达范围；请磨窄一些，或减小冠形深度）；"the window holds ... formed surfaces - more than this kernel will program in one operation; split the window"（窗口内的成形曲面数量超过此内核在一个工序中可编制程序的数量；请分割窗口）；"the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work"（与该位置的凹谷相配合的冠形位于轴线上或贯穿轴线；那是一个孔，而孔应通过镗孔加工）。

## 镗孔

<!-- catalog:examples:start -->
**示例案例**

- [车削/衬套（turning/bushing）](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![镗刀沿已有孔壁运动的侧视图。](../../../operation-paths.svg#BoringTurning)

**用途：**车削零件上已有孔的内侧壁，用镗刀以刀尖沿侧壁走刀。模型上有内径时请选用它；如果模型在轴线处是实体，它会拒绝执行，因为镗孔不能钻孔。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 高度 | 安全距离 Z / 零件顶部 Z / 零件底部 Z | 毛坯顶部上方 25 / 模型顶部 / 模型底部 |
| 走刀次数 | 公差 | 0.05 |
| 进给 | 进给 / 下刀进给 | 1200 / 300 |

内孔所能保证的尺寸取决于镗刀的刀尖半径，该半径在刀具上设置。

**常见拒绝信息：**"nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise"（没有可镗孔的部位：窗口内没有敞开的孔腔；在该位置轴线处是实心金属，而钻孔不属于此工序的功能）；"the window's bottom stands within the nose's reach of the hole's floor ..."（窗口底部位于刀尖对孔底面的可达范围内）；"the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..."（窗口顶部位于刀尖对某一顶面的可达范围内；请将顶部 Z 降低到不高于提示值）；"nothing to bore - the window holds no wall off the axis"（没有可镗孔的部位：窗口内没有偏离轴线的侧壁）。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
