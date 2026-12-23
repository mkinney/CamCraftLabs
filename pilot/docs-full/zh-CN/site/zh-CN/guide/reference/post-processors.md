+++
title = "后处理器 API"
description = ".cps 清单、钩子、记录、辅助函数和调试流程。"
weight = 8
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

CamCraft 后处理器是一个扩展名为 `.cps` 的普通 JavaScript 文件。引擎对它求值一次，然后针对每条输入记录调用其钩子。其中没有导入、文件系统调用或控制器连接。可使用本参考来检查通过 **Load post (.cps)** 加载的后处理器。

本页介绍 CamCraft 自有的格式。其依据来源为 `assets/posts/AGENTS.md`、`docs/CNC-INTERMEDIATE.md` 和 `crates/post/src/post/`。当前行为以代码为准。

## 清单

清单值应在顶层、位于钩子之前设置。布尔型能力标志必须为 `true`。只有在后处理器实现并测试了相应行为之后，才能设置该标志。声明本身并不能实现控制器支持。

| 属性 | 取值与用途 |
|---|---|
| `description` | 供人阅读的后处理器名称，也用于拒绝消息中。 |
| `vendor` | 作者或供应商文本。新的项目后处理器使用 `"Camcraft"`。 |
| `legal` | 法律声明或来源说明文本。 |
| `certificationLevel` | 描述性的兼容性元数据；它不认证机床安全。 |
| `minimumRevision` | 描述性的修订版本元数据；它不用于选择引擎语义。 |
| `extension` | 应用程序生成文件名时使用的输出后缀，例如 `"nc"`。独立的 CLI 使用其显式指定的输出路径。 |
| `setCodePage` | 现有后处理器使用的兼容性元数据赋值；它不配置输出编码器。 |
| `capabilities` | 数值掩码：1 表示铣削，2 表示车削。应用程序用它判断后处理器驱动的是哪个主轴。 |
| `serves` | 机床类型字符串或数组：`mill`、`lathe`、`mill-turn`、`plasma`、`wire_edm`、`sinker_edm`、`waterjet`。内置后处理器还具有注册表标识。 |
| `programUnits` | 支持的程序单位，通常为 `"mm inch"` 或 `"mm"`。英制请求要求包含 `inch`。 |
| `endUnits` | 单位指令字，例如 `"G20 G21"` 或 `"G700 G710"`；`"note"` 则支持改用注释说明。EndUnits 选项要求设置此项。 |
| `coolantModes` | 读取 `Coolant` 并写出所选的机床冷却液代码。没有它时，非浇注式冷却的请求会被拒绝。 |
| `afterModes` | 实现 `AfterOperation`，包括按要求的停止或回零移动，以及更换装夹时的停止。 |
| `liveTooling` | 实现使用主轴 C 角度的径向动力刀具加工。 |
| `partInSpindle` | 在铣床上写出零件装于主轴（part-in-spindle）的区段：毛坯的 `G43 H`、工作台刀位的工件坐标系以及 `M3` 或 `M4`，不进行刀具更换，X 按半径值给出。 |
| `axisInversion` | 实现引擎的 X/Y 镜像数据流，包括圆弧和补偿的相应变化。翻转工件坐标系时也要求此项。 |
| `probeAxisInversion` | 实现在镜像机床轴上经过验证的探测。 |
| `threadHands` | 读取 `SpindleDirection`，并按螺纹旋向写出所需的主轴旋转方向。 |
| `workOffsetIndex` | 以从 1 开始的编号接收 `WorkOffset`。没有它时，偏置 1–6 以 `G54`–`G59` 的形式传入。 |
| `workOffsetMax` | 支持的最大偏置编号；默认值为 6。有效的声明是 1 到 1000 之间的整数。 |
| `failOnWarning` | 设为 `true` 时，如果引擎或脚本报告警告，将拒绝整个程序。 |
| `continuousThreading` | 将用于折断切屑的下探动作实现为一条同步链。控制器手册必须表明支持跨连续程序段的同步。 |
| `taperThreading` | 读取 `TaperThread` 和螺纹的 `Taper`（沿螺纹每单位长度的直径变化量），并使用数控系统的锥度指令字写出锥度螺纹（在 Fanuc 车床后处理器上为 `G32 X Z F` 走刀，或 `G76` 的 `R` 字）。没有它时，锥度螺纹会被拒绝，绝不会按直螺纹进行后处理。 |
| `rotariesBeforeTraverse` | `true` 表示脚本在首次 X/Y 横移之前，于安全 Z 高度处将回转轴转到每个区段的姿态。此时首次横移检查按该工序自身的姿态读取工件。没有它时，检查会读取前一个程序可能遗留的所有姿态。用户自己的脚本如果声明此项，刀具路径上会附加一条提示。 |
| `uprightReturn` | `true` 表示脚本在每个跟在倾斜区段之后的区段开始时、在其首次 X/Y 横移之前，退刀到安全高度并将回转轴转回零点。没有它时，如果某区段之后回转轴停在非零点位置，而下一区段开始时未指定角度，引擎会拒绝该区段，并在消息中指明其名称。 |
| `uprightReturnModel` | `uprightReturn` 声明所适用的机床型号名称，用于仅在某一种机床型号上写出回转轴的脚本，例如 `"FluidNC 4-axis"`。在任何其他机床上，引擎都将该脚本视为未声明 `uprightReturn`。没有它时，该声明适用于所有机床。 |
| `traverseAtAxisTop` | `true` 表示脚本在每个区段中将刀轴退刀到其行程顶端，停下来供操作员检查刀尖高度和 X/Y 路径，在该顶端高度进行首次 X/Y 横移，然后在起点所在的竖直柱状区域内下降到编程起点。这样在后处理时，首次横移检查只对照毛坯顶面和该柱状区域内的夹具来读取安全距离高度。没有它时，检查会对照该装夹的每个夹具读取安全距离高度。只有随软件提供的后处理器，此声明才会被采信：读取用户自己的脚本时不考虑该声明。Heidenhain Klartext 后处理器设置了此项。 |
| `manualToolChange` | 一个手动刀具更换模式列表，脚本会针对其中的模式写出停止指令，使操作员能够检查每次刀具更换，例如 `["manual-retract-top"]`。这些模式即机床 `tooling.tool_change` 的模式：`manual` 和 `manual-retract-top`。如果机床指定了脚本未列出的手动模式，引擎会在任何钩子运行之前拒绝，并在消息中指明该模式名称以及后处理器和机床。列出了某个模式的脚本，也可以拒绝其停止顺序未经验证的任何机床，因为退刀和停止取决于机床参数。 |
| `trunnionInverseKinematics` | `true` 表示脚本在不带 RTCP（`controller.rtcp: false`）的 AC 双工作台回转（table-table）机床上对 5 轴联动区段进行后处理。引擎将每个程序段解算为机床 `X Y Z A C`（B 为 0），并以 `InverseTimeFeed` 的形式给每个进给程序段提供反比时间进给值（min^-1，用于 G93；在快速移动和第一个定位程序段上为 null）。`FeedRate` 仍使用 mm/min。遇到圆弧、固定循环、刀具半径补偿、探测、螺纹切削、割炬或射流记录、不完整的摇篮几何数据，以及超出所声明直线行程的解算姿态时，引擎会拒绝，并在消息中指明其名称。没有它时，脚本接收未经改动的数据流。 |
| `trunnionDatum` | `true` 表示脚本读取该装夹的摇篮安装数据（`PARAM TrunnionAPivot`、`TrunnionWcsOffset`、`TrunnionWorkDatum`，各为以 mm 为单位的 `X Y Z`），并以该工件基准写出区段的每个程序段。未给出的 PARAM 保持其默认值：机床文件的 `A.pivot`、零件偏移为零、基准位于 C 轴转盘中心。没有它时，如果某区段指定了这三项中的任何一项，引擎会拒绝该区段，并在消息中指明其名称。例外情况是由 `trunnionInverseKinematics` 处理环节进行后处理的联动区段。 |
| `lineEnding` | `"lf"`（默认）或 `"crlf"`：每个程序行的行尾符。引擎在 `onClose` 之后读取它，因此 `onOpen` 可以根据已声明的选项来设置它。其他值会被拒绝，并在消息中指明该值。 |
| `linearizeArcs` | `true` 将每条圆弧记录通过 `onLinear` 写成直线弦段，用于不支持 G2/G3 的数控系统。弦高为 `chordTolerance`（mm，未指定时为 0.01）。引擎在 `onOpen` 之后读取这两项；如果 `chordTolerance` 不是正数，则会被拒绝，并在消息中指明其名称。 |
| `explains` | `"paren"` 或 `"semi"`。后处理器必须将 `explain(...)` 附加到其程序段中。 |
| `commentMax` | 说明性注释的最大长度，包括定界符；默认值为 60。当 Explain 开启时，它必须是 8 到 255 之间的整数。 |
| `explainWords` | 可选的方言含义：文本；用 `""` 省略某项含义；或用 `{said: "...", takes: "S"}` 包含一个数值指令字。 |
| `explainTool` | 对 T0101 这类车床刀具指令字使用 `"station-offset"`；否则使用通用的刀具解释方式。 |
| `declaredOptions` | 带类型的选项，由宿主程序显示，并可通过 CLI、MCP 和脚本传入。见下文。 |
| `wireEdm` | 实现电极丝线切割区段，包括其 EDM 条件。 |
| `floatingTapping` | 实现明确要求的浮动刀柄攻丝。它不会将刚性攻丝改为浮动攻丝。 |
| `tapChipBreak` | 在保持主轴与进给同步的循环中写出断屑攻丝（`Q` 大于零的攻丝循环）的啄式进给动作，否则拒绝该攻丝，并在消息中指明其名称。没有它时，断屑攻丝会被拒绝。只有 Fanuc 后处理器设置了此项：在开启其 **Rigid tap M29 before G84** 选项时，在 `M29 S` 之后的 `G84` 上使用 `Q`。 |
| `fineBoring` | 实现精镗循环，包括其经实测的横向偏移量。 |
| `millSpindleReverse` | 为左切铣削刀具实现 M04。 |
| `leftHandTapping` | 读取 `TapHand left` 并写出左旋攻丝循环（在 Haas 后处理器上为 M04 下的 G74）。没有它时，左旋丝锥攻丝会被拒绝。 |
| `wcsRotation` | 实现数控系统端的工件坐标系旋转。机床还必须声明支持坐标旋转。 |
| `toolChangeMacros` | 可选的 `{before: "...", after: "..."}` NC 字符串，插在第一次刀具更换以及每个不同刀号的刀具更换前后。重复的刀号仍会调用该钩子。 |

