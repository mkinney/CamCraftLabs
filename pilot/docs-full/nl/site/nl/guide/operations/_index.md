+++
title = "Bewerkingen"
description = "De soorten bewerkingen, hun instellingentabbladen en het genereren van gereedschapsbanen."
sort_by = "weight"
weight = 3
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Een bewerking is één verspaningsstap: een gereedschap, een te bewerken gebied en de manier van bewerken. Het lint toont de bewerkingsgroepen die de gemonteerde machine kan uitvoeren, dus een freesdocument heeft geen bewerkingen voor draaien en een draaibankdocument geen 3D-frezen. Een draai-freesmachine (een draaibank met aangedreven gereedschap) toont beide.

## Soorten bewerkingen

| Groep | Bewerkingen |
|---|---|
| Frezen 2D | Vlakfrezen, Contour, Kamer, Gleuf, Gleuf wervelfrezen, Gleuf met achtersnijding, Overtrekken, Adaptief, Offset, Graveren, V-Carve, Afschuining, Cirkelvormig, Schroefdraad |
| Frezen 3D | 3D-kamer, 3D-nabewerken, Afbramen |
| Boren | Boor, Boring, Sonde |
| Meerassig | 5-assige contour, 5-assig parallel, Swarf, Geav. Swarf, Draaitafelcontour, Draaitafel parallel, Draaitafel-offset, Draaitafel-flow, Draaitafel geleid, Meerassig voorbewerken, 5-assige flow, Meerassige contour, Meerassig afbramen |
| Draaien | Vlakdraaien, Profiel voorbewerken, Profiel nabewerken, Groef voorbewerken, Groef nabewerken, Afsteken, Schroefdraadsnijden, Afschuining, Kegel, Meervoudige gang, Vormdraaien, Boring |
| Plasma | Plasmaprofiel, Centerpons |
| Draadvonken | Draadcontour |
| Zinkvonken | Zinkvonken, Zijwaarts vonken |
| Waterstraal | Waterstraalprofiel |
| Laser | Laserprofiel |

Elke soort 3D-frezen heeft een eigen sectie, met de instellingen, standaardwaarden en veelvoorkomende weigeringen, in [Bewerkingen voor 3D-frezen](@/guide/operations/operations-3d.md).

Sommige soorten hebben meerdere strategieën. De 3D-soorten omvatten adaptief voorbewerken per niveau, waterlijn, parallel, scallop, radiaal, spiraal, morph, flow, pencil en nabewerking van steile en vlakke gebieden. Boor omvat cycli voor centreren, boren, universeel-diepboren, diepboren, tappen en boring, en **Detect holes** zoekt voor u de gaten in het model. Bewerkingen voor frezen kunnen ook geïndexeerd (3+2) worden uitgevoerd op een gekanteld vlak, op een machine die een helling kan instellen.

