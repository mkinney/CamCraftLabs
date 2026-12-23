+++
title = "エージェントからすべて再生成する"
description = "MCP を通じて、プログラムのすべての工具経路を一回の元に戻す単位として再構築します。"
weight = 4
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

[MCP サーバー](@/guide/automate/mcp.md)に接続したエージェントは、アプリの **Regenerate all** と同じように、プログラム全体を再構築できます。

```
generate { "all": true }
```

- プログラムのすべての加工ステップは、最新かどうかにかかわらず、プログラムの順序で再生成されます。
- 呼び出し全体が一回の元に戻す単位です。一回の `undo` で、以前のすべての結果が戻ります。
- 加工ステップが拒否されても、呼び出しは停止しません。エラーには、拒否された各加工ステップが一行ずつ示され、続いて、生成された加工ステップが `generated: A, B` の形で示されます。
- `all` は `name` と同時に指定できません。`all: false` は単なる `generate` と同じで、すでに最新の加工ステップはスキップされます。

**ヘッドレス**モード（`camcraft-cli mcp`）では、呼び出しはバックグラウンドワーカーで加工ステップを一つずつ実行し、最後の一つが完了するまで何も書き込みません。

- この呼び出しに対する `notifications/cancelled` があった場合、ドキュメントは元のまま変わりません。
- 実行中に編集または元に戻す操作を行うと、呼び出し全体が破棄されます（`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`）。
- 実行中は、二つ目の `generate` は拒否されます。

アタッチモード（`--connect`）では、呼び出しは同期的に実行されます。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
