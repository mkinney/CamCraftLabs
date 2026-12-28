+++
title = "键盘与鼠标"
description = "Windows、Linux 和 macOS 上的所有键盘快捷键和指针手势。"
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页列出 CamCraft 目前绑定的按键和指针手势。每一行都已对照代码核对过。这些按键使用平台的命令键：Windows 和 Linux 上为 Ctrl，macOS 上为 Cmd。如果某一行写的是 **Control**，则在所有平台上都指实体 Control 键，而不是 Cmd。未列在表格中的内容见[尚未绑定](#not-bound-yet)。

## 文件与编辑

| 操作 | Windows/Linux | macOS |
|---|---|---|
| 新建文档 | Ctrl+N | Cmd+N |
| 打开模型 | Ctrl+I | Cmd+I |
| 打开项目 | Ctrl+O | Cmd+O |
| 保存 | Ctrl+S | Cmd+S |
| 另存为 | Ctrl+Shift+S | Cmd+Shift+S |
| 后处理程序 | Ctrl+P | Cmd+P |
| 退出 | Ctrl+Q | Cmd+Q（应用菜单中的 Quit 效果相同） |
| 撤销 | Ctrl+Z | Cmd+Z |
| 重做 | Ctrl+Y 或 Ctrl+Shift+Y | Cmd+Y 或 Cmd+Shift+Y |
| 复制所选工序 | Ctrl+C | Cmd+C |
| 粘贴已复制的工序 | Ctrl+V | Cmd+V |
| 删除所选项目 | Delete | Fn+Delete（向前删除键；未在实际硬件上验证） |
| 提交键入的值（参数字段和 STEP 面片预算字段） | Enter | Enter（Return） |

当文本字段占用键盘时，新建、打开、保存、后处理、退出、复制、粘贴和删除均不起作用，因此键入字母绝不会打开对话框。撤销和重做在任何位置都有效。

当库、编辑器、设置或提示窗口（例如刀具库）打开时，会更改窗口后方文档的按键（Delete、Copy、Paste、Ctrl+G、Ctrl+M、F、P 和 I）同样不起作用，状态行会说明是哪个窗口占用了该按键；File 类按键（New、Open、Save、Post、Quit）仍然有效。

## 窗口与提示框

Escape 关闭层叠窗口中最上层的窗口：**Tips**、**Keyboard shortcuts**、**Panel setups**、**Set API key** 输入框及类似窗口。按一次只关闭一个窗口，绝不会关闭它下面的窗口；当有提示框打开时，Escape 暂不起作用。关闭 **Set API key** 输入框不会存储任何内容。

对于要求作出决定的提示框，Enter 绝不会作出应答。在**未保存的更改**中，点击**保存**、**不保存**或**取消**；在覆盖提示框中，点击**另存为**、**Overwrite** 或**取消**。Escape 和关闭按钮等同于**取消**。

## 工序

| 操作 | Windows/Linux | macOS |
|---|---|---|
| 生成所选工序 | Ctrl+G | Cmd+G |
| 仿真 | Ctrl+M | Cmd+M |
| 搜索命令（在文本字段之外） | S | S |

## 视图

| 操作 | Windows/Linux | macOS |
|---|---|---|
| 缩放以显示整个场景 | F | F |
| 切换透视投影和正交投影 | P | P |
| 将视图转动 15 度 | 方向键：Left、Right、Up 或 Down | 相同 |
| 将视图转动 90 度 | Shift 加方向键 | 相同 |
| 以视图中心为基准，按 1.25 倍放大或缩小 | PageUp 或 PageDown | 相同 |
| 测量特征：启用或关闭（在文本字段之外） | I | I |
| 增大界面缩放比例 | Ctrl+Plus 或 Ctrl+Equals | Cmd+Plus 或 Cmd+Equals |
| 减小界面缩放比例 | Ctrl+Minus | Cmd+Minus |
| 重置界面缩放比例 | Ctrl+0 | Cmd+0 |

## 视口中的鼠标操作

| 操作 | Windows/Linux | macOS |
|---|---|---|
| 旋转视图 | 按住左键拖动（移动超过 4 px 后生效），或按住中键拖动 | 相同。中键拖动需要鼠标有中键 |
| 平移 | 按住右键拖动 | 相同 |
| 缩放 | 按行或按页滚动的鼠标滚轮，朝光标位置缩放（见下文的滚轮设置） | 相同 |
| 拾取（选择模型，或在相应模式下选择面、边或顶点） | 左键单击且不拖动 | 左键单击且不拖动 |
| 通过视图罗盘切换到标准视图 | 左键单击某个轴的端点（再次单击切换到相反一侧） | 相同 |
| 通过视图罗盘缩放以显示全部 | 左键单击**主页** | 相同 |
| 通过视图罗盘旋转视图 | 在罗盘上拖动 | 相同 |

滚轮设置位于 **Settings > Navigation** 中鼠标映射的下方：

- **Reverse zoom direction**：默认关闭。它会反转滚轮、捏合和拖动缩放的方向。选择 **SolidWorks** 映射时，该映射会自动开启此项。
- **Zoom to the cursor**：默认开启。关闭时以视图中心为基准缩放。
- **Mouse wheel zoom speed**：默认 1.00x，范围为 0.25x 到 4.00x。它按比例缩放滚轮每一格的缩放量。
- **Smooth wheel zoom**：默认开启。关闭时，每一格的缩放在一帧内完成。

仅当指针位于视图上方、没有任何字段或控件占用键盘焦点、且没有打开任何菜单或弹出窗口时，方向键以及 PageUp 和 PageDown 键才起作用。正在播放的仿真会占用方向键。打开的仿真会占用 PageUp 和 PageDown。

“旋转视图”和“平移”这两行是 CamCraft 自己的鼠标映射，也是默认映射。要更改中键和右键的功能，请打开 **Settings > Navigation** 并选择一种 **Mouse mapping**：Fusion、Onshape、SolidWorks、Creo、CATIA、NX、Inventor、Alias、Maya、Blender、Tinkercad、OpenSCAD、FreeCAD 或 HFSS。此列表与 SolidCraft 的相同，因此两个程序可以使用同一种映射。列表下方的文字说明鼠标的功能，视图中的提示行也随映射而变化。在每种映射中，左键拖动都用于旋转视图，除非该映射在按住 Shift 或 Alt 时为这一拖动指定了其他操作。该选择按用户保存，而不是保存在项目中。

Orbit（旋转视图）、Pan（平移）和 Zoom（缩放）按钮用于为**实体鼠标**锁定一个工具。该工具接管用任意鼠标键进行的拖动。直接触控和精确式触摸板手势不使用这个锁定的鼠标工具。

在模型模式下单击空白处会清除选择。在视口中单击右键不会打开菜单；它会开始鼠标映射中的右键拖动操作（默认为平移），因此不移动鼠标的右键单击不起任何作用。

## 触摸屏和触摸板

在触摸屏上，轻点用于拾取，单指拖动用于旋转视图，与左键的作用相同。双指可平移视图，捏合则以手势中心为基准缩放。触控手势会一直控制视图，直到最后一根手指抬起，因此抬起一根手指绝不会误触发旋转视图或拾取。

在 Windows 精确式触摸板上，双指移动可平移视图，捏合则朝指针位置缩放。鼠标滚轮仍和以前一样用于缩放。

手势进行过程中，视图中的提示行显示触控或触摸板的操作方式，代替鼠标的操作方式（"Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"（触控：轻点拾取 · 单指旋转视图 · 双指平移 · 捏合缩放））。这些动作只改变视图：它们不是撤销步骤。

锁定的鼠标工具不会改变这些触摸和触控板操作。以行滚动或页滚动方式传入的鼠标滚轮输入，仍执行鼠标的缩放操作。手指在屏幕上时，输入由直接触摸接管，因此合成的滚动事件不会造成第二次平移或缩放。

## 在视口栏中移动和旋转

移动或旋转手柄处于激活状态时，拖动手柄的同时按住 **Shift**，即可按栏中的 **Snap** 步长吸附。初始移动步长为 1 mm；初始旋转步长为 90 度。可根据任务需要更改 Snap。移动距离采用文档显示的单位；角度以度为单位。

如需键入数值，请在视口栏中选择 X、Y 或 Z，输入带正负号的距离或角度，然后按 **Enter** 或选择 **Set**。两组手柄都可见时，请先选择 **移动值** 或 **旋转值**。该值是相对的移动量或转动量，而不是绝对坐标。有效的输入与拖动手柄使用同一个可撤销命令。无效或非有限的输入会被拒绝，零件不会移动。

## 拾取修饰键

在面、边和顶点模式下，在视口中拾取的对象会添加到打开的工序的几何中。普通单击会替换已有拾取。

| 操作 | Windows/Linux | macOS |
|---|---|---|
| 用此对象替换已有拾取 | 单击 | 单击 |
| 将面、顶点或边添加到拾取中 | Ctrl+单击或 Shift+单击 | Cmd+单击或 Shift+单击 |
| 添加一条边；如果该边已被拾取，则将其移除（边模式） | Ctrl+单击或 Shift+单击 | Cmd+单击或 Shift+单击 |
| 拾取该边所在的整个面环（边模式） | 双击该边 | 双击该边 |
| 只拾取一个网格线段，而不是整条链（边模式，边界） | Alt+单击 | Option+单击 |
| 从拾取中移除一条边 | 在已拾取的边上 Ctrl+单击或 Shift+单击 | 在已拾取的边上 Cmd+单击或 Shift+单击 |

这些是 SolidCraft 的选择手势。

在边界中，Ctrl 或 Shift（macOS 上为 Cmd 或 Shift）用于切换拾取状态，双击某条边会沿其所在面环将拾取闭合，Alt 只选取一个线段，按键与上文相同。双击某个面会选取相切面。对已拾取的面或顶点执行 Ctrl、Cmd 或 Shift 单击，会将其从拾取中移除，与边的处理相同。

在 macOS 上，拾取修饰键是 Cmd（该平台的命令键），因此 Control 键仍保留其辅助点按的用途。

## 用选框选择面或边

打开一个工序，然后选择面或边选择模式。按住 Ctrl 或 Shift（macOS 上为 Cmd 或 Shift）并用左键拖动，可将特征添加到该工序的几何中。在与 SolidCraft 共用的鼠标映射中（除 CamCraft 自带映射和 OpenSCAD 外的所有映射），在空白处用左键直接拖动也会画出选框，并且左键不移动相机，与 SolidCraft 相同。在 CamCraft 自带的映射中，左键直接拖动会旋转视图。当另一个几何拾取器处于活动状态时，此手势不可用：在拾取起点/退刀点或任何其他拾取器正在收集时，拖动不会画出选框，也绝不会替换工序的加工几何。

向右拖动可选择完全位于选框内的特征。向左拖动可选择位于选框内或与选框相接触的特征。除非 **Pick through** 已开启，否则隐藏的特征不会被选中。该选择会增加一个撤销步骤。

## 右键菜单

| 操作 | Windows/Linux | macOS |
|---|---|---|
| 浏览器中的工序：其菜单（操作命令和更改类型列表） | 右键单击该行 | 按住 Control 键单击，或双指点按 |
| 浏览器中的模型：用作夹具或停止用作夹具 | 右键单击该行 | 相同 |
| 装夹的工序行：粘贴 | 右键单击该行 | 相同 |
| 功能区的工序按钮：固定或取消固定 | 右键单击该按钮 | 相同 |
| 页面或对话框中的错误消息行：复制消息 | 右键单击该行 | 相同 |

## 屏幕阅读器与字段顺序

工序页面上的每个输入项都有供屏幕阅读器使用的无障碍名称，即其所在行的标签。工序页面的字段按照 Tab 和 Enter 的字段顺序排列。这包括电极丝连接筋数量和锥度角、成形电火花的摇动矢量和圈数、电火花加工条件、去毛刺走刀次数以及最佳负载。

在较窄的属性窗格中（例如 1280 x 720 时），STEP 面片预算的 **Set** 按钮和装夹刀具列表的 **编辑** 按钮仍在可达范围内。

<a id="not-bound-yet"></a>

## 尚未绑定的操作

以下功能目前在应用中没有键盘或鼠标绑定：

- 用 Ctrl 加方向键平移。
- “偏差”和“刀路”的快捷键，或“装夹”组中各命令（装夹、毛坯、原点、刀具）的快捷键。
- 在文本字段之外全选（Cmd+A 或 Ctrl+A）。
- 在默认鼠标映射中：按住 Ctrl、Shift 或 Alt 拖动来平移，或仅用中键平移。其他映射具有这些功能。
- 机床编辑器和刀具形状编辑器中的 Escape 或 Enter。两者都保存着键入的草稿，因此没有任何按键可以应用或丢弃草稿：请使用 **应用**、**恢复为已安装** 或关闭按钮。
- 不拖动的中键单击（不执行任何操作）。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
