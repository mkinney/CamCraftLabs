+++
title = "はじめてのルーター部品"
description = "Sienci AltMill 4x4（grblHAL）でシート材の部品のプログラムを作成し、工場用の RichAuto DSP A11 ルーター向けの出力を準備します。"
weight = 5
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

このガイドでは、CamCraft の **Sienci AltMill 4x4** 機械プロファイルと内蔵の **grblHAL** ポスト（`assets/posts/grblhal.cps`）を使い、素材の段取りから確認済みの `.nc` ファイルまで、シート材の CNC ルーター加工を順を追って説明します。手持ち式の **RichAuto DSP A11** ルーター向けの工場での注意事項も掲載しています。

リポジトリ内の付属プロジェクトは `examples/first-router-part.camproj` です（`200 × 160 × 12 mm` のシート素材の中央に置いた `140 × 100 × 12 mm` のブラケットプレート）。アプリで **Open** を使って開くか、[CLI ガイド](@/guide/automate/cli.md)に従ってヘッドレスで実行できます。

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## 手順の解説：2D 図面からルータープログラムまで

以下の各節では、付属プロジェクトの部品を詳しく順に説明します。同じ手順は、2D 図面をもとに切削するどのシート部品にも適用できます。

1. **シートと機械を設定します。** お使いのルーター機（例：**Tormach 24R** または **Sienci AltMill 4x4**）を読み込み、**Stock** ページでシートの厚さと寸法に合わせた **Box** 素材を設定し、2D DXF の輪郭を素材の上面に読み込みます。
2. **保持タブを付けて輪郭を切削します。** 外側の輪郭のチェーンに **2D Contour** の加工ステップを追加し、フラットエンドミル（例: `EM-0400-2FL`）を選び、**Passes** タブで **Tab count**、**Tab width**、**Tab height** を設定して、最下段のパスでも部品がシートに保持されたままになるようにします。`Tab count` が `0` より大きいとタブが有効になります。個別の切り替えスイッチはありません。**Generate** をクリックし、ビューポートで工具経路を確認します。
3. **ポストしてエアカットします。** **Post** をクリックして、お使いのルーターの制御器向けの G コードファイルを書き出します。材料を切削する前に、必ず捨て板の上方でドライのエアカットを行ってください。

## 機械、シート素材、コーナーの G54

1. **ルーターの機械プロファイルとポストを選択します。** 機械の選択画面を開き、**Sienci AltMill 4x4**（`X ±1260 mm`、`Y ±1248 mm`、`Z ±170 mm`、主軸 `1200–24000 RPM`）を選びます。ポストプロセッサーを **grblHAL**（`grblhal.cps`）に設定します。CamCraft が `mill` の機械種別でルーターをモデル化する方法については、[機械](@/guide/check-and-post/machines.md)を参照してください。
2. **シート素材を定義します（`Setup > Stock`）。** `140 × 100 × 12 mm` のモデルの周りに、`200 × 160 × 12 mm` の `Box` 素材を使います。これにより四辺すべてに `30 mm` の固定用の余白ができ、外周クランプ、真鍮ねじ、または MDF の捨て板の上の両面テープに使えます。
3. **クランプが切削箇所の近くにある場合はモデル化します。** CamCraft には、ルーター用の捨て板、バキュームテーブル、クランプの専用ジェネレーターはまだありません。実物のクランプは治具としてモデル化するか（[ワーク固定](@/guide/set-up/workholding.md)を参照）、退避高さを締結具の頭より上の、十分に余裕のある安全な高さに保ってください。
4. **コーナーのワーク原点オフセット（`G54`）を設定します。** **Setup > Origin** で、`G54` をシート素材の**左手前の上面コーナー**に置きます（ドキュメント座標で `X = -100`、`Y = -80`、`Z = 12`）。ポストされた G コード（`G54`）では、すべての X/Y 座標が `0..200 mm × 0..160 mm` の範囲内の正の値になります。切削深さはシート上面を基準に負の値です。輪郭加工は `-12 mm` に達し、ドリルは貫通のために `-14.803 mm` に達します（厚さ `12 mm` の素材の下へ、全直径部が抜ける `1 mm` に、`118°` のドリル先端分の `1.803 mm` を加えた量）。これは、シート上に置いたコーナー用 Z タッチプレートやゼロ点パックと一致します。ワーク座標系の向きについて詳しくは、[単位と座標](@/guide/reference/units-and-coordinates.md)を参照してください。

