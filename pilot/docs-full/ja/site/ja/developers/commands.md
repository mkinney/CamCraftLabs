+++
title = "コマンドと元に戻す操作"
description = "ドキュメントへの変更はすべて、元に戻せるコマンドです。"
weight = 2
+++

> **作業中です。** これは翻訳プレビューであり、公式のドキュメントではありません。実際のドキュメントについては<https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>へ移動してください。
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> このページは機械翻訳です。ネイティブスピーカーはまだ確認していません。英文ページと異なる場合は、英文ページが正しいです。

## すべてはコマンドです

ドキュメントの変更を、UIがフィールドに直接書き込んで行うことはありません。変更は**コマンド**です。コマンドとは、自身をECSワールドに適用する方法と、自身を正確に反転する方法を知っている値です。

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

履歴（`crates/app/src/commands/mod.rs`の`History`）は、実行されたコマンドを直線的に並べた元に戻す／やり直しのスタックであり、元に戻す（Ctrl+Z、macOSではCmd+Z）とやり直し（Ctrl+Y、macOSではCmd+Y）で何ができるかを決める唯一の信頼できる情報源です。新しいコマンドを実行すると、やり直しスタックは消去されます。履歴は最後に保存した時点の深さも記録しているため、保存した時点まで元に戻すと、ドキュメントは再び未変更の状態になります。

例：`CreateOperation`、`DeleteOperation`、`ChangeTool`、`EditOperationParams`、`SetStock`、`SelectEntity`、`ActivateSetup`、`LoadMachine`、`SetUnits`。一時的なビューの状態（ホバー、カメラ、ドラッグのプレビュー、シミュレーションの再生位置）はイミディエイトモードで扱われ、元に戻すことはできません。

## 生成時に検証する

コマンドは、実行時ではなく生成時に入力を検査します。不正な形式の素材、空のセットアップ名、何も変わらない変更は、問題の内容を示す`CommandError`を返して拒否されます。そのため、不正な入力が履歴に入ることはなく、`apply` / `invert`は途中で失敗することのない単純な書き込みになります。

## コマンドにはMCPツールが付属します

`camcraft-cli mcp` は、AI エージェントが CamCraft を操作できるようにする Model Context Protocol サーバーを実行します。そのツール（`crates/app/src/mcp/` 内）は、GUI が使うものと同じ、元に戻せるコマンドを呼び出します。実行方法と使い方は [AI エージェント（MCP）ガイド](@/guide/automate/mcp.md) にあります。ユーザー向けのコマンドを追加するプルリクエストは、その MCP ツールも追加するか、そのためのフォローアップ issue を登録します。

## 削除するとすべて解放される

エンティティを削除すると、それに関連付けられたすべてのリソースが解放されます。たとえば、削除した加工ステップのキャッシュ済みの工具経路や残り素材のメッシュです。リークは重大なバグとして扱います。

---

**変更を提案:**[翻訳を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28ja%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)または[英文を修正する](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28ja%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=ja&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07)。
