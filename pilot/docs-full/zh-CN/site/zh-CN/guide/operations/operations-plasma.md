+++
title = "等离子切割"
description = "等离子仿形（轮廓切割）工序：割缝、切削方向、引导、小孔、所需的等离子工作台和后置处理器，以及最可能遇到的拒绝信息。"
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

本页是[工序](@/guide/operations/_index.md)功能区 **等离子** 组中 **等离子仿形** 和 **中心冲点** 的参考说明。关于各选项卡本身以及单击会拾取什么，请参见该页面；关于拒绝信息的一般含义，请参见[解读拒绝信息](@/guide/reference/refusals.md)。

长度单位为 mm（英制文档中为英寸），进给单位为 mm/min（in/min）。

蓝色表示工序的行程；橙色虚线表示接近和退刀；灰色表示工件。这些示意图不是生成的 NC 刀路，也没有比例。

## 机床、刀具和后置处理器

**等离子工作台。**等离子轮廓需要一个以等离子工作台为机床的装夹，例如内置的 **Tormach 1300PL**；铣床、车床或车铣（动力刀具）机床会被拒绝（"a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"（等离子轮廓工序属于等离子切削加工；该装夹的机床不是等离子工作台，请先装载等离子工作台））。反过来，等离子工作台也不接受其他类型的工序（"... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)"（该装夹的机床是等离子工作台，只能进行等离子切削工序，即等离子轮廓））。

**割炬。**刀具是等离子割炬，其直径就是割缝宽度。其他任何刀具都会被拒绝（"a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"（等离子轮廓要装的是等离子割炬，其直径就是割缝宽度））；割炬不指定 rpm（"a plasma torch turns no spindle - its rpm must be 0 ..."（等离子割炬不驱动主轴，其转速必须为零））。

**等离子后处理器。****Tormach PathPilot Plasma** 后处理器用于等离子工作台，且仅用于等离子工作台。机床检查对照工作台判定 X/Y 行程和进给，并拒绝主轴指令字、倾斜或旋转的移动，以及超过工作台可装载数量的刀具。Z 轴是割炬升降机构：穿孔高度和切削高度由数控系统设定，因此不判定切削深度和 Z 行程，3D 毛坯仿真也不对割炬运行。切穿改由后处理关卡处的等离子规则判定（见下文）。

## 等离子轮廓

<!-- catalog:examples:start -->
**示例案例**

