+++
title = "Windows のトラブルシューティング"
description = "別のグラフィックスバックエンドを試し、フリーズする PC を調べ、役立つ問題報告を作成します。"
weight = 6
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/windows-troubleshooting.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## アプリが起動しない、またはすぐに閉じる

別のグラフィックスバックエンドを試してください。バックエンドとは、CamCraft がウィンドウを描画するために使う経路です。CamCraft を閉じ、Windows のショートカットを右クリックして **Properties** を選択し、**Target** を編集します。実行ファイルのパスは引用符で囲んだままにし、閉じ引用符の後にオプションを追加します。たとえば、パスはご使用のインストール先に置き換えてください。

```text
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

**Apply** をクリックして、そのショートカットを起動します。バックエンドは一度に一つずつ試してください。

- `--gpu-backend vulkan` は Vulkan を使用します。内蔵の AMD アダプターでは、CamCraft はすでに Direct3D 12 より先に Vulkan を試します。自動選択で画面が黒くなる場合は、このオプションで起動してください。
- `--gpu-backend dx12` は、Windows ネイティブのグラフィックスインターフェイスである Direct3D 12 を使用します。ディスクリートカードとハイブリッド型のノート PC では、引き続きこのバックエンドが先に試されます。
- `--gpu-backend gl` は、別のグラフィックスインターフェイスである OpenGL を使用します。ドライバーが他のバックエンドで問題を起こす場合に役立つことがあります。

これらのオプションはドライバーを修復するものではなく、ご使用の PC でバックエンドが動作することを保証するものでもありません。どのバックエンドで正常に起動するかを記録してください。自動選択に戻すには、オプションを削除します。特定のエラーメッセージが表示される場合は、[トラブルシューティング](@/guide/reference/troubleshooting.md)を参照してください。

## PC 全体がフリーズする、または画面に「砂嵐」が表示される

デスクトップのフリーズや画面表示の乱れは、CamCraft が 3D ビューを描画している間に、グラフィックスドライバーまたはハードウェアのハングが引き起こされたことを示している場合があります。これは、CamCraft のウィンドウだけが閉じる現象とは異なります。症状だけでは、故障しているコンポーネントを特定できません。ある報告はオンボードの Radeon グラフィックスを備えたデスクトップ向け Ryzen 5 に関するものでしたが、同様の PC すべてに同じ問題があることを立証するものではありません。

テストの前に作業内容を保存してください。次の確認を順序どおりに試し、一度に一つだけ変更してください。

1. ご使用のグラフィックスハードウェアと Windows のバージョンに合った、適切な最新のグラフィックスドライバーを [AMD](https://www.amd.com/en/support/download/drivers.html)、[Intel](https://www.intel.com/content/www/us/en/download-center/home.html)、または [NVIDIA](https://www.nvidia.com/en-us/drivers/) からインストールします。再起動して、もう一度試してください。
2. オンボードグラフィックスは、PC のメイン RAM を共有します。BIOS で **XMP** または **EXPO** のメモリプロファイルが有効になっている場合は、無効にして、標準の RAM 設定でテストしてみてください。元に戻せるように、変更前の設定を記録してください。マザーボードに **UMA Frame Buffer Size** がある場合は、通常の **Auto** 設定を出発点にします。手動で 2–4 GB を割り当てるのは、ボードメーカーが対応しており、十分な RAM がある場合に限ってください。選択できる項目と適切なサイズは、搭載している RAM によって異なります。これは診断のための試行であり、フリーズの解決が実証された方法ではありません。この設定はグラフィックス用に RAM を確保するため、Windows が使える分は少なくなります。[AMD の UMA に関する案内](https://www.amd.com/en/resources/support-articles/faqs/PA-280.html)を参照してください。
3. PC またはマザーボードのメーカーのサポートページで、BIOS の更新がないか確認してください。お使いの正確な型番に対するメーカーの指示に従い、更新中は常に電源を接続したままにしてください。
4. CPU とグラフィックスの温度を、ハードウェアメーカーの制限値と照らして確認します。温度がその制限を超えて上昇した場合は、テストを中止してください。冷却を確認し、PC が不安定なままの場合はハードウェアのサポートを受けてください。

## PC 自体のテスト

まず作業内容を保存し、他のアプリケーションを閉じてください。ストレステストによって、不安定な PC がフリーズしたり再起動したりすることがあります。次のツールには個人利用向けの無料版があります。これらは診断の選択肢として挙げたもので、CamCraft が推奨するものではありません。

| ツール | 確認内容 |
| --- | --- |
| [MemTest86](https://www.memtest86.com/) | USB ドライブから起動した後、RAM をテストします。USB のセットアップ手順に従ってください。テストイメージを書き込むと、選択した USB ドライブの内容は消去されます。 |
| [OCCT](https://www.ocbase.com/occt) | 温度を監視しながら、CPU、RAM、グラフィックスの安定性をテストします。テストは一度に一つずつ実行してください。 |
| [HWiNFO64](https://www.hwinfo.com/) | CPU やグラフィックスの温度を含むハードウェアセンサーの値を表示します。このツール自体がそれらにストレステストをかけるわけではありません。 |

テストに合格しても、すべてのコンポーネントやドライバーが正常であることの証明にはなりません。フリーズする PC に同じテストを何度も無理に実行させるのではなく、エラーと温度を記録してください。

## 送っていただきたい情報

CamCraft の**バージョン**、Windows のバージョン、試したバックエンド、失敗した正確な手順を記載してください。CamCraft だけが閉じたのか、PC 全体が応答しなくなったのかも書いてください。エラーの文面と、可能であれば、問題を再現できる小さなプロジェクトも添えてください。

**Windows+R** を押して `dxdiag` と入力し、**Enter** を押してから、**Save All Information** を選択します。このレポートには、グラフィックスハードウェアとドライバーの情報が記載されます。**PC 名**も含まれます。共有する前にレポートに目を通し、公開したくない個人情報は削除してください。

CamCraft はログファイル `%APPDATA%\camcraft\camcraft.log` を保存し、同じ診断情報を起動元のターミナルにも出力します。起動するたびに、ファイルに追記されます。ファイルを探すには、**Windows+R** を押して `%APPDATA%\camcraft` と入力し、**Enter** を押します。

別のグラフィックスバックエンドを試すには、**Command Prompt**（`cmd.exe`）を開き、実行ファイルのパスを使って次のコマンドを実行します。

```bat
"C:\CamCraft\camcraft-ui.exe" --gpu-backend vulkan
```

問題を再現してから、CamCraft を閉じます。共有する前に、ログに個人情報が含まれていないか確認してください。PC 全体がフリーズした場合は、最後のメッセージが書き込まれないことがあります。

レポートと、入手できるログを [GitHub の issue](https://github.com/NeoTech/Camcraft/issues) または [CamCraft Discord](https://discord.gg/bBWjkAgX5) に送ってください。そこに投稿した報告は公開される可能性があります。

## ARM 版 Windows と仮想マシン

Windows 版のリリースは x64 ビルドです。ARM 版の Windows 11 では x64 エミュレーションを介して実行されるため、オーバーヘッドが加わります。仮想マシンは、仮想マシンが Windows に提供するグラフィックスアダプターとドライバーにも左右されます。

報告されたある Parallels ARM 仮想マシンでは、CamCraft はソフトウェアレンダラーを使って動作しました。ソフトウェアレンダラーは CPU で描画するため、動作は遅くなりました。これはその環境で報告された結果であり、ほかの仮想マシンや ARM PC との互換性を保証するものではありません。報告には、仮想マシン製品、Windows のバージョン、グラフィックスアダプターを記載してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fwindows-troubleshooting.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fwindows-troubleshooting.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