定义 `workOffsetName(n)`，以便在 UI 中显示数控系统对索引偏置 `n` 的称呼。它是显示辅助函数，不是运动钩子。零件装在主轴上的装夹，按各区段所用刀具所在工作台工位的工件坐标系来后处理该区段，而不是按装夹的工件坐标系槽位。带旋转的工件坐标系被拒绝时，拒绝消息会指明该工位指令字。对于当前启用的零件装在主轴上的装夹，NC 仿真也做同样处理：声明了工位指令字的程序会被拒绝，消息中指明相关名称（该指令字、工作台刀具和装夹，即使调用方提供原点也不能解除拒绝）；如果指令字不是任何在用工位所声明的，则按不匹配拒绝，消息中指明各工位指令字。后置处理器将此类区段布置在 XZ 子午面上，并对 `+X` 工位做镜像，而仿真坐标系无法对该镜像做反变换。后处理输出的 G 代码不变。零件装在主轴上的装夹中，带旋转的工件坐标系会被拒绝并给出原因：工作台工位区段是从工作台上的刀具看到的零件位置，它不带工件坐标系旋转。NC 仿真同样拒绝带旋转的工件坐标系，因为它只映射方正的工件坐标系（原点和轴向符号，无旋转）。

未声明的 `serves` 不允许等离子或 EDM 加工。在其他机床上，应用还会检查后置处理器使用的是铣削还是车削方言。

