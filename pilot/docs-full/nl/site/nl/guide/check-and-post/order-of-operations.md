+++
title = "Volgorde van bewerkingen"
description = "Hoe u de volgorde van de bewerkingen van een opgave bepaalt, en hoe CamCraft u helpt de volgorde te controleren."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

De volgorde van een programma is een verspaningsbeslissing, en het is een van de belangrijkste vaardigheden in CAM. Dezelfde bewerkingen in een andere volgorde kunnen sneller snijden, beter vasthouden, een mooiere afwerking geven of een gereedschap breken. CamCraft post de bewerkingen in de volgorde waarin de browser ze toont, dus de volgorde die u kiest, is de volgorde die de machine uitvoert.

## Principes, en waarom

- **Eerst vlakken.** Vlakfrezen geeft één vlakke referentie-oppervlakte en een bekende Z. Elke diepte die volgt, wordt gemeten vanaf een oppervlakte die u hebt gesneden, niet vanaf een ruwe zaagsnede.
- **Grove verwerking vóór eindbewerking.** Afruwen verwijdert het meeste materiaal en laat een gelijkmatige toegave achter. De eindbewerkingsgang snijdt daarna met een lichte, constante belasting, waardoor de doorbuiging en de slijtage van het gereedschap gelijkmatig blijven en de oppervlakte consistent blijft.
- **Zware sneden zolang het stuk stijf is.** Verwijder het grootste deel van het materiaal zolang het ruwe materiaal nog een massief blok is. Dunne wanden, hoge ribben en kleine nokken komen als laatste, want zodra ze vrij staan, buigen ze door, trillen ze en kunnen ze onder de snede verschuiven.
- **Eerst groot gereedschap, daarna klein gereedschap voor wat is blijven staan.** Een grote frees ruimt snel, maar kan niet in krappe hoeken komen. Een kleinere ruimt daarna alleen op wat overblijft, zodat hij weinig tijd snijdt en minder slijtage heeft.
- **Gaten in stappen.** Eerst aanboren of centreren zodat de boor zuiver begint, dan boren, en daarna ruimen, de boring uitkotteren, tappen of draadfrezen. Of u vóór of na een pocket op dezelfde plek boort, hangt af van de spaanafvoer en van de doorbraak: eerst boren geeft de pocketfrees een startgat, achteraf boren betekent dat de boor op een vlakke bodem komt in plaats van op een onderbroken bodem.
- **Afschuiningen en ontbramen als laatste.** Breek een kant pas nadat de vlakken die hem vormen klaar zijn, anders laat de volgende gang een nieuwe braam achter of verwijdert hij de afschuining.
- **Gereedschapswissels tegenover groeperen per kenmerk.** Alle bewerkingen voor één gereedschap samen uitvoeren bespaart gereedschapswissels. Alle bewerkingen voor één kenmerk samen uitvoeren kan herpositioneren besparen en houdt het afruwen en de eindbewerking van een kenmerk dicht bij elkaar in de tijd. Geen van beide wint altijd: kies bij voorkeur voor minder wissels, tenzij het stuk beweegt of afkoelt tussen de gangen die op elkaar moeten passen.
- **Groeperen per opspanning.** Doe in de eerste opspanning alles wat de tweede nodig heeft om het stuk vast te houden en te positioneren: een schone referentie-oppervlakte, een haakse kant, een positioneerboring. Zie [Opspanningen](@/guide/set-up/setups.md).
- **Draaien.** Vlakdraaien van het kopvlak, grove verwerking van de buitenzijde, eindbewerking van de buitenzijde, groef steken, schroefdraad snijden en dan afsteken. Doe de inwendige bewerkingen (boren en uitdraaien) voordat het stuk wordt verzwakt door diepe groeven of een lange uitsteeklengte.
- **Meerassig.** Groepeer de gangen met dezelfde hellingshoek of indexeerhoek, en orden de indexeerstanden zo dat de rotatieas zo weinig mogelijk beweegt.

