+++
title = "进给与转速"
description = "线速度、每齿进给量、啮合与切屑减薄，以及 CamCraft 在何处存储和限制它们。"
weight = 1
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

进给和转速这两个数值决定了切削能否快速、干净且安全地完成：刀具转得多快，移动得多快。

## 原则

**线速度**是切削刃在刀具外径处划过材料的速度。它取决于工件材料和刀具材料，而与刀具尺寸无关。**每齿进给量**（`fz`）是每个刃每转切除的材料量。过小时刀刃只摩擦而不切削，会磨损刃口；过大时则使刃口过载。

将这两者换算为机床设置值的两个公式：

- 主轴转速：`n = Vc x 1000 / (pi x D)`，其中 `Vc` 的单位为 m/min，`D` 的单位为 mm，`n` 的单位为 rpm（英制单位下为 `n = Vc x 12 / (pi x D)`，其中 `Vc` 的单位为英尺每分钟，`D` 的单位为英寸）；
- 进给速度：`vf = fz x z x n`，其中 `z` 为刃数。

**啮合。**径向啮合（`ae`，即行距）是刀具直径在侧向参与切削的部分；轴向啮合（`ap`，即每层切深）是切入的深度。大轴向深度配合小径向啮合，是利用整个刃长的常用方法。

**切屑减薄。**当径向啮合小于直径的一半时，每个刃在切出全厚度切屑之前就已离开切削区。实际切屑比 `fz` 薄。对于直角台阶切削，该比值为 `2 x sqrt(r - r^2)`，其中 `r = ae / D`。要在小行距下保持预期的切屑厚度，应按该比值的倒数提高编程进给。这种补偿有其限度：行距很小时，该系数会急剧增大，因此要对其加以限定。

**下刀进给和斜坡进给。**下刀时刀具承受轴向载荷，而立铣刀的轴向最薄弱，切屑也无法排出，因此下刀进给远低于切削进给。斜坡进刀或螺旋进刀将下降过程分散到更长的刀具路径上。

**判断切削状态。**平稳、均匀的声音表示正常。尖啸或颤振表示转速或啮合量不对。切屑应呈干净、颜色均匀的卷屑。钢件出现蓝色或深色切屑，或铝件出现熔化、粘结的切屑，说明相对于进给产生的热量过多。这些是最初几刀时的判断线索，而不是数值。

**刚性较差的机床**需要先减小啮合量并降低进给，然后才需要降低转速。通常首先减小径向啮合量。

## CamCraft 的做法

在工序的 **进给** 选项卡上：

- **主轴转速**可按 rpm 显示和编辑，也可按通过刀具直径换算的线速度显示和编辑：毫米文档中为 m/min，英寸文档中为每分钟表面英尺数 (SFM)。转速值保存在刀具上。
- **进给**和**下刀进给**是工序上两个独立的数值。
- **顺铣**是一个复选框（参见[刀具路径策略](@/guide/fundamentals/toolpath-strategy.md)）。
- **切削数据**组包含文档的工件材料、刀具的刃口材料（HSS 或硬质合金）和刃数。三项全部指定后，**建议值**会显示按上述公式计算的起始 rpm 和进给。单击**应用建议**之前不会有任何更改，而应用建议是一个可撤销的单一步骤。
- `camcraft-tools speeds` 拒绝为零、为负、非有限值或大于 1000 mm 的刀具直径，也拒绝小到使主轴转速或进给溢出的直径。此时不输出任何数值。拒绝消息中会指明刀具材料和直径。该命令接受大于 0 且不超过 1000 mm 的直径。刀具库的 **Suggest feeds and speeds** 同样拒绝不大于零的直径。
- 建议数值来自一个内置的小型工件材料组别表，其中包括金属、塑料和木质雕铣材料，起始值偏保守。这些数值是起点，而不是限值。建议值不超出当前装夹所用机床的主轴限制。未挂载机床时，建议值不超出默认机床文件的限制，后处理器正是按该文件检查装夹，因此建议的 rpm 能够通过后处理。此时备注中会予以说明（"no machine is mounted on this setup: the post checks it against the default machine file"，即：此装夹未挂载机床，后处理器按默认机床文件检查）。该表并未涵盖所有刀具种类：无法给出建议时，会在消息中明确指出该刀具种类的名称。
- 仅当工序指定了最佳啮合负载时，才应用切屑减薄补偿。自适应清除工序即指定了该值。
- 车削刀具可以指定恒定线速度和每转进给；后处理器随后会输出带最高 rpm 钳制的恒线速度指令。

**CamCraft 强制执行的限制。**建议值会被限制在已挂载机床所标明的主轴转速范围和进给上限之内，每一处限制都会在建议中指明。另外，程序门禁会独立检查：如果某工序的刀具转速高于或低于机床标明的 rpm，或者估算的主轴功率超过机床标明的功率，则拒绝对该工序进行后处理（功率检查仅在机床、材料、刃数和啮合量全部已指定时进行；CamCraft 不会依据未指定的数值作出任何判断）。

使工件旋转的装夹还可以指定**装夹 rpm 限制**（卡盘或弹簧夹头的额定值）。在恒线速度下，rpm 上限取机床、刀具和装夹三者限值中的最低值。在恒定 rpm 下，超过该限值的工序会被拒绝，消息中会指出该工序的名称；转速不会被压低到限值，因为该切削是按原转速规划的。这包括在铣床上将零件装在主轴中进行的车削，这种车削必须指定弹簧夹头额定值。普通铣削不使工件旋转。参见[装夹](@/guide/set-up/setups.md)和[工件装夹](@/guide/set-up/workholding.md)。

CamCraft 不测量声音或切屑颜色，也不对机床刚性建模。这些数值是否合适，要通过第一刀切削来确认。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
