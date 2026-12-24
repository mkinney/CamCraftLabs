+++
title = "Stijfheid, ratteltrillingen en doorbuiging"
description = "Waarom lange gereedschappen, dunne wanden en losse opspanningen slecht snijden, en wat u moet veranderen."
weight = 4
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De principes

**Gereedschapslengte ten opzichte van diameter.** Een gereedschap buigt als een eenzijdig ingeklemde balk: de doorbuiging neemt toe met de derde macht van de uitsteeklengte en neemt af met de vierde macht van de diameter. Bij een uitsteeklengte van meer dan ongeveer vier keer de diameter heeft een gereedschap lichtere sneden nodig, en boven ongeveer zes keer veel lichtere. Een doorgebogen gereedschap snijdt een tapse wand, waardoor het werkstuk onderaan breder blijft dan bovenaan.

**Dunne wanden en bodems.** Een dunne wand buigt weg van het gereedschap, veert terug en wordt dan opnieuw gesneden, wat ratteltrillingen, een slechte maatvoering en een ruwe oppervlakteafwerking geeft. Een dunne bodem doet hetzelfde onder axiale belasting.

**Laat materiaal staan voor de stijfheid, en doe de eindbewerking daarvan als laatste.** Voer de grove verwerking uit terwijl het werkstuk nog een dik, stijf blok is. Laat een toegave voor de eindbewerking staan en snijd de dunne details op maat in een laatste lichte gang, idealiter in meerdere ondiepe gangen, zodat de wand wordt ondersteund door nog niet gesneden materiaal onder het gereedschap.

**Beweging van het werkstuk.** Door het snijden komen spanningen in het materiaal vrij, en opklemmen kan een dun werkstuk vervormen. Beide zijden afruwen voordat u bij een van beide de eindbewerking uitvoert, en vóór een eindbewerkingsgang de klemmen losmaken en licht opnieuw vastzetten, zijn gangbare manieren om het materiaal te laten zetten.

**Als het rattelt.** Ratteltrillingen zijn zelfopgewekte trillingen: een regelmatige toon en een golvende oppervlakte. Verander één ding tegelijk: verminder de radiale ingrijping, verkort de uitsteeklengte, controleer de werkstukopspanning en verhoog of verlaag dan het spiltoerental een beetje (het toerental dat resonantie vermijdt, vindt u door te proberen). Een lagere voeding bij hetzelfde toerental maakt het meestal erger, omdat de spaan te dun wordt.

## Wat CamCraft doet

- **Stock to leave** op het tabblad Passes is de toegave voor de eindbewerking: de grove verwerking stopt op die afstand vóór het model, en een latere bewerking voert daarvan de eindbewerking uit. Zet de eindbewerking als laatste in de volgorde; zie [Volgorde van bewerkingen](@/guide/check-and-post/order-of-operations.md).
- **Contourbruggetjes** (aantal, breedte en hoogte van de bruggetjes) houden een werkstuk met uitgesneden profiel vast aan het materiaal terwijl de omtrek wordt gesneden.
- **Zijdelingse verplaatsing, snijdiepte en ingrijping** gelden per bewerking, dus een lichte eindbewerkingsgang op een dunne wand is een aparte bewerking met eigen instellingen.
- **Gereedschapshouders en uitsteeklengte** worden bij het gereedschap opgeslagen, en botsingen daarmee worden gecontroleerd ([Gereedschapskeuze](@/guide/fundamentals/tool-selection.md)).
- **Workholding** en werkstukhouders horen bij de opspanning, en botsingen met werkstukhouders worden gecontroleerd; zie [Werkstukopspanning](@/guide/set-up/workholding.md).

CamCraft modelleert geen doorbuiging van het gereedschap, meegeven van het werkstuk of ratteltrillingen. Het kan u niet waarschuwen dat een wand te dun of een gereedschap te lang is voor een snede. Die beoordeling, en de controle van de eerste snede, zijn aan u.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
