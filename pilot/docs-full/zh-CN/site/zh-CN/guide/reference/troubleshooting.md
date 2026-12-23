+++
title = "故障排除"
description = "查找所看到的消息，了解其含义以及解决方法。"
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

本页按所看到的现象编排。找到相应消息（或其开头部分；尖括号中的内容会填入实际的工序、刀具或数字），阅读其含义，然后按解决方法操作。有关这些拒绝背后的规则，请参见[解读拒绝消息](@/guide/reference/refusals.md)。

## 应用无法打开窗口

### `no GPU adapter could render to this window`

**含义。** CamCraft 使用显卡进行绘制，而它尝试过的适配器都无法向该窗口呈现画面。消息随后会列出尝试过哪些适配器以及跳过了哪些。

**原因。** 显卡驱动过旧或缺失；远程桌面或虚拟机没有 GPU；驱动只在某一种图形后端上工作。

**解决方法。**
1. 更新显卡驱动，然后重新启动应用。
2. 选择一个后端：使用 `--gpu-backend dx12`、`metal`、`vulkan` 或 `gl` 启动 CamCraft，或将环境变量 `CAMCRAFT_GPU_BACKEND` 设置为其中之一。命令行参数优先于环境变量。
3. 如果用错了显卡，请用 `--gpu <part of its name>`（或 `CAMCRAFT_GPU`）指定想要使用的显卡。

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**含义。** 所请求的后端不在这四个之中。CamCraft 会拒绝并指出该名称，而不是悄悄改选另一个。

**解决方法。** 更正 `--gpu-backend` 或 `CAMCRAFT_GPU_BACKEND` 中的拼写。没有带值的参数（`--gpu-backend needs a value ...`、`--gpu needs an adapter name ...`）同样会被拒绝：请为它提供一个值。

## 打开 CamCraft 时桌面卡死或重启（Linux，双 GPU）

**含义。** 计算机装有多块显卡，而 CamCraft 在一块未连接显示器的独立显卡上绘制了窗口，显示器则接在另一块显卡上（通常是处理器内置的显卡）。某些 Wayland 桌面无法从不驱动任何显示器的显卡接收画面。此现象出现在一台使用 KDE Plasma 6.8 和 Intel Arc 显卡的台式机上：桌面在日志中记录 `Vulkan device lost`，并可能崩溃，从而关闭所有打开的窗口。同一显卡上的其他程序也会如此，例如 `vkcube`，因此原因在于桌面和显卡驱动，而不是 CamCraft。

日志（`camcraft.log`）会说明使用了哪块显卡。当存在第二块显卡时，日志中还会有一行以 `gpu: drawing on the discrete` 开头的内容。

**解决方法。** 选择显示器所连接的那块显卡：
1. 使用 `--gpu <part of its name>` 启动 CamCraft，例如 `--gpu "UHD Graphics 630"`，或将 `CAMCRAFT_GPU` 设置为相同的文本。显卡名称见日志中的 `gpu: seen` 行。
2. 或者通过 X11（而非 Wayland）运行，这样仍使用独立显卡：`env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`。

## GPU 计算回退到 CPU

日志可能报告 `uncaptured GPU error` 或 `GPU compute device lost`。此后，在该进程的剩余运行期间，共享计算设备一直保持禁用。CamCraft 保留首次故障原因，只记录一次日志，并在之后的毛坯切削计算中使用 CPU 路径。它不会反复重新创建已发生故障的计算设备。

若要在启动时禁用计算功能，请在启动 CamCraft 之前设置 `CAMCRAFT_GPU_COMPUTE=off`。这不会选择用于绘制窗口的适配器。计算回退并不能从所有显卡驱动故障中恢复：如果窗口无法渲染，请使用上文的窗口故障排除步骤。回退到 CPU 不会绕过校验，也不能证明机床安全。

## 后处理

以下所有消息都显示在 **后处理被拒绝** 窗口中；没有向文件写入任何内容。

### `no operations to post`