暂无目录案例。
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![割炬行程俯视图：从穿孔点出发，沿引导线和钢板外轮廓移动。](../../../operation-paths.svg#PlasmaProfile)

等离子轮廓需要一个起点和一个退出点。穿孔位于落在起点上的进刀引导线处。退刀引导线和割炬关闭位于退出点处。如果所选对象无法满足某条等离子规则，则会被拒绝，并指明其名称。

<a id="stored-torch-recipes"></a>

### 存储的割炬配方

等离子割炬可以按材料和确切的板厚存储切削数据配方。每个配方注明其切削进给和割缝。它还可以包含切削高度、穿孔高度和转移高度、穿孔延时、熔池跳跃百分比和暂停时间、电流、电弧电压、穿孔能力以及板边起割标志。可选值留空表示采用控制器自身的数据表；不提供也不推算任何切削参数表数值。

配方通过项目、刀具库或 MCP 刀具定义录入。刀具编辑器会保留配方，但目前还没有配方编辑器。**存储的配方目前还不会设置工序参数、刀具轨迹或后处理输出。**请继续显式设置工序参数或控制器的数据表。

有问题的配方会被拒绝，并指明刀具名称。厚度、割缝和进给必须为正值。材料与厚度组合重复的条目会被拒绝。板厚超过注明的穿孔能力时，必须从板边起割。仅凭材料绝不会选中某个厚度配方，也不会使用厚度最接近的配方。

### 工序设置

**用途：**从平板上切出零件：每个轮廓一次切穿切削，割缝向废料侧偏移，采用圆弧引导线，先切孔、再切使零件脱离板材的外形，小孔则在中心附近穿孔并以较慢速度切削。

**选择对象：**在“几何”选项卡上选择要切削的闭合轮廓和开放线段。不做选择时，切削模型的贯穿轮廓投影。闭合轮廓在切削时割缝位于废料侧；开放线段沿其中心线切削，没有割缝侧，也没有引导线。

| 选项卡 | 设置项 | 默认值 |
|---|---|---|
| 几何 | 割缝宽度 | 割炬：割炬直径 |
| 几何 | 补偿 | 在计算机中（偏置刀路）；或在数控系统中（G41/G42） |
| 几何 | 方向 | 外轮廓顺时针、孔逆时针；或反向：外轮廓逆时针、孔顺时针 |
| 高度 | 安全距离（割炬关闭） | 毛坯顶面上方 25 |
| 高度 | 板顶面 / 板底面 | 模型顶部 / 模型底部 |
| 高度 | 穿孔高度 / 切削高度 | 控制器（留空） |
| 走刀次数 | 小孔直径上限 | 32 |
| 走刀次数 | 小孔进给 | 65 % |
| 走刀次数 | 过烧量 | 0 |
| 走刀次数 | 用连接筋固定 | 关 |
| 进刀 / 退刀 | 导入长度 / 导出长度 | 5 / 3 |
| 进给 | 切削进给 / 穿孔延时 | AutoFS（留空：采用控制器的材料表） |

**割缝。**刀路是割炬中心的轨迹：割炬点燃状态下的每段移动都在废料侧与零件相距半个割缝。**In control** 按零件外形带 G41/G42 进行后处理输出，由数控系统对其进行偏置；它要求直线引导线的长度至少等于割缝半径。

**方向。**默认情况下，外轮廓按顺时针切削，孔按逆时针切削，使电弧切出的垂直切边落在零件上，斜切边落在废料上。**Reversed** 将两者对调，刀路中会注明这一点。

**引导线。**废料侧的圆弧。如果零件旁边没有足够空间容纳引导线，引导线会被缩短，刀路会指明该情况（"lead-in shortened to ... mm - the stated ... mm found no room beside the part"（进刀引导线已缩短，因为零件旁边没有容纳设定长度的空间））。空间检查沿整条引导线逐弦进行，因此绝不会穿过位于引导线两点之间的狭窄相邻零件：引导线会被缩短；如果任何长度都放不下，则会被拒绝，并指明其名称。同样的检查也适用于水射流和激光的引导线、小孔进刀引导线和穿孔线。

**小孔。**直径小于 **小孔直径上限** 或小于板厚 1.5x 的孔，从靠近孔中心处沿引导线切入，不使用退刀引导线（改为由 **过烧量** 越过起点继续切削），并以切削进给的 **小孔进给** 进行切削。

**连接筋。****用连接筋固定** 会留下宽度为 **连接筋宽度** 的未切削缺口，将零件固定在板内，使其无法翘起碰到割炬。**Automatic tabs** 在每个外轮廓上均匀布置指定数量的连接筋，或每隔一个指定间距布置一个连接筋，并避开尖角。按间距布置时，两个连接筋之间的任何一段切削都不会长于该间距：如果某个连接筋必须移离拐角，CamCraft 会多加一个连接筋。连接筋位置作用于距其 X、Y 最近的轮廓。轮廓覆盖设置为距其指定点最近的轮廓单独指定自动连接筋，或指定不设连接筋。带连接筋的轮廓分段切削：割炬在每个连接筋处熄弧，越过后重新引弧，并使用直线引导线。位于小孔上，或位于带起点或退出点的轮廓上的连接筋会被拒绝，并指明其名称。每个切段采用其所属轮廓的引导线长度，引导线覆盖设置也包括在内；会越过连接筋的引导线样式将改为与切削方向垂直布置。采用板边起割时，每个切段各自从板边外起割；如果从板边出发的任何直线刀路都无法到达某个切段，该切段会被拒绝，并指明其名称。

**抑制单个自动连接筋。**当某个轮廓带有自动连接筋时，“走刀”选项卡的连接筋行会显示 **Suppress an automatic tab**。为它指定一个点：缺口中点距该点最近、且距离在连接筋宽度加割缝半径以内的自动连接筋会被省去，其他连接筋保持原位。**Remove suppressed tab** 会撤销该点。未指向任何自动连接筋的点、指向同一连接筋的两个点、非有限值的点，以及在没有自动连接筋的工序上进行抑制，都会被拒绝，并指明其名称。MCP `edit_operation` 用 `{"tabs": {"suppress": [[x, y]]}}` 设置该列表，用空列表清除它。

**移动自动连接筋。** **Automatic tabs start offset**（位于“走刀”选项卡，当某个轮廓带有自动连接筋时显示）将每个轮廓的第一个自动连接筋从该轮廓最长边的中点起，沿切削路线按逆时针方向移动该距离。其他连接筋按相同间距依次排列，数量不变。偏移量沿轮廓循环计算，各连接筋仍像以前一样避让尖角或手动连接筋。0（默认值）表示连接筋布置在原来的位置。非数值、负值、大于 100000 mm 的值，以及在没有自动连接筋时设置偏移，都会被拒绝，并指明其名称。MCP `edit_operation` 用 `{"tabs": {"start_offset": 10}}` 设置它。

**拐角环和过切。**使切削方向转过设定角度或更大角度的每个外角，都可以在废料中增加一个三角形或圆弧形的环：切削沿直线越过拐角，在废料中转向，再回到下一条边上，这样割炬就不会在拐角处的零件上减速和暂停。**过切**使每个闭合轮廓越过其起点继续切削；退刀引导线从过切终点引出。两者都通过 MCP 设置（`corner_loops` 带 `min_angle`、`size` 和 `shape`，以及以 mm 为单位的 `overcut`）；“走刀”选项卡不显示它们。每个环都会对照按割缝半径外扩后的零件及其相邻零件进行检查。放不下的环会被缩小（总共尝试四次，首先尝试设定尺寸），刀路备注中会说明；如果每次尝试都放不下，该工序会被拒绝，并指明其名称。刀路备注给出所布置各环的最大可达范围：请对照板边和夹具进行核对。使用 **In control** 补偿时，这两项都会被拒绝。带连接筋的轮廓不加环，也不过切；小孔不加环（小孔保留 **过烧量**）。等离子退出点必须位于过切终点处或其之后。

**刀路规则和动作点。**“走刀”选项卡和“进刀 / 退刀”选项卡上的行用于显示和编辑沿切削路线改变进给的规则。每条规则是一个开关行；仅在开关打开时显示其下属各行，进给系数显示为切削进给的百分比。

- **Lock THC on small holes** 在小孔上锁定割炬高度控制器。
- **Corner rule:** 角度小于 **Corner under angle** 的拐角以 **Corner feed** 进给切削，范围从拐角前的 **Corner before** 到拐角后的 **Corner after**，可选用 **Corner THC lock**。**Corner dwell**（默认关闭）使点燃的割炬在每个这样的拐角处暂停 **Corner dwell time** 所设的时间，0.001 到 60 s。Tormach PathPilot 等离子后置处理器在该处写入 `G4 P<seconds>`；无法写入暂停的后置处理器会拒绝它，并指出其名称。拐角暂停不能与拐角环（corner loops）同时使用。
- **Cut end rule:** 一次切削最后 **Cut end distance** 长的一段以 **Cut end feed** 进给运行，可选用锁定。
- **Lead-in rule**（导入/导出选项卡）：导入段以 **导入进给** 运行，可选用锁定。
- **Action points:** **Add action point** 给出一个点 (X, Y)、一个长度、一个进给系数、一个 THC 锁定和一个可选的信号名称（A-Z、0-9、`_`）。该点作用于切削路径上距其位置最近的一段，作用范围为其长度。最多保留 256 个点；**Remove action point** 删除一个点。

这些规则要求使用计算机的割缝偏置，而不是 G41/G42。Apply 将它们作为一次可撤销的编辑提交。

**高度和进给。**在钢板顶面一次切穿；没有深度分层。留空的高度、进给和穿孔延时交由控制器决定（AutoFS）；填写的值必须为正数（"a stated feed must be positive - leave it blank for the controller's"（填写的进给必须为正数，要使用控制器的值请留空））。

**等离子规则。**生成刀路时，凡割炬点燃状态下割缝会到达零件的移动，以及割缝永远无法到达的边，都会被拒绝。在后置处理关卡，切削顺序和切削交叉会导致拒绝；割缝交叉和翘起（tip-up）会发出警告，并在该行中指明：

- "contour C...: move ... would carry the kerf into the part near X... Y...（轮廓 C...：移动 ... 会使割缝在 X... Y... 附近进入零件）
  - refused"（已拒绝）；
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf"（轮廓 C...：在 X... Y... 附近，割炬始终无法进入距零件边缘一个割缝宽度以内；比割缝（... mm）窄的槽、缺口或键槽会被偏置直接跨过而不被切削；请将其加宽到超过割缝宽度，或使用更窄的割缝）；
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed"（切削顺序：轮廓 C... 排在包围它的轮廓 C... 之后切削；孔在其外轮廓之后切削（或岛在其孔之后切削），会切入已经脱离的零件）；
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut"（切削交叉：轮廓 C... 的切削与轮廓 C... 的切削相交，割缝贯穿已经切好的零件）；
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf"（割缝交叉：轮廓 C... 进入距轮廓 C... 的切削一个割缝宽度以内，割炬高度控制器可能扎入敞开的割缝）。

这两种警告不会阻止后置处理。校验会将每条警告列为一个 `plasma_kerf_crossing` 或 `plasma_tip_up` 类型的检出项，并带有 `blocks_post: false`。同样的文字也出现在该工序的警告中。后置处理前请阅读这些警告：校验结果无问题并不表示没有等离子警告。

**常见的拒绝消息：**"plasma profile: no contour to cut"（等离子轮廓：没有可切削的轮廓）；"picked contour ... crosses itself - a cut path cannot cross its own kerf"（拾取的轮廓自相交：切削刀路不能穿过自身的割缝）；"picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around"（拾取的轮廓没有面积（长度为零或共线的环），没有可环绕切削的对象）；"control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm"（数控系统补偿需要长度不小于割缝半径的直线进刀段，数控系统在该段上建立偏置；同时给出实际进刀长度）；"the clearance plane (...) must stand above the cut plane (...)"（安全间隙平面必须高于切削平面）；"plasma profile: the plate's bottom (...) stands above its top (...)"（等离子轮廓：钢板底面高于其顶面）。

## 中心冲点

<!-- catalog:examples:start -->
**示例案例**

暂无目录案例。
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![俯视图：打标头位于每个小圆的中心，每个中心有一个标记，大圆内没有标记。](../../../operation-paths.svg#CenterPunch)

中心冲点在每个因过小而无法干净穿孔的孔的中心打标记。之后由钻头按标记加工。该工序不做任何切削。

- **Geometry.** 拾取圆，或使用模型：模型外形中的每个封闭圆都是候选对象。**最小直径** 和 **最大直径** 构成一个范围。直径在该范围内的圆在其中心打一个标记。其他圆和其他轮廓不打标记。如果没有任何圆在该范围内，该工序会被拒绝，并指出其名称。
- **Dwell.** 每个标记的暂停时间，从 0.001 s 到 60 s。
- **Mark with.** **Torch** 使割炬在暂停时间内点火：后置处理器写入 `M200`、`M209 P<dwell>`、`G15`、`G16` 和 `M205`，没有切削移动。**Marking head** 使用机床的第二个头。该头在机床文件中声明（见[机床](../../check-and-post/machines/)）。后置处理器将割炬移到标记位置减去该头偏置量的位置，并写入该头的开启代码、`G4 P<dwell>` 及其关闭代码。割炬不点火。

请将中心冲点放在其所在装夹的各切削工序之前。程序按树中的顺序进行后置处理。排在等离子轮廓之后的中心冲点会在后置处理关卡被拒绝，并指出其名称：切削已使零件脱离，之后再打标记不安全。

机床检查会在计入该头偏置量的情况下，判断每个标记处割炬所到的位置。使割炬超出 X 或 Y 行程的标记会被拒绝，并指出其名称。机床文件中未声明的打标头同样会被拒绝，并指出其名称。

水刀和激光装夹暂时没有此工序。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
