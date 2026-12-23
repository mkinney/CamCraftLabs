+++
title = "よく使う作業手順"
description = "ブロックの正面削りから、別の機械向けの再ポストまでの作業手順。"
weight = 4
aliases = ["guide/workflows/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

作業ごとに一つずつまとめた短い手順です。リファレンスではありません。各手順には、画面を詳しく説明するページへのリンクがあります。どの手順も最後は同じで、{{ <icon name="act-simulate" /> }} **Simulate**、{{ <icon name="tree-stock" /> }} **Deviate**、続いて {{ <icon name="act-post" /> }} **Post** を実行します。安全でないものがあると、ポストは該当する項目の名前を挙げて拒否します（[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照）。ポストが通っても保証にはなりません。プログラムを読み、ドライランしてください（[ポスト処理](@/guide/check-and-post/posting.md)）。

手順では、一つのサンプル部品を使います。リポジトリ内の `testdata/models/Milling-test.step` という小さな STEP モデルです。お手持ちの STEP 部品でも同じように進められます。

どの手順も始め方は同じです。{{ <icon name="folder-open" /> }} **Model** で部品をインポートし、{{ <icon name="tree-stock" /> }} **Stock** でブロックを定義し、{{ <icon name="tree-wcs" /> }} **Origin** でワーク原点オフセットを配置し、{{ <icon name="tools" /> }} **Tools** > **New tool…** で刃物を作成します（[初めての実行](@/guide/getting-started/first-run.md)）。

## 素材の上面を面削りする

1. **Stock** ページで Box を選び、**Fit to Models** を使って、ブロックが部品を覆うようにします。Fit to Models は、ページ上で入力中の素材の軸、形状、位置、回転を先に適用するため、その前に Apply をクリックする必要はありません。ボックスの各面には、それぞれ個別の余裕量（部品の外側に加える材料の厚さ）があります。上面には、面削りで取り除きたい分の材料を余分に持たせます。
2. **Tools** > **New tool…** で、フライス加工用のフラットエンドミルまたは正面フライスを作成します。必要なパス幅より大きいものにします。
3. **2D** タブで **Face** を追加します。素材の上面から部品の上面まで、0.5 mm ずつ切削します。これを変更するには、**Cut Z** を使うほか、**Heights** の **Levels** にある **Stepdown** を使います。**Passes** では **Stepover (Y spacing)** を設定します。
4. **Generate** をクリックし、次に **Simulate** をクリックします。工具は素材の上面全体を削り切る必要があります。**Deviate** は、残っている材料を表示します。

詳しくは[加工ステップ](@/guide/operations/_index.md)。

## 二回の段取りでブロックを直角に仕上げる

1. 上記のように最初の面側を加工します。**Face**、続いて外周の **Contour** を行い、最後のパスのために残したい素材を残します。
2. Setup（段取り） > **Setups** > **New setup** を選び、**Carry stock and WCS over** にチェックを入れます。新しい段取りは、最初の段取りの素材とワーク原点オフセットのコピーから始まります。
3. 素材とワーク原点オフセットを配置し直して、反転したブロックを表します（段取りの Settings ページに位置合わせがあり、**Flip over X** などの反転も含まれます）。
4. 新しい段取りの Settings ページで、素材の元を最初の段取りの加工後に残る形状に設定します。これにより、検証では面削りと輪郭加工を済ませたブロックが使われます。
5. 最終の厚さまで **Face** を追加します。**Generate**、**Simulate** の順に実行します。
6. **Post** は、各段取りのプログラムを出力します。CamCraft は、引き継いだ素材を検証できない場合は拒否します。たとえば、異なる機械の段取り間で引き継いだ場合です。

詳しくは[段取り](@/guide/set-up/setups.md)。

## 2D 部品のポケット加工と輪郭加工

1. STEP モデルをインポートし、上記のように素材を設定します。
2. **2D** タブで **Pocket** を追加します。**Geometry** で、ビューポート内のポケットの底面またはそのループを選択します（クリックすると面全体が選択されます）。
3. **Heights** で **Bottom Z** をポケットの底に設定し、**Levels** の **Stepdown** を設定します。**Passes** では、荒加工で仕上げパス用の材料が残るように、**Stepover** と **Stock to leave** を設定します。
4. **Generate** をクリックします。仕上げパス用に、同じジオメトリに対して **Stock to leave** をゼロにした二つ目の **Pocket** または **Contour** を追加し、外周の **Contour**（輪郭）も同じようにします。単一の工具で壁を仕上げる場合は、二つ目の加工ステップを追加する代わりに、**2D Contour** の **Finish in this operation** をオンにすることもできます（**Passes** -> **Finish allowance**、**Finishing passes**、**Spring passes**）。別の工具、別のアプローチ方法、または別の **Pocket** 仕上げパスが必要な場合は、必ず荒削りと仕上げの加工ステップを分けてください。
5. **Simulate** と **Deviate** を実行します。**Frame gouge** ボタンと **Frame rest** ボタンで、ビューが最も問題のある箇所に移動します。

## 穴パターンのドリル加工とタップ加工

1. **Drill** タブで **Drill** を追加します。**Detect holes** をクリックしてモデル内の穴を検出するか、自分で穴を選択します。自分で選択するには、Geometry タブの **Pick holes** をクリックしてから、ビューで穴の壁または円形のエッジをクリックして追加します。一覧にある穴をクリックすると外れます。選択するたびに、元に戻すステップが一つできます。クリックは既定の Models 選択モードで機能し、ダブルクリックの二回目のクリックで穴が外れることはありません。終わったら **Stop picking holes** をクリックします。Bore（中ぐり）と Thread（ねじ切り）にも同じボタンがあります。MCP では、`add_picked_hole` と `remove_picked_hole` で同じことができます。
2. 固定サイクル（**Cycle**）を、スポット、ドリル、ペック、深穴、タップから選びます。ペックの場合は **Peck depth** を設定します。
3. 工具ごとに加工ステップを一つ追加します。まずスポットドリリング、次にドリル、その次にタップです（ねじフライス加工をする場合は、**2D** タブの **Thread** 加工ステップを使います）。
4. それぞれを **Generate** し、**Simulate** して、**Post** します。リジッドタップには、対応していることが明記された機械が必要です。対応していない機械の場合は、その機械名を示して拒否されます。

## エッジの面取りとばり取り

1. 選択したエッジには **2D** タブの **Chamfer** を、すべてのエッジを処理するには **3D** タブの **Deburr** を追加します。
2. 面取り工具または小径のボールエンドミルを使います。サイズは **Tools** で設定します。
3. **Generate** してから **Deviate** で、エッジの処理量をモデルと照らし合わせて確認します。

## サーフェスの 3D 荒削りと仕上げ

1. **2D** タブの **Adaptive**、または **3D Pocket** にある 3D 荒加工ストラテジーを追加し、仕上げ用に **Passes** の **Stock to leave** を設定します。
2. **3D Finish** を追加し、ストラテジー（平行、スカロップ、等高線、ペンシルなど）を選びます。ボールエンドミルを使います。
3. 削り残し加工には、荒加工の加工ステップで **Rest roughing** の設定を使います。これにより、前の加工ステップで残った部分を加工します。
4. それぞれを **Generate** し、**Simulate**、**Deviate** を行います。まず切り込み過ぎを、次に削り残しを確認します。

## 旋盤で単純な部品を加工する

1. リボンタブの横にある機械モードボタンをクリックして、**Turning** を選びます。リボンに **Turn** タブが表示されるようになります。
2. 素材を円柱として設定し、ワーク原点オフセットをチャックまたは端面に設定します。
3. **Facing**、**Profile Rough**、**Profile Finish**、**Groove Rough**、**Threading**、**Part** をこの順序で追加し、それぞれに専用の工具を割り当てます。
4. 順序どおりにそれぞれを **Generate** し、**Simulate** してから、Fanuc Lathe ポストで **Post** します。

## シート部品を切り取る

ルーターの場合: [はじめてのルーター部品](@/guide/getting-started/first-router-part.md)の手順全体に従ってください（Sienci AltMill 4x4、grblHAL、コーナーの `G54`、`Drill`、`2D Pocket`、保持タブ付きの `2D Contour` — **Passes** の下の **Tab count**、**Tab width**、**Tab height** — に加え、RichAuto DSP A11 の工場用ルーターに関する注意事項）。

プラズマテーブルの場合: 機械モードボタンをクリックして **Plasma cutting** を選び、**Plasma Profile** を追加して、そのページで **Compensation** と **Direction** を設定します。**Kerf width** を指定してトーチ工具を作成します。**Pierce height** は加工ステップのページにあります。

通常どおり **Simulate** と **Post** を行います。

## 別の機械向けにジョブを再ポストする

1. 段取りの **Machine** ページを開いて **Load machine (.mch)** を実行するか、別の機械を選びます。次に **Post** ページでその機械のポストを選びます。
2. 古くなった加工ステップを再生成します（**Regenerate all stale**、またはそれぞれで **Generate**）。
3. **Post** します。何が拒否されたかを読んでください。機械の制限による拒否では、該当する軸または設定と、その制限値が示されます。制限ではなく、段取りを修正してください。

## 工具管理ライブラリを使う

**Tools** ではライブラリをエクスポート（**Export library…**）でき、**Import library…** で読み込めるので、工具を複数のジョブで再利用できます。

## パネル配置を保存する

パネルを配置したら **View > Panels > Panel setups...** を開きます。名前を入力して **Save current setup** を選びます。保存した配置を復元するには、その横の **Load** を選びます。削除するには **Delete** を選びます。**Reset layout** でデフォルトの配置に戻ります。

保存した配置には、開いているパネル、分割サイズ、タブの順序、アクティブなタブ、折りたたんだパネル、フローティングウィンドウの位置が保持されます。

パネルを置いた位置を保つのに、セットアップを保存する必要はありません。CamCraft は終了するときにその時点の配置を保持し、次の起動ではその配置で開きます。Browser の下、左側に移動した Properties ペインは、そのままそこにあります。**Open with the panels as they were at the last close** はデフォルトでオンです。デフォルトのレイアウトで起動するには、オフにしてください。終了前にリセット（**Reset layout**、またはこのウィンドウの **Reset to default**）すると、次の起動時はデフォルトのレイアウトになります。前回終了時の配置を読み込めない場合は、最後に保存または読み込んだセットアップが使われ、それがなければデフォルトのレイアウトになります。理由はステータス行に表示されます。

パネルのセットアップは `panel-setups.json` に保存されるアプリケーション設定で、プロジェクトとは別です。配置の読み込みはビューの状態を変更するもので、元に戻す履歴には記録されません。

## 未対応の項目

他のシステムからの工具管理ライブラリの取り込みと、ルーターの機械モード（タブは現在、フライス盤の輪郭加工では使えます）は、まだ `main` にないため、ここでは説明していません。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