**含义。** 文档中没有可写出的工序。

**解决方法。** 添加一个工序，生成它，然后重新进行后处理。

### `no operations to post: every operation is suppressed`

**含义。** 虽然有工序，但每个工序都已关闭，因此程序将是空的。

**解决方法。** 对应当包含在程序中的工序取消抑制。

### `<operation>: no toolpath yet - generate it first`

**含义。** 该工序从未生成过，因此没有可进行后处理的内容。

**解决方法。** 选择该工序并单击 **生成**，然后重新进行后处理。

### `<operation>: inputs moved since generation - regenerate before posting`

**含义。** 该工序的刀具轨迹已过期。在生成之后，模型、毛坯、刀具、工件坐标系或工序本身的设置发生了更改。工序页面以 `Stale` 显示同一状态，并附带原因。

**解决方法。** 选择该工序并单击 **生成**。要查找所有过期的工序，请在各工序页面上查找 `Stale`。从刀具库文件加载的同名刀具也会使使用它的工序过期：请重新生成这些工序。

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**含义。** 生成该工序时使用的刀具已被删除、已不再是刀具，或者无法进行此类工序的切削（消息会指出该工序需要什么）。重新生成无济于事，因此后处理会被阻止，并在消息中指名说明。

**解决方法。** 打开该工序，在其几何选项卡上选择合适的刀具（或重新添加该刀具），然后再次 **生成**。

### `<operation>: tool <n> is not in the library`

**含义。** 该工序的刀具号不在文档的刀具库中。

**解决方法。** 添加该刀具，或为该工序另选一把刀具，然后重新生成。

### `post blocked - <operation>: <n> warning(s): ...`

**含义。** 工序自身的检查在其刀具轨迹中发现了不安全之处。被标记的移动会在视口中标示出来。下面各条说明常见警告。

**解决方法。** 阅读警告，修正每条警告指出的设置或几何，然后重新生成。

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**含义。** 对整个程序进行仿真时发现零件上有材料被切除，涉及若干网格单元，并给出最大深度及其位置。

**原因。** 加工余量过小或为负值；刀具对于某个拐角而言过大；毛坯与模型的相对位置放置错误；较早工序的刀具轨迹切削到了精加工曲面。

**解决方法。**
1. 运行 **仿真** 和 **偏差** 查看位置。
2. 修正在该处切削的工序（检查其加工余量、刀具和深度），然后重新生成。
3. 重新进行后处理。

### `stock sim did not judge this program: ...`

**含义。** 毛坯仿真无法检查该程序，因此 CamCraft 不能认定它是安全的。当也没有其他检查覆盖这些工序时，后处理会被拒绝，而不是未经判定就放行。

**解决方法。** 阅读冒号后面的原因。常见原因是缺少毛坯（见下文 `no stock yet` 条目），或某个工序没有最新结果：设置毛坯，重新生成消息中指出的工序，然后重新进行后处理。

### `<operation> carries no generator-time verify verdict`

**含义。** 该工序的刀具轨迹是在未执行生成时安全检查的情况下生成的，因此没有任何检查对其进行过判定。

**解决方法。** 重新生成该工序。

## 更新后工序变为过期

新版本可能修复刀具轨迹生成器中的缺陷。当此类修复会改变刀具轨迹时，项目在修复之前保存的每条缓存刀具轨迹都会显示一次过期。进行后处理之前，请重新生成这些工序。这样，旧的错误移动就绝不会在没有任何提示的情况下被后处理输出。

## 校验警告（碰撞）

这些警告显示在工序页面和视口中，并会阻止后处理。

### `shank/holder at move <n> collides with the uncut stock`（或 `... the part or an island`）

**含义。** 在该移动中，刀具的柄部或刀柄伸入了材料：对于该深度，刀具太短；或者对于该空间，刀柄太宽。

**解决方法。** 使用更长的刀具或更大的伸出长度（**刀具**，该刀具的刀柄和长度）、更细的刀柄或更浅的分层切深，然后重新生成。

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**含义。** 刀柄与零件或未切削毛坯的距离小于其安全间隙。

