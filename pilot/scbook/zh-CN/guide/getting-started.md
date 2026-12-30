> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://docs.solidcraft.io/guide/getting-started.html>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/getting-started.html>.

> 非官方的 SolidCraft 手册机器翻译试行版（PILOT），仅供评估。未经母语人士审校，也未获 SolidCraft 认可。英文原文具有权威性：<https://docs.solidcraft.io/guide/getting-started.html>。

# 入门

SolidCraft 可在桌面（Windows、macOS 和 Linux）或网页浏览器中运行。设计保存为 `.sc` 文件。

## 桌面版

从 [README 的下载部分](https://github.com/tangency-labs/solidcraft#download)或[发布页面](https://github.com/tangency-labs/solidcraft/releases)下载适合您系统的安装程序，然后按照下文中适用于您系统的步骤操作。

### 起始页

SolidCraft 启动后显示起始页；左上角的房子图标可返回起始页。

<img class="dark-ui" src="../media/getting-started/start.png" alt="The start page, numbered 1 to 6">
<img class="light-ui" src="../media/getting-started/start.light.png" alt="The start page, numbered 1 to 6">

**1** 以毫米为单位的新设计（旁边是以英寸为单位的） · **2** 打开已保存的设计 · **3** 将 STEP、IGES 或网格文件作为新设计导入 · **4** 最近打开的设计 · **5** 可供探索的示例 · **6** 文件菜单：保存、导出、首选项、快捷键

示例会作为可以修改的普通设计打开；点击其缩略图即可。

<video src="../media/getting-started/sample.mp4" autoplay loop muted playsinline controls width="100%" aria-label="Clicking the Sample Plate tile on the start page: the sample opens, and the view turns to look round it"></video>

接下来，[窗口导览](ui-tour.md)介绍各部分的位置，[逐步绘制草图](sketching.md#step-by-step)开始创建您自己的零件。

### 在 Windows 上安装

安装程序（`solidcraft-windows-x64.msi`，也适用于 ARM64 和 32 位电脑）会询问 SolidCraft 供谁使用：

- **Install for all users (needs admin)**，默认选项：安装到 `C:\Program Files\SolidCraft`，并为这台电脑上的所有人设置开始菜单项、`.sc` 文件和 `solidcraft://` 链接。Windows 会请求管理员权限。
- **Install just for me**：安装到 `%LocalAppData%\Programs\SolidCraft`，仅为您的账户设置开始菜单项、`.sc` 文件、`solidcraft://` 链接，并把 `solidcraft-cli` 加入 PATH。无需管理员权限。

静默安装、更新以及在一台计算机上同时使用两种安装方式的说明，见[安装参考](install-reference.md#windows)。

### macOS

打开适合您的 Mac 的发布版 `.dmg`（Apple 芯片用 `aarch64`，Intel 用 `x86_64`），把 `SolidCraft.app` 拖到“应用程序”上。

发布版 `.dmg` 使用 Developer ID 签名并经 Apple 公证，应用和磁盘映像都带有公证票据，因此 macOS 可以正常打开 SolidCraft，离线时也一样。

自行构建的副本，或来自没有签名密钥的分支的副本，只做临时签名（ad hoc）而未经公证，因此 macOS 会在首次启动时阻止它，并显示“SolidCraft can't be opened, because Apple can't verify if the app is vulnerable”（SolidCraft 无法打开，因为 Apple 无法验证该应用是否存在漏洞）。打开 **System Settings › Privacy & Security**，向下滚动到有关 SolidCraft 的消息，点击 **仍然打开** 并确认：此后应用即可正常打开。

<a id="linux-appimage"></a>

### Linux AppImage

将下载的 `.AppImage` 文件设为可执行，然后打开它。首次打开时，它会把 SolidCraft 添加到桌面的菜单中。如果它无法启动，请参阅[安装参考](install-reference.md#linux-appimage)。

### Linux apt 仓库

在 Debian、Ubuntu、Mint、Pop!_OS 和其他基于 Debian 的发行版上（x86-64 和 ARM64，glibc 2.35 或更新：Ubuntu 22.04、Debian 12 及更高版本），只需添加一次 SolidCraft 的 apt 仓库，之后 `sudo apt update && sudo apt upgrade` 就会像其他软件包一样带来每个新版本：

```sh
sudo apt install -y curl gpg
curl -fsSL https://apt.solidcraft.io/solidcraft.gpg | sudo gpg --dearmor --yes -o /usr/share/keyrings/solidcraft.gpg
echo "deb [signed-by=/usr/share/keyrings/solidcraft.gpg] https://apt.solidcraft.io stable main" | sudo tee /etc/apt/sources.list.d/solidcraft.list
sudo apt update
sudo apt install solidcraft
```

### Linux Flatpak

请用发行版的软件包管理器安装 Flatpak。若要安装后能收到更新，请把提供所需 Freedesktop 运行时的 Flathub 和 SolidCraft 应用源添加到同一个用户安装中：

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --user --if-not-exists solidcraft https://docs.solidcraft.io/flatpak/solidcraft.flatpakrepo
flatpak install --user solidcraft io.tangencylabs.solidcraft
flatpak run io.tangencylabs.solidcraft
```

<a id="linux-snap"></a>

### Linux Snap

在 Ubuntu 和其他带 snapd 的发行版上，下载最新发布版的 [x86-64 版 Snap 包](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-x86_64.snap)或 [ARM64 版 Snap 包](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-aarch64.snap)。在下载文件夹中打开终端，安装适合您电脑的包。

x86-64：

```sh
sudo snap install --dangerous ./solidcraft-linux-x86_64.snap
```

ARM64：

```sh
sudo snap install --dangerous ./solidcraft-linux-aarch64.snap
```

Snap 安装不会自动更新；详情见[安装参考](install-reference.md#linux-snap)。

### 自行构建

要从源代码构建 SolidCraft，请安装 [rustup](https://rustup.rs/)。首次在仓库中运行 `cargo` 时，rustup 会安装仓库固定的 Rust 版本（`rust-toolchain.toml`，1.100.1）：

```sh
git clone https://github.com/tangency-labs/solidcraft && cd solidcraft
cargo run --release -p solidcraft -- --sample   # opens with a sample part
```

`solidcraft part.step` 将 STEP、IGES、3MF、STL 或 OBJ 文件作为新设计打开，`solidcraft design.sc` 打开已保存的设计。Windows 版本可在 Linux 上用 `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft` 交叉编译。

## 网页版

同一个应用也可以在浏览器中运行：[在网页上打开 SolidCraft](../app/)。设计保存在浏览器的私有文件存储中，这需要 HTTPS 或 localhost。首次访问之后，它也可以离线工作。

能够安装网页应用的浏览器会在“文件”菜单中添加 **安装应用…**：它把 SolidCraft 安装为有独立窗口和启动器图标的应用，与该页面一样可离线工作。在 Chrome、Edge 和其他 Chromium 浏览器中，它显示浏览器的安装提示；SolidCraft 安装后，该菜单项就会消失。Safari 没有这样的提示，因此该菜单项改为显示操作步骤：在 iPhone 和 iPad 上是 Share › Add to Home Screen，在 Mac 上是 File › Add to Dock（Safari 17 或更新版本）。

可供提前试用的构建、打开设计的链接、嵌入网页、使用 Docker 自托管以及各浏览器的特殊问题，见[安装与托管参考](install-reference.md#web-app)。

<a id="cli"></a>

## 命令行

`solidcraft-cli` 无需窗口即可运行同样的命令：

```sh
cargo run --release -p solidcraft-cli -- commands                       # every command, as JSON
cargo run --release -p solidcraft-cli -- run examples/bracket.json --out bracket.step
cargo run --release -p solidcraft-cli -- eval examples/bracket.json     # volume, area, faces…
cargo run --release -p solidcraft-cli -- snapshot examples/bracket.json --out bracket.png
cargo run --release -p solidcraft-cli -- exec solid.box '{"length": 20, "width": 10, "height": 5}'
cargo run --release -p solidcraft-cli -- run mechanism.json --in arm.sc  # with a motion.export_animation step: a GIF
```

脚本是一个命令列表：

```json
{"commands": [
  {"command": "sketch.create", "params": {"plane": "XY"}},
  {"command": "sketch.rectangle.two_point", "params": {"p0": [0, 0], "p1": [40, 30]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "solid.extrude", "params": {"distance": 20}},
  {"command": "solid.fillet", "params": {"edges": [[0, 0, 10]], "radius": 3}}
]}
```

![由 solidcraft-cli snapshot 渲染的支架示例](../generated/bracket.png)

除非表达式另有说明（`"1 in"`、`"30 deg"`），单位为毫米和度，Z 向上。

[命令行参考](cli-reference.md)介绍使用 `snapshot` 生成图片、退出状态、网格质量、为单次运行设置参数、计时，以及把设计转换为脚本。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fgetting-started.md%20%28zh-CN%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=zh-CN&commit=6bd4f8ebfa7ab119e8cd663a6d4a5ed74ae655f5) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fgetting-started.md%20%28zh-CN%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=zh-CN&commit=6bd4f8ebfa7ab119e8cd663a6d4a5ed74ae655f5)。