每个 `declaredOptions` 条目都有一个 `type` 和一个与之匹配的 `default`。类型有 `boolean`、`integer`、`number`、`string` 和 `enum`。可选字段有 `title`、`description`、`group`、`min` 和 `max`。枚举类型需要非空的 `choices`：字符串或 `{id, title}` 对象。例如：`declaredOptions = { pauses: {type: "boolean", default: false} };`。后置处理器以 `postOptions.pauses` 读取解析后的值。宿主选项名称为保留名称，包括 `Units`、`Threading`、`Smoothing`、`EndUnits`、`Explain` 和 `BetweenSetups`。

## 钩子调用顺序和参数

初始化时加载脚本，验证选项和所支持的坐标变换，然后发布 `machine`、`program`、`programTools` 和 `postOptions`。调用 `onOpen()` 一次。随后各记录按流中的顺序执行。下表描述的是事件，并不要求每一行都被调用。`onClose()` 在最后一条记录之后运行一次。

| 事件 | 钩子和参数 |
|---|---|
| 程序开始 | `onOpen()` |
| `PARAM` | `onParameter(name, value)`。之后，`SpindleSpeed` 参数会不带参数地调用 `onSpindleSpeed()`。 |
| `TOOL` | `onToolChange(number, name)`，在任何刀具更换宏之内调用。 |
| 区段边界 | `onSection()` 和 `onSectionEnd()`。标签不作为参数传入。 |
| 运动 | 先调用 `onCommand(name)`：`Rapid`、`Linear` 或 `Circular`；然后调用 `onRapid()`、`onLinear()` 或 `onCircular()`。下刀运动在定义了 `onPlunge()` 时使用它，否则使用 `onLinear()`。 |
| 循环 | `onCommand("Drilling")`，然后是 `onCycle()`、`onCyclePoint()`、暂停时间为正值时的 `onDwell(seconds)`，以及 `onCycleEnd()`。 |
| 警告 | `onComment(text)`。即使钩子不输出任何内容，它仍是一条计数的警告。 |
| 补偿 | `onRadiusCompensation(side)`，其中 side 为 `left`、`right` 或 `off`。 |
| 螺纹循环边界 | `onThreadCycle()` 和 `onThreadCycleEnd()`。显式的运动走刀仍会随后给出；使用原生循环的后置处理器必须自行过滤这些走刀。 |
| 零件搬运 | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| 测量请求 | `onProbe()`。它与探测运动相互独立。 |
| 探测运动和结果 | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| 等离子区段头和割炬 | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| 打标 | `onMark()`：在上一条运动记录结束点处打一个标记，位于声明了 `MARK<ms>` 的 `PLASMA` 头之下。`properties.MarkDwell` 是以秒为单位的时间。`properties.MarkHead` 为 `torch` 或 `marker`；对于 `marker`，`machine.markingHead` 给出 `dx`、`dy`（mm）、`on` 和 `off`，当机床文件未声明打标头时则为 `null`。当脚本没有 `onMark`、没有任何头声明暂停时间，或割炬已点燃时，引擎拒绝 `MARK`。 |
| 等离子 THC 锁定 | `onThcOff()` 在其第一个运动之前启动高度控制锁定。`onThcOn()` 在其最后一个运动之后结束锁定。两个钩子都不带参数。 |
| 等离子割炬暂停 | `onTorchDwell(seconds)`：点燃的割炬在上一条运动记录结束点处静止 `seconds`（0.001 至 60）——即拐角规则在尖角处的暂停。当脚本没有 `onTorchDwell` 或没有割炬点燃时，引擎拒绝 `DWELL`。 |
| 等离子命名信号 | `onSignalOn()` 在其第一个运动之前启动信号。`onSignalOff()` 在其最后一个运动之后结束信号。两个钩子都不带参数；信号名称在 `properties.Signal` 中。 |
| 水刀射流 | `onJetOn()` 和 `onJetOff()`：射流在下一条运动记录之前开启，在上一条运动记录之后关闭，位于该区段的 `WATERJET` 头之下。 |
| 程序结束 | `onClose()` |

