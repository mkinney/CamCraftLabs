> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# 使用供应商的夹具或虎钳 STEP

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

夹具底板、副板和模块化虎钳的供应商会发布其硬件的 STEP 模型。本页说明如何把其中一个作为夹具带入 CamCraft，将其转到正确的方向，放置在机床上，并保存到夹具库。下面使用的标签与应用中显示的一致。

## 1. 打开模型：单位和比例

1. 选择**文件 > 模型**（Ctrl+O），并选取`.step`（或`.stp`）文件。
2. 声明为英寸的 STEP 文件按英寸读取，并以毫米显示。对照供应商的图纸检查一个已知尺寸（例如底板的总长度）。如果相差 25.4 倍，则文件的单位不是图纸所说的单位；继续之前，请向供应商索取公制或已更正的模型。
3. 装夹的**后处理**页面上有 **Program units** 选项，**Millimeters** 或 **Inches**。它改变数字的显示和输入方式，以及后处理输出程序的单位。模型本身始终以毫米存储。
4. 如果 STEP 装配体通过实例（occurrence）移动、旋转或重复某个零件，则会被拒绝，消息会指出该实体。CamCraft 尚不应用装配放置（#6707）。在 #6707 之前，这样的零件会出现在错误的位置，或只出现一份副本。请向供应商索取作为单个零件的模型，或从 CAD 程序中将其导出为不带装配结构的单个零件。

## 2. 将其定向以便放在工作台上

模型必须以安装面朝下放置在机床工作台上。

1. 在浏览器树中选择导入的模型，打开其**模型**页面。**Turn X+ / X- / Y+ / Y- / Z+ / Z-** 按钮使模型绕世界坐标轴旋转四分之一圈，并立即应用。
2. 对于其他角度，以度为单位输入**绕 X 倾斜（滚转）**、**绕 Y 倾斜（俯仰）**和**绕 Z 旋转（偏航）**（以及 **X**、**Y**、**Z** 来移动它），然后按**应用**。每次更改都是一个撤销步骤。（**装夹 > 原点**上的旋转和**对齐工件坐标系（3-2-1）**控件移动的是装夹的工件坐标系，而不是模型。不要用它们把夹具立起来。）
3. 继续之前从上方查看模型：零件应当按它在机床上的放置方式摆放。

## 3. 将其标记为夹具

1. 在浏览器树中，打开模型的菜单并选择 **Use as fixture**（或选择 **Stop using as fixture** 来撤销）。
2. CamCraft 会检查夹具与刀路是否发生干涉。夹具本身不会被加工：CamCraft 拒绝以夹具为源的工序。
3. 要直接从文件添加夹具，请打开装夹的**夹具**节点并选择 **Import fixture…**。

## 4. 将其放置在机床上

1. 打开**Setup > Setups**，在**夹具**部分找到该夹具，并在该夹具所在行选择 **Locate part…**。
2. 选取一到三个装配约束：先选零件的面或顶点，再选它所贴靠的夹具面或顶点。典型的装配约束是底面、固定钳口和挡块（三个点，3-2-1）。
3. 如有需要，设置以毫米为单位的偏移或以度为单位的旋转，然后选择**应用定位**。如果放置位置会使零件进入夹具内部，CamCraft 会拒绝并说明原因。
4. 同样的放置也可以从模型页上零件的 **Locate in fixture** 行开始。

## 5. 保存到库中并复用

1. 在装夹的**夹具**节点上，选择 **Save fixture to library…**。如果已有同名条目，CamCraft 会先询问是否替换。
2. 在另一个装夹或文档中，打开**夹具**节点并选择 **Insert from library…**，然后选取该条目。

## 6. 需了解的限制

- **钳口开度是固定的。** 供应商的虎钳模型只有一个钳口开度。请按将要使用的开度建模，或使用内置的参数化虎钳（已在 PR #802、#788中发布）。
- **夹具底板孔阵列。** 内置夹具底板一步就把夹具放在孔阵列上（已在 PR #823、#819中发布）。对于不在底板阵列上的夹具，请使用 **Locate part…** 放置。
- **检查安全间隙。** 模型的精度只与供应商的文件一样。首次切削之前，对照实际硬件检查安全间隙。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=zh-CN&commit=485ba2026fa8702e87091060be95f53cab10e857) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=zh-CN&commit=485ba2026fa8702e87091060be95f53cab10e857)。
