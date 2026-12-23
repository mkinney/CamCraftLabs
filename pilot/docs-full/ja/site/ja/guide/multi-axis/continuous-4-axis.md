+++
title = "連続4軸：回転軸の加工ステップ"
description = "Rotary Contour、Rotary Parallel、Rotary Offset、Rotary Flow、Rotary Guided：回転軸での仕上げ加工と荒加工。"
weight = 3
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

連続4軸加工では、工具が切削している間に回転軸が回ります。CamCraft では、これに五つの **Rotary** 加工ステップ、Rotary Contour、Rotary Parallel、Rotary Offset、Rotary Flow、Rotary Guided が含まれます。最初の三つは、軸やカムのブランクなどの回転体形状を加工します。Rotary Flow は、選択したガイドチェーンの間の帯状領域を加工します。Rotary Guided は、部品の長手方向にパスを走らせ、その向きは選択したガイドチェーンで決まります。これらの設定、既定値、拒否条件は [多軸の加工ステップ](@/guide/multi-axis/operations-multiaxis.md) リファレンスにあります。このページでは、リファレンスで扱わない内容、つまり回転軸線と機械との対応、送り、ポスト、実際の作業手順例を説明します。

## 回転軸線の決まり方

Passes タブの **Rotation axis** で、加工ステップの軸方向を指定します。加工ステップに軸の指定がない場合、CamCraft は、取り付けられた機械の回転軸線を、ワーク原点オフセットを通る線として使います。どちらの指定もない場合は、メッシュから軸をフィッティングします。モデルは、決定された軸と一致していなければなりません。不一致の場合は、該当項目の名前を示して拒否されます。

ワーク原点オフセットは回転テーブルの中心線上に置きます。X まわりの A テーブルでは、軸は X 方向に延びます。ポスト出力される軸文字は、取り付けた機械で決まります。Doosan DNM、microARC 4、HRT210 では A、`millturn.mch` では C です。ポスト時の機械チェックは、引き続き到達範囲とストロークを判定します。

## 回転軸の移動の送り

`tormach.cps` は、X まわりの A の同時移動にインバースタイム送り（`G93`）を使います。その時間は、次の二つのうち長い方です。工具が加工ステップの送り速度でポスト出力された軌跡を進む時間と、A が機械ファイルに指定された速度で回る時間です。A だけを回す移動は `G94` のままで、F は度毎分です。`G93` 送りでない各移動の前と、セクションの終了時には、`G94` に戻ります。機械ファイルには A の速度（`max_normal_speed`）を指定しなければなりません。指定がないとポストは拒否します。[最初の連続4軸プログラム](@/guide/getting-started/first-continuous-4axis-part.md) では、このようなプログラムを一行ずつ読み解きます。

`haas.cps` は、X まわりの A に同じ時間の規則を使いますが、Haas のマニュアルに基づく違いが三つあります。A だけを回す移動も `G93` の移動になります。`G94` では、制御装置が Setting 34（部品直径）を使って F を A の速度に換算しますが、ポストはこの設定値を参照できないためです。A を回す早送りは `G0` ではなく、機械に指定された最速の直線送り速度での `G93 G1` になります。早送りでは、Haas の各軸が異なる時刻に到着するためです。F ワードは最大 45000 です。これは Haas NGC のマニュアルで許される最大の `G93` の F 値です。**Use rotary brake codes** オプションを使うと、最初の `G93` の移動の前に M11、`G94` の後に M10 が出力されます。

その他の同梱ポストは、回転を伴う移動に対して、インバースタイムや度毎分への換算をせずに、通常の F ワードを出力します。機械ファイルに回転軸の速度が指定されている場合、機械チェックはその速度で移動を判定します。また `fanuc-lathe.cps` は、機械に C の速度が指定されていないと、C 軸の早送りを拒否します。これらのポストでは、同時移動にインバースタイム送りを必要とする制御装置は、ポスト出力されたプログラムをそのまま使うことはできません。

