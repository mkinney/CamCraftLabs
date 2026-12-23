+++
title = "Eerste keer starten"
description = "Het venster, het lint en een eerste gereedschapsbaan."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

## Eerst uitproberen in de browser

Als de release van deze site een browserversie heeft, opent [CamCraft in de browser](@/app.md) die zonder dat u iets hoeft te installeren (daarvoor is een browser met WebGL2 nodig: een actuele Chrome, Firefox, Edge of Safari), zodat u kunt rondkijken in het hieronder beschreven venster; als er geen browserversie is, meldt die pagina dat, en de voorpagina vermeldt wat van toepassing is. De browserversie opent een model of een project met de bestandskiezer van de browser. Save en Save As downloaden het project. Post downloadt het programma wanneer Output is ingesteld op één gecombineerd programma; één bestand per bewerking wordt geweigerd. Het instelblad, de gereedschapslijst, de STL van het bewerkte materiaal en de export van de gereedschapsbibliotheek worden ook als bestanden gedownload. Bestandsopdrachten waarvoor een map of een kiezer nodig is die de browser nog niet heeft (recente bestanden, themabestanden, bestanden van werkstukhouders en de bibliotheek met werkstukhouders, en enkele exports zoals het Agie-inspectiebestand, profiel-DXF en bestanden van gereedschapshouders) worden grijs weergegeven, of ze worden geweigerd met de reden op de statusregel. Installeer voor echt werk een [desktopversie](@/guide/getting-started/install.md).

## Het venster

Sneltoetsen op deze pagina zijn met Ctrl geschreven. Druk op macOS in plaats daarvan op Cmd (Cmd+N, Cmd+O enzovoort): CamCraft koppelt ze daar aan de Command-toets.

