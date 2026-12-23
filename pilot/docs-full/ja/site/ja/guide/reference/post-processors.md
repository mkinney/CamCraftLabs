+++
title = "ポストプロセッサ API"
description = ".cps のマニフェスト、フック、レコード、ヘルパー、デバッグの手順。"
weight = 8
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

CamCraft のポストは、拡張子が `.cps` のプレーンな JavaScript ファイルです。エンジンはこれを一度だけ評価し、その後、入力レコードごとにそのフックを呼び出します。インポート、ファイルシステムの呼び出し、制御装置への接続はありません。このリファレンスは、**Load post (.cps)** で読み込んだポストを調べるときに使います。

このページでは CamCraft 独自の形式を説明します。出典は `assets/posts/AGENTS.md`、`docs/CNC-INTERMEDIATE.md`、`crates/post/src/post/` です。現在の動作はコードによって定義されます。

## マニフェスト

マニフェストの値は、フックより前のトップレベルで設定します。真偽値の機能フラグは `true` でなければなりません。ポストがその動作を実装してテストした後にのみ設定してください。宣言しても、制御装置側の対応が実装されるわけではありません。

| プロパティ | 値と目的 |
|---|---|
| `description` | 人が読めるポスト名。拒否メッセージでも使われます。 |
| `vendor` | 作成者または提供元を示すテキスト。新しいプロジェクトのポストでは `"Camcraft"` を使います。 |
| `legal` | 法的事項または出所を示すテキスト。 |
| `certificationLevel` | 互換性を説明するメタデータ。機械の安全性を保証するものではありません。 |
| `minimumRevision` | リビジョンを説明するメタデータ。エンジンの動作の意味を選択するものではありません。 |
| `extension` | アプリが生成するファイル名に使う出力の拡張子（`"nc"` など）。スタンドアロンの CLI は、明示的に指定された出力パスを使います。 |
| `setCodePage` | 既存のポストで使われる、互換性メタデータの代入。出力エンコーダは設定しません。 |
| `capabilities` | 数値マスク：フライス加工は 1、旋削は 2。アプリは、ポストがどの主軸を駆動するかの判断にこれを使います。 |
| `serves` | 機械の種類を示す文字列または配列：`mill`、`lathe`、`mill-turn`、`plasma`、`wire_edm`、`sinker_edm`、`waterjet`。組み込みのものにはレジストリ上の識別情報もあります。 |
| `programUnits` | 対応するプログラム単位。通常は `"mm inch"` または `"mm"` です。インチ出力の要求には `inch` が必要です。 |
| `endUnits` | 単位を指定するワード（`"G20 G21"` や `"G700 G710"` など）。`"note"` を指定すると、代わりに注記に対応します。EndUnits オプションには必須です。 |
| `coolantModes` | `Coolant` を読み取り、選択された機械のクーラントコードを書き出します。これがない場合、フラッド以外の要求は拒否されます。 |
| `afterModes` | `AfterOperation` を実装します。要求された停止や機械原点への移動、段取り替えの停止も含みます。 |
| `liveTooling` | 主軸の C 角度を使う、半径方向の回転工具による加工を実装します。 |
| `partInSpindle` | フライス盤で、部品を主軸に取り付けたセクションを書き出します。内容は、素材の `G43 H`、テーブルのステーションのワーク原点オフセット、`M3` または `M4` で、工具交換はなく、X は半径値です。 |
| `axisInversion` | エンジンの X/Y ミラーストリームを実装します。円弧と工具径補正の変更も含みます。ワーク座標系の反転にも必要です。 |
| `probeAxisInversion` | ミラーされた機械軸で、検証済みのプロービングを実装します。 |
| `threadHands` | `SpindleDirection` を読み取り、ねじの左右の向きに必要な主軸回転方向を書き出します。 |
| `workOffsetIndex` | `WorkOffset` を 1 始まりの番号として受け取ります。これがない場合、オフセット 1–6 は `G54`–`G59` として渡されます。 |
| `workOffsetMax` | 対応するオフセット番号の最大値。既定値は 6 です。有効な宣言値は 1 から 1000 までの整数です。 |
| `failOnWarning` | `true` の場合、エンジンまたはスクリプトが警告を報告すると、プログラム全体を拒否します。 |
| `continuousThreading` | 切粉分断のディップを、同期した一つのチェーンとして実装します。制御装置のマニュアルで、連続するブロック間の同期に対応していることが示されていなければなりません。 |
| `taperThreading` | `TaperThread` と、ねじの `Taper`（ねじに沿った長さあたりの直径変化）を読み取り、制御装置のテーパ指令ワードを使ってテーパねじを書き出します（Fanuc 旋盤ポストでは、`G32 X Z F` のパス、または `G76` の `R` ワード）。これがない場合、テーパねじは拒否されます。ストレートねじとしてポスト出力されることはありません。 |
| `rotariesBeforeTraverse` | `true` は、スクリプトが最初の X/Y 移動の前に、安全 Z で回転軸を各セクションの姿勢に回すことを示します。この場合、最初の移動のチェックは、加工ステップ自体の姿勢でワークを読み取ります。これがない場合、チェックは、前のプログラムが残し得るすべての姿勢を読み取ります。これを宣言するユーザー独自のスクリプトには、工具経路に注記が付きます。 |
| `uprightReturn` | `true` は、傾斜セクションの後に続く各セクションの開始時、最初の X/Y 移動の前に、スクリプトが安全な高さまで退避し、回転軸をゼロの角度に回すことを示します。これがない場合、回転軸がゼロ以外の角度のまま残るセクションの後で、角度の指定なしに始まるセクションがあると、エンジンはそのセクションを名前で示して拒否します。 |
| `uprightReturnModel` | `uprightReturn` が適用される機械モデル名。一つの機械モデルでのみ回転軸を書き出すスクリプト向けです（例：`"FluidNC 4-axis"`）。それ以外の機械では、エンジンはそのスクリプトを `uprightReturn` を宣言していないものとして読み取ります。これがない場合、宣言はすべての機械に適用されます。 |
| `traverseAtAxisTop` | `true` は、スクリプトが各セクションで次のように動くことを示します。工具軸をストロークの上端まで退避し、オペレーターが刃先高さと X/Y の工具経路を確認できるように停止し、その上端で最初の X/Y 移動を行い、その後、出発点の垂直線上でプログラムされた開始位置まで下降します。この場合、ポスト出力時の最初の移動のチェックは、クリアランス高さを素材の上面と、その垂直線上にある治具に対してのみ照合します。これがない場合、チェックはクリアランス高さを段取りの各治具に対して照合します。この宣言が有効になるのは同梱のポストだけです。ユーザー独自のスクリプトは、この宣言がないものとして読み取られます。Heidenhain Klartext ポストはこれを設定しています。 |
| `manualToolChange` | オペレーターが工具交換のたびに確認できるように、スクリプトが停止を書き出す手動工具交換モードの一覧（例：`["manual-retract-top"]`）。モードは機械の `tooling.tool_change` のもので、`manual` と `manual-retract-top` です。スクリプトの一覧にない手動モードが機械に指定されている場合、エンジンはフックを実行する前に、そのモード、ポスト、機械の名前を示して拒否します。モードを一覧に挙げたスクリプトでも、停止の手順を確認していない機械は、それぞれ拒否できます。退避と停止は機械パラメータに依存するためです。 |
| `trunnionInverseKinematics` | `true` は、スクリプトが RTCP のない AC テーブル・テーブル型機械（`controller.rtcp: false`）で、同時 5軸のセクションをポスト出力することを示します。エンジンは各ブロックを機械座標の `X Y Z A C`（B は 0）に解き、各送りブロックに、その逆時間送りを `InverseTimeFeed` として与えます（min^-1、G93 用。早送りと最初の位置決めブロックでは null）。`FeedRate` は mm/min のままです。エンジンは、円弧、固定サイクル、工具径補正、プロービング・ねじ切り・トーチ・ジェットの各レコード、不完全なトラニオン形状、指定された直線軸ストロークの外になる解の姿勢を、その名前を示して拒否します。これがない場合、スクリプトはストリームを変更されないまま受け取ります。 |
| `trunnionDatum` | `true` は、スクリプトが段取りのトラニオン取り付け情報（`PARAM TrunnionAPivot`、`TrunnionWcsOffset`、`TrunnionWorkDatum`、それぞれ mm 単位の `X Y Z`）を読み取り、セクションの各ブロックをそのワーク基準から書き出すことを示します。指定のない PARAM は既定値のままです。既定値は、機械ファイルの `A.pivot`、部品オフセットはゼロ、基準は C プラッタの中心です。これがない場合、この三つのいずれかを指定しているセクションを、エンジンは名前で示して拒否します。例外は、`trunnionInverseKinematics` パスがポスト出力する同時加工セクションです。 |
| `lineEnding` | `"lf"`（既定値）または `"crlf"`：プログラムの各行の行末です。エンジンはこれを `onClose` の後に読み取るため、`onOpen` で、宣言したオプションから設定できます。それ以外の値は、その値を名指しして拒否されます。 |
| `linearizeArcs` | `true` の場合、G2/G3 のない制御装置向けに、各円弧レコードを `onLinear` で直線の弦として書き出します。弦の矢高（サジッタ）は `chordTolerance`（mm、指定がなければ 0.01）です。エンジンはこの二つを `onOpen` の後に読み取ります。正の数でない `chordTolerance` は、その名前を示して拒否されます。 |
| `explains` | `"paren"` または `"semi"`。ポストは、そのブロックに `explain(...)` を付け加えなければなりません。 |
| `commentMax` | 説明コメントの最大長（区切り文字を含む）。既定値は 60 です。Explain がオンのときは、8 から 255 までの整数でなければなりません。 |
| `explainWords` | 方言ごとの意味（省略可能）：テキスト、意味を省くには `""`、値のワードを含めるには `{said: "...", takes: "S"}`。 |
| `explainTool` | T0101 のような旋盤の工具ワードには `"station-offset"` を指定します。それ以外の場合は、共通の工具解釈を使います。 |
| `declaredOptions` | ホストが表示し、CLI、MCP、スクリプトから受け付ける型付きオプション。下記を参照してください。 |
| `wireEdm` | ワイヤのセクションを、その EDM 加工条件を含めて実装します。 |
| `floatingTapping` | 明示的に要求された、フローティングタップホルダを使うタッピングを実装します。リジッドタッピングをフローティングタッピングに変えることはありません。 |
| `tapChipBreak` | 切粉分断タップ（`Q` がゼロより大きいタップサイクル）のペックを、主軸と送りの同期を保つサイクルで書き出すか、名前を示して拒否します。これがない場合、切粉分断タップは拒否されます。これを設定しているのは Fanuc ポストだけです。**Rigid tap M29 before G84** オプションがオンのとき、`M29 S` の後の `G84` に `Q` を指定します。 |
| `fineBoring` | 測定した横方向のシフト量を使うファインボーリングサイクルを実装します。 |
| `millSpindleReverse` | 左刃のフライス加工用工具に対する M04 を実装します。 |
| `leftHandTapping` | `TapHand left` を読み取り、左ねじのタッピングサイクル（Haas ポストでは M04 で G74）を書き出します。これがない場合、左タップは拒否されます。 |
| `wcsRotation` | 制御装置側のワーク座標系の回転を実装します。機械側でも、座標回転に対応していることが指定されていなければなりません。 |
| `toolChangeMacros` | 最初の工具交換と、異なる工具番号ごとの工具交換の前後に入れる、任意の `{before: "...", after: "..."}` の NC 文字列。同じ工具番号が繰り返された場合も、フックは呼び出されます。 |

