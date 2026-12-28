+++
title = "Bewerkingen voor 3D-frezen"
description = "Eén sectie per soort 3D-frezen: waarvoor die dient, de belangrijkste instellingen en standaardwaarden, wat u ervoor selecteert en de weigeringen die u het waarschijnlijkst tegenkomt."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is het naslagwerk voor de soorten in de groep **Milling 3D** van het lint met [bewerkingen](@/guide/operations/_index.md): 3D-pocket, 3D-nabewerken en Afbramen. Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een inch-document), voedingen in mm/min (in/min). De onderstaande standaardwaarden zijn die waarmee een nieuw aangemaakte bewerking begint: voeding 1200, insteekvoeding 300, meelopend frezen aan, veiligheidsafstand 25 boven de bovenkant van het ruwe materiaal, bovenkant op de bovenkant van het model, onderkant op de onderkant van het model, snijdiepte 5 en zijdelingse aanzet 3. Een bewerking waarvan de soort is gewijzigd, behoudt de getallen die ze al had. Een nieuwe 3D-pocket die met een gereedschap wordt aangemaakt, stelt de schroeflijn voor het insteken in op 0.4 x de gereedschapsradius, afgerond op 0.01 mm en begrensd tot de gereedschapsradius. Zonder gereedschap is de beginradius van de schroeflijn 1.

De drie soorten werken vanuit het model zelf: het gebied waarin ze werken is de schaduw van het model van bovenaf gezien, en de niveaus, oppervlakten en randen komen van de facetten van het model. Afbramen kan de verzameling randen beperken met geselecteerde ketens, zoals hieronder beschreven. 3D-pocket en 3D-nabewerken gebruiken de instellingen voor de begrenzing (Boundary) op het tabblad Geometry (insluiting, offset, extra begrenzingen) om een kleiner gebied te bewerken; **3D Pocket** ondersteunt ook met **Do not touch** beschermde vlakken en randen (snijkanten, schacht en gereedschapshouder blijven daarbij vrij bij elke gang, instekende beweging, optillen bij schalen, restgang en verbinding in ijlgang, op de ingestelde **Clearance** plus **Stock to leave**; ze worden in het weergavevenster gemarkeerd zolang ze geselecteerd zijn). Afbramen heeft geen gebied om te begrenzen.

**Incompatibele wijziging van het bestandsformaat:** de bescherming Do not touch gebruikt versie 73 van het projectformaat. Builds die alleen versie 72 of ouder lezen, weigeren het nieuwere bestand in plaats van de bescherming te laten vallen. Oudere projecten worden met een lege bescherming geladen. Bewaar een oudere kopie wanneer u een oudere build nodig hebt.

In een op het stuk uitgelijnde opspanning voor frezen lezen **3D Pocket**, **3D Adaptive** en **3D Finish** het model, de hoogtes en de bedieningselementen voor het gebied in het assenstelsel van die opspanning. Geselecteerde bronvlakken en de bedieningselementen voor de begrenzing (Boundary) worden daar ondersteund. Dit maakt geen helling van het bewerkingsvlak en geen andere niet-geverifieerde soorten mogelijk; die worden nog steeds geweigerd met een melding die ze bij naam noemt. Zie [Opspanningen](@/guide/set-up/setups.md).

Elke soort controleert zijn gereedschap: 3D-pocket werkt met een vlakke vingerfrees, kogelfrees of bull-nose-frees, 3D-nabewerken met een kogelfrees (of, alleen in het patroon Waterline, een vlakke vingerfrees of bull-nose-frees), Afbramen met een afschuinfrees. Een verkeerd gereedschap wordt geweigerd met vermelding van de naam ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), en bij een document zonder geschikt gereedschap krijgt u de melding dat u er een aan de gereedschapsbibliotheek moet toevoegen.

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

<a id="3d-pocket"></a>

## 3D-pocket

