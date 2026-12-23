> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 整个模型上的 2D Contour

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

未选择面或边的 **2D Contour** 会绕整个零件切削。当零件在 Top Z 以下向外扩大（台肩、台阶、倒角）时，轮廓会沿每个更低、更宽的外形向下直到 Bottom Z。

## 新外形从 Top Z 起分层下切

轮廓不知道毛坯外形。它把零件之外的材料视为一直高到 Top Z，或者在毛坯高于 Top Z 时高到毛坯顶面。超出此前所有已切走刀的外形，从 Top Z 起向下切削，每次按一个每层切深下切。新外形的第一次走刀绝不会埋在该外形出现的那个层面。

## 缓倒角的薄条

超出此前已切走刀不到 0.05 mm 的外形，不从 Top Z 起分层下切，只在其自身层面切削。该走刀还会一次切削早先走刀之外的薄条，从 Top Z 到该走刀的全高。

缓倒角或轻微拔模时会出现这种情况：每个深度带的增长小于 0.05 mm。实测例子：一个每 mm 深度增长 0.02 mm 的圆形倒角，每层切深为 2 mm，留下 0.04 mm 宽的薄条。最后一个带切削其 20 mm 高的薄条，从 Top Z 到 Bottom Z。

此类切削的径向啮合小于 0.05 mm，与轻精加工走刀相同，但覆盖了处于切削中的整个刃长。如果刀具或材料无法承受，请使用更小的每层切深，或用单独的工序切削该倒角。

## 轮廓给出的提示

- "the outline changes between Z a and Z b but has no floor level there"（外形在 Z a 和 Z b 之间变化，但那里没有底面层）：两个深度带之间的侧壁没有可供刀具避开零件的层面。该侧壁不被切削。请使用更小的每层切深。
- "the ring at (x, y) has no floor level between Z a and Z b"（(x, y) 处的环在 Z a 和 Z b 之间没有底面层）：同样的情形，针对切削其他外形的带中的某一个外形。
- "stock stays near (x, y) between the sweeps of two outlines"（两个外形的扫过区域之间，(x, y) 附近留有毛坯）：轮廓不会清除围绕两个外形的走刀之间的毛坯。
- "levels below skipped"（跳过下方层面）：外形终止于实心的零件材料上，且之后没有带切削其下方的层面。在零件无法剖切的地方，轮廓改为在该处停止，并在提示中明确指出。向下变窄的内孔不会给出这样的提示：更窄的内孔在下一个带中切削。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
