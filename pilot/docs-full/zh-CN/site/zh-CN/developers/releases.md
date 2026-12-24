+++
title = "版本发布"
description = "版本号、issue、拉取请求和发版流程。"
weight = 4
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

## 版本号

版本号遵循语义化版本规范，根据本次发版范围内的提交推导（Conventional Commits：`feat:`、`fix:`、`docs:` 等）。该范围从上一个标签起到拆分点为止，另加复制到本次发版中的修复：

| 发版范围内的提交 | 发布版本 |
|---|---|
| 破坏性变更（`feat!:`、`fix!:` 或 `BREAKING CHANGE:` 脚注） | 主版本（主版本号为 0 时为次版本） |
| 任何 `feat` | 次版本 |
| 仅有 `fix`、`perf` 或 `refactor` | 不单独发布版本；随下一个次版本发布 |
| 仅有 `docs`、`test`、`ci`、`build` 或 `chore` | 不发布版本 |

只发布次版本和主版本，以 `vX.Y.0` 标签标记。

## 从 issue 到 main

工作以 GitHub issue 的形式跟踪，按 `P1` 到 `P9` 的优先级选取，数字越小越优先（`P1` 不安全或错误的输出、崩溃或数据丢失；`P2` `main` 损坏，或没有变通办法的功能回退；`P3` 有变通办法的错误行为；`P4` 到 `P9` 计划内工作、功能增强、细节打磨和以后的设想），并按工作量加权（`effort:low` 到 `effort:max`）。

1. 编写代码之前，先在 issue 中发表评论**认领**它。
2. 从最新的 `main` **创建分支**（`issue/<N>-<short-name>`）。
3. **修复**问题并附带一个锁定该更改的测试，将所做的任何决定记录在 `docs/decisions/<N>-<slug>.md` 中。
4. 用 `cargo xtask gate quick` 让它**通过门禁**。
5. **创建草稿拉取请求**，说明更改了什么、如何测试的、哪些内容未经实际运行验证，包含一行 `Changelog:`，并以 `Fixes #N` 结尾（部分完成的工作用 `Refs #N`）。
6. 门禁通过后，PR 即标记为就绪，然后由未参与编写它的评审者进行**评审**。`main` 受保护：所有更改都必须经由拉取请求进入该分支，且只使用合并提交。

`fix`、`perf`、`refactor` 或 `feat` 类 PR 在评审无问题后即可合并，破坏性变更的 PR 也是如此。有些更改还需等待维护者处理，例如放宽代理某条规则的更改，以及部分来自外部的拉取请求。

## 发版流程

一次发版依次经过拆分、门禁、打标签、合并回主线。发版进行期间，`main` 仍继续合并。

1. **发版清单**。维护者决定本次发版包含哪些未关闭的 issue 和拉取请求。清单中列出且本次发版需要等待的每个拉取请求（包括破坏性变更的），都要先合并到 `main`。
2. **拆分点**。分支 `release/vX.Y.0` 从 `main` 的某个提交开始。它接收发布提交以及本次发版所需修复的副本。发布提交包括：`cargo xtask decisions --version X.Y.0` 将决定文件汇总到 `RECOMMENDED.md` 中；编写发布说明、`CHANGELOG.md` 条目、贡献者清单和快照基准文件；然后 `cargo xtask release --version X.Y.0 --no-tag --skip-gate` 提交版本号升级。本次发版需要的修复要先合并到 `main`，再用 `git cherry-pick -x` 复制。
3. **发布门禁**。`cut.yml` 工作流的 `gate` 阶段在自托管运行器上对发布分支运行 release 门禁层级。
4. **发布 PR** `chore(release): X.Y.0`，从发布分支合入 `main`。它在打标签之前完成评审，并在标签创建之前暂不合并。
5. **打标签**。`cut.yml` 的 `tag` 阶段为发布分支上通过门禁的最新提交打上标签 `vX.Y.0`，为拆分点打上标签 `split/vX.Y.0`，并启动 `release.yml`。该工作流构建发布包，发布 GitHub 版本及其附件，并从同一个打了标签的代码树构建和发布本站点。
6. **合并回主干。**打标签之后，发布拉取请求以合并提交的方式合并到 `main`。

每次发布都会覆盖本站点，因此站点内容始终对应最新版本；旧版本保留在[发布页面](https://github.com/NeoTech/Camcraft/releases)上。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
