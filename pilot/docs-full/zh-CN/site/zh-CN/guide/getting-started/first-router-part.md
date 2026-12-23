+++
title = "第一个雕刻机零件"
description = "在 Sienci AltMill 4x4（grblHAL）上为板材零件编程，并为 RichAuto DSP A11 车间雕刻机准备输出文件。"
weight = 5
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本指南使用 CamCraft 的 **Sienci AltMill 4x4** 机床配置和内置的 **grblHAL** 后处理器（`assets/posts/grblhal.cps`），逐步讲解一个板材 CNC 雕刻任务：从毛坯设置到经过检查的 `.nc` 文件，并附有针对手持式 **RichAuto DSP A11** 雕刻机的车间注意事项。

仓库中的配套项目：`examples/first-router-part.camproj`（`140 × 100 × 12 mm` 的支架板，居中放置在 `200 × 160 × 12 mm` 的板材毛坯上）。可以在应用中用 **打开** 打开它，也可以按照 [CLI 指南](@/guide/automate/cli.md) 以无界面方式运行：

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## 分步演练：从 2D 图纸到雕刻机程序

以下各节详细讲解配套项目中的零件。同样的步骤适用于任何按 2D 图纸切削的板材零件：

1. **设置板材和机床。**加载所用的雕刻机机床（例如 **Tormach 24R** 或 **Sienci AltMill 4x4**），在 **毛坯** 页面上设置与板材厚度和尺寸相符的 **Box** 毛坯，然后将 2D DXF 轮廓导入到毛坯顶面。
2. **切削外形，并用连接筋固定。**在外轮廓链上添加一个 **2D Contour** 轮廓铣削工序，选择一把平底立铣刀（例如 `EM-0400-2FL`），然后在 **走刀** 选项卡上设置 **连接筋数量**、**连接筋宽度** 和 **连接筋高度**，使零件在最底层走刀时仍固定在板材上。当 `Tab count` 大于 `0` 时连接筋即启用，没有单独的开关。点击 **生成**，并在视口中检查刀具轨迹。
3. **后处理并空切。**点击 **后处理**，为数控系统写出 G 代码文件。切削材料之前，务必先在垫板上方进行一次空切试运行。

## 机床、板材毛坯和角点 G54

1. **选择雕刻机配置和后处理器。**打开机床选择器，选择 **Sienci AltMill 4x4**（`X ±1260 mm`、`Y ±1248 mm`、`Z ±170 mm`，主轴 `1200–24000 RPM`）。将后处理器设为 **grblHAL**（`grblhal.cps`）。关于 CamCraft 如何将雕刻机归入 `mill` 机床类型进行建模，请参见[机床](@/guide/check-and-post/machines.md)。
2. **定义板材毛坯（`Setup > Stock`）。**在 `140 × 100 × 12 mm` 模型周围使用 `200 × 160 × 12 mm` 的 `Box` 毛坯。这样四边各留出 `30 mm` 的压紧边距，可在 MDF 垫板上使用周边夹具、黄铜螺钉或双面胶带固定。
3. **如果夹具靠近切削部位，请对其建模。**CamCraft 目前还没有专门用于雕刻机的垫板、真空吸附工作台或夹具生成器，请将实际使用的夹具作为夹具对象建模（参见[装夹](@/guide/set-up/workholding.md)），或者让退刀高度安全地高于紧固件头部。
4. **设置角点零点偏移（`G54`）。**在 **设置 > 原点** 中，将 `G54` 放在板材毛坯的**左前上角**（文档坐标中的 `X = -100`、`Y = -80`、`Z = 12`）。在后处理生成的 G 代码（`G54`）中，所有 X/Y 坐标在 `0..200 mm × 0..160 mm` 范围内均保持为正值。切削深度相对于板材顶面为负值：轮廓铣削到达 `-12 mm`，钻头为钻穿而下到 `-14.803 mm`（即在 `12 mm` 毛坯下方，让全直径部分超出 `1 mm`，再加上 `118°` 钻尖所需的 `1.803 mm`）。这与放置在板材上的角点 Z 对刀板或零点对刀块相匹配。关于工件坐标系方向的更多信息，请参见[单位和坐标](@/guide/reference/units-and-coordinates.md)。

## 刀具选择（平底立铣刀和钻头）

打开 **设置 > 刀具**，添加两把目录刀具：

- **平底立铣刀（`EM-0600-4FL`）：**直径 `6 mm`，圆角半径 `0 mm`，刃长 `15 mm`，柄部直径 `8 mm`，`9500 RPM`，进给 `1800 mm/min`。平底端可用同一把刀具切削型腔底面和外轮廓。进行轮廓切削之前，务必将可用刃长与板材厚度进行比较：此处 `15 mm` 的刃长足以切过 `12 mm` 板材并留有余量，而 `18 mm` 的板材则会使较粗的 `8 mm` 柄部抵在未切削的毛坯侧壁上，并因可达范围不足而被拒绝。
- **钻头（`DR-0600`）：**`6 mm` 麻花钻（刃长 `18 mm`，`7500 RPM`，进给 `620 mm/min`），用于加工四个 `Ø6.2 mm` 角部安装孔。麻花钻在铣削切削使零件松动之前先钻出通孔。