<!-- catalog:examples:start -->
**Voorbeelden**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Weergave van voorbewerkingsgangen op opeenvolgende niveaus rond een 3D-model.](../../../operation-paths.svg#Pocket3D)

**Waarvoor:** een 3D-stuk niveau voor niveau voorbewerken, van Top Z omlaag tot Bottom Z. Op elk niveau ruimt het gereedschap rond het materiaal dat erboven uitsteekt, zodat de niveaus de vorm van het model volgen in plaats van één vlakke bodem. Kies dit in plaats van 2D Pocket wanneer het stuk een 3D-vorm is, en laat materiaal staan dat met 3D-nabewerken wordt weggenomen.

**Selecties:** niet nodig; het voorbewerken gebeurt rondom het hele model. De bewerkingen die er in het programma vóór staan, tellen mee: er wordt alleen gefreesd waar hun materiaal nog staat.

Een baan voor het voorbewerken van het hele model ruimt tot aan de omtrek van het ruwe materiaal, ook materiaal ver buiten het silhouet van het model. Bij een inkeping met een open zijde loopt het gereedschap voorbij de open rand, zodat er geen rug ter breedte van de gereedschapsradius achterblijft. Andere stukken blijven beschermd; een baan die in zo'n stuk snijdt, geeft een waarschuwing en kan niet worden gepost. Geselecteerde gebieden en door een begrenzing (Boundary) bepaalde gebieden houden hun opgegeven grenzen. **3D Adaptive** gebruikt dezelfde baan voor het voorbewerken met zijn adaptieve strategie.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Snijdiepte | 5 |
| Hoogtes | Sprong onder de veiligheidsafstand (Terugtrekken Z) | uit: elke verbinding stijgt tot Clearance Z (veiligheidsafstand) |
| Gangen | Zijdelingse verplaatsing | 3 |
| Gangen | Overmaat | 0 |
| Gangen | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gangen | Gang begint bij | Auto (Inside, Outside: gelezen door Waterline, Offset rings en de terugvalniveaus van Adaptive) |
| Gangen | Optimale belasting (% van D) | ongeveer 14.6 (gebruikt door Adaptive en Offset rings) |
| Gangen | Methode (alleen Adaptive) | Spiral, spiraal (Trochoidal, wervelfrezen) |
| Gangen | Verschoven schalen | uit |
| Gangen | Restmateriaal voorbewerken | uit |
| Gangen | Voedingsoptimalisatie | uit |
| Contour benaderen / Contour verlaten | Insteek | Helix (schroeflijn), radius volgens het gereedschap (1 zonder gereedschap); Plunge (insteken), Ramp en Arc zijn ook beschikbaar |
| Contour benaderen / Contour verlaten | Tussen gangen / Tussen niveaus | Beneden blijven / Vlak op veiligheidsafstand |

Adaptive plant elk niveau met een constante belasting; een niveau dat de planner ervan weigert, wordt met Offset rings gefreesd, en de baan vermeldt dat. Zo'n niveau begint zijn ringen waar **Pass starts at** dat aangeeft (Inside of Outside); bij Auto behoudt het de volgorde van Offset rings, en een opmerking bij de baan noemt de zijde. Bij Adaptive kiest **Method** Spiral (spiraal) of Trochoidal (wervelfrezen). Trochoidal ruimt elk niveau met lussen die binnen het gebied van dat niveau blijven. De lussen gaan het materiaal in via hun eigen boring langs een schroeflijn en verbinden via het terugtrekvlak, dus de instellingen Entry en de verbindingsinstellingen worden op een trochoïdaal niveau niet gelezen. Een niveau dat de lussen niet kunnen frezen, wordt met het Spiral-plan gefreesd, en de baan noemt de Z ervan. Verschoven schalen en het voorbewerken van restmateriaal behouden Offset rings. **Offset shells** laat de ringen tussen de niveaus de oppervlakte van het model volgen, zodat een steile wand als een waterlijn wordt gefreesd in plaats van als een trap. **Rest roughing** voegt een afsluitende reeks niveaus op de halve stap toe voor wat de niveaus laten staan. **Feed optimization** verlaagt bij een zwaardere ingrijping de voeding tot onder de geprogrammeerde voeding (nooit erboven).

**De grootste zijdelingse aanzet.** Een grotere zijdelingse aanzet dan wat de punt van het gereedschap vrijmaakt, laat ribbels achter tussen de rijen van Zigzag en Auto, of een zuil in het midden van de ringen van Waterline. De grens hangt dus af van de punt, en ringen nemen de helft van de zijdelingse aanzet van rijen:

| Gereedschap | Zigzag en Auto | Waterline |
|---|---|---|
| Vingerfrees met vlakke kop | de diameter | de helft van de diameter |
| Torusfrees | het vlakke deel (de diameter min tweemaal de afrondingsstraal) of 0.6 van de diameter, de grootste van beide | de helft daarvan |
| Kogelfrees | 0.6 van de diameter | 0.3 van de diameter |
| Frees met wisselplaten met een instelhoek kleiner dan 90 graden | het vlakke deel aan de punt: 48.4 mm voor de vlakfrees van 45 graden, hoewel de opgegeven diameter 60 mm is | de helft van het vlakke deel aan de punt: 24.2 mm |

Een kogelfrees, of een torusfrees met een grote afrondingsstraal, laat bij zijn grens ribbels achter van hoogstens een tiende van zijn diameter.

Een grotere zijdelingse aanzet wordt geweigerd met een melding die deze bij naam noemt ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (de zijdelingse aanzet laat stroken achter die het gereedschap niet kan bereiken)). Rotary Offset en Multi-Axis Rough hebben dezelfde grenzen.

Wanneer **3D Adaptive** terugvalt op Offset rings, geeft het de waarschuwing **Adaptive fell back to Offset rings**, die één telt voor elk terugvalniveau (en gebied). De status op de pagina van de bewerking somt onder de waarschuwing elke terugvalopmerking op: de opmerkingen noemen elk gebied en waarom de adaptieve planner het niet kon frezen. Een verschoven schaal behoudt bijvoorbeeld Offset rings, omdat de opgetilde terugbewegingen van het adaptieve plan op een vlak worden aangetoond. De terugvalwaarschuwing is informatief: **het posten wordt niet tegengehouden**, omdat de ringen nog steeds worden geverifieerd. Een waarschuwing voor een botsing of voor ongewenst insnijden in het stuk blokkeert het posten nog wel. Om het plan te wijzigen, inspecteert u het genoemde gebied, past u de strategie of de parameters ervan aan en genereert u opnieuw.

