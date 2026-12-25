<!-- provenance: question cards for a native reader, made by the web check of CamCraftLabs#1244; our own text and example sentences, written by a model. -->
# Questions for a native reader: Japanese

Which word does a shop say? The format of the cards is in [README.md](README.md). The most useful ones come first.

## ja-67

- **Term:** ramp
- **Meaning:** sloped entry move that lets the tool reach depth gradually
- **Our word:** 揺動切り込み
- **Other word:** ランプ, ランピング, 傾斜切り込み, 斜め切り込み
- **Sentence:** このエンドミルは底刃が中心まで無いので、真下に突かずに___で入れてください。
- **Why we ask:** Pages split between ランプ, ランピング and 傾斜, and our word seems to name only the back-and-forth kind.

## ja-95

- **Term:** gouge
- **Meaning:** the tool cutting into the part where it should not
- **Our word:** 切り込み過ぎ
- **Other word:** 食い込み, 過切削
- **Sentence:** シミュレーションで、工具が製品形状に___でいないか確認してから加工を始める。
- **Why we ask:** Our word was not met on any page; two companies use two other words, and we need the one said in the shop (change the sentence ending if needed).

## ja-184

- **Term:** engagement
- **Meaning:** how much of the cutter is in contact with the material
- **Our word:** 噛合い
- **Other word:** 接触弧長さ, 介入角度, 圧力角, 接触角, 切込み幅
- **Sentence:** コーナーではエンドミルの___が急に大きくなるので、送りを落としてください。
- **Why we ask:** The pages give only arc length, angle or a verb, and the translated manual uses two different words for one English term.

## ja-556

- **Term:** overburn
- **Meaning:** extra travel past the start of a cut hole so that the slug falls free
- **Our word:** オーバーバーン
- **Other word:** オーバーカット, オーバーラップ
- **Sentence:** レーザーで穴を切るとき、抜きカスがきれいに落ちるように、切り始めの点を少し通り過ぎるまで切る ___ を入れておいて。
- **Why we ask:** No page read has any word for this, so the glossary word is wholly unconfirmed.

## ja-96

- **Term:** lead-out
- **Meaning:** exit move that takes the tool off the cut smoothly
- **Our word:** 後退
- **Other word:** 退避, リードアウト
- **Sentence:** 仕上げ面に工具の跡が残らないように、円弧で___してから工具を上げる。
- **Why we ask:** Our word means a straight retract in the control manual; 退避 comes from a translation and リードアウト was met only for laser cutting.

## ja-174

- **Term:** exit
- **Meaning:** how the tool leaves the material
- **Our word:** 後退
- **Other word:** 退避, 退出, リードアウト, 逃げ
- **Sentence:** 仕上げでは、工具の___を円弧にして、壁にカッターマークが残らないようにする。
- **Why we ask:** 後退 was seen only for retracting along the tool axis; 退避 comes only from a translated manual.

## ja-412

- **Term:** shut-off
- **Meaning:** place where the two mold halves touch each other to seal off a hole or opening in the part
- **Our word:** 食い切り
- **Other word:** 押し切り, 食い切り面, 押し切り面, 見切り, 突き切り, すり合わせ
- **Sentence:** 製品の窓穴は、コアとキャビを直接当てて樹脂を止める ___ で成形する。
- **Why we ask:** The pages split it into 食い切り (sliding) and 押し切り (flat); is there one word that covers both?

## ja-12

- **Term:** link
- **Meaning:** CAM: non-cutting connection move between passes (also UI: hyperlink, file link)
- **Our word:** リンク
- **Other word:** 接続移動, つなぎ移動
- **Sentence:** パスとパスの間の___が長いので、もっと短くして加工時間を減らしたい。
- **Why we ask:** One CAM company has 接続移動 and one translated help has リンク; neither clearly names the non-cutting move.

## ja-90

- **Term:** operation
- **Meaning:** one machining step with one tool and one strategy
- **Our word:** 加工ステップ
- **Other word:** 工程, 加工工程
- **Sentence:** CAMで荒取りの___をコピーして、工具だけφ10からφ6に変えた。
- **Why we ask:** 工程 may also mean the whole process, so we need to know if it is the natural word for one CAM operation with one tool.

## ja-182

- **Term:** trace
- **Meaning:** operation that follows a curve with the tool tip
- **Our word:** 倣い削り
- **Other word:** カーブ加工, カーブ切削, トレース加工
- **Sentence:** 文字の線に沿って工具先端を走らせるだけなので、CAMでは___を使います。
- **Why we ask:** Two related CAM pages say カーブ加工 and カーブ切削; a word not tied to one product is needed.

## ja-524

- **Term:** bend allowance
- **Meaning:** length of sheet that a bend takes up, counted when the flat pattern is laid out
- **Our word:** 曲げ代
- **Other word:** 伸び代, ベンドアローワンス, 伸び値, 曲げ許容値
- **Sentence:** 展開長は、二つの直線部の長さに曲げ部の ___ を足して計算する。
- **Why we ask:** A press shop uses 曲げ代 for extra end material, while the sheet-metal pages say 伸び代 or ベンドアローワンス.

## ja-23

- **Term:** reach
- **Meaning:** usable length of a necked tool; also how far a tool or axis can get
- **Our word:** 首下長さ
- **Other word:** 首下長, 有効長, 実有効長, 使用長さ
- **Sentence:** このポケットは深さ30ミリだから、___が足りる工具を選んで。
- **Why we ask:** A tool catalogue lists 首下長 and 実有効長 as different values, so we need the word for usable reach.

