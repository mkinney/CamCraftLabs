> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# 在 Milling Machine Simulator 2 中测试

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

游戏 Milling Machine Simulator 2 中有一台 "Five-axis CNC mill"（五轴数控铣床）：一台按 Grob G550 布局设计的卧式铣床。CamCraft 有对应的机床文件，并使用 Fanuc 后处理器为它后处理程序。本指南说明如何后处理程序、如何首次在游戏中运行程序，以及需要检查哪些内容。这项工作对应 issue #7522。请在那里告诉我们看到的情况。

CamCraft 尚未在该游戏中运行验证过。在运行下面的空切套件之前，请将每个程序都视为未经测试。

## 机床

- **机床文件：**机床库中的 `Horizontal 5-axis A/B (G550-style, MMS2)`（`assets/machines/horizontal-ab-5axis-g550style.mch`）。
- **坐标轴：**主轴为卧式，沿 Z 方向。X 为水平方向，Y 向上。工作台装在摆臂上（A 轴，绕 X，-45 至 +225 deg）。回转工作台（B）安装在摆臂上，可无限旋转。
- **在 A0 B0 时工作台朝上。**此时 B 绕竖直线（Y）旋转。在 A90 时，工作台台面朝向主轴。
- **行程：**X 510、Y 825、Z 1350 mm（游戏中显示的数值）。
- **数控系统：**Fanuc 风格的 G 代码，带 5 轴刀具中心点控制（`G43.4`）。程序给出刀具尖端在零点偏移中的位置，数控系统转动 A 和 B 并移动 X、Y 和 Z，使刀尖保持在刀具路径上。游戏在 A0 B0 处设定零点偏移。

未知的数值在机床文件中标记为 EXAMPLE，或者未给出（见 "Open questions"（待解决问题））。

## 在 CamCraft 中设置任务

1. **机床：**为该装夹选择 `Horizontal 5-axis A/B (G550-style, MMS2)`。它的后处理器是 `Fanuc`。
2. **后处理选项：**在 Fanuc 后处理选项（"Behavior"（行为）组）中，将刀具偏置字选项 **Tool offset words** 设为 **Mounted tool**。游戏采用主轴中刀具的长度和半径，因此后处理器输出 `G43`、`G43.4` 和 `G41`/`G42` 时不带 `H` 字，也不带 `D` 字。使用此选项时，后处理器拒绝磨损补偿：游戏应用完整的刀具半径。命令行写法：`--option toolOffsetWords=mounted`。
3. **零点偏移（WCS）：**程序的 X、Y 和 Z 必须与游戏在 A0 B0 时的 X、Y 和 Z 一致。旋转该装夹的工件坐标系，使得：
   - 工件坐标系 X 沿机床 X 方向（面向工作台时从左到右）；
   - 工件坐标系 Y 向上，从工作台台面指向外侧（对于按 Z 向上建模的零件，工件坐标系 Y 即模型的 +Z）；
   - 工件坐标系 Z 从零件指向主轴（水平方向）。

   后处理之前，请在视口中检查工件坐标系的三轴标。这样，零件的顶面在 A90 时即可加工到。在 A0 B0 的 3 轴工序切削零件上朝向主轴的那个面。
4. **原点：**尽可能将工件坐标系原点放在 B 轴线（回转工作台中心）上，例如放在毛坯顶面的中心。CamCraft 自身的分度检查假定 A 和 B 轴线经过原点。`G43.4` 输出不依赖于这一点：游戏使刀尖相对于所设定的零点偏移保持位置。

## 后处理

照常进行后处理，并将程序保存为 `.nc` 文件。该程序：

- 以 `%` 和一个 `O` 号开头，并写入 `G21`（mm）；
- 在第一个倾斜移动之前开启 `G43.4`，并在 `G00`/`G01` 程序段中写入 A 和 B；进给单位为 mm/min（`G94`）；
- 写入机床的 A 和 B 角度（A 为正时工作台台面转向主轴，见 "Open questions"（待解决问题））；
- 允许 B 超过 360 deg：B 从上一个角度沿最短路径转动，因此越过 B 180 的走刀会继续转到 190，而不是转回 -170；
- 在工序之间，用 `G91 G28 Z0` 抬起 Z，并将 A 和 B 转回零点。如果此时 B 位于 270 或 360，则在 Z 抬起的位置将 B 反向转回相应的角度。

遇到以下情况时，CamCraft 拒绝后处理，并指明具体是哪一项：