**解决方法。** 同上：增大伸出长度或使用更小的刀柄。

对外部程序（并非由 CamCraft 生成的程序）进行 NC 仿真时，同样按刀具的实际安装状态读取刀具：它的伸出长度、绘制出的颈部和刀柄实体，并对照零件进行判定，而不是当作一个简单的圆柱体。因此，在此类程序中撞击零件的刀柄凸缘会作为仿真的一项实体问题报告出来，而不会悄无声息地通过。

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**含义。** 快速移动将贯穿毛坯，而不是从其上方通过。该移动低于安全距离平面，或者位于安全距离平面上而该平面本身处于毛坯内部。在第二种情况下，该工序还会带有注明各高度的提示 `Clearance in stock: ...`。

**解决方法。** 在工序的高度选项卡上，将安全距离高度提高到毛坯顶面或更高处，然后重新生成。在较早的工序中通过端面铣削降低毛坯，并不能解决安全距离平面位于毛坯内部的问题：该工序的第一个移动仍必须避开加工开始时状态的毛坯（见下文关于首次快速移动的条目）。

对已后置处理的程序或外部程序做 NC 仿真时，按程序顺序切削毛坯，并依据之前各移动留下的毛坯来判定每个快速移动，因此进入尚未切除的毛坯的快速移动在这里也能被发现。检查在其预算内未能处理到的快速移动显示为 "rapid move <n> was not judged (station budget spent)"（该快速移动未被判定，检查点预算已用完）。这不表示通过。

### `tool meets the part on rapid move <n>`

**含义。** 刀具、其柄部或其刀柄在一次快速移动中碰到了成品零件。该移动可以是抬刀或下刀，而不只是横移。这不同于上面的毛坯消息：安全距离平面可能是正确的。诊断信息将零件的快速移动单独列为一组，与毛坯的快速移动分开，每一项都带有移动编号。MCP `verify` 报告的类型为 `rapid_in_part`。该发现会阻止后置处理。

**解决方法。** 在视口中选择消息指出的移动。将进刀或连接移动移离零件，提高退刀高度或安全距离高度，或者使用更短或更细的刀具装配体。然后重新生成。

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**含义。** 换刀后，机床不知道刀具在工作台平面上的位置。它先上升或下降到安全距离高度，然后在该高度横移到工序起点。这一移动可能从毛坯的任何部分或任何夹具上方经过。（当机床文件给出了机床安全高度时，Haas 后处理器改为上升到该高度，并在工序起点处下降。检查方法相同。）这里，安全距离高度 `Z<h>` 低于毛坯或某个夹具的顶面（`Z<t>`），因此该移动可能撞上它。由于刀具从何处过来是未知的，检查会读取加工开始时的整块毛坯以及装夹中的每个夹具，无论它们位于何处。在倾斜（3+2）工序中，高度从倾斜平面的原点起沿倾斜的刀具方向测量。

**解决方法。** 在工序的 Heights 选项卡上将安全距离高度提高到 `Z<t>` 以上，然后重新生成。这同样适用于位于先前工序已切削出的型腔中的工序：其安全距离高度仍必须高于加工开始时的毛坯顶面以及每个夹具的顶面。

后置处理和 **Verify** 会针对夹具和毛坯的当前状态重新执行此检查，无需重新生成。在 Generate 之后添加或抬高的夹具会在后置处理时被发现；而已移开、不再挡住第一个移动的夹具，则不再阻止后置处理。如果这次重新检查无法完成，或无法判定机床工作台，则保留上一次 Generate 的判定结果，后置处理行会说明这一点。在工序重新生成之前，工序页面显示的是上一次 Generate 的判定结果。

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**含义。** 与上面条目相同的检查，但针对倾斜（3+2）工序。高度沿倾斜的刀具方向测量。`<h>` 是工序设定的安全距离高度，`<t>` 是毛坯或某个夹具的最高角点，测量方式相同。最高角点位于倾斜时被抬起的一侧，因此它可能高于毛坯直立时的毛坯顶面。

