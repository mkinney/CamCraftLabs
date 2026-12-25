+++
title = "Spaanafvoer en koelvloeistof"
description = "Spanen uit diepe gangen afvoeren, en de koelvloeistofinstellingen die CamCraft wegschrijft."
weight = 5
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De principes

**Spanen moeten uit de bewerkingszone weg.** Een spaan die in een diepe pocket of gleuf blijft liggen, wordt opnieuw verspaand. Dat verhit de snijkant, beschadigt de oppervlakte en kan het gereedschap laten vastlopen. Het risico neemt toe met de diepte, bij smalle gleuven (waar spanen nergens heen kunnen) en bij kleverige materialen.

**Diepe pockets en gleuven.** Frees in stappen van beperkte diepte in plaats van over de volledige spaangroeflengte. In een gleuf kunnen spanen alleen via de spaangroef ontsnappen, gebruik dus een lichtere gang, een kleinere snijdiepte of een gereedschap met minder spaangroeven.

**Universeel-diepboren.** In een diep gat wordt de boor tussen de boorstappen gedeeltelijk of volledig teruggetrokken, zodat de spanen worden afgevoerd en de koelvloeistof de punt kan bereiken. Een gat dat dieper is dan enkele diameters heeft dit meestal nodig.

**Lucht, nevel of vloedkoeling.** Vloedkoeling met koelvloeistof koelt en spoelt spanen weg, en is geschikt voor staal en diepe gangen. Nevel is lichter. Een luchtstraal verwijdert spanen en vermijdt de thermische schok die onderbroken koelvloeistoftoevoer bij hardmetaal geeft; het is een gangbare keuze voor aluminium en kunststoffen. Koelvloeistof door het gereedschap brengt vloeistof tot bij de punt in een diep gat.

## Wat CamCraft doet

- **Universeel-diepboren.** Bij de boorbewerking biedt **Cycle** de opties **Peck** voor spaanbreken en **Deep peck (full retract)** voor volledig terugtrekken tussen de boorstappen, naast cycli voor boren, tappen en uitdraaien. **Peck depth** stelt de stapgrootte in. **Dwell at bottom** geldt voor cycli die dit ondersteunen.
- **Stepdown** beperkt de diepte per niveau in pockets en gleuven.
- **Coolant** is een keuze per bewerking: **Off**, **Flood**, **Mist**, **Air** of **Through tool**. De postprocessor schakelt voor de bewerking de eigen code van de machine in. **Air** is een luchtstraal die spanen zonder vloeistof verwijdert. Een keuze waarvoor de machine geen code opgeeft, zoals lucht op een machine zonder vermelding voor lucht, of koelvloeistof door het gereedschap op een machine die dat niet heeft, blokkeert het posten met een melding die de keuze bij naam noemt, in plaats van op de gok te worden weggeschreven. De koelmodi worden door het machinebestand gedeclareerd; zie [Machinetypen](@/guide/check-and-post/machines.md). Een machine met lucht als enige koelvloeistof start nieuwe bewerkingen op **Air**.
- **De standaardinstelling komt van de machine.** Een nieuwe bewerking start met de koelvloeistof die het machinebestand als standaard opgeeft. De routers met Grbl, grblHAL, TinyG en de Sienci AltMill starten nieuwe bewerkingen op **Off**: de meeste hobbyrouters hebben geen vloedkoeling, en hun M8-pin is vaak niet aangesloten of stuurt iets anders aan. Flood en Mist blijven beschikbaar voor een router die ze heeft. Een machinebestand dat geen standaard opgeeft, start nieuwe bewerkingen op **Flood**, of op de eerste koelvloeistof van dat bestand als het geen vloedkoeling opgeeft. Een bewerking behoudt de koelvloeistof die erin is opgeslagen, dus een bestaand document wordt net als voorheen gepost.
- **Een document bewaart een eigen kopie van de machine.** Een document dat is opgeslagen voordat deze standaardinstelling bestond, start nieuwe bewerkingen nog steeds op **Flood**. Kies de machine opnieuw in de machinekiezer om de standaardinstelling ervan te krijgen.

CamCraft modelleert geen spanen en kan u dus niet vertellen dat een gleuf zal verstoppen. Beoordeel de eerste gang.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
