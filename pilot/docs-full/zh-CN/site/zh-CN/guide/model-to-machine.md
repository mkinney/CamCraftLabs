+++
title = "从模型到机床"
description = "零件如何从 3D 模型走到运动的机床：CAD、CAM、后处理器、数控系统和机床，以及机床文件（.mch）和后处理器（.cps）处于哪个位置。"
weight = 0
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页回答新用户最先提出的问题。什么是后处理器？它与机床文件有何不同？哪个后处理器适合我的数控系统？应从 CAD 程序带来哪种文件？3D 打印处于什么位置？每个小节都链接到包含详细内容的页面。

<a id="the-five-steps"></a>

## 五个步骤

一个零件要经过五个步骤。每个步骤向下一步交付一样东西。

| 步骤 | 作用 | 示例 | 交付内容 |
|---|---|---|---|
| 1. **CAD** | 绘制形状。它对刀具和机床一无所知。 | SolidCraft、Fusion、SolidWorks、Onshape、FreeCAD | STEP、`.sc`、DXF（2D） |
| 2. **CAM** | 设置毛坯、装夹、刀具和工序。生成刀具轨迹，然后检查其是否存在过切和碰撞。 | CamCraft | CL 数据（在项目内部），保存为 `.cc` |
| 3. **后处理** | 将中性刀具轨迹转换为某一种数控系统的 G 代码方言：代码字、数字格式、程序头、刀具更换、冷却液。 | CamCraft 随附的 `.cps` 后处理器 | G 代码（`.nc` 及其他扩展名） |
| 4. **数控系统** | 逐行读取 G 代码并驱动电机。每个品牌都有自己的方言，并拒绝它不认识的内容。 | PathPilot、Mach3 和 Mach4、LinuxCNC、grblHAL、Fanuc、Haas、Heidenhain、Siemens、Sodick | 运行中的程序，连同操作员设定的偏置 |
| 5. **机床** | 各运动轴、主轴或电极丝、刀具交换装置、回转工作台。其尺寸和限制决定了能做什么。 | Tormach、Sienci AltMill、Haas | 切屑（或电火花） |

CamCraft 涵盖步骤 2 和 3。CAD 程序涵盖步骤 1。步骤 4 和 5 属于车间：数控系统随机床一起提供。

后处理器只是一个翻译器，仅此而已。如果刀具轨迹有错，后处理器会忠实地写出错误的代码。因此 CamCraft 会在后处理之前检查程序。参见[后处理](@/guide/check-and-post/posting.md)和[后处理与机床特性](@/guide/fundamentals/post-and-machine.md)。

## 对话式编程：机床上的捷径

**对话式编程**跳过步骤 1 到 3。操作员在数控系统上为一项简单任务填写表单（铣平一块料的端面、铣一个矩形凹槽、在螺栓圆上钻孔、切削螺纹），由数控系统自己编写 G 代码。没有 CAD 模型，没有 CAM，也没有后处理器。

- **适用于：**快速的单件加工和简单形状。在机床上操作很快，而且不需要计算机。
- **以下情况应改用 CAD 和 CAM：**真正的 3D 形状、多道工序、重复生产的零件，以及任何希望在切削前进行仿真并检查过切的工作。

对话式数控系统的例子有 PathPilot conversational（Tormach）、Hurco WinMax、Mazak Mazatrol、Haas VPS，以及 Sodick 电极丝线切割数控系统的对话式部分。很多车间两者并用：快活用对话式，其余用 CAM。CamCraft 不能取代对话式数控系统。

## CNC 机床的种类

这五个步骤对每种机床都相同。不同的是机床去除材料的方式，因而所需的工序、机床文件和后处理器也不同。[机床类型](@/guide/check-and-post/machines.md)列出了每种机床允许的内容。

