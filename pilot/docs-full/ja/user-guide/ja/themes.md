> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# テーマを作る

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

`assets/themes/theme.json.example`は、テーマファイルが設定できる各設定を一覧します。各設定には既定値（ダークテーマ）があります。

1. 同じフォルダで、`.json`で終わる新しい名前に`theme.json.example`をコピーします。アプリは`.json`ファイルだけを一覧に表示するので、例は表示されません。
2. `descriptor.name`を変更します。`base`を`dark`または`light`に設定します。
3. 変えたい値を変更します。変更したくない設定は削除します。ファイルが省いた設定は、`base`の値を保ちます。例外が一つあります。ビューキューブ、マーカ、軸、ホバーの色（`cube_edge`から`viewport_hover`まで）は、`viewport`に従います。`viewport`が暗いベース上で3Dビューを明るくする、または明るいベース上で暗くする場合、ファイルが省いたこれらの各色は、もう一方の組み込みテーマの値を取ります。
4. テーマスイッチャでテーマを選択します。

色が`#rrggbb`でも`#rrggbbaa`でもないとき、設定名が未知のとき、またはテキストがその下地に対して読み取れないとき、ローダはファイル名を示してそのファイルを拒否します。範囲の外のジオメトリ値は、その範囲にクランプされます。

## 色（`colors`）

| 設定 | 何を変えるか |
|---|---|
| `ink` | ウィンドウとパネルの下地 |
| `ink_alt` | リボン、ブラウザ、ヘッダの下地 |
| `well` | 入力フィールドと空のくぼみ |
| `text` | 本文 |
| `text_dim` | 副テキスト |
| `text_faint` | 無効とヒントのテキスト |
| `border` | 領域の間の線 |
| `accent` | 選択とホバーのアクセント |
| `accent_hover` | ポインタが上にあるときのアクセント |
| `field_bg` | 入力フィールドの下地 |
| `field_hover` | ポインタの下にある入力フィールドの下地 |
| `field_active` | 編集中の入力フィールドの下地 |
| `selection_bg` | テキスト選択と、開いたリストのハイライト |
| `selection_stroke` | 選択の輪郭 |
| `viewport` | 3Dビューの下地 |
| `ribbon_ink` | 単純なリボングリフのインク |
| `handle_shade` | 移動または回転のハンドル、その読み出し、原点トライアドの下の影 |
| `handle_text` | 3Dビュー内の、移動または回転のハンドルの読み出しテキスト |
| `pick_rim` | 3Dビュー内でピックした点の縁 |
| `cube_edge` | ビューキューブの面とナビボタンの輪郭 |
| `cube_label` | ビューキューブの面のラベル |
| `cube_glyph_on` | オンのナビボタンのグリフ |
| `cube_glyph_off` | オフのナビボタンのグリフ |
| `viewport_hint` | 3Dビューの隅の操作ヒント |
| `marker_stem` | 再生中の工具マーカのステム |
| `marker_ring` | 再生中の工具マーカのリング |
| `marker_dot` | 再生中の工具マーカの中心点 |
| `axis_x` | AxesボタンとハンドルのX軸 |
| `axis_y` | AxesボタンとハンドルのY軸 |
| `axis_z` | AxesボタンとハンドルのZ軸 |
| `viewport_hover` | ビューキューブ上のホバー点と、加工済み部品のホバーされたファセット |
| `overlay_panel` | 3Dビュー上の生成進捗パネルの下地 |
| `overlay_edge` | 生成進捗パネルの輪郭 |
| `overlay_text` | 生成進捗パネルのテキスト、およびファイルドロップヒントの枠とテキスト |
| `overlay_track` | 生成進捗バーのトラック |
| `drop_veil` | ファイルがウィンドウ上へドラッグされている間の、3Dビュー上のベール |
| `empty_hint` | 空の3Dビューのテキスト |
| `pick_halo` | ピックしたエッジの下、およびGeometryリストの行ホバーの下の暗いハロー |
| `plate_hole` | 治具プレートの穴の十字、ならびに行と列の名前 |
| `plate_dowel` | 治具プレートのダウエルのひし形 |
| `gcode_line` | 3Dビュー内の、選択したG-code行の移動 |
| `tool_ground` | 工具、ホルダ、プロファイルのプレビューの下地 |
| `tool_axis` | 工具プレビューの中心線 |
| `tool_grid` | 工具プロファイルプレビューのレベル線 |
| `tool_flute` | 工具プレビューの切削帯 |
| `tool_shank` | 工具プレビューとライブラリサムネイルのシャンク |
| `tool_body` | 工具またはホルダのプレビューのホルダボディ |
| `tool_edge` | 工具またはホルダのプレビューの輪郭 |
| `tool_holder` | 工具プロファイルと工具プレビューにおけるホルダの輪郭。その塗りはこの色で、半透明です |
| `tool_note` | 工具とホルダのプレビュー内の注記とラベル |
| `tool_dim` | ホルダと側面ビューの寸法線 |
| `thumb_flute` | 工具ライブラリのサムネイルの切削部 |
| `tool_model_flute` | 光で陰影が付いた、3D工具プレビューの切削部（刃） |
| `tool_model_shank` | 光で陰影が付いた、3D工具プレビューのシャンク |
| `tool_model_holder` | 光で陰影が付いた、3D工具プレビューのホルダ |
| `bad_ink` | 拒否された値、または動作できないカッタ: テキストと輪郭 |
| `warn_ink` | 工具アセンブリの警告 |
| `mount_axis` | 工具ボディページのスピンドル軸と、旋盤の軸方向矢印 |
| `mount_radial` | 工具ボディページの旋盤の半径方向矢印 |
| `mount_tip` | 工具ボディページの工具先端の点 |
| `mount_origin` | 工具ボディページのモデル原点リング |
| `mount_hint` | 工具ボディページのピックヒントテキスト |
| `close_hover` | フローティングウィンドウの閉じるボタンのホバー塗り |
| `close_ink` | ホバーされた閉じるボタン上の×印 |

