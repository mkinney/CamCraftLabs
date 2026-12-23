+++
title = "刀具路径策略"
description = "自适应与常规粗加工、顺铣与逆铣、精加工策略和残料加工。"
weight = 3
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 原则

**常规粗加工**以偏置环或光栅方式清除型腔。在拐角处和环闭合时，刀具啮合的材料会突然增多，因此负载出现尖峰。进给和深度必须按最恶劣的位置设定。

**自适应（恒定啮合）粗加工**会调整刀具路径的形状，使刀具的啮合在各处都保持在设定限值附近，并以圆弧代替急转弯。由于负载稳定，可以采用更大的轴向切削深度和更高的进给，并使磨损分布在整个刃长上。

**顺铣与逆铣。**顺铣时，刀具在接触点处的旋转方向与进给方向一致：切屑起始厚、结束薄。顺铣通常能获得更好的精加工表面，摩擦更少，并将刀具拉向切削区，因此要求机床没有反向间隙。逆铣时切屑起始薄、结束厚，并将刀具推离。粗加工表面硬皮时，有时逆铣更合适。通常默认采用顺铣。

**按曲面选择精加工策略。**陡峭的侧壁适合沿恒定 Z 层走刀（等高）。平缓和平坦区域适合以光栅方式沿曲面走刀，因为采用等高走刀时，曲面越平，走刀间距越大。底面适合单次平面走刀。大多数 3D 零件两者都需要：按坡度分割，让每种策略切削其擅长的曲面。

**残料加工。**使用大刀具后，拐角和狭窄区域会残留材料。后续使用较小刀具的工序可以限定为只加工这些区域，而不必全部重新切削。

## CamCraft 的做法

- **自适应**是一种工序类型（2D）。其**方法**可选择 **Spiral**（螺旋）或 **Trochoidal**（摆线），走刀选项卡上有 **Optimal load** 和**留量**。Trochoidal 方法还提供**最大啮合**、**环宽**和**返回**（**Auto**、**Microlift** 或 **Retract**（退刀））。**前进步距**属于单独的摆线槽工序。3D 型腔也有逐层的自适应策略。
- **顺铣**是铣削类工序进给选项卡上的一个复选框。
- **3D 精加工**提供等高、平行、多向平行、残脊、径向、螺旋、轮廓、投影、**陡峭与平缓**、平面、清根、角落、斜坡、变形螺旋、测地线、混合、渐变和流线。**陡峭与平缓**按坡度分割曲面，两侧各有一项设置。
- **残料粗加工**是 3D 型腔上的一个复选框：收尾的一组阶梯式走刀会切除各层留下未切的部分。跨装夹时，可以沿用上一次装夹的毛坯，使之后的检查能看到先前装夹留下的部分。
- 清根精加工沿着较大的参考球刀留下未切到的凹角走刀。

完整的类型列表及其设置见[工序](@/guide/operations/_index.md)页面；工序的排序见[工序顺序](@/guide/check-and-post/order-of-operations.md)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
