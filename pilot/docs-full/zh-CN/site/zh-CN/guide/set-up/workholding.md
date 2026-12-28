+++
title = "装夹与夹具"
description = "虎钳、底板、附件、卡盘和导入的夹具，以及各项检查如何处理它们。"
weight = 2
aliases = ["guide/workholding/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

夹具是机床绝不能撞上的钢件。CamCraft 将其纳入碰撞检查：后处理关卡实时读取夹具，因此会撞上虎钳钳口或夹紧件的刀具或刀柄，会在任何内容完成后处理输出之前被拒绝，并在消息中点名。对装夹进行建模，校验结果才值得信赖。夹具永远不会被加工；以夹具为来源的工序会被拒绝。

下述所有内容都在浏览器中该装夹的 {{ <icon name="tree-fixture" /> }} **夹具** 节点上添加（每个装夹各有自己的节点），每次放置或编辑都是一个撤销步骤。每项操作还有对应的 MCP 工具，在各类别下列出。

## 内置虎钳

**Add built-in vise…** 打开一个对话框，其中有尺寸（钳口宽度）列表和 **5-axis self-centering** 列表。标准虎钳有一个固定钳口和一个活动钳口；自定心虎钳的两个钳口向其中心夹紧，因此毛坯居中放置。**Place** 将虎钳放到机床上，并使其适配该装夹的毛坯：放置前，对话框会显示虎钳的落位位置和钳口张开的距离，或提示该装夹还没有毛坯（并提供 **打开毛坯页面**）。勾选 **拟合毛坯** 后，**绕 Z 旋转（偏航）** 接受四分之一圈的旋转（`0`、`90`、`180` 或 `270` 度），使钳口沿 Y 或 X 方向夹紧；如果在当前旋转角度下毛坯过宽，而旋转 90 度即可容纳，拒绝消息会指出该旋转角度。

在虎钳所在行上，**卡爪开口** 配合 **设置开口** 用于编辑开口，**打开至毛坯** 使活动钳口合拢至贴紧毛坯。MCP：`add_builtin_vise`（当 `fit_to_stock` 为 true 时可带可选参数 `turn_deg`）、`set_vise`。

## 附件

**Add accessory…** 可添加垫铁、1-2-3 块、阶梯垫块、压板夹具或软钳口，每一种都由少量尺寸生成，这些尺寸以后可以编辑。MCP：`add_accessory`、`set_accessory`。

软钳口可以从九种标准规格预设之一开始：4 x 2 x 1 和 4 x 1.5 x 1 的 4 in 钳口，5.2 x 2 x 1 的 5 in 钳口，6 x 2 x 0.75、6 x 2 x 1、6 x 2 x 1.5 和 6 x 2.5 x 1 的 6 in 钳口，以及 8 x 3 x 1 和 8 x 3 x 1.5 的 8 in 钳口（长 x 高 x 厚，单位为英寸）。该列表只是为了方便，并非供应商目录。钳口还记录其螺栓中心距、螺钉（最多 40 个字符的纯文本）和材料（`aluminum` 或 `steel`）。螺栓中心距必须为正值，且小于钳口宽度。目前没有任何功能读取该材料。MCP `add_accessory` 接受 `preset`；`add_accessory` 和 `set_accessory` 接受 `bolt_centres`、`screw` 和 `material`。旧项目加载后保持不变。

![内置六英寸虎钳将毛坯夹持在垫铁上，面铣和轮廓铣削刀具轨迹避开钳口](../../../images/guide/workholding-vise-toolpath.png)

同一对话框还可添加车床卡盘：3 爪卡盘、4 爪卡盘或弹簧夹头卡盘。勾选 **拟合毛坯** 后，卡盘夹紧该装夹的圆形毛坯，卡盘端面位于毛坯底面处；当毛坯为圆形时，该复选框打开时即为勾选状态。卡爪卡盘还有两个选项：

- **Grip**：**Outside**（卡爪向内夹紧工件）或 **Inside (in a bore)**（卡爪向外撑入工件的内孔；夹持直径即该内孔，卡爪从该直径向内延伸）。内撑夹持按位置放置，因为毛坯并未说明其内孔。
- **Step height** 和 **Step depth**：阶梯卡爪。工件坐落在台阶上，因此适配后的卡盘端面位于毛坯下方一个台阶高度处。使用无台阶的普通卡爪时，两项均保留为 0。

## 夹具底板与模块化虎钳

**Add fixture plate…** 可添加网格（工装）底板：尺寸、孔间距、首孔偏移和螺纹。网格上的位置按电子表格单元格的方式命名。底板所在行提供 **Add mod vise pair…**：一个固定钳口块和一个可调钳口块，用螺栓固定在所选的网格孔上，并带有 **放置成对**。**Edit jaw block…** 中有 **设置数值** 和 **重新拟合毛坯**。导入的底板可以检测其网格。内置底板绘制为实体（孔被填实），这对各项检查而言偏于安全。MCP：`add_fixture_plate`、`set_fixture_plate`、`add_mod_vise_pair`、`place_on_plate`、`detect_plate_grid`、`get_plate_grid`。

## 导入的夹具与库

**Import fixture…** 将网格或 STEP 文件读取为夹具。供应商模型的处理步骤（单位检查、方向、放置）见[供应商夹具页面](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md)。**Save fixture to library…** 将夹具保存到库中（替换同名条目前会先询问），**Insert from library…** 将已保存的夹具放置到另一个装夹或文档中。MCP：`add_fixture`。

库窗口在顶部显示库文件，按钮固定在底部栏中。**保存夹具到库** 为该装夹的每个夹具提供一个复选框，还有 **放置依据** 选项（**模型原点** 或 **底部中心**）和可选的 **Note**。**从库插入** 列出已保存的夹具及其面片数和备注，并接收夹具在装夹中放置位置的基准（X、Y、Z 和三个旋转角）。**Replace in the library** 和 **Delete from the library** 确认提问会在窗口上方弹出：删除操作会修改库文件，且无法撤销。按 Enter 不会回答任何一个提问；请单击 **Replace** 或 **删除**，按 Cancel 或 Escape 则保留窗口，仅关闭提问。

在夹具所在行上使用 **放置…**（X、Y、Z 和偏航）或 **Locate part…** 放置夹具，后者将零件的面或顶点与夹具的面或顶点进行装配约束（一到三个装配约束，例如底面、钳口和挡块）。如果放置后零件或毛坯位于夹具内部，会给出警告，指出两者的名称以及重叠处附近的一个点。这只是警告而非拒绝，因为虎钳通常是按名义零件尺寸以闭合状态绘制的。

## 车削装夹

卡盘可以是内置附件（见上文），也可以是导入的夹具或库中的夹具。卡盘随零件转动，因此不要勾选 **固定（不随工件转动）**。尾座或工作台则应勾选，它们在回转轴转动零件时保持静止，并在机床坐标框架中进行检查。

车床或车铣（动力刀具）装夹在装夹页面上还有 **Workholding max rpm**（**应用转速** / **清除转速**），即卡盘或弹簧夹头的额定最高转速。该上限按以下方式执行：

- 恒切削速度（G96）被限制为机床、刀具和装夹三者最高转速中的最低值。
- 超过该上限的恒转速（G97）工序会在后处理时被拒绝，绝不会悄悄限速：该切削是按此转速规划的，因此需要自行修正。
- 在 C 轴上转动工件（动力刀具）时，按机床的 C 轴速率对照该上限进行判定。

MCP：`set_workholding_max_rpm`。

车床刀柄实体还会对照该装夹的装夹装置进行判定：随零件转动的卡盘卡爪，以及静止不动的钢件，例如尾座或中心架。当绕 X 转动工件的第 4 轴进行分度时，后处理器会检查旋转中的工件是否避开回转轴所安装的面以及沿该轴的固定夹具。一旦发生撞击，后处理会被拒绝，并在消息中点名；回转间隙检查无法读取的静止钢件，会被点名列为未判定。

## 雕铣机与等离子切割机

CamCraft 没有真空吸附工作台或栅条的模型。对于雕铣机上的平板料，[板材任务](@/guide/check-and-post/machines.md) 规定板材、Z 零点的位置（板材顶面或垫板）、切入垫板的切穿余量以及夹紧件安全间隙。夹具是需要避开的钢件，因此螺钉或夹紧件可以建模为导入夹具或附件夹具，并且不会有任何功能替用户固定板材。

## 当毛坯更改时

夹具只会向毛坯贴合一次。之后更改毛坯的尺寸或位置时，它不会移动。如果此时虎钳、垫铁、底板、垫块或卡盘与毛坯之间出现间隙或嵌入毛坯，Issues 卡片会指出是哪一个以及偏差多少，并且后处理被阻止。请按 **Seat on the stock**；如果没有任何东西承托零件而由钳口夹持，请按 **Part hangs here**。当毛坯已完全移出唯一的虎钳或离开唯一的垫块时，该行给出距离：请重新将夹具贴合到毛坯，或将其移到那里。无法在新毛坯上闭合的卡盘（例如用于矩形方料时）同样会阻止后处理：请使用合适的卡盘或毛坯，或用导入的夹具表示实际的卡爪。导入或绘制的夹具的支承面在此不作检查：请自行检查。

## 相互叠放的夹具

在机床上，垫块或虎钳立在其下方的物体上。当模型显示零件下方的某个夹具与其下面的夹具之间有间隙时，下面那个在机床上的实际位置比模型中高，切削可能触及它。此时后处理被阻止："is modelled 2.000 mm over fixture ... and stands on nothing"（建模位置高出某夹具，下方没有任何支承）。**Issues** 显示同一行。请用 **放置…** 修正高度。如果机床上确实也存在该间隙，请按 **Gap is right**。该答复仅对这个距离有效：出现其他间隙时会再次询问。当网格的面过多而无法读取时，提示信息会指出每个未判定的夹具：请在确认之前将这些高度与机床进行比较。最低的夹具立在工作台上，无需答复。仅挂在底板上的销、螺栓或螺母不承载任何东西：此时提示信息说该夹具仅靠在它上面（"rests only on"），而它并未被表明有支承（"which is not shown to stand"）。只有平坦且水平的接触才算数。圆棒料、V 形块或楔块只在一条线或斜面上接触（"touches ... on a line or a slope only"），或显示一个距离，即使其高度正确也是如此：请将其与机床进行比较，然后按 **Gap is right**。下方有空隙的压板不作判定。MCP：`confirm_fixture_gap`。

## 第二次装夹

勾选 **沿用毛坯与工件坐标系** 后，**新装夹** 会复制毛坯和工件坐标系；请重新放置该副本，以描述重新夹紧的状态。如果某个装夹的毛坯来源是先前装夹的剩余部分，则它会对照沿用的该实体来读取自身的夹具。如果虎钳钳口或夹紧件位于先前装夹保留下来的材料内部，则会被拒绝：该装夹的夹具 "stands inside the stock carried from"（位于沿用自先前装夹的毛坯内部），因此请移动夹具或重新检查夹持方式。

**拟合毛坯**、**打开至毛坯** 以及垫铁、卡盘和模块化虎钳的拟合也使用该沿用实体。当第一个装夹加工顶面、第二个装夹将零件翻面时，虎钳位于已铣面一侧的下方，钳口闭合在两者之间的部分上。如果先前装夹的某个工序已过期，拟合会被拒绝，提示信息中会指明该工序：请先生成它，或按位置放置虎钳。

此类装夹中的内置虎钳必须位于该毛坯处。零件必须放在虎钳底面上，或放在立于底面的垫铁上，并且两个钳口都必须接触零件。否则，Issues 卡片会说明问题所在以及偏差多少，夹具检查不通过，后处理被阻止。有两种答复：

- **Seat on the stock** 将虎钳连同垫铁一起移动并闭合钳口，记为一个撤销步骤。在您按下之前，任何东西都不会移动。
- **Part hangs here** 表示没有任何东西承托零件，由钳口在此高度夹持，例如因为您取出了垫铁。它只涉及高度。当毛坯、钳口、垫铁或虎钳改变时，CamCraft 会再次询问。

在没有虎钳的情况下放在底板、垫块或垫铁上的零件，必须接触其中之一。底板上的压板或挡块不改变这一点。软爪钳口的定位槽底面也算数。CamCraft 目前还不检查夹具立在什么之上：当虎钳或垫块位于底板上方且存在间隙时，后处理会提示您检查这些高度。

当先前装夹将零件从其框架上切离时，只有带零件的那一块被夹持。框架仍在该装夹的毛坯中：请为该装夹指定其自身的毛坯，以便在框架原来所在处夹紧。导入虎钳的支承面不作检查，后处理会对此作出说明。请将模型与机床进行比较，然后按 **I checked the seat**：该行消失，直到毛坯、零件或夹具发生变化。在先前装夹中经过切削的、平放的圆棒料采用同样的答复，因为其圆弧侧面的位置只能精确到约半毫米。偏差更大的情况会阻止后处理，并给出距离。MCP：`seat_fixture`。

用于第 2 道工序的软爪是第二个装夹中的附件。参见[装夹](@/guide/set-up/setups.md)。

## 常见拒绝情况

| 所做操作 | 看到的内容 | 解决方法 |
|---|---|---|
| 刀具或刀柄碰到夹具 | 检查关卡给出的问题行 `<operation>: <hit>`，指明相应的移动和被撞的钢件 | 移动夹具，或更改刀具轨迹或刀具 |
| 某个夹具无法判断（网格不封闭） | 按夹具的包围盒来判断，结果会偏向于判为碰撞 | 修复网格，或接受按包围盒判断 |
| 把夹具放到了零件或毛坯内部 | 警告：零件 "would sit inside the fixture"（会位于夹具内部），或毛坯 "would sink into the fixture"（会陷入夹具） | 重新放置，或重新配合 |
| 后处理时夹具被绘制在零件内或未切削的毛坯内 | 夹具被绘制在零件或毛坯内部（"is drawn inside"），并给出一个点 | 将夹具放到其在机床上的实际位置，或修正其尺寸、模型或毛坯 |
| 后续装夹的夹具被绘制在先前装夹可能已切除过的毛坯内 | "not checked for steel inside the work"（未检查工件内部是否有钢件），并指出夹具和毛坯 | 确认夹具位于毛坯已被切除的位置 |
| 卡盘卡爪位于沿用装夹的毛坯内部 | 夹具 "stands inside the stock carried from" 先前的装夹（夹具位于从先前装夹沿用来的毛坯内部） | 移动夹具 |
| 夹具建模时下方有间隙 | 夹具建模位置高出另一夹具且下方无支承（"is modelled N mm over fixture ... and stands on nothing"） | 修正高度，或在 Issues 中按 **Gap is right** |
| 在先前装夹铣平毛坯的支承面一侧之前就拟合了虎钳 | "the stock that 'NAME' leaves starts N mm over its floor"（该装夹留下的毛坯起始位置高出虎钳底面） | Issues 中其所在行上的 **Seat on the stock** |
| 拟合虎钳后更改了毛坯 | "the stock starts N mm over the parallels"（毛坯起始位置高出垫铁），或 "a jaw stands N mm off the stock"（某个钳口与毛坯之间有间隙） | Issues 中其所在行上的 **Seat on the stock** |
| 在先前工序已过期的装夹中进行拟合 | 先前装夹留下的毛坯未知（"is not known"） | 生成该工序，然后重新拟合 |
| G97 超过卡盘的额定转速 | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm"（以 N rpm 旋转工件，超过装夹 'NAME' 的装夹最高转速 M rpm） | 降低刀具的转速，或填写卡盘的真实额定值 |
| C 轴旋转超过额定值，或未给出 C 轴速率 | "turns the work on the C axis ... over setup 'NAME''s workholding maximum"（在 C 轴上旋转工件……超过装夹 'NAME' 的装夹最高转速），或 "the machine states no C rate"（机床未给出 C 轴速率） | 填写卡盘的真实额定值或机床的 C 轴速率 |
| 修改了导入夹具的开口 | "is not a built-in vise (an imported fixture has a fixed shape)"（不是内置虎钳（导入的夹具形状固定）） | 按实际要用的开口建模，或使用内置虎钳 |
| 限值低于 1 rpm 或超出上限 | "a workholding maximum must be at least 1 rpm"（装夹最高转速不得低于下限） | 输入真实的额定值 |

## 不写入

软钳口切削和尾座顶尖在 CamCraft 中没有专门的模型。刀具伸出长度短于虎钳深度时，只会表现为刀柄或刀具撞上钳口，而不会另有专门的提示信息。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
