+++
title = "使用 AI 智能体参与贡献"
description = "在 CamCraft 上开始使用 Claude Code、从 issue 到合并的流程，以及在多台机器上运行智能体的经验。"
weight = 5
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

CamCraft 的大多数改动由 AI 编程智能体（Claude Code、Codex 等）编写，贡献者在自己的机器上运行这些智能体。本页面介绍实际操作方面的内容：如何起步、工作如何从 issue 流转到 `main`，以及我们踩过的坑。规则本身见 [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md)；如果本页面与 `AGENTS.md` 有出入，以 `AGENTS.md` 为准。

提问和协调在 [CamCraft Discord](https://discord.gg/bBWjkAgX5) 上进行。

## 第一个小时

1. 在 [CamCraft Discord](https://discord.gg/bBWjkAgX5) 上**打个招呼**：说说手头有什么 CNC 机床，以及想做哪方面的工作。
2. **需要准备：**
   - 一个 GitHub 账户，以及已登录（`gh auth login`）的 [GitHub CLI](https://cli.github.com/) - 智能体用它读取 issue 和创建 PR；
   - [Rust](https://rustup.rs/) 稳定版和 `git`；在 Linux 上，构建 GUI 还需要 `pkg-config`、`libwayland-dev`、`libxkbcommon-dev` 和 `libx11-dev`（Debian/Ubuntu 中的包名）；
   - 一个 AI 编程智能体。Claude Code 需要付费的 Claude 订阅计划或 API 额度；起步时 Pro 计划就够用，用量较大则需要 Max 计划。其他智能体（Codex 等）也可以用 - 它们读取同一份 `AGENTS.md`；
   - 可用磁盘空间：起步约需 30 GB，每增加一个 worktree 还需更多（见下文）。
3. **Fork、克隆、构建：**在 GitHub 上 fork `NeoTech/Camcraft`，克隆自己的 fork，将原仓库添加为 `upstream`，然后运行起来看看：

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   首次构建需要一些时间；之后的构建很快。`/fork-sync` 技能会让 fork 的 `main` 和流程文件与项目保持同步。
4. **找第一个 issue：**尚未关闭、无人认领且工作量标签较小的缺陷 - [P3/P7 缺陷，工作量低或中](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium)。阅读该 issue 及其评论，然后发评论认领。
5. **让智能体来做：**在 Claude Code 中，`/work-issue <number>` 会执行下述完整流程。在将它生成的草稿 PR 标记为就绪之前，请先阅读。

## 开始使用 Claude Code

1. 安装 [Claude Code](https://claude.com/claude-code) 和 Rust 稳定版工具链，然后 fork 并克隆仓库。
2. 在克隆出的目录中启动 Claude Code。它会自动读取 `AGENTS.md`，`.claude/skills/` 中的项目技能可作为斜杠命令使用：
   - `/work-issue` - 认领一个 issue，从最新的 `main` 创建分支，修复问题并附上锁定测试，运行快速门禁，创建草稿 PR。
   - `/gh-issues` - 按项目要求的方式读取、提交和更新 issue。
   - `/gate` - 运行某一级测试门禁。
3. 可选：CamCraft 带有一个 MCP 服务器（`camcraft-cli mcp`），智能体可以借此在无界面模式下操作 CAM 文档，以复现缺陷或检查结果（[AI 与自动化](@/guide/automate/ai.md)）。

带有 `effort:low` 或 `effort:medium` 的 `P3` 或 `P7` issue 很适合作为第一个任务。缺陷（`P1`-`P3`）永远是最受欢迎的。

## 从 issue 到 `main`

1. **先查看有哪些尚未关闭的事项。**开始之前，在未关闭的 PR 和 issue 中搜索是否有相同的改动：同一缺陷的另一个编号，或改动相同文件的 PR（`gh pr list --state open --json number,title,files`）。如果已经有人在做，请在那里评论，而不要另起一份 - 同一改动的两个 PR 不可能都合入。
2. **挑选并认领。**未关闭的 issue 就是工作清单，按优先级排序（`P1` 最先；`P?` 已暂停，不要处理）。发评论 `claimed: <who> · <plan>` 即可认领 issue - 评论即认领。请先阅读评论：如果他人的认领仍然有效，说明该 issue 已被占用。
3. **从最新的 `main` 创建分支**，每个分支一个 issue，最好每个 issue 一个 git worktree。
4. **修复时附上锁定测试** - 即修复前失败、修复后通过的测试。运行快速门禁：`cargo xtask gate quick --base main`。
5. **创建草稿 PR。**审查者会检查 PR 正文，因此第一次就要把内容写全：
   - 改了什么、读数（数值，改动前后）、锁定测试的名称，以及哪些内容*没有*经过验证；
   - `Changelog:` 附一行说明（文档/测试改动则写 `none`）；
   - `Fixes #N`（部分完成的工作则用 `Refs #N`）；
   - 如果改动了流程文件（`AGENTS.md`、`.claude/`、`xtask/`、门禁脚本），写上 `Process change: yes`；
   - 任何可见的 UI 改动都要附**改动前后的截图**，图片放在 fork 中一个只存图片的分支上（绝不要放进 PR 分支本身）；
   - 新增任何顶层测试二进制文件都要说明理由（或者把测试加到现有的测试套件中）。
6. 当门禁通过（绿色）且正文完整时，**将其标记为就绪**。
7. **审查。**项目的审查者会检查 PR：将其与 `main` 合并后构建，运行它涉及的测试，并对照项目规则阅读。可能影响后置处理输出的 G 代码、碰撞、仿真或几何的改动，会接受更深入的安全审查。发现的问题以 PR 评论形式返回；请在同一分支上用普通推送修复（绝不要强制推送）。
8. **合并。**审查无问题后，由维护者合并。如果 `main` 有了新提交、PR 出现冲突，在被要求时将 `main` 合并到自己的分支 - 不必追着每一次合并更新。

**一个系列从确定整体形态开始。**如果某项功能需要多个层叠的 PR，请先创建第一个，并说明它是一个系列的开头。当它确定了其他部分要依赖的形态（类型、文件格式、API、项目文件字段）时，会在后续部分合入之前接受设计审查 - 这比返工五个 PR 代价低。

缺少书面材料（截图、`Process change:`、`Changelog:`）是需要第二轮审查的最常见原因。在正文上花十秒钟，可以省下一小时的复审时间。

## 技巧与常见陷阱

- **磁盘。**每个 worktree 都有自己的 `target/`：普通构建占 10-25 GB，在其中运行过发布模式的重型测试通道后则占 150-200 GB。PR 合并后请删除对应的 worktree（`git worktree remove`）；如果同时运行多个智能体，请留意剩余空间。
- **编译缓存。**[sccache](https://github.com/mozilla/sccache) 使新建 worktree 的代价很低：当它位于 `PATH` 中时，`cargo xtask gate` 会自动使用它。绝不要设置 `CARGO_TARGET_DIR`（它会破坏跨 worktree 的缓存，并使并发构建之间的 crate 混在一起）。如果构建卡住，可能是某个 sccache 服务器僵死了：执行 `sccache --stop-server` 后重新构建。
- **每个检出目录只运行一个门禁。**某个检出目录中有门禁正在运行时，不要在其中拉取代码或切换分支；为每个并发任务分配各自的 worktree。
- **耗时命令。**构建和门禁需要数分钟。请在后台（或在子智能体中）运行，而不要让会话阻塞。
- **并非由自己引起的失败。**如果某个重型测试失败，先在不带任何改动的 `main` 上检查：在 `main` 上同样出现的失败不会阻止 PR 合入。
- **Windows。**仓库固定使用 LF 行尾（`.gitattributes`）。在混合 GPU 笔记本电脑（两块图形适配器）上，GPU UI 测试可能不稳定。
- **macOS。**默认的 APFS 卷不区分大小写：如果测试创建的文件名仅大小写不同，这些测试在该系统上的行为会有差异。

## 使用多台计算机

如果每台机器运行自己的小型任务池，智能体可以很好地扩展到多台机器上：

- **每台机器一个队列。**一个记录任务（`work N`、`review N`、`fixup N`）的文本文件，加上并发任务数上限；一有空位，循环脚本就启动下一个任务。由一个协调会话通过 SSH 向各队列派发任务。
- **每个任务一个 worktree 和一个 `target/`。**共用构建目录会相互破坏。
- **避免重复工作。**在将审查或修复加入队列之前，确认没有其他机器正在为同一 PR 和提交执行同样的工作。同一个 worktree 中的两个审查者会互相覆盖。
- **按机器能力分配任务。**大型 PR（门禁包含 1,000+ 个测试步骤）应放在最快的机器上；小型审查在任何机器上都可以运行。
- **控制订阅用量的节奏。**为每个 AI 订阅计划设定每周预算，并分摊到整周，以免某个忙碌的日子把它用尽；将低成本工作（问题分类、批量梳理 issue、调研）交给更便宜的模型。

## 使用子智能体

- 让**子智能体**运行检查关卡、评审和调研，主会话则继续做规划；它们的结果会以简短摘要的形式返回。
- **切勿让编写改动的智能体评审它自己的改动**——独立的评审者能发现因作者自身上下文而被掩盖的问题。
- **安全级别的工作使用更强的模型**（刀具轨迹、后处理器、仿真、几何），文书检查和议题分类则使用更便宜的模型。
- 给子智能体的任务说明要具体：议题或 PR 编号、要检查什么，以及不得改动什么。

## 不会编程？无需智能体也能帮忙的方式

### 议题就是待办清单

CamCraft 的每一项工作都是一个开放的 [GitHub 议题](https://github.com/NeoTech/Camcraft/issues)：缺陷、功能、调研、文档。没有单独的路线图。这意味着，即使不写代码，议题列表也是帮助能够发挥作用的地方：

- **阅读并评论。**“我在 <machine> 上使用版本 X 时也遇到了这个问题”这样的评论，或者一个能展示问题的模型，都能让议题更容易修复，并提高它的优先级。
- **提交高质量的议题。**使用模板（缺陷、刀具轨迹、UI/UX、功能）。一份好的缺陷报告包括：做了什么、发生了什么、预期是什么、CamCraft 版本、机床和数控系统，以及项目文件（`.cc`）或模型（如果可以分享）。每个议题只写一个问题。
- **验证修复。**当某个议题写着“fixed in PR #N”（已在 PR 中修复）时，在自己的机床上试一试并评论结果，就是实实在在的帮助。

### 贡献设计

测试零件很有价值：真实的形状能发现真实的缺陷。如果你设计零件（用 SolidCraft 或任何 CAD）：

- 把**你自己的**模型，或者许可证允许分享的模型，发到它能暴露问题的那个议题中（附上 STEP 文件，或包含该模型的 `.cc` 项目）。
- “本应很简单，但 CamCraft 拒绝处理或切削错误”的零件是最有价值的。请说明你预期会发生什么。
- 不要上传供应商的 CAD 文件，也不要上传许可证禁止分享的下载模型；请改为描述其形状。

## 我有一台数控机床——如何让它在 CamCraft 中用起来？

1. **查看现有内容。**CamCraft 在 [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) 中提供机床文件，在 [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts) 中提供后处理器（G-code 方言）：Mach3、Mach4、LinuxCNC、grbl/grblHAL、Tormach PathPilot、Fanuc、Haas、Heidenhain、Sinumerik、Mazak 等。如果其中有你的数控系统的方言，选一个相近的机床文件并设置你的行程——今天就可以开始使用。
2. **如果没有你的数控机床**，请创建一个标题为 `Machine: <make model>` 的议题（或在 Discord 上询问），并提供：
   - 数控系统及其版本（例如“Mach3”“LinuxCNC 2.9”“Fanuc 0i-MF”）；
   - X、Y 和 Z 轴的行程，以及使用英寸还是 mm；
   - 主轴转速范围、自动换刀装置还是手动更换刀具、冷却液、测头；
   - 使用哪些工件坐标系（G54...）；
   - 一段已知数控系统能够接受的简短程序，由你手工编写或摘自数控系统手册。
3. **首次切削应为空切。**在切削金属或木材之前，先让每个新程序在零件上方运行一遍（或在数控系统的仿真器中运行），并报告数控系统的反应——报警、停在哪一行，以及任何意外情况。

## 净室原则：哪些可以用，哪些不能用

CamCraft 是一个净室项目：它只依据公开标准、数控系统和机床手册、通用机械加工知识以及我们自己的测试构建——绝不依据其他 CAM 产品的代码或输出。这样，项目才能始终可以自由使用和分享。具体来说：

- **欢迎提供：**你自己的模型和项目文件；手工编写的程序；数控系统和机床手册；公开的 G-code 参考资料（RS-274、ISO 6983）；在自己机床上测得的数据和拍摄的照片。
- **请不要发送：**由其他 CAM 程序（例如 Fusion 360 或 HSMWorks）生成的 G-code 或后处理器、它们的刀具库、它们对话框的截图或从其帮助中复制的文字。即使是作为“应该是这个样子”的示例，我们也不能阅读。请改用自己的话描述你想要的行为。

## 智能体能帮的不只是写代码

每当遇到障碍，就用大白话问它：

- **解释某个步骤。**“这条评审意见要我做什么？”“这个错误是什么意思？”“带我逐步理解这个议题。”
- **截图。**它可以把截图裁剪到关键部分，或者通过 UI 测试框架以无界面方式渲染 CamCraft 面板——UI 改动需要的改动前后对比图，用这种方法很方便。
- **整理成文。**把你看到的情况写成清晰的缺陷报告、PR 描述或评论，并包含评审者关注的细节。
- **替你阅读手册。**找出数控系统手册中相关的部分，或者逐行检查一段简短的 G-code 程序。
- **发送前检查。**“我的 PR 正文是否包含了评审者需要的所有内容？”

## 如果有不清楚的地方

1. 先问你的智能体——它已经读过项目规则。
2. 在 [CamCraft Discord](https://discord.gg/bBWjkAgX5) 上提问。任何问题都不嫌小。
3. 如果本页面或指南有不清楚的地方，那就是一个缺陷：请在 Discord 上指出，或创建一个议题。我们宁愿修改文档，也不愿失去一位帮手。

## 我们都是志愿者

这里的每个人都在奉献自己的时间，每一点帮助都有用：一条评论、在自己机床上做的一次测试、一处错别字修正、一个能展示缺陷的模型、一个 PR。请保持耐心——一次评审可能需要几个小时或一天。请友善待人——相信对方的善意，向他人致谢，反馈要对事不对人。随时欢迎新帮手。

## 常见问题

**我不懂 Rust，还能帮忙吗？**能。Rust 代码由智能体编写；你负责引导它，阅读它所说的已完成内容，并检查结果是否满足议题的要求。很多帮助完全不需要写代码：在真实的机床和数控系统上测试某个构建版本、发送出问题的模型和 G-code、对照数控系统手册检查后处理器、试用某个发布版本并说出哪里让你困惑，或者改进指南。

**AGENTS.md 很长，我必须读吗？**不必——你的智能体会读。从上面的“你的第一个小时”开始。当评审要求修改时，评论中会说明要改什么以及为什么。

**我担心会把东西弄坏。**你无法弄坏 `main`：每项改动都要经过 PR、评审和测试，未经这些环节，任何内容都不会到达机床。一个最终没有下文的草稿 PR 不会造成任何损失；关闭它，换一个议题试试。

**我的智能体走错了方向。**让它停下来，查看它改了什么（`git diff`），然后要么把它引导回正轨，要么在新分支上重新开始。议题要保持小而专一：一个缺陷，一个 PR。

**要花多少钱、多少时间？**一个小修复通常需要一次智能体会话，以及分散在一天中的一两个小时的关注（评审进行时你可以做别的事）。一开始请挑选 `effort:low` 或 `effort:medium` 的议题；它们消耗的 AI 订阅额度最少。

**我的电脑配置低或速度慢。**在一个 worktree 中一次只处理一个议题，安装 sccache，并在相应的 PR 合并后删除 worktree。测试和反馈问题与写代码一样有帮助。

**我有数控机床，但没有开发环境。**数控机床的拥有者是最有用的帮手之一：真实的数控系统能发现测试发现不了的问题。请参阅上面的“我有一台数控机床”，并在 Discord 上说明你有什么设备；我们会发送小程序供检查（务必先空切或空运行）。

**我感到无从下手。到底该从哪里开始？**在 Discord 上打个招呼，告诉我们你有什么、喜欢做什么。会有人给你指一件小事。这里的每位贡献者都是从一个小议题开始的。

## 在哪里交流

- [CamCraft Discord](https://discord.gg/bBWjkAgX5)——提问、测试机床、协调工作。
- [craftydevs.org](https://www.craftydevs.org/)——CamCraft 和 SolidCraft 这一对开源 CAM 与 CAD 软件，附有各项目网站、GitHub 和状态看板的链接。

感谢 SolidCraft 的贡献者指南，我们在此改编了其中“先看看有哪些开放事项”“几分钟即可运行”和“系列中的第一个 PR”等思路（Apache-2.0）。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
