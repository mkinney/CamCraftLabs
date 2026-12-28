+++
title = "机床类型"
description = "铣床、雕刻机、车床、车铣（动力刀具）、等离子和 EDM：各类型允许的内容，以及它如何改变装夹和后处理。"
weight = 3
aliases = ["guide/machines/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/machines.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/machines.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

机床文件（`.mch`）会声明一种**类型**：`mill`、`router`、`lathe`、`mill-turn`、`plasma`、`wire_edm`、`sinker_edm`、`waterjet` 或 `laser`。未声明任何类型的文件，会根据其坐标轴来判断类型（除非带有车床的 X/Z 轴组合或车削用回转轴，否则视为铣床）；等离子、电火花、水射流和激光类型绝不靠推测，只能通过声明指定。类型决定文档接受哪些工序、选择器列出哪些后处理器，以及程序要对照哪些限制进行检查。有关安装机床的说明，参见[装夹](@/guide/set-up/setups.md)；有关下文中的提示信息，参见[解读拒绝信息](@/guide/reference/refusals.md)。有关机床文件与后处理器的区别，以及两者在 CAD 与机床之间所处的位置，参见[从模型到机床](@/guide/model-to-machine.md#machine-file-and-post-what-each-one-answers)。

| 类型 | 允许的工序类别 | 支持该类型的后处理器 | 随附的机床文件 |
|---|---|---|---|
| 铣床 | 2D 铣削、3D 铣削、钻孔、多轴 | 所有铣削后处理器 | VMC 3 轴、倾斜摆头 5 轴、Tormach、Carvera |
| 雕刻机 | 与铣床相同的工序，另加雕刻机选项 | 所有铣削后处理器 | Tormach 24R、xsTECH、Sienci AltMill |
| 车床 | 车削，以及轴向钻孔 | Fanuc Lathe、Haas Lathe、Tormach PathPilot Lathe、Siemens Sinumerik Lathe（808D 和 801T，草稿）、Centroid CNC12 Lathe（草稿）、Doosan Puma Lathe（草稿） | 车削中心 2 轴、Tormach 8L、15L、15LX |
| 车铣复合（动力刀具） | 铣削和车削 | 所有铣削和车床后处理器，Heidenhain Klartext 除外 | 多任务 5 轴 |
| 等离子 | 仅限等离子轮廓 | Tormach PathPilot Plasma | Tormach 1300PL |
| 线切割 / 电火花成形 | 电极丝轮廓（线切割）；成形放电、侧向放电（电火花成形） | Generic ISO Wire EDM、Sodick Wire EDM (Mark 21)、Sodick Wire EDM (LN2W)、Agie Wire EDM (AgieVision)、G-EDM Wire EDM、Brother HS Wire EDM；Sinker EDM (ISO) | Sodick ALC400G、Sodick AQ600L（需补全其电火花加工数据）、AGIECUT Classic 2S（模板，仅用于 Agie Wire EDM (AgieVision) 后处理器）、G-EDM Wire EDM（模板，用于 G-EDM Wire EDM 后处理器；请填入行程和加工条件）、Brother HS-70A（请填入其行程；替换示例条件）；电火花成形机床文件需自行提供 |

**水射流**机床文件需要直线轴 X 和 Y；Z 轴为可选。如果其中声明了主轴、动力刀具、回转轴或铣削冷却液，该文件会被拒绝，提示信息会指出相应项目的名称。对应的 **水射流喷嘴** 刀具类型不使用主轴旋转（其转速必须为零），需要正值的割缝宽度，并可按材料和厚度保存切削工艺参数：切削进给、割缝、穿孔时间、磨料延迟、再次穿孔时间和穿孔方式。机床检查会判断 X/Y 行程和进给限制（包括圆弧极值点），并说明哪些 Z 轴和主轴检查不适用。[水射流轮廓](@/guide/operations/operations-waterjet.md)工序在此类机床上进行切削。CamCraft 目前还不能对其进行后处理：后处理关卡会拒绝水射流工序并指出其名称，且没有任何内置后处理器支持水射流机床。随附的 `waterjet-iso.cps` 只能通过独立的后处理工具运行，而该工具不执行任何检查。

**激光**机床文件的规则与水射流文件相同：直线轴 X 和 Y，可选的 Z 轴（焦点高度），且没有主轴、动力刀具、回转轴或冷却液。其刀具为 **Laser head**：不使用主轴（转速为零），割缝宽度为正值，且没有切削工艺参数（功率和进给由工序指定）。机床检查判断同样的 X/Y 行程和进给限制。[激光轮廓](@/guide/operations/operations-laser.md)工序在此类机床上进行切削，内置的 **Grbl 1.1 Laser** 后处理器（`grbl-laser.cps`，未在数控系统上验证）为其进行后处理。毛坯仿真不判断激光的材料去除，后处理关卡会说明这一点。

选择器会按装夹所用的机床类型列出后处理器。对于无法表达的任何工序或移动，已加载的后处理器也会拒绝，并指出其名称。

## 铣床

默认类型。功能区显示铣削组（2D、钻孔、3D、测头）。文件中的回转轴会添加包含回转和多轴工序的多轴组；声明了倾斜方向的轴（摆头或摇篮）会使刀具倾斜，而 C 轴工作台只旋转零件。如果程序要求机床无法保持的倾斜角度，该程序会被拒绝，提示信息会指出具体名称。

有关 3+2、连续 4 轴和 5 轴加工的设置方法、哪些机床和后处理器支持此类加工以及检查哪些内容，参见[4 轴和 5 轴加工](@/guide/multi-axis/_index.md)。

后处理时，如果机床文件声明了下列项目，则会对照检查：坐标轴行程（包括圆弧凸出部分）、进给上限、主轴转速范围、主轴功率、对照刀具表的刀具长度和直径、换刀装置容量，以及回转轴字母和角度。

机床文件还可以声明某个滑台的长度（`stroke`，单位 mm，写在坐标轴上）。此时，检查会判断程序在一次装夹中可达范围的整个跨度，而不只是每个单独位置：在 500 mm 的滑台上，从 X-300 到 X+300 的移动会被拒绝。快速移动和圆弧凸出部分都计算在内。即使程序的跨度能够容纳，仍会给出一条说明，因为文件并未说明预设点位于滑台上的何处：请在数控系统上确认，该预设点能使整个跨度都落在滑台上。只有当公开资料给出了滑台长度时，随附文件才声明行程长度。如果两个资料给出的长度不同，文件采用较小的值（Tormach PCNC 1100 的 Z 轴为 16.25 in）。车床或等离子工作台不声明行程长度，因为针对这些类型没有任何跨度检查会读取它。机床编辑器在坐标轴列表中显示行程长度，例如 `stroke 500 mm`。未声明行程长度的坐标轴不做跨度判断。

Z 轴滑台承载主轴，因此其跨度在主轴基准线处测量：刀尖 Z 值加上刀具长度。同一次装夹中两把长度不同的刀具，还会使 Z 轴滑台多移动两者的长度差，即使是平面程序也是如此。未声明长度的刀具无法进行 Z 轴行程判断，检查会拒绝该刀具并指出其名称。跨度检查在后处理时、对阵列副本、在外部程序的 NC 仿真中（使用已安装的刀具长度）以及在仿真查看器中运行。

后处理器：Fanuc（默认）、Haas、Siemens 840D、Heidenhain、Mazak、Tormach PathPilot、Doosan DNM、Makera Carvera 和 Centroid CNC12 Mill（草稿）。机床文件：`3axis-vmc`、`vmc`、`tilthead`、两个 Carvera 文件以及各 Tormach 铣床。要与 Tormach PathPilot（`.csv`）或 Hurco WinMax（`.TCM`）交换刀具表，参见[机床刀具表](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax)。

库中还有 **Makera Z1 Pro**（`makera-z1-pro.mch`），它通过 Makera Carvera 后处理器进行后处理。其文件声明的行程为 X 和 Y ±200 mm、Z ±100 mm，主轴 13000 rpm，各坐标轴的切削进给和快速移动均为 2000 mm/min。

**3040 router (FluidNC)**（`fluidnc-3040.mch`）是一个用于通用 3040 业余雕刻机的铣床类机床文件，通过 **FluidNC** 后处理器进行后处理。该后处理器写出 Grbl 1.1 指令字，将钻孔循环输出为普通移动，将换刀输出为 `M0`，其文件头注明该后处理器未在机床上验证。如果 FluidNC 配置带有手动 ATC（`atc_manual:`）、换刀装置、`m6_macro:` 或多个主轴，请将后处理器的 **Tool change** 选项设为 **T M6**：这样每次换刀都是在抬刀后输出 `T<n> M6`，不再附加 `M0` 停止。手动 ATC 仍会暂停，以便更换刀具。该机床文件中的是典型值，而非某一家制造商的数据表：行程 X ±300 mm、Y ±400 mm、Z ±70 mm，800 W 主轴，转速 6000 到 24000 rpm，手动更换弹簧夹头，无冷却液，无安全退刀。X 和 Y 轴切削进给为 2000 mm/min，快速移动为 2500 mm/min；Z 轴切削进给为 800 mm/min，快速移动为 1000 mm/min。进行后处理之前，请在机床文件编辑器中针对所用机床确认每一个值。**FluidNC 4-axis**（`fluidnc-4axis.mch`）是一个示例，适用于带绕 +X 的 A 轴工作台的 FluidNC 铣床；参见[后处理](@/guide/check-and-post/posting.md)中的 "FluidNC A axis"。**Doosan DNM 5700** 是 3 轴机床；**Doosan DNM 5700 + rotary table** 是单独的回转轴配置。请选择与实际安装硬件相符的一个。

{{ <icon name="tree-machine" /> }} 机床页面有一个 **Library** 选择器，以及 **加载其他**、**编辑** 和 **清除** 操作。概览显示文件中声明的限制。空白表示**未指定**。编辑器会指出无效的输入项，并在所有拒绝项修正之前阻止保存。主轴最低/最高转速的拒绝信息，编辑器只显示在两个转速字段下方，而不显示在主轴功率字段下方。

机床文件编辑器可添加、移动和删除机床的坐标轴。它还可以反转直线轴的方向，并设置回转轴的旋转方向。

对于摇篮或摆头，**Rotaries and limits** 组中有每个回转轴的字段：**pivot** 和 **offset**（三个数值，例如 `0, 0, -80`）、以度为单位的 **zero offset**，以及 **rollover**（true 或 false）。**偏置**从承载它的回转轴开始测量，因此只有被另一回转轴承载的回转轴才有该项。带回转轴的机床还有 **Tool-tip control (RTCP)**：当数控系统在回转轴转动时保持刀具的刀尖位置不变，该项为 true。字段为空表示未声明。

后处理器从机床文件中读取以下数控系统和刀具设置。

- 当 **Control generation** 设为 **From machine** 时，`controller.haas_control` 为 Haas 后处理器选择 `classic` 或 `ngc`。Haas VF-7 Classic 模板选择 `classic`。如果没有该字段，后处理器使用 NGC。
- `controller.work_offset_max` 是数控系统预设表的最后一行。后处理器会拒绝超出该值的工件坐标系，并指出相应装夹的名称。
- `general.pallet_changer` 为 true 或 false。true 表示机床带有双托盘交换装置。此时 LinuxCNC 后置处理器在指定了不同托盘的两个区段之间、退刀之后写入 M60，并且仅针对这两个托盘名称。既非 true 也非 false 的值会被拒绝，提示信息中会指明该项。指定第三个托盘的程序，或只在部分区段上指定托盘的程序，会被拒绝，提示信息中会指明该项。后置处理器从程序流中读取托盘。
- `tooling.marking_head` 声明等离子、水刀或激光机床的打标头：`{ "dx": 2.0, "dy": -1.0, "on_code": 110, "off_code": 111 }`。`dx` 和 `dy` 是打标头相对于切割头的位置，采用该文件的长度单位。`on_code` 和 `off_code` 是从 1 到 999 的 M 代码编号。数控系统已占用的代码（M0-M9、M30、M60、M200-M213）会被拒绝，并在消息中指出该代码；两个相同的代码、为零的偏移，以及在其他类型机床上设置的打标头，同样会被拒绝并指出。使用打标头打标的 Center Punch 需要此配置块。
- `tooling.max_tool_number` 是刀具表的最大刀号。对于超过该值的刀号，每个后处理器都会在写出程序之前拒绝，并在消息中指出该刀号："tool number ... is above the machine tool table maximum ..."（刀号超过机床刀具表的最大值）。请为刀具重新编号，或在机床文件中声明数控系统的实际限制。未声明限制的机床沿用后处理器自身的规则。随附的 Tormach PathPilot 铣床声明为 1000，PathPilot 车床声明为 99。
- `tooling.d_number: "tool-number"` 使 Siemens 840D 后处理器写出与刀号 T 相等的刀沿号 D。
- `tooling.spindle_mount` 声明主轴的锥度。刀柄库中的每种锥度都是一种主轴接口，包括 SK50。
- `tooling.tool_change` 可以声明手动更换刀具：`manual` 或 `manual-retract-top`。不写出该手动换刀方式的后处理器会拒绝此类机床，并在消息中指出机床名称。
- `tooling.manual_change_verified` 声明某台 `manual-retract-top` 机床已针对该换刀流程完成检查：`{ "m92_is_change_position": true, "halts_on_m0": true }`。第一个标志表示 M92 的 Z 基准就是上部刀具更换位置。第二个标志表示数控系统会在 M0 处停止程序。只有在机床上实际检查过之后，才能设置相应标志。除非两个标志均为 true，否则两个 Heidenhain 后处理器会拒绝 `manual-retract-top` 机床，消息中会指出每个缺失的标志。在此字段出现之前保存的项目，仍保留着不含该字段的旧机床副本，后处理器同样会拒绝该副本。请从机床库或其 `.mch` 文件重新加载机床，然后再进行后处理。

**Fehlmann Picomax 55** 文件声明了其行程限制、刚性攻丝、5 个预设行、最大为 254 的刀具编号，以及手动换刀的两个标志。它还为每个轴声明了切削进给限制：X 和 Y 为 11,000 mm/min，Z 为 6,000 mm/min。超过某轴限制的铣削进给会在后处理时被拒绝，消息中会指出相应的运动和轴。机床库中还有 **Haas VF-2SS YT**（`haas-vf2ssyt.mch`），其 Y 轴行程为 -508 至 508 mm。

在浏览器的视图控件中，选择 **显示工作范围** 可将当前装夹的机床行程绘制为轮廓。请先挂载一台机床。该轮廓依据机床声明的行程和工件原点绘制。铣床的轮廓立于工作台平面（Z = 0）上，并保持完整的 Z 行程高度，即使机床在程序空间中的行程延伸到工作台以下也是如此。X 和 Y 仍以该装夹的工件原点为参考；工具提示会说明这些参考。如果缺少行程数据，将给出原因，而不是猜测一个范围。这只是显示辅助功能；后处理时仍会对照机床限制检查刀路。

在其下方，选择 **Show machine** 可在零件周围绘制生成的机床模型：工作台和每个滑台用一个方块表示，主轴用一个圆柱体表示。该模型依据机床文件声明的行程和主轴本体尺寸生成。其尺寸是粗略的，也不判断它相对于零件的位置是否正确。工作台顶面位于地面（网格）上。主轴端部位于该装夹工件原点的上方，处于 Z 行程的顶端。仿真时，主轴端部跟随刀具移动，每个滑台按当前帧的轴值移动。零件在视口中保持静止，因此是机床围绕零件运动。此版本仅绘制 3 轴铣床。对于带回转轴的机床、车床，或者没有部件树或主轴本体尺寸的机床文件，该复选框保持禁用，工具提示会说明原因。这同样只是显示辅助功能；它不改变任何检查，也不改变任何后处理输出的程序。

常见的拒绝消息：`a <kind> operation cannot run on its setup's milling machine`（在铣床上使用车削或等离子工序）、`move <i> tilts the tool; <machine> states no tilting rotary` 和 `move <i> commands <axis> <angle> deg, the travel is <lo>..<hi>`。

## LinuxCNC 3 轴

对于 LinuxCNC 铣床，请挂载 **LinuxCNC 3 轴**（`linuxcnc-3axis.mch`）并选择 **LinuxCNC** 后处理器（`linuxcnc.cps`，程序扩展名为 `.ngc`）。这是一个通用示例：请对照实际机床检查行程、进给和主轴限制。它支持三个直线轴；回转加工、倾斜运动和数控系统补偿 G41/G42 会被拒绝。

默认的退刀方式是用 **G53** 退到机床声明的 `safe_retract` Z 位置。通用文件有意不提供该值：在声明安全退刀位置或选择合适的替代方式之前，后处理会被拒绝。**G28** 和 **G30** 仅使用控制器中存储的 Z 位置。**None** 则将该运动交给控制器或 M6 重映射处理。使用前请检查控制器的这些设置。

后处理器通常在 M6 之后写出 G43 H。仅当重映射自身会应用刀具长度时，才关闭 **Write G43 H after M6**。刀路控制默认为 G64 P，混合公差为 0.025 mm；G61 则要求精确路径。刚性攻丝使用 G33.1，要求已声明支持刚性攻丝并配有主轴编码器。通用文件未作此声明。浮动刀柄攻丝使用 G84。

机床库中还包括 **Mikron WF3 DCM (LinuxCNC)**（`mikron-wf3-dcm-linuxcnc.mch`），这是一台用 LinuxCNC 和 EtherCAT 伺服改造的 Mikron WF3 DCM，使用同一个 **LinuxCNC** 后处理器。它声明的程序坐标行程为 X 和 Y ±500 mm、Z ±350 mm，X 和 Z 为 3000 mm/min，Y 为 2100 mm/min，配有 3000 rpm 的 ISO 40 主轴和大流量冷却液（M8）。刀具更换方式为手动。它未声明刚性攻丝：请使用浮动刀柄攻丝（G84）或使用螺纹铣刀，或者在接好主轴索引信号后声明刚性攻丝。它未声明安全退刀位置，因此上述退刀方式的选择对它同样适用。

## 雕刻机

雕刻机在其机床文件中声明 `router`。它遵循铣床的工序、后处理和安全规则，使用自身声明的行程、主轴范围和刀具表。Tormach 24R、xsTECH、Sienci AltMill、Shapeoko、X-Carve 和 Genmitsu 3030-PROVer Ultra 的文件都声明为此类型。

机床库中还有 **Maxicam S0609**（`maxicam-s0609.mch`），这是一台雕刻机，从工件原点起的行程为 X 600 mm、Y 900 mm、Z 100 mm，X 和 Y 的快速移动速度为 6000 mm/min，配有 1.5 kW 主轴和一个手动刀位，不支持刚性攻丝。该文件未声明 Z 快速移动速度、主轴转速、进给、冷却液、刀具接口和安全退刀位置，因此请在任务需要时于装夹中设置这些项。其说明记录的是 Weihong NK105 G2 数控系统，未注明软件版本，且该文件未指定后处理器：请在装夹中选择后处理器。

雕刻机选项位于 **铣削** 工作区中；没有单独的 Router 选项卡。在装夹页面上，**板材任务** 汇集了板材尺寸、厚度、Z 零点、垫板余量和夹具安全距离。2D 清除加工页面提供 **角部退刀**，用于狗骨清角和 T 形避让。未挂载机床时也会提供这些控件。普通铣床不提供新增雕刻机选项，但切换机床时，现有的板材任务和避让设置仍然可用，不会被隐藏或丢弃。

例如，挂载 **Sienci AltMill 4x4**，然后用 **板材任务** 声明一块 18 mm 板材，Z 零点位于板材顶面，切穿余量为 0.3 mm。这样，最深切削为 Z -18.3 mm。应用前请声明实际的压紧装置安全间隙。挂载雕刻机并不会放宽铣床的检查：超出行程的运动或过高的主轴 rpm 会被拒绝，并在消息中指出。

机床库还提供 **Sienci AltMill 2x4**、**4x4** 和 **4x8** 机床，搭配 **grblHAL** 后处理器。对于业余级机架，它提供 **Carbide 3D Shapeoko 5 Pro**（4x4、4x2 和 2x2）、**Inventables X-Carve 2021 1000 mm**、**Inventables X-Carve Pro**（4x4 和 4x2）以及 **SainSmart Genmitsu 3030-PROVer Ultra**，搭配 **Grbl 1.1** 后处理器。这些文件仅声明制造商公布的行程和主轴（3030-PROVer Ultra 还声明了其 2,000 mm/min 的轴速度）。它们未声明机床 Z 向退刀位置，因此 Z 向抬刀保持在工件坐标系内，每次换刀都是一次 M0 停止。Shapeoko 文件声明由 Carbide Motion 运行程序。Carbide 3D 的指南 "Supported G-codes" 将 M6 列为 Carbide Motion 的换刀指令，将 M0 列为程序暂停和结束，因此在 Shapeoko 上，后处理器会拒绝每一处 M0 停止，并在消息中逐一指出：第一把刀具之后的换刀，以及某道工序之后的 Program stop。请将每把刀具单独后处理为一个程序。**grblHAL 3-axis** 和 **TinyG 3-axis** 是通用控制器示例。使用前请对照实际机床检查它们的行程、主轴和退刀设置。有关在 Sienci AltMill 4x4 上加工板材的完整演练（以及针对 RichAuto DSP A11 的车间雕刻机说明），请参阅[第一个雕刻机零件](@/guide/getting-started/first-router-part.md)。

## 车床

工件主轴带动零件旋转；X 为直径值。功能区显示车削和钻孔（轴向 Drill）。车床上的铣削工序会被拒绝；之所以允许 Drill，只是因为沿主轴轴线的孔是刀塔能加工的最简单的孔：偏离轴线的孔会被拒绝，提示信息中会指明该孔。

车床装夹可以指定**装夹转速上限**，即卡盘或弹簧夹头的额定最高转速。在恒线速度（G96）下，后处理输出的转速上限取机床、刀具和装夹装置三者上限中的最低值。在恒转速（G97）下，超过上限的工序会在程序检查关卡被拒绝，绝不会不作提示地限幅。滑板行程按后处理输出的刀路判定。

Tormach 8L、15L Slant-PRO 和 15LX Slant-PRO 的文件声明支持刚性攻丝（依据其操作手册），因此机床窗口中对这些机床显示 **yes**。在视口中，车床的主轴轴线从左向右放置，其工作范围是绕该轴线的圆柱体。

后置处理器：Fanuc Lathe（车床默认）、Tormach PathPilot Lathe 和 Siemens Sinumerik Lathe（808D 和 801T，草稿——拥有该机床的用户必须进行一次空切削并提交 **Machine support report**，之后该行才会标为**受支持**）。

常见的拒绝信息：`a Drill operation would be posted on the work spindle with a hole off the spindle axis (X.. Y.. from the work offset)`、`turns the work at <rpm> rpm (G97), over setup '<name>''s workholding maximum of <limit> rpm`、`move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`，以及 `<post> does not serve <machine>, a turning machine`（在车床装夹上使用了铣削后处理器）。

<a id="mill-turn"></a>

## 车铣

> **“车铣”的两种含义。**
>
> - **车铣（动力刀具）**：车床或复合车削中心，同时还能用刀塔中的驱动刀具进行铣削，通常带 C 轴，有时还带 Y 轴。这就是 CamCraft 称为 **车铣** 的机床类型：内置的 `millturn.mch`（Multitasking 5-axis）和 **车铣** 工作区。
> - **在铣床上车削**：把铣床当车床使用。零件在铣床主轴中旋转，车刀固定在工作台上，每把刀具都有各自的工件坐标系。铣床上的装夹将此声明为“零件装在主轴上”模式，且只能通过 MCP 进行（`set_part_in_spindle`、`set_table_station`）。该模式允许车削和轴向 Drill，需要给出弹簧夹头的最高转速，并通过 Tormach PathPilot 铣削后处理器输出。**弹簧夹头端部和相邻的台面刀具目前都尚未纳入碰撞检查**（[问题 #3408](https://github.com/NeoTech/Camcraft/issues/3408)）：运行程序前，请自行检查这些安全间隙。
>
> 在本指南中，“车铣”始终指带动力刀具的那一类。

两类工序均允许：在工件主轴上车削，以及用刀具主轴（C 轴）上的动力刀具铣削。可用的后处理器是除 Heidenhain Klartext 以外的所有铣削和车床后处理器。对于动力刀具的移动，判定依据是机床的 C 轴速率；工件的卡盘转速上限适用于在工件主轴上运行的程序区段。随软件提供的每个后处理脚本都在 `capabilities` 中声明其方言（1 = 铣削，2 = 车削）。

机床可以在其 `.mch` 文件中声明 C 回转轴沿 -Z 方向。此时 CamCraft 将正向 C 理解为绕 +Z 顺时针方向。机床检查时，它会翻转不对称的 C 轴行程范围；Fanuc Lathe 后处理器则将 C 值取反输出。工艺卡在 MACHINE AXES 下对此作了说明："C rotary turns clockwise about +Z (-Z axis) - posted C is negated for this machine"。不沿 Z 方向的 C 轴，或轴线不是有限矢量的 C 轴，会被拒绝，提示信息中会指明该轴。曲线（圆弧）移动现在可以与 C 轴转动同时进行：CamCraft 将其在公差范围内分解为短弦。

常见的拒绝信息：`<post> is not a turning post - on <machine>, a mill-turning machine, these sections turn the work`（车削程序区段经由铣削后处理器输出）、与车床相同的偏离轴线 Drill 拒绝信息，以及 `turns the work on the C axis at up to <rpm> rpm ... over setup '<name>''s workholding maximum`。

## 等离子

这是一种不用刀具的切削：没有主轴，因此不判定转速和主轴功率；声明了主轴或回转轴的等离子机床文件会被拒绝。Z 轴是割炬升降机构，由数控系统掌管（穿孔高度和切割高度），因此 Z 向深度和 Z 轴行程不作检查，并给出指明所跳过项目的提示。XY 行程、XY 进给和换刀装置的刀位数量会被检查。只有 Plasma Profile（等离子轮廓）工序，且仅允许在等离子工作台上使用（不能用于车铣机床）。主轴指令字、使刀具倾斜或转动的移动会被拒绝；等离子规则（切割顺序、交叉、割缝、翘起）在后处理检查关卡执行。3D 毛坯仿真不对割炬运行。

后处理器：Tormach PathPilot Plasma，它是默认项，也是唯一支持等离子的后处理器。机床文件：`tormach-1300pl`。

常见的拒绝信息：`a <kind> operation is <family> work - a plasma table cuts only plasma operations`、`tool <n> states <rpm> rpm - a plasma table has no spindle to turn`、`move <i> tilts or turns the tool - <machine> states no rotary axis`，以及在读取机床文件时出现的 `a plasma machine has no spindle - a torch states no rpm, power, speed range or tapping` 和 `a plasma table cuts flat sheet in X and Y - it states no rotary axis`。

## 激光

机床文件可以声明 `laser` 类型，刀具可以是激光头。[Laser Profile（激光轮廓）](@/guide/operations/operations-laser.md)工序在这种机床上进行切削。**Grbl 1.1 Laser** 后处理器是激光机床的默认项，也是唯一支持激光机床的后处理器。3D 毛坯仿真不判定激光的材料去除，后处理检查关卡会对此作出说明。机床文件：`grbl-laser.mch`。

<a id="wire-and-sinker-edm"></a>

## 电极丝线切割与电火花成形加工

机床库包含 **Sodick ALC400G**（`sodick-alc400g.mch`）：X/Y 行程为 400/300 mm，U/V 行程为 150/150 mm。该文件将 X 和 Y 写为从工件原点向每个方向的全行程，因为它无法知道工件原点在工作台上的位置；U 和 V 以垂直状态的电极丝为中心。文件声明的最大锥度为：在 130 mm 工件高度时 25 度。文件附带一套示例初始数据：条件 `C110`、`C120` 和 `C130`，导丝嘴高度 0 和 130 mm，以及自动穿丝。这些并非 Sodick 的数据。切削前，请将其替换为数控系统条件表中的数据行以及机床的导丝嘴高度（[条件](@/guide/operations/operations-edm.md#wire-edm-the-machine-the-wire-and-the-post)）。该文件不提供电极丝直径列表，也不提供 EDM 代码。Sodick 后处理器只输出垂直的 2 轴切削，因此会拒绝锥度。尚未确认 ALC400G 数控系统与 Mark 21 后处理器相匹配。

机床库还包含用于 LN2W 数控系统的 **Sodick AQ600L**（`sodick-aq600l.mch`）。其默认后处理器是 **Sodick Wire EDM (LN2W)**。该文件声明 X/Y 行程为 600/400 mm，U/V 行程为 80/80 mm：请对照所用机床的规格书核对这些数值。文件声明的最大锥度为 15 度，这是 Sodick 的 LN1W / LN2W 数控系统培训手册中标准导丝嘴的极限。更大的锥度需要其他导丝嘴和冲洗喷嘴：如果机床配有这些部件，请调高 `edm.max_taper_deg`。该文件未声明电极丝直径列表，因此请在其中输入机床所用的电极丝规格。条件 `C001`、`C002` 和 `C903` 以及导丝嘴高度均为示例。切削前请替换它们。

**Sodick Wire EDM (LN2W)** 后处理器按以下顺序开始每次切削：先是 `G00 X Y U0. V0.`（仅这一段写在同一行上），再依次是 `Z0.`、`T91`、`T84`、`T94`、`C` 指令字，然后是第一个 `G01`。请在数控系统上将 Z0 设为上机头高出零件的高度。后处理器不输出 `G20` 或 `G21`，因为 LN2W 数控系统拒绝 `G21`：它只对毫米文档进行后处理，且数控系统的单位设置必须为毫米。后处理器将恒定锥度写成 4 轴程序：在 `C` 指令字之后写入 `TP`（切削底面高出工作台的高度）、`TN`（切削顶面高出工作台的高度）和 `G74`。每次切削为 `G01 X Y U V`：X Y 位于切削底面上，U V 为顶面值减去底面值。最后一次切削之后是 `G75`。CamCraft 不知道夹具高度，因此需要在后处理选项 **Part bottom above the worktable (mm)** 中设置。如果不设置，后处理器会拒绝所有锥度。该选项值就是程序中第一个锥度切削的 `TP`：即该切削底面高出工作台的高度。之后底面高度不同的锥度切削，其 `TP` 会按高度差相应移动。每个区段注释都指明其 `TP` 所代表的工件 Z 值（例如 `TP 13. IS WORK Z8. ABOVE THE WORKTABLE`），因此请在机床上核对该平面。按这些数值计算，底面低于工作台的锥度切削会被后处理器拒绝。该选项只为整个程序保存一个高度，因此请将每个装夹的锥度切削作为单独的程序进行后处理。后处理器会拒绝带两个轮廓的 4 轴切削、锥度切削中的圆弧、角度形式（`G51` / `G52` `A`）以及锥度中的电极丝偏置（G41 / G42）。其输出尚未在数控系统上验证。

LN2W 后处理器也可以让数控系统施加电极丝偏置。请将 Wire Contour 的补偿设为由数控系统执行（参见 [Wire Contour（线切割轮廓）](@/guide/operations/operations-edm.md#wire-contour)）。此时后处理器在进刀段之前写入 G41 / G42 Hnnn，并在该偏置生效的状态下写出零件轮廓，从 H001 起每次走刀使用一个寄存器，并在每个退刀段上写 G40。短于偏置半径的进刀段或退刀段会被它拒绝。

**Sodick Wire EDM (Mark 21)** 的程序头注明 Mark 21 / EX21 数控系统。它警告不支持 LN1W/LN2W（`G21` 报警 E00170 以及其他锥度指令字）。它还说明了程序执行的穿丝方式：采用 AWT 的 T91。

Wire Contour（线切割轮廓）在声明了 `wire_edm` 的机床文件上运行。**Generic ISO Wire EDM** 后处理器从该文件的 `edm.codes` 中读取 EDM 指令字。用户的 `.cps` 文件也可以在其清单中声明 `wireEdm`。**Sodick Wire EDM (Mark 21)** 后处理器输出 2 轴轮廓。它拒绝锥度切削和 4 轴切削。其输出尚未在 Sodick 数控系统上验证过。**G-EDM Wire EDM** 后处理器为 G-EDM 控制器（G-RBLv3）输出一条 2 轴轮廓。它不需要 `edm.codes`：放电功率在控制器上设置。启动程序前，先在起点处穿好电极丝。它拒绝锥度、4 轴切削、修刀和电极丝偏置（G41 / G42）。其输出尚未在 G-EDM 控制器上验证过。

对于用角度指令字表示的锥度，机床必须声明 `edm.taper_angle`，包括其侧向规则以及斜接（mitre）或圆锥（cone）拐角规则。通用线切割后处理器会输出该声明的角度指令字。验证使用相同的拐角规则。不要用其他数控系统的代码或拐角规则代替。

在声明了 `sinker_edm` 的机床文件上，电火花成形（sinker EDM）类型允许使用 Sinker Burn 和 Sinker Side Burn。**Sinker EDM (ISO)** 从该文件的 `edm.codes` 中读取所有 EDM 代码。可在机床窗口的成形放电条件表中编辑每个条件的磨损率和备注。请使用针对所用电极和工件材料的实测数据。这些工序及其设置和拒绝情形见[线切割与放电成形加工](@/guide/operations/operations-edm.md)。

## 更换装夹的机床

工序是在后处理时对照机床进行判定的，因此将某个装夹切换到另一台机床不会改写其工序；新机床类型不允许的工序，或新文件声明的限制，会在后处理时被拒绝。不适用于该机床类型的后置处理会从选择器中过滤掉；如果仍然挂载了它，后处理时会被拒绝，拒绝消息会指出其名称（`<post> does not serve <machine>, a <kind> machine`）。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Fmachines.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Fmachines.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Fmachines.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Fmachines.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
