> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/start-options.md>.

# CamCraftの起動: オプションと環境変数

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

すべての起動オプションとすべての環境変数を表示するには、`camcraft-ui --help`を実行します。ウィンドウは開きません。`camcraft-ui --version`はバージョンを表示します。

オプションは、`--option value`として、または`--option=value`として続けることができます。オプションは、その環境変数より優先されます。プログラムが知らないオプションは、その名前を示すエラーを出します。その場合、プログラムは起動しません。

## オプション

| オプション | 値 | 環境変数 | 初期値 | 何をするか |
|---|---|---|---|---|
| `--help`, `-h` | なし | なし | オフ | ヘルプテキストを表示して終了します。 |
| `--version` | なし | なし | オフ | バージョンを表示して終了します。 |
| `--headless` | なし | なし | オフ | ウィンドウなしで実行します。3Dビューの短い自己チェックです。ファイルがある場合、実行はそのファイルを開き、サンプルの代わりに描画します。開かないファイルは、実行を失敗させます。 |
| `--ui` | `<name>` | なし | `egui` | インタフェースを選びます。存在するのは`egui`のみです。 |
| `--gpu-backend` | `dx12`、`metal`、`vulkan`または`gl` | `CAMCRAFT_GPU_BACKEND` | 自動 | このグラフィックスシステムを最初に試します。 |
| `--gpu` | アダプタ名の一部 | `CAMCRAFT_GPU` | 自動 | 名前にこのテキストを含むグラフィックスカードを使います。 |
| `--mcp-port` | ポート番号 | `CAMCRAFT_MCP_PORT` | オフ | このローカルポートで、AIエージェント用のMCPサーバーを開きます。 |
| `--mcp-idle-timeout` | 整数秒(u64) | `CAMCRAFT_MCP_IDLE_TIMEOUT` | `300` | 稼働中の MCP クライアントと、認証済みの UI リンククライアントのアイドル時間です。`0` を指定すると、アイドルによる期限切れとセッションの譲り渡しの制限が無効になります。トークンのない `--mcp-port` セッションは、別のクライアントが接続すると、30 分後（このアイドル時間のほうが長い場合はその時間の後）に接続を譲ります。正常に切断する前にメッセージを送ったキュー内のクライアントは、引き続き待機中と数えます。UI リンクの hello には、引き続き五秒の期限があります。 |
| `--no-activate` | なし | なし | オフ | ウィンドウを表示しますが、フォアグラウンドウィンドウにはしません。フォーカスを持つウィンドウが、そのフォーカスを保ちます。 |
| `--minimized` | なし | なし | オフ | ウィンドウを最小化した状態で起動します。フォーカスは取らず、他のウィンドウは覆いません。これは`--no-activate`も設定します。 |
| `--read-only` | なし | なし | オフ | プロジェクトファイルを読み取り専用で開きます。保存はファイルを上書きしません。名前を付けて保存が開き、自分用のコピーを書き込みます。タイトルバーは読み取り専用と表示します。変更は許可されます。モデルファイルは通常どおりインポートされます。 |

## オプションのない環境変数

| 変数 | 初期値 | 何をするか |
|---|---|---|
| `CAMCRAFT_LOG` | `info` | ログの詳しさです。`RUST_LOG`がフォールバックです。 |
| `CAMCRAFT_CONFIG_DIR` | ユーザ設定フォルダ | 最近のファイルの一覧のためのフォルダ。 |
| `CAMCRAFT_MACHINES` | ユーザデータフォルダ | ユーザの機械ファイルのためのフォルダ。 |
| `CAMCRAFT_FIXTURES` | ユーザデータフォルダ | ユーザの治具ライブラリのためのフォルダ。 |
| `CAMCRAFT_THEMES` | プログラムの隣の`assets/themes` | テーマファイルを収めるフォルダ。 |

オプションの表は`crates/ui/src/cli_options.rs`にあります。ヘルプテキストとオプションのチェックは、どちらもその表を読みます。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20start-options.md%20%28ja%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ja&commit=485ba2026fa8702e87091060be95f53cab10e857)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20start-options.md%20%28ja%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fstart-options.md&language=ja&commit=485ba2026fa8702e87091060be95f53cab10e857)。
