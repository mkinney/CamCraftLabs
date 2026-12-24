+++
title = "Ofte stillede spørgsmål"
description = "Hurtige svar, og hvor du kan finde hjælp."
weight = 7
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## CamCraft vil ikke starte på Windows, eller min pc fryser. Hvad skal jeg prøve?

Start med [Fejlfinding i Windows](@/guide/reference/windows-troubleshooting.md). Den forklarer indstillingerne for grafikbackend, kontrol ved en pc, der fryser, og hvad en problemrapport skal indeholde. Hvis CamCraft viser en afvisningsmeddelelse, så slå den op under [Fejlfinding](@/guide/reference/troubleshooting.md).

## Mit postprocesserede program ser forkert ud i en online G-kodefremviser

Sammenlign først programmet med visningen af værktøjsbanen i CamCraft. Hvis visningen af værktøjsbanen ser rigtig ud, så kontrollér indstillingerne i din G-kode-fremviser, før du rapporterer en fejl i postprocessoren:

- **Drejebænks- eller diametertilstand**: slå drejebænks-/diametertilstand fra for programmer til fræsning (for eksempel halverer **Diameter Mode (Lathe)** i NC Viewer X-værdierne og forvrænger buer).
- **Enheder**: sørg for, at enhederne i G-kode-fremviseren (`mm` eller `inch`) passer til output fra din postprocessor.
- **Tilstand for buecenter**: sørg for, at `G90.1` (absolut) eller `G91.1` (inkrementel) passer til det, postprocessoren udskriver.

Hvis programmet stadig ser forkert ud, når du har kontrolleret disse indstillinger, så vedlæg navnet på postprocessoren, projektfilen og den postede G-kode i din fejlrapport.

<a id="support-camcraft"></a>

## Støt CamCraft

Støt CamCraft gennem [GitHub Sponsors](https://github.com/sponsors/NeoTech), eller giv en [donation på Ko-fi](https://ko-fi.com/camcraft).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
