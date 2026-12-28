+++
title = "5-akset simultan"
description = "Swarf, flow, kontur og grovbearbeiding med verktøyaksen i bevegelse: forhelling, sidetilt og tiltgrensen."
weight = 4
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Ved simultan 5-akset bearbeiding **beveger verktøyaksen seg i forhold til delen** mens lineæraksene følger med. Maskinen kan dreie hodet, arbeidsstykket eller begge. CamCraft har åtte operasjoner for dette: 5-Axis Contour (femakset kontur), 5-Axis Parallel (femakset parallell), 5-Axis Flow (femakset flyt), Swarf, Advanced Swarf (avansert Swarf), Multi-Axis Rough (flerakset grovfresing), Multi-Axis Contour (flerakset kontur) og Multi-Axis Deburr (flerakset avgrading), alle i gruppen **Multi-axis**. Innstillingene, standardverdiene, forhellingen, sidetilten, maks. tilt, unngåelsen av skaftkollisjoner og avvisningene for hver operasjon står i referansen [Flerakseoperasjoner](@/guide/multi-axis/operations-multiaxis.md). Denne siden tar for seg det referansen utelater: hva maskinen og postprosessoren må kunne tilby, kontrollene og en oppskrift.

## Hva som kreves

- En maskin som kan tilte i to retninger: `tilthead.mch` er den eneste medfølgende filen med to vippende roteringsakser. Eksempelvuggen `ac-trunnion-mach4.mch` tilter med A og dreier delen med C, men postprosessoren `mach4.cps` avviser en simultan bevegelse. Filene for Doosan og microARC 4 har ett enkelt A-bord, som bare kan nå en stilling i planet på tvers av A; maskinkontrollen avviser en stilling maskinen ikke kan nå.
- En postprosessor som skriver TCP: `fanuc.cps` eller `doosan-dnm.cps`. Alle andre medfølgende postprosessorer mangler denne simultane 5-aksemodusen. Postprosessorene for Tormach og Haas støtter kontinuerlig bearbeiding med A om X, som er en annen modus. Mach4-postprosessoren støtter bare indeksert AC-bearbeiding. Haas-postprosessoren skriver også en simultan seksjon på en A B-vugge uten TCP: den beregner leddposisjonene (maskinaksenes posisjoner) selv og skriver dem i G93 invers tid (se [Postprosessering](@/guide/check-and-post/posting.md)).

## Checks

Se [Kontroller](@/guide/multi-axis/checks.md). Kort sagt: maskinkontrollen vurderer bevegelsene med verktøystilling mot vandringen til roteringsaksene, rekkeviddereglene for tiltet verktøy vurderer skaftet og verktøyholderen mot delen og fiksturene, og emnesimuleringen vurderer ikke programmer med verktøystillinger.

## Oppskrift: finbearbeiding av en regelflatevegg med Swarf

1. Monter `tilthead.mch` med `fanuc.cps` eller `doosan-dnm.cps`.
2. Importer en del med en regelflatevegg (en sidevegg med blader eller konisitet).
3. Legg til **Swarf** med en kulefres som verktøy. La forhelling og sidetilt stå på null, sett Max tilt til 90, og la **Stepover** stå tomt, slik at Cusp height bestemmer verdien.
4. Kjør operasjonen. Hvis modellen er dobbeltkrum, nevner avvisningen dette; bruk **5-Axis Parallel** i stedet.
5. Postprosesser, og les deretter maskinkontrollen og eventuelle advarsler før du skjærer.

## Ikke implementert

- Generell unngåelse av singulariteter for vilkårlige maskinkonfigurasjoner. Den støttede A/B-leddløseren (som beregner posisjonene til A- og B-aksen) beholder sin forrige tilstand og avviser skifte av løsningsgren under skjæring, men modellerer ikke dynamikken til roteringsaksene for hver enkelt styring.
- En fullstendig kollisjonssimulering av maskinkroppen. En oppgitt spindelkropp inngår i fiksturkontrollene; det beviser ikke at det er sikkerhetsavstand for alle maskinhoder, bord, kabler eller andre komponenter.
- Vurdering av et program med verktøystillinger i emnesimuleringen.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
