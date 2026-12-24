+++
title = "Ponovno generisanje svega putem agenta"
description = "Ponovo izgradite svaku putanju alata u programu putem MCP-a, kao jedan korak poništavanja."
weight = 4
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Agent povezan s [MCP serverom](@/guide/automate/mcp.md) može ponovo izgraditi cijeli program, kao **Regenerate all** u aplikaciji:

```
generate { "all": true }
```

- Svaka operacija programa ponovo se generiše redoslijedom u programu, bez obzira na to da li je ažurna ili nije.
- Cijeli poziv je jedan korak poništavanja: jedan `undo` vraća sve ranije rezultate.
- Odbijena operacija ne zaustavlja poziv. Greška navodi svaku odbijenu operaciju, po jednu u redu, a zatim `generated: A, B` s operacijama koje su generisane.
- `all` se ne može zadati zajedno s `name`. `all: false` je isto što i obični `generate`, koji preskače operacije koje su već ažurne.

U načinu rada **Headless** (`camcraft-cli mcp`) poziv se izvršava na pozadinskoj radnoj niti (worker), jedna po jedna operacija, i ništa ne upisuje dok se ne završi posljednja:

- `notifications/cancelled` za taj poziv ostavlja dokument kakav je bio.
- Izmjena ili poništavanje dok se poziv izvršava odbacuje cijeli poziv (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Drugi `generate` se odbija dok se poziv izvršava.

U povezanom načinu rada (`--connect`) poziv se izvršava sinhrono.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
