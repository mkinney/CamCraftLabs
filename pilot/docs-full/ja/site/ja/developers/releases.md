+++
title = "リリース"
description = "バージョン、issue、プルリクエスト、リリースカット。"
weight = 4
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## バージョン

バージョンはセマンティックバージョニングに従い、カット範囲のコミットから決まります（Conventional Commits：`feat:`、`fix:`、`docs:` など）。範囲は、前のタグから分割点までと、カットにコピーされた修正です：

| カット範囲のコミット | リリース |
|---|---|
| 破壊的変更（`feat!:`、`fix!:`、または `BREAKING CHANGE:` フッター） | メジャー（メジャー番号が 0 の間はマイナー） |
| `feat` が一つでもある | マイナー |
| `fix`、`perf`、`refactor` のみ | 単独のリリースはなし。次のマイナーに含めて出荷 |
| `docs`、`test`、`ci`、`build`、`chore` のみ | リリースなし |

カットするのはマイナーリリースとメジャーリリースだけで、`vX.Y.0` タグになります。

## issue から main まで

作業は GitHub issue で管理します。優先度 `P1` から `P9` の順に、番号の小さいものから選びます（`P1` は安全でない出力や誤った出力、クラッシュ、データ消失。`P2` は壊れた `main`、または回避策のないリグレッション。`P3` は回避策のある誤動作。`P4` から `P9` は計画済みの作業、機能強化、仕上げ、将来のアイデア）。また、作業量で重み付けします（`effort:low` から `effort:max`）。

1. コードを書く前に、コメントを付けて issue の**担当を宣言**します。
2. 最新の `main` から**ブランチを作成**します（`issue/<N>-<short-name>`）。
3. 変更を固定するテストを付けて**修正**し、下した決定があれば `docs/decisions/<N>-<slug>.md` に記録します。
4. `cargo xtask gate quick` で**ゲート**を通します。
5. **ドラフトのプルリクエストを作成**します。何を変更したか、どうテストしたか、何を実行して確かめていないか、`Changelog:` の行を記載し、末尾は `Fixes #N`（部分的な作業の場合は `Refs #N`）にします。
6. PR はゲートを通る状態になったら ready にし、その後、その PR を書いていないレビュアーが**レビュー**します。`main` は保護されています。すべての変更はプルリクエストを経由して、マージコミットのみで取り込まれます。

`fix`、`perf`、`refactor`、`feat` の PR は、レビューで問題がなくなればマージします。破壊的変更を含むものも同様です。一部の変更は、さらにメンテナーの判断を待ちます。たとえば、エージェントのルールを緩める変更や、外部からの一部のプルリクエストです。

## リリースカット

カットは、分割、ゲート、タグ付け、マージバックの順に進みます。その実行中も、`main` へのマージは続きます。

1. **カットリスト。** メンテナーは、どの未解決の issue とプルリクエストをカットに含めるかを決めます。リストに載っていて、カットが待つ対象となるプルリクエストは、破壊的変更を含むものも含め、先に `main` にマージします。
2. **分割点。** ブランチ `release/vX.Y.0` は、`main` のある一つのコミットから始まります。このブランチには、リリース用コミットと、カット対象の修正のコピーが入ります。リリース用コミットは次のとおりです。`cargo xtask decisions --version X.Y.0` が決定ファイルを `RECOMMENDED.md` にまとめます。リリースノート、`CHANGELOG.md` の行、コントリビューターのマニフェスト、スナップショットのゴールデンを書き出します。次に、`cargo xtask release --version X.Y.0 --no-tag --skip-gate` がバージョン番号の引き上げをコミットします。カットに必要な修正は、先に `main` にマージしてから、`git cherry-pick -x` でコピーします。
3. **リリースゲート。**`cut.yml` ワークフローの `gate` ステージが、セルフホストランナー上で、リリースブランチに対してリリースゲートティアを実行します。
4. **リリース PR** `chore(release): X.Y.0` は、リリースブランチから `main` への PR です。タグ付けの前にレビューし、タグができるまで保留します。
5. **タグ。**`cut.yml` の `tag` ステージが、ゲートを通ったリリースブランチの先端に `vX.Y.0` タグを、分割点に `split/vX.Y.0` タグを付け、`release.yml` を開始します。このワークフローは、リリースパッケージをビルドし、GitHub リリースをアセットとともに公開し、同じタグ付きツリーからこのサイトをビルドして公開します。
6. **マージバック。** タグ付けの後、リリースのプルリクエストをマージコミットで `main` にマージします。

リリースのたびにサイトは上書きされるため、サイトには常に最新リリースの内容が載っています。以前のバージョンは[リリースページ](https://github.com/NeoTech/Camcraft/releases)に残ります。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
