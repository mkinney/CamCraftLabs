+++
title = "常见问题"
description = "快速解答以及获取帮助的途径。"
weight = 7
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## CamCraft 在 Windows 上无法启动，或者我的电脑死机。应该尝试什么？

请先查看 [Windows 故障排除](@/guide/reference/windows-troubleshooting.md)。其中说明了图形后端选项、针对电脑死机的检查方法，以及问题报告中应包含的内容。如果 CamCraft 显示拒绝信息，请在[故障排除](@/guide/reference/troubleshooting.md)中查找。

## 我后处理输出的程序在在线 G-code 查看器中显示不正确

请先将程序与 CamCraft 中的刀具路径视图进行比较。如果刀具路径视图看起来正确，请在报告后处理器错误之前检查查看器设置：

- **车床模式或直径模式**：查看铣削程序时请关闭车床/直径模式（例如，NC Viewer 中的 **Diameter Mode (Lathe)** 会将 X 值减半并使圆弧变形）。
- **单位**：使查看器的单位（`mm` 或 `inch`）与后处理输出一致。
- **圆弧中心模式**：使 `G90.1`（绝对坐标）或 `G91.1`（增量坐标）与后处理器输出的内容一致。

如果检查这些设置后程序看起来仍不正确，请在错误报告中附上后处理器名称、项目文件和后处理输出的 G-code。

<a id="support-camcraft"></a>

## 支持 CamCraft

您可以通过 [GitHub Sponsors](https://github.com/sponsors/NeoTech) 支持 CamCraft，或[在 Ko-fi 上捐款](https://ko-fi.com/camcraft)。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