**解决方法。** 在工序的 Heights 选项卡上将安全距离高度至少提高 `<d>` mm，然后重新生成。

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**含义。** 刀具、刀柄或某个快速移动撞到了装夹中的虎钳、夹紧装置或其他夹具。检查按刀具的实际安装状态进行：包括伸出长度、绘制的颈部和刀柄本体。对已后置处理程序的 NC 仿真也以相同的安装外形对照夹具进行判定。

**解决方法。** 在该装夹的 Fixtures 页面上移动夹具或调整其尺寸，或者修改工序使其避开夹具（使用更长的刀具、改用其他接近方式），然后重新生成。

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**含义。** 该装夹带有装夹件，但由于机床文件未给出主轴外壳的尺寸（或未挂载机床：此时该行显示 "no machine is mounted"（未挂载机床）），夹具检查在不含主轴外壳的情况下进行。刀具、柄部和刀柄已检查。CamCraft 从不假定外壳尺寸。校验报告和 NC 仿真都会给出这一行。它表示“未判定”，而不是通过。

**解决方法。** 在机床的主轴头上给出主轴本体的直径和长度（`.mch` 文件中的 `body_diameter` 和 `body_length`），或者挂载给出了这些尺寸的机床，然后重新校验。在此之前，请在机床上检查主轴外壳与装夹件之间的安全间隙。

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**含义。** 该装夹带有装夹件，而机床文件仅给出了主轴端部（`body_nose_only: true`）。夹具检查判定了刀具、柄部、刀柄和主轴端部，但未判定主轴端部上方更宽的主轴头。Tormach PCNC 770 和 PCNC 1100 的文件会给出这一行：Tormach 公布了其主轴端部尺寸，但未公布主轴头的完整外形。它表示“未判定”，而不是通过。

**解决方法。** 在机床上检查主轴头与较高装夹件之间的安全间隙。如果知道主轴头的形状，请在自己的机床文件副本中给出一个能将其包容在内的实体，并删除 `body_nose_only`。

### `flat or bull-nose rest unmeasured from move <n>`

**含义。** Envelope 校验器对照模型实体检查了直线、直立的平底立铣刀或牛鼻刀切削移动是否过切（圆弧移动或倾斜移动按从严原则一律判为过切），但没有测量这些刀具的残留毛坯。对于 3D Finish Waterline，它会按所设定的 Stepdown 测量残留毛坯；如果模型的面数多于检查的采样数量，或在各层范围内存在朝下的面，此时仍会看到此警告。MCP `verify` 将其报告为类型 `rest_unjudged`。

**解决方法。** 由于未测量的残留毛坯绝不按零处理，此警告会阻止后置处理。对 Envelope 精加工工序使用球头刀具，或者在后置处理前检查工序模式和刀具类型。

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**含义。** 使用平底立铣刀或牛鼻刀的 3D Finish Waterline 会留下超出刀具可达范围的毛坯：如果让刀具摆到在该处接触模型的位置，它会切入相邻的面。常见原因是内角半径小于刀具半径。该数值是残留毛坯的最大值，按本工序的切削测量。MCP `verify` 将其报告为类型 `rest_unformed`。

**解决方法。** 即使后续工序会加工该角，此警告仍会阻止后置处理。请使用半径不大于该内角半径的刀具。

## 机床限制

### `machine <name>: <n> limit problem(s): ...`

**含义。** 程序的要求超出了所挂载机床声明的能力。每个问题都会逐一指明。常见的有以下两种：

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>`（或 `below`）：主轴转速超出机床的范围。
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`：某个移动超出了轴的行程末端。

**原因。** 程序确实超出了机床的范围，或者机床文件中的数值有误。

**解决方法。**
1. 对于 rpm 问题，修改工序的主轴转速（或刀具的主轴转速）。
2. 对于行程问题，移动工件坐标系或零件，使该移动保持在行程内，或者选择另一台机床。
3. 如果机床文件中的数值有误，请对照机床手册在机床编辑器中更正。

