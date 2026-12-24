+++
title = "Spånfjernelse og kølemiddel"
description = "Sådan får du spånerne ud af dybe snit, og hvilke indstillinger for kølemiddel CamCraft skriver."
weight = 5
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

## Principperne

**Spånerne skal væk fra snittet.** En spån, der bliver liggende i en dyb lomme eller not, bliver skåret igen. Det opvarmer skærkanten, ridser overfladen og kan få værktøjet til at sætte sig fast. Risikoen vokser med dybden, ved smalle noter (hvor spånerne ikke har noget sted at gå hen) og ved klæbrige materialer.

**Dybe lommer og noter.** Skær i trin med begrænset dybde i stedet for i hele sporlængden. I en not kan spånerne kun slippe væk gennem værktøjets spor, så brug et lettere snit, en mindre skæredybde eller et værktøj med færre spor.

**Dybdeboring i trin.** I et dybt hul foretager boret en delvis eller fuld tilbagekørsel mellem boretrinene, så spånerne fjernes, og kølemidlet kan nå frem til spidsen. Et hul, der er dybere end nogle få diametre, kræver det normalt.

**Luft, tåge eller overrisling.** Overrisling med kølemiddel køler og skyller spånerne væk og egner sig til stål og dybe snit. Tåge er lettere. Et luftpust fjerner spånerne og undgår det termiske chok, som periodisk tilførsel af kølemiddel giver hårdmetal; det er et almindeligt valg til aluminium og plast. Kølemiddel gennem værktøjet leverer væske ved spidsen i et dybt hul.

## Hvad CamCraft gør

- **Dybdeboring i trin.** Boreoperationens **Cycle** tilbyder **Peck** til spånbrydning og **Deep peck (full retract)** til fuld tilbagekørsel mellem boretrinene, ud over cyklusser til boring, gevindskæring og udboring. **Peck depth** angiver tilvæksten pr. trin. **Dwell at bottom** gælder for de cyklusser, der understøtter det.
- **Stepdown** begrænser dybden pr. niveau i lommer og noter.
- **Coolant** vælges for hver operation: **Off**, **Flood**, **Mist**, **Air** eller **Through tool**. Postprocessoren tænder maskinens egen kode for operationen. **Air** er et luftpust, der fjerner spåner uden væske. Et valg, som maskinen ikke angiver nogen kode for, f.eks. luft på en maskine uden en post for luft eller kølemiddel gennem værktøjet på en maskine uden denne mulighed, blokerer postprocesseringen med angivelse af navnet i stedet for at blive skrevet som et gæt. Kølemiddeltyperne erklæres i maskinfilen; se [Maskintyper](@/guide/check-and-post/machines.md). En maskine, hvis eneste kølemiddel er luft, starter nye operationer med **Air**.
- **Standardvalget kommer fra maskinen.** En ny operation starter med det kølemiddel, som dens maskinfil angiver som standard. Routerne Grbl, grblHAL, TinyG og Sienci AltMill starter nye operationer med **Off**: de fleste hobbyroutere har ikke overrislingskøling, og deres M8-ben er ofte ikke forbundet eller styrer noget andet. Flood og Mist kan stadig vælges til en router, der har dem. En maskinfil, der ikke angiver nogen standard, starter nye operationer med **Flood** eller med sit første kølemiddel, når den ikke angiver Flood. En operation beholder det kølemiddel, den har gemt, så et eksisterende dokument postprocesseres som før.
- **Et dokument beholder sin egen kopi af maskinen.** Et dokument, der blev gemt, før denne standard fandtes, starter stadig nye operationer med **Flood**. Vælg maskinen igen i maskinvælgeren for at få dens standard.

CamCraft modellerer ikke spåner, så programmet kan ikke fortælle dig, at en not vil pakke til med spåner. Vurder det første snit.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
