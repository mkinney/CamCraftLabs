+++
title = "排屑与冷却液"
description = "将切屑从深切削部位排出，以及 CamCraft 写出的冷却液设置。"
weight = 5
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 原则

**切屑必须离开切削区。**留在深凹槽或槽中的切屑会被再次切削。这会使刃口发热、划伤表面，还可能卡住刀具。深度越大、槽越窄（切屑无处可去）、材料越黏，风险就越高。

**深凹槽与深槽。**应以有限的深度分层切削，而不是用整个刃长一次切削。在槽中，切屑只能沿刃槽排出，因此应采用更轻的切削、更小的每层切深或刃数更少的刀具。

**啄钻。**加工深孔时，钻头在两次啄钻之间部分或完全退刀，以便清除切屑，并使冷却液能够到达钻尖。深度超过数倍直径的孔通常需要啄钻。

**气冷、油雾或溢流。**溢流冷却液可冷却并冲洗切屑，适用于钢件和深切削。油雾的冷却作用较轻。气流吹扫可清除切屑，并避免断续供液对硬质合金造成的热冲击，是加工铝和塑料时的常见选择。刀具内冷将流体输送到深孔中的刀尖处。

## CamCraft 的做法

- **啄钻。**钻孔工序的**循环**除钻孔、攻丝和镗孔循环外，还提供用于断屑的 **Peck** 和在两次啄钻之间完全退出的 **Deep peck (full retract)**。**啄钻深度**设定每次的增量。**孔底暂停**适用于支持该功能的循环。
- **每层切深**限制凹槽和槽中每一层的深度。
- **冷却**按工序逐一选择：**Off**、**溢流**、**Mist**、**Air** 或 **Through tool**。后处理会为该工序启用机床自身的代码。**Air** 是不使用液体、靠气流吹扫来清除切屑的方式。如果所选方式在机床中没有规定代码，例如在没有气冷条目的机床上选择气冷，或在没有刀具内冷的机床上选择刀具内冷，则会阻止后处理，并在消息中指明该选项，而不是靠猜测写出代码。冷却模式由机床文件声明；参见[机床类型](@/guide/check-and-post/machines.md)。如果机床唯一的冷却方式是气冷，则新工序默认使用 **Air**。
- **默认值来自机床。**新工序初始使用其机床文件规定的默认冷却液。Grbl、grblHAL、TinyG 和 Sienci AltMill 雕铣机的新工序默认为 **Off**：多数业余级雕铣机没有溢流冷却液，其 M8 引脚往往未接线或用于驱动其他设备。对于配备了 Flood 和 Mist 的雕铣机，这两个选项仍然可选。未规定默认值的机床文件，其新工序默认使用**溢流**；如果未规定溢流，则使用其第一种冷却液。工序保留其自身存储的冷却液设置，因此现有文档的后处理结果与以前相同。
- **文档保存有自己的机床副本。**在该默认值出现之前保存的文档，新工序仍默认使用**溢流**。请在机床选择器中重新选择机床，以获取其默认值。

CamCraft 不对切屑建模，因此无法提示某个槽会被切屑堵塞。请仔细观察首次切削。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
