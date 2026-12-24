+++
title = "Regenerarea tuturor de către un agent"
description = "Reconstruiți fiecare traseu de sculă al programului prin MCP, ca un singur pas de anulare."
weight = 4
+++

> **Lucrare în curs.** Aceasta este o previzualizare a traducerii, nu documentația oficială. Pentru documentația propriu-zisă, accesați <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> Această pagină este o traducere automată. Niciun vorbitor nativ nu a verificat-o încă. Dacă diferă de pagina în engleză, pagina în engleză este corectă.

Un agent conectat la [serverul MCP](@/guide/automate/mcp.md) poate reconstrui întregul program, la fel ca **Regenerate all** din aplicație:

```
generate { "all": true }
```

- Fiecare operație a programului este regenerată în ordinea din program, indiferent dacă este actuală sau nu.
- Întregul apel este un singur pas de anulare: un singur `undo` readuce toate rezultatele anterioare.
- O operație refuzată nu oprește apelul. Eroarea numește fiecare operație refuzată, câte una pe linie, apoi `generated: A, B` cu operațiile care au fost generate.
- `all` nu poate fi dat împreună cu `name`. `all: false` este același lucru cu un `generate` simplu, care omite operațiile deja actuale.

În modul **Headless** (`camcraft-cli mcp`) apelul rulează în procesul de lucru din fundal, câte o operație pe rând, și nu scrie nimic până când ultima nu este terminată:

- Un `notifications/cancelled` pentru apel lasă documentul așa cum era.
- O editare sau o anulare în timp ce apelul rulează abandonează întregul apel (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`).
- Un al doilea `generate` este refuzat în timp ce apelul rulează.

În modul atașat (`--connect`) apelul rulează sincron.

---

**Sugerați o modificare:** [corectați traducerea](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ro%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) sau [corectați textul în engleză](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28ro%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=ro&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
