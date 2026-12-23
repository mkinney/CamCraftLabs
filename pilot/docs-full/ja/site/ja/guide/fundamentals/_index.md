+++
title = "CAM の基礎"
description = "良いプログラムの土台となる加工上の主要な課題と、それぞれに対して CamCraft が行うこと。"
sort_by = "weight"
weight = 8
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/_index.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

工具経路の良し悪しは、その背後にある加工上の判断で決まります。これらのページでは、あらゆる CAM の仕事で直面する課題を一般的な加工の用語で説明し、それぞれに対して CamCraft が何を行うかを明確に示します。どの設定が対応するのか、プログラムの関門が何をチェックするのか、そしてマシンで何が作業者に委ねられるのかを示します。

ここで述べる原則は、一般的な加工の知識、つまり標準的な計算式と、工場で受け継がれる習慣です。送りと回転数の一覧表ではありません。CamCraft は、お使いのマシン、材料のロット、治具を把握していません。そのため、ページに「確認してください」とある場合、確認するのは読者自身です。CamCraft に該当する機能がない事柄については、ページにその旨を記載しています。

1. [送りと回転数](@/guide/fundamentals/feeds-and-speeds.md)
2. [工具の選定と首下長さ](@/guide/fundamentals/tool-selection.md)
3. [工具経路の戦略](@/guide/fundamentals/toolpath-strategy.md)
4. [剛性、びびり、たわみ](@/guide/fundamentals/rigidity.md)
5. [切粉の排出とクーラント](@/guide/fundamentals/chips-and-coolant.md)
6. [表面の仕上げと公差](@/guide/fundamentals/surface-finish.md)
7. [プログラムの試し加工による確認](@/guide/fundamentals/proving-out.md)
8. [ポストとマシンの癖](@/guide/fundamentals/post-and-machine.md)

## 関連するガイドページ

次のトピックには専用のページがあります。基礎のページでは内容を繰り返さず、要約してリンクします。

- [加工ステップの順序](@/guide/check-and-post/order-of-operations.md)
- [ワーク固定と治具](@/guide/set-up/workholding.md)
- [マシンの種類](@/guide/check-and-post/machines.md)
- [多軸の加工ステップ](@/guide/multi-axis/operations-multiaxis.md)
- [単位と座標](@/guide/reference/units-and-coordinates.md)
- [よく使うワークフロー](@/guide/getting-started/workflows.md)
- [トラブルシューティング](@/guide/reference/troubleshooting.md)
- [用語集](@/guide/reference/glossary.md)
- [加工ステップ](@/guide/operations/_index.md)、[段取り](@/guide/set-up/setups.md)、[ポスト出力](@/guide/check-and-post/posting.md)、[拒否メッセージの読み方](@/guide/reference/refusals.md)

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2F_index.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2F_index.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
