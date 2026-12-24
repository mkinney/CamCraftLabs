+++
title = "Comandos e desfacer"
description = "Cada cambio no documento é un comando que se pode desfacer."
weight = 2
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Todo é un comando

Un cambio no documento nunca é unha escritura directa nun campo desde a UI. É un **comando**: un valor que sabe como aplicarse ao mundo ECS e como inverterse con exactitude.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

O historial (`History` en `crates/app/src/commands/mod.rs`) é unha pila lineal de desfacer/refacer cos comandos executados, e é a única fonte fiable do que poden facer desfacer (Ctrl+Z, Cmd+Z en macOS) e refacer (Ctrl+Y, Cmd+Y en macOS). Ao executar un comando novo, baléirase a pila de refacer. O historial tamén rexistra a profundidade no momento do último gardado, de modo que, ao desfacer ata o punto gardado, o documento volve quedar sen cambios pendentes.

Exemplos: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. O estado efémero da vista (paso do punteiro, cámara, previsualizacións de arrastre, posición de reprodución da simulación) é de modo inmediato e non se pode desfacer.

## Validación na construción

Un comando comproba a súa entrada cando se constrúe, non cando se executa. Unha peza en bruto mal definida, un nome de amarre baleiro ou un cambio que non modifica nada rexéitanse cun `CommandError` que indica cal é o problema, así que unha entrada incorrecta nunca chega ao historial, e `apply` / `invert` son escrituras simples que non poden fallar a medias.

## Os comandos inclúen unha ferramenta MCP

`camcraft-cli mcp` executa un servidor do Model Context Protocol que permite que un axente de IA manexe CamCraft; as súas ferramentas (en `crates/app/src/mcp/`) chaman os mesmos comandos reversibles que usa a interface gráfica. Como executalo e usalo explícase na [guía de axentes de IA (MCP)](@/guide/automate/mcp.md). Un pull request que engade un comando visible para o usuario engade tamén a súa ferramenta MCP, ou abre unha incidencia de seguimento para ela.

## Ao eliminar libérase todo

Ao eliminar unha entidade libéranse todos os recursos asociados a ela, por exemplo a traxectoria da ferramenta en caché e as mallas do material restante dunha operación eliminada. Unha fuga de recursos trátase como un erro crítico.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