只有 `onCommand` 返回字面量 `false` 时，才会过滤掉该运动或循环。引擎对过滤掉的记录计数，并在跟踪记录中显示它们。被过滤的运动不会移动引擎位置：下一条记录从程序最后写出的点开始。被过滤的循环仍会在该孔处（X、Y、R）开始下一条链。含有被过滤记录的程序是不完整的。应用会拒绝它且不写出任何文件；拒绝消息给出记录数以及后置处理器的每条 `message()`。`post` 工具也会拒绝它，除非给出 `--allow-swallowed`。生命周期钩子（包括探测和割炬事件）不经过 `onCommand`。大多数钩子可以省略，但当出现补偿、受保护探测或割炬控制的记录时，若缺少相应钩子，引擎会拒绝。THC 锁定和命名信号要求成对的两个钩子都存在，并且割炬已点燃。其他不支持的行为必须调用 `message()` 并给出明确的原因。

## 输入记录

`.cnc` 流以 `; HSMW-CNC v1` 开头。没有此头时，解析器接受旧版 `.cl` 格式。几何数据使用整数微米；进给使用 mm/min 乘以 1000；回转轴指令字使用毫度。钩子接收的单位为毫米、mm/min、度和秒。解析器先将旧版循环标记规整为程序顺序，然后为跟踪记录分配记录索引。

