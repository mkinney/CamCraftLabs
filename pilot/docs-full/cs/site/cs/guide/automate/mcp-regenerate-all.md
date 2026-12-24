+++
title = "Přegenerování všeho z agenta"
description = "Znovu sestavte všechny dráhy nástroje v programu přes MCP jako jeden krok zpět."
weight = 4
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Agent připojený k [serveru MCP](@/guide/automate/mcp.md) může znovu sestavit celý program, stejně jako příkaz **Regenerate all** v aplikaci:

```
generate { "all": true }
```

- Každá operace programu se přegeneruje v pořadí programu, ať je aktuální, nebo ne.
- Celé volání je jeden krok zpět: jedno `undo` vrátí všechny předchozí výsledky.
- Odmítnutá operace volání nezastaví. Chyba jmenuje každou odmítnutou operaci, každou na samostatném řádku, a pak uvádí `generated: A, B` s operacemi, které se vygenerovaly.
- `all` nelze zadat spolu s `name`. `all: false` je totéž jako samotné `generate`, které přeskočí operace, jež už jsou aktuální.

V režimu **Headless** (`camcraft-cli mcp`) běží volání v pracovním procesu na pozadí, po jedné operaci, a nic nezapíše, dokud není hotova poslední:

- Oznámení `notifications/cancelled` pro toto volání ponechá dokument tak, jak byl.
- Úprava nebo krok zpět během jeho běhu zahodí celé volání (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Druhé `generate` se během jeho běhu odmítne.

V připojeném režimu (`--connect`) běží volání synchronně.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
