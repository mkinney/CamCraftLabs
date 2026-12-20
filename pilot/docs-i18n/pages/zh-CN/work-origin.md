> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# 工件原点在哪里，以及如何更改

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

每个装夹都有一个工件原点（工件坐标系，WCS）。它是程序称为 X0 Y0 Z0 的点，也是在机床上对刀的点。如果机床的零点与 CamCraft 的原点不是同一点，程序就会在错误的位置切削，例如在零件上方的空程中。首次切削之前请检查。

## CamCraft 说原点在哪里

- **工件坐标系（WCS）页面**（在浏览器中单击装夹的**工件坐标系**行）。标题下的行用文字说明原点的位置，例如`G54 origin: top of stock, front-left corner - the program's zero point`。
- **工艺卡**在其`origin:`行上，在工件坐标系（WCS）数值之下，有相同的文字。
- **视口**把原点绘制为工件坐标系（WCS）坐标轴三联标记。

这些文字相对于毛坯框读取原点，没有毛坯时则相对于模型的边界范围。左和右沿 X，前和后沿 Y（站在前面，位于 -Y），底和顶沿 Z。不在角点、边中心或框中心的原点，改为以距框左侧、前侧和顶部的距离给出。

这些文字始终以毛坯在机床工作台上的状态来命名，从机床正面看。在零件已对齐或重新装夹（翻转或旋转）的装夹上，以及工件原点已旋转时，这一点都成立：毛坯框放在工作台上，旋转原点改变的是程序的坐标轴，而不是零点所在的角。

新装夹的原点在世界原点，直到把它放好。

## 如何更改

在工件坐标系（WCS）页面上，可以任选其一：

- 单击九个**定位基准**点之一（先选择其 Z 层），会立即放置原点；或者
- 输入 **X / Y / Z origin** 和角度，然后单击页面底部**关闭**旁边的**设置原点**。当没有已输入而待应用的内容时，该按钮为灰色。

已输入的值尚未应用时，页脚显示**原点未应用**。关闭页面不会应用它们。四分之一圈和 **Level** 会立即应用。

页面下方的工件坐标系下拉框（G54-G59）只选择后处理写出的字。它不会移动原点。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=zh-CN&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=zh-CN&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98)。
