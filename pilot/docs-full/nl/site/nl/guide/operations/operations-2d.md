+++
title = "2D-bewerkingen voor frezen"
description = "Eén paragraaf per type voor 2D-frezen en gaten: waarvoor het dient, de belangrijkste instellingen en standaardwaarden, wat het selecteert en de weigeringen die u het waarschijnlijkst tegenkomt."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is de naslag voor de typen in de groepen **Milling 2D** en **Drilling** van het lint [bewerkingen](@/guide/operations/_index.md) (zie [Tasten met de sonde](@/guide/operations/operations-probing.md) voor Probe). Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een document in inches), voedingen in mm/min (in/min). Een nieuw aangemaakte bewerking begint met de volgende standaardwaarden: voeding 1200, insteekvoeding 300, meelopend frezen aan, veiligheidsafstand 25 boven de bovenkant van het ruwe materiaal, bovenkant op de bovenkant van het model, onderkant op de onderkant van het model, snijdiepte 5, zijdelingse aanzet 3 en, waar een type dat heeft, een vlak voor het terugtrekken op 10 boven de bovenkant van het ruwe materiaal. Een bewerking waarvan het type is gewijzigd, behoudt de getallen die ze al had. Pocket, 2D Adaptive en 2D Offset stellen hun schroeflijn voor de ingang in op 0.4 x de gereedschapsradius wanneer ze met een gereedschap worden aangemaakt.

Elk type controleert zijn gereedschap. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular en Bore gebruiken een vlakke vingerfrees of torusfrees; een Slot met een **Floor radius** (een gleuf met ronde bodem) gebruikt een kogelvingerfrees; Trace en Engrave accepteren elke frees of een kegelvormig gereedschap; V-Carve accepteert alleen een afschuinfrees (V-bit); Slot Undercut accepteert alleen een T-gleuffrees, spiebaanfrees, zwaluwstaartfrees of lollipopfrees. Een verkeerd gereedschap wordt geweigerd met een melding die het bij naam noemt ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), en bij een document zonder geschikt gereedschap krijgt u de melding dat u er een aan de gereedschapsbibliotheek moet toevoegen.

Gebruik Ctrl+click om een selectie van kenmerken uit meerdere randen op te bouwen. CamCraft accepteert de eerste rand, ook wanneer die rand alleen geen gebied kan bepalen; **Generate** controleert de voltooide selectie. Een geactiveerde rij Boundary accepteert vlakken en randen, ongeacht de selectiemodus van de werkbalk. De open begrenzing ervan kan afzonderlijke ketens bevatten die het gebied ertussen behouden. Kruisende, rakende of dubbelzinnige ketens worden geweigerd; Contour volgt nog steeds één open begrenzingsketen. Begrenzingen van het type Include en Exclude moeten gesloten blijven. Een begrenzing van het type Include of Exclude kan ook een gesloten keten of een hele laag van een geplaatste DXF-schets zijn. Een open keten wordt daar geweigerd met een melding die hem bij naam noemt ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Een begrenzing beperkt de baan of wordt geweigerd. Bij een ruimende bewerking zoals 2D Pocket geldt voor een Include die volledig binnen het al bewerkte gebied ligt "adds no area, so it limits nothing": deze voegt geen gebied toe en beperkt dus niets, en wordt bij het genereren geweigerd met een melding die hem bij naam noemt. Om het frezen binnen die lus te houden, stelt u de lus in plaats daarvan in als **Boundary**. Een begrenzing die langs de gereedschapsas van de bewerking precies van opzij wordt gezien, begrenst daar geen gebied en wordt geweigerd wanneer u ze instelt. Een gereedschapsbaan die vóór deze regel is opgeslagen, wordt eenmaal als **Stale** weergegeven en wordt opnieuw gegenereerd.

Op **Geometry > Boundary > Tool** verplaatst **Inside boundary offset** de geselecteerde rand of vlaklus voordat het gereedschap binnen de begrenzing wordt gehouden: een positieve waarde vergroot het gebied naar buiten en een negatieve waarde verkleint het. **Outside boundary offset** verplaatst alleen de grens van een open begrenzing aan de kant van het ruwe materiaal; de geselecteerde rand blijft op zijn plaats. Zo trekt Outside boundary offset -2 mm de lege sneden 2 mm naar binnen zonder de rand aan de kant van het werkstuk te verplaatsen. Een gesloten gebied heeft geen buitenzijde, dus daar heeft die instelling geen effect. Kruisende of dubbelzinnige begrenzingen worden nog steeds geweigerd; corrigeer de selectie in plaats van een offset toe te voegen.

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

<a id="dxf-profiles"></a>

## DXF-profielen

