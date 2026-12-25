+++
title = "Comandos e desfazer"
description = "Toda alteração no documento é um comando que pode ser desfeito."
weight = 2
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Tudo é um comando

Uma alteração no documento nunca é uma escrita direta em um campo feita pela UI. Ela é um **comando**: um valor que sabe como se aplicar ao mundo ECS e como se inverter de forma exata.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

O histórico (`History` em `crates/app/src/commands/mod.rs`) é uma pilha linear de desfazer/refazer dos comandos executados, e é a única fonte da verdade sobre o que desfazer (Ctrl+Z, Cmd+Z no macOS) e refazer (Ctrl+Y, Cmd+Y no macOS) podem fazer. A execução de um novo comando limpa a pilha de refazer. O histórico também registra a profundidade no último salvamento, de modo que desfazer até o ponto salvo faz o documento voltar a ficar sem alterações pendentes.

Exemplos: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. O estado efêmero de exibição (passagem do cursor, câmera, pré-visualizações de arrasto, a posição de reprodução da simulação) funciona em modo imediato e não pode ser desfeito.

## Validação na construção

Um comando verifica sua entrada quando é construído, não quando é executado. Uma matéria-prima malformada, um nome de preparação vazio ou uma alteração que não muda nada é recusado com um `CommandError` que identifica o problema, de modo que uma entrada inválida nunca entra no histórico, e `apply` / `invert` são escritas simples que não podem falhar no meio do caminho.

## Os comandos vêm com uma ferramenta MCP

`camcraft-cli mcp` executa um servidor Model Context Protocol que permite a um agente de IA comandar o CamCraft; suas ferramentas (em `crates/app/src/mcp/`) chamam os mesmos comandos, que podem ser desfeitos, usados pela GUI. Como executá-lo e usá-lo está no [guia de agentes de IA (MCP)](@/guide/automate/mcp.md). Um pull request que adiciona um comando voltado ao usuário também adiciona a ferramenta MCP correspondente, ou abre uma issue de acompanhamento para ela.

## Excluir libera tudo

Excluir uma entidade libera todos os recursos ligados a ela, por exemplo a trajetória da ferramenta em cache e as malhas de material remanescente de uma operação excluída. Um vazamento é tratado como um bug crítico.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
