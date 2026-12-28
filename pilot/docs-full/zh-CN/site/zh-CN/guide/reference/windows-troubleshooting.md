+++
title = "Windows 故障排除"
description = "尝试其他图形后端，检查死机的电脑，并收集有用的问题报告。"
weight = 6
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 应用无法启动或立即关闭

尝试其他图形后端，即 CamCraft 绘制窗口所用的途径。关闭 CamCraft，右键单击其 Windows 快捷方式，选择**属性**，然后编辑 **Target**。可执行文件路径保留在引号内，并在后引号之后添加该选项。例如（请将路径替换为实际安装路径）：

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

单击**应用**，然后启动该快捷方式。每次尝试一个后端：

- `--gpu-backend vulkan` 使用 Vulkan。在集成 AMD 显卡上，CamCraft 本来就会先尝试 Vulkan，再尝试 Direct3D 12。如果自动选择时黑屏，请从此选项开始。
- `--gpu-backend dx12` 使用 Direct3D 12，即 Windows 的原生图形接口。独立显卡和混合显卡笔记本电脑仍会优先尝试此后端。
- `--gpu-backend gl` 使用 OpenGL，这是另一种图形接口，当驱动程序与其他后端配合出现问题时可能有所帮助。

这些选项不能修复驱动程序，也不保证某个后端能在您的电脑上正常工作。请记录哪些后端能够成功启动。删除该选项即可恢复自动选择。如需查找某条具体的错误信息，请参阅[故障排除](@/guide/reference/troubleshooting.md)。

## 整台电脑死机或屏幕出现“雪花”

桌面冻结或画面花屏，可能表明在 CamCraft 绘制 3D 视图时触发了图形驱动程序或硬件挂起。这与仅 CamCraft 窗口关闭的情况不同。仅凭该症状无法确定是哪个部件有故障。有一份报告涉及一台配备板载 Radeon 显卡的台式机 Ryzen 5；这并不能证明所有类似的电脑都有同样的问题。

测试前请保存工作。按顺序尝试以下检查，每次只改变一项：

1. 从 [AMD](https://www.amd.com/en/support/download/drivers.html)、[Intel](https://www.intel.com/content/www/us/en/download-center/home.html) 或 [NVIDIA](https://www.nvidia.com/en-us/drivers/) 安装与图形硬件和 Windows 版本相匹配的最新适用图形驱动程序。重新启动后再试一次。
2. 板载显卡与电脑共用主内存。如果 BIOS 启用了 **XMP** 或 **EXPO** 内存配置文件，请尝试将其关闭，以便在标准内存设置下测试。记录原始设置，以便恢复。如果主板提供 **UMA Frame Buffer Size**，应先使用其通常的 **Auto** 设置。仅当主板厂商支持且内存充足时，才尝试手动分配 2–4 GB；可用选项和合适的容量取决于已安装的内存。这只是一项诊断性尝试，并非经过验证的死机解决办法。它会为显卡预留内存，使 Windows 可用内存减少。请参阅 [AMD 的 UMA 指南](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html)。
3. 在电脑或主板厂商的支持页面上查看是否有 BIOS 更新。按照该厂商针对您确切型号的说明操作，并在整个更新过程中保持供电。
4. 对照硬件厂商规定的限制检查 CPU 和显卡温度。如果温度升高并超过这些限制，请停止测试。如果电脑仍不稳定，请检查散热并寻求硬件支持。

## 测试电脑本身

请先保存工作并关闭其他应用程序。压力测试可能使不稳定的电脑死机或重启。以下工具提供可供个人使用的免费版本；此处列出它们仅作为诊断选项，并非 CamCraft 的推荐背书：

| 工具 | 检查内容 |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | 从 U 盘启动后测试内存。请按照其 U 盘设置说明操作；写入测试映像会清除所选 U 盘。 |
| [OCCT](https://www.ocbase.com/occt) | 测试 CPU、内存和显卡的稳定性，并监控温度。每次只运行一项测试。 |
| [HWiNFO64](https://www.hwinfo.com/) | 显示硬件传感器读数，包括 CPU 和显卡温度；它本身不对这些硬件进行压力测试。 |

测试通过并不能证明每个部件或驱动程序都完好。请记录错误和温度，而不要反复强行让一台会死机的电脑运行同一测试。

## 需要发送给我们的内容

请提供 CamCraft **版本**、Windows 版本、尝试过的后端，以及出现故障的确切步骤。说明是仅 CamCraft 关闭，还是整台电脑停止响应。请附上错误文本，以及能够重现问题的小型项目（如果可以分享）。

按 **Windows+R**，输入 `dxdiag`，按 **Enter**，然后选择 **Save All Information**。该报告描述您的图形硬件和驱动程序。其中包含 **PC name**。分享前请阅读报告，并删除不希望公开的个人信息。

CamCraft 保存一个日志文件 `%APPDATA%\camcraft\camcraft.log`，并将相同的诊断信息写入启动它的终端。每次启动都会向该文件追加内容。要找到它，请按 **Windows+R**，输入 `%APPDATA%\camcraft`，然后按 **Enter**。

要尝试其他图形后端，请打开 **Command Prompt**（`cmd.exe`），使用您的可执行文件路径运行以下命令：

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

重现问题后关闭 CamCraft。分享日志前，请检查其中是否包含个人信息。整机死机可能导致最后的消息无法写入。

请将报告和可获得的日志发送到 [GitHub issue](https://github.com/NeoTech/Camcraft/issues) 或 [CamCraft Discord](https://discord.gg/bBWjkAgX5)。发布在这些地方的报告可能是公开的。

## ARM 版 Windows 与虚拟机

Windows 发行版是 x64 构建。Windows 11 on ARM 通过 x64 仿真运行它，这会增加开销。虚拟机还取决于其向 Windows 提供的显卡适配器和驱动程序。

据一例报告，某台 Parallels ARM 虚拟机使用软件渲染器运行 CamCraft，该渲染器在 CPU 上绘图，速度较慢。这是该配置下的报告结果，并不保证其他虚拟机或 ARM PC 的兼容性。请在报告中注明虚拟机产品、Windows 版本和显卡适配器。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
