> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://docs.solidcraft.io/guide/design-approach.html>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/design-approach.html>.

> 非官方的 SolidCraft 手册机器翻译试行版（PILOT），仅供评估。未经母语人士审校，也未获 SolidCraft 认可。英文原文具有权威性：<https://docs.solidcraft.io/guide/design-approach.html>。

# 设计是如何建立的

SolidCraft 是参数化的、基于历史的建模软件。您不是直接塑造几何体，而是描述生成它的步骤，由 SolidCraft 根据这些步骤计算结果。更改某一步或某个值，其后的一切都会重新计算。本页说明这一思路以及常用的工作方式。后面的各页详细介绍每个工具；[术语表](../reference/glossary.md)定义了这里用到的大部分术语。

## 一段话说明思路

一个**设计**包含一条**时间线**：由**特征**组成的有序列表。大多数零件从**草图**开始，草图是平面上的 2D 图形，由**约束**和**尺寸**保持其形状。拉伸或旋转之类的特征把草图的封闭区域变成**实体**；后续特征可以对其添加、切除或收尾（孔、圆角、抽壳）。每个尺寸和特征输入都是**参数**，因此可以随时更改某个尺寸，时间线会从第一个用到它的特征开始重建。

```text
sketch (plane + constraints + dimensions)
   └─ feature (extrude, revolve, …)  →  body
         └─ more features (holes, fillets, patterns, shell, …)
               └─ change a parameter  →  the timeline rebuilds
```

## 让设计易于修改的原则

- **抓住设计意图，而不只是形状。**“位于面中心”或“距该边 10 mm”的孔，在零件变大时仍然正确；凭眼睛放置的孔则不然。对重要的内容使用约束和尺寸，并把重要的值命名为参数（在任意数值框中输入 `width = 40`：见[参数与表达式](parameters.md)）。
- **让草图完全约束。**约束不足的草图几何以蓝色绘制，草图面板会显示还剩多少自由度；一旦没有剩余，几何体会变色（默认深色主题中为白色），状态显示为 **完全约束**（见[草图与约束](sketching.md)）。完全约束的草图只会按您指示的方式改变。
- **保持草图简单，让特征去完成工作。**一个矩形加一次拉伸，再加一个圆角，比用一个草图画出圆角轮廓更容易修改。孔、阵列、镜像、圆角和倒角出于同样的原因，都是各自独立的特征。
- **按合理的顺序建模。**先是基础形状，然后是添加和切除的特征，最后是收尾特征（圆角、倒角、抽壳、拔模）。特征依赖于它前面的特征，因此早期的更改会向后波及。
- **在稳定的参照上画草图。**原点平面（XY、XZ、YZ，或 Top、Front、Right）或构造平面，比后来的编辑可能删除的面更不易变化。

## 时间线就是设计

[时间线](ui-tour.md)，即窗口底部的 **历史** 栏，按计算顺序列出每个特征。每个特征都可以编辑（双击）、抑制、重命名，在其所依赖的内容不会移到它后面时可以重新排序，也可以删除；其他特征依赖它时，删除前会先询问。

把**回退标记**向后拖动，可查看设计在较早某一步时的样子。标记之后的特征被保留而不是删除，新特征则添加在标记处。这样就可以在设计的早期添加内容（后面的特征应当使用的草图），而无需重建其余部分。

时间线不是撤销历史：撤销和重做在您做过的操作之间来回移动；时间线则是设计的构成。

## 实体与组件

**实体**是一个相连的实体形状或曲面形状。一个设计可以包含多个实体，特征可以创建新实体、与现有实体合并或切除它们，或与它们求交。

**组件**把实体、草图和构造几何体组合在一起，有自己的原点，并且可以多次放置；每次放置是一个**出现项**。编辑组件会改变它的每个出现项；移动某个出现项只移动那一份副本。**活动组件**（[浏览器](ui-tour.md)中的单选按钮）接收新的草图和特征。