## 回転軸の連続移動に対応するポスト

TCP 出力に対応するポスト `fanuc.cps` と `doosan-dnm.cps` は、切削中に変化する回転軸を出力します。`tormach.cps` は、加工ステップ内で変化する X まわりの A を TCP なしで出力します。このポストは各点を自身でテーブルの座標系に変換し、A を 360 を超えてもそのまま数え続け（PathPilot は A をロールオーバーしません）、A を回す移動をインバースタイム（`G93`）で出力して、送り速度と機械に指定された A の速度の範囲内に抑えます。`haas.cps` も、上記の送りの規則に従って、X まわりの A の連続移動を TCP なしでポスト出力します。このモードに対応していないポストは拒否します。[機械、キネマティクスと TCP](@/guide/multi-axis/machines-and-tcp.md) を参照してください。

## Checks

回転軸の加工ステップは、半径方向のフィールドチェックを実行します。これは、工具の帯状領域を、フィッティングした表皮面、素材、部品に照らして、切り込み過ぎを調べるものです。約束された精度より粗くインポートされたメッシュは、その超過分を仕上げ代から差し引きます。それを超えると、加工ステップは拒否されます。素材には、段取りの素材ソリッドを使います。

## 端面とチャック

Rotary Parallel はモデル全体を仕上げます。これには両方の端面も、軸に達するまで含まれます。回転テーブル上の棒材は片端で保持されます。棒材がチャック内へ続く位置でモデルが終わっている場合、その端面へのパスは棒材を貫通して切削することになります。そのため、Rotary Parallel は素材を読み取ります。素材がモデルの端から工具直径一つ分を超えて先まで続く場合、ボールの中心はその端を越えません。端面は残され、加工ステップの注記にその端が示されます。素材がモデルと同じ位置で終わるか、先に続く長さが工具直径一つ分以下の場合、端面は軸まで切削されます。CamCraft が実際にある材料を認識できるように、素材は実際の棒材と同じ長さにし、プログラムはエアカットで確認してください。この規則を変更する設定はありません。

Rotary Offset では、切削のある各レベルで回転テーブルが二回転します。同梱の microARC 4 ファイルは A のストローク制限を指定しておらず、A の連続カウントを許可します。以前の -360..360 のストローク拒否は、現在は適用されません。独自の機械ファイルでは A のストロークを指定できます。ポストは、その制限を超えるカウントを拒否します。これは、実機の制御装置の設定、ケーブル、治具を検証するものではありません。

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## テーブル右側の回転テーブル

ウォークスルー（[割り出し](@/guide/getting-started/first-4axis-part.md) と [連続](@/guide/getting-started/first-continuous-4axis-part.md)）では、チャックを -X 側の端に置いています。X0 は棒材の自由端面にあり、棒材は -X 方向に延びます。microARC 4 はテーブルの右側に置くこともできます。その場合、チャックは +X 側の端にあり、棒材は X0 から +X 方向に延びます。変わる点は次のとおりです。

1. **機械ファイル。** 回転軸の `axis` ベクトルの符号が、A の回転の向きを表します（`assets/machines/AGENTS.md`）。右側では装置の左右の向きが逆になるため、正の A は部品を機械の +X まわりに逆向きに回します。**Tormach 770MX + microARC 4 (right side)**（`tormach-770mx-microarc4-right.mch`）を取り付けてください。これは左側用ファイル `tormach-770mx-microarc4.mch` の `arc4` パーツに `"axis": [-1.0, 0.0, 0.0]` を指定したものです。Tormach のポストは、このファイルでは A ワードの符号を反転します。90 度の傾斜は `G0 A-90` とポスト出力されます（`crates/app/tests/tormach_fourth_axis.rs` の `a_reversed_a_vector_posts_the_angle_negated` で固定されています）。テーブルのどちら側かだけで判断せず、下記の MDI チェックで判断してください。
2. **部品の向き。** 棒材の自由端の端面をG54 X0に置き、チャック側の端を+X側にします。Y0とZ0は、これまでどおりA軸の中心線上のままです。機械に載せたときと同じように、棒材がX0から+X方向に伸びるようにモデルと素材を配置します。素材がモデルのチャック側の端面（ここでは+X側の端）を越えて工具直径一つ分より長く続く場合、Rotary Parallelはその端面を加工せずに残します。加工ステップの注記に、どちらの端かが示されます。素材は実際の棒材と同じ長さにします。
3. **機械でA軸の回転方向を確認します。** MDIで、工具を十分に逃がした状態で、A0から`G0 A90`を実行します。機械の正面（-Y）を向いていた面が上に来る場合は、`tormach-770mx-microarc4.mch`を使います。背面（+Y）が上に来る場合は、右側用のファイルを使います。変更した後は、もう一度ポスト出力します。この確認に合格するまで、プログラムを実行しないでください。

