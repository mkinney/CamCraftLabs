+++
title = "コマンドライン"
description = "ウィンドウなしでプロジェクトやスクリプトを処理するか、実行中のウィンドウに MCP 呼び出しを送ります。"
weight = 1
aliases = ["guide/cli/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

`camcraft-cli` は通常、ヘッドレスで動作します。UI はありませんが、コマンドとポストゲートはウィンドウと同じです。`--ui` を指定すると、代わりに既存のウィンドウを操作します。[インストール](@/guide/getting-started/install.md) の手順に従ってビルドしてください（デバッグビルドは `target/debug/camcraft-cli`、リリースビルドは `target/release/camcraft-cli` です）。以下のヘッドレス出力の例は、このリポジトリの 0.18.0 ビルドをリポジトリのルートから実行したもので、記載のある箇所では出力を省略しています。ログ行（タイムスタンプ付き）は、メッセージ部分だけに短縮しています。

<a id="open-a-file-in-the-window"></a>

## ウィンドウでファイルを開く

コマンドラインから一つのファイルを開くには、デスクトップ版の実行ファイル `camcraft-ui` を使います。これは新しいウィンドウを起動します。下で説明する、既存のウィンドウへの `--ui` 接続とは別のものです。

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

ウィンドウで開けるのは、`.stl`、`.obj`、`.step`、`.stp`、Solidcraft のネイティブ設計データである `.sc` と `.solidcraft`、およびプロジェクト（`.cc`、または旧形式の `.camproj` ファイル）です。モデルは通常のインポートコマンドで、プロジェクトは通常のオープンコマンドで処理されます。オプションの値は、ファイルパスとして扱われません。

複数のファイル、不明な拡張子、ファイルではないパスは拒否され、その名前がメッセージ（`open refused: ...`）に示されます。その場合も、ウィンドウは空のプロジェクトで起動します。この方法では、すでに実行中のウィンドウにファイルは転送されません。macOS では、バイナリにパスを渡す方法は使えます。`open -a` によるファイルイベントは、この起動引数の処理経路ではサポートされていません。

`camcraft-ui --read-only job.cc` は、プロジェクトを読み取り専用で開きます。同梱のサンプル、リリース済みのジョブ、共有フォルダー上の参照用コピーには、この方法を使ってください。変更を加えることはできます。Save は開いたファイルを上書きせず、Save As を開きます。別のパスを選んで自分用のコピーを書き出すと、そのまま編集を続けられます。Save As の保存先として、現在開いている元のファイルを選ぶと、拒否されます。別のファイルに保存するまで、タイトルバーには **(read-only)** と表示されます。モデルファイルは、インポートによって新しいプロジェクトが作られるため、通常どおりインポートされます。エージェントは、MCP ツール `open_project` に `read_only: true` を指定することで、同じ結果を得られます。

## 実行中のウィンドウを操作する

先にCamCraftを起動してください。`--ui`レーンは、同じ[MCPツール](@/guide/automate/mcp.md)をそのウィンドウに送ります。各呼び出しはウィンドウ自身のドキュメントと元に戻す履歴に対して実行されます。変更はそのウィンドウに表示され、**Ctrl+Z**で元に戻せます。別のヘッドレスドキュメントに切り替わって実行されることはありません。

次のコマンド形式を使います（実際の出力を記録したものではありません）：

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows`は、検出用ファイルから、プロセスID、バージョン、開いているプロジェクトのパスを一覧表示します。ウィンドウが異常終了すると、古いファイルが残ることがあります。ウィンドウが複数ある場合は、`--window`に続けてプロセスIDまたは開いているプロジェクトのパスを指定し、一つを選びます。`call`は、MCPツール名と、省略可能なJSONオブジェクトを受け取り、ツールの応答を出力します。`mcp`は、エージェントのstdio MCPセッションをウィンドウに橋渡しします。別のドキュメントは開始しません。`script`と`process`は`--ui`を受け付けません。

- 実行中のウィンドウがない場合（または古いリンクファイルや未確認のリンクファイルしかない場合）：終了コード3。何も実行されません。
- ウィンドウが複数あるのに選択していない場合、または引数が無効な場合：終了コード2。
- ツール呼び出しが拒否された場合：終了コード1。
- ウィンドウが別のコマンドでビジーの場合：終了コード4。リンクが一度に対応できるクライアントは一つです。実行中のコマンド（時間のかかる`generate`など）や、開いている`--ui mcp`セッションがリンクを保持している間、二つ目の`call`または`mcp`の接続はハンドシェイクを最大5秒待ち、ウィンドウのプロセスIDとプロジェクト（または`an unsaved document`）を添えて`is busy with another call (nothing ran)`を出力し、終了コード4で終了します。ウィンドウを再起動したりリンクファイルを削除したりせず、実行中の呼び出しが終わるのを待ってから再試行してください。
- 呼び出しが成功した場合：終了コード0。

検出には、現在のユーザーのローカルリンクフォルダを使います。このフォルダのファイルは共有しないでください。接続トークンが含まれています。`CAMCRAFT_UI_LINK_DIR`を指定すると、このフォルダを変更できます。`CAMCRAFT_UI_LINK=off`を指定して起動したウィンドウにはリンクがありません。

## ヘルプとバージョン

コマンド一覧を表示するには`camcraft-cli help`を使います。コマンドを実行せずにそのフラグを確認するには、コマンドに`--help`を付けます。`camcraft-cli --ui --help`は、実行中のウィンドウに接続するレーンを説明します。下の以前のヘッドレス実行の記録は0.18.0の使用法画面を示したもので、現在の完全なコマンド一覧ではありません。

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## プロジェクトの生成とポスト処理

`process`は、プロジェクト（`.cc`、または旧形式の`.camproj`）を読み込み、その工具経路を生成し、Postと同じチェックを実行して、`-o`を指定した場合はNCプログラムを書き出します。`-o`を指定した場合、`--post-option <key=value>`でポストスクリプトのオプションを一つ上書きできます。複数のオプションを指定するには、これを繰り返します。

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

`-o`を指定しない場合は、生成と検証だけを行い、何も書き出しません（この場合も終了コードは0です）。

ポストは`--cps`で選びます。組み込み名（大文字と小文字を区別します。下のエラーに一覧があります）、または`.cps`ファイルのパスを指定します。

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## シミュレーションジョブの書き出し

シミュレーションジョブは、一つの段取りのシミュレーションに必要なもの一式です。部品、素材、ワーク固定具、工具、および各加工ステップの計画された工具経路が含まれます。形式は`camcraft.sim-bundle.v1`ディレクトリです。

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup`は段取りを指定します。プロジェクトに段取りが複数ある場合は必須です。ディレクトリは新規か空でなければなりません。工具経路は生成済みで最新の状態でなければなりません。`sim-job`は生成を行いません。終了コード：0は書き出し完了、1は拒否、2は使用法の誤りです。

| ファイル | 内容 |
|---|---|
| `setup.json` | マニフェスト、ワーク原点オフセットの原点、および直方体または円柱の場合は解析形状の素材 |
| `tools.json` | 加工ステップの工具：種類、カッター、シャンクと工具ホルダ、およびドリルの先端角（挟み角）（`tip_angle_deg`） |
| `part.stl` | 段取りで保持される向きに回転させた部品 |
| `stock.stl` | 素材（軸に平行な直方体でも直立した円柱でもない場合） |
| `workholding/NN.stl` | 段取りの治具と機械のテーブル |
| `plan/NN.cl` | 各加工ステップのカッター中心の工具経路（プログラムの順序どおり） |

長さはすべて段取り座標系でのミリメートル値で、計画のZ高さも含みます。プログラム座標は、段取り座標からワーク原点オフセットの原点を引いた値です。

ジョブが事実を正しく表せない場合、`sim-job` は何も書き出さず、理由を示します。該当するのは、古いか存在しない工具経路、素材または部品がない、前の段取りで残った素材、エンドミル、ボールエンドミル、ラジアスエンドミル、先端の尖ったドリル以外の工具（スポットドリリング、底が平らなドリル、タップ、その他の穴加工工具は拒否されます）、旋盤、シート、ワイヤ、傾斜、回転軸の加工ステップ、ポストされるパターン、回転または反転されたワーク原点オフセットです。ジョブが示すのは形状と工具経路です。プログラムに干渉がないことを証明するものではありません。

<a id="run-a-script"></a>

## スクリプトの実行

`script`は、JavaScriptジョブ（`.js`または`.camscript`ファイル）を`cam`の動詞を使って実行します（型定義は`assets/scripts/cam.d.ts`、実行できる形の例は`assets/scripts/example-batch.js`にあります）。ワールドへの変更はすべて、ウィンドウと同じ、元に戻せるコマンドを通じて行われます。`cam.log`はログに書き込み、スクリプトの最後の動詞の応答はJSONとしてstdoutに出力されます。

モデルと工具管理ライブラリを読み込みます（`scratch/import.js`）：

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

（`cam.log` は各引数を別々の行に出力します。）`importTools` は、モードとして `"add"`、`"update"`、`"replace"` のいずれかを受け取り、省略可能な `holders`、省略可能な `format`（`"auto"`、`"camtools"`、`"pathpilot"`、`"hurco"` のいずれか）、省略可能な `units`（`"mm"` または `"inch"`）も受け取ります。`exportTools` も、省略可能な `format` と `units` を受け取ります（または、パスの拡張子から PathPilot の `.csv` と Hurco の `.TCM` を判別します）。Hurco の `.TCM` エクスポートは、工具ホルダにゲージ長の指定がない工具を拒否します（そのような工具は `.camtools` にエクスポートしてください）。ライブラリを置き換える前に、[工具と工具ライブラリ](@/guide/set-up/tools.md) をお読みください。このページでは、対応する形式、工具番号、読み込みが拒否される場合について説明しています。現在のライブラリを残す必要がある場合は、置き換える前にコピーを書き出してください。

プロジェクトを生成してポスト処理します（`scratch/job.js`）：

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

パスを指定しない`cam.save()`は、`cam.load`で開いたファイルに上書き保存します。読み込みまたは前回の保存の後にディスク上のそのファイルが変更されていた場合は、保存を拒否し、ファイル名を示します。たとえば、二つ目のCamCraftウィンドウ、`git pull`、または共有フォルダを使う同僚がファイルを書き換えた場合です。別のパスに保存するか、`cam.save(null, { overwrite: true })`でファイルを置き換えてください。

## 終了コード

| コード | 意味 | 確認した実行例 |
|---|---|---|
| 0 | 成立：実行が完了し、`process`の場合は検証にも合格 | 上記のすべての実行 |
| 1 | 拒否または失敗：ポストの拒否、ファイルがない、不明なポスト名、スクリプトエラー | 下記 |
| 2 | 使用法の誤り：コマンドがないか不明、引数の不足、読み取れないスクリプトファイル、またはウィンドウが複数あるのに`--window`を指定せずに`--ui`を使用 | 下記 |
| 3 | `--ui`のみ：応答する実行中のウィンドウがない（またはリンクファイルが古いか未確認）。何も実行されていない | 実行中のウィンドウに接続するレーン |
| 4 | `--ui`のみ：ウィンドウが別の呼び出しでビジー。何も実行されていない | 実行中のウィンドウに接続するレーン |

拒否は標準エラー出力（stderr）に出力され、拒否されたポストはファイルを書き出しません。プログラムゲートまたは警告がポストを拒否した場合は、標準出力（stdout）にも JSON が一行出力されます。内容は `reason`（stderr のテキスト）と `findings` です。各指摘には、`verify` ツールと同じく、`op`、`move`、`kind`、`message`、`blocks_post` があります。ゲートの問題には `gate_kind` もあります。ポストスクリプトのテキストの場合、`kind` は `null` です。以下に示すような、テキストだけの拒否では JSON は出力されません。

`-o` を指定すると、`process` の JSON の応答に `post_findings` が含まれます。これは書き出されたポストの警告で、何もブロックしません。ジョブスクリプトでは、`cam.post` がそれらを `findings` として返し、拒否された `cam.post` のエラーにも `findings` があります。

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

上の`script`の引数に関する行は、現在の文言を示しています。

シェルスクリプトでは、テキストではなく終了コードを判定してください：`camcraft-cli process job.cc -o out.nc || exit 1`。

## エージェントスキルのインストール

`camcraft-cli --skill <folder|claude|copilot> install`は、このコマンドラインの使い方を教えるAIエージェントスキルを書き出します。内容は、レーン、終了コード、例、ヘルプの全文です。`folder`は、`--dir`で指定したフォルダに`SKILL.md`を書き出します。`claude`は、現在のフォルダに、`--user`を指定した場合はホームフォルダに、`.claude/skills/camcraft-cli/SKILL.md`を書き出します。`copilot`は`.github/instructions/camcraft-cli.instructions.md`ファイルを書き出します。`--force`を指定すると、すでにあるスキルファイルを置き換えます。

指定したフォルダ、またはその下のどこかにシンボリックリンクがある場合、インストールは拒否されます。リンク切れのリンクやWindowsのジャンクションも含み、`--force`を指定しても拒否されます。診断メッセージには、そのリンクのパスが示されます。macOSの`/tmp`のように、指定したフォルダより上にあるシンボリックリンクは許可されます。通常のファイルは、これまでどおり`--force`で置き換えられます。

## ポスト出力したプログラムをcamcraft-simでチェックする

`camcraft-sim`は単独で動作するプログラムです。`camcraft-sim check`は、ウィンドウを使わずに、ポスト出力されたGコードファイルを読み戻し、素材、工具、機械ファイル、治具に照らして判定します。終了コードは、すべてのチェックが実行されて合格した場合は0（これには`--start`が必要です）、入力が不正な場合は1、チェックが不合格の場合は2（各指摘には該当するNC行が示されます）、判定されなかったチェックがある場合は3です。

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` と各 `--fixture` には、プログラムの最初のワーク原点オフセットの座標系で、直方体 `x0,y0,z0,x1,y1,z1` を mm 単位で指定します。`--tools` は、各工具番号に mm 単位の直径を割り当てます。省略可能な指定として `ball`、`probe`、`flute=<length>`、`shank=<diameter>x<length>`、`holder=<diameter>x<length>` があり、例は `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe` です。主軸のチェックでは、主軸が停止している状態（プログラムの開始、`M5`、または工具交換の後に、`M3` も `M4` もまだ指令されていない状態）で素材を切削する送り、円弧、固定サイクルの各移動が不合格になります。`--dialect haas` を指定した場合、回転数がゼロより大きい `G84` タッピングサイクルは主軸を自ら起動するため、その移動では主軸が回転し、サイクルの後で主軸は再び停止します（`S` ワードがないか `S0` の `G84`、および `G74` は、引き続き主軸停止中の切削と数えます）。`probe` はタッチプローブを示します。プローブは素材を除去しないため、その工具はこのチェックの対象外です。主軸停止中の移動で、素材グリッドに表れる切削はないものの、材料から素材セル約二つ分以内を通るものは、未判定として示されます。`--wcs G54=x,y,z` はワーク原点オフセットの機械座標位置を指定します。G54 から G59 までのオフセットごとに一つ指定します。どの `--wcs` でも指定されていないオフセットの機械座標位置を必要とするチェックは、未判定として示されます。指定する位置は、主軸がオフセットの原点にあるときの主軸端の位置です。チェックは、各工具の全長（刃部、シャンク、工具ホルダ）を加えます。`flute=` または `holder=` の指定がない工具は、機械モデル上で未判定として示され、その先端が上側の移動端を越えていない場合は Z 軸の移動端についても未判定として示されます。URDF モデルのない機械ファイルでは、G28、G30、G53 が Z を指定する各行が未判定として示されます。このファイルには Z スライドの移動端がないためです。`--cell <mm>` は素材グリッドのセルを設定します。指定しない場合、セルは最小の工具から決まります。`--passive-m 10,11`（または `M10,M11`）は、クランプやドアなど、軸を動かさない機械の M コードを指定します。指定した各コードはそのまま保持され、何も動かしません。リーダーがすでに認識するコード（M0 から M9、M30、M88、M89）と、M98 および M99 は拒否されます。

**直線の垂直切り込み。** `entry` チェックは、素材内へ真っすぐ下る各送り移動を読み取ります。工具の中心に切れ刃がない場合、または穴が刃長より深い場合は、NC 行を示して不合格になります。工具は、`--tools` で `center-cut` または `no-center-cut`、および `flute=` を付けて指定してください。例は `T1=10:flute=20:no-center-cut` です。`ball` の工具には指定語は不要です。これらを指定していない工具による垂直切り込みは、未判定として示されます。素材グリッドでは何もない空間と区別できない薄い底、縁、壁への垂直切り込みも、その工具では行えないものである場合は同様です。`--cell` を小さくすると、より細かく判定できます。割り出した A 軸での垂直切り込みや、割り出した A 軸で切削した後の垂直切り込みも判定されません。

真っすぐでない下向きの送り移動を読み取るのは、一つの場合だけです。水平から 30 度 より急で、工具に `no-center-cut` が指定されているか、どちらの指定語もない場合です。このような工具にとって、その移動はランプではなく、直線の垂直切り込みでもありません。移動が材料内に入るか、素材グリッドで区別できないほど材料に近い場合は、NC 行を示して未判定とされます。数度のランプと、G2 または G3 のヘリカルは読み取られません。チェックの PASS 行にもその旨が示されます。

このチェックには、Z 方向の送り移動の開始位置、つまり X、Y、Z がわかっている必要があります。`--start` がない場合は最初の移動の前、また `--wcs` の指定がないワーク原点オフセットで G28、G30、G53 の移動をした後は、三つのいずれもわかりません。G90 の状態で G0 または G1 の行が軸を指定すると、その軸は再びわかるようになります。三つすべてがわかれば、位置がわかります。それより前の Z 方向の送り移動は、NC 行を示して未判定とされます。`--wcs` と `--start` を指定するか、垂直切り込みの前に早送りで X、Y、Z を指定してください。材料に真っすぐ送り込むタッチプローブ（`probe`）も未判定として示されます。プローブには `center-cut` や `flute=` の指定語は不要です。

### シミュレーションジョブに照らしたチェック

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

`--job` を指定すると、素材、工具、治具、ワーク原点オフセットは一つの段取りのシミュレーションジョブから取得されるため、`--stock`、`--tools`、`--fixture` は拒否されます。`--job` には `.cc` または `.camproj` のプロジェクト自体も指定できます。プロジェクトに複数の段取りがある場合は `--setup` を併せて指定します。`camcraft-sim` と同じフォルダーにある `camcraft-cli` がジョブを一時フォルダーに書き出し、そのフォルダーは後で削除されます。

このチェックは、ジョブとは異なるワーク原点オフセットや、`G10`、`G52`、`G92` を使うプログラムを拒否します。ジョブが正確に示していないものは判定せず、その旨を示します。該当するのは、メッシュで指定した素材、完全な工具ホルダのない工具、治具がないジョブや治具一覧が完全でないジョブです（治具モデルのない機械テーブルは、そのような一覧にあたります）。メッシュが閉じていない治具は、そのバウンディングボックスとして判定されます。

ドリルは、固定サイクルの各ペックを通して、先端の円すい形状で切削されます。真上に上がる早送りはドリルをその円すい形状として読み取るため、穴からの退避は干渉なしとなります。その他の早送りはドリルの全径を先端まで及ぶものとして読み取るため、先端の尖った部分なら当たらない材料を報告することがあります。たとえば、ドリル加工済みの穴に早送りで再び下りる場合です。停止した主軸がドリル加工済みの穴に接するだけの場合は判定されません。`tools.json` に種類の指定がない工具は、エンドミル、ボールエンドミル、またはラジアスエンドミルとして判定され、注記にその工具名が示されます。

`entry` チェックはジョブに対しても実行されます。ジョブのドリルは中心で切削します。ほかの種類の工具についてはジョブがこれを示していないため、材料への直線の垂直切り込みは未判定として示されます。

合格しても、プログラムがジョブの計画した工具経路と一致すること、また部品を削り込まないことを示すものでは**ありません**。どちらも比較されません。

以前からあるCLFileのヘッドレス素材シミュレーションは、現在は`camcraft-sim cl`です。それぞれのオプションは、`camcraft-sim cl --help`と`camcraft-sim check --help`で表示できます。

**方言。** `--dialect`には`rs274`、`linuxcnc`、`fanuc`、`haas`、`tormach`、`grblhal`、`tinyg`、`carvera`のいずれかを指定します。または、`--post`でポストから方言を取得します。次のリーダー規則が追加されました：

- `G84` の `P` は、FANUC ダイアレクト（固定サイクルの P 単位のミリ秒）、Tormach ダイアレクト、LinuxCNC ダイアレクト（秒）では、タップ穴の底でのドウェルです。このドウェルは、他の固定サイクルのドウェルと同じく一連の穴にわたって保持され、タップの動作は変わりません。その他のダイアレクトでは、これまでどおり `G84` の `P` を行を示して拒否します。`linuxcnc` という名前は、以前は標準の `rs274` リーダーに対応していました。そのため、LinuxCNC ダイアレクトは `linuxcnc.cps` が出力するタップサイクルを読み取り、Tormach ダイアレクトは `tormach.cps` のタップ出力を読み戻します。
- `G97` は LinuxCNC、Tormach、FANUC の各ダイアレクトでは読み取られ（`S` の単位は rpm のままです）、その他のダイアレクトではコード名を示して拒否されます。`G92.1` は RS-274/NGC、LinuxCNC、Tormach、grblHAL、TinyG、Carvera の各ダイアレクトでは読み取られ、FANUC と Haas のダイアレクトでは拒否されます。リーダーは `G92.1` を、他のグループ 0 のワード、および主軸モードのワードが二つあるブロックに対してチェックします。`G96`、`G92`、`G92.2`、`G92.3` はコード名を示して拒否されます。Carvera では、リセットブロックの軸ワードは移動を起こさず、動作コードが明示されたリセットブロックは拒否されます。そのため、LinuxCNC ポストが書き出すプリアンブルは全体を読み戻せます。

**割り出し A 軸。** `--indexed-a +X`（逆向きの場合は `-X`）は、CamCraft の第4軸の加工ステップと同様に、機械がワーク原点オフセットの Y0 Z0 を貫通する X 軸回りの A 軸を持つことを指定します。ブロックに単独で指令された A ワード（G0、G1、または動作コードなし）は部品を回転させ、工具の点は移動させません。G91 では割り出し角度に加算されます。新しい割り出し角度から新しい区間が始まります。`--stock` は A0 での素材を指定します。A の割り出し角度が 0 以外で切削する移動は、部品の座標系で素材とホルダの規則について判定され（指摘には、たとえば「part frame, A90」と表示されます）、X、Y、Z のストロークについてはプログラムのワード値で判定されます。治具と機械モデルは、これらの移動に対しては判定されません。また、ワーク原点オフセットが素材のものと Y または Z で異なる割り出し区間は、素材チェックで未判定として示されます。A ワードと X、Y、Z、円弧ワード、工具交換、平面、単位、工具径補正のいずれかのワードが同じブロックにある場合、0 以外の割り出し角度で円弧または固定サイクルがある場合、あるいは B ワードや C ワードがある場合、そのブロックは行を示して拒否されます。

**URDF 機械モデル。** `--machine <file.mch>` は機械ファイルを読み込みます。そのファイルに `kinematics.default.urdf` が指定されている場合、機械モデルは URDF ファイルから構築されます。URDF ファイルは `.mch` ファイルのフォルダから、そのメッシュは URDF ファイルのフォルダから読み込まれます。ローダーは直方体、円柱、球、および STL または OBJ メッシュのリンクを受け付け、メートルを mm に、ラジアンを度に変換し、軸の文字に従ってモデルの姿勢を決めます。URDF ファイルまたはメッシュがない、読み取れない、または無効な場合は終了コード 1 で拒否し、生成モデルに切り替えることは決してありません。`urdf` のない `.mch` では、生成モデルがそのまま使われます。機械の構成部品の干渉チェックは URDF のボディで実行され、各移動をスイープとして判定し、指摘には最初の接触点が示されます。プログラムの制限は、引き続き機械ファイルの `travel` です。URDF のジョイントの可動端を超える移動は、機械的な制限として行を示して不合格となり、値が制限内に丸められることはありません。URDF の制限が機械ファイルと一致しない場合は、注記が出ます。

## エージェントサーバー

`camcraft-cli mcp` は、AI エージェント向けに stdio で Model Context Protocol サーバーを起動します。`--connect <host:port>` は、`--mcp-port` を指定して起動した実行中のウィンドウに中継します。これは上の例では扱っていません。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
