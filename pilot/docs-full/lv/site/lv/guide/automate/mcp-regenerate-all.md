+++
title = "Visa pārģenerēšana no aģenta"
description = "Izveidojiet no jauna katru programmas instrumenta trajektoriju caur MCP kā vienu atsaukšanas soli."
weight = 4
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Aģents, kas savienots ar [MCP serveri](@/guide/automate/mcp.md), var izveidot no jauna visu programmu, tāpat kā **Regenerate all** lietotnē:

```
generate { "all": true }
```

- Katra programmas operācija tiek pārģenerēta programmas secībā neatkarīgi no tā, vai tā ir aktuāla.
- Viss izsaukums ir viens atsaukšanas solis: viens `undo` atjauno visus iepriekšējos rezultātus.
- Noraidīta operācija neaptur izsaukumu. Kļūdas ziņojumā katra noraidītā operācija ir nosaukta atsevišķā rindā, un pēc tam seko `generated: A, B` ar operācijām, kas tika ģenerētas.
- `all` nevar norādīt kopā ar `name`. `all: false` ir tas pats, kas vienkāršs `generate`, kurš izlaiž jau aktuālās operācijas.

Režīmā **Bez loga** (`camcraft-cli mcp`) izsaukums darbojas fona darba procesā, pa vienai operācijai, un neko neieraksta, kamēr nav pabeigta pēdējā:

- Izsaukuma `notifications/cancelled` atstāj dokumentu tādu, kāds tas bija.
- Rediģēšana vai atsaukšana, kamēr izsaukums darbojas, atmet visu izsaukumu (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Otrs `generate` tiek noraidīts, kamēr izsaukums darbojas.

Savienotajā režīmā (`--connect`) izsaukums darbojas sinhroni.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
