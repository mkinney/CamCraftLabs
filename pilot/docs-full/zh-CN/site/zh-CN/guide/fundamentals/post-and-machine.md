+++
title = "后处理与机床特性"
description = "起始程序段、单位、刀具中心点输出，以及在新机床上检查第一个程序。"
weight = 8
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 原则

**后处理器就是一种方言。**同一刀具路径，针对不同的数控系统有不同的写法：如何调用换刀、固定循环如何书写、数控系统在一行中接受哪些指令字。

**安全的起始程序段。**程序不应依赖上一个程序遗留的状态。第一个程序段明确声明各模态：绝对坐标定位 (G90)、刀具半径补偿关闭 (G40)、刀具长度补偿取消 (G49)、固定循环取消 (G80)、工件坐标系（G54 及其同类指令）和平面。然后是换刀和长度偏置。

**英寸还是毫米。**被上一个程序留在英寸模式的数控系统会把毫米数值按英寸读取，误差达 25 倍。单位由 G20（英寸）或 G21（毫米）声明，按照 RS-274，它单独占一个程序段，位于任何运动之前。

**是否使用刀具中心点 (TCP)。**在带倾斜轴的机床上，可以由数控系统在各轴倾斜时将刀尖保持在编程点上（TCP，也称 RTCP 或 TCPM，使用 G43.4 之类的指令字），也可以按各轴位置编写程序。三轴机床两者都没有。

**新机床的第一个程序。**先空切。对照机床中存储的内容检查单位、工件坐标系数值和刀具长度数值，检查主轴旋转方向以及机床如何处理换刀。然后继续进行[程序试切验证](@/guide/fundamentals/proving-out.md)。

## CamCraft 的做法

- **内置后处理器**是脚本。例如 Fanuc、Haas、Siemens 840D、Heidenhain、Mazak、Tormach PathPilot、Makera Carvera 和 Fanuc Lathe。也可以加载自己的后处理器。装夹选择其后处理器和机床；参见[装夹](@/guide/set-up/setups.md)和[机床类型](@/guide/check-and-post/machines.md)。
- **起始程序段。**在每道工序处，Fanuc 系列后处理器依次写入绝对坐标模式、工件坐标系、刀具半径补偿关闭、长度偏置取消和固定循环取消，然后是换刀和长度偏置。Fanuc 和 Haas 后处理器都会声明 XY 平面。
- **单位。**文档的 **Program units** 设置决定显示和后处理输出的程序使用毫米还是英寸。机床文件不决定单位。Fanuc 和 Haas 后处理器在任何运动之前用单独的程序段写入 G21（毫米）或 G20（英寸）。Carvera 后处理器拒绝英寸文档，因为其固件只接受毫米。请对照数控系统要求的单位检查第一个程序段。
- **倾斜输出。**当刀具路径使刀具倾斜时，Fanuc 后处理器会启用其刀具中心点模式 (G43.4)。中间数据流的规范规定：使机床保持定轴加工的后处理器应拒绝倾斜记录，而不是另作解释（[数据流规范](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)）。参见[机床类型](@/guide/check-and-post/machines.md)和[多轴工序](@/guide/multi-axis/operations-multiaxis.md)。
- **机床文件**声明各项事实（轴行程、主轴转速范围、换刀装置、刚性攻丝、冷却液代码），程序会按所声明的事实进行检查。机床文件并不保证真实机床是安全的：请对照手册核对其中的数值。如何为新机床建立文档，见[机床接入指南](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)。

后处理输出始终只是初稿。运行第一个程序之前，请对照数控系统的手册逐行阅读。参见[后处理](@/guide/check-and-post/posting.md)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
