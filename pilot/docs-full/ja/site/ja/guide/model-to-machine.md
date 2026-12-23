+++
title = "モデルから機械まで"
description = "部品が 3D モデルから動く機械に至るまでの流れ（CAD、CAM、ポスト、制御装置、機械）と、機械ファイル（.mch）とポスト（.cps）の位置づけを説明します。"
weight = 0
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

このページでは、新しいユーザーが最初に抱く疑問に答えます。ポストとは何か。機械ファイルとはどう違うのか。自分の制御装置にはどのポストが合うのか。CAD プログラムからどのファイルを持ってくるのか。3D プリントはどこに当てはまるのか。各節には、詳しく説明したページへのリンクがあります。

<a id="the-five-steps"></a>

## 五つのステップ

部品は五つのステップを順に経ます。各ステップは、次のステップに一つのものを渡します。

| ステップ | 何をするか | 例 | 次に渡すもの |
|---|---|---|---|
| 1. **CAD** | 形状を描きます。工具や機械については何も知りません。 | SolidCraft、Fusion、SolidWorks、Onshape、FreeCAD | STEP、`.sc`、DXF（2D） |
| 2. **CAM** | 素材、ワーク固定、工具、加工ステップを設定します。工具経路を生成し、切り込み過ぎと干渉がないかを確認します。 | CamCraft | CL データ（プロジェクト内）。`.cc` として保存 |
| 3. **Post** | 中立な工具経路を、特定の制御装置の G コード方言に変換します: ワード、数値形式、ヘッダー、工具交換、クーラント。 | CamCraft に付属する `.cps` ポスト | G コード（`.nc` やその他の拡張子） |
| 4. **制御装置** | G コードを一行ずつ読み、モーターを駆動します。各メーカーは独自の方言を使い、理解できないものは拒否します。 | PathPilot、Mach3 と Mach4、LinuxCNC、grblHAL、Fanuc、Haas、Heidenhain、Siemens、Sodick | 実行中のプログラムと、オペレーターが設定したオフセット |
| 5. **Machine** | 軸、主軸またはワイヤ、工具交換装置、回転テーブル。その大きさと制限によって、できることが決まります。 | Tormach、Sienci AltMill、Haas | 切粉（または火花） |

CamCraft はステップ 2 と 3 を担当します。CAD プログラムはステップ 1 を担当します。ステップ 4 と 5 は工場側の領分です。制御装置は機械に付属しています。

ポストは翻訳機にすぎません。工具経路が間違っていれば、ポストは間違ったコードを忠実に書き出します。そのため、CamCraft はポストする前にプログラムをチェックします。[ポスト処理](@/guide/check-and-post/posting.md)と[ポストと機械のくせ](@/guide/fundamentals/post-and-machine.md)を参照してください。

## 対話式: 機械側での近道

**対話式プログラミング**では、ステップ 1 から 3 を省きます。オペレーターは制御装置で簡単な作業（ブロックの面削り、長方形のポケット加工、ボルト穴円のドリル加工、ねじ切り）のフォームに入力し、制御装置が G コードを自分で書きます。CAD モデルも、CAM も、ポストもありません。

- **向いている用途:** すぐに済ませたい一点ものや単純な形状。機械の前で素早くでき、コンピューターは不要です。
- **次の場合は CAD と CAM を使います:** 本格的な 3D 形状、多数の加工ステップ、繰り返し製作する部品、そして切削する前にシミュレーションして切り込み過ぎを確認したいものすべて。

対話式の制御装置の例には、PathPilot の対話式機能（Tormach）、Hurco WinMax、Mazak Mazatrol、Haas VPS、Sodick のワイヤ加工機の制御装置の対話式機能があります。多くの工場は両方を使っています。短時間で済む作業には対話式、それ以外には CAM です。CamCraft は対話式の制御装置に取って代わるものではありません。

## CNC 機械の種類

