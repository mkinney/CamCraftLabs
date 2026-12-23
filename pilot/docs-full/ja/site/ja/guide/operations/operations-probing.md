+++
title = "プロービング"
description = "プローブ加工ステップ: 検出できるもの、設定と初期値、プログラムに書き出す内容、スタイラスまわりの保護機能。"
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

このページは、[加工ステップ](@/guide/operations/_index.md)リボンの **Drilling** グループにある **Probe** のリファレンスです。タブ自体とクリックで何がピックされるかについては、そのページを参照してください。拒否が一般に何を意味するかについては、[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照してください。

長さの単位は mm（インチのドキュメントではインチ）、送りは mm/min（in/min）です。

青は加工ステップの移動、オレンジの破線はアプローチと退避、灰色はワークを示します。これらの模式図は生成された NC の工具経路ではなく、尺度はありません。

## プローブ

<!-- catalog:examples:start -->
**事例**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![プローブが表面に接近し、測定して戻る様子を示すビュー。](../../../operation-paths.svg#Probe)

**用途:** 主軸に装着したタッチプローブで機械上の部品を測定し、検出結果からワーク原点オフセットを設定するか、部品をモデルと照合します。何も切削せず、素材も除去しません。

**工具。** タッチプローブです。それ以外は拒否されます: "a probe operation mounts a touch probe, not a ..."（プローブ加工ステップに装着するのはタッチプローブであり、他の工具ではありません）。スタイラス球の直径が工具の直径です。

**ピック。** Geometry タブで一つのフィーチャーを指定すると、それをもとに加工ステップが設定されます。ピックによってモード、方向、予想接触位置が書き込まれ、元に戻す操作一回で取り消せます。

- 平らな面: 外向き法線と逆向きの **Face** タッチ。
- 直線エッジ: その下の側面への **Edge** タッチ。
- コーナー: **Outside corner**。X タッチ一回と Y タッチ一回。
- 丸みのある垂直な壁または縁: **Bore centre** または **Boss centre**。

プローブが正しくタッチできないものは拒否されます: "the picked face is not planar - a face touch needs a flat face"（ピックした面が平面ではありません。面タッチには平らな面が必要です）; "the picked face looks down - the stylus only descends in Z; probe it from a side"（ピックした面が下向きです。スタイラスは Z 方向には下降しかしません。側面からプローブしてください）; "the picked face stands ... off X, Y and Z - a probe touches along an axis"（ピックした面が X、Y、Z の各方向から傾いています。プローブは軸に沿ってタッチします）; "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall"（ピックした壁が垂直ではありません（円錐、フィレット、または傾いた壁）。穴やボスの中心は、丸みのある垂直な壁で検出します）。

| タブ | 設定 | 初期値 |
|---|---|---|
| ジオメトリ | 検出対象 | 面（エッジ、外側コーナー、穴中心、ボス中心、矩形ボス／ウェブ、矩形ポケット／溝） |
| ジオメトリ | タッチ方向 | -Z（コーナー: X と Y のタッチ方向。Y は +Y） |
| ジオメトリ | 半径（穴／ボス） | 10 |
| ジオメトリ | X 方向の長さ／Y 方向の幅（矩形） | 0 / 0（0 はその軸を省略） |
| ジオメトリ | 予想接触位置 X / Y / Z | 0, 0, 0（ピックで設定されます） |
| 高さ | クリアランス（安全平面） | 素材上面から25上 |
| パス | 接近時の隙間 | 5 |
| パス | プローブ距離 | 1 |
| パス | 戻り量 | 1 |
| パス | エッジからの深さ／コーナーからの内側距離 | 3 / 5 |
| 送り | サーチ送り／測定送り | 300 / 30 |
| 機械 | 結果 | G54 を設定（報告して停止、G54 から G59 を設定） |
| 機械 | 公差 | 0.5 |

各タッチは、高速のサーチ、戻り、低速の測定用再プローブで行います。中心は、向かい合う壁へのタッチの平均です。**矩形ボス**（またはウェブ）は、外側から内側へ向かって、X 方向に二回、Y 方向に二回タッチします。**矩形ポケット**（または溝）は、中心に進入して外側へ向かってタッチします。寸法を 0 にした軸は省略されるため、ウェブや溝は一つの軸だけでプローブします。矩形では、プローブした各軸の寸法誤差も得られます。これは、二つのトリップ位置の間の距離から呼び距離を引いた値です（スタイラス球の影響は相殺されます）。正の値は、フィーチャーが大きいことを示します。寸法誤差は報告されるだけです。**Tolerance** は中心に適用されます。**Probe distance** は予想接触位置を超えて探索する限度であり、移動目標ではありません。プローブはタッチした位置で停止し、そこまでに何もトリップしなければアラームになります。

**書き出す内容。** ポストは、各タッチをプロービング（スキップ）移動として、戻りをスタイラスがトリップした位置からのインクリメンタル移動として、タッチ間の移動を予期しない接触で停止する保護移動として書き出します。次に結果を処理します。**Set G54..G59** の場合、検出した位置がそのワーク原点オフセットに書き込まれます。**Report and stop** の場合は何も設定されません。いずれの場合も、検出した位置がモデルから **Tolerance** を超えて離れていると、メッセージを表示してプログラムを停止します。何も検出できないタッチはアラームになります。

**Tormach（PathPilot）のプログラムが報告する値。** すべての値は、プログラムの単位です（G20 プログラムではインチ、G21 プログラムでは mm）。各値には、単位を示す `DEBUG` の行がステータス表示に出ます。プログラムはそのために停止することはありません。

| パラメータ | 検出対象 | 値 |
|---|---|---|
| `#190`, `#191` | すべてのモード | 検出した各軸の偏差を X、Y、Z の順序で示します。値は検出位置から想定位置を引いたものです。穴またはボスでは、中心の誤差を X（`#190`）と Y（`#191`）で示します |
| `#192` | 穴の中心、ボスの中心、X と Y でプロービングした矩形 | X の直径（または寸法）誤差。X 方向のタッチ間で測定した直径から **Radius** の二倍を引いた値です。矩形の場合は、測定した長さから **Length in X** を引いた値です |
| `#193` | 穴の中心、ボスの中心、X と Y でプロービングした矩形 | Y の直径（または寸法）誤差。Y 方向のタッチについて同様に求めた値です |

直径誤差が正の値の場合、穴またはボスは呼び寸法より大きくなっています。直径は、向かい合う二つのトリガ位置の間の距離に、スタイラスボールの直径を足した値（穴）、または引いた値（ボス）です。ボールの直径は、プローブ工具の直径です。直径誤差は報告されるだけです。公差は適用されず、ワーク原点オフセットが変更されることもありません。矩形の寸法誤差は、向かい合う二つのタッチについて同様に求めた値で、その `DEBUG` 行にも `DIA ERROR` と表示されます。一軸のみでプロービングした矩形（ウェブまたは溝）では、検出軸は一つです。その偏差は `#190`、寸法誤差は `#191` です。

Fanuc、Haas、Sinumerik、Mazak、Doosan DNM、Tormach のポストは、プロービングを出力します。Heidenhain と Carvera のポストは、プロービングを拒否します。プロービング移動を出力できないポストスクリプトは、それを名指しするメッセージで拒否されます（"probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"（プロービング：このポストスクリプトは onProbeMove を定義していないため、プロービング（スキップ）移動を出力できず、プローブの加工ステップは拒否されます））。Tormach のポストは、穴、ボス、矩形の寸法誤差を報告します。その他のポストは、中心の設定または確認のみを行います。

**安全チェック。**

- スタイラスのすべての移動は、モデルと照合して判定されます。想定接触点の手前または先のどこかで、ボールが部品にボールの半径より近づく場合は、スタイラスが材料を貫通して送られたとみなされ、切り込み過ぎとして警告され、ポスト出力は保留されます。モデル化されたプローブのボディは、スタイラスより上の部分も判定されます。
- 2 mm を超えるプローブ距離には、警告が出ます（"probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)"）。

**よくある拒否メッセージ：** "the back-off must not exceed the approach clearance"（バックオフはアプローチの隙間を超えてはなりません）、"probe feeds must be positive and the measuring feed no faster than the seek"（プローブの送りは正の値とし、測定送りはシーク送りより速くしてはなりません）、"an edge is probed along X or Y, not Z"（エッジは Z ではなく X または Y に沿ってプロービングします）、"a corner takes one X touch and one Y touch"（コーナーには X と Y のタッチが一回ずつ必要です）、"a bore of radius ... mm has no room for a ... mm stylus ball and its back-off"（この半径の穴には、スタイラスボールとそのバックオフの余地がありません）、"a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)"（矩形のボスまたはポケットには X か Y の寸法が必要です。ゼロの軸は省略されます）、"a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off"（X 方向のこの幅のポケットには、スタイラスボールとそのバックオフの余地がありません）、"the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach"（安全平面の Z が、プロービングするフィーチャーの上面をスタイラスボールとアプローチの分だけ上回っていません）、"the probe tolerance must be positive"（プローブの公差は正の値でなければなりません）、"the work offset to set must be one of G54..G59"（設定するワーク原点オフセットは、指定範囲内のいずれかでなければなりません）。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
