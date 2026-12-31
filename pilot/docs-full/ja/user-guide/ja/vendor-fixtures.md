> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# ベンダーの治具または万力のSTEPを使用する

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

治具プレート、サブプレート、モジュラー万力のベンダーは、そのハードウェアのSTEPモデルを公開しています。このページでは、その一つを治具としてCamCraftに取り込み、正しい向きに合わせ、機械に配置し、治具ライブラリに保存する方法を示します。下のラベルは、アプリが表示するものです。

## 1. モデルを開く：単位と尺度

1. **File > Model**（Ctrl+O）を選択し、`.step`（または`.stp`）ファイルを選んでください。
2. インチを宣言しているSTEPファイルは、インチで読み込まれ、ミリメートルで表示されます。既知の寸法を一つ、ベンダーの図面と照合してください（例えば、プレートの全長）。25.4倍ずれている場合、ファイルの単位は図面が示す単位ではありません。先へ進む前に、ベンダーにメートル法のモデル、または修正したモデルを求めてください。
3. 段取りの **Post** ページには **Program units** の選択があり、**Millimeters** または **Inches** です。数値の表示と入力の方法、およびポスト出力するプログラムの単位が変わります。モデル自体は、常にミリメートルで保存されます。
4. オカレンスを通じて部品を移動、回転、または繰り返すSTEPアセンブリは拒否され、メッセージはそのボディの名前を示します。CamCraftはアセンブリの配置をまだ適用しません（#6707）。#6707より前は、そのような部品は誤った場所に入るか、コピーは一つのみでした。ベンダーにモデルを一つの部品として求めるか、CADアプリケーションからアセンブリ構造のない一つの部品として書き出してください。

## 2. テーブル上に置けるように向きを合わせる

モデルは、取付け面を下にして、機械のテーブル上に置かなければなりません。

1. ブラウザツリーでインポートしたモデルを選択すると、その**Model**ページが開きます。**Turn X+ / X- / Y+ / Y- / Z+ / Z-** ボタンは、モデルをワールド軸まわりに四分の一回転させ、直ちに適用します。
2. それ以外の角度では、**Tilt about X (roll)**、**Tilt about Y (pitch)** および**Turn about Z (yaw)** を度で入力し（移動するには**X**、**Y**、**Z**も入力します）、次に**Apply**を押してください。どの変更も、一回のアンドゥで元に戻せます。（**Setup > Origin**上の回転と**Align WCS (3-2-1)** のコントロールは、段取りのワーク座標系を動かし、モデルは動かしません。治具を立てるためにそれらを使わないでください。）
3. 先へ進む前に、モデルを上から見てください。部品は、機械に置くときと同じ向きで立っているはずです。

## 3. 治具としてマークする

1. ブラウザツリーでモデルのメニューを開き、**Use as fixture**（治具として使用）を選択してください（元に戻すには**Stop using as fixture**）。
2. 治具は、工具経路との干渉が確認されます。治具は加工されません。CamCraftは、ソースが治具である加工ステップを拒否します。
3. ファイルから治具を直接追加するには、段取りの**Fixtures**ノードを開き、**Import fixture…** を選択してください。

## 4. 機械に配置する

1. **Setup > Setups**を開き、**Fixtures**セクションで治具を見つけ、その行で**Locate part…**（部品の位置決め）を選択してください。
2. 合致を一つから三つ選んでください。部品の面または頂点、次にそれが載る治具の面または頂点です。典型的な合致は、底、固定ジョー、ストッパです（三つの点、3-2-1）。
3. 必要であれば、ミリメートルのオフセット、または度の回転を設定し、**Apply locate**を選択してください。部品を治具の内部に置く配置は、CamCraftが拒否し、理由を述べます。
4. 同じ配置は、モデルページにある部品の**Locate in fixture**（治具内での位置）行から開始できます。

## 5. ライブラリに保存して再利用する

1. 段取りの**Fixtures**ノードで、**Save fixture to library…**（治具をライブラリへ保存）を選択してください。同じ名前の項目を置き換える前に、CamCraftが尋ねます。
2. 別の段取りまたはドキュメントで、**Fixtures**ノードを開き、**Insert from library…**（ライブラリから挿入）を選択してから、項目を選んでください。

## 6. 知っておくべき制約

- **ジョーの開きは固定。** ベンダーの万力モデルには、ジョーの開きが一つあります。使用する開きでモデル化するか、組み込みのパラメトリック万力を使用してください（PR #802、#788で出荷）。
- **治具プレートの穴グリッド。** 組み込みの治具プレートは、一つの手順で穴のグリッド上に治具を配置します（PR #823、#819で出荷）。プレートのグリッド上にない治具を配置するには、**Locate part…**（部品の位置決め）を使用してください。
- **隙間を確認。** モデルは、ベンダーのファイルと同程度にしか正確ではありません。最初の切削の前に、実際のハードウェアとの隙間を確認してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28ja%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ja&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28ja%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=ja&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2)。