テーマは、意味を持つ色を設定しません。その色は、シミュレーションの判定色（正常、残り、切り込み過ぎ、未判定）、移動の種類（送り、早送り、垂直切り込み）、選択、境界の役割、ページの警告とエラーと欠落のテキストです。各色覚モード（ビューの設定）は、それぞれ独自の固定セットを持ち、各セットは、その色覚でもこれらの色を見分けられるように試験されています。そのようなキーを持つテーマファイルは"unknown token"（未知のトークン）で拒否されます。

## ジオメトリ（`geometry`、ポイント単位）

UI全体を大きく、または小さくするには、これらのサイズを変更しないでください。**Settings > Appearance > UI scale**（75 %から250 %）、またはCtrl+Plus、Ctrl+Minus、およびCtrl+0を使います。UIの尺度は、テキスト、アイコン、間隔をまとめて変更し、アプリは次の起動でもその尺度を使います。

| 設定 | 何を変えるか | 範囲 |
|---|---|---|
| `radius_widget` | コントロールとリボンセルのコーナーR | 0から12 |
| `radius_window` | ウィンドウのコーナーR | 0から24 |
| `radius_menu` | メニューとリストのコーナーR | 0から24 |
| `item_spacing_x`, `item_spacing_y` | 項目の間の間隔 | 0から32 |
| `button_padding_x`, `button_padding_y` | ボタンのパディング | 0から32 |
| `control_height` | 入力欄の最小高さ | 12から64 |
| `row_height` | ブラウザツリーの行の高さ | 12から64 |
| `cell_h` | リボンセルの高さ | 24から96 |
| `cell_w` | リボンセルの最大幅 | 24から96 |
| `glyph_px` | リボングリフの辺 | 8から64 |
| `font_label` | リボングリフの下のキャプション | 6から32 |
| `font_label_min` | セルに対して長すぎるリボンキャプションの最小サイズ。決して`font_label`より大きくはなりません。 | 6から32 |
| `font_caption` | リボングループのキャプション | 6から32 |
| `font_row` | ブラウザ行のラベル | 6から32 |
| `font_row_suffix` | ブラウザ行の接尾辞 | 6から32 |
| `ribbon_tab_h` | リボンタブ行の高さ | 12から48 |
| `ribbon_cell_top_gap` | タブ行からセルまでの間隔 | 0から24 |
| `ribbon_caption_gap` | セルの枠からキャプション行までの間隔 | 0から24 |
| `ribbon_caption_row_h` | キャプション行の高さ | 12から48 |
| `ribbon_bottom_gap` | キャプション行の下の間隔 | 0から24 |
| `tree_glyph_px` | ブラウザツリーのグリフの辺 | 8から64 |
| `tree_inset_x` | ブラウザツリーのルートの左インセット | 0から32 |
| `tree_indent` | ブラウザツリーの各レベルのインデント | 0から32 |
| `tree_eye_reserve` | ブラウザ行の表示/非表示の目のアイコンのために確保する幅 | 12から64 |
| `tree_pad_x`, `tree_pad_y` | ブラウザのヘッダーと行のパディング | 0から32 |
| `tree_suffix_gap` | ブラウザ行のラベルからその接尾辞までの間隔 | 0から32 |
| `tree_header_boost` | ブラウザヘッダーのフォントの追加サイズ | 0から12 |
| `highlight_stroke_px` | アクティブな罫線、行のハイライト、ドロップターゲットの線幅 | 0.5から8 |
| `window_margin` | フローティングウィンドウの端とその内容との間の余白 | 0から24 |
| `status_h` | 下部ステータスストリップの高さ | 16から64 |
| `ribbon_tab_pad_x` | リボンタブ名の両側の余白 | 2から32 |
| `ribbon_tab_gap` | 二つのリボンタブの間の間隔 | 0から24 |
| `ribbon_tab_stroke` | アクティブなリボンタブの下線の太さ | 1から8 |

リボンのボタンとグループラベルは、SolidCraftキットのリボンのサイズを使用します（#5889）。設定`cell_h`、`cell_w`、`glyph_px`、`font_label_min`、`ribbon_cell_top_gap`、`ribbon_caption_gap`、`ribbon_caption_row_h`および`ribbon_bottom_gap`はテーマファイルから引き続き読み込まれますが、リボンはそれらを使用しません。

加工ステップタブの設定`op_tab_h`、`op_tab_pad_x`、`op_tab_gap`、`op_tab_bottom_gap`、`op_tab_icon_px`、`op_tab_icon_gap`、`op_tab_radius`および`font_op_tab`は、もはや存在しません（#5962）。それらを含むテーマファイルは引き続き読み込まれます。CamCraftはそれらを無視し、それぞれを注記します。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28ja%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28ja%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
