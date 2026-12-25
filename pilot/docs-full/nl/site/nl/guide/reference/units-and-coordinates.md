+++
title = "Eenheden en coördinaten"
description = "In welke eenheid elk getal staat, en ten opzichte van welk assenstelsel elke coördinaat wordt gemeten."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

De meeste fouten met eenheden en coördinaten ontstaan door aan te nemen dat twee getallen dezelfde eenheid of hetzelfde nulpunt hebben terwijl dat niet zo is. Deze pagina vermeldt voor elk soort getal in CamCraft in welke eenheid het wordt gemeten en vanwaar.

## Documenteenheid en programma-eenheid

Binnen CamCraft is elke lengte altijd in millimeters. De **documenteenheid** (millimeters of inches, gekozen met de instelling **Units** op de pagina Setup > Stock) is slechts een lens: ze verandert hoe lengtes en voedingen worden weergegeven en ingevoerd, en hoe meldingen ze vermelden. Een in inches ingevoerde waarde wordt bij het invoeren omgezet naar millimeters, en de opgeslagen geometrie en parameters veranderen niet wanneer u de lens weer terugzet.

De **eenheid van het programma** is de eenheid die de post schrijft, en dat is de eenheid van het document: elke post krijgt die keuze doorgegeven, nooit die van het machinebestand.

- De meeste posts schrijven programma's in millimeters of inches. Stel het document in op inches en genereer het programma in inches.
- De posts Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM en Sodick LN2W schrijven alleen millimeters, en weigeren een document in inches met een melding die het bij naam noemt.
- De keuze voor de eindeenheid op de pagina **Post** ("Program's unit", "Inch (G20)", "mm (G21)") bepaalt alleen welk eenheidswoord een post die dit ondersteunt vóór het programma-einde schrijft, zodat de besturing niet in de andere eenheid achterblijft. Bij de standaardinstelling blijft de eigen eenheid van het programma gelden.

Controleer het eenheidswoord en enkele coördinaten van uw eerste programma voordat u het uitvoert.

<a id="imported-models"></a>

## Geïmporteerde modellen

- **STEP** legt de lengte-eenheid vast in het bestand. CamCraft leest die voordat er geometrie wordt opgebouwd: millimeters, meters en andere SI-voorvoegsels, en op omrekening gebaseerde eenheden zoals de inch, worden bij het importeren naar millimeters geschaald. De importsamenvatting op de statusregel noemt de eenheid, bijvoorbeeld `length unit: in (stated by the file)`. Een bestand waarvan de contexten elkaar tegenspreken, of waarvan CamCraft de eenheid niet kan omrekenen, wordt geweigerd met een melding die het bij naam noemt, in plaats van dat de eenheid wordt geraden.
- **Een STEP-bestand dat geen lengte-eenheid vermeldt** wordt nooit in een geraden eenheid gelezen. De desktopapp vraagt in welke eenheid het model is getekend: **Millimeters (mm)** of **Inches (in)**. Daarna importeert de app het bestand in die eenheid, en de samenvatting meldt `stated at import`. **Cancel** importeert niets. De vraag komt terug bij de volgende import van dat bestand. Een script of een MCP-client geeft de eenheid op met `units` (`"mm"` of `"in"`); zonder die opgave wordt de import geweigerd. Een gereedschapshouder of een werkstukhouder uit zo'n bestand wordt geweigerd: exporteer het bestand opnieuw met de eenheid.
- **STL** en **OBJ** bevatten geen eenheid. De lezers passen geen schaal toe, dus de getallen worden overgenomen zoals ze er staan, dat wil zeggen als millimeters. Een in inches geëxporteerd model komt daardoor 25.4 keer te klein binnen.
- **DXF- en SVG-profielen** zijn 2D-tekeningen die op het bovenvlak van het materiaal van een opspanning liggen (`import_dxf` en `import_svg` via MCP, `cam.importDxf` en `cam.importSvg` in scripts). Een DXF vermeldt de eenheid in `$INSUNITS`. Een SVG vermeldt de afmetingen in de `width` en `height` van het element `<svg>`: mm, cm, in, pt, pc of px (96 px per inch), met de `viewBox` voor de tekeneenheden. Een tekening die geen van beide vermeldt, wordt geweigerd met een melding die haar bij naam noemt, totdat u de eenheid van één tekeneenheid opgeeft (mm of in); die wordt nooit geraden. De Y-as van SVG wijst omlaag, daarom spiegelt CamCraft deze: de tekening ziet er zo uit als in Inkscape of Illustrator. Cirkelbogen blijven bogen; Béziers en andere ellipsen worden korte lijnstukken binnen 0.005 mm. Bij het importeren worden groepstransformaties toegepast en worden de labels of ID's van groepen op het hoogste niveau als schetslagen gebruikt. Het eenheidsachtervoegsel van een maat zoals `10MM` wordt gelezen zonder onderscheid tussen hoofdletters en kleine letters. Geef voor een SVG zonder fysieke afmetingen `units: "mm"` of `units: "in"` mee in de importopties. Laat voor een SVG met afmetingen `units` weg. De import slaat tekst, afbeeldingen, uitknippaden, maskers en markers over en telt ze in het antwoord. Zet tekst in de editor om naar paden voordat u exporteert. Vulling en lijn worden niet gelezen: een vorm met een lijn wordt geïmporteerd als zijn hartlijn, niet als de omtrek van de lijn. Om de omtrek op de machine te bewerken, zet u de lijn in de editor om naar een pad. Een stylesheet mag alleen regels voor opmaakkleuren en tekst bevatten. Een bestand met een regel die een vorm verbergt, verplaatst of van grootte verandert, met een animatie-element of met een verwijzing naar een DOCTYPE-entiteit wordt geweigerd met een melding die het bij naam noemt: door de import bewerkt de machine nooit een vorm die de editor met een andere grootte of helemaal niet toont.
- **Controleer na elke import de maat.** De pagina Stock vermeldt de grootte en de uiterste afmetingen van de modellen. Vergelijk één maat die u kent, bijvoorbeeld een dikke plaat van 2 in die als 50.8 mm moet worden afgelezen (of 2.0000 in met het document in inches). Een resultaat dat er 25.4 keer naast zit, betekent dat de eenheid van het bestand niet de aangenomen eenheid was.
- **Het STEP-facetbudget** is het grootste aantal driehoeken dat één STEP-import bij het tesselleren mag produceren (veld op de modelpagina; het argument `facetBudget` van `cam.import` in scripts). Het is een kwaliteitsgrens, geen eenheid, maar een te laag ingesteld budget geeft een grof model. Een waarde buiten het toegestane bereik wordt geweigerd met een melding die deze bij naam noemt, en het budget wordt alleen bij het model opgeslagen als het afwijkt van de standaardwaarde.

