+++
title = "Vanlige spørsmål"
description = "Raske svar og hvor du finner hjelp."
weight = 7
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## CamCraft starter ikke på Windows, eller PC-en min fryser. Hva bør jeg prøve?

Start med [Feilsøking på Windows](@/guide/reference/windows-troubleshooting.md). Der forklares valgene for grafikkbackend, kontroller for en PC som fryser, og hva du bør ta med i en problemrapport. Hvis CamCraft viser en avvisningsmelding, slå den opp i [Feilsøking](@/guide/reference/troubleshooting.md).

## Det postede programmet mitt ser feil ut i en nettbasert G-kodeviser

Sammenlign først programmet med visningen av verktøybanen i CamCraft. Hvis visningen av verktøybanen ser riktig ut, kontrollerer du innstillingene i visningsprogrammet før du rapporterer en feil i posten:

- **Dreiebenk- eller diametermodus**: slå av dreiebenk-/diametermodus for programmer for fresing (for eksempel halverer **Diameter Mode (Lathe)** i NC Viewer X-verdiene og forvrenger buer).
- **Enheter**: tilpass enhetene i visningsprogrammet (`mm` eller `inch`) til utdataene fra posten din.
- **Modus for buesentrum**: tilpass `G90.1` (absolutt) eller `G91.1` (inkrementell) til det posten skriver ut.

Hvis programmet fortsatt ser feil ut etter at du har kontrollert disse innstillingene, tar du med navnet på posten, prosjektfilen og den postede G-koden i feilrapporten.

<a id="support-camcraft"></a>

## Støtt CamCraft

Støtt CamCraft gjennom [GitHub Sponsors](https://github.com/sponsors/NeoTech) eller gi en [donasjon på Ko-fi](https://ko-fi.com/camcraft).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