**Verbindingen naast overgebleven materiaal.** Waar een eerdere bewerking materiaal op een wand heeft laten staan (bijvoorbeeld over te laten materiaal, of een gereedschap dat te breed is voor een hoek), gaat een verbinding die naast die wand omlaag gaat, er niet in ijlgang doorheen. Ze gaat in ijlgang omlaag tot net boven het overgebleven materiaal en gaat verder met de insteekvoeding, op dezelfde lijn. Bij een kogelfrees of bull-nose-frees telt ook de hoek van het gereedschap mee: een ijlgangbeweging waarvan de afgeronde hoek door het overgebleven materiaal naast de wand zou gaan, wordt op dezelfde manier met voeding uitgevoerd. De opmerkingen bij de baan vermelden dit, en Verify weigert een ijlgangbeweging door zulk materiaal die nog in een programma staat, met vermelding van de naam.

**Veelvoorkomende weigeringen:** "nothing to cut: the model fills the pocket at every level" (niets te frezen: het model vult de pocket op elk niveau); "nothing left to cut - the operations ahead in the program already machined this area" (niets meer te frezen: de eerdere bewerkingen in het programma hebben dit gebied al bewerkt); "helix radius must be positive and at most the tool radius" (de radius van de schroeflijn moet positief zijn en hoogstens gelijk aan de gereedschapsradius); "optimal load must be in (0, 50] % of the tool diameter" (de optimale belasting moet binnen het toegestane percentage van de gereedschapsdiameter liggen); "retract plane sits inside the material" (het terugtrekvlak ligt binnen het materiaal).

Wanneer er ruimte overblijft maar de frees er niet in past, noemt de weigering de gereedschapsdiameter en het over te laten materiaal. Gebruik een kleiner gereedschap, of verklein de toegave alleen als de opdracht dat toestaat. Dit verschilt van een model dat elk niveau vult, waar er niets te ruimen is.

Voordat CamCraft een rechtopstaande 3D-pocket genereert, controleert het of een bredere schacht of gereedschapshouder materiaal zou raken op **Bottom of Part Z**. Ook aanraking wordt geweigerd. De melding noemt het gereedschap en de band van de schacht of gereedschapshouder ervan: verhoog Bottom of Part Z of gebruik een gereedschap met een groter bereik. Deze voorzichtige dieptecontrole houdt geen rekening met zijdelingse ruimte of met eerder verwijderd materiaal, zodat een diepe opdracht kan worden geweigerd, zelfs waar er opzij ruimte lijkt te zijn.

3D-pocket gebruikt een startpunt en een uitgangspunt. Elk niveau daalt op zijn eerste ring af op het punt dat het dichtst bij het startpunt ligt. Zigzagrijen beginnen aan hun dichtstbijzijnde uiteinde. De bewerking eindigt op haar laatste ring op het punt dat het dichtst bij het uitgangspunt ligt. Een onmogelijke selectie wordt geweigerd met vermelding van de naam. Adaptive en het voorbewerken van restmateriaal weigeren de selecties met vermelding van de naam.

Een rond niveau bij Adaptive neemt de korte spiraal. Afrondingsruis van de offset in de omtrek geeft niet langer een plan dat drie keer te lang is.

Een restbewerking (3D-pocket, Multi-Axis Rough (meerassig voorbewerken), 2D Pocket voor restmateriaal of 2D Adaptive) simuleert in haar achtergrondtaak de bewerkingen die ervoor staan. De GUI- en MCP-aanroepen blijven reageren terwijl de bewerking wordt voorbereid.

