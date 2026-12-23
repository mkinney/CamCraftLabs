+++
title = "FAQ"
description = "簡単な回答と、ヘルプの入手先。"
weight = 7
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## CamCraft が Windows で起動しない、または PC がフリーズします。何を試せばよいですか？

まず[Windowsのトラブルシューティング](@/guide/reference/windows-troubleshooting.md)を参照してください。グラフィックスバックエンドの選択肢、PCがフリーズする場合の確認事項、問題報告に含める内容を説明しています。CamCraft に拒否メッセージが表示された場合は、[トラブルシューティング](@/guide/reference/troubleshooting.md)で調べてください。

## ポスト出力したプログラムがオンラインのGコードビューアで正しく表示されません

まず、プログラムを CamCraft の工具経路ビューと比較してください。工具経路ビューが正しければ、ポストの不具合を報告する前に、ビューアの設定を確認してください。

- **旋盤モードまたは直径モード**：フライス加工のプログラムでは、旋盤モード・直径モードをオフにしてください（たとえば NC Viewer の **Diameter Mode (Lathe)** は、Xの値を半分にし、円弧をゆがめます）。
- **単位**：ビューアの単位（`mm` または `inch`）を、ポストの出力に合わせてください。
- **円弧中心モード**：`G90.1`（アブソリュート指令）または `G91.1`（インクレメンタル指令）を、ポストの出力に合わせてください。

これらの設定を確認してもプログラムが正しく表示されない場合は、ポスト名、プロジェクトファイル、ポスト出力したGコードを不具合報告に含めてください。

<a id="support-camcraft"></a>

## CamCraft を支援する

[GitHub Sponsors](https://github.com/sponsors/NeoTech) を通じて CamCraft を支援するか、[Ko-fi で寄付](https://ko-fi.com/camcraft)してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
