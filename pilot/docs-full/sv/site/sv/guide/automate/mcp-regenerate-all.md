+++
title = "Regenerera allt från en agent"
description = "Bygg om alla verktygsbanor i programmet via MCP, som ett enda ångringssteg."
weight = 4
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

En agent som är ansluten till [MCP-servern](@/guide/automate/mcp.md) kan bygga om hela programmet, precis som **Regenerate all** i appen:

```
generate { "all": true }
```

- Varje operation i programmet regenereras i programordning, vare sig den är aktuell eller inte.
- Hela anropet är ett enda ångringssteg: ett `undo` ger tillbaka alla tidigare resultat.
- En avvisad operation stoppar inte anropet. Felet namnger varje avvisad operation, en per rad, och därefter `generated: A, B` med de operationer som genererades.
- `all` kan inte anges tillsammans med `name`. `all: false` är samma sak som ett vanligt `generate`, som hoppar över de operationer som redan är aktuella.

I läget **Headless** (`camcraft-cli mcp`) körs anropet i bakgrundsprocessen, en operation i taget, och skriver ingenting förrän den sista är klar:

- Ett `notifications/cancelled` för anropet lämnar dokumentet som det var.
- En redigering eller en ångring medan anropet körs förkastar hela anropet (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Ett andra `generate` avvisas medan anropet körs.

I anslutet läge (`--connect`) körs anropet synkront.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
