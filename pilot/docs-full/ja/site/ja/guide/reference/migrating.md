+++
title = "他の CAM システムからの移行"
description = "現在の CAM システムから CamCraft に持ち込めるもの、持ち込む方法、作り直すものについて説明します。"
weight = 5
aliases = ["guide/migrating/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

CamCraft は、独自の形式と中立形式を読み込みます。他の CAM システムの工具管理ファイル、プロジェクトファイル、ポストプロセッサは読み込みません。また、このページの手順でそれらが必要になることもありません。部品と工具一覧は汎用の形式で持ち込み、それ以外は作り直します。このページでは、工具から順にその手順を説明します。

## 0.26.0 へのアップグレード

CamCraft 0.26.0 は、プロジェクトを形式 **78** で保存します。サポート対象の古いプロジェクトを開き、読み込み時に変換します。0.25.0 を含む古いビルドは、0.26.0 で保存したプロジェクトを開くことを拒否します。他の人がまだ古いビルドを必要とする場合は、古いコピーを残しておいてください。今回の形式変更には、ばり取り (Deburr) の弦の幅の意味、段取りの作成順序、保存される工具の予約が含まれます。

古いプロジェクトをポスト出力する前に、各**突切り**加工ステップをもう一度生成してください。切り溝は、突切り平面の棒材側に完全に収まるようになりました。以前にキャッシュされた工具経路は、再生成するまでポスト出力できません。

その後のリリースでも、プロジェクト形式は変更されています。各変更点はリリースノートに記載されています。古いCamCraftは、より新しいプロジェクトを開くことを拒否します。

長さの単位がない**STEP**ファイルの場合、デスクトップアプリは、モデルが**millimetres**と**inches**のどちらで作図されたかを尋ねます。意図した単位を選んでください。Cancelを選ぶと何もインポートされません。CamCraftは、ミリメートルであるとは仮定しなくなりました。MCPおよびスクリプトによるインポートでは、`units`（`"mm"`または`"in"`）を指定する必要があります。既存の単位の規則と、ホルダおよび治具に関する制限については、[単位と座標](@/guide/reference/units-and-coordinates.md#imported-models)を参照してください。

## ツール

手順は次のとおりです。現在のCAMシステムから工具リストを中立的な形式でエクスポートし（ほとんどのシステムはCSVやスプレッドシートの工具リストを出力できます）、その列をCamCraftの工具フィールドに対応付け、CamCraftの工具管理ファイルを作成して、それをインポートします。

Tormach PathPilotの工具テーブル（`.csv`）やHurco WinMaxのテーブル（`.TCM`）では、そのようなファイルは不要です。CamCraftはそれらを直接インポートします。[機械の工具テーブル](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax)を参照してください。

### 工具管理ファイル

工具管理は、CamCraft独自の`camcraft-tools`形式（バージョン1）のJSONファイルです。アプリは拡張子`.camtools`を提案しますが、`.json`という名前でも使えます。内容は次のようになります。

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format`は、示されているとおりでなければなりません。この単純な形式では`version`は1です。CamCraftはバージョン1から11までを読み込みます（`max_chip_load`を指定した工具があると、ファイルはバージョン11になります）。`units`は省略できますが、指定する場合は`"mm"`でなければなりません。アプリがどの単位で表示していても、ファイル内のすべての長さはミリメートルです。インチ単位の工具シートは、ファイルを書き出す前に換算してください。
- 各工具には、空でなく一意の`name`が必要です。名前の重複、定義の欠落、またはCamCraftの妥当性チェックに合格しない定義があると、ファイル全体が拒否され、該当する名前が示されます。一部だけがインポートされることはありません。
- 外側の包みがない、`{name, definition}`オブジェクトだけのリストも受け付けます。

工具の`definition`には、次のフィールドがあります。任意と記されていないフィールドはすべて必須です。工具の種類に該当しないフィールドには`0`を使います。

| 項目 | 意味 |
|---|---|
| `kind` | `end_mill`、`ball_nose`、`bull_nose`、`drill`、`tap`、`bore`、旋削用の種類である`turning`、`groove`、`thread`、`form`などがあります。ここに記載されていない種類については、その種類の工具をエクスポートしたファイルから語をコピーしてください（下記参照）。 |
| `diameter` | 切削直径（mm）。0より大きく、500以下でなければなりません。 |
| `corner_r` | コーナーR（mm）。フラットエンドミルでは`0`。直径の半分以下です。 |
| `tip_angle` | 度単位の先端角（全角）。ドリルで読み取られます（例：`118`）。任意で、既定値は`0`です。 |
| `pitch` | 毎回転あたりのmmで表すねじピッチ。タップで読み取られます。任意で、既定値は`0`です。 |
| `flute_len` | 切れ刃部の長さ（mm）。 |
| `shank_d`, `shank_len` | シャンクの直径と長さ（mm）。 |
| `holder_d`, `holder_len` | ホルダの円筒の直径と長さ（mm）。干渉チェックで使う単純なホルダボディです。 |
| `material_group` | 推奨切削条件が対象とする材料を示すテキストラベル。 |
| `rpm`, `feed` | 推奨する主軸回転数（rpm）と送り（mm/min）。 |

任意のフィールドには、`flutes`（切れ刃の数。刃当たり送りの提案で読み取られます）や`number`（制御装置の工具番号。これがない工具は、リスト内の位置が番号としてポスト出力されます）などがあります。

必要な種類のすべてのフィールドを確認する最も早い方法は、アプリでその種類の工具を一つ追加し、**Tool library**ページで**Export library...** を実行して、ファイルを開くことです。エクスポートされるのは整形されたJSONで、読んだり手で編集したりできます。

### 実例：CSVから`camcraft-tools`へ

工具リストのエクスポートが次のようになっているとします（長さはmmです。列名はお使いのシステムが書き出すもので構いません。対応付けは一度だけです）。

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

対応するCamCraftファイルには、同じ三つの工具が入っています。

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

変換で何を決める必要があったかに注目してください。`stick_out`列は`shank_len`になりました。ホルダの寸法はCSVにないため、スクリプトは既定のホルダ円筒を一つ（ここでは40 mm × 50 mm）入れます。後で実際のホルダに置き換えてください。`tip_angle`はドリルの先端角ですが、CSVには含まれていなかったため、スクリプトは118度を指定します。これらの一つ一つを工具シートと照合してください。

短いスクリプトで変換を行います。これは追加パッケージ不要のPython 3です。

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

`python convert.py tools.csv shop.camtools`のように実行します。工具シートがインチ単位の場合は、スクリプト内で長さに25.4を掛け、送り（inch/min）にも25.4を掛けてください。スクリプトの出力はインポートして確認してください。CamCraftは、理解できないファイルを拒否し、問題のある工具とフィールドの名前を示します。

### ライブラリのインポート

**Tool library**ページで**Import library...** を選び、ファイルを指定します。ボタンの横にあるモードの選択で、ドキュメントに既にある名前の扱いを指定します。

- **Add (rename duplicates)**：上書きは一切しません。既にある工具と同一の工具はスキップされます。名前が同じで内容が異なる工具は、`Name (2)`のような新しい名前で取り込まれます。
- **Update same-named**：名前が同じ工具は、工具番号を保ったまま、その場でファイルの定義に置き換わります。そのため、その工具を使う加工ステップは紐付いたままになり、再生成するまで古い状態として表示されます。ドキュメントにない名前は追加されます。
- **Replace library**：ファイルがドキュメントの工具一式全体になります。ファイルにない工具は削除されます。加工ステップがそれらの工具のいずれかを使っている場合は、インポート全体が拒否され、何も変更されません。

インポートは、実行した内容（追加、名前変更、スキップ、更新、Replaceの場合は削除）を報告します。各インポートは、それぞれが元に戻す操作の一ステップになります。同じインポートはスクリプトから`cam.importTools(path, "add" | "update" | "replace")`として実行できます。また、`cam.exportTools(path)`はドキュメントの工具をライブラリファイルとして書き出します。これは手軽なバックアップにもなります。スクリプトは`camcraft-cli script`で実行します。使える命令の一覧は`assets/scripts/cam.d.ts`にあります。

### ホルダ

工具は、最初は`holder_d`と`holder_len`による単純なホルダ円筒を持ちます。工具には、作図したホルダプロファイルや、配置したホルダモデルを持たせることもできます。これは工具エディタのBodyセクション（**Import body...**）で設定します。ライブラリファイルは、そのようなボディを`body`キーに保持し、既定でインポートします（`cam.importTools`では`holders`がtrueです。除外するには`false`を渡します。その場合、除外されたホルダの数がサマリーに表示されます）。ベンダーのSTEPファイルからインポートしたホルダモデルには、[ベンダー治具ガイド](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md)で説明されているものと同じ単位と配置のチェックが適用されます。

### 切削する前の確認

インポート後、いくつかの工具を工具シートと照合してください。直径、刃長、オーバハング、工具番号を確認します。最も重要なのは工具番号です。`number`がない工具は、リスト内の位置が番号としてポスト出力されます。CamCraftは、二つの工具が同じ番号を出力することになるプログラムのポスト処理を拒否します。

## モデル

**File > Model**で部品を取り込みます。推奨形式はSTEPです。STLおよびOBJのメッシュも使えます。モデルはミリメートルで保存されます。インチを宣言しているSTEPファイルは、インチとして読み込まれ、ミリメートルで表示されます。そのため、既知の寸法を一つ図面と照合してください。25.4倍ずれている場合は、先に進む前にファイルを修正してください。

STEPモデルは三角形メッシュに変換されます。このメッシュの上限がSTEPのファセット上限数で、既定値は三角形30百万個（三千万個）です。上限に収まらない大きさのモデルは削減してインポートされ、CamCraftはその表面がどの程度の精度で近似されているかを示します。このモデルに対するチェックはより厳しくなり、粗すぎてチェックできないモデルに対する加工ステップは、ポスト処理で拒否されます。これを解消するには、より大きな上限数で再インポートします。インポート前にモデルのページで**STEP facet budget (next import)** を設定するか、スクリプトから`cam.import(path, name, facetBudget)`で指定します。どちらの方法でも、指定できる値は1 000から60 000 000までです。

## 機械とポスト

**Setup**で、お使いの機械に最も近い内蔵の機械とポストを選びます。[段取り](@/guide/set-up/setups.md)と[ポスト処理](@/guide/check-and-post/posting.md)を参照してください。CamCraftには、汎用フライス盤、旋盤、複合加工機（回転工具を備えた旋盤）、いくつかのTormach機やその他の機械の機械ファイル（`.mch`）と、Fanuc、Haas、Siemens 840D、Heidenhain、Mazak、Tormach PathPilot、Makera Carvera、Fanuc Lathe向けのポスト（`.cps`スクリプト）が付属しています。該当するものがない機械については、コントリビューター向けガイド[機械の導入](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md)に、機械ファイルに何を記録するか、その情報をどこから得るかが説明されています。

現在のシステムのポストプロセッサは引き継げません。また、その出力も流用しないでください。お使いの機械の取扱説明書をもとに機械を`.mch`ファイルとして作り直し、CamCraftのポストを使うか作成してください。他のシステムの機械ファイルやポストファイルからは、何もインポートされません。

CamCraftがある機械向けに最初にポスト出力するプログラムは、新しいポストと同様に検証します。Gコードを読み、主軸を停止しZを上げた状態でドライランを行い、何かを切削する前にシングルブロックで実行してください。CamCraftのチェックに合格しても、お使いの機械が安全であることを保証するものではありません。

## 概念

現在のシステムでは、これらに独自の名称があります。CamCraftでの名称は次のとおりです。

| 概念 | CamCraft での対応 |
|---|---|
| 部品の固定方法と向き | **段取り**。必要に応じて、専用の機械とポストを持てます |
| ワーク座標系 | 段取りの**ワーク原点オフセット**。**Setup > Origin**で設定します |
| 元になる材料 | **Stock**。前の段取りから引き継ぐことができます |
| 切削の工程 | 段取りのリストにある**operation** |
| カッター | 工具管理にある**tool**。制御装置の番号を持ちます |
| NCファイルを書き出すもの | **ポスト**（`.cps`）。機械の`.mch`の情報を使って実行されます |

CamCraftは、把握しているモデル、素材、治具、機械の情報に照らして、プログラムが安全であることを示せない場合、ポスト処理を拒否します。これは、慣れているものより厳しく感じられるかもしれません。[CamCraftが拒否する場合](@/guide/reference/refusals.md)を参照してください。

## 移行されないもの

既存の工具経路と NC プログラムはインポートされません。加工ステップは部品から CamCraft で再生成し、プログラムをもう一度ポスト出力します。送り、速度、すべての加工ステップのパラメータは入力し直します。その間、以前の段取りシートを画面の横に置いておいてください。機械とポストは、上で説明したとおりに作り直します。

## 最初の仕事のチェックリスト

1. アプリをインストールして確認します（[インストール](@/guide/getting-started/install.md)、[初回起動](@/guide/getting-started/first-run.md)）。
2. 工具一覧をインポートし、手元の工具表と照合します。
3. 部品をインポートし、寸法を一つ、その単位も含めて確認します。
4. 機械、ポスト、素材、ワーク原点オフセットを設定します（[段取り](@/guide/set-up/setups.md)）。
5. 加工ステップを追加して生成し、診断メッセージを読みます。
6. ポスト出力します（[ポスト出力](@/guide/check-and-post/posting.md)）。拒否は不具合ではなく、結果です。内容を読んでください（[拒否](@/guide/reference/refusals.md)）。
7. G コードを読みます。主軸を停止し、Z を上げた状態でドライランします。その後、材料を切削する前に、制御装置でシングルブロック運転をします。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