Een DXF-profiel hoort bij het materiaal van een opspanning; het is geen volumemodel. Zie [Een DXF-profiel plaatsen](@/guide/set-up/setups.md#place-a-dxf-profile). Een 2D-bewerking kan het profiel als bron noemen. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive en 2D Offset genereren vanuit geselecteerde ketens of lagen.** Andere 2D-soorten, waaronder Face, weigeren met een melding die de soort noemt en laten geen gereedschapsbaan achter. 2D Contour, 2D Chamfer, Trace en Engrave genereren ook vanuit een heel profiel. Chamfer vereist gesloten getekende ketens: een open tekening geeft geen materiaalzijde. Om een open rand van het stuk van een afschuining te voorzien, selecteert u in plaats daarvan die rand op het model; een open modelrand ontleent zijn zijde aan de wand eronder. Contour, Trace en Engrave ondersteunen ook open ketens, met hun eigen beperkingen. Een heel profiel wordt geweigerd als bron van 2D Pocket, Adaptive en Offset. Selecteer in plaats daarvan de bedoelde gesloten ketens of een laag. Slot en Trochoidal slot (wervelfrezen) vereisen één geselecteerde gleufomtrek of hartlijn, niet het hele profiel. Eén bewerking freest één keten: maak voor elke gleuf van een laag een aparte bewerking. Een hartlijn kan recht of gebogen zijn (lijnen en tangente bogen, zie Slot hieronder). Een gesloten keten wordt altijd gelezen als gleufomtrek, nooit als hartlijn. Wire Contour, buiten de groep frezen, ondersteunt één geselecteerde gesloten keten, mits die de controles voor draad en materiaal doorstaat. Een profiel heeft geen boven- of onderkant van een model: gebruik hoogtereferenties op het materiaal of vaste hoogtereferenties. Gekantelde 3+2-bewerkingen op profielen worden geweigerd.

Voor [2D Chamfer](#2d-chamfer) geeft een getekende keten geen toestemming om een stuk dat behouden blijft af te schuinen met een afschuining. De overlappingscontrole over de hele selectie gebruikt de bemonsterde gebieden, met de hieronder beschreven marge voor curven en grid. Het is geen exacte snijpuntentest voor de oorspronkelijke curven. Identieke ketens en geneste ketens die een begrenzing delen, worden ook geweigerd. Deze controles gelden vóór het genereren bij elke punt-offset van het gereedschap en elke materiaalzijde, ook bij Auto. Gescheiden, strikt geneste, aan een rand rakende en in een punt rakende bemonsterde gebieden blijven toegestaan, mits ze voldoen aan de onderstaande controles voor zijde, gereedschap en offsetruimte. Analytisch geneste curven die dichter bij elkaar liggen dan hun bemonsteringsfout, kunnen elkaar kruisende bemonsterde begrenzingen hebben en worden geweigerd. Kleine gridafwijkingen kunnen van een echte aanraking ook een weigering wegens samenvallende begrenzingen maken; dit is geen garantie dat elke echte aanraking of geneste curve zal genereren.

## Bodemtoegave

Stel op **Heights** in **Face**, **2D Contour** of **2D Pocket** de optie **Bodemtoegave** in om het laatste freesniveau aan te passen. Een positieve waarde laat materiaal staan boven **Bottom Z** of **Cut Z**. Met een negatieve waarde wordt onder die hoogte gefreesd, waar de controles van stuk, materiaal en werkstukhouder dit toelaten. Nul houdt de gebruikelijke freesniveaus aan. **Stock to leave** stelt nog steeds de radiale toegave op de wand in. CamCraft weigert een laatste niveau op of boven de **Top Z** van de bewerking. Voor een toegave bij **Face** die niet nul is, zet u **Stage down to Cut Z** aan en stelt u **Top Z** en **Stepdown** in. **Top Z** geeft CamCraft een expliciete grens voor de laatste gang. Laat voor een **Face** in één vlak zonder **Top Z** de optie **Bodemtoegave** op nul staan.

Oudere projecten en bewerkingsrecepten zonder opgeslagen **Bodemtoegave** worden met nul geladen. Een bibliotheek met een toegave die niet nul is, gebruikt versie 2 van het bewerkingsrecept. Een oudere CamCraft weigert de hele bibliotheek zolang een recept daarin een toegave heeft die niet nul is. Een bibliotheek met alleen toegaven van nul gebruikt versie 1.

## Face

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Bovenaanzicht van parallelle vlakfreesgangen over de bovenkant van het materiaal.](../../../operation-paths.svg#Face)

**Voor:** het verwijderen van het uitgangsmateriaal boven het stuk, meestal de eerste bewerking. Een nieuwe Face-bewerking freest in stappen vanaf de bovenkant van het uitgangsmateriaal omlaag tot de bovenkant van het stuk. Het beginpunt en het uittredepunt zijn **Automatic**. In de geopende groep **Geometry** schrijven **Pick start** of **Pick exit** en een klik op het stuk of het uitgangsmateriaal het punt; de generator laat het vastklikken op een hoek van het vlak. **Type X Y** begint bij de automatische hoek. Kies deze bewerking in plaats van een pocket wanneer het te verwijderen gebied de hele bovenkant van het uitgangsmateriaal is, niet een gebied binnen het stuk.

**Selecties:** geen nodig. Standaard vlakfreest de bewerking de hele omtrek van het materiaal; selecties begrenzen dit tot een kleiner gebied.

Wanneer u een vlak selecteert, toont de hoogtelegenda in de viewport een rij **Picked face** onder **Cut**: de hoogte van het vlak en het materiaal erboven. De rij wijzigt geen hoogte. Als de selectie geen vlak oplevert, vermeldt de rij waarom en wat u in plaats daarvan moet selecteren. Een "open body" heeft bijvoorbeeld een gat in zijn raster: repareer het raster, of selecteer een vlak van een gesloten body. In een smalle weergave gebruikt de rij twee regels, of toont ze alleen de hoogte of de oorzaak.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Cut Z | bovenkant model + 0 (bovenkant materiaal + 0 wanneer er geen stuk is geladen) |
| Hoogtes | In stappen omlaag tot Cut Z, de hoogte van de laatste gang (Top Z, snijdiepte) | aan: Top Z leeg (vanaf de bovenkant van het materiaal), snijdiepte 0.5 mm |
| Hoogtes | Bodemtoegave | 0 |
| Gangen | Zijdelingse aanzet (Y-afstand) | 3 |
| Gangen | Gaten | Eroverheen heffen (of met een lege snede oversteken, over eilanden heffen; recht erdoorheen frezen) |
| Gangen | Gang begint bij | Auto, niet gebruikt: de rijen lopen van rand tot rand, dus er is geen volgorde van binnen naar buiten of van buiten naar binnen |

Zet op **Passes** de optie **Arc turns at row ends** aan om de bochten tussen de vlakfreesrijen af te ronden. Met **Arc radius = half the row spacing** is de bocht een halve cirkel waar die past. Schakel dat selectievakje uit om een kleinere **Arc radius** in te stellen. Waar er ruimte is, verbindt CamCraft twee kwartbogen met een rechte beweging buiten het vlakfreesgebied.

**Do not touch** staat op **Geometry > Boundary > Boundaries**. Kies **Pick protected**, selecteer modelvlakken of randketens, kies daarna **Done** en **Apply**. **Clearance** voegt ruimte toe rond de volledige gereedschapssamenstelling (snijkanten, schacht en houder). Vlakfreesrijen stoppen vóór beschermde items wanneer elk niveau veilige ruimte overhoudt; het materiaal daar blijft niet gevlakfreesd. Wanneer een beschermd item een of meer lagere vlakfreesniveaus blokkeert, zodat het vlakfrezen boven **Cut Z** zou stoppen, weigert CamCraft de bewerking met een melding die de items bij naam noemt (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), in plaats van eerder te stoppen met alleen een opmerking. Wanneer geen enkel niveau veilige ruimte voor vlakfrezen heeft, weigert CamCraft met `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Beschermde items blijven gemarkeerd zolang de bewerking is geselecteerd.

**De grootste zijdelingse aanzet.** Een Face-bewerking weigert een zijdelingse aanzet die breder is dan wat het gereedschap in één rij vrijmaakt: er zou een rib tussen twee rijen blijven staan. Een vingerfrees maakt zijn diameter vrij. Een torusfrees maakt zijn vlakke deel vrij, de diameter min tweemaal de afrondingsstraal: een torusfrees van 10 mm met een afrondingsstraal van 1 mm kan hoogstens 8 mm aan. Een vlakfrees met wisselplaten maakt zijn snijdiameter aan de punt (DC) min tweemaal de neusradius vrij, niet de grotere diameter bovenaan de gang: een frees van 45 graden met DC 50 en een neus van 0.8 mm kan hoogstens 48.4 mm aan. Een nieuwe Face-bewerking begint voor elk gereedschap op 3 mm, stel dus een kleinere zijdelingse aanzet in voor een vingerfrees van 2 mm. Een Face-bewerking die maar één rij nodig heeft, leest geen zijdelingse aanzet.

**Wat het vlakke deel niet bereikt.** Een torusfrees of een frees met een instelhoek laat boven Cut Z materiaal staan waar zijn vlakke deel niet komt: langs een wand, langs de randen van een vlak dat breder is dan het vlakke deel en in één rij wordt bewerkt, en naast een overbrugd gat. De bewerking wordt dan als onvolledig weergegeven, en de opmerking erbij geeft de maat: de breedte van een strook, de hoogte en de breedte van een hoekrib, of het oppervlak naast de gaten. Een vlakke vingerfrees laat zo'n rib niet achter.

**Veelvoorkomende weigeringen:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (de zijdelingse aanzet laat stroken achter die het gereedschap niet kan bereiken); "staged facing needs a positive stepdown" (vlakfrezen in stappen vereist een positieve snijdiepte); "Top Z (first cut level) is below Cut Z" (het niveau van de eerste gang ligt onder Cut Z); "clearance plane not above the first cut level" (het vlak op veiligheidsafstand ligt niet boven het niveau van de eerste gang); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (kan niet tot Cut Z vlakfrezen zonder de beschermde items te raken).

<a id="2d-contour"></a>

## 2D Contour

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Bovenaanzicht van één verschoven profiel dat rond een wand wordt gevolgd.](../../../operation-paths.svg#Contour)

**Voor:** één wand, binnen of buiten, die op een reeks niveaus wordt gevolgd: profielen, nokken en boringen. Kies deze bewerking in plaats van een pocket wanneer alleen de wand moet worden gefreesd.

**Selecties:** vlakken of gesloten randketens voor de wand; een open keten kan als open begrenzing worden toegevoegd.

**De Contour-pagina.** 2D Contour heeft een pagina met één kolom, geen tabbladen. Een statusbalk bovenaan geeft één statuswoord: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** of **Blocked**. Daaronder bevatten zes inklapbare groepen de instellingen: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** en **Accuracy and output**. Een ingeklapte groep toont een samenvatting van één regel van zijn waarden, en een groep met een probleem toont een waarschuwingsteken. Elke hoogterij (**Clearance**, **Retract**, **Top**, **Bottom**) toont eronder het resultaat als de Z in de nulpuntverschuiving van de opspanning; waar geen Z van de nulpuntverschuiving kan worden opgegeven (een gedraaid of omgeklapt coördinatenstelsel, of een coördinatenstelsel met het stuk in de spil), toont de rij de wereld-Z en vermeldt ze waarom. **Generate**, **Apply** en **Close** staan onderaan de pagina; **Rename**, **Clear toolpath**, **Discard edits** en **Delete operation** staan in het menu met meer opties.

**Finish in this operation** (groep Passes) voert een nabewerkingsreeks uit na de voorbewerkingsgang. Uit: de bewerking heeft geen gegevens voor de nabewerking. Aan: de reeks begint met een **Finish allowance** (`A`) van 0.25 mm (het radiale materiaal dat de nabewerkingsgangen verwijderen bovenop **Stock to leave** `S`), **Finishing passes** (`N`) 1 (1 tot 64) en **Spring passes** 0 (0 tot 4).

- **Radiale banden:** de voorbewerkingsband wordt gefreesd op `S + A`, elke nabewerkingsgang `i` (`1..=N`) wordt gefreesd op `S + A * ((N - i) / N)`, zodat de laatste nabewerkingsgang uitkomt op `S`, en elke veergang herhaalt die laatste baan langs de wand op `S`. De uiteindelijke **Stock to leave** (`S`) blijft achter op de wand en de bodem. Bijvoorbeeld: `S = 0` mm, `A = 0.30` mm, `N = 2` en `1` veergang geven de toegaven per band `0.30, 0.15, 0, 0` mm: de voorbewerkingsband laat `0.30` mm staan, nabewerkingsgang 1 laat `0.15` mm staan, nabewerkingsgang 2 verspaant tot `0` mm (`S`) en de veergang herhaalt die baan langs de wand op `0` mm. Met `S = 0.10` mm en dezelfde `A`, `N` en veergang is elke band `0.10` mm groter (`0.40, 0.25, 0.10, 0.10`) en blijft er `0.10` mm aan te laten materiaal over; de toegave voor de nabewerking `A` is het materiaal tussen de voorbewerkingsband en `S`, niet het materiaal dat uiteindelijk blijft staan.
- **Finish feed:** **Override finish feed** (groep Tool) kopieert bij het inschakelen de huidige **Feed** naar **Finish feed** en houdt die waarde daarna los van latere wijzigingen van de voeding **Feed**; als u de optie uitschakelt, nemen de nabewerkingsgangen en veergangen weer de voeding **Feed** over. De overschrijving blijft in de bewerking bewaard zolang de reeks voor de nabewerking uit staat.
- **Aanlopen en uitlopen, terugtrekken en weigeringen:** elke band gebruikt opnieuw de aanloop- en uitloopinstellingen van de bewerking, en tussen de radiale banden wordt teruggetrokken (terugtrekken) naar het veiligheidsafstandsvlak. De bestaande beperkingen voor freesradiuscorrectie (G41/G42) gelden, en als een latere band niet zuiver kan worden gefreesd, wordt de bewerking geweigerd met een melding die haar bij naam noemt.
- **Wanneer u een aparte bewerking gebruikt:** gebruik een aparte bewerking voor de voorbewerking en een voor de nabewerking wanneer de nabewerking een ander gereedschap of een andere insteekstrategie nodig heeft, en gebruik een aparte nabewerkingsgang met **2D Pocket** voor het uitruimen van het pocketgebied in plaats van een uitruimbaan te herhalen. Apply geeft de waarden door via dezelfde bewerkingsstap, die ongedaan kan worden gemaakt, als bij MCP, en een foute waarde wordt geweigerd met een melding die haar bij naam noemt.

Bij een geplaatst DXF-profiel heeft elke open schetsketen onder **Per-chain overrides** de keuze **Centerline**, **Left** of **Right**. Left en Right plaatsen het midden van het gereedschap op een afstand van één freesradius plus **Stock to leave** van de keten. De eerste primitieve in de importvolgorde die bij de keten hoort, bepaalt de richting ervan. Directe entiteiten komen vóór uitgevouwen INSERTs; de eigen items van een blok komen vóór geneste INSERTs. Spiegelen wordt vóór deze keuze toegepast. Primitieven met gemengde richtingen hebben niet één getekende richting, controleer daarom de gemelde eindpunten en het voorbeeld. Left en Right gebruiken die richting na **Reverse**; als u de meeloopinstelling van de bewerking wijzigt, verandert de snijrichting, niet de gekozen fysieke zijde. Centerline behoudt de bestaande baan over de keten. Een expliciete keuze Left/Right heeft voor die keten voorrang op de instelling Side van de bewerking. Gesloten schetsketens behouden hun keuzes Auto, Inside en Outside.

Als u de geometrie opnieuw selecteert of de bron wijzigt, worden overgenomen keuzes Left/Right verwijderd voor ketens die niet meer geselecteerd zijn; Undo herstelt de bron en de bijbehorende keuzes samen. Oude inactieve rijen Inside/Outside of Reverse hebben geen effect. Een expliciet opgegeven rij Left/Right moet een geselecteerde open keten noemen; anders wordt ze geweigerd met een melding die haar bij naam noemt, ook na het openen van een project. Als het geselecteerde profiel niet kan worden gelezen, behoudt CamCraft de keuzes ervan en meldt het de leesfout in plaats van ze stilzwijgend te wissen.

MCP gebruikt dezelfde instelling in `set_operation_geometry`: een selectie `sketch_chain` kan `"side":"left"` of `"side":"right"` bevatten, met optioneel `"reverse":true`. Laat `side` weg, of geef `null` op, voor een open hartlijn. Voor een open schetsketen geeft `list_features` de waarden `drawn_start` en `drawn_end` terug in wereldcoördinaten. Kies Left/Right kijkend van `drawn_start` naar `drawn_end` en pas daarna Reverse toe. Beide velden zijn null bij een gesloten keten. De oudere velden `start` en `end` behouden hun canonieke volgorde voor bestaande clients en voor de ongewijzigde verplaatsing over een niet-ingestelde hartlijn; ze geven niet de tekenrichting aan. Inside/Outside op een open keten en Left/Right op een gesloten keten worden geweigerd met een melding die de naam van de keten noemt. Deze keuzes per keten wijzigen niet de bedieningselementen van **Boundaries** voor de materiaalzijde en zijn niet van toepassing op 2D Chamfer.

Een schetsketen met zijdekeuze die zichzelf raakt, over zichzelf terugloopt of een gevouwen offset heeft, wordt geweigerd met een melding die de naam van de keten noemt. De hoofdbaan, het insteken, de aanlopen en uitlopen en de verlengingen daarvan moeten op snijdiepte ten minste de freesradius plus **Stock to leave** vrij blijven van de geselecteerde gesloten wanden en de open wanden met zijdekeuze. De toegave voor rakelings langsgaan is de kleinste van 0.01 mm en de helft van die offset; werkelijk contact leidt nog steeds tot weigering. Een aanloop of uitloop die een ander deel van die wand kruist, wordt geweigerd, zelfs bij opdrachten met alleen ruwmateriaal. Banen van gesloten ketens worden ook gecontroleerd ten opzichte van de open wanden met zijdekeuze, inclusief de hoogte van de bovenkant van hun bron wanneer die in de gang wordt meegenomen. Een weigering noemt de wand en de keten die wordt gefreesd, of meldt dat het om een groep gaat wanneer meerdere gesloten lussen in één gang worden gefreesd. Niet-ingestelde open hartlijnen zijn geen wanden en behouden de gevraagde beweging, maar hun uiteindelijke gangen moeten ook vrij blijven van een wand met zijdekeuze in dezelfde bewerking. Gebruik een aparte hartlijnbewerking voor een bedoelde kruising. Zonder open keten met zijdekeuze is het bestaande gedrag ongewijzigd. Niet-ingestelde hartlijnen behouden ook hun bestaande weigeringsmeldingen. Bruggetjes en op de bron geselecteerde start- en uitgangspunten worden voor die baan ook geweigerd. De bestaande controles op besturings-/slijtagecorrectie voor open ketens gelden nog steeds; aanlopen en uitlopen, diepteniveaus, insteken en verbindingen behouden hun bestaande gedrag. Controleer het voorbeeld en de gegenereerde baan vóór het postprocessen.

Deze toegevoegde wandcontroles gebruiken benaderingen met koorden, niet de exacte afstand tot de kromme. CL-bogen vragen een koordepijlhoogte van 0.001 mm; de bemonstering van DXF-ketens vraagt 0.0001-0.0005 mm, afhankelijk van de tolerantie van de bewerking. Elke bemonstering beperkt een boog tot 1024 segmenten. Wanneer die gevraagde afwijkingen worden gehaald, kan de werkelijke veiligheidsafstand ongeveer 0.0015 mm kleiner zijn dan het bemonsterde resultaat, bovenop de toegave voor rakelings langsgaan. Bij een zeer grote boog kunnen de grenzen van de bemonstering de koorden minder nauwkeurig maken. De controle eist dan meer veiligheidsafstand, zodat deze grens toch blijft gelden. Een verticale (XZ of YZ) insteekboog kan vlak boven het materiaal worden geweigerd, binnen tweemaal zijn eigen koordefout. Als de koorden van een open keten met zijdekeuze te veel afwijken om de eigen baan ervan te controleren, wordt de keten geweigerd met een melding die haar bij naam noemt. Splits die kromme in kortere bogen. Een gesloten keten wordt niet alleen om deze reden geweigerd, maar pas wanneer een gang met zijdekeuze er in de buurt komt.

Als u in een brontekening de geïmporteerde geometrie, de lagen of de tekenvolgorde wijzigt, raakt een bewerking met een Left/Right-keten verouderd. Dit geldt ook voor ketens die u niet hebt geselecteerd, en voor wijzigingen waarbij elke keten-ID behouden blijft. Genereer de bewerking opnieuw.

Met **Do not touch** toont het voorbeeld nog steeds de nominale baan. Het leest de beschermde items om overeen te komen met de beslissing bij het genereren; Generate controleert de freesbaan die overblijft nadat de beschermde gebieden deze hebben ingekort. In een opspanning met een gekantelde nulpuntverschuiving kan het voorbeeld een baan tonen die Generate weigert.

| Groep | Instelling | Standaard |
|---|---|---|
| Geometrie | Zijde | Auto (Inside, Outside); Auto kan op basis van de geselecteerde ringen uitkomen op Inside, en meldt dat |
| Hoogtes | Terugtrekken (tussen gangen) | bovenkant ruwmateriaal + 10 |
| Hoogtes | Snijdiepte | 5 |
| Hoogtes | Bodemtoegave | 0 |
| Gangen | Overmaat | 0 |
| Gangen | Bruggetjes: aantal / breedte / hoogte | 0 / 5 / 1 |
| Contour benaderen / Contour verlaten | Contour benaderen/verlaten | Linear, lengte 8 (None, Arc, Tangential, Perpendicular) |
| Contour benaderen / Contour verlaten | Insteek | Insteken (Plunge), radius schroeflijn 1 |
| Nauwkeurigheid en uitvoer | Tolerantie | 0.01 |

Een bruggetje mag niet hoger zijn dan de bewerking diep is. Met bruggetjes ingeschakeld wordt een brughoogte boven de diepte van de bewerking (Top Z min Bottom Z) geweigerd met een melding die dit noemt, bijvoorbeeld "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (de brughoogte is groter dan de snijdiepte), zodat een sprong over een bruggetje nooit boven het veiligheidsafstandsvlak kan uitkomen.

**Posities van de bruggetjes.** Standaard worden de bruggetjes gelijkmatig over elke gesloten ring verdeeld. Om elk bruggetje te plaatsen waar de opdracht het nodig heeft, geeft u de positie ervan op als een X/Y-punt van het model: in MCP `edit_operation` met `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (het aantal moet gelijk zijn aan het aantal posities); het projectbestand bewaart ze onder `picks.tabs`, en zo'n bestand wordt opgeslagen als versie 104, zodat een oudere CamCraft het weigert in plaats van de bruggetjes gelijkmatig te verdelen. De pagina Contour toont voorlopig alleen het aantal bruggetjes. Elke positie hoort bij de gesloten ring die er het dichtst bij ligt - selecteer op de wand of ernaast, binnen anderhalve gereedschapsdiameter plus de te laten overmaat vanaf de freesbaan - en daar wordt één bruggetje gecentreerd. Elke ring die met het aantal bruggetjes bruggetjes zou krijgen - elke ring die onder de bovenkant van de bruggetjes wordt gefreesd, bij een contour van het hele model de ringen van elke diepteband - heeft ten minste één positie nodig: een ring zonder positie zou zijn stuk los kunnen frezen, dus wordt de contour geweigerd en de plaats die bij de weigering wordt aangegeven, markeert die ring. Alleen een ring waarop geen enkel bruggetje past, blijft onder de bovenkant van de bruggetjes volledig staan, net als bij het aantal bruggetjes. Een weigering noemt een bruggetje met zijn nummer in de lijst. Voor het bruggetje geldt dezelfde regel als voor een geteld bruggetje: zijn breedte plus de gereedschapsdiameter blijft ongefreesd onder de bovenkant van het bruggetje, breder waar een hoek of een aanloop of uitloop dat nodig maakt om de breedte te behouden, en het wordt nooit verplaatst. Een positie waarop niet aan de regel kan worden voldaan, wordt geweigerd met een melding die haar bij naam noemt en er wordt niets gefreesd: een positie die bij geen enkele ring ligt, twee bruggetjes die elkaar overlappen of tot één samengroeien, een bruggetje dat langer is dan zijn ring, een ring die niet onder de bovenkant van het bruggetje wordt gefreesd, een bruggetje waarvan een andere gang materiaal wegneemt. Een startpunt naast opgegeven posities, een gekantelde (3+2) contour, een DXF-schetsbron, open trajecten en **Do not touch**-items weigeren opgegeven posities voorlopig; het selecteren ervan in de viewport en een lijst op de pagina Contour volgen in de volgende stap.

**Side Auto bij een geselecteerde ring** leest het stuk op het niveau van de ring zelf. Het kijkt net onder de bovenkant en net boven de onderkant van het hoogtebereik van de selecties en gaat na aan welke kant zich materiaal bevindt. De rand van een blinde boring wordt daarom van binnenuit gefreesd, ook al vult de bodem van de boring van bovenaf gezien de omtrek van het stuk. Als de twee niveaus niet overeenkomen, of als er aan beide kanten materiaal is, weigert Auto met een melding die de ring noemt: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Stel Side dan zelf in. Als op geen enkel niveau aan een van beide kanten materiaal te zien is (een stuk van plaat), beslist de omtrek van het stuk.

Een geselecteerde ring waarvan de gekozen kant op elk niveau in het stuk staat, wordt ook geweigerd, in plaats van alleen het bovenste vlak in de lucht te frezen. Bijvoorbeeld Outside op de wand van een gat: de melding noemt de ring, de bovenkant van het stuk en de oplossing: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Een Contour op het hele model is ongewijzigd. Waar een Contour op het hele model materiaal laat staan tussen de gangen van twee omtrekken, noemt een opmerking de plaats en de hoogte ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). De gereedschapsbaan is dezelfde; verwijder dat materiaal met een pocket, of controleer of de wand kan blijven staan.

Een open traject dat op een stuk is geselecteerd, wordt gefreesd aan de vrije zijde (de kant zonder materiaal), verschoven over de gereedschapsradius plus het materiaal dat moet overblijven. Voor een traject dat in plaats daarvan op het ruwe materiaal is geselecteerd, kiest **Side** de verschuiving: Inside gaat naar het ruwe materiaal toe en Outside gaat ervan weg. Auto gaat van het stuk weg; daarvoor is een stuk nodig waarvan de kant op elk niveau duidelijk is. Een dubbelzinnige kant wordt geweigerd. Controleer de gegenereerde baan vóór het postprocessen. CamCraft weigert een open traject waarvan de vrije zijde wisselt of waarvan de verschuiving in het te behouden stuk snijdt. Een traject met het stuk als bron, zonder materiaal van het stuk ernaast, blijft over de hartlijn lopen en de opmerkingen bij de baan vermelden dat.

Schakel op **Passes** de optie **Arc turns at corners** in om hoeken af te ronden die naar de vrije zijde (buiten het materiaal) draaien. Hoeken die naar het stuk toe draaien, blijven scherp, en de opmerkingen bij de baan geven aan welke dat zijn. **Arc radius = tool radius** is de automatische instelling. Schakel die uit om een **Arc radius** in te voeren.

Een ingang met **Ramp** aan de binnenzijde daalt onder de ingangshoek langs de aanloop en de ring. Een niet ingestelde ingangshoek betekent 3 graden, onafhankelijk van de verbindingshoek. Als er te weinig ruimte is voor die ramp, meldt de baan de vervanging en gebruikt ze de voeding voor het insteken. Lees de gegenereerde opmerkingen over de ingang.

Bij een buitencontour daalt **Ramp** ook langs de baan voor het contour benaderen en de ring af naar elk niveau. **Helix** gebruikt dezelfde ramp, niet een cirkelbeweging langs een schroeflijn; een opmerking bij de baan legt de vervanging één keer uit. De standaardinstelling **Plunge** is ongewijzigd. Waar bruggen op het niveau staan, of waar de baan voor het contour benaderen en de ring te kort zijn voor de ramphoek, gebruikt de baan in plaats daarvan een schampende duik bij het contour benaderen en noemt ze de reden. Controleer deze opmerkingen en de gegenereerde afdaling. Dit garandeert geen ramp tussen alle ringen op dezelfde diepte.

Een ingang met **Arc** bij een buitencontour gaat naast de wand omlaag, op een boog die eindigt in de richting van de eerste gang. De ijlgang stopt op de **Plunge height** boven de bovenkant van het ruwe materiaal (standaard 2 mm), net als bij de andere ingangen. Het gereedschap gaat daarna met de voeding voor het insteken omlaag naar het begin van de boog. De volledige boog wordt met de snijvoeding doorlopen, ook het steile eerste gedeelte. Stel **Entry feeds > Ramp / helix / arc feed** in om de boog langzamer te maken.

Een ramp over een gebogen of boogvormige baan voor het contour benaderen blijft binnen de vrije ruimte (lucht) van die baan wanneer de daling daarin past, en loopt alleen op de ring wanneer de baan voor het contour benaderen leeg of te kort is. Boogdelen van de ramp worden geschreven als schroeflijnvormige bogen met de tolerantie van de bewerking, niet als veel korte rechte koorden; de ramphoek blijft in beide gevallen behouden. Dit vervangt de eerdere ramp, die doorliep tot op de wand.

Bij correctie in de besturing of slijtagecorrectie (**In control (G41/G42)** of **Wear (G41/G42)** onder **Accuracy and output > Cutter compensation > Compensation**) worden ingangen met Ramp en Helix (schroeflijn) (**Entry > Type**) of niveauovergangen (**Linking > Level to level**) geweigerd met een melding die ze bij naam noemt (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Omdat de ramp langs de baan voor het contour benaderen en de ring daalt voordat G41/G42 wordt ingeschakeld, geldt het freesradius- of slijtageregister van de besturing niet voor die afdaling en zou die in de nabewerkte wand kunnen snijden. Gebruik een ingang en overgang met **Plunge** of **Arc**, of schakel over op de correctie **In computer**; verwijder de controle van de correctie niet om toch een baan te krijgen.

**Correctie in de besturing en slijtagecorrectie op een open contour.** **In control** en **Wear** werken ook op een open contour waarvan de materiaalkant bekend is: een schetsketen die op Left of Right is ingesteld, een open begrenzing met de insluiting Inside of Outside, en een open randtraject dat is geselecteerd op een stuk met materiaal ernaast. Een open middellijn heeft geen wand ten opzichte waarvan kan worden verschoven en wordt nog steeds geweigerd met een melding die ze bij naam noemt: een niet ingestelde schetsketen, een open begrenzing op de middellijn (insluiting On), of een traject zonder materiaal van het stuk ernaast. Kies daarvoor **In computer**. G41/G42 wordt bij het binnenkomen ingeschakeld en G40 schakelt de correctie bij het uitgaan uit, dus de aan- en uitloop hebben ruimte nodig: een Perpendicular- of Linear-beweging van minstens de gereedschapsradius lang, of, bij een Arc- of Tangential-beweging, een verlenging **Before lead-in** en **After lead-out** (**Lead in / Lead out > Extensions**) van elk minstens de gereedschapsradius. Een Linear-beweging loopt buiten het materiaal door voorbij de open uiteinden, zodat het gereedschap een smalle open gleuf nog steeds via parallelle sporen kan binnenkomen en verlaten. Bruggen, hoekovergangen, **Overlap past the start**, verbindingen zonder terugtrekken, ingangen met Ramp en Helix (schroeflijn) en gekantelde (3+2) opspanningen worden bij correctie in de besturing of slijtagecorrectie nog steeds geweigerd, net als trimmen door **Do not touch** en een binnenhoek of boog die in de besturingsmodus te krap is voor de frees.

<div class="guide-pair">

![2D-contourgereedschapsbaan zonder het contour benaderen, die direct op de hoek van het werkstuk insteekt](../../../images/guide/op-2d-lead-before.png) *Voor: met Lead op None wordt er direct op de contour ingestoken.*

![2D-contourgereedschapsbaan met een boog van zes millimeter voor het contour benaderen, die tangentieel in de wand overgaat](../../../images/guide/op-2d-lead-after.png) *Na: het contour benaderen met een boog gebeurt tangentieel vanuit vrij materiaal.*

</div>

**Veelvoorkomende weigeringen:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (de boring is smaller dan het gereedschap); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (de opening is te smal om te frezen); "a Contour's open boundary must be an open chain" (de open begrenzing van een contour moet een open keten zijn); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (de correctie werkt niet met die ingang of overgang).

2D Contour accepteert vlakken en randen voor **Do not touch** (groep Geometry, **Boundaries**). Het volledige gereedschap blijft er vrij van bij gangen, aan- en uitloopbewegingen, verbindingen en het insteken. Een gang die niet vrij kan blijven, wordt geweigerd met een melding die ze bij naam noemt.

**Nabewerkingsreeks.** Met **Finish in this operation** ingeschakeld (groep Passes) voert de Contour een nabewerkingsreeks uit op geselecteerde gesloten ringen, op geselecteerde open trajecten en bij bronnen op basis van het hele model en van het ruwe materiaal. De voorbewerkingsband wordt gefreesd op het materiaal dat moet overblijven plus de **Finish allowance**. De nabewerkingsgangen verkleinen de afstand tot de wand daarna in gelijke delen tot het materiaal dat moet overblijven, en elke veergang wordt gefreesd op het materiaal dat moet overblijven. De bodem blijft in elke band op het materiaal dat moet overblijven. De voorbewerkingsband wordt gefreesd met **Feed**; de banden voor nabewerking en veergangen worden gefreesd met **Finish feed**, of met Feed als er geen afwijkende waarde is ingesteld, en de voedingen van de aan- en uitloop volgen de voeding van hun band. Elke band wordt opnieuw gepland met een eigen aan- en uitloop en eigen diepteniveaus, en tussen de banden gaat het gereedschap omhoog naar het vlak op veiligheidsafstand. Eén radiale band wordt volledig gefreesd, met alle ringen, trajecten en diepteniveaus ervan, voordat de volgende band begint. Als een band niet kan worden gefreesd, wordt de bewerking geweigerd met een melding die ze bij naam noemt, met de band en de afstand ervan tot de wand, bijvoorbeeld `rough band 1 of 2 at 6.0000 mm from the wall`.

Eén selectielijst kan gesloten ringen samen met open trajecten bevatten. In elke radiale band worden dan eerst de ringen en daarna de trajecten gefreesd, en tussen die twee gaat het gereedschap omhoog naar het vlak op veiligheidsafstand. Bruggen, items voor **Do not touch**, correctie in de besturing of slijtagecorrectie, een 3+2-helling en een DXF-schets als bron worden in combinatie met de reeks geweigerd met een melding die ze bij naam noemt, en worden niet als één enkele gang gefreesd.

**Startpunt op een open traject.** Een startpunt dat u op een open traject van het stuk of van het ruwe materiaal selecteert, wordt genomen aan het uiteinde van het traject waar het frezen begint. Het punt is een punt van het traject, niet van de baan van het gereedschap. Een selectie op het andere uiteinde, ergens langs het traject, of op een begin dat bij twee uiteinden kan horen, wordt geweigerd met een melding die de selectie bij naam noemt, en de weigering noemt het uiteinde dat u moet selecteren.

**Onleesbare stukken worden geweigerd.** Een Contour meldt niet langer een gang, of "the part is solid below it" (het stuk is daaronder massief), wanneer een dieptedoorsnede van het stuk niet kan worden gelezen. Banen voor het hele model, voor een stuk, om te vermijden en gekozen banen weigeren met een melding die zegt dat de doorsnede niet kan worden gelezen (bijvoorbeeld een open of niet-manifold schil). Een buitenomtrek die na normaliseren niets overhoudt, wordt niet langer als vrij gelezen. Repareer het model of importeer het opnieuw en genereer dan opnieuw.

**Niet over het centrum snijdende gereedschappen.** Een gereedschap dat niet over het centrum snijdt, duikt bij het contour benaderen, of van niveau naar niveau, alleen waar zijn hele schijf vrij is van het opgegeven materiaal van de opspanning. CamCraft bewijst dit tegen een voorzichtig gekozen omhulling van het materiaal, vergroot met de rasterfout van het materiaal (bij een ronde staaf hoort ook de werkelijke ronding tussen de koorden van het raster erbij). Zonder opgegeven materiaal, of waar de schijf de omhulling overlapt, wordt de duik geweigerd met een melding die dit noemt, en dat geldt ook voor materiaal waarvan de nauwkeurigheid van het raster onbekend is.

**Starthoogte van de voeding.** De groep **Feed start** op het tabblad Lead in / Lead out (contour benaderen / contour verlaten), waar het insteken overgaat van ijlgang op voeding, wordt alleen door 2D Contour en 2D Pocket gelezen. Elk ander type bewerking weigert een opgegeven hoogte met een melding die deze noemt (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** blijft bij elk type geaccepteerd. Een project dat door een eerdere release is opgeslagen met een opgegeven hoogte bij een ander type, wordt geopend met de hoogte gelezen als Auto en met een laadmelding die de bewerking noemt.

## 2D Pocket

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Bovenaanzicht van gangen die de binnenkant van een pocket uitruimen.](../../../operation-paths.svg#Pocket)

**Voor:** het uitruimen van de binnenkant van een gesloten gebied tot op een bodem, waarbij eilanden blijven staan. **Detect pockets / slots** op de pagina Model vindt pockets en maakt er één per rij aan.

**Selecties:** een bodemvlak of een gesloten keten van randen; een open keten wordt geweigerd als begrenzing om in te sluiten of uit te sluiten.

Kies bij een DXF-profiel gesloten ketens of een laag van het profiel. Een keten binnen een andere gekozen keten van hetzelfde profiel is een eiland. Ketens van verschillende profielen vormen nooit eilanden in elkaar. Een gekozen lus van het ene profiel die rond een eiland van een ander profiel ligt, ruimt ook dat eiland uit. Open ketens en gedeeltelijk overlappende ketens worden bij het kiezen geweigerd met een melding die ze noemt. Een pocket op DXF-ketens accepteert geen helling. Wis de helling. Stel de hoogten in vanaf het materiaal, omdat een DXF-profiel geen modelhoogten heeft. 2D Adaptive en 2D Offset accepteren dezelfde selecties.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Gangen | Strategie | Auto (Zigzag, Waterline, Offset rings); Auto neemt Waterline voor een ronde omtrek, anders Zigzag |
| Gangen | Zijdelingse verplaatsing | 3 |
| Gangen | Overmaat | 0 |
| Gangen | Optimale belasting (% van D) | ongeveer 14.6 (gebruikt door Offset rings) |
| Gangen | Gang begint bij | Auto (Inside, Outside); gebruikt door Waterline en Offset rings |
| Hoogtes | Snijdiepte | 5 |
| Hoogtes | Bodemtoegave | 0 |
| Contour benaderen / Contour verlaten | Insteek | Helix (schroeflijn), radius 1 (Plunge (insteken), Ramp, Arc) |

**Een stap die te klein is om te posten.** De afstand tussen de gangen (de zijdelingse aanzet, of de stap die uit **Optimal load** volgt) moet minstens 0.001 mm zijn, de kleinste stap die een geposte coördinaat kan weergeven. Een kleinere stap zou bewegingen posten die op hetzelfde woord worden afgerond. Daarom wordt deze geweigerd, met een melding die de stap noemt, voordat er geometrie wordt opgebouwd ("stepover ... mm is below the 0.001 mm posting lattice", of "optimal-load step ...").

**Ramp zonder hellingshoek.** Een **Ramp**-intrede waarvoor geen hellingshoek is ingesteld, daalt met een hellingshoek van 3 graden langs de eerste gang, nooit steiler. Waar die helling niet past, komt er een schroeflijn voor in de plaats en de baannotitie vermeldt dit. Waar ook geen schroeflijn past, wordt de bewerking geweigerd met een melding die dit noemt ("entry refused: no ramp at the default ramp angle and no helix fits"); probeer een kleinere radius van de schroeflijn of een andere intrede. De intrede steekt nooit in massief materiaal in als vervanging van de ramp.

![2D-pocketbewerking geselecteerd, met het parameterpaneel Passes en een gereedschapsbaan voor een pocket op meerdere niveaus in de viewport](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![2D-zigzag-gereedschapsbaan in een pocket met een grote zijdelingse aanzet van vier komma vijf millimeter en daardoor een grove afstand tussen de gangen](../../../images/guide/op-2d-stepover-before.png) *Voor: een grotere zijdelingse aanzet (4.5 mm) legt de gangen verder uit elkaar.*

![2D-zigzag-gereedschapsbaan in een pocket met een fijne zijdelingse aanzet van een komma acht millimeter en dicht opeen liggende gangen over de bodem](../../../images/guide/op-2d-stepover-after.png) *Na: een kleinere zijdelingse aanzet (1.8 mm) legt de gangen dicht bij elkaar over de bodem.*

</div>

<div class="guide-pair">

![2D-waterline-gereedschapsbaan in een pocket met direct verticaal insteken recht in de bodem van de pocket](../../../images/guide/op-2d-entry-before.png) *Voor: bij de intrede Plunge duikt het gereedschap recht langs Z in.*

![2D-waterline-gereedschapsbaan in een pocket met een schroeflijnvormige spiraalintrede die geleidelijk naar elke diepte van de pocket afdaalt](../../../images/guide/op-2d-entry-after.png) *Na: de intrede Helix daalt spiraalvormig af langs de geprogrammeerde radius.*

</div>

**Pass starts at** (tabblad Passes) bepaalt waar elk niveau van ringen begint. Het is dezelfde optie als bij 2D Offset:

- **Auto** freest de ringen vanuit het midden van het gebied naar buiten. Wanneer het gebied een eiland heeft en de buitenrand rondom buiten het materiaal ligt, begint Auto bij de buitenrand, net als **Outside**. Doorfrezen maakt dan de strook materiaal tussen het eiland en de rand van het materiaal niet los.
- **Outside** begint bij de buitenrand van het gebied en werkt naar binnen. Bij een insluiting Outside is de buitenrand de rand van het materiaal.
- **Inside** begint bij de wand van het eiland of het stuk en werkt naar buiten.

Alleen de ringstrategieën (Waterline, Offset rings) hebben een ringvolgorde. Bij ringgangen rond een stuk gaat een verbinding tussen ringen die niet op diepte kan blijven omhoog naar het vlak **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** gaat omhoog naar de hoogte van de veiligheidsafstand, en **Retract plane** of **Keep down** gaat omhoog naar het vlak voor terugtrekken, waarbij het vlak wordt genoemd in de gegroepeerde notitie over het omhoog gaan. Als u **Helix** (schroeflijn), **Ramp** of **Plunge** selecteert met **Inside** of **Outside** bij Waterline of Offset rings, blijft die intrede behouden en verschijnt er één adviserende waarschuwing (`entry_not_recommended`) die **Arc** aanbeveelt. Zigzag-rijen en restbewerking behouden hun eigen volgorde en hun eerdere verbindingen. Wanneer u daarbij Inside of Outside instelt, vermelden de baannotities dat de optie niet wordt gebruikt.

**Do not touch** geldt ook voor 2D Pocket, inclusief restbewerking. Kies op **Geometry > Boundary > Boundaries** (begrenzingen) voor **Pick protected** en kies modelvlakken of ketens van randen. Kies **Done**, stel **Clearance** (veiligheidsafstand) in en kies **Apply**. De verboden zone beschermt de snijkanten, de schacht en de gereedschapshouder bij gangen, intredes, verbindingen op diepte, verbindingen in ijlgang en de laatste beweging omhoog naar de veiligheidsafstand. Clearance voegt extra afstand toe aan **Stock to leave**. Een gang waarvoor geen veilige ruimte is, wordt geweigerd met een melding die de gang noemt; controleer het resterende materiaal rond de beschermde items. De MCP-tool `set_operation_do_not_touch` stelt dezelfde bescherming in.

Een geplande hoekontlasting die door geen enkele gang kan worden bereikt, is niet volledig gefreesd. De notities van de bewerking geven de hoek van de begrenzing aan: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Elke gemiste hoek wordt één keer genoemd, ook over meerdere niveaus. Het materiaal blijft in die hoek staan. Controleer de baan en pas zo nodig het gereedschap, de begrenzing of de keuze van de hoekontlasting aan; genereer opnieuw en controleer vóór het posten.

**Entry positions (pre-drilled)** (tabblad Lead in / Lead out, contour benaderen / contour verlaten): de tekst die bij het aanwijzen van de schakelaar verschijnt, zegt dat het gereedschap recht naar beneden insteekt in een voorgeboord gat van een eerdere boorbewerking in deze opspanning wanneer het gat tot dat niveau ruimte biedt aan het gereedschap; andere niveaus behouden de Entry-methode die erboven staat.

**Waarschuwing tijdens het wijzigen van de instellingen als het gereedschap niet past:** wanneer het gereedschap van een 2D Pocket geen positie heeft binnen het exacte gebied dat Generate gaat frezen (na aftrek van de gereedschapsradius en **Stock to leave**), waarschuwt CamCraft al tijdens het wijzigen van de instellingen in plaats van te wachten op een weigering bij het genereren. Hetzelfde advies verschijnt op het tabblad **Geometry** van de bewerking in de app en als veld `warning` op het hoogste niveau in de antwoorden van MCP `add_operation`, `edit_operation`, `set_tool` en `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). De wijziging slaagt toch en kan ongedaan worden gemaakt. Er wordt geen waarschuwing gegeven wanneer het gereedschap past (bijvoorbeeld bij de insluiting **Outside**, waarbij het gereedschap vanuit de lucht buiten het materiaal begint te frezen), wanneer restbewerking aan staat, of wanneer het generatorgebied tijdens het wijzigen van de instellingen niet kan worden opgebouwd (zoals bij een gekanteld 3+2-frame, een geroteerd coördinatenstelsel (WCS) of een schetscontour), zodat bij een geldige pocket nooit wordt gewaarschuwd op basis van een ruwe schatting.

**Veelvoorkomende weigeringen:** "pocket is narrower than the tool" (de pocket is smaller dan het gereedschap) (bij een band uit het materiaal rond een stuk noemt de weigering de materiaalband, de gereedschapsdiameter, het te laten staan materiaal per wand en, bij een rechthoekige band, de minimale zijbreedte, en stelt ze een kleiner gereedschap, een ruimere materiaalmarge of een 2D Contour voor); "stepover leaves bands the tool cannot reach" (de zijdelingse aanzet laat stroken achter die het gereedschap niet kan bereiken); een selectie die "projects to a line from above and bounds no area" (van bovenaf op een lijn wordt geprojecteerd en geen gebied begrenst).

Pocket, 2D Adaptive en 2D Offset kunnen ook twee open randen van een stuk gebruiken als de wanden van een band. De omtrek van het materiaal sluit de uiteinden ervan. Beide wanden moeten op dezelfde hoogte horizontaal zijn en langs elkaar lopen zonder elkaar te kruisen. **Extend past** verlengt de open uiteinden van de band langs de wanden, zonder de band te verbreden. Bij een verlenging van nul stopt het gereedschapscentrum op een radius binnen de rand van het materiaal; een verlenging van minstens een radius komt voorbij die rand. Een mix van open en gesloten selecties, dubbelzinnige banden en de gereedschapsinsluiting On of Outside worden geweigerd.

Voor een U-vormige blinde gleuf kunt u het bodemvlak of alle drie de bovenranden gebruiken. De twee zijwanden en het gesloten uiteinde bepalen de gleuf; de omtrek van het materiaal sluit de open monding. **Extend past** opent die monding tot voorbij de rand van het materiaal. Een ontbrekende wand, ongelijke wandhoogten of een dubbelzinnige monding worden geweigerd.

**Arc turns at corners and links** rondt de hoeken van de pocketfamilie af. De optionele **Arc radius** is gelijk aan de gereedschapsradius als u niets opgeeft. Een opgegeven radius moet minimaal 0.01 mm zijn en niet groter dan de gereedschapsradius. De opmerkingen bij de baan melden het materiaal dat door de afronding in de hoeken achterblijft. De wervelfreesmethode (Trochoidal) van Adaptive weigert deze optie, omdat de lussen de boogbeweging al leveren.

Met **Rest machining** op **Passes** kan een kleiner gereedschap frezen wat een eerdere voorbewerking heeft laten staan. Schakel dit in, kies **Rest stock from > Previous operations** en daarna **Apply**. CamCraft leest op elke snijdiepte het materiaal dat eerdere bewerkingen van deze opspanning hebben laten staan; de ingevoerde maten van het vorige gereedschap worden verborgen. **Rest allowance** vergroot het restgebied zodat dit het eerder gefreesde gebied overlapt. Bewerk bijvoorbeeld een pocket voor met een frees van 12 mm en plaats daarna een Pocket van 6 mm om de resterende hoeken uit te ruimen. Genereer het programma in volgorde. Als eerdere bewerkingen op die dieptes niets hebben weggenomen, wordt de hele pocket gefreesd; als er niets overblijft, meldt het genereren "no rest material" (geen restmateriaal).

Restbewerking ondersteunt Waterline, Offset rings en Zigzag; Auto gebruikt Waterline. De oude strategie Pocket Adaptive wordt geweigerd. Ontbrekende of verouderde eerdere gereedschapsbanen worden geweigerd met een melding die ze bij naam noemt: "generate the program in order" (genereer het programma in volgorde) of "regenerate the program in order" (genereer het programma opnieuw in volgorde). Een eerdere onderdrukte bewerking met een vastgelegde gang leidt ook tot weigering; hef de onderdrukking op of kies **Entered tool**, dat vertrouwt op de maten die u invoert in plaats van eerdere gangen te lezen. Restbewerking op basis van eerdere bewerkingen wordt geweigerd bij een Pocket met helling; verwijder de helling of gebruik Entered tool. Voorgeboorde insteek en restbewerking kunnen niet worden gecombineerd; schakel een van beide uit.

**Een gat door de bodem is geen eiland.** Over een gat dat door de gekozen bodem van een pocket heen opent, wordt heen gefreesd; het blijft niet als eiland staan: een vlakverzinking boven een doorlopend gat wordt als pocket uitgefreesd met een gereedschap dat in de vlakverzinking past, en een gleuf met gaten door de bodem houdt geen ribben over die er dwars overheen lopen. **Detect pockets / slots** (en de MCP-tool `detect_pockets`) tellen alleen de binnenringen waarbij materiaal boven de bodem uitsteekt als eilanden, en vermelden de andere als `holes`.

**Een open pocket wordt voorbij de open rand gefreesd.** Een 2D Pocket op een gekozen bodem gaat voorbij elke open rand waar geen materiaal van het werkstuk achter staat: het gereedschapsmiddelpunt gaat een halve gereedschapsradius voorbij de rand, zodat de frees de rand met anderhalve radius passeert en geen vlies langs de rand of materiaal in de hoeken achterlaat waar een wand erop aansluit. **Stock to leave** geldt alleen voor de wanden, niet voor de open rand. Een gesloten pocket verandert niet, en dat geldt ook voor een gebied dat u zelf met **Boundaries** hebt getekend. Een open uitsparing die iets breder is dan het gereedschap, wordt gefreesd; een uitsparing die smaller is dan het gereedschap, wordt geweigerd met een melding die deze bij naam noemt (dat geldt ook voor een open gekozen bodem met een scherpe binnenhoek van minder dan ongeveer 84 graden). 3D Pocket past dezelfde regel toe op de gekozen vlakken.

<a id="pre-drilled-entry"></a>

### Voorgeboorde insteek

Als **Entry positions (pre-drilled)** is ingeschakeld, wordt bij de 2D Pocket, 2D Adaptive, 3D Pocket en Slot recht omlaag ingestoken in een gat dat een boorbewerking (Drill) eerder in dezelfde opspanning heeft gemaakt. Elk ander type weigert de schakelaar met een melding die het bij naam noemt. Het gat wordt alleen gebruikt als het is aangetoond:

- het geboorde gat is aan elke kant minimaal 0.1 mm groter dan de gereedschapsdiameter;
- het materiaal dat het voorafgaande programma heeft laten staan, is onder de gereedschapsschijf open tot op het niveau waarop wordt ingestoken;
- de kegel van de boorpunt telt alleen mee waar die breder is dan de schijf.

Een niet-aangetoond gat wordt nooit als lege ruimte beschouwd. Waar geen gat is aangetoond (geen Drill ervoor, een te smalle boor, een gat dat boven het niveau stopt, een gereedschap dat niet door het centrum snijdt, een 3+2-stand), blijft de door u gekozen Entry-methode gelden, en een opmerking bij de baan vermeldt waarom.

- **2D Pocket:** het aangetoonde gat van waaruit de gang kan vertrekken, wordt gebruikt; elk niveau steekt daarin omlaag in.
- **Slot:** de doorloop wordt gesplitst op het punt dat het dichtst bij het gat ligt: het achterste deel wordt voorwaarts gefreesd, daarna wordt het voorste deel in omgekeerde richting gefreesd na een nieuwe insteek in het gat. Een gleuf met ronde bodem (een **Floor radius** groter dan 0) leest de gaten nog niet en meldt dat met vermelding van de naam.
- **2D Adaptive:** het spiraalplan (Spiral) groeit vanuit het gat, met de gereedschapsschijf als boring, en elk niveau steekt daarin in zonder schroeflijn en zonder schuine insteek. Hiervoor zijn nodig: een gat waarvan is aangetoond dat het open is tot het laatste freesniveau, een middelpunt dat minimaal 0.05 mm binnen het gebied voor het freesmiddelpunt ligt, een gereedschap dat door het centrum snijdt en **Pass starts at** op Auto. Restbewerking, de wervelfreesmethode (Trochoidal) en **Do not touch**-items lezen nog geen gaten, en elk meldt dat in een opmerking.
- **3D Pocket:** bij de gewone niveaureeks wordt op elk niveau omlaag ingestoken in een gat dat open is tot op het vlak van het niveau, waarvan het middelpunt binnen het gebied voor het freesmiddelpunt van het niveau ligt en van waaruit één koorde binnen dat gebied het plan bereikt zonder een geplande gang te kruisen. **Pass starts at** Inside of Outside, en de niveaus die door een HSM-plan worden bediend, houden hun eigen insteek.

**Een ingetypt insteekpunt (2D Pocket).** Een gat dat niet door een boorbewerking (Drill) is gemaakt, kan handmatig worden opgegeven, via MCP `edit_operation` met `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` en `hole_exists`). Het punt wordt alleen geaccepteerd met de uitdrukkelijke keuze `hole_exists: true`, die aangeeft dat het gat er echt is, en alleen op een 2D Pocket waarop de voorgeboorde insteek is ingeschakeld. Zonder die keuze, op een ander type of met een onbruikbaar getal wordt het geweigerd met een melding die het bij naam noemt. Bij het genereren wordt het punt geweigerd, met vermelding van de getallen, wanneer de diameter aan elke kant minder dan 0.1 mm groter is dan de gereedschapsdiameter, wanneer het middelpunt buiten het gebied ligt dat de pocket freest, wanneer `bottom_z` boven de diepste gang ligt, wanneer de pocket in een 3+2-stand staat of wanneer de insteekkolom een verboden zone van **Do not touch** binnengaat. Een punt dat wordt goedgekeurd, komt bij de gaten van de voorafgaande boorbewerkingen; de baan heeft één opmerking die het punt noemt en vermeldt dat het op uw keuze berust, omdat geen bewerking het aantoont. Als u het punt bewerkt, veroudert de baan.

## 2D Adaptive

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Bovenaanzicht van lusvormige pocketgangen met kleine radiale ingrijping.](../../../operation-paths.svg#Adaptive2D)

**Voor:** het voorbewerken van een pocket met een constante zijdelingse belasting op het gereedschap, zodat het dieper en sneller kan werken dan een vaste zijdelingse verplaatsing toelaat. Kies dit in plaats van Pocket voor harde materialen of diep voorbewerken; het is de werking van Pocket, waarbij de tussenafstand door de belasting wordt bepaald.

**Selecties:** zoals bij Pocket. Bij een DXF-profiel gelden de selecties en weigeringen van 2D Pocket.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Gangen | Optimale belasting (% van D) | ongeveer 14.6 |
| Gangen | Overmaat | 0 |
| Hoogtes | Snijdiepte | 5 |
| Contour benaderen / Contour verlaten | Insteek | Schroeflijn (Helix), radius 1 |

Adaptive en Offset rings bepalen de afstand tussen hun gangen met **Optimal load** x de gereedschapsdiameter, niet met een zijdelingse verplaatsing. Een MCP- of scriptaanroep die een `stepover` opgeeft voor 2D Adaptive, of voor een 2D of 3D Pocket op Adaptive of Offset rings, wordt geweigerd met een melding die deze bij naam noemt: stel `optimal_load` in (zijdelingse verplaatsing / gereedschapsdiameter, maximaal 0.5) en laat `stepover` weg. Een zijdelingse verplaatsing die door een eerdere aanroep is opgeslagen, wordt niet geweigerd.

Een insteek via een schroeflijn wordt vlak genoeg gehouden om de eerste omloop erna binnen de belastingslimiet van de planner te houden. Een steilere spoed wordt op die limiet gehouden, en de gereedschapsbaan vermeldt dat ("adaptive: helix pitch held at ... mm" (spoed van de schroeflijn vastgehouden)). Wanneer de limiet om meer windingen vraagt dan een schroeflijn kan posten, wordt de pocket geweigerd met een melding die deze bij naam noemt; gebruik een schuine insteek of insteken (plunge), of een dieper niveau.

De opruimgangen van de wervelfreesmethode (Trochoidal) van 2D en 3D Adaptive worden getoetst aan de ingrijpingslimiet. Als een opruimgang meer dan de limiet wegneemt, gaat de gang automatisch in stappen omlaag en toont de gereedschapsbaan een adviserende waarschuwing met naam.

Als **Entry positions (pre-drilled)** is ingeschakeld, kan het spiraalplan (Spiral) beginnen in een aangetoond geboord gat van een eerdere boorbewerking (Drill) in de opspanning; zie [Voorgeboorde insteek](#pre-drilled-entry).

**Method** kiest Spiral (spiraal) of Trochoidal (wervelfrezen). Trochoidal volgt de middellijnbanen van de pocket, inclusief parallelle vertakkingen rond eilanden, en ruimt daarna de hoeken op. Bij **Method = Trochoidal** verschijnen deze extra bedieningselementen:

| Tabblad | Instelling | Standaard |
|---|---|---|
| Gangen | Max. ingrijping | 90 graden; de voorwaartse stap wordt kleiner om deze limiet aan te houden |
| Gangen | Lusbreedte | Alle beschikbare ruimte; u kunt de strook die de lusmiddelpunten bestrijken optioneel begrenzen |
| Gangen | Retour | Auto: een microlift van 0.3 mm als de veiligheidsafstand dat toelaat, anders Retract (terugtrekken) |
| Gangen | Hoogte van de microlift | 0.3 mm wanneer Microlift is geselecteerd |
| Voedingen | Retouraanzet | Snijvoeding; u kunt optioneel een andere voeding opgeven |

Max engagement moet groter zijn dan 0 en mag maximaal 180 graden zijn. Een opgegeven lusbreedte moet positief zijn; het beschikbare kanaal begrenst de werkelijke breedte. Een microlift boven de veiligheidsafstand wordt geweigerd. Kies Retract (terugtrekken) wanneer de retour hoger moet gaan. Deze bedieningselementen gelden niet voor Spiral (spiraal).

**Pass starts at** (tabblad Passes) bepaalt waar elk niveau begint. Het is dezelfde optie als bij 2D Offset:

- **Auto** is het plan dat 2D Adaptive altijd heeft gefreesd.
- **Outside** begint aan de buitenrand van het gebied en werkt naar binnen. Waar het gebied voorbij de rand van het ruwe materiaal reikt en er ruimte is voor een ingang in de lucht, freest het adaptieve plan de strook vanuit de lucht naar binnen en eindigt het op de wand van het werkstuk. Waar dat niet zo is (bijvoorbeeld een Outside-insluiting die stopt waar het gereedschap het ruwe materiaal raakt, of een gesloten pocket), wordt het gebied met Offset-ringen vanaf de buitenrand naar binnen gefreesd, en de opmerkingen van de bewerking vermelden dat.
- **Inside** begint in het midden van een pocket zonder eilanden en groeit naar buiten tot aan de wand ervan (het adaptieve plan). Een gebied met eilanden of een werkstuk erin wordt gefreesd met Offset-ringen vanaf de wand van het eiland of werkstuk naar buiten, en de opmerkingen vermelden dat.

De methode voor wervelfrezen (Trochoidal) heeft geen ringvolgorde: deze weigert Inside en Outside.

**Do not touch** (tabblad Geometry, **Boundaries**): zoals bij 2D Offset, met beide methoden. 2D Adaptive plant één gebied voor alle niveaus, dus de uitsluitingszone ervan geldt voor elk niveau van de bodem tot aan de hoogte van de veiligheidsafstand. Naast een beschermd item dat lager is dan de bovenkant van de bewerking, laat het meer materiaal staan dan 2D Offset, dat per niveau uit de buurt blijft.

**Veelvoorkomende weigeringen:** zoals bij Pocket. Bij wervelfrezen (**Method = Trochoidal**): een andere **Pass starts at** dan Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Bovenaanzicht van concentrische offsetgangen in een pocket.](../../../operation-paths.svg#Offset2D)

**Voor:** het voorbewerken van een pocket in concentrische ringen vanaf de begrenzing naar binnen met een vaste zijdelingse verplaatsing. Kies dit in plaats van Adaptive wanneer een gelijkmatig offsetpatroon gewenst is in plaats van een constante belasting.

**Selecties:** zoals bij Pocket. **Instellingen:** Zijdelingse verplaatsing 3, Snijdiepte 5, Achter te laten materiaal 0, Ingang Schroeflijn radius 1.

Op een DXF-profiel gebruikt 2D Offset dezelfde selecties als 2D Pocket.

**Bekend probleem in 0.26.0:** **Inside** en **Outside** bij 2D Offset kunnen hellende lineaire gangen en liftbewegingen opleveren in plaats van de bedoelde vlakke ringen. Controleer deze banen vóór het postprocessen; gebruik **Auto** als dit gevolgen heeft voor de opgave. Deze release-opmerking geldt totdat een build met de oplossingen is uitgebracht.

**Pass starts at** (tabblad Passes) stelt in waar elk niveau begint:

- **Auto** freest de ringen van een gesloten pocket vanuit het midden van het gebied naar buiten. Dit is de volgorde waarin 2D Offset altijd heeft gefreesd. Rond een werkstuk kiest **Auto** Inside of Outside (zie hieronder).
- **Outside** begint aan de buitenrand van het gebied en werkt naar binnen. Elke ring ligt één zijdelingse verplaatsing verder naar binnen dan de vorige ring. De wand van het werkstuk komt als laatste. Bij een Outside-insluiting is de buitenrand de rand van het ruwe materiaal: elk niveau begint buiten het ruwe materiaal en eindigt op de wand van het werkstuk. Gebruik dit om gleuven over de volle breedte in het ruwe materiaal te voorkomen.
- **Inside** begint bij de wand van het werkstuk of eiland en werkt naar buiten. Elke ring volgt de wanden, en de buitenrand komt als laatste.
- Waar de verschoven ringen van twee lobben samenkomen, ontstaat niet langer een gang over de volle breedte.
- Sommige gangen gebruiken toch de volle breedte van het gereedschap. De gereedschapsbaan toont dan een **Pass start**-waarschuwing die het geval noemt:
  - **Outside** bij een gesloten pocket: de eerste ring loopt langs de wand van de pocket.
  - **Inside** bij een Outside-insluiting: de eerste ring loopt langs de wand van het werkstuk.
  - **Inside** rond een eiland: de eerste ring loopt langs de wand van het eiland.
  - Een plaats die smaller is dan het gereedschap plus één zijdelingse verplaatsing, of ruw materiaal dat vanaf de startrand niet wordt bereikt.
- Materiaal binnen een gat (de boring van een holle nok, het ruwe materiaal binnen een ringvormig werkstuk) begint vanaf zijn eigen rand. Bij **Inside** is er geen gat om vanuit te beginnen, dus wordt het vanuit het midden naar buiten gefreesd, zoals **Auto** het freest, en een opmerking vermeldt dat.
- Als de ringen vanaf de startzijde materiaal zouden laten staan, wordt dat gebied in plaats daarvan in de **Auto**-volgorde gefreesd, en een **Pass start**-waarschuwing vermeldt hoeveel oppervlak de ringen zouden hebben laten staan.

Waar het gebied rond een werkstuk loopt (een Outside-insluiting), frezen Auto, Inside en Outside dezelfde ringen. De ringen zijn evenwijdig verschoven contouren van het werkstuk, afgekapt op het gebied dat het middelpunt van het gereedschap kan bereiken. Waar de ringen van twee zijden van het werkstuk samenkomen, frezen opvulringen met een kleinere stap de strook ertussen. De keuze verandert alleen de startzijde en de ringvolgorde:

- **Inside** freest eerst de wand van het werkstuk en werkt naar buiten.
- **Outside** freest dezelfde ringen in de omgekeerde volgorde. De buitenrand komt eerst en de wand van het werkstuk als laatste. Geen enkele ring stopt op de wand van het werkstuk.
- **Auto** kiest Outside wanneer het ruwe materiaal bekend is en de buitenrand van het gebied rondom in de lucht ligt. In elk ander geval kiest het Inside.

Elke gang over de volle breedte van het gereedschap wordt bij de baan vermeld. Lees deze opmerkingen voordat u postprocest.

**Start** en **Exit** (groep Entry and exit) stellen in waar elk niveau binnenkomt en vertrekt. Klik op **Type X Y** en typ de X en Y van het model, of klik op **Pick start** of **Pick exit** en klik daarna in de viewport.

- De eerste ring van elk niveau begint op het punt ervan dat het dichtst bij het startpunt ligt. Daar gaat het insteken, een schroeflijn of een ramp omlaag. Een Arc-ingang gaat in de lucht buiten het ruwe materiaal omlaag, en de boog ervan sluit daar op de ring aan. **Pass starts at** bepaalt welke ring de eerste is.
- De laatste ring van elk niveau loopt door tot het punt ervan dat het dichtst bij het uitgangspunt ligt, en daar gaat het gereedschap omhoog.
- Een punt mag tot 1.5 gereedschapsdiameters van zijn ring liggen. Een punt dat verder weg ligt, of een ingang die daar niet past, wordt geweigerd met een melding die het bij naam noemt. Het punt wordt niet verplaatst.
- Een gekantelde (3+2) 2D Offset accepteert deze punten niet.

**Approach distance** (tabblad **Lead in / Lead out**, groep **Approach**) is van toepassing wanneer **Pass starts at** op **Inside** of **Outside** staat. Het is de afstand buiten de rand van het ruwe materiaal waarop het gereedschap in de lucht naar de snijdiepte omlaag gaat, voordat het naar binnen beweegt tot de eerste gang. De standaardwaarde is 2 mm, en nul is toegestaan. De rij is verborgen bij Auto. 2D Pocket en 2D Adaptive hebben dezelfde rij. Een wijziging van de waarde is één stap voor ongedaan maken, en het projectbestand bewaart de waarde. Agents stellen deze in als `links.approach.approach_distance` met `edit_operation` of `add_operation`. Een negatieve waarde wordt geweigerd met een melding die deze bij naam noemt: "the approach distance outside the stock must be zero or a positive length in mm" (de benaderingsafstand buiten het ruwe materiaal moet nul of een positieve lengte in mm zijn).

**Ringverbindingen in het vlak en benoemde liftbewegingen:** bij gangen met Waterline en Offset-ringen rond een werkstuk (bij 2D Offset, 2D Pocket en de ringterugvaloptie van 2D Adaptive) met **Pass starts at** ingesteld op **Inside**, **Outside** of **Auto**, blijven de ringen op diepte en worden ze in het snijvlak verbonden. Bij **Inside** en **Outside**, waar de rand van het ruwe materiaal dicht bij een gebogen wand van het werkstuk ligt, leest CamCraft de wand van het werkstuk als één wand (met een tolerantie van 10 um op de begrenzing, die verschillen door het benaderen van bogen met lijnstukken aan beide zijden opvangt) in plaats van kleine stukjes wand af te splitsen; dit voorkomt dat het gereedschap over het werkstuk heen naar kleine stukjes lift en daar in materiaal insteekt. CamCraft bewijst ofwel een rechte koorde met voeding door de lucht of door reeds gefreesd materiaal, ofwel een verplaatsing langs de rand van het gebied binnen de **Max stay-down distance** die niet over de volle breedte van het gereedschap freest. Het gereedschap gaat alleen omhoog wanneer geen verbinding in het vlak kan worden bewezen, volgens **Lead in / Lead out > Linking > Between passes**: het gaat omhoog naar de hoogte van de veiligheidsafstand wanneer **Between passes** op **Clearance plane** staat, of naar het vlak voor terugtrekken wanneer **Between passes** op **Retract plane** of **Keep down** staat. Liftbewegingen worden gegroepeerd op reden en vlak. Elke groep voegt één opmerking toe die het vlak (`the tool lifted to the clearance height` of `the tool lifted to the retract plane`), het aantal liftbewegingen, de positie van de eerste liftbeweging en de reden noemt (het verlaten van het vrije gebied, het raken van een werkstukhouder met Do not touch, het kruisen van een geplande gang, het frezen van onbewerkt ruw materiaal over de volle breedte van het gereedschap, het overschrijden van de maximale afstand om beneden te blijven, of geen gecertificeerd gebied). Gesloten pockets, Zigzag-rijen en Adaptive-spiralen behouden hun eerdere verbindingen.

**Boogingang in de lucht:** bij ringgangen rond een stuk met **Pass starts at** ingesteld op **Inside** of **Outside** (of **Auto** zodra dat is bepaald) geeft de keuze **Entry > Type = Arc** een **Arc**-ingang die in de lucht insteekt, op een afstand van gereedschapsradius plus **Approach distance** buiten het omhullende blok van het materiaal, met voeding omlaag gaat tot de snijdiepte, en in het snijvlak met een tangente G17-boog op de eerste ring beweegt. **Arc radius** is standaard de gereedschapsdiameter (`Auto`) en **Arc sweep** is standaard 90 graden (`Auto`, maximaal 90 graden); als de nominale radius niet past, probeert CamCraft tot vier opeenvolgende halveringen en voegt het een notitie toe wanneer het een kleinere radius gebruikt. De nominale radius en deze vier kleinere radii geven hoogstens vijf pogingen. Wanneer bij **Outside** met **Arc** geen ingang in de lucht past, weigert het genereren met een melding die het probleem noemt (`entry refused: no air room for an Outside entry...`), in plaats van terug te vallen op een schroeflijn of ramp; bij een nieuwe ingang op materiaal na een lift probeert het eerst een aanloop vanuit de lucht, daarna insteken op de bodem die op die diepte al gefreesd is, en weigert het met een melding die het probleem noemt als geen van beide past. De vrije ruimte wordt bepaald door het hele silhouet van het materiaal, gezien langs het gereedschap, dus een dunne flens van een materiaalmodel telt mee: 2D Offset, en een 2D Adaptive die terugvalt op zijn ringen, gaan daar nooit doorheen omlaag. Waar geen aanloop vanuit de lucht het stuk voorbij de flens bereikt, wordt het niveau geweigerd met een melding die dit noemt ("no air room for an Outside entry"). Een flens aan één kant die breder is dan de body wordt geweigerd voor **Outside**, en een 2D Offset op **Auto** bij zo'n flens weigert ook, zonder terug te vallen op Inside. Wanneer bij **Inside** met **Arc** geen ingang in de lucht past, gebruikt CamCraft een bij naam genoemde vervangende Helix of Ramp (adviserende waarschuwing `entry_stand_in`), of weigert het met een melding die het probleem noemt als geen van beide past.

**Waarschuwing voor vervangend insteken:** bij 2D Pocket en de andere bewerkingen met een reeks vlakke niveaus vervangt een axiaal insteken met de insteekvoeding de gekozen ingang (een schroeflijn, ramp of boog) wanneer die op een niveau niet past. De bewerking draagt dan één adviserende waarschuwing (`stand_in_dive` via MCP) die de niveaus telt en de eerste beweging noemt; de notities bij de gereedschapsbaan noemen waar elke insteking omlaag gaat. Voorheen vermeldden alleen de notities dit. Het posten wordt niet tegengehouden, omdat de freesbewerking nog steeds is geverifieerd. Gebruik een kleinere schroeflijnradius, ramphoek of boogradius, of een breder gebied, zodat de gekozen ingang past, en een gereedschap dat kan insteken als u de vervanging behoudt.

**Automatisch overschakelen naar Arc bij 2D Offset:** als u **Pass starts at** van **Auto** wijzigt in **Inside** of **Outside** terwijl **Entry > Type** nog de standaard **Helix** is, wordt **Entry** automatisch op **Arc** gezet wanneer u **Apply** of **Generate** kiest (één stap Ongedaan maken herstelt zowel **Auto** als **Helix**). Dezelfde omschakeling geldt bij MCP `add_operation` en `edit_operation` wanneer `"entry"` is weggelaten. CamCraft behoudt de door u gekozen ingang wanneer `"entry"` uitdrukkelijk in dezelfde MCP-aanroep is ingesteld, wanneer een bewerkingsrecept wordt toegepast, wanneer **Plunge** of **Ramp** al was gekozen, wanneer u terugschakelt naar **Auto**, of wanneer u **Helix** opnieuw selecteert nadat u naar **Inside** of **Outside** bent gegaan.

**Uitdrukkelijk gekozen Helix-, Ramp- of Plunge-ingang:** alle vier de ingangstypen (**Plunge**, **Ramp**, **Helix** en **Arc**) blijven selecteerbaar op **Lead in / Lead out > Entry > Type**. Wanneer **Pass starts at** op **Inside** of **Outside** staat en u **Helix**, **Ramp** of **Plunge** behoudt, voert CamCraft de gekozen ingang uit zoals gekozen (er is geen automatische terugval op een ramp bij een doodlopend gebied), toont het de aanbeveling voor Arc direct onder **Type** op de pagina **Lead in / Lead out** van **2D Offset**, en geeft het bij het genereren één niet-blokkerende adviserende waarschuwing (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Het posten wordt niet tegengehouden voor deze adviserende waarschuwing zodra de freesbewerking is geverifieerd.

**Do not touch** (tabblad Geometry, **Boundaries**): kies vlakken of randketens die moeten worden beschermd tegen elke gang, elk insteken, elke ramp, schroeflijn, keep-down- en ijlgangverbinding van de volledige gereedschapssamenstelling (spaangroeven, schacht en houder). **Clearance** stelt een extra 3D-afstand in boven op **Stock to leave**. Beschermde vlakken en randen blijven gemarkeerd in de viewport zolang de bewerking is geselecteerd.

**Niet-compatibele bestandswijziging:** beveiligde bewerkingen vereisen projectbestandsindeling versie 73. Een oudere build die alleen versie 72 of eerder ondersteunt, weigert het nieuwere bestand. Die kan het niet openen en daarbij de beveiliging negeren. Oudere projecten worden geladen zonder beveiligde selecties. Bewaar een oudere kopie als u naar een oudere build moet terugkeren.

**Veelvoorkomende weigeringen:** zoals bij Pocket; een item kiezen dat al in de bewerkingsselectie of de Include-begrenzing van de bewerking zit; of geen veilige ruimte om te frezen overlaten rond een beschermd item.

## Gleuf

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Bovenaanzicht van rechte gangen tussen de eindpunten van de gleuf.](../../../operation-paths.svg#Slot)

**Voor:** een rechte gleuf met een opgegeven breedte tussen twee punten. De gleuf wordt ingetypt of overgenomen uit geschikte gekozen gleufgeometrie; **Detect pockets / slots** kan er een maken langs de hartlijn van een herkende gleuf.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometrie | Gleufbreedte | 4 |
| Geometrie | Verlengen voorbij A / Verlengen voorbij B | 0 / 0 |
| Geometrie | Bodemradius | 0 (vlakke bodem) |
| Gangen | Zijdelingse aanzet / Over te houden materiaal | 3 / 0 |
| Gangen | Gang begint bij | Auto (vast) |
| Hoogtes | Snijdiepte | 5 |
| Contour benaderen / Contour verlaten | Insteek | Insteken (Plunge), radius schroeflijn 1 |

Gleuf maakt op elke diepte één doorlopende gang. Deze volgt de hartlijn wanneer de snijbreedte gelijk is aan de gereedschapsdiameter. Een bredere gang verbindt de rijen en eindigt met een ronde langs de wanden.

**Gebogen hartlijn uit een DXF-profiel.** Kies één open keten van lijnen en tangente bogen. De uiteinden van de gleuf worden overgenomen uit de uiteinden van de keten, en de ingetypte breedte blijft gelden. Gleuf en Gleuf met wervelfrezen volgen de keten, en het te bewerken gebied is het kanaal dat de breedte erlangs bestrijkt. Deze gevallen worden geweigerd met een melding die het probleem noemt: een scherpe hoek in de keten ("the picked centerline has a sharp corner"), een boog die krapper is dan de halve gleufbreedte ("the picked centerline bends at a radius of ..."), en een gleuf die smaller is dan het gereedschap. Op een gebogen hartlijn zijn verlengingen aan de uiteinden, een ronde bodem, gekozen begin- of uitgangspunten, een voorgeboorde ingang en boogbochten aan de rij-uiteinden nog niet beschikbaar. In een bocht kan Gleuf met wervelfrezen lussen weigeren die het hele kanaal vullen ("the centre line turns too tightly for loops this wide"): stel een lusbreedte in die iets kleiner is dan het kanaal.

Schakel op **Passes** de optie **Arc turns at row ends** in om de hoeken af te ronden waar de rijen van de gleuf op elkaar aansluiten. **Arc radius = tool radius** is de automatische instelling. Schakel deze uit om een **Arc radius** in te voeren. Een gleuf met één rij heeft geen bocht om af te ronden. Lees bij bredere gleuven de notities bij de baan over materiaal dat door het afronden blijft staan.

Bij Face, 2D Contour en Gleuf zijn boogbochten standaard uitgeschakeld. Een uitdrukkelijk opgegeven radius moet minstens 0.01 mm en hoogstens de gereedschapsradius zijn.

De velden A en B staan in een eigen sectie **Manual** op het tabblad Geometry; Gleufbreedte en de rijen voor verlenging staan daarbuiten. Zolang het tabblad Geometry van de bewerking open is, niets is gekozen en Properties zichtbaar is, markeert de viewport A en B met kruisjes en tekent hij de lijn ertussen. De markeringen volgen elke wijziging voordat u Apply kiest. Ze dienen alleen voor weergave; de vastgelegde wijziging is de parameterwijziging die ongedaan kan worden gemaakt.

**Controle van breedte en toegave bij het wijzigen:** als u **Slot width**, **Stock to leave** of **Floor radius** wijzigt, wordt bij het vastleggen van de wijziging (in de app bij **Apply** en via MCP `edit_operation`) gecontroleerd of het gereedschap past, en blijft het document ongewijzigd als het gereedschap niet kan passen. De beschikbare ruimte is `width - 2 * stock_to_leave`; een gang op de hartlijn over de volle breedte, waarbij de gereedschapsdiameter gelijk is aan die ruimte, is toegestaan, en elk breder gereedschap wordt geweigerd met een melding die het probleem noemt (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, of `no tool fits - make the stock to leave smaller` wanneer `width - 2 * stock_to_leave <= 0`). Het wijzigen van niet-verwante velden, zoals voedingen of hoogten, op een bestaande smalle gleuf lukt nog steeds, zodat oudere bewerkingen bewerkbaar blijven.

**Veelvoorkomende weigeringen:** "slot is narrower than the tool" (gleuf is smaller dan het gereedschap); "slot width must be positive" (gleufbreedte moet positief zijn); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (het gereedschap is te breed voor de gleuf: kies een kleiner gereedschap).

**Floor radius** maakt een gleuf met ronde bodem (een radiusgroef), gefreesd met een kogelvingerfrees. Nul geeft een vlakke bodem. Bottom Z is het laagste punt van de ronde bodem: de punt van de kogel bereikt dit op de hartlijn, en het middelpunt van de kogel ligt één kogelradius erboven. Een bodemradius die gelijk is aan de kogelradius geeft op elke diepte één gang langs de hartlijn. Een grotere bodemradius geeft rijen die niet verder uit elkaar liggen dan de **Stepover**. Eén rij ligt altijd op de hartlijn, en de rijen aan de twee kanten zijn elkaars spiegelbeeld. Elke rij wordt gefreesd tot de diepte waar de kogel de bodem raakt, en tussen de rijen gaat het gereedschap omhoog tot de hoogte van de veiligheidsafstand. Een kleinere zijdelingse aanzet laat lagere ribbels op de bodem achter. **Stock to leave** blijft staan op de wanden en op de ronde bodem, loodrecht op de bodem gemeten.

Aan de twee uiteinden loopt elke rij op volle diepte door tot de ronde eindwand. De ronde dwarsdoorsnede loopt daarom door tot de eindwand: het uiteinde van de bodem is geen omwentelingsvorm (bolvorm). Gebruik een 3D-bewerking als het stuk een bolvormig uiteinde nodig heeft.

Geweigerd met een melding die het probleem noemt: een kogelvingerfrees op een vlakke bodem (de hoeken van de bodem blijven onbewerkt), een vlakke vingerfrees of torusfrees op een ronde bodem, een bodemradius die kleiner is dan de kogelradius, een bodemradius die kleiner is dan de halve gleufbreedte, en een gleuf die te ondiep is voor zijn ronde bodem.

Met **Entry positions (pre-drilled)** ingeschakeld steekt een gleufbewerking in via een gat waarvan een eerdere boorbewerking in dezelfde opspanning aantoont dat het open is; anders blijft de ingangsmethode gelden die u hebt gevraagd, en een opmerking meldt waarom. Zie [Voorgeboorde ingang](#pre-drilled-entry).

**Extend past A** en **Extend past B** laten de gang voorbij elk uiteinde doorlopen, in de lengterichting van de gleuf. De waarden moeten eindig en niet-negatief zijn. Verlengingen doorlopen nog steeds de controles van het stuk. Een verlenging tot in materiaal dat behouden moet blijven, verhindert het posten.

## Gleuf wervelfrezen

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Bovenaanzicht van overlappende lussen die langs een gleuf vorderen.](../../../operation-paths.svg#TrochoidalSlot)

**Voor:** een gleuf die breder is dan het gereedschap, leeggefreesd met kleine lusvormige gangen die de ingrijping van het gereedschap laag houden. Kies deze bewerking in plaats van Gleuf in hard materiaal, of wanneer een gang over de volle gleufbreedte het gereedschap zou overbelasten.

**Geometrie:** ingetypt zoals bij Gleuf.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Gleufbreedte | 16 |
| Geometrie | Lusbreedte | Alle ruimte (de breedte min het gereedschap) |
| Hoogtes | Snijdiepte | 5 |
| Gangen | Voorwaartse stap | 1 |
| Gangen | Max. ingrijping | 90 graden |
| Gangen | Retour | Microlift, hoogte 0.3 (of terugtrekken) |
| Gangen | Afvlakradius | 1 |
| Gangen | Gang begint bij | Auto (vast) |
| Voedingen | Retouraanzet | 2 x de snijvoeding |

Op elke diepte maakt het gereedschap een ingangsboring en freest het overlappende lussen langs de gleuf. Een Microlift-teruggang volgt de zojuist gefreesde boog opnieuw, op een iets hogere Z. Het frezen vordert in deze volgorde, zodat elke lus begint vanuit materiaal dat door de voorgaande gang is verwijderd.

**De langste voorwaartse stap.** Tussen twee lussen blijft een kleine ribbel op de wand staan, en de opening van de ingangsboring naar de eerste lus is nog breder: in een breed kanaal is die breder dan één gereedschapsradius. De bewerking weigert een voorwaartse stap waarvan de ribbels hoger zijn dan 6.7 % van de gereedschapsdiameter (0.67 mm voor een gereedschap van 10 mm) en noemt de langste stap die past. Een stap van één gereedschapsradius past in een smal kanaal; een breed kanaal heeft een kortere stap nodig, en in een zeer breed kanaal past geen enkele voorwaartse stap - de weigering noemt een groter gereedschap, of een Pocket of een Adaptive. De standaardlimiet voor de ingrijping van 90 graden kort een langere stap af. Een opmerking noemt de ribbel wanneer een nabewerkende contour de moeite waard is.

**Veelvoorkomende weigeringen:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (het kanaal is te smal om het gereedschap er lussen in te laten maken; frees het als een gewone gleuf); "a loop width of ... leaves the channel" (de lusbreedte komt buiten het kanaal); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (de voorwaartse stap laat stroken achter die het gereedschap niet kan bereiken; bij een zeer breed kanaal houdt geen enkele voorwaartse stap stand en frezen een groter gereedschap, een Pocket of een Adaptive het); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (de microlift zou de teruggang met voeding boven het vlak op veiligheidsafstand brengen; gebruik de teruggang met terugtrekken om hoger te springen).

<a id="slot-undercut"></a>

## Gleuf met achtersnijding

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Doorsnede van de frees die buiten de wand omlaag gaat, onder het dak zijwaarts met voeding beweegt en weer terug naar buiten gaat.](../../../operation-paths.svg#SlotUndercut)

**Voor:** het deel van een gleuf dat onderaan breder is dan aan de opening: een T-gleuf, een spiebaan, een zwaluwstaart, een ronde groef met achtersnijding. De kop van de frees is breder dan de hals, dus de frees kan niet van bovenaf in de gleuf zakken. De frees gaat buiten de wand omlaag, gaat op diepte met voeding zijwaarts de gleuf in, maakt daar alle gangen, gaat langs dezelfde weg met voeding weer naar buiten en pas dan omhoog.

**Gereedschap:** een T-gleuffrees, spiebaanfrees, zwaluwstaartfrees of lollyfrees. In de gereedschapsbibliotheek is de diameter die van de kop, is de spaangroeflengte de hoogte van de kop, en zijn de diameter en lengte van de schacht die van de hals. De tiphoek van een zwaluwstaartfrees is de hoek tussen het ondervlak en de schuine zijkant (60 voor een zwaluwstaart van 60 graden). De spaangroeflengte van een lollyfrees loopt tot waar de hals de kogel verlaat.

**Geometrie:** ingetypt. A en B zijn de uiteinden van de hartlijn van de gleuf. Welving 0 is een rechte gleuf; elke andere waarde maakt van de hartlijn een boog van A naar B (de tangens van een kwart van de booghoek, positief linksom).

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | A / B | (-20, 0) / (20, 0) |
| Geometrie | Welving | 0 (recht) |
| Geometrie | Breedte van de achtersnijding | 20 |
| Geometrie | Aanloop bij de ingang | 15 |
| Geometrie | Breedte van de halsgleuf | 0 (niets boven de hals) |
| Hoogtes | Bottom Z | de bodem van de achtersnijding (de tip van de frees) |
| Gangen | Zijdelingse verplaatsing | 3 |

De breedte van de achtersnijding wordt gemeten op het breedste punt van de frees: de buitenrand van een T-gleuffrees of spiebaanfrees, het buitenste hoekpunt aan de tip van een zwaluwstaartfrees, de evenaar van een lollyfrees. De eerste gang loopt over de hartlijn. Elk volgend paar gangen verbreedt de achtersnijding met de zijdelingse aanzet.

**De grootste zijdelingse aanzet.** Slot Undercut weigert een zijdelingse aanzet die een strook tussen twee gangen achterlaat. Een T-gleuffrees of spiebaanfrees maakt zijn vlakke deel op de bodem vrij: de kopdiameter min tweemaal de afrondingsstraal, zodat een frees van 10 mm met een afrondingsstraal van 1 mm hoogstens 8 mm aankan. Een zwaluwstaartfrees maakt het smalle einde van zijn kop vrij: een zwaluwstaartfrees van 20 mm en 60 graden met een 5 mm hoge kop kan hoogstens 14.226 mm aan. Een lollyfrees kan hoogstens zijn kogeldiameter aan; de kogel laat ribbels op de bodem achter, en een opmerking noemt ze wanneer ze hoog zijn. Een gleuf die te smal is voor een strook, accepteert elke zijdelingse aanzet.

De aanloop bij de ingang is de afstand vanaf A, terug langs de lijn van de gleuf, tot het punt waar de frees omlaag en weer omhoog gaat. Leg dat punt buiten het ruwe materiaal, of in een pocket die een eerdere bewerking heeft gefreesd.

Frees eerst de gleuf voor de hals, met een gleufbewerking, en geef de breedte ervan op als breedte van de halsgleuf. Een zwaluwstaart of een spiebaan die aan de bovenkant open is, heeft geen halsgleuf nodig.

**Controles die het posten tegenhouden:** een Z-beweging terwijl er materiaal in of boven de kop van de frees staat ("moves the undercut cutter in Z with material in or over its head": verplaatst de achtersnijdingsfrees in Z met materiaal in of boven de kop); de hals of de houder in materiaal boven de kop ("shank/ holder ... collides with the uncut stock": schacht of houder botst met het onbewerkte materiaal), wat het gevolg is van een ontbrekende of te smalle halsgleuf; de kop of de hals binnen in het stuk.

**Veelvoorkomende weigeringen:** "entry slot ... mm is too narrow for the ... mm cutter neck" (de ingangsgleuf is te smal voor de hals van de frees); "undercut width ... mm is narrower than the ... mm cutter head" (de breedte van de achtersnijding is kleiner dan de kop van de frees); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (de zijdelingse aanzet laat stroken achter die het gereedschap niet kan bereiken); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut werkt met een T-gleuffrees, spiebaanfrees, zwaluwstaartfrees of lollyfrees).

**Simulatie:** de weergave van het ruwe materiaal verwijdert de werkelijke vorm van de kop en de hals, zodat de achtersnijding onder haar dak zichtbaar is. De programmacontrole die vóór het posten wordt uitgevoerd, leest het ruwe materiaal van bovenaf en laat het materiaal bij een achtersnijding zoals het was; de bovenstaande controles beoordelen in plaats daarvan de achtersnijding.

## Trace

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Bovenaanzicht van een hartlijnbaan die een geselecteerde keten volgt.](../../../operation-paths.svg#Trace)

**Voor:** het midden van het gereedschap op een bepaalde diepte precies langs geselecteerde randen laten lopen: groeven, kraslijnen, frezen langs een keten. Er wordt geen gereedschapscorrectie toegepast, dus elke frees of een kegelvormig gereedschap kan worden gebruikt.

**Selecties:** randketens, open of gesloten. **Instellingen:** Top Z, Bottom Z en snijdiepte 5 op Heights, voedingen op Feeds. Er is geen tabblad Passes. **Veelvoorkomende weigering:** "empty trace region" (leeg tracegebied) wanneer niets bruikbaars is geselecteerd.

Om het ruwe materiaal te markeren zonder 3D-stuk, plaatst u een schets op het ruwe materiaal en selecteert u het profiel, afzonderlijke ketens of een laag. Trace en Engrave volgen open en gesloten ketens en behouden cirkelbogen. Het gereedschap gaat tussen afzonderlijke halen omhoog. De verificatie controleert de markering ten opzichte van het ruwe materiaal en kan het posten verhinderen als de bewerking onveilig is.

**Do not touch** op **Geometry > Boundary > Boundaries** beschermt modelvlakken of randketens. Kies **Pick protected**, rond het selecteren af en kies **Apply**. Trace splitst de gangen rond beschermde items en controleert ingangen, het omhooggaan en ijlgangverbindingen ten opzichte van het volledige gereedschapssamenstel. **Clearance** voegt extra afstand toe; een volledig geblokkeerde gang wordt geweigerd met een melding die het item bij naam noemt. De weigering noemt elk beschermd item dat het gereedschap raakt, niet alleen het eerste, zodat u ze allemaal in één keer kunt oplossen. Neem niet hetzelfde item op in zowel de selectie voor bewerking als de selectie voor bescherming.

Trace heeft een **Start point** en een **Exit point**, ingetypt in model-X en -Y (dezelfde rijen als bij 2D Contour) of ingesteld via MCP `edit_operation`. De lus die het dichtst bij het startpunt ligt, wordt het eerst gevolgd, vanaf de plaats waar het punt erop aansluit; de lus die het dichtst bij het uitgangspunt ligt, wordt het laatst gevolgd en stopt waar het uitgangspunt erop aansluit. Een selectie verplaatst alleen de startpunten van gesloten lussen en de volgorde van de lussen, dus er wordt hetzelfde gefreesd als zonder selecties. Een selectie wordt geweigerd, met een melding die haar bij naam noemt, wanneer ze buiten bereik ligt (meer dan 1.5 gereedschapsdiameters van een lus), wanneer ze even ver van twee plaatsen ligt, wanneer één gesloten lus niet zowel de start als de uitgang kan bevatten, en bij een gekantelde Trace of een die uit een schets is geselecteerd.

## Engrave

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Bovenaanzicht van een graveerbaan die de hartlijn van de markering volgt.](../../../operation-paths.svg#Engrave)

**Voor:** dezelfde beweging over de hartlijn als Trace, maar met een eigen naam voor het graveren van tekst en markeringen met een V-frees. Kies Engrave wanneer het om markeren gaat, Trace wanneer het een functionele groef is; de baan is dezelfde.

**Selecties en instellingen:** zoals bij Trace.

**Do not touch** op **Geometry > Boundary > Boundaries** geldt ook voor Engrave. Selecteer beschermde modelvlakken of randketens en stel **Clearance** in zoals bij Trace. De baan laat openingen rond deze items en houdt de spaangroeven, schacht en houder ervan vrij, ook bij ingangen, het omhooggaan en ijlgangverbindingen. Een gang zonder veilige ruimte wordt geweigerd. Kies **Apply** om de selecties vast te leggen.

Engrave heeft het **Start point** en **Exit point** van Trace, met hetzelfde bereik van 1.5 gereedschapsdiameters en dezelfde weigeringen: de lus die het dichtst bij het startpunt ligt, wordt het eerst gefreesd, vanaf de plaats waar het punt erop aansluit, en de lus die het dichtst bij het uitgangspunt ligt, wordt het laatst gefreesd. Een selectie wordt in elk van deze gevallen geweigerd: samen met **Do not touch**-items, bij een Engrave van schetslijnen, of bij een gekantelde (3+2) Engrave. De melding noemt de selectie dan bij naam; de selectie wordt niet stilzwijgend weggelaten. Zonder selectie blijft de baan ongewijzigd.

<a id="typed-text"></a>

### Ingetypte tekst

Om een stuknummer of een label te graveren, typt u het op de pagina Engrave. Kies in de lijst **Source** de optie **New text…**. Onder de rij Source wordt een formulier geopend: de tekst, de hoofdletterhoogte, de letterafstand, X en Y op het ruwe materiaal en de hoek. **Pick on stock** vult X en Y in vanaf een punt op de bovenkant van het ruwe materiaal. **Engrave this text** plaatst de tekst als profiel op de bovenkant van het ruwe materiaal en maakt het tot de Source van deze bewerking, in één stap die u ongedaan kunt maken.

Het formulier weigert dezelfde invoer als de pagina Stock en benoemt elk geval: een lege tekst, een teken zonder glyph (ook kleine letters), een hoogte of afstand buiten de grenzen, of geen ruw materiaal. Een geweigerde tekst blijft in het formulier staan, zodat u hem kunt corrigeren.

Met een getypte tekst als Source wijzigt **Update text** dat profiel in één stap die u ongedaan kunt maken. Bij een nieuwe plaats wordt het profiel verplaatst; bij een nieuwe tekst, hoogte of letterafstand wordt het profiel opnieuw gemaakt onder dezelfde naam. Het profiel is een gewoon profiel van het ruwe materiaal: het staat onder **Stock → Profiles**, en ook een andere bewerking kan het gebruiken. Een update wijzigt het voor elke bewerking die het gebruikt, en die moeten opnieuw worden gegenereerd. **Close text** sluit het formulier; **Edit text** opent het weer. Het formulier kent de waarden van een tekst die in deze sessie is gemaakt; kies **New text…** om een nieuwe te maken nadat een project opnieuw is geopend.

## V-Carve

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Bovenaanzicht van de punt van de V-frees die de hartlijn van een geselecteerde omtrek volgt.](../../../operation-paths.svg#VCarve)

**Voor:** het frezen van letters, logo's en andere gesloten vormen met de kegel van een V-frees. De punt volgt de hartlijn van elke geselecteerde omtrek en gaat zo diep als de vorm op die plaats breed is, zodat de kegel de twee wanden tegelijk raakt. Kies deze bewerking in plaats van Engrave wanneer de vorm een breedte heeft en niet alleen uit een lijn bestaat.

De hartlijn is de **mediale as**: de middelpunten van cirkels die binnen de omtrek passen en de wanden ervan raken. Hun plaatselijke straal en de tophoek van de V-frees bepalen de diepte van de punt onder Top Z. Een V-frees van 90 graden in een rechte lijn van 2 mm breed heeft bijvoorbeeld ongeveer 1 mm diepte nodig (de baan houdt een kleine overmaat op de wand); een smallere lijn loopt omhoog naar de oppervlakte. **Bottom Z** op **Heights** begrenst die diepte. Als Bottom Z slechts 0.5 mm onder Top Z ligt, houdt deze lijn een niet-geruimde bodem, tenzij **Flat clearing** op **Passes** is ingeschakeld. Selecteer gesloten omtrekken en een V-frees; de onderstaande weigeringen voor het gereedschap en een ontbrekende hoogte noemen wat moet worden gecorrigeerd.

**Gereedschap:** een afschuinfrees (V-frees). De tophoek bepaalt de kegel, en de spaangroef moet lang genoeg zijn voor de diepste gang.

**Selecties:** gesloten omtrekken. De V-frees verspaant binnen deze omtrekken.

Met een heel model als bron snijdt de V-frees binnen de omtrek die het model op Top Z heeft. Gebruik hiervoor een model van alleen de letters, met elk gat van een letter (zoals in een O) open tot aan de onderkant van het model. Een stuk waarin de letters zijn gegraveerd, of dat naast de omtrek een lager gelegen plat vlak heeft, wordt geweigerd: het graveren zou in het afgewerkte bovenvlak snijden. Kies in plaats daarvan de randen van de gravure.

Met het uitgangsmateriaal als bron snijdt de V-frees binnen de omtrek van het uitgangsmateriaal. Een uitgangsmateriaal dat zo'n stuk bevat, wordt ook geweigerd wanneer het graveren diep genoeg gaat om het stuk te bereiken. Hetzelfde geldt voor een stuk met een schuin of rond vlak boven Bottom. De melding noemt het stuk. Om alleen het uitgangsmateriaal boven het stuk te graveren, stelt u Bottom boven het stuk in.

Een selectie op het uitgangsmateriaal, bijvoorbeeld het bovenvlak, volgt dezelfde regel wanneer het geselecteerde gebied het bovenvlak van zo'n stuk bedekt, ook van een geselecteerd stuk naast het uitgangsmateriaal. De randen van de gravure en de achtergrond rond verhoogde letters worden gegraveerd. Stel Bottom in op de bodem van de gravure, of op de achtergrond: een diepere Bottom wordt geweigerd. De V-frees moet ook de wanden van de gravure kunnen volgen. Wanneer een wand vlakker is dan het vrijloopvlak van de V-frees, of wanneer een steil vlak in de geselecteerde uitsparing staat, wordt de V-Carve geweigerd en geeft de melding de snijdiepte. Een V-frees met een grotere hoek kan een vlakkere wand volgen. Waar twee wanden samenkomen in een hoek van het stuk die in de gravure wijst, moeten ze steiler zijn dan het vrijloopvlak. Stel Top in op de hoogte van het stuk naast de geselecteerde omtrek: wanneer het stuk daar hoger is dan Top, snijdt het vrijloopvlak van de V-frees erin en wordt de V-Carve geweigerd.

Het raster van het model, of van een stuk in het uitgangsmateriaal, moet aangeven welke kant ervan buiten is. Een body met facetten die in beide richtingen zijn gewikkeld, of met een open schaal, wordt geweigerd, omdat een gravure erin kan worden gemist. Een opening in het raster die breder is dan 0.005 mm maakt een open schaal. Een model met een gesloten holle ruimte boven Bottom wordt ook geweigerd. Repareer het raster of exporteer het model opnieuw, of kies de randen van de gravure. Hetzelfde geldt voor een selectie op het uitgangsmateriaal die het bovenvlak van zo'n stuk bedekt.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Top Z | de bovenkant van het model (de startdiepte) |
| Hoogtes | Bottom Z | 2 onder Top Z (de maximale diepte van de punt) |
| Hoogtes | Snijdiepte | 5 |
| Gangen | Vlak ruimen | uit |
| Gangen | Zijdelingse aanzet op de bodem | 0.25 (alleen getoond wanneer vlak ruimen aan staat) |

Waar de vorm op de maximale diepte breder is dan de kegel, stopt de punt op Bottom Z. Vlak ruimen freest die bodem dan vlak met de zijdelingse aanzet voor de bodem; als het uit staat, houden de brede plaatsen het materiaal dat de kegel niet bereikt.

**De grootste zijdelingse aanzet op de bodem.** Het vlak uitruimen weigert een zijdelingse aanzet op de bodem die een rib van de volle diepte kan achterlaten. De grens is de helft van de breedte die de kegel op de maximale diepte snijdt: een V-frees van 90 graden, 2 mm diep, kan hoogstens 1.990 mm aan. De scherpe punt laat bij elke zijdelingse aanzet kleine ribbels achter; een opmerking noemt ze wanneer ze hoog zijn.

**Veelvoorkomende weigeringen:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)"; "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve"; "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)"; "V-Carve needs Top of Part Z: set the height"; "this model has a flat floor ... mm under Top beside that outline"; "this model closes a hole of that outline under Top"; "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" of "that is wound inside-out" (ook een gesloten holle ruimte boven Bottom of Part Z: stel Bottom erboven in); "the picked recess has a steep finished face that the V-bit cannot follow"; "this part stands over Top of Part Z beside the picked area".

<a id="2d-chamfer"></a>

## 2D-afschuining

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Doorsnede van de kegel van het gereedschap voor de afschuining, liggend langs het vlak van de afschuining.](../../../operation-paths.svg#Chamfer2D)

**Voor:** het breken van een bovenrand met een afschuinfrees in één gang: de kegel van het gereedschap ligt op het vlak van de afschuining. Kies deze bewerking in plaats van Afbramen (Deburr) voor een afschuining met een opgegeven breedte op 2D-randen.

**Selecties:** de randen of vlakken waarvan de bovenrand de afschuining krijgt. Vereist een kegelvormig gereedschap (voor een afschuining) waarvan de kegel bij de hoek past.

Een rechtopstaande 2D-afschuining op gesloten lussen met een tipverschuiving van nul accepteert een **Start point** en een **Exit point**, op de pagina van de bewerking en via MCP. Elke lus wordt nog steeds in een volledige omloop in zijn eigen richting gefreesd, met het in- en uitlopen op de geselecteerde naad. Wanneer de twee selecties op verschillende lussen terechtkomen, wordt de startlus als eerste gefreesd en de uitlooplus als laatste. Twee afzonderlijke plaatsen op één lus, open of gemengde doorlopen, invoer uit een schets, een gekanteld gereedschap en een tipverschuiving worden geweigerd met een melding die ze bij naam noemt.

Bij een rechtopstaande opspanning met ruw materiaal kunnen een geplaatst DXF-profiel of geselecteerde gesloten schetsketens de bewerking aansturen zonder model van het stuk. **Auto** leest de nesting binnen elk profiel: buitenste lussen zijn randen van een nok en gaten zijn randen van een boring. **Inside** en **Outside** gebruiken de opgegeven materiaalzijde. Elke geselecteerde keten moet gesloten zijn en op het raster van 0.000001 mm een niet-leeg gebied behouden. Bij een open of op het raster ingeklapte keten wordt de hele selectie geweigerd, met een melding die de keten bij naam noemt, in plaats van dat de keten stilzwijgend verdwijnt naast een andere keten.

Een schets geeft geen toestemming om in een te behouden stuk te snijden. De bestaande controles van kegel, bereik, tipverschuiving, veiligheidsafstand en post gelden. Cirkelvormige schetsketens gebruiken het passend maken van bogen in XY, begrensd door de tolerantie, en kunnen G2/G3 posten; rechte zijden blijven lineair. Voordat er een baan wordt gegenereerd, wordt elk geselecteerd paar bij alle tipverschuivingen en materiaalzijden gecontroleerd. Samenvallende ketens, strijdige bemonsterde begrenzingen en ingesloten ketens die een rand delen, worden geweigerd met vermelding van beide namen. Een andere zijde kiezen omzeilt de controle niet.

De controle gebruikt de bemonsterde, op het raster afgeronde omtrekken, niet de exacte relaties tussen de oorspronkelijke krommen. Een samenhangende begrenzing die ergens strikt buiten een ander gebied ligt en elders verder dan de paartoegave daarbinnen, wordt geweigerd, ook als de booleaanse opschoning het dunne uitgeknipte gebied ervan verliest. De bestaande controles op snijdingsdiepte en op indringing naar binnen gelden ook. Ongeldige of overlopende gecontroleerde rasterberekeningen leiden tot weigering met een melding bij naam.

De paartoegave telt de werkelijke koordefouten van beide ketens, de rekenmarges voor de plaatsing en 0.000016 mm voor rastereffecten bij elkaar op. De gevraagde koordefout is 0.0001 tot 0.0005 mm, maar door de limiet van 1,024 (duizendvierentwintig) stappen kan de werkelijke fout van een grote boog groter zijn. Bij tolerantie 0.01 hebben gelijke R4-cirkels een toegave van ongeveer 0.001012884 mm; gelijke R200-cirkels van ongeveer 0.001898476 mm. Sommige kruisingen kleiner dan de toegave worden nog steeds geaccepteerd; niet elke overlapping wordt gevonden.

Raken en strikte nesting worden niet in alle gevallen geaccepteerd. In het bijzonder:

- R4-cirkels die elkaar 0.0001 mm overlappen, kunnen gescheiden bemonsteringspunten hebben en worden gepost.
- Een vorm die binnen een andere is getekend, die deze raakt of met een zeer kleine spleet, kan worden geweigerd wanneer het bemonsteren van een ondersteund krommetype tot rechte segmenten de omtrekken al vóór de afronding op het raster laat kruisen. Bij tolerantie 0.01 mm hebben R4 op `(0,0)` en R2 op `(1.19994,1.59992)` een getekende spleet van 0.0001 mm, maar hun bemonsterde omtrekken kruisen toch en worden geweigerd. Er wordt geen grootste spleet toegezegd en ook niet gegarandeerd dat elke grotere spleet werkt; grote krommen aan de limiet van 1,024 (duizendvierentwintig) stappen kunnen grotere bemonsteringsfouten hebben.
- Zeer kleine werkelijke rakingen van rechte randen kunnen bij het afronden samenvallende rasterbegrenzingen geven en worden geweigerd.
- Een vorm met rechte zijden kan **zoals getekend** een andere vorm van binnenuit raken of een positieve spleet hebben die kleiner is dan het raster, en na afronding gedeeltelijk buiten komen te liggen. Als diezelfde samenhangende omtrek verder dan de toegave naar binnen reikt, wordt deze geweigerd. Een kleine getekende spleet kan verloren gaan; er wordt geen exacte grootste verloren spleet opgegeven en geen garantie voor elke raking of geneste vorm. Dit betreft de afronding op het raster, los van het bemonsteren van krommen. Rakingen die alleen aan de buitenkant liggen en een bemonsterde vorm die na afronding binnen blijft, worden door deze afrondingsbeperking niet nieuw geweigerd.

De rastertestgevallen met rechte wand, met binnenblijvende schuine rand, met gescheiden vormen en met geneste vormen kunnen worden gegenereerd en gepost. De testgevallen met boog en schuine wand worden ook gepost bij de standaard verbindingstolerantie en bij 0.00001 mm. Een testgeval met een inwendige cirkelraking in een asrichting wordt gegenereerd, maar de bestaande bevinding "cross in XY at shared depth" blokkeert het posten ervan. Een schuine lijn aan de binnenkant die niet op het raster ligt en een inwendige cirkelraking in een niet-bemonsterde richting worden geweigerd. Dit zijn specifieke testgevallen, geen toezegging voor elke tekening met dezelfde algemene beschrijving. Controleer de weigering met naam en de gegenereerde beweging; genereren alleen garandeert niet dat er mag worden gepost.

Bij een tipverschuiving die niet nul is, wordt een verschoven baan die een naburige geselecteerde baan overlapt, ook geweigerd met de naam van de keten; de bestaande controle van de veiligheidsafstand wordt niet versoepeld door de toegave voor de bemonstering. De bestaande test van de verschuivingsband heeft ook een rasterbeperking: een overlapping of spleet tussen banden die kleiner is dan het raster, kan bij het afronden verdwijnen. Voor wanden op X=0 en X=2 en een minimale kegelstraal van 1.0000002 mm ligt een ideale bandoverlapping van 0.0000004 mm onder dat raster. De nieuwe selectiecontrole verandert deze bestaande beperking niet. Laat de instellingen van **Boundary** op hun standaardwaarden staan: de kegel van een afschuining ligt op de geselecteerde wand, dus de baan ervan kan niet worden verschoven of afgeknipt. Deze bestaande weigering geldt zowel voor modelbronnen als voor schetsbronnen; selecteer in plaats daarvan andere ketens.

Geef via MCP de naam van het profiel op als de bron van `add_operation`, of gebruik `list_features` en `set_operation_geometry` om de keten- of laag-ID's ervan te selecteren. Zijde en richting blijven parameters van de bewerking. Genereer en verifieer vóór het posten. Bij opslaan en opnieuw openen blijven de geselecteerde ketens en de baan behouden. Door de nieuwe stempelterm, alleen voor afschuiningen uit een schets, raken banen verouderd die door eerdere PR-builds zijn opgeslagen, zodat een oude overlappende baan niet kan worden gepost alleen omdat de invoer ervan ongewijzigd is. Genereer de baan opnieuw onder de nieuwe selectiecontroles. De afschuining uit een schets neemt ook eenmaal een vingerafdruk van de exacte primitieve geometrie van elke gebruikte tekening. Als een tekening onder dezelfde naam wordt vervangen, kan de oude baan daardoor niet meer actueel blijven alleen omdat de keten-ID's ervan ongewijzigd zijn. Ook het bewerken van een ander stuk van diezelfde tekening kan de bewerking verouderd maken; genereer deze opnieuw. De voor de selectie gebruikte keten-ID's blijven stabiel. De stempels van de modelafschuining, van Afbramen (Deburr) en van andere bewerkingen zijn ongewijzigd.

Om slechts een deel van een randlus van een volumemodel van een afschuining te voorzien, selecteert u een of meer open ketens. Aaneengesloten selecties vormen één run. Losse ketens krijgen aparte runs. Het gereedschap komt elke run binnen en verlaat die aan de vrije kant, waar geen materiaal is. Elke run heeft op de diepte van de afschuining een wand in het model nodig. Als **Top of Part Z** boven de geselecteerde rand staat en daaronder op de diepte van de afschuining geen wand wordt gevonden, leest de run in plaats daarvan de wand net onder de geselecteerde rand, en werkt de kegel vanaf de hoogte van de rand zelf. Een run met op geen van beide plaatsen een wand wordt geweigerd: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (de geselecteerde open rand voor de afschuining heeft geen wand in het model op de geprogrammeerde diepte van de afschuining). Laat voor open ketens de **Boundary**-instellingen die een gebied vormen (de begrenzing) uitgeschakeld.

**Do not touch** op het tabblad Geometry beschermt vlakken of randketens van het model tegen een 2D Chamfer (afschuining). Kies **Pick protected**, selecteer de items en kies **Apply**. **Clearance** voegt extra afstand toe. De andere Boundary-instellingen (begrenzing) zijn nog steeds niet van toepassing. De kegel loopt over de geselecteerde rand, dus die baan wordt niet rond een item verplaatst of ingekort. Elke gang, elke beweging bij het insteken en elke verbinding wordt tegen het hele gereedschap gecontroleerd: de kegel, de spaangroeven erboven, de schacht en de gereedschapshouder. De kegel wordt als kegel gelezen, niet als de cilinder eromheen. Bij een rechtopstaande opspanning gaan verbindingen in ijlgang over een beschermd item heen. Een baan die dan nog dichterbij komt dan de veiligheidsafstand, wordt geweigerd met een melding die het item noemt (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), en er wordt niets gepost. Selecteer open ketens om alleen de randen af te schuinen die vrij blijven. Een vlak van de afgeschuinde rand zelf kan niet worden beschermd: de kegel freest het, en de weigeringsmelding noemt dat vlak.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Breedte van de afschuining | 0.8 |
| Geometrie | Hoek van de afschuining | 45° |
| Geometrie | Zijde | Auto |
| Geometrie | Tolerantie | 0.01 |

De bodem wordt niet ingesteld: die volgt uit de breedte en de hoek. Er is geen tabblad Passes.

**Veelvoorkomende weigeringen:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (deze afschuinbewerking bewerkt haar vlak met een kegel en heeft een afschuinfrees nodig); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (een afschuining van vijfenveertig graden vraagt een kegel van negentig graden; het genoemde gereedschap heeft ... graden); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (de kegel van ... heeft ... mm spaangroef, te weinig voor de diepte van ... mm waarop dit vlak staat).

Bij een gesloten gang uit een modelbron schrijft 2D Chamfer (afschuining) bogen met circulaire interpolatie (G2/G3) waar de benadering door de boog binnen de tolerantie blijft.

## Circular

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Bovenaanzicht van concentrische gangen die een ronde kamer uitruimen.](../../../operation-paths.svg#Circular)

**Voor:** een ronde kamer met een gegeven middelpunt en radius, in ringen gefreesd, met een vlakke of een koepelvormige bodem (**Vault - dome floor**). Kies dit in plaats van Pocket als de cirkel een maat is en geen vlak van het model.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Middelpunt X / Middelpunt Y | 0 / 0 |
| Geometrie | Radius | 25 |
| Geometrie | Vault - koepelbodem | uit |
| Gangen | Zijdelingse aanzet / Over te houden materiaal | 3 / 0 |
| Hoogtes | Snijdiepte | 5 |
| Contour benaderen / Contour verlaten | Insteek | Insteken (Plunge), radius schroeflijn 1 |

Een vlakke Circular freest alle ringen van één niveau in één doorlopende beweging op diepte, met één keer ingaan in het materiaal per niveau, op de eerste ring van de volgorde **Pass starts at**. De verbinding van de ene ring naar de volgende is een radiale voedingsbeweging in het snijvlak, die volgens de ringregel aantoonbaar vrij is, zodat het gereedschap niet bij elke ring omhoog hoeft en opnieuw hoeft in te gaan. Een verbinding die niet aantoonbaar vrij is, gaat in plaats daarvan omhoog, en een opmerking bij de baan noemt de reden. De ringradii en de bogen van elke ring veranderen niet.

Een vlakke Circular heeft een beginpunt en een uittredepunt (het tabblad Geometry, of een klik in de viewport). Elk punt wordt gelezen als een straal vanuit het midden van de cirkel; alleen de X en Y ervan tellen. De eerste ring in de volgorde van **Pass starts at** begint op de beginstraal, en elke volgende ring begint op de tegenoverliggende straal. Op het laatste niveau snijdt de laatste ring een volledige omwenteling en loopt daarna door, in de snijrichting, tot de uittredestraal. Een punt in het midden, buiten de cirkel, of op een gewelfde Circular, of op een gekantelde Circular, wordt geweigerd met een melding die dit bij naam noemt. Zonder ingesteld punt verandert de baan niet.

Met **Perpendicular** als instelling voor contour verlaten gaat de laatste ring van elk niveau met de snijvoeding van de wand weg, recht naar het midden van de cirkel, voordat het gereedschap omhoog gaat. Een ring die te klein is voor die uitloopbeweging, heeft geen ruimte om zijwaarts weg te gaan: daar gaat het gereedschap met de voeding recht omhoog uit de ruimte die het zelf heeft gefreesd, en de baan meldt dit. Als er niets voor contour verlaten is ingesteld, verandert de baan niet.

Een opgetilde verbinding komt weer omlaag via de helling (Ramp) of de schroeflijn (Helix) die u hebt gekozen. Waar dat niet mogelijk is, gaat het gereedschap in plaats daarvan insteken. Als dat insteken in een kolom komt die door geen eerdere gang is vrijgemaakt, waarschuwt de baan met `EntryStandIn` (waarbij elke keer dat dit gebeurt wordt geteld), en de opmerking meldt "plunged into material at the plunge feed" (in het materiaal ingestoken met de voeding voor insteken). De waarschuwing is adviserend: de post wordt niet tegengehouden. Een gereedschap dat niet centrumsnijdend is, gaat nooit op die manier insteken; de opgetilde verbindingen ervan komen via een schroeflijn weer omlaag. Een middelpunt dat een fractie van een micrometer naast het micrometerraster ligt, verbindt zijn ringen in het vlak net als elk ander.

Een **Vault**-bodem behoudt de volgorde ring voor ring: elke ring heeft zijn eigen reeks dieptestappen, en Circular gaat verticaal omhoog naar het **Clearance**-vlak dat op **Heights** is ingesteld, steekt daar over en gaat de volgende ring in. Met Top Z 0 en Clearance Z 10 mm bijvoorbeeld gebeurt de verplaatsing tussen de ringen van de Vault op Z 10, ook als de ringen onder Z 0 worden gefreesd. Een "clearance plane below the first cut level" (vlak van de veiligheidsafstand onder het eerste freesniveau) wordt geweigerd; verhoog de veiligheidsafstand (Clearance) voordat u genereert.

**Veelvoorkomende weigeringen:** "circle radius must be positive" (de cirkelradius moet positief zijn); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (de zijdelingse aanzet mag niet groter zijn dan de freesradius, anders kan de laatste ring een onbewerkte kern achterlaten).

## Schroefdraad

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Aanzicht van de schroeflijnvormige verplaatsing van het gereedschap rond een inwendige schroefdraad.](../../../operation-paths.svg#Thread)

**Voor:** het frezen van een inwendige schroefdraad met een schroeflijnvormig werkende draadfrees. Kies dit in plaats van een cyclus met een tap bij grote schroefdraden, harde materialen of een machine zonder spil voor star tappen. De spoed komt van het gereedschap.

**Selectie:** gaten, gevonden met **Detect holes**. Gereedschap: een draadfrees (een tapgereedschap dat de spoed bevat).

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Bottom Z | de eigen bodem van elk gat (overschrijven is optioneel) |
| Gangen | Radiale dwarsaanzet per gang | 0.1 |
| Voedingen | Meelopend frezen | aan (een rechtse schroefdraad) |

**Een schroefdraad onder een verdieping van een vlakverzinkboor** wordt vanaf de bodem van die verdieping omlaag gefreesd, in de smallere boring eronder. Drie gevallen worden geweigerd met een melding die de X Y van het gat noemt: een boring die niet ononderbroken doorloopt tot de bodem van de schroefdraad ("thread milling cuts only a bore it can see", bij het frezen van schroefdraad wordt alleen een boring bewerkt die zichtbaar is); een schroefdraad die tot in de trap reikt, waarbij de smalle boring boven de bodem van de schroefdraad minder dan één spoed diep is; en een trap die binnen de buitendiameter van de schroefdraad staat, waar de tanden van de frees erin zouden snijden.

**Een doorgaand gat** krijgt schroefdraad tot aan de uitgang. De frees loopt voorbij de uitgang over de **Break-through** (tabblad Heights). De standaard is één steek, of een kwart van de spoed bij een schroefdraad met meer dan 4 gangen, omdat de boog voor het contour benaderen een kwart van de spoed stijgt voordat de schroefdraad begint. Als u een kortere Break-through opgeeft dan die stijging, heeft de bewerking een opmerking die zegt welk deel van het gat bij de uitgang geen schroefdraad heeft. De frees heeft zoveel vrije ruimte onder het stuk nodig.

**Veelvoorkomende weigeringen:** "thread milling needs at least one hole" (voor het frezen van schroefdraad is minstens één gat nodig); "a thread mill needs a positive pitch to time its helix against" (een draadfrees heeft een positieve spoed nodig om de schroeflijn op af te stemmen); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (de dwarsaanzet moet tussen nul en de schroefdraaddiepte van ... mm liggen die bij deze spoed hoort); "the thread at (...) reaches into the step ..." (de schroefdraad op de genoemde positie reikt tot in de trap); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (de trap boven de schroefdraad staat binnen de buitendiameter van ... mm van de schroefdraad).

## Boor

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Zijaanzicht van een axiale boorslag en het terugtrekken.](../../../operation-paths.svg#Drill)

**Voor:** boren, aanboren, tappen en kotteren met een vaste cyclus. **Detect holes** vult de gatenlijst vanuit het model; een nieuwe Drill (boor) begint leeg en weigert te genereren totdat er gaten zijn.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | R-vlak (hier begint de voeding) (`top_z` in MCP) | bovenkant van het model + 2 mm |
| Hoogtes | Bottom Z | de eigen bodem van elk gat; **Override the hole floors** om er een in te stellen |
| Gangen | Cyclus | Auto: het gereedschap beslist (een tap tapt, een boorstang kottert, een boor kiest op basis van de diepte in het materiaal ten opzichte van zijn diameter); of Aanboren, Boren, Universeel-diepboren, Tappen (star), Kotteren, Achterwaarts kotteren, Tappen (zwevende taphouder), Ruimen, Fijnkotteren, Diep universeel-diepboren (volledig terugtrekken), Tappen (star, spaanbreken) |
| Gangen | Stapdiepte bij universeel-diepboren | Auto (volgens de cyclus) |
| Gangen | Stilstandtijd op de bodem | 0 s |

Gereedschappen: boor, tap of boorstang.

In MCP (`add_operation`, `edit_operation` en `list_operation_types`) is `top_z` het R-vlak van de boorcycli: de hoogte waarop de beweging in ijlgang stopt en de beweging met voeding begint, niet de monding van het gat. Een nieuwe Drill (boor) zet `top_z` standaard op 2 mm boven de bovenkant van het model, zodat het gereedschap vrij van het vlak aankomt en een tap aanloop krijgt. Als u het R-vlak op de bovenkant van een gat zet, genereert en post CamCraft de bewerking nog steeds, en voegt een opmerking (`R plane on hole top:`) toe om te waarschuwen dat er geen aanloopafstand of aanloop voor de tap is.

Auto meet de diepte van elk gat vanaf de monding, niet vanaf het R-vlak. De lucht tussen het R-vlak en het gat telt niet mee. Een boor krijgt de cyclus Drill (`G81`) tot een diepte in het materiaal van één diameter, universeel-diepboren met spaanbreken (`G73`) tot vier diameters, en universeel-diepboren met volledig terugtrekken (`G83`) daarboven. Kies **Deep peck (full retract)** om bij elk gat `G83` te krijgen, bijvoorbeeld in een taai, kleverig materiaal dat spanen samenpakt.

Kies **Tap (rigid, chip break)** (`chip_break_tap` in MCP) voor een tap die zijn spaan moet breken in een diep gat of in een draderig materiaal. De tap snijdt één **Peck depth**, loopt terug uit de schroefdraad en snijdt verder. Dit is alleen veilig op een besturing die de spil en de voeding gesynchroniseerd houdt terwijl de tap terugloopt. Daarom gebeurt dit nooit automatisch en is een ingevoerde stapdiepte voor universeel-diepboren nodig: Auto wordt geweigerd met een melding die dit noemt. Alleen de Fanuc-post schrijft dit uit, als `Q` bij `G84` na `M29 S`, en alleen als de optie **Rigid tap M29 before G84** daarvan is ingeschakeld. Elke andere post weigert de bewerking met een melding die de bewerking noemt, en schrijft geen bestand. De besturing bepaalt hoe ver elke terugloop gaat (een korte afstand of tot het R-vlak; Fanuc-parameter 5200 bit 5). De gereedschapsbaan en de simulatie tonen elke terugloop tot het R-vlak, wat de langste van de twee is.

Bij het boren wordt een niet-eindige waarde voor spronghoogte, bodem, stap bij universeel-diepboren of berekende bodem geweigerd met een melding die deze noemt, voordat de stappen van het universeel-diepboren worden gepland. Een Cross Drill controleert ook elke beweging in ijlgang die de voeding ingaat tegen de radius van het ruwe materiaal, en weigert een beweging in ijlgang die de spil kruist of de rand van de boor binnen de radius van het ruwe materiaal brengt.

Dwarsgaten zijn werk voor aangedreven gereedschappen: daarvoor is een draaibank of een draai-freesmachine met een revolverkop nodig. Op een machine voor frezen, plasmasnijden, waterstraalsnijden, lasersnijden, draadvonken of zinkvonken weigert **Generate** een Cross Drill; de melding noemt die bij naam ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). **Detect holes** slaat op een freesmachine een radiaal gat over en zegt waar het zit en wat u moet doen: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (het radiale gat is overgeslagen: de machine is een freesmachine zonder revolverkop; boor het in een opspanning die ernaar toe gericht is).

Een dwarsboring met een boor kan een model met verminderde nauwkeurigheid gebruiken wanneer de rasterfout nog een positieve verificatietolerantie overlaat. CamCraft vergroot de vereiste vrije afstand, de ingang, het bereik en de veiligheidsafstand van de gereedschapshouder om met die fout rekening te houden. Het maakt ook de controles van het stuk en van de radiale ijlgang strenger. Als de fout de volledige tolerantie verbruikt, importeert u het model opnieuw met een hoger stappenbudget.

De **Bore**-cyclus (een uitgebreide boring: met voeding naar binnen, dan in ijlgang naar buiten) vereist dat de spil stopt vóór het terugtrekken. Heidenhain, TinyG en Carvera kunnen dat niet en weigeren de cyclus daarom, met of zonder stilstandtijd: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (uitgebreid uitdraaien wordt door deze postprocessor niet ondersteund; geweigerd, niet gepost). Gewoon boren blijft bij die postprocessors beschikbaar. Kies een andere postprocessor of een andere cyclus.

Bij de gatdetectie blijven coaxiale gaten in afzonderlijke platen gescheiden. Twee boringen die aan weerszijden van een ingesloten holte in elkaars verlengde liggen (een wand die breder is dan de wanden aan weerszijden ervan, zodat geen recht gereedschap de holte vanaf een van beide uiteinden bereikt), zijn twee gaten, elk blind bij de holte, en niet één getrapt doorlopend gat door de lege ruimte.

Bij Drill (boor), Bore (boring) en Thread (schroefdraad) heeft elke groep Start point en Exit point een knop **Pick**: een klik op een gat vult het middelpunt van dat gat in. Een klik naast een gat vult niets in, en de statusregel meldt dat. Een Drill die tapt (**Tap (rigid)**, **Tap (floating holder)** of Auto met een tap) weigert een gat dat door niets is geboord. CamCraft leest het ruwe materiaal binnen de cirkel van de kerndiameter van de schroefdraad, van boven tot aan het laagste punt van de tap, en waar het ruwe materiaal in de weg zit, het materiaal dat de eerdere bewerkingen van de opspanning overlaten. Een gat dat nog dicht is, wordt geweigerd; de melding noemt het gat, met zijn positie, de hoogte die in de weg staat en de te boren kerndiameter: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (voeg vóór de tap een boorbewerking toe van minstens de kerndiameter, dieper dan de tap). Als er vooraf niets is bewerkt, of als een voorafgaand programma niet kan worden gelezen, geldt het gat als niet open. Een opspanning zonder ruw materiaal is nooit lege ruimte, dus daar kan alleen het voorafgaande programma het gat openen. Als u de Drill tot na de tap verplaatst, wordt de tap als verouderd gemarkeerd.

Drill (boor), Bore (boring) en Thread (schroefdraad) melden niet langer bij elke beweging dat het gereedschap in het stuk snijdt wanneer een blind gat een dunne bodem boven een lager gelegen opening heeft en het gereedschap in het gat past. De dunne bodem laat de opening eronder niet langer als een wand van het gat zien. Een wand die in het gat staat, zoals het vlakke deel van een D-boring, of een modelgat dat smaller is dan het opgegeven gat, houdt het posten nog steeds tegen.

**Veelvoorkomende weigeringen:** "no holes to drill" (geen gaten om te boren); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (de punt raakt staal voorbij de gatopening, vóór de gevraagde diepte; stem de diepte en de maat af op het model); "tap leaves no thread core" (de tap laat geen kern van de schroefdraad over); tappen in een gat dat niet is geboord.

## Boring

<!-- catalog:examples:start -->
**Voorbeelden**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Weergave van circulaire interpolatie in een gat.](../../../operation-paths.svg#Bore)

**Waarvoor:** het leegfrezen en nabewerken van een gat met een vingerfrees die kleiner is dan het gat. De strategie **Rings** freest wijde gaten in concentrische ringen, niveau voor niveau: op elk niveau steekt het gereedschap in het midden in, radiale bewegingen openen elke ringband en de laatste ring bewerkt de wand na. De strategie **Helical** freest een vlakverzinking of een gat tot tweemaal de gereedschapsdiameter zonder insteken (zie hieronder). Kies Bore (boring) in plaats van een cyclus voor uitdraaien met Drill (boor) wanneer er geen boorstang van de juiste maat is.

**Selecties:** gaten, gevonden met **Detect holes**.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Snijdiepte (spoed van de schroeflijn bij Helical) | 5 |
| Hoogtes | Bottom Z | de eigen bodem van elk gat |
| Gangen | Strategie | Rings (niveau voor niveau) |
| Gangen | Veergang (alleen Helical) | uit |
| Gangen | Gang begint bij (alleen Rings) | Auto |
| Gangen | Overmaat | 0 |
| Gangen | Tolerantie | 0.01 |

**Pass starts at** bepaalt de volgorde van de ringen op elk niveau. **Auto** freest vanuit het midden naar buiten en eindigt op de wand. Een gat heeft geen binnenwand, dus **Inside** geeft dezelfde volgorde. **Outside** freest eerst de ring aan de wand en werkt daarna naar het midden toe. Elk niveau begint nog steeds met het insteken in het midden.

**Veelvoorkomende weigeringen:** "boring needs at least one hole" (voor uitdraaien is minstens één gat nodig); "clearance plane below a hole entry" (het vlak van de veiligheidsafstand ligt onder de ingang van een gat).

Bij een blind gat gaat de ringafstand uit van het bereik van de frees op de bodem, zodat een torusfrees geen richel binnen in de bodem achterlaat. Kleine gaten houden één enkele ring wanneer de bodembanden daarvan elkaar raken. Een plan dat meer dan 4,096 (vierduizend zesennegentig) ringen nodig heeft, wordt vóór het genereren geweigerd; controleer de maten van het gat en het gereedschap.

De pagina van Bore (boring) heeft een groep **Entry**: insteken (de standaard), **Ramp** of **Helix**. De hoeken van de benaderingshelling en van de schroeflijn begrenzen elke daling. Een ingang met helling of schroeflijn werkt al in een gat dat 0.025 mm wijder is dan het gereedschap. Een Arc-ingang wordt geweigerd; de melding noemt die bij naam.

Een **Ramp**-ingang van Bore (boring) zigzagt langs de eerste radiale beweging. Een niet ingestelde ingangshoek betekent 3 graden. Een aparte verbindingshoek maakt hem niet steiler. Als die beweging te kort is, vermeldt de baan dat deze in plaats daarvan insteekt met de voeding voor insteken; de daling bij de terugkeer naar een ring wordt ook in de opmerkingen over de ingang genoemd.

### Strategie Helical

Zet **Strategy** op **Helical** op het tabblad Passes. Bij elk gat beweegt het gereedschap op de hoogte van de veiligheidsafstand tot boven het gat en daalt het tot de insteekhoogte boven het materiaal. Daarna freest het één doorlopende schroeflijn met de snijkant van de frees op de nabewerkte wand, vanaf daar tot aan de bodem van het gat. Op de bodem maakt het één volledige vlakke cirkel om de hellingtrap te verwijderen. Vervolgens gaat het van de wand af naar het midden en voert het terugtrekken uit. **Spring pass** voegt een tweede cirkel op de bodem toe zonder extra diepte. Bij een doorlopend gat loopt de schroeflijn voorbij de bodem door met de doorsteekmaat.

Het tabblad Heights noemt de snijdiepte **Helix pitch**: de daling per winding van de schroeflijn. **Climb milling** op het tabblad Feeds bepaalt de richting (meelopend is linksom, G3). De schroeflijn gebruikt de hellingvoeding van het tabblad Lead-in (contour benaderen) als u die instelt, en anders de snijvoeding. Wanneer de limiet **Engagement** van het tabblad Lead-in aan staat, worden de voeding van de schroeflijn en de voeding van de eerste cirkel op de bodem tot die limiet geschaald, en de opmerkingen bij de baan vermelden dat. De veergang behoudt de snijvoeding. De niveauverbindingen van het tabblad Lead-in zijn niet van toepassing, omdat de schroeflijn geen niveaus heeft.

Eén schroeflijn maakt de bodem alleen volledig vrij wanneer de binnenrand van de frees het midden bereikt. Met een vlakke vingerfrees is het grootste gat tweemaal de gereedschapsdiameter (plus tweemaal het over te laten materiaal): met een vingerfrees van Ø6 freest u gaten tot Ø12. **Detect holes** slaat een wijder gat over en noemt het. Gebruik voor dat gat de strategie Rings of een groter gereedschap.

Een frees die niet door het midden snijdt, heeft op zijn as een niet-snijdende kern (een kwart van zijn diameter, dezelfde regel als bij insteken). De schroeflijn verspaant het materiaal op de as van het gat alleen als de cirkel aan de wand minstens zo ver ervan af blijft; het kleinste gat voor zo'n frees is daarom zijn diameter plus de helft van zijn diameter (plus tweemaal het over te laten materiaal): Ø9 met een vingerfrees van Ø6. Voor gereedschap dat door het midden snijdt, geldt zo'n limiet niet.

**Pass starts at** is niet van toepassing op de strategie Helical, omdat één schroeflijn per gat geen ringvolgorde heeft. Laat de instelling op **Auto** staan.

Voorbeeld: een vlakverzinking voor M6, Ø11 x 7 diep, met een vlakke vingerfrees van Ø6 en een spoed van de schroeflijn van 1 mm. Het gereedschap begint de schroeflijn 2 mm boven het materiaal (de standaardhoogte voor insteken) en maakt negen windingen tot aan de bodem. Daarna freest het één cirkel op de bodem.

**Weigeringen bij Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (het gat is te wijd voor één schroeflijn met deze frees: de schroeflijn laat een kern op de bodem achter); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (de schroeflijn daalt te steil: stel de snijdiepte, de spoed van de schroeflijn, in op de genoemde waarde of minder) (de waarde is naar beneden afgerond, zodat u deze precies zo kunt invoeren als ze wordt getoond). Een schroeflijn die steiler is dan 15 graden, komt dicht bij insteken. Dit komt voor in een gat dat maar weinig wijder is dan het gereedschap. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (het gat is te klein voor een schroeflijn met een frees die niet door het midden snijdt); "Pass starts at ... is not available with the Helical strategy" (deze instelling is niet beschikbaar bij de strategie Helical).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
