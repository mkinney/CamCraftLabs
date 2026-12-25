+++
title = "Regenerar tudo a partir de um agente"
description = "Recrie todas as trajetórias da ferramenta do programa por meio do MCP, como um único passo de desfazer."
weight = 4
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Um agente conectado ao [servidor MCP](@/guide/automate/mcp.md) pode recriar o programa inteiro, como o **Regenerate all** no aplicativo:

```
generate { "all": true }
```

- Todas as operações do programa são regeneradas na ordem do programa, estejam atualizadas ou não.
- A chamada inteira é um único passo de desfazer: um `undo` devolve todos os resultados anteriores.
- Uma operação recusada não interrompe a chamada. O erro cita cada operação recusada, uma por linha, e depois `generated: A, B` com as operações que foram geradas.
- `all` não pode ser informado junto com `name`. `all: false` é o mesmo que um `generate` simples, que ignora as operações que já estão atualizadas.

No modo **Sem interface** (`camcraft-cli mcp`), a chamada é executada no processo de trabalho em segundo plano, uma operação por vez, e não grava nada até que a última esteja concluída:

- Um `notifications/cancelled` para a chamada deixa o documento como estava.
- Uma edição ou um desfazer durante a execução descarta a chamada inteira (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Um segundo `generate` é recusado durante a execução.

No modo conectado (`--connect`), a chamada é executada de forma síncrona.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
