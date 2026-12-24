+++
title = "Az összes újragenerálása ügynökből"
description = "A program összes szerszámpályájának újraépítése MCP-n keresztül, egyetlen visszavonási lépésként."
weight = 4
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Az [MCP szerverhez](@/guide/automate/mcp.md) csatlakozó ügynök a teljes programot újraépítheti, ugyanúgy, mint az alkalmazás **Regenerate all** parancsa:

```
generate { "all": true }
```

- A program minden műveletét újragenerálja a program sorrendjében, akár naprakész, akár nem.
- A teljes hívás egyetlen visszavonási lépés: egy `undo` visszaadja az összes korábbi eredményt.
- Egy elutasított művelet nem állítja le a hívást. A hibaüzenet minden egyes elutasított műveletet megnevez, mindegyiket külön sorban, majd a `generated: A, B` sorban a legenerált műveleteket.
- Az `all` nem adható meg a `name` paraméterrel együtt. Az `all: false` ugyanaz, mint a sima `generate`, amely kihagyja a már naprakész műveleteket.

**Headless** módban (`camcraft-cli mcp`) a hívás a háttérfolyamaton fut, egyszerre egy művelettel, és semmit sem ír ki, amíg az utolsó el nem készül:

- A hívásra küldött `notifications/cancelled` változatlanul hagyja a dokumentumot.
- A futás közbeni szerkesztés vagy visszavonás a teljes hívást elveti (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- A futás közben érkező második `generate` hívást elutasítja.

Csatolt módban (`--connect`) a hívás szinkron módon fut.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
