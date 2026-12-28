+++
title = "AI エージェント（MCP）"
description = "AI エージェントに CamCraft を操作させる：セットアップ、実行モード、ツール、元に戻す操作、安全性。"
weight = 2
aliases = ["guide/mcp/"]
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

CamCraft には [Model Context Protocol](https://modelcontextprotocol.io)（MCP）サーバーが含まれています。これに接続した AI エージェントは、ウィンドウで作業する場合と同じ方法でジョブを作成できます。モデルのインポート、素材の設定、工具と加工ステップの追加、工具経路の生成と検証、NC プログラムのポスト出力、そして自身が行った操作の取り消しができます。エージェントが行う変更はすべて、ウィンドウが使うものと同じ、元に戻せるコマンドを実行するため、チェックと元に戻す履歴の動作は同一です。

## サーバーの起動

サーバーはコマンドラインツールの一部です。

```
camcraft-cli mcp
```

サーバーは標準入出力で JSON-RPC 2.0 を使い、一行につき一つのメッセージをやり取りします（MCP の stdio トランスポート）。そのため、stdout にはそれ以外は何も出力されません。通常は手動で実行しません。MCP クライアントが子プロセスとして起動し、通信します。

### 実行モード

| モード | 起動方法 | エージェントの操作対象 |
|---|---|---|
| **ヘッドレス** | `camcraft-cli mcp` | サーバーがメモリ上に保持する一つのドキュメント。ウィンドウはありません。 |
| **開いているアプリにアタッチ** | `camcraft-ui --mcp-port <port>` でアプリを起動し（または `CAMCRAFT_MCP_PORT` を設定し）、次にクライアントが `camcraft-cli mcp --connect 127.0.0.1:<port>` を実行します | 開いているウィンドウのドキュメントをリアルタイムで操作します。エージェントの作業を見ることができ、その各ステップはウィンドウの元に戻す履歴に記録されます。 |

アタッチモードは、指定しない限り無効です。アプリはループバックアドレス（127.0.0.1）のみで待ち受け、一度に一つのクライアントだけに対応し、既定では 300 秒間完全な行を送らないクライアントを切断します。アクティブな `--mcp-port` セッションも、別のクライアントが接続を待っている場合は、30 分後（`--mcp-idle-timeout` のほうが長い場合はその時間の後）に接続を譲ります。正常に切断する前にメッセージを送ったキュー内のクライアントは、引き続き待機中と数えます。TCP では、正常な切断と、応答を待つ書き込み側のハーフクローズを区別できないためです。ポート `0` を指定すると、空きポートが選ばれます。

アイドル時間を長くするには、`camcraft-ui --mcp-port 7777 --mcp-idle-timeout 1800` を指定します。`CAMCRAFT_MCP_IDLE_TIMEOUT` でも同じ値を指定できます。両方ある場合はオプションが優先されます。値には、64-bit 符号なし整数に収まる、負でない整数の秒数を使ってください。`0` を指定すると、UI リンクでの認証後も含め、アイドルによる期限切れが無効になり、30 分でのセッションの譲り渡しも無効になります。環境変数が空白の場合は、既定値が使われます。無効な値の場合は、名前付きのエラーを出して起動を中止します。UI リンクでは、引き続き五秒以内に有効な hello が必要です。行の制限、クライアントは一つという占有、シャットダウンの動作は変わりません。このオプションは stdio ブリッジではなく、アプリに指定してください。アプリが接続を閉じた場合、ブリッジは自動的には再接続しません。

<a id="setting-up-an-mcp-client"></a>

### MCP クライアントの設定

クライアントでは**ローカル stdio** サーバーを使ってください。クライアントが `camcraft-cli` を起動します。アプリの TCP アドレスを HTTP や SSE の URL として入力しないでください。アタッチモードでも、CLI を stdio ブリッジとして使います。

この手順は、v0.26.0 より後の CamCraft ソースと、リンク先のクライアントのドキュメントに照らして確認したものです。クライアントのメニューは変わることがあります。

#### インストールされた実行ファイルの場所を確認する

クライアントの PATH に依存するコマンド名だけの指定ではなく、フルパスを使ってください。アセットを含め、インストール一式をそのまま保ってください。

| OS とインストール方法 | CLI のパス | アタッチモード用のアプリのパス |
|---|---|---|
| macOS、アプリを `/Applications` に移動した場合 | `/Applications/CamCraft.app/Contents/MacOS/camcraft-cli` | `/Applications/CamCraft.app/Contents/MacOS/camcraft-ui` |
| Windows インストーラー、既定のユーザー単位フォルダ | `%LOCALAPPDATA%\Programs\camcraft\camcraft-cli.exe` | `%LOCALAPPDATA%\Programs\camcraft\camcraft-ui.exe` |
| Windows ポータブル版 zip | `<extracted folder>\camcraft-cli.exe` | `<extracted folder>\camcraft-ui.exe` |
| Linux DEB または RPM | `/usr/lib/camcraft/camcraft-cli`（`/usr/bin/camcraft-cli` というラッパーもあります） | `/usr/lib/camcraft/camcraft-ui`（`/usr/bin/camcraft` というラッパーもあります） |
| Linux tarball | `<extracted folder>/camcraft-cli` | `<extracted folder>/camcraft-ui` |

macOS では、アプリの場所が異なるとパスの先頭部分が変わります。Windows インストーラーの既定は、ユーザー単位のインストールです。**all users** モードでは、代わりに `%ProgramFiles%\camcraft` が提案されます。どちらのフォルダも変更できます。ショートカットのリンク先にある実際のフォルダを使ってください。`%LOCALAPPDATA%` や `%ProgramFiles%` は、クライアントのエントリに入力する前にフルパスに展開してください。表中のこれらの省略表記は、どのクライアントでも使える変数ではありません。ポータブル版のアーカイブはどこにでも展開できます。AppImage、Flatpak、Snap の場合は、そのパッケージの起動方法を使ってください。内部の実行ファイルが tarball と同じパスにあるとは想定しないでください。

Windows と Linux のフォルダでは、実行ファイルと同じ場所に `assets/posts` と `assets/machines` が必要です。macOS のバンドルでは、これらは `Contents/Resources/assets` の下にあります。インストールされた実行ファイルへのシンボリックリンクは、v0.25.0 以降でサポートされています。バイナリだけを**コピー**してもインストールにはなりません。コピーではこれらのアセットが見つからないためです。実行ファイルをフォルダの外に移動しないでください。

以下の例では macOS のパスを使っています。使用する前に、ご自分のインストール先のパスに置き換えてください。JSON では、Windows のバックスラッシュをエスケープします（例：`"C:\\CAM Tools\\CamCraft\\camcraft-cli.exe"`）。TOML では、`'C:\CAM Tools\CamCraft\camcraft-cli.exe'` のようなリテラル文字列ならバックスラッシュを二重にする必要はありません。JSON や TOML のコマンドの値の中に、シェルの引用符を入れないでください。

#### ヘッドレスとアタッチの選択

| クライアント | ヘッドレスの設定 | アタッチの設定 |
|---|---|---|
| Claude Code | 最後の引数を `mcp` にした `claude mcp add`（下に示します） | 同じコマンドで `mcp --connect 127.0.0.1:7777` を指定 |
| Claude Desktop | `mcpServers.camcraft` の JSON、`args: ["mcp"]` | 同じエントリで `args: ["mcp", "--connect", "127.0.0.1:7777"]` を指定 |
| Codex | `[mcp_servers.camcraft]` の TOML、`args = ["mcp"]` | 同じテーブルで `args = ["mcp", "--connect", "127.0.0.1:7777"]` を指定 |
| Cursor | `mcpServers.camcraft` の stdio JSON、`args: ["mcp"]` | 同じエントリで `args: ["mcp", "--connect", "127.0.0.1:7777"]` を指定 |

**アタッチ**モードでは、まずインストールしたアプリを起動します。macOS のターミナルでは次のようにします。

```sh
"/Applications/CamCraft.app/Contents/MacOS/camcraft-ui" --mcp-port 7777
```

Linux でも同じように、インストールしたアプリのフルパスを引用符で囲みます。Windows PowerShell では、呼び出し演算子と実際のパスを使います。例:

```powershell
& 'C:\CAM Tools\CamCraft\camcraft-ui.exe' --mcp-port 7777
```

このアプリは開いたままにしてください。クライアントの設定では同じポートを使います。接続中のほかのクライアントは切断してください。アプリが同時に接続を受け付けるのは一つだけです。ポート `0` を指定した場合は、選ばれたポートをアプリのログで確認し、以下の `7777` をそのポートに置き換えてください。ヘッドレスモードはアプリを必要とせず、開いているウィンドウのドキュメントや元に戻す履歴を共有しません。各ヘッドレスプロセスは、自身のドキュメントをメモリ上に保持します。プロセスの終了後も後の編集内容を残す必要がある場合は、プロジェクトを明示的に保存してください。

#### Claude Code

次のコマンドのうち**一つ**をシェルで実行します。`--` より前のオプションは Claude Code のもので、それより後のコマンドと引数は CamCraft のものです。ユーザースコープでは、エントリは `~/.claude.json` に保存され、すべてのプロジェクトで有効になります。

ヘッドレス:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp
```

アタッチ接続:

```sh
claude mcp add --transport stdio --scope user camcraft -- "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli" mcp --connect 127.0.0.1:7777
```

Windows では、引用符で囲んだ Windows の実行ファイルのパスを指定して、同じコマンドを使います。そのパスの前に `&` を付けないでください。起動するのは PowerShell ではなく Claude Code です。モードを切り替えるには、`claude mcp remove --scope user camcraft` で古いエントリを削除してから、もう一方の形式を追加します。新しい Claude Code セッションを開始してください。接続状態とツールの権限を確認するには、`claude mcp get camcraft` または `/mcp` を使います。[Claude Code の MCP リファレンス](https://code.claude.com/docs/en/mcp)を参照してください。

#### Claude Desktop

**Settings > Developer > Edit Config** を開きます。`camcraft` のエントリを既存の `mcpServers` オブジェクトに統合し、ほかのサーバーは残してください。

| OS | 設定ファイル |
|---|---|
| macOS | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| Windows | `%APPDATA%\Claude\claude_desktop_config.json` |
| Linux | `~/.config/Claude/claude_desktop_config.json` |

ヘッドレス:

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

アタッチ接続(アプリのリスナーを起動した後):

```json
{
  "mcpServers": {
    "camcraft": {
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

保存し、Claude Desktop を完全に終了してから、もう一度開きます。**Connectors** で CamCraft のツールを確認してください。CamCraft 自体には、Node.js や `npx` のラッパーは必要ありません。公式の[ローカルサーバー設定ガイド](https://modelcontextprotocol.io/docs/develop/connect-local-servers)を参照してください。

#### Codex

**一つ**のテーブルを `~/.codex/config.toml`(または独自の `CODEX_HOME` の下にある設定)に統合します。同じテーブルを二回宣言しないでください。信頼済みプロジェクトの `.codex/config.toml` にもこのエントリを記述できます。

ヘッドレス:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp"]
```

アタッチ接続:

```toml
[mcp_servers.camcraft]
command = "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli"
args = ["mcp", "--connect", "127.0.0.1:7777"]
```

新しい Codex セッションを開始します。`codex mcp list` は登録済みのサーバーを表示します。利用できるツールを確認するには、ターミナルクライアントで `/mcp` を使います。[Codex の MCP リファレンス](https://developers.openai.com/codex/mcp)を参照してください。

#### Cursor

プロジェクト内の `.cursor/mcp.json` を使うか、このコンピューター上のすべてのプロジェクトを対象にする場合は `~/.cursor/mcp.json` を使います。サーバーを既存のオブジェクトに統合してください。これらはローカルのエディター/CLI の設定であり、ホスト型の Cloud Agent の設定ではありません。

ヘッドレス:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp"]
    }
  }
}
```

アタッチ接続:

```json
{
  "mcpServers": {
    "camcraft": {
      "type": "stdio",
      "command": "/Applications/CamCraft.app/Contents/MacOS/camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7777"]
    }
  }
}
```

ファイルを保存します。Cursor の MCP 設定でサーバーを確認し、有効にして、必要に応じて再接続します。最初の確認の間は、ツールの承認を有効のままにしてください。[Cursor の MCP リファレンス](https://cursor.com/docs/context/mcp)を参照してください。

<a id="connection-diagnostics"></a>

#### 接続の診断

| 症状 | 確認と対処 |
|---|---|
| 実行ファイルが見つからない、`ENOENT`、またはプロセスが起動に失敗する | クライアントの環境からフルパスを確認してください。スペースは一つのコマンド文字列の中に収めます。Windows では `camcraft-cli.exe` を使います。ターミナルの PATH は、デスクトップクライアントの PATH と異なる場合があります。 |
| `no posts folder found` または `no machines folder found` | 完全なパッケージを復元してください。コピーしたバイナリではなく、インストールされた実行ファイルかシンボリックリンクを使います。ツール一覧が正常に表示されるだけでは、ポストのアセットがあることの証明にはなりません。 |
| `camcraft-cli: mcp --connect ...` が接続拒否を報告する | 先に `--mcp-port 7777` を付けてアプリを起動してください。ポートを一致させます。HTTP/SSE は設定しないでください。 |
| アタッチ接続のクライアントが待機状態になる、または切断される | もう一方のクライアントを切断してください。五分間のアイドルタイムアウトの後に再接続します。アプリのログとクライアントの MCP ログを確認してください。 |
| 設定を編集した後にツールが表示されない | JSON/TOML の構文を確認し、クライアントを再起動または再接続して、サーバーの状態と権限を確認してください。 |
| ツールがファイルパスを拒否する | メッセージに示された理由を読んでください。サーバーを実行しているコンピューター上の絶対パスを使います。アクセス権とツールの制限を確認してください。ライブ接続の `open_project` と `new_document` は、開いているドキュメントの置き換えを拒否します。アプリで File > Open または File > New を使ってください。テストを通すために拒否の条件を緩めないでください。 |

## エージェントができること

通常の流れは、`import_model`、`set_stock`、`add_tool`、`add_operation`、`generate`、`verify`、`post` です。クライアントの最初のメッセージに対するサーバーの応答でも同じことが示され、`get_job` はいつでもドキュメント全体を返します。現在の正式なツール一覧は、クライアントの `tools/list` 呼び出しが返す内容です。以下のグループは、現在の `main` にあるツールです。

| 分野 | ツール |
|---|---|
| ドキュメントと履歴 | `open_project`, `new_document`, `list_documents`, `activate_document`, `close_document`, `save_project`, `get_job`, `get_selection`, `set_units`, `set_planner`, `undo`, `redo` |
| ヘルプ | `list_tips` |
| モデル、モデルグループ、共有ジオメトリ | `import_model`, `duplicate_model`, `move_model`, `align_model_to_z_plane`, `repair_model`, `set_part_axes`, `lay_part_on_points`, `lay_part_on_face`, `align_part_cylinder`, `turn_part`, `delete_model`, `set_model_link`, `model_brep`, `list_threads`, `detect_threads`, `replace_threads`, `restore_threads`, `vouch_model_fidelity`, `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group`, `remove_model_from_group`, `move_model_group`, `rotate_model_group`, `create_shared_geometry`, `rename_shared_geometry`, `delete_shared_geometry`, `list_shared_geometries` |
| DXF と SVG の輪郭 | `import_dxf`, `import_svg`, `move_dxf_profile`, `move_profile_chains`, `split_profile` |
| 彫刻テキスト | `insert_text` |
| クイック加工ステップ(寸法指定の形状) | `add_sketch_recipe`, `edit_sketch_recipe`, `add_quick_op` |
| 輪郭フォントのテキスト(閉じた形状) | `insert_outline_text` |
| 段取りとワーク原点オフセット | `add_setup`, `finish_setup_guide`, `activate_setup`, `set_wcs`, `set_wcs_from_features`, `set_wcs_circle_centre`, `place_setup_origin`, `set_work_offset`, `set_setup_probe_work_offset`, `load_machine`, `set_workholding_max_rpm`, `set_sheet_job`, `set_part_in_spindle`, `set_table_station`, `get_setup_trunnion`, `set_setup_trunnion`, `set_stock`, `fit_stock`, `set_raw_stock_only`, `set_setup_stock_source`, `get_setup_incoming_stock`, `set_operation_setup`, `reorder_setup`, `delete_setup`, `set_program`, `set_setup_post`, `set_wcs_flip`, `edit_machine`, `get_rotary_stack`, `set_setup_nose_to_axis`, `set_setup_wcs_from_pivot` |
| 治具とワーク固定 | `add_fixture`, `remove_fixture`, `move_fixture`, `locate_part`, `get_fixture_findings`, `confirm_fixture_gap`, `get_fixture_clearance`, `set_fixture_clearance_threshold`, `set_fixture_fixed`, `add_builtin_vise`, `set_vise`, `seat_fixture`, `add_mod_vise_pair`, `set_mod_jaw`, `refit_mod_vise`, `add_accessory`, `set_accessory`, `add_fixture_plate`, `set_fixture_plate`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`, `turn_fixture`, `import_dxf_fixture`, `set_fixture_profile`, `derive_fixture_profile`, `get_fixture_profile`, `export_fixture_dxf` |
| 工具とホルダ | `list_tool_catalog`, `add_tool`, `set_tool`, `import_tool_library`, `export_tool_library`, `list_holder_library`, `set_tool_holder`, `get_tool_cutter_profile`, `set_tool_cutter_profile`, `set_tool_cutter_params`, `edit_tool`, `delete_tool`, `duplicate_tool`, `rename_tool`, `import_tool_holder_dxf`, `export_tool_holder_dxf`, `convert_tool_step_to_profile` |
| 材料と切削データ | `set_work_material`, `set_stock_material`, `suggest_cutting_data`, `apply_cutting_data` |
| 段取りシート | `export_setup_sheet_pdf` |
| シミュレーションジョブ | `export_sim_job` |
| 工具ボディと番号 | `set_tool_number`, `get_tool_body`, `set_tool_body`, `set_lathe_tool_body`, `attach_tool_body_piece`, `remove_tool_body_piece`, `set_lathe_insert_zone`, `clear_tool_body` |
| 工具の構成部品とアセンブリ | `list_tool_components`, `get_tool_assembly`, `set_tool_assembly`, `create_indexable_mill`, `upsert_tool_component`, `set_tool_component_mesh`, `delete_tool_component`, `sync_tool_component`, `save_library_component`, `delete_library_component`, `edit_user_holder`, `export_holders`, `import_holders`, `convert_tools_to_components` |
| 加工ステップ | `list_operation_types`, `add_operation`, `face_to_size`, `edit_operation`, `delete_operation`, `rename_operation`, `reorder_operation`, `add_program_entry`, `edit_program_entry`, `set_operation_coolant`, `set_operation_suppressed`, `get_thread_infeed`, `set_thread_infeed`, `mark_operation_reviewed`, `electrode_from_faces`, `save_cut_recipe`, `list_cut_recipes`, `rename_cut_recipe`, `delete_cut_recipe`, `apply_cut_recipe` |
| パターンフォルダ | `create_pattern_folder`, `edit_pattern_folder`, `set_pattern_members`, `set_pattern_instance_enabled`, `delete_pattern_folder` |
| 数値指定の穴パターン(モデルなし) | `add_hole_pattern` |
| シートネスティング(状態を持たないレイアウト) | `nest_sheet` |
| ピックした穴一つの穴リストへの追加と削除 | `add_picked_hole`, `remove_picked_hole` |
| ピックした一つの平らな面から、平面系加工ステップの傾斜平面(3+2)を設定 | `set_tilt_from_face` |
| ジオメトリのピック | `list_features`, `get_operation_geometry`, `set_operation_geometry`, `set_operation_area`, `get_operation_do_not_touch`, `set_operation_do_not_touch`, `detect_holes`, `detect_pockets`, `pick_in_box`, `measure`, `pick_sheet_tab`, `list_sheet_tabs` |
| 生成、検証、ポスト | `generate`, `verify`, `get_sheet_report`, `render_stock`, `get_post_options`, `set_post_options`, `list_posts`, `select_post`, `preview_post`, `save_post_script`, `post`, `get_readback` |
| Agie の公称値検査 | `create_agie_inspection`, `export_agie_inspection` |
| プローブ測定値のインポート | `import_probe_results` |

ドキュメントタブのツールは、アタッチ接続したライブウィンドウでのみ動作します。`list_documents` は固定の ID を返し、アクティブなタブを示します。`activate_document` と `close_document` は、ポストの実行中と、ポストの停止処理が完了するまでの間は、実行を拒否します。ほかの MCP ツールはアクティブなタブを対象にします。GUI でのタブの切り替えは、エージェントには通知されません。保留中の作業は、そのタブが再びアクティブになるまで待機します。

共有ジオメトリは、名前を付けたピックのリストで、将来は複数の加工ステップで共有できるようになります。現時点では、加工ステップを共有ジオメトリにリンクすることはできません。`create_shared_geometry` は `picks`(部品モデルまたは DXF の輪郭上の `list_features` の ID。完全に重複するものは除かれます)と省略可能なラベルを受け取り、ジオメトリに固定の `GeometryN` キーを付けます。名前変更と削除のツールは、キーまたはラベルを受け取ります。名前を変更してもキーとピックは維持されます。削除してもモデルには影響せず、元に戻すとピックも復元されます。各変更は、元に戻す操作一回分です。不正なピック、空のラベルや使用済みのラベル、不明な名前は、該当するものの名前を示して拒否され、何も変更されません。`list_shared_geometries` は読み取り専用です。共有ジオメトリはプロジェクトファイルに保存されます。共有ジオメトリを含むプロジェクトは、古いビルドでは開けません。

`list_tips` は、ヘルプのヒントをデータとして返します。読み取り専用で、ドキュメントも元に戻す履歴も変更しません。同じ四つのヒントはウィンドウの **Help > Tips** にもあり、スタートページでは通常の操作の下にヒントを一つ表示できます。生成、インポート、AI の作業、素材の事前計算の実行中は、スタートページのヒントは非表示になります。**Don't show again** の設定はユーザーごとの環境設定に保存されます。**Help > Tips** は引き続き利用でき、スタートページのヒントを元に戻せます。**Show me** は、ヒントのガイドページを開きます。

`finish_setup_guide` は、一回の呼び出しで新しい段取りを作成します。省略可能な `builtin` または `path` で段取りに専用の機械を指定し、省略可能な `post`(`list_posts` の組み込みポスト名)で専用のポストプロセッサを指定します。`post` を省略すると、ドキュメントのポストに従います。ポストを設定する呼び出しは、ポストのほかの変更と同じく、先に確認を求めます。

`list_operation_types` は、各加工ステップ種類のパラメーターと、その型と既定値を返します。`list_tool_catalog` と `list_holder_library` は、エージェントが追加できる組み込みの工具とホルダを返します。`list_tool_catalog` はフィルターを受け取ります。`kind`(例: `"drill"`)、mm 単位の `min_diameter` / `max_diameter` の範囲、`query`(名前に含まれる文字列)、短い行にする `compact: true` です。カタログ全体は長すぎるため、AI チャットパネルの応答の上限に収まりません。

`import_model` は、初回のインポート時と更新時に、`source` と、モデルのリンク先ファイルの `path` および `sha256` を応答します。SolidCraft の `.sc` ファイルと `.solidcraft` ファイルを受け付けます。更新では `changes` も返し、そのモデルの加工ステップを要再生成の状態にします。生成もポストも行いません。`set_model_link` は、AI Chat パネルがローカルモデルに送るコアツールセットに含まれます。

`turn_part` は、Setups ページの回転の行と同じように、段取りの部品を回転します。`deg` は X、Y、Z まわりの三つの角度です。部品は、モデリングされたままの向きを基準にその角度**へ**回転します。`by: true` を指定した場合は、現在の向きからその角度**だけ**回転します。`pivot` は、ワーク座標系の原点にある部品上の点を固定する(`wcs_origin`、既定)か、部品の境界の中心を固定します(`part_centre`)。`setup` で段取りを指定します。指定しない場合は、アクティブな段取りが使われます。一回の呼び出しは、元に戻す操作一回分です。不明な段取り、三つの数値でない `deg`、そのほかの pivot の値、部品のない段取り、何も変わらない回転は、該当するものの名前を示して拒否されます。

`add_operation` と `edit_operation` は、`list_operation_types` が一覧表示する二つの語 `entered_tool` と `previous_operations` のどちらを指定した `rest.source` も受け付けます。rest グループにないキー(`rest.previous_tool` など)は、これまでどおり、そのキー名を示して拒否されます。

`Drill` の加工ステップでは、`top_z` は穴あけ固定サイクルの R 平面です(早送りが終わって切削送りが始まる位置で、穴の口元ではありません)。新しい `Drill` では、`top_z` の既定値はモデル上面の 2 mm 上です(`add_hole_pattern` の場合は素材上面の 2 mm 上)。`top_z` を穴の上面に設定しても、生成とポストは実行され、`R plane on hole top:` の注記が付きます。

`Contour` の加工ステップでは、`add_operation` と `edit_operation` は、省略可能な `finish`(`{ "allowance": number >= 0, "passes": 1..=64, "spring_passes": 0..=4 }`、既定値は `0.25`、`1`、`0`)と `finish_feed`(正の mm/min 値)を受け取ります。`"finish": {}` を渡すと、仕上げの一連の動作が既定値で有効になり、`"finish": null` を渡すと削除されます。`"finish_feed": null` は送りの上書きを解除し、仕上げパスとスプリングパスは `feed` を引き継ぎます。どちらのキーも、省略すると現在の値が維持されます。

`add_accessory` は、ソフトジョー用の `preset` を受け取ります。九種類の標準サイズのいずれかです([ワーク固定](@/guide/set-up/workholding.md)を参照)。`add_accessory` と `set_accessory` は、ソフトジョー用の `bolt_centres`、`screw`、`material` を受け取ります。`null` を指定すると、ボルト中心またはねじが解除されます。不明なプリセット、ほかの種類のアクセサリーへの `preset` の指定、不明な材料は、該当するものの名前を示して拒否されます。

### ツールリファレンスとローカルモデル用プロンプト

`camcraft-cli mcp reference` は、すべてのツールの引数と完全な説明を含む Markdown のテーブルを出力します。`tools/list` と同じテーブルを読み込むため、内容が古くなることはありません。`camcraft-cli mcp prompt` は、ローカルモデル（たとえば Ollama、LM Studio、`llama-server` 経由で使うもの）向けの簡潔なプロンプトを出力します。内容は作業ルールと、それに続くツールごとに一行の説明です。AI Chat パネルの Local Prompt-JSON プリセットは、同じルールを送信します。

### 位置合わせと原点

`align_part_cylinder` は、`list_features` から取得した円筒壁の `pick` を受け取ります。`target: "x"`、`"y"`、`"z"` のいずれかを選びます（既定は Z）。省略可能な `flip` は軸を反転し、`angle_deg` は位置合わせした部品を軸まわりに回転します。これで変わるのは部品の位置合わせであり、ワーク座標系ではありません。

`place_setup_origin` は、ワーク座標系の回転を維持します。`source` を `model_box` または `stock_box` に設定し、`point: "corner"` または `"centre"` を指定します。フィーチャー上に配置するには、`source: "vertex"` と頂点の `pick` を使います。どちらのツールも、名前を指定した `setup` を受け付けます。省略すると、アクティブな段取りが使われます。それぞれの変更は、元に戻すの一ステップになります。

### ポストのオプション

`get_post_options {}` は、ドキュメントのオプションを読み取ります。名前を指定した段取りについて、解決後のオプションと `follows_document` の状態を読み取るには、`setup` を指定します。`set_post_options` も同じように対象を明示して指定します。`setup` を指定しなければ、別の段取りがアクティブであっても、ドキュメントが変更されます。省略した項目は、現在の値のままです。

たとえば、`set_post_options {"setup":"Finish","per_op":true}` は Finish に独自のオプションを設定します。`set_post_options {"setup":"Finish","follow":true}` は、Finish をドキュメントに従う状態に戻します。`follow: true` をオプション項目と組み合わせないでください。オプションには、`skip_stops`、`per_op`、`threading`（`g32` または `g76`）、`end_units`（`leave`、`inch`、`mm`）、`smoothing`、`between_setups`、`explain` があります。指定できる値については `tools/list` を参照してください。

`detect_holes` は、作成しない穴を `skipped` フィールドで報告します。各穴が加工ステップになったと考える前に、このフィールドを確認してください。拒否された中ぐり（Bore）が、通知なしにドリル（Drill）に置き換えられることはありません。`model` を使うと、各穴には `floor` があります。値は `through`、`confirmed`、または `unresolved`（出口が空中にあり、底ではない）です。

### 外部 NC シミュレーション

`simulate_gcode` は、ローカル stdio 上のヘッドレス MCP で利用できます。サーバーの作業ディレクトリ以下にある、信頼できるローカルの UTF-8 通常ファイルを指定してください。パスのチェックは、信頼できる入力を前提とした取り決めです。チェックからファイルを開くまでの間に、ディレクトリエントリが変わる可能性があります。ファイルの上限は 16 MiB、パーサーの処理上限は 100,000 移動です。固定サイクルは、実行前に展開後の推定量で数えます。`path` と、最初の移動のワーク座標系における実際の `initial_position_mm` を `[X, Y, Z]` として渡します。プログラムの工具番号をドキュメントの工具に割り当てるには、`tool_map` を使います（例: `{"7":"EM-0400-2FL"}`）。それ以外の T 番号には、ドキュメントの工具番号が使われます。名前を指定した段取りを選ぶには `setup` を指定し、省略するとアクティブな段取りが使われます。`dialect` の既定値は `rs274` です。対応しているフライス加工の ISO G コード方言については、`tools/list` を参照してください。PICOMAX Klartext は、このツールの対象外です。

応答には、セクション数と移動数、サンプリングした素材、および段取りに目標形状がある場合は偏差が含まれます。指摘事項には、可能な場合はソースの行番号が付きます。プログラム全体に関わる問題と注記は、ソース行がないチェックや、実行できなかったチェックについて説明します。治具は、`verify` と同じく閉じたメッシュで判定されるため、工具は万力のすき間を通り抜けることができます。閉じたメッシュのない治具は、バウンディングボックスで判定されます。このレポートは、ドキュメントと生成済みの加工ステップを変更しません。

### ポストスクリプト

`list_posts {}` は、内蔵ポストとユーザーの `.cps` ファイルを一覧表示します。各行には、対応する機械の種類、プログラムの単位、ファイル拡張子、宣言されているオプションが示されます。`select_post {"post":"Haas"}` は、ドキュメントのポストを選択します。これは元に戻すの一ステップです。カスタムスクリプトの場合は `.cps` のパスを指定し、既定のポストに戻す場合は `null` を指定します。

`preview_post` はスクリプトを実行し、ファイルを書き出さずにプログラムのテキストを返します。`source` または `path` と、`sample`（`Facing`、`Contour`、`Pocket`、`Drilling`）を指定します。ドキュメントの加工ステップと、それらに装着された機械を使うには、`sample` を省略します。`machine` は、サンプルの場合にのみ指定します。スクリプトエラーの場合は、`ok: false` と、一から数えたエラー行が返されます。`findings` には、`verify` の指摘と同じ形式で警告が入ります。

プログラムゲートまたは警告が `post` または `preview_post` を拒否した場合、応答はそのテキストを保ったまま、構造化された内容を追加します。内容は `reason`（同じテキスト）と、`verify` の指摘と同じ形式の `findings` です。書き出された `post` は、自身の警告を `findings` に一覧します。

`save_post_script {"file":"my-post","source":"..."}` は、`CAMCRAFT_POSTS` の下、またはユーザーデータフォルダの `camcraft/posts` の下に保存します。ディレクトリを含まない単純なファイル名を指定してください。既存のファイルを置き換えるには、`"overwrite": true` を使います。起動中のアプリは、ポストを保存または選択する前に確認を求めます。保存を有効にするには、ヘッドレスサーバー（`camcraft-cli mcp`）を `--allow-post-save` を付けて起動します。

`get_readback {}` は、ファイルを書き出さずに、ドキュメントに装着されたポストを実行します。対応している座標系であれば、内蔵の Heidenhain Klartext ポストが出力する一つのプログラムをチェックできます。参考情報のレポートには、`verdict`、`blocks_post`、`findings`、および省略された指摘事項の数（`more`）が含まれます。各指摘事項には、ルール、重大度、プログラムの行または `null`、メッセージが示されます。対応していない出力の場合、判定は `not-checked` となり、レポートに理由が示されます。ポストがプログラムを拒否した場合、ツールはその拒否を返します。`post` の応答には、ポストの上書き指定を使った場合も含め、書き出したプログラムの `readback` レポートが含まれます。

<a id="agie-nominal-inspection"></a>

### Agie の公称値検査

アクティブな段取りに Classic 2S テンプレートを装着します。10 mm の基準ボックスの上面に DXF を配置し、その上面にワークの Z 原点を設定します。`list_features` を使って、閉じたチェーンを特定します。その ID、図面名、加工ステップ名、0.25 mm のワイヤ工具、3 mm の穴の中心を `create_agie_inspection` に渡します。開始座標は、ミリメートル単位のワールド XY です。この加工ステップには加工条件がなく、保存して再び開くことができます。

保存した加工ステップの名前と新しいディレクトリを指定して、`export_agie_inspection` を呼び出します。ディレクトリ名の最後の部分が、大文字の DOS ファイル名（拡張子を除く部分）になります。CLI で同じことを行うには `camcraft-cli export-agie-inspection <project.cc> <operation> <new-directory>` を使います。デスクトップ版の作成フォームは、**Setup → Post → Agie nominal inspection** にあります。**Export Agie inspection setup** を使うには、保存した加工ステップを選択します。

ISO 形状をインポートし、スクリプトのインポート中は SBR を SBL と同じ場所に置いておきます。新しいピースを作成し、作業ステップがゼロであることを確認します。素材の実際の XY は不明なため、ネイティブのピースの長さと幅はゼロです。輪郭には、プロジェクトのワーク基準が使われます。素材の実際の Z と、ストロークリミットの記載がない機械のストロークは、未検証のままです。この作業（work）では、制御器の既定の垂直リードが選択されます。保持方法、実際のアプローチ経路と退出経路、実際に適用される放電加工の設定は、未検証のままです。

オフラインの Classic 2S では、作業（work）の形式チェックでテクノロジーが未定義と報告されます（`Technologie: te definiëren`）。ピース全体をチェックすると、寸法が小さすぎることも報告されます（`Dimensions X, Y, Z: Waarde te laag`）。これは、検査用ピースでは不明な長さと幅がゼロとして記録されるためです。

### シミュレーションジョブ

`export_sim_job` は、一つの段取りのシミュレーションジョブを、新規または空の `directory` に書き出します。プロジェクトに段取りが複数ある場合は、`setup` が必要です。これは [`camcraft-cli sim-job`](@/guide/automate/cli.md#export-a-sim-job) と同じエクスポートで、リンク先には出力されるファイルと拒否される条件が記載されています。ドキュメントは変更されません。

### 工具管理ライブラリと機械の工具テーブル

`import_tool_library` と `export_tool_library` は、ネイティブの `.camtools` ファイルに加えて、Tormach PathPilot の `.csv` 工具テーブルと Hurco WinMax の `.TCM` ライブラリを扱えます。必要に応じて、`format`（`"auto"`、`"camtools"`、`"pathpilot"`、`"hurco"` のいずれか）と `units`（`"mm"` または `"inch"`。制御装置のテーブルでは、既定でドキュメントの単位）を渡します。Hurco の `.TCM` エクスポートは、工具ホルダにゲージ長の指定がない工具（描いた輪郭、読み込んだボディ、構成部品のスタック）を拒否します。そのような工具は `.camtools` にエクスポートしてください。項目の対応関係と拒否される条件については、[工具と工具ライブラリ](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax) を参照してください。

### 工具の構成部品とアセンブリ

刃先交換式の工具は、ホルダまたはアダプタ、インサート座を持つカッタボディ、インサートという構成部品から組み立てることができます。`list_tool_components` は、内蔵の構成部品、ユーザーの構成部品ライブラリ、ドキュメントの構成部品を一覧表示します。`compatible_with` を指定すると、指定した構成部品に適合するもの（たとえば、あるインサートを取り付けられるカッタボディ）だけに絞り込みます。`set_tool_assembly` は、ドキュメントの構成部品を工具に積み重ねます。工具の直径、コーナー半径、ホルダのボディは、この積み重ねから決まります。`get_tool_assembly` は、積み重ねの内容を読み取ります。`upsert_tool_component` は共有の構成部品を編集し、その構成部品から組み立てたすべての工具が、元に戻すの同じ一ステップで変更されます。`set_tool_component_mesh` は、STEP、STL、OBJ のファイルから構成部品にボディを与えます。ボディは、主軸や旋盤のボディと同じように、取り付けフレームによって配置されます。`edit_user_holder` は、ホルダフォームと同じように、ホルダを形状（テーパ、クランプ、穴、ゲージ長、先端、最大直径）で編集します。これは元に戻すの一ステップです。`sync_tool_component` は、構成部品のライブラリ側のコピーをドキュメントに取り込みます。`save_library_component` と `delete_library_component` は、ユーザーの構成部品ライブラリのファイルを変更します。これらはファイルの編集であり、元に戻すことはできません。内蔵の構成部品は読み取り専用です。

### バックグラウンド生成とキャンセル

**Headless** モード（`camcraft-cli mcp`）では、`generate` はバックグラウンドのワーカースレッドで実行されます（名前を指定しない `generate {}` の場合は、プログラムの順序で一度に一つの加工ステップを処理し、すでに最新のものや、順番が来る前に削除されたものはスキップします）。接続モード（`--connect`）は、引き続き同期で動作します。

拒否された加工ステップがあっても、名前を指定しない `generate` は停止しません。後続のすべての加工ステップは引き続き生成され、アプリと同じように、各生成は実際に元に戻せる一つのステップになります。その後、呼び出しはエラーを返します。このエラーには、拒否された各加工ステップの名前がプログラムの順序で一行ずつ示され、最後の行 `generated: A, B` に、実際に生成された加工ステップが示されます。名前を指定した `generate` は、状態に関係なく、指定した加工ステップを再生成します。スクリプトの `cam.generate()` も同じように動作します。最新かどうかに関係なく、すべての加工ステップを再作成するには、[すべて再生成](@/guide/automate/mcp-regenerate-all.md) を参照してください。

ヘッドレスの `generate` ワーカーの実行中は、次のようになります。

- その他の呼び出しはセッションスレッドで直ちに応答するため、JSON-RPC の応答は、要求の順序とは異なる順序で届くことがあります（`id` で対応付けます）。
- `get_job` は、現在のドキュメントを直ちに読み取り、ワーカーが完了して工具経路を反映する（`"ok"`）まで、加工ステップの現在の状態（`"never"` または `"stale"`）を報告します。
- `save_project` は直ちに応答し、まだ反映されていない工具経路を含めずに、現時点のドキュメントを書き出します（読み取り専用と古いファイルに関する通常の `overwrite` ルールは、引き続き適用されます）。
- ワーカーの実行中は、二つ目の `generate` は拒否されます。キャンセルしたワーカーがまだ停止処理中の間も同様です（`generate: another generate is running (<name>) - wait for its worker to finish`）。
- ワーカーの実行中は、`open_project` と `new_document` は拒否されます（`open_project: refused while generate runs (<name>) - wait for its worker to finish`）。
- ワーカーの実行中に対象の加工ステップを編集したり、元に戻したりすることはできます。ただし、ワーカーが完了すると、CamCraft は加工ステップとキャッシュされた工具経路が処理開始時に取り込んだ内容と一致するかを確認します。変更されていた場合、結果は破棄され、`generate` はエラーを返します（`generate: <name> - discarded: the operation changed while it generated - generate it again`）。
- ワーカーの実行中に対象の加工ステップを削除すると（`delete_operation`、その追加操作の `undo`、または名前の変更）、生成は停止します。削除を行った呼び出しが先に応答します。続いて `generate` がすぐにエラー（`generate: <name> - stopped: the operation was deleted or renamed while it generated`）を返し、未処理のまま残すキュー内の加工ステップを `not generated: A, B` の行で示します。ワーカーは下記の方法でキャンセルされ、次のキャンセルポイントに達した時点でスロットを解放します。
- JSON-RPC 通知 `notifications/cancelled` を `{ "requestId": <id> }` とともに送信すると、該当するヘッドレスの `generate` がキャンセルされます。キュー内の残りの加工ステップは消去され、この通知にもキャンセルされたリクエスト ID にも応答は送られません。処理中の結果は、ドキュメントや元に戻す履歴に一切影響を与えずに破棄されます。対応しているジェネレータは協調的にキャンセルを確認して早めに停止し、ワーカースロットを解放します。確認するタイミングは、3D ポケットのラダーと等高線リングでは各 Z レベル、ラスタ系（Parallel、Scallop、Blend、Swarf）では次のライン、Morph ロフトでは次のレベル、Pencil パスと Corner パスでは次のエッジまたは連続区間、検証機能のシャンクとホルダのチェックでは各切削高さ、そして生成ジョブの開始時と残り加工処理後の区切りです。キャンセルされたジェネレータは工具経路を返しません。その他のパスは現在のステップを完了してからスロットを解放するため、しばらくの間、二つ目の `generate` が拒否されることがあります。標準入力が EOF になると、サーバーはキャンセルされていない実行中のワーカーが完了して応答を書き込むのを待ってから終了します。

### シートネスティング

`nest_sheet` は 2D 部品を長方形のシート上に配置し、そのレイアウトをステートレスな提案として返します。内容は、シートごとの配置、個数と歩留まり、配置できなかった部品とソルバーが示す理由です。各配置には `tx`、`ty`、`angle_deg`、`mirrored` が示されます。これらは次の順序で適用します。`mirrored` が設定されている場合は X をミラーし（`x` を `-x` にする）、次に部品座標の原点を中心に `angle_deg` だけ反時計回りに回転し、その後 `tx` と `ty` だけ移動します。90 度または 270 度のミラーされた部品では、順序が異なると位置も異なります。

## セッション例

各呼び出しは `tools/call` です。以下の応答は省略して示しています。

1. `import_model { "path": "bracket.step" }` - モデルがドキュメントに追加されます。
2. `set_stock { "box": { "dx": 100, "dy": 60, "dz": 25 } }` - アクティブな段取りの素材です。直方体または円柱は、段取りにある直方体または円柱の素材の位置を維持します（例えば `fit_stock` の後）。配置を指定するには `origin`（[x, y, z]、mm）を指定します。素材がまだない段取り、またはモデルから作成した素材を持つ段取りでは、原点から始まります。モデルから作成した素材はそのモデルの位置に置かれ、`origin` は拒否されます。
3. `add_tool { "catalog": "<a name from list_tool_catalog>" }` - 工具がドキュメントに追加されます。
4. `list_operation_types {}`、次に `add_operation { "kind": "Pocket", "tool": "<tool name>", "source": "bracket" }` - その種類の既定値が設定された加工ステップです。まだ生成されていません。
5. `generate {}` - 最新でないすべての加工ステップの工具経路を生成します。
6. `verify {}` - 加工ステップごとの検出事項と、プログラム全体のポスト可否判定です。`"ok"` が true になるのは、ポスト出力が書き出される場合のみです。
7. `post { "output": "bracket.nc", "post": "<built-in post name or .cps path>" }` - 書き出されたファイル名、または拒否の理由です。
8. `undo {}` - 結果が意図したものでない場合に、直前の変更を取り消します。

## AI Chat パネル

ウィンドウには、アプリを離れずに AI モデルと対話できるドックペインがあります。**View > Panels > AI Chat** から開くと、プロパティの横に表示されます。外部エージェントと同じ MCP ツールを呼び出すため、すべての編集は、同じチェックを受ける、元に戻せるコマンドです。

このペインで利用できる機能:

- **Provider** と **Model**。プロバイダは Anthropic (Cloud)、OpenAI (ChatGPT models)、Gemini (Cloud)、Offline local (Ollama)、Local Prompt-JSON、Local Q&A (Read-Only) です。**Choose model** はプロバイダのモデルを一覧表示します。その下の行には、プロバイダがどこで動作するか、モデルに何ができるかが表示されます。
- **Offline only** は、何かが送信される前に、すべてのクラウドプリセットを拒否します。
- **Attach selection** は、現在の選択内容をプロンプトと一緒に送信します。チェックを入れるまではオフです。**Attach screenshot** は無効です。ペインには、ビューポートのスクリーンショット取得は利用できないと表示されます。
- **Send** と **Cancel** を備えた **Prompt** ボックス。モデルが呼び出した各ツールは、状態を示すカードとして表示されます。
- ツールを使えるモデルは、ほとんどのツールを直接実行します。ただし、ポスト出力をするツール、何かを削除するツール（各 `delete_` ツール）、ドキュメントを置き換えるツール、ファイルを読み書きするツール（`path` または `output` を含むすべての呼び出し）、または機械、ポスト、トラニオン、シートジョブ、部品の主軸取り付けモード、ワーク固定の定格を変更するツールについては、先に確認を求めます。例: **post**、**open_project**、**save_project**、**import_model**、**import_tool_library**、**export_tool_library**、**load_machine**。ツールを使えないローカルモデルと **Local Prompt-JSON** は、ドキュメントを変更するすべてのツールの前に確認を求めます。**Local Q&A (Read-Only)** はツールを一切実行せず、バナーを表示します。確認の表示には **Confirmation required**、ツールとその引数が示され、**Allow** と **Deny** があります。Deny を選ぶと、ユーザーが拒否したことがモデルに伝えられます。
- **Undo Turn** は、一回のチャットターンで行われたすべての変更をワンクリックで元に戻します。その後に手動で編集すると無効になり、実行は拒否されます。

ネイティブのデスクトップ版ペインは、クラウドプロバイダとローカルの Ollama に接続します。キーは、まず環境変数から取得され、なければパネルの **Set API key...** を使って OS のキーチェーンから取得されます。パネルのローカルプリセットはすべて Ollama を使用し、パネルにはエンドポイントの入力欄はありません。プロバイダのセットアップ、外部クライアント、現時点の制限、四つの CAM 作業例については、[CamCraft で AI を使う](@/guide/automate/ai.md)を参照してください。

## 元に戻すとやり直し

変更を行う各ツールは、それぞれが元に戻す操作の一ステップになります。`undo` / `redo` は Ctrl+Z / Ctrl+Y と同じ履歴をたどります。アタッチモードでは、これは開いているウィンドウの履歴なので、エージェントのステップを手動で元に戻すことができ、エージェントもあなたのステップを元に戻すことができます。

## 拒否

依頼された処理を実行できないツールは、ツール名と理由を示すエラー（例: `edit_operation: ...`）を返し、ドキュメントは変更されません。ツールが認識しない引数は、無視されるのではなく拒否されるため、入力ミスが「完了」と解釈されることはありません。理由はウィンドウに表示されるものと同じです。[拒否メッセージの読み方](@/guide/reference/refusals.md)を参照してください。予期しない内部障害は捕捉され、拒否として報告されます。セッションは終了しません。

最後に開いた、または保存したファイルへの `save_project` による上書きは、セッションがそのファイルを開いた、または保存した後にディスク上のファイルが変更されていた場合、拒否されます。例えば、二つ目の CamCraft ウィンドウ、`git pull`、または共有フォルダを使う同僚がそのファイルを書き換えた場合です。エラーにはファイル名が示されます。別のパスに保存するか、`overwrite: true` を指定してツールをもう一度呼び出し、ファイルを置き換えてください。ウィンドウでは、同じ場合に「保存」を実行すると確認が表示されます。

一部の編集は、拒否されずに、最上位の `warning` フィールドを付けて成功します。**2D Pocket** では、`generate` が切削する正確な領域（工具半径と `stock_to_leave` を差し引いた後）の内側に工具を置ける位置がない場合、`add_operation`、`edit_operation`、`set_tool`、`set_operation_area` の応答に `"warning"` が含まれ、`generate` がその領域を工具より狭いとして拒否することを警告します。これに対して、**Slot** の `edit_operation` で `width`、`stock_to_leave`、または `floor_radius` のいずれかを変更した結果、工具が `width - 2 * stock_to_leave` より幅広くなる場合は、警告ではなく拒否となり、ドキュメントは変更されません。

## 安全

エージェントには、あなたと同じルールが適用されます。`verify` はポスト出力を妨げる要因を報告し、`post` は、加工ステップが古い場合、加工ステップ自体のチェックで安全でない点が見つかった場合、シミュレーションで切り込み過ぎが検出された場合、または機械の制限を超えた場合に、理由を示して拒否します。エージェントがこれらのチェックを省略する方法はありません。ポスト出力したプログラムは、これまでどおりの方法で確認する必要があります。G コードビューアで内容を確認し、材料を切削する前に機械上で検証してください（空切削、シングルブロック、送りオーバーライドを下げる）。[ポスト処理](@/guide/check-and-post/posting.md)を参照してください。

<a id="first-check"></a>

## 最初の確認

最初に、クライアントの CamCraft サーバーの状態とツール一覧を確認してください。ツール一覧の取得（`tools/list`）には、モデルへのリクエストも有料のプロバイダ呼び出しも必要ありません。エージェントへのプロンプトを使う場合、そのプロバイダが会話に課金することがあります:

> CamCraft サーバーだけを使ってください。サーバーのツールを一覧表示してから、`{}` を指定して `list_operation_types` を呼び出してください。使用できる加工ステップの種類を報告してください。インポート、編集、生成、保存、ポストは一切しないでください。

成功とは、ツール一覧が空でなく、結果に加工ステップの種類、パラメータ、既定値が含まれることです。モデルが接続したと言うだけでは不十分です。アタッチモードでは、`get_job` も呼び出し、その段取りを開いているウィンドウと比較してください。これは読み取り専用です。ヘッドレスモードでは、独立した空のジョブになるのが正常です。どちらの確認も、加工プログラムが安全であることを証明するものではありません。失敗した場合は、編集を依頼する前に[接続の診断](#connection-diagnostics)をお読みください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
