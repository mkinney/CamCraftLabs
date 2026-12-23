+++
title = "机床、运动学与 TCP"
description = "双回转工作台、双摆头和倾斜摆头机床，适用哪些轴限制，以及各后处理器如何处理倾斜移动。"
weight = 1
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 机床文件向 CamCraft 提供的信息

机床文件的 `parts` 树按运动顺序声明每一根轴。回转部件带有 `axis` 方向（它绕其转动的直线）、以度为单位的 `travel`，以及位于其下的各部件。由此可得出三点：

- **机床能否倾斜刀具？**CamCraft 用几何方法回答这个问题。如果某个回转轴声明的方向不是 Z 向，机床就能倾斜。C 工作台（轴线沿 Z）不产生任何倾斜。未声明方向的回转轴视为不产生倾斜：能力必须明确声明，绝不默认假定。
- **回转轴转动的是工件还是刀具？**在树中下方带有主轴头的回转轴转动刀具；下方没有主轴头的则转动工件。[分度回转扫掠检查](@/guide/multi-axis/checks.md)仅适用于转动工件的回转轴。
- **适用哪些限制？**每个回转轴的行程按每次移动进行判定，直线轴则按其各自的行程判定。

## 工作台式、摆头式和倾斜摆头机床

- **双回转工作台（table-table）或仅工作台回转（摇篮式转台或第 4 轴工作台）。**回转轴转动工件。随附的 `doosan-dnm.mch`、`tormach-770mx-microarc4.mch` 和 `haas-vf2-hrt210.mch` 各有一个绕 X 的 A 工作台。示例摇篮式转台 `ac-trunnion-mach4.mch` 的 A 轴绕 X，其上带有 C 转盘；其数值是虚构的。零件装在回转轴上，因此工件坐标系必须位于回转轴的中心线上（参见[分度加工](@/guide/multi-axis/indexed.md)）。
- **双摆头或倾斜摆头。**回转轴带动主轴，因此零件保持不动。`tilthead.mch` 即属此类：先是绕 X 的 A，再是绕 Y 的 B，然后是主轴头，每个回转轴限制在 -120..120 度。
- **车铣（动力刀具）。**`millturn.mch` 有一个绕 Z 的 C 轴。它是用于动力刀具和回转加工的主轴回转轴，不是倾斜轴。

这为何重要：

- **可达范围。**机床检查依据各回转轴的行程判定解算出的回转轴角度，并依据直线轴的行程判定直线移动。
- **适用哪些限制。**唯一回转轴绕 X 的机床按刀具轴进行判定：声明的姿态（例如 A0 B180）按其 A180 解读。对于受支持的绕 X 的 A 与绕 Y 的 B 运动链，CamCraft 按机床文件声明的顺序求解关节角。后处理器、行程检查和回放使用同一组解。
- **奇异点与分支切换。**受支持的 A/B 求解器会保持上一关节状态，并拒绝需要翻转分支的切削移动。这并不是对每种数控系统回转轴动态特性的建模。请在数控系统的仿真中验证程序，并核对机床的实际限制。

## TCP、RTCP 与无 TCP

TCP（也称 RTCP 或 TCPM）是数控系统的一种模式：编程点为刀具的刀尖，回转轴转动时，数控系统移动直线轴，使刀尖保持在刀路上。没有 TCP 时，程序中必须包含起补偿作用的直线移动。`tormach.cps` 和 `haas.cps` 会针对绕 X 的 A 工作台计算这些移动。`mach4.cps` 支持 AC 摇篮式转台的分度加工；它拒绝回转轴联动。

后置处理器从机床文件中读取 `machine.rtcp`（当某个回转轴声明了偏离 Z 的方向时为 true），并按如下方式处理：

| 后处理 | 倾斜运动 |
|---|---|
| `fanuc.cps` | 当 `machine.rtcp` 为 true 时，每把刀具启用一次 `G43.4 H<tool>`，并以模态方式写出回转轴指令字。以下情况会拒绝（计入警告，阻止后处理）：在没有可倾斜回转轴的机床上出现倾斜、用到机床未声明对应回转轴的字母、在固定循环组内出现倾斜，以及唯一的回转轴声明为沿 -X 方向。 |
| `doosan-dnm.cps` | 当 `machine.rtcp` 为 true 时，采用相同的 `G43.4` 输出方式。当其为 false 时，无 TCP 输出方式只对 A 轴工作台分度：需要由机床或后置处理器选项声明回转轴夹紧和松开代码，并拒绝 B 或 C 指令字。 |
| `tormach.cps` | 无 TCP。绕 X 的工作台在工序之间分度；在工序内部转动的 A 轴以 `G93` 写出，并带有后置处理器计算出的 X Y Z 运动。参见[分度加工](@/guide/multi-axis/indexed.md)和[连续 4 轴加工](@/guide/multi-axis/continuous-4-axis.md)。 |
| `haas.cps` | 无 TCP。绕 X 的 A 轴工作台在工序之间分度；在工序内部转动的 A 轴以 `G93` 写出，并带有后置处理器计算出的 X Y Z 运动；其他任何倾斜都会被拒绝。参见[分度加工](@/guide/multi-axis/indexed.md)和[连续 4 轴加工](@/guide/multi-axis/continuous-4-axis.md)。 |
| `mach4.cps` | 无 TCP。利用实测的枢轴数据，对 AC 双转台式摇篮工作台进行分度。拒绝回转轴联动。 |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | 拒绝所有倾斜运动：这些后置处理器没有 RTCP 输出。 |
| `carvera.cps` | 拒绝所有倾斜运动：该后置处理器为 3 轴。 |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | 车床后置处理器；`fanuc-lathe.cps` 可处理 C 轴动力刀具程序段落，并拒绝 A/B 指令字。 |

被拒绝的倾斜是一条计入计数的警告，会阻止后处理，因此它无法在没有任何提示的情况下混入文件。

### 当数控系统没有 TCP 时

请使用支持机床实际配置的后置处理器。在没有 TCP 的情况下，`tormach.cps` 和 `haas.cps` 支持绕 X 的 A 轴连续加工，而 `mach4.cps` 只支持 AC 分度加工。不要将这些模式扩展到其他回转轴布局。

在 `doosan-dnm.cps` 的无 TCP 路径中，即使首次分度为 A0，也会明确写出，更换刀具之后也是如此。该后置处理器需要已声明的回转轴夹紧和松开代码。使用其输出之前，请检查所选后置处理器的要求。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
