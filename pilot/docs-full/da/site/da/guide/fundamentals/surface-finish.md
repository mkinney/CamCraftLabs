+++
title = "Overfladefinish og tolerance"
description = "Sideværts fremrykning og kamhøjde, overmål til sletbearbejdning, toleranceindstillinger og målholdighed på tværs af opspændinger."
weight = 6
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Principperne

**Kamhøjde.** Et kugleformet værktøj eller et værktøj med rund næse, der rykker sideværts hen over en krum overflade, efterlader en kam mellem gennemløbene. For en kugle med radius `R` og en sideværts fremrykning `s` er kamhøjden `h = R - sqrt(R^2 - (s/2)^2)`, cirka `s^2 / (8R)`. For at ramme en ønsket højde skal den sideværts fremrykning være cirka `sqrt(8 R h)`. En halvering af den sideværts fremrykning reducerer kammen til en fjerdedel, men giver dobbelt så lang snittid. På en plan bund med en flad skaftfræser efterlader den sideværts fremrykning ingen kam, men der skal stadig være overlapning.

**Overmål til sletbearbejdning.** Efterlad et lille, jævnt lag til sletgennemløbet, og tag det i et snit med let, konstant belastning. Er der for lidt, gnider sletværktøjet på den ujævne skrubning; er der for meget, bøjer det ud.

**Tolerance på modellen i forhold til værktøjsbanen.** Modellen har måltolerancer (det, tegningen tillader). Værktøjsbanen har sin egen tolerance: den største fejl ved at tilnærme kurver med korte bevægelser. Hold værktøjsbanens tolerance godt inden for maskindelens tolerance, for eksempel en brøkdel af den. En snævrere værdi giver større programmer og langsommere bevægelser på maskinen.

**Overholdelse af tolerancen på tværs af opspændinger.** Hver genopspænding tilføjer en positionsfejl. Features, der skal holde et snævert indbyrdes forhold, tages bedst med snit i samme opspænding eller placeres ud fra en fælles reference, f.eks. et udboret hul eller en bearbejdet flade.

## Hvad CamCraft gør

- **Cusp height** (kamhøjde) er en indstilling på operationerne til fræsning. I 3D finish-typerne er den budgettet for sletbearbejdningen: linjer og niveauer fordeles ud fra den, så kammen er omtrent lig med kamhøjden (lidt mere ved en grov kamhøjde). Hvor den sideværts fremrykning er **Auto**, beregner CamCraft den ud fra kamhøjden og værktøjet efter kamhøjdeformlen; en angivet sideværts fremrykning tilsidesætter den.
- **Chord tolerance** (kordetolerance) findes på de 3D finish-mønstre, der tilbyder tilpassede linjer og buer. Den begrænser kordefejlen, når disse bevægelser følger modellen. **Auto** bruger en fjerdedel af kamhøjden. Dette styrer tilnærmelsen af kurver, adskilt fra kamhøjden mellem gennemløbene.
- **En kamkontrol** på 3D-færdigbearbejdningen melder en kam, der ligger uden for tolerancen. Den vises og nævnes på operationen, men det er en kvalitetsbemærkning, og den blokerer aldrig for postprocesseringen (det er hverken et utilsigtet indhug i maskindelen eller en kollision).
- **Stock to leave** er overmålet til sletspånen.
- **Setups** fører råemnet og nulpunktforskydningen videre mellem opspændingerne (**Carry stock and WCS over**), og en senere opspænding kan se det materiale, som en tidligere har efterladt. Se [Opspændinger](@/guide/set-up/setups.md).

CamCraft læser ikke tolerancer fra modellen og kontrollerer ikke et programmeret mål op mod en tegning. Programmet er en bane hen imod modellens geometri; om maskindelen opfylder tegningen, afgøres ved at måle den. Nøjagtigheden af opspændingen på tværs af omspændinger afhænger af din emneopspænding og din berøringsopmåling (touch-off) og er ikke noget, CamCraft kan verificere.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
