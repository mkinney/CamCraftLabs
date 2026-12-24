+++
title = "Een programma beproeven"
description = "Simulatie, verify en wat de weigeringen ervan betekenen, een dry run, NC-regel voor NC-regel draaien en de controle van het eerste stuk."
weight = 7
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## De principes

Een programma is een bewering dat een baan veilig is en het juiste materiaal wegneemt. Bewijs dat in fasen, die elk goedkoper zijn dan een crash:

1. Gebruik **Simulate** om te simuleren hoe het materiaal wordt gesneden, en vergelijk het resultaat met het model.
2. **Dry run** aan de machine met de spil uit en het gereedschap ruim boven het werkstuk (bijvoorbeeld met een verhoogde Z-nulpuntverschuiving), waarbij u de hele baan in het oog houdt op alles wat u niet verwacht.
3. **Single block** bij de eerste sneden: één NC-regel per keer, met de overrides voor voeding en ijlgang teruggedraaid, een hand bij de stopknop, terwijl u de resterende weg in de gaten houdt.
4. **Eerste stuk.** Snijd één werkstuk, meet het op, en draai pas daarna de serie.

Software controleert de gegevens over model, materiaal, gereedschap en machine die ze heeft gekregen. Ze kan niet zien dat u een klem bent vergeten in te voeren of dat een gereedschapslengte verkeerd is.

## Wat CamCraft doet

- **Simulate** speelt het programma af op het materiaal. **Deviate** kleurt waar materiaal is blijven staan of waar het programma in het werkstuk heeft gesneden, en **Frame rest** en **Frame gouge** gaan elk naar hun ergste plek. **Paths** toont de gereedschapsbanen uit de cache samen.
- **Verify** wordt uitgevoerd bij **Post**. Het schrijft het programma alleen weg als elke bewerking gegenereerd en actueel is, geen enkele een blokkerende waarschuwing heeft en het hele programma slaagt: geen insnijding in het werkstuk, geen beweging die een werkstukhouder raakt, geen ijlgang die door materiaal loopt en geen beweging die een limiet overschrijdt die de gemonteerde machine opgeeft. Zie [Posten](@/guide/check-and-post/posting.md).
- **Wat een weigering betekent.** De melding noemt de bewerking en het probleem. Een weigering wegens insnijding betekent dat de gesimuleerde frees materiaal van het model heeft weggenomen; een weigering wegens een waarschuwing noemt de gemarkeerde bewegingen, die in de viewport zijn aangeduid. De tabel met veelvoorkomende meldingen staat in [Een weigering lezen](@/guide/reference/refusals.md) en [Problemen oplossen](@/guide/reference/troubleshooting.md).
- **Waarom weigeren in plaats van waarschuwen.** Een waarschuwing in een dialoogvenster wordt weggeklikt en het programma wordt toch gepost. Waar de uitvoer het gereedschap in het werkstuk of een werkstukhouder zou kunnen sturen, schrijft CamCraft niets weg en laat het een bestaand bestand ongemoeid. Adviserende opmerkingen verschijnen bij de bewerking zonder het posten tegen te houden. Voorbeelden zijn de kwaliteit van de restribbels, de zoekafstand van de sonde, het bereik van de spaangroeven, de keuze van de manier waarop het gereedschap het materiaal ingaat en de ingrijping. Lees deze opmerkingen voordat u gaat snijden; een opmerking vervangt de controles op botsingen niet.
- **"Not judged" (niet beoordeeld) is niet "in orde".** Een scan naar verborgen materiaal die zijn budget bereikt, wordt als niet beoordeeld gemeld en houdt het posten tegen. Dit telt nooit als nul resterend materiaal. Als de materiaalsimulatie van het programma niet kan worden voltooid, meldt deze de reden. Het posten kan alleen doorgaan wanneer actuele controles van de bewerkingen het programma dekken en de andere vereiste controles slagen; anders wordt het geweigerd. In de modus Envelope wordt een rechte snede met een rechtopstaande vlakke vingerfrees of torusfrees op insnijdingen gecontroleerd tegen het vaste lichaam van het model; elke boog of gekantelde snede met die gereedschappen wordt uit veiligheid als insnijding afgekeurd. Bij een eindbewerking 3D Finish Waterline met die frezen meet Envelope daarna het resterende materiaal: trapsporen tussen niveaus verschijnen als een opmerking over restribbels, en materiaal in een hoek die krapper is dan de frees wordt benoemd (MCP-soort `rest_unformed`) en houdt het posten tegen. Bij elke andere snede met een vlakke frees of torusfrees meet Envelope het resterende materiaal niet. Nadat de geometriecontrole voor de rechtopstaande snede is voltooid, meldt het `flat or bull-nose rest unmeasured from move <n>` (MCP-soort `rest_unjudged`) en houdt het het posten tegen, in plaats van het resterende materiaal als nul te beschouwen. Een boog of gekantelde snede die niet kan worden beoordeeld, meldt in plaats daarvan een insnijding, zonder deze restwaarschuwing. (De eindbewerking 3D Finish accepteert een vlakke vingerfrees of torusfrees alleen in het patroon Waterline; de andere Envelope-bewerkingen voor frezen vereisen nog steeds kogelfrezen.)
- **Materiaal dat een bolfrees niet kan bereiken.** Bij een gang met een rechtopstaande bolfrees kan materiaal verborgen zitten onder het eigen materiaal van het stuk (een gesloten dwarsboring, een achtersnijding), dat de bolfrees in geen enkele stand van bovenaf kan raken zonder in het stuk erboven te snijden. Zulk materiaal wordt met diepte en plaats genoemd (MCP-type `beyond_reach`) en houdt het posten niet tegen: een andere opspanning of een achtersnijdingsfrees moet het wegsnijden. Bij een gang met een gekantelde bolfrees blijft dat materiaal het restmateriaal van de gang en houdt het posten tegen; bij een bolfrees met hals eindigt het bereik bij de hals, dus ook materiaal onder een dak waar de hals onderdoor zou kunnen, houdt het posten tegen.
- **Opspanningsbladen** vermelden voor de operator de gereedschappen van elke opspanning in wisselvolgorde, met de geschatte tijd.