## 工具の選択（フラットエンドミルとドリル）

**Setup > Tools** を開き、カタログの工具を二本追加します。

- **フラットエンドミル（`EM-0600-4FL`）:** 直径 `6 mm`、コーナーR `0 mm`、刃長 `15 mm`、シャンク径 `8 mm`、`9500 RPM`、送り `1800 mm/min`。このフラットな先端の工具一本で、ポケットの底と外側の輪郭を切削します。輪郭加工の前には、必ず有効刃長とシートの厚さを比較してください。ここでは `15 mm` の刃長は `12 mm` のシートに対して余裕がありますが、`18 mm` のシートでは、太い `8 mm` のシャンクが未切削の素材の壁に押し付けられ、首下長さによる拒否が発生します。
- **ドリル（`DR-0600`）:** 四つの `Ø6.2 mm` コーナー取付穴用の `6 mm` ツイストドリル（刃長 `18 mm`、`7500 RPM`、送り `620 mm/min`）。フライス加工の切削で部品が緩む前に、ツイストドリルで貫通穴をあけます。

乾いた木材、MDF、合板では、ポストがフラッドクーラント（`M8`）をオンにしないように、各加工ステップで **Coolant = Off** に設定します。[工具](@/guide/set-up/tools.md)と[段取り](@/guide/set-up/setups.md)を参照してください。

## 切削順序と加工ステップ

最後の切削まで周囲のシートが部品をしっかり保持し続けるように、加工ステップの順序は内側から外側へ並べます（[加工ステップの順序](@/guide/check-and-post/order-of-operations.md)と[2D 加工ステップ](@/guide/operations/operations-2d.md)を参照）。

1. **`Drill1`（Drill タブ > Drill）。** シートがまだまったく切削されていない状態で、`router-part` の **Detect holes** をクリックして四つの貫通穴を取り込みます。**Cycle** は `Auto` のままにし（`4 mm` のペックを設定すると、`grblhal.cps` は切粉分断の `G73` ペックをポストします）、**Clearance** は `Top of stock + 15 mm`、**Retract** は `Top of stock + 5 mm`、**Coolant = Off** にします。検出された貫通穴には、厚さ `12 mm` の素材の下へ、全直径部が抜ける `1 mm` の貫通量（これに `118°` のドリル先端分 `1.803 mm` を加えます）が含まれます。ポストされるドリルの底の深さは、`G54` で `-14.803 mm` です（最初の穴は `G73 X53 Y50 Z-14.803 R0 Q4 F115`）。ドリルを実行する前に、この深さを確認してください。
2. **`2D Pocket1`（2D タブ > Pocket）。** `EM-0600-4FL` を使い、中央の `50 × 30 × 4 mm` の凹部の底面を選びます。`Waterline` 戦略、**Entry = Helix**（ヘリカル半径 `1.2 mm`）、ピックフィード `3 mm`、切込み深さ `2 mm`、垂直切り込みの送り `400 mm/min`、**Coolant = Off** を使います。
3. **`2D Contour1`（2D タブ > Contour — 最後に、保持タブ付き）。** `Drill` -> `Pocket` -> `Contour` の手動工具交換が一回だけ（`T1 M6` -> `T2 M6`）で済むように、同じ `EM-0600-4FL` フラットエンドミルを使い、`router-part` の外側の底エッジのチェーンを選びます。
   - **Side = Outside** と、工具径補正の **In computer**（`G40`）はそのままにします。
   - **Top** を `Top of stock (0 mm)` に、**Bottom** を `Bottom of stock (0 mm)` に、**Stepdown** を `4 mm` に設定します（深さ方向のパスは三回: `-4`、`-8`、`-12 mm`）。
   - **Passes** タブで、保持タブを **`Tab count = 4`**、**`Tab width = 8.0`**、**`Tab height = 3.0`** に設定します。最後の全深さのパスでは、工具が外周の四つの `8 mm` タブを乗り越えるため、仕上がったブラケットは外れてビットに巻き込まれることなく、シートに固定されたままになります。

