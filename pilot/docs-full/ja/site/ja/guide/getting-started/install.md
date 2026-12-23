+++
title = "インストール"
description = "お使いのコンピューター用のファイルを一つダウンロードし、手順に沿ってインストールします。"
weight = 1
aliases = ["guide/install/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

CamCraft はテスト用の 1.0 より前のソフトウェアです。金属を切削する前に、すべてのプログラムを機械自体のシミュレーションで確認し、主軸を停止して Z を上げた状態で空運転してください。

ダウンロードに GitHub アカウントは必要ありません。[最新リリース](https://github.com/NeoTech/Camcraft/releases/latest)を開き、**Assets** の一覧まで下にスクロールして、ファイルを一つクリックします。**Source code** という名前の二つのファイルは無視してください。これらはプログラマー向けです。

## どのファイルをダウンロードすればよいですか？

| お使いのコンピューター | ダウンロードするファイル | 次の操作 |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`（例：`camcraft-0.30.0-win-x64-setup.exe`） | ダブルクリックして、インストーラーの指示に従います。 |
| Apple Silicon 搭載の Mac（M1 以降） | `camcraft-<version>-macos-arm64.dmg`（例：`camcraft-0.30.0-macos-arm64.dmg`） | ファイルを開き、CamCraft を「アプリケーション」にドラッグします。 |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`（例：`camcraft-0.30.0-linux-x86_64.AppImage`）。Ubuntu または Debian では `.deb` も使えます | 下の Linux の手順を参照してください。 |

`<version>` はリリース番号（`0.30.0` など）を表します。お使いのファイルの名前には、この番号が入っています。

Intel Mac：すぐに使えるダウンロードファイルはまだありません。[Discord](https://discord.gg/bBWjkAgX5) でお問い合わせください。

## Windows

1. `camcraft-<version>-win-x64-setup.exe` をダウンロードします。
2. ファイルをダブルクリックします。現在のユーザー専用にインストールされ、管理者パスワードは求められません。
3. インストーラーが新しく、まだ広くダウンロードされていないため、Windows が青い **Windows protected your PC**（SmartScreen）のボックスを表示することがあります。**More info** をクリックしてから、**Run anyway** をクリックします。CamCraft のリリースページからダウンロードした場合にのみ実行してください。
4. スタートメニューから **CamCraft** を起動します。

アプリが起動時に終了する場合、画面がフリーズする場合、または問題を報告する必要がある場合は、[Windows のトラブルシューティング](@/guide/reference/windows-troubleshooting.md)を参照してください。

## macOS

1. `camcraft-<version>-macos-arm64.dmg` をダウンロードします。これは Apple Silicon 搭載の Mac（M1 以降）用です。
2. ファイルを開き、`CamCraft.app` を「アプリケーション」にドラッグします。
3. 「アプリケーション」から CamCraft を開きます。macOS がアプリを確認できないと表示する場合や、アプリをブロックする場合は、まず一度アプリを開こうとしてみてください。ダウンロードしたものを信頼できる場合は、**System Settings → Privacy & Security** に移動し、下にスクロールして **Open Anyway** を選択します。[Apple の初回起動の手順](https://support.apple.com/en-us/102445)を参照してください。

Developer ID の資格情報でビルドされたリリースは、署名と公証がされています。その他のビルドはアドホック署名を使用しているため、macOS 15 以降では上記の手順を求められることがあります。

## Linux

AppImage（どのディストリビューションでも使用可能。何もインストールされません）：

1. `.AppImage` ファイルをダウンロードします。
2. ファイルマネージャーでファイルを右クリックし、**Properties**、**Permissions** の順に選択して、ファイルをプログラムとして実行することを許可します（表記はデスクトップ環境によって異なります）。端末でファイルに `chmod +x` を実行しても同じです。
3. ファイルをダブルクリックするか、端末から実行します。

Ubuntu または Debian：`.deb` をダウンロードし、ソフトウェアインストーラーで開いて（またはパッケージツールでインストールして）から、アプリケーションメニューで **CamCraft** を起動するか、`camcraft` を実行します。

## その他の形式

- **Windows ポータブル zip：** 任意の場所に展開して、`camcraft-ui.exe` を実行します。
- **Linux DEB または RPM：** パッケージをインストールし、アプリケーションメニューから **CamCraft** を起動するか、`camcraft` を実行します。
- **Linux TAR.GZ：** 展開して、展開先のフォルダーから `./camcraft-ui` を実行します。
- **Snap：** `sudo snap install --dangerous ./camcraft-*.snap` を実行してから、`camcraft` を実行します。
- **Flatpak：** `flatpak install --user ./camcraft-*.flatpak` を実行してから、`flatpak run io.github.NeoTech.Camcraft` を実行します。Freedesktop ランタイムは、初回に別途ダウンロードされます。
- **Arch Linux：** リリースの `pkg.tar.zst` をインストールするか、リポジトリの `aur/` フォルダーにあるレシピを `makepkg -si` でビルドします。
- **macOS ZIP：** DMG を使う代わりに、こちらを展開します。アプリは `CamCraft.app/Contents/MacOS/camcraft-ui` から実行し、コマンドラインツール（`camcraft-cli`）とポストプロセッサー（`post`）は同じ `MacOS` フォルダーにあります。ファイルは `camcraft-<version>-macos-arm64.zip` です。
- ダウンロードを検証したい場合のために、`SHA256SUMS.txt` に各ファイルのチェックサムが記載されています。

## アーカイブの内容

ポータブルアーカイブには、デスクトップアプリ（`camcraft-ui`）、コマンドラインツール（`camcraft-cli`）、スタンドアロンのポストプロセッサー（`post`）、およびアプリに必要なアセット（ポストプロセッサー、機械定義、アイコン、フォント、テーマ）が含まれています。各アーカイブの `TESTING.md` には、手動テストのチェック項目が記載されています。

## ソースからビルドする

Rust 1.95 以降が必要です。

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

コマンドラインについては、実行できる例とともに[コマンドライン](@/guide/automate/cli.md)で説明しています。

次は、[初回起動](@/guide/getting-started/first-run.md)で最初の部品に進みます。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
