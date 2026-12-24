+++
title = "Stivhed, rystelser og udbøjning"
description = "Hvorfor lange værktøjer, tynde vægge og løse opspændinger giver dårlige snit, og hvad der skal ændres."
weight = 4
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Principperne

**Værktøjets længde i forhold til diameteren.** Et værktøj bøjer som en udkraget bjælke: udbøjningen vokser med udhænget i tredje potens og falder med diameteren i fjerde potens. Ved et udhæng på mere end cirka fire gange diameteren kræver et værktøj lettere snit, og ved mere end omkring seks gange kræver det meget lettere snit. Et udbøjet værktøj giver et snit med en konisk væg, så maskindelen bliver bredere forneden end foroven.

**Tynde vægge og bunde.** En tynd væg giver efter væk fra værktøjet, fjedrer tilbage og bliver derefter ramt af et nyt snit, hvilket giver rystelser, dårlig målnøjagtighed og en ru overflade. En tynd bund gør det samme under aksial belastning.

**Lad materiale stå af hensyn til stivheden, og færdigbearbejd det til sidst.** Skrub, mens maskindelen stadig er en tyk, stiv blok. Efterlad et overmål til færdigbearbejdning, og tag de tynde features til mål med et sidste let snit, ideelt set i flere lave gennemløb, så væggen støttes af ubearbejdet materiale under værktøjet.

**Maskindelens bevægelse.** Bearbejdningen frigør spændinger i materialet, og fastspændingen kan deformere en tynd maskindel. Skrubning af begge sider før færdigbearbejdning af nogen af dem samt at løsne og spænde let fast igen før et sletgennemløb er almindelige måder at lade den sætte sig på.

**Når det ryster.** Rystelser er en selvforstærkende vibration: en regelmæssig deling og en bølget overflade. Ændr én ting ad gangen: reducer det radiale indgreb, gør udhænget kortere, kontrollér emneopspændingen, og sæt derefter spindelomdrejningstallet lidt op eller ned (det omdrejningstal, der undgår en resonans, findes ved at prøve sig frem). Lavere tilspænding ved samme omdrejningstal gør det som regel værre, fordi spånen bliver for tynd.

## Hvad CamCraft gør

- **Stock to leave** på fanen Passes er overmålet til færdigbearbejdning: skrubningen stopper denne afstand fra modellen, og en senere operation færdigbearbejder det. Læg sletbearbejdningen sidst; se [Operationernes rækkefølge](@/guide/check-and-post/order-of-operations.md).
- **Holdetapper på konturen** (antal, bredde og højde på holdetapperne) holder en konturfræset maskindel fast på råemnet, mens dens omrids skæres med et snit.
- **Sideværts fremrykning, fremrykdybde og indgreb** angives pr. operation, så et let sletgennemløb på en tynd væg er en separat operation med sine egne indstillinger.
- **Holdere og udhæng** gemmes på værktøjet, og kollisioner med dem kontrolleres ([Valg af værktøj](@/guide/fundamentals/tool-selection.md)).
- **Workholding** og emneholdere hører til opspændingen, og kollisioner med emneholdere kontrolleres; se [Emneopspænding](@/guide/set-up/workholding.md).

CamCraft modellerer ikke udbøjning af værktøjet, eftergivelse i maskindelen eller rystelser. Det kan ikke advare dig om, at en væg er for tynd, eller at et værktøj er for langt til et snit. Den vurdering og kontrollen af det første snit er dit ansvar.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
