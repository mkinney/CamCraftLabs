+++
title = "Meerassige bewerkingen"
description = "Eén paragraaf per meerassig type: waarvoor het dient, de belangrijkste instellingen en standaardwaarden, wat het selecteert, de controles op bereik en botsingen en de weigeringen die u het waarschijnlijkst tegenkomt."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is het naslagwerk voor de typen in de groep **Multi-axis** van het lint [bewerkingen](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough en Multi-Axis Deburr. Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een inchdocument), voedingen in mm/min (in/min), hoeken in graden. Een nieuw gemaakte bewerking begint met de volgende standaardwaarden: voeding 1200, voeding bij insteken 300, meelopend frezen aan, veiligheidsafstand 25 boven de bovenkant van het materiaal, bovenkant op de bovenkant van het model, onderkant op de onderkant van het model, snijdiepte 5, zijdelingse verplaatsing 3 en tolerantie 0.05. Een bewerking waarvan het type is gewijzigd, behoudt de getallen die ze al had; bij een typewijziging vanuit een geïndexeerde (3+2) bewerking vervalt de helling ervan.

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

## Wat alle meerassige typen gemeen hebben

**Het gereedschap.** De onderstaande typen voor nabewerken en voorbewerken gebruiken een kogelfrees. Rotary Parallel, Rotary Flow en Rotary Guided accepteren ook een vlakke vingerfrees of een torusfrees, maar een programma met een van deze frezen kan nog niet worden gepost (zie [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) en [Rotary Guided](#rotary-guided)). Multi-Axis Deburr gebruikt in plaats daarvan een afschuinfrees. Een verkeerd gereedschap wordt geweigerd, met vermelding van de naam ervan.

**De stand: voorloop, zijdelingse helling en maximale helling.** Elke bewerkingssoort heeft dezelfde drie hoeken op het tabblad Passes. De standaardwaarden zijn 0 / 0 / 90, behalve bij Multi-Axis Deburr (meerassig afbramen), waar de maximale helling begint op 30 graden:

| Instelling | Wat het doet |
|---|---|
| Voorloophoek van het gereedschap | met teken, in de richting van de aanzet: bij een positieve voorloop helt het gereedschap naar voren, met de aanzet mee, ten opzichte van de oppervlaktenormaal (ten opzichte van de radiaal bij de draaitafelbewerkingen). Bij een negatieve voorloop helt het naar achteren, achter de gang aan: dit noemen verspaners naloop |
| Zijdelingse hellingshoek | dwars op de aanzet: bij een positieve waarde helt het spileinde naar rechts van de aanzetrichting, gezien vanaf de spil; bij een negatieve waarde helt het naar links |
| Maximale helling | de kegel waarbinnen de spil van de normaal mag afwijken; waar de oppervlakte meer vraagt, wordt de schuine stand teruggebracht tot de rand van de kegel |

Het projectbestand en MCP behouden de opgeslagen naam `lag_deg` voor de zijdelingse helling, zodat oudere projecten en scripts hun waarden behouden. Multi-Axis Deburr (meerassig afbramen) is anders: de voorloop en **Tool lag angle** hellen daar allebei in de bewegingsrichting, en de schuine stand tijdens het volgen is de voorloop min de naloop ([Multi-Axis Deburr](#multi-axis-deburr)).

Het middelpunt van de kogel verplaatst niet wanneer het gereedschap helt: de stand bepaalt in welke richting de spil wijst, niet waar de gang terechtkomt. De bewerkingssoorten met een kogelgereedschap controleren hun gangen tegen het model als het volume dat de kogel doorloopt, binnen de tolerantie van de bewerkingssoort. Multi-Axis Deburr (meerassig afbramen) controleert in plaats daarvan zijn kegel, schacht en gereedschapshouder.

**Meldingen van het basisplan.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf en Multi-Axis Rough plannen eerst de punten waar het gereedschap verspaant en bepalen daarna de stand van het gereedschap op die punten. De baan met standen behoudt de meldingen van dat plan, vooraan en op volgorde. Een melding zoals een geweigerd monsterpunt of een niet gefreesde steile flank verschijnt zo op de statusregel en bij de bewerking, en gaat niet verloren wanneer de stand van het gereedschap wordt bepaald.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour en Multi-Axis Rough; standaard uit). Waar de schacht van het gereedschap in zijn stand het stuk zou raken, krijgt de spil de helling van de dichtstbijzijnde vrije hoek binnen de kegel van de maximale helling; de posities verplaatsen nooit. Waar geen enkele hoek in de kegel vrij is, stopt het genereren van de baan: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Met de schakelaar uit wordt een schacht die raakt nog altijd gevonden door de controle vóór het posten.

**Standwisselingen gebeuren in de lucht.** Een standverandering van meer dan 30 graden tussen bewegingen onder het veiligheidsafstandsvlak wordt geweigerd ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (geweigerd: een standwisseling boven deze grens gebeurt in de lucht, nooit tijdens het frezen)); de verbindingsbewegingen doen in plaats daarvan het volgende: terugtrekken, zwenken en insteken.

**De machine moet de stand kunnen bereiken.** Voor een beweging met schuine stand is een machine met kantelende rotatieassen nodig. De machinecontrole weigert elke beweging die de gekozen machine niet kan uitvoeren en noemt die in de melding: "move ... tilts the tool; <machine> states no tilting rotary" (beweging ... kantelt het gereedschap; voor de machine is geen kantelende rotatieas opgegeven), "move ... commands B ... deg; <machine> states no B axis" (beweging ... vraagt B ... graden; voor de machine is geen B-as opgegeven), "move ... commands A ... deg, the travel is ..." (beweging ... vraagt A ... graden, de slag is ...). Een machine waarvan de enige rotatieas om X draait (een tafel voor de 4e as) wordt via die ene as beoordeeld: "<machine>'s only rotary, A about X, cannot reach that pose" (de enige rotatieas van de machine, A om X, kan die stand niet bereiken). De ingebouwde machine **Tilt-head 5-axis** kan de standen uitvoeren; de gewone VMC kan dat niet. Post meerassig werk daarom met een machine waarvoor de rotatieassen zijn opgegeven.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Voorbeelden**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Aanzicht van waterlijngangen met een schuin staande gereedschapsas.](../../../operation-paths.svg#Contour5D)

**Voor:** de nabewerking van steile wanden met waterlijnringen, waarbij het gereedschap van de wand af helt. Kies dit boven de waterlijn van 3D Finish (nabewerking) wanneer de gereedschapshouder of de schacht bij een verticale stand langs een diepe wand zou schuren.

**Selecties:** geen; de ringen gaan rond het hele model.

Deze bewerking volgt alleen de buitenkant van het model. Waar haar Z-band een binnenwand raakt die van boven open is (een doorlopend venster, een gat of een pocket), zou die wand niet gefreesd worden. Daarom weigert ze het niveau en noemt ze het in de melding, met de Z en de X Y van de opening: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Verplaats de band (Top Z en Bottom Z) uit de opening, of bewerk de binnenwand met een 2D Contour of 2D Pocket. Een opening waar het gereedschap niet van boven in kan (een pocket die alleen van onderen open is) wordt niet geweigerd.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant Z / Onderkant Z | Bovenkant is het vlak van de eerste ring, Onderkant dat van het laatste niveau |
| Hoogtes | Sprong onder de veiligheidsafstand (Terugtrekken Z) | uit |
| Gangen | Voorloop / zijdelingse helling / maximale helling | 0 / 0 / 90 |
| Gangen | Botsingen van de schacht vermijden | uit |
| Gangen | Restribbelhoogte | 0.05: de niveaus dalen met 2 x sqrt(gereedschapsradius x restribbelhoogte) |
| Voedingen | Aanzet / Aanzet bij insteken / Meelopend frezen | 1200 / 300 / aan |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Aanzicht van parallelle gangen over een oppervlakte met een schuin staande gereedschapsas.](../../../operation-paths.svg#Parallel5D)

**Voor:** rastervormige nabewerking van open, vlakke tot matig hellende gebieden met een schuin staand gereedschap. Kies dit boven de parallelbewerking van 3D Finish (nabewerking) wanneer een voorloophoek op vrij vlakke gebieden voorkomt dat de kogel op zijn dode midden verspaant.

**Selecties:** geen; de bewerking bestrijkt het hele model.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Gangen | Zijdelingse verplaatsing | Auto: uit de restribbelhoogte en het gereedschap volgens de restribbelwet, maal de cosinus van de helling |
| Gangen | Voorloop / zijdelingse helling / maximale helling | 0 / 0 / 90 |
| Gangen | Botsingen van de schacht vermijden | uit |
| Gangen | Restribbelhoogte | 0.05 |
| Voedingen | Aanzet / Aanzet bij insteken / Meelopend frezen | 1200 / 300 / aan |

Een opgegeven zijdelingse verplaatsing is de afstand op vlak terrein; op een helling volgt ze de cosinus van het terrein.

5-Axis Parallel gebruikt een startpunt en een uitgangspunt. Het frezen begint bij de rasterhoek die het dichtst bij het startpunt ligt. De laatste gang eindigt bij de hoek die het dichtst bij het uitgangspunt ligt. Een aangeklikt punt waar geen hoek in de buurt ligt, wordt geweigerd en in de melding genoemd.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Voorbeelden**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Aanzicht van gebogen gangen die de richting van de oppervlakte volgen.](../../../operation-paths.svg#Flow5D)

**Voor:** de lijnen van 5-Axis Parallel, maar dan volgens de richting van de oppervlakte zelf met de minste kromming in plaats van een recht raster. Kies dit op vloeiend overlopende, zwierige gebieden waar rechte lijnen de stroming kruisen; vlakke gebieden worden in rechte gangen gefreesd. De instellingen en standaardwaarden zijn die van 5-Axis Parallel; de richting wordt uit het model gelezen, niet ingesteld.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Aanzicht van een schuin staand gereedschap dat een geselecteerde ruimtelijke keten volgt.](../../../operation-paths.svg#MultiAxisContour)

**Voor:** het volgen van geselecteerde modelranden met de kogel, waar ze ook liggen, met een schuin staand gereedschap: een afschuining of het natrekken van een 3D-rand. Kies dit boven 2D Trace wanneer de rand niet in één vlak ligt.

**Selecties:** een of meer randketens op het tabblad Geometry. Een nieuwe bewerking freest niets totdat er ketens zijn geselecteerd: "multi-axis contour needs at least one picked edge chain of two distinct points" (meerassige contour heeft minstens één geselecteerde randketen van twee verschillende punten nodig).

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant Z / Onderkant Z | het bewerkingsvenster; een keten daarbuiten wordt geweigerd, nooit afgekapt |
| Gangen | Voorloop / zijdelingse helling / maximale helling | 0 / 0 / 90 |
| Gangen | Botsingen van de schacht vermijden | uit |
| Gangen | Tolerantie | 0.05 (alleen de marge voor de controle; hiermee wordt niets gegenereerd) |
| Voedingen | Aanzet / Aanzet bij insteken / Meelopend frezen | 1200 / 300 / aan |

**Veelvoorkomende weigeringen:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (meerassige contour heeft een kogelfrees als gereedschap nodig, '...' is een ...); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (verruim Top/Bottom van de Z van het stuk of selecteer opnieuw); "multi-axis contour found no model to ride" (meerassige contour vond geen model om te volgen).

## Swarf

<!-- catalog:examples:start -->
**Voorbeelden**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Aanzicht van gangen langs een flank die een regelvlak is, met een schuin staand gereedschap.](../../../operation-paths.svg#Swarf)

**Voor:** de nabewerking van flanken die regelvlakken zijn (oppervlakten die in één richting recht zijn, zoals een wand met lossing), met gangen langs de regellijnen. Kies dit op wanden die regelvlakken zijn; dubbelgekromde gebieden zijn werk voor 5-Axis Parallel.

**Selecties:** geen; de regellijnen worden uit het model gelezen.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant Z / Onderkant Z | Bovenkant is het vlak van de eerste lijn, Onderkant dat van de laatste |
| Gangen | Zijdelingse verplaatsing | Auto: volgens de restribbelwet, dwars op de regellijnen |
| Gangen | Voorloop / zijdelingse helling / maximale helling | 0 / 0 / 90 |
| Gangen | Restribbelhoogte | 0.05 |
| Voedingen | Aanzet / Aanzet bij insteken / Meelopend frezen | 1200 / 300 / aan |

![Onveilig swarf-voorbeeld met vijf assen in CamCraft, met rode botsingsbanen langs een cilindrisch blad](../../../images/guide/op-multiaxis-swarf.png)

**Onveilig voorbeeld — niet posten of bewerken.** In `examples/guide-multiaxis.camproj` heeft `Swarf1` **1197 waarschuwingen voor schachtraking** (de schacht of de gereedschapshouder snijdt door materiaal), **19 waarschuwingen voor zwenkraking** (het gereedschapssamenstel snijdt door materiaal tijdens een standverandering), **9 waarschuwingen voor ijlgang in het ruwe materiaal** (ijlgangbewegingen komen in het resterende materiaal) en **6 waarschuwingen voor ijlgang in het stuk** (het gereedschap raakt het stuk tijdens een ijlgangbeweging). De rode banen tonen deze onveilige toestand; dit is geen geverifieerd swarf-recept. Het posten weigert het project en noemt deze botsingen. Die weigering is terecht. Verwijder vóór gebruik van deze opspanning eerst het hinderende materiaal met een voorbewerking en kies een gereedschapssamenstel met genoeg bereik om vrij te blijven van het stuk. Corrigeer de voorloop of de zijdelingse helling, of splits de gangen en richt ze anders waar het samenstel niet vrij kan blijven van de flank. Stel de veiligheidsafstand en de hoogtes voor het terugtrekken zo in dat ijlgangbewegingen en standveranderingen vrij van het resterende materiaal, het stuk en de werkstukhouders plaatsvinden. Genereer de gereedschapsbaan opnieuw en controleer vóór het posten of bewerken dat de gecorrigeerde bewerking geen waarschuwingen geeft voor schachtraking, ijlgang in het ruwe materiaal, zwenkraking of insnijding in het stuk. Een programma met standen dat de materiaalsimulatie als "not judged" meldt, is niet als veilig goedgekeurd; zie [Controles](@/guide/multi-axis/checks.md).

**Veelvoorkomende weigeringen:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf vond geen regellijn om te volgen: deze oppervlakte kromt in elke richting ongeveer even sterk; dubbelgekromde gebieden zijn werk voor de parallelbewerking met vijf assen of voor Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (de regellijnen van dit model lopen langs Z (verticale wanden): de flanken horen bij de waterlijnringen, en dat is werk voor de contourbewerking met vijf assen); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (de regellijnen draaien binnen het gebied: geen enkele rechte gangrichting volgt ze; splits de regelvlakken of doe de nabewerking met de parallelbewerking met vijf assen); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (het driehoeksnet (mesh) van het model is te grof om ergens de regellijnen te herkennen: verfijn het of doe de nabewerking met de parallelbewerking met vijf assen).

Elke stijging bij het verlaten onder een liggend gereedschap wordt aangetoond met een exacte afstand tot het door het gereedschap bestreken volume. Een ijlgang bij het terugtrekken die niet recht omhoog kan, gaat eerst weg langs de contactnormaal.

## Advanced Swarf

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Weergave van opeenvolgende grove en fijne gangen langs een flank in de vorm van een regeloppervlak.](../../../operation-paths.svg#AdvancedSwarf)

**Voor:** Swarf, uitgevoerd van grof naar fijn. Elke voorbewerkingsgang verviervoudigt de toegestane Cusp height en verdubbelt de tussenafstand; de laatste gang freest tot de opgegeven Cusp height. Kies dit in plaats van Swarf wanneer één gang te veel ineens zou wegnemen.

Instellingen zoals bij Swarf, plus **Pass count** op het tabblad Passes: 2 bij een nieuwe bewerking, 1 tot 4 (het paneel begrenst de waarde). Weigeringen zoals bij Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Voorbeelden**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Weergave van ringvormige gangen rond de ingepaste rotatieas.](../../../operation-paths.svg#RotaryContour)

**Voor:** de nabewerking van een gedraaid werkstuk in ringen rond zijn as, waarbij de stand van het gereedschap ten opzichte van de radiaal wordt bepaald. De as volgt de **Rotation axis** van de bewerking, anders de gemonteerde machine, anders een passing op het model. Kies dit voor een stuk dat op zijn as staat; een liggende staaf is werk voor Rotary Parallel. De werkbalkpictogrammen van Rotary Contour en Rotary Parallel tonen dit verschil: een rechtopstaande Z-as van het stuk en een horizontale X-as van het stuk.

**Selecties:** geen.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant Z / Onderkant Z | afgebeeld op stations langs de ingepaste as: Top waar de reeks begint, Bottom waar ze eindigt |
| Hoogtes | Radius van de veiligheidsafstand | uit; als deze aan staat, bepaalt de radius de ijlgangen en de verbindingen, en houdt de veiligheidsafstand Clearance Z een opmerking. Houd Clearance Z boven het werk: een waarde eronder kan het programma veranderen. Top Z en Bottom Z blijven: het zijn stations langs de as |
| Gangen | Voorloop / zijdelingse helling / maximale helling | 0 / 0 / 90, ten opzichte van de radiaal |
| Gangen | Restribbelhoogte | 0.05: de stations dalen volgens de restribbelwet |
| Contour benaderen / Contour verlaten | Lead in/out / Lead arc radius | Geen: radiaal insteken en radiaal omhoog terugtrekken (Tangential zet een radius van 2 mm klaar) |
| Voedingen | Aanzet / Aanzet bij insteken / Meelopend frezen | 1200 / 300 / aan |

**Lead in / Lead out.** Als **Lead in/out** op **Tangential** staat, loopt elke gang (bij Rotary Contour elke ring) waarin radiaal wordt ingestoken, het stuk op langs een halve cirkel met de **Lead arc radius**, tangent aan de gang bij het begin ervan. Elke gang die radiaal omhoog wordt verlaten, loopt weg langs de gespiegelde halve cirkel. De cirkel ligt in het vlak van de gang en de radiaal, zodat het insteken twee radii vóór het stuk stopt. Het gereedschap behoudt tijdens de in- of uitloop één stand, dus de rotatieas draait niet. Elke in- en uitloop wordt tegen het stuk gecontroleerd met dezelfde controle op de vrije ruimte van de kogel als de gangen, en moet onder de radius voor terugtrekken blijven. Bij een **Stock to leave** op Rotary Parallel leest de controle de kogel, de schacht en de gereedschapshouder die met die waarde zijn vergroot, zodat een in- of uitloop de toegave ook behoudt. Bij **Do not touch**-items op Rotary Parallel moet elke in- en uitloop ook de veiligheidsafstand van die items aanhouden. Bij een gereedschap dat niet over het centrum snijdt, wordt een inloop die in het uitgangsmateriaal zou insteken niet geschreven. Een in- of uitloop die een controle niet doorstaat, wordt weggelaten: die gang behoudt het insteken of omhoog terugtrekken, en een opmerking noemt de gang en de reden. De opmerkingen tellen ook de geschreven in- en uitlopen. Een verbinding die niet radiaal is, krijgt geen in- of uitloop, bijvoorbeeld de axiale verbindingen van een staand stuk zonder radiale hoogten. Een radius die geen getal boven 0 is, wordt geweigerd met een melding die deze bij naam noemt. Op Rotary Parallel wordt een Tangential in- of uitloop ook geweigerd, met een melding die dit bij naam noemt, bij een vlakke vingerfrees of een torusfrees ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none" (een in- of uitloop van een gang is voor een vlak gereedschap of een torusfrees nog niet bewezen; zet deze op geen)), en in combinatie met een **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (de boog van een tangentiële in- of uitloop is tegen het stuk bewezen, niet tegen het materiaal dat de niveaus van de snijdiepte overlaten; schakel de tangentiële in- of uitloop uit of laat de snijdiepte leeg)): schakel de in- en uitloop uit voor de voorbewerkingsniveaus of laat de snijdiepte leeg. **None** is het programma zonder in- en uitlopen, ongewijzigd.

**Resolved rotation axis.** Op het tabblad **Passes** tonen Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow en Rotary Guided **Resolved rotation axis** met de bron ervan (**Stated by operation**, **Stated by machine** of **Fitted from model**), het **Axis point (setup frame)** en de **Axis direction**. De rijen lezen het huidige concept en gebruiken dezelfde bepaling als het genereren. Ze tonen **Unavailable** wanneer die bepaling geen lijn kan geven.

**Veelvoorkomende weigeringen:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (de normalen van het model delen geen rotatieas - een gedraaid werkstuk is draaitafelwerk; voer de nabewerking van een vrije vorm uit met de meerassige typen); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (elke as geeft een even goede passing op dit model - het kromt rondom gelijk; een bol oppervlak is werk voor meerassige contour- of parallelbewerkingen); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (de as van het werk ligt plat op de tafel - de nabewerking van een liggende staaf gebeurt met gangen erlangs: Rotary Parallel).

**Een stuk dat geen omwentelingsvorm is.** Op een opgegeven draaitafellijn (de eigen as van de bewerking of die van de machine) voert Rotary Contour de nabewerking van een ovaal, gelobd of afgevlakt stuk uit met ringen. Op elk axiaal station loopt de kogel één keer rond het stuk, er radiaal op neergelaten, en de controle met de bestreken kogel bewijst elke beweging. Een ring stopt waar de radiale kogel de bewerking niet kan voltooien: een vlak op de evenaar van de kogel, een oppervlak dat dunner is dan de kogel, of de opgegeven schacht of gereedschapshouder binnen 0.5 mm van het stuk. Een opmerking noemt elke soort stop met de bijbehorende axiale stations en het materiaal dat daar achterblijft. De verificatie meldt geen ontbrekende gang, dus voer de nabewerking van dat materiaal uit met een andere bewerking. Bij zo'n stuk worden voorloop, zijhelling, een radiale band, geselecteerde vlakken en Do not touch-items geweigerd, met vermelding van de naam. Elke gesloten ring draait A één hele slag in dezelfde richting, dus A blijft opwinden, ring na ring, en de volgende bewerking wikkelt het weer af. Dit kost cyclustijd: bij een A-snelheid van 360 graden per minuut duurt elke ring minstens één minuut. De opmerking in het programma vermeldt de omwentelingen.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Hoogtecilinders van de draaitafeltypen

Een hoogte die een radius rond de rotatieas is, verschijnt in de 3D-weergave als een doorzichtige cilinder rond die as. Deze heeft de kleur van zijn hoogte (veiligheidsafstand Clearance, terugtrekken Retract, boven Top, onder Bottom), een cirkel aan elk uiteinde, lijnen over de lengte, een lichte vulling en een naamlabel. Hij begint iets vóór het materiaal en eindigt iets erna. Zonder materiaal overspant hij het model.

- Bij Rotary Contour, Rotary Parallel en Rotary Offset staat de cilinder waar de **gereedschapspunt** komt. Een hoogte zonder radius is een Z en verschijnt als een plat vlak. Als **Clearance radius** aan staat, gebruiken de ijlgangen die radius voor de veiligheidsafstand en niet de Clearance Z die er op de pagina boven staat.
- Bij Rotary Parallel met **Stock to leave** liggen de ijlgangen en de verbindingen de toegave verder naar buiten dan de cilinder. Bijvoorbeeld: met 0.5 mm om te laten staan heeft een veiligheidsafstandscilinder (Clearance) op 16.2 mm zijn ijlgangen op 16.7 mm.
- Bij Rotary Flow en Rotary Guided staat de cilinder waar het **kogelmiddelpunt** komt. Het naamlabel en de hoogtelegenda vermelden "(ball center)" (kogelmiddelpunt).
- Bij Rotary Contour en Rotary Parallel springen de verbindingen over op de kleinste van de twee radii. Als u daar de terugtrekhoogte (Retract) boven de veiligheidsafstand (Clearance) instelt, verschijnt de cilinder ervan op de radius van de veiligheidsafstand.
- De cilinder volgt een waarde terwijl u die bewerkt. De hoogtelegenda geeft de waarde met een "R".
- Een klik gaat door de cilinder heen naar het stuk. De cilinder verandert geen enkele gereedschapsbaan.
- Als de weergave geen cilinder toont, kan de as of de radius niet worden gelezen. Zo heeft "Stock OD" (buitendiameter van het materiaal) materiaal nodig.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Voorbeelden**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Weergave van gangen langs een staaf op opeenvolgende draaitafelstanden.](../../../operation-paths.svg#RotaryParallel)

**Voor:** de nabewerking van een gedraaide staaf met gangen langs de ingepaste as, verdeeld over de omtrek. Kies dit voor een staaf die op de tafel ligt.

Instellingen zoals bij Rotary Contour (inclusief de opmerking over **Clearance radius**, de radius van de veiligheidsafstand, op het tabblad Heights), plus **Stepover** (Auto: volgens de restribbelwet, rond de omtrek; een opgegeven waarde is de tussenafstand rond de omtrek). De hoogtes worden gelezen als radii rond de as van de staaf. De 3D-weergave toont een ingestelde radius als een doorzichtige cilinder (zie [Hoogtecilinders](#height-cylinders-of-the-rotary-kinds)).

**Het gereedschap.** Een kogelfrees, een vlakke vingerfrees of een bull-nose-gereedschap. De laatste twee volgen de gangen van de kogel, waarbij elk punt naar buiten wordt verplaatst totdat de werkelijke frees op het stuk rust.

> Een programma met een vlakke vingerfrees of een bull-nose-gereedschap **kan nog niet worden gepost**. De controle vindt een gouge (ongewenste insnijding) door de werkelijke frees, maar meet niet het materiaal dat de frees laat staan, dus wordt het posten geweigerd. Gebruik een kogelfrees voor een stuk dat u wilt frezen.

Met deze twee gereedschappen weigert de bewerking het volgende, met vermelding van de naam ervan:

- een stuk dat niet rond is;
- materiaal om te laten staan;
- **Do not touch**-items;
- een voorloop- of naloophoek;
- geselecteerde vlakken;
- een radiale boven- of onderhoogte;
- materiaal dat voorbij een uiteinde van het model doorloopt;
- een gereedschap dat niet in het midden kan verspanen, waar het een hellende intrede nodig zou hebben.

**Stock to leave** op het tabblad Passes (mm, standaard 0) laat een radiale toegave op het stuk staan, zoals bij Rotary Flow (zie daar [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Snijdiepte bij Rotary Parallel

**Stepdown (radial)** op het tabblad Passes (mm, standaard leeg) voert de voorbewerking van de staaf uit in niveaus, met dezelfde gangen als die van de nabewerking, zoals bij Rotary Flow (zie [Snijdiepte bij Rotary Flow](#stepdown-on-rotary-flow) voor de niveaus, de overgeslagen lege snede, de verbindingscilinders en **Max passes**). Wat anders is:

- De gangen worden één keer gepland, met de **Stock to leave** van de bewerking. Elk niveau houdt die gangen buiten zijn eigen cilinder rond de rotatieas, zodat elk niveau het volledige raster van de nabewerking is, opgetild waar het stuk binnen de cilinder ligt.
- Voor de overgeslagen lege snede wordt het materiaal gelezen als de cilinder rond het materiaal van de opspanning, niet positie voor positie. Daardoor wordt boven een getrapte staaf meer lege snede met voeding afgelegd dan bij Rotary Flow, nooit minder. Met een voorloop of een naloop worden de bewegingen die het niveau erboven al heeft gefreesd, opnieuw met voeding afgelegd.
- Elk niveau treedt elk bereik dat het freest in langs de radius. Een snijdiepte vereist dus een centrumsnijdende kogelfrees (een frees die ook in zijn eigen midden verspaant): een gereedschap dat hellend moet intreden, wordt geweigerd, met vermelding van de naam.
- De niveauladder leest zijn bovenkant uit het materiaal van de opspanning en zijn onderkant uit het stuk. Een opgegeven radiale **Top** of **Bottom** op het tabblad Heights wordt geweigerd, met vermelding van de naam; de Z-band (Top en Bottom van Part Z) begrenst nog steeds de gangen langs de staaf. Geselecteerde vlakken beperken het frezen van elk niveau tot het gebied van die selecties.
- **Do not touch**-items worden alleen door de enkele gang vrijgehouden. Een snijdiepte met een willekeurig item wordt geweigerd, met vermelding van de naam: wis de items of laat de snijdiepte leeg. Een stuk dat geen omwentelingsvorm is (de wikkelgangen) krijgt ook geen snijdiepte.
- Elk niveau wordt met de geplande kogel tegen het stuk gecontroleerd. Naast een wand waarvan het vlak dwars op de radius gericht is, zodat de wand zelf in de richting van de radius loopt (de zijkant van een spiebaan), wordt een niveau dat achteruit de wand in zou moeten, geweigerd met vermelding van de naam, en nooit gefreesd.
- Leeg geeft hetzelfde programma als voorheen, en het projectbestand schrijft de sleutels niet weg. Stel via MCP `stepdown` en `max_passes` in bij de `params` van `add_operation` of `edit_operation`. Een snijdiepte die niet groter is dan 0, een Max passes kleiner dan 1 of een Max passes zonder snijdiepte wordt geweigerd wanneer u deze toepast of het bestand opent.

**Veelvoorkomende weigeringen:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (het werk staat op zijn as; gangen langs een staande staaf zijn de ringen ervan: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel leest de hoogte als een radius rond de as van de staaf, en die komt niet vrij van de radius van het werk: verhoog haar); "Rotary Parallel: a stepdown needs the setup's stock ..." (een snijdiepte heeft het uitgangsmateriaal van de opspanning nodig); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (een snijdiepte leest haar bovenkant uit de radius van het uitgangsmateriaal en haar onderkant uit het stuk); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (een snijdiepte gaat elk deeltraject radiaal in en heeft een over het centrum snijdende kogelfrees nodig); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (er zijn meer niveaus nodig dan max passes toestaat: verhoog max passes of de snijdiepte); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (een snijdiepte wordt niet getoetst aan ‘Do not touch’-items: wis ze bij deze bewerking, of laat de snijdiepte leeg); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (een snijdiepte freest radiale niveaus van een stuk dat om zijn as draait, en dit stuk is geen omwentelingslichaam); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes begrenst de niveaus van de snijdiepte: stel stepdown in, of wis max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (de in- of uitloop van een gang is voor een vlak gereedschap of een torusfrees nog niet bewezen; zet deze op geen) (hetzelfde met "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (de boog van een tangentiële in- of uitloop is tegen het stuk bewezen, niet tegen het materiaal dat de niveaus van de snijdiepte overlaten; schakel de tangentiële in- of uitloop uit of laat de snijdiepte leeg).

**Do not touch** op **Geometry > Boundary** beschermt modelvlakken of kantenketens, zoals bij 3D Finish (zie [Rotary Guided](#rotary-guided) voor hoe de gangen daarbij stoppen).

## Rotary Offset

<!-- catalog:examples:start -->
**Voorbeelden**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Weergave van voorbewerkingsgangen die zich om een gedraaid werkstuk wikkelen.](../../../operation-paths.svg#RotaryOffset)

**Voor:** het voorbewerken van een gedraaide staaf door wikkelen: elk niveau schilt een laag ter dikte van één radiale aanzet naar binnen van de buitenhuid, met de gangen verdeeld rond de staaf. Kies deze bewerking voor de voorbewerking vóór Rotary Contour of Rotary Parallel.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Veiligheidsafstand Z / Bovenkant Z / Onderkant Z | posities langs de gepaste as; de niveaureeks voert alleen daartussen de voorbewerking uit |
| Hoogtes | Radius van de veiligheidsafstand | uit; zolang dit aan staat, is de rij Clearance Z verborgen: Rotary Offset leest Clearance Z niet, en de waarde ervan komt terug wanneer de radius uit staat. Top Z blijft: het is een positie langs de as |
| Hoogtes | Snijdiepte (radiaal) | 5 |
| Gangen | Zijdelingse verplaatsing | 3, als uitgeslagen booglengte rond de staaf |
| Gangen | Overmaat | 0 |
| Gangen | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gangen | Voorloop / zijdelingse helling / maximale helling | 0 / 0 / 90 |
| Gangen | Tolerantie | 0.05 (het verificatiebudget) |
| Contour benaderen / Contour verlaten | Insteek | Plunge: radiaal omlaag insteken (ook Ramp, Helix, Arc) |
| Contour benaderen / Contour verlaten | Einde van het niveau | Recht omhoog (ook Arc) |

**Insteek en einde van het niveau.** Met **Entry** ingesteld op **Plunge** begint elk niveau met een duik radiaal omlaag in het materiaal. **Ramp** en **Helix** gaan elk niveau in langs de gang of rond een boring. De ramphoek en de hoek van de schroeflijn zijn ware hoeken aan de punt van het gereedschap, op de radius van elk niveau, niet op de uitgeslagen plaat. Daardoor is geen enkel deel van een insteek steiler dan de ingestelde hoek (het kogelmiddelpunt, verder naar buiten, is minder steil). Een schroeflijn die met haar spoed is ingesteld, behoudt die daling per omwenteling. Een Ramp zonder eigen hoek zigzagt onder de ramphoek van niveau naar niveau. Met **Entry** ingesteld op **Plunge** wordt niets omgerekend: een Keep down-verbinding tussen niveaus die langs een ring afdaalt, behoudt haar ramphoek van niveau naar niveau zoals gemeten op de uitgeslagen plaat. Met **Level end** ingesteld op **Arc** eindigt elk niveau met een kwartboog die langs de laatste gang omhoogloopt, in plaats van recht omhoog te gaan. De radius ervan is de boogradius, of de gereedschapsdiameter als er geen boogradius is ingesteld.

Elke insteek en elke beweging om de contour te verlaten moet passen in het gebied dat het niveau heeft vrijgemaakt, onder de radius van de veiligheidsafstand, en vrij blijven van het stuk in het programma met gereedschapsstanden. Waar er een niet past, behoudt dat niveau het insteken of het recht omhoog gaan. De statusregel noemt het niveau met zijn radius en geeft de reden, bijvoorbeeld "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Als een insteek of een beweging om de contour te verlaten in het programma met gereedschapsstanden te dicht bij het stuk komt (de kogel, of het gereedschap erboven in zijn stand, hellend met een eventuele voorloop- of zijwaartse helling: de snijkanten, de schacht en de gereedschapshouder op hun eigen diameters, of de getekende hals en de gemodelleerde houderbody van het gereedschap waar het die heeft), gebruikt elk niveau het insteken en het recht omhoog gaan, en de statusregel zegt waarom. Dat programma wordt op dezelfde manier gecontroleerd; als het ook niet voldoet, wordt de bewerking geweigerd met beide redenen. **Level end: Arc** is alleen beschikbaar bij Rotary Offset. Via MCP is het de bewerkingsparameter `links.approach.level_exit_arc` (`true` voor de boog). Het projectbestand schrijft deze sleutel alleen wanneer de boog aan staat.

Met **Strategy** ingesteld op **Zigzag** voert elk niveau de nabewerking van zijn wanden uit met een sluitende ring. Dit verwijdert de ribbels tussen de rij-uiteinden op vlakke kanten en andere wanden die loodrecht op de rijen staan. Een ring die de volle omwenteling rondgaat, slaat de dubbele randen van de naad over, zodat hij niet tweemaal dezelfde naadlijn freest. Een begrenzing die niet over de naad heen loopt, sluit normaal. Controleer de gegenereerde baan; dit verandert niets aan de hieronder genoemde weigeringen van Adaptive bij de naad.

De wikkeling opent het stuk langs één naad. Waar geen enkele naadhoek vrij langs de kenmerken van het stuk loopt, bijvoorbeeld bij een getrapte trommel uit een STEP-bestand met een pocket die in de buitenhuid is gewikkeld, snijdt de wikkeling haar naad recht door een gladde band van de buitenhuid of een eindkap, in het midden van de breedste van zulke banden, weg van elk kenmerk. Alleen waar een kenmerk helemaal rondgaat, zodat elke hoek het raakt, wordt het stuk geweigerd.

**Veelvoorkomende weigeringen:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (de draaitafelwikkeling heeft een gesloten body nodig, maar het raster is open: er zijn randen die maar aan één facet grenzen, een gat in de buitenhuid); "at every angle the seam could take (a feature all the way round), ..." (bij elke hoek die de naad kan aannemen, een kenmerk dat helemaal rondgaat); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (een niet-gedraaid kenmerk, zoals een vlakke kant, een spiebaan of een dwarsgat, kruist de naad van de draaitafelwikkeling); "the wrapped work has no radial extent to rough" (het gewikkelde werk heeft geen radiale uitgestrektheid voor de voorbewerking); "the height window leaves no station of the work to rough" (het hoogtevenster laat geen positie van het werk over voor de voorbewerking).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Weergave van stromingsgangen die vloeiend overgaan tussen twee geselecteerde schroeflijnvormige randen op een gedraaide rotor.](../../../operation-paths.svg#RotaryFlow)

**Voor:** de nabewerking van een schroeflijnvormige band op een gedraaid stuk, zoals de tandflank van een schroefrotor of een spiraalgroef, op een continue 4-assige draaitafel. De gangen gaan vloeiend over van de ene geselecteerde geleiderand naar de volgende, zodat elke gang de schroeflijn volgt. Kies deze bewerking wanneer ringen (Rotary Contour) of rechte gangen (Rotary Parallel) de band onder een ongunstige hoek kruisen.

**Selecties:** een of meer kantenketens op het tabblad Geometry: de randen van de band. Er is geen Top Z of Bottom Z: de geselecteerde ketens begrenzen de band. De geselecteerde ketens worden gelezen als één geordende reeks:

- Twee ketens bewerken één band ertussen.
- Drie of meer ketens bewerken één band voor elk aangrenzend paar. Een gedeelde begrenzingsketen wordt eenmaal gefreesd, niet tweemaal.
- Eén enkele schroeflijnvormige keten bewerkt de volledige omwenteling: de tweede rand ervan is de volgende winding van dezelfde keten.
- Een keten die tegengesteld aan zijn paargenoot loopt, wordt achterwaarts doorlopen, en de opmerkingen vermelden dat. U hoeft een selectie niet om te keren.

Rotary Flow weigert een set geleiders waarin twee willekeurige geleideketens elkaar raken of kruisen, niet alleen aangrenzende. De weigering noemt de twee geleiders en het kruispunt.

**Rotation axis.** De as wordt opgegeven, niet alleen gepast: de eigen as van de bewerking, en anders de draaitafelas van de machine via de nulpuntverschuiving. Zonder een van beide wordt de as op het model gepast, zoals bij Rotary Contour.

Een opgegeven as vereist geen omwentelingsvorm. Een in verstek gesneden cilinder (het ene uiteinde haaks, het andere onder een hoek gesneden), een schroefrotor, een ovaal of gelobd stuk en een D-vlak nemen de opgegeven lijn aan, of dat nu de eigen as van de bewerking is of de draaitafellijn van de machine. De beoordeling leest de opgegeven lijn zelf en nooit een nieuwe passing. Wanneer een vertrouwde passing van het stuk op dezelfde lijn ligt, wordt de opgegeven lijn geaccepteerd. Wanneer een vertrouwde passing op een andere lijn ligt, wordt de bewerking geweigerd met een tekst die de eigen gepaste as van het stuk noemt en u vraagt het stuk uit te lijnen, en de opgegeven lijn wordt nooit stilzwijgend overschreven. Een stuk zonder vertrouwde omwentelingsvorm (een vrije vorm) neemt de eerste opgegeven lijn. Bij een stuk dat een omwentelingslichaam is met enkele kenmerken aan het uiteinde, zoals het schuine eindvlak, tolereert de controle de minderheid van de vlakken die niet overeenstemmen. De kogel bereikt de dalen van een gelobd stuk, en de controle van de door de kogel doorlopen ruimte toetst nog steeds elke uitgevoerde beweging aan elk facet. De andere draaitafelbewerkingen weigeren nog steeds een stuk dat geen omwentelingsvorm is.

**Houd de gang van de punt van het gereedschap af.** Aan de punt draait een kogelfrees met bijna geen snijsnelheid, zodat hij wrijft in plaats van te snijden. Deze rij op het tabblad Passes verplaatst de gang van de middellijn van het gereedschap af, volgens een van twee methoden die hetzelfde doen. Kies er een in de keuzelijst; alleen de rijen van die methode verschijnen eronder, met één regel die zegt wat ze op de machine doet:

- **Off** (de standaard): het gereedschap staat boven de as en snijdt op zijn middellijn.
- **Tilt the tool**: de rijen **Tool lead angle**, **Side tilt angle** en **Max tilt**. Het gereedschap helt over de hoeken van de radiaal af; **Max tilt** is de kegel die de helling mag openen, en die waarde begrenst verder niets. Op een machine met twee rotatieassen bewegen beide om de helling vast te houden. Op een machine met één rotatieas (een 4-assige tafel) draait de invalshoek het gereedschap om die rotatieas, waarbij het helt naar de kant waarheen elke gang om de as draait; een gang die langs de as loopt, of die beide kanten op draait (een S-vormige geleiding), wordt bij het genereren geweigerd met een melding die dit bij naam noemt, en een zijdelingse helling, die het gereedschap naar de rotatieas toe helt, ook. Op een draai-freesmachine waarvan de enige rotatieas de C van de spil is, houdt de C-waarde die het programma vermeldt het aangedreven gereedschap op zijn radiale positie, dus elke helling wordt bij het genereren geweigerd met een melding die dit bij naam noemt. Het gereedschap neemt de hellende stand van de gang in de lucht aan, boven het stuk, en steekt in diezelfde stand omlaag in tot op het stuk.
- **Shift the tool**: de rij **Lateral shift**. Het gereedschap blijft rechtop, op de radiaal, en de kogel staat zo ver naast de as, zodat de zijkant verspaant en niet de punt: een positieve waarde is de voorkant (machine -Y, bij een A-as om +X), een negatieve waarde de achterkant. De hoogtes geven nog steeds alleen de radiale afstand aan. Een verschuiving vereist een opgegeven as (de eigen as van de bewerking, of de rotatieas van de machine); bij een gepaste as wordt ze geweigerd, omdat een gepaste as geen voor- of achterkant heeft. Een verschuiving die zo groot is dat de kogel het stuk niet kan bereiken, wordt geweigerd met een melding die de verschuiving bij naam noemt.

Het wijzigen van de methode in de keuzelijst verandert geen waarde: de oude methode blijft in het programma totdat u een waarde van de nieuwe instelt, en dan wordt de oude opzijgezet. **Off** zet beide methoden op 0; zolang de pagina op de bewerking blijft, brengt het opnieuw kiezen van een methode de waarden ervan terug. Een project dat zowel een helling als een verschuiving vermeldt (opgeslagen voordat ze elkaar uitsloten, of ingesteld via MCP) toont de keuze als iets dat hersteld moet worden, met de rijen van beide methoden open, en het genereren weigert het: "Rotary Flow: lead/side tilt and shift both set; pick one" (Rotary Flow: zowel invalshoek of zijdelingse helling als verschuiving is ingesteld; kies er een). Zet een van beide op 0, of kies de methode die u wilt behouden.

**Het gereedschap.** Een kogelfrees, een vlakke vingerfrees of een torusfrees. De laatste twee volgen de stroomgangen van de kogel: elk punt wordt langs de gereedschapsas naar buiten verplaatst tot de werkelijke frees op het stuk rust. Op een plat vlak staat het gereedschap haaks op dat vlak, zoals de stand van de kogel, en kruist het het vlak in één beweging.

> Een programma met een vlakke vingerfrees of een bull-nose-gereedschap **kan nog niet worden gepost**. De controle vindt een gouge (ongewenste insnijding) door de werkelijke frees, maar meet niet het materiaal dat de frees laat staan, dus wordt het posten geweigerd. Gebruik een kogelfrees voor een stuk dat u wilt frezen.

Met deze twee gereedschappen weigert de bewerking het volgende, met vermelding van de naam ervan:

- materiaal om te laten staan;
- een snijdiepte;
- een in- of uitloop van een gang: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (de in- of uitloop van een gang is voor een vlak gereedschap of een torusfrees nog niet bewezen; zet deze op geen);
- een voorloop- of naloophoek;
- een zijdelingse verschuiving;
- de verbindingsstijlen **Spiral** en **Spiral lap** (gebruik **Lift**).

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Radius van de veiligheidsafstand | 25 boven de bovenkant van het materiaal, gelezen als straal tot het kogelmiddelpunt rond de as; wordt getoond als een [cilinder](#height-cylinders-of-the-rotary-kinds) |
| Hoogtes | Radius voor terugtrekken | uit: verbindingsbewegingen op de radius van de veiligheidsafstand |
| Gangen | Rotatieas | volgt de machine |
| Gangen | Houd de gang van de punt van het gereedschap af | Off: de kogel staat boven de as |
| Gangen | Overmaat | 0: de kogel loopt over het stuk |
| Gangen | Snijdiepte (radiaal) | Eén gang: de hele diepte in één niveau (zie [Snijdiepte bij Rotary Flow](#stepdown-on-rotary-flow)) |
| Gangen | Maximaal aantal gangen | Geen limiet; wordt getoond zodra een snijdiepte is ingesteld |
| Gangen | Zijdelingse verplaatsing | Auto: volgens de restribbelwet; een opgegeven waarde is de afstand op de buitenste radius van de band |
| Gangen | Verbindingsstijl | Lift |
| Gangen | Invalshoek / zijdelingse helling / maximale helling (Tilt) | 0 / 0 / 90 |
| Gangen | Zijdelingse verschuiving (Shift) | 0 |
| Gangen | Restribbelhoogte | 0.05: de toegestane restribbel tussen de gangen |
| Contour benaderen / Contour verlaten | Tangentiële aanloop | uit: het radiale insteken aan het begin van elke gang en het radiale optillen aan het einde ervan; aan: een radius in mm (2 bij het inschakelen) |
| Voedingen | Aanzet / Aanzet bij insteken / Meelopend frezen | 1200 / 300 / aan |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Materiaal laten staan bij de draaitafelbewerkingen met kogel

**Stock to leave** op het tabblad Passes (mm, standaard 0) laat materiaal op het stuk staan voor een latere gang. Het werkt hetzelfde bij Rotary Flow, Rotary Guided en Rotary Parallel. Het middelpunt van de kogel staat zoveel verder van het stuk af, langs de normaal van de oppervlakte: de bewerking plant een kogel met radius `r + stock to leave` op het stuk. De stops aan de steile uiteinden, de stops aan de dunne uiteinden en de controles van de door de kogel bestreken ruimte worden voor die grotere kogel berekend, zodat elke beweging de toegave aanhoudt. Het NC-programma geeft nog steeds de punt van de echte kogel op.

- Gebruik dit voor de voorbewerking of de semi-nabewerking met een grote kogel, en voer daarna de nabewerking uit met dezelfde soort bewerking en een kleinere kogel op 0.
- Verify beoordeelt het programma ten opzichte van het stuk dat met de toegave is vergroot. De toegave wordt niet als restmateriaal gemeld. Een kogel die in de toegave komt, geldt als een ongewenste insnijding. De ribbel tussen de gangen wordt gemeten voor de echte kogel op de vergrote oppervlakte, zodat de restribbel die is welke de echte kogel achterlaat.
- De grens voor de zijdelingse aanzet is die van de echte kogel. Een zijdelingse aanzet die bij 0 te groot is voor de echte kogel, wordt ook met een toegave geweigerd.
- 0 geeft hetzelfde programma als voorheen, en het projectbestand schrijft de sleutel niet weg.
- Een negatieve waarde wordt geweigerd wanneer u deze toepast of het bestand opent. Een waarde die zo groot is dat de vergrote kogel geen eindige afmeting heeft, wordt bij het genereren geweigerd.
- De Notes vermelden de toegave.
- De radius van de veiligheidsafstand en die voor het terugtrekken zijn radiussen tot het kogelmiddelpunt en veranderen dus niet. Bij Rotary Parallel zijn het radiussen tot de punt: de bewegingen in ijlgang en de verbindingsbewegingen liggen dan de toegave verder naar buiten.
- Bij Rotary Parallel begrenst een opgegeven radiale band het frezen: de gangen blijven met de toegave tussen de opgegeven Top R en Bottom R. Als een gang niet binnen de band kan blijven, wordt de bewerking geweigerd en wordt de beweging genoemd. Bij Rotary Guided is de band opgegeven in radiussen tot het kogelmiddelpunt, zodat de toegave deze niet verandert.
- De volgende bewerking wordt beoordeeld ten opzichte van het gedeclareerde materiaal, niet het materiaal dat de gang met toegave heeft achtergelaten. Dit is veilig, maar de volgende bewerking kan een verbindingsbeweging of een gereedschapshouder melden in materiaal dat al is verwijderd.

<a id="stepdown-on-rotary-flow"></a>

### Snijdiepte bij Rotary Flow

**Stepdown (radial)** op het tabblad Passes (mm, standaard leeg) voert de voorbewerking van de band uit in niveaus, met hetzelfde stromingspatroon dat ook de nabewerking uitvoert. Elk niveau is het nabewerkingspatroon, gehouden buiten een cilinder rond de rotatieas:

- De cilinder van het eerste niveau ligt één snijdiepte binnen de buitenradius van het materiaal van de opspanning. Elk niveau daarna ligt één snijdiepte verder naar binnen. Het laatste niveau is het nabewerkingspatroon zelf, op de eigen **Stock to leave** van de bewerking (of op het stuk wanneer die 0 is).
- Waar het stuk binnen de cilinder van een niveau ligt, loopt dat niveau over de cilinder. Waar het stuk erbuiten uitsteekt, loopt het niveau over het stuk. Zo freest op geen enkele positie een niveau meer dan één snijdiepte onder het niveau erboven, radiaal gemeten. Dit geldt zowel in een groef die te smal is voor de bovenste niveaus als op de vrije diameter.
- Elk niveau wordt gecontroleerd ten opzichte van het stuk dat is vergroot met het te laten materiaal, volgens dezelfde regel als bij Stock to leave. Verify verwijdert het materiaal beweging voor beweging, zodat de schacht en de gereedschapshouder van elk niveau worden gecontroleerd ten opzichte van het materiaal dat de niveaus ervoor hebben achtergelaten.
- **Lege snede wordt overgeslagen.** Een beweging waarbij het hele gereedschap buiten het materiaal blijft, wordt niet met aanzet uitgevoerd. Een beweging die een niveau erboven al heeft gefreesd, wordt ook niet opnieuw met aanzet uitgevoerd. Met de verbindingsstijl **Lift** wordt de gang uitgevoerd in deeltrajecten die wel materiaal wegnemen. Tussen twee deeltrajecten volgt het terugtrekken van het gereedschap naar de verbindingscilinder, draait de indextafel en volgt het insteken, net als tussen twee gangen. Een niveau dat niets freest, vervalt.
  - Het materiaal wordt rond de as gelezen, positie voor positie: een getrapte staaf, of een staaf waarin een eerdere voorbewerking een gleuf of een vlakke kant heeft achtergelaten, wordt gelezen zoals die zelf is, niet als de cilinder eromheen. Elk facet van het raster van het materiaal telt op zijn buitenste hoekpunt, omdat het raster van een ronde staaf een koordeveelhoek is en de echte staaf op de hoekpunten ligt. De vlakke zijden van een blokvormig of zeskantig onbewerkt stuk tellen dus op hun hoeken, over hun eigen breedte.
  - De test leest het hele gereedschap langs de beweging: de kogel, de spaangroeven, de schacht en de gereedschapshouder (zoals de gereedschapsbibliotheek ze opgeeft; niets boven de gereedschapshouder). Met een voorloop of een zijwaartse helling helt het gereedschap uit de radiale stand, en een beweging over een lage trede kan de spaangroeven of de schacht toch in een hoge trede ernaast brengen. Zo'n beweging wordt als freesbeweging uitgevoerd.
  - Zonder voorloop en zonder zijwaartse helling geldt een beweging als die van het niveau erboven zelf wanneer beide kogelmiddelpunten ervan buiten de cilinder van dat niveau liggen. Met een voorloop of een zijwaartse helling hangt de stand af van de bewegingsrichting, zodat een beweging alleen als die van het niveau erboven zelf telt wanneer een niveau erboven precies dezelfde beweging heeft gemaakt: dezelfde punten en dezelfde standen van het gereedschap.
  - Het raster van het materiaal moet gesloten zijn. Als dat niet zo is, leest de functie voor de snijdiepte de cilinder eromheen, en de Notes vermelden dat.
  - Wat de eerdere bewerkingen voor frezen van dezelfde opspanning hebben verwijderd, telt ook als lucht: een geïndexeerde (3+2) voorbewerking, een voorbewerking met draaitafel of een 3-assige, met een massieve vingerfrees, torusfrees of kogelfrees. De Notes vermelden hoeveel bewerkingen zijn gelezen. Alleen wat die gereedschappen zeker hebben gefreesd, telt mee, enkele honderdsten van een millimeter binnen hun banen. Bij twijfel wordt de beweging als freesbeweging uitgevoerd.
  - Een gereedschap wordt gelezen aan de hand van zijn maten (diameter, afrondingsstraal, spaangroeflengte), niet aan de hand van een getekende freesvorm.
  - Cycli voor gaten, draaien, frezen met wisselplaten, onderdrukte bewerkingen, onderdelen van een patroonmap en banen met correctie in de besturing worden niet gelezen. Een bewerking die nog niet is gegenereerd, wordt ook niet gelezen. Een bewerking met snijdiepte in een patroonmap leest geen enkele eerdere bewerking.
  - Er wordt niets gelezen wanneer het programma de besturing de baan laat afvlakken of vloeiend laat overlopen: **Smoothing** ingeschakeld in de postopties van de actieve opspanning of van de eigen opspanning van de bewerking met snijdiepte (ongeacht de soort van de eerdere bewerking); Fanuc met AI contour control; LinuxCNC met de baanbesturing G64 P (de standaardinstelling); Tormach PathPilot, Mach3, Mach4 en TinyG, waarvan de programmakoppen altijd G64 schrijven; een scriptbestand voor de post, of een post die hier niet wordt genoemd, of een bewerkte kopie van een meegeleverde post. Gebruik LinuxCNC met de baanbesturing G61, of een post die geen woord voor vloeiend overlopen schrijft, zodat de bewerking met snijdiepte de eerdere gangen leest.
  - Een postprocessor of postopties die u pas bij het posten kiest (`cam.post` in een script, of `--cps` en `--post-option` op de opdrachtregel), worden op dat moment gecontroleerd. Als deze de baan afvlakken (blending) en de bewerking met snijdiepte eerdere gangen heeft gelezen, wordt het posten geweigerd en noemt de melding de bewerking met snijdiepte. Selecteer die postprocessor en die opties voor de opspanning en genereer de bewerking met snijdiepte opnieuw: die voert die lege snede dan wel uit.
  - Niets wat is gefreesd vóór een sonde die een nulpuntverschuiving instelt, wordt gelezen: de sonde verplaatst het assenstelsel. Een onderdrukte sonde wordt niet gepost en verplaatst niets.
  - Van de gereedschapslengtecorrecties, de slijtagecorrecties en de afvlakking die de besturing volgens haar eigen instellingen toepast, wordt aangenomen dat de operator ze heeft ingesteld, net als bij elke andere bewerking. Schakel bij een besturing die standaard afvlakt (bijvoorbeeld een Haas waarbij G187 standaard aan staat, of een Fanuc waarvan de AI contour control via een parameter is ingesteld) die afvlakking uit, of gebruik geen snijdiepte na eerdere bewerkingen.
  - Lucht die dieper ligt dan de spaangroeven van de kogelfrees kunnen reiken, wordt niet overgeslagen.
  - Wanneer een eerdere bewerking wijzigt, in het programma wordt verplaatst of wordt onderdrukt, of wanneer de postprocessor, de opties ervan of **Smoothing** wijzigen, raakt de bewerking met snijdiepte verouderd: genereer deze opnieuw.
  - Als de eerdere bewerkingen niets te frezen hebben overgelaten, wordt de snijdiepte gepland alsof ze niets hadden gefreesd, en de Notes vermelden dit.
- De verbindingscilinder en de veiligheidsafstandscilinder worden waar nodig vergroot, zodat de kogelfrees vrij blijft van het materiaal. De Notes vermelden wanneer dit gebeurt.
- **Max passes** begrenst het aantal niveaus. Materiaal dat meer niveaus nodig heeft, wordt geweigerd en nooit in minder niveaus gefreesd. Deze waarde kan alleen samen met een snijdiepte worden ingesteld: als u de snijdiepte terugzet op één gang, wordt de waarde gewist.
- De Notes vermelden de snijdiepte, de niveaus en hun cilinders, de op elk niveau overgeslagen bewegingen en elk vervallen niveau.
- Als het veld leeg is, krijgt u hetzelfde programma als voorheen, en het projectbestand schrijft de sleutels niet weg. Stel via MCP `stepdown` en `max_passes` in de `params` van `add_operation` of `edit_operation` in.
- **Met een spiraalvormige verbindingsstijl** is elk niveau de hele spiraal, buiten de cilinder van het niveau gehouden, en komt het gereedschap binnen een niveau niet omhoog. Het laatste niveau is de spiraal van de nabewerking zelf. Tussen twee niveaus gaat het gereedschap naar de veiligheidsafstandscilinder, de indextafel indexeert en het gereedschap voert het insteken uit met de insteekvoeding.
  - Lege snede wordt alleen overgeslagen vóór de eerste freesbeweging van een niveau en na de laatste freesbeweging ervan. Daartussen blijft het gereedschap op diepte met de snijvoeding, ook waar het niveau erboven de ondergrond al had nabewerkt. De Notes vermelden hoeveel bewegingen van elk niveau, en hoeveel millimeter, met voeding worden afgelegd terwijl er geen materiaal meer is.
  - **Lift** slaat die lege snede over, maar moet bij elke onderbreking terugtrekken en weer insteken. Bij een ronde staaf in een rond onbewerkt stuk valt er weinig of niets over te slaan, en geeft de spiraal het kortere programma. Bij een ovaal of een vlakke kant in een rond onbewerkt stuk frezen de diepe niveaus maar een deel van elke omwenteling, en legt de spiraal de rest met voeding af.
  - Elk niveau draait de as van de draaitafel in dezelfde richting, zodat de ashoek van niveau tot niveau blijft toenemen.
  - Waar de spiraal radiaal langs een wand naar beneden duikt, zoals in een ringgroef, duikt elk niveau op dezelfde plaats dieper dan het niveau erboven, en een dieper liggende kogel bestrijkt een grotere hoek. Daar kan de zijkant van de kogel meer dan één snijdiepte aan materiaal tegenkomen, in een dun strookje langs de wand, en de kern ervan iets meer. Bij een groef van 3 mm, gefreesd met een kogelfrees van 2.5 mm bij een snijdiepte van 1 mm, hebben we met **Spiral** tot 1.06 mm bij de kern en 2.56 mm aan de zijkant gemeten, en met **Spiral lap** 1.13 mm en 2.68 mm. Elk niveau dat duikt, geeft een waarschuwing: de bewerking toont **Review**, de pagina ervan en de lijst Issues noemen het niveau, en het posten wordt niet tegengehouden. De waarschuwing leest alleen de gereedschapsbaan, niet het materiaal naast de duik, en is daarom voorzichtig: ze kan een niveau noemen waarvan de zijkant binnen één snijdiepte blijft. Gebruik **Lift** waar die belasting van belang is: de gangen daarvan duiken niet.
- Voor een snijdiepte is het materiaal van de opspanning nodig. Een snijdiepte die niet groter is dan 0, een Max passes kleiner dan 1, of een Max passes zonder snijdiepte wordt geweigerd wanneer u deze toepast of het bestand opent.

**Beperkingen van de snijdiepte.**

- De niveaus frezen alleen de band. Materiaal naast een band die niet om het hele stuk heen loopt, blijft op volle hoogte. De schacht of de gereedschapshouder van een diep niveau kan die wand raken. Verify meldt dan een botsing van de schacht of de gereedschapshouder en blokkeert het posten. Gebruik een band die het materiaal bedekt of een langere spaangroef, of voer eerst een voorbewerking van de rest uit.
- De snijdiepte begrenst de radiale diepte van elk niveau. Op een wand die dwars op de gang afloopt, verspaant de kogelfrees ook zijwaarts, zoals bij elke nabewerkingsgang. De snijbelasting wordt niet gecontroleerd.
- Een voorloophoek of zijdelingse helling waarvoor de nabewerkingsgang het bewijs niet kan leveren, wordt op elk niveau geweigerd, met een melding die deze bij naam noemt.

**Link style.** **Lift**, de standaard, laat het gereedschap na elke gang terugtrekken tot op de verbindingscilinder en voert dan de zijdelingse verplaatsing uit. **Spiral** houdt het gereedschap in het materiaal. Bij een volledige band, waarbij beide randen gesloten lussen zijn die binnen de zijdelingse verplaatsing samenkomen, is de band één doorlopende spiraal: die begint op de eerste rand, draait maar in één richting, schuift per omwenteling één zijdelingse verplaatsing op en eindigt op de tweede rand. Er is geen naad, geen verbindingsbeweging en geen omloop via de lange weg, zodat er bij een naad geen onbewerkt strookje achterblijft. Bij een open paar loopt **Spiral** elke ronde schuin over de oppervlakte van de band met één zijdelingse verplaatsing; waar de oppervlakte niet kan bewijzen dat die oversteek veilig is, staat daar de sprong van **Lift**. **Spiral lap** behoudt dat patroon van ronde en schuine overgang, ook bij een volledige band. Wanneer de band draait op een C-as met een beperkte slag, worden beide spiraalstijlen geweigerd, met een melding die ze bij naam noemt: ze hebben geen verbinding met terugtrekken waarbij de C-as kan worden teruggedraaid. Gebruik daar **Lift**, of een machine waarvan de C-as onbeperkt kan draaien.

**Tangential lead.** Het tabblad Lead in / Lead out heeft dezelfde tangentiële in- en uitloop als Rotary Guided. Met deze in- en uitloop ingeschakeld gaat het gereedschap aan het begin van elke gang niet langer recht naar beneden insteken, en komt het aan het einde niet langer recht omhoog, op plaatsen waar die sporen op de nabewerkte band zouden achterblijven. Het loopt in langs een halve cirkel met de opgegeven radius, die in bewegingsrichting op de gang aansluit, en loopt uit langs de gespiegelde halve cirkel. De cirkel ligt in het vlak van de gang en de radiaal vanaf de as, en het gereedschap behoudt daarbij zijn stand: de draaitafel draait niet tijdens een in- of uitloop. Bij een voorloop- of naloophoek, of een zijdelingse verschuiving, behoudt de in- of uitloop ook die stand. Een in- of uitloop wordt overal gebruikt waar het gereedschap omhoogkomt: naar de eerste gang toe, tussen gangen met de verbinding **Lift**, tussen banden en van de laatste gang af. Een verbinding **Spiral** die in het materiaal blijft, krijgt geen in- of uitloop: de spiraal krijgt één keer contour benaderen aan het begin en één keer contour verlaten aan het einde. Waar een verbinding **Spiral** terugvalt op de sprong van **Lift**, krijgt die sprong de in- en uitloop. Elke in- of uitloop wordt gecontroleerd voordat deze wordt geschreven, net als die van Rotary Guided: hij moet onder de terugtrekradius (of de radius van de veiligheidsafstand) blijven, en geen enkel deel van het gereedschap - de kogel, de spaangroef, de schacht en de gereedschapshouder, elk op zijn eigen diameter en met zijn eigen vlakke uiteinde - mag het stuk ergens raken langs het insteken of omhooggaan, de halve cirkel of de draai van een schuin staand gereedschap in de lucht. De in- en uitlopen worden gecontroleerd tegen het model, niet tegen het materiaal. Een in- of uitloop die niet door de controle komt, wordt weggelaten: die gang behoudt het insteken of omhooggaan, en de notes noemen de gang (gang 3 van band 1) en de reden. De laatste note telt de geschreven in- en uitlopen. Een radius die niet groter is dan 0, wordt geweigerd met een melding die deze bij naam noemt. De tangentiële in- en uitloop kan nog niet worden gecombineerd met een **Stepdown** of een **Stock to leave** boven 0: elk daarvan wordt geweigerd met een melding die deze bij naam noemt ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), omdat de in- of uitloop van een niveau nog niet wordt gecontroleerd tegen het materiaal dat het niveau erboven overlaat, en een in- of uitloop met een toegave nog niet van begin tot eind door de bewerking heen is bewezen. Schakel de tangentiële in- en uitloop voor die gangen uit.

**Veelvoorkomende weigeringen:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band"; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface"; "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it"; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (een vlak gereedschap of een torusfrees op een stuk dat om Y wordt gedraaid, waarbij een draaiing van het gereedschap `B` over 180 graden heen zou laten omslaan); "Rotary Flow: a stepdown needs the setup's stock ..."; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty".

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Voorbeelden**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Weergave van gangen die over de lengte van een gedraaide staaf lopen, elk gebogen zoals de gekozen geleidingsrand die hem stuurt.](../../../operation-paths.svg#RotaryGuided)

**Voor:** de nabewerking van een verdraaid of gegroefd stuk op een continue 4-assige draaitafel, zoals een onbewerkt stuk voor een spiraalboor, een verdraaide staaf of een schroef waarvan de spoed verandert, met gangen die over de lengte van het stuk lopen. Elke gang volgt de verdraaiing van de gekozen geleidingen, zodat het gereedschap langs de spaangroeven verspaant en niet dwars erover. Kies dit wanneer de rechte gangen van Rotary Parallel de verdraaiing onder een slechte hoek kruisen, of wanneer de verdraaiing langs het stuk van draairichting wisselt.

**Selecties:** een of meer randketens op het tabblad Geometry: de geleidingen. Een geleiding is een rand die langs het stuk loopt, in één richting langs de as, in de richting waarin de gangen gaan: een rand van een spaangroef, een vouw of een naad langs de staaf. Kies geen eindlus of een rand die rondom het stuk loopt. Rotary Flow neemt die als zijkanten van zijn band, maar een geleiding kan dat niet zijn: ze keert terug langs de as, en Rotary Guided weigert haar en noemt haar daarbij bij naam. De eerste regel van de groep Selection op het tabblad Geometry zegt dit, en de zweeftip ervan geeft de volledige regel.

Ketens die een eindpunt delen, worden samengevoegd tot één geleiding, en het tabblad Geometry noemt ze **Guide 1**, **Guide 2**, enzovoort: Ctrl+klik (Cmd+klik op macOS) voegt het volgende deel van een naad toe. Een vlak of een punt wordt geweigerd. Een tangente naad van een STEP-model (waar een afronding een wand raakt) kan alleen worden gekozen wanneer het model zijn B-rep-vlakkentabel heeft. Als de naad niet oplicht, importeer het model dan opnieuw.

**De geleidingen sturen; ze begrenzen niet.** Anders dan bij Rotary Flow markeren de geleidingen niet de randen van het gebied. De gangen bedekken het hele stuk, helemaal rondom en van het ene tot het andere uiteinde langs de as. Tussen twee geleidingen gaat de verdraaiing van elke gang geleidelijk over van de ene geleiding naar de volgende. Om slechts een deel van de lengte te bewerken, geeft u een **Axial window** op.

- Elke gang loopt in één richting langs de as en freest op dezelfde manier meelopend (of tegenlopend). Tussen de gangen gaat het gereedschap omhoog naar de radius voor het terugtrekken (of de radius van de veiligheidsafstand) en keert het terug naar de startzijde.
- Waar de verdraaiing van draairichting wisselt, volgen de gangen haar en keert de A-as daar om; de opmerkingen vermelden op welk station.
- Een geleiding die terugkeert langs de as (bijvoorbeeld een eindlus) wordt geweigerd met een melding die haar bij naam noemt: een gang kan haar niet van begin tot eind volgen. Een geleiding die langs de as korter is dan één kogeldiameter (een haakse eindrand beslaat er niets langs) wordt ook geweigerd. Beide weigeringen zeggen wat u in plaats daarvan moet kiezen.

**Rotation axis.** Zoals bij Rotary Flow: de eigen opgegeven as van de bewerking, anders de as van de draaitafel van de machine door de nulpuntverschuiving, anders de as die op het model is gepast. Een **Lateral shift** vereist een opgegeven as.

**Houd de gang van de punt van het gereedschap af.** Dezelfde rij als bij [Rotary Flow](#rotary-flow), met **Tilt the tool** uitgeschakeld: deze soort heeft nog geen helling van het gereedschap, en een invalshoek of zijdelingse helling die een project vermeldt, wordt bij het genereren geweigerd (de keuze luidt dan Tilt, met de rijen open zodat ze op 0 kunnen worden gezet). **Shift the tool** opent **Lateral shift**.

**Do not touch.** Kies op het tabblad Geometry onder **Boundary** de optie **Pick protected**, kies de vlakken of randketens waar het gereedschap van weg moet blijven (een afgewerkt vlak, een referentie-oppervlakte, het ingespannen uiteinde), kies **Done**, stel **Clearance** in en **Apply**. Een gang die de kogel, de spaangroeven of de schacht dichter bij een beschermd item zou brengen dan de veiligheidsafstand, stopt ervoor, gaat omhoog naar de radius voor het terugtrekken en begint erna opnieuw. De opmerkingen noemen elk beschermd item en hoeveel trajectdelen daarbij zijn gestopt. De verbinding over het item wordt ook gecontroleerd: als de radius voor het terugtrekken zo klein is dat het omhooggaan, de verplaatsing naar de overkant of het insteken dichterbij komt dan de veiligheidsafstand, wordt de bewerking geweigerd met "raise the retract"; verhoog **Retract** (en **Clearance**) of verlaag de veiligheidsafstand. Daarna wordt elke beweging met het hele gereedschap, inclusief de gereedschapshouder, tegen de beschermde items gecontroleerd; een beweging die nog te dichtbij komt, wordt geweigerd met een melding die haar bij naam noemt en kan niet worden gepost. De rotatieas en de geleidingen lezen nog steeds het hele model. Met een **Stock to leave** blijft het gereedschap de veiligheidsafstand plus het te laten materiaal van een beschermd item verwijderd, net als bij de andere soorten. Rotary Parallel werkt op dezelfde manier.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Radius van de veiligheidsafstand | 25 boven de bovenkant van het materiaal, gelezen als straal tot het kogelmiddelpunt rond de as; wordt getoond als een [cilinder](#height-cylinders-of-the-rotary-kinds) |
| Hoogtes | Radius voor terugtrekken | uit: verbindingsbewegingen op de radius van de veiligheidsafstand |
| Gangen | Rotatieas | volgt de machine |
| Gangen | Houd de gang van de punt van het gereedschap af | Off; Shift the tool opent **Lateral shift** (0). Tilt the tool kan niet worden gekozen: bij deze soort is nog geen helling van het gereedschap mogelijk |
| Gangen | Overmaat | 0: de kogel loopt over het stuk (zoals bij [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Gangen | Snijdiepte (radiaal) | Eén gang: de hele diepte in één niveau (zie [Snijdiepte bij Rotary Guided](#stepdown-on-rotary-guided)) |
| Gangen | Maximaal aantal gangen | Geen limiet; wordt getoond zodra een snijdiepte is ingesteld |
| Gangen | Zijdelingse verplaatsing | Auto: volgens de wet van de restribbels; een opgegeven waarde is de grootste afstand tussen de kogelmiddelpunten van naburige gangen, op elk station (de gangen liggen op ongelijke afstanden) |
| Gangen | Restribbelhoogte | 0.05: de toegestane restribbel tussen de gangen |
| Gangen | Axiaal venster | uit: het hele stuk langs de as; van en tot in mm langs de as vanaf de oorsprong van de nulpuntverschuiving |
| Contour benaderen / Contour verlaten | Tangentiële aanloop | uit: het radiale insteken aan het begin van elke gang en het radiale optillen aan het einde ervan; aan: een radius in mm (2 bij het inschakelen) |
| Voedingen | Aanzet / Aanzet bij insteken / Meelopend frezen | 1200 / 300 / aan |

**Het gereedschap.** Een kogelfrees, een vlakke vingerfrees of een torusfrees. De vlakke vingerfrees en de torusfrees volgen de gangen van de kogel, waarbij elk punt langs zijn radiaal naar buiten wordt verplaatst tot de werkelijke frees (het platte vlak, de rand of de hoek ervan) op het stuk rust. Elke beweging tussen twee van zulke punten wordt met de werkelijke frees gecontroleerd en waar nodig in kortere stukken gefreesd. Waar een gang een plat vlak kruist terwijl de rotatieas wordt vastgehouden, worden de stukken op één lijn weer samengevoegd, zodat de gang één lange beweging blijft. Een torusfrees waarvan de spaangroeflengte kleiner is dan de afrondingsstraal wordt geweigerd met een melding die hem bij naam noemt: de controle kan de hoek van zo'n gereedschap niet lezen op een gang die draait.

> Een programma met een vlakke vingerfrees of een bull-nose-gereedschap **kan nog niet worden gepost**. De controle vindt een gouge (ongewenste insnijding) door de werkelijke frees, maar meet niet het materiaal dat de frees laat staan, dus wordt het posten geweigerd. Gebruik een kogelfrees voor een stuk dat u wilt frezen.

Met een vlakke vingerfrees of een torusfrees weigert de bewerking de volgende zaken en noemt ze daarbij bij naam:

- een zijdelingse verschuiving;
- materiaal om te laten staan;
- een snijdiepte of een maximaal aantal gangen;
- de tangentiële in- en uitloop;
- **Do not touch**-items;
- materiaal dat voorbij een uiteinde van het model doorloopt, tenzij het axiale venster ten minste de gereedschapsdiameter plus de tolerantie vóór dat uiteinde stopt;
- een voorloophoek of een zijdelingse hellingshoek (geweigerd voor elk gereedschap bij deze soort).

Het gereedschap staat op de radiaal vanaf de as. Voorloophelling en zijdelingse helling zijn voor deze soort nog niet beschikbaar; een project dat ze opgeeft, wordt geweigerd met een melding die ze bij naam noemt, en het tabblad Passes toont dan de twee hoeken, zodat u ze op 0 kunt zetten.

**Tangential lead.** Met de in- en uitloop aan steekt het gereedschap niet meer recht omlaag in op het begin van elke gang, en gaat het niet meer recht omhoog van het einde ervan, waar die sporen op het afgewerkte oppervlakte zouden achterblijven. Het komt binnen langs een halve cirkel met de opgegeven radius die in de bewegingsrichting op de gang aansluit, en vertrekt langs de gespiegelde halve cirkel. De cirkel ligt in het vlak van de gang en de radiaal vanaf de as, zodat hij van het stuk omhoogkomt zoals het insteken, en het gereedschap houdt daarbij zijn stand vast: de draaitafel draait niet tijdens een in- of uitloop. Een in- of uitloop wordt overal gebruikt waar het gereedschap omhooggaat: naar de eerste gang, tussen gangen, waar een lege ruimte een gang splitst, en vanaf de laatste gang. Elke in- en uitloop wordt gecontroleerd voordat hij wordt geschreven: hij moet onder de radius voor het terugtrekken (of de radius van de veiligheidsafstand) blijven, en geen deel van het gereedschap - de kogel, de spaangroef, de schacht en de gereedschapshouder, elk met zijn eigen diameter en met zijn eigen platte uiteinde, aan alle zijden vergroot met het eventueel te laten materiaal (ook het platte uiteinde) - mag het stuk ergens raken langs het insteken of omhooggaan, de halve cirkel, of het draaien van een schuin staand gereedschap in de lucht. De in- en uitlopen worden tegen het model gecontroleerd, niet tegen het materiaal: een inloop in een opening die nog uit materiaal bestaat, gaat er met voeding doorheen, zoals het insteken zou doen. Een in- of uitloop die niet door de controle komt, wordt weggelaten: die gang behoudt zijn insteken of omhooggaan, en de opmerkingen noemen de gang en de reden. De laatste opmerking telt de geschreven in- en uitlopen. Een radius die niet groter is dan 0 wordt geweigerd met een melding die hem bij naam noemt.

<a id="stepdown-on-rotary-guided"></a>

### Snijdiepte bij Rotary Guided

**Stepdown (radial)** op het tabblad Passes (mm, standaard leeg) voert de voorbewerking van het stuk uit in niveaus, met dezelfde geleide gangen die ook de nabewerking uitvoeren. De niveaus volgen de wet van [Snijdiepte bij Rotary Flow](#stepdown-on-rotary-flow):

- Het eerste niveau houdt de gangen buiten een cilinder die één snijdiepte binnen de buitenradius van het materiaal van de opspanning ligt; elk niveau daarna houdt ze buiten een cilinder die nog één snijdiepte verder naar binnen ligt. Het laatste niveau is de nabewerkingsgang zelf, op **Stock to leave** van de bewerking zelf (of op het werkstuk als die waarde 0 is). Geen enkel niveau freest dus meer dan één snijdiepte onder het niveau erboven, radiaal gemeten.
- **Lege snede wordt overgeslagen.** Een stuk van een gang dat buiten het materiaal ligt, of dat het niveau erboven al heeft gefreesd, wordt niet met aanzet doorlopen. Elke gang wordt uitgevoerd in de delen die materiaal wegnemen. Tussen twee delen trekt het gereedschap zich radiaal terug naar de verbindingscilinder, verdraait de indextafel en volgt het insteken langs de volgende radiale lijn, net als tussen twee gangen. Een niveau dat niets freest, vervalt, en de opmerkingen melden dat. Deze versie neemt als materiaal de cilinder rond het materiaal van de opspanning, niet het materiaal dat eerdere bewerkingen hebben verwijderd.
- Elk niveau wordt gecontroleerd tegen het werkstuk, vergroot met het over te houden materiaal, en het hele programma nogmaals met de werkelijke kogel tegen het werkstuk. Verify verwijdert het materiaal beweging voor beweging, zodat de schacht en de gereedschapshouder van elk niveau worden gecontroleerd tegen het materiaal dat de niveaus ervoor hebben overgelaten.
- **Do not touch** werkt op elk niveau net zoals op de nabewerkingsgang: elk niveau stopt vóór een beschermd item en gaat erna verder, en elke verbinding en elke overgang tussen niveaus wordt tegen de items gecontroleerd. Een niveau waarop door de beschermde items niets te frezen overblijft, vervalt, en de opmerkingen melden dat.
- De verbindingscilinder en de veiligheidsafstandscilinder worden waar nodig vergroot, zodat de kogelfrees vrij blijft van het materiaal. De Notes vermelden wanneer dit gebeurt.
- **Max passes** begrenst het aantal niveaus. Materiaal dat meer niveaus nodig heeft, wordt geweigerd en nooit in minder niveaus gefreesd. Deze waarde kan alleen samen met een snijdiepte worden ingesteld: als u de snijdiepte terugzet op één gang, wordt de waarde gewist.
- De Notes geven de snijdiepte, de niveaus en hun cilinders, en elk vervallen niveau.
- Als het veld leeg is, krijgt u hetzelfde programma als voorheen, en het projectbestand schrijft de sleutels niet weg. Stel via MCP `stepdown` en `max_passes` in de `params` van `add_operation` of `edit_operation` in.
- Voor een snijdiepte zijn het materiaal van de opspanning en een kogelfrees nodig die tot in het midden verspaant: elk deel wordt benaderd door langs de radius in te steken in het materiaal dat het niveau erboven heeft overgelaten. Een **Lateral shift** werkt met een snijdiepte; voorloophoek en zijdelingse helling blijven bij dit type geweigerd, met of zonder snijdiepte.
- Een snijdiepte met **Tangential lead** ingeschakeld wordt geweigerd, met een melding die dit bij naam noemt. Een in- of uitloopbeweging wordt gecontroleerd tegen het werkstuk, niet tegen het materiaal dat de niveaus erboven hebben overgelaten, en de boog ervan loopt voorbij het begin van het deel: voorbij het einde van het werkstuk is dat materiaal dat geen enkel niveau heeft gefreesd. Schakel de in- en uitloop uit voor de niveaus van de voorbewerking; de nabewerking zonder snijdiepte kan die behouden. Een snijdiepte die niet groter is dan 0, een Max passes kleiner dan 1, of een Max passes zonder snijdiepte wordt geweigerd wanneer u deze toepast of het bestand opent.

**Veelvoorkomende weigeringen:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided bewerkt geselecteerde ketens van kanten); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (een kogelfrees, vlakke vingerfrees of torusfrees is nodig); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (de spaangroeflengte van de torusfrees is kleiner dan de afrondingsstraal; gebruik een torusfrees waarvan de spaangroef de hele hoek bereikt); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (over te houden materiaal is voor een vlak gereedschap of een torusfrees nog niet bewezen); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (de geleideketen keert terug langs de as; kies een kant die in de richting van de gang langs het stuk loopt); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (de geleideketen is axiaal korter dan één kogeldiameter; kies een langere geleiding); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (de geleideketens spreken elkaar tegen op een axiale positie; kies geleidingen die één groef van het stuk volgen, of geleidingen op verschillende posities); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (de kogel zou de rotatie-as kruisen; gebruik een kleinere kogel); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (een zijdelingse verschuiving vereist een opgegeven rotatie-as); "Rotary Guided: a stepdown needs the setup's stock ..." (een snijdiepte vereist het uitgangsmateriaal van de opspanning); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (bij een snijdiepte begint elk deel met insteken langs de radius; deze kogel verspaant niet tot in het midden); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (bij een snijdiepte wordt elk niveau alleen langs de radiale lijn van het insteken bewezen tegen het materiaal dat de niveaus erboven hebben overgelaten; schakel de tangentiële in- en uitloop uit of laat de snijdiepte leeg); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (er zijn meer niveaus nodig dan max passes toestaat; verhoog max passes of de snijdiepte); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes begrenst de niveaus van de snijdiepte - stel een snijdiepte in of wis max_passes). Op een machine met een beperkte slag van de draaitafel wordt een gang die voorbij die slag draait geweigerd, en wordt het posten geblokkeerd met een melding die dit bij naam noemt.

## Meerassig voorbewerken

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Aanzicht van voorbewerkingsniveaus met gereedschapsassen die bij wanden schuin staan.](../../../operation-paths.svg#MultiAxisRough)

**Voor:** de voorbewerking niveau voor niveau van 3D Pocket, beweging voor beweging, met de spil schuin gesteld waar een wand of hoek dat vereist en verticaal waar een bodem dat niet vraagt. Kies deze boven 3D Pocket wanneer de schacht of de gereedschapshouder bij een verticale stand tegen een diepe wand zou komen.

**Selecties:** geen; de voorbewerking gebeurt rond het hele model. Net als een [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) op het hele model ruimt deze uit tot aan de omtrek van het materiaal, ook materiaal ver van het silhouet, en loopt door over open monden van inkepingen zonder een richel ter grootte van de gereedschapsradius achter te laten. Andere werkstukken blijven door dezelfde controles beschermd.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Hoogtes | Snijdiepte | 5 |
| Gangen | Zijdelingse aanzet / Over te houden materiaal | 3 / 0 |
| Gangen | Strategie | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gangen | Voorloop / zijdelingse helling / maximale helling | 0 / 0 / 90 |
| Gangen | Botsingen van de schacht vermijden | uit |
| Gangen | Tolerantie | 0.05 (het verificatiebudget) |
| Contour benaderen / Contour verlaten | Insteek | Insteken |

De weigeringen zijn die van 3D Pocket, plus de bovenstaande controles van de stand.

<a id="multi-axis-deburr"></a>

## Meerassig afbramen

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Doorsnede van een afschuinfrees (gereedschap) die schuin op een kantbreuk staat, met één flank van de kegel in het vlak van de afschuining.](../../../operation-paths.svg#MultiAxisDeburr)

**Voor:** de kantbreuk van [Afbramen](@/guide/operations/operations-3d.md#deburr) met de gereedschapsas op elke kantbreuk schuin gesteld. Eén flank van de kegel ligt in het vlak van de afschuining, zodat kanten die een verticale kegel niet kan bereiken dezelfde kantbreuk krijgen.

**Selecties:** geen; net als Afbramen zoekt deze bewerking de blootliggende kanten van het model, met dezelfde kantfilters en breukmaat. Het materiaal moet het bronmodel zelf zijn. De opspanning kan andere werkstukken bevatten. Elke beweging wordt daartegen gecontroleerd bij de eigen helling, en ook terwijl de helling verandert. Het gereedschap wijkt niet uit voor een ander werkstuk: een baan die er een binnengaat, wordt toch gemaakt, maar Verify markeert die en de postprocessor weigert haar. Dezelfde controle wordt bij het posten opnieuw uitgevoerd, zodat ook een werkstuk dat u later toevoegt of verplaatst wordt gevonden.

Een gesloten kantenlus die naar het gereedschap toe draait, zoals de mond van een venster of de rand van een pocket, wordt in één keer helemaal rondom gefreesd. In elke hoek draait het gereedschap waar de puntlijnen van de twee kanten elkaar ontmoeten (het verstek), niet op het hoekpunt, zodat de hoek en beide uiteinden van elke rechte kant de kantbreuk krijgen.

**Gereedschap:** een afschuinfrees. Een ander type gereedschap wordt geweigerd ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (Meerassig afbramen legt een flank van de kegel op de kantbreuk - hiervoor is een afschuinfrees nodig, ...)).

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Breedte van de kantbreuk | 0.5 |
| Geometrie | Minimale kanthoek | 40 |
| Geometrie | Onbereikbare kanten | Overslaan met opmerking (of weigeren) |
| Gangen | Asmodus | 5-assige helling (of 4-assige draaitafel, A om X) |
| Gangen | Voorloop / naloop / max. helling | 0 / 0 / 30 |
| Gangen | Bewaking van schacht en gereedschapshouder | Altijd aan |

De maximale helling, de voorloop en de naloop zijn elk begrensd tot 0 tot 85 graden, en 0 is toegestaan. Een waarde buiten het bereik wordt geweigerd met veldnaam, bereik en waarde, bijvoorbeeld "max_tilt_deg must be from 0 to 85 degrees (got 86)". Een schuinstand, het verschil tussen voorloop en naloop, die groter is dan de maximale helling, wordt geweigerd met de drie waarden. MCP `list_operation_types` vermeldt het bereik van de drie velden.

**Bereik.** Hier wordt de maximale helling gemeten vanaf de natuurlijke stand van de kant, en voorloop min naloop moet daarbinnen blijven. Een kant zonder vrije stand binnen de maximale helling is buiten bereik: **Skip with note** slaat die over en breekt de andere, **Refuse** stopt de bewerking. De kegel, de schacht en de gereedschapshouder worden bij elke stand tegen het werkstuk gecontroleerd. Wanneer er blootliggende kanten zijn maar geen enkele stand er een van bereikt, wordt de bewerking geweigerd met "no pose reaches the picked edges" (geen stand bereikt de geselecteerde kanten) (of de blootliggende kanten binnen het geprogrammeerde venster). De melding geeft de maximale helling, het aantal segmenten daarbuiten en het aantal dat door de schacht, de gereedschapshouder of de kegel wordt geblokkeerd, elk met de eerste plaats ervan. Verhoog **Max tilt**, gebruik Axis5, gebruik een gereedschap dat verder uit de houder reikt, of breek die kanten in een andere opspanning.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
