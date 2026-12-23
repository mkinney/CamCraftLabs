+++
title = "ユーザーガイド"
description = "CamCraftをインストールし、ジョブを段取りして、加工ステップを追加し、Gコードをポスト出力します。"
sort_by = "weight"
weight = 1
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/_index.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

ここから始めます：[インストール](@/guide/getting-started/install.md) → [初回起動](@/guide/getting-started/first-run.md) → [段取り](@/guide/set-up/setups.md) → [加工ステップ](@/guide/operations/_index.md) → [確認](@/guide/check-and-post/_index.md) → [ポスト出力](@/guide/check-and-post/posting.md)。

CNCが初めての方や、どのファイルやポストが必要か分からない方は、まず[モデルから機械まで](@/guide/model-to-machine.md)をお読みください。CADから機械までの五つの手順と、機械ファイルとポストの違いを説明しています。

以下の各章は、最初のモデルからNCプログラムまで、ジョブの流れに沿って構成されています。ジョブの特定の段階や参照ページを探すには、ガイドのナビゲーションを使います。

[CAMの基礎](@/guide/fundamentals/_index.md)の章では、これらの手順の背景にある加工の原理を説明しています：送りと回転速度、工具、加工戦略、剛性、切粉、仕上げ、試し加工、ポスト。

作業別の手順（正面削り、二回の段取りによる直角出し、ポケット、穴、旋盤、ポストの再出力）については、[よく使うワークフロー](@/guide/getting-started/workflows.md)を参照してください。

[工具と工具管理](@/guide/set-up/tools.md)では、工具の作成、ホルダ、モジュール式ボディ、制御器の番号、ライブラリの読み込みと書き出しを扱います。

[CamCraftでAIを使う](@/guide/automate/ai.md)では、プロバイダーのセットアップ、外部エージェント、CAM作業の実例、ターンの取り消し、ポスト出力の承認を説明しています。

[用語集](@/guide/reference/glossary.md)は、段取り、ワーク原点オフセット、古い状態（stale）、切り込み過ぎ、実行拒否など、CamCraftで使う用語を定義し、それぞれの説明ページにリンクしています。

[多軸](@/guide/multi-axis/_index.md)の章では、割り出し3+1と3+2、連続4軸、同時5軸、TCP、およびそれらの確認を扱います。

メッセージが出て先に進めませんか。[トラブルシューティング](@/guide/reference/troubleshooting.md)を参照してください。

プロジェクトを支援したい方は、FAQの[CamCraftを支援するの項](@/guide/reference/faq.md#support-camcraft)を参照してください。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2F_index.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2F_index.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2F_index.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
