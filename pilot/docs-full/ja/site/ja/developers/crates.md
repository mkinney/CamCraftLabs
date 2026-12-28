+++
title = "クレート構成"
description = "ワークスペースのクレートと、それらの相互の依存関係。"
weight = 1
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

CamCraft は Cargo ワークスペースです。各クレートは一つの関心事を受け持ちます。

| クレート | パッケージ | 役割 |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | メッシュ、スライス、2D 領域、メッシュ修復 |
| `crates/cl` | `camcraft-cl` | カッターロケーション（CL）の移動ストリーム |
| `crates/tools` | `camcraft-tools` | 工具管理ライブラリと工具の法則 |
| `crates/motion` | `camcraft-motion` | 工具経路ジェネレーター：2D、3D、穴あけ、多軸、旋削 |
| `crates/sim` | `camcraft-sim` | 素材シミュレーションと検証機能 |
| `crates/simview` | `camcraft-simview` | 単体で動作する `camcraft-sim` バイナリ：`cl` は直方体の素材を CLFile に従って切削します。`check` は、ポスト出力した 3 軸の G コードファイルを、機械ファイル、ポスト、素材に照らして判定します。フィーチャー `window` を有効にすると `camcraft-sim-window` が追加され、そのチェック結果をプログラムと並べて表示します |
| `crates/post` | `camcraft-post` | `.cps` ポストプロセッサーエンジンと、単体で動作する `post` バイナリ |
| `crates/kernel` | `camcraft-kernel` | B-rep カーネルとの境界：薄い `Kernel` トレイト（プリミティブ、ブーリアン演算、オフセット、ブレンド、計測）と、候補エンジンを比較するベンチ |
| `crates/gcode` | `camcraft-gcode` | 3 軸フライス加工の G コード（RS-274/NGC、ISO 6983）を CL 工具経路に変換するパーサー |
| `crates/nclint` | `camcraft-nclint` | ポスト出力した G コードを、制御装置の方言ルール（制御装置のマニュアルを出典として示す JSON データ）に照らしてチェックします。型付きの lint コマンドと `nclint` CLI バイナリ |
| `crates/pathkernel` | `camcraft-pathkernel` | 一つの 2D 工具経路プランナーの各段階の型（領域、ガイド曲線、負荷制御、順序、連結、アプローチと後退）と、その法則 |
| `crates/gpu` | `camcraft-gpu` | ヘッドレス GPU 演算との境界：デバイスの方針、機能の検出、CPU へのフォールバック |
| `crates/i18n` | `camcraft-i18n` | インターフェイス言語：カタログ、そのパーサー、`tr!` による参照の境界 |
| `crates/ui-kit` | `camcraft-ui-kit` | アプリの外枠（シェル）のデザインシステム：テーマのトークンとファイル、コントラストのチェック、`ui-kit-gallery` バイナリ |
| `crates/app` | `camcraft-app` | Flecs ECS ワールド上のドキュメントモデル、元に戻す／やり直しに対応したコマンド、加工ステップ、ポスト出力、`camcraft-cli` バイナリとその MCP サーバー |
| `crates/ui` | `camcraft-ui` | egui によるデスクトップインターフェイス |
| `xtask` | `xtask` | プロジェクト用ツール：テストゲート、パッケージ作成とリリースの手順 |

`assets/` には、ポストプロセッサー（`assets/posts/*.cps`）、機械定義（`assets/machines/*.mch`）、UI のアイコン、フォント、テーマがあります。`testdata/` にはテスト用モデルがあります。

## レイヤー構成

レイヤー構成は厳格です：**ui → app → flecs**。UI のパネル、ウィジェット、ダイアログが ECS ワールドに直接触れることはありません。これらはコマンドをキューに入れ、生の Flecs 呼び出しを行うのは app レイヤーのコマンドとシステムだけです。ECS コンポーネントは `crates/app/src/schema.rs` の一か所で宣言し、すべてのバイナリで起動時に登録します。

## コードの形

- ソースファイルは約 400 行未満に保ちます。大きくなってきたファイルは、ドメインの境目で分割します。ポストプロセッサーのスクリプトは対象外です。`.cps` ファイルは、ポストエンジンが丸ごと実行する一つのスクリプトです。
- すべてのモジュールは、一行の出所コメントで始めます。何を実装しているか、どの公開資料をもとに書いたかを記します。
- コアのコードでは、プラットフォーム固有の前提を置きません。同じソースが Windows、Linux、macOS でビルドできます。

## 決してクラッシュせず、決して切り込み過ぎない

プロジェクトの第一のルール：出力は正しいか、そうでなければ診断メッセージを付けて拒否されます。`unwrap()`、`expect()`、`panic!()` はテスト以外では使いません。エラーは処理するか、呼び出し元に伝播させます。縮退した入力（面積ゼロの三角形、壊れた STEP ファイル、意味をなさない公差）には、クラッシュやハングではなく、きちんとしたエラーを返します。干渉チェックやシミュレーションが安全でないと判定したものがあれば、ポスト出力は阻止されます。

## クリーンルーム

CamCraft は、ユーザーから見える動作（加工ステップの種類、パラメーター、ワークフロー）を、公開ドキュメント、G コード規格（RS-274、ISO 6983）、機械加工ハンドブックをもとに再実装します。ベンダーのコード、テキスト、アイコン、工具管理ライブラリ、ポストプロセッサーは、読むこともコピーすることもしません。新しい工具経路アルゴリズムは、公開された技術文献をもとに書きます。手順の全文は `AGENTS.md` にあります。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=ja&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4)。