**ポストの出力内容。** [割り出し加工のチュートリアル](@/guide/getting-started/first-4axis-part.md)の部品を、両端が入れ替わる向きに回して右側に置き、右側用ファイルでポスト出力すると、左側のプログラムの各X、Y、I、Jワードの符号が反転したものになります。Zワードは変わりません。左側のAワードは`G0 A-90`、`G0 A0`、`G0 A90`、`G0 A180`、`G0 A0`です。右側でも同じですが、棒材の下側の面では`G0 A-180`が出力されます。これはA180と同じ位置ですが、A90からは回転軸が90度ではなく、逆方向に270度回転します。各割り出しの前、Zは`G53 G0 Z0`の位置にあります。テスト`the_first_4axis_part_on_the_right_side_posts_the_turned_program`（`crates/app/tests/first_4axis_part_right_side.rs`）でこの動作を固定しています。

このページには、右側用プログラムのシミュレーターでの確認結果はまだありません。ポストと同じくAを反転させるPathPilotの設定についても、確認結果はまだありません。制御装置でそのような設定をすると、Aは二回反転します（ポストで一回、制御装置で一回）。そのため、二つのうちどちらか一方だけを使い、上記のMDI確認と空切削で検証してください。

## 手順例: Aテーブルで軸を仕上げる

1. Doosan DNMまたはmicroARC 4の機械と、そのポストをマウントします。
2. 軸を、その軸線がXに沿う向きでインポートし、ワーク原点オフセットを回転軸の中心線上に置きます。
3. 荒削り用に**Rotary Offset**を追加します。半径方向の**Stepdown**と、上端と下端の位置を設定します。
4. ボール工具で**Rotary Parallel**を追加します。Cusp heightは0.05、リードとサイドの傾斜はゼロにします。
5. 両方を実行し、拒否があれば内容を読みます。Doosanのポストでポスト出力します。

部品を仕上げるのと同じパスで荒削りするには、Rotary Offsetの代わりに、Rotary ParallelのPassesタブで**Stepdown (radial)** を設定し、仕上げ用の**Stock to leave**も指定します。すると、素材の外径の半径から仕上げ代まで、パスを段に分けて切削し、空を切るだけの動きは省きます。切込み深さを設定しない二つ目のRotary Parallelで仕上げます。[Rotary Parallelの切込み深さ](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel)を参照してください。

<a id="rotary-flow"></a>

## Rotary Flow

