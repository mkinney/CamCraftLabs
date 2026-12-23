+++
title = "Alles opnieuw genereren vanuit een agent"
description = "Elke gereedschapsbaan van het programma opnieuw opbouwen via MCP, als één stap voor ongedaan maken."
weight = 4
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Een agent die met de [MCP-server](@/guide/automate/mcp.md) is verbonden, kan het hele programma opnieuw opbouwen, zoals **Regenerate all** in de app:

```
generate { "all": true }
```

- Elke bewerking van het programma wordt in programmavolgorde opnieuw gegenereerd, of ze nu actueel is of niet.
- De hele aanroep is één stap voor ongedaan maken: één `undo` geeft alle eerdere resultaten terug.
- Een geweigerde bewerking stopt de aanroep niet. De foutmelding noemt elke geweigerde bewerking, elk op een eigen regel, en daarna `generated: A, B` met de bewerkingen die zijn gegenereerd.
- `all` kan niet samen met `name` worden opgegeven. `all: false` is hetzelfde als een gewone `generate`, die de bewerkingen overslaat die al actueel zijn.

In de modus **Headless** (`camcraft-cli mcp`) wordt de aanroep uitgevoerd door de achtergrondwerker, één bewerking tegelijk, en wordt er niets weggeschreven totdat de laatste klaar is:

- Een `notifications/cancelled` voor de aanroep laat het document zoals het was.
- Een wijziging of ongedaan maken tijdens de uitvoering verwerpt de hele aanroep (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Een tweede `generate` wordt geweigerd zolang de aanroep wordt uitgevoerd.

In de gekoppelde modus (`--connect`) wordt de aanroep synchroon uitgevoerd.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
