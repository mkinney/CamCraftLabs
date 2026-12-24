+++
title = "機械、キネマティクスと TCP"
description = "テーブル・テーブル型、ヘッド・ヘッド型、傾斜ヘッド型の機械、適用される軸の制限、および傾斜移動に対する各ポストの処理。"
weight = 1
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## 機械ファイルが CamCraft に伝える内容

機械ファイルの `parts` ツリーは、すべての軸を動く順序で記述します。回転軸の部品には、`axis` の方向（回転の中心となる線）、度単位の `travel`、およびその下位の部品があります。そこから次の三つのことがわかります。

- **機械は工具を傾斜できるか？** CamCraft はこれを幾何学的に判断します。いずれかの回転軸が Z 軸方向ではない方向を指定していれば、その機械は傾斜できます。C テーブル（軸が Z 方向）は何も傾斜させません。方向が指定されていない回転軸は、何も傾斜させないものと見なします。機能は明示されて初めて認められ、推定されることはありません。
- **回転軸はワークと工具のどちらを回すか？** ツリーで下位にヘッドがある回転軸は工具を回し、ヘッドがない回転軸はワークを回します。[割り出し旋回範囲チェック](@/guide/multi-axis/checks.md) は、ワークを回す回転軸にのみ適用されます。
- **どの制限が適用されるか？** 各回転軸のストロークは移動ごとに判定され、直線軸はそれぞれのストロークに対して判定されます。

## テーブル型、ヘッド型、傾斜ヘッド型の機械

- **テーブル・テーブル型またはテーブルのみ（トラニオンまたは第4軸テーブル）。** 回転軸がワークを回します。同梱の `doosan-dnm.mch`、`tormach-770mx-microarc4.mch`、`haas-vf2-hrt210.mch` には、それぞれ X まわりの A テーブルが一つあります。サンプルのトラニオン `ac-trunnion-mach4.mch` は、X まわりの A が C の回転盤を載せる構成です。その数値は架空のものです。部品は回転軸の上に載るため、ワーク原点オフセットは回転軸の中心線上になければなりません（[割り出し加工](@/guide/multi-axis/indexed.md) を参照）。
- **ヘッド・ヘッド型または傾斜ヘッド型。** 回転軸が主軸を保持するため、部品は動きません。`tilthead.mch` はこの型です。X まわりの A、次に Y まわりの B、次にヘッドという構成で、各軸は -120..120 度に制限されます。
- **ミルターン（ライブツール）。** `millturn.mch` には Z まわりの C 軸があります。これはライブツール加工と回転軸を使う加工のための主軸の回転軸であり、傾斜軸ではありません。

これが重要な理由：

- **到達範囲。** 機械チェックは、解決された回転軸の角度をそれぞれのストロークに対して、直線移動をそれぞれのストロークに対して判定します。
- **適用される制限。** 唯一の回転軸が X まわりである機械は、工具軸を基準に判定されます。A0 B180 のように指定された姿勢は、その機械の A180 と解釈されます。対応している「X まわりの A と Y まわりの B」のチェーンでは、CamCraft は機械ファイルに記述された順序でジョイント角度を解きます。ポスト、ストロークのチェック、再生では、同じ解を使用します。
- **特異点と分岐の切り替わり。** 対応している A/B ソルバーは、直前のジョイント状態を維持し、分岐の反転が必要な切削移動を拒否します。これは、すべての制御装置の回転軸の動特性を再現するモデルではありません。制御装置のシミュレーションでプログラムを検証し、実際の機械の制限を確認してください。

## TCP、RTCP と TCP なし

TCP（RTCP または TCPM とも呼ばれます）は、プログラムされた点を工具先端とし、回転軸が回転している間、先端が工具経路上に保たれるように制御装置が直線軸を動かす、制御装置のモードです。TCP がない場合は、補正のための直線移動をプログラムに含める必要があります。`tormach.cps` と `haas.cps` は、X まわりの A テーブルについてその移動を計算します。`mach4.cps` は割り出しの AC トラニオン加工に対応していますが、回転軸の同時動作は拒否します。

ポストは機械ファイルから `machine.rtcp` を読み取り（回転軸が Z 以外の方向を指定している場合は true）、次のように動作します。

| ポスト | 傾斜を伴う移動 |
|---|---|
| `fanuc.cps` | `machine.rtcp` が true の場合、工具ごとに一度 `G43.4 H<tool>` を有効にし、回転軸ワードをモーダルに出力します。次の場合は拒否します（件数に数える警告となり、ポスト出力は停止されます）：傾斜する回転軸がない機械での傾斜、機械がそのアドレス文字の回転軸を指定していない場合、固定サイクルのグループ内での傾斜、-X 方向に指定された単独の回転軸。 |
| `doosan-dnm.cps` | `machine.rtcp` が true の場合は、同じ `G43.4` の処理方式を使います。false の場合、TCP なしの処理方式は A テーブルの割り出しのみを行います。この場合、機械またはポストのオプションで宣言された回転軸のクランプコードとアンクランプコードが必要で、B または C のワードは拒否します。 |
| `tormach.cps` | TCP なし。X まわりのテーブルは加工ステップの間で割り出します。加工ステップ内で回転する A は、ポストが計算する X Y Z の移動とともに `G93` で出力します。[割り出し加工](@/guide/multi-axis/indexed.md)と[同時 4 軸](@/guide/multi-axis/continuous-4-axis.md)を参照してください。 |
| `haas.cps` | TCP なし。X まわりの A テーブルは加工ステップの間で割り出します。加工ステップ内で回転する A は、ポストが計算する X Y Z の移動とともに `G93` で出力します。それ以外の傾斜は拒否します。[割り出し加工](@/guide/multi-axis/indexed.md)と[同時 4 軸](@/guide/multi-axis/continuous-4-axis.md)を参照してください。 |
| `mach4.cps` | TCP なし。実測したピボットデータを使って、AC テーブル・テーブル型のトラニオンを割り出します。回転軸の同時動作は拒否します。 |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | 傾斜を伴う移動はすべて拒否します。これらのポストには RTCP 出力がありません。 |
| `carvera.cps` | 傾斜を伴う移動はすべて拒否します。このポストは 3 軸用です。 |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | 旋盤用ポストです。`fanuc-lathe.cps` は C 軸の回転工具のセクションを扱い、A/B ワードは拒否します。 |

拒否された傾斜は、件数に数えられる警告となってポスト出力を止めるため、気付かないうちにファイルに入り込むことはありません。

### 制御装置に TCP がない場合

機械の実際の構成に対応したポストを使用してください。TCP がない場合、`tormach.cps` と `haas.cps` は X まわりの A 軸による同時加工に対応しますが、`mach4.cps` は AC の割り出し加工にのみ対応します。これらのモードを別の回転軸構成に広げて使わないでください。

`doosan-dnm.cps` の TCP なしの処理方式では、工具交換後を含め、最初の割り出しは A0 であっても明示的に出力されます。このポストには、宣言された回転軸のクランプコードとアンクランプコードが必要です。出力を使用する前に、選択したポストの要件を確認してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
