+++
title = "Birsortu dena agente batetik"
description = "Berreraiki programaren erreminta-ibilbide guztiak MCP bidez, desegiteko urrats bakar gisa."
weight = 4
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

[MCP zerbitzarira](@/guide/automate/mcp.md) konektatutako agente batek programa osoa berreraiki dezake, aplikazioko **Regenerate all** aukerak bezala:

```
generate { "all": true }
```

- Programaren eragiketa guztiak birsortzen dira programaren hurrenkeran, eguneratuta egon ala ez.
- Dei osoa desegiteko urrats bakarra da: `undo` bakar batek aurreko emaitza guztiak itzultzen ditu.
- Errefusatutako eragiketa batek ez du deia gelditzen. Erroreak errefusatutako eragiketa bakoitza izendatzen du, lerro banatan, eta ondoren `generated: A, B` dator, sortu diren eragiketekin.
- `all` ezin da `name` parametroarekin batera eman. `all: false` eta `generate` soila gauza bera dira; azken horrek dagoeneko eguneratuta dauden eragiketak saltatzen ditu.

**Headless** moduan (`camcraft-cli mcp`), deia atzeko planoko prozesuan exekutatzen da, eragiketa bat aldi bakoitzean, eta ez du ezer idazten azkena amaitu arte:

- Deirako `notifications/cancelled` batek dokumentua zegoen bezala uzten du.
- Deia exekutatzen ari den bitartean editatzeak edo desegiteak dei osoa baztertzen du (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Bigarren `generate` bat errefusatu egiten da deia exekutatzen ari den bitartean.

Konektatutako moduan (`--connect`), deia modu sinkronoan exekutatzen da.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