## 毛坯、装夹和夹具

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**含义。** 该工序需要毛坯作为计算依据，而该装夹没有毛坯。

**解决方法。** 转到 Setup > Stock 定义毛坯（参见[装夹设置](@/guide/set-up/setups.md)），然后重新生成。虎钳对话框用另一种说法表达了同样的意思：虎钳夹持的是毛坯，而不是导入的模型。

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**含义。** 虎钳与毛坯重叠，因此无法放置虎钳。

**解决方法。** 将虎钳移开，使其避开毛坯（或在 Stock 页面上修正毛坯的尺寸或位置），然后重新放置虎钳。

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**含义。** 以毛坯为来源、围绕保留的零件材料进行加工的 2D Pocket、2D Adaptive 或 2D Offset，在扣除区域控制和加工余量之后，毛坯条带中没有任何位置可以放置刀具。对于矩形的毛坯与零件环带，消息中包含 `(minimum side width <w>)`；弯曲、内凹或多岛屿的环带则省略该宽度。所有长度均采用文档单位。

**解决方法。** 使用更小的刀具，在 Setup > Stock 上增大毛坯余边，减小加工余量，或者改用 **2D Contour** 切削零件外侧。

## 工具

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**含义。** 车削刀具没有设置刀片方位，因此 CamCraft 无法判断对刀时使用的是哪个刀角。

**解决方法。** 在刀具编辑器中打开该刀具，将其车削方位设为与刀片相符的编号（1 到 9）。

### `holder not set: <reason>` / `holder profile not set: <reason>`

**含义。** 绘制、导入或从库中选取的刀柄未被接受。原因显示在后面。对于库中的刀柄，原因可能是 `a Ø<d> mm shank does not fit - the holder takes <sizes>` 或 `there is no holder '<name>' in the holder library`；对于刀体，则是 `the tool body reaches into the flutes`。

**解决方法。** 选择能够装夹该刀具柄部的刀柄，或者修正轮廓使其从柄部末端开始，然后重新应用。在轮廓被接受之前，刀具保留原有的刀柄圆柱体。

## 程序未写出

### `cannot write <path>: <reason>`

**含义。** NC 程序无法保存到所选位置。没有输出任何后置处理结果。

**原因。** 文件夹不存在或为只读，文件正在另一个程序中打开，或磁盘已满。

**解决方法。** 在其他程序中关闭该文件，选择一个有写入权限的文件夹，然后重新后处理。

### `<operation>: no post resolved for its setup`

**含义。** 该工序所在的装夹没有后处理器。

**解决方法。** 打开该装夹的 Post（后处理）页面，选择一个内置后处理器，或用 **Load post (.cps)** 加载一个 `.cps` 后处理脚本。

## 导入模型

### `file is empty`

**含义。** 所选文件没有任何内容。

**解决方法。** 在 CAD 程序中重新导出模型，然后导入新文件。

### `corrupt STL: <reason>`（另有 `corrupt OBJ: ...`、`corrupt STEP: ...`）

**含义。** 无法按文件扩展名所表示的格式读取该文件。冒号后的原因说明出错的位置。未导入任何内容。

**原因。** 复制或下载失败导致文件被截断；文件被改成了其他扩展名；导出时写入的内容不是模型。

**解决方法。** 从 CAD 程序中重新导出，并检查该文件能否在 CAD 程序中打开。

### `STEP model not meshed: <reason>`

**含义。** STEP 文件已读取，但 CamCraft 无法为某个实体生成保持在导入公差以内的网格。原因中会指出是哪个实体，以及是什么使网格生成中止。未导入任何内容：超出公差的网格绝不会用于生成刀具轨迹。

**原因。** 多数情况是网格生成器的限制，而不是文件有错误。例如，`face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` 表示网格生成器停止细化面 0 时，其三角形与曲面仍相差 0.27 mm，而导入要求 0.005 mm。其他原因会指出某个实体相对于公差过大，或网格无法闭合。