五つのステップは、どの種類の機械でも同じです。変わるのは機械が材料を除去する方法であり、それによって必要な加工ステップ、機械ファイル、ポストも変わります。[機械の種類](@/guide/check-and-post/machines.md)に、各種類でできることをまとめています。

| 種類 | 材料の除去方法 | 機械の例 | CamCraft での対応 |
|---|---|---|---|
| フライス盤（3軸） | 回転するカッター。部品は固定 | Tormach 770MX と 1100MX、Haas VF-2、Makera Carvera、LinuxCNC のフライス盤 | 対応 |
| 第4軸または第5軸を備えたフライス盤 | カッターと、回転テーブルまたは傾斜ヘッド | microARC 4 を備えた Tormach | 対応: 3+1、4軸、5軸（[多軸加工](@/guide/multi-axis/_index.md)を参照） |
| ルーター | 大きな平らなテーブル上の高速主軸 | Sienci AltMill、Tormach 24R | 対応 |
| 旋盤 | 固定した工具。部品が回転 | Tormach 8L、15L、15LX | 対応: 旋削（[旋削](@/guide/operations/operations-turning.md)を参照） |
| プラズマ | 板金を貫通する電気アーク | Tormach 1300PL | 対応（[プラズマ](@/guide/operations/operations-plasma.md)を参照） |
| ウォータージェット | 高圧の水と研磨材の噴流 | ご自身で作成するウォータージェット機械ファイル | Waterjet Profile（ウォータージェット輪郭）加工ステップと `waterjet-iso.cps` ポスト。ウォータージェットの機械ファイルは付属していません。[ウォータージェット](@/guide/operations/operations-waterjet.md)を参照してください。 |
| ワイヤ放電加工 | 細いワイヤからの火花。部品は水中 | Sodick ALC400G、Sodick AQ600L（LN2W）、Agie Classic Cut 2S | 対応: Wire Contour（ワイヤ輪郭加工）。ワイヤ用のポストは[ポスト処理](@/guide/check-and-post/posting.md#post-processors)に一覧があります。[放電加工](@/guide/operations/operations-edm.md)を参照してください。 |
| 型彫り放電加工 | 成形した電極からの火花 | ISO 形式のワードを使う任意の型彫り放電加工機 | 汎用の `sinker-edm.mch` テンプレートと `sinker-iso.cps` ポスト。放電加工のコードはご自身で入力します。 |

## 3D プリントは別の道筋

部品を切削するのではなく**プリント**する場合、流れは **CAD、次に STL（または 3MF）、次にスライサー、次にプリンター**です。スライサーはモデルを層に切り分け、プリンター用の G コードを書き出します。これは **CamCraft の対象外**です。CamCraft が作るのは切削用の工具経路であり、プリント用の層ではありません。

- **オープンソースのスライサー:** PrusaSlicer、OrcaSlicer、UltiMaker Cura、Bambu Studio、SuperSlicer。
- **市販のスライサー:** Simplify3D。光造形プリンター用: Lychee Slicer と Chitubox。

ほとんどのプリンターメーカーは、このいずれかを案内しています。お使いのプリンター用のプロファイルがあるものを使ってください。

<a id="design-files-native-and-neutral"></a>

## 設計ファイル: ネイティブと中立

各 CAD プログラムは、独自の**ネイティブ**ファイルを保存します。このファイルには、フィーチャー履歴全体（後から編集できるスケッチ、押し出し、フィレット）が含まれます。STEP などの**中立**ファイルには最終形状だけが含まれるため、どのプログラムでも読めます。

| ファイル | 作成元 | 種類 | CamCraft で開けるか |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | ネイティブ | はい、直接開けます |
| `.step`, `.stp` | 任意の CAD プログラム（エクスポート） | 中立、形状のみ | はい、直接開けます |
| `.f3d` | Fusion | ネイティブ | いいえ。CamCraft はそのファイルを名指しして、読み込みを拒否します。STEP をエクスポートするか、Dutchman で変換してください。 |
| `.sldprt`, `.sldasm` | SolidWorks | ネイティブ | いいえ。STEP をエクスポートするか、Dutchman で変換してください。 |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor、CATIA、NX、Creo | ネイティブ | いいえ。STEP をエクスポートするか、Dutchman で変換してください。 |
| `.stl`, `.obj` | 3D プリント、スキャン | 三角形のみ | はい。ただし、真の曲線や面はありません。[初回起動](@/guide/getting-started/first-run.md)を参照してください。 |
| `.dxf` | 2D 図面 | 2D 輪郭 | はい、素材上の輪郭として開けます。[DXF 輪郭を配置する](@/guide/set-up/setups.md#place-a-dxf-profile)を参照してください。 |
| `.svg` | Inkscape、Illustrator、ロゴ、看板 | 2D ベクターアート | はい。MCP とスクリプトの `import_svg` コマンドを使って、素材上の輪郭として開けます。デスクトップ版のウィンドウには、SVG のメニュー項目はまだありません。 |

他の人の CAD プログラムから受け渡す方法は二つあります。

- **STEP を書き出す。** 形状だけが保持され、どこでも使えます。
- **Dutchman で変換する。** 編集可能な履歴が SolidCraft に保持されます。

**Dutchman** は、ネイティブ CAD ファイルを SolidCraft の設計に変換する別個のコンバーターです。複数の CAD プログラムのネイティブファイルを読み込み、SolidCraft の設計 (`.sc`) を書き出します。対応付けできるところは編集可能なフィーチャーを保持し、対応付けできないところは最終形状を保持します。その後、SolidCraft で設計を編集し、CamCraft で加工します。Dutchman は開発の初期段階にあります。変換結果を見て、何が引き継がれたかを確認してください。Dutchman は CamCraft の一部ではありません。

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## どの工程を何が担当するか

| 製品群 | CAD | CAM | ポスト | 制御装置 | 機械 | 備考 |
|---|---|---|---|---|---|---|
| SolidCraft と CamCraft | 対応 | 対応 | 対応 | | | 二つのアプリです。CamCraft は `.sc` と STEP を直接開き、独自のポストを同梱しています。 |
| Fusion | 対応 | 対応 | 対応 | | | 設計、CAM、ポストを一つのアプリで扱います。 |
| SolidWorks と CAM アドイン | 対応 | 対応 | 対応 | | | CAD は SolidWorks が担当します。CAM とポストはアドインが担当します。 |
| Tormach と PathPilot | | | | 対応 | 対応 | 制御装置は機械メーカーが付属して出荷します。PathPilot は LinuxCNC をベースにしています。 |
| Mach3 または Mach4 | | | | 対応 | | 多くのホビー機やレトロフィット機で使われる、PC 用の制御装置プログラムです。モーションボードが必要です。 |

<a id="machine-file-and-post-what-each-one-answers"></a>

## 機械ファイルとポスト: それぞれが答える問い

どちらのファイルも機械側を記述しますが、読み手が異なります。**機械ファイル**は CamCraft 向けです。**ポスト**は制御装置向けです。

**機械ファイル (`.mch`): 「この機械は物理的に何ができるか」**

- 軸のストロークと制限 (X、Y、Z、回転軸の A と B、ワイヤの U と V)。
- キネマティクス: 回転軸の位置と回転方向。
- 主軸回転数の範囲と出力、および送りの制限。
- 工具交換装置のサイズ。
- ワイヤ放電加工機の場合: その放電加工コードとワイヤのデータ。
- ファイルに指定がある場合、CamCraft がその機械向けに提示するポスト。

CamCraft はこのファイルを計画とチェックに使います。機械が到達できない工具経路は受け付けません。**Show work envelope** は、機械のストロークをビュー内に輪郭として描きます。例は `assets/machines/tormach-770mx-microarc4.mch` です。[機械の種類](@/guide/check-and-post/machines.md)を参照してください。

**ポスト (`.cps`): 「この制御装置はどのような書き方を求めるか」**

- G、M、T の各ワードと、そのうち制御装置が受け付けるもの。
- 数値の形式 (小数点、桁数、インチまたは mm)。
- プログラムのヘッダー、工具交換、クーラント、プログラムの終了。
- 円弧 (I/J または R)、固定サイクル、ワーク原点オフセット。
- Heidenhain Klartext と DIN/ISO の違いのような、方言の細部。

例は `assets/posts/tormach.cps` です。[ポスト処理](@/guide/check-and-post/posting.md#post-processors)を参照してください。

一つのポストを多くの機械で使えます。たとえば、複数の機械ファイルが Tormach PathPilot 用のポストを共有しています。一台の機械には、その制御装置の言葉で書き出すポストが必要です。機械ファイルがあるだけでは、対応するポストがあるとは限りません。

## 工具: ポストに必要な三つ目のもの

部品と機械のほかに、CAM にはお使いの**カッター**の情報が必要です。直径、刃数、コーナーR、長さ、ホルダです。制御装置には独自の**工具テーブル**があり、ポケット番号と、制御装置が測定した長さと直径が入っています。この二つを結び付けるのが工具**番号**です。ポストは `T5 M6` を書き出し、制御装置は工具 5 を参照します。

| CamCraft での対応 | 読み込みと書き出し |
|---|---|
| 一般的な工具を選べる内蔵の**カタログ** | `.camtools`: CamCraft 独自のライブラリ (ホルダを含む) |
| お使いの**ライブラリ**: 工具を保存し、複数のプロジェクトで再利用 | `.csv`: Tormach PathPilot の工具テーブル |
| **ホルダ**: ホルダライブラリから選ぶか、ホルダの輪郭を描く | `.TCM`: Hurco WinMax の工具管理ライブラリ |
| 機械のポケットに合わせて設定する**工具番号** | |

制御装置のテーブルを読み込むと工具番号も取り込まれるので、ポスト出力したプログラムは正しい工具を呼び出します。手順、読み込みモード、制限については、[工具と工具管理ライブラリ](@/guide/set-up/tools.md)を参照してください。

## CamCraft の入出力

| | 読み込み | 書き出し |
|---|---|---|
| **部品モデル** | STEP、`.sc`、STL、OBJ | プロジェクト内に保持 |
| **輪郭** | DXF、SVG | プロジェクト内に保持 |
| **Tools** | `.camtools`、PathPilot `.csv`、Hurco `.TCM`、工具ボディのモデル | `.camtools`、PathPilot `.csv`、Hurco `.TCM` |
| **Machine** | `.mch` 機械ファイル | プロジェクト内で編集して保存 |
| **Fixtures** | 万力と治具のモデル。[ワーク固定](@/guide/set-up/workholding.md)を参照してください。 | |
| **Program** | | 選択したポストで出力する G コードと、セットアップシート |
| **プロジェクト** | `.cc` (旧ファイル: `.camproj`) | `.cc` (上記のすべてを一つのファイルにまとめたもの。`.camproj` ファイルも引き続き開けます) |

## 機械とポストの組み合わせ

以下の機械ファイルとポストは CamCraft に同梱されています。機械ファイルは出発点です。ストローク、工具、クリアランスをお使いの機械と照らし合わせて確認してください。全一覧は[ポスト処理](@/guide/check-and-post/posting.md#post-processors)にあります。

| 機械 | 制御装置 | 機械ファイル | ポスト | 状態 |
|---|---|---|---|---|
| Tormach 770MX (microARC 4 付き) | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | 同梱 |
| Tormach 1300PL プラズマ | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | 同梱 |
| Sienci AltMill 2x4、4x4、4x8 | grblHAL | `sienci-altmill-4x4.mch` と他の二つのサイズ | `grblhal.cps` | 同梱 |
| Haas フライス盤 | Haas | `haas-vf2.mch` ほか | `haas.cps` | 同梱 |
| Heidenhain 制御装置を搭載したフライス盤 | Heidenhain TNC (DIN/ISO) | 専用ファイルなし | `heidenhain.cps` | 同梱 |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | 同梱 |
| LinuxCNC フライス盤 | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | 同梱 |
| Mach3 フライス盤 | Mach3 | Mach3 時代のテンプレート: `tormach-pcnc770.mch`、`tormach-pcnc770-s3.mch`、`tormach-pcnc1100-s1.mch`、`tormach-pcnc1100-s2.mch`、`tormach-pcnc1100-s3.mch` | `mach3.cps` | 同梱。ポストは手動で選択し、搭載されている制御装置を確認してください。 |
| Mach4 フライス盤 | Mach4 | 専用ファイルなし | `mach4.cps` | 同梱 |
| Sodick ALC400G ワイヤ放電加工機 | **未確認。** このポストは Mark 21 / EX21 向けに書かれています。 | `sodick-alc400g.mch` | `sodick-wire.cps` | 同梱。ポストは手動で選択してください。ALC400G の制御装置が Mark 21 用ポストに適合することは確認されていません。 |
| Sodick LN2W ワイヤ放電加工機 (AQ400L、AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | 同梱。ミリメートルのみです。切削する前に、サンプルのテクノロジー値 (加工条件、ガイド高さ) をお使いの制御装置の値に置き換えてください。 |
| Brother HS-70A ワイヤ放電加工機 | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | 草案段階で、制御装置での検証はしていません。ストロークを入力し、サンプルの加工条件を置き換えてください。最初の切削の前に `docs/user-guide/brother-hs70a-first-test.md` を読んでください。 |

## どのポストを選ぶか

1. **制御装置を特定する。** 制御装置の起動画面または銘板で、メーカーと型式を確認します。たとえば Siemens 840D sl、Fanuc 0i-MF、PathPilot、Mach4、grblHAL、Sodick LN2W などです。機械のブランドだけでは不十分です。同じ型式のルーターが、異なる制御装置を搭載して出荷されることがあります。
2. **完全に一致するものを使う。** CamCraft にその制御装置用のポストがあれば、それを使います。対応する機械ファイルがある場合は、それを使います。
3. **なければ、最も近い方言を選ぶ。** Fanuc 系のフライス盤のほとんどは、Fanuc ポストの出力を読み込めます。LinuxCNC と PathPilot は近い関係にあります。Siemens と Heidenhain には専用のポストがあります。
4. **まずエアカット。** ポストを初めて試すときは、何も切削せずに空中で動かします (主軸は停止、Z は上げた状態)。制御装置が拒否した行や警告を出した行は、すべて記録してください。
5. **それでも合うものがない場合。** [CamCraft Discord](https://discord.gg/bBWjkAgX5) で質問するか、issue を作成してください。制御装置の型式と、表示されたメッセージを伝えてください。制御装置が何を求めるかを説明してください。他の CAM ソフトウェアで作成したプログラムは送らないでください。

<a id="at-the-machine"></a>

## 機械の前で

プログラムは書き出されました。金属を切削する前に、制御装置で三つのことを行います。

1. **プログラムを読み込む。** USB メモリ、ネットワーク共有、または DNC を使います。SD カードを使う機械もあります。PathPilot、Mach4、LinuxCNC はファイルを直接開きます。産業用の制御装置では、プログラム番号や決まったファイル名が必要な場合があります。
2. **ワーク原点オフセットと工具長を設定する。**
   - **ワーク原点オフセット** (`G54` など) は、部品の原点の位置を示します。エッジファインダーまたはプローブで位置を求めます。
   - **工具長**はタッチオフするか、ツールセッターで測定し、制御装置の工具テーブルに各工具番号ごとに登録します。
   - CamCraft のセットアップシートには、プログラムがどの原点とどの工具を前提としているかが記載されています。[セットアップシート](@/guide/set-up/setups.md#setup-sheets)を参照してください。
3. **動作を確かめる。** 部品の上方で**エアカット** (切削しない空運転) を実行します。次に**シングルブロック**で実行し、最初の動きでは**送りオーバーライド**を下げて、手をフィードホールドの近くに置いてください。プログラムを通して運転する前に、最初の垂直切り込みとすべての工具交換を確認してください。[試し加工](@/guide/fundamentals/proving-out.md)を参照してください。

## お使いの機械への CamCraft の対応にご協力いただく方法

新しい機械やポストのほとんどは、制御装置の動作を教えてくださるオーナーの方々から生まれています。実機での確認は、私たちが得られる最良の根拠です。

**ご提供をお願いするもの:**

- **お使いの機械と制御装置:** 起動画面または銘板に記載された、メーカー、型式、制御装置の型式、ソフトウェアのバージョン。
- **メーカーの説明書:** 機械または制御装置のメーカーによるプログラミング説明書や操作説明書、G、M、T コードの一覧。PDF またはリンクでお送りください。
- **お使いの制御装置が何を受け付けるか**を、ご自身の言葉で教えてください。たとえば「G21 でアラームになる」「ねじ切りの前に Z0 が必要」「円弧は I/J ではなく R が必要」などです。
- **正確なアラームメッセージ**と、それぞれの原因となった行。
- 私たちがお送りする CamCraft のプログラムの、**エアカットと空運転の結果**。
- **お使いの機械の数値:** ストローク、主軸回転数の範囲、工具交換装置のサイズ、回転軸の配置、ガイド高さ。

**次のものは送らないでください:**

- 他の CAM ソフトウェアで作成したプログラム。
- 他の CAM 製品のポストプロセッサファイル。
- 他の CAM ソフトウェアのスクリーンショットや文書。
- NDA の対象となるもの、または他者に渡すことが許されていないファイル。

CamCraft はクリーンルーム方式で開発されています。機械メーカーの文書と、お使いの機械の挙動から学ぶことはできます。他の CAM 製品のコードや出力から学ぶことは決してありません。

[CamCraft Discord](https://discord.gg/bBWjkAgX5) に送るか、[NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues) で issue を作成してください。

## 耳にする用語

これらの用語は[用語集](@/guide/reference/glossary.md)にも載っています。

| 用語 | 意味 |
|---|---|
| **STEP** (`.step`、`.stp`) | ほとんどの CAD プログラムと CAM プログラムが読み込める、中立の 3D モデル形式。 |
| **ネイティブファイル** (`.f3d`、`.sldprt`) | CAD プログラム独自のファイル。編集可能なフィーチャー履歴を含みます。 |
| **Dutchman** | ネイティブ CAD ファイルを SolidCraft の設計に変換するコンバーター。 |
| **`.sc`** | SolidCraft の設計ファイル。CamCraft で直接開けます。 |
| **CL データ** | カッターロケーション: ポスト処理の前に CAM が作成する、中立形式の工具位置の一覧。 |
| **G コード** | 制御装置が実行するテキスト形式のプログラム。一行に一つの移動または指令を書きます。 |
| **方言** | 一つの制御装置に固有の G コードの流儀。同じワードでも、二つの制御装置で解釈が異なることがあります。 |
| **Work offset** (`G54` など) | テーブル上の部品原点の位置。機械側でオペレーターが設定します。 |
| **工具オフセット**（`H`、`D`） | 工具の測定した長さと半径。工具番号ごとに制御装置に保存されます。 |
| **ポケット番号または工具番号** | プログラムが呼び出す `T` 番号です。機械のその位置に装着された工具と一致していなければなりません。 |
| **シングルブロック** | 制御装置は一行を実行して、待機します。新しいプログラムを一行ずつ確認しながら進める安全な方法です。 |
| **ドライランまたは空切削（エアカット）** | 切削せずにプログラムを実行し、アラームや誤った動きを安全に見つけることです。 |

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