Wanneer een gang binnen een niveau opnieuw begint na een sprong over Retract Z of Clearance Z (veiligheidsafstand), bijvoorbeeld aan de andere kant van een eiland, controleert CamCraft of een eerdere rechte snijbeweging op of onder die diepte al over het herstartpunt is gegaan, om aan te tonen dat de volledige schijf van het gereedschap vrij is (bogen tonen niet aan dat de volledige schijf vrij is). Als niet is aangetoond dat de volledige schijf vrij is en **Entry** niet **Plunge** is, probeert CamCraft de volgende dalingen in deze volgorde, zonder een eerdere beweging te kruisen of in vol materiaal in te steken: de eigen **Entry** van de bewerking (**Helix** (schroeflijn), **Ramp** of **Arc**) vanaf het snijvlak erboven; een zigzag-ramp langs de gang (opmerking `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); of recht insteken (opmerking `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Wanneer **Entry** **Plunge** is met een gereedschap dat over het centrum snijdt, of wanneer is aangetoond dat de volledige schijf vrij is, wordt bij de herstart ingestoken zonder opmerking.

Als bij het gereedschap **Centre cutting** is uitgeschakeld, controleert een herstart van een gang binnen een niveau ook of eerdere snijbewegingen op of onder die diepte de kern van het gereedschap hebben vrijgemaakt (binnen de helft van de gereedschapsradius, of een kwart van de gereedschapsdiameter, van de as van de herstart). Als de kern nog in vol materiaal staat, probeert CamCraft een **Helix** of een zigzaghelling langs de eerste gang, en als geen van beide past, weigert het de bewerking en noemt het die bij naam (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Als eerdere gangen de kern hebben vrijgemaakt, probeert CamCraft nog steeds eerst een zuivere **Helix** of **Ramp**; als geen van beide past, weigert het de bewerking niet en steekt het in boven de vrijgemaakte kern, met de melding `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Geselecteerde vlakken begrenzen het ruimen.** Een 3D Pocket met een selectie van vlakken ruimt alleen het grondvlak van de geselecteerde vlakken, bepaald zoals 3D-nabewerken ze vindt en bijgesneden tot het bewerkingsgebied. Een selectie die het ruimen niet kan begrenzen, wordt geweigerd met een melding die het probleem benoemt, en wordt niet als het hele model gelezen: geen vlak, een wand die langs de gereedschapsas precies op zijn kant wordt gezien, selecties op meerdere modellen, of een grondvlak buiten het bewerkingsgebied. Een 3D Pocket zonder selecties, of op de hele entiteit, ruimt het hele model. Een pocket die open is naar de rand van het werkstuk, wordt tot voorbij de open rand gefreesd, zoals in 2D Pocket; een inkeping die smaller is dan het gereedschap, wordt geweigerd met een melding die deze benoemt.

**Een gereedschap dat niet over het midden snijdt (een vlakfrees).** CamCraft gaat elk niveau binnen in deze volgorde: vanuit de vrije ruimte, vrij van het werkstuk, en dan zijdelings met voeding naar binnen; anders via een helling; nooit door in metaal in te steken. Een 3D Pocket van het hele model gaat bij elk dergelijk gereedschap elk niveau binnen door in de vrije ruimte buiten het ruwe materiaal in te steken, bij Adaptive-plannen, en bij Offset-ringen en Waterline die **Outside** zijn gestart. **Stock to leave** maakt die vrije band breder, zodat een niveau nog steeds vanuit de vrije ruimte wordt binnengegaan wanneer er materiaal blijft staan. Binnen een niveau gaat een herstart van een gang na het optillen eerst omlaag bij het dichtstbijzijnde uiteinde, binnen één gereedschapsdiameter, van een eerdere rechte gang, waar de schijf al is vrijgemaakt, en voert van daaruit met voeding in; waar zo'n uiteinde niet is aangetoond, blijft de bovenstaande regel voor de ingang gelden. Een verbindings- of herstartbeweging kruist nooit een voedingsbeweging die al op de diepte van het niveau is gemaakt. Het gereedschap mag ook insteken waar het voorafgaande programma (of het eigen restdeel van de bewerking, in de grove gang ervan) alles onder de schijf heeft vrijgemaakt, zodat een vlakfrees die na een voorbewerking de nabewerking uitvoert, recht omlaag duikt waar de voorbewerking het materiaal heeft weggenomen, in plaats van van bovenaf via een helling in te gaan.

Bij Offset-ringen en Waterline-niveaus die **Outside** zijn gestart, wordt een ring die door de vrije ruimte naast het ruwe materiaal wordt bereikt, vanaf de zijkant binnengegaan: het gereedschap gaat omlaag in de vrije ruimte naast het materiaal en loopt recht aan vanaf de dichtstbijzijnde rand van het materiaal, in plaats van via een helling of een schroeflijn. De aanloop wordt alleen gebruikt waar is aangetoond dat deze vrij is ten opzichte van de hele omtrek van het materiaal en de eigen gang van het niveau niet kruist; anders behoudt de ring de bovenstaande ingang. De ringen van deze niveaus worden gepost als gefitte bogen, niet als vele korte lijnen.

Met **Entry positions (pre-drilled)** ingeschakeld wordt op elk niveau van de gewone niveaureeks recht omlaag ingestoken in een aangetoond gat van een eerdere boorbewerking (Drill) in dezelfde opspanning; zie [Voorgeboorde ingang](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D pocket: waterline-niveaus voor de voorbewerking ruimen materiaal boven een gewelfde koepelvormige oppervlakte](../../../images/guide/op-3d-pocket-roughing.png)

## 3D-nabewerken

<!-- catalog:examples:start -->
**Voorbeelden**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Weergave van parallelle nabewerkingsgangen die een gekromde oppervlakte volgen.](../../../operation-paths.svg#Finish3D)

**Voor:** het nabewerken van 3D-oppervlakten met een kogelfrees, tot een opgegeven tolerantie. Eén soort bewerking bevat elk patroon voor het nabewerken; kies het patroon op basis van het terrein. Gebruik deze nadat een 3D Pocket het werkstuk heeft voorbewerkt.

**Selecties:** geen nodig; de baan bedekt het hele model. Met begrenzingsinstellingen wordt de baan over het hele model tot het gebied bijgeknipt, en verlaat en hervat deze het via het vlak op veiligheidsafstand.

**Do not touch** op **Geometry > Boundary > Boundaries** beschermt ook modelvlakken of randketens bij 3D-nabewerken. Kies **Pick protected**, selecteer de items, kies **Done**, stel **Clearance** in en kies dan **Apply**. CamCraft beperkt het gebied van de nabewerking zodat de volledige gereedschapssamenstelling (snijkanten, schacht en gereedschapshouder) vrij blijft vanaf de snijdiepten tot aan het vlak op veiligheidsafstand. De veiligheidsafstand wordt opgeteld bij een positieve **Stock to leave**. De eindcontrole omvat gangen, ingangen, optilbewegingen en verbindingen in ijlgang; een onveilige baan wordt geweigerd en kan niet worden gepost. Beschermde items blijven gemarkeerd zolang de bewerking is geselecteerd.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Top Z / Bottom Z | bovenkant model / onderkant model: het vlak van de eerste ring en dat van het laatste niveau |
| Hoogtes | Sprong onder de veiligheidsafstand (Terugtrekken Z) | uit |
| Gangen | Patroon | Parallel |
| Gangen | Restribbelhoogte | 0.05 |
| Gangen | Koordetolerantie | Auto: een kwart van de restribbelhoogte |
| Gangen | Zijdelingse verplaatsing | Auto: uit restribbelhoogte en gereedschap volgens de restribbelwet |
| Gangen | Minimale stap | Auto |
| Gangen | Helling tussen lijnen / Hellende ringingangen | uit / uit |
| Gangen | Hellingshoek (bij hellend ingaan) | 45° |
| Gangen | Zijdelingse aanzet op steile delen (alleen Steep and shallow) | Auto |
| Gangen | Referentiekogel (alleen Pencil) | Geen: elke holle hoek |
| Voedingen | Eerst begrenzingsgang (alleen Parallel) | uit |
| Voedingen | Begrenzingsvoeding (met de begrenzingsgang) | Auto: de voeding van de bewerking |

**Boundary pass first** freest vóór de lijnen van het Parallel-raster één gang langs de rand ervan, met de **Boundary feed**. Elke lijn begint dan in materiaal dat in die gang al is gefreesd, zodat deze alleen de zijdelingse aanzet wegneemt. De gang volgt de rechthoek rond de rasterlijnen. Er gelden deze beperkingen:

- De gang werkt alleen met het patroon Parallel. Elk ander patroon wordt geweigerd zolang het vakje is aangevinkt.
- Er is een kogelgereedschap nodig. Een vlakke vingerfrees of een bull-nose wordt geweigerd zolang het vakje is aangevinkt.
- De rechthoek moet de rand zijn van het gebied dat met de lijnen wordt gefreesd. Een rond of L-vormig gebied, of een richting die ten opzichte van de zijden van het gebied is gedraaid, wordt geweigerd: de gang zou een deel van de rand onbewerkt laten. De melding noemt het punt dat de gang niet bereikt.
- Start- en eindpunten worden geweigerd zolang het vakje is aangevinkt.
- Begrenzingsinstellingen, geselecteerde vlakken en **Do not touch**-items knippen de gang bij, net als elke andere beweging. De gang volgt niet de rand die ze vormen. Als ze in het raster snijden, wordt de bewerking geweigerd zolang het vakje is aangevinkt: versoepel ze, of vink het vakje uit.

Vink het vakje uit om de bewerking zonder de gang te genereren.

**Chord tolerance** begrenst de fout wanneer gefitte lijnen en bogen het model volgen. Deze staat los van **Cusp height**, die de afstand tussen de gangen bepaalt. De rij is verborgen voor Pencil, Corner en Geodesic, die deze instelling niet gebruiken.

Bij patronen die na de gangen over de vlakke delen wandringen toevoegen, staat **Passes > Steep flanks** standaard op **Waterlines**. Selecteer **Leave uncut** (`waterlines: false`) om de ringen op flanken steiler dan 45° over te slaan. De bewerking waarschuwt dat de steile flanken onbewerkt blijven. Controleer het resterende materiaal vóór de volgende bewerking. Het genereren weigert de bewerking als er geen gang op vlakke delen is. Waterline, Blend en Morph vereisen de ringen.

**Fill openings** staat standaard op **Off**: de baan volgt het model, inclusief gaten. Geef een breedte op, en gesloten gaten en pockets waar een schijf met die breedte niet in kan, worden aan hun rand met een deksel afgedekt, zodat de gangen eroverheen gaan en hun wanden onbewerkt blijven. Het deksel volgt de omringende oppervlakte over de opening, zodat de gangen er vloeiend overheen lopen. Waar de rand voor die passing te hoog of te breed is of te weinig punten heeft, houdt de opening een vlak deksel, en de melding bij de baan zegt bij hoeveel openingen dat zo is. De controle op insnijden in het model gebruikt nog steeds het echte model. Geodesic, Pencil en Corner kunnen geen openingen vullen en worden geweigerd met een melding die ze benoemt; wis **Fill openings** of kies een ander patroon.

Met **Ramp ring entries** ingeschakeld leidt een ringhelling die niet kan worden gemaakt tot weigering van de bewerking; de helling wordt niet vervangen door recht insteken, omdat niets aantoont dat het insteken vrij blijft van het resterende materiaal. De weigering noemt de hoogte van de geweigerde helling ("ramp entry at z ... refused"). Gebruik een aanloop die aantoonbaar vrij is of een andere strategie voor het nabewerken.

**Gap link** (`gap_link`) bepaalt hoe 3D-nabewerken een opening tussen banen over de oppervlakte oversteekt. **Jump**, de standaardwaarde, behoudt de sprong met terugtrekken. **Straight** probeert een verbinding met voeding op de hoogten van de gereedschapspunt van de banen en controleert de meebewegende kogel tegen het model. Waar die lijn in het model zou snijden, behoudt CamCraft de Jump-verbinding. Straight garandeert dus niet dat de voeding over elke opening ononderbroken is. Deze keuze geldt voor de rasterbanen; geodetische ringen behouden hun sprongen. Oudere projecten behouden Jump.

Met **Hop below clearance (Retract Z)** ingeschakeld loopt een verbinding tussen twee ringen op hetzelfde niveau op de hoogte voor het terugtrekken. CamCraft controleert die verbinding met de meebewegende kogel tegen het model. Als de verbinding het model zou raken, loopt deze in plaats daarvan op de hoogte van de veiligheidsafstand. Alleen de hoogte van die verbinding verandert. Een verbinding die vrij blijft van het model, behoudt de hoogte voor het terugtrekken. De daling naar de volgende ring wordt gecontroleerd vanaf de hoogte die de verbinding gebruikt.

Met een kogelfrees is er geen snijdiepte per niveau (stepdown): de niveaus dalen met 2 x sqrt(gereedschapsradius x Cusp height), zodat de restribbel onder de kogel ongeveer de Cusp height is (iets meer bij een grove Cusp height).

**Vlakke vingerfrees of torusfrees (alleen Waterline).** Kies het patroon Waterline en geef een **Stepdown** op. Elk niveau van Top tot Bottom wordt als volledige lussen rond het werkstuk gefreesd met rechte bewegingen, gepland met de eigen vorm van de frees, zodat op vlakke delen tussen de niveaus trapsporen achterblijven. Het gereedschap gaat in ijlgang niet lager dan 1 mm boven de bovenkant van het model en het materiaal, en beweegt vanaf daar met voeding omlaag en omhoog. De niveaus worden op het geïmporteerde raster gepland en ertegen gecontroleerd, net als die van de kogelfrees: een standaard STEP-raster kan tot 0.005 mm binnen de werkelijke oppervlakte liggen, zodat een baan die vrij blijft van het raster tot zo ver in het CAD-model kan komen. Verify controleert deze gangen met de echte frees op insnijdingen in het model en meet het materiaal dat ze achterlaten. Trapsporen tussen de niveaus verschijnen als een scallop-melding en houden het posten niet tegen, dus een schone Waterline wordt gepost. Materiaal in een hoek die krapper is dan de frees, wordt gemeld ("... mm left near move <n> where the flat or bull-nose cannot form the model") en houdt het posten tegen: gebruik een gereedschap waarvan de radius in de hoek past. Elk ander patroon weigert deze gereedschappen en noemt ze daarbij bij naam. Ook Fill openings, hellende insteken, rechte verbindingen over openingen, een opgegeven koordetolerantie, gebiedsinstellingen, geselecteerde vlakken, 'Do not touch'-items en gekozen start- of uitgangspunten worden voor deze gereedschappen geweigerd, met vermelding van de naam.

![Parallelle 3D-nabewerkingsgangen van CamCraft die vloeiend over een bolvormige koepel lopen met een kogelfrees](../../../images/guide/op-3d-finish-parallel.png)

De patronen, in de volgorde van de lijst Pattern:

- **Waterline:** horizontale ringen, alleen op de wanden.
- **Parallel**, **Parallel - multi**, **Scallop:** eerst lijnen over de vlakke delen (langs één as, beide assen of de diagonalen), daarna nemen de ringen de wanden. **Ramp** is Parallel met de hellende insteken altijd ingeschakeld.
- **Radial**, **Spiral**, **Morphed spiral:** koorden door het midden, één kromme die naar binnen spiraalt, of die kromme met tussenafstanden volgens de helling eronder.
- **Contour**, **Project:** concentrische lussen van de omtrek van het model, of de omtrek geprojecteerd op de oppervlakte.
- **Steep and shallow:** de ringen blijven weg van de vlakke delen, en de wanden krijgen hun eigen zijdelingse aanzet (Steep stepover).
- **Blend:** de lijnen behouden het vlakke terrein en de ringen elk traject op terrein steiler dan 30 graden, zodat de band tot 45 graden door beide wordt gefreesd en de trapvorm van de grens wordt weggeschaafd.
- **Flat:** alleen de bodems.
- **Pencil**, **Corner:** langs elke holle hoek, om op te ruimen wat een dikkere referentiekogel (Pencil) of de eigen kogel van de bewerking (Corner) daar achterlaat.
- **Geodesic:** ringen die vanaf de open rand van het model steeds verder over de oppervlakte opschuiven. Een gesloten body heeft geen open rand en wordt geweigerd.
- **Morph:** de waterline-ringen plus een hulpbaan halverwege elk paar niveaus.
- **Flow:** lijnen langs de eigen vezelrichting van de oppervlakte; op delen zonder vezelrichting worden ze het rechte raster.

**Veelvoorkomende weigeringen:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (het nabewerken vereist een kogelfrees, maar het genoemde gereedschap is iets anders); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (het gereedschap is een vlakke vingerfrees, het patroon Parallel werkt met een kogelfrees: kies het patroon Waterline en geef de snijdiepte op, of gebruik een kogelfrees); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (met de vlakke vingerfrees daalt Waterline met een opgegeven maat: stel de snijdiepte in); "3D finish tolerance ... mm reaches the scallop ceiling" (de tolerantie van de nabewerking bereikt de maximale restribbel); "no surface reaches within one ball radius of the requested depths" (geen oppervlakte komt binnen één kogelradius van de gevraagde diepten); "... needs ... levels (cap ...): refine the spacing or the tolerance" (er zijn meer niveaus nodig dan het maximum: pas de tussenafstand of de tolerantie aan); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (het raster heeft te veel lijnen nodig: vergroot de zijdelingse aanzet of de tolerantie); "geodesic needs an open boundary to march from - this model is a closed shell" (Geodesic heeft een open begrenzing nodig om vanaf te vertrekken, dit model is een gesloten schaal); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (de nabewerking van vlakke gebieden vond binnen de geprogrammeerde diepten geen bodem die vlakker is dan één tolerantie); "pencil reference diameter ... does not exceed the op's ball" (de referentiediameter van Pencil is niet groter dan de kogel van de bewerking).

3D Finish gebruikt een startpunt en een uitgangspunt. Deze bepalen de hoek van het Parallel-raster waar het frezen begint en waar de laatste gang eindigt. Een keuze die het raster niet kan aanhouden, wordt geweigerd, en de melding noemt die keuze. Een nabewerkingsgang die op een wand eindigt, kan terugtrekken: de controle leest dat terugtrekken niet meer als een ijlgang in het werkstuk.

<a id="deburr"></a>

## Afbramen

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Weergave van een gereedschapsbaan die de vrijliggende randen van een 3D-model volgt.](../../../operation-paths.svg#Deburr)

**Voor:** het breken van vrijliggende randen van het model met een afschuinfrees: de rand van een open model, of een bolle knik waar twee vlakken samenkomen. De kegel ligt op de kantbreking. Kies dit in plaats van 2D Chamfer voor een lichte kantbreking op de eigen randen van het model op elke hoogte; kies 2D Chamfer voor een afschuining met een opgegeven breedte en hoek op geselecteerde randen.

**Selecties:** randketens selecteren alleen de vrijliggende randen van die ketens. Met een volledig model, of met selecties zonder randketen, vindt Afbramen de randen automatisch. Geselecteerde vlakken wijzen het model aan; ze beperken de baan niet tot dat vlak. Instellingen voor de begrenzing worden geweigerd: er is geen gebied om te begrenzen. De maatvoering en het aantal gangen staan op Geometry; er is geen apart tabblad Passes of Lead in / Lead out.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Kantbreekmodus | Constant width (of Constant depth) |
| Geometrie | Breedte van de kantbreuk | 0.5; getoond in de modus Constant width |
| Geometrie | Kantbreekdiepte | 0.25; getoond in de modus Constant depth |
| Geometrie | Kantbreekprofiel | Chamfer (afschuining; Round wordt geweigerd bij de huidige afschuinfrees) |
| Geometrie | Aantal gangen | 1 (1 t/m 100) |
| Geometrie | Minimale kanthoek | 40 graden voor een nieuwe bewerking |
| Geometrie | Ronde gaten overslaan | uit; optioneel een minimale en maximale gatdiameter |
| Geometrie | Onbereikbare kanten | Overslaan met opmerking (of weigeren) |
| Hoogtes | Window Top Z / Window Bottom Z | bovenkant model / onderkant model |
| Voedingen | Voeding / Voeding bij insteken | 1200 / 300 |

Op **Geometry** houdt **Constant width** de **koordebreedte** van de afschuining over de rand constant. **Constant depth** houdt de loodrechte diepte van de oorspronkelijke rand tot het afschuiningsvlak constant. Geen van beide is een directe Z-verschuiving van de gereedschapspunt: CamCraft bepaalt waar de kegel de twee aangrenzende vlakken raakt. Een open rand gebruikt een orthogonaal virtueel tweede vlak. Een vlak zonder geldig contact met de kegel wordt geweigerd; er wordt geen benaderde gang aan toegekend.

Een koorde van 0.5 mm op een rand van 90 graden heeft bijvoorbeeld een loodrechte kantbreekdiepte van 0.25 mm. Stel **Number of passes** in op 2 om die kantbreking in twee even grote maatstappen te benaderen, van ondiep tot de volle maat. Elke gang trekt terug tot op de veiligheidsafstand voordat het gereedschap weer insteekt. **Constant width** slaat wiggen over die scherper zijn dan 30 graden; **Constant depth** slaat wiggen over die vlakker zijn dan 150 graden. De meldingen bij de baan vermelden deze overgeslagen randen.

De vlakken **Window Top Z / Window Bottom Z** begrenzen de gereedschapspunt, niet de rand zelf. Een rand die buiten het venster loopt, wordt langs zijn eigen lijn afgekapt. Elke gang moet passen: "a pass leaves the tip window" (een gang verlaat het venster van de punt) betekent dat u het venster moet verbreden of minder gangen moet gebruiken. **Round** blijft niet beschikbaar met een afschuinfrees met scherpe kegel: "a Round break profile needs a ball-tipped cutter" (een kantbreekprofiel Round vereist een frees met kogelpunt); kies **Chamfer**.

**Niet-compatibele bestandswijziging:** projectformaat versie 76 slaat de nieuwe maatvoering van de kantbreking op. Bij het laden van een bewerking Afbramen van versie 75 of ouder wordt de oude breedte vermenigvuldigd met sqrt(2), waarbij de oude terugzetting op een rand van 90 graden wordt omgerekend naar koordebreedte, en wordt één Chamfer-gang met Constant width geselecteerd. Een oude breedte van 0.5 mm wordt bijvoorbeeld ongeveer 0.7071 mm. Oudere programmaversies kunnen het nieuwere projectformaat niet lezen; bewaar zo nodig een oudere kopie en genereer de bewerking Afbramen opnieuw om vóór het posten de werkelijke contacten met de vlakken te controleren.

Op Geometry voegt **Exclude the picked edges** geselecteerde randketens toe aan de lijst met uitsluitingen. Uitgesloten randen blijven scherp, ook wanneer ze daarnaast voor bewerking zijn geselecteerd. Als een uitgesloten keten ontbreekt, wordt dat geweigerd en noemt de melding die keten.

De minimale randhoek verwijdert flauwe bolle knikken uit de automatische verzameling randen. Het gatenfilter laat herkende randen van ronde gaten binnen het opgegeven diameterbereik ongemoeid. Deze twee filters verwijderen geen uitdrukkelijk geselecteerde rand. Elke overgeslagen groep geeft een melding bij de gereedschapsbaan. Oudere bestanden zonder minimale hoek behouden nul graden, zodat hun automatische verzameling randen ongewijzigd blijft. Een opgeslagen selectie van randketens bewerkt nu alleen die randen en moet één keer opnieuw worden gegenereerd.

**Unreachable edges** bepaalt wat er gebeurt met randen die steiler zijn dan de kegel kan bereiken. **Skip with note** laat ze onbewerkt en meldt het aantal overgeslagen randen. **Refuse** stopt het genereren, noemt het aantal en laat geen gereedschapsbaan achter. Randen buiten het hoogtevenster tellen niet mee. Lees de meldingen vóór het posten.

**Veelvoorkomende weigeringen:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Afbramen loopt met de kegel over de rand en vereist een afschuinfrees); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (de kantbreking reikt verder omhoog langs de schuine zijde van de kegel dan de lengte van de spaangroef van het gereedschap); "deburr found no exposed edge inside the programmed window" (Afbramen vond geen vrijliggende rand binnen het geprogrammeerde venster); "deburr clearance plane below the window top - the plunge would start inside the cut" (het vlak van de veiligheidsafstand voor Afbramen ligt onder de bovenkant van het venster, waardoor het insteken al in het materiaal zou beginnen).

Afbramen gebruikt een startpunt en een uitgangspunt. De keten die het dichtst bij het startpunt ligt, wordt eerst gefreesd, vanaf het dichtstbijzijnde uiteinde. De keten die het dichtst bij het uitgangspunt ligt, wordt als laatste gefreesd. Een onmogelijke keuze wordt geweigerd, en de melding noemt die keuze. Dit geldt ook voor een startpunt en een uitgangspunt op één keten terwijl er nog andere ketens overblijven.

## Op een model met verminderde nauwkeurigheid

Een STEP-model dat grover is geïmporteerd dan de importfunctie belooft, wordt gemarkeerd als model met verminderde nauwkeurigheid. 3D Pocket en 3D Finish worden er nog steeds tegen gecontroleerd, waarbij hun toleranties worden aangescherpt met de mate waarin het grover is: strenger, nooit ruimer. Wanneer het teveel een hele tolerantie opgebruikt (voor 3D Finish de eigen Cusp height), weigert de postprocessor de bewerking: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". De controles voor het afbramen lezen het teveel nog niet uit, dus wordt afbramen geweigerd op elk model met verminderde nauwkeurigheid: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