`workOffsetName(n)` を定義すると、インデックス付きのオフセット `n` に対する制御器側の名称が UI に表示されます。これは表示用の補助関数であり、動作のフックではありません。部品を主軸に保持するセットアップでは、各セクションを、セットアップのワーク原点オフセットのスロットではなく、そのセクションの工具があるテーブルステーションのワーク原点オフセットでポスト出力します。回転したワーク原点オフセットを拒否するメッセージには、そのステーションワードが示されます。NC シミュレーションも、部品を主軸に保持するアクティブなセットアップに対して同じ扱いをします。ステーションワードを指定したプログラムは、ワード、テーブル上の工具、セットアップの名前をメッセージに示して拒否されます（呼び出し側が原点を指定しても、この拒否は解除されません）。また、使用中のどのステーションも指定していないワードは不一致として拒否され、メッセージにステーションワードが示されます。ポストはこのようなセクションを XZ 子午面上に配置し、`+X` 側のステーションはミラー反転します。シミュレーションの座標フレームでは、この反転を元に戻せません。ポスト出力される G コードは変わりません。部品を主軸に保持するセットアップで回転したワーク原点オフセットを使うと、理由を示して拒否されます。テーブルステーションのセクションは、テーブル上の工具から見た部品の位置であり、ワーク座標系の回転を持たないためです。NC シミュレーションも回転したワーク座標系を拒否します。対応するのは直角なワーク座標系（原点と軸の符号のみで、回転なし）だけだからです。

