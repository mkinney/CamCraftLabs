+++
title = "5軸同時"
description = "工具軸が動くスワーフ、フロー、輪郭、荒加工：リード、サイド傾斜、傾斜の制限。"
weight = 4
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

同時5軸加工では、直進軸が追従しながら、**工具軸が部品に対して動きます**。マシンは、ヘッド、ワーク、またはその両方を回転させることができます。CamCraft には、そのための八つの加工ステップがあります。5軸輪郭、5軸平行、5軸フロー、スワーフ、アドバンストスワーフ、多軸荒削り、多軸輪郭、多軸ばり取りで、すべて **Multi-axis** グループにあります。各加工ステップの設定、既定値、リード、サイド傾斜、最大傾斜、シャンク回避、拒否条件は、[多軸加工ステップ](@/guide/multi-axis/operations-multiaxis.md)のリファレンスに記載されています。このページでは、そのリファレンスで扱っていない内容、つまりマシンとポストに必要な機能、チェック、手順例を説明します。

## 必要なもの

- 二方向に傾斜できるマシン：同梱ファイルのうち、傾斜する回転軸を二つ持つのは `tilthead.mch` だけです。サンプルのトラニオン `ac-trunnion-mach4.mch` は A で傾斜し、C で部品を回転させますが、そのポスト `mach4.cps` は同時移動を拒否します。Doosan と microARC 4 のファイルは A テーブルが一つだけで、A に直交する平面内の姿勢にしか到達できません。マシンチェックは、到達できない姿勢を拒否します。
- TCP を出力するポスト：`fanuc.cps` または `doosan-dnm.cps`。その他の同梱ポストには、この同時5軸モードはありません。Tormach と Haas のポストは、X軸回りの A の連続加工に対応していますが、これは別のモードです。Mach4 のポストは、割り出しの AC 加工にのみ対応しています。Haas のポストは、TCP なしで A B トラニオン上の同時加工区間も出力します。ジョイント位置を自身で計算し、G93 のインバースタイム送りで出力します（[ポスト処理](@/guide/check-and-post/posting.md)を参照）。

## Checks

[チェック](@/guide/multi-axis/checks.md)を参照してください。要約すると、マシンチェックは姿勢を指定した移動を回転軸のストロークに照らして判定し、傾いた工具の到達ルールはシャンクと工具ホルダを部品と治具に照らして判定します。素材シミュレーションは、姿勢を指定したプログラムを判定しません。

## 手順例：スワーフによる線織面の壁の仕上げ

1. `fanuc.cps` または `doosan-dnm.cps` を使用して `tilthead.mch` をマウントします。
2. 線織面の壁（羽根状またはテーパ状の側壁）を持つ部品をインポートします。
3. ボールエンドミルの工具で **Swarf** を追加します。リードとサイド傾斜はゼロのままにし、Max tilt を 90 に設定します。**Stepover** は空欄のままにして、Cusp height で決まるようにします。
4. 実行します。モデルが二重曲面の場合は、拒否メッセージにそのことが示されます。その場合は代わりに **5-Axis Parallel** を使用してください。
5. ポスト出力してから、切削の前にマシンチェックの結果と警告を確認します。

## 未実装

- 任意のマシン構成に対する汎用的な特異点回避。サポートされている A/B ジョイントソルバーは直前の状態を保持し、切削中の解の分岐の反転を拒否しますが、すべての制御装置の回転軸の動特性をモデル化しているわけではありません。
- マシン全体のボディの完全な干渉シミュレーション。指定された主軸ボディは治具のチェックの対象になりますが、それによって、すべてのマシンヘッド、テーブル、ケーブル、その他の構成部品との隙間が保証されるわけではありません。
- 素材シミュレーションでの、姿勢を指定したプログラムの判定。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