デスクトップ版の**Multi-axis**グループで**Rotary Flow**を選ぶか、MCP経由で`rotary_flow`の加工ステップを作成します。ボールエンドミル工具を使い、モデル上のガイドチェーンを選択します。二本のチェーンで一つの帯状領域の境目を定め、三本以上では連続する複数の帯状領域を加工します。らせん状の一本のチェーンで、全周の回転を定義できます。この加工ステップは、ボールの掃引形状を部品に対してチェックします。軸の操作項目、設定、拒否条件は[Rotary Flowのリファレンス](@/guide/multi-axis/operations-multiaxis.md#rotary-flow)にあります。

丸くない部品（楕円形、ローブ形状の部品、ブレードなど）を棒素材から荒削りするには、Passesタブで**Stepdown (radial)** を設定します。すると、この加工ステップは同じパターンを段に分けて切削します。素材の外径の半径から仕上げ代まで、各段は上の段より切込み深さ一つ分内側に保たれ、空を切るだけの動きは省かれます。素材全体を覆わない帯状領域では、その脇に壁が残り、深い段ではシャンクがその壁に当たることがあります。その場合は検証でポスト出力がブロックされます。その後、切込み深さを設定しない二つ目のRotary Flowで仕上げます。[Rotary Flowの切込み深さ](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow)を参照してください。

<a id="rotary-guided"></a>

## Rotary Guided

デスクトップ版の**Multi-axis**グループで、Rotary Flowの隣にある**Rotary Guided**を選ぶか、MCP経由で`rotary_guided`の加工ステップを作成します。ボールエンドミル工具を使い、ねじれた棒材の溝のエッジなど、モデル上のガイドチェーンを一本以上選択します。各パスは、ガイドと同じように曲がりながら、部品の全長を一方向に進みます。ガイドはパスの向きを導くもので、加工範囲の境界にはなりません。パスは部品の全周を覆います。Passesタブの**Axial window**で、パスを軸に沿った範囲に制限します。

ねじれの向きが途中で変わる棒材の手順例:

1. Rotary Parallelの場合と同じように棒材をA軸に取り付け、その外側を覆う丸棒の素材を設定します。
2. ボール工具（例えば6 mmのボール）で**Rotary Guided**を追加します。
3. Geometryタブで、一つの溝のエッジチェーンを選択します。選ぶのは、棒材に沿ってパスの方向に走るエッジで、端部のループではありません（ループを使うのはRotary Flowです）。Ctrl+clickで溝のエッジの各部分を追加すると、チップには**Guide 1**と表示されます。最初のチェーンが軸方向に届かない範囲がある場合は、**Guide 2**用に二本目のチェーンを選択します。軸方向で重なるガイドは、同じようにねじれている必要があります。そうでない場合、加工ステップは該当するガイドの名前を示して拒否します。
4. **Cusp height**（または指定値の**Stepover**）を設定し、長さの一部だけを加工する場合は**Axial window**も設定します。
5. 生成します。ねじれの向きが変わる場所は注記に示され、A軸はそこで反転します。Tormach PathPilotのポストでポスト出力します。この種類の基準プログラム（golden）とカタログのケースは、このポストを前提に固定されています。

仕上げの前に同じパスで棒材を荒削りするには、一つ目のRotary GuidedのPassesタブで**Stepdown (radial)** を設定し、仕上げ用の**Stock to leave**も指定します。素材の外径の半径から下へ、パスを段に分けて切削し、各段は上の段より切込み深さ一つ分内側に保たれ、空を切る動きは省かれます。これには、段取りの素材と、中心まで切削できるボールエンドミルが必要です。その後、切込み深さを設定しない二つ目のRotary Guidedで仕上げます。[Rotary Guidedの切込み深さ](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided)を参照してください。

端部のループなど軸方向に折り返すガイド、同じ位置で食い違う二本のガイド、フラットな工具、指定されたリードまたはサイドの傾斜は、該当する項目の名前を示して拒否されます。設定と全一覧は[Rotary Guidedのリファレンス](@/guide/multi-axis/operations-multiaxis.md#rotary-guided)にあります。

## 未実装

- 2D図面（彫刻する文字やパターン）を円筒に巻き付ける機能。EngraveとTraceは平らな平面を切削するもので、図面を回転軸上に展開して巻き付ける加工ステップはありません。
- 任意の回転軸構成に対するインバースタイム送り。TormachとHaasの連続モードが対応するのは、X軸まわりのAテーブルです。
- Rotary Parallelの軸方向の制限を指定する設定。どの端面を残すかは、素材だけで決まります。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
