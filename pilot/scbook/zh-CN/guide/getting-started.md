> **尚未完成。** 这是翻译预览，不是官方文档。官方文档请见 <https://docs.solidcraft.io/guide/getting-started.html>。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/getting-started.html>.

> 非官方的 SolidCraft 手册机器翻译试行版（PILOT），仅供评估。未经母语人士审校，也未获 SolidCraft 认可。英文原文具有权威性：<https://docs.solidcraft.io/guide/getting-started.html>。

# 入门

桌面可执行文件是 `solidcraft`，命令行程序是 `solidcraft-cli`，设计保存为 `.sc`（早期版本的 `.solidcraft` 设计仍可打开，保存时保持其名称）。以原产品名称发布的版本中的设计、设置和安装配置仍可继续使用（见[兼容性说明](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md)）。

## 桌面版

从 [README 的下载部分](https://github.com/tangency-labs/solidcraft#download)或[发布页面](https://github.com/tangency-labs/solidcraft/releases)下载适合您系统的安装程序，或用 [rustup](https://rustup.rs/) 自行构建。首次在仓库中运行 `cargo` 时，rustup 会安装仓库固定的 Rust 版本（`rust-toolchain.toml`，1.99.1）：

```sh
git clone https://github.com/tangency-labs/solidcraft && cd solidcraft
cargo run --release -p solidcraft -- --sample   # opens with a sample part
```

`solidcraft part.step` 将 STEP、IGES、3MF、STL 或 OBJ 文件作为新设计打开，`solidcraft design.sc` 打开已保存的设计。Windows 版本可在 Linux 上用 `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft` 交叉编译。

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

更新会保持原来的选择：安装程序和 SolidCraft 自带的 **安装** 按钮，会为所有用户更新“为所有用户安装”的安装，为您本人更新“仅为我安装”的安装。两种安装可以同时存在于一台电脑上；各自独立更新和卸载，两者并存时，您自己的 `.sc` 文件和 `solidcraft://` 链接会打开仅为您安装的那一份。

用于脚本和部署工具的静默安装：

```bat
:: For all users (run as administrator), as before
msiexec /i solidcraft-windows-x64.msi /qn
:: Just for me, no administrator
msiexec /i solidcraft-windows-x64.msi ALLUSERS=2 MSIINSTALLPERUSER=1 /qn
:: Uninstall an install just for me
msiexec /x solidcraft-windows-x64.msi ALLUSERS=2 MSIINSTALLPERUSER=1 /qn
```

对“仅为我安装”的安装进行静默更新，需要同样的两个属性。没有这两个属性时，静默安装是为所有用户安装，一直如此。同一版本对同一个人只能以一种方式安装：要切换，请先卸载它，或以另一种方式安装更新的版本。除非 `DisableMsi` 策略允许，Windows Server 只允许管理员运行安装程序，因此在那里“仅为我安装”需要把该策略设为 0。

<a id="macos"></a>

### macOS

打开适合您的 Mac 的发布版 `.dmg`（Apple 芯片用 `aarch64`，Intel 用 `x86_64`），把 `SolidCraft.app` 拖到“应用程序”上。

发布版 `.dmg` 使用 Developer ID 签名并经 Apple 公证，应用和磁盘映像都带有公证票据，因此 macOS 可以正常打开 SolidCraft，离线时也一样。

自行构建的副本，或来自没有签名密钥的分支的副本，只做临时签名（ad hoc）而未经公证，因此 macOS 会在首次启动时阻止它，并显示“SolidCraft can't be opened, because Apple can't verify if the app is vulnerable”（SolidCraft 无法打开，因为 Apple 无法验证该应用是否存在漏洞）。打开 **System Settings › Privacy & Security**，向下滚动到有关 SolidCraft 的消息，点击 **仍然打开** 并确认：此后应用即可正常打开。也可以在终端中移除隔离标志：

```sh
xattr -dr com.apple.quarantine /Applications/SolidCraft.app
```

从以原产品名称发布的版本更新时，请按 [macOS 升级说明](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md#macos) 操作，以便替换旧版本，而不是再安装一份。

提示：为方便使用命令行，可把可执行文件符号链接到 `usr/local/bin`，或 `PATH` 中的其他位置。

```
sudo ln -s /Applications/SolidCraft.app/Contents/MacOS/SolidCraft /usr/local/bin/SolidCraft
sudo ln -s /Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli /usr/local/bin/solidcraft-cli
```
这样，`SolidCraft` 和 `solidcraft-cli` 就可以在终端中原生运行。

### Linux AppImage

首次打开 AppImage 时，它会在 `~/.local/share`（`applications/io.tangencylabs.solidcraft.desktop`、`icons/hicolor`）下添加菜单项和图标，使桌面显示正确的名称和图标。如果 [appimaged](https://github.com/probonopd/go-appimage) 已为该文件创建了菜单项，或者是 Gear Lever 或 AppImageLauncher 之类的启动器启动了它，则不会添加任何内容（并会移除 SolidCraft 先前添加的菜单项）。要永久关闭此功能，请创建空文件 `~/.local/share/solidcraft/no-desktop-integration`，或用 `SOLIDCRAFT_NO_DESKTOP_INTEGRATION=1` 启动 AppImage。

如果 AppImage 无法启动，并在 FUSE 消息之后输出 `execv error: No such file or directory`，说明 AppImageLauncher 2.x 拦截了它：它无法启动基于静态运行时构建的 AppImage，SolidCraft 的正是如此。请将 AppImageLauncher 更新到 3.0（目前只以测试版发布；3.0.0-beta-3 或更新版本可用），或者将其移除。

### Linux apt 仓库

在 Debian、Ubuntu、Mint、Pop!_OS 和其他基于 Debian 的发行版上（x86-64 和 ARM64，glibc 2.35 或更新：Ubuntu 22.04、Debian 12 及更高版本），只需添加一次 SolidCraft 的 apt 仓库，之后 `sudo apt update && sudo apt upgrade` 就会像其他软件包一样带来每个新版本：

```sh
sudo apt install -y curl gpg
curl -fsSL https://apt.solidcraft.io/solidcraft.gpg | sudo gpg --dearmor --yes -o /usr/share/keyrings/solidcraft.gpg
echo "deb [signed-by=/usr/share/keyrings/solidcraft.gpg] https://apt.solidcraft.io stable main" | sudo tee /etc/apt/sources.list.d/solidcraft.list
sudo apt update
sudo apt install solidcraft
```

您手动安装的 `.deb` 是同一个软件包：完成这些步骤后，apt 会更新它。

`stable` 提供正式发布版。如果还想获得预发布版，即成为正式发布版之前的版本，请在 `/etc/apt/sources.list.d/solidcraft.list` 中用 `beta` 代替 `stable`；`beta` 也会获得每个正式发布版，因此不会落后。较早的版本保留在仓库中：`apt list -a solidcraft` 会列出它们，`sudo apt install solidcraft=<version>` 安装其中一个。

该仓库使用密钥 `351D F6E7 4FC0 7720 4207 6E3C FD26 3F95 FCB8 C01A` 签名（`gpg --show-keys /usr/share/keyrings/solidcraft.gpg` 可显示该密钥）。要移除该仓库：`sudo rm /etc/apt/sources.list.d/solidcraft.list /usr/share/keyrings/solidcraft.gpg`。

### Linux Flatpak

请用发行版的软件包管理器安装 Flatpak。若要安装后能收到更新，请把提供所需 Freedesktop 运行时的 Flathub 和 SolidCraft 应用源添加到同一个用户安装中：

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --user --if-not-exists solidcraft https://docs.solidcraft.io/flatpak/solidcraft.flatpakrepo
flatpak install --user solidcraft io.tangencylabs.solidcraft
flatpak run io.tangencylabs.solidcraft
```

在项目迁移到 `docs.solidcraft.io`（原为 `bherbruck.github.io`）之前添加的 SolidCraft 远程源，不再能找到更新。请将其指向新地址，然后更新：`flatpak remote-modify --user --url=https://docs.solidcraft.io/flatpak/repo/ solidcraft` 和 `flatpak update --user`。

早期版本使用的应用 ID 是 `ai.storyteller.solidcraft`。如果您是从 SolidCraft 远程源安装的，`flatpak update --user` 会报告它已终止支持，并提示用 `io.tangencylabs.solidcraft` 替换它；请接受，您的设置和自动保存文件会随之迁移。如果您安装的是 `.flatpak` 包，请安装新的包，启动一次（它会复制您的设置），然后运行 `flatpak uninstall --user ai.storyteller.solidcraft`（见[兼容性说明](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md#linux-app-id)）。

或者，下载适合您架构的发布版 `.flatpak` 文件并运行 `flatpak install --user ./solidcraft-VERSION-linux-ARCH.flatpak`。该包提供 Flathub 运行时仓库的地址；安装时仍需要联网来获取缺少的运行时。请用 `flatpak run io.tangencylabs.solidcraft` 启动，而不要去找主机上的 `solidcraft` 二进制文件。通过“打开/保存”选择的文件使用桌面的文件选择器门户；“文档”之外的命令行路径可能需要另外授予特定的文件系统权限。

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

没有 Snap Store 签名的本地包需要 `--dangerous`。这些安装不会自动更新。请在[发布页面](https://github.com/tangency-labs/solidcraft/releases)查看是否有更新的包。

安装之后：

```sh
solidcraft                # or open SolidCraft from the app menu
solidcraft.cli --version  # the CLI, for scripts and `solidcraft.cli mcp`
```

该 snap 可以打开您主文件夹中的设计（不含隐藏文件夹），并可通过文件选择器打开其他任何位置的设计。对于 USB 驱动器和其他已挂载的磁盘，请运行一次 `sudo snap connect solidcraft:removable-media`。

## 网页版

同一个应用也可以在浏览器中运行：[在网页上打开 SolidCraft](../app/)（`?sample` 打开示例零件，`?webgl` 在 WebGPU 缺失或工作异常时强制使用 WebGL2；浏览器会记住该设置，直到使用 `?webgpu` 为止，从 Chrome 或 Edge 安装的应用也会以此方式启动）。设计保存在浏览器的私有文件存储中，这需要 HTTPS 或 localhost。

`/app/` 处的网页应用始终是最新的正式发布版。另有两个构建可供提前试用：[发布候选版](../app-rc/)（最新的 `-rc` 预发布版；在第一个预发布版推出之前，会显示一个说明此事的页面）和[edge 构建](../app-edge/)（当前的 `main`，每次更改都会重新构建）。**两者都可能出错，在其中保存的设计可能无法在正式发布版中打开。**各自的设计、设置和恢复副本都与正式发布版分开保存，因此试用其中一个绝不会改变正式发布版所见的内容，它们之间也不会复制任何内容：要移动设计，请在一个版本中把它保存为文件，再在另一个版本中打开该文件。搜索引擎已被告知跳过这两者。

首次访问之后，网页应用可以离线工作：浏览器会保留它的一份副本。联网时，每次启动都会获取最新发布的构建（构建有变化时，浏览器只下载一次）；离线时、网络在几秒内没有响应时，或新构建无法完整下载时，会启动保留的副本（下载则继续进行，供下次启动使用）。

能够安装网页应用的浏览器会在“文件”菜单中添加 **安装应用…**：它把 SolidCraft 安装为有独立窗口和启动器图标的应用，与该页面一样可离线工作。在 Chrome、Edge 和其他 Chromium 浏览器中，它显示浏览器的安装提示；SolidCraft 安装后，该菜单项就会消失。Safari 没有这样的提示，因此该菜单项改为显示操作步骤：在 iPhone 和 iPad 上是 Share › Add to Home Screen，在 Mac 上是 File › Add to Dock（Safari 17 或更新版本）。

要自行构建：

```sh
rustup target add wasm32-unknown-unknown
cd apps/solidcraft-web && trunk serve --release --no-autoreload
```

离线使用需要 `--no-autoreload`：Trunk 的实时重载在提供页面时会修改它，使其不再与浏览器要保留的构建一致。调试构建（`trunk serve`）从不保留副本。

### 设计链接与嵌入

使用 `?open=<encoded HTTPS URL>` 可把托管的 `.sc` 设计作为未保存的副本打开，包括其历史记录、约束和接头。URL 含有查询参数时，请用 `encodeURIComponent` 对其编码。主机必须允许来自应用源（origin）的 CORS 请求。下载（包括重定向后的 URL）必须使用 HTTPS 或留在应用自身的源内，并且大小不得超过 File > Open design 的大小限制。下载失败或设计无效时会显示错误，并保留空白设计。

对于自行托管，`?open=/dutchman/jobs/abc/part.sc` 相对于页面的源解析，沿用其协议和端口，包括局域网内的纯 HTTP。同一源上的完整 URL 也被接受；其他绝对 URL 仍然要求 HTTPS。例如，在 Compose 中提供一个反向代理服务，把 `/` 路由到 `solidcraft:8080`，把 `/dutchman/` 路由到转换器服务。转换器可以链接到 `/?open=/dutchman/jobs/abc/part.sc`，无需单独的源或 CORS 配置。路径必须以一个 `/` 开头；协议相对路径（`//`）、反斜杠、控制字符和解码后的 `..` 段会被拒绝。重定向必须终止于 HTTPS 或页面自身的源。嵌入模式和 **在 SolidCraft 中打开** 会保留该路径。

添加 `embed` 可显示视口、时间线、浏览器树和接头控件，而不显示功能区、文件菜单或起始页：

```html
<iframe src="https://docs.solidcraft.io/app/?embed&open=https://example.org/arm.sc"
        width="960" height="540" title="Arm design"></iframe>
```

嵌入的设计不会把设计、首选项或恢复副本保存到浏览器存储，关闭页面前也不会询问。**在 SolidCraft 中打开** 会在新标签页中用完整应用打开同一链接。不带 `open` 的 `?embed` 保持正常的应用布局。

如果页面自己保管设计，并让用户在框架内建模，请改用 `embed=editor`。它不需要 `open`：

```html
<iframe src="https://docs.solidcraft.io/app/?embed=editor"
        width="1280" height="800" title="Modelling"></iframe>
```

功能区、浏览器树、时间线和属性保留；应用栏和起始页则没有。Ctrl+N、Ctrl+O、Ctrl+S、Ctrl+W 和 Ctrl+, 在那里不起作用，因为这些按键属于页面；Ctrl+Z 和 Ctrl+Y 仍可撤销和重做。与 `embed` 一样，浏览器存储中不保留任何内容：页面通过 `document.export` 和 `document.import` 控制方法把设计导入和导出。

### 用 Docker 自行托管

网页应用也提供容器镜像 `ghcr.io/tangency-labs/solidcraft-web`，适用于 x86_64 和 ARM64 上的 Linux：`latest` 是最新的正式发布版，`0.14.0` 或 `0.14` 是某个正式发布版，`edge` 是最新的 `main`。它用 nginx 在 8080 端口提供应用，服务器上不保留任何内容：设计保留在每位访问者的浏览器中。

```sh
docker run -d --name solidcraft -p 8080:8080 --restart unless-stopped ghcr.io/tangency-labs/solidcraft-web:latest
```

或者用 Docker Compose，使用 [`packaging/docker/compose.yaml`](https://github.com/tangency-labs/solidcraft/blob/main/packaging/docker/compose.yaml)（`SOLIDCRAFT_PORT` 可选择其他端口）：

```sh
docker compose -f packaging/docker/compose.yaml up -d      # start
docker compose -f packaging/docker/compose.yaml pull && docker compose -f packaging/docker/compose.yaml up -d   # update
docker compose -f packaging/docker/compose.yaml up -d --build   # build the image from your checkout instead
```

然后打开 `http://localhost:8080/`。在另一台机器上，浏览器只会通过 HTTPS 保存设计，因此请在前面放一个带证书的反向代理（Caddy、Traefik、nginx）；应用可在任何 URL 路径下工作，例如 `https://example.com/cad/`。要在不使用 Compose 的情况下构建镜像，请在仓库根目录运行：`docker build -f packaging/docker/Dockerfile -t solidcraft-web .`

### 浏览器中的 3D 鼠标

网页应用通过浏览器的 Gamepad API 读取 3Dconnexion SpaceMouse 或 SpaceNavigator，开关和速度与桌面应用相同，位于 Preferences › Navigation。Edge 和 Chrome 直接读取该设备。浏览器只有在设备于页面上被操作过之后，才会把游戏手柄显示给页面，因此如果起初没有任何反应，请用力推一下控制帽。3DxWare 还会让浏览器中的控制帽变成鼠标滚轮缩放；控制帽移动时，网页应用会忽略滚轮，直接读取控制帽。在浏览器把控制帽显示给页面之前，这种缩放仍会生效，因此打开页面后第一次推动可能会缩放一点。

Firefox 不列出 3D 鼠标（[Mozilla 缺陷 1226575](https://bugzilla.mozilla.org/show_bug.cgi?id=1226575)）。在 Windows 上，它会列出 3DxWare 的虚拟操纵杆，可以改用它来传送控制帽的操作。把下面的内容保存为 `%APPDATA%\3Dconnexion\3DxWare\Cfg\Firefox.xml`，然后重启 Firefox（如果控制帽仍然只能缩放，还要重启 3DxWare）。它只改变 Firefox：在 Firefox 中，3DxWare 把控制帽的六个轴发送给操纵杆，而不是鼠标滚轮。删除该文件即可撤销。

```xml
<?xml version="1.0" encoding="UTF-8"?>
<AppCfg Default="false" xmlns="" CfgFormatVersion="1.3" ThisFileVersion="1.1">
  <AppInfo>
    <Signature>
      <Name>STR_FIREFOX</Name>
      <ExecutableName>FIREFOX.EXE</ExecutableName>
      <Transport>KMJ</Transport>
    </Signature>
    <Options/>
  </AppInfo>
  <CfgProperties>
    <ID>ID_STR_FIREFOX</ID>
    <Name>STR_FIREFOX</Name>
    <InheritsFromID>ID_STR_FIREFOX</InheritsFromID>
  </CfgProperties>
  <Devices>
    <Device>
      <ID>ID_Standard_3D_Mouse</ID>
      <AxisBank>
        <Name>STR_DEFAULT_BANK</Name>
        <ID>Default</ID>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_X</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_X</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Y</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Y</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Z</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Z</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Rx</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Rx</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Ry</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Ry</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Rz</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Rz</ActionID></Output></Axis>
      </AxisBank>
    </Device>
  </Devices>
</AppCfg>
```

### Firefox 中的 Shift+右键单击

在 Firefox 中，按住 Shift 键右键单击会打开 Firefox 自己的菜单（Save Image As…、Inspect 等），网页无法阻止。SolidCraft 不会在 Firefox 的菜单之下再打开自己的菜单，并会在状态栏上说明浏览器接管了这次单击。在 Linux 上，SolidCraft 根本看不到这次单击：面也不会被选中。Chrome、Edge 和桌面应用不受影响。

在 Firefox 中被它阻止的手势，以及应改用的操作：

- **Shift+右键拖动**可吸附到最近的标准视图或斜向视图（所有预设）：改为在轴视图上单击某个坐标轴，或按住 Shift 拖动轴视图，吸附效果相同。
- **Shift+右键拖动**可在 **Tinkercad (右键旋转，Shift 平移)** 下平移：中键拖动同样可以平移。
- **Shift+右键拖动**可在 **OpenSCAD (左键拖动旋转)** 下缩放：Shift+中键拖动或滚轮同样可以缩放。
- **Shift+Alt+右键拖动**可在 **Alias (Shift+Alt 鼠标导航)** 下缩放：滚轮同样可以缩放。

要让 Firefox 把 Shift+右键单击交给页面，请打开 `about:config`，搜索 `dom.event.contextmenu.shift_suppresses_event` 并将其设为 `false`。它立即生效，无需重启。不过它适用于所有网站：Shift+右键单击将不再能绕过阻止右键单击的页面。Firefox Sync 不会同步该设置，因此请在每台电脑上设置。把它改回 `true` 即可撤销。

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

`snapshot` 从等轴测视图观察模型。`--view NAME` 使用另一个标准视图（`front`、`back`、`top`、`bottom`、`left`、`right`），或用 `view.save` 保存在设计中的视图名称。标准视图的名称优先，不区分大小写，因此保存为 `Top` 的视图无法用 `--view Top` 取得（`view.save` 会对这样的名称发出警告）。`--camera JSON` 接受任意相机，就像 MCP 的 `screenshot` 工具一样（其约定见 [MCP 页面](mcp.md#camera-and-close-up-recipe)）。脚本若自己用 `view.apply` 应用视图，也会设置相机。地面网格位于 Z 0，因此会穿过跨越它的零件：`--no-grid` 会把它从图片中去掉，`--no-axes` 会去掉原点的坐标轴。`--transparent` 把图片保存为透明背景，而不是渐变背景。没有绘制内容的地方，图片完全透明；模型完全不透明，其抗锯齿边缘和可透视的实体则部分透明。图片要绘制两次来还原 alpha 通道，因此耗时约为两倍。除非 `--no-grid` 和 `--no-axes` 将其去掉，网格和坐标轴会保留。图片在 GPU 上用视口自己的渲染管线绘制，因此显示的内容与窗口一致（包括 `inspect.zebra` 之类的曲面分析）；没有 GPU 的机器使用软件渲染器（Linux 上是 Mesa 的 lavapipe，Windows 上是 WARP）；两者都没有时（Mac 没有可用的 Metal，或 Linux 机器没有 Mesa 的 Vulkan），则由 CPU 光栅化器绘制，不带曲面分析颜色，并且回复中的 `renderer` 会显示 `cpu` 并附带警告。`SOLIDCRAFT_GPU=auto|hardware|software|cpu` 用于选择（`hardware` 和 `software` 会失败，而不是退回到 CPU），`solidcraft-cli gpu` 会列出适配器以及快照将使用的层级。

```sh
solidcraft-cli snapshot part.sc --out photo.png --view Photo
solidcraft-cli snapshot part.sc --out close-up.png --no-grid --no-axes --camera '{"target": [30, -20, 0], "yaw": 0.6, "pitch": 0.25, "distance": 60}'
solidcraft-cli snapshot part.sc --out cut-out.png --transparent --no-grid --no-axes
solidcraft-cli snapshot assembly.sc --out parts.png --labels bodies --no-grid --no-axes
```

`--labels bodies` 在图片中标出可见实体的名称；名称放不下时，则改为给它们编号。在装配体中，它使用被放置零件的名称。JSON 回复给出：`labelled` 个带标签的实体及每条指引线所指的 `[x, y]` 像素；`unlabelled` 个有可见像素但没有位置放标签的实体；以及 `hidden` 个在设计中显示、但在此视图中没有可见像素的实体。像素坐标从左上角开始。在设计中关闭的实体不计入。

### 预先查看一次切除或合并将产生的结果

一张图片一眼就能回答体积数据回答不了的问题：工具实体是否贯穿材料，它是否在您想要的位置？`--body NAME:opacity=0.3` 把该实体画成透明的，使其内部的内容显示出来；`--body NAME:color=#cc3333` 给它指定颜色。任何一个键单独使用时，都会保留设计中关于另一个键的设定，该选项是 `appearance.assign` 的快捷方式，外观对话框运行的就是这条命令——图片与窗口在指定同样外观后显示的一致。

`--tool NAME` 是常见情形的单一选项：该实体以工具颜色显示为不透明，其周围所有其他实体显示为透明。NAME 也可以是用 `parts.insert` 或 `file.insert_step` 插入的零件，或其某个放置实例，使用该插入所给的名称：被绘制的是其内部的实体，因此构建步骤的图片可以指向 "motor screw 1"，而不必知道其内部的实体名称。`--section z=27` 在某个平面处剖切模型，以显示内部，就像 `inspect.section` 那样：给出坐标轴和要剖切的世界坐标，`,flip` 保留另一侧，`XY`、`XZ` 或 `YZ` 表示过原点的平面，也可以直接给出该命令自己的 JSON。

![半透明板内的一根销钉，被剖面平面剖切](../generated/tool-preview.png)

```sh
# The pin the cut would remove, inside the plate it stops 6 mm short of.
solidcraft-cli snapshot plate.sc --out preview.png --tool Pin
solidcraft-cli snapshot plate.sc --out cut.png --tool Pin --section z=12
solidcraft-cli snapshot plate.sc --out glass.png --body "Plate:opacity=0.25" --body "Pin:color=#1a7f4b"
```

被画成透明的实体，在所有绘制图片的地方都是透明的，而不只是这里：不透明度低于 1 的外观（库中的 `Glass - Clear`，或您指定的任何 `opacity`）现在在 `snapshot`、MCP 截图和设计缩略图中都显示为玻璃，就像它在窗口中一直以来那样。自带透明效果的面，仍以其所属实体的不透明度绘制。

Windows PowerShell 5.1 会丢弃传给程序的参数中的双引号：在那里请把它们写成 `\"`。

失败的命令会使脚本停止。特征也可能在稍后失败，即参数更改使其重建时；此时 `run` 以状态 1 退出，列出失败的特征，并且不写入任何 `--out` 和 `--save` 文件，因为实体缺少这些特征本应生成的内容。`--allow-errors` 仍会写入它们。`eval` 完整输出其报告，每个失败特征的 `error` 位于 `timeline` 中，然后出于同样的原因以状态 1 退出，并在 stderr 上列出失败的特征；`eval --allow-errors` 以状态 0 退出，用于检查那些因失败而需要查看的设计。

内核无法测量的实体不计入任何合计，因此合计并不是整个零件：没有其他实体时，合计显示为空零件；有可测量的实体时，合计只含该实体的部分。`run` 和 `eval` 在 stderr 上给出这些实体的名称并以状态 1 退出，与存在失败特征时相同；设计中两者都有时，`eval` 会同时给出失败的特征和无法测量的实体。JSON 不变：`run` 的测量报告仍在 `unmeasured_bodies` 中列出它们，每个都带 `reason`，并且每个仍在 `bodies` 中带有自己的 `error`；`eval` 的报告给出各个实体，因此在那里要读取实体本身的 `error`。`--allow-errors` 以状态 0 退出，用于尽管如此仍要检查的设计。仅仅是开放的、不围成体积的实体不属于这类：它计入 `total.open_bodies_skipped`，运行成功。

一个无法为某个实体划分网格的网格 `--out` 仍会写入其他实体。每个被排除的实体都会在 stderr 上单独占一行，并写明原因，即使使用 `--quiet` 也是如此。

`--quality standard|fine|finest` 设定 `--out` 写出的 STL、OBJ 或 3MF 对曲面的贴合程度，与 `file.export` 的 `quality` 相同：弦长公差为每个实体尺寸的 2e-4、5e-5 或 1e-5，但绝不低于 1 µm，因此在小实体上 `fine` 和 `finest` 可能得到相同结果。默认值是 `standard`。

```sh
solidcraft-cli run --in part.sc --out part.stl --quality fine
```

`--flat-faces compact` 和 `--curved-faces chord` 使网格 `--out` 更小，就像 `file.export` 的 `flat_faces` 和 `curved_faces` 那样。使用 `--flat-faces compact` 时，每个平面只依据其边界划分网格，因此一个长方体是 12 个三角形。使用 `--curved-faces chord` 时，每个曲面只细化到弦长公差，而不再被调整为最小角度。两者都保持网格封闭，默认值是 `shaped`。其他格式（如 STEP）的 `--out` 仍按以前的方式写出。

```sh
solidcraft-cli run --in part.sc --out part.3mf --flat-faces compact --curved-faces chord
```

`--param NAME=EXPR` 像 `parameters.change` 那样设置设计的一个参数，仅对本次运行有效：磁盘上的文件不会被改动。重复使用可设置多个参数；它们按给出的顺序应用，在脚本自己的命令运行之前，因此后面的可以使用前面的值。`--params-file FILE.json` 从 `{"width": "30 mm", "depth": 20}` 这样的对象做同样的事，并先于任何 `--param` 应用。该名称必须已经是设计（或其某个特征）的参数，或是脚本自己设置的参数，因此拼写错误会使运行失败并指出该参数，而不会新增参数。脚本用 `parameters.add`（或 `parameters.change`）设置的参数，在第一个设置它的步骤中取给定的值而不是脚本中的值，因此普通的 JSON 命令脚本可以成为一个模板，其尺寸来自命令行；脚本中靠后的 `parameters.change` 仍会改变它：`solidcraft-cli run cabinet.json --param "W=900 mm"`。以 `--in` 给出的脚本在加载时就运行，早于任何覆盖，因此在那里覆盖会被拒绝。缺少 `=`、名称或表达式为空，或表达式无法求值，都会使运行失败并给出该命令自己的消息，并且不写入任何内容。`eval` 接受同样的两个选项。

```sh
solidcraft-cli run part.sc --param width=30mm --param depth=width/2 --out part.step
```

`--param-check warn|strict` 按各命令的参数约定检查每一步，针对有约定的命令（MCP 服务器中的 `describe_command` 会显示它们）；默认值 `off` 什么也不检查。否则，拼错的可选键，例如 `solid.box` 的 `operation` 被写成 `operaton`，会被忽略，该步骤在没有它的情况下构建。`warn` 运行该步骤并在 stderr 上输出 ``script.json: step 1: unknown key `operaton`; did you mean `operation`?``；`strict` 在该步骤停止运行，并且不写入任何内容。

`run` 用 `--results` 输出每条命令的结果（否则输出测量结果），`eval` 输出测量结果，以 JSON 形式写到 stdout。`--json-out FILE` 则把该 JSON 写入文件。该文件是纯 UTF-8，而重定向在各处并不都能做到这一点：Windows PowerShell 的 `>` 会对程序的输出重新编码，视其设置而定，成为 UTF-16 或带字节顺序标记的 UTF-8，之后 Python 的 `json.load` 等严格的 JSON 读取器会拒绝它。

```sh
cargo run --release -p solidcraft-cli -- run examples/bracket.json --results --json-out results.json
cargo run --release -p solidcraft-cli -- eval examples/bracket.json --json-out measures.json
```

要找出脚本中较慢的步骤，`--timings` 会输出每条命令的耗时，而不是测量结果：`{"timings": [{"index", "command", "ms"}], "total_ms"}`，其中 `index` 从 0 开始计数。`--profile` 为每条命令添加 `profile: {"boolean_ms", "tessellate_ms", "other_ms"}`，即它在内核的布尔运算、细分和其他所有部分中的实际耗时，并在 stderr 上输出分析器的表格：时间花在哪里，以及内核对各命令的调用（`docs/perf.md`，“Where the time goes”）；`--profile-out trace.json` 还会把这些时间段写成 Chrome trace。`--profile` 也适用于设计或 STEP 文件。同时使用 `--results` 时，结果与 `results` 放在同一个对象中；单独使用 `--results` 时仍输出普通数组。

```sh
cargo run --release -p solidcraft-cli -- run examples/bracket.json --profile
```

设计的历史会变成可重建它的脚本，这样，只在某一个设计上出现的缺陷就成了单文件的复现用例：

```sh
cargo run --release -p solidcraft-cli -- script part.sc --out repro.json
cargo run --release -p solidcraft-cli -- eval repro.json               # the same part
```

脚本以用户参数（`parameters.add`）以及设计的单位、钣金和塑料规则及材料开头，然后用 `timeline.add` 添加时间线上的每个特征，完全照设计文件所保存的：相同的 id、名称和参数名，因此后面的步骤仍能找到它们用到的草图和实体，而在设计中失败的特征也会以同样的方式失败。编辑某一步的值可以试验更改，或删除某个特征之后的步骤，查看设计当时的样子。外观、文件夹、命名视图和配置不包含在内（命令行程序会注明是哪些），带有组件或接头的设计尚不支持。在应用中和通过 MCP，同样的脚本来自 `timeline.export_script`。

除非表达式另有说明（`"1 in"`、`"30 deg"`），单位为毫米和度，Z 向上。

## 名称与兼容性

SolidCraft 由较早的工作名称改名而来，那个名称已不再使用：`solidcraft` 和 `solidcraft-cli` 程序、`.sc` 设计、`SOLIDCRAFT_*` 环境变量、设置文件夹以及 `solidcraft` MCP 服务器都使用现在的名称。早期版本保存的设计仍可打开，无论文件扩展名是什么。所有兼容性垫片都列在[兼容性说明](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md)中。

请使用 SolidCraft 的文档和网页应用的 URL。GitHub 会重定向到已改名仓库的链接；旧名称的 Pages 和 Flatpak URL 不会作为永久别名维护。

---

**建议修改：** [修正译文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fgetting-started.md%20%28zh-CN%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=zh-CN&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) 或 [修正英文原文](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fgetting-started.md%20%28zh-CN%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=zh-CN&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f)。