| 记录 | 内容 |
|---|---|
| `PARAM name value` | 命名值；字符串可以包含空格。写出器中的实数值使用六位小数。 |
| `WARN text` | 校验警告，会计数并传给 `onComment`。 |
| `TOOL number name` | 刀具库中从 1 开始编号的刀号及其名称。 |
| `SECTION label` / `ENDSECTION` | 工序边界。 |
| `Rapid X i Y i Z i` | 绝对坐标的快速移动终点。 |
| `Feed X i Y i Z i F i` | 绝对坐标的进给终点和进给。 |
| `Plunge X i Y i Z i F i` | 绝对坐标的下刀终点和进给。 |
| `Arc CW` 或 `Arc CCW`，后接 XYZ/F 和两个圆心指令字 | `I J` 选择 XY，`I K` 选择 XZ，`J K` 选择 YZ。尽管属性名为 `IJKIncrement`，圆心仍为绝对坐标。 |
| 运动后缀 `A i B i C i` | 指令的刀具角度。它们用于确定刀尖位置，并不意味着进行枢轴补偿。 |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | 固定循环。R 为退刀高度，ENTRY 为进刀高度，Q 为啄钻深度，P 为以毫秒计的暂停时间，AT 为链锚点。 |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | 在下一个运动上启用或取消补偿。不带 WEAR 时，后续路径是零件轮廓；带 WEAR 时，是刀具中心的刀具路径。 |
| `THREAD …` / `THREAD END` | 围绕显式走刀的原生螺纹切削循环描述。必需的指令字列于下文。 |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | 零件搬运；转移工位从 1 开始编号。 |
| `PROBE i` | 测量公差请求。 |
| `GUARD x y z F feed` | 接触即停的受保护测头定位。 |
| `TOUCH x y z EXPECT x y z F feed M index` | 测头目标点、预期触发点、进给和测量索引。不进行测量时使用 `-`。 |
| `RETREAT dx dy dz EXPECT x y z F feed` | 测头触发后的增量回退、预期终点和进给。 |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | 测头结果：设置偏置 n（0–5）或仅作确认。对每个被测轴重复 AXIS 组。 |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | 区段的割缝、高度、延时、补偿和进给模式。未声明的高度和延时由数控系统的自动功能决定。 |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`，可选带 `PARENTid SMALLfactor` | 开始一个轮廓；SMALL 是乘以 1000 的进给系数。 |
| `TORCH OFF Cid` | 结束同一轮廓。割炬点燃时不允许快速移动。 |
| `MARK` | 在上一条运动记录末端打一个标记（中心冲点）。 |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | 等离子割炬高度锁定和命名信号。 |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | 水刀区段的头，位于其 `SECTION` 之前。 |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | 为一个轮廓开启或关闭射流。 |
| `START X i Y i Z i` / `END` | 旧版位置标记，读取后不调用任何钩子。 |

循环类型有 `SPOT`、`DRILL`、`PECK`、`DEEP`、`TAP`、`FLOATINGTAP`、`BORE`、`BACKBORE`、`REAM` 和 `FINEBORE`。解析器还接受连写或分开的带键指令字，例如 `X1000`、`X 1000`、`X:1000` 或 `X=1000`。螺纹记录要求 `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`；可选标志有 `ALT 1`、`REP 1`、`DIP 1` 和 `AIR 1`（该循环的快速移动进刀处于空切区域）。LEAD（导程）是十进制毫米值；ANGLE 以度为单位。其他几何指令字以微米为单位。HAND 为 `right` 或 `left`。

## 钩子可用的属性

`properties`（也称 `W`）包含累积的参数和当前记录的值。使用可选值之前先进行检查。缺少的回转轴指令字表示不存在，而不是零。输出工件坐标系下的坐标时，从绝对坐标中减去 `OriginX/Y/Z`。不要从增量值中减去原点。引擎在调用钩子之前应用已声明的工件坐标系和机床轴变换。

| 属性 | 含义 |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | 记录之前的点及记录终点，单位 mm。循环的 XYZ 是中心 XY 和底部 Z。 |
| `A`, `B`, `C` | 可选的指令角度，单位为度。 |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | 绝对坐标圆心对象 `{I,J}`、`{I,K}` 或 `{J,K}`；平面 `XY`、`XZ`、`YZ`；方向 `CW` 或 `CCW`。 |
| `FeedRate` | 进给，单位 mm/min。 |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | 刀具标识和几何参数。仅当圆角半径为正值时才包含它。 |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM；可选的 `reverse` 主轴请求；可选的 `radial` 动力刀具加工。 |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | 偏置索引或旧版 G 指令字，以及装夹原点（mm）。 |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | 毛坯边界和车削扫掠半径，单位 mm。 |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | 翻转的 X/Y 字母；工件坐标系偏航角（度）；旋转模式 `bake` 或 `control`。 |
| `Coolant`; `AfterOperation`; `SetupChange` | 冷却液请求、区段结束动作，以及装夹切换时下一个装夹的名称。未声明冷却液表示浇注冷却；未声明动作表示继续。 |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | 区段高度，单位 mm。 |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | 标识和注释信息；对于适用的车削区段，车床刀具方位 1–9 还定义刀尖控制点。 |
| `command` | 运动或生命周期事件名称。 |
| `Advance`; `From`, `To`; `Tolerance` | 装料推进量（mm）、转移工位、测量公差（mm）。 |
| `Compensation`, `CompensationRadius`, `CompensationType` | 侧向、半径（mm），以及 `control` 或 `wear`。 |
| `CycleType`, `TappingMode` | 循环意图；FLOATINGTAP 变为带 `floating` 的 `TAP`，而 TAP 使用 `rigid`。 |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | 循环的退刀/进刀高度、啄钻深度（mm）、暂停时间（秒）、进给；旧版循环进给可以为 null。 |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | 展开链的进给和最低 Z；精镗的横向偏移量。不可用时，这些值可以为 null。 |
| `LinearMovementIncludeOpts` | 下刀运动对应 `{L:[1]}`。 |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | 螺纹循环的终点和尺寸。角度以度为单位，长度以 mm 为单位。 |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | 螺纹循环的布尔值。前面的 PARAM 也可以指定 ChipBreakDips。 |
| `SetWorkOffset` | 测头结果的目标位置：**从 0 开始编号**，0–5 对应 G54–G59；-1 表示不设置任何一个。它与 WorkOffset 不同。 |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | 测头触测的名义触发点（mm）、探测进给（mm/min）和测量索引（-1 表示无）。测头保护也使用 Feed。 |
| `DeltaX`, `DeltaY`, `DeltaZ` | 测头回退的增量后退距离（mm）。其 EXPECT 点会更新引擎位置。 |
| `Axes` | 测头结果的 `{Axis, Expected, Measures}` 数组：轴字母、预期坐标（mm）和测量索引。 |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | 割缝（mm）；`control`/`computer`；可选的高度（mm）和延时（秒）；`auto`/`stated`；反向。在 ENDSECTION 处清除。 |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | 割炬轮廓 id、`outer`/`inner`/`open`、可选的父轮廓和进给系数。 |
| `EdmCondition`, `WireSide` | 电极丝条件 id 以及 `die`/`punch` 注释。电极丝移动描述的是电极丝中心的刀具路径。 |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | 成形电火花条件、拾取距离（mm）、摇动类型和半径。当前的成形电火花后处理器不接受摇动。 |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | 锥度角度（度）、上导丝嘴偏移（mm），或 4 轴配对描述。 |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | 角度字锥度：`angle`、`mitre`/`cone`、编程平面 Z、带符号角度。适用时，这些值取代 U/V。 |

## 全局变量和预置辅助函数

`currentPosition` 是当前运动记录之前的 `{X,Y,Z}` 位置。`program` 包含 `{number, numbered, comment}`；`programNumber` 是同一个编号。默认编号为 1；默认注释为空。`programTools` 是供程序头使用的 `{number, name, diameter, kind}` 数组。`postOptions` 包含宿主的选择和解析后的已声明选项。程序的单位用 `postOptions.Units`（默认为 `mm`）。输出英制时，将长度和进给除以 25.4，并在运动之前写出单位模式。`machine.units` 描述机床文件自身的单位。

`machine` 提供名称/型号、`rapidRate`、`feedRateMax`、`spindleMax`、`coolants`、`rotaries`、`rtcp`、`units`、`spindleRanges`、`rigidTapping`、`rigidTappingStated` 和 `safeRetractZ`。适用时还包括机床类型和电火花加工信息。未知的退刀高度为 null。切勿假定机床 Z0 是安全的。RTCP 输出需要机床的几何支持。

| 辅助函数 | 行为 |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | 追加到待输出行。writeWord 忽略 null、undefined 和空字符串。 |
| `writeln(s)` | 追加内容，并将非空的待输出行写出。 |
| `writeBlock(...parts)` | 写出待输出行，用空格连接各非空部分，并输出一个程序段。 |
| `writeAddress(letter, value, dp)` | 追加一个字母和格式化后的数字；忽略 null/undefined 值。不会添加空格。 |
| `writeComment(s)` | 输出圆括号注释；将其中嵌入的圆括号和控制字符替换为空格。 |
| `writeBlankLine()`; `linesWritten()` | 输出一个空行；写出缓冲内容并返回输出行数。 |
| `getProperty(k)`; `setProperty(k,v)` | 读取或更改当前的属性对象。 |
| `message(s)` | 添加一条警告。它不输出任何 NC 文本，并阻止应用写入文件。 |
| `formatUnit(v,dp)`; `formatMotion(v)` | 固定小数位数并去掉末尾的零；默认 3 位小数。无效数字变为 `"0"`；应先校验。这些函数不进行单位换算。 |
| `formatFeed(v)` | 将有限的正进给值舍入为整数；无效或非正值变为 `"0"`。 |
| `setLanguageVersion(v)` | 接受但忽略。 |
| `explain(...words)` | 说明注释；Explain 关闭时为空文本。也接受单个数组。后处理器必须自行追加它。 |
| `rotaryRate(letter)` | 机床回转进给限制，未给出时退而采用快速移动限制，单位为度/分钟；未声明时为 0。 |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | 根据直线长度（mm）和 `[degrees, degrees/min]` 数对限制进给上限。模式为 `composite` 或 `path`。 |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | 针对后处理输出的几何返回 `{feed,capped}` 或 `{refuse:text}`。prev 保存先前的角度；step 和原点描述输出的舍入方式。 |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | 读回舍入后的进给（mm/min）；生成经过限幅并保守舍入的 F 字，低于可用最小值时返回空文本。 |

引擎持有输出缓冲区 `OUT`、待输出行 `LINE` 和警告数组 `MESSAGES`。应使用辅助函数，而不要直接更改这些缓冲区。默认的 `onComment` 原样输出文本。默认的零件钩子写出注释；默认的 `onProbe` 将公差写为注释。这些默认实现并不实现送料器、工位转移或测量协议。

不要依赖时间或随机性。相同的输入必须产生相同的输出。钩子的循环、递归、栈和输出都有预算上限。超出限制属于错误，并不表示允许发布不完整的程序。

## 拒绝：原因与纠正方法

应用在运行后处理器之前会检查文档。它还会因任何引擎警告而拒绝输出。拒绝时，已有的输出文件保持不变。独立工具对警告的处理方式不同，见下文。消息中，本表所列文本之前可能带有工序、装夹、机床或后处理器的名称。阅读这些名称即可找到受影响的设置。

| 消息文本或识别用词 | 原因与纠正方法 |
|---|---|
| `no operations to post` / `every operation is suppressed` | 创建一个工序，或将一个工序纳入程序。 |
| `fix the tool before posting` | 刀具缺失或不适用。生成之前选择有效的刀具。 |
| `no toolpath yet - generate it first` | 生成消息中指名的工序。 |
| `inputs moved since generation - regenerate before posting` | 某项输入已更改。重新生成并校验该工序。 |
| `post blocked -` 后跟校验问题 | 解决消息中指出的过切、干涉、限制、装夹、复核或装夹设置问题。参见[解读拒绝信息](@/guide/reference/refusals.md)。 |
| 机床类型与后处理器不匹配；`serves` | 为实际的机床类型选择后处理器。自定义后处理器必须声明其实现的机床类型。 |
| 程序单位 / `programUnits` | 选择受支持的程序单位，或选择针对该单位经过测试的后处理器。 |
| `EndUnits` / `endUnits` | 取消所请求的结束单位更改，或使用实现了该功能的后处理器。 |
| `Explain G-code is on` | 关闭 Explain，或实现受支持的注释形式。纠正无效的 commentMax 或说明表。 |
| `does not declare coolantModes` | 使用 Flood，或使用能读取所请求冷却液的后处理器。机床冷却液代码缺失时也需要纠正。 |
| `does not declare afterModes` | 使用 Continue，选择合适的 Between setups 模式，或使用能写出所需停止/回零指令的后处理器。 |
| `does not declare liveTooling`、`threadHands`、`continuousThreading`、`taperThreading` 或 `millSpindleReverse` | 该后处理器无法表达所请求的主轴/螺纹行为。选择经过测试且支持该行为的后处理器；不要仅靠添加标志来解决。 |
| `floatingTapping is not declared` / 精镗让刀偏移或能力 | 使用实现了该循环的后处理器。对于精镗孔，请校验生成的横向偏移。只有当机床文件声明了 `spindle.orientation: true` 和 `spindle.fine_bore_shift`（`+X`、`-X`、`+Y` 或 `-Y`，按数控系统的 No. 5101 参数的设置），且工序的偏移沿该方向时，Fanuc 后处理器才写出带 `Q` 的 `G76`。 |
| `does not declare tapChipBreak` | 使用 Fanuc 后处理器并开启其 **Rigid tap M29 before G84** 选项，或选择普通丝锥循环。不要只添加标志：丝锥退出时，数控系统必须使主轴与进给保持同步。 |
| `work offset … is not a work offset number` | 设置 1 到 1000 之间的整数偏置号，并须符合后处理器的限制。 |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | 选择数控系统/后处理器支持的偏置，或使用支持它的后处理器。 |
| `axisInversion` / `probeAxisInversion` / 反向轴拒绝 | 使用针对实际轴配置经过测试的后处理器。纠正不受支持的机床轴定义。 |
| `WcsRotation Control` / `wcsRotation` | 使用 Bake into XY，或使用受支持的控制器和后处理器。数控系统旋转不能与反向轴组合使用。 |
| `on a rotated work offset is not supported` | 对于消息中指出的探测、电火花加工、螺纹切削、动力刀具、回转或非 XY 平面圆弧行为，使用未旋转的装夹。 |
| `does not define onRadiusCompensation` | 使用计算机补偿，或实现数控系统的补偿钩子和安全的引导段。 |
| `does not define onProbeMove`、`onProbeRetreat`、`onProbeGuard` 或 `onProbeResult` | 使用具备所需保护探测协议的后处理器。普通进给移动不是安全的替代方式。 |
| `wireEdm` / `does not serve a sinker EDM` | 选择正确的电火花加工后处理器，并提供其机床条件/代码数据。 |
| 割炬/程序头/轮廓警告 | 纠正数据流：只有一个程序头，ON/OFF 的 id 相互匹配，割炬点燃时没有快速移动，在工序段或程序结束时割炬不处于点燃状态。实现两个割炬钩子。 |
| `post blocked - … warning(s)` | 检查每一条警告，包括数据流中的 WARN 和脚本的 message 调用。纠正原因后重新进行后处理。 |
| `post engine:` / 脚本错误 / 解析错误 | 纠正消息中指出的源代码行、输入记录、选项或机床数据。 |
| `post output line limit exceeded` / 循环或递归限制 | 消除失控的展开或递归。不要使用不完整的输出。 |

后处理器还可能因控制器特有的限制而拒绝：主轴转速、安全退刀、安全距离、固定循环进给、攻丝支持或电火花加工条件。根据消息指出的事实纠正机床或工序。当控制器的行为仍未得到确认时，保留该拒绝。

## 单独运行后处理器

从源代码检出目录中，仅构建独立工具：

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

已安装的版本可以直接调用 `post`（在 Windows 上为 `post.exe`）。添加 `--machine path/to/machine.mch` 可提供机床信息。对已声明的选项添加 `--option key=value`，该参数可重复使用；工具会校验键、类型和范围。`--units` 仅接受 `mm` 或 `inch`。`--program <n>` 设置 O 字的程序号（1 到 99999），`--comment <text>` 设置 O 字所在行的程序注释。例如，`--option airTest=true` 生成一个 Haas 空切测试程序。三个位置参数路径始终依次为脚本、输入流、输出程序。

查看 `example.nc`、警告列表和 `trace.txt`。跟踪记录块列出输入记录及其生成的行。被过滤的记录显示 `(no output)`；程序头和结束块没有记录索引。JavaScript 诊断信息以从 1 开始计数的源代码位置标识 `user.cps`。

**此工具不运行文档校验关卡。**即使引擎报告了警告，它也会写出输出并返回成功。有一个例外：当 `onCommand` 过滤掉某条记录时，工具不写出任何程序，并返回失败。`--allow-swallowed` 会写出不完整的程序；被吞掉的移动仍停留在最后写出的点，被吞掉的循环仍从孔处开始。警告输出到 stderr，如果提供了 `--log` 则输出到其中，在上述失败时也是如此，跟踪记录同样会写出。仅当存在警告时才写出日志，因此旧日志可能已过时；每次运行请使用新的路径。解析、脚本、选项和文件错误返回失败。工具先将程序、日志和跟踪记录写入目标文件旁的临时文件，然后将其重命名以覆盖目标文件。如果写入失败，错误信息会指出该文件名，该路径上原有的程序保持原样：不会有写了一半的程序以其名称留存。不要将此调试输出作为经过校验的程序发送到机床。

## 简短的完整示例

此后处理器生成的是文本跟踪记录，而不是可运行的 G 代码。它有意拒绝其他运动类型，使不受支持的记录保持可见。将其保存为 `example.cps`：

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

将以下内容保存为 `example.cnc`，然后运行上面的命令：

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

输出恰好为以下四行，每行以换行符结尾：

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
