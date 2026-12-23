+++
title = "Oppervlakteafwerking en tolerantie"
description = "Zijdelingse aanzet en restribbelhoogte, toegave voor de eindbewerking, tolerantie-instellingen en maatvastheid over opspanningen heen."
weight = 6
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De principes

**Restribbelhoogte.** Een bolfrees of een gereedschap met afgeronde neus dat stapsgewijs over een gebogen oppervlakte beweegt, laat tussen de gangen een ribbel achter. Voor een bol met radius `R` en een zijdelingse aanzet `s` is de ribbelhoogte `h = R - sqrt(R^2 - (s/2)^2)`, ongeveer `s^2 / (8R)`. Om een gewenste hoogte te halen, is de zijdelingse aanzet ongeveer `sqrt(8 R h)`. Het halveren van de zijdelingse aanzet verkleint de ribbel tot een kwart, bij tweemaal zoveel tijd aan snijden. Op een vlakke bodem met een vlakke vingerfrees laat de zijdelingse aanzet geen ribbel achter, maar er moet nog steeds overlap zijn.

**Toegave voor de eindbewerking.** Laat een kleine, gelijkmatige laag over voor de gang van de eindbewerking en snijd die met een lichte, constante belasting. Bij te weinig wrijft het gereedschap voor de eindbewerking over ongelijkmatig afruwen; bij te veel buigt het door.

**Tolerantie op het model tegenover de gereedschapsbaan.** Het model heeft maattoleranties (wat de tekening toestaat). De gereedschapsbaan heeft een eigen tolerantie: de grootste fout door het benaderen van krommen met korte bewegingen. Houd de tolerantie van de gereedschapsbaan ruim binnen de tolerantie van het stuk, bijvoorbeeld een fractie daarvan. Een nauwere waarde geeft grotere programma's en een tragere beweging op de machine.

**Tolerantie vasthouden over opspanningen heen.** Elke keer opnieuw opspannen voegt een positiefout toe. Elementen die een nauwe onderlinge relatie moeten behouden, kunt u het best in dezelfde opspanning snijden, of positioneren vanaf een gemeenschappelijke referentie-oppervlakte of referentielijn, zoals een gekotterd gat of een bewerkt vlak.

## Wat CamCraft doet

- **Cusp height** is een instelling van de bewerkingen voor het frezen. Bij de soorten 3D-eindbewerking is het het budget voor de eindbewerking: lijnen en niveaus worden op basis daarvan op afstand gezet, zodat de restribbel ongeveer gelijk is aan de restribbelhoogte (iets meer bij een grove restribbelhoogte). Waar de zijdelingse aanzet op **Auto** staat, berekent CamCraft die uit de restribbelhoogte en het gereedschap volgens de restribbelformule; een opgegeven zijdelingse aanzet heeft voorrang op de berekende waarde.
- **Chord tolerance** (koordetolerantie) is beschikbaar bij de patronen voor 3D-eindbewerking die passend gemaakte lijnen en bogen aanbieden. De instelling begrenst de koordefout wanneer die bewegingen het model volgen. **Auto** gebruikt een kwart van de restribbelhoogte. Dit regelt de benadering van krommen, los van de ribbelhoogte tussen de gangen.
- **Een restribbelcontrole** bij de 3D-eindbewerking meldt een ribbel die buiten de tolerantie uitsteekt. Die wordt bij de bewerking getoond en benoemd, maar het is een kwaliteitsopmerking die het posten nooit blokkeert (het is geen ongewenste insnijding in het model en ook geen botsing).
- **Stock to leave** is de toegave voor de eindbewerking.
- **Setups** nemen het materiaal en de nulpuntverschuiving mee van de ene opspanning naar de andere (**Carry stock and WCS over**), en een latere opspanning kan het materiaal zien dat een eerdere heeft overgelaten. Zie [Opspanningen](@/guide/set-up/setups.md).

CamCraft leest geen toleranties uit het model en controleert een geprogrammeerde maat niet aan de hand van een tekening. Het programma is een baan in de richting van de geometrie van het model; of het stuk aan de tekening voldoet, wordt bepaald door het te meten. De nauwkeurigheid van de opspanning bij opnieuw opspannen hangt af van uw werkstukopspanning en van hoe u het nulpunt door aanraken instelt; CamCraft kan dat niet verifiëren.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