- **De applicatiebalk** is de donkere strook helemaal bovenaan. Links staan de naam CamCraft en de menu's **File**, **Edit**, **View**, **Operations**, **Window** en **Help**; daarna de snelle acties **Save**, **Undo** en **Redo**, de knop **Home** (de startpagina, zie hieronder) en een tabblad voor het geopende document met een sluitknop. Rechts staan **Donate**, **Feedback**, **Help** en **Settings**. Elk menu is opgebouwd uit dezelfde opdrachtentabel als het lint, dus een opdracht staat maar in één menu, en een regel die een dialoogvenster opent eindigt op "…". **Operations** bevat Setups, Stock en Origin, een submenu voor elke bewerkingssectie, Generate, en Simulate, Paths en Deviate. **View** heeft het submenu **Panels** (de deelvensters browser, eigenschappen, machines en AI Chat tonen of verbergen, deelvensterindelingen, de indeling herstellen) en het submenu **Theme** (de thema's, **Browse…** en de modi voor kleurenzien). Wanneer het venster te smal is, verhuizen de menu's die niet passen naar een menu **More**.
- **Het lint** is een kaart onder de applicatiebalk. De tabbladen volgen de volgorde van het werk: **Setup**, een tabblad voor elke bewerkingssectie die de machine kan uitvoeren, **Simulate** en **Post**. Een machine voor frezen heeft Setup, 2D, 3D, Drill, Multi-axis, Simulate en Post; een draaibank heeft Setup, Drill, Turn, Simulate en Post. Wanneer u een bewerking opent, wordt het tabblad van de bijbehorende sectie geselecteerd. Elke groep heeft haar naam onder de knoppen (op het tabblad Setup: File, Setup, Edit en View; op een sectietabblad: Create, Toolpath, Inspect en Output; op Simulate: Playback, Stock en View; op Post: Output en File). Klik op de naam van een groep om een menu met alle opdrachten van de groep te openen. In een venster van minstens 800 punten hoog hebben de knoppen een label; in een lager venster toont de rij alleen pictogrammen, en de knopinfo van elke knop geeft de opdracht. In een smal venster worden de knoppen smaller, daarna wordt een groep samengevouwen tot één knop en vervolgens opgenomen in het menu **»** aan het einde van de rij; er valt geen opdracht weg. Met de toetsen Left en Right gaat u van het ene tabblad naar het andere.
  - **Setup:** de groep File bevat {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (een model importeren, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (een project, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) en **Save As** (Ctrl+Shift+S). De groep Setup bevat {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (de nulpuntverschuiving) en {{ <icon name="tools" /> }} **Tools**. De groep Edit bevat **Undo** (Ctrl+Z) en **Redo** (Ctrl+Y). De groep View bevat **Panels** en **Theme**. **Panels** toont of verbergt Browser, Properties, Machines en AI Chat. **Panel setups...** slaat paneelindelingen op; **Reset layout** herstelt de standaardindeling.
  - **De machinemodus** (Milling, Turning, Mill-turning) is één knop links van de rij tabbladen. Klik erop en daarna op een regel om van werkruimte te wisselen.
  - **De bewerkingstabbladen** hangen af van de machinemodus. Bij frezen zijn er **2D**, **3D**, **Drill** en **Multi-axis**; een draaibank heeft **Turn**. De groep Create bevat de lijst met bewerkingen. Klik met de rechtermuisknop op een bewerking om deze vast te zetten (maximaal vier vastgezette). De groep Toolpath (gereedschapsbaan) bevat {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) en **Delete**. Inspect bevat {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) en {{ <icon name="act-frame-all" /> }} **Frame** (F). Output bevat **Post** (Ctrl+P).
  - Een sectietabblad toont zijn bewerkingen in een rij. Als het tabblad te smal is, verdwijnen de laatste achter een deur **More** die ze allemaal opsomt. Een grijs weergegeven bewerking vermeldt in de tooltip waarom.
  - **Simulate:** speel de gereedschapsbaan af met **Simulate**, vergelijk het bewerkte materiaal met **Deviate**, toon **Paths**, of breng de scène in beeld met **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** schrijft het programma; **Save** en **Save As** slaan het project op.
  - **Search commands** is het veld aan het rechteruiteinde van de rij tabbladen. Druk op **S** (wanneer geen tekstveld de toetsenbordfocus heeft) of klik erop, typ een deel van een naam, een tabblad, een groep of een menupad, en druk op Enter of klik op een regel om het commando uit te voeren, op welk tabblad het ook staat. Een commando dat nu niet kan worden uitgevoerd, staat grijs in de lijst.
  - **Fold** klapt het lint in tot de rij tabbladen, zodat het aanzicht de commandorij erbij krijgt; **Open** haalt het terug. CamCraft onthoudt de keuze voor de volgende start.
- **De browser** toont de inhoud van het document: {{ <icon name="tree-part" /> }} modellen, {{ <icon name="tree-setup" /> }} opspanningen met hun {{ <icon name="tree-stock" /> }} materiaal, {{ <icon name="tree-machine" /> }} machine, {{ <icon name="act-post" /> }} post, {{ <icon name="tree-fixture" /> }} werkstukhouders en {{ <icon name="tools" /> }} gereedschappen, en de {{ <icon name="tree-op-group" /> }} bewerkingen.
  - Elke bewerkingsrij heeft een statuswoord: **current**, **never** (nog niet gegenereerd), **stale**, **review**, **refused** (de post weigert de bewerking) of **blocked**. Een rustige rij of een rij met een waarschuwing toont haar woord aan het einde van de rij; een rij met stale of review, of een rij met waarschuwingen, draagt ook een waarschuwingsteken. Een geweigerde of geblokkeerde rij, of een rij waarvan het genereren is mislukt, draagt een foutteken en, in plaats van het woord, een knop "Show ... in Issues" (met de naam van de bewerking). De knop opent de kaart Issues bij de regel van die rij, waar de reden wordt vermeld. De tooltiptekst begint met het statuswoord en het soort bewerking, en bevat de waarschuwingen van de rij.
  - Rijen klappen in en uit met hun pijlen, en het oog op een rij verbergt of toont deze. Het keuzerondje op een opspanningsrij maakt dat de actieve opspanning. Versleep een bewerking om de programmavolgorde te wijzigen: neerzetten op de bovenste 30 procent van een rij plaatst de bewerking vóór die rij, en neerzetten op de rest plaatst haar erna.
  - Het toetsenbord werkt in de boomstructuur: met de pijltoetsen loopt u door de rijen, Left en Right klappen in en uit, Enter opent een rij zoals een klik dat doet, en F2 wijzigt de naam van een modelgroep.
  - De gereedschappen van het document zijn die van het venster **Tool library** - de cel Tools van het lint, of het menu View van deze Browser: het somt elk gereedschap op en opent, bewerkt en verwijdert er een. Onder een opspanning toont **Tools in this setup** de gereedschappen die de bewerkingen van de opspanning gebruiken, met hun gereedschapsnummers.
  - De rij Machine toont **not set** met een waarschuwingsteken wanneer de opspanning geen machine heeft; een klik opent de machinepagina.
  - Zolang het programma geen bewerking heeft, staat er onder aan de browser de hint "Setup first: machine, stock and work zero, then the operations in program order." (eerst de opspanning: machine, materiaal en werkstuknulpunt, daarna de bewerkingen in programmavolgorde).
  - Dezelfde status, hetzelfde aantal waarschuwingen en hetzelfde aantal weigeringen door de post worden getoond in de band Properties, de pillen, de browserrij en de statusregel. Een bewerking die de post weigert, toont nooit "OK" of "up to date".
- **Het eigenschappenpaneel** toont de pagina van wat u ook hebt geselecteerd. Bij een gereedschap toont het de instellingen van dat gereedschap; bladeren door de gereedschapsbibliotheek gebeurt in het aparte venster **Tool library** (zie [Gereedschappen](@/guide/set-up/tools.md)).
- **Het viewport** toont het model, het materiaal, de gereedschapsbanen en de simulatie. Het is de ruimte die de kaarten van de browser en de eigenschappen vrijlaten, en het wordt eronder getekend. Het heeft geen tabbalk.
- **Berichten** verschijnen als kleine meldingen rechtsonder in het viewport. Een gewoon bericht verdwijnt na enkele seconden; een weigering of een waarschuwing blijft staan totdat u deze sluit. Een geweigerde post en een mislukte import blijven ook in de kaart **Issues** staan.
- **De statusstrook** onderaan toont rechts drie chips: de **eenheden**, de **nulpuntverschuiving** die de post van de opspanning gebruikt (bijvoorbeeld G54, of `preset 1` bij een Heidenhain-post) en de **post**. Beweeg de muisaanwijzer over een chip om te lezen wat het is. De strook toont geen aantal bewerkingen. **Regenerate all stale** draait op de achtergrond met een voortgangskaart en **Cancel**, en het venster blijft bruikbaar.

### Kaarten, inklappen en pillen

De browser, het eigenschappenpaneel en de andere panelen zijn kaarten met afgeronde hoeken, een kleine tussenruimte en een zachte schaduw. De werkruimte draait op de paneelhost van SolidCraft: u kunt een kaart openen, sluiten, inklappen, van grootte veranderen, stapelen en zwevend maken, en de indeling opslaan als paneelindeling (**View > Panels**). Paneelindelingen die door een oudere build zijn opgeslagen, worden bij het laden geconverteerd. Een indeling die niet kan worden geconverteerd, wordt geweigerd met vermelding van haar naam, en de standaardindeling blijft staan; bij het laden wordt het opgeslagen bestand nooit herschreven, zodat een oudere build het nog steeds kan lezen.

Klap een zijkaart in en deze blijft op haar plaats staan als haar kopstrook: de greep, de titel met de status als tekst, en een uitklappijl, boven aan haar kolom en met de breedte van de geopende kaart. De rest van de kolom gaat naar het aanzicht. Eén klik op de pijl opent de kaart weer op dezelfde plaats en met dezelfde grootte. Een klik of een sleepbeweging op een ingeklapte strook selecteert niets en roteert niet in het aanzicht. Inklappen is een weergavestatus: het is geen commando en voegt niets toe aan Undo.

### In het viewport

- **De pil Display** onderaan in het midden is de werkbalk van het viewport. Deze bevat **Display** en standaard de bedieningsknoppen voor het aanzicht: het voor-, boven-, rechter- en isometrische aanzicht, roteren, pannen, zoomen en alles passend in beeld. Gereedschapsbanen en de draadmodelschakelaar staan niet op de standaardbalk. Toon de gereedschapsbanen met **Paths** in de groep Inspect van het lint, en kies de draadmodelweergave in het menu Display, onder **Display mode**. U kunt beide knoppen weer op de balk zetten. Klik met de rechtermuisknop op de werkbalk, of open **Settings > Viewport toolbar**, om een knop toe te voegen (andere aanzichten, projectie, gereedschapsbanen, draadmodel, Generate, Simulate, Post), er een te verwijderen, er een naar links of rechts te verplaatsen, of de standaardknoppen te herstellen. De balk biedt plaats aan maximaal 12 knoppen. De keuze wordt voor u bewaard, niet in het project. De andere gereedschappen (Move, Rotate, doorheen selecteren, Orbit, Pan, Zoom, wereldassen, projectie) staan in het menu Display, in de groep **Tools** bovenaan. In een smal aanzicht krimpt de pil tot alleen de knop Display, en het menu daarvan toont de knoppen van de werkbalk als regels. De pil blijft zichtbaar tot een aanzicht van 128 punten breed en 260 punten hoog; daaronder toont het aanzicht geen pil en geen aanzichtkompas.
- **Measure features** (een regel van de groep **Look at** in het menu Display, de toets **I**, of **Measure** in Search commands) opent het paneel **Measure**. De regel is aangevinkt zolang het gereedschap aan staat; kies de regel of druk opnieuw op **I** om het gereedschap te sluiten. Klik op een vlak, een rand of een punt van een stuk, een werkstukhouder of het materiaal: één selectie leest het kenmerk uit (de hoogte, oppervlakte en normaal van een vlak, de diameter en diepte van een gat, de lengte van een rand, de X Y Z van een punt), en een tweede selectie voegt dX, dY, dZ, de rechtstreekse afstand en, bij twee evenwijdige platte vlakken, de afstand ertussen toe. De meetwaarden zijn in het coördinatenstelsel (WCS) van de actieve opspanning (de standaard) of in World, en vermelden hoe nauwkeurig het raster van het model is. Meten verandert niets en voegt geen stap voor ongedaan maken toe. Via MCP geeft `measure` dezelfde meetwaarden.
- **De hintregel** onder de pil noemt de actieve invoer. In rust somt deze de muisacties op. Een gebaar op een aanraakscherm toont tikken, roteren met één vinger, pannen met twee vingers en zoomen door te knijpen. Een gebaar op een precisietouchpad toont pannen en zoomen door te knijpen. De regel noemt ook de cameramodus terwijl er wordt gesleept.
- **De hoogtelegenda** linksboven somt de hoogten van de geopende bewerking op, elk met zijn kleur en waarde. Een Z-hoogte wordt in het aanzicht getoond als een plat vlak. Bij een bewerking om een rotatie-as wordt een hoogte die een straal is, getoond als een doorzichtige cilinder om de rotatie-as, en de waarde ervan begint met "R".
- **De legenda Move types** linksboven toont de soorten bewegingen van de gereedschapsbanen die de weergave laat zien (Feed (voeding), Plunge (insteken), Rapid (ijlgang)), elk met zijn baankleur. De legenda verschijnt wanneer de banen zichtbaar zijn, en op het tabblad Simulate. Ze maakt plaats voor de legenda met hoogten zolang de groep Heights van een bewerking open is, zodat de twee kaarten nooit samen in beeld staan.
- **Richtingspijlen** op een baan zijn kleine gevulde pijlen in een tweede kleur (blauwgroen in het donkere aanzichtvenster). Ze blijven op elk zoomniveau ongeveer even groot, en een lange baan heeft één pijl voor een lang stuk voedingsbeweging.
- **Het weergavekompas** rechtsboven in de weergave heeft zes aspunten. Klik op een punt om langs die as te kijken; klik er nogmaals op om vanaf de tegenoverliggende kant te kijken. **Home** brengt de hele scène in beeld, en door op het kompas te slepen draait u de weergave rond. De isometrische weergave is de knop **Iso** van de werkbalk. Een bijschrift onder het kompas noemt de actieve nulpuntverschuiving en de weergave.
- **De standaardweergave** kijkt vanaf de bedienerszijde, van voren en van boven (+X, -Y, +Z).
- De **WCS page** vermeldt in de zweeftekst van een grijze knop voor een kwartslag waarom die grijs is. De rijen Flip X, Flip Y en Flip Z zien eruit als knoppen.

### Uiterlijk en contrast

De interface gebruikt het kleurenpalet van SolidCraft, de IBM Plex-lettertypen en de contrastregel van SolidCraft: op de ingebouwde thema's heeft broodtekst een contrast van minstens 4.5:1 en hebben secundaire labels een contrast van minstens 3:1. Het geopende bewerkingstabblad en de ingeschakelde primaire knoppen gebruiken een donkerdere accentvulling, zodat hun labels aan die regel voldoen. De pil **Donate** is een gewoon bedieningselement van de applicatiebalk, in de eigen tint van de balk, zodat **Generate** de enige primaire actie blijft. Waarschuwingen, fouten en succesmeldingen houden hun eigen kleuren. Vensters, dialoogvensters en menu's hebben een haarfijne rand, rondere hoeken en een schaduw, en de formulierelementen (selectievakjes, knoppen, keuzelijsten, getalvelden) zijn die van de kit; een getalveld dat u verlaat zonder te typen, houdt zijn exacte waarde.

Houd de muisaanwijzer boven een knop van het lint om te lezen wat die doet. Een grijze bewerking vermeldt in de tooltip waarom, bijvoorbeeld "No tool yet - add one (Setup > Tools)" (nog geen gereedschap - voeg er een toe (Opspanning > Gereedschappen)) of "No stock yet - set up stock first (Setup > Stock)" (nog geen materiaal - stel eerst het materiaal in (Opspanning > Materiaal)).

Alle sneltoetsen en muisgebaren, voor Windows, Linux en macOS, staan op de pagina [Toetsenbord en muis](@/guide/getting-started/keyboard-and-mouse.md).

### De startpagina

Wanneer u CamCraft start zonder een bestand op te geven, wordt het project opnieuw geopend dat bij de laatste normale afsluiting open was, als **Reopen the last project at start** aan staat (Settings > Appearance). Anders verschijnt de startpagina in plaats van de deelvensters. De pagina toont uw recente projecten, de nieuwste eerst. Klik op een project om het te openen. Een projectbestand dat er niet meer is, is grijs en gemarkeerd met **(missing)**; houd de muisaanwijzer erboven om te zien waar het stond. De pagina heeft ook **Open project…**, **New project** en **Back to the project**.

De knop **Home** op de applicatiebalk toont de pagina op elk moment opnieuw. Druk er nogmaals op, of kies **Back to the project**, om terug te keren naar uw document. De pagina sluit vanzelf wanneer het document verandert, bijvoorbeeld wanneer een project wordt geopend. Als u een project vanaf de pagina opent terwijl u niet-opgeslagen wijzigingen hebt, wordt eerst om bevestiging gevraagd, zoals bij elk openen van een project. Het lint toont het versienummer als er ruimte is.

### Een voorbeeldproject openen

Een releasepakket levert voorbeeldprojecten mee in een map `examples` naast het programma. Kies {{ <icon name="file-import" /> }} **Open** in de groep File op het tabblad **Setup**, daarna **Open example**, en kies een project. De lijst toont de projectbestanden (`.cc` en `.camproj`) in die map op naamvolgorde. Als de map er geen bevat, staat er **No example projects**. Het item ontbreekt wanneer de map niet bestaat en in de browserversie. Als u een voorbeeld opent terwijl u niet-opgeslagen wijzigingen hebt, wordt eerst om bevestiging gevraagd, zoals bij elk openen van een project.

### Een bestand openen vanaf de opdrachtregel

Het uitvoerbare bestand voor de desktop accepteert één bestand op de opdrachtregel:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Een modelbestand wordt geïmporteerd; een projectbestand wordt geopend. Het pad kan vergezeld gaan van opties. Een onleesbaar bestand, een onbekende extensie of meerdere bestandspaden geven de statusmelding `open refused` en laten een leeg project achter. Zie [Opdrachtregel](@/guide/automate/cli.md#open-a-file-in-the-window) voor de ondersteunde extensies en het verschil met de headless-tool. Als u headless een project opent waarvan het gekoppelde modelbestand sinds de laatste keer opslaan is gewijzigd, wordt het project toch geopend: het gewijzigde bestand wordt opnieuw geïmporteerd, en het openen geldt niet als mislukt.

### Wat u ziet na het openen van een document

Bij het openen van een document wordt de camera gericht op het geopende werkstuk en het materiaal, zodat het roteren om het werkstuk draait en niet om het richtpunt van de vorige weergave. Druk op F om op elk moment opnieuw alles in beeld te brengen. Bij een draaibank legt het aanzichtvenster de spilas van links naar rechts, met de dwarsslede omhoog (een draai-freesmachine, dat is een draaibank met aangedreven gereedschappen, houdt de weergave voor frezen). Dit verandert alleen de weergave, niet de nulpuntverschuiving of het door de postprocessor uitgevoerde programma.

### Updatemeldingen

De desktopapp controleert GitHub Releases bij het opstarten, hoogstens eenmaal per 24 uur. Als een nieuwere versie wordt gevonden, verschijnt **Update available: vX.Y.Z** in het lint. Selecteer die melding om de release-opmerkingen in uw browser te openen. Om de controle bij het opstarten uit te schakelen, vinkt u **Check for updates** in **Settings** uit.

### Over

**Settings** heeft een sectie **Over**: wat CamCraft is, links naar de beheerder en de repository, de **Version**, **Build time** en **Source commit** van de build, links naar de vermeldingen van derden en de licentie van CamCraft, en een lijst **Contributors** met openbare GitHub-logins. De lijst is in de build opgeslagen en wordt offline getoond; een build zonder de lijst meldt dat. Bots, de beheerder en logins op de afmeldlijst worden niet vermeld. CamCraft is onafhankelijk van Autodesk, eigenaar van het handelsmerk HSMWorks.

### Thema's en schermlezers

Het lint, de groepsbijschriften ervan, de bewerkingstabbladen en de boom van de browser nemen hun groottes en kleuren over van het thema, zodat tekst en symbolen zowel in Horizon Day als in Teal Night duidelijk leesbaar zijn. De rijen van de browser, hun oogschakelaars en de rijen van het contextmenu hebben toegankelijkheidslabels, zodat een schermlezer of een geautomatiseerde test ze kan benoemen.

De themalijst op de pagina **Appearance** van **Settings** heeft eerst **Dark** en **Light**, daarna de ingebouwde thema's in de stijl van SolidCraft, zoals Nord, Gruvbox, Tokyo Night en SolidCraft 95. De korte themalijsten (**View > Theme** en de themaknop van het lint) eindigen op **More themes…**, dat die pagina opent. Een thema verandert de vensters, menu's en panelen; de 3D-weergave houdt de achtergrond van Dark of Light, zodat gereedschapsbanen, bewegingen en waarschuwingen in elk thema hetzelfde te lezen zijn. **Browse…** laadt een themabestand in het eigen formaat van CamCraft of in het themaformaat van SolidCraft. Een thema dat de actieve kleurenzichtmodus niet kan lezen, wordt bij het kiezen geweigerd met een melding die het thema bij naam noemt ("theme not selected: ..." (thema niet geselecteerd)), en er verandert niets.

### Lijnbreedte en anti-aliasing

Open **Settings** op de applicatiebalk en selecteer daarna **Graphics** om in te stellen hoe het aanzichtvenster tekent:

- **Line width** (1, 1.5, 2 of 3 pt; 1.5 is de standaard) stelt de breedte in van gereedschapsbanen, hoogtevlakken, contourlijnen en assen. Deze lijnen hebben altijd vloeiende randen.
- **Anti-aliasing** (Off, 2x of 4x; 4x is de standaard) verzacht de randen van modellen en materiaal. 4x gebruikt het meeste grafische geheugen; zet het lager op een trage geïntegreerde grafische chip. Een aantal dat het grafische apparaat niet biedt, wordt wel getoond, maar kan niet worden gekozen.

Beide keuzes worden bewaard voor de volgende start.

Het venster **Settings** heeft links een paginalijst en een zoekveld dat op elke pagina een instelling vindt. Een keuze is meteen zichtbaar, maar wordt pas opgeslagen wanneer u op **Apply** of **OK** klikt. **Cancel**, of Esc, draait alle wijzigingen terug. **Restore page defaults** zet de geopende pagina terug op de standaardwaarden. Instellingen staan niet in de geschiedenis voor ongedaan maken.

## De kaart Issues

De **Issues card** is het venster voor informatie en fouten onder de weergave. Het is een kaart van de paneelhost, net als de andere, dus u kunt haar vastzetten, inklappen en zwevend maken. In een nieuwe indeling is ze aanvankelijk gesloten, en een gesloten kaart wordt als pil weergegeven. De tabrij heeft drie tabbladen: **Issues**, met het aantal openstaande problemen; **Jobs**, met het aantal lopende en wachtende generaties; en **Checks**. De kaart opent op Issues.

### Issues

Het tabblad Issues heeft één rij voor elk openstaand probleem. Elke rij is een meldingskaart: de titel is de oorzaak in één zin, de ondertitel het woord voor het niveau (failed, stale, review of note), en ze heeft één herstelknop. Klap een rij uit voor de details; **Copy details** kopieert de volledige oorzaak, en de oorzaak staat ook in de zweeftekst van de rij. De knop **Report** van de kaart opent het venster om een probleem te melden. De knop **Delete** ervan verwijdert niets: een probleem verdwijnt wanneer de oorzaak is verholpen, en de statusregel meldt dat. Mislukte rijen staan bovenaan, en het getal op het tabblad telt alle rijen.

| De oorzaak | De knop | Wat het doet |
|---|---|---|
| Het gereedschap past niet bij de bewerking | **Choose tool** | Opent de bewerkingspagina bij de gereedschapsrij (Tool) |
| De postprocessor weigert de bewerking | **Show warnings** | Opent de pagina van de bewerking |
| De laatste generatie van de bewerking is mislukt (een opgeslagen status Failed, zie [Een weigering lezen](@/guide/reference/refusals.md)) | **Regenerate** | Genereert de bewerking opnieuw, net als de knop Generate van de bewerking |
| Er staat een venster **Post refused** open | **Show refusal** | Brengt dat venster naar voren |
| De gereedschapsbaan is verouderd | **Regenerate** | Genereert de bewerking opnieuw, net als de knop Generate van de bewerking |
| De bewerking heeft waarschuwingen die u moet lezen | **Show warnings** | Opent de pagina van de bewerking |
| De bewerking heeft alleen opmerkingen over het insteken | **Show warnings** | Opent de pagina van de bewerking |
| Een opspanning heeft geen machine | **Choose machine** | Opent de pagina Machine van die opspanning |

Een bewerking die nooit is gegenereerd, heeft geen rij; de browser toont die als **never**. De rijen lezen dezelfde status van de bewerking als de browser, de band Properties en de statusregel, zodat de vier elkaar nooit tegenspreken. De kaart is de enige plaats die de reden van een mislukking vermeldt: een mislukte generatie opent de kaart bij de bijbehorende rij, en de band en de rij in de browser verwijzen ernaar. Een rij van een weigering blijft staan nadat u het document bewerkt, en krijgt de toevoeging "The document has changed since." (het document is sindsdien gewijzigd). De rij verdwijnt wanneer een post slaagt, wanneer u het venster **Post refused** sluit, of wanneer u een ander document opent of begint.

### Jobs

Het tabblad Jobs heeft één rij voor de lopende generatie: de bewerking, de tijd dat deze al loopt, hoe ver deze is (een percentage, of een stap wanneer de generator geen totaal opgeeft), een voortgangsbalk en **Cancel**. Elke wachtende job heeft ook een rij met **Cancel**. De knop Cancel van een rij stopt alleen die job, en de wachtrij loopt door; **Cancel generation** in de overlay van de weergave stopt nog steeds de lopende job en laat de wachtrij vervallen. Daaronder toont het tabblad de mislukte en geweigerde bewerkingen (bij elk staat "see Issues" (zie Issues)), een mislukking die in geen enkele status van een bewerking is vastgelegd, met de volledige oorzaak, en de recent gegenereerde en geannuleerde eindresultaten. Het label van het tabblad telt mislukt en geweigerd apart, bijvoorbeeld "Jobs 0 · 1 failed". Een post die loopt, heeft de eerste rij.

### Checks

Het tabblad Checks heeft drie rijen: **Collision** (botsing), **Machine travel** (slag van de machine) en **Fixture** (werkstukhouder). Elke rij toont geslaagd, mislukt of niet uitgevoerd. Een controle slaagt alleen wanneer elke bewerking een actuele gereedschapsbaan heeft en er niets is gevonden; anders is de controle niet uitgevoerd, en wordt vermeld om hoeveel bewerkingen het gaat. Zonder machine zijn de controles van slag en werkstukhouder niet uitgevoerd. De rij Fixture telt zijn lichamen. Als deze controle geen botsing vindt en een lichaam overslaat, toont de rij **partly checked** en "Not checked: ghost (no geometry to read)." (niet gecontroleerd: geen geometrie om te lezen). Een mislukte controle is te zien in het label van het tabblad ("Checks · 1 failed"). De toelatingscontrole vóór het posten blijft daarnaast gelden.

### De Issues-pil

Vouw de kaart in of sluit deze, en ze wordt de **Issues pill** linksonder in de weergave. De pil toont "Issues" en daarna een symbool en de aantallen als tekst, bijvoorbeeld "1 failed · 1 note". Een openstaand venster **Post refused** wordt apart geteld als "refused" (geweigerd), zodat het aantal "failed" (mislukt) gelijk is aan het aantal mislukte en geweigerde bewerkingen in de pil van de browser. Eén klik op de pil opent de kaart weer. De sluitknop van de pil wist deze niet ("Issues cannot be cleared" (issues kunnen niet worden gewist)): de issues verdwijnen wanneer hun oorzaken zijn verholpen.

<a id="a-first-toolpath"></a>

## Een eerste gereedschapsbaan

1. **Importeer een model.** Klik op {{ <icon name="folder-open" /> }} **Model** en kies een STL-, OBJ- of STEP-bestand. Als een geïmporteerd raster gaten heeft, staat op de pagina van het model **Repair mesh**, dat hoekpunten samenvoegt, gaten vult en meldt wat er is gewijzigd. Gesloten STL- en OBJ-schalen met naar binnen gerichte wikkelrichting worden bij het importeren naar buiten gekeerd, zodat de controles van het volumelichaam de buitenkant van het werkstuk gebruiken. Een gesloten STEP-schaal die bij het omzetten in een raster wanden mist, kan als **Incomplete** worden geladen om te bekijken en voor de opspanning. De pagina ervan noemt het gat; elke bewerking erop wordt bij de post geweigerd. Exporteer een deugdelijk model opnieuw of importeer een STL; het facetbudget verhogen herstelt ontbrekende wanden niet.
2. **Stel het ruwe materiaal in.** Klik op {{ <icon name="tree-stock" /> }} **Stock**. Het ruwe materiaal is een blok, een cilinder of een kopie van een model.
3. **Plaats het werkstuknulpunt.** Klik op {{ <icon name="tree-wcs" /> }} **Origin** om het werkstukcoördinatenstelsel (WCS) in te stellen waarin het programma is geschreven.
4. **Voeg een gereedschap toe.** Klik op {{ <icon name="tools" /> }} **Tools** en daarna op **New tool…**. Vul het type en de maat van het snijgereedschap in en kies dan **Add tool**. Zie [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md) voor gereedschapshouders, gereedschapsnummers en het importeren en exporteren van `.camtools`-bibliotheken.
5. **Voeg een bewerking toe.** Kies er een uit een groep bewerkingen, bijvoorbeeld {{ <icon name="op-face" /> }} **Face** op het tabblad **2D**. De pagina ervan opent met tabbladen: Geometry, Heights, Passes, Lead in / Lead out (contour benaderen / contour verlaten), Feeds (voedingen) (en Machine voor enkele soorten). Een soort toont alleen de tabbladen waarvoor deze instellingen heeft.
6. **Genereer.** Klik op {{ <icon name="act-generate" /> }} **Generate** onder aan de pagina. **Apply** legt gewijzigde instellingen vast zonder te genereren; **Clear toolpath** verwijdert de baan, maar behoudt de bewerking.
7. **Controleer het.** Gebruik {{ <icon name="act-simulate" /> }} **Simulate** om het programma op het ruwe materiaal af te spelen, en {{ <icon name="tree-stock" /> }} **Deviate** om het bewerkte materiaal met het model te vergelijken.
8. {{ <icon name="device-floppy" /> }} **Save** het project (`.cc`) en {{ <icon name="act-post" /> }} [post](@/guide/check-and-post/posting.md) het.

Meer taken: [Veelvoorkomende werkwijzen](@/guide/getting-started/workflows.md).

Volledige eerste werkstukken, elk op één machine: [Uw eerste freesstuk op een bovenfrees](@/guide/getting-started/first-router-part.md) (een freesopdracht in plaatmateriaal) en [Uw eerste 4-assige werkstuk](@/guide/getting-started/first-4axis-part.md) (geïndexeerd 3+1-werk op een Tormach 770MX met een microARC 4). Op dezelfde machine wordt in [Uw eerste continue 4-assige programma](@/guide/getting-started/first-continuous-4axis-part.md) een programma gepost en in lege snede uitgevoerd dat A draait tijdens de voedingsbewegingen.

## Ongedaan maken

Elke wijziging in het document is een opdracht, zodat u met Ctrl+Z en Ctrl+Y (Cmd+Z en Cmd+Y op macOS) door importen, ruw materiaal, gereedschappen, instellingen van bewerkingen en opspanningen stapt. Themawijzigingen, het verplaatsen van de weergave, aanwijzen met de muis en de afspeelpositie van de simulatie vallen niet onder de geschiedenis.

Lees voordat u een model importeert [Eenheden en coördinaten](@/guide/reference/units-and-coordinates.md): een STL- of OBJ-bestand heeft geen eenheid, en een fout van een factor 25.4 is gemakkelijk over het hoofd te zien.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
