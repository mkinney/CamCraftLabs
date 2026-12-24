+++
title = "拒否メッセージの読み方"
description = "CamCraft が拒否した理由と、その対処方法。"
weight = 3
aliases = ["guide/refusals/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/refusals.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/refusals.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

CamCraft は推測で進めず、拒否します。拒否はクラッシュではありません。ドキュメントは変更されておらず、安全でないものは何も書き出されていません。どの拒否にも、何が問題かが示され、多くの場合は対処方法も示されます。

## 拒否が表示される場所

- **ポストが拒否された場合**は、理由を示す **Post refused** ウィンドウが開きます。ウィンドウには、ファイルには何も書き込まれておらず、そこにすでにあるプログラムは変更されていないことが示されます。ステータス行にも同じこと（"nothing was written"）が表示されます。MCP の `post` エラーとスクリプトのポストエラーも同様で、対象を名前で示します: "nothing was written; a file already at ... is unchanged"、またはプログラムのフォルダの場合は "nothing was written to ..."。ウィンドウは、表示中の 3D ビューの中央に開きます。同じ加工ステップの同等の指摘は、移動範囲と件数を添えて一つの行にまとめられます。裏付けのある原因（たとえば、工具の刃長が切削より短いこと）と一つの対処方法は、指摘の上に表示されます。**Details** には、ゲートの診断全体がコピーできる形で残されています。ウィンドウは、閉じるか、ポストに成功するか、別のドキュメントを開くまで表示されたままです。ウィンドウが開いている間にドキュメントを編集すると、その後ドキュメントが変更されたことが示されるので、もう一度ポストして確認してください。
- **変更が拒否された場合**（編集、新しい段取り、素材の変更）は、編集していたページまたはステータス行に理由が表示され、変更は行われません。
- **生成が拒否された場合**は、その加工ステップのページに理由が表示されます。理由が部品上の場所を示している場合は、その箇所に下線が付きます。クリックすると、ビューポートでその位置が画面内に表示されます。
- **グレー表示のボタン**は、使用できない理由をツールチップに表示します。

<a id="common-post-refusals"></a>

## よくあるポストの拒否

| メッセージ | 意味 | 対処方法 |
|---|---|---|
| `<operation>: no toolpath yet - generate it first` | この加工ステップは一度も生成されていません。 | それを選択して **Generate** をクリックします。 |
| `<operation>: inputs moved since generation - regenerate before posting` | 生成後に、モデル、素材、工具、ワーク原点オフセット、または加工ステップの設定が変更されました。 | もう一度生成します。 |
| `post blocked - <operation>: <n> warning(s): ...` | 加工ステップ自体のチェックで、安全でない点が見つかりました。 | 警告を読みます。該当する移動はビューポートにマークされます。警告が示す設定または形状を修正します。 |
| `gouge: program cuts below the model ...` | プログラム全体をシミュレーションしたところ、部品から材料が削り取られていました。 | **Simulate** と **Deviate** を使って場所を特定してから、そこを切削している加工ステップを修正します。 |
| `... - fix the tool before posting` | 加工ステップの工具がないか、その工具ではその種類の加工ステップを切削できません。 | 加工ステップの Geometry タブで、適切な工具を選びます。 |
| `... violates 'Do not touch' ...` | 生成または変更された工具経路で、刃部、シャンク、またはホルダが、指定されたクリアランスよりも保護された面またはエッジに近づいています。 | クリアランスの余裕、退避高さ、または加工境界を大きくして再生成します。問題が解消するまで、ポストは NC 出力を止めます。 |
| `<operation>: its last generation failed (...) - fix the cause and generate it again` | 加工ステップの前回の生成が拒否され、その失敗が加工ステップに保存されています。古い工具経路は参照用としてのみ残されます。 | 理由に示された原因を修正して、もう一度生成します。 |

機械の制限による拒否には、軸または設定と、取り付けられている機械が定める制限値が示されます。プログラムが実際に機械の範囲外である（ワーク原点オフセットまたは部品を移動するか、別の機械を選びます）か、機械ファイルの数値が間違っています（機械の説明書と照合します）。

この表にないメッセージは、[トラブルシューティング](@/guide/reference/troubleshooting.md) ページで、画面に表示されている内容から調べてください。

## 失敗した加工ステップ

生成が拒否されると、CamCraft はその失敗を加工ステップに保存します。保存されるのは、理由、理由が部品上の場所を示す場合はその位置、および読み取った入力です。すると、加工ステップの状態を表示するすべての場所で **Failed** と表示されます。プロパティの帯とピル、ブラウザの行とピル（"1 failed"）、および Issues カードです。理由が示されるのは一か所だけで、Issues カードの失敗の行に **Regenerate** ボタンとともに表示されます。生成が失敗すると、カードはその行の位置で開きます。プロパティの帯には "See Issues" とその行へのリンクが表示され、ブラウザの行の赤い "failed" という語からもカードが開きます。ステータスバーは理由を繰り返し表示しません。失敗はプロジェクトとともに保存され、拒否された生成を元に戻すかやり直すと、一回の操作で失敗が戻るか、取り除かれます。

- **古い工具経路は参照用に残ります。** 帯には "N moves from an earlier run, not current" と表示されます。この工具経路がポストされることはありません。ポストは、失敗した加工ステップを、その失敗の理由を示して拒否します。
- **入力を編集すると、失敗は解除されます。** その後、加工ステップは stale（古い）または never（未生成）と表示されます。その編集を元に戻すと、失敗も戻ります。
- **生成に成功すると、失敗は取り除かれます。** その生成を元に戻すと、失敗も戻ります。
- **先行するプログラムに関する拒否**（前の加工ステップを基にする残り加工モード）は、先行する加工ステップを修復すると解消されます。
- **入力がなければ記録されません。** 素材またはソースがなくなっている場合は、何も保存されません。拒否は表示され、工具経路は stale（古い）と表示され、ポストはその工具経路を拒否します。
- **古いバージョンのプログラム。** 失敗を含むファイルは、古いバージョンでも開けます。古いバージョンは工具経路を stale（古い）として読み込み、ポストを拒否します。

スクリプトと MCP は、失敗した加工ステップについて、`"status": "failed"` と、メッセージおよび位置を含む `failure` フィールドを返します。

## 形状と生成

この表では、各メッセージの識別に使える部分を引用しています。完全なメッセージには、加工ステップ、寸法、または選択した形状も示されます。

不正な数値が原因で拒否された加工ステップは、フィールドとその規則を示します。たとえば "stepdown must be greater than 0 (got -3)"（切込み深さは正の値が必要）のように表示されます。示されたフィールドを修正します。

| メッセージ | 意味 | 対処方法 |
|---|---|---|
| `the open area is too narrow for the ... tool and ... stock to leave at every level` | 3Dポケットで、工具のクリアランスと仕上げ代を考慮すると、カッター中心が入る空間がありません。 | より小さい工具を使うか、仕上げ代を見直すか、加工可能なより広い領域を選びます。 |
| `rest Adaptive cannot hold the optimal load at (X, Y), Z...: the lightest step still loads the tool to ...% of its diameter against ...%` | 残り加工の Adaptive パスが、この工具には鋭すぎるコーナーまたは狭すぎる隙間に当たっています。最も軽いステップでも、工具への負荷が最適負荷を超えます。 | 部品のコーナーRを大きくするか、残り加工のパスに **Waterline** または **Offset rings** を選びます。より小さい工具は、対処方法として提示されません。小さい工具でも通り抜けられるとは限らないためです。 |
| `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.` | 素材をソースとし、残す部品の材料の周りを加工する2Dポケット、2Dアダプティブ、または2Dオフセットで、カッターが入る余地がありません。素材と部品の間の帯が長方形の場合、メッセージには `minimum side width` も示されます。曲線状、凹形、または複数の島がある帯では、その幅は省略されます。長さはすべてドキュメントの単位です。 | より小さい工具を使うか、素材の余白を広くするか、**2D Contour** で外側の輪郭を切削します。同じ加工ステップ内の別のポケットがまだ切削できる場合は、拒否せずに生成は成功し、工具が届かない各帯がノートに一覧表示されます。 |
| `the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`（または `no tool fits - make the stock to leave smaller`） | スロットの編集または工具の変更により、工具が `width - 2 * stock_to_leave` より太くなっています。 | 示された幅以下の工具を選ぶか、スロットを広げるか、**Stock to leave** を小さくします。 |
| `stock-source chamfer breaks into a part; chamfer with the part as source` | 素材に対する面取りの切削が、残す部品を横切っています。 | 部品を面取りのソースに設定して、もう一度生成します。 |
| `the entry ramp angle must be 0 (one chord) or between 0 and 90 degrees` | アプローチ角度が許容範囲外です。 | 90度未満の有限のアプローチ角度を使います。ゼロを指定すると、一本の弦（直線）になります。 |
| `the ramp angle must be between 0 and 90 degrees` | リンクのランプには、正の値で、必ず90度未満の角度が必要です。 | リンク角度を修正します。アプローチの設定とリンクの設定は別々です。 |
| 境界のチェーンが接触または交差している | 選択したエッジでは、その間の領域が一意に定まりません。 | 接触も交差もしない、二つの別々の境界を選択します。 |
| 開いた輪郭で、どちらが空（くう）の側か明確でない | 開いた区間のどちら側が材料の外側かは、部品からは判断できません。 | 選択したエッジまたはソースを修正します。区間の向きを反転すれば安全になる、とは考えないでください。 |
| 素材エッジの輪郭で、加工する側を判定できない | Inside/Outside には、区間の横に素材が必要です。Auto には、すべての切削高さで、部品が一貫して同じ側にあることが必要です。 | ソースと Side を確認します。素材の区間は、その中心線上を切削するのではなく、工具半径に仕上げ代を加えた分だけオフセットされます。 |
| 3Dポケットで、Bottom Z においてシャンクまたはホルダが指摘される | 工具のより太い部分が、指定された深さで材料に達します。接触する場合も拒否されます。 | **Bottom of Part Z** を上げるか、より深くまで届く工具を使います。この安全側のチェックでは、横方向の余裕やそれまでの切削は考慮されません。 |
| 中ぐりに 4,096 を超える数のリングが必要 | 穴と工具の組み合わせが、上限のあるリング計画を超えています。 | 穴の寸法を確認し、適切なより大きいカッターを使います。 |
| `the ... mm hole at (...) is too wide for one helix with a ... mm cutter` | ヘリカル中ぐりの穴が、一つのヘリカルで中心まで削り切れる大きさを超えています。フラットエンドミルの場合、その限界は工具径の二倍です。芯が底に残るか、貫通穴では外れて動くおそれがあります。 | Rings 戦略を使うか、より大きい工具を使います。 |
| `the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg` | ヘリカル中ぐりの穴が工具よりわずかに大きいだけなので、ヘリカルの一周が短く、ヘリカルは垂直切り込みに近い形で下降します。 | 切込み深さ（ヘリカルのピッチ）をメッセージに示された値に設定するか、Rings 戦略を使います。 |
| `Side Auto cannot tell which side of the picked ring holds the material at Z ...` | Auto はリング自体の高さで部品を読み取りましたが、二つの高さの結果が一致しないか、両側に材料があります。 | **Side** を自分で Inside または Outside に設定します。 |
| `the picked ring at (x, y) meets its wall at no level below the part top Z ...` | 選択した輪郭リングの指定された側が、どの高さでも部品の中にあるため、カッターは上部で空（くう）を切削するだけになります。 | リングが穴の境界である場合は、Side を Inside に設定します。そうでない場合は、工具の範囲制限を確認します。 |
| `bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post` | Heidenhain、Grbl、TinyG、または Carvera で **Bore** サイクルを指定したドリルです。これらは退避の前に主軸を停止できません。 | 別のポストまたは別のサイクルを使います。通常の穴あけは、引き続きポストできます。 |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | 選択したポストは左ねじのタッピングサイクルを出力しません。このサイクル（M04 での G74）を出力するのは Haas ポストだけです。 | Haas ポストを使うか、右ねじ用のタップを使ってください。 |
| `operation <operation>: is a chip-break tap (a rigid tap with a peck), but this post script does not declare tapChipBreak ...` | 選択したポストは、ペックの合間にタップを抜き出すタッピングサイクルを出力しません。このサイクル（`M29 S` の後の `G84` に `Q` を指定）を出力するのは Fanuc ポストだけです。 | Fanuc ポストを **Rigid tap M29 before G84** オプションをオンにして使うか、**Cycle** を Tap (rigid) に設定してください。 |
| `canned cycle G84 (tap) with a chip-break peck ... - refused: Q on G84 is a peck only in rigid mode ...` | Fanuc ポストの **Rigid tap M29 before G84** オプションがオフのため、プログラムはリジッドモードを指定しません。 | このオプションをオンにするか、**Cycle** を Tap (rigid) に設定してください。 |
| `chip-break tap at (x, y): state the peck depth ...` | **Tap (rigid, chip break)** サイクルを使うドリル加工で、**Peck depth** が Auto になっています。タップには Auto のペックはありません。 | ペック深さを入力してください。 |
| `C rotary ... not along Z` | 機械ファイルの C 軸が Z から傾いているか、その軸が有限のベクトルではありません。 | 機械ファイルを修正してください。-Z 軸は使用できます。 |
| STEP 曲線の分割が拒否される | エッジまたはスイープの母線が不連続であるか、有限でないか、評価回数の上限を超えています。 | STEP 形状を修復するか、再エクスポートしてください。拒否メッセージには該当するエッジまたは面の名前が示されます。不連続を隠すために公差を大きくしないでください。 |
| `model '...' was imported incomplete` | STEP の閉じたシェルがメッシュ化で開いた状態になるため、欠けている壁のせいで信頼できる切り込み過ぎチェックができません。そのモデルに対するすべての加工ステップは、ポストで拒否されます。 | 健全なモデルを再エクスポートするか、STL をインポートしてください。ファセット数の上限を増やしても、欠けている壁は修復されません。 |
| `mesh may have nested or overlapping shells` | 内向きのメッシュシェルは空洞を表している可能性があるため、自動で向きを決めるとあいまいになります。 | 重なりのない別々のソリッドとして再エクスポートしてください。孤立した閉じた内向きの STL および OBJ のソリッドは、インポート時に修正され、注記が表示されます。 |
| `'Do not touch' item ... is also in the operation's machining selection` | 同じ面、パッチ、またはエッジチェーンが、切削の選択と **Do not touch** の両方に指定されています。 | 競合している項目を一方のリストから削除してください。 |
| `the opening traverse from the tool-change position runs at Z ... over an unknown X/Y and can pass within ... mm of 'Do not touch' ... (top Z ...): raise the clearance height to at least Z ...` | プログラムの最初の移動は、X と Y が不明な工具交換位置から、加工ステップの開始高さで行われます。保護対象の上端にそのクリアランスを加えた高さがこの高さより上にあるため、この移動が保護対象に近づきすぎる可能性があります。ポストは拒否します。工具経路と G コードが移動されることはありません。傾いた段取りや姿勢を変えた段取りでは、移動が保護対象のどれだけ下を通るかがメッセージに示されます。 | 加工ステップのクリアランス高さを、メッセージに示された Z まで（または示された量だけ）上げてください。 |
| `cannot cut clear of protected 'Do not touch' ...: no safe cutting room remains` | 保護された面やエッジの周囲から工具全体の進入禁止領域を差し引くと、加工できる余地が残りません。 | **Clearance** を小さくするか、より小さい工具やホルダを選ぶか、保護領域を縮小してください。 |
| `cannot face down to Cut Z <z> clear of protected 'Do not touch' <items>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> ...` | 保護対象があるため、下側の一つ以上のレベルに安全に正面削りできる余地がなく、Face は **Cut Z** に到達できません。 | **Cut Z** を報告された深さに設定するか、**Clearance** を小さくするか、保護対象を削除してください。 |
| `control or wear compensation does not ride a Ramp or Helix entry or level transition - its descent runs on the lead-in and the ring before G41/G42 engages ...` | **In control (G41/G42)** または **Wear (G41/G42)** の工具径補正では、ランプまたはヘリカルは G41/G42 が有効になる前に下降するため、工具径または摩耗のレジスタが適用されず、壁を切削してしまう可能性があります。 | **Plunge** または **Arc** のアプローチとレベル間移行を選ぶか、**In computer** の工具径補正に切り替えてください。 |
| `... - the 'Do not touch' keep-out of ... takes part of the region` | 2D Adaptive で、保護対象を避けて残る領域が、その方式には狭すぎます（Trochoidal の場合：レーン用のチャネルが一本も取れません）。 | **Method = Spiral** を使うか、**Clearance** を小さくするか、保護領域を縮小してください。 |
| `Rotary Guided: every pass comes within the ... mm clearance of 'Do not touch' ... - nothing is left to cut`（Rotary Parallel も同様） | 回転軸仕上げのすべてのパスが保護対象にクリアランスより近づくため、切削する箇所が残りません。 | **Clearance** を小さくするか、保護対象を削除するか、より小さい工具を使ってください。 |
| `Rotary Guided: a link between passes comes within the ... mm clearance of 'Do not touch' ... - raise the retract (and clearance) radius`（Rotary Parallel も同様） | パスは保護対象の手前で止まりましたが、工具を保護対象の上を越えて運ぶリンク（Lift または半径方向の再リンク）が、保護対象に近づきすぎます。 | リンクが保護対象の上を通過するように退避半径 **Retract**（および **Clearance**）を大きくするか、"Do not touch" の **Clearance** を小さくしてください。 |
| `the bore '<port>' of the sleeve '<sleeve>' does not run along the sleeve's axis` | 旋削工具アセンブリが VDI スリーブから始まっていますが、その穴のフレームがスリーブ自身の +Z に沿っていません（スリーブを横切る向きか、逆向きです）。そのため、中ぐり棒の旋盤ステーションが分かりません。 | スリーブの穴のフレームを、スリーブの軸に沿うように修正してください。他の旋盤ステーションはまだ使用できません。 |
| `'<component>' has no lathe body, but another component of the stack has one` | 旋削工具アセンブリで、ある構成部品には旋盤用ボディがありますが、別の構成部品（インサート以外）にはありません。クリアランスはすべてのボディをまとめて調べるため、ボディのない構成部品はチェックされません。 | 名前が示された構成部品に旋盤用ボディを与えるか、スタックのすべての構成部品の旋盤用ボディを削除してください。 |
| `'<bar>' in the bore '<port>' of '<holder>' has no seat: ...` | 旋削工具アセンブリで、丸穴または Weldon 穴に入っているバー（またはアダプタ）の、穴の中での位置が分かりません。この穴は、VDI スリーブ、スリーブ内のアダプタ、または丸シャンクのアダプタにある場合があります。穴を持つ構成部品に穴のストッパが指定されておらず、バーにオーバハングも指定されていないか、バーが深く入りすぎて切削点が穴の内側にあります。座がないと、バーは穴から完全に出た状態でモデル化され、スリーブやアダプタは先端から遠すぎる位置になります。 | 名前が示された穴のストッパ（バーが座る深さ）か、バーのオーバハングを指定するか、深さを修正してください。 |
| `the overhang <n> mm of '<bar>' in the bore '<port>' of '<holder>' is refused: ...` | 旋削工具アセンブリで、丸穴または Weldon 穴に入っているバー（またはアダプタ）にオーバハング（穴の先端面から切削点までの距離）が指定されています。そのオーバハングが 0 mm 以下であるか、長すぎてシャンクが穴の中にまったく残らないか、短すぎてシャンクが穴のストッパを越えてしまいます。 | オーバハングを修正してください。0 mm より大きく、バーのシャンク端から切削点までの距離より短く、かつバーを穴のストッパに当てた場合より短くならない値にします。 |
| `'<bar>' does not run along the axis of '<root>'` | 旋削工具アセンブリで、バーがルートの軸に沿っていません（ルートは、VDI スリーブ、または丸シャンクか Weldon シャンクを持つルートで、例えば穴の中や面カップリングでバーを保持する丸シャンクのアダプタです）。例えば、間にあるアダプタや、ルートを横切る面カップリングが、バーを軸を横切る向きにしています。そのため、バーの旋盤ステーションが分かりません。 | バーがルートの軸に沿うように、アダプタの穴のフレームを修正してください。 |
| `the cutting point of the insert '<insert>' stands <n> mm from the axis of '<bar>' in X, on the side that orientation <q> does not cut toward` | 旋削工具アセンブリで、主軸に沿ったバーの切削点が、バーの軸に対して、向き番号が示す側と反対の側にあります。ここでの軸とは、バーが入っている穴の軸と、ルートの軸です（バーの軸から外れたヘッドやポートがあっても変わりません）。通常は、バーが穴の中で半回転されています。そのままでは刃先中心が切削点の誤った側で計算され、刃先Rに対する工具径補正も誤った側を使います。このチェックに旋盤用ボディは必要ありません。 | インサートが向き番号の示す側を向くように、穴の中でのバーの回転角を設定するか、インサートがある側の向き番号を指定してください。 |
| `the cutting point of the insert '<insert>' stands <n> mm off centre height` | 旋削工具アセンブリで、例えばバーが穴の中で回されているために、インサートの切削点が旋削平面から 0.01 mm を超えて外れています。部品は誤った直径に旋削され、中心まで端面を削るとへそが残ります。 | インサートが芯高になるように穴の中でのバーの回転角を設定するか、座のフレームを修正してください。 |

忠実度を下げたモデルでは、Cross Drill のチェックで、アプローチ、到達距離、ホルダ、部品の各クリアランスにモデルの超過分が含まれます。拒否は、その不確かさがある状態では、これらのチェックでクリアランスを確認できないことを意味します。より正確なモデルを使うか、段取りを変更してください。指摘を隠すために安全クリアランスを小さくしないでください。

## EDM と制御装置のデータ

| メッセージ | 意味 | 対処方法 |
|---|---|---|
| `... has <n> closed rings (<m> openings) - a profile is one ring ...` | ワイヤの輪郭の選択に、複数のリングが含まれています。 | 切削対象の一つのリングのエッジチェーン、または開口が一つあるダイ面を選んでください。 |
| 4-axis のワイヤ切削で、タブまたはコアレス加工が指定されている | これらの機能は、輪郭が単一の切削でのみサポートされます。 | それらを削除するか、単一の輪郭を使ってください。 |
| テーパ加工機に、角度またはコーナーの規則が指定されていない | 制御装置がワイヤをどのように傾けるかを安全に判定できません。 | 制御装置の資料に基づいて、機械の `edm.taper_angle` データをすべて入力してください。 |
| Sodick がテーパ加工または 4-axis 加工を拒否する | 同梱の Sodick ポストは、2-axis の輪郭のみをサポートします。 | サポートされている垂直の輪郭を使うか、お使いの制御装置と切削の種類に対して検証されたポストを使ってください。 |
| ワイヤのテーパ編集で、制限値やガイドの不足が示される | 機械に `edm.max_taper_deg` がないか、角度がそれを超えているか、U/V 機にガイド平面がありません。Apply はこの編集を拒否します。 | テーパをゼロにするか、検証済みの機械データと、その制限内の角度を指定してください。ALC400G のテーパ値だけでは不十分です。 |
| Sodick が、サポートされていない制御装置側の工具径補正を指摘する | G41/G42 の H オフセットは、ワイヤ中心の工具経路を CamCraft の検証範囲外に変えてしまいます。該当するセクションの切削ブロックは出力されません。 | 生成された検証済みの中心の工具経路を使ってください。未検証の制御装置側のオフセットを追加しないでください。 |
| Heidenhain が段取り替えの退避を作成できない | このセクションには、素材の上に安全な作業クリアランスがありません。 | 高さを修正して再生成してください。段取り替えの停止の前に、まず工具がワークから離れる必要があります。 |
| 形彫り放電のオーバーバーン、または不完全な揺動ベクトル | ギャップと揺動半径では要求されたサイズを作れないか、必要な揺動データが機械にありません。 | 電極サイズ、加工条件、揺動、機械データを見直してください。[ワイヤ放電加工と形彫り放電加工](@/guide/operations/operations-edm.md)を参照してください。 |
| `first X/Y traverse with no clearance height stated` | grblHAL、Carvera、TinyG、Tormach、Mazakは、クリアランス平面または退避平面がないと安全に位置決めできません。 | 加工ステップの高さを設定して、もう一度生成してください。単独のCLストリームの場合は、平面を指定してください。 |
| Tormach旋盤に素材またはクリアランス平面がない | ポストは、G30に対する安全な一軸のアプローチまたは離脱を確定できません。 | 素材と必要な高さを指定してください。保存されているG30位置を制御装置で確認してください。 |

工具のインポート、番号付け、ボディ配置の拒否については、[工具と工具管理](@/guide/set-up/tools.md)で説明しています。

## 拒否が誤りだと思う場合

メッセージと、可能であればプロジェクトファイルを添えて、[課題トラッカー](https://github.com/NeoTech/Camcraft/issues)に報告してください。安全なプログラムをブロックする拒否は不具合です。切り込み過ぎや衝突を起こすのに拒否**されなかった**プログラムは、さらに悪い不具合です。そちらを最優先で報告してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Frefusals.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Frefusals.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Frefusals.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Frefusals.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
