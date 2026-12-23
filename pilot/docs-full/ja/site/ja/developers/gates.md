+++
title = "テストゲート"
description = "三つのゲートティア。cargo xtask gate でローカル実行します。"
weight = 3
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

テストは、どの OS でもローカルで、ワークスペースの `xtask/` クレートにある一つのコマンド `cargo xtask gate <tier>` を使って実行します。ティアは三つあるので、関係のない何時間ものテストで変更が足止めされることはありません。レビュー用には、別の軽量レーンがあります。

| ティア | 実行するタイミング | 実行内容 | 目標時間 |
|---|---|---|---|
| `quick` | 変更のたび | 差分が触れるテストバイナリとテスト関数のみ（デバッグビルド） | 5 分以内 |
| `batch` | ひとまとまりのコミットの前 | 遅いものを除くすべてのデバッグ用スイート、UI スイート、clippy | 20 分以内 |
| `release` | リリースカット時 | すべて（ignore 指定した重いレーンもリリースモードで実行） | 必要なだけかける |

`cargo xtask gate light` は、重いテストの軽量版（より小さいフィクスチャや絞り込んだセット）を、レビュー時とマージ時にリリースモードで実行します。

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

ログは `gate-logs/<tier>-<timestamp>/` に出力されます。スクリプト `scripts/gate.ps1`（PowerShell）と `scripts/gate.sh`（bash）は、`cargo xtask gate` に処理を引き渡す薄いラッパーです。`cargo xtask gate` コマンド自体は、Windows、macOS、Linux で同じです。

## すべてではなく、変更をテストする

修正は、その修正を固定するテストを一つずつ実行して実証します。スイート全体を実行するのは、そのスイートが対象とする部分に変更が触れる場合だけです。各スイートのヘッダーには対象モジュール（ゲートマップ）が記されており、`quick` はそのマップからスイートを選びます。

## テストの置き場所

- `crates/app/tests/`：app とコマンドのテスト。共有フィクスチャは `tests/common/` にあります。
- `crates/ui/tests/`：実際のアプリを起動する UI テスト。作業ディレクトリを `crates/ui` にして実行します。
- その他の各クレートは、それぞれ独自のテストを持ちます。基準となる工具経路と G コードの出力（ゴールデン）は `tests/golden/` にあります。
- デバッグで約一分を超えるテストには、該当するヘビーレーンの名前を記して `#[ignore]` を付け、リリースティアで実行します。
- UI のピクセルスナップショットは、リリースティアでのみ実行します。プルリクエストがスナップショットの PNG を変更することは決してありません。構造テストは、各スナップショットが守っている内容を、どの OS でも成り立つテキストとして検証します。

## GitHub Actions

Actions の実行時間（分）には予算枠があり、プルリクエストだけでは実行は始まりません。`main` へのプッシュのたびに、セルフホストランナー上で batch ティアが実行されます（`post-merge.yml`）。`release.yml` は、`vX.Y.0` タグからリリース（とこのサイト）をビルドして公開します。ブランチで手動で開始した通常の実行は、確認としてビルドするだけで、何も公開しません。`vX.Y.0` タグで手動で開始した実行は、`cut.yml` の tag ステージと同じように公開します。`site/*` ブランチからの `site_only` の実行は、リリースせずにサイトをデプロイします。カットのワークフロー（`cut.yml`）とプルリクエストのテストランナー（`pr-test.yml`）は手動で開始し、セルフホストランナーを使います。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
