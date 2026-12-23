+++
title = "剛性、びびり、たわみ"
description = "長い工具、薄い壁、緩い段取りではなぜうまく切削できないのか、そして何を変えるべきか。"
weight = 4
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## 原則

**工具の長さと直径の比。** 工具は片持ち梁のようにたわみます。たわみはオーバハングの三乗に比例して増え、直径の四乗に反比例して減ります。オーバハングが直径のおよそ四倍を超える工具では切削を軽くする必要があり、六倍程度を超えるとさらに大幅に軽くする必要があります。たわんだ工具は壁をテーパ状に切削し、部品は上より下の方が幅広くなります。

**薄い壁と底。** 薄い壁は工具から逃げるようにたわみ、跳ね戻って再び切削されます。その結果、びびり、寸法不良、粗い仕上げ面が生じます。薄い底も、軸方向の荷重を受けると同じことが起こります。

**剛性のためにストックを残し、仕上げは最後に行います。** 部品がまだ厚くて剛性の高いブロックであるうちに荒削りします。仕上げ代を残し、薄いフィーチャーは最後の軽いパスで寸法どおりに切削します。できれば浅いパスを数回に分け、工具より下の未切削の材料が壁を支えるようにします。

**部品の変形。** 切削すると材料内の応力が解放され、クランプによって薄い部品が歪むことがあります。片面でも仕上げに入る前に両面の荒加工を済ませることや、仕上げパスの前にクランプを緩めて軽く締め直すことは、部品を落ち着かせる一般的な方法です。

**びびりが出るとき。** びびりは自励振動で、規則的なピッチと波打った表面が現れます。一度に一つずつ変更してください。半径方向の噛合いを減らす、オーバハングを短くする、ワーク固定を確認する、次に主軸回転数を少し上げるか下げます（共振を避ける回転数は試して見つけます）。回転数を変えずに送りを下げると、切粉が薄くなりすぎるため、通常は悪化します。

## CamCraft が行うこと

- Passesタブの**Stock to leave**は仕上げ代です。荒加工はモデルの手前でその量を残して止まり、後の加工ステップがそれを仕上げます。仕上げの順序は最後にしてください。[加工ステップの順序](@/guide/check-and-post/order-of-operations.md)を参照してください。
- **輪郭タブ**（タブの数、幅、高さ）は、部品の輪郭を切削する間、その輪郭加工される部品をストックにつないだまま保持します。
- **ピックフィード、切込み深さ、噛合い**は加工ステップごとに設定されるため、薄い壁の軽い仕上げパスは、独自の設定を持つ別の加工ステップになります。
- **工具ホルダとオーバハング**は工具に保存され、それらとの干渉はチェックされます（[工具の選定](@/guide/fundamentals/tool-selection.md)）。
- **Workholding**と治具は段取りに属し、治具との干渉はチェックされます。[ワーク固定](@/guide/set-up/workholding.md)を参照してください。

CamCraftは、工具のたわみ、部品のたわみ、びびりをモデル化しません。壁が薄すぎることや、切削に対して工具が長すぎることは警告できません。その判断と最初の切削の確認は、ユーザーが行う必要があります。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
