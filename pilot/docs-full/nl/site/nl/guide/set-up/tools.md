+++
title = "Gereedschappen en gereedschapsbibliotheken"
description = "Gereedschappen maken, gereedschapshouders en gereedschapsnummers instellen en CamCraft-gereedschapsbibliotheken uitwisselen."
weight = 3
aliases = ["guide/tools/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

<a id="create-and-edit-a-tool"></a>

## Een gereedschap maken en bewerken

Open {{ <icon name="tools" /> }} **Tools** links in het lint. Kies **New...**, daarna **New tool…**, geef het gereedschap een unieke naam en selecteer het type. Voer de waarden in voor frees, spaangroef, schacht, gereedschapshouder, toerental en voeding. Kies **Add tool** om het op te slaan.

**Tools** opent het aparte venster **Tool library**, geen dockpaneel. U kunt het naast de viewport open houden terwijl Properties een ander onderwerp toont. Het oude docktabblad Tool library is verdwenen. **View > Tool library…** opent het venster ook. Kies op **Cutting tools** **Document** voor de gereedschappen van de opgave of **Catalog** voor ingebouwde gereedschappen. De filters op gereedschapstype en naam gelden voor beide bronnen. **My library** toont uw eigen gereedschapscomponenten (zie [Gereedschapscomponenten en stapels](#tool-components-and-stacks)).

Het venster heeft op elke pagina één koptekst en één voettekst. De koptekst bevat de weg terug, de naam van de pagina en de tabbladen **Cutting tools** en **Holders**. De voettekst toont een aanwijzing en de knoppen van de pagina: **Close** bij een lijst, of **Duplicate**, **More**, **Revert** en **Apply** bij een geopend gereedschap. Een nieuw gereedschap heeft daar **Cancel** en **Add tool**.

**Duplicate** is uitgeschakeld zolang de editor een concept bevat dat u niet hebt toegepast: de gereedschapsvelden, een gekozen houder of een Custom-houderomtrek, een geïmporteerde of opnieuw geplaatste body, of een componentstapel die afwijkt van de opgeslagen stapel. De zweeftekst noemt elk concept met niet-toegepaste wijzigingen. **Apply** voert ze allemaal door. Een klik op de uitgeschakelde knop doet niets en behoudt het concept. Nadat u het concept hebt toegepast, werkt Duplicate weer. **Export…** en **Save to My tools** onder **More** wachten om dezelfde reden: ze schrijven het opgeslagen gereedschap weg, niet de waarden die u hebt getypt.

De gereedschapslijst heeft één kopregel met één zoekveld, **Search tools**. De zoekfunctie doorzoekt naam, type, diameter, houder, gereedschapsnummer, artikelnummer en leverancier. De kop toont "N of M tools" (aantal getoonde en totale gereedschappen). De balk links toont elke gereedschapscategorie. De lijst heeft een kolom **Recipes** en een kolom **in document**.

Klik op een kolomkop om de lijst te sorteren: de eerste klik sorteert van A tot Z, de volgende van Z tot A, en de derde keert terug naar de oorspronkelijke volgorde. De koppen van **T** tot en met **Recipes** kunnen sorteren; de tekeningkolom en de markeringskolommen niet. Het sorteren verandert alleen de weergave: het wijzigt geen gereedschap en voegt niets toe aan Undo.

In de lijst Document geeft de kolom **Holder** aan welke houder een gereedschap heeft:

| Houder | Het gereedschap heeft | Meetlengte |
|---|---|---|
| Een naam, bijvoorbeeld "BT40 ER32 x 115" | een houder uit de bibliotheek | de meetlengte plus de uitsteeklengte |
| **Drawn** | een getekend houderprofiel | **Unknown** |
| **Body** en een bestandsnaam | een geïmporteerde body | **Unknown**, of een streepje bij een body voor de draaibank |
| **Assembly** | een componentstapel | een streepje: open het gereedschap om de stapel te zien |
| **No holder** | geen houder | een streepje |

Een getekend profiel en een geïmporteerde body geven geen meetlengte op, en CamCraft leidt er niet op goed geluk een af uit de omtrek. Wijs de cel Holder aan om te zien wat de botsingscontroles gebruiken. Voor een gereedschap voor frezen met **No holder** gebruiken ze de houdercilinder uit de afmetingen van het gereedschap, en de tekst geeft de grootte ervan.

Om in dit venster een documentgereedschap te wijzigen, selecteert u het in de lijst Document en kiest u **Edit...**. Het gereedschap neemt het hele venster in, met de tekening naast de velden; **‹ List** keert terug naar de lijst. De velden staan in de secties **Tool**, **Geometry**, **Holder**, **Cutting data** en **Details** (de materiaalgroep en de catalogusgegevens). Wijzig de velden en kies **Apply**: de getallen, de houder en de naam vormen één stap voor ongedaan maken. Als een daarvan wordt geweigerd, wordt er niets opgeslagen en blijft elke getypte waarde staan. Wanneer u het gereedschap verlaat via **‹ List**, een andere pagina of **Close**, worden uw wijzigingen ook toegepast. **Revert** verwerpt ze. Het venster houdt zijn eigen concept bij; daar typen overschrijft een afzonderlijk concept in Properties niet. Een gereedschap in het venster selecteren richt Properties niet op een ander gereedschap.

Een geopend gereedschap toont de naam, het gereedschapsnummer, de spaangroeven, de schroeflijnhoek, het gereedschapsmateriaal en het snijden door het midden. Het toont ook de uitsteeklengte en de meetlengte die daaruit volgt. Een controle van het spanbereik meldt wanneer de schacht buiten het spanbereik van de gereedschapshouder valt. De uitsteeklengte volgt de lengte van het gereedschap buiten de gereedschapshouder (spaangroeven en schacht samen) totdat u uw eigen maat typt. Ze kan nooit groter zijn dan die lengte: de pagina meldt het wanneer een korter gereedschap haar verkleint. De standaardweergave is een zijaanzichttekening van het gereedschap op schaal.

Wanneer u een gereedschap toevoegt op een machine met gereserveerde magazijnplaatsen, toont het venster hetzelfde volgende gereedschapsnummer dat **Add tool** geeft. Bij een machine waarvan alle plaatsen voor de sonde bezet zijn, volgt een weigering die aangeeft wat u moet doen. Als het toerental van het gereedschap buiten het spindelbereik van de gekoppelde machine valt, waarschuwen het venster en de MCP-tool `add_tool` meteen. De machinecontrole noemt de oplossing: wijzig het toerental van het gereedschap, of pas snijgegevens toe.

U kunt nog steeds een documentgereedschap in de browser selecteren om de instellingen ervan in Properties te bewerken. **Edit tool shape** opent het bestaande vormvenster; als Properties een ander gereedschap toont, gaat het eerst naar dit gereedschap om de vorm te bewerken. Wijzigingen en importen komen in de geschiedenis voor ongedaan maken. Een wijziging van de geometrie kan de bewerkingen die het gereedschap gebruiken verouderd maken. Genereer die bewerkingen opnieuw voordat u post.

De bron **Catalog** in het venster Tool library biedt ingebouwde gereedschappen aan. Kies **Add** naast een beschikbaar item om het naar het document te kopiëren. De kopie kan daarna worden bewerkt. De sectie **Details** van de editor slaat de materiaalgroep, het artikelnummer, de leverancier, de coating en de notities op; de schroeflijnhoek staat in de sectie **Geometry**. Ze gaan met het gereedschap mee in een project en in een bibliotheek. Bij het importeren worden gereedschappen op naam gekoppeld, niet op artikelnummer.

Een tap slaat zijn snijrichting op. De tapeditor heeft een selectievakje **Left-hand tap**. De aanwijzing bij de regel zegt dat een post die `leftHandTapping` niet declareert, deze tap bij het posten weigert. Oudere gereedschappen zijn rechtssnijdend. De Haas-post schrijft een linkse starre tapbewerking als G74 onder M04. Geen van de andere ingebouwde posts schrijft een linkse tapcyclus, dus weigert CamCraft daarbij een linkse tap bij het posten, voordat er een NC-bestand wordt geschreven. De melding noemt de bewerking: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. De uitvoer voor rechtse tappen is ongewijzigd. De snijrichting gaat met het gereedschap mee in projecten, gereedschapsbibliotheken en bij ongedaan maken.

Een frees slaat ook zijn snijrichting op. Elk gereedschapstype dat een spil laat draaien, heeft een regel **Left-hand cutter (M4)**. Een linkssnijdende frees post `M4`. Een post die de spil niet in omgekeerde richting kan laten draaien, weigert een linkssnijdende frees en noemt die bij naam, zowel bij het aanmaken als bij het posten. Een wijziging van de snijrichting maakt de bewerkingen die het gereedschap gebruiken verouderd. Een project met een linkssnijdende frees vereist projectbestandsversie 83 of hoger.

Kies **Edit tool shape** om `Tool shape: <name>` te openen. Eerst komt de houderbibliotheek, gevolgd door de tabbladen **Body** en **Profile**. Geïmporteerde body's en getekende profielen worden daar bewerkt; Properties behoudt de instellingen van het gereedschap. **Close** sluit het vormvenster en behoudt het gereedschap.

Het zijaanzicht in het voorbeeld tekent de banden van de houder die de botsingscontrole gebruikt. Bij een standaardhouder van de machine die u niet hebt gewijzigd, omvat het ook de voorzichtige ondergrens van de parametercilinder die de controles gebruiken. De 3D-weergave van de body verschijnt terwijl een Pick-knop actief is om de gereedschapspunt of de as aan te wijzen.

Het 3D-voorbeeld van het venster Tool library tekent schroeflijnvormige spaangroeven op elk gereedschap met een snijdend deel: de vingerfrezen, kogelfrezen en torusfrezen, de kegelfrees (afschuiningsfrees), de spiebaan-, T-gleuf-, zwaluwstaart- en lollipopfrezen, de vormfrees, de draadfrezen, de spiraalboor en de tap. Het aantal spaangroeven en de schroeflijnhoek komen van het gereedschap. Draaigereedschappen, de sonde, de elektrode en de straal- en draadgereedschappen houden een eenvoudig omwentelingsmodel. De spaangroeven zijn alleen een afbeelding: de botsingscontroles, de controles op ongewenste insnijdingen en de verificatiecontroles, de simulatie en de gereedschapsbanen behouden de volledige omwentelingsomhullende van het gereedschap. Een thema kleurt de houder, de schacht en de spaangroeven met de sleutels `tool_model_holder`, `tool_model_shank` en `tool_model_flute`.

Een **Waterjet nozzle** is een gereedschapstype voor waterstraalmachines (zie [Machinetypen](@/guide/check-and-post/machines.md)).

**T-slot, keyseat and dovetail cutters** (T-gleuf-, spiebaan- en zwaluwstaartfrezen) maken een achtersnijding, met een bewerking [Gleufachtersnijding](@/guide/operations/operations-2d.md#slot-undercut). De diameter is die van de kop, de spaangroeflengte is de hoogte van de kop, en de diameter en lengte van de schacht zijn die van de hals. Een zwaluwstaartfrees heeft ook een **Flank angle**, de hoek tussen het ondervlak en de tandflank, en een **Corner radius**, de straal van de hoek aan de punt. De kop is het breedst ter hoogte van de equator van die hoek, één afrondingsstraal boven de punt; een afrondingsstraal van 0 is een scherpe hoek. De geometrie van de achtersnijding, de controles op ongewenste insnijdingen en de simulatie van het ruwe materiaal lezen de afrondingsstraal, en de gereedschapseditor toont die.

Een **Lollipop cutter** heeft een kogelkop op een smallere hals. De diameter is die van de kogel. De spaangroeflengte geeft aan waar de hals de kogel verlaat, niet de hoogte van de kogel: de kogel loopt door tot één diameter boven de punt. Een kogel van 10 mm met een hals van 4 mm accepteert een spaangroeflengte van 5 mm tot ongeveer 9.583 mm; een spaangroeflengte van 10 mm wordt geweigerd. De diameter en lengte van de schacht zijn die van de hals, en de opgegeven frees moet de hele kogel bevatten. De controles op ongewenste insnijdingen en de simulatie van het ruwe materiaal beoordelen de hele kogel.

**Centre cutting** geeft aan of de frees in materiaal kan insteken. Stel dit in volgens de specificatie van het werkelijke gereedschap. Gereedschappen voor draaien hebben ook instellingen voor de oriëntatie of voor de hoek waarmee het gereedschap is ingemeten. Die beschrijven het punt waarmee het gereedschap op de machine is ingemeten; zie [Draaien](@/guide/operations/operations-turning.md).

### Catalogusgereedschappen voor de draaibank

De vijf draaigereedschappen van de ingebouwde catalogus (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` en `TD-1732-60`) geven hardmetaal op als gereedschapsmateriaal, zodat de voorstellen voor snijgegevens er een antwoord voor geven. `TN-1600-0R8` start bij 2500 rpm, wat binnen de spindellimiet van de Tormach 15L Slant-PRO ligt, zodat een eerste bewerking vlakdraaien (Facing) op die machine kan worden gepost.

## Snijgegevens voor hout en kunststoffen

Open op het tabblad **Feeds** van een bewerking **Cutting data** en selecteer **Workpiece material**. Tot de keuzes behoren **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** en **HDPE**. De lijst bevat ook het metaal **Copper (C11000)**, met eigen regels met snijgegevens. Geef ook **Tool material** en **Flutes** van het gereedschap op. Het voorstel toont de snijsnelheid, de voeding per tand, het spindeltoerental en de voeding. **Apply suggestion** schrijft het spindeltoerental en de voeding weg als één wijziging die ongedaan kan worden gemaakt; pas eerst eventuele andere wijzigingen op de bewerkingspagina toe of draai ze terug.

Selecteer bijvoorbeeld voor een kamer in multiplex met een hardmetalen vingerfrees Plywood, Carbide en het werkelijke aantal spaangroeven van de frees. Lees vóór het toepassen het voorgestelde toerental en de voorgestelde voeding en eventuele opmerkingen over machinegrenzen. De materiaaltabellen voor de bovenfreesmachine gebruiken de freesdiameter om de voeding per tand te kiezen. Een spilbegrenzing wijzigt het voorgestelde toerental en berekent de voeding bij dat toerental opnieuw om de voeding per tand te behouden; de uitlezing meldt wanneer dat gebeurt. Dit zijn beginwaarden als voorstel: controleer ze aan de hand van de specificaties van de frees en de machine.

Als het materiaal, het gereedschapsmateriaal of het aantal spaangroeven ontbreekt, verschijnt **No suggestion** met de reden. Geef de genoemde invoer op; CamCraft raadt die niet. De groep **Cutting data** van de gereedschapseditor heeft ook **Add material row** om voor elk materiaal uw eigen toerental en voeding op te slaan. **Apply** slaat die rijen op. Een dubbel materiaal of een niet-positief toerental of niet-positieve voeding wordt geweigerd, met de naam van het gereedschap in de melding. De rijen en de materiaalkeuze gaan met het project mee.

## Recepten

In het venster van de gereedschapsbibliotheek bevat de sectie **Cutting data** van een geopend gereedschap één recept voor elk werkstukmateriaal. Een recept is het spiltoerental en de voeding van het gereedschap voor dat materiaal. De sectie legt dit bovenaan uit. De rij van het materiaal van het uitgangsmateriaal heeft een ster. Elke rij toont ook de snijsnelheid en de voeding per tand die volgen uit het toerental en de voeding.

- **Add material…** voegt een rij toe voor een materiaal waarvoor het gereedschap geen rij heeft.
- **Suggest feeds and speeds** vult een rij in vanuit de tabellen met snijgegevens.
- **Copy recipes from tool…** kopieert de rijen van een ander gereedschap.

Kies **Apply** om de rijen te behouden. Controleer elke voorgestelde waarde aan de hand van de specificaties van de frees en de machine.

<a id="holders-and-profiles"></a>

## Gereedschapshouders en profielen

Een gereedschap voor het frezen zonder eigen body gebruikt de houdercilinder die door de diameter en lengte ervan is opgegeven. Het tabblad **Profile** van de editor biedt **Draw holder** en **Draw cutter**. Een eigen houderprofiel is een tabel met axiale posities, stralen en optionele boogstralen. Kies **Apply profile** om het op te slaan. **Draw cutter** bewerkt de omtrek van de frees, de hals en de schacht; kies **Apply cutter** om die omtrek op te slaan.

De **Holder library** onder het houderprofiel biedt ingebouwde houders BT30, BT40, CAT40, Tormach TTS en houders met rechte schacht. Selecteer **Library holder**, stel de ijklengte en de uitsteeklengte in en kies **Apply holder**. De ijklengte loopt van de ijklijn van de spil tot de neus van de houder. De uitsteeklengte loopt van de gereedschapspunt tot de neus van de houder. De keuzelijst controleert de passing van de gereedschapsschacht in de geselecteerde klem. Het gereedschap slaat de toegepaste houder op onder zijn bibliotheeknaam, en de Properties tonen de houderdiameter en -lengte van dat item. De profieltabel toont de omtrek ervan. Als u een punt bewerkt en **Apply profile** kiest, wordt de houder een eigen profiel.

De bibliotheekhouder is een verwijzing: de itemnaam, de ijklengte en de uitsteeklengte ervan gaan met het gereedschap mee. Een gecorrigeerd bibliotheekitem komt daardoor ook terecht bij de gereedschappen die het noemen. Een onbekend item of een ongeldige passing wordt geweigerd met een melding die de naam ervan noemt; CamCraft vervangt het niet door een andere houder. Het toepassen van een ongewijzigde omtrek behoudt de verwijzing. Door een punt te bewerken wordt de houder een eigen houder.

**Niet-compatibele bestandswijziging:** voor houderverwijzingen is projectformaat versie 70 of hoger nodig, en `.camtools` versie 4 of hoger. Oudere builds die alleen projectversie 69 of versie 3 van de gereedschapsbibliotheek ondersteunen, weigeren deze nieuwere bestanden. Een oudere getekende kopie wordt geladen als een eigen profiel met dezelfde omtrek. Een oudere houdercilinder behoudt zijn eigen afmetingen; geen van beide wordt stilzwijgend omgezet in een bibliotheekverwijzing.

De houderbibliotheek heeft nu meer kegels en houders:

- Houders HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 en ISO30 voor bovenfreesmachines, elk met ER-spantanghouders en Weldon-houders met zijdelingse klemschroef. Elke HSK-kegel is ook een spilopname die een machinebestand kan noemen.
- BT50- en CAT50-houders met ER- en Weldon-neuzen.
- SK50-houders (ER16 tot ER50, Weldon) en ER50-spantanghouders op de kegels BT40, CAT40, SK40, BT50, CAT50 en SK50.
- Krimphouders volgens DIN 69882-8 op elke kegel behalve TTS, HSK-A125 en HSK-E25. De keuzelijst groepeert ze als één item "<taper> Shrink", bijvoorbeeld "HSK-A100 Shrink".
- Hydraulische expansiehouders op HSK-A63, voor boringen van 6 tot 32 mm. De keuzelijst toont één rij, "HSK-A63 Hydraulic". De body is getekend als één rechte cilinder die breder is dan de werkelijke houder, zodat de controle aan de veilige kant blijft.
- Ingebouwde ER-spantangen van ER11 tot ER40. Een ingebouwde ER-spantanghouder, een spantang en een ingebouwd massief gereedschap vormen samen een gereedschapsstapel.

Het tabblad **Holders** van het venster van de gereedschapsbibliotheek opent de pagina **Holders**. Het zoekvak ervan, **Search taper, clamp, size or name**, doorzoekt de kegel, de klem, een maat en de naam. De bibliotheekhouders staan in één inklapbare sectie per kegel; uw eigen houders staan in een aparte lijst. Klik op een houder, of druk op Enter of Space op de rij met de focus, om de gegevens ervan te zien en de gereedschappen die hem gebruiken. Een ingebouwde houder kan niet worden bewerkt. Kies **Copy as user holder** om een houder te maken die u kunt bewerken. Een gebruikershouder wordt geopend in een formulier: kegel, klem, klembereik, ijklengte en diameters. Een tekening toont de spilneus en het schachtbereik. **Apply** werkt elk gereedschap dat de houder gebruikt bij in één stap die u ongedaan kunt maken. CamCraft weigert een wijziging die de passing van een gereedschap verbreekt, en noemt het gereedschap.

In het formulier is **Body diameter** het breedste staal van de body onder de flens. Alleen bij een krimphouder kunt u deze waarde bewerken: een ER- of Weldon-body is even breed als zijn neus, dus bewerk daar **Nose diameter**. **Largest diameter** is alleen-lezen en toont de waarde van de tekening: de flens of de body, welke van de twee het breedst is. Een krimphouder waarvan de flens de body bedekt, kan niet opnieuw worden ingelezen met een body die kleiner is dan zijn staal: het formulier en de MCP-tool `edit_user_holder` weigeren dit met een melding die de houder bij naam noemt, of de houder wordt geopend in de componenteditor.

**Export…** schrijft de gebruikershouders van het document naar een houderbestand (`.camcomponents`). **Import…** leest zo'n bestand en voegt de houders ervan toe als gebruikershouders van het document, in één stap die u ongedaan kunt maken. De MCP-tools `export_holders` en `import_holders` doen hetzelfde.

In een formulier voor een gebruikershouder kunt u de omtrek ook punt voor punt bewerken. **Edit outline…** opent het raster **Outline points**: één rij voor elk punt, met de **Height** en **Radius** ervan in mm, en een prullenbak om het te verwijderen. **Add point** voegt een rij toe, en **Cancel outline** verwerpt de wijziging. Elke cel accepteert een lengte van 0 tot 1000 mm; een waarde die geen lengte is of buiten dat bereik valt, wordt geweigerd met de naam van de cel (bijvoorbeeld "Point 3 radius must be from 0 to 1000 mm") en verandert niets. De twee punten op de as, en elk punt na het verwijderen waarvan er minder dan drie zouden overblijven, hebben geen prullenbak. **Apply outline** neemt ook een waarde over die u nog aan het typen bent; het is één stap die u ongedaan kunt maken, en elk gereedschap dat de houder gebruikt wordt bijgewerkt. **Import model (STEP)…** haalt de omtrek uit een `.step`- of `.stp`-bestand. Bij een houder die klemt (een ER-spantang, een Weldon-boring of een krimpboring) moet de omtrek de houder bedekken vanaf het neusvlak tot aan de ijklijn, en over dat hele traject moet de straal ervan groter zijn dan de straal van de grootste schacht die de houder klemt. Een omtrek of STEP-body die binnen de boring ligt die hij klemt, wordt geweigerd met een melding die de naam ervan noemt, met de hoogte en de straal, en er wordt niets toegepast. Beide knoppen zijn uitgeschakeld zolang de velden niet-toegepaste wijzigingen bevatten.

Controleer de afmetingen aan de hand van de werkelijke samenstelling. Een bibliotheekitem meet de houder die op uw machine is gemonteerd niet.

<a id="imported-and-modular-tool-bodies"></a>

## Geïmporteerde en modulaire gereedschapsbody's

Voeg het gereedschap toe voordat u een body importeert. Kies op **Body** **Import body…** en selecteer een STEP-, STL- of OBJ-model van een houder of samenstelling. Stel voor een gereedschap in de spil **Tool axis (model direction, tip to spindle)** en **Tip offset (model origin above the tip)** in. Met **Pick tip** en **Pick axis** kunt u deze vanuit het voorbeeld plaatsen. Kies **Apply body** om de plaatsing op te slaan. Roteren, zoomen en aanwijzen veranderen het voorbeeld totdat u toepast.

Een beitelhouder voor het draaien gebruikt de radiale richting en de spilrichting, en een puntpositie in het assenstelsel voor het draaien. Bij een boorstang kunt u het assenstelsel van de body kiezen. Controleer het voorbeeld en eventuele instellingen van de snijplaatjeszone voordat u de body toepast.

Een geïmporteerde body kan meerdere modulaire stukken bevatten. De sectie **Assembly** toont elk stuk en de benoemde coördinatensystemen ervan. Kies **Attach piece…** om een STEP-, STL- of OBJ-adapter of klemeenheid toe te voegen. Lege velden **Target CSYS** en **Piece CSYS** vragen om een automatische koppeling tussen een uniek paar `MCS` en `CSW` volgens ISO 13399. Kies bij een dubbelzinnige koppeling **Target piece** en voer de namen van de twee coördinatensystemen in. De stukkenlijst gebruikt indexen die bij nul beginnen. **Remove** verwijdert één stuk als een wijziging die u ongedaan kunt maken; het laatste stuk kan hiermee niet worden verwijderd.

STL en OBJ bevatten geen benoemde STEP-coördinatensystemen. Als de automatische samenstelling geen geschikte assenstelsels heeft, gebruik dan geschikte STEP-modellen met benoemde assenstelsels of de expliciete plaatsingsopties die via [MCP](@/guide/automate/mcp.md) beschikbaar zijn. CamCraft weigert ontbrekende of dubbelzinnige koppelingen in plaats van te raden. De gecombineerde body wordt met het project en de gereedschapsbibliotheek opgeslagen.

**Clear body** verwijdert een toegepaste body. Een gereedschap voor frezen gaat dan terug naar zijn houdercilinder. Een gereedschap voor draaien zonder body heeft geen beitelhouder die wordt beoordeeld. Lees de waarschuwingen van de bewerking en de [weigeringen](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Componenten en stapels van gereedschap

Een gereedschap kan uit componenten worden opgebouwd: bijvoorbeeld een gereedschapshouder, een spantang en een freesbody, of een beitelhouder en een snijplaatje. De lijst van componenten die een gereedschap vormt, is de componentenstapel ervan. Het document bevat een tabel met gedeelde componenten. Een wijziging van één component werkt elk gereedschap dat die gebruikt bij in één stap voor ongedaan maken, en de bewerkingen van die gereedschappen worden Stale. CamCraft weigert het verwijderen van een component die door een gereedschap wordt gebruikt, en ook een stapel waarvan de stukken niet passen, en noemt daarbij de naam.

CamCraft leest ISO 1832-codes van snijplaatjes en ISO 5608-codes van beitelhouders. Het controleert of een snijplaatje in de zitting van een beitelhouder past en of een schacht in een koppeling past. Elke afwijking heeft een benoemde reden.

In het venster van de gereedschapsbibliotheek:

- Het tabblad **Tool** toont de **Component stack** van het gereedschap. **Apply stack** past die toe als één stap voor ongedaan maken. **Detach to standalone tool** behoudt het gereedschap zonder de koppelingen met de componenten.
- De stapel toont de meetlengte, de snijdiameter en de afrondingsstraal van de hele stapel. **Swap** zet een passend stuk op de plaats van één stuk, in één stap voor ongedaan maken.
- De bron **My library** toont uw componentenbibliotheek en de componententabel van het document. **Show compatible parts** toont alleen de stukken die op het geselecteerde stuk passen.
- In de componenteditor bewerkt u de naam, de code van het snijplaatje en de meetlengte van de gereedschapshouder. De knop **Apply** ervan werkt elk gereedschap bij dat met het stuk is opgebouwd, in één stap voor ongedaan maken.

Vlakfrezen en vingerfrezen met wisselplaten en meerdere zittingen halen hun volledige gereedschapsrecord uit de componenten van het document: snijkanten, spaangroeflengte, snijden door het centrum, materiaal van het gereedschap en rijen met snijgegevens. Eén wijziging van het gedeelde snijplaatje werkt elk zulk gereedschap bij.

Een boorstang in een VDI-huls met een ronde boring of een Weldon-boring vormt ook een gereedschap voor draaien. De stapel zit op de axiale positie, de oriëntatie wordt afgeleid uit de links- of rechtsuitvoering van de zitting en het snijplaatje, en de stang rust op de aanslag in de boring die de huls opgeeft, of staat op de opgegeven uitsteeklengte. De uitsteeklengte is de waarde **Stick-out** in de rij van de stang: de afstand van het neusvlak van de boring tot de snijdende punt van het gereedschap. Dit werkt ook in een doorlopende boring zonder aanslag; een opgegeven aanslag begrenst dan alleen hoe diep de stang kan gaan. Een opgegeven uitsteeklengte heeft voorrang op de aanslag in de boring, en een adapter in een boring kan er ook een opgeven. De waarden van de stapel tonen de uitsteeklengte en de verhouding ervan tot de diameter van de stang. De banden voor de veiligheidsafstand worden afgelezen op de body's van de hele stapel, huls en stang samen, met de stang op de opgegeven uitsteeklengte. Een uitsteeklengte die 0 of minder is, die geen schacht in de boring overlaat of die de schacht voorbij de aanslag in de boring duwt, wordt geweigerd, met vermelding van de naam. Een boring die niet langs de as van de huls loopt, een VDI-blok en een stapel waarin één component een draaibankbody heeft en een andere geen, worden geweigerd, met vermelding van de naam; zie [Een weigering lezen](@/guide/reference/refusals.md).

CamCraft waarschuwt ook, zonder iets te blokkeren, wanneer een stang of adapter in een ronde boring of Weldon-boring meer dan 4 x de schachtdiameter (D) uitsteekt, of wanneer minder dan 3 x D van de schacht in de boring is ingeklemd. Dit zijn de aanbevolen limieten die CamCraft opgeeft voor een stalen boorstang. De stapel toont de waarschuwing (bijvoorbeeld "overhang 4.6 x D exceeds 4 x D"), en het MCP-antwoord van `get_tool_assembly` geeft een lijst `warnings` voor die zitting. Een schacht zonder bekende diameter krijgt geen waarschuwing. Controleer voor uw stang de werkelijke limieten van de fabrikant ervan.

Een gereedschap voor draaien kan worden opgebouwd uit een beitelhouder of boorstang en een snijplaatje. De **Component stack** biedt de beitelhouders en de snijplaatjes die daarop passen. Deze toont de neusradius, de oriëntatie en de ingeschreven cirkel. De stapel geeft de punt op basis van het neusmiddelpunt, de oriëntatie (1 tot en met 8), de neusradius en één body voor de veiligheidsafstand voor de hele stapel. Een wijziging van het snijplaatje werkt elk gereedschap bij dat het gebruikt.

Het project slaat zijn componententabel en de componentenstapel van elk gereedschap op (projectbestandsversie 84). Uw eigen componenten staan in de componentenbibliotheek van de gebruiker, `components.camcomponents`, naast de ingebouwde gereedschapshouders en startgereedschappen. **Save to My library** voegt er een component aan toe. Een wijziging in de bibliotheek komt alleen in een project wanneer u **Sync from library** kiest, wat één stap voor ongedaan maken is. Het openen van een project past nooit uit zichzelf een wijziging van de bibliotheek toe.

De componentenbibliotheek bewaart ook, als optionele vermeldingen, de gegevens van een component over de frees voor het frezen en de werkgegevens van een snijplaatje. **Sync from library** kopieert de waarden die de bibliotheekvermelding opgeeft naar het document, via dezelfde componentwijziging en in één stap voor ongedaan maken samen met de gereedschappen die ervan afhangen. Een oudere bibliotheekvermelding waarin een veld ontbreekt, behoudt de waarde van het document. De bibliotheek weigert nog steeds een body voor de draaibank en een rasterrecord.

**My library** meldt "My library is empty" en noemt het pad waar de eerste keer opslaan het bestand zal aanmaken, totdat dat bestand bestaat. **Change location…** op die regel opent een mapkiezer en verplaatst **My library** naar een map die u kiest; **Default location** zet de locatie terug. De keuze blijft na een herstart behouden. CamCraft controleert eerst de nieuwe map: een relatief pad, een ontbrekende map of een daar aanwezig bibliotheekbestand dat niet kan worden gelezen, wordt geweigerd met "My library location not changed: ..." en de oude plaats blijft behouden. Een nieuwe map zonder bibliotheekbestand krijgt een kopie van uw eigen vermeldingen; het oude bestand blijft onaangeroerd.

**Body from file…** in de componenteditor stelt de body van een component in uit een STEP-, STL- of OBJ-bestand, als één stap voor ongedaan maken waarin elk gereedschap dat met de component is opgebouwd opnieuw wordt afgeleid. Kies de beoordeling van de body, Spindle of Lathe. Een STEP-bestand brengt zijn eigen ISO 13399-assenstelsels mee; voor een STL- of OBJ-bestand vraagt de groep **Mesh body** voor elk assenstelsel een naam, een oorsprong, een Z-as en een X-as (**Add frame**, **Remove frame**). De groep toont de opgeslagen bestandsnaam en assenstelsels als alleen-lezen tekst. Een weigering verschijnt op de foutregel van de editor met het voorvoegsel "mesh body not set:". Bij een handmatige wijziging van de body vervalt de registratie van het bestand. In de browserversie is de knop uitgeschakeld, net als **Attach piece…**.

Agents gebruiken dezelfde opdrachten via `list_tool_components` en de andere tools van [MCP](@/guide/automate/mcp.md).

## Recepten voor de plasmatoorts

Een plasmatoorts kan recepten met snijgegevens bevatten voor een materiaal en een exacte plaatdikte. Een recept slaat de voeding bij het snijden, de snijvoeg en optionele gegevens voor het doorsteken en de hoogte op. Projecten, gereedschapsbibliotheken en MCP-gereedschapsdefinities behouden deze rijen. De gereedschapspagina behoudt ze, maar toont ze niet als gewone materiaalrijen en biedt nog geen recepteditor.

Het opgeslagen recept verandert de bewerking of het gepostprocessede programma nog niet. Zie [Opgeslagen toortsrecepten](@/guide/operations/operations-plasma.md#stored-torch-recipes) voor de velden, de validatie en de huidige limieten.

## Importeren en exporteren

**Export library…** schrijft alle gereedschappen van het document naar een `.camtools`-bestand, een Tormach PathPilot-gereedschapstabel `.csv` of een Hurco WinMax-bibliotheek `.TCM` (gekozen met het opslagfilter of de extensie). Als de gekozen bestandsnaam geen extensie heeft, voegt CamCraft `.camtools` toe. Het eigen formaat is JSON met `format: "camcraft-tools"`, een `version`, `units: "mm"` en een array `tools` van records `{name, definition}`. Bij het schrijven wordt de versie gekozen die de opgeslagen gereedschapsgegevens vereisen; een bibliotheek met verwijzingen naar gereedschapshouders vereist minstens versie 4. Een bibliotheek met een linkssnijdende frees vereist versie 7. Versie 8 bevat componenten en stapels van gereedschap. Bij het importeren worden de componenten van gereedschap in dezelfde stap voor ongedaan maken toegevoegd en wordt een component met dezelfde inhoud hergebruikt. Een andere component met dezelfde id wordt geweigerd. Lengtes in `.camtools` blijven in millimeters, ook wanneer de weergave inches gebruikt. Gereedschapsnummers van de besturing horen bij het document en worden niet in `.camtools`-definities opgeslagen.

**Import library…** accepteert `.camtools`- of `.json`-bestanden in dit eigen formaat, Tormach PathPilot-gereedschapstabellen `.csv` voor de freesmachine en Hurco WinMax-gereedschapsbibliotheken `.TCM`. Het accepteert ook een kale JSON-array van records `{name, definition}`, zoals de gereedschappen die MCP `get_job` opsomt. Een extensie `.json` is op zichzelf niet genoeg om een bibliotheek van een leverancier compatibel te maken. De bibliotheekformaten van Fusion en HSMWorks worden niet ondersteund.

Kies de importmodus voordat u het bestand opent:

| Modus | Effect |
| --- | --- |
| **Add (rename duplicates)** | Behoud bestaande gereedschappen. Sla een identiek gereedschap over. Hernoem een afwijkend gereedschap met een al gebruikte naam tot `Name (2)`, daarna met het volgende vrije achtervoegsel. |
| **Update same-named** | Werk gereedschappen met overeenkomende namen ter plaatse bij. Behoud hun besturingsnummers en de verwijzingen van bewerkingen. Voeg nieuwe namen toe. |
| **Replace library** | Werk overeenkomende namen bij en voeg nieuwe namen toe. Verwijder gereedschappen van het document die niet in het bestand staan, tenzij een bewerking er een gebruikt. |

**Import tool holders** (in **Settings > Tools and import**; het menu **Import…** heeft een link ernaartoe) bepaalt of geïmporteerde body's met de gereedschappen meekomen. De optie is standaard aangevinkt en wordt als gebruikersvoorkeur onthouden. In de modus Add voegt u door de optie uit te vinken gereedschapsrecords zonder houder toe. In de modus Update of Replace blijft bij uitvinken een bestaande gereedschapshouder in het document behouden; een bestand zonder body behoudt die houder ook. De behouden houder moet bij het binnenkomende gereedschap passen. Door een wijziging van een geïmporteerde body kunnen bewerkingen verouderd raken.

Dezelfde sectie van de desktopapp heeft een rij **cadmpeg program**: het volledige pad van de cadmpeg-converter voor native CAD-bestanden. Laat dit leeg om in PATH te zoeken. Een pad moet absoluut zijn; een pad dat wordt geweigerd, wordt op de statusregel genoemd en verandert niets. Er wordt nog geen enkel native formaat via de converter geconverteerd.

Het hele bestand en de geplande import worden vóór elke wijziging gecontroleerd. Een import is één stap voor ongedaan maken. Het resultaat vermeldt welke gereedschappen zijn toegevoegd, hernoemd, overgeslagen, bijgewerkt, vervangen of verwijderd, en welke gereedschapshouders zijn binnengekomen. Zie [CLI](@/guide/automate/cli.md) en [MCP](@/guide/automate/mcp.md) voor uitwisseling zonder grafische interface.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Gereedschapstabellen van machines (Tormach PathPilot en Hurco WinMax)

CamCraft importeert en exporteert gereedschapstabellen van besturingen, zodat de gereedschapsnummers en diameters in uw opgave overeenkomen met uw machine of simulator, zonder dat u elke rij opnieuw hoeft te typen.

### Tormach PathPilot (.csv)

**Gereedschappen van PathPilot naar CamCraft overbrengen:**

1. Open op de PathPilot-controller (of PathPilot Hub) het tabblad **Offsets** en kies **Export**.
2. Typ een bestandsnaam en sla het `.csv`-bestand op. Kopieer op een machine het bestand vanaf het tabblad **File** naar een USB-stick.
3. Stem in CamCraft de documenteenheden (**mm** of **Inches**) af op de machine-eenheden van uw PathPilot (of geef `"units"` mee in MCP-/scriptaanroepen).
4. Open **Tool library**, kies een importmodus (gebruik **Replace library** als u een bestaande gereedschapsset vervangt die dezelfde `T`-nummers gebruikt) en kies **Import library…** om het `.csv`-bestand te selecteren.

CamCraft leest van elke ingevulde rij het gereedschapsnummer (1–1000), de diameter, de beschrijving en de optionele tokens (`R:` afrondingsstraal, `loc:` spaangroeflengte, `<n>FL` aantal spaangroeven, materiaal en Tormach-nummer `[part]`). Het behoudt de PathPilot-`Description` als gereedschapsnaam en slaat lege gereedschapsplaatsen over. PathPilot-waarden voor `Z offset` zijn plaatsvervangende waarden van de machine en worden niet als uitsteeklengte van het gereedschap behandeld; negatieve waarden voor `Max RPM` (zoals `-2.0` bij een sonde) zijn markeringen, geen spiltoerentallen. Vul in CamCraft ontbrekende velden aan, zoals spaangroeven, spaangroeflengte, snelheden/voedingen en de geometrie van de gereedschapshouder, voordat u gereedschapsbanen genereert.

**CamCraft-gereedschappen naar PathPilot Hub of de machine sturen:**

1. Ken aan elk gereedschap het controllernummer toe dat u wilt posten (`1`–`1000`). Bij het posten schrijft CamCraft die gereedschapsnummers van de controller als `T<n>` (en `H<n>`-lengtecorrecties).
2. Kies in **Tool library** de optie **Export library…** en sla op met de extensie `.csv` (met de documenteenheden die overeenkomen met uw PathPilot-machine of Hub-profiel). CamCraft schrijft de vereiste kopregel `Mill Tool Table` en de kolommen `Tool number,Description,Z offset,Diameter,...` met lengtecorrecties op nul.
3. Open in PathPilot of PathPilot Hub het tabblad **Offsets**, kies **Import** en selecteer het geëxporteerde `.csv`-bestand, zodat de simulator of machine dezelfde gereedschapsnummers en diameters bevat als uw geposte `.nc`-programma. Stel vóór het verspanen de Z-lengtecorrecties van de gereedschappen op de controller in door aanraken, of voer ze daar in.

### Hurco WinMax (.TCM)

**Import library…** leest ook Hurco WinMax `.TCM`-gereedschapsbibliotheken in XML, met behoud van gereedschapsnummers, namen, diameters, aantallen spaangroeven, spaangroef- en gereedschapslengtes, hoeken, puntradiussen, schroefdraadspoeden, fabrikantnamen en `AbsoluteGaugeLength` (als de meetlengte van de gereedschapshouder). Hurco-codes voor `ToolType` worden strikt aan CamCraft-gereedschapssoorten gekoppeld; elk WinMax-gereedschapstype waarvoor CamCraft geen overeenkomende soort heeft (zoals spiebaan-, zwaluwstaart-, hoekafrondings- of achterwaartse vlakverzinkfrezen), wordt geweigerd en bij naam genoemd in plaats van geraden.

**Export library…** met de extensie `.TCM` schrijft UTF-8-XML met een BOM en CRLF-regeleinden, met alleen de velden voor de gereedschapsgeometrie die CamCraft beheert. De status van de besturing (`UsedTime`, `Flags`, `GeometryFlags` en de indexnummers van de sonde-offsets) wordt weggelaten, zodat importeren in WinMax de standtijd van het gereedschap of de sondegegevens niet reset. Of een WinMax 9.01-besturing geëxporteerde gedeeltelijke `.TCM`-bestanden accepteert, moet nog op de machine worden geverifieerd.

Wat het bestand als `AbsoluteGaugeLength` vermeldt, hangt af van de gereedschapshouder van het gereedschap:

| Houder | `AbsoluteGaugeLength` |
| --- | --- |
| Geen houderbody | De houderlengte van het gereedschap, zoals ingevoerd bij het gereedschap |
| Gereedschapshouder uit de bibliotheek (gekozen, of de standaard van de machine) | De meetlengte uit de bibliotheek |
| Beitelhouderbody voor de draaibank (een boorstang) | De houderlengte van het gereedschap, zoals ingevoerd bij het gereedschap |
| Getekend houderprofiel, geïmporteerde houderbody, componentstapel | Geen bestand: de export weigert het gereedschap |

Een getekende of geïmporteerde houder, of een componentstapel, vermeldt geen meetlengte, en het is niet bekend wat een WinMax-besturing doet met een gereedschap waarbij dat element ontbreekt. De export weigert zo'n gereedschap met een melding die het bij naam noemt en schrijft geen bestand. Exporteer het naar `.camtools`, dat de houder volledig behoudt.

De export weigert ook een gereedschap waarvan het bestand de diameter van de gereedschapshouder niet kan bevatten: de import geeft een gereedschap met een meetlengte een houder van tweemaal de schachtdiameter, ten minste 20 mm. Een bredere houder, zoals een houder uit de bibliotheek, wordt geweigerd en bij naam genoemd; gebruik `.camtools` om die te behouden.

## Gereedschapsnummering

**Tool number** stelt het controllernummer van de machine in. Nul betekent de positie van het gereedschap in de gereedschapslijst van het document, te beginnen bij één. Een expliciet nummer moet tussen 1 en 99999 liggen. Een machine kan een lagere controllerlimiet opgeven (`tooling.max_tool_number`, zie [Machines](@/guide/check-and-post/machines.md)); elke postprocessor weigert een gereedschapsnummer daarboven. Het gereedschapsnummer levert het geposte `T`-woord en het nummer van de lengtecorrectie waar die postprocessor er een gebruikt. Gereedschappen die uit een PathPilot-tabel (`.csv`) of Hurco-tabel (`.TCM`) worden geïmporteerd, behouden de controllernummers uit hun bestand (`T<n>`), en het importeren is één stap die ongedaan kan worden gemaakt.

Twee verschillende gereedschappen kunnen niet hetzelfde expliciete nummer gebruiken. Een latere controle bij het posten detecteert ook een conflict tussen een expliciet nummer en een automatisch nummer op basis van de lijstpositie. De controle geldt voor de gereedschappen die op elke machine worden gebruikt, ook voor gereedschappen die door verschillende opspanningen op die machine worden gebruikt. Ken vóór het posten unieke nummers toe die overeenkomen met de gereedschapstabel van de echte machine.

## Veelvoorkomende weigeringen

| Melding of situatie | Actie |
| --- | --- |
| `the document has no tools to export` | Voeg een gereedschap toe voordat u exporteert. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, niet-ondersteunde versie of niet-ondersteunde eenheden | Gebruik een geldig `.camtools`-bestand, PathPilot-bestand (`.csv`) of Hurco-bestand (`.TCM`). Laat rij 1 van PathPilot intact. |
| Een gereedschap komt twee keer voor, heeft geen naam of heeft ongeldige afmetingen | Corrigeer het genoemde record. Afmetingen moeten eindig zijn en geldig voor het gereedschapstype. |
| Hurco-gereedschapstype heeft geen CamCraft-gereedschapssoort | Verwijder of converteer het genoemde niet-ondersteunde Hurco-gereedschapstype (bijvoorbeeld spiebaan, zwaluwstaart of achterwaarts vlakverzinken). |
| `tool number T<n> is already '<other>'s` | Gebruik de modus **Replace library** of hernummer eerst het conflicterende gereedschap in het document. |
| `nothing to import` | Elk geïmporteerd gereedschap komt al overeen met het document. Er is geen wijziging nodig. |
| `replace would remove tool` | Houd dat gereedschap in de bibliotheek of wijs een ander gereedschap toe aan de genoemde bewerking. |
| Een behouden of geïmporteerde body past niet | Corrigeer de afmetingen of de plaatsing van het gereedschap en de body. De import past niets toe. |
| Een koppeling ontbreekt of is niet eenduidig | Geef de vereiste assenstelsels op en selecteer de genoemde coördinatenstelsels van het doel en het stuk. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Gebruik de Haas-postprocessor, die een linkse tap als G74 schrijft. Gebruik bij elke andere postprocessor een rechtse tap of maak de schroefdraad op een andere manier. |
| `would both post as T` | Geef de twee genoemde gereedschappen verschillende controllernummers. |

Deze controles vervangen niet het meten, een juiste gereedschapstabel van de machine of [het proefdraaien van het programma](@/guide/fundamentals/proving-out.md).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
