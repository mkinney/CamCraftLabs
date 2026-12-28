+++
title = "表面质量与公差"
description = "行距与残脊高度、精加工余量、公差设置，以及跨装夹保持尺寸。"
weight = 6
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 原则

**残脊高度。** 球头刀或圆角刀尖的刀具在曲面上按行距移动时，会在相邻走刀之间留下残脊。对于半径为 `R` 的球头和行距 `s`，残脊高度为 `h = R - sqrt(R^2 - (s/2)^2)`，约为 `s^2 / (8R)`。要达到目标高度，行距约为 `sqrt(8 R h)`。行距减半可将残脊降至四分之一，代价是切削时间变为两倍。用立铣刀加工平的底面时，行距不会留下残脊，但走刀之间仍必须重叠。

**精加工余量。** 为精加工走刀留一层薄而均匀的余量，并以轻而恒定的载荷切削。余量太小，精加工刀具会在不均匀的粗加工表面上摩擦；余量太大，刀具会挠曲。

**模型公差与刀具轨迹公差。** 模型带有尺寸公差（即工程图允许的范围）。刀具轨迹有其自身的公差：用短移动逼近曲线所产生的最大误差。刀具轨迹公差应明显小于零件公差，例如取其几分之一。数值越严，程序越大，机床上的运动越慢。

**跨装夹保持公差。** 每次重新夹紧都会增加位置误差。必须保持严格相互位置关系的特征，最好在同一次装夹中切削，或从共用基准（例如镗出的孔或已加工面）定位。

## CamCraft 的做法

- **Cusp height** 是铣削工序上的一项设置。在各类 3D 精加工中，它是精加工的误差预算：走线和层的间距据此确定，因此实际残脊大约等于 cusp height（该值较粗时会略大一些）。当行距为 **Auto** 时，CamCraft 根据 cusp height 和刀具按残脊公式计算行距；手动指定的行距优先。
- **Chord tolerance**（弦公差）可用于提供拟合直线和圆弧的 3D 精加工模式。当这些移动沿模型行进时，它限制弦误差。**Auto** 取 cusp height 的四分之一。该设置控制曲线逼近精度，与走刀之间的残脊高度相互独立。
- 3D 精加工上的**残脊检查**会报告超出公差的残脊。它会在工序上显示并指明，但只是一条质量提示，绝不会阻止后处理（它既不是过切，也不是干涉）。
- **留量**就是精加工余量。
- **Setups**可以在各装夹之间沿用毛坯和工件坐标系（**沿用毛坯与工件坐标系**），后续装夹能看到先前装夹留下的材料。请参阅[装夹](@/guide/set-up/setups.md)。

CamCraft 不从模型读取公差，也不对照图纸检查编程尺寸。程序是趋向模型几何形状的刀具路径；零件是否符合图纸，要通过测量来判定。多次重新装夹的装夹精度取决于装夹方式和对刀，CamCraft 无法校验。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
