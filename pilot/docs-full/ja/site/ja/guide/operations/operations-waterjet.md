+++
title = "ウォータージェット切断"
description = "Waterjet Profile（輪郭切断）の加工ステップ：カーフ、切削方向、リード、タブ、必要なウォータージェット加工機とポスト、よく出る拒否メッセージ。"
weight = 7
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

このページは **ウォータージェット輪郭** のリファレンスです。これは[加工ステップ](@/guide/operations/_index.md)リボンの **Waterjet** グループにある唯一の種類です。タブそのものと、クリックで何が選択されるかについては、そのページを参照してください。拒否が一般に何を意味するかについては、[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照してください。

長さの単位はmm（インチのドキュメントではインチ）、送りはmm/min（in/min）、時間は秒です。

青は加工ステップの移動、オレンジの破線はアプローチと退避、灰色はワークを示します。これらの模式図は生成された NC の工具経路ではなく、尺度はありません。

## 機械、工具、ポスト

**ウォータージェット加工機。** Waterjet Profile には、加工機がウォータージェットである段取りが必要です（[加工機](@/guide/check-and-post/machines.md)を参照）。

**ノズル。** 工具は **Waterjet nozzle** で、その直径がカーフ幅になります。他の種類の工具は拒否されます（"a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width"（ウォータージェット輪郭切断に取り付ける工具はウォータージェットノズルであり、他の工具ではありません。ノズルの直径がカーフ幅です））。

**ウォータージェット用ポスト。** 汎用ISOアブレシブウォータージェットポスト（`waterjet-iso.cps`）は、ウォータージェット加工機専用です。輪郭ごとにジェットを開閉し、G2/G3のない制御装置向けに円弧を直線として出力できます。ジェット用フックのないポストがプログラム内のウォータージェットのセクション（section）を扱うと、ポストの警告にその名前が示されます（"... does not define onJetOn / onJetOff - use a waterjet post"（onJetOn / onJetOff が定義されていません。ウォータージェット用ポストを使用してください））。

## ウォータージェット輪郭

{{ <icon name="op-waterjet-profile" /> }} ![端材内のピアシング点から円弧リードを通り、シートの外側輪郭を回るジェットの移動の上面ビュー。](../../../operation-paths.svg#WaterjetProfile)

**用途：** 平らなシートから部品を切り出します。輪郭ごとに貫通切削を一回行い、カーフは捨て側にオフセットします。リードは端材内から始まり、穴は、部品を切り離す外側の輪郭より先に切削します。

**ピック：** 切削する閉じた輪郭と開いた線列を、Geometryタブで選びます。何も選ばない場合は、モデルの貫通シルエットを切削します。

| タブ | 設定 | 初期値 |
|---|---|---|
| ジオメトリ | カーフ幅 | ノズル：ノズルの直径 |
| ジオメトリ | 工具径補正 | コンピュータ側（オフセットした工具経路）、または制御装置側（G41/G42） |
| ジオメトリ | 方向 | 外側は CW、穴は CCW。または反転: 外側は CCW、穴は CW |
| ジオメトリ | 開いた線分列の側 | 中心線上 |
| ジオメトリ | 円弧を直線で出力 | オフ（オンの場合、直線の公差 0.01） |
| 高さ | クリアランス（ジェットオフ） / シート上面 / シート下面 | 段取りから取得 |
| パス | タブで保持 | オフ |
| アプローチ / 後退 | リード形状 | 円弧 |
| アプローチ / 後退 | アプローチ（リードイン）長さ / リードアウト長さ | 3 / 2 |
| 送り | 切削送り | 100 |
| 送り | ピアシング時間 / アブレシブ遅延 | 1 / 0 |

**カーフ。** 工具経路はジェットの中心です。各切削移動は、部品から捨て側へカーフの半分だけ離れます。貫通切削はシート上面の高さで一回行い、深さ方向の段はありません。

**タブ。** **Hold with tabs** は、部品をシートに保持する **Tab width** の切り残しを作ります。**Automatic tabs** は、指定した数のタブ、または指定した間隔ごとのタブを、各外側輪郭の周囲に鋭い角を避けて均等に配置します。間隔を指定した場合、二つのタブの間の切削がその間隔より長くなることはありません。タブを角から移動する必要がある場合、CamCraft はタブを一つ追加します。タブ位置は、その X, Y に最も近い輪郭を保持します。輪郭の個別指定は、指定点に最も近い輪郭に独自の自動タブを設定するか、タブなしにします。**Suppress an automatic tab**（Passes タブ）は、指定した点に最も近い自動タブを、タブ幅にカーフ半径を加えた範囲内で除外します。他のタブの位置は変わりません。どの自動タブも指さない点や、同じタブを指す二つの点は、名前を示して拒否されます。MCP の `edit_operation` では、`{"tabs": {"suppress": [[x, y]]}}` でこの一覧を設定します。**Automatic tabs start offset**（Passes タブ）は、各輪郭の最初の自動タブを、最も長いエッジの中央から切削に沿ってこの距離だけ移動します。他のタブもそれに従い、数は変わらず、オフセットは輪郭を一周して回り込みます。0（デフォルト）では、タブは従来と同じ位置に配置されます。MCP の `edit_operation` では、`{"tabs": {"start_offset": 10}}` でこれを設定します。

**コーナーループとオーバーカット。** [プラズマプロファイル](@/guide/operations/operations-plasma.md)と同様に、指定角度以上で切削の向きが変わる外側の角には、端材部に三角形または円弧のループを付けることができます。また、**オーバーカット**は、閉じた各輪郭を始点を過ぎた先まで切削します。これらは MCP（`corner_loops` と `overcut`）で設定します。**In control** の工具径補正では拒否され、カーフを含めて部品とその隣の部品に対して判定されます。余地のないループは短縮されるか、名前を示して拒否されます。

**リード。** ピアシングは端材内で行います。部品の脇に余地がないリードは短くされ、狭い穴は中心でピアシングされます。

**送り。** 材料とシート厚さに応じた切削データを、ノズルのレシピから指定してください。既定の送りとピアシング時間は、安全な開始値にすぎません。

**よくある拒否メッセージ：** "waterjet profile: no contour to cut"（ウォータージェット輪郭切断：切削する輪郭がありません）、"waterjet profile: the sheet's bottom (...) stands above its top (...)"（ウォータージェット輪郭切断：シートの下面が上面より上にあります）、"the kerf width must be a positive number (it is ...)"（カーフ幅は正の数でなければなりません）、"the cut feed must be a positive number (it is ...)"（切削送りは正の数でなければなりません）。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
