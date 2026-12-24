+++
title = "刚性、颤振与挠曲变形"
description = "为什么长刀具、薄壁和松动的装夹会导致切削质量差，以及应当改什么。"
weight = 4
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 原则

**刀具长径比。** 刀具像悬臂梁一样弯曲：挠曲变形量与伸出长度的三次方成正比，与直径的四次方成反比。伸出长度超过直径约四倍时，刀具需要减轻切削；超过六倍左右时，需要大幅减轻切削。发生挠曲的刀具会切出带锥度的侧壁，使零件底部比顶部宽。

**薄壁和薄底面。** 薄壁会受力让开刀具，弹回后又被再次切削，从而造成颤振、尺寸不良和表面粗糙。薄底面在轴向载荷下也是如此。

**为保持刚性而留毛坯，最后再精加工。** 趁零件还是厚实、刚性好的整块时进行粗加工。留出精加工余量，最后用一次轻切削走刀将薄壁类特征切到尺寸，最好分几次浅走刀完成，使侧壁始终由刀具下方尚未切削的材料支撑。

**零件变形移位。** 切削会释放材料内部应力，夹紧也可能使薄零件变形。让零件稳定下来的常用方法是：两面都粗加工完再精加工任一面，以及在精加工走刀前松开并轻轻重新夹紧。

**出现颤振时。** 颤振是一种自激振动：表现为有规律的音调和波纹状表面。每次只改一项：减小径向啮合，缩短伸出长度，检查装夹，然后将主轴转速略微调高或调低（避开共振的转速需通过试切找到）。转速不变而降低进给通常会使情况更糟，因为切屑变得过薄。

## CamCraft 的做法

- Passes 选项卡上的 **留量** 就是精加工余量：粗加工在距模型该数值处停止，由后续工序完成精加工。加工顺序上将精加工排在最后；参见[工序顺序](@/guide/check-and-post/order-of-operations.md)。
- **轮廓连接筋**（连接筋数量、宽度和高度）在切削零件外形轮廓时，使该零件保持与毛坯相连。
- **行距、每层切深和啮合**按工序分别设置，因此薄壁上的轻切削精加工走刀是一个单独的工序，有自己的设置。
- **刀柄和伸出长度**存储在刀具上，并会检查与它们的碰撞（[刀具选择](@/guide/fundamentals/tool-selection.md)）。
- **装夹方式**和夹具属于装夹设置，并会检查与夹具的碰撞；参见[装夹方式](@/guide/set-up/workholding.md)。

CamCraft 不模拟刀具挠曲、零件变形或颤振。它无法警告某个侧壁对于某次切削来说太薄，或某把刀具太长。这一判断以及首次切削检查，由使用者负责。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
