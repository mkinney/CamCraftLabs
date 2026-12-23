+++
title = "工具の選定と到達性"
description = "届く中で最も短い工具の選び方と、CamCraftによる到達性とホルダのチェック方法。"
weight = 2
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## 原則

**届く中で最も短い工具。** 工具の剛性は、支持されていない長さの三乗に反比例して低下します。ホルダの隙間を確保して最も深いフィーチャーに届く範囲で、最も短い工具と最小のオーバハング（ホルダ端面から工具先端までの長さ）を使ってください。[剛性](@/guide/fundamentals/rigidity.md)を参照してください。

**部品に対する直径。** 工具は、自身の半径より鋭い内側コーナーを切削できません。そのため、最も小さい内側コーナーRが、そのコーナーを仕上げる工具の最大径を制限します。荒加工ではより大きな工具を使えます。その後、小さな工具で残った部分を取り除きます（取り残し加工。[工具経路戦略](@/guide/fundamentals/toolpath-strategy.md)を参照）。狭いポケットでは、工具は最も狭い幅にも、動く余裕をもって収まる必要があります。

**刃数と材料。** 刃数が少ないほど切粉の逃げる空間が広くなり、軟らかく粘い材料や深い溝に適します。刃数が多いほど、同じ一刃あたりの送りで送り速度を上げられ、硬い材料ではより細かい仕上げ面が得られます。超硬はHSSより高速で使えて剛性も高い一方、衝撃で欠けやすくなります。

**ホルダの隙間。** ホルダは切削工具より太くなっています。壁に沿って下へ、またはポケットの中へ工具を伸ばすと、先端より先にホルダやシャンクが部品やクランプに当たることがあります。

## CamCraft が行うこと

工具には、直径、刃長、シャンクの直径と長さ、ホルダの直径と長さ、刃数、刃先の材料、中心まで切削できるかどうかが保存されます。ホルダには、モデル化したボディ、メッシュ、または作図した輪郭も指定できます。その場合、チェックでは単純な円筒ではなく、そのボディを読み取ります。

- **ドリル加工の到達性は、生成時にチェックされます。** ドリルは、有効溝長より深く材料に入ってはならず、そのホルダはすべての移動で素材に当たらないようにする必要があります。どちらのチェックも、工具経路がポストに届く前に、対象の名前を示して拒否します。
- **フライス加工の到達性に関する注記**は、工具の刃長より深く切削するポケット、Adaptive、オフセット（Offset）、または2D輪郭を示します。この注記だけではポストは保留されません。保留するかどうかは、シャンクとホルダの干渉チェックで決まります。
- **干渉は、シミュレーションしたプログラムでチェックされます。** シミュレーションは、シャンクやホルダが材料を貫通して進む移動、工具が治具を貫通する移動、早送りが素材を貫通する箇所にフラグを立てます。フラグの付いた移動はビューポートにマークされ、フラグのあるプログラムはポストされません。移動は、円弧やヘリカルも含め、その各点の高さで判定されます。穴の底から上昇するヘリカル退避やねじフライスは、壁の上端より低い位置でシャンクやホルダがその壁を通過する箇所が指摘されます。一方、壁を越えた後で初めてその壁より下へ下りる円弧は指摘されません。
- **機械の工具制限**（マガジンが受け付ける工具の長さと直径）は、取り付けた機械にその指定がある場合、その機械に対してチェックされます。

CamCraftにないのは、「この部品の最小の内側半径と使用工具との比較」という独立したレポートです。コーナーに対して大きすぎる工具は、単にそこに材料を残します。**Deviate**で残った材料が表示され、より小さな工具による取り残し加工で除去できます。

ホルダとオーバハングの用語については、[加工ステップ](@/guide/operations/_index.md)と[用語集](@/guide/reference/glossary.md)を参照してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