Dit zijn gewoonten, geen wetten. Een dun, lang stuk kan beter halverwege het programma zijn eindbewerking krijgen om het stijf te houden, en een zacht materiaal heeft misschien helemaal geen aparte eindbewerking nodig. Kies op basis van het stuk dat voor u ligt.

## Hoe CamCraft de volgorde ondersteunt

### De volgorde wijzigen

Sleep een bewerking in de browser om haar te verplaatsen, of roep de MCP-tool `reorder_operation` aan om een bewerking vóór of na een andere bewerking van dezelfde opspanning te zetten. Beide voeren dezelfde opdracht uit die ongedaan kan worden gemaakt, dus één keer ongedaan maken draait de verplaatsing terug. Een bewerking naar een andere opspanning verplaatsen wordt geweigerd: de bewerking hoort bij één opspanning, maak haar dus in plaats daarvan daar aan.

De volgorde wordt met het project opgeslagen en is de enige programmavolgorde. Het posten leest die, net als de simulatie en het restmateriaal, dus wat u in de browser ziet, is wat wordt gepost en gesimuleerd. Zie [Posten](@/guide/check-and-post/posting.md).

### Latere bewerkingen zien eerdere

Zie voor de soorten bewerkingen zelf [Bewerkingen](@/guide/operations/_index.md).

CamCraft snijdt het ruwe materiaal stap voor stap in programmavolgorde, zodat een bewerking het materiaal ziet dat de eerdere hebben achtergelaten:

