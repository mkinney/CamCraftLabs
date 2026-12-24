+++
title = "Regenerér alt fra en agent"
description = "Genopbyg alle værktøjsbaner i programmet via MCP som ét fortrydelsestrin."
weight = 4
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

En agent, der er forbundet til [MCP-serveren](@/guide/automate/mcp.md), kan genopbygge hele programmet ligesom **Regenerate all** i appen:

```
generate { "all": true }
```

- Hver operation i programmet regenereres i programmets rækkefølge, uanset om den er opdateret eller ej.
- Hele kaldet er ét fortrydelsestrin: én `undo` giver alle tidligere resultater tilbage.
- En afvist operation stopper ikke kaldet. Fejlen nævner hver afvist operation, én linje til hver, og derefter `generated: A, B` med de operationer, der blev genereret.
- `all` kan ikke angives sammen med `name`. `all: false` er det samme som en almindelig `generate`, der springer de operationer over, som allerede er opdaterede.

I tilstanden **Headless** (`camcraft-cli mcp`) kører kaldet i baggrundsprocessen, én operation ad gangen, og skriver intet, før den sidste er færdig:

- En `notifications/cancelled` for kaldet efterlader dokumentet, som det var.
- En redigering eller en fortrydelse, mens det kører, kasserer hele kaldet (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Endnu en `generate` afvises, mens det kører.

I den tilknyttede tilstand (`--connect`) kører kaldet synkront.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
