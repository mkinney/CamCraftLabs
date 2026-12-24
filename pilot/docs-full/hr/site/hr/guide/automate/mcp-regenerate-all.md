+++
title = "Ponovno generiranje svega putem agenta"
description = "Ponovno izradite sve putanje alata programa putem MCP-a, kao jedan korak poništavanja."
weight = 4
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Agent povezan s [MCP poslužiteljem](@/guide/automate/mcp.md) može ponovno izraditi cijeli program, poput naredbe **Regenerate all** u aplikaciji:

```
generate { "all": true }
```

- Svaka operacija programa ponovno se generira redoslijedom iz programa, bez obzira na to je li ažurna.
- Cijeli poziv jedan je korak poništavanja: jedan `undo` vraća sve ranije rezultate.
- Odbijena operacija ne zaustavlja poziv. Pogreška navodi svaku odbijenu operaciju, svaku u zasebnom retku, a zatim `generated: A, B` s operacijama koje su generirane.
- `all` se ne može zadati zajedno s `name`. `all: false` isto je što i obični `generate`, koji preskače operacije koje su već ažurne.

U načinu rada **Headless** (`camcraft-cli mcp`) poziv se izvodi u pozadinskom radnom procesu, operaciju po operaciju, i ništa ne zapisuje dok posljednja ne završi:

- `notifications/cancelled` za taj poziv ostavlja dokument kakav je bio.
- Uređivanje ili poništavanje tijekom izvođenja odbacuje cijeli poziv (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Drugi `generate` odbija se dok se poziv izvodi.

U povezanom načinu rada (`--connect`) poziv se izvodi sinkrono.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
