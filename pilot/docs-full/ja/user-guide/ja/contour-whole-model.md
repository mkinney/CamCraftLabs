> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# モデル全体の2D Contour（輪郭）

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

面もエッジも選択していない**2D Contour**は、部品全体の周りを切削します。部品がTop Zより下で外側へ広がるとき（肩、段、面取り）、輪郭は、より低くより広い各輪郭に沿ってBottom Zまで下ります。

## 新しい輪郭はTop Zから切り下がる

輪郭は素材の輪郭を知りません。部品の外側の材料はTop Zまで立っているものとして扱い、素材がTop Zより上に立つときは素材の上面までとします。それより前に切削されたすべてのパスの外側へ達する輪郭は、Top Zから下へ、一度に一つの切込み深さずつ切削します。新しい輪郭の最初のパスが、その輪郭が現れる高さに埋もれることは決してありません。

## 緩い面取りの薄い帯

それより前に切削されたパスの外側へ0.05 mm未満しか達しない輪郭は、Top Zから切り下がりません。その輪郭は自身の高さだけで切削されます。そのパスは、それより前のパスの外側の薄い帯も、Top Zからそのパスまでの全高さを、一回の切削で切削します。

これは、緩い面取りまたはわずかな勾配で起こります。そのとき、各深さ帯の広がりは0.05 mm未満です。測定した例：深さの各mmにつき0.02 mm広がる円形の部品の面取りは、切込み深さ2 mmで、幅0.04 mmの帯を残します。最後の深さ帯は、その薄い帯を高さ20 mmにわたって、Top ZからBottom Zまで切削します。

このような切削の半径方向の噛合いは0.05 mm未満で、軽い仕上げパスと同様ですが、切削に入っているフルートの全長にわたります。お使いの工具または材料がそれに耐えられない場合は、より小さい切込み深さを使うか、面取りを専用の加工ステップで切削してください。

## 輪郭が出す注記

- "the outline changes between Z a and Z b but has no floor level there"（輪郭はZ aとZ bの間で変わるが、そこに底の高さがない）。二つの深さ帯の間の壁には、工具が部品から離れて立つことができる高さがありません。その壁は切削されません。より小さい切込み深さを使ってください。
- "the ring at (x, y) has no floor level between Z a and Z b"（(x, y)のリングはZ aとZ bの間に底の高さを持たない）。他の輪郭を切削する帯の一つの輪郭についても、同様です。
- "stock stays near (x, y) between the sweeps of two outlines"（二つの輪郭のスイープの間で(x, y)の近くに素材が残る）。輪郭は、二つの輪郭の周りのパスの間の素材を除去しません。
- "levels below skipped"（下の高さを飛ばした）。輪郭は中実の部品の材料の上で終わり、後の帯はその下の高さを切削しません。部品を断面分割できないところでは、輪郭は代わりにその名前でそこで停止します。下で狭くなる穴はこのような注記を出しません。より狭い穴は次の帯で切削されます。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28ja%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28ja%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
