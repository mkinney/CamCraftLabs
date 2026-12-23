+++
title = "Strategie voor de gereedschapsbaan"
description = "Adaptief en conventioneel afruwen, meelopend en tegenlopend frezen, strategieën voor de eindbewerking en restbewerking."
weight = 3
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De principes

**Conventioneel afruwen** ruimt een pocket uit in evenwijdig verschoven ringen of in een raster. In hoeken en wanneer een ring sluit, grijpt het snijgereedschap plotseling in meer materiaal in, waardoor de belasting piekt. Voeding en diepte moeten op het zwaarste punt worden afgestemd.

**Adaptief afruwen (constante ingrijping)** vormt de baan zo dat de ingrijping van het snijgereedschap overal dicht bij een ingestelde grens blijft, met bogen in plaats van scherpe bochten. Omdat de belasting gelijkmatig is, zijn een diepere axiale snede en een hogere voeding mogelijk, en wordt de slijtage over de hele spaangroeflengte verdeeld.

**Meelopend versus tegenlopend frezen.** Bij meelopend frezen draait het snijgereedschap op het contactpunt met de voeding mee: de spaan begint dik en eindigt dun. Het geeft meestal een betere oppervlakteafwerking en minder wrijving, en het trekt het snijgereedschap in de snede, dus is een machine zonder speling nodig. Tegenlopend frezen begint dun en eindigt dik, en duwt het snijgereedschap weg. Bij het afruwen van een harde walshuid aan de oppervlakte heeft dit soms de voorkeur. Meelopend frezen is de gebruikelijke standaard.

**Een strategie voor de eindbewerking kiezen op basis van de oppervlakte.** Bij steile wanden passen gangen die constante Z-niveaus volgen (waterline). Bij licht hellende en vlakke gebieden passen gangen die de oppervlakte in een raster volgen, omdat bij een waterline-gang de tussenafstand groter wordt naarmate de oppervlakte vlakker wordt. Bij bodems past één vlakke gang. De meeste 3D-werkstukken hebben beide nodig: verdeel op helling, zodat elke strategie de oppervlakken snijdt waarvoor ze goed geschikt is.

**Restbewerking.** Na een groot snijgereedschap blijft er materiaal achter in hoeken en smalle gebieden. Een latere bewerking met een kleiner snijgereedschap kan tot alleen die gebieden worden beperkt, in plaats van alles opnieuw te snijden.

## Wat CamCraft doet

- **Adaptive** is een soort bewerking (2D). De instelling **Method** kiest **Spiral** of **Trochoidal**, met **Optimal load** en **Stock to leave** op het tabblad Passes. De methode Trochoidal voor wervelfrezen biedt ook **Max engagement**, **Loop width** en **Return** (**Auto**, **Microlift** of **Retract**). **Forward step** hoort bij de aparte bewerking Trochoidal Slot voor het wervelfrezen van een gleuf. De 3D-pocket heeft ook een adaptieve strategie per niveau.
- **Climb milling** is een selectievakje op het tabblad Feeds van de bewerkingssoorten voor frezen.
- **3D Finish** biedt Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph en Flow. **Steep and shallow** verdeelt de oppervlakte op helling, met een instelling voor elke kant.
- **Rest roughing** is een selectievakje op de 3D-pocket: een afsluitende reeks stappen zorgt voor het snijden van wat de niveaus laten staan. Over opspanningen heen kan het ruwe materiaal uit de vorige opspanning worden meegenomen, zodat latere controles zien wat de eerdere heeft achtergelaten.
- De eindbewerking Pencil volgt de holle hoeken die een grotere referentiekogel laat staan.

De volledige lijst van soorten en hun instellingen staat op de pagina [Bewerkingen](@/guide/operations/_index.md); het ordenen ervan wordt behandeld in [Volgorde van de bewerkingen](@/guide/check-and-post/order-of-operations.md).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
