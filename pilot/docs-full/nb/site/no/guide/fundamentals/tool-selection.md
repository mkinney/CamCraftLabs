+++
title = "Verktøyvalg og rekkevidde"
description = "Valg av det korteste verktøyet som når frem, og hvordan CamCraft kontrollerer rekkevidde og holdere."
weight = 2
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

## Prinsippene

**Det korteste verktøyet som når frem.** Stivheten til et verktøy avtar med tredje potens av den frie lengden. Bruk det korteste verktøyet og det minste utstikket (lengden fra holderens endeflate til spissen) som når ned til den dypeste detaljen med klaring for holderen. Se [Stivhet](@/guide/fundamentals/rigidity.md).

**Diameter i forhold til delen.** Et verktøy kan ikke ta et innvendig hjørne som er skarpere enn verktøyets egen radius, så den minste innvendige hjørneradien begrenser hvor stort verktøyet for finbearbeiding av hjørnet kan være. Grovbearbeiding kan bruke et større verktøy; et mindre fjerner deretter det som står igjen (restbearbeiding, se [Verktøybanestrategi](@/guide/fundamentals/toolpath-strategy.md)). I en smal lomme må verktøyet også få plass i den smaleste bredden, med rom til å bevege seg.

**Spor og materiale.** Færre spor gir mer plass til spon, noe som passer til mykt, seigt materiale og dype noter. Flere spor tillater høyere mating ved samme mating per tann og gir en finere overflate i hardere materiale. Hardmetall går raskere og er stivere enn HSS, men får lettere utbrytninger ved støt.

**Klaring for holderen.** Holderen er bredere enn skjæreverktøyet. Når verktøyet går ned langs en vegg eller ned i en lomme, kan holderen eller skaftet treffe delen eller en klemme før spissen gjør det.

## Hva CamCraft gjør

Et verktøy lagrer diameter, sporlengde, skaftdiameter og skaftlengde, holderdiameter og holderlengde, antall spor, skjærmateriale og om det tar snitt helt inn til senter. En holder kan også være en modellert kropp, et gitternett eller en tegnet profil, og kontrollene leser da kroppen i stedet for en enkel sylinder.

- **Rekkevidden kontrolleres ved generering for boring.** Et bor kan ikke gå dypere ned i materiale enn den brukbare sporlengden, og holderen må gå klar av emnet i hver eneste bevegelse. Begge kontrollene avviser og navngir det det gjelder, før banen kan nå postprosessoren.
- **Merknader om rekkevidde ved fresing** peker ut en lomme, Adaptive, Offset eller 2D-kontur som tar snitt dypere enn sporlengden på verktøyet. Merknaden stopper ikke postingen i seg selv; det avgjøres av kollisjonskontrollene for skaft og holder.
- **Kollisjoner kontrolleres på det simulerte programmet.** Simuleringen flagger bevegelser der skaftet eller holderen føres gjennom materiale, der en bevegelse fører verktøyet gjennom en fikstur, og der en hurtiggang går gjennom emnet. De flaggede bevegelsene markeres i visningsvinduet, og et flagget program blir ikke postet. En bevegelse leses i høyden til hvert av punktene sine, buer og helikser inkludert: en heliksformet retur eller en gjengefres som klatrer opp fra bunnen av et hull, navngis der skaftet eller holderen passerer en vegg under toppen av veggen, og en bue som kommer ned forbi en vegg først etter at den har gått klar av den, navngis ikke.
- **Maskinens verktøygrenser** (verktøylengden og diameteren som magasinet tar imot) kontrolleres mot den monterte maskinen når den oppgir dem.

Det CamCraft ikke har, er en egen rapport om «den minste innvendige radien i denne delen sammenlignet med verktøyet ditt». Et verktøy som er for stort for et hjørne, lar ganske enkelt materiale stå igjen der; **Deviate** viser materialet som står igjen, og restbearbeiding med et mindre verktøy kan ta det.

Se [Operasjoner](@/guide/operations/_index.md) og [ordlisten](@/guide/reference/glossary.md) for begreper om holder og utstikk.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