`serves` が宣言されていない場合、プラズマ加工や放電加工の作業は受け付けられません。その他の機械では、アプリはポストがフライス加工用と旋削用のどちらの方言を使うかも確認します。

`declaredOptions` の各エントリには、`type` と、それに対応する `default` があります。型は `boolean`、`integer`、`number`、`string`、`enum` です。省略可能なフィールドは `title`、`description`、`group`、`min`、`max` です。enum には空でない `choices` が必要で、文字列または `{id, title}` オブジェクトを指定します。例：`declaredOptions = { pauses: {type: "boolean", default: false} };`。ポストは解決後の値を `postOptions.pauses` として読み取ります。`Units`、`Threading`、`Smoothing`、`EndUnits`、`Explain`、`BetweenSetups` などのホストのオプション名は予約されています。

## フックの呼び出し順序と引数

初期化では、スクリプトを読み込み、オプションと対応する座標変換を検証してから、`machine`、`program`、`programTools`、`postOptions` を公開します。`onOpen()` は一度だけ呼び出されます。その後、レコードはストリームの順序で処理されます。この表はイベントを説明するもので、すべての行を呼び出す必要があるという意味ではありません。`onClose()` は最後のレコードの後に一度だけ実行されます。

| イベント | フックと引数 |
|---|---|
| プログラム開始 | `onOpen()` |
| `PARAM` | `onParameter(name, value)`。`SpindleSpeed` パラメータの場合は、続けて `onSpindleSpeed()` が引数なしで呼び出されます。 |
| `TOOL` | `onToolChange(number, name)`。工具交換マクロの内側で呼び出されます。 |
| セクションの境界 | `onSection()` と `onSectionEnd()`。ラベルは引数として渡されません。 |
| 動作 | まず `onCommand(name)` が `Rapid`、`Linear`、`Circular` のいずれかで呼び出され、次に `onRapid()`、`onLinear()`、`onCircular()` のいずれかが呼び出されます。垂直切り込みでは、`onPlunge()` が定義されていればそれを、なければ `onLinear()` を使います。 |
| サイクル | `onCommand("Drilling")`、続いて `onCycle()`、`onCyclePoint()`、ドウェルが正の値の場合は `onDwell(seconds)`、そして `onCycleEnd()`。 |
| 警告 | `onComment(text)`。フックが何も出力しない場合でも、警告は件数に数えられたままです。 |
| 工具径補正 | `onRadiusCompensation(side)`。side は `left`、`right`、`off` のいずれかです。 |
| ねじ切りサイクルの境界 | `onThreadCycle()` と `onThreadCycleEnd()`。明示的な動作パスはこの後も続くため、制御装置のネイティブサイクルを使うポストは、それらのパスを自分でフィルタする必要があります。 |
| 部品のハンドリング | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| 測定の要求 | `onProbe()`。これはプロービング動作とは別のものです。 |
| プロービングの動作と結果 | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| プラズマのヘッダーとトーチ | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| マーク | `onMark()`：`MARK<ms>` を指定した `PLASMA` ヘッダーの下で、直前の動作レコードが終了した点に一つのマークを打ちます。`properties.MarkDwell` は秒単位の時間です。`properties.MarkHead` は `torch` または `marker` です。`marker` の場合、`machine.markingHead` は `dx`、`dy`（mm）、`on`、`off` を与えます。機械ファイルにマーキングヘッドの指定がない場合は `null` になります。スクリプトに `onMark` がない場合、どのヘッダーにもドウェルの指定がない場合、またはトーチが点火している場合、エンジンは `MARK` を拒否します。 |
| プラズマの THC ロック | `onThcOff()` は、ロック区間の最初の動作の前に高さ制御のロックを開始します。`onThcOn()` は、最後の動作の後にロックを終了します。どちらのフックも引数を取りません。 |
| プラズマトーチのドウェル | `onTorchDwell(seconds)`：点火したトーチが、直前の動作レコードが終了した点で `seconds` 秒間（0.001～60）静止します。これは、鋭い角でのコーナールールによるドウェルです。スクリプトに `onTorchDwell` がない場合、または点火しているトーチがない場合、エンジンは `DWELL` を拒否します。 |
| プラズマの名前付き信号 | `onSignalOn()` は、対象区間の最初の動作の前に信号を開始します。`onSignalOff()` は、最後の動作の後に信号を終了します。どちらのフックも引数を取りません。名前は `properties.Signal` に入ります。 |
| ウォータージェットの噴流 | `onJetOn()` と `onJetOff()`：セクションの `WATERJET` ヘッダーの下で、噴流は次の動作レコードの前に開き、直前の動作レコードの後に閉じます。 |
| プログラム終了 | `onClose()` |