## シミュレーション、クリアランスの確認、`.nc` へのポスト

**Simulate** をクリックし、`Drill1` -> `2D Pocket1` -> `2D Contour1` をスクラブして、**Deviate** を確認します。

- 切り込み過ぎが `0` 件であることを確かめ、外周の四つの保持タブがシートの外側の端材とつながったままであることを確認します。
- 鋭い `90°` のポケットコーナーの内側には、小さな `3 mm` のコーナーフィレットが切削されずに残ります（これは `6 mm` の丸いエンドミルによる削り残しの材料であり、切り込み過ぎではありません）。
- 輪郭加工（`G54` で Z `-12 mm`）とドリルの貫通（Z `-14.803 mm`: 厚さ `12 mm` の素材の下へ、全直径部が抜ける `1 mm` に、ドリル先端分の `1.803 mm` を加えた量）の両方について、クリアランスを確認します。捨て板がこの貫入を許容できること、そしてすべてのねじやその他の締結具が、全切削深さにわたってドリルと輪郭加工の工具経路に当たらないことを確認してください。

（**grblHAL** を選択した状態で）**Post** をクリックして `first-router-part.nc` を書き出します。正しいプログラムは、`grblhal.cps` のメートル指定のヘッダーで始まり、各 `T<n> M6` の前に `G53 G0 Z0` で上昇し、`G54`、`Drill1` の `G73` ペック、`2D Pocket1` のヘリカルアプローチ、`2D Contour1` のタブ付き外周パスを実行して、`G53 G0 Z0` / `M30` で正常に終了します（また、`G43`、`G49`、`%` の行は出力しません）。

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## ルーターでよくある拒否

`.nc` ファイルが書き出される前に、いくつかの安全チェックがルーターのジョブを保護します（[ポストと検証](@/guide/check-and-post/posting.md)と[拒否リファレンス](@/guide/reference/refusals.md)を参照）。

- **`G41` / `G42` 工具径補正:** `grblhal.cps` は、制御装置側（Control）または摩耗（Wear）の工具径補正を拒否し、メッセージにその項目名を示します（`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`）。**In computer** を選択したままにしてください。
- **リジッドタップ（`G84`）:** `grblhal.cps` は `G84` のタップ固定サイクルを拒否します（`rigid tapping (G84) is not in grblHAL's G-code set`）。
- **クリアランス高さや退避高さの指定漏れ / `AfterOperation::Home`:** `grblhal.cps` は、クリアランス平面や退避平面が指定されていない加工ステップを拒否し、加工ステップ後の `Home` 動作も拒否します。
- **主軸回転数の制限:** `24000` を超える回転数の値（または負の値や有限でない値）は、`Sienci AltMill 4x4` の主軸の回転数範囲に照らして拒否されます。
- **grblHAL でのプロービング:** プロービングの加工ステップは `grblhal.cps` に拒否されます。
- **シャンクの首下長さと、テーブル / 治具との干渉:** 太いシャンクの工具で有効な `flute_len` を超える深い切り抜きや、治具または Z のストロークリミットに干渉する工具経路は、検証で不合格となり、ポストが阻止されます。

## RichAuto DSP A11 を搭載した工場用ルーター

CamCraft には、**RichAuto DSP A11** 専用の `richauto.cps` ポストが同梱されています。このポストはメートル単位の `.mmg` ファイルを書き出します。Laguna と Grizzly の機械プロファイルはまだ同梱されていません。お使いのルーター用の機械ファイルを設定して確認してください。上記の grblHAL プログラムは RichAuto のプログラムではありません。

