> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://docs.solidcraft.io/introduction.html>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/introduction.html>.

> 非官方的 SolidCraft 手册机器翻译试行版（PILOT），仅供评估。未经母语人士审校，也未获 SolidCraft 认可。英文原文具有权威性：<https://docs.solidcraft.io/introduction.html>。

# SolidCraft

SolidCraft 是用纯 Rust 编写的开源参数化 3D CAD 应用程序。在平面上绘制草图，对草图添加约束并标注尺寸，用时间线上的特征把轮廓变成实体，修改一个参数即可看到整条时间线重新生成。

![SolidCraft 中的示例板](generated/sample-plate.png)

它的运行形式有：

- 适用于 Windows 和 Linux 的**桌面应用**（egui + wgpu）；
- 浏览器中的**网页应用**（wasm、WebGPU 或 WebGL2），[在此试用](app/)；
- **无界面命令行程序**，即 `solidcraft-cli`，可运行命令脚本、测量和导出；
- **MCP 服务器**，供 AI 代理建模，可无界面运行，也可驱动正在运行的应用。

用户能做的一切都是带 JSON 参数的*命令*。工具栏、对话框、脚本、命令行程序、控制通道和 MCP 运行的都是同一批命令，因此凡是能点击完成的操作，也都能用脚本执行、测试或交给代理。

SolidCraft 尚处早期。草图绘制、实体建模、参数、带接头的组件、钣金和塑料外壳子集已可使用；曲面、工程图、CAM 和仿真推迟实现。[路线图](https://github.com/bherbruck/solidcraft/blob/main/ROADMAP.md) 有详细说明，[功能列表](dev/features.md) 按领域列出每条命令，[参考测试](dev/oracle.md) 用解析值和 FreeCAD 的值检验建模结果。

新设计保存为 `.sc`。现有的 `.solidcraft` 设计仍可打开，保存时保持其名称；`solidcraft-cli` 命令保持其名称和行为。

本手册分为两部分：面向使用 SolidCraft 建模的用户的**用户指南**，以及面向参与 SolidCraft 开发的人员的**开发者指南**。[命令参考](reference/commands.md) 在每次构建时由代码生成。

SolidCraft 采用 MIT OR Apache-2.0 许可。它是独立的：其行为依据公开文档、通用 CAD 惯例和用户反馈设计，参考测试使用解析值和开源工具。SolidCraft 与 Autodesk、Dassault Systèmes、PTC 或任何其他 CAD 厂商均无关联；Fusion、SolidWorks 和 Onshape 等产品名称是其各自所有者的商标，在此仅用于说明兼容性。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20introduction.md%20%28zh-CN%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fintroduction.md&language=zh-CN&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20introduction.md%20%28zh-CN%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fintroduction.md&language=zh-CN&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f)。
