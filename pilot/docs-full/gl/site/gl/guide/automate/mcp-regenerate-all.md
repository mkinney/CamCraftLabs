+++
title = "Rexenerar todo desde un axente"
description = "Reconstrúa todas as traxectorias de ferramenta do programa a través de MCP, como un só paso de desfacer."
weight = 4
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Un axente conectado ao [servidor MCP](@/guide/automate/mcp.md) pode reconstruír o programa enteiro, como **Regenerate all** na aplicación:

```
generate { "all": true }
```

- Todas as operacións do programa rexenéranse na orde do programa, estean actualizadas ou non.
- A chamada enteira é un só paso de desfacer: un só `undo` devolve todos os resultados anteriores.
- Unha operación rexeitada non detén a chamada. O erro nomea cada operación rexeitada, unha por liña, e despois `generated: A, B` coas operacións que se xeraron.
- `all` non se pode indicar con `name`. `all: false` é o mesmo que un `generate` simple, que omite as operacións que xa están actualizadas.

No modo **Headless** (`camcraft-cli mcp`), a chamada execútase no proceso en segundo plano, unha operación de cada vez, e non escribe nada ata que remata a última:

- Un `notifications/cancelled` para a chamada deixa o documento como estaba.
- Unha edición ou un desfacer mentres se executa descarta a chamada enteira (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Un segundo `generate` rexéitase mentres se executa.

No modo conectado (`--connect`), a chamada execútase de forma síncrona.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
