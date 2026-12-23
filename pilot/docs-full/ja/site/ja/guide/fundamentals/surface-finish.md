+++
title = "表面の仕上げと公差"
description = "ピックフィードとカスプ高さ、仕上げ代、公差の設定、段取りをまたいだ寸法の維持。"
weight = 6
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## 原則

**カスプ高さ。** ボールエンドミルや先端に丸みのある工具が曲面上をピックフィードしながら進むと、パスの間に山が残ります。半径`R`のボールエンドミルでピックフィードが`s`の場合、山の高さは`h = R - sqrt(R^2 - (s/2)^2)`で、およそ`s^2 / (8R)`です。目標の高さにするには、ピックフィードをおよそ`sqrt(8 R h)`にします。ピックフィードを半分にすると山は四分の一になりますが、切削時間は二倍になります。平らな底をフラットエンドミルで加工する場合、ピックフィードによる山は残りませんが、それでもパスはオーバーラップさせる必要があります。

**仕上げ代。** 仕上げパス用に薄く均一な層を残し、軽く一定の負荷で切削します。少なすぎると、仕上げ工具がむらのある荒加工面をこすります。多すぎると、工具がたわみます。

**モデルの公差と工具経路の公差。** モデルには寸法公差（図面で許される範囲）があります。工具経路には独自の公差があります。これは、曲線を短い移動で近似することで生じる最大誤差です。工具経路の公差は部品の公差より十分小さく、例えばその何分の一かにしてください。値を厳しくすると、プログラムは大きくなり、機械の動きは遅くなります。

**段取りをまたいだ公差の維持。** クランプし直すたびに位置誤差が加わります。厳しい位置関係を保つ必要があるフィーチャーは、同じ段取りで切削するか、中ぐりした穴や加工した面などの共通の基準から位置を出すのが最善です。

## CamCraft が行うこと

- **Cusp height**（カスプ高さ）はフライス加工の加工ステップの設定です。3D仕上げの各種類では、これが仕上げの目標値になります。加工線とレベルの間隔はこの値から決まるため、カスプはおよそカスプ高さになります（カスプ高さが粗い場合はやや大きくなります）。ピックフィードが**Auto**の場合、CamCraftはカスプ高さと工具から、カスプの式で算出します。ピックフィードを指定した場合は、その値が優先されます。
- **Chord tolerance**（弦公差）は、直線と円弧のフィッティングを提供する3D仕上げパターンで使用できます。これらの移動がモデルに沿うときの弦誤差（近似した移動とモデルの曲線とのずれ）を制限します。**Auto**はカスプ高さの四分の一を使います。これは曲線の近似を制御するもので、パス間の山の高さとは別のものです。
- 3D仕上げの**スカラップチェック**は、公差を超えて突き出たカスプを報告します。加工ステップ上に表示され、その名前も示されますが、これは品質に関する注記であり、ポストを止めることはありません（切り込み過ぎでも干渉でもありません）。
- **Stock to leave**が仕上げ代です。
- **Setups**は、段取り間で素材とワーク原点オフセットを引き継ぎます（**Carry stock and WCS over**）。後の段取りでは、前の段取りで残った材料を確認できます。[段取り](@/guide/set-up/setups.md)を参照してください。

CamCraftはモデルから公差を読み取らず、プログラムされた寸法を図面と照合することもありません。プログラムはモデルの形状に向かう工具経路です。部品が図面を満たすかどうかは、測定して判断します。再クランプをまたぐ段取り精度は、お使いのワーク固定とタッチオフで決まるもので、CamCraftが検証できるものではありません。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