- A 超出 -45..225 deg；
- 某个切削使 A 或 B 的转动量远大于其刀具轴的变化量。这种情况发生在 A90 附近，此处 B 没有意义：如果刀具路径在刀具沿工作台中心线方向时越过该中心线，B 必须在该处转半圈。请分割刀具路径，或使刀具倾斜、偏离竖直方向；
- 倾斜的固定循环（`G43.4` 下的 `G81`-`G89`）。

## 在游戏中加载程序

将 `.nc` 文件复制到游戏读取程序的文件夹，然后在五轴铣床上打开它。游戏会在其屏幕上显示程序段。

## 第一次安全测试：空切套件

请先使用 `docs/tester-kits/horizontal-ab-5axis-mms2/` 中的程序。这些程序使刀尖与 100 mm 立方体至少保持 10 mm 的距离，绝不切削。请阅读该文件夹的 README，了解每个程序的作用。

1. 将一个 100 mm 立方体放在工作台上，使其中心位于 B 轴线上。使用直径最大 10 mm、长度最大 80 mm 的刀具。
2. 在 A0 B0 处，将 G54 设在立方体顶面的中心。**首次运行时，将 G54 Y 设得比该面高 100 mm。**这样，所有动作都在立方体上方 100 mm 处运行。
3. 如果游戏提供**单程序段**以及**低进给和低快移倍率**功能，请在这些设置下运行 `indexed_faces.nc`。启动下一个程序段之前，先观察每个程序段。
4. 首次运行正常后，将 G54 Y 设回该面上，再运行一次。然后以同样的方式运行 `tcp_cone.nc`。

## 检查内容

- **程序能否加载。**如果游戏拒绝 `%`、`O0001` 行、不带 `H` 的 `G43 Z200.` 或任何其他程序段，请告诉我们。请给出该行内容。
- **+A 方向。**在第一个 `A90.` 程序段处，工作台台面必须转向主轴。如果它向远离主轴的方向转动，请停止：对该游戏而言，机床文件中的 A 符号是错误的。
- **+B 方向。**在 `indexed_faces.nc` 中，`B90.` 程序段将立方体上原本位于 +X 方向（在 A0 B0 时）的面转到主轴处。如果转过来的是 -X 面，则 B 符号是错误的。
- **刀具中心点控制。**在 `tcp_cone.nc` 中，A 和 B 转动时，刀尖必须保持在同一点。在 `indexed_faces.nc` 中，顶面上方的四个正方形（B0、B90、B180、B-90）必须位于立方体的同一位置。
- **B 持续递增。**B 在各侧面的动作中升至 270，在圆锥动作中升至 360。它不得在 180 处折返。
- **无碰撞。**CamCraft 只检查了刀具本体与立方体之间的情况。它不知道摆臂、工作台或主轴箱的形状。当 A 向 -45 和向 90 倾斜时，请注意观察这些部件。

## CamCraft 在此不检查的内容

- `camcraft-sim` 无法读取带有 A 和 B 指令字的程序，因此毛坯仿真不能在这些程序上运行。测试套件中的测试使用自己的模型检查刀具本体与立方体之间的情况。
- CamCraft 的机床检查会判断 A 行程、每个移动的关节分支，以及程序中给出的 X、Y 和 Z（零点偏移中的刀尖位置）。它不判断 `G43.4` 下各滑板的位置：游戏将刀尖换算为滑板位置，而 CamCraft 不知道回转中心在哪里。通过检查的程序在游戏中仍可能超出滑板的可达范围而触及限位。

## 未决问题

请在 #7522 上回答这些问题。每个答案都会改动机床文件，有些还会改动程序。

1. A 轴线相对于机床零点位于何处？B 工作台中心位于何处？工作台台面比 B 中心高多少？
2. 对于 +A 和 +B，工作台分别向哪个方向转动？
3. X、Y、Z（mm/min）以及 A 和 B（deg/min）的快速移动速度和最高进给是多少？
4. 刀具在哪里更换？机床 Z0 在哪里：它是否是远离工作台的退刀位置？
5. 游戏是否会拒绝或忽略 `G43`/`G43.4` 上的 `H` 字以及 `G41`/`G42` 上的 `D` 字？
6. B 的显示值是在 360 deg 处归零循环，还是保留多圈数值（例如 720）？
7. 最高主轴转速是多少？有多少个刀具刀位？
8. 游戏是否接受程序开头的 `%` 和 `O` 号行？

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
