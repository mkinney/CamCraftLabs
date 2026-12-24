+++
title = "Valg af værktøj og rækkevidde"
description = "Valg af det korteste værktøj, der kan nå, og hvordan CamCraft kontrollerer rækkevidde og værktøjsholdere."
weight = 2
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Principperne

**Det korteste værktøj, der kan nå.** Et værktøjs stivhed falder med tredje potens af dets ikke-understøttede længde. Brug det korteste værktøj og det mindste udhæng (længden fra værktøjsholderens endeflade til spidsen), der når den dybeste feature med sikkerhedsafstand for værktøjsholderen. Se [Stivhed](@/guide/fundamentals/rigidity.md).

**Diameter i forhold til maskindelen.** Et værktøj kan ikke fræse et indvendigt hjørne, der er skarpere end dets egen radius, så den mindste indvendige hjørneradius begrænser, hvor stort et værktøj der kan bruges til færdigbearbejdning af det hjørne. Til skrubning kan der bruges et større værktøj; et mindre fjerner derefter det, der er tilbage (restbearbejdning, se [Værktøjsbanestrategi](@/guide/fundamentals/toolpath-strategy.md)). I en smal lomme skal værktøjet også kunne være i den smalleste bredde med plads til at bevæge sig.

**Spor og materiale.** Færre spor giver mere plads til spåner, hvilket passer til bløde, klæbende materialer og dybe noter. Flere spor tillader en højere tilspænding ved samme tilspænding pr. tand og giver en finere overflade i hårdere materiale. Hårdmetal kører hurtigere og er stivere end HSS, men får lettere skår ved stødbelastning.

**Sikkerhedsafstand for værktøjsholderen.** Værktøjsholderen er bredere end det skærende værktøj. Når man går ned langs en væg eller ind i en lomme, kan holderen eller skaftet ramme maskindelen eller et spændejern, før spidsen gør det.

## Hvad CamCraft gør

Et værktøj gemmer sin diameter, sporlængde, skaftdiameter og skaftlængde, holderdiameter og holderlængde, antal spor, skærmateriale, og om det skærer til centrum. En værktøjsholder kan også være et modelleret legeme, et gitter eller en tegnet profil, og kontrollerne læser så dette legeme i stedet for en simpel cylinder.

- **Rækkevidden kontrolleres for boring ved generering.** Et bor må ikke gå dybere ned i materialet end dets brugbare spor, og dets holder skal gå fri af råemnet under hver bevægelse. Begge kontroller afviser med en meddelelse, der nævner det pågældende ved navn, før banen kan nå frem til postprocessoren.
- **Bemærkninger om rækkevidde ved fræsning** udpeger en lomme, Adaptive, Offset eller 2D-kontur, der skærer dybere end værktøjets sporlængde. Bemærkningen tilbageholder ikke i sig selv postprocesseringen; det afgør kontrollerne for kollision med skaft og værktøjsholder.
- **Kollisioner kontrolleres på det simulerede program.** Simuleringen markerer bevægelser, hvor skaftet eller værktøjsholderen føres gennem materiale, hvor en bevægelse fører værktøjet gennem en emneholder, og hvor en ilgang går gennem råemnet. De markerede bevægelser fremhæves i visningen, og et markeret program bliver ikke postprocesseret. En bevægelse aflæses i højden for hvert af dens punkter, inklusive buer og helixer: en skrueformet tilbagekørsel eller en gevindfræser, der kører op fra bunden af et hul, nævnes, hvor dens skaft eller holder passerer en væg under væggens top, og en bue, der først kommer ned forbi en væg, efter at den er gået fri af den, nævnes ikke.
- **Maskinens værktøjsgrænser** (den værktøjslængde og -diameter, magasinet kan tage) kontrolleres mod den monterede maskine, når den angiver dem.

Det, CamCraft ikke har, er en separat rapport over "den mindste indvendige radius i denne maskindel i forhold til dit værktøj". Et værktøj, der er for stort til et hjørne, efterlader ganske enkelt materiale dér; **Deviate** viser det resterende materiale, og restbearbejdning med et mindre værktøj kan fjerne det.

Se [Operationer](@/guide/operations/_index.md) og [ordlisten](@/guide/reference/glossary.md) for begreber om værktøjsholdere og udhæng.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