加工干燥的木材、MDF 或胶合板时，在每个工序中将冷却液设为 **Coolant = Off**，使后处理器不会开启大流量冷却液（`M8`）。参见[刀具](@/guide/set-up/tools.md)和[装夹](@/guide/set-up/setups.md)。

## 切削顺序和工序

按由内向外的顺序排列工序，使周围的板材一直将零件牢固保持到最后一刀切削（参见[工序顺序](@/guide/check-and-post/order-of-operations.md)和[2D 工序](@/guide/operations/operations-2d.md)）：

1. **`Drill1`（Drill 选项卡 > Drill）。**在板材仍完全完整时，在 `router-part` 上点击 **检测孔**，填入四个通孔。将 **循环** 保持为 `Auto`（当设置了 `4 mm` 的啄钻深度时，`grblhal.cps` 会输出用于折断切屑的 `G73` 啄钻），安全距离 **Clearance** 设为 `Top of stock + 15 mm`，退刀高度 **Retract** 设为 `Top of stock + 5 mm`，冷却液设为 **Coolant = Off**。检测到的通孔在 `12 mm` 毛坯下方包含全直径部分超出的 `1 mm` 钻穿量（另加 `118°` 钻尖的 `1.803 mm`）：后处理输出的孔底位置为 `G54` 中的 `-14.803 mm`（第一个孔为 `G73 X53 Y50 Z-14.803 R0 Q4 F115`）。运行钻孔之前，请检查该深度。
2. **`2D Pocket1`（2D 选项卡 > Pocket）。**使用 `EM-0600-4FL`，拾取 `50 × 30 × 4 mm` 中央凹槽的底面。采用 `Waterline` 策略，进刀方式 **Entry = Helix**（螺旋线半径 `1.2 mm`），行距 `3 mm`，每层切深 `2 mm`，下刀进给 `400 mm/min`，冷却液设为 **Coolant = Off**。
3. **`2D Contour1`（2D 选项卡 > Contour，最后执行，带连接筋）。**拾取 `router-part` 的外侧底边链，并使用同一把 `EM-0600-4FL` 平底立铣刀，这样 `Drill` -> `Pocket` -> `Contour` 只需手动更换一次刀具（`T1 M6` -> `T2 M6`）：
   - 保持 **Side = Outside**，刀具补偿保持 **In computer**（`G40`）。
   - 将 **顶** 设为 `Top of stock (0 mm)`，**底** 设为 `Bottom of stock (0 mm)`，**每层切深** 设为 `4 mm`（三层深度走刀：`-4`、`-8`、`-12 mm`）。
   - 在 **走刀** 选项卡上设置连接筋：**`Tab count = 4`**、**`Tab width = 8.0`**、**`Tab height = 3.0`**。在最后的全深度走刀中，刀具会在外周跨过四个 `8 mm` 连接筋，使加工完成的支架仍固定在板材上，而不会松脱后撞向刀具。

## 仿真、检查安全间隙并后处理生成 `.nc`

点击 **仿真**，拖动进度依次查看 `Drill1` -> `2D Pocket1` -> `2D Contour1`，然后检查 **偏差**：

- 校验过切数为 `0`，并确认外周的四个连接筋仍与外围板材废料相连。
- 在尖锐的 `90°` 型腔角落内，会有 `3 mm` 的小内圆角未切到（这是 `6 mm` 圆形立铣刀留下的多余材料，不是过切）。
- 检查轮廓铣削（`G54` 中 Z `-12 mm`）和钻穿（Z `-14.803 mm`：在 `12 mm` 毛坯下方，全直径部分超出 `1 mm`，再加上 `1.803 mm` 钻尖）两者的安全间隙。确认垫板允许切入到该深度，并确认在贯穿整个切削深度的过程中，所有螺钉和其他紧固件都避开钻孔和轮廓铣削的刀具路径。

点击 **后处理**（选中 **grblHAL**），写出 `first-router-part.nc`。有效的程序以 `grblhal.cps` 的公制文件头开始，在每个 `T<n> M6` 之前通过 `G53 G0 Z0` 抬刀，运行 `G54`，对 `Drill1` 执行 `G73` 啄钻，对 `2D Pocket1` 采用螺旋进刀，对 `2D Contour1` 执行带连接筋的外周走刀，并以 `G53 G0 Z0` / `M30` 正常结束（且不输出 `G43`、`G49` 或 `%` 行）：

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## 雕刻机常见的拒绝情况

在写出 `.nc` 文件之前，有多道安全关卡保护雕刻机任务（参见[后处理与校验](@/guide/check-and-post/posting.md)和[拒绝信息参考](@/guide/reference/refusals.md)）：

