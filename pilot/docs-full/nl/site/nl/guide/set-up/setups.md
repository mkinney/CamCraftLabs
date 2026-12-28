+++
title = "Opspanningen"
description = "Ruw materiaal, nulpuntverschuivingen, machines, posts en werkstukhouders, per opspanning."
weight = 1
aliases = ["guide/setups/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Een opspanning bevat het ruwe materiaal, de nulpuntverschuiving, de machine, de post, de werkstukhouders en het gereedschap voor één keer opspannen. **Create first setup** (Setup > Setups) maakt van het ruwe materiaal en de nulpuntverschuiving van het document een expliciete opspanning. **New setup** voegt er nog een toe. Een lege opspanning zonder overgenomen machine gebruikt de **Set as default**-machine van de Machines Library. Mislukte en onderdrukte bewerkingen tellen mee. **Issues** licht overgeslagen of geweigerde standaardmachines toe zolang de opspanning in het geopende project staat en geen machine heeft.

## De opspanning in de browser

Elke opspanning verschijnt in de browser. Klik op de eigen rij van de opspanning {{ <icon name="tree-setup" /> }} voor de bijbehorende pagina **Settings**: of het de actieve opspanning is, waar het ruwe materiaal vandaan komt, hoe het werkstuk is uitgelijnd en welk label voor het WCS-coördinatenstelsel de post schrijft. Daaronder staan de rijen van de opspanning:

- {{ <icon name="tree-wcs" /> }} **WCS:** de nulpuntverschuiving van de opspanning.
- {{ <icon name="tree-stock" /> }} **Stock:** het ruwe materiaal van de opspanning.
- {{ <icon name="tree-op-group" /> }} **Operations:** de bewerkingen van de opspanning.
- {{ <icon name="tree-machine" /> }} **Machine:** de machine van de opspanning. Deze kan de machine van het document volgen of een eigen machine hebben. **Load machine (.mch)** laadt een machinebestand. In de browser blijft een machine- of postbestand dat u laadt de duur van de sessie behouden en is het in de lijsten gemarkeerd met **(this session)**. Het laden van een bestand waarvan de machinenaam al in gebruik is, met een andere tekst, wordt geweigerd en het origineel blijft beschikbaar. Een afzonderlijk machine- of postbestand van meer dan 32 MiB wordt geweigerd voordat de browser het leest. Bij een machine die het werkstuk op een draaitafel draait, vermeldt deze pagina ook de oorsprong van het WCS-coördinatenstelsel van de opspanning vanaf het draaipunt van de draaitafel, die de post nodig heeft: zie [Zwenking van de indextafel](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** de postprocessor waarmee de opspanning schrijft: een ingebouwde post, of **Load post (.cps)** voor een eigen script.
- {{ <icon name="tree-fixture" /> }} **Werkstukhouders:** bankschroeven, klemmen en andere werkstukopspanning, geïmporteerd of geplaatst vanuit de bibliotheek met werkstukhouders. Zie [Werkstukopspanning en werkstukhouders](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Gereedschapslijst:** de gereedschappen die de bewerkingen van deze opspanning gebruiken, in wisselvolgorde.

![Overzicht van een opspanning in CamCraft met de boomstructuur van de browser, het stuk, de omtrek van het materiaal, de nulpuntverschuiving en de gegenereerde 2D-gereedschapsbanen](../../../images/guide/setup-overview.png)

## Groepen in de browser

Modellen kunnen in de browser worden geordend in blijvende **modelgroepen**. Een groep heeft een vaste sleutel (`ModelGroup1`, `ModelGroup2`, ...) die nooit verandert, en een weergavenaam die u kunt wijzigen. Een model behoort tot hoogstens één groep, en een groep bevat geen geometrie: ze is nooit de bron van een bewerking en ze verandert het materiaal, de simulatie en de geposte uitvoer niet.

Klik met de rechtermuisknop op een model en kies onder **Group** voor **Add to group…** (dit biedt **New model group…** en de bestaande groepen), **Move to group…** of **Remove from group**. Klik met de rechtermuisknop op de rij van een groep voor **Rename**, **Add models…**, **Hide group** of **Show group**, en **Delete group (keep models)**. Een groepsrij opent de pagina Model Group; ze selecteert de groep en niet de leden ervan. Een uitklapknop op de rij toont of verbergt de leden. **Hide group** verbergt de leden in de weergave bovenop het eigen oogje van elk model, zodat een model dat u had verborgen, verborgen blijft wanneer de groep weer wordt getoond. Als u een groep verwijdert, blijven de modellen ervan behouden, en als u het verwijderen van een model ongedaan maakt, komt het weer op zijn plaats in zijn groep.

Groepen worden in het projectbestand opgeslagen, en een bestand zonder groepen blijft ongewijzigd. De MCP-tools `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` en `remove_model_from_group` doen hetzelfde als de browser, elk als één stap voor ongedaan maken. Groepstransformaties, kopieën, patronen en geneste groepen maken geen deel uit van deze release.

<a id="place-a-dxf-profile"></a>

## Een DXF-profiel plaatsen

Een DXF-tekening is een profiel op het materiaal van één opspanning, geen volumemodel. Maak eerst het materiaal aan. Open op de pagina **Stock** **DXF profiles** en kies **Add DXF profile…**. In de desktopapp kunt u ook één `.dxf`-bestand op het venster neerzetten om het op het materiaal van de actieve opspanning te importeren. Neerzetten zonder materiaal wordt geweigerd: "make a stock first (Setup > Stock)" (maak eerst materiaal aan). Neerzetten in de browser wordt geweigerd; gebruik voor deze werkwijze de desktopapp.

De automatiseringsopdrachten `import_dxf` (MCP) en `cam.importDxf(path, { setup, units, join_tol, name })` (script) plaatsen het op de bovenkant van het materiaal, op de oorsprong van het materiaal. Bij blok- en cilindervormig materiaal is die oorsprong het XY-middelpunt. Materiaal dat wordt verplaatst of in maat wordt gewijzigd, neemt zijn profiel mee.

Elke profielrij heeft **Profile X**, **Profile Y** en **Profile angle (deg)**. Kies **Place profile** om de plaatsing toe te passen, **Hide profile** of **Show profile** om de zichtbaarheid te wijzigen, of **Delete profile** om het te verwijderen. Zo plaatsen X 10 mm, Y 5 mm en hoek 90 de tekening 10 mm in de breedte en 5 mm in de lengte op het vlak van het materiaal, een kwartslag gedraaid. Het equivalent voor automatisering is `move_dxf_profile`. Het profiel blijft op dat vlak; het heeft geen eigen Z-verplaatsing. Importeren, plaatsen en verwijderen kunnen ongedaan worden gemaakt; verbergen is een weergavetoestand.

Een tekening zonder eenheden wacht bij **DXF units** en toont haar breedte en hoogte volgens beide interpretaties. Kies **Millimeters** of **Inches** op basis van de eenheden waarin de tekening bedoeld is. **Cancel** plaatst niets; CamCraft raadt nooit naar de eenheden. Automatisering weigert de import totdat de eenheden zijn opgegeven. Lees in het importoverzicht welke DXF-items zijn overgeslagen.

Twee fouten in een tekening kosten niet langer de hele omtrek. Een herhaald hoekpunt van een polylijn (een segment met lengte nul) wordt overgeslagen en in het importoverzicht geteld als "zero-length polyline segment" (polylijnsegment met lengte nul), waar het voorheen tot weigering van de tekening leidde. Een lijn of boog waarvan de uiteinden binnen de verbindingstolerantie liggen, wordt afzonderlijk geweigerd, met een melding die het element bij naam noemt, en de buurelementen worden alleen verbonden waar hun eigen uiteinden binnen de tolerantie liggen, zodat de rest van een gesloten omtrek zijn lus behoudt en een grotere opening open blijft.

**Bewerk de ketens van een profiel.** Elke DXF- of SVG-profielrij op de pagina Stock heeft twee acties, dezelfde opdrachten als de MCP-tools, die ongedaan kunnen worden gemaakt. Vink ketens aan, typ een doellaag en kies **Move chains to layer**: met een nieuwe laagnaam wordt de laag aangemaakt. **Split into parts** verandert het profiel in één profiel voor elk stuk. Een weigering ("DXF profile chains not moved: ..." of "DXF profile not split: ...") verschijnt op de pagina en verandert niets: bijvoorbeeld bij een lege laagnaam, geen aangevinkte keten of een profiel van één stuk.

Bij het importeren van DXF worden blocks uitgevouwen. Elke INSERT plaatst de lijnen, bogen, cirkels, splines en ellipsen van zijn block. De plaatsing kan het block verplaatsen, draaien, op schaal brengen en spiegelen, en kan het in rijen en kolommen herhalen. Geneste blocks worden tot 8 niveaus gelezen. Ongelijke schalen, en splines en ellipsen op elke geplaatste grootte, worden tangente bogen binnen 1 µm. Een block dat zichzelf bevat, een ontbrekend block en te veel kopieën worden geweigerd, met een melding die het bij naam noemt. Een beschadigd bestand dat een MPOLYGON of een 3D-oppervlakterecord verbergt in een sectie zonder geometrie, wordt geweigerd en niet zonder dat record ingelezen.

**Ondersteunde bewerkingen:** 2D-contour, 2D-afschuining, Trace en Engrave kunnen genereren vanuit een heel profiel of vanuit geselecteerde ketens of lagen. Afschuining vereist gesloten ketens. 2D-pocket, 2D Adaptive en 2D Offset vereisen aangeklikte gesloten ketens of lagen en weigeren een heel profiel als bron. Gleuf en gleuf met wervelfrezen vereisen één aangeklikte keten; draadcontour vereist één aangeklikte gesloten keten. Elk type behoudt zijn eigen controles van gereedschap, materiaal en geometrie. Andere typen weigeren het genereren vanuit een profiel, met een melding die het type bij naam noemt. Zie [DXF-profielen](@/guide/operations/operations-2d.md#dxf-profiles) voor de overige beperkingen bij het frezen. Een 3D-bewerking heeft een volumemodel nodig. De hoogten voor de boven- en onderkant van het model hebben bij een profiel geen waarde; gebruik referenties op basis van het materiaal of vaste referenties.

**Incompatibele bestandswijziging:** profielen vereisen projectbestandsindeling versie 71 of later. Een build die alleen versie 70 of eerder leest, weigert een nieuwer bestand in plaats van de opspanning zonder haar profielen te openen. Bewaar een oudere kopie voor het geval u moet terugkeren naar een oudere build.

## Getypte tekst als omtrekvormen

Omtrektekst maakt gesloten lettervormen in een **TrueType**-lettertype. Dit verschilt van de enkellijnige halen die voor graveertekst worden gebruikt. Een binnenlus van een letter, zoals het gat in de O, blijft een gat. De vormen worden in het project opgeslagen als een profiel op de bovenkant van het materiaal van de opspanning; het lettertype is niet nodig om dat profiel opnieuw te openen.

Er is nog geen dialoogvenster voor omtrektekst of lettertypekiezer in de desktopapp. Maak eerst het materiaal aan en gebruik dan een [MCP-agent](@/guide/automate/mcp.md) die met de app is verbonden om `insert_outline_text` aan te roepen. De onderstaande argumenten voor de MCP-tool plaatsen bijvoorbeeld het linkeruiteinde van de basislijn 10 mm in de breedte en 5 mm in de lengte op de bovenkant van het materiaal, gemeten vanaf de oorsprong ervan. Vervang het pad van het lettertype door een bestand op de computer waarop CamCraft draait:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` is de kapitaalhoogte van het lettertype in mm, van 0.5 tot 1000. `angle` draait de basislijn linksom in graden, van bovenaf gezien. `letter_spacing` voegt een tussenruimte in mm toe tussen de letters. Gebruik een `.ttf`-bestand of een `.otf`-bestand met TrueType-omtrekken. CFF-omtrekken, lettertypecollecties, ontbrekende tekens, kruisende of elkaar rakende omtrekken en lege tekst worden geweigerd, met een melding die het probleem bij naam noemt. De opspanning moet materiaal hebben.

Het resultaat verschijnt bij de andere **DXF profiles** op de pagina Stock. Gebruik **Profile X**, **Profile Y**, **Profile angle (deg)** en **Place profile** om het te verplaatsen zoals hierboven beschreven. Het invoegen is één stap voor ongedaan maken. Als u het project opslaat, blijven de gesloten vormen behouden. De ondersteunde profielbewerkingen en hun beperkingen hierboven gelden ook voor omtrektekst, inclusief de regel voor overlapping van bemonsterde gebieden bij 2D-afschuining. Zo kan 2D-contour de omtrek van een letter volgen, of kan 2D-afschuining de gesloten rand ervan breken; geen van beide bewerkingen behandelt de omtrek als een massief stuk of geeft toestemming om in een te behouden stuk te frezen. Een 2D-pocket, Adaptive of Offset ruimt de aangeklikte gesloten ketens van de letters uit. Een binnenlus van een letter (bijvoorbeeld in "O") is alleen een eiland wanneer die ook is aangeklikt.

## Getypte tekst om te graveren

Typ de tekst op de bewerkingspagina van Engrave: zie [Engrave: getypte tekst](../../operations/operations-2d/#typed-text). Op de pagina **Stock** opent **Add text…** in de groep met profielen hetzelfde formulier. **Insert text** maakt een profiel dat ongedaan kan worden gemaakt; kies het als **Source** van een Engrave-bewerking. De knop is uitgeschakeld zolang de opspanning geen materiaal heeft, en een geweigerde tekst blijft in het formulier staan zodat u die kunt corrigeren. Als u een ander project opent of begint, wordt de concepttekst gewist.

## Gekoppelde modellen

Als u in de desktopapp een model uit een bestand importeert, wordt een koppeling naar dat bronbestand vastgelegd. Wanneer dat bestand verandert, importeert CamCraft het opnieuw met de normale importopdracht. Zo blijft de identiteit van het model behouden en worden afhankelijke gereedschapsbanen verouderd. Genereer de job na een wijziging van de bron opnieuw en controleer deze. Standaard wordt niets automatisch gegenereerd of gepost. Het importeren is één stap voor ongedaan maken. Ongedaan maken behoudt het oude model totdat het bestand weer verandert. Bij een ontbrekend of onleesbaar bestand blijft het model behouden en wordt het probleem op de statusregel gemeld.

Wilt u dat de gereedschapsbanen zonder klik volgen, zet dan **Regenerate toolpaths when a linked model changes** aan op de pagina **Tools and import** van **Settings**. Dit staat standaard uit. Als het aan staat, wacht CamCraft tot het bestand ongeveer een seconde niet meer is gewijzigd, importeert het opnieuw en genereert daarna de bewerkingen opnieuw die door de wijziging Stale zijn geworden, zoals **Regenerate all stale** dat doet. Een bewerking die al vóór de wijziging Stale was, wordt aan u overgelaten. Een bewerking die niet opnieuw kan worden gegenereerd, behoudt haar oude gereedschapsbaan, blijft Stale en wordt op de statusregel genoemd. Er wordt niets gepost of opgeslagen. Het opnieuw genereren is een eigen stap voor ongedaan maken na de import. Als het bestand verandert terwijl het opnieuw genereren loopt, laat CamCraft dit eerst afronden, waarna het bestand wordt geïmporteerd en er opnieuw wordt gegenereerd.

Een model uit een SolidCraft-bestand `.sc` behoudt zijn selecties waar mogelijk bij zo'n herimport. Een selectie van een vlak of patch volgt het vlak met dezelfde SolidCraft-naam, en een selectie van een randketen volgt de keten die aan elke kant tussen dezelfde benoemde vlakken loopt. Een selectie volgt alleen als de namen geen twijfel laten. Een selectie die niet kan volgen, blijft zoals ze was, het herimportrapport noemt haar (een rand bijvoorbeeld als `edge 'F2:bottom | F2:side:a'`), de bewerking wordt aangemerkt als te controleren, en het genereren weigert de verloren selectie nog steeds en noemt haar daarbij bij naam.

**Save As** naar een andere map houdt elke relatieve koppeling op hetzelfde bestand gericht. Vóór het opslaan schrijft CamCraft elke relatieve koppeling opnieuw, relatief ten opzichte van de nieuwe map (`parts/x.stl` opgeslagen vanuit `old/` in `new/` wordt `../old/parts/x.stl`), als één stap voor ongedaan maken die alleen in de geschiedenis komt als het opslaan lukt. Mislukt het opslaan, dan worden de koppelingen teruggezet. Absolute koppelingen blijven ongewijzigd. Ook bij opslaan in dezelfde map en bij de eerste keer opslaan van een nog nooit opgeslagen project blijven de koppelingen ongewijzigd. Een koppeling die niet relatief kan worden geschreven (een bestand op een ander station, of een map die niet kan worden gelezen), wordt het absolute pad. Het venster, het script `cam.save` en de MCP-opdracht `save_project` doen dit allemaal, en de statusregel meldt hoeveel koppelingen opnieuw zijn geschreven.

Om updates te stoppen, klikt u met de rechtermuisknop op het model in de browser en kiest u **Unlink from** gevolgd door de bestandsnaam. Ongedaan maken herstelt de koppeling. Met MCP `set_model_link` kunt u naar een ander pad koppelen of de koppeling wissen. Een verplaatst bronbestand heeft een nieuwe koppeling nodig; er is nog geen bedieningselement Link to file in het venster. Zie [een bestand openen vanaf de opdrachtregel](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Nulpuntverschuiving

Elke opspanning heeft één {{ <icon name="tree-wcs" /> }} werkstukcoördinatenstelsel. G54 tot en met G59 is alleen het label dat de post ervoor schrijft. Hoogtes die vanaf de nulpuntverschuiving worden gemeten, lezen de verschuiving van de opspanning.

Op de pagina WCS accepteert **Pick markers in viewport** de markeringen van de box, hoeken van het stuk en middelpunten van ronde randen. Een markering van de box heeft voorrang wanneer punten elkaar overlappen. Een klik op een hoek van het stuk plaatst de oorsprong daar; een ronde rand levert zijn middelpunt.

Bij een opspanning voor frezen schakelt de pagina WCS **Tilt about X (roll)**, **Tilt about Y (pitch)** en de knoppen **Turn X+**, **Turn X-**, **Turn Y+** en **Turn Y-** uit, omdat er langs de Z-as van de machine wordt gefreesd en het genereren een nulpuntverschuiving weigert die een helling ten opzichte van Z heeft. Een aanwijzing verwijst naar **Part alignment** op de pagina Setup, waarmee in plaats daarvan het stuk wordt gedraaid. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** en **Level** blijven actief. Een ingetypte waarde wordt toegepast wanneer u het veld verlaat, als één stap voor ongedaan maken. Op een draaibank blijven de hellingsvelden en alle zes knoppen voor draaien actief. Als een bestaande nulpuntverschuiving voor frezen al een helling heeft, waarschuwt de pagina dat het genereren deze zal weigeren: klik op **Level** en draai daarna het stuk met Part alignment.

Met de uitlijnelementen van de opspanning kunt u een stuk uitlijnen op vlakken, assen, drie punten of een cilinderwand. Voor een cilinder kiest u **Pick wall**, selecteert u de gebogen wand, kiest u de doelas en eventueel een hoek of omkering, en kiest u daarna **Apply cylinder**. **Place origin** kan een box van het materiaal, een box van het model of een geselecteerd hoekpunt gebruiken, met behoud van de rotatie van het coördinatenstelsel. Deze wijzigingen kunnen ongedaan worden gemaakt. MCP biedt dezelfde opdrachten voor cilinder en oorsprong.

Wanneer een as van de nulpuntverschuiving is omgekeerd, toont de pagina WCS de weigering van de post voor die omkering als de post deze weigert. Alleen wanneer de post de omkering toestaat, meldt de pagina dat het programma gespiegeld is. Zonder omgekeerde as toont de pagina geen melding over omkering.

Face, Contour, Pocket en 2D Adaptive kunnen geselecteerde kenmerken genereren in een uitgelijnde opspanning voor frezen. **3D Pocket**, **3D Adaptive** en **3D Finish** werken daar ook, inclusief gebiedsinstellingen en geselecteerde begrenzingen in het assenstelsel van de opspanning. Extra gebiedsinstellingen bij de 2D-soorten, een helling in combinatie met selecties en niet-geverifieerde soorten bewerkingen krijgen nog steeds een weigering waarin ze bij naam worden genoemd. Houd elke selectie bij de bedoelde opspanning; als u de uitlijning wijzigt, raken de betrokken banen verouderd.

<a id="carrying-stock-to-the-next-setup"></a>

## Materiaal meenemen naar de volgende opspanning

**New setup** met **Carry stock and WCS over** aangevinkt start de nieuwe opspanning met een kopie van het materiaal en de plaatsing van de nulpuntverschuiving van de actieve opspanning; verplaats de kopie om te beschrijven hoe het stuk opnieuw wordt opgespannen.

De kopie wordt één keer gemaakt. Als het materiaal van de eerste opspanning later groter wordt gemaakt en de nieuwe opspanning nog haar eigen, niet bewerkte kopie gebruikt, wordt de post tegengehouden: de melding noemt beide opspanningen en hoe ver het grotere materiaal voorbij de kopie uitsteekt. Stel het materiaal van de nieuwe opspanning opnieuw in, of laat deze overnemen wat de opspanning ervoor achterlaat. Een kopie van een kopie wordt vergeleken met het eerste materiaal waarvan ze afkomstig is. Materiaal dat u zelf instelt, wordt niet vergeleken.

Op de pagina Settings van elke opspanning na de eerste kan de bron van het materiaal in plaats daarvan zijn wat de opspanning ervoor achterlaat. Verificatie, restbewerking en de controles op de werkstukhouder van die opspanning zien dan het materiaal dat de eerdere opspanning heeft achtergelaten, niet het ruwe materiaal. CamCraft weigert die keuze, met vermelding van de naam ervan, wanneer het de overdracht niet kan verifiëren, bijvoorbeeld tussen opspanningen op verschillende machines.

Een opspanning op de zijkant kan het eerdere uitgangsmateriaal door elke draaiing om X, Y of Z meenemen, niet alleen een kwartslag (90 graden): een helling van de tap-kanteltafel van 30 graden en een schuine draaiing worden ook meegenomen. Wat met een melding die het bij naam noemt geweigerd blijft, is een overdracht tussen opspanningen op verschillende machines, een draaiing die het stuk spiegelt, een overdracht op een machine die geen freesmachine is, en een gekantelde draaiing op uitgangsmateriaal dat de field engine vasthoudt. Bij een overdracht naar de zijkant behoudt de kolomsimulatie een conservatieve omhullende: ze kan extra materiaal behouden, maar verwijdert nooit materiaal alleen omdat de opspanning is gedraaid. Lees de opmerking over de overdracht in het verificatierapport.

Wanneer de bewerkingsgeschiedenis te groot is om exact te lezen (de kolommen maal de gangen komen boven de tien miljoen), zoals na een voorbewerking van het hele model, wordt een opspanning op de zijkant als kolomomhullende meegenomen en niet geweigerd. De omhullende is nooit kleiner dan de body en op een gedraaid vlak hoogstens één cel groter, en de gangen na de draaiing gaan in de kolommen. De volgende opspanning wordt niet meer beoordeeld tegen het ruwe blok, zodat de controles van houder en schacht onbewerkt materiaal niet als het stuk markeren. Elke andere weigering van het exact lezen, zoals niet-eindige geometrie, weigert nog steeds en noemt daarbij de naam.

Boxvormig uitgangsmateriaal dat zijn bewerkingsgeschiedenis behoudt, behoudt bij een draaiing naar de zijkant, kwartslag of niet, ook de bewerkte wanden en holtes, niet alleen de kolomhoogtes. De overdracht behoudt de geometrie van de gereedschapsverplaatsing en leest afzonderlijke materiaalintervallen langs de nieuwe kolommen, en latere gangen, uitsnijdingen van het uitgangsmateriaal en verdere draaiingen behouden deze. De controles op de werkstukhouder gebruiken die intervallen, zodat een werkstukhouder een nabewerkte wand kan raken of in een holte kan zitten zonder valse botsing. Een latere gang door het stuk wordt nog steeds gedetecteerd.

Het oordeel behoudt een insnijding (gouge) die vóór de draaiing in het stuk is gemaakt, ook als die omhullende deze in het nieuwe aanzicht verbergt. Het rekent de opgegeven afschuiningen, het afbramen en de markeringen van de vertrekkende opspanning goed voordat insnijdingen worden behouden, ook wanneer de volgende opspanning met een nieuw blok begint. Een gang die dieper gaat dan de opgegeven nabewerking blijft een insnijding; een latere opspanning kan deze niet wissen.

## Alleen ruw materiaal

Materiaal dat van een model is gemaakt, kan een gietstuk of een onbewerkt stuk zijn dat bij aanlevering al onder het stuk ligt. Vink **The source model is raw stock only (not judged as the part)** aan op de pagina Stock wanneer het bronmodel dat onbewerkte stuk is en het afgewerkte stuk een eigen model is. De insnijdingscontrole van de post beoordeelt het bronmodel dan niet als het stuk. Een bewerking die het bronmodel bewerkt, laat het weer beoordelen. CamCraft meldt met naam wanneer een markering niet meer bij zijn model past.

Met de markering aan houdt materiaal dat bij zijn binnenkomende hoogtes al onder het stuk ligt de post nog steeds tegen, als insnijding. Om dat materiaal voor de sessie te accepteren, bevestigt u de overgeërfde tekorten: de post vergelijkt dan het materiaal dat hij ontvangt met het materiaal dat het programma achterlaat, op hetzelfde simulatieraster, en meldt als opmerking het aantal cellen dat op de binnenkomende hoogte blijft, de grootste diepte en de plaats daarvan. Een nieuw of dieper tekort houdt de post nog steeds tegen. De bevestiging is beschikbaar via MCP: `set_raw_stock_only` met `report_inherited_deficits`. Ze geldt alleen voor de sessie; het openen van het project wist haar en behoudt de markering.

De bevestiging heeft een beperkt bereik. Ze meldt de ongewijzigde tekorten alleen voor één rechtopstaande opspanning op de kolomengine voor het materiaal. In deze gevallen heft ze de tekorten niet op:

- de materiaaldoorloop omvat meer dan één opspanning;
- een geplande bewerking gebruikt een frees voor achtersnijdingen;
- het programma heeft een toorts: de toorts verwijdert materiaal dat het kolommenmodel van het materiaal nooit ziet;
- een tastsonde wordt in een andere opspanning uitgevoerd.

Een programma voor draadvonken leest de notitie nooit. De materiaalsimulatie weigert een snede met de draad in alle gevallen en noemt de draadwetten, omdat de draadwetten die snede verifiëren.

Een programma met alleen tastsondes of toortsen verspaant niets, dus de bewerkingen ervan beoordelen geen materiaal. De materiaaldoorloop beoordeelt dat programma, en de postprocessor weigert het, met vermelding van de naam, wanneer de doorloop het materiaal niet over de opspanningen heen kan meenemen.

Buiten dat bereik blijft de volledige controle op ongewenste insnijdingen van kracht.

## Begeleide opspanning: nieuwe opspanning

Klik op de pagina **Setups** (**Setup > Setups**) op **Guided setup…** om het venster **Begeleide opspanning: nieuwe opspanning** te openen. Het doorloopt vier stappen (of twee wanneer **Set stock and WCS now** uitgeschakeld is) en maakt en activeert de nieuwe opspanning in één stap voor ongedaan maken:

1. **Machine**: kies de **Machine** en **Post processor** voor deze opspanning, zonder de machine van het document of een andere opspanning te wijzigen. De lijst **Post processor** bevat de postprocessors die de gekozen machine ondersteunen en begint met de eigen postprocessor van het machinebestand (wanneer dat een ingebouwde postprocessor is die de machine ondersteunt en verschilt van de postprocessor van het document). Schakel **Set stock and WCS now** (standaard ingeschakeld) uit om de pagina's Stock en Work origin over te slaan: de opspanning gebruikt dan de standaardwaarden, en een eerder ingevoerd blok of een eerder ingevoerde oorsprong wordt niet toegepast.
2. **Stock**: vink **Replace stock with a block** (eerste opspanning) of **Define a block** (latere opspanning) aan om een langs de assen uitgelijnd blok te plaatsen met **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** en **Bottom Z**.
3. **Work origin**: vink **Place the origin at XYZ** aan om **Origin X**, **Origin Y** en **Origin Z** in te stellen met behoud van de bestaande oriëntatie (gebruik de gewone editor om in de viewport te selecteren of om de oriëntatie te wijzigen).
4. **Review**: controleert de samenvatting van de opspanning vóór **Finish**. Wanneer u de eerste opspanning maakt terwijl er niet-toegewezen bewerkingen zijn, vinkt u **I understand these changes affect unassigned operations** aan om door te gaan.

Het gidsvenster houdt een vaste inhoudshoogte en een vast statusgebied aan, zodat **Back**, **Next**, **Finish** en **Cancel** op één rij blijven. Elke reden waarom u niet verder kunt, verschijnt als een gewone aanwijzing, niet als een fout, en **Next** en **Finish** zijn de primaire knoppen. De gids van de MCP-tool laat de postprocessor niet ingesteld.

<a id="machines"></a>

## Machines

De werkruimteknop in de groep Setup monteert een ingebouwde machine voor frezen, draaien, freesdraaien, plasmasnijden, draadvonken, zinkvonken of lasersnijden, en het lint toont alleen de bewerkingen die die machine kan uitvoeren. Een freesdraaimachine is een draaibank met aangedreven gereedschap, niet draaien op een freesmachine: zie [Freesdraaien](@/guide/check-and-post/machines.md#mill-turn). CamCraft levert ook machinebestanden voor verschillende freesmachines van Tormach. In het venster **Machines**, dat u opent vanuit het knooppunt Machine van een opspanning in de Browser, kiest en bewerkt u de machine. Op de pagina **Library** daarvan kunt u `.mch`-machinebestanden doorbladeren, valideren en bewerken. Zie [Machinetypen](@/guide/check-and-post/machines.md) voor wat elk type toestaat.

Het venster **Machines** heeft twee pagina's: **This setup** en **Library**. Het opent op **This setup**. De pagina Library heeft een zoekvak en de bronknoppen **All**, **Shipped**, **My machines**, **In project** en **Favourites**. De tabel eronder heeft één groep voor elk machinetype: freesmachine, draaibank, freesdraaimachine, plasma, waterstraal, laser, draadvonken en zinkvonken. **My machines** toont de machinebestanden die u hebt toegevoegd. Een machinebestand dat u toevoegt (nieuw, kopie, import) krijgt een ster, en u kunt die verwijderen. **Favourites** toont de machines met een ster; de pagina opent hierop wanneer een machine een ster heeft, anders op **All**. De machine die de opspanning gebruikt, blijft onder elke knop in de lijst staan. Een zoekopdracht of een bronknop opent elke groep met een treffer. De detailkaart toont de eigenschappen van de geselecteerde machine. **New...** in de voettekst toont de typen en start een nieuw machinebestand van dat type. De voettekst blijft zichtbaar terwijl u door de tabel of de kaart schuift.

Met één klik selecteert u een machine om te bekijken; de opspanning verandert daardoor niet. De lijst **Use for** bovenaan de pagina noemt de actieve opspanning, en de knop in de voettekst luidt **Use for <setup>** met die naam. Klik op de knop, of dubbelklik op een geldige, niet-gemonteerde rij in de tabel, om de geselecteerde machine in één stap voor ongedaan maken aan de actieve opspanning toe te wijzen (Ctrl+Z of Cmd+Z herstelt de vorige machine). Het venster kan een opspanning tonen die niet de actieve is. Dan meldt de pagina Library `<setup> is not the active setup`, en de knop en de dubbelklik schrijven nog steeds de machine van de actieve opspanning. Als de geselecteerde machine al gemonteerd is, is de knop uitgeschakeld en meldt `Cannot assign:` dat. Een machine die niet door de validatie komt, toont `Cannot assign - fails validation`; de weigeringen ervan zijn rijen in Issues.

De machinelijst, de lijst met gereedschapshouders van het venster van de gereedschapsbibliotheek, de materiaallijsten van de regels met snijgegevens en de lijsten met brongereedschappen en bronhouders van de gereedschapsgids hebben bovenaan de geopende lijst een tekstveld. Typen filtert de items (niet hoofdlettergevoelig, elk deel van de naam); met de pijltoetsen verplaatst u zich, Enter kiest en Escape sluit de lijst en behoudt de oude waarde.

Een machinebestand vermeldt gegevens zoals de slag van elke as, het bereik van het spiltoerental en ondersteuning voor star tappen. CamCraft controleert een programma vóór het posten aan de hand van de gegevens die de gemonteerde machine vermeldt. Een machinebestand is geen garantie dat een echte machine veilig kan draaien: vergelijk de getallen in het machinebestand met de handleiding van uw machine.

## Opspanningen op verschillende machines

Opspanningen kunnen op verschillende machines of postprocessors staan. Elke dergelijke groep genereert op haar eigen machine, en Post schrijft één NC-bestand per machine en postprocessor, elk gecontroleerd tegen de eigen machine.

<a id="setup-sheets"></a>

## Opspanbladen

De pagina Setups toont de gereedschappen van elke opspanning in de volgorde van wisselen, met de lengten van de gangen en de ijlgangen en de geschatte tijd. **Export setup sheets…** schrijft één tekstpagina per opspanning. Bij het posten worden ze niet geschreven.

Elke gegenereerde bewerking toont ook haar eigen geschatte tijd: op haar rij in de Browser ("est 2:06"), op de statusbalk van haar pagina Properties en op haar regel onder haar gereedschap in de Tool list, met de tijd voor bewerken en voor ijlgang apart (de bewerkingstijd omvat de stilstandtijden van cycli). Een bewerking die verouderd, mislukt, geblokkeerd of nooit gegenereerd is, toont geen tijd ("stale" of "-"), nooit 0. Elke gereedschapsrij van de Tool list is de som van de bewerkingen ervan plus 20 s voor elke keer dat het gereedschap wordt geladen, weergegeven als een eigen regel "tool change". Zolang een bewerking verouderd is, telt haar oude baan nog mee in de gereedschapsrij, zodat de regels van de bewerkingen niet optellen tot de rij totdat u de bewerking opnieuw genereert. Via MCP geeft `get_job` voor elke actuele bewerking `est_s`, `est_cut_s` en `est_rapid_s` in seconden.

Onder de rij van een bewerking waarbij **Entry positions (pre-drilled)** is ingeschakeld, vermeldt het blad dat de operator eerst de insteekgaten moet boren. Bij een actuele gereedschapsbaan die in geboorde gaten afdaalt, toont het elke ingang: de positie, de laagste Z van het insteken daar, de diameter van de boor en de naam en het gereedschap van de Drill-bewerking. Als de baan in geen enkel geboord gat afdaalt (bijvoorbeeld omdat de boor te smal is), vermeldt het blad dat, en ook dat de ingang van de bewerking blijft gelden. Als de gereedschapsbaan niet actueel is, vermeldt het blad dat de ingangsposities niet bekend zijn: genereer de bewerking. De posities zijn de plaatsen waar een rechte daling in voeding van de bewerking samenvalt met die van een eerdere Drill-bewerking in dezelfde opspanning, binnen 0.001 mm. Een bewerking zonder deze schakelaar drukt niets af.

Zie [Eenheden en coördinaten](@/guide/reference/units-and-coordinates.md) voor de eenheid en het nulpunt die elk getal gebruikt.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