由此得出两种工作方式：

- **一个零件，多个实体。**对于单个零件，或几个相互参照设计的零件，请在一个设计中为实体建模。实体易于创建，也易于相互合并、分割或切除。
- **组件与接头。**当零件是分开的个体（它们会运动、重复出现，或要列入材料清单）时，请把它们做成组件：用 **新建组件**，或用 **由实体创建组件** 把已建好的实体变成组件。然后用**接头**（刚性、旋转、滑块、圆柱、销槽、平面、球）把它们连接起来，并驱动运动。见[组件与接头](assemblies.md)。

先建实体，以后再把它们变成组件，是一条常见的路线：它让早期设计保持快速，并在结构清晰时构成装配体。

## 常见工作流程

| 您想要 | 从此开始 | 阅读 |
|---|---|---|
| 从零开始为一个零件建模 | 在原点平面上 **新建草图**（Create Sketch），对草图添加约束并标注尺寸，然后拉伸或旋转 | [草图绘制](sketching.md)，[实体特征](features.md) |
| 做一个可以调整大小的设计 | 用户参数，用 **参数**（更改参数）添加，用于草图尺寸和特征输入 | [参数与表达式](parameters.md) |
| 构建一个装配体 | 把实体变成组件，或新建组件，然后添加接头 | [组件与接头](assemblies.md) |
| 设计一个弯折的板材零件 | 由草图生成基础翻边，然后在钣金规则下添加翻边、卷边和折弯 | [钣金](sheet-metal.md) |
| 设计一个塑料外壳 | 先是一个抽壳后的实体，然后是凸台、唇口与凹槽、卡扣配合、加强筋 | [塑料零件](plastic.md) |
| 处理来自另一个软件的零件 | 把 STEP、IGES、3MF、STL 或 OBJ 文件作为新设计打开 | [导入与导出](files.md) |
| 用脚本编写设计，或交给代理 | 用于 `solidcraft-cli` 或 MCP 服务器的脚本中的命令 | [入门](getting-started.md#cli)，[MCP](mcp.md) |

您点击的一切都是带有具名参数的**命令**，工具栏、脚本、命令行程序和 AI 代理运行的都是同一批命令。在窗口中建立的设计可以用 `solidcraft-cli script` 变成脚本，无需窗口即可重建它（带有组件或接头的设计在那里尚不支持）。

## 从其他 CAD 软件转来时的术语

其他软件对同样的概念使用不同的词。SolidCraft 对每个概念只用一个术语：

| SolidCraft | 您可能称它为 |
|---|---|
| 时间线（显示为“历史”栏） | 历史、特征树 |
| 回退标记 | 回退条、零件结束标记 |
| 浏览器 | 模型树、特征树、设计树 |
| 实体 | 实体、曲面实体 |
| 组件 | 零件、子装配 |
| 出现项 | 实例、组件实例 |
| 设计 | 文档、模型、零件文件、装配文件 |

完整的列表，以及每个术语不得与什么混淆，见[术语表](../reference/glossary.md)。

## 获取帮助

- 标题栏中的 **Help (?) › Documentation** 会打开本手册。
- **Help (?) › Keyboard Shortcuts** 列出快捷键；另见[键盘快捷键](shortcuts.md)。
- [命令参考](../reference/commands.md)描述每条命令及其参数。
- 标题栏中的 **报告缺陷** 会起草一份问题报告，包含维护者所需的详细信息，供您审阅后在 GitHub 上提交；应用本身不会发送任何内容。
- 提问与想法：[Discord](https://discord.gg/FtU4NQNVDH) 和[问题跟踪器](https://github.com/tangency-labs/solidcraft/issues)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fdesign-approach.md%20%28zh-CN%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fdesign-approach.md&language=zh-CN&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fdesign-approach.md%20%28zh-CN%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fdesign-approach.md&language=zh-CN&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f)。