その動作やサイクルがフィルタされるのは、`onCommand` がリテラルの `false` を返した場合だけです。エンジンはフィルタされたレコードを数え、トレースに表示します。フィルタされた移動では、エンジンの位置は移動しません。次のレコードは、プログラムに最後に書き出された点から始まります。フィルタされたサイクルでも、次のチェーンは穴の位置（X、Y、R）から始まります。フィルタされたレコードがあるプログラムは不完全です。アプリはそのプログラムを拒否し、ファイルを書き出しません。拒否メッセージには、件数とポストの各 `message()` が示されます。`post` ツールも、`--allow-swallowed` を指定しない限り拒否します。プロービングやトーチのイベントを含むライフサイクルフックは、`onCommand` を経由しません。ほとんどのフックは省略できますが、工具径補正、保護付きプロービング、トーチ制御のレコードがあるのに対応するフックがない場合、エンジンは拒否します。THC ロックと名前付き信号には、対になる両方のフックと、点火したトーチが必要です。その他の未対応の動作では、原因を明確に示して `message()` を呼び出さなければなりません。

## 入力レコード

`.cnc` ストリームは `; HSMW-CNC v1` で始まります。このヘッダーがない場合、パーサーは旧 `.cl` 形式として受け付けます。形状データは整数のマイクロメートル、送りは mm/min を 1000 倍した値、回転軸ワードはミリ度を使います。フックはミリメートル、mm/min、度、秒の単位で値を受け取ります。パーサーは、トレース用のレコードインデックスを割り当てる前に、旧形式のサイクルマーカーをプログラムの順序に正規化します。

