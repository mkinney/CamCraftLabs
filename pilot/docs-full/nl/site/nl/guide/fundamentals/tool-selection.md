+++
title = "Gereedschapskeuze en bereik"
description = "Het kiezen van het kortste gereedschap dat ver genoeg reikt, en hoe CamCraft het bereik en de gereedschapshouders controleert."
weight = 2
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De principes

**Het kortste gereedschap dat ver genoeg reikt.** De stijfheid van een gereedschap neemt af met de derde macht van de niet-ondersteunde lengte. Gebruik het kortste gereedschap en de kleinste uitsteeklengte (de lengte van het voorvlak van de gereedschapshouder tot de punt) waarmee het diepste element wordt bereikt met een veiligheidsafstand voor de gereedschapshouder. Zie [Stijfheid](@/guide/fundamentals/rigidity.md).

**Diameter in verhouding tot het stuk.** Een gereedschap kan geen binnenhoek snijden die scherper is dan zijn eigen radius, dus de kleinste afrondingsstraal van een binnenhoek begrenst het grootste gereedschap voor de eindbewerking van die hoek. Voor het afruwen kunt u een groter gereedschap gebruiken; een kleiner ruimt daarna op wat overblijft (restbewerking, zie [Gereedschapsbaanstrategie](@/guide/fundamentals/toolpath-strategy.md)). In een smalle kamer moet het gereedschap ook in de smalste breedte passen, met ruimte om te bewegen.

**Spaangroeven en materiaal.** Minder spaangroeven laten meer ruimte voor spanen, wat geschikt is voor zacht, taai materiaal en diepe gleuven. Meer spaangroeven maken een hogere voeding bij dezelfde aanzet per tand mogelijk en geven een fijner oppervlak in harder materiaal. Hardmetaal loopt sneller en is stijver dan HSS, maar brokkelt gemakkelijker af bij stootbelasting.

**Veiligheidsafstand van de gereedschapshouder.** De gereedschapshouder is breder dan het snijgereedschap. Wanneer u langs een wand omlaag of in een kamer reikt, kan de gereedschapshouder of de schacht het stuk of een klem raken voordat de punt dat doet.

## Wat CamCraft doet

Een gereedschap slaat zijn diameter, spaangroeflengte, schachtdiameter en -lengte, diameter en lengte van de gereedschapshouder, aantal spaangroeven, snijkantmateriaal en of het tot in het centrum snijdt op. Een gereedschapshouder kan ook een gemodelleerd lichaam, een raster of een getekend profiel zijn, en de controles lezen dan dat lichaam in plaats van een eenvoudige cilinder.

- **Het bereik wordt bij het boren tijdens het genereren gecontroleerd.** Een boor mag niet dieper in het materiaal gaan dan zijn bruikbare spaangroef, en zijn gereedschapshouder moet bij elke beweging vrij blijven van het materiaal. Beide controles weigeren met vermelding van de naam, voordat de baan de postprocessor kan bereiken.
- **Meldingen over het bereik bij het frezen** wijzen op een kamer, Adaptive, Offset of 2D-contour die dieper snijdt dan de spaangroeflengte van het gereedschap. De melding houdt op zichzelf het posten niet tegen; dat bepalen de botsingscontroles van de schacht en de gereedschapshouder.
- **Botsingen worden gecontroleerd op het gesimuleerde programma.** De simulatie markeert bewegingen waarbij de schacht of de gereedschapshouder door materiaal gaat, waarbij een beweging het snijgereedschap door een werkstukhouder voert, en waarbij een ijlgang door het ruwe materiaal gaat. De gemarkeerde bewegingen worden in de viewport aangegeven, en een gemarkeerd programma wordt niet gepost. Een beweging wordt beoordeeld op de hoogte van elk van haar punten, bogen en helixen inbegrepen: een helixvormig terugtrekken of een draadfrees die vanaf de bodem van een gat omhoog gaat, wordt gemeld waar de schacht of de gereedschapshouder een wand onder de bovenkant van die wand passeert, en een boog die pas langs een wand omlaag komt nadat hij er vrij van is, wordt niet gemeld.
- **Limieten van de werktuigmachine** (gereedschapslengte en diameter die het magazijn accepteert) worden gecontroleerd ten opzichte van de gekoppelde machine wanneer die ze vermeldt.

Wat CamCraft niet heeft, is een apart rapport van "de kleinste binnenradius in dit werkstuk vergeleken met uw snijgereedschap". Een snijgereedschap dat te groot is voor een hoek, laat daar gewoon materiaal staan; **Deviate** toont het resterende materiaal, en een restbewerking met een kleiner snijgereedschap kan het wegnemen.

Zie [Bewerkingen](@/guide/operations/_index.md) en de [woordenlijst](@/guide/reference/glossary.md) voor de termen rond de gereedschapshouder en de uitsteeklengte.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