| 类型 | 去除材料的方式 | 机床示例 | 在 CamCraft 中 |
|---|---|---|---|
| 铣床（3 轴） | 旋转的铣刀，零件固定 | Tormach 770MX 和 1100MX、Haas VF-2、Makera Carvera、LinuxCNC 铣床 | 支持 |
| 带第 4 轴或第 5 轴的铣床 | 铣刀加回转工作台或摆头 | 配 microARC 4 的 Tormach | 支持：3+1、4 轴和 5 轴（参见[多轴](@/guide/multi-axis/_index.md)） |
| 雕刻机 | 在大型平面工作台上方运动的高速主轴 | Sienci AltMill、Tormach 24R | 支持 |
| 车床 | 刀具固定，零件旋转 | Tormach 8L、15L、15LX | 支持：车削（参见[车削](@/guide/operations/operations-turning.md)） |
| 等离子 | 贯穿钣金的电弧 | Tormach 1300PL | 支持（参见[等离子](@/guide/operations/operations-plasma.md)） |
| 水刀 | 高压水与磨料射流 | 自行编写的水刀机床文件 | 水刀轮廓工序和 `waterjet-iso.cps` 后处理器。不随附任何水刀机床文件。参见[水刀](@/guide/operations/operations-waterjet.md)。 |
| 线切割 | 细电极丝产生的电火花，零件浸在水中 | Sodick ALC400G、Sodick AQ600L（LN2W）、Agie Classic Cut 2S | 支持：电极丝轮廓切割。电极丝线切割后处理器列在[后处理](@/guide/check-and-post/posting.md#post-processors)下。参见[电火花加工](@/guide/operations/operations-edm.md)。 |
| 成形电火花加工 | 成形电极产生的电火花 | 任何使用 ISO 风格代码字的成形电火花机床 | 通用的 `sinker-edm.mch` 模板和 `sinker-iso.cps` 后处理器。其中的电火花加工代码需自行填写。 |

## 3D 打印是另一条路线

如果要**打印**零件而不是切削它，流程是 **CAD，然后 STL（或 3MF），然后切片软件，最后打印机**。切片软件将模型切分成层，并写出打印机的 G 代码。这**不在 CamCraft 的范围内**。CamCraft 生成用于切削的刀具轨迹，而不是用于打印的层。

- **开源切片软件：**PrusaSlicer、OrcaSlicer、UltiMaker Cura、Bambu Studio、SuperSlicer。
- **商业切片软件：**Simplify3D。树脂打印机可用：Lychee Slicer 和 Chitubox。

大多数打印机厂商会推荐其中一款。请使用带有你的打印机配置文件的那一款。

<a id="design-files-native-and-neutral"></a>

## 设计文件：原生与中性

每个 CAD 程序都保存自己的**原生**文件。它包含完整的特征历史（仍可编辑的草图、拉伸和圆角）。STEP 之类的**中性**文件只包含最终形状，因此任何程序都能读取。

| 文件 | 来源 | 类型 | 能否在 CamCraft 中打开？ |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | 原生 | 能，直接打开 |
| `.step`, `.stp` | 任何 CAD 程序（导出） | 中性，仅含形状 | 能，直接打开 |
| `.f3d` | Fusion | 原生 | 不能。CamCraft 会拒绝它，并在提示中指出其名称。请导出 STEP，或用 Dutchman 转换。 |
| `.sldprt`, `.sldasm` | SolidWorks | 原生 | 不能。请导出 STEP，或用 Dutchman 转换。 |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor、CATIA、NX、Creo | 原生 | 不能。请导出 STEP，或用 Dutchman 转换。 |
| `.stl`, `.obj` | 3D 打印、扫描 | 仅含三角形 | 能，但没有真正的曲线或面。参见[首次运行](@/guide/getting-started/first-run.md)。 |
| `.dxf` | 2D 工程图 | 2D 轮廓 | 能，作为毛坯上的轮廓打开。参见[放置 DXF 轮廓](@/guide/set-up/setups.md#place-a-dxf-profile)。 |
| `.svg` | Inkscape、Illustrator、徽标、标牌 | 2D 矢量图形 | 可以，作为毛坯上的轮廓导入，通过 MCP 和脚本的 `import_svg` 命令完成。桌面窗口目前还没有 SVG 菜单项。 |

要使用别人的 CAD 程序中的设计，有两条途径：

- **导出 STEP。**只保留形状，但在任何地方都能用。
- **用 Dutchman 转换。**在 SolidCraft 中保留可编辑的历史记录。

**Dutchman** 是一个独立的转换器，用于将原生 CAD 文件转换为 SolidCraft 设计。它读取多种 CAD 程序的原生文件，并写出 SolidCraft 设计（`.sc`）。能对应的特征保持可编辑，无法对应的则保留最终形状。然后由 SolidCraft 编辑设计，由 CamCraft 加工零件。Dutchman 尚处于早期开发阶段：请检查转换结果，确认哪些内容已转换过来。它不是 CamCraft 的一部分。

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## 各环节由谁完成

| 套件 | CAD | CAM | 后处理 | 数控系统 | 机床 | 说明 |
|---|---|---|---|---|---|---|
| SolidCraft 和 CamCraft | 支持 | 支持 | 支持 | | | 两个应用。CamCraft 可直接打开 `.sc` 和 STEP，并自带后处理器。 |
| Fusion | 支持 | 支持 | 支持 | | | 一个应用涵盖设计、CAM 和后处理器。 |
| SolidWorks 加 CAM 插件 | 支持 | 支持 | 支持 | | | CAD 由 SolidWorks 提供。CAM 和后处理器由插件提供。 |
| Tormach 和 PathPilot | | | | 支持 | 支持 | 数控系统由机床制造商随机提供。PathPilot 基于 LinuxCNC。 |
| Mach3 或 Mach4 | | | | 支持 | | 一种运行在 PC 上的控制器程序，用于许多业余级和改造机床。需要运动控制卡。 |

<a id="machine-file-and-post-what-each-one-answers"></a>

## 机床文件与后处理器：各自回答什么问题

两种文件都描述机床一侧，但面向的读者不同。**机床文件**给 CamCraft 用。**后处理器**是为数控系统服务的。

**机床文件（`.mch`）：“这台机床在物理上能做什么？”**

- 各轴的行程和限制（X、Y、Z，回转轴 A 和 B，电极丝 U 和 V 轴）。
- 运动学：回转轴位于何处，朝哪个方向旋转。
- 主轴转速范围和功率，以及进给限制。
- 换刀装置的刀具容量。
- 对于线切割：其 EDM 代码和电极丝数据。
- CamCraft 为它提供哪个后处理器（如果文件中有指定）。

CamCraft 用它进行规划和检查。超出机床可达范围的刀具路径会被拒绝。**显示工作范围** 在视图中以轮廓线绘出机床行程。示例见 `assets/machines/tormach-770mx-microarc4.mch`。参见[机床类型](@/guide/check-and-post/machines.md)。

**后处理器（`.cps`）：“这个数控系统要求程序怎么写？”**

- G、M 和 T 指令字，以及数控系统接受其中哪些。
- 数字格式（小数点、位数、英寸或 mm）。
- 程序头、刀具更换、冷却液和程序结束。
- 圆弧（I/J 或 R）、固定循环和工件坐标系。
- 方言细节，例如 Heidenhain Klartext 与 DIN/ISO 的区别。

示例见 `assets/posts/tormach.cps`。参见[后处理](@/guide/check-and-post/posting.md#post-processors)。

一个后处理器可以服务多台机床。例如，多个机床文件共用 Tormach PathPilot 后处理器。一台机床需要与其数控系统所用语言相符的后处理器。仅有机床文件，并不表示存在配套的后处理器。

## 刀具：后处理器需要的第三项内容

除零件和机床外，CAM 还需要**刀具**数据：直径、刃数、圆角半径、长度和刀柄。数控系统有自己的**刀具表**：刀位号，以及它测得的长度和直径。刀具**号**将两者联系起来。后处理器写出 `T5 M6`，数控系统便查找 5 号刀具。

| 在 CamCraft 中 | 导入和导出 |
|---|---|
| 内置的常用刀具**目录**，可从中选取 | `.camtools`：CamCraft 自有的库格式，含刀柄 |
| 自己的**库**：保存刀具，并在多个项目中重复使用 | `.csv`：Tormach PathPilot 刀具表 |
| **刀柄**：从刀柄库中选取，或绘制刀柄轮廓 | `.TCM`：Hurco WinMax 刀具库 |
| 自行设定的**刀号**，与机床的刀位对应 | |

导入控制器的刀具表时，刀号会一并导入，因此后处理输出的程序能调用正确的刀具。步骤、导入模式和限制见[刀具和刀具库](@/guide/set-up/tools.md)。

## CamCraft 的输入与输出

| | 导入 | 导出 |
|---|---|---|
| **零件模型** | STEP、`.sc`、STL、OBJ | 保留在项目中 |
| **轮廓** | DXF、SVG | 保留在项目中 |
| **刀具** | `.camtools`、PathPilot `.csv`、Hurco `.TCM`、刀具刀体模型 | `.camtools`、PathPilot `.csv`、Hurco `.TCM` |
| **机床** | `.mch` 机床文件 | 在项目中编辑和保存 |
| **夹具** | 虎钳和夹具模型。参见[装夹](@/guide/set-up/workholding.md)。 | |
| **程序** | | 经所选后处理器输出的 G 代码，以及工艺卡 |
| **项目** | `.cc`（旧版文件：`.camproj`） | `.cc`（以上全部内容在一个文件中；`.camproj` 文件仍可打开） |

## 机床与后处理器配对

这些机床文件和后处理器随 CamCraft 一起提供。机床文件只是起点：请对照实际机床核对其行程、刀具和安全间隙。完整列表见[后处理](@/guide/check-and-post/posting.md#post-processors)。

| 机床 | 数控系统 | 机床文件 | 后处理 | 状态 |
|---|---|---|---|---|
| Tormach 770MX 配 microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | 随附 |
| Tormach 1300PL 等离子 | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | 随附 |
| Sienci AltMill 2x4、4x4 和 4x8 | grblHAL | `sienci-altmill-4x4.mch` 以及另外两种规格的文件 | `grblhal.cps` | 随附 |
| Haas 铣床 | Haas | `haas-vf2.mch` 等 | `haas.cps` | 随附 |
| 配 Heidenhain 数控系统的铣床 | Heidenhain TNC（DIN/ISO） | 无专用文件 | `heidenhain.cps` | 随附 |
| Fehlmann Picomax 55 | iTNC 530（Klartext） | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | 随附 |
| LinuxCNC 铣床 | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | 随附 |
| Mach3 铣床 | Mach3 | Mach3 时期的模板：`tormach-pcnc770.mch`、`tormach-pcnc770-s3.mch`、`tormach-pcnc1100-s1.mch`、`tormach-pcnc1100-s2.mch`、`tormach-pcnc1100-s3.mch` | `mach3.cps` | 随附。请手动选择后处理器，并核对实际安装的数控系统。 |
| Mach4 铣床 | Mach4 | 无专用文件 | `mach4.cps` | 随附 |
| Sodick ALC400G 线切割机 | **未确认。**该后处理器是针对 Mark 21 / EX21 编写的。 | `sodick-alc400g.mch` | `sodick-wire.cps` | 随附。请手动选择后处理器。尚未确认 ALC400G 的数控系统与 Mark 21 后处理器相匹配。 |
| Sodick LN2W 线切割机（AQ400L、AQ600L） | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | 随附。仅支持毫米。切削前，请将示例工艺参数值（条件、导丝嘴高度）替换为所用数控系统的值。 |
| Brother HS-70A 线切割机 | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | 初稿，尚未在数控系统上验证。请输入各轴行程，并替换示例条件。首次切削前请阅读 `docs/user-guide/brother-hs70a-first-test.md`。 |

## 应选哪个后处理器？

1. **确认数控系统。**在数控系统的开机画面或铭牌上查看品牌和型号：例如 Siemens 840D sl、Fanuc 0i-MF、PathPilot、Mach4、grblHAL 或 Sodick LN2W。仅凭机床品牌是不够的：同一型号的雕刻机出厂时可能配有不同的数控系统。
2. **使用完全匹配的项。**如果 CamCraft 有该数控系统的后处理器，就用它。如有配套的机床文件，也一并使用。
3. **否则选最接近的方言。**多数 Fanuc 风格的铣床可读取 Fanuc 后处理器的输出。LinuxCNC 和 PathPilot 是近亲。Siemens 和 Heidenhain 有各自的后处理器。
4. **先空切。**首次试用某个后处理器时，先进行空切削（主轴停转，Z 轴抬高）。记下数控系统拒绝或发出警告的每一行。
5. **仍然没有合适的？**请在 [CamCraft Discord](https://discord.gg/bBWjkAgX5) 上提问，或提交 issue。提供数控系统型号及其提示信息。说明数控系统要求什么。不要发送由其他 CAM 软件生成的程序。

<a id="at-the-machine"></a>

## 在机床上

程序已经写好。在切削金属之前，还要在数控系统上完成三件事。

1. **装载程序。**使用 U 盘、网络共享或 DNC。有些机床使用 SD 卡。PathPilot、Mach4 和 LinuxCNC 可直接打开文件。工业数控系统可能要求程序号或指定的文件名。
2. **设置工件坐标系和刀具长度。**
   - **工件坐标系**（`G54` 等）指明零件零点的位置。用寻边器或测头找正该点。
   - **刀具长度**通过对刀触碰或用对刀仪测量，并按各刀号存入数控系统的刀具表。
   - CamCraft 工艺卡写明程序要求使用哪个零点和哪些刀具。参见[工艺卡](@/guide/set-up/setups.md#setup-sheets)。
3. **验证程序。**在零件上方进行一次**空切削**（即空运行）。然后以**单程序段**方式运行，开始的几个动作调低**进给倍率**，手放在进给保持键附近。在让程序连续运行之前，检查第一次下刀和每一次刀具更换。参见[试运行验证](@/guide/fundamentals/proving-out.md)。

## 如何帮助 CamCraft 支持您的机床

大多数新机床和后处理器的支持，来自用户告诉我们其数控系统的实际行为。真实机床上的检查结果是我们能得到的最好证据。

**欢迎提供：**

- **机床和数控系统：**品牌、型号、数控系统型号和软件版本，可在开机画面或铭牌上查到。
- **制造商手册：**机床或数控系统制造商的编程手册或操作手册，以及 G、M 和 T 代码表，以 PDF 或链接形式提供。
- **数控系统接受什么**，用您自己的话描述。例如：“遇到 G21 报警”“螺纹切削前要求 Z0”“圆弧要用 R，不能用 I/J”。
- **准确的报警信息**，以及引发每条报警的那一行。
- 我们发给您的 CamCraft 程序的**空切削和空运行结果**。
- **机床的各项数值：**行程、主轴转速范围、换刀装置的刀具容量、回转轴布局、导丝嘴高度。

**请不要提供：**

- 由其他 CAM 软件生成的程序。
- 其他 CAM 产品的后处理器文件。
- 其他 CAM 软件的截图或文档。
- 任何受保密协议（NDA）约束的内容，或您无权转交的文件。

CamCraft 采用净室方式开发。它可以从机床制造商的文档和机床的实际表现中学习。它绝不从其他 CAM 产品的代码或输出中学习。

请发送到 [CamCraft Discord](https://discord.gg/bBWjkAgX5)，或在 [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues) 上提交 issue。

## 常听到的术语

这些术语也收录在[术语表](@/guide/reference/glossary.md)中。

| 术语 | 含义 |
|---|---|
| **STEP**（`.step`、`.stp`） | 多数 CAD 和 CAM 程序都能读取的中性 3D 模型格式。 |
| **原生文件**（`.f3d`、`.sldprt`） | CAD 程序自有的文件，带有可编辑的特征历史。 |
| **Dutchman** | 将原生 CAD 文件转换为 SolidCraft 设计的转换器。 |
| **`.sc`** | SolidCraft 设计文件。CamCraft 可直接打开。 |
| **CL 数据** | 刀位数据（Cutter location）：CAM 在任何后处理之前生成的中性刀具位置列表。 |
| **G 代码** | 数控系统运行的文本程序，每行一个运动或指令。 |
| **方言** | 某一数控系统特有的 G 代码写法。两个数控系统对同一个指令字的理解可能不同。 |
| **工件坐标系**（`G54` 等） | 零件零点在工作台上的位置，由操作员在机床上设定。 |
| **刀具偏置**（`H`、`D`） | 刀具的实测长度和半径，按其刀具号存储在数控系统中。 |
| **刀位号或刀具号** | 程序调用的 `T` 编号。它必须与机床上该位置装入的刀具一致。 |
| **单程序段** | 数控系统执行一行，然后等待。这是逐步执行新程序的安全方法。 |
| **空运行或空切削** | 在不切削的情况下运行程序，以便安全地发现报警和错误移动。 |

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