- **`G41` / `G42` 刀具补偿：**`grblhal.cps` 会拒绝 Control 或 Wear 补偿，并在提示信息中指明该项（`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`）。请保持选择 **In computer**。
- **刚性攻丝（`G84`）：**`grblhal.cps` 会拒绝 `G84` 攻丝循环（`rigid tapping (G84) is not in grblHAL's G-code set`）。
- **缺少安全距离高度或退刀高度 / `AfterOperation::Home`：**`grblhal.cps` 会拒绝未指定安全距离平面或退刀平面的工序，也会拒绝工序之后的 `Home` 动作。
- **主轴转速限制：**高于 `24000` 的 RPM 值（或负值、非有限值）超出 `Sienci AltMill 4x4` 的主轴转速范围，会被拒绝。
- **grblHAL 上的探测：**探测工序会被 `grblhal.cps` 拒绝。
- **柄部可达范围与工作台 / 夹具碰撞：**深度超过可用 `flute_len` 而柄部更粗的深切削，或者与夹具发生碰撞、超出 Z 轴限制的刀具轨迹，都无法通过校验，并会阻止后处理。

## 配备 RichAuto DSP A11 的车间雕刻机

CamCraft 为 **RichAuto DSP A11** 提供专用的 `richauto.cps` 后处理器。它写出公制 `.mmg` 文件。Laguna 和 Grizzly 的机床配置尚未随软件提供；请为所用雕刻机配置并检查机床文件。上文的 grblHAL 程序不是 RichAuto 程序。

RichAuto 后处理器默认每个程序使用一把刀具。要在一个程序内手动换刀，需要启用 `ReadT` 后处理选项、将手柄设为 Read T，并使用声明了手动换刀的机床文件。请按照公开的 RichAuto DSP A11 OEM 操作手册中的以下控制器准备规范操作：

- **U 盘格式化（`FAT16` / `FAT32`）和 `8.3` 文件名：**将 USB 闪存盘格式化为 **`FAT32`**（或 `FAT16`；`2–8 GB` 的盘通常最可靠，避免使用 exFAT 或 NTFS），每个文件都必须使用严格的 **`8.3`** 大写 ASCII 文件名，且不含空格（例如 `DRILL1.MMG`、`MILL1.MMG`、`PART01.MMG`）。大于几百 KB 的程序，应在按下启动之前从 `U-Disk` 复制到 DSP 内部存储器（`512 MB`），以免 USB 断开导致切削中途运动停滞。
- **校验 `G Code Setup`（`MENU -> Auto Pro Setup -> G Code Setup`）：**
  - 设置 **`AbsCntr = Off`**，以使用增量圆弧圆心（`I`/`J`，与 `G91.1` 一致），而不是将 `I`/`J` 解释为圆心的绝对坐标；后者会使小圆弧错误地变成大范围扫过的整圆。
  - 切削毛坯之前，对照雕刻机的接线检查 `Read F`、`Read S`、`CodeHead`、`Read/Ign T`、`Read/Ign G54`、`Ign G49` 和 `Ign G40`。
- **校准 Z 轴对刀块（`C.A.D Thickness`）：**用卡尺以毫米为单位测量铝制或黄铜对刀块的高度，并将该精确数值保存到 **`MENU -> Machine Setup -> C.A.D Thickness`** 中。点动 X 和 Y 轴到板材的左前角（`G54` `(0, 0)`），按 **`XY→0`** 设置 X/Y 工件原点。**`ORIGIN/OK`** 用于返回现有的工件原点，并不设置原点。参见 [RichAuto A11 OEM 手册第 2.3 和 5.4.1 节](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf)。将对刀块平放在刀头下方的板材表面上（如有需要，接上接地夹），然后按 **`ON/OFF + MENU`** 自动设定 Z 零点（或用纸片试塞对刀，手动设定 Z 零点）。
- **使用默认后处理设置时，每把刀使用一个 `.mmg` 文件。**在 CamCraft 中抑制另一把刀具的工序，选择 RichAuto DSP A11 后处理器，为每把刀具后处理生成一个**单刀具**文件：`DR-0600` 对应 `DRILL1.MMG`，然后 `EM-0600-4FL` 对应 `MILL1.MMG`。在工件上方进行**空切**之前，检查程序和手柄设置中的工件原点和安全距离是否符合预期。在一个程序内手动换刀的条件见上文。

## 截图清单

可以使用无界面方式截取 UI。以下指南图片仍需截取并检查：

- 毛坯方块（`200 × 160 × 12 mm`）、支架模型和左前方的 `G54` 原点
- `2D Pocket1` 在中央凹槽内的螺旋斜坡进刀和同心等高走刀
- `2D Contour1` 外周刀具路径，显示最后一次走刀上的四个 `8 mm` 连接筋
- 带连接筋的成品支架的 `Simulate` + `Deviate` 材料去除视图

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