## Gereedschappen, gereedschapsbibliotheken, machines en gereedschapshouders

- Een bestand met een **gereedschapsbibliotheek** (`format: camcraft-tools`) heeft een optionele `units` op het hoogste niveau. De lezers accepteren alleen `mm` (of geen `units`) en weigeren al het andere ("lengths are mm"). Elk getal in het bestand is in millimeters, ongeacht de documenteenheid.
- Een **machinebestand** (`.mch`) vermeldt zijn eigen lengte-eenheid in `kinematics.default.units.length`: `mm`, of `inch` / `inches`. Staat er inch, dan vermenigvuldigt de lezer bij het laden elke afstand en elke afstand per minuut met 25.4, zodat slagen, de waarde voor veilig terugtrekken en vergelijkbare getallen in de eenheid van het bestand worden vermeld en in millimeters worden gebruikt. Het eigenschappenvenster van de machine toont de getallen zoals het bestand ze vermeldt. `units.angle` is in graden. Bij een andere lengte-eenheid dan mm of inch wordt het bestand geweigerd.
- **Gereedschapshouders en werkstukhouders** zijn driehoeksrasters (meshes) en volgen dus de regel voor modellen: de getallen in het raster zijn millimeters, tenzij een STEP-bestand iets anders vastlegt. Een STEP-bestand dat geen eenheid vastlegt, wordt daar geweigerd. Lengtes die aan gereedschaps- en MCP-commando's worden doorgegeven, zijn in millimeters, niet in de documenteenheid.

## Assenstelsels en coördinaten