| レコード | 内容 |
|---|---|
| `PARAM name value` | 名前付きの値。文字列には空白を含めることができます。書き出し側では、実数値は小数点以下六桁です。 |
| `WARN text` | 検証の警告。件数に数えられ、`onComment` に渡されます。 |
| `TOOL number name` | 1 始まりのライブラリの工具番号と、その名称。 |
| `SECTION label` / `ENDSECTION` | 加工ステップの境界。 |
| `Rapid X i Y i Z i` | アブソリュート指令の早送り終点。 |
| `Feed X i Y i Z i F i` | アブソリュート指令の送り終点と送り。 |
| `Plunge X i Y i Z i F i` | アブソリュート指令の垂直切り込み終点と送り。 |
| `Arc CW` または `Arc CCW`。その後に XYZ/F と二つの中心ワードが続きます | `I J` は XY、`I K` は XZ、`J K` は YZ を選択します。プロパティ名は `IJKIncrement` ですが、中心はアブソリュート指令です。 |
| 動作の接尾部 `A i B i C i` | 指令された工具の角度。これは刃先先端の位置を示すもので、ピボット補正を意味するものではありません。 |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | 固定サイクル。R は退避高さ、ENTRY はアプローチ高さ、Q はペック、P はミリ秒単位のドウェル、AT はチェーンのアンカーです。 |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | 次の移動で工具径補正を開始またはキャンセルします。WEAR がない場合、後に続く工具経路は部品の輪郭です。WEAR がある場合は、工具中心の工具経路です。 |
| `THREAD …` / `THREAD END` | 明示的なパスを囲む、制御装置のネイティブねじ切りサイクルの記述。必須ワードは下に示します。 |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | 部品のハンドリング。受け渡しステーションは 1 始まりです。 |
| `PROBE i` | 測定公差の要求。 |
| `GUARD x y z F feed` | 接触すると停止する、保護付きのプローブ位置決め。 |
| `TOUCH x y z EXPECT x y z F feed M index` | プローブの目標点、予想されるトリップ点、送り、測定インデックス。測定しない場合は `-` を使います。 |
| `RETREAT dx dy dz EXPECT x y z F feed` | プローブのトリップ点からのインクリメンタルな戻り量、予想される終点、送り。 |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | プローブの結果：オフセット n（0–5）を設定するか、確認のみを行います。測定した軸の数だけ AXIS グループを繰り返します。 |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | セクションのカーフ幅、高さ、遅延、工具径補正、送りモード。指定されていない高さと遅延は、制御器の自動機能に任されます。 |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`、必要に応じて `PARENTid SMALLfactor` | 輪郭を開始します。SMALL は送りの係数を 1000 倍した値です。 |
| `TORCH OFF Cid` | 同じ輪郭を終了します。点火中の早送りは許可されません。 |
| `MARK` | 直前の動作レコードの終点に打つ一つのマーク（センターポンチ）。 |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | プラズマトーチの高さロックと名前付き信号。 |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | ウォータージェットセクションのヘッダー。その `SECTION` の前に置きます。 |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | 一つの輪郭について噴流を開くか閉じます。 |
| `START X i Y i Z i` / `END` | 旧形式の位置マーカー。フックを呼び出さずに読み取られます。 |

サイクルの種類は `SPOT`、`DRILL`、`PECK`、`DEEP`、`TAP`、`FLOATINGTAP`、`BORE`、`BACKBORE`、`REAM`、`FINEBORE` です。パーサーは、`X1000`、`X 1000`、`X:1000`、`X=1000` のように、キー文字と値を連結した形式も区切った形式も受け付けます。ねじ切りのレコードには `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND` が必要です。省略可能なフラグは `ALT 1`、`REP 1`、`DIP 1`、`AIR 1`（サイクルの早送りでの切込みが空中で行われる）です。LEAD（ねじリード）はミリメートル単位の小数値、ANGLE は度です。その他の形状ワードはマイクロメートル単位です。HAND は `right` または `left` です。

## フックで使用できるプロパティ

`properties`（`W` も同じ）には、累積されたパラメータと現在のレコードの値が入ります。省略可能な値は、使用する前に有無を確認してください。指定のない回転軸ワードは、ゼロではなく、存在しません。ワーク原点オフセット基準で出力するには、アブソリュート指令の位置から `OriginX/Y/Z` を引きます。インクリメンタル値から原点を引いてはいけません。エンジンは、宣言されたワーク座標系と機械軸の変換を、フックの前に適用します。

| プロパティ | 意味 |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | レコード前の点と、レコードの終点（mm）。サイクルの XYZ は、中心の XY と底の Z です。 |
| `A`, `B`, `C` | 省略可能な指令角度（度）。 |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | アブソリュート指令の中心オブジェクト `{I,J}`、`{I,K}`、`{J,K}`。平面は `XY`、`XZ`、`YZ`。方向は `CW` または `CCW`。 |
| `FeedRate` | 送り（mm/min）。 |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | 工具の識別情報と形状。コーナーR は、正の値の場合にのみ含まれます。 |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM。省略可能な `reverse` の主軸要求。省略可能な `radial` の回転工具加工。 |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | オフセットのインデックスまたは旧形式の G ワードと、セットアップの原点（mm）。 |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | 素材の境界と、旋削時のスイープ半径（mm）。 |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | 反転した X/Y の文字。ワーク座標系のヨー角（度）。回転モードは `bake` または `control`。 |
| `Coolant`; `AfterOperation`; `SetupChange` | クーラント要求、セクション終了時の動作、セットアップ変更時の次のセットアップ名。クーラントの指定がない場合はフラッド、動作の指定がない場合は続行を意味します。 |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | セクションの高さ（mm）。 |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | 識別情報とコメント。旋削工具の向き 1–9 は、該当する旋削セクションの刃先の制御点も定義します。 |
| `command` | 動作またはライフサイクルイベントの名前。 |
| `Advance`; `From`, `To`; `Tolerance` | ロード時の送り出し量（mm）、受け渡しステーション、測定公差（mm）。 |
| `Compensation`, `CompensationRadius`, `CompensationType` | 側、半径（mm）、および `control` または `wear`。 |
| `CycleType`, `TappingMode` | サイクルの意図。FLOATINGTAP は `floating` を持つ `TAP` になり、TAP（タップ）は `rigid` を使います。 |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | サイクルの退避高さとアプローチ高さ、ペック（mm）、ドウェル（秒）、送り。旧形式のサイクルの送りは null の場合があります。 |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | 展開されたチェーンの送りと最も低い Z、ファインボーリングの横方向シフト量。取得できない場合は null になることがあります。 |
| `LinearMovementIncludeOpts` | 垂直切り込みの場合は `{L:[1]}`。 |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | ねじ切りサイクルの終点と寸法。角度は度、長さは mm です。 |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | ねじ切りサイクルのブール値。先行する PARAM で ChipBreakDips を指定することもできます。 |
| `SetWorkOffset` | プローブ結果の設定先：**0 始まり**で、G54–G59 は 0–5 です。-1 の場合は何も設定しません。これは WorkOffset とは異なります。 |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | プローブ接触の公称トリップ点（mm）、プロービング送り（mm/min）、測定インデックス（なしの場合は -1）。プローブのガードも Feed を使います。 |
| `DeltaX`, `DeltaY`, `DeltaZ` | プローブ退避時のインクリメンタルな戻り量（mm）。その EXPECT 点でエンジンの位置が更新されます。 |
| `Axes` | プローブ結果の `{Axis, Expected, Measures}` の配列：軸の文字、期待座標（mm）、測定インデックス。 |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | カーフ（mm）、`control`/`computer`、任意指定の高さ（mm）と遅延時間（秒）、`auto`/`stated`、反転方向。ENDSECTION でクリアされます。 |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | トーチの輪郭 ID、`outer`/`inner`/`open`、任意指定の親と送り係数。 |
| `EdmCondition`, `WireSide` | ワイヤの加工条件 ID と `die`/`punch` の注記。ワイヤの移動は、ワイヤ中心の工具経路を表します。 |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | 形彫り放電の加工条件、ピックアップ（mm）、揺動の種類と半径。現在の形彫り放電ポストは揺動を拒否します。 |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | テーパの角度（度）、上ガイドのオフセット（mm）、または 4-axis の組み合わせの説明。 |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | 角度ワードによるテーパ：`angle`、`mitre`/`cone`、プログラムされた平面の Z、符号付き角度。該当する場合、これらは U/V の代わりになります。 |

## グローバル変数とプレリュードのヘルパー

`currentPosition` は、現在のモーションレコードより前の `{X,Y,Z}` の位置です。`program` には `{number, numbered, comment}` が入ります。`programNumber` は同じ番号です。番号の既定値は 1、コメントの既定値は空です。`programTools` は、ヘッダー用の `{number, name, diameter, kind}` の配列です。`postOptions` には、ホスト側の選択と、宣言されたオプションの解決後の値が入ります。プログラムの単位には `postOptions.Units`（既定は `mm`）を使ってください。インチで出力する場合は、長さと送りを 25.4 で割り、移動の前に単位モードを出力してください。`machine.units` は、機械ファイル自体の単位を表します。

`machine` は、名前／型式、`rapidRate`、`feedRateMax`、`spindleMax`、`coolants`、`rotaries`、`rtcp`、`units`、`spindleRanges`、`rigidTapping`、`rigidTappingStated`、`safeRetractZ` を提供します。該当する場合は、機械の種類と EDM の情報も含まれます。退避高さが不明な場合は null です。機械の Z0 が安全だと決して仮定しないでください。RTCP 出力には、機械が形状面で対応している必要があります。

| ヘルパー | 動作 |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | 保留中の行に追加します。writeWord は null、undefined、空文字列を無視します。 |
| `writeln(s)` | 追加してから、保留中の空でない行をフラッシュします。 |
| `writeBlock(...parts)` | 保留中の行をフラッシュし、空でない要素を空白で連結して、ブロックを出力します。 |
| `writeAddress(letter, value, dp)` | 文字と書式化した数値を追加します。null/undefined の値は無視します。空白は追加しません。 |
| `writeComment(s)` | 丸かっこを出力します。内部に含まれる丸かっこと制御文字は空白に置き換えます。 |
| `writeBlankLine()`; `linesWritten()` | 空行を出力します。フラッシュして、出力行数を返します。 |
| `getProperty(k)`; `setProperty(k,v)` | 現在のプロパティオブジェクトを読み取るか、変更します。 |
| `message(s)` | 警告を追加します。NC テキストは出力せず、アプリの書き込みを阻止します。 |
| `formatUnit(v,dp)`; `formatMotion(v)` | 固定小数点表記で、末尾のゼロを削除します。既定は小数点以下 3 桁です。無効な数値は `"0"` になるため、先に検証してください。これらは単位を変換しません。 |
| `formatFeed(v)` | 正の有限な送りを整数に丸めます。無効な値や正でない値は `"0"` になります。 |
| `setLanguageVersion(v)` | 受け付けますが、無視します。 |
| `explain(...words)` | 説明コメントを返します。Explain がオフの場合は空のテキストを返します。配列一つを渡すこともできます。ポストはこれを追加する必要があります。 |
| `rotaryRate(letter)` | 機械の回転軸の送り制限（度/min）。指定がなければ早送り制限を使います。どちらも未指定の場合は 0 です。 |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | 直線長さ（mm）と `[degrees, degrees/min]` の組から、送りに上限をかけます。モードは `composite` または `path` です。 |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | ポスト出力される形状に対して `{feed,capped}` または `{refuse:text}` を返します。prev は直前の角度を保持し、step と原点は出力の丸めを表します。 |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | 丸めた送り（mm/min）を読み戻します。上限をかけた F ワードを安全側に丸めて生成し、使用可能な最小値を下回る場合は空のテキストを返します。 |

出力バッファ `OUT`、保留中の `LINE`、警告配列 `MESSAGES` はエンジンが所有します。これらのバッファを直接変更せず、ヘルパーを使ってください。既定の `onComment` はテキストをそのまま出力します。既定の部品フックはコメントを出力し、既定の `onProbe` は公差をコメントとして出力します。これらの既定動作は、フィーダー、ステーション搬送、測定プロトコルを実装するものではありません。

時刻や乱数に依存しないでください。同じ入力からは同じ出力が得られなければなりません。フックには、ループ、再帰、スタック、出力の上限があります。上限超過による失敗はエラーであり、不完全なプログラムを公開してよいということではありません。

## 拒否：原因と対処

アプリは、ポストを実行する前にドキュメントをチェックします。また、エンジンの警告はどれであっても拒否します。拒否した場合、既存の出力ファイルは変更されません。単体ツールでは警告の扱いが異なります。これについては後で説明します。メッセージには、この表の文言の前に、加工ステップ、段取り、機械、またはポストの名前が付くことがあります。それらの名前を読んで、該当する設定を特定してください。

| メッセージの文言、または識別できる語句 | 原因と対処 |
|---|---|
| `no operations to post` / `every operation is suppressed` | 加工ステップを作成するか、プログラムに含めてください。 |
| `fix the tool before posting` | 工具がないか、適していません。生成する前に有効な工具を選択してください。 |
| `no toolpath yet - generate it first` | 名前が示されている加工ステップを生成してください。 |
| `inputs moved since generation - regenerate before posting` | 入力が変更されています。加工ステップを再生成して検証してください。 |
| `post blocked -` の後に検証の問題が続く | 名前が示されている切り込み過ぎ、干渉、制限、ワーク固定、レビュー、または段取りの問題を修正してください。[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照してください。 |
| 機械の種類とポストの不一致、`serves` | 実際の機械の種類に対応するポストを選択してください。カスタムポストは、対応する種類を明記する必要があります。 |
| プログラム単位 / `programUnits` | 対応しているプログラム単位を選択するか、その単位でテスト済みのポストを選択してください。 |
| `EndUnits` / `endUnits` | 指定した終了時の単位変更を解除するか、それを実装しているポストを使ってください。 |
| `Explain G-code is on` | Explain を無効にするか、対応しているコメント形式を実装してください。無効な commentMax または説明テーブルは修正してください。 |
| `does not declare coolantModes` | Flood を使うか、指定したクーラントを読み取るポストを使ってください。機械のクーラントコードがない場合も、修正が必要です。 |
| `does not declare afterModes` | Continue を使うか、適切な段取り間（Between setups）モードを選択するか、必要な停止／機械原点復帰を出力するポストを使ってください。 |
| `does not declare liveTooling`、`threadHands`、`continuousThreading`、`taperThreading`、または `millSpindleReverse` | ポストは、要求された主軸／ねじの動作を表現できません。テスト済みの対応ポストを選択してください。フラグを追加するだけにしないでください。 |
| `floatingTapping is not declared` / ファインボーリングのシフトまたは機能 | そのサイクルを実装しているポストを使ってください。仕上げ中ぐりでは、生成された横方向のシフトを確認してください。Fanuc ポストが `Q` 付きの `G76` を出力するのは、機械ファイルに `spindle.orientation: true` と `spindle.fine_bore_shift`（`+X`、`-X`、`+Y`、`-Y` のいずれかで、制御装置のパラメータ No. 5101 の設定に従う）が指定されていて、かつ加工ステップのシフトがその方向に沿っている場合だけです。 |
| `does not declare tapChipBreak` | Fanuc ポストの **Rigid tap M29 before G84** オプションをオンにして使うか、通常のタップサイクルを選択してください。フラグを追加するだけにしないでください。タップが抜ける間、制御装置は主軸と送りの同期を保たなければなりません。 |
| `work offset … is not a work offset number` | オフセットには 1 から 1000 までの整数を設定してください。ただし、ポストの制限に従います。 |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | 制御装置／ポストが対応しているオフセットを選択するか、対応するポストを使ってください。 |
| `axisInversion` / `probeAxisInversion` / 反転軸による拒否 | 実際の軸構成でテスト済みのポストを使ってください。機械の軸定義が対応していないものである場合は、その軸定義を修正してください。 |
| `WcsRotation Control` / `wcsRotation` | Bake into XY を使うか、対応している制御器とポストを使ってください。制御装置による回転は、反転軸と併用できません。 |
| `on a rotated work offset is not supported` | 名前が示されているプロービング、EDM、ねじ切り、回転工具、回転軸、または XY 以外の円弧の動作には、回転していない段取りを使ってください。 |
| `does not define onRadiusCompensation` | コンピュータ側の工具径補正を使うか、制御装置の工具径補正フックと安全なリードイン／リードアウトを実装してください。 |
| `does not define onProbeMove`、`onProbeRetreat`、`onProbeGuard`、または `onProbeResult` | 必要な保護付きプロービングプロトコルを備えたポストを使ってください。通常の送りは、安全な代わりにはなりません。 |
| `wireEdm` / `does not serve a sinker EDM` | 正しい EDM ポストを選択し、機械の加工条件／コードのデータを指定してください。 |
| トーチ／ヘッダー／輪郭の警告 | ストリームを修正してください。ヘッダーは一つだけにし、ON/OFF の ID を対応させ、点火中は早送りをせず、セクションまたはプログラムの終わりでトーチが点火したままにならないようにしてください。トーチのフックは両方とも実装してください。 |
| `post blocked - … warning(s)` | ストリームの WARN やスクリプトの message 呼び出しを含め、すべての警告を確認してください。原因を修正して、もう一度ポスト出力してください。 |
| `post engine:` / スクリプトエラー / 解析エラー | 名前が示されているソース行、入力レコード、オプション、または機械データを修正してください。 |
| `post output line limit exceeded` / ループまたは再帰の上限 | 際限のない展開や再帰を取り除いてください。不完全な出力は使わないでください。 |

ポストは、制御器固有の制限を理由に拒否することもあります。主軸回転数、安全な退避、クリアランス、固定サイクルの送り、タップ加工への対応、または EDM の加工条件がその例です。示された情報を使って、機械または加工ステップを修正してください。制御器の動作が未確認のままであれば、拒否はそのままにしてください。

## ポストを単体で実行する

ソースをチェックアウトした環境で、単体ツールだけをビルドします。

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

インストール版では、`post`（Windows では `post.exe`）を直接呼び出せます。機械の情報を与えるには `--machine path/to/machine.mch` を追加します。宣言されたオプションには、繰り返し指定できる `--option key=value` を追加します。ツールは、キー、型、範囲を検証します。`--units` が受け付けるのは `mm` または `inch` だけです。`--program <n>` は O ワードのプログラム番号（1 から 99999）を設定し、`--comment <text>` は O ワードの行に付けるプログラムコメントを設定します。たとえば、`--option airTest=true` を指定すると Haas のエアカット確認用プログラムになります。位置で指定する三つのパスは、常にスクリプト、入力ストリーム、出力プログラムの順です。

`example.nc`、警告の一覧、`trace.txt` を確認してください。トレースのブロックには、入力レコードと、それによって生成された行が示されます。フィルタされたレコードには `(no output)` と表示されます。ヘッダーと終了のブロックにはレコードインデックスがありません。JavaScript の診断は、`user.cps` 内の位置を 1 始まりのソース位置で示します。

**このツールは、ドキュメントの検証ゲートを実行しません。** エンジンが警告を出しても、出力を書き込み、成功を返します。例外が一つあります。`onCommand` がレコードをフィルタした場合、ツールはプログラムを書き込まず、失敗を返します。`--allow-swallowed` を指定すると、不完全なプログラムが書き込まれます。この場合でも、除外された移動があると位置は最後に書き込まれた点にとどまったままで、除外されたサイクルがあってもやはり穴の位置から始まります。警告は stderr に出力され、`--log` を指定した場合はその出力先に出力されます。これは上記の失敗時も同じで、トレースも書き込まれます。ログは警告がある場合にだけ書き込まれるため、古いログが残っていることがあります。実行するたびに新しいパスを使ってください。解析、スクリプト、オプション、ファイルのエラーは失敗を返します。ツールは、プログラム、ログ、トレースを出力先と同じ場所の一時ファイルに書き込んでから、名前を変更して出力先を置き換えます。書き込みに失敗した場合は、エラーにファイル名が示され、そのパスにすでにあったプログラムはそのまま残ります。書きかけのプログラムがその名前で残ることはありません。このデバッグ用の出力を、検証済みプログラムとして機械に送らないでください。

## 小さな完全な例

このポストが生成するのはテキストのトレースであり、実行可能な G コードではありません。対応していないレコードが目に見えるように、ほかの種類の移動は意図的に拒否します。これを `example.cps` として保存してください。

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

次の内容を `example.cnc` として保存し、上記のコマンドを実行してください。

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

出力は、次の四つの行と完全に一致し、各行は改行で終わります。

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
