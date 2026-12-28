+++
title = "用語集"
description = "CamCraft の用語の意味を、アプリで使われる言葉で説明し、それぞれを扱うガイドページを示します。"
weight = 2
aliases = ["guide/glossary/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

各項目では、CamCraft がその用語をどう使うかを説明し、詳しく扱うガイドページへのリンクを示します。用語はアルファベット順に並んでいます。

**Adaptive.** Milling 2D（フライス加工）の加工ステップの一種で、アダプティブパスで領域を荒削りします。また、3D Pocket のポケット加工戦略の一つでもあります。[加工ステップ](@/guide/operations/_index.md)を参照してください。

**対応機能**。`.cps` ポストがマニフェストで宣言するマスクで、1 はフライス加工、2 は旋削を表します。マスクを宣言していないポストは旋削非対応として扱われるため、CamCraft がダイアレクトの対応内容を推測することはありません。[ポスト出力](@/guide/check-and-post/posting.md#post-processors)を参照してください。

**引き継ぎ素材**。ある段取りの加工後に残る材料です。後の段取りは、元の素材の代わりにこれを素材の供給元にできるため、検証と残り加工では除去済みの材料が反映されます。新しい段取りは、アクティブな段取りから素材とワーク原点オフセットを引き継ぐこともできます。[段取り](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup)を参照してください。

**干渉**。治具にぶつかる移動です。ポストはプログラム全体の干渉をチェックし、干渉する移動があるとプログラムの書き出しを拒否します。[ポスト出力](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written)を参照してください。

**CL データ**。カッタ位置データ (Cutter location data) のことで、ポストが G コードに変換する前に CAM が生成する、中立形式の工具位置の一覧です。[モデルから機械まで](@/guide/model-to-machine.md#the-five-steps)を参照してください。

**ダイアレクト**。制御装置ごとに固有の G コードの方言で、ポストスクリプトがこれを出力します。Post ページには、ダイアレクトが名前で表示されます。[ポスト出力](@/guide/check-and-post/posting.md#post-processors)を参照してください。

**ドライラン**。アラームや誤った移動を安全に見つけるために、切削せずに (エアカットで) プログラムを実行することです。[モデルから機械まで](@/guide/model-to-machine.md#at-the-machine)を参照してください。

**Dutchman**。ネイティブ CAD ファイルを SolidCraft の設計データ (`.sc`) に変換する、独立したコンバータです。CamCraft には含まれません。[モデルから機械まで](@/guide/model-to-machine.md#design-files-native-and-neutral)を参照してください。

**Generate**。加工ステップの工具経路を計算し、チェックします。安全な工具経路を作成できない場合は、原因となる設定または形状を示すメッセージを表示して停止し、不完全な工具経路を残すことはありません。[加工ステップ](@/guide/operations/_index.md#generating)を参照してください。

**切り込み過ぎ**。プログラムがモデルに切り込む箇所で、部品から除去される材料です。ポストは切り込み過ぎのあるプログラムを拒否し、Deviate はその箇所を表示します。[拒否の読み方](@/guide/reference/refusals.md#common-post-refusals)を参照してください。

**ホルダ**。カッタをクランプする工具ホルダです。ホルダの輪郭は、工具エディタで作図するか、ホルダライブラリから取り込みます。部品にぶつかるホルダは、加工ステップに警告として表示されます。詳しくは、ガイドの[工具と工具管理](@/guide/set-up/tools.md#holders-and-profiles)を参照してください。

**ホルダボディ**。ホルダのボディで、工具エディタの Body タブで作図する、ホルダ先端より上の部分です。ホルダの他の部分と同様に、部品との干渉がチェックされます。[工具と工具管理](@/guide/set-up/tools.md#imported-and-modular-tool-bodies)を参照してください。

**回転工具**。旋盤またはミルターン機のタレットに取り付ける、駆動式の工具です。工具経路が主軸の C 角度を指定している場合は、回転工具による加工です。S ワードは回転工具を駆動し、ワークは C でのみ回転します。[段取り](@/guide/set-up/setups.md#machines)を参照してください。

**MCP**。Model Context Protocol のことです。`camcraft-cli mcp` は CamCraft を MCP サーバーとして提供するため、AI エージェントは、ウィンドウと同じ元に戻せるコマンドを通じて、ヘッドレスで CamCraft を操作できます。[ポスト出力](@/guide/check-and-post/posting.md#headless-posting)を参照してください。

**ミルターン**。CamCraft では、回転工具でフライス加工も行う旋盤 (複合加工旋削センタ) を指します。フライス加工には通常 C 軸を使います。旋盤でフライス加工も行うため、一回の段取りでフライス加工と旋削を行えます。Setup グループの Mill-turning は、フライス加工と旋削の両方の加工ステップグループを表示します。内蔵の機械は `millturn.mch` (Multitasking 5-axis) です。同じ言葉がフライス盤での旋削を指して使われることもありますが、これは別の段取りです。その項目を参照してください。[段取り](@/guide/set-up/setups.md#machines)を参照してください。

**モデル**。部品を表す、インポートした 3D メッシュ、STEP ファイル、または SolidCraft の設計データ（STL、OBJ、STEP、`.sc`、`.solidcraft`）です。**File > Import model…** でインポートします。[初回実行](@/guide/getting-started/first-run.md#a-first-toolpath) を参照してください。

**ネイティブファイル**。CAD プログラム独自のファイル (`.f3d`、`.sldprt`) で、編集可能なフィーチャー履歴を持ちます。CamCraft はこのファイルを開けません。STEP にエクスポートするか、Dutchman で変換してください。[モデルから機械まで](@/guide/model-to-machine.md#design-files-native-and-neutral)を参照してください。

**加工ステップ**。ひとつの加工工程です。工具、切削する領域、切削方法からなり、Geometry、Heights、Passes、Lead in / Lead out (アプローチ / 後退)、Feeds (送り)、および (一部の種類では) Machine の各タブで設定します。[加工ステップ](@/guide/operations/_index.md)を参照してください。

**部品**。加工される実物です。モデルは部品を表し、素材を切削して部品を作り、Deviate は加工後の素材を部品と比較します。[初回実行](@/guide/getting-started/first-run.md#a-first-toolpath)を参照してください。

**ポスト**。ポストプロセッサです。加工ステップを特定の制御装置向けの NC プログラムに変換する `.cps` スクリプトです。段取りでは、Post ページでポストを選ぶか、**Load post (.cps)** で独自のポストを読み込みます。[ポスト出力](@/guide/check-and-post/posting.md#post-processors)を参照してください。

**忠実度の低下**。インポータが保証するより粗いメッシュでインポートされた STEP モデルです。モデルのページにはそのことが表示されます。プログラムゲートは、保証できない判定に基づくポスト出力を、より高いステップ上限でモデルを再インポートするまで拒否します。[初回実行](@/guide/getting-started/first-run.md#a-first-toolpath)を参照してください。

**拒否**。CamCraft が安全に実行できない操作を断ることです。拒否されたポスト出力、変更、生成は何も書き込まず、その理由を示します。これはクラッシュではありません。[拒否の読み方](@/guide/reference/refusals.md)を参照してください。

**残り材料**。前の加工ステップの後にまだ削り残されている材料で、後の加工ステップと残り加工はこれを基準にします。**Frame rest** は、ビューを削り残しが最もひどい箇所に移動します。[加工ステップ](@/guide/operations/_index.md#checking)を参照してください。

**段取り**。ある機械上で部品を保持するひとつの方法で、その素材、ワーク原点オフセット、機械、ポスト、治具、工具、加工ステップを含みます。[段取り](@/guide/set-up/setups.md)を参照してください。

**段取りシート**。ひとつの段取りについてのテキストページで、その工具を交換順序で一覧にし、切削長、早送り長、推定時間を記載します。**Export setup sheets…** で書き出します。ポスト出力では書き出されません。[段取り](@/guide/set-up/setups.md#setup-sheets)を参照してください。

**シングルブロック**。一行を実行してから待機する、制御装置のモードです。新しいプログラムを順を追って確認しながら進めるための安全な方法です。[試し加工](@/guide/fundamentals/proving-out.md)を参照してください。

**失効**。工具経路が入力と一致しなくなった加工ステップです。生成後に、モデル、素材、工具、ワーク原点オフセット、または加工ステップ自体の設定が変更された状態です。失効した加工ステップがあると、再生成するまでポスト出力できません。[加工ステップ](@/guide/operations/_index.md#generating)を参照してください。

**切込み深さ**。工具軸方向のパスごとの切削の深さで、Passes タブの設定項目です。[加工ステップ](@/guide/operations/_index.md#the-settings-tabs)を参照してください。

**ピックフィード**。隣り合うパス間の横方向の距離で、Passes タブの設定です。Auto は、その種類で利用できる場合にカスプの法則を適用します。[加工ステップ](@/guide/operations/_index.md#the-settings-tabs)を参照してください。

**オーバハング**。工具先端からホルダ先端面までの長さです。刃部とシャンクを合わせた長さで、工具のホルダ輪郭に表示されます。[工具と工具管理](@/guide/set-up/tools.md#holders-and-profiles)を参照してください。

**素材**。部品を削り出す元のブロックです。直方体、円柱、またはモデルのコピーで、Setup グループの **Stock** で設定します。Verify とシミュレーションは、この素材を切削します。[段取り](@/guide/set-up/setups.md)を参照してください。

**仕上げ代**。後の加工ステップで除去するために部品に残す材料で、Passes タブの **Stock to leave** で設定します。[加工ステップ](@/guide/operations/_index.md#the-settings-tabs)を参照してください。

**工具番号**。プログラムが呼び出す `T` 番号です (ポケット番号とも呼びます)。機械のその位置に取り付けられた工具、および制御装置の工具テーブル内のその工具の行と一致していなければなりません。[工具と工具管理](@/guide/set-up/tools.md)を参照してください。

**工具オフセット**。測定した工具の長さ (`H`) と半径 (`D`) で、制御装置に工具番号ごとに保存されます。[モデルから機械まで](@/guide/model-to-machine.md#at-the-machine)を参照してください。

**工具主軸**。チャックを保持するワーク主軸に対して、カッタを回転させる主軸です。フライス加工用ポストの S はこの主軸を駆動します。[段取り](@/guide/set-up/setups.md#machines)を参照してください。

**工具経路**。加工ステップが生成し、その加工ステップにキャッシュするカッタの移動です。**Paths** は、キャッシュされたすべての工具経路を一度に表示します。[加工ステップ](@/guide/operations/_index.md#generating)を参照してください。

**フライス盤での旋削**。フライス盤を旋盤として使う方法です。部品はフライス盤の主軸で回転し、旋削工具はテーブルに立て、各工具が独自のワーク原点オフセットを持ちます。これも「ミルターン」と呼ぶ工場がありますが、CamCraft の Mill-turn の種類 (旋盤上の回転工具) ではありません。CamCraft には、フライス盤の段取りでこれに対応する、部品を主軸に取り付けるモードがあり、MCP 経由でのみ設定できます。コレット先端と、隣接するテーブル上の工具は、まだ干渉チェックの対象ではありません。これらの隙間はご自身で確認してください。

**Verify**。プログラムを書き出す前に行う、プログラム全体のチェックです。シミュレーションした素材に切り込み過ぎがないこと、治具にぶつかる移動がないこと、取り付けられた機械が定める制限を超える移動がないことを確認します。[ポスト出力](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written)を参照してください。

**WCS**。プログラムを記述する基準となるワーク座標系です。各段取りはそれぞれ固有のワーク座標系を持ち、ポストはこれに G54 から G59 のラベルを付けます。[段取り](@/guide/set-up/setups.md#work-offset)を参照してください。

**ワーク原点オフセット**。素材上のワーク座標系の配置で、Setup グループの **Origin** で設定します。ワーク原点オフセットから測る高さは、段取りのオフセットを参照します。[段取り](@/guide/set-up/setups.md#work-offset)を参照してください。

**ワーク主軸**。旋盤またはミルターン機でチャックを保持する主軸です。旋削のセクションはこの主軸で始まります。段取りのチャック定格を超える回転数一定 (G97) の速度は、上限値に抑えられるのではなく、拒否されます。[段取り](@/guide/set-up/setups.md#machines)を参照してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
