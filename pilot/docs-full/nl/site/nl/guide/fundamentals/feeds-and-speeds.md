+++
title = "Voedingen en snelheden"
description = "Snijsnelheid, spaanbelasting, ingrijping en spaanverdunning, en waar CamCraft ze opslaat en begrenst."
weight = 1
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Voedingen en snelheden zijn de twee getallen die bepalen of een bewerking snel, schoon en te overleven is: hoe snel het gereedschap draait en hoe snel het beweegt.

## De principes

**Surface speed** is hoe snel de snijkant bij de buitendiameter van het gereedschap door het materiaal beweegt. Ze hangt af van het werkstukmateriaal en het gereedschapsmateriaal, niet van de gereedschapsmaat. **Spaanbelasting** (voeding per tand, `fz`) is hoeveel materiaal elke spaangroef per omwenteling wegneemt. Bij te weinig wrijft de snijkant in plaats van te verspanen en treedt er slijtage op; te veel overbelast haar.

De twee formules die deze omzetten in machine-instellingen:

- spiltoerental: `n = Vc x 1000 / (pi x D)`, met `Vc` in m/min, `D` in mm en `n` in rpm (in inch-eenheden `n = Vc x 12 / (pi x D)` met `Vc` in voet per minuut en `D` in inches);
- voedingssnelheid: `vf = fz x z x n`, met `z` het aantal spaangroeven.

**Ingrijping.** Radiale ingrijping (`ae`, de zijdelingse aanzet) is hoeveel van de diameter zijdelings in het materiaal is; axiale ingrijping (`ap`, de snijdiepte) is hoe diep. Een grote axiale diepte met een lichte radiale ingrijping is de gebruikelijke manier om de volledige spaangroeflengte te benutten.

**Spaanverdunning.** Wanneer de radiale ingrijping kleiner is dan de helft van de diameter, verlaat elke spaangroef het materiaal voordat ze een spaan van volle dikte heeft genomen. De werkelijke spaan is dunner dan `fz`. Voor een gang met een haakse schouder is de verhouding `2 x sqrt(r - r^2)`, met `r = ae / D`. Om de bedoelde spaandikte bij een lichte zijdelingse aanzet te behouden, verhoogt u de geprogrammeerde voeding met het omgekeerde van die verhouding. De correctie heeft een grens: bij een zeer lichte zijdelingse aanzet loopt de factor extreem op, daarom wordt hij vastgehouden.

**Voedingen voor insteken en ramp.** Insteken belast het gereedschap axiaal, waar een vingerfrees het zwakst is en spanen niet kunnen ontsnappen, dus de voeding voor het insteken is veel lager dan de snijvoeding. Een intrede via een ramp of schroeflijn spreidt de afdaling over een langere baan.

**De bewerking beoordelen.** Een constant, gelijkmatig geluid is goed. Gieren of ratelen betekent dat de snelheid of de ingrijping niet klopt. Spanen moeten loskomen als schone, gelijkmatig gekleurde krullen. Blauwe of donkere spanen in staal, of gesmolten, vastgelaste spanen in aluminium, betekenen te veel warmte voor de voeding. Dit zijn aanwijzingen voor de eerste gangen, geen getallen.

**Bij een minder stijve machine** moeten eerst de ingrijping en de voeding omlaag, en pas daarna de snelheid. Een lichtere radiale ingrijping is meestal de eerste aanpassing.

## Wat CamCraft doet

Op het tabblad **Feeds** van een bewerking:

- **Spindle speed** wordt weergegeven en is bewerkbaar als rpm, of als snijsnelheid via de diameter van het gereedschap: m/min in een document in millimeters, oppervlaktevoet per minuut (SFM) in een document in inches. Het toerental wordt bij het gereedschap bewaard.
- **Feed** en **Plunge feed** zijn afzonderlijke getallen op de bewerking.
- **Climb milling** is een selectievakje (zie [Strategie voor de gereedschapsbaan](@/guide/fundamentals/toolpath-strategy.md)).
- De groep **Cutting data** bevat het werkstukmateriaal van het document, het snijkantmateriaal van het gereedschap (HSS of hardmetaal) en het aantal spaangroeven. Als alle drie zijn opgegeven, toont **Suggested** een starttoerental en startvoeding op basis van de bovenstaande formules. Er verandert niets totdat u op **Apply suggestion** klikt, en het toepassen is één stap die u ongedaan kunt maken.
- `camcraft-tools speeds` weigert een gereedschapsdiameter die nul, negatief, niet eindig of groter dan 1000 mm is, en een diameter die zo klein is dat het spiltoerental of de voeding een overflow geeft. Het drukt dan geen getal af. De weigering noemt het gereedschapsmateriaal en de diameter. De opdracht accepteert een diameter boven 0 en tot en met 1000 mm. **Suggest feeds and speeds** in de gereedschapsbibliotheek weigert ook een diameter die niet groter is dan nul.
- De getallen van het voorstel komen uit een kleine ingebouwde tabel met werkstukmateriaalgroepen, waaronder metalen, kunststoffen en houtachtige materialen voor bovenfreesmachines, met voorzichtige startwaarden. Ze zijn een uitgangspunt, geen limiet. Het voorstel blijft binnen de spillimiet van de machine van de opspanning. Als er geen machine is gemonteerd, blijft het binnen de limiet van het standaardmachinebestand, hetzelfde bestand waartegen de post de opspanning controleert, zodat het voorgestelde toerental door de post komt. De opmerkingen vermelden dat dan ("no machine is mounted on this setup: the post checks it against the default machine file"). De tabel geldt niet voor elk type gereedschap: als ze niets kan voorstellen, zegt ze dat met vermelding van de naam van het type.
- Correctie voor spaanverdunning wordt alleen toegepast waar de bewerking een optimale ingrijpingsbelasting opgeeft. Adaptive clearing doet dat.
- Draaigereedschappen kunnen een constante snijsnelheid en een voeding per omwenteling opgeven; de post schrijft dan constante snijsnelheid met een begrenzing op het maximumtoerental.

**Limieten die CamCraft afdwingt.** Het voorstel wordt begrensd tot het opgegeven spilbereik en het voedingsplafond van de gemonteerde machine, en elke begrenzing wordt in het voorstel genoemd. Onafhankelijk daarvan weigert de controlepoort voor het programma het posten van een bewerking waarvan het gereedschap boven of onder het opgegeven toerental van de machine draait, en van een bewerking waarvan het geschatte spilvermogen het opgegeven vermogen van de machine overschrijdt (alleen wanneer de machine, het materiaal, de spaangroeven en de ingrijping allemaal zijn opgegeven; CamCraft doet geen uitspraak op basis van een niet-opgegeven getal).

Een opspanning waarin het werkstuk draait, kan ook een **toerentalgrens van de werkstukopspanning** opgeven (de maximale waarde van de klauwplaat of spantang). Bij constante snijsnelheid wordt het toerentalplafond de laagste van die van de machine, het gereedschap en de werkstukopspanning. Bij een constant toerental wordt een bewerking boven die grens geweigerd met vermelding van haar naam, en niet afgetopt, omdat de bewerking met dat toerental is gepland. Dit geldt ook voor draaien met het stuk in de spil op een freesmachine, waarvoor de maximale waarde van de spantang vereist is. Bij gewoon frezen draait het werkstuk niet. Zie [Opspanningen](@/guide/set-up/setups.md) en [Werkstukopspanning](@/guide/set-up/workholding.md).

CamCraft meet geen geluid of spaankleur en modelleert de stijfheid van de machine niet. Bij de eerste gang merkt u of de getallen kloppen.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
