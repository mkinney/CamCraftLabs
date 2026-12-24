+++
title = "Regenerar-ho tot des d'un agent"
description = "Torneu a generar totes les trajectòries de l'eina del programa mitjançant MCP, com un sol pas de desfer."
weight = 4
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Un agent connectat al [servidor MCP](@/guide/automate/mcp.md) pot tornar a generar tot el programa, com **Regenerate all** a l'aplicació:

```
generate { "all": true }
```

- Totes les operacions del programa es tornen a generar en l'ordre del programa, tant si estan actualitzades com si no.
- Tota la crida és un sol pas de desfer: un sol `undo` recupera tots els resultats anteriors.
- Una operació rebutjada no atura la crida. L'error anomena cada operació rebutjada, una per línia, i després `generated: A, B` amb les operacions que s'han generat.
- `all` no es pot indicar juntament amb `name`. `all: false` és el mateix que un `generate` simple, que omet les operacions que ja estan actualitzades.

En el mode **Headless** (`camcraft-cli mcp`), la crida s'executa en el procés en segon pla, una operació cada vegada, i no escriu res fins que l'última ha acabat:

- Un `notifications/cancelled` per a la crida deixa el document tal com estava.
- Una edició o un desfer mentre s'executa descarta tota la crida (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Un segon `generate` es rebutja mentre s'executa.

En el mode connectat (`--connect`), la crida s'executa de manera síncrona.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