**解决方法。** 对于被标为 `capped` 的面或边，将该曲面或曲线以更简单的形式重新导出（例如导出为 3 次 B 样条），或导入该零件的 STL。对于其他原因，重新导出模型，或导入 STL。

### STEP 曲线细分被拒绝

**含义。** 某条边或扫掠曲线不连续、产生非有限值的点，或超出了有上限的求值预算。提示信息会指明该边和所在的壳，或指明该扫掠面。CamCraft 会中止这次导入，而不是无限制地耗费时间去细分它。

**解决方法。** 修复或重新导出源几何体。拼接处的 B 样条节点可以是有效的；而实际存在的跳变无法靠宽松的公差变得安全。

如果一个壳多次列出同一个面，则在读取该壳时即被拒绝，此时尚未对任何面划分网格。提示信息会指明该面，例如 "face #53 is used twice"（该面被使用了两次）。应修复源模型；不要靠放宽公差来绕过此问题。

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**含义。** 这是一条提示，不是拒绝。某个曲面模型（片体，而非封闭实体）有两个面，它们的开放边并排延伸但没有连接：即片体内部有一条裂缝。该提示对每一对面只指明一次（前八对，之后为 "and N more"），并给出最宽的间隙。片体仍照常导入。对于非常大的片体，则改为显示 "the free edges of the sheet were not checked for gaps between its faces"（未检查片体各面的自由边之间是否有间隙）。

**解决方法。** 如果该裂缝对刀具轨迹有影响，在 CAD 程序中缝合这些面，然后重新导入文件。

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**含义。** 某个实体无法划分为封闭的网格，并且 CamCraft 无法指明哪些面仍然敞开。CamCraft 会拒绝导入，而不是给出一个带有孔洞、却没有任何提示信息指明该孔洞的模型。

**解决方法。** 在 CAD 程序中修复或重新导出该实体。

### STEP 导入因顶点偏离其边而被拒绝

**含义。** 修复之后，实体的端点间隙仍大于导入限值。如果文件未声明公差，该限值为 0.001 mm；如果文件声明了公差，则采用该公差，但限定在 0.001 到 0.01 mm 之间。拒绝信息会说明所用的限值，并给出间隙值以及间隙最大的顶点的坐标（单位为毫米），例如 `vertex (40.000000, 40.000000, 60.500000) mm`，以便在 CAD 程序中找到它。

**解决方法。** 在该顶点处修复模型，或重新导出模型。

现在读取某些文件时遇到的问题比以前少。当内核在某个面上生成的曲线因舍入误差而在距该面的边极近处提前终止时（圆角半径上的 Fusion 椭圆边），实体不再被拒绝。如果文件中的曲线边偏离其所在曲面，并且文件声明了公差，则可以在其边间隙允许的范围内，用比所要求公差更宽松的公差再划分一次网格。这样得到的模型保真度降低，各项检查也会按此对待它；即使这样仍无法划分网格的文件会被拒绝，提示信息会指明所要求的公差。现在，取消 STEP 读取时，即使正在为一个有很多边的面生成曲线，也会停止。

### 模型 '<model>' 提示 `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**含义。** 模型已加载以供查看，但某个封闭的 STEP 壳在划分网格后缺少部分壁面。模型页面和导入状态会指明该孔洞。该模型上的每道工序都会在后处理时被拒绝，因为针对它的任何过切检查都不可信。

**解决方法。** 重新导出模型，或导入一个完好的 STL。提高面片预算可以改善曲面过于粗糙的问题，但不能解决这里缺失壁面的问题。刀具刀体和夹具的导入仍会拒绝此类壳，而不会以不完整的状态加载它们。

### `unsupported file type: <ext>`

**含义。** CamCraft 读取 STEP、STL 和 OBJ 文件；此扩展名不属于其中任何一种。

