> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# ワーク原点がある場所と、その変更方法

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

すべての段取りには、ワーク原点（ワーク座標系）が一つあります。それは、プログラムがX0 Y0 Z0と呼ぶ点であり、機械上でタッチオフする点です。機械のゼロ点とCamCraftの原点が同じ点ではない場合、プログラムは誤った場所、例えば部品の上方の空中を切削します。最初の切削の前に、それを確認してください。

## CamCraftが原点の位置を示す場所

- **ワーク座標系のページ**（ブラウザで段取りの**WCS**行をクリックしてください）。見出しの下の行は、原点の位置を言葉で示します。例えば`G54 origin: top of stock, front-left corner - the program's zero point`です。
- **段取りシート**は、ワーク座標系の数値の下の`origin:`行に、同じ文言があります。
- **ビューポート**は、原点をワーク座標系の軸トライアドとして描画します。

文言は、素材のボックスを基準に原点を読み、素材がない場合はモデルの境界を基準に読みます。左と右はXに沿い、前と後はYに沿います（正面の-Y側に立って見ます）。下と上はZに沿います。隅、辺の中心、またはボックスの中心にない原点は、代わりにボックスの左側、前面、上面からの距離として示されます。

文言は、常に、機械の正面から見て、機械のテーブル上に置かれた姿で素材を呼びます。これは、部品を位置合わせした段取りでも、再クランプした（裏返した、または回した）段取りでも、回したワーク原点でも成り立ちます。素材のボックスはテーブル上に置かれ、原点を回すとプログラムの軸が変わり、ゼロ点がある隅は変わりません。

新しい段取りの原点は、配置するまではワールド原点にあります。

## 変更方法

ワーク座標系のページでは、次のいずれかです。

- 九つの**Anchor on**点のうち一つをクリックしてください（そのZレベルを選んだあと）。原点は直ちに配置されます。または
- 原点の**X / Y / Z origin**と角度を入力し、ページ下部の**Close**の横にある**Set origin**をクリックしてください。入力された値のうち適用待ちのものが何もない間、ボタンは灰色です。

入力した値がまだ適用されていない間、フッターは**Origin not applied**を表示します。ページを閉じても、それらは適用されません。四分の一回転と**Level**は、直ちに適用されます。

ページの下にあるワーク原点オフセットのドロップダウン（G54-G59）は、ポストが書き込む語を選ぶだけです。原点は移動しません。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28ja%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28ja%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
