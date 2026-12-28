+++
title = "Særheder ved postprocessor og maskine"
description = "Startblokken, enheder, output for værktøjscentrumspunktet og kontrol af det første program på en ny maskine."
weight = 8
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Principperne

**En postprocessor er en dialekt.** Den samme værktøjsbane skrives forskelligt til forskellige styringer: hvordan et værktøjsskift kaldes, hvordan en fast cyklus skrives, og hvilke ord en styring accepterer på én linje.

**En sikker startblok.** Et program bør ikke afhænge af, hvad det forrige efterlod. Den første blok angiver tilstandene udtrykkeligt: absolut positionering (G90), fræserradiuskorrektur fra (G40), værktøjslængdekorrektur annulleret (G49), faste cyklusser annulleret (G80), nulpunktforskydningen (G54 og de beslægtede koder) og planet. Derefter værktøjsskift og værktøjslængdekorrektur.

**Tomme eller millimeter.** En styring, som det forrige program har efterladt i tommer, læser millimetertal som tommer, en fejl på 25 gange. Enheden angives med G20 (tommer) eller G21 (millimeter) i sin egen blok før enhver bevægelse, jf. RS-274.

**Værktøjscentrumspunkt (TCP) eller ej.** På en maskine med vippeakser kan styringen enten holde værktøjsspidsen i det programmerede punkt, mens akserne vipper (TCP, også kaldet RTCP eller TCPM, med et ord som G43.4), eller programmet kan skrives ud fra aksepositionerne. En treakset maskine har ingen af delene.

**Det første program på en ny maskine.** Skær først i luften. Kontrollér enhederne, værdierne for nulpunktforskydning og værktøjslængde i forhold til det, maskinen har gemt, spindlens omdrejningsretning, og hvordan den håndterer et værktøjsskift. Gå derefter videre til [indkøring](@/guide/fundamentals/proving-out.md).

## Hvad CamCraft gør

- **Indbyggede postprocessorer** er scripts. Eksempler er Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera og Fanuc Lathe. Du kan også indlæse din egen. Opspændingen vælger sin postprocessor og maskine; se [Opspændinger](@/guide/set-up/setups.md) og [Maskintyper](@/guide/check-and-post/machines.md).
- **Startblokke.** Ved hver operation skriver postprocessoren i Fanuc-familien absolut tilstand, nulpunktforskydningen, fræserradiuskorrektur fra, værktøjslængdekorrektur annulleret og faste cyklusser annulleret og derefter værktøjsskift og værktøjslængdekorrektur. Både Fanuc- og Haas-postprocessorerne angiver XY-planet.
- **Enheder.** Dokumentets indstilling **Program units** vælger millimeter eller tommer til visningen og det postprocesserede program. Maskinfilen vælger det ikke. Fanuc- og Haas-postprocessorerne skriver G21 (millimeter) eller G20 (tommer) i sin egen blok før enhver bevægelse. Carvera-postprocessoren afviser et tommedokument, fordi dens firmware kun accepterer millimeter. Kontrollér den første blok i forhold til de enheder, din styring forventer.
- **Vippet output.** Fanuc-postprocessoren aktiverer sin tilstand for værktøjscentrumspunkt (G43.4), når banen vipper værktøjet. Mellemstrømmen er specificeret sådan, at en postprocessor, der holder maskinen prismatisk, afviser en vippet datapost i stedet for at omfortolke den ([strømspecifikationen](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Se [Maskintyper](@/guide/check-and-post/machines.md) og [Operationer til fleraksebearbejdning](@/guide/multi-axis/operations-multiaxis.md).
- **Maskinfiler** angiver fakta (aksevandring, spindelomdrejningsområde, værktøjsveksler, stiv gevindskæring, kølemiddelkoder), og programmet kontrolleres mod de angivne fakta. En maskinfil er ingen garanti for, at en virkelig maskine er sikker: kontrollér dens tal mod manualen. Dokumentation af en ny maskine er beskrevet i [vejledningen til opsætning af nye maskiner](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

Output fra postprocessoren er altid et første udkast. Læs det første program linje for linje sammen med manualen til din styring, før du kører det. Se [Postprocessering](@/guide/check-and-post/posting.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
