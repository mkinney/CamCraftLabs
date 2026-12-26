+++
title = "Kaiken generointi uudelleen agentista"
description = "Muodosta ohjelman jokainen työkalurata uudelleen MCP:n kautta yhtenä kumoamisvaiheena."
weight = 4
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

[MCP-palvelimeen](@/guide/automate/mcp.md) yhdistetty agentti voi muodostaa koko ohjelman uudelleen, kuten sovelluksen **Regenerate all**:

```
generate { "all": true }
```

- Ohjelman jokainen työvaihe generoidaan uudelleen ohjelmajärjestyksessä, oli se ajan tasalla tai ei.
- Koko kutsu on yksi kumoamisvaihe: yksi `undo` palauttaa kaikki aiemmat tulokset.
- Hylätty työvaihe ei pysäytä kutsua. Virhe nimeää jokaisen hylätyn työvaiheen, yhden riviä kohden, ja sen jälkeen `generated: A, B` luettelee generoidut työvaiheet.
- Parametria `all` ei voi antaa yhdessä parametrin `name` kanssa. `all: false` on sama kuin pelkkä `generate`, joka ohittaa jo ajan tasalla olevat työvaiheet.

**Headless**-tilassa (`camcraft-cli mcp`) kutsu suoritetaan taustasäikeessä yksi työvaihe kerrallaan, eikä se kirjoita mitään ennen kuin viimeinen on valmis:

- Kutsua koskeva `notifications/cancelled` jättää asiakirjan ennalleen.
- Muokkaus tai kumoaminen kutsun suorituksen aikana hylkää koko kutsun (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Toinen `generate` hylätään, kun kutsu on käynnissä.

Liitetyssä tilassa (`--connect`) kutsu suoritetaan synkronisesti.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
