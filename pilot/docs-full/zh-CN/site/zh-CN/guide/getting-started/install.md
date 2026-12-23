+++
title = "安装"
description = "下载适合所用计算机的那一个文件，然后按步骤安装。"
weight = 1
aliases = ["guide/install/"]
+++

> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> 此页面为机器翻译，尚无母语人士校对。如与英文页面不一致，以英文页面为准。

CamCraft 是尚未到 1.0 版本、供测试使用的软件。切削金属之前，请在机床自带的仿真中检查每个程序，并在主轴关闭、Z 轴抬高的状态下空运行。

下载无需 GitHub 账户。打开[最新发布版本](https://github.com/NeoTech/Camcraft/releases/latest)，向下滚动到 **Assets** 列表，点击其中一个文件。忽略名为 **Source code** 的两个文件：它们是给程序员用的。

## 应下载哪个文件？

| 您的计算机 | 下载此文件 | 然后 |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`，例如 `camcraft-0.30.0-win-x64-setup.exe` | 双击该文件，然后按安装程序的提示操作。 |
| 搭载 Apple Silicon（M1 或更新型号）的 Mac | `camcraft-<version>-macos-arm64.dmg`，例如 `camcraft-0.30.0-macos-arm64.dmg` | 打开该文件，将 CamCraft 拖到“应用程序”文件夹。 |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`，例如 `camcraft-0.30.0-linux-x86_64.AppImage`；在 Ubuntu 或 Debian 上也可下载 `.deb` | 见下文的 Linux 步骤。 |

`<version>` 代表发布版本号，例如 `0.30.0`。您的文件名中包含该版本号。

Intel Mac：目前还没有现成的下载文件；请到 [Discord](https://discord.gg/bBWjkAgX5) 上询问。

## Windows

1. 下载 `camcraft-<version>-win-x64-setup.exe`。
2. 双击该文件。它仅为当前用户安装，不会要求输入管理员密码。
3. 由于安装程序较新且下载量不大，Windows 可能会显示蓝色的 **Windows protected your PC**（SmartScreen）提示框。点击 **More info**，然后点击 **Run anyway**。仅当该文件是从 CamCraft 发布页面下载的，才可运行。
4. 从“开始”菜单启动 **CamCraft**。

如果应用在启动时关闭、画面冻结，或需要报告问题，请参阅 [Windows 故障排除](@/guide/reference/windows-troubleshooting.md)。

## macOS

1. 下载 `camcraft-<version>-macos-arm64.dmg`。它适用于搭载 Apple Silicon（M1 或更新型号）的 Mac。
2. 打开该文件，将 `CamCraft.app` 拖到“应用程序”文件夹。
3. 从“应用程序”文件夹打开 CamCraft。如果 macOS 提示无法检查该应用或阻止其运行，请先尝试打开一次该应用。如果信任此下载文件，请进入 **System Settings → Privacy & Security**，向下滚动并选择 **Open Anyway**。请参阅 [Apple 的首次启动说明](https://support.apple.com/en-us/102445)。

使用 Developer ID 凭据构建的发布版本经过签名和公证。其他构建版本使用临时（ad hoc）签名，因此 macOS 15 或更高版本可能会要求执行上述步骤。

## Linux

AppImage（适用于任何发行版；无需安装任何内容）：

1. 下载 `.AppImage` 文件。
2. 在文件管理器中右键单击该文件，选择 **属性**，再选择 **Permissions**，然后允许将该文件作为程序执行（具体措辞因桌面环境而异）。在终端中对该文件执行 `chmod +x` 效果相同。
3. 双击该文件，或从终端运行它。

Ubuntu 或 Debian：下载 `.deb`，用软件安装器打开（或用包管理工具安装），然后从应用程序菜单启动 **CamCraft**，或运行 `camcraft`。

## 其他格式

- **Windows 便携版 zip：**解压到任意位置，然后运行 `camcraft-ui.exe`。
- **Linux DEB 或 RPM：**安装软件包，然后从应用程序菜单启动 **CamCraft**，或运行 `camcraft`。
- **Linux TAR.GZ：**解压后，在解压出的文件夹中运行 `./camcraft-ui`。
- **Snap：**`sudo snap install --dangerous ./camcraft-*.snap`，然后运行 `camcraft`。
- **Flatpak：**`flatpak install --user ./camcraft-*.flatpak`，然后 `flatpak run io.github.NeoTech.Camcraft`。首次使用时会另行下载 Freedesktop 运行时。
- **Arch Linux：**安装发布版本中的 `pkg.tar.zst`，或在仓库的 `aur/` 文件夹中用 `makepkg -si` 构建其中的打包脚本。
- **macOS ZIP：**可解压此文件来代替使用 DMG。应用从 `CamCraft.app/Contents/MacOS/camcraft-ui` 运行，命令行工具（`camcraft-cli`）和后处理器（`post`）位于同一个 `MacOS` 文件夹中。文件名为 `camcraft-<version>-macos-arm64.zip`。
- 如需校验下载的文件，`SHA256SUMS.txt` 中列出了每个文件的校验和。

## 压缩包中包含的内容

便携版压缩包包含桌面应用（`camcraft-ui`）、命令行工具（`camcraft-cli`）、独立后处理器（`post`）以及应用所需的资源：后处理器、机床定义、图标、字体和主题。每个压缩包中的 `TESTING.md` 列出了手动测试检查项。

## 从源代码构建

需要 Rust 1.95 或更高版本。

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

命令行的说明及可运行示例见[命令行](@/guide/automate/cli.md)。

下一步：在[首次运行](@/guide/getting-started/first-run.md)中制作第一个零件。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28zh-CN%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28zh-CN%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=zh-CN&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
