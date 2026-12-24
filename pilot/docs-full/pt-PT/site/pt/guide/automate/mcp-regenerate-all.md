+++
title = "Regenerar tudo a partir de um agente"
description = "Recrie todas as trajetórias do utensílio do programa através do MCP, como um único passo de anulação."
weight = 4
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Um agente ligado ao [servidor MCP](@/guide/automate/mcp.md) pode recriar o programa completo, tal como o **Regenerate all** na aplicação:

```
generate { "all": true }
```

- Todas as operações do programa são regeneradas pela ordem do programa, quer estejam atualizadas ou não.
- A chamada completa é um único passo de anulação: um `undo` repõe todos os resultados anteriores.
- Uma operação recusada não interrompe a chamada. O erro indica cada operação recusada, uma por linha, e depois `generated: A, B` com as operações que foram geradas.
- `all` não pode ser indicado juntamente com `name`. `all: false` é o mesmo que um `generate` simples, que ignora as operações que já estão atualizadas.

No modo **Sem interface** (`camcraft-cli mcp`), a chamada é executada no processo de trabalho em segundo plano, uma operação de cada vez, e não escreve nada até que a última esteja concluída:

- Um `notifications/cancelled` relativo à chamada deixa o documento como estava.
- Uma edição ou uma anulação durante a execução descarta a chamada completa (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Um segundo `generate` é recusado durante a execução.

No modo ligado (`--connect`), a chamada é executada de forma síncrona.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
