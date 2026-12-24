+++
title = "Comandos e anular"
description = "Todas as alterações no documento são um comando que pode ser anulado."
weight = 2
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Tudo é um comando

Uma alteração no documento nunca é uma escrita direta num campo feita pela UI. É um **comando**: um valor que sabe como se aplicar ao mundo ECS e como se inverter de forma exata.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

O histórico (`History` em `crates/app/src/commands/mod.rs`) é uma pilha linear de anular/refazer dos comandos executados, e é a única fonte de verdade sobre o que anular (Ctrl+Z, Cmd+Z no macOS) e refazer (Ctrl+Y, Cmd+Y no macOS) podem fazer. A execução de um novo comando limpa a pilha de refazer. O histórico também regista a profundidade no momento da última gravação, pelo que anular até ao ponto guardado faz com que o documento volte a ficar sem alterações por guardar.

Exemplos: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. O estado efémero de visualização (passagem do cursor, câmara, pré-visualizações de arrastamento, a posição de reprodução da simulação) funciona em modo imediato e não pode ser anulado.

## Validar na construção

Um comando verifica a sua entrada quando é construído, não quando é executado. Uma matéria-prima mal formada, um nome de preparação vazio ou uma alteração que não muda nada é recusado com um `CommandError` que identifica o problema, pelo que uma entrada inválida nunca entra no histórico, e `apply` / `invert` são escritas simples que não podem falhar a meio.

## Os comandos são entregues com uma ferramenta MCP

`camcraft-cli mcp` executa um servidor Model Context Protocol que permite a um agente de IA controlar o CamCraft; as suas ferramentas (em `crates/app/src/mcp/`) chamam os mesmos comandos anuláveis que a GUI utiliza. A forma de o executar e utilizar está no [guia de agentes de IA (MCP)](@/guide/automate/mcp.md). Um pull request que adiciona um comando destinado ao utilizador também adiciona a respetiva ferramenta MCP, ou abre uma issue de seguimento para ela.

## Eliminar liberta tudo

Eliminar uma entidade liberta todos os recursos associados a ela, por exemplo a trajetória do utensílio em cache e as grelhas de material remanescente de uma operação eliminada. Uma fuga de recursos é tratada como um erro crítico.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
