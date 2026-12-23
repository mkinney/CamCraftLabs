+++
title = "レーザー切断"
description = "レーザープロファイル加工ステップ: カーフ、切削方向、リード、タブ、出力、必要なレーザー加工機、よくある拒否メッセージ。"
weight = 8
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

このページは、[加工ステップ](@/guide/operations/_index.md)リボンの **Laser** グループにある唯一の種類、**レーザー輪郭** のリファレンスです。タブそのものと、クリックで何が選択されるかについては、そのページを参照してください。拒否の一般的な意味については、[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照してください。

長さの単位は mm（インチのドキュメントではインチ）、送りは mm/min（in/min）、時間は秒、出力はレーザー発振器の最大値に対するパーセントです。

青は加工ステップの移動、灰色はワークを示します。この模式図は生成された NC の工具経路ではなく、尺度はありません。

## 機械、工具、ポスト

**レーザー加工機。** レーザープロファイルには、機械がレーザー加工機である段取りが必要です（機械の種類は `laser`、[機械](@/guide/check-and-post/machines.md)を参照）。

**レーザーヘッド。** 工具は **Laser head** で、その直径がカーフ幅です。スターターカタログには `LZ-KERF-020`（カーフ 0.2 mm）があります。他の種類の工具は拒否されます（"a laser profile mounts a laser head, not a ... - its diameter is the kerf width"（レーザープロファイルにはレーザーヘッドを取り付けます。その直径がカーフ幅です））。

**Grbl 1.1 Laser ポスト。** 付属の機械テンプレート `Grbl laser cutter (template)`（**Laser cutting** 機械モード）はポスト `Grbl 1.1 Laser` を指定しており、レーザー加工機で使えるポストはこれだけです。切削ごとに、ピアシング点への早送り、一定出力でのピアシング（`M3` と、ピアシング時間分の `G4` ドウェル。ピアシング時間が 0 の場合ドウェルはなし）、続いて可変出力（`M4`）での切削、次の早送りの前の `M5` を出力します。S ワードは出力を表します。ポストオプション `maxPower` を変更しない限り、最大出力は S1000 です。プログラムのヘッダには、運転前に制御装置で `$32=1`（レーザーモード）を設定し、`$30` をその値に設定するよう指示が記載されます。

このポストは、次のものをその名前を示して拒否します: レーザー出力を持たない区間（フライス加工、プラズマ、ウォータージェットの工具経路）、レーザー加工機ではない機械、主軸回転数、クーラント、**In control** の工具径補正（G41/G42）、Z が変化する切削、固定サイクル、指定されたストロークを超える切削。レーザー加工機で別のポストを使うと、名前を示して拒否されます。素材シミュレーションは、レーザーによる除去を判定しません。

## レーザー輪郭

{{ <icon name="op-laser-profile" /> }} ![ビームが、まず穴の内側のピアシングから穴を切削し、次に端材部のピアシングからプレートの輪郭を切削する様子の上面ビュー。](../../../operation-paths.svg#LaserProfile)

**用途:** 平らなシートからレーザービームで部品を切り出します。輪郭ごとに貫通切削を一回行い、カーフは端材側にオフセットし、リードは端材部から始め、部品を切り離す外側の輪郭より先に穴を切削します。切削は[ウォータージェットプロファイル](@/guide/operations/operations-waterjet.md)と同じルールに従います。

**選択対象:** 切削する閉じた輪郭と開いた線分列を Geometry タブで選択します。選択がない場合は、モデルの貫通シルエットを切削します。配置済みの DXF プロファイル全体もソースとして使えます。スケッチのすべてのチェーンが配置を通して読み込まれ、カーフは端材側（外側の輪郭の外、穴の内側）に置かれ、穴が先に切削されます。有効でないリングは、名前を示して拒否されます。DXF プロファイルから個別に選択したチェーンは、引き続き名前を示して拒否されます。

| タブ | 設定 | 初期値 |
|---|---|---|
| ジオメトリ | カーフ幅 | レーザーヘッド: レーザーヘッドの直径 |
| ジオメトリ | 工具径補正 | コンピュータ側（オフセットした工具経路）、または制御装置側（G41/G42） |
| ジオメトリ | 方向 | 外側は CW、穴は CCW。または反転: 外側は CCW、穴は CW |
| ジオメトリ | 開いた線分列の側 | 中心線上 |
| ジオメトリ | 円弧を直線で出力 | オフ（オンの場合、直線の公差 0.01） |
| 高さ | クリアランス（ビームオフ） / シート上面 / シート下面 | 段取りから取得 |
| パス | タブで保持 | オフ |
| アプローチ / 後退 | リード形状 | 円弧 |
| アプローチ / 後退 | アプローチ（リードイン）長さ / リードアウト長さ | 2 / 1 |
| 送り | 切削送り | 600 |
| 送り | 出力 | 50 % |
| 送り | ピアシング時間 | 0.5 |

**カーフ。** 工具経路はビームの中心です。各切削移動は、部品から端材側にカーフの半分だけ離れます。貫通切削はシート上面で一回行います。深さ方向のステップはありません。

**タブ。** **Hold with tabs** は、部品をシートに保持する **Tab width** の切り残しを作ります。**Automatic tabs** は、指定した数のタブ、または指定した間隔ごとのタブを、各外側輪郭の周囲に鋭い角を避けて均等に配置します。間隔を指定した場合、二つのタブの間の切削がその間隔より長くなることはありません。タブを角から移動する必要がある場合、CamCraft はタブを一つ追加します。タブ位置は、その X, Y に最も近い輪郭を保持します。輪郭の個別指定は、指定点に最も近い輪郭に独自の自動タブを設定するか、タブなしにします。**Suppress an automatic tab**（Passes タブ）は、指定した点に最も近い自動タブを、タブ幅にカーフ半径を加えた範囲内で除外します。他のタブの位置は変わりません。どの自動タブも指さない点や、同じタブを指す二つの点は、名前を示して拒否されます。MCP の `edit_operation` では、`{"tabs": {"suppress": [[x, y]]}}` でこの一覧を設定します。**Automatic tabs start offset**（Passes タブ）は、各輪郭の最初の自動タブを、最も長いエッジの中央から切削に沿ってこの距離だけ移動します。他のタブもそれに従い、数は変わらず、オフセットは輪郭を一周して回り込みます。0（デフォルト）では、タブは従来と同じ位置に配置されます。MCP の `edit_operation` では、`{"tabs": {"start_offset": 10}}` でこれを設定します。

**コーナーループとオーバーカット。** [プラズマプロファイル](@/guide/operations/operations-plasma.md)と同様に、指定角度以上で切削の向きが変わる外側の角には、端材部に三角形または円弧のループを付けることができます。また、**オーバーカット**は、閉じた各輪郭を始点を過ぎた先まで切削します。これらは MCP（`corner_loops` と `overcut`）で設定します。**In control** の工具径補正では拒否され、カーフを含めて部品とその隣の部品に対して判定されます。余地のないループは短縮されるか、名前を示して拒否されます。

**出力。** 出力は発振器の最大値に対するパーセントで、0 より大きく 100 以下です。ページはこの範囲外の出力を名指しで示し、コマンドはそれを拒否します。

**送り。** 材料とシートの板厚に合わせて、発振器の切削データから出力と送りを指定します。デフォルト値は出発点にすぎません。

**よくある拒否メッセージ:** "laser profile: no contour to cut"（レーザープロファイル: 切削する輪郭がありません）、"laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)"（レーザープロファイル: 出力が発振器の最大値に対する許容範囲外です）、"laser profile: the kerf width must be a positive number (it is ...)"（レーザープロファイル: カーフ幅は正の数でなければなりません）、"laser profile: the sheet's bottom (...) stands above its top (...)"（レーザープロファイル: シートの下面が上面より上にあります）。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