RichAuto ポストは、デフォルトでは一つのプログラムにつき工具一本です。プログラム内で手動交換を行うには、`ReadT` ポストオプション、Read T に設定したペンダント、手動工具交換を指定した機械ファイルが必要です。公開されている RichAuto DSP A11 の OEM オペレーターマニュアルにある、次の制御器の準備手順に従ってください。

- **USB メモリーのフォーマット（`FAT16` / `FAT32`）と `8.3` ファイル名:** USB フラッシュドライブは **`FAT32`**（または `FAT16`）でフォーマットし（通常は `2–8 GB` のドライブが最も信頼できます。exFAT や NTFS は避けてください）、すべてのファイルに、スペースを含まない大文字の ASCII による厳密な **`8.3`** ファイル名を付けます（例: `DRILL1.MMG`、`MILL1.MMG`、`PART01.MMG`）。USB の接続切れで切削の途中に動作が停止しないように、数百キロバイトを超えるプログラムは、スタートを押す前に `U-Disk` から DSP の内部メモリー（`512 MB`）にコピーしてください。
- **`G Code Setup` を確認します（`MENU -> Auto Pro Setup -> G Code Setup`）:**
  - **`AbsCntr = Off`** に設定して、円弧中心（`I`/`J`、`G91.1` に対応）がインクリメンタルとして使われるようにします。`I`/`J` がアブソリュート指令の中心座標として解釈されると、小さな円弧が大きく回り込む円に化けてしまいます。
  - 素材を切削する前に、`Read F`、`Read S`、`CodeHead`、`Read/Ign T`、`Read/Ign G54`、`Ign G49`、`Ign G40` をお使いのルーターの配線と照らし合わせて確認してください。
- **Z タッチオフパックを校正します（`C.A.D Thickness`）:** アルミまたは真鍮のタッチオフパックの高さをノギスでミリメートル単位で測定し、その正確な値を **`MENU -> Machine Setup -> C.A.D Thickness`** に保存します。X と Y をジョグしてシートの左手前のコーナー（`G54` `(0, 0)`）に移動し、**`XY→0`** を押して X/Y のワーク原点を設定します。**`ORIGIN/OK`** は既存のワーク原点に戻る操作で、原点を設定するものではありません。[RichAuto A11 OEM マニュアルの 2.3 節と 5.4.1 節](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf)を参照してください。パックを工具の下のシート表面に平らに置き（必要な場合はアースクリップを取り付けます）、**`ON/OFF + MENU`** を押して Z のゼロ点を自動設定します（または紙のすきまゲージでタッチオフし、Z のゼロ点を手動で設定します）。
- **デフォルトのポスト設定では、ビット一本につき `.mmg` ファイルを一つ使います。** CamCraft でもう一方の工具の加工ステップを抑制し、RichAuto DSP A11 ポストを選択して、工具ごとに**工具一本だけ**のファイルを一つずつポストします。`DR-0600` 用に `DRILL1.MMG`、次に `EM-0600-4FL` 用に `MILL1.MMG` です。ワークの上方で**エアカット**を行う前に、プログラムとペンダントの設定で、意図したワーク原点とクリアランスになっているか確認してください。一つのプログラム内で手動交換するための条件は、上記のとおりです。

## スクリーンショットのチェックリスト

ヘッドレス UI キャプチャが利用できます。次のガイド画像は、これから撮影して確認する必要があります。

- ストックボックス（`200 × 160 × 12 mm`）、ブラケットモデル、左手前の `G54` 原点
- 中央の凹部内の、`2D Pocket1` のヘリカルランプと同心の waterline パス
- 最後のパスで四つの `8 mm` 保持タブが見える、`2D Contour1` の外周の工具経路
- 仕上がったタブ付きブラケットの、`Simulate` + `Deviate` の材料除去ビュー

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
