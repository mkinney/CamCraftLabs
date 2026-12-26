+++
title = "Regenerer alt fra en agent"
description = "Bygg opp alle verktøybanene i programmet på nytt via MCP, som ett angretrinn."
weight = 4
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

En agent som er koblet til [MCP-serveren](@/guide/automate/mcp.md), kan bygge opp hele programmet på nytt, på samme måte som **Regenerate all** i appen:

```
generate { "all": true }
```

- Alle operasjoner i programmet regenereres i programrekkefølge, enten de er oppdaterte eller ikke.
- Hele kallet er ett angretrinn: én `undo` gir tilbake alle de tidligere resultatene.
- En avvist operasjon stopper ikke kallet. Feilmeldingen navngir hver avviste operasjon, én linje for hver, deretter `generated: A, B` med operasjonene som ble generert.
- `all` kan ikke angis sammen med `name`. `all: false` er det samme som en vanlig `generate`, som hopper over operasjonene som allerede er oppdaterte.

I **Headless**-modus (`camcraft-cli mcp`) kjører kallet i bakgrunnsarbeideren, én operasjon om gangen, og skriver ingenting før den siste er ferdig:

- En `notifications/cancelled` for kallet lar dokumentet være slik det var.
- En redigering eller en angring mens det kjører, forkaster hele kallet (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- En ny `generate` avvises mens det kjører.

I tilkoblet modus (`--connect`) kjører kallet synkront.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
