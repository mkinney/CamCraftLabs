+++
title = "Crate 结构图"
description = "工作区中的各个 crate 以及它们之间的依赖关系。"
weight = 1
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

CamCraft 是一个 Cargo 工作区。每个 crate 只负责一项事务。

| Crate | 包 | 职责 |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | 网格、切片、2D 区域、网格修复 |
| `crates/cl` | `camcraft-cl` | 刀位（CL）运动流 |
| `crates/tools` | `camcraft-tools` | 刀具库和刀具定律 |
| `crates/motion` | `camcraft-motion` | 刀具轨迹生成器：2D、3D、钻孔、多轴、车削 |
| `crates/sim` | `camcraft-sim` | 毛坯仿真和校验器 |
| `crates/simview` | `camcraft-simview` | 独立的 `camcraft-sim` 二进制程序：`cl` 按 CLFile 在方块毛坯中进行切削；`check` 对照机床文件、后置处理器和毛坯，评判经后置处理的 3 轴 G 代码文件。特性 `window` 添加 `camcraft-sim-window`，它在程序旁显示该检查 |
| `crates/post` | `camcraft-post` | `.cps` 后置处理器引擎和独立的 `post` 二进制程序 |
| `crates/kernel` | `camcraft-kernel` | B-rep 内核接缝：一个精简的 `Kernel` trait（基本体、布尔运算、偏置、过渡面、测量），以及用于比较候选引擎的测试台 |
| `crates/gcode` | `camcraft-gcode` | 将 3 轴铣削 G 代码（RS-274/NGC、ISO 6983）解析为 CL 刀具轨迹的解析器 |
| `crates/nclint` | `camcraft-nclint` | 按数控系统方言规则（引用数控系统手册的 JSON 数据）检查经后置处理的 G 代码；类型化的 lint 命令和 `nclint` CLI 二进制程序 |
| `crates/pathkernel` | `camcraft-pathkernel` | 单个 2D 刀具路径规划器的各阶段类型（区域、引导曲线、负荷控制、顺序、连接、进刀和退刀）及其定律 |
| `crates/gpu` | `camcraft-gpu` | 无界面 GPU 计算接缝：设备策略、能力探测、CPU 回退 |
| `crates/i18n` | `camcraft-i18n` | 界面语言：语言目录、其解析器以及 `tr!` 查找接缝 |
| `crates/ui-kit` | `camcraft-ui-kit` | 界面外壳的设计系统：主题令牌和主题文件、对比度检查、`ui-kit-gallery` 二进制程序 |
| `crates/app` | `camcraft-app` | 基于 Flecs ECS world 的文档模型、支持撤销/重做的命令、工序、后置处理、`camcraft-cli` 二进制程序及其 MCP 服务器 |
| `crates/ui` | `camcraft-ui` | egui 桌面界面 |
| `xtask` | `xtask` | 项目工具：测试门禁、打包和发布步骤 |

`assets/` 存放后置处理器（`assets/posts/*.cps`）、机床定义（`assets/machines/*.mch`）、UI 图标、字体和主题。`testdata/` 存放测试模型。

## 分层

分层是严格的：**ui → app → flecs**。UI 面板、控件和对话框从不直接访问 ECS world；它们将命令排入队列，只有 app 层的命令和系统才直接调用 Flecs。ECS 组件集中声明在一处，即 `crates/app/src/schema.rs`，并在启动时为每个二进制程序注册。

## 代码结构

- 源文件保持在约 400 行以内；不断增长的文件要沿其领域边界拆分。后置处理器脚本除外：一个 `.cps` 文件就是一个由后置处理引擎整体运行的脚本。
- 每个模块以一行来源注释开头：说明它实现了什么，以及依据哪个公开资料编写。
- 核心代码中不做任何特定于平台的假设：同一份源代码可在 Windows、Linux 和 macOS 上构建。

## 绝不崩溃，绝不过切

本项目的首要规则：输出要么正确，要么被拒绝并给出诊断信息。`unwrap()`、`expect()` 和 `panic!()` 不在测试之外使用；错误要么就地处理，要么向上传递。退化输入（零面积三角形、损坏的 STEP 文件、无意义的公差）会得到清晰的错误信息，而不是崩溃或挂起。凡是被碰撞检查或仿真标记为不安全的内容，都会阻止后置处理。

## 净室开发

CamCraft 依据公开文档、G 代码标准（RS-274、ISO 6983）和机械加工手册，重新实现用户可见的行为（工序类型、参数、工作流程）。不阅读也不复制任何厂商的代码、文本、图标、刀具库或后置处理器，新的刀具轨迹算法依据公开发表的技术文献编写。完整规程见 `AGENTS.md`。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=zh-CN&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