**解决方法。** 将模型导出为 STEP（最佳，可保留精确曲面）、STL 或 OBJ。

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**含义。** IGES 文件（`.iges`、`.igs`）和原生 CAD 文件（例如 `.sldprt`、`.f3d`、`.ipt`、`.iam`、`.catpart`、`.prt`、`.3dm`、`.sat`）会被拒绝，提示信息中会指明该格式：CamCraft 没有读取这些文件的功能。桌面应用在 **Settings > Tools and import** 中有一行 **cadmpeg program**，用于指定将原生文件转换为 STEP 的转换程序，但目前还没有任何原生格式通过它进行转换。在浏览器版本中，这些文件同样会在导入开始之前被拒绝。

**解决方法。** 在 CAD 程序中将模型重新导出为 STEP。

### `model exceeds the import limit`

**含义。** 模型的面片数超过了一次导入所能容纳的数量。

**解决方法。** 导出较粗的网格，或导出 STEP 文件（导入时会按面片预算进行三角化）。

### `imported mesh contains non-finite coordinates`

**含义。** 文件中有一个坐标不是数值，因此该模型不可信。

**解决方法。** 在 CAD 程序中修复或重新导出模型。

### `the STEP file states no length unit`

**含义。** STEP 文件的单位上下文中没有长度单位。CamCraft 不会按猜测的单位读取模型，因为一旦猜错，零件尺寸就会出现 25.4 倍的偏差（过大或过小）。

**解决方法。** 在桌面应用中，在导入时显示的 **Length unit** 询问中选择单位。脚本或 MCP 客户端需将 `units` 设置为 `"mm"` 或 `"in"`，然后重新导入该文件。对于刀柄或夹具，应在声明单位的情况下重新导出文件。CamCraft 不会保存所选答案：下次导入该文件时（包括链接文件更改后随之进行的导入），会再次询问。

### `the file states two length units (<a> mm and <b> mm per unit)`

**含义。** 某个 STEP 文件声明了多个长度单位，且它们互不一致。CamCraft 会拒绝导入，而不去猜测零件的尺寸比例。

**解决方法。** 以单一长度单位重新导出 STEP 文件。如果以英寸为单位的文件导入后尺寸相差 25.4 倍（过小或过大），说明导出时未声明单位：请在模型页面上检查尺寸，然后以毫米为单位重新导出。

### 加工网格被拒绝或重试

加工网格是过切检查所读取的曲面。如果实测的网格与模型的偏差超过所要求的公差，CamCraft 会将弦长减半后重试一次，保留全部验收检查，并在网格报告中记录更细的弦长。样条面和旋转面上的偏差通过正交投影测量，并且偏差上界覆盖采样点之间的曲面，而不仅仅是采样点。偏差上界仍超过公差的网格会被拒绝，提示信息中会指明它。应重新导出面形更简单的模型；只有在零件允许时，才可接受更宽松的公差。

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**含义。** 为了不超出面片预算，STEP 模型的三角化比通常的上限更粗，模型页面会说明这一点。

**解决方法。** 如果需要更严格的检查，在模型页面上提高 **STEP facet budget**，然后重新导入。如果某个面达到了细化求值上限，或某个曲面形状的面无法测量，提高预算无济于事：应重新导出模型，或导入 STL。

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**含义。** 该工序的安全检查需要比所导入模型更精细的模型，因此后处理被阻止，而不会在未经判定的情况下放行。一种相关的提示以 `imported too coarsely to verify; re-import with a larger STEP facet budget` 结尾。另外两种提示会指明其原因：`imported too coarsely to verify because a face hit the refinement evaluation cap` 和 `imported too coarsely to verify because a curved face could not be measured`。经过编辑、撤销以及保存到项目文件后，该原因仍随模型一起保留。

**解决方法。** 按提示信息操作。对于一般形式的提示，用更大的 **STEP facet budget** 重新导入模型，然后重新生成。对于达到求值上限或曲面形状的面未能测量的情况，提高预算无济于事：应从 CAD 程序中重新导出模型，或导入 STL，然后重新生成。

