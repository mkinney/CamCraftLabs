+++
title = "解读拒绝信息"
description = "CamCraft 拒绝的原因及解决方法。"
weight = 3
aliases = ["guide/refusals/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/refusals.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/refusals.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

CamCraft 宁可拒绝，也不猜测。拒绝并不是崩溃：文档保持不变，也没有写出任何不安全的内容。每条拒绝信息都会指出问题所在，通常还会说明该如何处理。

## 拒绝信息出现在哪里

- **后处理遭拒绝时**会打开 **后处理被拒绝** 窗口并显示原因。窗口说明没有向文件写入任何内容，原先已存在的程序也保持不变。状态行同样会说明这一点（"nothing was written"），MCP `post` 错误和脚本的后处理错误也一样，并且会指明目标："nothing was written; a file already at ... is unchanged"，如果目标是程序文件夹，则为 "nothing was written to ..."。该窗口在可见 3D 视图的中央位置打开，覆盖在视图之上。同一工序的等效检查结果合并为一行，并附有运动段范围和数量；有依据的原因（例如刃长短于切削深度）和一条修复办法显示在检查结果上方。**Details** 保留完整的关卡诊断信息，可供复制。该窗口会一直保留，直到关闭它、后处理成功或打开另一个文档。如果在窗口打开时编辑了文档，它会提示文档此后已更改，需重新后处理进行检查。
- **更改遭拒绝时**（编辑、新建装夹、更改毛坯），原因显示在所编辑的页面或状态行上，且该更改不会生效。
- **生成遭拒绝时**，原因显示在该工序的页面上。如果原因中指明了零件上的某个位置，该处文字带下划线：单击它即可在视口中定位显示该处。
- **灰显的按钮**会在工具提示中说明它为何不可用。

<a id="common-post-refusals"></a>

## 常见的后处理拒绝

| 信息内容 | 含义 | 处理方法 |
|---|---|---|
| `<operation>: no toolpath yet - generate it first` | 该工序从未生成过。 | 选中它并单击 **生成**。 |
| `<operation>: inputs moved since generation - regenerate before posting` | 生成之后，模型、毛坯、刀具、工件坐标系或该工序的设置发生了更改。 | 重新生成。 |
| `post blocked - <operation>: <n> warning(s): ...` | 该工序自身的检查发现了不安全的情况。 | 阅读警告。被标记的运动段在视口中有标示；修正警告中指明的设置或几何体。 |
| `gouge: program cuts below the model ...` | 对整个程序进行仿真时，发现零件上的材料被切除。 | 使用 **仿真** 和 **偏差** 找出位置，然后修正在该处切削的工序。 |
| `... - fix the tool before posting` | 某道工序的刀具缺失，或无法切削该类工序。 | 在该工序的“几何”选项卡上选择合适的刀具。 |
| `... violates 'Do not touch' ...` | 生成或修改后的刀路使刃部、柄部或刀柄与受保护面或边的距离小于设定的安全间隙。 | 增大安全间隙空间、退刀高度或加工边界，然后重新生成；在问题排除之前，后处理会阻止 NC 输出。 |
| `<operation>: its last generation failed (...) - fix the cause and generate it again` | 该工序上一次生成遭拒绝，工序保存了这次失败记录。旧刀路仅保留供参考。 | 消除原因中指明的问题，然后重新生成。 |

机床限值类拒绝会指明轴或设置，以及所挂载机床声明的限值。要么程序确实超出了机床的允许范围（移动工件坐标系或零件，或另选机床），要么机床文件中的数值有误（对照机床手册核对）。

如果信息不在此表中，请在[故障排除](@/guide/reference/troubleshooting.md)页面上按所见现象查找。

## 失败的工序

生成遭拒绝时，CamCraft 会将失败记录保存在工序上：原因、原因中指明的零件上的位置（如有），以及生成时读取的输入。此后，在所有显示工序状态的位置，该工序都显示为 **Failed**：属性栏及其状态标签、浏览器行及其状态标签（"1 failed"），以及 Issues 卡片。原因只陈述一次，位于 Issues 卡片上带 **Regenerate** 按钮的失败行中；生成失败时，卡片会打开并定位到该行。属性栏显示 "See Issues" 并带有指向该行的链接，单击浏览器行上的红色 "failed" 字样也会打开该卡片。状态栏不重复显示原因。该失败记录随项目一起保存，对遭拒绝的生成执行撤销或重做时，会作为一个步骤恢复或移除该记录。

- **旧刀路保留供参考。**属性栏显示 "N moves from an earlier run, not current"（N 个运动段来自先前的运行，并非当前结果）。它永远不会被后处理输出。后处理会拒绝失败的工序，并给出其失败原因。
- **编辑输入会使失败状态结束。**此后该工序显示为 stale（过期）或 never（从未生成）。撤销该编辑会恢复失败状态。
- **生成成功会移除失败记录。**撤销该生成会将其恢复。
- **与前面程序有关的拒绝**（先前工序残料模式）在前面的工序修复后即告结束。
- **没有输入就不保存记录。**如果毛坯或源对象已不存在，则不保存任何内容。此时会显示拒绝信息，刀路显示为过期，后处理会拒绝它。
- **旧版程序。**含失败记录的文件仍可在旧版本中打开，旧版本会将该刀路视为过期并拒绝对其进行后处理。

对于失败的工序，脚本和 MCP 会报告 `"status": "failed"`，以及包含信息和位置的 `failure` 字段。

## 几何体与生成

下表引用每条信息中用于识别它的部分。完整信息还会给出工序、尺寸或所拾取的几何体。

因数值错误而遭拒绝的工序会指明字段及其规则，例如 "stepdown must be greater than 0 (got -3)"（每层切深必须大于零）。请修正指明的字段。

| 信息内容 | 含义 | 处理方法 |
|---|---|---|
| `the open area is too narrow for the ... tool and ... stock to leave at every level` | 扣除刀具安全间隙和余量后，3D 型腔没有可供刀具中心移动的空间。 | 使用较小的刀具、检查余量，或拾取更大的可加工区域。 |
| `rest Adaptive cannot hold the optimal load at (X, Y), Z...: the lightest step still loads the tool to ...% of its diameter against ...%` | 残料自适应走刀遇到了对此刀具而言过尖的拐角或过窄的间隙：即使是最轻的一步，刀具负载也超过最佳负载。 | 在零件上使用更大的圆角半径，或为残料走刀选择 **Waterline** 或 **Offset rings**。不建议用更小的刀具作为解决办法，因为它并不总能通过。 |
| `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.` | 围绕保留零件材料、以毛坯为源的 2D 挖槽、2D 自适应或 2D 偏置没有刀具可容身的位置。对于矩形的毛坯与零件之间的环带，信息中还会给出 `minimum side width`；弯曲、凹形或含多个岛屿的环带则省略该宽度。所有长度均使用文档单位。 | 使用更小的刀具、更宽的毛坯余边，或用 **2D Contour** 切削外侧。如果同一工序中还有其他型腔可以切削，则生成成功，并改为在备注中列出每个未能加工到的环带。 |
| `the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`（或 `no tool fits - make the stock to leave smaller`） | 对槽的编辑或为工序改选刀具后，刀具宽度超过了 `width - 2 * stock_to_leave`。 | 选择宽度不大于所示宽度的刀具、加宽槽，或减小 **留量**。 |
| `stock-source chamfer breaks into a part; chamfer with the part as source` | 在毛坯上进行的倒角切削穿过了保留的零件。 | 将零件设为倒角源，然后重新生成。 |
| `the entry ramp angle must be 0 (one chord) or between 0 and 90 degrees` | 进刀角度超出了允许范围。 | 使用小于 90 degrees 的有限进刀角度。零表示要求使用单一弦段。 |
| `the ramp angle must be between 0 and 90 degrees` | 连接斜坡需要一个严格小于 90 degrees 的正角度。 | 修正连接角度。进刀设置和连接设置是分开的。 |
| 边界链相接触或交叉 | 所选的边无法在它们之间界定出一个明确无歧义的区域。 | 选择两条互不接触、互不交叉的独立边界。 |
| 开放轮廓没有明确的空切侧 | 零件无法确定开放路径段的哪一侧位于材料之外。 | 修正所拾取的边或源对象。不要认为反转该路径段的方向就能使其安全。 |
| 毛坯边轮廓无法确定其加工侧 | Inside/Outside 要求路径段旁有毛坯；Auto 要求在每个切削层上，零件都位于一致的同一侧。 | 检查源对象和“侧”设置。毛坯路径段按刀具半径加余量进行偏置，而不是沿其中心线切削。 |
| 3D 型腔在底部 Z 处报告柄部或刀柄问题 | 刀具上较宽的一段在要求的深度处触及材料；仅接触也会遭拒绝。 | 提高 **零件底部 Z**，或使用伸出能力更长的刀具。这项保守检查不会将侧向空间或先前的切削计算在内。 |
| 镗孔需要超过 4,096 个环 | 该孔与刀具的组合超出了环规划的上限。 | 检查孔的尺寸，并使用合适的更大刀具。 |
| `the ... mm hole at (...) is too wide for one helix with a ... mm cutter` | 螺旋镗孔（Helical Bore）的孔宽于单条螺旋线可一直清除到中心的范围：对平底立铣刀而言，该界限为刀具直径的两倍。否则料芯会残留在底面上，或在通孔中松脱。 | 使用 Rings 策略或更大的刀具。 |
| `the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg` | 螺旋镗孔（Helical Bore）的孔仅比刀具略宽，因此螺旋线的一圈很短，螺旋线下降时几乎等同于直接下刀。 | 将每层切深（螺旋线的螺距）设为信息中给出的值，或使用 Rings 策略。 |
| `Side Auto cannot tell which side of the picked ring holds the material at Z ...` | Auto 在环自身所在的高度读取了零件，而两个高度的结果不一致，或者两侧都有材料。 | 自行将 **侧** 设为 Inside 或 Outside。 |
| `the picked ring at (x, y) meets its wall at no level below the part top Z ...` | 所拾取轮廓环的选定一侧在每个高度层上都位于零件内，因此刀具在顶部只会切削空气。 | 如果该环围成一个孔，请将“侧”设为 Inside；否则请检查刀具范围限制。 |
| `bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post` | 在 Heidenhain、Grbl、TinyG 或 Carvera 上使用 **镗孔** 循环的钻孔工序，而这些系统无法在退刀前停止主轴。 | 使用其他后处理器或其他循环。普通钻孔仍可进行后处理。 |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | 所选后处理器不输出左旋攻丝循环。只有 Haas 后处理器会输出（M04 下的 G74）。 | 使用 Haas 后处理器，或使用右旋丝锥。 |
| `operation <operation>: is a chip-break tap (a rigid tap with a peck), but this post script does not declare tapChipBreak ...` | 所选后处理器不输出在每次啄钻之间将丝锥退出的攻丝循环。只有 Fanuc 后处理器会输出（在 `M29 S` 之后的 `G84` 上使用 `Q`）。 | 使用开启了 **Rigid tap M29 before G84** 选项的 Fanuc 后处理器，或将 **循环** 设为 Tap (rigid)。 |
| `canned cycle G84 (tap) with a chip-break peck ... - refused: Q on G84 is a peck only in rigid mode ...` | Fanuc 后处理器的 **Rigid tap M29 before G84** 选项处于关闭状态，因此程序没有声明刚性模式。 | 开启该选项，或将 **循环** 设为 Tap (rigid)。 |
| `chip-break tap at (x, y): state the peck depth ...` | 使用 **Tap (rigid, chip break)** 循环的钻孔工序，其 **啄钻深度** 为 Auto。丝锥没有 Auto 啄钻。 | 输入啄钻深度。 |
| `C rotary ... not along Z` | 机床文件中的 C 轴偏离 Z 方向倾斜，或其轴矢量不是有限矢量。 | 修正机床文件。允许使用 -Z 轴。 |
| STEP 曲线细分被拒绝 | 某条边或扫掠母线不连续、非有限，或超出了求值预算。 | 修复或重新导出 STEP 几何。拒绝消息会指出是哪条边或哪个面；不要为了掩盖不连续而增大公差。 |
| `model '...' was imported incomplete` | STEP 闭合壳体划分网格后是开口的，缺失的侧壁使过切检查无法可信。其上的每个工序在后处理时都会被拒绝。 | 重新导出完好的模型，或导入 STL。增大面片预算并不能修复缺失的侧壁。 |
| `mesh may have nested or overlapping shells` | 朝内的网格壳体可能表示一个型腔，因此自动定向存在歧义。 | 重新导出彼此分离、互不重叠的实体。孤立的、闭合且朝内的 STL 和 OBJ 实体会在导入时得到修正，并给出提示。 |
| `'Do not touch' item ... is also in the operation's machining selection` | 同一个面、曲面片或边链同时放进了切削选择和 **禁止触碰**。 | 从其中一个列表中移除冲突的项目。 |
| `the opening traverse from the tool-change position runs at Z ... over an unknown X/Y and can pass within ... mm of 'Do not touch' ... (top Z ...): raise the clearance height to at least Z ...` | 程序的第一个移动从刀具更换位置出发，该位置的 X 和 Y 未知，移动高度为工序的起始高度。受保护项目的顶部加上其安全间隙高于该高度，因此横移可能在距它过近处经过。后处理器会拒绝；刀具轨迹和 G 代码绝不会被移动。在倾斜或摆放了姿态的装夹上，消息会说明横移在该项目下方多远处经过。 | 将工序的安全距离高度提高到消息给出的 Z 值（或提高消息给出的量）。 |
| `cannot cut clear of protected 'Do not touch' ...: no safe cutting room remains` | 减去受保护面或边周围按整把刀具计算的禁入体积后，没有剩下可加工的空间。 | 减小 **Clearance**，选用更小的刀具/刀柄，或缩小受保护区域。 |
| `cannot face down to Cut Z <z> clear of protected 'Do not touch' <items>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> ...` | 受保护项目使一个或多个较低层没有安全的端面铣削空间，因此端面铣削无法到达 **切削 Z**。 | 将 **切削 Z** 设为报告的深度，减小 **Clearance**，或移除受保护项目。 |
| `control or wear compensation does not ride a Ramp or Helix entry or level transition - its descent runs on the lead-in and the ring before G41/G42 engages ...` | 在 **控制器内（G41/G42）** 或 **磨损补偿（G41/G42）** 补偿下，斜坡或螺旋进刀在 G41/G42 生效之前就已下降，因此刀具半径寄存器或磨损寄存器不起作用，可能会切削到侧壁。 | 进刀和层间过渡选用 **下刀** 或 **Arc**，或改用 **In computer** 补偿。 |
| `... - the 'Do not touch' keep-out of ... takes part of the region` | 在 2D 自适应上，避开受保护项目后剩下的区域对该方法来说太窄（对于摆线：没有可容纳各走刀带的单一通道）。 | 使用 **Method = Spiral**，减小 **Clearance**，或缩小受保护区域。 |
| `Rotary Guided: every pass comes within the ... mm clearance of 'Do not touch' ... - nothing is left to cut`（回转平行工序同样如此） | 回转精加工的每次走刀与受保护项目的距离都小于安全间隙，因此没有剩下可切削的内容。 | 减小 **Clearance**，或移除受保护项目，或使用更小的刀具。 |
| `Rotary Guided: a link between passes comes within the ... mm clearance of 'Do not touch' ... - raise the retract (and clearance) radius`（回转平行工序同样如此） | 某次走刀在受保护项目前停住，但带着刀具越过该项目的连接移动（Lift 或径向重新连接）距该项目过近。 | 增大 **Retract**（和 **Clearance**）半径，使连接移动从该项目上方越过，或减小 "Do not touch" 的 **Clearance**。 |
| `the bore '<port>' of the sleeve '<sleeve>' does not run along the sleeve's axis` | 某个车削刀具装配体以一个 VDI 刀套开头，而该刀套的内孔坐标系并未沿刀套自身的 +Z 方向（它横过刀套，或指向后方）。因此镗刀的车床刀位未知。 | 修正刀套的内孔坐标系，使其沿刀套的轴线。其他车床刀位尚不可用。 |
| `'<component>' has no lathe body, but another component of the stack has one` | 在车削刀具装配体中，一个组件带有车床实体，而另一个组件（不是刀片）没有。安全间隙是在所有实体上一起读取的，因此没有实体的组件将不会被检查。 | 为消息指出的组件提供车床实体，或移除该组合中所有组件的车床实体。 |
| `'<bar>' in the bore '<port>' of '<holder>' has no seat: ...` | 在车削刀具装配体中，圆形或 Weldon 内孔中的刀杆（或转接器）在内孔里没有已知位置。该内孔可以位于 VDI 刀套中、刀套内的转接器中，或圆柄转接器中。带内孔的组件未声明内孔限位，刀杆也未声明悬伸量，或者刀杆装得太深，使切削点位于某个内孔内部。如果没有定位，刀杆会被建模为完全伸出内孔，而刀套或转接器离刀尖过远。 | 声明消息指出的内孔的内孔限位（刀杆就位的深度）或刀杆的悬伸量，或修正该深度。 |
| `the overhang <n> mm of '<bar>' in the bore '<port>' of '<holder>' is refused: ...` | 在车削刀具装配体中，圆形或 Weldon 内孔中的刀杆（或转接器）声明了其悬伸量：从内孔前端面到切削点的距离。该悬伸量为 0 mm 或更小，或者太长，以致柄部没有任何一段留在内孔中，或者太短，以致柄部会越过内孔限位。 | 修正悬伸量：大于 0 mm，短于从刀杆柄部末端到其切削点的距离，且不短于刀杆抵在内孔限位上时的悬伸量。 |
| `'<bar>' does not run along the axis of '<root>'` | 在车削刀具装配体中，刀杆没有沿根部组件的轴线（根部组件为 VDI 刀套，或带圆柄或 Weldon 柄部的根部组件，例如在其内孔中或端面接口上夹持刀杆的圆柄转接器）。例如，两者之间的转接器，或横过根部组件的端面接口，会使刀杆横向于该轴线。因此刀杆的车床刀位未知。 | 修正转接器的内孔坐标系，使刀杆沿根部组件的轴线。 |
| `the cutting point of the insert '<insert>' stands <n> mm from the axis of '<bar>' in X, on the side that orientation <q> does not cut toward` | 在车削刀具装配体中，沿主轴方向的刀杆，其切削点位于刀杆轴线的一侧，而这一侧与刀尖方位所声明的一侧相反。该轴线是刀杆所在内孔的轴线，也是根部组件的轴线（偏离刀杆轴线的刀头或接口不会改变它）。通常是刀杆在其内孔中转了半圈。刀尖中心会被计算到切削点的错误一侧，刀尖半径补偿也会使用错误的一侧。此检查不需要车床实体。 | 设置刀杆在其内孔中的转角，使刀片指向刀尖方位所在的一侧，或按刀片实际所在的一侧声明刀尖方位。 |
| `the cutting point of the insert '<insert>' stands <n> mm off centre height` | 在车削刀具装配体中，刀片的切削点偏离车削平面超过 0.01 mm，例如因为刀杆在其内孔中发生了转动。零件会被车成错误的直径，车端面到中心时会留下小凸点。 | 设置刀杆在其内孔中的转角，使刀片处于中心高，或修正定位坐标系。 |

对于降低了保真度的模型，交叉钻孔检查会在进刀、可达范围、刀柄和零件间隙中计入模型的超出量。出现拒绝表示，在存在该不确定度的情况下，这些检查无法确认有足够的安全间隙。请使用更精确的模型或更改装夹；不要为了掩盖检查结果而减小安全间隙。

## EDM 和控制器数据

| 信息内容 | 含义 | 处理方法 |
|---|---|---|
| `... has <n> closed rings (<m> openings) - a profile is one ring ...` | 电极丝轮廓选择中包含不止一个环。 | 选取要切削的那一个环的边链，或选取带单一开口的凹模面。 |
| 4 轴电极丝切削要求使用连接筋或无芯烧蚀 | 这些功能仅在单轮廓切削中受支持。 | 移除它们，或使用单轮廓的轮廓加工。 |
| 锥度机床未声明其角度规则或拐角规则 | 无法安全地确定数控系统的倾斜方式。 | 根据数控系统的文档补全机床的 `edm.taper_angle` 数据。 |
| Sodick 拒绝锥度或 4 轴加工 | 随附的 Sodick 后处理器仅支持 2 轴轮廓。 | 使用受支持的垂直轮廓，或使用针对所用数控系统和切削类型验证过的后处理器。 |
| 电极丝锥度编辑提示缺少限制或导向器 | 机床缺少 `edm.max_taper_deg`，或角度超过该值，或 U/V 机床缺少导向器平面。Apply 会拒绝该编辑。 | 使用零锥度，或提供经过验证的机床数据以及在其限制之内的角度。仅凭 ALC400G 的锥度数值是不够的。 |
| Sodick 指出了不受支持的数控系统侧补偿 | G41/G42 的 H 偏置会使电极丝中心刀路发生变化，超出 CamCraft 的验证范围。受影响部分的切削程序段会被抑制。 | 使用经过验证的生成中心刀路；不要添加未经验证的数控系统侧偏置。 |
| Heidenhain 无法执行装夹更换退刀 | 该部分在毛坯上方没有安全的加工安全距离。 | 修正其高度并重新生成。装夹更换停止之前，必须先让开工件。 |
| 成形电火花的过烧量问题或摇动矢量不完整 | 放电间隙和摇动半径无法得到所要求的尺寸，或者机床缺少所需的摇动数据。 | 检查电极尺寸、条件、摇动和机床数据。参见[电极丝切割与成形电火花加工](@/guide/operations/operations-edm.md)。 |
| `first X/Y traverse with no clearance height stated` | 没有安全距离平面或退刀平面时，grblHAL、Carvera、TinyG、Tormach 或 Mazak 无法安全定位。 | 设置工序高度，然后重新生成。对于独立的 CL 数据流，请提供该平面。 |
| Tormach 车床没有毛坯或安全距离平面 | 后处理器无法确定接近或离开 G30 的安全单轴运动。 | 提供毛坯和所需高度。在数控系统上检查已存储的 G30 位置。 |

有关刀具导入、编号和实体放置的拒绝，请参见[刀具与刀具库](@/guide/set-up/tools.md)。

## 当认为某项拒绝有误时

请在[问题跟踪器](https://github.com/NeoTech/Camcraft/issues)上报告，并附上该消息，如有可能，还请附上项目文件。阻止了安全程序的拒绝是一个缺陷。会造成过切或碰撞却**没有**被拒绝的程序则是更严重的缺陷：请优先报告这类问题。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Frefusals.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Frefusals.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Frefusals.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Frefusals.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