## ja-561

- **Term:** slug
- **Meaning:** piece that drops out when a closed contour is cut
- **Our word:** スラグ
- **Other word:** スクラップ, 抜きカス, 切り落とし
- **Sentence:** レーザーで大きな穴を切ったら、中の ___ が落ちずに立ち上がってヘッドに当たった。
- **Why we ask:** スラグ was met only in punching and スクラップ in laser cutting; does スラグ sound like slag at the laser?

## ja-54

- **Term:** burn
- **Meaning:** in EDM, one spark erosion operation; in plasma, the cutting arc
- **Our word:** 放電加工
- **Other word:** 放電, 荒放電
- **Sentence:** この電極で1回目の___が終わったら、仕上げ用の電極に替えてください。
- **Why we ask:** 放電加工 was found only for the whole process, not for one single burn.

## ja-136

- **Term:** gauge length
- **Meaning:** tool length measured from the spindle gauge line
- **Our word:** ゲージライン
- **Other word:** 工具長, 工具長さ
- **Sentence:** ゲージラインから刃先までの___を測って、工具表に入力する。
- **Why we ask:** The pages have only general words for tool length or the gauge line itself; is there a separate word for this length?

## ja-167

- **Term:** limits
- **Meaning:** maximum travel of the machine axes
- **Our word:** 制限, ストロークリミット
- **Other word:** 移動限界, ソフトリミット, ストロークエンド
- **Sentence:** このワークは長すぎて、X軸の___を超えてしまう。
- **Why we ask:** The sources mix the machine's maximum travel with the limit set in the control.

## ja-426

- **Term:** sprue plate
- **Meaning:** plate of a three-plate mold on the nozzle side, with the nozzle seat and the sprue
- **Our word:** ランナーストリッパープレート
- **Other word:** 固定側取付板, スプループレート
- **Sentence:** 3プレート金型で、成形機のノズルが当たるスプルーブッシュが入っている一番外側の板は ___ です。
- **Why we ask:** Our word names the neighbouring plate, and no page says outright which plate carries the nozzle seat and sprue.

## ja-42

- **Term:** rest
- **Meaning:** material left by an earlier tool (as in rest machining)
- **Our word:** 削り残り部
- **Other word:** 残材, 削り残し, 取り残し
- **Sentence:** φ10で荒取りしたあと、隅の___をφ4で取ってください。
- **Why we ask:** Four sources give four words for material left by the earlier tool; which is most usual in the shop?

## ja-143

- **Term:** containment
- **Meaning:** boundary that keeps the toolpath inside a region
- **Our word:** 境界
- **Other word:** 加工領域, 加工範囲
- **Sentence:** 工具がこの面の外に出ないように、CAMで___の線を指定する。
- **Why we ask:** One page names the boundary and two name the region inside it; which one do CAM users say for the limiting line?

## ja-26

- **Term:** clearance
- **Meaning:** safe height or gap for rapid moves above the work and clamps
- **Our word:** 隙間
- **Other word:** 安全高さ, クリアランス, クリアランス高さ, 逃がし高さ
- **Sentence:** クランプに当たらないように、早送りの___をもう少し上げておいて。
- **Why we ask:** 安全高さ was found only in a translated manual, and 隙間 was not met for a rapid height.

## ja-201

- **Term:** chord
- **Meaning:** straight segment approximating an arc
- **Our word:** 弦長
- **Other word:** 弦, 微小直線, 線分
- **Sentence:** CAMは円弧を短い___に分割して、G01で出力する。
- **Why we ask:** 弦 for the segment itself was found only on a private blog; the manual has only 弦誤差.

## ja-512

- **Term:** flood coolant
- **Meaning:** generous stream of cutting fluid over the cut
- **Our word:** 大量給油
- **Other word:** フラッド供給, フラッディング, フラッドクーラント, クーラント掛け流し, 外部給油
- **Sentence:** この荒加工はミストではなく、クーラントをたっぷりかける ___ でやってください。
- **Why we ask:** Two shops use two different loanwords and our word was not met anywhere.

## ja-92

- **Term:** skim
- **Meaning:** light finishing pass in wire EDM
- **Our word:** セカンドカット
- **Other word:** ?
- **Sentence:** ワイヤーカットで面粗さを良くするため、荒加工のあとに___を3回入れる。
- **Why we ask:** The school report uses セカンドカット for all finishing passes, the patent only for pass number two.

## ja-94

- **Term:** cut
- **Meaning:** one cutting action or the material removed by it
- **Our word:** 切削, 切り取り
- **Other word:** カット, 切削加工
- **Sentence:** 1回の___で2ミリずつ削って、最後に0.2ミリ残す。
- **Why we ask:** 切り取る was met only for cutting a part out of a plate, and 切削 for a single cut only in a translated manual.

## ja-222

- **Term:** spot drill
- **Meaning:** short stiff drill used to start a hole at an exact location before drilling
- **Our word:** スポットドリリング
- **Other word:** スポットドリル, NCスポットドリル, もみつけドリル, ポイントドリル
- **Sentence:** 穴の位置がずれないように、先に___でもみつけてからドリルを通す。
- **Why we ask:** Only one dealer's page supports the tool name, and there it is part of a product name.
