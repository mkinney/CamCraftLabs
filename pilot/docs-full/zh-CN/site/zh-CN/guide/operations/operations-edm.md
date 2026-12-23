+++
title = "电极丝线切割与电火花成形加工"
description = "线切割轮廓、电火花成形和侧面电火花这几种放电工序：所需的电火花机床和条件、各项设置和默认值，以及最可能遇到的拒绝信息。"
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页是[工序](@/guide/operations/_index.md)功能区中各类放电加工工序的参考：**线切割**组中唯一的类型**线切割轮廓**，以及**电火花**组中的两种类型**电火花成形**和 **成形侧向放电**（按钮标题为**侧面电火花**）。有关选项卡本身以及单击会拾取什么，请参阅该页面；有关拒绝信息的一般含义，请参阅[解读拒绝信息](@/guide/reference/refusals.md)。

长度单位为 mm（英制文档中为英寸）；进给单位为 mm/min。先介绍电极丝类工序；成形类工序见后面的[电火花成形加工](#sinker-edm)。

蓝色表示工序的行程；橙色虚线表示接近和退刀；灰色表示工件。这些示意图不是生成的 NC 刀路，也没有比例。

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## 线切割：机床、电极丝和后置处理器

**线切割机床。**线切割轮廓需要一个装夹，其机床文件声明的类型为 `wire_edm`。库中包含 **Sodick ALC400G**，其中给出了行程和锥度限制。库中还附带一套示例入门数据：三个条件、导丝器高度和自动穿丝（见下文的**条件**）。这些示例可让首个线切割轮廓工序完成生成和后置处理。它们并非 Sodick 的数据：切削前必须替换。对于其他机床，请提供包含其自身数据的文件（各键名见[机床类型](@/guide/check-and-post/machines.md)）。只有挂载了此类机床时，**线切割**功能区组才会显示。在任何其他机床上，该工序都会被拒绝（"a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"（线切割轮廓工序属于线切割加工；该装夹的机床类型不符，请先挂载线切割机床）），而线切割机床也不接受其他类型的工序（"... - a wire EDM cuts only wire EDM operations (a Wire Contour)"（线切割机床只能执行线切割工序，即线切割轮廓））。

**不使用库中刀具。**电极丝不是刀具库中的刀具：其直径和火花间隙来自机床的电火花**条件**，这是两者的唯一来源。指定了刀具的工序会被拒绝（"a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')"（线切割轮廓工序不装载库中刀具，电极丝由机床的电火花条件决定；请将刀具留空））。

**条件。**机床文件在 `edm.conditions` 下列出其条件，每个条件都有一个 `id`；用于线切割时，还有 `gap`（单边）和 `wire_diameter`，数据取自机床手册。CamCraft 只读取这两个数值；电源参数和冲液仍由数控系统负责，数控系统按条件的 id 选取它们。

**Sodick ALC400G** 文件附带针对 0.25 mm 电极丝的三个示例条件：`C110`（粗加工，间隙 0.04 mm）、`C120`（修刀，间隙 0.02 mm）和 `C130`（精加工，间隙 0.01 mm）。每个条件都带有备注 "EXAMPLE - not a Sodick figure"（示例，并非 Sodick 数据）。该文件还给出了示例导丝器高度（`edm.lower_guide_z` 0、`edm.upper_guide_z` 130 mm）以及 `edm.awt: true`，因此 Sodick 后置处理器会输出 T91 / T90。要替换这些示例：

1. 复制 `sodick-alc400g.mch`，并为副本指定自己的型号名称。
2. 在 `edm.conditions` 中，按数控系统条件表中的每个条件各写一行：其 C 编号作为 `id`，其单边火花间隙作为 `gap`，其电极丝直径作为 `wire_diameter`。
3. 删除条件表中没有的示例行。
4. 将 `edm.lower_guide_z` 和 `edm.upper_guide_z` 设为实际的导丝器高度。如果机床没有自动穿丝装置，请将 `edm.awt` 设为 `false`。
5. 将副本挂载到装夹上。如果某个工序指定了已删除的示例 id，则会被拒绝，提示信息中会指出其名称。

**后置处理与检查。**内置的 **Generic ISO Wire EDM** 和 **Sodick Wire EDM (Mark 21)** 后置处理器用于线切割机床。用户的 `.cps` 后置处理器可以声明 `wireEdm = true`；后置处理前会检查其清单和机床支持情况。请参阅[后置处理](@/guide/check-and-post/posting.md)。机床的电火花代码和条件必须取自实际数控系统的手册。程序会检查电极丝的割缝、轮廓、穿丝点、脱料方案以及给定的机床限制。Simulate 不会为电极丝加工去除毛坯材料：这类加工由电极丝检查来判定。

Sodick 后置处理器仅支持垂直的 2 轴切削。对于锥度、4 轴轮廓、不支持的角度字运动以及数控系统侧的 G41/G42 H 寄存器偏置，它会拒绝处理，并指出工序名称。CamCraft 校验的是它生成的电极丝中心刀具路径，而不是在数控系统上另行选择的偏置。不支持同一路径上的修刀偏置。当线切割机床在机床编辑器中指定了 **Tank**（浸液或非浸液）和 **Flushing**（高或低）时，Sodick 后置处理器会在每次穿丝之后、条件字之前输出 T94 / T89 和 T84 / T85；如果未指定，则不编入程序，需在数控系统上进行设置。液槽注液、排液、冲液泵和走丝指令字从不输出。Sodick 输出仍未在实际数控系统上验证过。

<a id="wire-contour"></a>

## 电极丝轮廓

<!-- catalog:examples:start -->
**示例案例**

暂无目录案例。
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![电极丝从线切割起始孔出发、环绕凹模轮廓行程的俯视图。](../../../operation-paths.svg#WireContour)

**用途：**用垂直或带锥度的电极丝切出一条贯穿工件的轮廓。**凹模**保留开口（电极丝在轮廓内侧运行，废料芯掉落）；**凸模**保留零件（电极丝在轮廓外侧运行）。切削从线切割起始孔开始，沿直线引导至刀具路径，逆时针沿轮廓走一圈，再沿来路引出。

**拾取：**在几何选项卡上拾取要切削的那一条封闭轮廓。不拾取时，切削模型的贯穿投影外形，该外形此时必须是单一轮廓。开放式切断使用一段两端都到达毛坯边缘的开放路径，并指定 **Left** 或**右**侧。**退刀安全距离**指定穿丝点和引出端超出毛坯的距离。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 几何 | 侧 | 凹模 - 电极丝在轮廓内侧运行；或凸模 - 电极丝在轮廓外侧运行 |
| 几何 | 指定线切割起始孔 | 关 |
| 几何 | 线切割起始孔 X / 线切割起始孔 Y | 首次勾选时为 0 / 0 |
| 几何 | 尖锐内角按电极丝半径切出 | 默认关闭 |
| 几何 | 锥度角 | 0 度（垂直） |
| 几何 | 4 轴（上、下轮廓） | 关 |
| 高度 | 工件顶面 | 模型顶部 |
| 高度 | 工件底面 | 模型底部 |
| 走刀次数 | 条件 | （未选择） |

没有进刀/退刀选项卡，也没有进给选项卡：引导段就是从线切割起始孔引出的直线，切割速率由数控系统的脉冲电源根据条件设定。

**割缝。**刀路是电极丝中心的轨迹：它位于所指定的一侧，与轮廓相距电极丝半径 + 火花间隙。该侧绝不会根据几何形状猜测。生成刀路的注释给出所在侧、偏移量及其两个组成项、割缝宽度（偏移量的两倍）和线切割起始孔。

**补偿。**线切割轮廓有一个补偿模式：计算机、数控系统或磨损。采用计算机补偿时，后处理器输出电极丝中心刀路。采用数控系统补偿时，支持该功能的后处理器（Sodick LN2W 后处理器）输出零件轮廓，并让数控系统在 G41 / G42 下应用电极丝偏置。在每种模式下，电极丝规则仍按电极丝中心刀路进行判定。无法输出数控系统偏置的后处理器会拒绝该工序，并在消息中指出其名称。

**导丝嘴可达范围。**原点位于零件底面的零件，在下导丝嘴位于 Z0 时可以完成后处理。导丝嘴可达范围检查不会把浮点舍入误差当作间隙，其消息也绝不会显示 "-0.000"。

**线切割起始孔。**输入其 X 和 Y；它不在视口中拾取。对于凹模，它是位于轮廓内侧废料芯上的孔；对于凸模，它是位于轮廓外侧的孔或毛坯边缘。无论哪种情况，它与轮廓的距离都必须大于割缝偏移量。

**高度。**一次走刀贯穿工件。轮廓在顶面读取，刀路编程在底部平面上；底面必须低于顶面。

**条件。**条件列表提供所挂载机床声明的条件。机床不再声明的条件会一直显示为 "... (not stated by the machine)"（机床未声明），直到另选一个条件。

**走刀与脱料。****添加光刀**在粗加工切削之后增加一次走刀。为每次修刀选择条件、反向标志和列表顺序。使用移动和删除按钮更改该顺序。修刀不能与锥度、4 轴、连接筋或清空型腔组合使用。**落料已固定**表示由接料器、磁铁或机床夹持装置接住脱落件。也可以使用**用连接筋固定**，它需要明确给出数量、宽度、轮廓上的位置和 **Tab cut-off condition**（连接筋切断条件）。**清空型腔（不留芯）**用偏置环去除内部材料；**壁面间隙**必须至少等于割缝偏移量。不完整的脱料方案会被拒绝。

**Closing overlap**（闭合重叠，用于闭合轮廓）让切削在退刀之前越过接缝继续走过指定长度，使起点处不留接痕。修刀采用相同的重叠量。在使用连接筋时、在开放路径段上以及长度为负值时，它会被拒绝。对于开放路径段，**Centre** 侧沿该路径段的线切出一条缝：割缝两侧都被放电蚀除，不保留任何一侧。修刀也适用于开放路径段。每次修刀都从路径段起始端的空程处重新进入。开放路径段上的反向修刀会被拒绝，消息中会指出其名称。

**锥度。**正的**锥角**使轮廓从顶部平面向下逐渐变宽；负值使其变窄。机床必须声明最大锥度。如果缺少`edm.max_taper_deg`、角度超过该值，或 U/V 机床没有导丝平面，则在应用时拒绝设置非零锥度。U/V 机床使用其导丝嘴几何参数。使用角度字的数控系统则需要在`edm.taper_angle`中明确给出正角度方向和拐角规则，外加锥度代码。CamCraft 对`mitre`和`cone`两种拐角规则建模。cone 规则下遇到拐角的进刀段会被拒绝；请移动线切割起始孔。使用角度字的数控系统无法切割上下不同的轮廓。

**4 轴轮廓。**在顶部平面上拾取一个上轮廓，在底部平面上拾取一个下轮廓。选择按弧长配对或**按同步点**，并设置**扭曲公差**。同步点对可以手动输入，也可以用 **Pick sync points in the viewport**（在视口中拾取同步点）采集：先单击上轮廓的一个顶点，再单击下轮廓的一个顶点。**应用**保存这些点对。扇形面可以让一个端点保持不动，而另一个端点走过一段跨度。点对顺序交叉、直纹线重合以及某一端点处无法明确判定的整圈旋转都会被拒绝。分离的开放路径段不会拼接成轮廓；请选择一个面或一条闭合的边链。

当两个轮廓彼此相对扭转时，直的电极丝无法贴合在两者之间的曲面内：它会偏离曲面，偏离量最大为扭曲公差。**避让距离**指定在何处偏离。**仅在曲面扭曲处**（默认）将每个直线段切到尺寸，仅在扭曲处让电极丝避开。**四周均相同**让每一段都按最差一段所需的距离避开。如果某处扭曲所需的偏离量超过公差，则会在其所在位置被拒绝。

**校验公差。**后处理前的检查读取模型的小平面。放样模型的小平面可能高出其真实曲面，最大可达模型面片化时所用的弦公差，因此正确的 4 轴切削可能被读成几微米的过切。请将该公差指定为该切削的**校验公差**：检查随后允许割缝切入小平面该数值的深度，但不能更多，报告会给出它放行的最深读数。0（默认）按小平面原样检查。过切始终会被拒绝，并给出所有高度中的最深读数，以便判断模型公差能否解释该过切。该值必须小于割缝偏移量，且最大为 0.25 mm。

带**锥角**的切削按导入器自身承诺的弦公差 0.005 mm 进行判定。以降低的保真度导入的模型绝不会放宽该公差：粗糙的模型使检查更严格，而不是更宽松。CamCraft 不知道其精度的模型（在 CamCraft 开始记录网格保真度之前保存的项目）会被拒绝，提示文字中会指出该模型的名称；请重新导入该模型，使检查获得已知的精度。

**内拐角。**在**几何**页上，**Sharp inside corners at the wire radius**（按电极丝半径处理尖锐内拐角）默认关闭：割缝无法到达的拐角、槽或颈部会被拒绝。仅当电极丝自身形成的圆角半径可以接受时才将其打开。刀路在尖锐内拐角处保持电极丝半径 + 火花间隙的距离，其注释给出最大未切残料及其位置。例如，0.25 mm 的电极丝配 0.02 mm 的火花间隙会留下 0.145 mm 的圆角半径。该许可接受 60 度或更大的尖角；不接受任意的窄槽或锐角。提示 "even with sharp inside corners stated"（即使已指定尖锐内拐角）的拒绝信息表示残留量超过了该电极丝半径 + 间隙。请将拐角张开到至少 60 度、在模型中将其倒成圆角，或选择使用更细电极丝的条件。

注释还会指出狭窄的缺口：宽度小于（电极丝半径 + 间隙）之和的两倍的浅缺口或槽保持未切，注释会说明这一点并给出该宽度。有修刀走刀时，注释给出最后一次走刀后留下的量，因为没有任何走刀比最后一次更靠近轮廓；它以 "(after the last pass, skim N)"（最后一次走刀之后，修刀 N）结尾，并取代粗加工走刀的注释。

<a id="agie-wire-edm-agievision"></a>

## Agie 线切割（AgieVision）

挂载 **AGIECUT Classic 2S (template)**，并按实际安装的机床对其进行配置。在机床的 **EDM** 设置中，为冷作模具钢（材料 0001）和 Berco Cut 0.25 mm 电极丝添加粗加工条件`AGIE_QN2`。将预览间隙设为 0.005 mm。使用处于 350 × 250 mm XY 跨度内的矩形毛坯，并使用第一个工件原点，该原点不得旋转，且位于毛坯顶面。预览间隙用于在 CamCraft 中放置电极丝。数控系统使用其自身的工艺数据对名义轮廓进行偏置。

生成垂直的**线切割轮廓**，并在**后处理**中选择 **Agie 线切割（AgieVision）**（Agie 线切割）。选择 **One program**（单个程序）和一个新的任务目录。闭合切削时将 **Separation cut length (mm)** 设为 1.0，开放切断时设为 0。该任务打开时的蚀除步数为零。请将其 ISO、SBR 和 SBL 文件保存在一起。在数控系统上复核实际加工质量，并指定匹配的 TECCUT 工艺。切割前，在 FORMALCHECK 和 GRAFICHECK 中检查实际基准、行程和偏置。对于闭合切削，检查每个脱落件的分离和支撑情况。

### QN2 毛坯厚度与偏移量

对于建模的凸模，QN2 接受下列实测毛坯厚度。凹模、直线切断、两凸模组和 DXF 圆弧凸模均要求 20 mm 毛坯。表中尺寸的单位为毫米。

| 毛坯厚度 | 粗加工 | 修刀 1 | 修刀 2 | 修刀 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft 使用所选厚度的实测粗加工偏移量来检查拐角。直面裕度包含电极丝半径，在这些厚度下向上取整到 0.4 mm。尖锐外拐角可能需要更多空间。后处理器会拒绝表以外的厚度。

### 带内拐角的建模凸模

使用一个封闭的竖直实体，其两端为平端面，且位于毛坯的上下平面上。选择完整的凸模，并将**侧**设为 **Punch**。确认**落料已固定**。将完整的 2 mm 穿丝孔置于毛坯内的废料区。与进入面垂直的引导段从该孔算起至少需要 3 mm 的长度，且进入点两侧各至少需要 3 mm 的直面。

如果每个名义角点都在粗加工偏置的可达范围内（误差不超过 0.002 mm），向内的缺口即可通过检查。CamCraft 还会检查每个线段能否容纳其转角连接，以及电极丝扫过的区域是否避开不相邻的面。如果缺口过窄，或凸模没有从某个外侧面进入的无障碍引导路径，CamCraft 会拒绝。

### 凸形贯穿开口

在**几何**上，选择竖直的 20 mm 板中一个凸形贯穿开口的整个上边缘，并将**侧**设为 **Die**。当装夹能固定住落料时，确认**落料已固定**。CamCraft 会对照全高开口检查所选边缘，并拒绝盲孔底面、不完整的边缘或板的外侧边缘。

将整个 2 mm 穿丝孔放在开口内部。引导线必须从开口内部到达一段直侧壁，并避开其他侧壁。CamCraft 使用 0.245 mm 粗加工偏置检查保留的板和角部可达范围。直角无法通过可达范围检查。任务指定了凹模侧，因此数控系统向开口内侧偏置。

### 直线开放切断

在**几何**上，在全高保留实体上选择一条平行于 X 或 Y 的直边，该边须延伸至 20 mm 毛坯的两个相对面。选择 **Left** 或**右**，使割缝位于废料侧，并取消勾选**指定预钻孔**。将**退刀安全距离**设为不超过 3.6 mm。

在**走刀**中，确认 **Both pieces clamped through all passes** 和 **Stock centered in installed XY travel**。后处理器将切削在两端各向空程延伸 4 mm，并在朝废料侧 3 mm 处分别设置进刀点和退刀点。它使用粗加工偏置和电极丝半径检查毛坯角点和行程。装夹记录所选的侧和两个空程端点，分离长度为零。

### 一个任务中的两个凸模

在同一 20 mm 毛坯和装夹上使用两个**线切割轮廓**工序。为每个工序选择一个不同的完整凸模。使用相同的电极丝和 QN2 条件。为每个凸模指定穿丝孔并确认落料已固定。两个切削区域沿 X 或 Y 方向必须留有明确的间隙。每个区域包括凸模、其穿丝孔和引导线、最远的粗加工角点以及电极丝半径。如果两个区域沿任何一个轴都无法分开，CamCraft 会拒绝整个任务。

任务名称最多使用七个大写字母或数字，并以字母开头。任务包含两个 ISO 对象、一个 SBR 和一个 SBL。在数控系统上为每个 work 指定工艺并检查零件脱落顺序。

### DXF 圆形或跑道形凸模

导入 DXF，将其放在毛坯顶面上，并在**几何**中选择一条封闭链，用于落料已固定的竖直 **Punch**。使用 20 mm 毛坯和 QN2。圆形需要半径为 6 至 15 mm，并使用水平或竖直的径向引导线。跑道形需要两个相等的相切半圆和两条平行于 X 或 Y 的直边，每条直边长度至少 6 mm。将孔放在距轮廓至少 3 mm 处，并从一条直边进入跑道形，进刀点两侧各须有至少 3 mm 的直侧壁。

后处理器要求圆心、半径和端点落在五位小数的 ISO 网格上。它检查粗加工切削是否避开图纸的其余部分，并且不超出毛坯。预览使用围绕圆弧的多边形。AgieVision ISO 对象写出名义逆时针`G03`圆弧，圆心用增量值`I`和`J`表示。

### 为一个凸模请求 CCB035

对于使用 Berco Cut 0.25 mm 电极丝在 20 mm 钢材上加工的一个封闭多边形凸模，添加粗加工条件`AGIE_BERCO_RA035`，预览间隙同样为 0.005 mm，并在**走刀**中选择该条件。任务请求 **CCB035**，Ra 0.35 µm、Te 1.50 µm、Tkm 1.00 µm，并启用速度选项。任务打开时放电步数为零。使用此条件时，其他厚度、凹模开口、开放切断、凸模组和 DXF 圆弧凸模均会被拒绝。

在指定工艺之前，检查 TECCUT 是否显示`TYPE:VS`并预选`estbca25nsn060b035020`。按顺序检查五个偏置：0.234、0.189、0.154、0.139 和 0.129 mm。CamCraft 使用第一个偏置进行粗加工安全间隙检查。如果工艺或偏置不一致，请停止。Ra 0.35 µm 是请求的表面粗糙度。

### 为一个 40 mm 凸模请求 Cobra Cut D 0.25 mm

对于使用 Cobra Cut D 0.25 mm 电极丝在 40 mm 钢材上加工的一个封闭多边形凸模，添加粗加工条件`AGIE_COBRA_RA030`（质量 **CCD030**，Ra 0.30 µm，4 次走刀）或`AGIE_COBRA_RA070`（质量 **CCD070**，Ra 0.70 µm，3 次走刀），预览间隙同样为 0.005 mm。piece 和 work 都设置 Cobra 电极丝。按顺序检查偏置：CCD030 为 0.250、0.170、0.145 和 0.135 mm；CCD070 为 0.245、0.165 和 0.140 mm。使用这些条件时，其他厚度、凹模开口、开放切断、凸模组和 DXF 圆弧凸模均会被拒绝。

### Classic Cut 2S 名义几何检查

使用 **Setup → Post → Agie nominal inspection**，从一个封闭的 DXF 开口创建检查装夹。使用 10 mm 参考毛坯（工件 Z 零点位于其顶面）和 0.25 mm 电极丝刀具。指定一个完全位于开口内部的 3 mm 穿丝孔的中心。选择已保存的工序，然后使用 **Export Agie inspection setup**。

AgieVision 导出内容包含名义几何，加工步数为零。用它在数控系统上检查几何。有关 CLI 和 MCP 命令以及数控系统的检查消息，请参阅[检查导出步骤](@/guide/automate/mcp.md#agie-nominal-inspection)。

## 线切割轮廓的拒绝情形

在**应用**或创建时，有关条件的信息：

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap"（线切割轮廓需要在其装夹上安装线切割机床，机床的 EDM 条件给出电极丝直径和火花间隙）；
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)"（线切割轮廓未指定 EDM 条件，请从机床的条件中选择一个）- 在走刀选项卡上选择一个；"it states none - add edm.conditions to the machine file" 表示机床文件未列出任何条件；
- "machine ... states no EDM condition \"...\" (it states ...)"（机床没有该 EDM 条件）- 该 id 不在机床文件中；
- "machine ...: EDM condition \"...\" states no gap"（该 EDM 条件未给出间隙）（或 "no wire_diameter"）- 将缺少的数值添加到该条件中。

在**生成**时，有关几何和预钻孔的信息（每条均以 "wire contour:"（线切割轮廓：）开头）：

- "no profile to cut"（没有可切削的轮廓）；
- 开放轮廓选择了 Die 或 Punch 侧：对于受支持的开放切削，请使用 Left 或 Right。多个封闭轮廓需要分别设置工序和起始点。
- "the profile crosses itself - a wire path cannot cross its own kerf"（轮廓自相交，电极丝刀路不能穿越自身的割缝）；
- 轮廓没有面积，或其颈部、槽或内角窄于割缝所允许的尺寸：请修正轮廓，或使用更细电极丝的条件。
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material"（未指定预钻孔：封闭轮廓从穿丝点开始切削，电极丝无法穿过实体材料）- 勾选**指定预钻孔**并给出 X 和 Y；
- 预钻孔位于刀路上或处于其割缝偏置范围内：将孔移到离轮廓更远处。凹模在落料内部穿丝；凸模在保留零件的外部穿丝。
- "the workpiece's bottom (...) does not stand below its top (...)"（工件底部未低于其顶部）。

指明了位置的消息可以点击，以框显该位置。有关其他消息，请参阅[故障排除](@/guide/reference/troubleshooting.md)。

<a id="sinker-edm"></a>

## 成形电火花加工

电火花成形（die-sink）机床将成形电极沿 Z 轴向下进给到工件中，放电加工出型腔；电极的面被复制到零件上，并大出一个火花间隙。CamCraft 提供两种电火花成形工序：**电火花成形**，即下刀到指定深度（可选在底面处摇动）；以及 **成形侧向放电**，即在同样的下刀之后再做一次横向移动，将一个侧壁向外扩。

**电火花成形机床。** 这两种工序都需要一个装夹，其机床文件声明的类型为`sinker_edm`，并且该文件必须给出 Z 轴（"Z axis: required for a sinker EDM machine"（电火花成形机床必须有 Z 轴））。软件不随附任何电火花成形机床文件。只有安装了此类机床时，功能区的**电火花**组才会显示。在任何其他机床上，该工序都会被拒绝（"a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"（电火花成形放电工序属于电火花成形加工；该装夹的机床是 ...，请先安装电火花成形机床）），并且电火花成形机床不接受铣削、车削、等离子或电极丝加工。

**电极是一种刀具库刀具。** 与电极丝不同，电极是刀具库中类型为**沉入式电极**的刀具。它的面可以是矩形尖角块体，也可以是沿 Z 拉伸的封闭轮廓。MCP 命令`electrode_from_faces`从型腔面派生出电极，包括圆角凹槽、L 形和旋转的矩形。使用`list_features`识别水平底面和每个平面竖直侧壁。提供这些拾取项、`undersize`或机床`condition` id（二者不可同时提供）、刀柄`stub`和`pickup`偏置。可选的`orbit`半径也会缩小电极轮廓。放电检查将该条件的火花间隙应用到派生出的面上。在刀具页面上：

| 刀具字段 | 含义 |
|---|---|
| 电极 X 尺寸 | 放电面沿 X 的尺寸 |
| 电极 Y 尺寸 | 放电面沿 Y 的尺寸 |
| 刃长 | 刀柄以下的电极长度：在刀柄不没入的情况下可放电加工的最大深度 |
| 柄部长度 | 拾取偏置，即从电极顶面向上到拾取点的距离，数控系统从该拾取点测量电极 |

对于实体电极，X 和 Y 是轮廓的范围尺寸。项目和刀具库会保留该轮廓；如果修改尺寸而没有与之匹配的轮廓，修改会被拒绝。刀具预览仍显示为矩形，因此不显示实体的实际截面。

电极不使主轴旋转，因此其 rpm 为 0，并且没有圆角半径。如果刀具数据与此不符，该刀具会被拒绝：

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)"（成形电极不使主轴旋转，其 rpm 必须为零）；
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size"（成形电极的 Y 尺寸在宽度中给出；直径即 X 尺寸）；
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled"（成形电极的端面为尖角，不对圆角半径建模）。

成形放电工序只能装用成形电极，其他类型的工序都不能装用成形电极："No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library"（刀具中没有成形电极，成形放电工序要用它进行切削；请将其添加到刀具库），或 "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode"（所选刀具类型不对，成形放电工序用成形电极进行切削）。

**条件。**与线切割一样，机床文件在 `edm.conditions` 下列出其放电条件。成形放电条件要声明 `gap`（单边火花间隙，大于 0 且最大为 0.5 mm），还可以声明 `undersize`（该条件要求的电极单边缩小量，最大为 1 mm，且不小于间隙）；它绝不声明 `wire_diameter`（"wire_diameter is a wire field; this is a sinker EDM machine"（wire_diameter 是电极丝字段；本机是电火花成形机床））。放电工序只读取间隙：电极尖端停在放电底面上方该间隙值处。

**摇动。**成形放电可以在底面处进行摇动。机床文件在 `edm.orbits` 下说明其数控系统提供哪些摇动模式（每一项包括一个 `kind`，即 `circular`、`vector` 或 `planetary`，以及数控系统自己用于该模式的 `word`），并用 `edm.max_orbit_radius` 说明其允许的最大摇动半径。两者都不做默认假定：未列出任何摇动模式的机床不接受摇动，未声明最大半径的机床同样不接受摇动。

**后处理。**"Sinker EDM (ISO)" 后处理器用于电火花成形机床，并且只有它可用于此类机床：其他任何后处理器都会停止并显示 "... does not serve ..., a sinker EDM machine"（该后处理器不适用于这台电火花成形机床）。它自行写出运动指令字，并从机床文件的 `edm.codes` 中获取所有 EDM 代码：单位指令字（`metric` / `inch`）、`pickup`（`{tool}`）、`reference`（`{offset}`）、`condition`（`{id}`）、`depth`（`{z}`，可选 `{f}`）以及 `end`。如果机床未声明某个代码，后处理会停止，并在消息中指出该代码的名称。它为成形放电写出直线运动，并为成形侧向放电写出与坐标轴对齐的横向进给。横向进给必须保持 Z 恒定且进给率为正值。机床必须提供包含 `{x}`、`{y}`、`{z}` 和 `{f}` 的 `edm.codes.side`。小于程序分辨率的横向移动会被拒绝。机床的 `edm.conditions` 中未列出的条件以及摇动都会被拒绝，并在消息中指出其名称。尚未在真实的 EDM 数控系统上试用过。

**验证。**程序判定在每一个移动中都用按火花间隙外扩后的电极端面对毛坯进行切除。实体电极使用其实际轮廓；矩形电极使用其长方体。毛坯视图目前还不绘制成形电极，并会如实提示："the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn"（毛坯视图尚无成形电极图元，由程序判定（列引擎的长方体图元）来评判放电）。

## 成形放电

<!-- catalog:examples:start -->
**示例案例**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![电极下刀进入型腔再退回的侧视图。](../../../operation-paths.svg#SinkerBurn)

**用途：**沿 Z 向直下，放电加工出与电极端面形状相同的型腔。电极快速移动到放电点上方的接近平面，向下进给到放电深度（其尖端位于放电底面上方一个火花间隙处），可选择在该处摇动以横向扩大型腔，然后快速移动返回上方。当盲孔型腔、肋板或细节超出铣削刀具的可达范围时，选用此工序；一个工序就是在一个点上的一次下刀。

**拾取：**放电点以 X 和 Y 坐标键入；它是电极端面的中心。摇动还有可选的 **Orbit start stated** 和 **Orbit exit stated** 行，用于键入 X 和 Y 坐标。成形侧向放电有 **Side move start stated** 和 **Side move exit stated** 行。这些是键入的点，不是在视口中拾取的点。不带摇动的直线下刀不接受起点或退出点。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 几何 | 放电位置 X / 放电位置 Y | 0 / 0 |
| 几何 | EDM 条件 | （空）- 键入机床的条件 id |
| 高度 | 接近平面 | 草稿的安全距离平面 |
| 高度 | 工件顶面 | 模型顶部 |
| 高度 | 型腔底面基准 | 模型底部 |
| 走刀次数 | 深度自 | 工件顶面（向下计深度）；或型腔底面（向上计离底距离）；或电极尖端（从接近平面向下） |
| 走刀次数 | 深度 | 5 mm |
| 走刀次数 | 旋转视图 | 无（单纯下刀）；或圆形、矢量、行星 |
| 走刀次数 | 摇动半径 | 首次选择摇动模式时为 0.1 mm |
| 走刀次数 | 矢量数（仅矢量模式） | 4，范围 1 到 72 |
| 走刀次数 | 圈数（仅行星模式） | 1，范围 1 到 20 |
| 进给 | 伺服进给 | 50 mm/min |

没有进刀/退刀（Lead in / Lead out）选项卡：电极垂直向下进入。

**深度。**深度从所选的基准量取：从工件顶面向下，从型腔底面基准向上（在基准上方留出离底距离；0 表示正好放电到基准处），或从接近平面向下。无论选择哪一种，放电底面都不得越过型腔底面基准或模型的最低点，并且必须位于工件顶面之下。

**摇动。**圆形摇动在放电底面处沿半径等于摇动半径的圆走一圈；矢量摇动沿给定数量的均匀分布方向逐一向外移动再返回；行星摇动按给定圈数以螺旋线向外展开，然后走一整圆。每种摇动都在退刀前返回中心。摇动模式必须是机床列出的模式，半径必须在机床的最大值以内。

生成的刀具路径的注释给出深度和基准、放电底面和尖端 Z、火花间隙和型腔底面基准，以及摇动的模式、半径和移动次数。

**粗加工和精加工的尺寸确定。****电极走刀**用于选择 Single electrode（单电极）、Rough (undersized)（粗加工，缩小电极）或 Finish (to size)（精加工到尺寸）。粗加工和精加工还要声明 **Finished cavity X/Y**。条件的缩小量决定电极尺寸。尺寸检查计入火花间隙与 XY 摇动半径之和的两倍。粗加工必须保持在成品型腔以内；精加工必须达到成品型腔的尺寸。尖端距底面的间距等于缩小量减去摇动半径。精加工的矢量摇动需要方向数能被四整除，其可达范围才能覆盖全部四个侧壁。放电超出成品尺寸或使精加工尺寸不足的摇动会被拒绝。

**分层和磨损。****层步进**可以将下刀分成多层。**测量磨损**和**测量超出**说明在所放电深度上损耗的长度。这两个值必须同时给出。测量磨损优先于条件的磨损率；两者都没有时，放电不做补偿。刀具路径注释会说明磨损率、层步进、指令到达的最深尖端位置和电极剩余长度。补偿后仍须遵守底面检查和电极长度检查。

## 成形侧向放电

<!-- catalog:examples:start -->
**示例案例**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![电极下刀、向一个侧壁移动再返回的侧视图。](../../../operation-paths.svg#SinkerSideBurn)

**用途：**在下刀之后，将已放电型腔的一个侧壁向外移动少量距离。电极像成形放电那样下刀，然后沿一个轴按给定量横向进给，返回中心，再快速移动向上。当用缩小尺寸的电极对型腔的一侧进行精加工或定尺寸时，选用此工序；如需各侧均匀扩大，请改为对成形放电使用摇动。

Geometry、Heights 和 Feeds（进给）选项卡，以及走刀（Passes）选项卡上的**深度自**和**深度**，均与成形放电相同，默认值也相同。走刀（Passes）选项卡中以下列项代替摇动：

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 走刀次数 | 放电侧壁 | +X 侧壁；或 -X 侧壁、+Y 侧壁、-Y 侧壁 |
| 走刀次数 | 侧壁移动量 | 0.1 mm |
| 走刀次数 | 电极缩小量 | 0.2 mm（单边） |

**余量。**电极每一侧比成品型腔小一个缩小量；火花间隙已占用其中一部分。因此侧壁的移动量最多为缩小量减去条件的间隙。更大的移动会放电蚀入零件，会被拒绝并在消息中指明该移动，绝不会自动替您缩短。预填的数值只是供编辑的草稿，不是适用于您机床的数值。

生成的刀具路径的注释给出移动量及其侧壁、放电 Z 和尖端 Z、缩小量、火花间隙以及剩余余量。

侧向放电还提供**层步进**、**测量磨损**和**测量超出**。仅应用测量得到的轴向磨损；仅凭条件的磨损率不会对侧向放电进行补偿。横向移动和返回在最后一次补偿后的尖端位置进行。侧面磨损不会加长横向移动。

## 成形放电的拒绝信息

在**应用**或创建时，针对侧向放电数值的消息（每条均以 "sinker side burn:" 开头）：

- "a lateral amount of ... moves no wall - state a positive, finite amount"（该横向量不会移动任何侧壁，请给出正的有限值）；
- "an electrode undersize of ... per side is not a finite, non-negative number"（电极单边缩小量不是有限的非负数）；
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side"（该横向移动会放电蚀入零件，它超过了电极单边缩小量）；
- 指定条件后，还包括下文生成时所列的条件和余量拒绝信息。

在**生成**时，有关机床和条件的消息（侧向放电的消息中写作 "Sinker Side Burn"）：

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..."（成形放电须在电火花成形机床上进行放电；该装夹所用的机床是其他类型）；
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)"（该 Sinker Burn 放电工序未指定 EDM 条件——请指定机床 ... 的某个条件，电极位置由其火花间隙确定）——在 Geometry 选项卡上输入条件名称；
- "machine ... states no EDM section, so no condition \"...\""（机床 ... 未声明 EDM 节，因此没有条件“...”）——在机床文件中添加一个含 `conditions` 的 `edm` 节；
- "machine ... states no EDM condition \"...\""（机床 ... 未声明 EDM 条件“...”）——该 id 不在机床文件中；
- "machine ...: EDM condition \"...\" states no gap"（机床 ...：EDM 条件“...”未声明间隙）——为该条件添加间隙。

关于摇动（仅限 Sinker Burn 放电工序）：

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers"（机床 ... 在 edm.orbits 下未列出 ... 摇动方式——请不带摇动进行放电，或选择机床提供的摇动形状）；
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it"（机床 ... 未声明最大摇动半径（edm.max_orbit_radius）——无法据此检查 ... 摇动）；
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..."（... 摇动半径 ... 超过机床 ... 的最大摇动半径 ...）；
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius"（半径为 ... 的 ... 摇动不产生任何移动——请给出正的半径）。

关于深度和电极的放电提示（每条都以 "sinker burn:" 开头）：

- "a depth of ... from the ... burns nothing - state a positive depth"（自 ... 起 ... 的深度不会产生任何放电蚀除——请给出正的深度）；
- "the servo feed ... must be positive"（伺服进给 ... 必须为正值）；
- "the cavity floor datum (...) stands above the work top (...)"（型腔底面基准（...）高于工件顶面（...））；
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..."（自 ... 起 ... 的深度达到 Z ...，超过了位于 Z ... 的型腔底面基准）——减小放电深度；如果型腔确实更深，则下移基准；
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..."（自 ... 起 ... 的深度达到 Z ...，超过了模型位于 Z ... 的底面）；
- "the burn floor Z ... does not enter the work (its top is Z ...)"（放电底面 Z ... 未进入工件（工件顶面为 Z ...））；
- "the approach plane Z ... must stand above the work top Z ..."（接近平面 Z ... 必须高于工件顶面 Z ...）——在 Heights 选项卡上抬高接近平面；
- 火花间隙与放电深度一样大：请加大放电深度，或选择较小的间隙，使电极进入工件。
- 放电深度大于电极长度：请使用更长的电极，或减小放电深度，使刀柄保持在工件上方。

关于侧向放电的余量（每条都以 "sinker side burn:" 开头）：

- 间隙大于电极缩小量：请选择间隙与该缩小量相适应的条件。
- 移动量大于缩小量减去间隙：请减小侧壁的移动量，或使用缩小量更大的电极。
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)"（Sinker Side Burn 侧向放电沿单一轴移动——它不支持摇动（如需摇动，请使用 Sinker Burn））。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