Elke soort 2D-frezen en gatbewerking heeft een eigen sectie, met de instellingen, standaardwaarden en veelvoorkomende weigeringen, in [Bewerkingen voor 2D-frezen](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## De instellingentabbladen

De pagina van een bewerking groepeert de instellingen op tabbladen. Een soort toont alleen de tabbladen waarvoor hij instellingen heeft. 2D-contour is de uitzondering: de pagina daarvan is één kolom met inklapbare groepen en een statusbalk bovenaan (zie [2D-contour](@/guide/operations/operations-2d.md#2d-contour)).

De tabbladen zijn:

- **Geometry:** het gereedschap en wat er bewerkt moet worden. Kies vlakken, randen of lussen in de viewport en stel daarna de insluiting, verschuiving, verlenging en extra of open begrenzingen in, als de soort een gebied heeft. Wanneer **Source** op Selection staat, verschijnt de knop **Align WCS (3-2-1)** alleen bij soorten die keuzes voor een referentie-oppervlakte, referentielijn of referentiepunt aannemen (een plat vlak, een rechte keten van randen en een hoekpunt of boring). Draaitafel-flow, Draaitafel geleid, Meerassige contour, Draadcontour, Zinkvonken en Zijwaarts zinkvonken nemen zulke keuzes niet aan en tonen dus geen knop.
- **Heights:** de hoogten voor de veiligheidsafstand, het terugtrekken, de bovenkant en de onderkant, en vanaf waar elke hoogte wordt gemeten.
- **Passes:** zijdelingse aanzet, snijdiepte, over te laten materiaal en de eigen strategie-instellingen van de soort.
- **Lead in / Lead out:** hoe het gereedschap het materiaal ingaat, tussen niveaus beweegt en het materiaal verlaat, en de verbindingen tussen de gangen.
- **Feeds:** spiltoerental en aanzetsnelheden.
- **Machine:** alleen bij de weinige soorten die een eigen machinefunctie aansturen.

Wijzigingen op een pagina blijven in afwachting totdat u op **Apply** of {{ <icon name="act-generate" /> }} **Generate** klikt. **Close** en het overschakelen naar een andere pagina passen ze ook toe; **Discard edits** in het menu met meer opties van de pagina verwerpt ze. Toegepaste wijzigingen kunt u ongedaan maken met Ctrl+Z (Cmd+Z op macOS).

Elke soort voor draaien heeft een eigen sectie, met de instellingen, standaardwaarden en veelvoorkomende weigeringen, in [Bewerkingen voor draaien](@/guide/operations/operations-turning.md).

## Wat een klik selecteert

**Pick**-knoppen hebben in rust een lichte selectietint. Een geactiveerde knop gebruikt de volle selectiekleur en een omtrek. Zo wordt het actieve keuzedoel aangegeven. Beweeg de muisaanwijzer over een geselecteerd vlak, een geselecteerde rand of hoek in de viewport om de bijbehorende regel op het tabblad Geometry te markeren.

Elke pagina die een keuze uit de viewport aanneemt (bewerkingsgeometrie, begrenzingen, uitlijning van de opspanning, verbindingen van de werkstukhouder, de werkoorsprong) volgt dezelfde regel:

- **Een vlak is het hele vlak.** Als u ergens op een plat vlak of op een vloeiende gebogen wand klikt, wordt het geheel geselecteerd, nooit een van de driehoeken waarmee het model wordt getekend.
- **Een klik selecteert één vlak; een dubbelklik selecteert de tangente vlakken.** Een gewone klik selecteert het ene vlak onder de cursor. Een dubbelklik voegt de vlakken toe die er zonder vouw op aansluiten (een afronding en de wanden die deze verbindt), in dezelfde stap voor ongedaan maken als de eerste klik. De hint van de modus Face zegt dit: "Click: one face · Double-click: tangent faces" (klik: één vlak · dubbelklik: tangente vlakken). Een kaderselectie neemt één item voor elk plat of gebogen vlak. **Do not touch** volgt dezelfde regel: een klik beschermt één vlak en een dubbelklik beschermt de tangente band.
- **Een rand is een echte modelrand:** waar twee vlakken in een vouw samenkomen, of de open rand van een oppervlaktemodel (een model zonder dikte). De lijnen tussen de driehoeken binnen een vlak, of rond een vloeiende wand, zijn nooit selecteerbaar.
- **Een punt is een hoek** waar modelranden samenkomen, of het uiteinde van een open rand. Een hoekpunt binnen een vlak of langs een ronde rand is geen punt.
- **Alleen wat u kunt zien.** Een klik neemt de voorste oppervlakte, en een rand of hoek alleen wanneer die daar zichtbaar is. Niets achter het stuk wordt erdoorheen geselecteerd; draai het aanzicht om erbij te kunnen.
- **Alleen waar de pagina om vraagt.** Bij een kenmerk wint een hoek van een rand en een rand van een vlak, maar alleen tussen de soorten die de pagina aanneemt: een referentievlak wordt gekozen via een modelvlak, dus het springt nooit naar een rand.

De modus Edge selecteert het vlak tussen de randen wanneer er geen rand onder de cursor ligt; Alt+click (Option+click op macOS) selecteert één randsegment in plaats van de hele keten. Dezelfde regel geldt voor keuzes die een AI-agent via MCP met een feature-id maakt: een id die een klik niet had kunnen selecteren, wordt geweigerd, waarbij de melding die id noemt.

## Volgorde

Bewerkingen worden gepost in de volgorde waarin de browser ze toont. Welke volgorde u moet kiezen, en waarom, staat in [Volgorde van bewerkingen](@/guide/check-and-post/order-of-operations.md).

## Bewerkingsrecepten

Een bewerkingsrecept bewaart de instellingen van een bewerking die goed heeft verspaand, zodat u ze opnieuw kunt gebruiken op andere geometrie. Het bevat de soort van de bewerking, het gereedschap, elke parameter (dieptes, snijdiepte, aanzetten, bruggetjes, in- en uitloopbewegingen, hellende insteken) en het geldende werkstukmateriaal. Recepten worden bewaard in uw eigen receptenbibliotheek, niet in het document.

- **Opslaan:** klik met de rechtermuisknop op een bewerking in de browser en kies **Save as Cut Recipe**. Typ een **Recipe name** en klik op **Save**. Bij een naam die al in de bibliotheek staat, wordt eerst om bevestiging gevraagd voordat dat bewerkingsrecept wordt vervangen.
- **Toepassen:** klik met de rechtermuisknop op de regel **Operations** en kies **Apply Cut Recipe…**. Kies een bewerkingsrecept en klik daarna op **Apply to Current Pick** om de bewerking toe te voegen op het model of de geometrie die u had geselecteerd voordat u de lijst opende, of op **Apply to Stock**. De nieuwe bewerking is één stap voor ongedaan maken en wordt pas gegenereerd wanneer u haar genereert.

Een recept wordt geweigerd, met vermelding van de naam van het recept, wanneer het gereedschap ervan niet meer in het document staat, of wanneer het materiaal ervan niet het geldende materiaal is; ook elke controle van een nieuwe bewerking is van toepassing. Via MCP doen `save_cut_recipe`, `list_cut_recipes` en `apply_cut_recipe` hetzelfde. In het geopende venster wacht `save_cut_recipe`, `rename_cut_recipe` of `delete_cut_recipe` van een agent totdat u het schrijven van het bestand toestaat.

Dit recept is niet hetzelfde als de snijgegevens van een waterstraal- of lasergereedschap (per materiaal en dikte, gebruikt bij het snijden) op de pagina [Machines](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Genereren

{{ <icon name="act-generate" /> }} **Generate** berekent de gereedschapsbaan en controleert deze. Een bewerking kan in een van drie toestanden zijn (aangegeven door het pictogram in de browser):

- {{ <icon name="badge-never" /> }} **Never generated:** er is nog nooit iets voor gegenereerd.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** iets waarvan de bewerking afhangt (het model, het uitgangsmateriaal, het gereedschap, de nulpuntverschuiving of de eigen instellingen) is gewijzigd sinds het genereren. Genereer haar opnieuw.
- {{ <icon name="badge-ok" /> }} **Up to date:** de gereedschapsbaan in de cache komt overeen met de invoer ervan.

In de desktopapp wordt een gereedschapsbaan op de achtergrond gegenereerd. Terwijl dit loopt, toont een kaart bovenaan in het midden van de viewport **Genereren** met de naam van de bewerking, "(2 of 5)" wanneer er meer bewerkingen op hun beurt wachten, het aantal seconden dat het al loopt, een voortgangsbalk en een knop **Cancel generation**. De kaart verdwijnt wanneer de gereedschapsbaan klaar is, wanneer het genereren wordt geweigerd (de reden blijft in de kaart **Issues** staan) of wanneer u annuleert. Bij annuleren blijft de oude gereedschapsbaan behouden en vervallen de wachtende bewerkingen.

Het venster blijft intussen bruikbaar: u kunt het aanzicht draaien, selecteren en bewerken. Als u de bewerking wijzigt, ongedaan maakt of verwijdert terwijl ze wordt gegenereerd, wordt het resultaat verworpen en vraagt een melding u om ze opnieuw te genereren. Zo overschrijft een oud resultaat nooit nieuwere instellingen. **Regenerate all stale** gebruikt dezelfde achtergrondworker en voortgangskaart. De hele reeks komt binnen als één stap die u ongedaan kunt maken. **Cancel generation** stopt de reeks zonder de oude gereedschapsbanen te vervangen. Een afzonderlijke Generate die u intussen start, wacht tot de reeks klaar is.

Wanneer CamCraft voor een deel van een bewerking geen veilige baan kan berekenen {{ <icon name="badge-warning" /> }}, krijgt u geen gedeeltelijke of gegokte baan: het genereren stopt met een melding die de instelling of de geometrie noemt die de oorzaak is. Bewegingen die de controles als onveilig aanmerken, worden in de viewport gemarkeerd, en op een melding die een plaats noemt, kunt u klikken om die plaats in beeld te brengen.

### Status Failed, voortgang en Cancel

Als het genereren wordt geweigerd, ontstaat een vierde status, **Failed**: de bewerking slaat de reden en de plek op, toont de reden op de plaats waar ze de status van de bewerking toont en wordt nooit gepost. Zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat deze status opheft.

Terwijl een taak loopt, tonen de bewerkingspagina en de voortgangskaart hoe ver ze is. Een 3D-bewerking toont een percentage, of "step 7" wanneer alleen stappen worden geteld. Een 2D-bewerking toont geen percentage: de kaart bovenaan het aanzicht toont de bewerking, het aantal seconden dat ze al loopt en een lege balk, en de statusregel van de bewerkingspagina meldt alleen "Generating". Alleen wanneer de generator het totaal kent, vult de balk zich en verschijnt er een percentage. Het percentage gaat nooit terug en geeft pas 100 % aan wanneer de gereedschapsbaan klaar is.

**Cancel generation** in de overlay stopt de worker bij zijn volgende controlepunt. Een geannuleerde taak schrijft geen gereedschapsbaan en geen vermelding in de geschiedenis, dus een bewerking die nooit is gegenereerd, blijft niet gegenereerd, en een oude gereedschapsbaan behoudt haar eigen aanduiding: actueel of verouderd. Cancel wist ook de taken die in de wachtrij staan en een Regenerate All-ronde. Een 2D-generator wordt alleen op zijn twee controlepunten gestopt: bij annuleren na het tweede punt wordt het resultaat verworpen, maar de berekening kan op de achtergrond worden voltooid. Openstaande problemen van een bewerking, ook van een mislukte, worden ook getoond op [De kaart Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Controleren

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} wanneer verborgen) toont alle gereedschapsbanen in de cache tegelijk.
- {{ <icon name="act-simulate" /> }} **Simulate** speelt het programma af op het ruwe materiaal. De afspeelkaart onderaan het aanzicht heeft knoppen voor terug, afspelen of pauzeren en vooruit, een tijdlijn met voor elke bewerking een segment met naam, de tijd, de snelheid en **Stop**, waarmee u de simulatie verlaat. Klik of sleep op de tijdlijn om de afspeelkop te verplaatsen; klik op de naam van een bewerking om naar het begin ervan te gaan. Houd de muis boven het deel van de tijdlijn van een bewerking om de naam, de tijd en het begin en einde ervan te lezen. De tijden van alle bewerkingen vormen samen de totale tijd. De tijdlijn telt geen gereedschapswissels, pauzes of wisselingen van opspanning mee. Dit zijn simulatietijden: ze gebruiken de snelheden van de machine, en de ijlgang naar een bewerking telt mee bij die bewerking. Ze verschillen van de schattingen in de gereedschapslijst, op de bewerkingspagina, op het opspanningsblad en in MCP, die de eigen baan van elke bewerking rekenen met een ijlgang van 100 mm/s en 20 s optellen voor elke gereedschapswissel. In een venster dat te laag is voor de kaart, blijven Pause en Stop in een smalle strook rechtsonder in het aanzicht staan. **Next op** (Page Down) en **Previous op** (Page Up) pauzeren het afspelen aan het begin van een bewerking, met het materiaal dat de eerdere bewerkingen overlaten. De uitlezing noemt de bewerking en het gereedschap dat verspaant, met zijn T-nummer. Een dun streepje op de tijdlijn geeft elke gereedschapswissel aan, en de knopinfo van elk segment geeft het T-nummer van de bijbehorende bewerking. Wanneer het venster te laag is voor de afspeelknoppen, houdt een smalle strook rechtsonder in het aanzicht **Pause** (of **Play**) en **Stop** beschikbaar, zodat u het afspelen altijd kunt stoppen.
- {{ <icon name="tree-stock" /> }} **Deviate** vergelijkt het bewerkte materiaal met het model en kleurt de plaatsen waar materiaal is blijven staan of waar het programma in het werkstuk heeft gesneden. **Frame rest** en **Frame gouge** brengen voor elk van beide de ergste plek in beeld.

De meerassige typen, Probe, Plasma Profile, Waterjet Profile, Laser Profile en de EDM-typen (Wire Contour, Sinker Burn, Sinker Side Burn) hebben elk een eigen naslagpagina, met instellingen, standaardwaarden en veelvoorkomende weigeringen: [Meerassige bewerkingen](@/guide/multi-axis/operations-multiaxis.md), [Tasten met de sonde](@/guide/operations/operations-probing.md), [Plasmasnijden](@/guide/operations/operations-plasma.md), [Waterstraalsnijden](@/guide/operations/operations-waterjet.md), [Lasersnijden](@/guide/operations/operations-laser.md) en [Draadvonken en zinkvonken](@/guide/operations/operations-edm.md).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