- **3D Pocket** heeft een optie **Rest roughing**: een afsluitende reeks niveaus die met de halve stapgrootte snijdt wat de niveaugangen hebben laten staan.
- De bereik- en houdercontroles van **Drill** lezen de oppervlakte die de eerdere bewerkingen van de opspanning achterlaten. Boren na een pocket wordt getoetst aan de bodem van de pocket, niet aan de oorspronkelijke bovenkant van het ruwe materiaal.
- Een nieuwe opspanning kan als ruw materiaal overnemen wat de opspanning ervóór achterlaat, zodat de verificatie, de restbewerking en de controles van de werkstukhouder van die opspanning het bewerkte stuk zien. Zie [Het ruwe materiaal meenemen naar de volgende opspanning](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Daarom kan het verplaatsen van een bewerking veranderen wat een andere doet. Genereer na het wijzigen van de volgorde de bewerkingen erna opnieuw en controleer het resultaat.

### Weigeringen die van de volgorde afhangen

CamCraft weigert liever dan een slecht programma te snijden (zie [Een weigering lezen](@/guide/reference/refusals.md)). Sommige weigeringen volgen uit de volgorde, omdat ze het gereedschap toetsen aan het materiaal dat er op dat moment staat:

- Een boor waarvan de spaangroef de bodem van het gat niet bereikt, wordt geweigerd met een melding zoals "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (de spaangroef van het gereedschap reikt tot een bepaalde diepte; daarvoorbij gaat de schacht met voeding in ongesneden materiaal, een botsing). Omdat de controle het ruwe materiaal van de eerdere bewerkingen leest, kan de weigering verdwijnen als u de boor verplaatst tot na een pocket die de oppervlakte heeft verlaagd, en kan ze terugkomen als u de boor tot vóór de pocket verplaatst.
- Een schacht of houder die in de vrije ruimte staat omdat een eerdere bewerking van de opspanning daar het materiaal heeft weggenomen, wordt niet afgekeurd. CamCraft toetst elke afkeuring van een schacht of houder opnieuw aan wat de eerdere bewerkingen hebben laten staan, zoals bij ijlgangen en insteken. Een afkeuring blijft staan bij een ijlgang, een beweging met gekanteld gereedschap en de eerste beweging van een cyclus, en overal waar het eerdere materiaal niet kan worden gelezen. Een houder boven materiaal dat er nog staat, wordt nog steeds geweigerd.
- Een tap wordt beoordeeld op de kern van zijn schroefdraad. Een tap waarvan de spoed te grof is om een kern over te laten, wordt geweigerd met een melding die de tap bij naam noemt ("tap leaves no thread core").

Ook de volgorde wordt beoordeeld. Een tap of draadfrees wordt getoetst aan het ruwe materiaal dat het programma ervóór achterlaat: een gat dat geen eerdere bewerking van de opspanning diep genoeg heeft geopend, wordt geweigerd met een melding die dat gat noemt ("the hole at (x, y) is not drilled yet"). Houd als volgorde aan: aanboren, dan de boor, dan schroefdraad frezen of tappen, en gebruik de simulatie ter bevestiging.

Een doorlopend gat kan onder het stuk in de open lucht uitkomen. Wanneer de boor door een lip in een tussenruimte is gegaan, zoals de ruimte tussen de twee lippen van een gaffel of de lucht onder een overstek, mag de tap of draadfrees tot in die ruimte doorlopen. De controle leest het materiaal dat de eerdere bewerkingen ter plaatse van het gat werkelijk hebben achtergelaten, niet alleen de bovenste oppervlakte. Ruw materiaal dat door geen enkele boor is geopend, wordt nog steeds geweigerd.

### De simulatie als controle

Doorloop vóór het posten **Simulate** stap voor stap in programmavolgorde, en gebruik **Deviate** om te zien waar materiaal is blijven staan of waar het programma in het stuk heeft gesneden. Een verkeerde volgorde is daar vaak het eerst te zien: een gereedschap dat een lege snede maakt, een eindbewerkingsgang die op een dikke schouder stuit, een boor die in ongesneden materiaal gaat.

## Een uitgewerkt voorbeeld

Een kleine dikke plaat, 80 x 50 x 20 mm, met een pocket, vier doorlopende gaten en een afgeschuinde buitenrand. Een eerste ontwerp, in de volgorde waarin de bewerkingen zijn gemaakt:

| # | Bewerking | Gereedschap |
|---|---|---|
| 1 | Afschuining op de buitenrand | 90 graden afschuinfrees |
| 2 | Pocket (eindbewerking, volle diepte) | 6 mm vingerfrees |
| 3 | Boor vier gaten | 8 mm boor |
| 4 | Bovenkant vlakfrezen | 50 mm vlakfrees |
| 5 | Pocket (grove verwerking) | 12 mm vingerfrees |

Na het herschikken met de browser (of `reorder_operation`):

| # | Bewerking | Gereedschap |
|---|---|---|
| 1 | Bovenkant vlakfrezen | 50 mm vlakfrees |
| 2 | Pocket (grove verwerking) | 12 mm vingerfrees |
| 3 | Pocket (eindbewerking) | 6 mm vingerfrees |
| 4 | Boor vier gaten | 8 mm boor |
| 5 | Afschuining op de buitenrand | 90 graden afschuinfrees |

Waarom de tweede volgorde beter is:

- Het vlakfrezen verschuift naar het begin, zodat elke latere diepte vanaf de gesneden bovenzijde wordt gemeten.
- De pocket wordt gesplitst in eerst de grove verwerking en dan de eindbewerking. De grote frees doet het bulkwerk en de kleine ruimt alleen op en doet de eindbewerking, in plaats van dat de kleine frees alles doet.
- De gaten volgen na de pocket, zodat de boor niet wordt onderbroken door een pocketwand uit de grove verwerking en het bereik ervan wordt gecontroleerd tegen de oppervlakte die er nu staat.
- De afschuining komt als laatste, nadat het bovenvlak en de pocketranden die ze breekt zijn afgewerkt, zodat geen latere gang er een braam op achterlaat.
- De grote gereedschappen draaien eerst, en de fijne eindbewerking komt als laatste.

Om van de eerste lijst naar de tweede te gaan, verplaatst u "Face top" (bovenzijde vlakfrezen) en de pocket voor de grove verwerking naar boven, daarna de pocket voor de eindbewerking en de boor, en "Chamfer outer edge" (afschuining van de buitenrand) naar het einde. Simuleer vervolgens en controleer het resultaat vóór het postprocessen.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