## 车削

### `Facing needs a turning insert, '<tool>' is a <kind>`

**含义。** 某道车削工序指定的刀具不是车削刀片。对于轮廓粗加工、轮廓精加工、倒角、锥度车削和多道车削，提示信息也以同样的措辞开头。

**解决方法。**在该工序的“几何”选项卡上选择一把车削刀片。

### `the part's axis of revolution is not the lathe spindle: ...`

**含义。**零件倾斜，或偏离主轴中心线，因此按后处理输出的程序车削时，会切削出锥度或偏心。消息中会给出倾斜量和偏移量。

**解决方法。**按消息提示，将零件的轴线与世界坐标系 Z 轴对齐，并将工件坐标系移到主轴上，然后重新生成。

### `a Plasma Profile operation cannot be posted through a lathe post`（探头工序同样适用）

**含义。**车床后处理器会让工件按刀具的转速旋转，因此非车削工序会被错误地写出。以 `a <kind> operation would be posted on the work spindle` 开头的消息是针对铣削工序的同一种拒绝。

**解决方法。**使用该工序所属机床的后处理器进行后处理；若机床带有 C 轴动力刀具，则按此方式切削；或者抑制该工序。

## 等离子

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**含义。**该工序的刀具不是割炬。

**解决方法。**选择一把割炬刀具；其直径即割缝宽度。

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**含义。**某个等离子工序没有刀具路径，因此切削顺序检查和割缝检查没有可判定的对象。

**解决方法。**选中该工序，单击 **生成**，然后重新进行后处理。

### `the 3D stock sim does not run for plasma`

**含义。**这不是故障：报告说明，割炬由等离子规则（切削顺序、割缝交叉等）判定，而不是由 3D 毛坯仿真判定。

**解决方法。**无需处理；如果等离子规则拒绝该程序，后处理器会指明问题。

## 报告问题或请求新功能

打开状态栏上 **调试信息** 旁边的 **报告问题**。输入简短的标题，然后选择 **Report a bug** 或 **Request a feature**。CamCraft 会在浏览器中打开一个预先填好的 GitHub issue。标题、诊断信息以及 bug 或 enhancement 标签均已填好。请补充发生的情况和复现步骤，然后在 GitHub 中提交该 issue。仅打开浏览器并不会替你提交。

同一按钮还会请求截取整个应用程序窗口，并将截图复制到剪贴板。请将图片粘贴到 GitHub issue 的描述中。状态行会确认复制成功，或报告未收到截图。请先查看尚未关闭的 issue，避免重复提交。如果 CamCraft 无法读回窗口图像，状态行会如实说明，而不会一直停留在复制状态。完整的文字报告会保留。

## AI 助手连接设置

从 **视图 > 面板** 打开 **AI 助手**。选择 **Provider** 和 **模型**。桌面版支持 Anthropic、OpenAI（ChatGPT 模型）、Gemini 和 Ollama。面板中的所有本地预设均使用 Ollama。面板没有端点输入字段。其他运行时和外部代理请参阅 [AI 指南](../../automate/ai/)。云服务密钥首先从 `ANTHROPIC_API_KEY`、`OPENAI_API_KEY` 或 `GEMINI_API_KEY` 读取，其次从操作系统钥匙串读取。使用面板中的 **Set API key...** 可将密钥保存到操作系统钥匙串；密钥不会保存在项目或首选项中。

**仅离线**（位于 **Settings > AI**）在多次运行之间保持记忆，且只允许本计算机上的环回端点。要使用云服务提供商，请将其关闭。非本机的纯 HTTP 端点会被拒绝。这里只是连接方面的简要指引；完整的设置步骤请参阅 [AI 指南](../../automate/ai/)。

## 尚未涵盖的内容

本页尚未收录线切割和电火花成形加工的拒绝消息。如果遇到此处未列出的消息，请[报告该问题](https://github.com/NeoTech/Camcraft/issues)，并附上消息文本，如有可能，还请附上项目文件。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
