+++
title = "工具経路戦略"
description = "アダプティブ荒加工と従来型の荒加工、ダウンカットとアップカットのフライス加工、仕上げ戦略、取り残し加工。"
weight = 3
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## 原則

**従来型の荒加工**は、オフセットしたリング状またはラスタ状の動きでポケットを除去します。コーナーやリングが閉じる箇所では、工具が急に多くの材料に噛み合うため、負荷が急増します。送りと深さは、最も厳しい箇所に合わせて設定する必要があります。

**アダプティブ（噛合い一定）荒加工**は、急な方向転換の代わりに円弧を使い、どこでも工具の噛合いが設定した上限付近に保たれるように工具経路を形成します。負荷が安定するため、軸方向の切削深さを大きく、送りを速くでき、摩耗が刃長全体に分散します。

**フライス加工のダウンカットとアップカット。** ダウンカットでは、接触点で工具の回転方向が送り方向と一致します。切粉は厚く始まり、薄く終わります。通常は仕上げ面が良くなり、こすれも少なくなります。また、工具を切削側へ引き込むため、バックラッシのない機械が必要です。アップカットは薄く始まって厚く終わり、工具を押し戻します。硬い表面の黒皮を荒加工する場合は、アップカットが有利なこともあります。通常の既定はダウンカットです。

**表面に応じた仕上げ戦略の選択。** 急な壁には、一定のZレベルをたどるパス（等高線）が適します。緩やかな領域や平らな領域には、ラスタ状に表面をたどるパスが適します。等高線パスでは、表面が平らになるほどパスの間隔が広がるためです。底には、平らなパス一回での加工が適します。ほとんどの3D部品には両方が必要です。傾斜で分割し、各戦略が得意な表面を切削するようにします。

**取り残し加工。** 大きな工具で加工した後は、コーナーや狭い領域に材料が残ります。後の小さな工具を使う加工ステップは、すべてを再び切削するのではなく、それらの領域だけに限定できます。

## CamCraft が行うこと

- **Adaptive**は加工ステップの種類（2D）の一つです。その**Method**で**Spiral**または**Trochoidal**を選び、Passesタブで**Optimal load**と**Stock to leave**を設定します。Trochoidal方式では、さらに**Max engagement**、**Loop width**、**Return**（**Auto**、**Microlift**、**Retract**のいずれか）も指定できます。**Forward step**は、別の加工ステップであるTrochoidal Slotの項目です。3Dポケットにも、レベルごとのアダプティブ戦略があります。
- **Climb milling**は、フライス加工の各種類のFeedsタブにあるチェックボックスです。
- **3D Finish**には、Waterline、Parallel、Parallel - multi、Scallop、Radial、Spiral、Contour、Project、**Steep and shallow**、Flat、Pencil、Corner、Ramp、Morphed spiral、Geodesic、Blend、Morph、Flowがあります。**Steep and shallow**は傾斜でサーフェスを分割し、それぞれの側に設定があります。
- **Rest roughing**は3Dポケットのチェックボックスです。各レベルで削り残された部分を、締めくくりの段階的なパス（closing ladder）で切削します。段取りをまたぐ場合は、前の段取りから素材を引き継げるため、後のチェックでは前の段取りで残ったものを確認できます。
- Pencil仕上げは、より大きな基準ボール工具で削り残される凹コーナーをなぞって加工します。

すべての種類とその設定の一覧は、[加工ステップ](@/guide/operations/_index.md)のページにあります。並べ方については[加工ステップの順序](@/guide/check-and-post/order-of-operations.md)で説明しています。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