Een groene poort is geen garantie. Voer bij elk nieuw programma de bovenstaande stappen uit voor de droogloop, het NC-regel voor NC-regel uitvoeren en het eerste proefstuk.

## Materiaalsimulatie in CamCraft

Deze punten beschrijven wat de materiaalsimulatie in deze release doet:

- Wanneer de rij Stock van de actieve opspanning in de Browser verborgen is, staat in de regel onder de afspeelbediening van de simulatie: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Het materiaal is verborgen, dus de materiaalafname wordt niet getoond. Toon de rij Stock in de Browser om die te zien.)
- Wanneer het programma meer dan één opspanning heeft, toont de simulatie het onbewerkte materiaal. Dit is alleen voor de weergave. Op de afspeelkaart staat "Uncut stock shown (display only)" (Onbewerkt materiaal getoond, alleen voor weergave), en de regel boven het aanzicht noemt het materiaal dat de bewerkingen gebruiken, bijvoorbeeld "the operations of Setup2 use what Setup1 leaves behind". De instellingenpagina van zo'n opspanning vermeldt dit ook.
- De field engine snijdt lange gangen en diep insteken van een breed gereedschap in delen. Ook een korte beweging van een breed gereedschap snijdt. Voorheen weigerde de field engine bewegingen die de column engine wel sneed.
- Een zijde van het materiaal die enkele float-stappen langer is dan een geheel aantal cellen, krijgt geen extra kolom, plak of oordeelcel.
- Een bodem van een snede die op het bemonsteringsrooster ligt, wordt met marching tetrahedra omgezet in een raster dat een geldig gesloten vast lichaam vormt, ook wanneer de monsters ervan zeer kleine waarden van beide tekens geven.
- De controle op een gesloten raster weigert een rand met vier of meer facetten, niet alleen een oneven aantal. Voor zo'n raster wordt teruggevallen op marching tetrahedra.
- De materiaalexport schrijft een raster van bewerkt materiaal als een gesloten vast lichaam, ook waar de hoekpunten dichter bij elkaar liggen dan de float-precisie van het STL-bestand. Vóór het schrijven voegt de export de hoekpunten samen die in het bestand zouden samenvallen, en controleert deze.
- Een verticale ijlgang bij het frezen die het afgewerkte stuk kruist, wordt geblokkeerd. Oudere caches van de eindbewerking moeten opnieuw worden gegenereerd.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
