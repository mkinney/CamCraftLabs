+++
title = "术语表"
description = "CamCraft 各术语的含义（采用应用中的用词），以及介绍每个术语的指南页面。"
weight = 2
aliases = ["guide/glossary/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

每个条目说明 CamCraft 如何使用该术语，并链接到深入介绍它的指南页面。术语按英文字母顺序排列。

**Adaptive.** Milling 2D 中的一种铣削工序类型，以自适应走刀对某一区域进行粗加工；同时也是 3D Pocket 挖槽策略之一。参阅[工序](@/guide/operations/_index.md)。

**能力。**`.cps` 后处理器在其清单中声明的掩码：1 表示铣削，2 表示车削。未声明掩码的后处理器按不支持车削处理，因此 CamCraft 从不猜测某种方言支持什么。参见[后处理](@/guide/check-and-post/posting.md#post-processors)。

**结转毛坯。**一个装夹加工后留下的材料。后续装夹可以用它代替原始毛坯作为毛坯来源，使校验和残料加工能看到已经去除的材料。新建装夹时还可以从当前活动装夹沿用毛坯和零点偏移。参见[装夹](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup)。

**碰撞。**撞到夹具的移动。后置处理会检查整个程序是否有碰撞，只要有移动撞到夹具，就拒绝写出该程序。参见[后处理](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written)。

**CL 数据。**刀位数据（Cutter location data）：任何后置处理将其转换为 G 代码之前，由 CAM 生成的中性刀具位置列表。参见[从模型到机床](@/guide/model-to-machine.md#the-five-steps)。

**方言。**数控系统特有的 G 代码风格，由后处理器脚本写出。Post 页面按名称提供各种方言。参见[后处理](@/guide/check-and-post/posting.md#post-processors)。

**空运行。**不进行实际切削地运行程序（空切），以便安全地发现报警和错误的移动。参见[从模型到机床](@/guide/model-to-machine.md#at-the-machine)。

**Dutchman。**一个独立的转换器，用于将原生 CAD 文件转换为 SolidCraft 设计（`.sc`）。它不属于 CamCraft。参见[从模型到机床](@/guide/model-to-machine.md#design-files-native-and-neutral)。

**生成。**计算工序的刀具轨迹并进行检查。如果生成时无法得到安全的刀具路径，则会停止，并给出消息指明出问题的设置或几何，且绝不会留下不完整的刀具路径。参见[工序](@/guide/operations/_index.md#generating)。

**过切。**程序切削进模型内部之处，从零件上被切除的材料。后置处理会拒绝存在过切的程序，Deviate 会显示过切的位置。参见[解读拒绝信息](@/guide/reference/refusals.md#common-post-refusals)。

**刀柄。**夹紧刀具的刀柄。刀柄轮廓可在刀具编辑器中绘制，或从刀柄库中选取；碰到零件的刀柄会在该工序上标记为警告。本指南的详细说明见[刀具与刀具库](@/guide/set-up/tools.md#holders-and-profiles)。

**刀柄本体。**刀柄的本体，即其前端上方、由刀具编辑器的 Body 选项卡绘制的部分。它与刀柄的其余部分一样，会对照零件进行检查。参见[刀具与刀具库](@/guide/set-up/tools.md#imported-and-modular-tool-bodies)。

**动力刀具。**车床或车铣机床刀塔中的驱动刀具。当刀具路径给出主轴 C 角度时，即为动力刀具加工：S 指令驱动动力刀具，工件仅在 C 轴上转动。参见[装夹](@/guide/set-up/setups.md#machines)。

**MCP。**模型上下文协议（Model Context Protocol）。`camcraft-cli mcp` 将 CamCraft 作为 MCP 服务器提供，使 AI 代理能够以无界面方式驱动它，所用的可撤销命令与窗口使用的相同。参见[后处理](@/guide/check-and-post/posting.md#headless-posting)。

**车铣。**在 CamCraft 中，指还能用动力刀具进行铣削的车床（多任务车削中心），通常借助 C 轴，因此可在一次装夹中完成铣削和车削。Setup 组上的 Mill-turning 会同时显示铣削和车削两类工序组。内置机床为 `millturn.mch`（Multitasking 5-axis）。同一个词有时也用来指在铣床上车削，那是另一种装夹方式：见相应条目。参见[装夹](@/guide/set-up/setups.md#machines)。

**模型。**描述零件的导入 3D 网格、STEP 文件或 SolidCraft 设计（STL、OBJ、STEP、`.sc` 或 `.solidcraft`）。使用 **File > Import model…** 导入。参见[首次运行](@/guide/getting-started/first-run.md#a-first-toolpath)。

**原生文件。**CAD 程序自有的文件（`.f3d`、`.sldprt`），带有可编辑的特征历史。CamCraft 无法打开它：请导出 STEP，或用 Dutchman 转换。参见[从模型到机床](@/guide/model-to-machine.md#design-files-native-and-neutral)。

**工序。**一个加工步骤：一把刀具、一个待切削区域以及切削方式，在其 Geometry、Heights、Passes、Lead in / Lead out、Feeds 和（少数类型具有的）Machine 选项卡上设置。参见[工序](@/guide/operations/_index.md)。

**零件。**正在加工的实物。模型描述它，它从毛坯中切削出来，Deviate 将加工后的毛坯与它进行比较。参见[首次运行](@/guide/getting-started/first-run.md#a-first-toolpath)。

**后处理器。**即后置处理器：一个将工序转换为某一数控系统的 NC 程序的 `.cps` 脚本。装夹可在 Post 页面上选择其后处理器，或用 **Load post (.cps)** 加载自己的后处理器。参见[后处理](@/guide/check-and-post/posting.md#post-processors)。

**保真度降低。**以比导入器承诺的更粗的网格导入的 STEP 模型。模型页面会对其作出标记；对于无法担保的判定结果，程序关卡会拒绝后处理，直到以更高的 STEP 面片预算重新导入模型为止。参见[首次运行](@/guide/getting-started/first-run.md#a-first-toolpath)。

**拒绝。**CamCraft 不执行它无法保证安全的操作。被拒绝的后处理、更改或生成不会写出任何内容，并会说明原因；这不是崩溃。参见[解读拒绝信息](@/guide/reference/refusals.md)。

**残料。**先前工序之后仍未切除的材料，后续工序和残料加工以它为基础进行。**边框余料** 将视图移到未切削情况最严重的位置。参见[工序](@/guide/operations/_index.md#checking)。

**装夹。**零件在一台机床上的一种固定方式，包括其毛坯、零点偏移、机床、后处理器、夹具、刀具和工序。参见[装夹](@/guide/set-up/setups.md)。

**工艺卡。**针对一个装夹的文本页面，按换刀顺序列出其刀具，并给出切削长度、快速移动长度和预计时间。工艺卡由 **导出工艺卡…** 写出；后处理不会写出。参见[装夹](@/guide/set-up/setups.md#setup-sheets)。

**单程序段。**数控系统的一种模式：运行一行后即等待。这是逐步执行新程序的安全方法。参见[试切验证](@/guide/fundamentals/proving-out.md)。

**过期。**刀具轨迹与其输入不再一致的工序：生成之后，模型、毛坯、刀具、零点偏移或工序自身的设置发生了更改。过期的工序会阻止后处理，直到重新生成为止。参见[工序](@/guide/operations/_index.md#generating)。

**每层切深。**沿刀轴方向每次走刀的切削深度，是 Passes 选项卡上的一项设置。参见[工序](@/guide/operations/_index.md#the-settings-tabs)。

**行距。**相邻走刀之间的横向距离，是 Passes 选项卡上的一项设置。在提供 Auto 的工序类型中，Auto 按残脊规律计算。参见[工序](@/guide/operations/_index.md#the-settings-tabs)。

**伸出长度。**从刀尖到刀柄前端面的长度：即刃部加柄部，显示在该刀具的刀柄轮廓上。参见[刀具与刀具库](@/guide/set-up/tools.md#holders-and-profiles)。

**毛坯。**用于切削出零件的原始坯料：长方体、圆柱体或某个模型的副本，通过 Setup 组上的 **毛坯** 设置。校验和仿真会对它进行切削。参见[装夹](@/guide/set-up/setups.md)。

**加工余量。**留在零件上、供后续工序去除的材料，在 Passes 选项卡上以 **留量** 设置。参见[工序](@/guide/operations/_index.md#the-settings-tabs)。

**刀号。**程序调用的 `T` 编号（也称刀套号）。它必须与机床上该位置装入的刀具一致，也必须与数控系统刀具表中该刀具所在的行一致。参见[刀具与刀具库](@/guide/set-up/tools.md)。

**刀具偏置。**刀具的实测长度（`H`）和半径（`D`），按刀号存储在数控系统中。参见[从模型到机床](@/guide/model-to-machine.md#at-the-machine)。

**刀具主轴。**带动刀具旋转的主轴，有别于装持卡盘的工件主轴。铣削后处理器的 S 指令驱动它。参见[装夹](@/guide/set-up/setups.md#machines)。

**刀具轨迹。**工序生成并缓存在该工序上的刀具移动。**刀路** 一次显示所有已缓存的刀具轨迹。参见[工序](@/guide/operations/_index.md#generating)。

**在铣床上车削。**将铣床当车床使用：零件在铣床主轴中旋转，车刀固定在工作台上，每把刀具都有各自的零点偏移。有些车间也称之为“车铣”，但它不是 CamCraft 的 Mill-turn 类型（车床上的动力刀具）。CamCraft 在铣床装夹上为此提供零件装在主轴上的模式，只能通过 MCP 设置。目前尚不检查弹簧夹头前端和工作台上相邻刀具的碰撞：请自行检查这些安全间隙。

**校验。**写出程序之前对整个程序进行的检查：仿真毛坯没有过切，没有任何移动撞到夹具，也没有任何移动超出所挂载机床规定的限值。参见[后处理](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written)。

**WCS。**编写程序所用的工件坐标系。每个装夹拥有一个工件坐标系，后处理器将其标记为 G54 至 G59。参见[装夹](@/guide/set-up/setups.md#work-offset)。

**零点偏移。**WCS（工件坐标系）在毛坯上的放置位置，通过 Setup 组上的 **原点** 设置。从零点偏移量起的高度读取该装夹的偏置。参见[装夹](@/guide/set-up/setups.md#work-offset)。

**工件主轴。**车床或车铣机床上装持卡盘的主轴。车削段在该主轴上开始；超过装夹的卡盘额定值的恒转速（G97）速度会被拒绝，而不是被限制到上限。参见[装夹](@/guide/set-up/setups.md#machines)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
