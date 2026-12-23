+++
title = "旋削の加工ステップ"
description = "旋削の種類ごとに一つの節を設け、用途、主な設定と既定値、使用する工具、よく出る拒否メッセージを説明します。"
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **作業中です。**これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

このページは、[加工ステップ](@/guide/operations/_index.md)のリボンの **Turning** グループにある次の種類のリファレンスです：正面削り、輪郭荒削り、輪郭仕上げ、溝荒削り、溝仕上げ、突切り、ねじ切り、面取り、テーパ、マルチパス、総形、中ぐり。リボンにこれらが表示されるのは、旋盤または複合加工（ライブツール）のドキュメントです。タブについてはそのページを、拒否の一般的な意味については[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照してください。

> **「ミルターン」の二つの意味。**
>
> - **複合加工（ライブツール）**：タレットの回転工具でフライス加工も行う旋盤または複合旋削センタです。通常は C 軸を備え、Y 軸を備える場合もあります。これは CamCraft が **Mill-turn** と呼ぶ機械の種類で、内蔵の `millturn.mch`（Multitasking 5-axis）と、リボンの **Mill-turning** タブが該当します。
> - **フライス盤での旋削**：フライス盤を旋盤として使います。部品はフライス盤の主軸で回転し、旋削工具はテーブル上に立て、各工具は固有のワーク原点オフセットを持ちます。この段取りモードは、#2580 の調査に基づき、MCP から使用できます。旋削と中心上のドリルは使用できますが、フライス加工と横穴のドリル加工は拒否されます。UI とポスト出力の一連のワークフローは、まだ使用できません。
>
> このガイドでは、「ミルターン」は常にライブツールを使う種類を指します。

長さの単位は mm（インチのドキュメントではインチ）、送りの単位は mm/min（in/min）です。以下の既定値は、新しく作成した加工ステップの初期値です：送り 1200、垂直切り込み送り 300、隙間は素材上面の上方 25、部品上面 Z はモデル上面、下側の高さ（部品下面 Z または突切り平面 Z）はモデル下面、公差は 0.05。正面削りは例外で、素材上面から開始し、モデル上面まで正面を削り下げます。種類を変更した加工ステップは、それまでの数値を保持します。

青は加工ステップの移動、オレンジの破線はアプローチと退避、灰色はワークを示します。これらの模式図は生成された NC の工具経路ではなく、尺度はありません。

## すべての旋削の種類に共通する事項

**出発点と後退点。** 旋削の種類は、モデルを軸まわりに回転させた形状を基に動作します。加工の限界は、二つの高さの間で読み取った、その回転形状の輪郭（シルエット）です。境界の設定は適用されません。ねじ切り以外のすべての種類では、Geometry タブで **Start point** と **Exit point** を指定できます。どちらも旋盤の（Z, X）平面上の点です（MCP では `picks` を使います。各ピックは `z` を指定し、半径は旋削軸を基準に読み取られます）。最初のパスは出発点から始まり、最後のパスは後退点で離れます。点を指定しない場合、工具経路は以前と同じです。ねじ切りには、独自の開始規則があります。使用できない点は、加工ステップと点を名指しして拒否されます：

- 正面削り、輪郭荒削り、輪郭仕上げ、面取り、テーパ、マルチパス（刃先インサートを使う種類）：点は空中になければならず、その点への早送りとその点からの早送りは棒材を横切ってはならず、点と切削の間の送りでは刃先が部品に触れてはなりません。不可能な点は、名指しして拒否されます。
- 溝荒削りと溝仕上げ：刃の判定規則は、一つの円ではなく刃の幅を調べます。次のものはすべて拒否されます：棒材の半径より内側の点、または棒材の自由端より刃幅の半分だけ手前の点。棒材を横切る早送り。通過帯が部品と仕上げ代を合わせた領域に接触する送り（刃の側面が溝の壁を貫通することになるため）。刃の長さ方向に沿って進入しない送り。円弧を含む刃の工具経路上の点。
- 突切りでは、切り溝の中心、刃の両側面、選択した側の部分が保たれます。最後の切り溝の確認は、工具経路全体に対して行われます。総形旋削では、クラウンの輪郭と各谷での半径方向の切削が保たれ、Z の変更は、選択した半径の位置で空中を移動します。中ぐりでは、中心に合わせた刃先と壁の間の半径方向のアプローチまたは退避には半径を指定し、中心に合わせた刃先の半径位置では、軸方向の経路上の Z を指定します。中ぐりは、刃先、ヘッド、シャンクを、部品、加工前の素材、完了した切削と照合し、安全を証明できない斜めの経路は拒否します。インサート全体の確認には固定の治具と回転するジョーも含まれ、ポスト出力時には現在の治具の配置に対して再度確認します。外径用の種類の隙間の包絡範囲は安全側に設定されているため、局所的な段差の横ではピックが拒否されることがあります。

**工具。** 各種類は、工具の種類を確認します。正面削り、輪郭荒削り、輪郭仕上げ、面取り、テーパ、マルチパスは旋削インサート、溝荒削り、溝仕上げ、突切りは溝切りの刃、ねじ切りはねじ切りインサート、総形は総形ゲージ、中ぐりは中ぐり棒を使います。誤った工具は、名指しして拒否されます（"'<tool>' is a <kind>; a <operation> operation cuts with a ..."（指定した工具は種類が異なり、その加工ステップの切削には所定の種類の工具を使う、という内容））。インサートの刃先R、刃の幅、ねじ切りインサートの幅とねじ山角度、総形ゲージの帯幅とクラウン半径は、加工ステップではなく工具で設定します。

**主軸の軸線。** 旋盤は、ワーク原点オフセットを介して、すべての直径をワールド Z まわりの値としてプログラムします。部品の軸がワールド Z から傾いている、または原点からずれていて、その量がポストで出力できる範囲を超える場合は、生成前と、ポスト出力時にもう一度拒否されます："the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it"。

**切削速度と毎回転送り。** 旋削インサート、溝切りの刃、総形ゲージ、中ぐり棒には、工具ページで次の旋削データを指定できます：**Surface speed**（m/min、インチのドキュメントでは ft/min）、**Feed per rev**（mm/rev）、工具固有の **Max rpm**。指定すると、ねじ切りを除くすべての旋削の種類で周速一定制御（G96）が出力されます。指定しない場合は、工具の rpm が出力されます（G97）。ねじ切りは常に一定の rpm で動作します。同期パスにはそれが必要です。Feeds タブの提案値は、素材の振り径を読み取って求めます。適用すると、表の毎回転送りとしてポスト出力される mm/min の送りが設定されます。

**回転数の上限。** 段取りには、チャックまたはコレットの定格最高回転数を指定できます（Setups ページのワーク固定の行）。周速一定制御は、機械、工具、この上限のうち最も低い値に制限されます。これを超える一定回転数の区間はポストで拒否され、黙って上限値に抑えられることはありません："<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating"（ワークを回す回転数が段取りのワーク固定の最高回転数を超えています。工具の回転数を下げるか、チャックの実際の定格を指定してください）。

**ホルダ。** 旋盤で保持する工具のボディは、すべての移動で、その瞬間の状態の素材に対してチェックされます。材料に触れてよいのは、切削する部分の範囲だけです。

**ワーク主軸で行わないもの。** 旋盤ポストは、旋削の種類と、主軸の軸上のドリルではワークを回転させます。旋盤ポストに送られたフライス加工の種類の加工ステップは拒否されます（"a <kind> operation would be posted on the work spindle
- ..."）。ただし、その工具経路に C 角度が指定されている場合は除きます。これは回転工具による加工で、工具が回転し、ワークは C 軸で保持されます（旋削ではありません）。

## 正面削り

<!-- catalog:examples:start -->
**事例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![回転する棒材の端を正面削りする半径方向のパスの側面ビュー。](../../../operation-paths.svg#Facing)

**用途:** 棒材の端を軸に直角に正面削りします。部品上端から正面削り平面まで、段階的に切り込みます。輪郭加工の前に端をきれいにする場合に選びます。輪郭の種類は棒材に沿って旋削し、端を横切る加工はしません。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 正面削り平面 Z | 素材上端の 25 上 / 素材上端 / モデル上端 |
| 高さ | 切込み深さ（段ごとの軸方向切込み） | 0.5 |
| パス | 公差 | 0.05 |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

切込み深さは、インサートの刃先Rの二倍未満にする必要があります。そうしないと、段と段の間に山が残ります。

**よくある拒否:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"（切込み深さが刃先の届く範囲を超えています。切込み深さを小さくしてください）、"facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"（正面削りには線ではなく円弧が必要です。この刃先Rは数学上の点であり、点では面を削れません）、"nothing to face - the facing plane stands at or above the top of both the part and its stock"（正面削りするものがありません。正面削り平面が部品と素材の両方の上端以上にあります）、"the facing ladder would run ... stations - the stepdown is far too fine ..."（正面削りの段数が多くなりすぎます。切込み深さが細かすぎます）。

## 輪郭荒削り

<!-- catalog:examples:start -->
**事例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![旋削した輪郭の外側を順に進む荒加工パスの側面ビュー。](../../../operation-paths.svg#ProfileRough)

**用途:** 半径方向の段を順に下りながら外側の輪郭を荒加工し、仕上げパス用の薄い取り代を残します。輪郭仕上げの前に使う場合に選びます。荒加工と仕上げを一つの加工ステップで行う場合は、マルチパスを選びます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| 高さ | 切込み深さ（段ごとの半径方向の層） | 0.5 |
| 高さ | 仕上げ代 | 0.25 |
| パス | 公差 | 0.05 |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

工具は範囲の一方の端で垂直切り込みし、もう一方の端で抜け出ます。

輪郭荒削りは、円すいと直角の肩を持つ回転体の部品を受け付けます。法線が回転軸を共有しないためにこのようなモデルを拒否していた生成処理は、現在ではファセット法線の共通点を通常の距離公差内で再フィットし、元のすべての接触点がその公差内に収まる場合にのみ、再フィットの結果を使います。接触（当たり）のチェックと拒否のチェックの制限は変わりません。軸から外れた大きな塊がある部品は、引き続き、その名前を示して拒否されます。

**よくある拒否:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"（切込み深さが刃先の届く範囲を超えています。この半径の球で削り取れる層の厚さには限りがあります。切込み深さを小さくしてください）、"stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."（この仕上げ代は、素材を削り取る指定になります。輪郭そのものは仕上げパスが受け持ちます）、"nothing to turn - the height window holds no length of the bar"（旋削するものがありません。高さの範囲に棒材の長さが含まれていません）、"the roughing ladder holds no rung"（荒加工の段が一つもありません）、"the roughing ladder would run ... radial rungs - the stepdown is far too ..."（荒加工の半径方向の段数が多くなりすぎます。切込み深さが不適切です）。

## 輪郭仕上げ

<!-- catalog:examples:start -->
**事例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![旋削した輪郭に沿う一回の仕上げパスの側面ビュー。](../../../operation-paths.svg#ProfileFinish)

**用途:** インサートの刃先を、仕上がり輪郭に沿って一回走らせます。輪郭荒削りの後（または素材がすでに仕上がり形状に近い場合）に選びます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

切込み深さの設定はありません。一回の走行がそのパターンです。

**よくある拒否:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"（輪郭加工には線ではなく円弧が必要です。この刃先Rは数学上の点であり、点は輪郭に沿って走れません）、"nothing to turn - the height window holds no length of the bar"（旋削するものがありません。高さの範囲に棒材の長さが含まれていません）、"the turned profile has nothing to ride"（旋削した輪郭に、沿って走る対象がありません）。

## 溝荒削り

<!-- catalog:examples:start -->
**事例**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![溝の幅方向に順に行うブレードの垂直切り込みの側面ビュー。](../../../operation-paths.svg#GrooveRough)

**用途:** 溝切りブレードで、垂直切り込みを繰り返して溝を掘り下げ、壁と底に薄い取り代を残します。輪郭がアンダカットになっている箇所（刃先インサートが届かない溝）では、輪郭荒削りではなくこちらを選びます。仕上げは溝仕上げで行います。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| 高さ | 切込み深さ | 0.5 |
| 高さ | 仕上げ代 | 0.25 |
| パス | 公差 | 0.05 |
| 送り | 垂直切り込み送り | 300 |

ブレードの幅がそのまま切り幅になります。溝は、範囲内に並ぶ中心位置ごとに切削されます。

**よくある拒否:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"（範囲がブレードの幅より狭く、指定の場所に溝が収まりません）、"a blade of width ... cuts no band ..."（この幅のブレードでは帯状の切削ができません）、"stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"（この仕上げ代は、素材を削り取る指定になります。底は底であり、負の仕上げ代はありません）、"grooving needs a positive stepdown"（溝切りには正の切込み深さが必要です）、"the center sweep would run more than ... passes - the blade is far too narrow for the window ..."（中心位置を順に移動するパス数が多くなりすぎます。範囲に対してブレードが狭すぎます）。

## 溝仕上げ

<!-- catalog:examples:start -->
**事例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![仕上がりの溝の底まで行うブレードの垂直切り込みの側面ビュー。](../../../operation-paths.svg#GrooveFinish)

**用途:** 中心位置ごとに一回、溝の底まで垂直切り込みし、取り代を残しません。溝荒削りの後に選びます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| 送り | 垂直切り込み送り | 300 |

**よくある拒否:** 溝荒削りの範囲とブレードに関する拒否と、"nothing to groove - the height window holds no length of the bar"（溝を加工するものがありません。高さの範囲に棒材の長さが含まれていません）。

## 突切り

<!-- catalog:examples:start -->
**事例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![主軸の軸に向かう一本の半径方向の突切り工具経路の側面ビュー。](../../../operation-paths.svg#Part)

**用途:** 突切り平面の位置で、溝切りブレードを使って完成した部品を棒材から切り離します。段は棒材の全高にわたって下り、最後の段で刃の先端が軸に達します。最後の加工として選びます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 突切り平面 Z | 素材上端の 25 上 / モデル下端 |
| 高さ | 切込み深さ（段ごとの半径方向切込み） | 0.5 |
| パス | 公差 | 0.05 |
| パス | 部品となる側 | 突切り片 |
| パス | バックストック | 0 |
| 送り | 垂直切り込み送り | 300 |
| バーフィーダ | 切削前に棒材を装填 / 棒材の送り出し | オフ / フィーダストップ |
| バーフィーダ | 切削後に部品を取り出し / サブ主軸へ受け渡し | オフ / オフ |
| バーフィーダ | プローブ許容値 | オフ |

**The part is** は、どちらの側を完成部品にするかを選びます。**Cut-off piece** は、自由端から突切りで切り離した側を残します。**Chuck piece** は、チャック内の側を残し、自由端から端材を切り落とします。切り幅全体は、突切り平面の端材側に収まります。

**Back stock** は、切り幅全体を突切り平面から離す方向へ移動します。部品の端面には、後の正面削りパス用に、この量の材料が残ります。ゼロにすると、ブレードの側面が平面上に位置します。

バーフィーダタブは工具経路の形状を変えません。このタブは、ポスト出力されたプログラムが切削の前後に出す信号を指定します。**Transfer to sub-spindle** は、第二主軸の指定がない機械では、プログラムのゲートで拒否されます。**Probe budget** を指定すると、完成した部品の測定がポスト出力され、モデルより上にその値を超えて材料が残っている場合は、ポストが保留されます。

**よくある拒否:** "nothing to part - the parting plane stands off the end of the bar"（突切りする部品がありません。突切り平面が棒材の端から外れています）、"nothing to part - the parting plane stands in the air past the bar's top"（突切りする部品がありません。突切り平面が棒材の上端より先の空中にあります）、"parting needs a positive stepdown"（突切りには正の切込み深さが必要です）。

## ねじ切り

<!-- catalog:examples:start -->
**事例**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![回転する棒材上の、同期したヘリカルのねじ切りパスのビュー。](../../../operation-paths.svg#Threading)

**用途:** モデル化されたねじ（回転させた V 形断面）を、ねじ切りインサートで、深さを順に増やすパスによりシングルポイントねじ切りします。すべてのパスはチャックに向かって進みます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| パス | ピッチ | 2 |
| パス | 深さ | 1.08 |
| パス | 切込み | 0.4 |
| パス | ねじの向き | 右ねじ |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

V の角度は、加工ステップではなく工具（その形状角）で決まります。右ねじは M03 でポスト出力されます。左ねじは M04 で出力され、インサートは逆回転用に取り付けます。ねじ切りは一定回転数（G97）でポスト出力されます。

**Repeat each depth** は Passes では既定でオフです。これは、各荒加工パスを同じ深さ、フランク、ヘリカルの位相で繰り返します。仕上げパスと谷底のスプリングパスは繰り返しません。G32/G33 出力には、これらの繰り返しパスが含まれます。Fanuc と Tormach PathPilot の G76 固定サイクルは、各荒加工深さを一回だけ切削するため、このオプションを拒否します。

Fanuc の **G76** ポストオプションでは、仕上げ代とスプリングパス回数は、検証済みのパスを表します。既定のメートルねじは、余分な全深さパスを避けるため、`R0` ではなく `R0.4` を書き出すようになりました。既定の出力は引き続き G32 です。G76 は、交互切込み、一パスのねじ、またはフランク角の二倍が 0、29、30、55、60、80 度のいずれでもない場合を拒否します。また、丸めたワード値によるパス構成が検証済みのパス数と一致し得ない場合も拒否します。これらはソフトウェア上のチェックです。Fanuc のフランク切込みでの G76 の動作は、制御装置での実行による確認がまだ必要です。加工の前に、プログラムを読み、制御装置の固定サイクルを確認してください。

ねじカーネルは、有限の正の値でないピッチ、深さ、切込み、および有限でない送りや垂直切り込み送りを、該当する項目名を示して拒否します。これらに対する移動指令は書き出しません。

**よくある拒否メッセージ：** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..."（ねじ切りするものがありません。加工範囲内に、棒の表面から下がった谷がありません。ねじ切りはモデル化されたねじを切削します）、"a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..."（その幅のインサートはそのピッチに適合しません。V形状が、切削を指示された溝より広くなっています）、"a thread ... deep on a bar of ... crest radius runs past the axis ..."（その山頂半径の棒にその深さのねじを切ると、軸を越えます）、"a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance"（深さが自身の公差内に収まるねじには、山と区別できる谷がありません。ねじを深くするか、公差を厳しくしてください）、"the bar's axis stands ... degrees off the spindle ..."（棒の軸が主軸から傾いています）、"the thread would run more than ... turns ..."（ねじの巻き数が上限を超えます）、"threading needs a positive pitch"（ねじ切りには正のピッチが必要です。深さや切込みについても同様です）。

## 面取り

<!-- catalog:examples:start -->
**事例**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![モデル化された面取りを横切る旋削パスの側面ビュー。](../../../operation-paths.svg#Chamfering)

**用途：** モデルにすでにある面取りを、指定した角度で旋削用インサートによりなぞります。モデル化された円すいの一つを、狭い加工範囲内で単独で切削する場合は、輪郭仕上げ（Profile Finish）ではなくこちらを選びます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| パス | 円筒からの角度 | 45° |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

**よくある拒否メッセージ：** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it"（この加工範囲では、モデルは指定角度の面取りではありません。ある位置で、モデルの外形が指定した円すいから外れています。その面をモデル化するか、加工範囲をその面に絞ってください）、"a chamfer of ... degrees is a face - facing is its own kind"（その角度の面取りは端面です。正面削りは別の加工種類です）、"a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..."（その角度の面取りは円筒です。この加工種類は円すいしか扱いません）。

## テーパ

<!-- catalog:examples:start -->
**事例**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![モデル化されたテーパに沿う旋削パスの側面ビュー。](../../../operation-paths.svg#TaperTurning)

**用途：** 指定した二つの直径の間にあるモデル化されたテーパを、旋削用インサートでなぞります。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| パス | 下端の直径 / 上端の直径 | 20 / 16 |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

指定した直径は、モデルが公差内で守らなければならない約束です。

**よくある拒否メッセージ：** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model"（モデルは指定した円すいではありません。ある位置で、モデルの外形がテーパ線から外れています。棒をその近くまで荒削りするか、円すいの輪郭をモデルに作り込んでください）、"a diameter of ... is not a size - the taper's ends stand on the axis or ..."（その直径は寸法になりません。テーパの端が軸上などにあります）、"a taper that stands on the axis at both ends is a line, not a part ..."（両端が軸上にあるテーパは線であり、部品ではありません）。

## マルチパス

<!-- catalog:examples:start -->
**事例**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![旋削された輪郭に沿う荒加工パスと仕上げパスの側面ビュー。](../../../operation-paths.svg#MultiPassTurning)

**用途：** 外側輪郭の荒加工と仕上げを一つの加工ステップで行います。輪郭荒削り（Profile Rough）の段階的なパスの後に、残した仕上げ代を分け合う仕上げパスが続きます。一つの工具で両方を行う場合は、輪郭荒削り（Profile Rough）と輪郭仕上げ（Profile Finish）の組み合わせではなく、こちらを選びます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| パス | 切込み深さ | 0.5 |
| パス | 仕上げ代 | 0.25 |
| パス | 仕上げパス | 3 |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

**よくある拒否メッセージ：** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile"（仕上げパスのないマルチパス旋削では素材が残ります。輪郭は仕上げが受け持ちます）、"... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64"（その回数の仕上げパスは磨きの工程であり、旋削プログラムではありません。この加工種類には段数の上限があります）、および輪郭荒削り（Profile Rough）の切込み深さと仕上げ代に関する拒否メッセージ。

## 総形

<!-- catalog:examples:start -->
**事例**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![曲面の溝に突っ込む総形工具の側面ビュー。](../../../operation-paths.svg#FormTurning)

**用途：** モデル化された総形形状（底が曲面の回転溝）を、研削されたクラウンがその形状に一致する総形ゲージで切り込みます。底がゲージの持つ円弧である場合は、溝荒削り（Groove Rough）ではなくこちらを選びます。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

設定する深さはありません。深さはモデルが指定し、クラウンは工具から取得されます。

**よくある拒否メッセージ：** "nothing to form - no surface stands ... down from the bar in this window ..."（総形加工するものがありません。この加工範囲内に、棒から下がった表面がありません）、"a crown of radius ... is no arc at all - a flat floor is a wide blade ..."（その半径のクラウンは円弧とはいえません。平らな底は幅広の刃で加工するものです）、"a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower"（その幅の帯は、そのクラウンが届く範囲を超えて研削されています。幅を狭く研削するか、クラウンを浅くしてください）、"the window holds ... formed surfaces - more than this kernel will program in one operation; split the window"（加工範囲内の総形表面が多すぎて、このカーネルは一つの加工ステップでプログラムできません。加工範囲を分割してください）、"the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work"（ある位置で谷に合うクラウンが、軸上にあるか軸を貫通しています。それは穴であり、穴は中ぐりの仕事です）。

## 中ぐり

<!-- catalog:examples:start -->
**事例**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![既存の穴の壁に沿って進む中ぐり棒の側面ビュー。](../../../operation-paths.svg#BoringTurning)

**用途：** 部品にすでにある穴の内壁を、中ぐり棒の刃先を壁に沿わせて旋削します。モデルにある内径にはこれを選びます。モデルが軸上で中実の場合は拒否されます。中ぐりはドリル加工を行わないためです。

| タブ | 設定 | 初期値 |
|---|---|---|
| 高さ | クリアランス Z / 部品上端 Z / 部品下端 Z | 素材上端の 25 上 / モデル上端 / モデル下端 |
| パス | 公差 | 0.05 |
| 送り | 送り / 垂直切り込み送り | 1200 / 300 |

中ぐりで仕上がる寸法は、工具に設定した中ぐり棒の刃先Rで決まります。

**よくある拒否メッセージ：** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise"（中ぐりするものがありません。加工範囲内に開いた穴の空間がありません。ある位置で軸上が中実の金属であり、ドリル加工はこの加工ステップの役目ではありません）、"the window's bottom stands within the nose's reach of the hole's floor ..."（加工範囲の下端が、刃先が穴の底に届く範囲内にあります）、"the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..."（加工範囲の上端が、刃先が天井面に届く範囲内にあります。上端のZを指定値以下に下げてください）、"nothing to bore - the window holds no wall off the axis"（中ぐりするものがありません。加工範囲内に、軸から離れた壁がありません）。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