1. **Modelassenstelsel.** De coördinaten van de geïmporteerde geometrie (in millimeters, nadat de STEP-eenheid is toegepast).
2. **Opspanningsassenstelsel.** Elke opspanning kan het stuk anders vasthouden: de uitlijning van het stuk is de starre transformatie van het modelassenstelsel naar de opspanning, die bepaalt welk vlak op de tafel ligt of welke rand langs X loopt. Het materiaal, het werkstukcoördinatenstelsel (WCS) en de werkstukhouders van de opspanning worden in dat assenstelsel geplaatst.
3. **WCS (werkstukcoördinatenstelsel).** Elke opspanning heeft er precies één: een oorsprong en assen. De keuzes die het vastleggen (de rollen oorsprong, X, Y en Z uit kenmerken in het weergavevenster, of het ankerraster) plaatsen allemaal hetzelfde commando in de wachtrij, dat ongedaan kan worden gemaakt. Hoogten "from the work offset" (vanaf de nulpuntverschuiving) lezen ditzelfde WCS.
4. **Woord voor de nulpuntverschuiving.** `G54` tot en met `G59` is alleen het label dat de post schrijft voor het werkstukcoördinatenstelsel (WCS) van de opspanning. Het wijzigen ervan verplaatst niets; het selecteert geen opgeslagen oorsprong. Een opspanning zonder label schrijft `G54`. Een programma in één bestand waarin twee opspanningen hetzelfde woord met verschillende plaatsingen schrijven, wordt geweigerd, omdat de besturing één register per woord heeft.
5. **Machineassenstelsel.** De eigen coördinaten van de besturing. Het programma is uitgedrukt in het werkstukcoördinatenstelsel (WCS): de post trekt de oorsprong van het WCS af van de wereldcoördinaten, en de besturing telt er tijdens het uitvoeren zijn opgeslagen waarde van `G54` weer bij op. Het machinenulpunt is wat u door aanraken in de besturing hebt ingesteld.

De post verwerkt translatie, en een om Z geroteerde nulpuntverschuiving bij de posts en bewerkingen die dat ondersteunen (verrekend in XY, of via de eigen rotatie van de besturing). Een gekantelde nulpuntverschuiving wordt geweigerd met een melding die deze bij naam noemt. Een rotatie om Z wordt ook geweigerd waar deze niet is geverifieerd, bijvoorbeeld bij tasten, vonken (EDM), draaien, werk met een rotatieas, meerassig werk en gekanteld 3+2-werk; gebruik daar de uitlijning van het stuk in de opspanning.

**Waarom het Z-nulpunt belangrijk is.** Elke Z in de uitvoer is relatief ten opzichte van de oorsprong van het WCS-coördinatenstelsel. Ligt de oorsprong op de bovenkant van het ruwe materiaal, dan komt een diepte van 5 mm in de uitvoer als `Z-5`; ligt ze op de tafel, dan komt dezelfde gang in de uitvoer als een positieve Z. Stel in de besturing het nulpunt door aanraken in op de plaats waar u de oorsprong van het WCS-coördinatenstelsel hebt gelegd, anders is het programma over het verschil verschoven.

## Ruw materiaal

Het ruwe materiaal is een blok, cilinder of body uit een model die in het assenstelsel van de opspanning is geplaatst, net als het WCS-coördinatenstelsel. De oorsprong van het WCS-coördinatenstelsel is het nulpunt van waaruit het programma is geschreven, en het ruwe materiaal is alleen het materiaal; het ene legt het andere niet vast. Bij een blok of cilinder die recht staat ten opzichte van de assen van de opspanning, blijft bij het verdraaien van het werkstuk de toegave van het ruwe materiaal aan elke kant behouden, zodat boven boven blijft. Een tweede opspanning kan in plaats daarvan het materiaal overnemen dat de vorige opspanning overlaat.

## Draaitafelassen en draaibanken

- Hoeken zijn overal in graden: machinebestanden, slagen van draaitafels en programmawoorden.
- De `axis`-vector van een draaitafelas geeft de richting ervan, en het teken van de vector is de draairichting: `[1, 0, 0]` betekent dat een positieve A het gereedschap volgens de rechterhandregel om +X draait ten opzichte van het werkstuk. Een machine die de andere kant op draait, vermeldt `[-1, 0, 0]`, en de Tormach-post keert daarvoor het teken van zijn A-woorden om.
- Posts voor draaibanken (Fanuc Lathe, Tormach lathe) gebruiken X als **diameter**: het X-woord is tweemaal de straal vanaf de spilas, in het G18-vlak (ZX).

## Veelgemaakte fouten

- Een schema of script dat een agent de verkeerde eenheid opgeeft voor een offset van een gereedschapshouder, zou de gereedschapshouder een factor 25.4 verkeerd hebben geplaatst: getallen voor gereedschap en MCP zijn in millimeters, wat het document ook toont.
- Een STL- of OBJ-bestand in inches dat zonder controle van de afmetingen is geïmporteerd (25.4 keer te klein).
- Het Z-nulpunt vanaf de verkeerde plaats meten, of een opspanning het label `G55` geven terwijl het nulpunt van `G55` in de besturing nooit door aanraken is ingesteld.
- De getallen van een machinebestand als millimeters lezen terwijl het bestand `inch` vermeldt.
- Een X-woord van een draaibank als straal lezen.
- Een getal in een weigering in de verkeerde eenheid lezen: controleer de eenheid die de melding vermeldt.

Zie ook [Opspanningen](@/guide/set-up/setups.md) en [Posten](@/guide/check-and-post/posting.md).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
