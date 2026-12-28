+++
title = "后处理"
description = "生成 NC 程序，以及事先检查的内容。"
weight = 2
aliases = ["guide/posting/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/posting.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/posting.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

后处理将文档中的工序转换为适用于一种机床控制器的 NC 程序。单击 {{ <icon name="act-post" /> }} **后处理**（Ctrl+P，macOS 上为 Cmd+P），选择程序的保存位置，CamCraft 会检查程序、写入程序，并在 G 代码查看器中打开。

<a id="post-processors"></a>

## 后处理器

后处理器在 **后处理** 页面上选择：每个装夹可以选择自己的后处理器，未选择的装夹使用文档的后处理器。请按机床类型和数控系统选择后处理器。下列脚本位于 `assets/posts/`；机床文件名位于 `assets/machines/`。机床模板只是起点，并不能证明已安装的数控系统或机床配置。使用前请检查其行程、刀具和安全距离。

| 后处理选项 | 脚本 | 数控系统 | 随附的机床文件 |
|---|---|---|---|
| Fanuc | `fanuc.cps` | Fanuc 铣削 | 无特定数控系统专用的文件；通用模板 `vmc.mch` 和 `3axis-vmc.mch` |
| Haas | `haas.cps` | Haas 铣削 | `haas-vf2.mch`, `haas-vf2-hrt210.mch`, `haas-vf2ss.mch`, `haas-vf2ssyt.mch`, `haas-mini-mill.mch`, `haas-dt1.mch`, `haas-dm1.mch`, `haas-vf7-classic.mch` |
| Siemens 840D | `sinumerik.cps` | Siemens Sinumerik 840D | 无专用文件 |
| Siemens 810M | `sinumerik-810m.cps` | Siemens Sinumerik 810M / WinNC 810M | `emco-vmc-200.mch`（EMCO VMC-200） |
| Heidenhain | `heidenhain.cps` | Heidenhain TNC DIN/ISO | 无专用文件 |
| Mazak | `mazak.cps` | Mazak ISO 铣削 | 无专用文件 |
| Tormach PathPilot | `tormach.cps` | PathPilot 铣削 | `tormach-770mx.mch`, `tormach-770mx-ml.mch`, `tormach-770mx-microarc4.mch`, `tormach-770mx-microarc4-right.mch`, `tormach-770m.mch`, `tormach-770m-plus.mch`, `tormach-1100mx.mch`, `tormach-1100m.mch`, `tormach-1100m-plus.mch`, `tormach-1500mx.mch`, `tormach-pcnc440.mch`, `tormach-24r.mch`, `tormach-xstech.mch`, `tormach-xstech-pro.mch` |
| grblHAL | `grblhal.cps` | grblHAL | `grblhal-3axis.mch`, `grblhal-4axis.mch`, `sienci-altmill-2x4.mch`, `sienci-altmill-4x4.mch`, `sienci-altmill-4x8.mch` |
| TinyG | `tinyg.cps` | Synthetos TinyG | `tinyg-3axis.mch` |
| LinuxCNC | `linuxcnc.cps` | LinuxCNC RS274NGC | `linuxcnc-3axis.mch`, `linuxcnc-4axis.mch` |
| Grbl 1.1 | `grbl.cps` | Grbl 1.1 | `grbl-3axis.mch`、`grbl-4axis.mch`（需要带 A 轴的 Grbl 构建版本；未在机床上验证） |
| FluidNC | `fluidnc.cps` | FluidNC；未在机床上验证 | `fluidnc-3040.mch`（典型的 3040 雕刻机数值；请针对所用机床进行确认）、`fluidnc-4axis.mch`（一个 A 轴；需自行填写的示例） |
| Grbl 1.1 Laser | `grbl-laser.cps` | Grbl 1.1 激光模式；未在数控系统上验证 | `grbl-laser.mch` |
| Doosan DNM | `doosan-dnm.cps` | Doosan DNM 上的 Fanuc 0i/31i-M | `doosan-dnm-3axis.mch`, `doosan-dnm.mch` |
| Makera Carvera | `carvera.cps` | Makera Carvera | `makera-carvera.mch`, `makera-carvera-air.mch`, `makera-z1.mch`, `makera-z1-pro.mch` |
| Mach4 | `mach4.cps` | Mach4 铣床版 | 无专用文件 |
| RichAuto DSP A11 | `richauto.cps` | RichAuto DSP A11 雕刻机 | 无专用文件 |
| Mach3 | `mach3.cps` | Mach3 铣床版 | Mach3 时期的模板：`tormach-pcnc770.mch`、`tormach-pcnc770-s3.mch`、`tormach-pcnc1100-s1.mch`、`tormach-pcnc1100-s2.mch`、`tormach-pcnc1100-s3.mch`；请手动选择后处理器，并检查已安装的数控系统 |
| Centroid CNC12 铣床版 | `centroid-mill.cps` | Centroid CNC12 / Acorn 3 轴铣床（状态：草拟；未在机床上验证） | 无专用文件；通用模板 `3axis-vmc.mch` |
| Heidenhain Klartext | `heidenhain-klartext.cps` | iTNC 530：方言表所收录的每个 NC 软件版本，从 340422 起（Picomax 使用 340490-03）；以及手动更换刀具的机床上的 TNC 640（NC 34059x）；未知版本会被拒绝 | `fehlmann-picomax55.mch` |
| Fanuc Lathe | `fanuc-lathe.cps` | Fanuc 车削 | 无特定数控系统专用的文件；通用模板 `lathe.mch` |
| Haas Lathe | `haas-lathe.cps` | Haas 车削（`classic` 和 `ngc` 两个变体；草拟，必须进行空切削） | 无特定数控系统专用的文件；通用模板 `lathe.mch` |
| Tormach PathPilot Lathe | `tormach-lathe.cps` | PathPilot 车削 | `tormach-8l.mch`, `tormach-15l-slant-pro.mch`, `tormach-15lx-slant-pro.mch` |
| Siemens Sinumerik Lathe | `sinumerik-lathe.cps` | Siemens Sinumerik 808D 和 801T 车削，Siemens 模式（草拟；未在机床上验证） | 无专用文件；通用模板 `lathe.mch` |
| Centroid CNC12 Lathe | `centroid-lathe.cps` | Centroid CNC12 / Acorn 2 轴车削（状态：草拟；未在机床上验证） | 无专用文件；通用模板 `lathe.mch` |
| Doosan Puma Lathe | `doosan-puma-lathe.cps` | Doosan / DN Solutions Puma 车削（FANUC A 系统，2 轴 X/Z 单刀塔，主主轴）；草拟 | 无专用文件；后处理前请声明所有必需的机床属性 |
| Tormach PathPilot Plasma | `tormach-plasma.cps` | PathPilot 等离子切割 | `tormach-1300pl.mch` |
| 通用 ISO 线切割 | `wire-iso.cps` | 通用 RS-274 运动指令；EDM 指令字取自机床代码 | 无特定数控系统的配对；请填写线切割机床的 EDM 代码模板 |
| Sodick 线切割（Mark 21） | `sodick-wire.cps` | Sodick Mark 21 / EX21，电极丝垂直的 2 轴加工 | `sodick-alc400g.mch`；请手动选择后处理器，并替换示例工艺参数值 |
| Sodick 线切割（LN2W） | `sodick-ln2w.cps` | Sodick LN2W（AQ400L / AQ600L），电极丝垂直的 2 轴加工；仅支持毫米 | `sodick-aq600l.mch`（其默认后处理器）；请替换示例工艺参数值 |
| Agie 线切割（AgieVision） | `agie-native.cps` | 用于 AGIECUT Classic 2S 的 AgieVision ISO、SBR 和 SBL 任务文件 | `agiecut-classic-2s.mch` 模板；请手动选择后处理器 |
| G-EDM 线切割 | `g-edm.cps` | G-EDM G-RBLv3，2 轴线切割 | 无专用文件 |
| Brother HS 线切割 | `brother-hs-wire.cps` | Brother HS 系列（针对 HS-70A 编写），电极丝垂直的 2 轴加工；未在数控系统上验证 | `brother-hs70a.mch`（其默认后处理器）；请输入各轴行程，并替换示例条件 |
| 电火花成形加工（ISO） | `sinker-iso.cps` | 通用 ISO 风格电火花成形机；EDM 指令字取自机床代码 | `sinker-edm.mch` 模板；请填写其 EDM 代码模板 |
| 从文件加载 | `waterjet-iso.cps` | 通用 ISO 磨料水射流 | 无专用文件；不是内置选择器中的条目，并且 CamCraft 拒绝水射流后处理 |

通用的 `tilthead.mch` 和 `millturn.mch` 模板未指定特定数控系统的后处理器。`ooznest-workbee-1000x1500.mch` 文件描述的是一台 Estlcam 机床，但 CamCraft 不提供 Estlcam 后处理器。仅有机床文件并不能证明存在兼容的后处理器。

后处理器是一个 `.cps` 脚本，因此可以用 **Load post (.cps)** 加载自己的后处理器。

**Agie 线切割任务：**选择 **One program**，并写入一个新的任务目录。该任务包含名义 ISO 几何、资源清单，以及放电加工步数为零的设置脚本。关于支持的切削、分离设置以及需在数控系统上进行的检查，请参阅 [Agie 线切割（AgieVision）](@/guide/operations/operations-edm.md#agie-wire-edm-agievision)。

要编写或调试脚本，请参阅[后处理器 API](@/guide/reference/post-processors.md)。

后处理对话框会在本文档上次后处理的位置打开，或者在已保存项目的旁边打开，并使用项目名称和 `.nc` 扩展名。它是一个窗口，带有标题栏、关闭按钮，以及包含 **Post…**、**取消** 和 **应用** 的页脚。当后处理无法运行时，原因显示在该页脚左侧。Enter 键归文本框使用，绝不会触发 **Post…** 或 **应用**；Esc 键和关闭按钮的作用等同于 **取消**。

如果在对话框打开时编辑了后置处理脚本，并且其设置发生了变化，则下一次按 **Post…** 或 **应用** 时不写出任何内容。对话框会重新加载设置，并指出发生变化的设置。您在对话框中所做的选择保持不变。请检查这些值，然后再按一次。

后处理在后台运行检查：视图底部的卡片显示文件名、时间、**Cancel post**、当前进行的步骤（例如 "checking stock, operation 3 of 12"，即正在检查毛坯和各道工序）以及进度条。在所有检查通过之前，不会写入任何内容。**Cancel post** 会停止处理且不写入任何内容，先前后处理生成的文件会保留。如果在后处理运行期间更改了文档，则不会写入任何内容：请再次按 **Post…**。第二次后处理会停止第一次，并等待它结束。

后处理对话框右上角的范围标签显示所选后处理器的名称，并在适用时显示其装夹。将鼠标**悬停**在该标签上，可查看内置后处理脚本的完整路径。自定义后处理器的文件路径已直接显示在标签中。当两个脚本名称相似时，请核对此路径。

### 控制器详细说明

- **Centroid CNC12 / Acorn（铣床和车床）：**`centroid-mill.cps` 和 `centroid-lathe.cps` 均处于**草拟**状态。拥有 Centroid CNC12 或 Acorn 机床的用户需在毛坯上方进行一次空切削，并提交机床支持报告。只有在收到该报告之后，状态才会改为**受支持**。
- **Tormach 铣削：**使用同一把已装刀具的连续区段会跳过重复的 G30/M6。刀具补偿和安全距离仍然适用。单独的程序在开始时没有已知的已装刀具。
- **Tormach 车床：**G30 之后，按一次一个轴的方式接近第一个点。G30 之前，刀具先沿 X、再沿 Z 离开毛坯。缺少毛坯或安全距离信息时会被拒绝。运行程序前，请设置并检查数控系统中存储的 G30 位置。
- **Haas 车床（classic 和 NGC）：**同一个后处理器（`haas-lathe.cps`）同时适用于经典 Haas 车床数控系统（`control: "classic"`）和 Next Generation Control（`control: "ngc"`）。每个区段写入一行安全起始行（`G00 G18 G20/G21 G40 G80 G99`，NGC 上另加 `G172`）。每个长度、进给、圆弧和暂停指令字都带小数点；`G76 A`、`G76 P` 和螺纹起始角 `Q` 保持为整数。每个程序段最多出现一个 M 代码，`M89` 在任何刀塔分度之前关闭高压冷却液。动力刀具、C 轴、Y 轴和副主轴加工会被拒绝。

  | 数控系统变体 | 后处理脚本 | 状态 | 备注 |
  |---|---|---|---|
  | Haas Lathe Classic | `haas-lathe.cps` (`control: "classic"`) | 草拟 | 无 `G172`；`G154 P1`-`P99` 需要软件 v5.02+ 选项；拒绝单程序段整圆圆弧 |
  | Haas Lathe NGC | `haas-lathe.cps` (`control: "ngc"`) | 草拟 | 在每个安全起始行中写入 `G172`；启用 `G54`-`G59` 和 `G154 P1`-`P99` |

  拥有该机床的用户必须进行一次空切削，并通过 **Machine support report** 表单报告结果，之后相应行才会从 `drafted` 改为 `supported`。
- **grblHAL、Carvera 和 TinyG：**第一次 XY 快速移动需要指定安全距离平面或退刀平面。缺少平面时会被拒绝；被拒绝的移动不会写出，通过独立后处理工具时也是如此。
- **线切割：**用户后处理器必须声明 `wireEdm` 才能用于线切割加工。通用后处理器使用机床的 EDM 代码模板。Sodick Mark 21 后处理器仅支持 2 轴加工，拒绝锥度、4 轴加工以及数控系统侧的 G41/G42 H 偏置。Sodick LN2W 后处理器写入恒定锥度和数控系统侧的电极丝偏置（参见[线切割与电火花成形加工](@/guide/check-and-post/machines.md#wire-and-sinker-edm)）。工作液槽和冲液功能需在数控系统上设置；这些后处理器不对其编程。如果线切割的数值参数填入了文本值（空文本、`true` 或 `0x1A`），线切割 ISO 后处理器会拒绝，并在提示信息中指出该参数的名称，而以前会将其作为数字输出。Sodick 初始文件将其示例值标记为示例，当程序使用这些值时，后处理器会发出警告（导丝嘴高度：写入锥度 U V 指令字的 LN2W 后处理器；AWT：两个后处理器）：请将其替换为所用机床的实际值。
- **Fanuc 和 Doosan DNM：**Fanuc 铣床后置处理器在每个加工段的开头部分写入 G17 和 G94，Doosan DNM 后置处理器写入 G94。因此，即使数控系统停留在 G18、G19 或 G95 状态，也会在 XY 平面内以 mm/min 运行程序。当最后一个倾斜加工段在零角度结束时，两个后置处理器都在程序结束的返回参考点动作之前写入 G49，因此在 G28 时 G43.4 未处于激活状态。当最后一个加工段使机床声明的任一回转轴停留在非零点位置时，两个后置处理器都会取消刀具长度补偿（`G49`），退刀 Z 轴（G28 模式下先 `G91 G28 Z0` 再 `G90`，G53 模式下为 `G53 G00 Z...`），并仅将停留在非零点位置的回转轴返回零点（例如 `G00 A0.` 或 `G00 A0. B0.`，不带任何 X、Y 或 Z 指令字）。在 G28 模式下，最后在 `M30` 之前写入增量方式的 `G91 G28 X0 Y0`。在 Doosan DNM 上，当 `A` 返回零点时，后置处理器根据当前制动状态的需要使用声明的 `rotaryUnclamp` 和 `rotaryClamp` 代码。启用 `rotaryBrake` 且没有自定义代码时，这些代码默认为移动前的 `M11` 和移动后的 `M10`。已经松开的轴不需要额外的松开代码。如果末尾的 **Go home** 已经完成 Z 轴退刀并恢复了 `G90`，后置处理器只写入回转轴返回零点的动作，不重复 `G49` 或退刀动作。没有回转轴停留在非零点位置的直立加工程序，结束方式与以前相同。
- **Doosan DNM：**程序头会清理机床名称（不含嵌套括号，不含 `%`）。超出 O0001 到 O9999 范围的程序号会被拒绝，消息中会指明该程序号；它不会变成 O9999。启用 AICC 平滑时，钻孔加工段不会在固定循环组内写入 G5.1，并且 G80 位于 G5.1 Q0 之前。
- **Doosan Puma Lathe（草拟）：**适用于使用 G 代码 A 系统的 FANUC 数控系统上的单刀塔、两轴（X/Z）Doosan / DN Solutions Puma 车床（仅主主轴）。后置处理器写出纯 ISO 代码、`%` 分界符、O0001 到 O7999 的程序号、区段安全启动行、G18 中的 I/K 圆弧、整数 `G04 P` 暂停、位于单独的 `G28 U0` / `G28 W0` 或 `G30 U0` / `G30 W0` 程序段之后的 4 位或 5 位 T 指令字、`G96` 之前单独成行的 `G50 S`、`M03`/`M04`/`M05` 上可选的 `P11`、每个程序段一个 M 代码、冷却液变更前的 `M09`、`G83` 钻孔、`G97`/`G98` 方式下的 `M29` + `G84` + `G80` 刚性攻丝、带整数 `P`/`Q`/`R` 指令字的两程序段 `G76`、`G32`，以及带 `Q` 的多头 `G92`。该后置处理器处于**草拟**状态：拥有该机床的用户必须进行一次空切削，并通过 **Machine support report** 表单报告结果，之后状态才会改为**受支持**。
- **Haas：**安全起始程序段写明 G94。程序结束时在 M30 之前恢复 G90。G53 退刀会取消刀具长度偏置（G49），并使 Y 轴回参考点。在每次换刀之后以及程序开始时，写明了安全 Z 高度的机床文件（所有 Haas 机床文件都写明了）会先抬到该高度：`G53 G0 Z0.`，然后在该高度移动 X 和 Y，再将 Z 下降到安全距离高度。没有写明安全 Z 高度的机床文件则先移动到安全距离高度。主轴反转用 M4 启动。每个冷却液选项都用各自的关闭代码停止（M89、M84、M74）。在带有绕 X 轴的 A 回转轴的机床上（`haas-vf2-hrt210.mch`），每个工序以 `G53 G0 Z0.` 开始，接着单独一行写 `G0 A..`，并在旋转后的坐标系中输出（3+1）：工件坐标系（WCS）的 Y0 Z0 必须位于 A 轴中心线上。抬刀使用 G53，绝不使用会取消刀具长度偏置的 G28。**Use rotary brake codes** 选项在转动前写入 M11，在转动后写入 M10。在工序内部发生变化的 A 轴（缠绕刀路或回转平行（Rotary Parallel）刀路）以 G93 反比时间方式写入，与 Tormach 上相同：每个移动的时间取两者中较长者，即刀尖路径按进给速度所需的时间，以及按机床文件写明的 A 轴速率完成转动所需的时间。转动 A 轴的快速移动是按机床直线进给执行的 G93 G1，绝不是 G0。F 保持在 45000 或以下。在任何其他运动之前恢复 G94。使用制动选项时，M11 位于第一个 G93 移动之前，M10 位于 G94 之后。**Air test, spindle empty** 选项输出一个用于主轴上不装任何东西运行的程序：不换刀、无 G43，在第一个移动之前写 M5，不开冷却液，并且允许在主轴停止时进给。程序头写明 "AIR TEST - SPINDLE EMPTY AND STOPPED - NOTHING CUTS"（空切测试 - 主轴空置且停转 - 不进行任何切削）。如果指令流中有换刀、启动主轴或包含固定循环，则会被拒绝，消息中会指明该项。**Control generation** 默认为 **From machine**。Haas VF-7 Classic 机床自动选择 Classic。未写明数控系统代际的机床使用 NGC。明确选择 NGC 或 Classic 会覆盖机床默认值。Classic 输出总是写入 O 指令字（当文档未指定编号时为 `O00001`）。它拒绝正的平滑公差，因为后置处理器无法在所选的 Classic 数控系统上保证该界限。它拒绝冷却液代码 M7 和 M73，消息中会指明该代码。**Header & comments** 组中的三个选项在程序头中写明程序的来源，以便日后检查时可以重新后置处理并进行比较：**Source project**（`sourceProject`，项目名称，写为 `SOURCE PROJECT` 行）、**Source project sha256**（`sourceSha256`，64 位十六进制数字，写为两行 `SOURCE SHA256`）和 **Source post**（`sourcePost`，后置处理器，写为 `SOURCE POST` 行）。它们默认为空，此时不写入任何内容。程序头按原样写入这些值，绝不更改：包含 `(`、`)`、`%`、`;` 或纯 ASCII 以外字符的值、空白的项目名称、不是 64 位十六进制数字的 sha256，以及没有项目的 sha256 或后置处理器，都会被拒绝，消息中会指明该项。
- **Siemens 840D：**起始程序段写明 G94。刀具调用选择第一个切削刃，例如 `T12 D1 M6`。每次 G53 退刀（包括程序结束时的退刀）都是 `G0 G53 Z.. D0`。
- **Siemens 810M：**G18 或 G19 中的圆弧先写其平面轴。
- **Siemens Sinumerik Lathe（808D 和 801T，草拟）：**一个车削后置处理器（`sinumerik-lathe.cps`）以 Siemens 模式支持 Sinumerik 808D 和 Sinumerik 801T。两个变体都写出不含保留字符的 `;` 注释、不写 `%` 行、写 `N` 顺序号、按象限分割的 `CR=` 圆弧、`G75` 换刀移动、在螺纹和换刀之前带 `G97` 的 `G96 S LIMS=`、单独占一个程序段的 `G4 F` 暂停，以及程序末尾的 `M2`。808D 变体写出 `G290`、`DIAMON`、`G710`/`G700`、`CYCLE81`–`CYCLE85`、`CYCLE840` 和 `CYCLE99`（或 `G33`）。801T 变体写出 `G23`、`G71`、用于钻孔的普通移动，以及 `G33` 螺纹切削走刀。两个变体都拒绝 808D ISO 方言（`G291`）、Sinumerik 802 控制器、801T 上的 `LCYC` 输出、动力刀具和 FRAME 指令。两行都保持**草拟**状态，直到拥有该机床的用户进行一次空切削并通过 **Machine support report** 表单报告结果，之后该行才会标为**受支持**。

  | 变体 | 数控系统 | 状态 |
  |---|---|---|
  | `808d` | Siemens Sinumerik 808D 车削（Siemens 模式） | 草拟 |
  | `801t` | Siemens Sinumerik 801T 车削（Siemens 模式） | 草拟 |
- **Mach3：**写入扩展零点偏移 G59 P7 到 P254。顺序号保持在 Mach3 的限值之内，程序头设置 G64 刀路模式。
- **Mach4：**暂停为 0 的反镗输出 G85。整秒数的暂停带小数点，例如 `P1.`。后置处理器写入一条说明平滑请求的注释。
- **Mach4，同一把刀具：**后置处理器选项 **Skip tool change for the same tool**（`skipSameToolChange`，默认关闭）在同一装夹中使用相同刀具、转速和旋转方向的两个工序之间不写主轴停止、不写退刀、也不写 `M6`。转速或方向改变时会停止主轴并退刀，但不会再写第二个 `M6`。新刀具、新装夹或新工件坐标系、两工序之间的停机、手动装入的刀具以及探头，都执行完整的换刀。
- **LinuxCNC：**程序头清除 G92 偏置并写明 G97。在预览模式下，测头测量检查受到保护。注释保护机制还能发现带空格书写的活动注释关键字以及 PYRELOAD。
- **LinuxCNC，手动换刀：**在写明 `tooling.tool_change: "manual"` 的机床上，后置处理器在每个 `T<n> M6` 之后写入 `M5`、一条指明刀具名称的消息和 `M0`。操作者再次按下循环启动后，程序以 `G43` 继续运行。
- **LinuxCNC 和 Tormach：**很小的混合公差不会写成 G64 P0。
- **Tormach 铣削：**后置处理器写入 G54.1 P1 到 P500 零点偏移、M4 主轴反转，以及数控系统补偿和磨损补偿方式下的 G41/G42。它拒绝 G74 攻丝，消息中会指明该项。
- **主轴旋向：**左旋刀具输出 M4。无法使主轴反转的后置处理器会拒绝左旋刀具，消息中会指明该刀具（见[刀具](@/guide/set-up/tools.md#create-and-edit-a-tool)）。
- **Fanuc 系列的数值：**Fanuc、Haas、Mazak、Doosan DNM 和 Fanuc Lathe 在整数值的长度、角度和每转进给指令字上写小数点，例如 `Z14.`。这可防止 DPI=0 的数控系统将该数值按最小增量单位读取。Fanuc、Doosan DNM 和 Mazak 在整数值的进给指令字上也写小数点，例如 `F80.`。如果没有小数点，数控系统可能会将整数值的英制进给按 0.01 inch/min 为单位读取。Fanuc 和 Doosan DNM 的受限回转进给也带小数点。
- **G84 丝锥进给：**Fanuc、Doosan DNM、Mazak、Siemens 840D、Tormach 和 LinuxCNC 在 G84 程序段中写入精确的丝锥进给值，例如 `F34.5` 而不是 `F35`。该指令字在 mm/min 下有三位小数，在 inch/min 下有四位小数，不带尾随零。整数值的丝锥进给在 Fanuc、Doosan DNM 和 Mazak 上写为 `F750.`，在另外三个上写为 `F750`。每个后置处理器都将数控系统读到的螺距（写入的 F 除以写入的 S）与编程螺距进行比较。相差超过百分之 0.01 时会拒绝该丝锥，消息中会指明它。此时不写入任何 G84。请更改主轴转速或螺距，使这两个指令字能够准确表示该螺距。
- **分度零点偏移：**grblHAL 和 TinyG 在分度加工中接受 G54 到 G59。超出该范围的偏置会被拒绝。
- **Grbl 系列数控系统上的注释：**Grbl、grblHAL、FluidNC、Carvera、Grbl laser 和 G-EDM 后置处理器不会在注释中写入 `?`、`!` 或 `~`，也不写入任何非 ASCII 字节，因为 Grbl 数控系统会将这些字符读作实时命令（状态、进给保持、循环启动）。名称或备注中的非 ASCII 字符写为 `_`。TinyG 后置处理器还会省略 `%`，并将用户名称或备注中的非 ASCII 字符写为 `_`。
- **在 grblHAL 和 FluidNC 上手动装刀：**程序在 `M0` 处停止，并要求设定新的 Z 零点。如果数控系统允许在此停止状态下点动，请就在此时设定。未设定不要继续运行：否则程序会沿用上一把刀具的 Z 零点进行切削，较长的刀具会切得更深。如果无法点动：对于程序的第一把刀具，请复位，设定 Z 零点，然后从头启动。对于后续刀具，请复位，将该刀具单独后处理为一个程序，设定 Z 零点并启动该程序。它会再次在装刀停止处停下：此时零点已经设定，因此继续运行即可。不要从程序中间重新启动：复位可能改变单位和工件坐标系。
- **grblHAL 分度 A 轴：**通用 grblHAL 四轴机床有一个绕 +X 的 A 工作台，在工序之间分度。后置处理器退刀到机床的 Z 高度，在 XY 横移之前写入一个单独的绝对坐标 `G0 A` 程序段，并以 G94 切削分度后的直线移动。以下情况会被拒绝，消息中会指明该项：超出所声明的 A 轴行程或定位步距可达范围的角度、没有起始角度或没有 X Y Z 的分度移动，以及联动（缠绕）A 轴移动。三轴 grblHAL 机床拒绝倾斜移动，消息中会指明该移动。
- **Grbl 1.1 分度 A 轴：**原版 Grbl 1.1 有三个轴。对于带 A 轴的 Grbl 固件版本，`grbl-4axis.mch` 定义了一个绕 +X 的 A 轴工作台。后处理器仅为机床型号 "Grbl 4-axis" 输出 A，因此修改该文件时要保留此名称。后处理器先抬刀到机床的 Z 位置，单独一行写入 `G0 A`，再做 X Y 横移，并在 G94 下切削倾斜工序。正放工序以同样的方式写入 `G0 A0`。在各次切削之间转动 A 的回转工序（Rotary Guided、Rotary Parallel），每次转动都同样先抬刀并写入 `G0 A`。切削过程中 A 转动时，以反比时间进给写入：`G93`，每个 `G1` 上都带 F，之后再写 `G94`。其 F 值使刀具刀尖在零件上达到该工序的进给。会使 X、Y、Z 或 A 超过其 `max_normal_speed` 的移动将被拒绝，提示信息会给出该移动允许的进给。A 不会循环归零：超过 180 度继续切削时，机床必须确实具备相应的 A 轴行程。以下情况会被拒绝，提示信息中会指明具体项目：A 转动时的圆弧、回转工序中的钻孔循环、A 不在 0 时回转工序中未带 A 角度的移动、B 或 C 倾斜、超出所定义 A 轴行程的角度、转过角度的面上的钻孔循环或圆弧、使零件转向的装夹，以及没有安全 Z 的机床。程序结束时，A 停在最后一道工序的角度上；下一个程序会先指定自己的 A。其他所有机床文件仍与以前一样拒绝倾斜移动。此输出尚未在机床上验证：请先运行一次空切。
- **FluidNC A 轴：**FluidNC 后处理器仅为机床型号 "FluidNC 4-axis" 写入相同的 A 轴输出，拒绝条件也相同（`fluidnc-4axis.mch`；修改该文件时要保留此名称）。FluidNC 配置中的 `a:` 轴必须指定其每度步数。在机床文件中，将每个轴的 `max_rate_mm_per_min` 填写为其 `max_normal_speed`。后处理器对照机床文件中的 A 轴行程检查编程的 A 值。它无法读取 A 轴的工件坐标系偏置，因此检查时假定偏置为 0。如果 A 轴偏置为其他值，请为 `a:` 轴设置 `soft_limits: true` 和实际的 `max_travel_mm`：FluidNC 默认不检查行程。将 `idle_ms` 保持为 255，使工作台在停止时也能保持角度。每次运行程序前都要让机床回零。A 不会循环归零，因此跨越 +/-180 接缝的分度会在安全 Z 处沿长路径转动，接近一整圈：零件和夹具必须能在该位置避让整个回转范围。此输出尚未在机床上验证：请先运行一次空切。
- **Tormach 分度 A 轴：**分度之后，未指定首个 A 角度的区段会被拒绝，除非该区段声明为固定的立式铣削。
- **Haas 工件坐标系：**7 至 105 号偏置写为 `G154 P1` 至 `G154 P99`，并单独占一行。在使用 G154 偏置的装夹中，仅报告并停止（只测量）的测头操作可以后处理。设置工件坐标系的测头操作会被拒绝，提示信息中会指明该项：它只能写入 G54 至 G59，因此会改动其中某一个（可能是另一个夹具的零点），而 G154 偏置却得不到修正。请将测头设为报告并停止，或者使用 G54 至 G59 中的装夹。
- **Haas 进给：**指定的进给如果在输出单位下舍入后为零、不是正值或不是有限值，会被拒绝，提示信息中会指明该项，后处理器不会写入 `F0`。该程序后续的移动和检查内容也不会写入。
- **Haas 绕 X 的 A 轴：**对于绕 X 的 A 回转轴，后处理器在工序之间分度（3+1）：先写 `G53 G0 Z`，再写 `G0 A`，并在结束时将工作台转回 A0。在工序内部转动的 A（缠绕 A 轴、Rotary Parallel）以 G93 反比时间方式写入。启用选项 **Use rotary brake codes** 后，后处理器会在该移动前后加上 `M11`（松开）和 `M10`（夹紧）。Haas VF-2 + HRT210 机床定义的 A 轴速率为 4500 deg/min。
- **Haas A B 摇篮轴：**在 A 倾斜轴上带有 B 转盘（摇篮式工作台）的机床上，选项 **Turned setups on an A B trunnion**（`trunnionSetups`）决定装夹中的零件转向代表什么。**The trunnion turns them**（`index`）将 A 和 B 分度到各装夹的零件转向（3+2）；**Clamped that way (A0 B0)**（`clamp`）保持 A0 B0，因为零件是按转过后的姿态夹紧的。默认值 **Refuse turned setups** 会拒绝带转向的装夹，提示信息中会指明该装夹，并要求设置此选项。共用同一工件坐标系的多个装夹，在后处理器对其分度时会输出它们所用的偏置。在摇篮轴上，**Use rotary brake codes** 还会为 B 轴写入 `M13` 和 `M12`。此类摇篮轴上的联动区段（A 和 B 在同一工序内转动）可在没有刀具中心点控制功能的经典数控系统上后处理：后处理器自行解算各轴位置。它像 3+2 区段那样分度到第一个移动，以反比时间方式写入 `G93 G1 X Y Z A B F` 程序段，并以 `G94` 结束；使用制动代码时，在第一个 G93 程序段之前松开，之后夹紧。区段内的快速移动在上升时先移动 Z，下降时先移动 X Y。使 A 或 B 转动的快速移动按机床定义的轴速率计时；如果机床未定义速率，则会被拒绝，提示信息中会指明该项。后处理器无法解算的倾斜移动会被拒绝，绝不会从程序中遗漏。
- **经典数控系统上的 Haas 测头测量：**有七个选项，其默认值保持以前的行为；借助这些选项，测量宏可以在配有主轴测头的经典数控系统上运行，该测头由其自带的宏开启和关闭。**Probe skip Z (#5063)** `length`（默认值 `work`）将触测的 Z 值保存为 `#5063` 减去当前刀具的长度和磨损；**Probe trip checks** `mcode`（默认值 `position`）在保护移动上写入 `G31 ... M78`，在触测移动上写入 `G31 ... M79`，而不是读取 `#5061` 至 `#5063`；**Probe on block** 和 **Probe off block**（默认为空）是在区段的第一个测头移动之前和最后一个测头移动之后写入的程序段（只有开启程序段而没有关闭程序段时会被拒绝，提示信息中会指明该项）；**First probe touch variable**（默认值 `#100`）和 **First probe result variable**（默认值 `#190`）分别设置触发记录和测量结果的首个宏变量（如果某次触测的变量会超过 `#999` 或占用到结果变量，则会被拒绝）；**Tool loaded by hand**（默认值 `0`）指定手动装入的刀具：程序会检查 `#3026`，不写入 `T.. M6`，调用其他刀具的指令流会被拒绝。这些是独立的选项，不属于 **Classic** 数控系统代别。
- **LinuxCNC 和 Tormach 测头测量：**`G10 L20` 偏置写入和偏差 `DEBUG` 行由 `#<_task>` 保护，因此预览运行不会写入偏置。
- **回转轴指令字：**后处理输出的 A 和 B 指令字，取最接近机床当前保持的各轴地址值、且位于所定义回转轴行程之内的解分支。如果解算出的分支是机床无法保持的，行程检查会予以拒绝。因此，靠近极点的程序或行程受限的程序，后处理出的回转轴指令字可能与以前不同。
- **AC 摇篮轴基准：**装夹可以指定其 AC 摇篮轴的 A 轴回转中心位置，以及设定其工件坐标系所用的点（Setup > Machine；MCP `set_setup_trunnion`）。Mach4 后处理器依据该基准写出程序；无法读取该基准的后处理器会被拒绝，提示信息中会指明该项。如果多个装夹共用同一工件坐标系，但解算出的基准偏移量不同，单个文件会拒绝这些装夹。对于工件坐标系原点不在世界原点的 5 轴联动区段，非 RTCP 的 AC 摇篮轴处理环节同样会拒绝，并在提示信息中指明该项，因为否则它会输出绕错误点的运动。
- **零件装在主轴上：**如果两个装夹以同一个工件坐标系指令字后处理出不同的工件零点，或以同一个 `G43 H` 寄存器对应不同的伸出长度，则会被拒绝，提示信息中会指明该项，因为数控系统对每个指令字或寄存器只保存一个值。
- **夹具碰撞拒绝提示**会指明能复现该碰撞的每个夹具；如果机床工作台也是其中之一，同样会指明。

后处理选项可以属于文档，也可以属于某个装夹。装夹可以沿用文档的选项，也可以保留自己的选项。代理可以用 `get_post_options` 和 `set_post_options` 查看和编辑这些选项；请参阅 [AI 代理（MCP）](@/guide/automate/mcp.md)。

### Fanuc AI 轮廓控制

选中 **Fanuc** 后，打开后处理选项的 **Smoothing** 组。**AI contour control (G05.1)** 默认关闭。仅当数控系统具备该选项功能时才启用它。**AI contour control level** 提供 R 值，范围为 1 至 10（默认 5）；它是数控系统的加工条件等级，而不是以 mm 为单位的公差。

例如，以级别 5 启用时，会在工序前导指令之后写入 `G05.1 Q1 R5`。`G05.1 Q0` 在工序结束处以及固定循环之前将其取消。测头部分不启用该功能，并且每个 G31 测头跳转之前都有 `G05.1 Q0`。在使用刀具中心点控制的部分，后置处理还会在 `G43.4` 程序段之前写入 `G05.1 Q0`，并在该程序段之后重新启用，因此倾斜切削仍在 AI 轮廓控制下进行。超出 1–10 的级别会被拒绝，提示信息中会指明该级别；独立后处理器还会报告 "G05.1 Q1 takes R1 to R10; not written"（R 取值超出允许范围，未写入），并且不输出启用指令字。

启用后，AI 轮廓控制指令字由本选项管理。它不会同时写入工序中基于公差的 Smoothing 请求。关闭本选项时，如果只有该 Smoothing 请求而没有启用本选项，则会输出 "SMOOTHING NOT WRITTEN - G5.1 STATES NO TOLERANCE"（未写入平滑指令：该指令不指定公差）。请检查数控系统的级别设置，并对程序进行试切验证。

### Fanuc Manual Guide i 毛坯

在 Fanuc 后处理选项的 **Header & comments** 组中，**Manual Guide i blank (G1902 / G1900)** 默认关闭。仅可在带有 Manual Guide i 的数控系统上启用。它在单位选择之后、第一个工序之前，将装夹中受支持的毛坯定义写入一次。

与机床坐标轴对齐的长方体使用 `G1902`：B、D 和 H 是其 X、Y 和 Z 方向尺寸；I、J 和 K 给出工件原点相对于其最小角点的位置。例如，一个 100 × 60 × 20 mm 的长方体，工件原点位于其顶面中心，则写入 `G1902 B100. D60. H20. I50. J30. K20.`。轴线沿 Z 轴且通过工件原点的圆柱体使用 `G1900`：D 为直径，L 为长度，K 为正 Z 端面到工件原点的距离。

不受支持的毛坯会生成一条带原因的 `NO BLANK BLOCK` 注释，后处理继续进行，但不写入毛坯程序段。例如：来自模型或前一装夹的毛坯、旋转过的毛坯或工件坐标系、X/Y 轴向的圆柱体、轴线偏离工件原点的 Z 向圆柱体，以及第一个工序就转动回转轴（毛坯程序段不指定加工平面，因此注释为 `FIRST OPERATION TURNS A ROTARY AXIS`）。请修正毛坯，或在数控系统上定义坯料；CamCraft 不会用长方体代替。

### 解释 G 代码

在文档或装夹的后处理页面上勾选 **Explain G-code (add a comment to each block)**，即可为受支持的程序段追加通俗英语注释。以下后处理器支持此选项：Fanuc、Fanuc Lathe、Haas、Mazak、Doosan DNM、Tormach PathPilot（铣削、车削和等离子）、LinuxCNC、grblHAL、TinyG、Makera Carvera、Mach4、Siemens 840D、Siemens 810M、Generic ISO Wire EDM 和 Sinker EDM (ISO)。这些注释不会改变可执行指令字或运动。当注释会超出程序段长度限额时，Fanuc 系列后处理器会省略该注释。Explain 默认关闭；不支持注释说明的后处理器会拒绝此选项。程序会变长。此项更改为一个撤销步骤。

### 装夹之间的停机

对于更换装夹的停机，Haas、Mazak、Doosan DNM、Sinumerik、Heidenhain、grblHAL 和 TinyG 会在 M0 或 M1 之前抬起 Z 轴并指明下一个装夹。普通的工序停机保持原有行为。Heidenhain 使用该程序部分的加工安全距离，安全距离缺失或不安全时会拒绝；如果刀尖已高于该高度，则保持其位置。Carvera 会拒绝更换装夹的停机，因为原厂 Makera 固件不将 M0 或 M1 实现为停机：请在 **装夹之间** 下选择 **One file per setup** 或 **Run straight on**。缺少机床退刀设置时，Sinumerik 会拒绝。这并不能为每台机床确定安全的参考点位置：运行前请检查退刀动作和装夹。

### Heidenhain DIN/ISO 和 Klartext

**Heidenhain** (DIN/ISO) 和 **Heidenhain Klartext** 后处理器针对指定的数控系统和 NC 软件读取同一个方言表。表中没有的数控系统或版本会被拒绝，提示信息中会指明该项。不支持 DIN/ISO 程序的数控系统会被 DIN/ISO 后处理器拒绝。如果循环 247 不能选择预设表中的行，则拒绝 G247。

DIN/ISO 后处理器：

- 在数控系统支持时，G62 写入精加工或粗加工过滤模式 (P01)。超出数控系统文档规定范围的公差 T 会被拒绝。
- PECK 和 DEEP 孔将经过检查的链以普通移动指令进行后处理输出。后处理器不写入 `G205`，也不写入啄钻用的 `G200`。
- G200 和 G205 随数控系统而定。iTNC 530 340 49x 及更早的数控系统在 G200 上不输出 Q395，在 G205 上不输出 Q208 或 Q395。
- 后处理器以整数 mm/min 写入 F，因此低于 0.5 mm/min 的进给会输出为 F0。这样的进给会被拒绝，提示信息中会指明该进给（"... writes F0 - this post writes F in whole mm/min, so use 0.5 mm/min or more - refused, not posted"（进给字会写成零；本后处理器以整数 mm/min 写入 F，因此请使用不低于最小值的进给；已拒绝，未输出）），每个程序提示一次。
- 安全距离 Q200 为 0 的 G207 刚性丝锥攻丝可以后处理输出，但程序中带有一行警告：`WARNING G207 Q200=+0 - NO SET-UP CLEARANCE TO ACCELERATE BEFORE THE THREAD`。R 平面由用户选择，因此程序给出此提示并照常输出；请检查丝锥是否有足够的距离达到转速。
- 备注在写入之前会清除其中的 `(`、`)`、`%`、`;`、`*` 和 `~`。
- 每次暂停均为 G04 F。
- 螺旋线（螺旋斜坡进刀、螺纹铣削）以 `G91 H.. Z..` 形式的极坐标 `G12` 或 `G13` 程序段写入。如果螺旋线的计算终点偏离刀具路径终点的距离超过机床的圆弧公差（上限为 0.016 mm），则会被拒绝，提示信息中会指明该项。
- 对于在上方位置手动更换刀具的机床，后处理器在每次换刀时用 M92 退刀、写入 M6 并用 M0 停机。

对于从 NC 340422 起的各个 iTNC 530 版本，Klartext 后处理器写入钻孔（循环 200）、刚性攻丝（循环 207）、浮动攻丝（循环 206）和暂停（循环 9）。在 NC 60642x-04 上，循环 200 还带有 `Q395=+0`（深度以刀尖计）。后处理器拒绝 NC 340420（该版本中循环 247 会设定基准），也拒绝方言表中没有的版本。对于采用手动套筒换刀的机床上的 TNC 640，它同样写入这些循环。从 NC 34059x-04 起，循环 200 带有 `Q395=+0`。从 34059x-08 起，循环 247 为 `247 PRESETTING`（此前为 `247 DATUM SETTING`）。从 34059x-11 起，循环 206 和 207 分别为 `206 TAPPING` 和 `207 RIGID TAPPING`（此前为 `.. NEW`）。在 34059x-09 和 -10 上，后处理器拒绝攻丝循环，因为这两个版本的手册给出了两种名称写法。后处理器拒绝 TNC 320、TNC 620 和 TNC7，也拒绝带自动换刀装置的 TNC 640。螺旋线（例如螺旋斜坡进刀）输出为 `CC` 后接 `CP IPA IZ DR`。如果螺旋线的计算终点偏离刀具路径终点的距离超过圆弧公差，则会被拒绝，提示信息中会指明该项。啄钻孔和深孔以显式移动指令输出。半径差在机床参数 MP 7431 圆弧公差以内的圆弧可以接受。与所有后处理器一样，它们会拒绝超过机床 `tooling.max_tool_number`（Fehlmann Picomax 55 上为 254）的刀号。

### Fehlmann Picomax 55 上的 Heidenhain Klartext

选择 **Fehlmann Picomax 55 (iTNC 530)** 作为装夹的机床，选择 **Heidenhain Klartext** 作为其后处理器。该后处理器为 NC 软件 `340490-03` 写入对话式 `.H` 程序。**Heidenhain** 条目写入 DIN/ISO `.I` 程序。

使用一个公制装夹、一个已定义的毛坯坯料，以及一个机床数控系统中保存的预设行（Picomax 55 机床文件中为 1–5）。将安全距离平面置于毛坯上方。每个工序的起点和终点都必须位于该平面或其上方。该后处理器支持三轴直线移动、下刀和等高的 XY 圆弧。它将工件原点应用于坯料、点和圆弧中心。它写入循环 200、206、207 和 9（见上一节）。它拒绝测头探测、倾斜的刀具轴、螺旋线以及数控系统侧的刀具补偿。冷却液请选择 Off 或机床的 M8 浇注冷却回路。

请使用平底铣刀、球头铣刀、牛鼻刀或倒角铣刀。在整个程序中，每个刀号必须对应同一把刀具和同一几何形状。

机床定义规定的主轴转速范围为 50–9000 rpm。后处理器按该范围检查所要求的转速。随附的机床定义只给出快速移动速率。后处理器检查每个进给指令字的数值范围。请针对实际装夹校验各轴的切削进给和机床坐标行程。

开始时，主轴应停止，套筒应位于上方换刀位置。在初始停机处，校验套筒已联接为三轴运行状态，W 固定在设定预设点时所用的位置，且当前刀具轴为 +Z。检查预设行中有 X、Y 和 Z 值，其基本旋转为零，且没有激活任何坐标变换。检查刀具表，并确认整个退刀和转移过程有足够的无障碍空间。程序使用 `M140 MB MAX`，它沿当前刀具轴向当前行程限位移动。在每个装刀停机处，操作刀具之前，确认套筒位于实际换刀位置且主轴驱动已关闭。装上所调用的刀具退刀后，先确认其实际高度在整个 XY 转移过程中不会发生干涉，然后再继续。HEIDENHAIN 的文档说明，预设循环 247 在 Test Run 中不起作用。请另行检查所选的实际预设点。此配置已经过软件测试。在目标数控系统和机床上的验收尚未完成。[iTNC 530 手册，§§7.4 和 8.9](https://content.heidenhain.de/doku/tnc_guide/pdf_files/iTNC530/34049x-neu/en/bhb.pdf)

<a id="what-is-checked-before-anything-is-written"></a>

## 写出任何内容之前要检查什么

后处理是一道关卡。只有当以下条件全部满足时，它才会写出程序：

- 每道工序都有一把实际存在、且能进行该类工序切削的刀具；
- 每道工序都已生成，且其依赖的任何内容在生成之后都未发生变化（没有 **stale**（过期）工序）；
- 没有任何工序带有阻止后处理的警告；
- 程序整体通过校验：仿真毛坯未显示对零件的过切，任何移动都不撞击夹具，任何移动都不超出所挂载机床规定的限值，例如轴行程或主轴转速。

自适应回退到 **Offset rings**（偏置环）时，会给出一条可见的提示性警告，并注明受影响区域的数量。例如，规划器无法用自适应方式切削的一个区域会显示为 "Adaptive fell back to Offset rings on 1 area"（自适应在部分区域回退为偏置环）。请阅读刀具轨迹说明，了解每个区域及其原因。此警告不会阻止后处理，因为这些环形刀路经过校验；碰撞和过切警告仍会阻止后处理。

对于以零件为来源的雕刻和沿线工序，仿真仅在选定的一个或多个零件上接受预期的刻痕。相邻零件仍要接受过切检查。选择一个零件并不允许在另一个零件上留下刻痕。

如果任何一项检查未通过，**不会写出任何内容**；该路径下已有的程序保持不变。请参见[解读拒绝信息](@/guide/reference/refusals.md)。

写入过程本身也是安全的。后处理先将每个程序写入目标文件旁的临时文件，然后再将其放到目标位置。一组文件（每道工序一个或每次装夹一个）只有在所有文件都写入成功后，才会替换先前的输出。如果写入失败，消息会指出该文件的名称（"cannot write ..."，即无法写入），目标位置上先前的程序保持原样，逐字节不变。如果目标是符号链接，程序会写到该链接所指向的文件中。对于只读的、不是常规文件的，或者（在 macOS 和 Linux 上）具有多个硬链接的目标，后处理会拒绝写入，并在消息中指出其名称，因为替换它会使它与其他名称脱离关联。

## 多台机床

当各装夹使用不同的机床或后处理器时，后处理会按每一种机床与后处理器的组合各写出一个 NC 文件，并分别对照其对应的机床进行检查。

## 运行之前

通过关卡意味着 CamCraft 对照其已知的模型、毛坯、夹具和机床信息，未发现程序有任何问题。它并不了解机床和装夹的全部情况。切削材料之前，请阅读程序；如果数控系统自带仿真功能，请在其中运行；并在主轴停转、Z 轴抬高的状态下空运行。

<a id="headless-posting"></a>

## 无界面后处理

命令行工具 `camcraft-cli` 可以在不打开窗口的情况下驱动 CamCraft，包括作为供 AI 代理使用的 MCP 服务器（参见[AI 代理（MCP）](@/guide/automate/mcp.md)）。独立的 `post` 工具对刀位文件运行 `.cps` 脚本；它不执行上述文档检查，因此其输出未经校验。

程序以何种单位编写、其坐标从何处起算，请参见[单位与坐标](@/guide/reference/units-and-coordinates.md)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Fposting.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Fposting.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Fposting.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Fposting.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
