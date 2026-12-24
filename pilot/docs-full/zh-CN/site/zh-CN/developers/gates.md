+++
title = "测试门禁"
description = "三个门禁层级，使用 cargo xtask gate 在本地运行。"
weight = 3
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

测试在本地运行，任何操作系统均可，通过工作区 `xtask/` crate 提供的一条命令执行：`cargo xtask gate <tier>`。共有三个层级，因此某项更改绝不会被耗时数小时的无关测试拖住。另有一条单独的轻量通道供评审使用。

| 层级 | 时机 | 运行内容 | 目标耗时 |
|---|---|---|---|
| `quick` | 每次更改 | 仅运行 diff 涉及的测试二进制程序和测试函数，使用 debug 模式 | 5 分钟以内 |
| `batch` | 一批提交之前 | 除慢速套件外的所有 debug 测试套件、UI 套件以及 clippy | 20 分钟以内 |
| `release` | 发版时 | 全部内容，包括以 release 模式运行的被忽略的重型通道 | 需要多久就多久 |

`cargo xtask gate light` 在评审和合并时，以 release 模式运行重型测试的轻量对应版本（较小的测试固件或缩减的测试集）。

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

日志写入 `gate-logs/<tier>-<timestamp>/`。脚本 `scripts/gate.ps1`（PowerShell）和 `scripts/gate.sh`（bash）是转发到 `cargo xtask gate` 的简单包装脚本。`cargo xtask gate` 命令本身在 Windows、macOS 和 Linux 上完全相同。

## 测试所做的更改，而不是测试一切

一项修复由锁定它的测试来证明，这些测试逐个运行。只有当更改涉及某个测试套件所覆盖的内容时，才运行整个套件；每个套件的文件头都列出了它覆盖的模块（即它的门禁映射），`quick` 根据这些映射选择套件。

## 测试的存放位置

- `crates/app/tests/`：应用和命令测试，共享的测试固件位于 `tests/common/`。
- `crates/ui/tests/`：启动真实应用的 UI 测试；运行时将工作目录设为 `crates/ui`。
- 其他每个 crate 都带有自己的测试。刀具轨迹和 G 代码的基准（golden）输出位于 `tests/golden/` 下。
- 在 debug 模式下耗时超过约一分钟的测试标记为 `#[ignore]`，并注明其重型通道，在 release 层级中运行。
- UI 像素快照只在 release 层级中运行。拉取请求从不更改快照 PNG；结构测试以在每种操作系统上都成立的文本形式，断言每个快照所守护的内容。

## GitHub Actions

Actions 分钟数有预算限制，拉取请求本身不会启动任何运行。每次推送到 `main` 都会在自托管运行器上运行 batch 层级（`post-merge.yml`）。`release.yml` 从 `vX.Y.0` 标签构建并发布一个版本（以及本站点）。在分支上手动启动的普通运行仅作为检查进行构建，不发布任何内容；在 `vX.Y.0` 标签上手动启动的运行会执行发布，与 `cut.yml` 的标签阶段相同。从 `site/*` 分支发起的 `site_only` 运行只部署站点，不发布版本。发版工作流（`cut.yml`）和拉取请求测试运行器（`pr-test.yml`）需手动启动，并使用自托管运行器。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
