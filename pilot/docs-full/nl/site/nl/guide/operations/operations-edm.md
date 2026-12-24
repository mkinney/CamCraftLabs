+++
title = "Draadvonken en zinkvonken"
description = "De bewerkingen Wire Contour, Sinker Burn en Sinker Side Burn: de vonkmachine en de condities die ze nodig hebben, hun instellingen en standaardwaarden, en de weigeringen die u het vaakst zult tegenkomen."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is het naslagwerk voor de EDM-soorten van het lint [bewerkingen](@/guide/operations/_index.md): **Wire Contour**, de enige soort in de groep **Wire EDM**, en **Sinker Burn** en **Sinker Side Burn** (met het opschrift **Side Burn**), de twee soorten in de groep **Sinker EDM**. Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een document in inches); voedingen zijn in mm/min. De soorten met draad komen eerst; de zinkvonksoorten volgen vanaf [Sinker EDM](#sinker-edm).

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Draadvonken: de machine, de draad en de postprocessor

**Een machine voor draadvonken.** Wire Contour heeft een opspanning nodig waarvan het machinebestand de soort `wire_edm` declareert. De bibliotheek bevat **Sodick ALC400G**; de slag en de coniciteitslimiet ervan zijn opgegeven. Ze levert ook een startset met voorbeelden mee: drie condities, geleiderhoogtes en automatisch inrijgen van de draad (zie **Condities** hieronder). Met de voorbeelden kunt u een eerste Wire Contour genereren en posten. Het zijn geen cijfers van Sodick: vervang ze voordat u gaat snijden. Lever voor een andere machine een bestand met de eigen gegevens ervan aan (de sleutels staan in [Machinetypes](@/guide/check-and-post/machines.md)). De lintgroep **Wire EDM** wordt alleen getoond wanneer zo'n machine is gekoppeld. Op elke andere machine wordt de bewerking geweigerd ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), en een machine voor draadvonken accepteert op zijn beurt geen andere soort ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Geen gereedschap uit de bibliotheek.** De draad is geen gereedschap uit de gereedschapsbibliotheek: de diameter ervan en de vonkspleet komen uit de EDM-**conditie** van de machine, de enige bron voor beide. Een bewerking die een gereedschap noemt, wordt geweigerd ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Condities.** Het machinebestand vermeldt zijn condities onder `edm.conditions`, elk met een `id` en, voor een draadsnede, een `gap` (per zijde) en een `wire_diameter`, overgenomen uit de handleiding van uw machine. CamCraft leest alleen die twee getallen; vermogen en spoeling blijven bij de besturing, die ze kiest aan de hand van de id van de conditie.

Het bestand **Sodick ALC400G** levert drie voorbeeldcondities mee voor een draad van 0.25 mm: `C110` (grove verwerking, spleet 0.04 mm), `C120` (nasnede, spleet 0.02 mm) en `C130` (eindbewerking, spleet 0.01 mm). Elk heeft de opmerking "EXAMPLE - not a Sodick figure". Het bestand geeft ook voorbeeldhoogtes voor de geleiders op (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) en `edm.awt: true`, zodat de Sodick-postprocessor T91 / T90 schrijft. Zo vervangt u de voorbeelden:

1. Kopieer `sodick-alc400g.mch` en geef de kopie uw eigen modelnaam.
2. Schrijf in `edm.conditions` één regel voor elke conditie in de tabel van uw besturing: het C-nummer als `id`, de vonkspleet per zijde als `gap` en de draad als `wire_diameter`.
3. Verwijder de voorbeeldregels die niet in uw tabel voorkomen.
4. Stel `edm.lower_guide_z` en `edm.upper_guide_z` in op uw geleiderhoogtes. Stel `edm.awt` in op `false` als uw machine geen automatische draadinrijger heeft.
5. Koppel de kopie aan de opspanning. Een bewerking die een verwijderde voorbeeld-id noemt, wordt geweigerd, met vermelding van de naam.

**Posten en controles.** De ingebouwde postprocessors **Generic ISO Wire EDM** en **Sodick Wire EDM (Mark 21)** zijn bedoeld voor machines voor draadvonken. Een `.cps`-postprocessor van de gebruiker kan `wireEdm = true` declareren; het manifest en de machineondersteuning ervan worden vóór het posten gecontroleerd. Zie [Posten](@/guide/check-and-post/posting.md). EDM-codes en condities van de machine moeten uit de handleiding van de werkelijke besturing komen. Het programma controleert de snijvoeg van de draad, het profiel, het inrijgpunt, het plan voor het loskomen en de opgegeven machinelimieten. Simulate verwijdert geen materiaal bij draadbewerkingen: de draadcontroles beoordelen die.

De Sodick-postprocessor ondersteunt alleen verticale 2-assige sneden. Hij weigert coniciteit, 4-assige profielen, niet-ondersteunde bewegingen met hoekwoorden en G41/G42-offsets uit H-registers aan de besturingszijde, en noemt daarbij de naam van de bewerking. CamCraft verifieert de door hem gegenereerde baan van het draadhart, niet een offset die afzonderlijk in de besturing wordt gekozen. Offsets voor nasneden op dezelfde baan worden niet ondersteund. Wanneer de machine voor draadvonken in de machine-editor de **Tank** (ondergedompeld of niet ondergedompeld) en **Flushing** (hoog of laag) opgeeft, schrijft de Sodick-postprocessor T94 / T89 en T84 / T85 na elke keer inrijgen van de draad, vóór het conditiewoord; worden ze niet opgegeven, dan worden ze niet geprogrammeerd en worden ze in de besturing ingesteld. Woorden voor tank vullen, aftappen, spoelpomp en draadaandrijving worden nooit geschreven. De uitvoer voor Sodick is nog niet geverifieerd op een werkelijke besturing.

<a id="wire-contour"></a>

## Draadcontour

<!-- catalog:examples:start -->
**Voorbeelden**

Nog geen voorbeeld in de catalogus.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Bovenaanzicht van de draadbeweging vanaf een startgat rond een matrijsprofiel.](../../../operation-paths.svg#WireContour)

**Voor:** het snijden van één profiel door het werkstuk met een verticale of schuin staande draad. Een **matrijs** behoudt de opening (de draad loopt binnen het profiel en de prop valt eruit); een **stempel** behoudt het stuk (de draad loopt erbuiten). De snede begint bij een startgat, loopt recht naar de baan, gaat eenmaal linksom rond het profiel en loopt terug naar buiten langs de weg waarlangs hij kwam.

**Selectie:** het ene gesloten profiel dat moet worden gesneden, op het tabblad Geometry. Zonder selectie wordt het doorlopende silhouet van het model gesneden, dat dan uit één enkele omtrek moet bestaan. Een open afsnijding gebruikt één open traject dat aan beide uiteinden de rand van het materiaal bereikt, en de zijde **Left** of **Right**. **Run-out clearance** geeft aan hoe ver het inrijgpunt en de uitloop buiten het materiaal liggen.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Zijde | Die - de draad loopt binnen het profiel; of Punch - de draad loopt buiten het profiel |
| Geometrie | Startgat opgegeven | uit |
| Geometrie | Startgat X / Startgat Y | 0 / 0 bij de eerste keer aanvinken |
| Geometrie | Scherpe binnenhoeken op de draadradius | standaard uit |
| Geometrie | Coniciteitshoek | 0 graden (verticaal) |
| Geometrie | 4-assig (bovenste en onderste profiel) | uit |
| Hoogtes | Bovenkant van het werkstuk | bovenkant van het model |
| Hoogtes | Onderkant van het werkstuk | onderkant van het model |
| Gangen | Conditie | (niets gekozen) |

Er is geen tabblad Lead in / Lead out en geen tabblad Feeds: de beweging om de contour te benaderen is de rechte lijn vanaf het startgat, en de generator van de besturing stelt de snijsnelheid in op basis van de conditie.

**Snijvoeg.** De baan is het hart van de draad: die ligt op een afstand van draadradius + vonkspleet van het profiel, aan de zijde die u opgeeft. De zijde wordt nooit uit de geometrie geraden. De opmerkingen bij de gegenereerde baan vermelden de zijde, de offset en de twee termen ervan, de breedte van de snijvoeg (tweemaal de offset) en het startgat.

**Correctie.** Wire Contour heeft een correctiemodus: computer, besturing of slijtage. Bij correctie door de computer schrijft de postprocessor de baan van het draadhart. Bij correctie door de besturing schrijft een postprocessor die dit ondersteunt (de Sodick LN2W-postprocessor) de contour van het stuk en laat hij de besturing de draadoffset toepassen onder G41 / G42. De draadregels beoordelen in elke modus nog steeds de baan van het draadhart. Een postprocessor die de offset voor de besturing niet kan schrijven, weigert deze en noemt hem bij naam.

**Bereik van de geleiders.** Een stuk waarvan de oorsprong aan de onderkant van het stuk ligt, kan worden gepost wanneer de onderste geleider op Z0 staat. De controle van het geleiderbereik ziet afrondingsverschillen van kommagetallen niet als een opening, en de meldingen ervan tonen nooit "-0.000".

**Startgat.** Typ de X en Y ervan; het wordt niet in de viewport geselecteerd. Bij een matrijs is het een gat in de prop, binnen het profiel; bij een stempel is het een gat of de rand van het materiaal daarbuiten. In beide gevallen moet het verder van het profiel liggen dan de offset van de snijvoeg.

**Hoogtes.** Eén gang door het werkstuk. Het profiel wordt aan de bovenkant uitgelezen en de baan wordt op het ondervlak geprogrammeerd; de onderkant moet lager liggen dan de bovenkant.

**Conditie.** De lijst Condition biedt de condities aan die de gekoppelde machine opgeeft. Een conditie die de machine niet meer opgeeft, blijft weergegeven als "... (not stated by the machine)" totdat u een andere kiest.

**Gangen en loskomen.** **Add skim** voegt een gang toe na de snede van de grove verwerking. Kies voor elke nasnede de conditie, de omkeervlag en de volgorde in de lijst. Gebruik de knoppen voor verplaatsen en verwijderen om die volgorde te wijzigen. Nasneden kunnen niet worden gecombineerd met coniciteit, 4-assig, bruggetjes of uitbranden. **Freed piece captured** geeft aan dat een opvanger, magneet of vasthoudvoorziening van de machine het losgekomen deel opvangt. Als alternatief vereist **Hold with tabs** een expliciet aantal, een breedte, posities op het profiel en **Tab cut-off condition**. **Burn out the pocket (no core)** verwijdert het binnendeel met offsetringen; **Wall clearance** moet ten minste gelijk zijn aan de offset van de snijvoeg. Een onvolledig plan voor het loskomen wordt geweigerd.

**Closing overlap** (gesloten profielen) laat de snede vóór het contour verlaten over de opgegeven lengte voorbij de naad doorlopen, zodat er aan het begin geen aanzetmarkering achterblijft. Een nasnede krijgt dezelfde overlap. De overlap wordt geweigerd bij bruggen, op een open traject en bij een negatieve lengte. Bij een open traject snijdt de zijde **Centre** een gleuf langs de lijn van het traject: de snijvoeg neemt aan beide zijden materiaal weg en geen van beide zijden wordt behouden. Nasneden werken ook op open trajecten. Elke nasnede komt opnieuw vanuit de lucht, buiten het materiaal, binnen aan het beginpunt van het traject. Een omgekeerde nasnede op een open traject wordt geweigerd, en de melding noemt die nasnede bij naam.

**Coniciteit.** Een positieve **Taper angle** verbreedt het profiel vanaf het bovenvlak naar beneden; een negatieve maakt het smaller. De machine moet een maximale coniciteit opgeven. Het instellen van een coniciteit die niet nul is, wordt bij Apply geweigerd als `edm.max_taper_deg` ontbreekt, als de hoek die waarde overschrijdt, of als een U/V-machine geen geleidingsvlakken heeft. U/V-machines gebruiken de geometrie van hun geleidingen. Besturingen met een hoekwoord hebben daarentegen in `edm.taper_angle` een expliciete richting voor een positieve hoek en een hoekregel nodig, plus de codes voor coniciteit. CamCraft modelleert de hoekregels `mitre` en `cone`. Bij de kegelregel wordt een beweging voor het contour benaderen die op een hoek stuit, geweigerd; verplaats het startgat. Een besturing met een hoekwoord kan geen verschillende boven- en onderprofielen snijden.

**4-assige profielen.** Kies één bovenprofiel op het bovenvlak en één onderprofiel op het ondervlak. Kies koppeling op booglengte of **By sync points** en stel **Twist tolerance** in. Synchronisatieparen kunt u intypen of verzamelen met **Pick sync points in the viewport**: klik op een hoekpunt van het bovenprofiel en daarna op een hoekpunt van het onderprofiel. **Apply** slaat de paren op. Bij een waaier kan het ene eindpunt stil blijven staan terwijl het andere een segment doorloopt. Een gekruiste volgorde van paren, identieke beschrijvende lijnen en een dubbelzinnige volledige omwenteling bij één eindpunt worden geweigerd. Losse open trajecten worden niet tot een profiel samengevoegd; selecteer een vlak of één gesloten keten van randen.

Waar de twee profielen ten opzichte van elkaar verdraaien, kan een rechte draad niet in de oppervlakte ertussen liggen: de draad blijft er tot maximaal de verdraaiingstolerantie van af. **Stand off** bepaalt waar. **Only where the surface twists** (de standaardinstelling) snijdt elk recht stuk op maat en houdt de draad alleen bij de verdraaiing op afstand. **The same all round** houdt de draad bij elk stuk even ver af als het ongunstigste stuk vereist. Een verdraaiing die meer dan de tolerantie vereist, wordt geweigerd op de plaats waar ze zich bevindt.

**Verify tolerance.** De controle vóór het postprocessen leest de facetten van het model. De facetten van een geloft model steken tot maximaal de koordetolerantie waarmee het model is gefacetteerd voorbij de werkelijke oppervlakte uit, zodat een correcte 4-assige snede kan worden gelezen als een insnijding in het model van enkele microns. Geef die tolerantie op als **Verify tolerance** van de snede: de controle laat de snijvoeg dan precies zo ver in de facetten toe en niet verder, en het rapport vermeldt de diepste waarde die is doorgelaten. 0 (de standaardwaarde) controleert de facetten zoals ze zijn. Een insnijding in het model wordt altijd geweigerd met vermelding van de diepste waarde op welke hoogte dan ook, zodat u kunt zien of de tolerantie van het model die verklaart. De waarde moet kleiner zijn dan de offset van de snijvoeg en mag ten hoogste 0.25 mm zijn.

Een snede met een **Taper angle** wordt beoordeeld volgens de eigen koordegarantie van de importfunctie, 0.005 mm. Een model dat met verminderde nauwkeurigheid is geïmporteerd, verruimt die tolerantie nooit: een grof model maakt de controle strenger, niet soepeler. Een model waarvan CamCraft de nauwkeurigheid niet kent (een project dat is opgeslagen voordat CamCraft de nauwkeurigheid van het raster vastlegde) wordt geweigerd met een melding die het model noemt; importeer het opnieuw om de controle een bekende nauwkeurigheid te geven.

**Binnenhoeken.** Op **Geometry** staat **Sharp inside corners at the wire radius** standaard uit: een hoek, gleuf of hals die de snijvoeg niet kan bereiken, wordt geweigerd. Zet deze optie alleen aan als de eigen afrondingsstraal van de draad aanvaardbaar is. De baan houdt bij een scherpe binnenhoek de draadradius + vonkspleet aan, en de opmerkingen bij de baan vermelden het grootste niet-gesneden restmateriaal en de plaats ervan. Zo laat een draad van 0.25 mm met een vonkspleet van 0.02 mm een afrondingsstraal van 0.145 mm achter. Deze versoepeling laat scherpe hoeken van 60 graden of meer toe; ze laat niet willekeurige smalle gleuven of scherpe hoeken kleiner dan dat toe. Een weigering met de tekst "even with sharp inside corners stated" (zelfs met opgegeven scherpe binnenhoeken) betekent dat het restmateriaal groter is dan die draadradius + vonkspleet. Maak de hoek open tot ten minste 60 graden, rond hem af in het model of kies een conditie met een dunnere draad.

De opmerking noemt ook de smalle inkepingen: een ondiepe inkeping of gleuf die smaller is dan tweemaal de draadradius + vonkspleet blijft ongesneden, en de opmerking vermeldt dat met die breedte. Bij nasneden geeft de opmerking weer wat de laatste gang achterlaat, omdat geen enkele gang dichter bij het profiel komt dan de laatste; ze eindigt met "(after the last pass, skim N)" (na de laatste gang, nasnede N) en vervangt de opmerking van de gang voor de grove verwerking.

<a id="agie-wire-edm-agievision"></a>

## Agie draadvonken (AgieVision)

Koppel de **AGIECUT Classic 2S (template)** en configureer deze voor de geïnstalleerde machine. Voeg in de **EDM**-instellingen van de machine de conditie voor de grove verwerking `AGIE_QN2` toe voor koudwerkstaal (materiaal 0001) en Berco Cut-draad van 0.25 mm. Stel de spleet voor het voorbeeld in op 0.005 mm. Gebruik rechthoekig ruwmateriaal binnen het XY-bereik van 350 × 250 mm, met de eerste, niet-geroteerde werkstukoorsprong op de bovenkant van het ruwmateriaal. De spleet voor het voorbeeld plaatst de draad in CamCraft. De besturing gebruikt haar eigen technologie om de offset op de nominale contour toe te passen.

Genereer een verticale **Wire Contour** en selecteer **Agie draadvonken (AgieVision)** in **Post**. Kies **One program** en een nieuwe jobmap. Stel **Separation cut length (mm)** in op 1.0 voor gesloten snedes en op 0 voor een open afkortsnede. De job wordt geopend met nul erosiestappen. Houd de bijbehorende ISO-, SBR- en SBL-bestanden bij elkaar. Controleer de effectieve kwaliteit en wijs op de besturing de passende TECCUT-technologie toe. Controleer vóór het snijden het werkelijke referentiepunt (nulpunt), de slag en de offsets in FORMALCHECK en GRAFICHECK. Controleer bij gesloten snedes de scheiding en de ondersteuning van elk vrijgekomen stuk.

### Dikte van het ruwmateriaal en offsets voor QN2

Voor een gemodelleerde stempel accepteert QN2 de onderstaande gemeten diktes van het ruwmateriaal. De matrijs, de rechte afkortsnede, de groep van twee stempels en de DXF-boogstempel vereisen elk ruwmateriaal van 20 mm. De afmetingen in de tabel zijn in millimeters.

| Dikte van het ruwmateriaal | Grove verwerking | Trim 1 | Trim 2 | Trim 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft gebruikt de gemeten offset voor de grove verwerking bij de geselecteerde dikte om de hoeken te controleren. De marge voor het rechte vlak omvat de draadradius en wordt bij deze diktes naar boven afgerond op 0.4 mm. Scherpe buitenhoeken kunnen meer ruimte vereisen. De postprocessor weigert diktes die buiten de tabel vallen.

### Gemodelleerde stempel met binnenhoeken

Gebruik één gesloten, verticaal vast lichaam met vlakke uiteinden op de vlakken van het ruwmateriaal. Selecteer de volledige stempel en stel **Side** in op **Punch**. Bevestig **Freed piece captured**. Plaats het volledige inrijggat van 2 mm in het afval binnen het ruwmateriaal. De loodrechte aanloop heeft ten minste 3 mm vanaf het gat nodig en ten minste 3 mm recht vlak aan weerszijden van de insteek.

Een inkeping naar binnen kan worden goedgekeurd als de offset voor de grove verwerking elke nominale hoek tot op 0.002 mm bereikt. CamCraft controleert ook of elk segment plaats biedt aan de hoekovergangen en of de draad tijdens zijn beweging vrij blijft van niet-aangrenzende vlakken. Een te nauwe inkeping of een stempel zonder vrije aanloop vanaf een buitenvlak wordt geweigerd.

### Convexe doorlopende opening

Selecteer op **Geometry** de volledige bovenrand van één convexe doorlopende opening in een verticale dikke plaat van 20 mm en stel **Side** in op **Die**. Bevestig **Freed piece captured** wanneer de opspanning het uitvalstuk vasthoudt. CamCraft controleert de geselecteerde rand aan de hand van de opening over de volle hoogte en weigert een blinde bodem, een onvolledige rand of de buitenrand van de dikke plaat.

Plaats het volledige inrijggat van 2 mm binnen de opening. De aanloop moet vanuit de binnenkant van de opening een rechte wand bereiken en vrij blijven van de andere wanden. CamCraft controleert de behouden dikke plaat en het bereik in de hoeken met de offset voor de grove verwerking van 0.245 mm. Een haakse hoek doorstaat de bereikcontrole niet. De job vermeldt de matrijszijde, zodat de besturing de offset naar binnen in de opening toepast.

### Rechte open afkortsnede

Selecteer op **Geometry** één rechte rand, evenwijdig aan X of Y, van het behouden vaste lichaam over de volle hoogte, die tot aan tegenoverliggende vlakken van ruwmateriaal van 20 mm reikt. Kies **Left** of **Right** om de snijvoeg aan de afvalzijde te leggen en vink **Start hole stated** uit. Stel **Run-out clearance** in op ten hoogste 3.6 mm.

Bevestig in **Passes** **Both pieces clamped through all passes** en **Stock centered in installed XY travel**. De postprocessor verlengt de snede aan elk uiteinde 4 mm tot in de lucht, buiten het ruwmateriaal, en plaatst afzonderlijke in- en uitgangspunten 3 mm richting de afvalzijde. Hij controleert de hoeken van het ruwmateriaal en de slag met de offset voor de grove verwerking en de draadradius. De opspanning legt de gekozen zijde en twee eindpunten in de lucht vast, met nul scheiding.

### Twee stempels in één job

Gebruik twee **Wire Contour**-bewerkingen op hetzelfde ruwmateriaal van 20 mm en in dezelfde opspanning. Selecteer voor elke bewerking een andere volledige stempel. Gebruik dezelfde draad en dezelfde QN2-conditie. Geef voor elke stempel het inrijggat op en bevestig het opvangen. Tussen de snijgebieden moet langs X of Y een duidelijke tussenruimte zijn. Elk gebied omvat de stempel, het bijbehorende gat en de aanloop, de verste hoek van de grove verwerking en de draadradius. CamCraft weigert de hele job als de gebieden langs geen van beide assen kunnen worden gescheiden.

Gebruik een jobnaam van maximaal zeven hoofdletters of cijfers, die met een letter begint. De job heeft twee ISO-objecten, één SBR en één SBL. Wijs op de besturing voor elk werk de technologie toe en controleer voor elk werk de volgorde van vrijkomen.

### DXF-stempel als cirkel of racebaanvorm

Importeer een DXF, plaats deze op de bovenkant van het materiaal en selecteer in **Geometry** één gesloten keten voor een verticale **Punch** waarvan het vrijgesneden stuk wordt opgevangen. Gebruik materiaal van 20 mm en QN2. Een cirkel heeft een straal van 6 tot 15 mm en een horizontale of verticale radiale aanloop nodig. Een racetrack heeft twee gelijke, tangent aansluitende halve cirkels en twee rechte zijden evenwijdig aan X of Y nodig, elk minstens 6 mm lang. Plaats het gat op minstens 3 mm van het profiel en ga de racetrack binnen via een rechte zijde met aan elke kant van de ingang minstens 3 mm rechte wand.

De postprocessor vereist middelpunten, stralen en eindpunten op het ISO-raster met vijf decimalen. Hij controleert of de snede van de grove verwerking vrij blijft van de rest van de tekening en binnen het materiaal blijft. Het voorbeeld gebruikt een veelhoek rond de bogen. Het AgieVision ISO-object schrijft nominale `G03`-bogen linksom met incrementele `I`- en `J`-middelpunten.

### CCB035 aanvragen voor één stempel

Voeg voor één stempel met een gesloten veelhoek op staal van 20 mm met Berco Cut-draad van 0.25 mm de conditie `AGIE_BERCO_RA035` voor de grove verwerking toe, met dezelfde voorbeeldspleet van 0.005 mm, en selecteer deze in **Passes**. De opgave vraagt **CCB035** aan met Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm en de snelheidsoptie ingeschakeld. Deze wordt geopend met nul erosiestappen. Andere diktes, matrijsopeningen, open afsnijdingen, stempelgroepen en DXF-boogstempels worden met deze conditie geweigerd.

Controleer vóór het toewijzen van de technologie of TECCUT `TYPE:VS` toont en `estbca25nsn060b035020` vooraf selecteert. Controleer de vijf offsets in deze volgorde: 0.234, 0.189, 0.154, 0.139 en 0.129 mm. CamCraft gebruikt de eerste offset voor de controles op vrije ruimte bij de grove verwerking. Stop als de technologie of de offsets afwijken. Ra 0.35 µm is een gevraagde oppervlakteafwerking.

### Vraag Cobra Cut D 0.25 mm aan voor één stempel van 40 mm

Voeg voor één stempel met een gesloten veelhoek op staal van 40 mm met Cobra Cut D-draad van 0.25 mm de conditie voor de grove verwerking `AGIE_COBRA_RA030` (kwaliteit **CCD030**, Ra 0.30 µm, 4 gangen) of `AGIE_COBRA_RA070` (kwaliteit **CCD070**, Ra 0.70 µm, 3 gangen) toe, met dezelfde voorbeeldspleet van 0.005 mm. Zowel het stuk als het werk stellen de Cobra-draad in. Controleer de offsets in deze volgorde: 0.250, 0.170, 0.145 en 0.135 mm voor CCD030; 0.245, 0.165 en 0.140 mm voor CCD070. Andere diktes, matrijsopeningen, open afsnijdingen, stempelgroepen en DXF-boogstempels worden met deze condities geweigerd.

### Nominale inspectie voor Classic Cut 2S

Gebruik **Setup → Post → Agie nominal inspection** om een inspectie-opspanning te maken uit één gesloten DXF-opening. Gebruik een referentiemateriaal van 10 mm met het werkstuknulpunt in Z aan de bovenkant en een draadgereedschap van 0.25 mm. Geef het middelpunt op van een inrijggat van 3 mm dat volledig binnen de opening past. Selecteer de opgeslagen bewerking en gebruik **Export Agie inspection setup**.

De AgieVision-export bevat de nominale geometrie en nul werkstappen. Gebruik deze om de geometrie op de besturing te inspecteren. Zie de [procedure voor de inspectie-export](@/guide/automate/mcp.md#agie-nominal-inspection) voor de CLI- en MCP-opdrachten en de controlemeldingen van de besturing.

## Weigeringen van Wire Contour

Bij **Apply** of bij het aanmaken, over de conditie:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (een Wire Contour heeft een machine voor draadvonken nodig op zijn opspanning; de EDM-condities van de machine vermelden de draaddiameter en de vonkspleet);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (een Wire Contour noemt geen EDM-conditie) - kies er een op het tabblad Passes; "it states none - add edm.conditions to the machine file" betekent dat het machinebestand er geen vermeldt;
- "machine ... states no EDM condition \"...\" (it states ...)" - de id staat niet in het machinebestand;
- "machine ...: EDM condition \"...\" states no gap" (of "no wire_diameter") - voeg het ontbrekende getal aan die conditie toe.

Bij **Generate**, over de geometrie en het startgat (elke melding begint met "wire contour:"):

- "no profile to cut" (geen profiel om te snijden);
- Een open profiel met de zijde Die of Punch: gebruik Left of Right voor een ondersteunde open snede. Meerdere gesloten profielen hebben afzonderlijke bewerkingen en startpunten nodig.
- "the profile crosses itself - a wire path cannot cross its own kerf" (het profiel kruist zichzelf; een draadbaan kan haar eigen snijvoeg niet kruisen);
- Een profiel zonder oppervlakte, of een hals, gleuf of binnenhoek die krapper is dan de snijvoeg toelaat: corrigeer het profiel of gebruik een conditie met een dunnere draad.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (er is geen startgat opgegeven; een gesloten profiel wordt vanuit een inrijgpunt gesneden en de draad kan niet door massief materiaal worden ingeregen) - vink **Start hole stated** aan en geef X en Y op;
- Een startgat op de baan of binnen de offset van de snijvoeg: verplaats het gat verder van het profiel. Bij een matrijs wordt de draad binnen het uitvalstuk ingeregen; bij een stempel wordt hij buiten het behouden stuk ingeregen.
- "the workpiece's bottom (...) does not stand below its top (...)" (de onderkant van het werkstuk ligt niet onder de bovenkant).

U kunt op een melding die een plaats noemt klikken om die plaats in beeld te brengen. Zie voor andere meldingen [Problemen oplossen](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Zinkvonken

Een zinkvonkmachine (die-sink EDM) brandt een indruk door een gevormde elektrode in Z omlaag in het werk te bewegen; het vlak van de elektrode wordt in het stuk gekopieerd, een vonkspleet groter. CamCraft levert twee soorten zinkvonkbewerkingen: **Sinker Burn**, insteken tot op diepte (met een optionele orbit op de bodem), en **Sinker Side Burn**, hetzelfde insteken gevolgd door één zijwaartse beweging die één wand naar buiten duwt.

**Een zinkvonkmachine.** Beide soorten hebben een opspanning nodig waarvan het machinebestand het type `sinker_edm` opgeeft, en dat bestand moet een Z-as vermelden ("Z axis: required for a sinker EDM machine"). Er wordt geen machinebestand voor zinkvonken meegeleverd. De lintgroep **Sinker EDM** wordt alleen getoond wanneer zo'n machine is gemonteerd. Op elke andere machine wordt de bewerking geweigerd ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), en een zinkvonkmachine accepteert geen frezen, draaien, plasma- of draadwerk.

**De elektrode is een gereedschap uit de bibliotheek.** Anders dan de draad is de elektrode een gereedschap van het type **Sinker electrode** in de gereedschapsbibliotheek. Het vlak ervan kan een rechthoekig blok met scherpe hoeken zijn, of een gesloten omtrek die langs Z is geëxtrudeerd. De MCP-opdracht `electrode_from_faces` leidt een elektrode af uit vlakken van een indruk, waaronder afgeronde kamers, L-vormen en gedraaide rechthoeken. Gebruik `list_features` om de horizontale bodem en elke vlakke verticale wand te identificeren. Geef die selecties op, een `undersize` of een `condition`-id van de machine (niet beide), de `stub` van de houder en de `pickup`-afstand. Een optionele `orbit`-straal verkleint ook de omtrek van de elektrode. De brandcontrole past de vonkspleet van de conditie toe op het afgeleide vlak. Op de gereedschapspagina:

| Gereedschapsveld | Betekenis |
|---|---|
| X-maat van de elektrode | de maat van het brandende vlak langs X |
| Y-maat van de elektrode | de maat van het brandende vlak langs Y |
| Spaangroeflengte | de lengte van de elektrode onder de houder: de grootste diepte die hij kan branden zonder dat de houder in het materiaal verdwijnt |
| Schachtlengte | de pickup-afstand, van het bovenvlak van de elektrode omhoog tot aan de pickup van waaruit de besturing de elektrode meet |

Bij een elektrode uit een lichaam zijn X en Y de buitenmaten van de omtrek. Het project en de gereedschapsbibliotheek bewaren die omtrek; een maat wijzigen zonder bijpassende omtrek wordt geweigerd. Het gereedschapsvoorbeeld blijft rechthoekig en toont dus niet de werkelijke doorsnede van het lichaam.

Een elektrode laat geen spil draaien, dus het toerental (rpm) is 0 en ze heeft geen afrondingsstraal. Het gereedschap wordt geweigerd wanneer het iets anders opgeeft:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (een zinkvonkelektrode laat geen spil draaien; het toerental moet nul zijn);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (een zinkvonkelektrode geeft haar Y-maat op in de breedte; de diameter is de X-maat);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (het vlak van een zinkvonkelektrode heeft scherpe hoeken; een afrondingsstraal wordt niet gemodelleerd).

Een zinkvonkbewerking monteert alleen een zinkvonkelektrode, en geen ander type bewerking monteert er een: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (geen zinkvonkelektrode in de gereedschappen; een Sinker Burn-bewerking snijdt ermee; voeg er een toe aan de gereedschapsbibliotheek), of "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (een Sinker Burn-bewerking snijdt met een zinkvonkelektrode).

**Condities.** Het machinebestand vermeldt zijn condities onder `edm.conditions`, net als bij draadvonken. Een zinkvonkconditie geeft een `gap` op (de vonkspleet per zijde, groter dan 0 en hoogstens 0.5 mm) en kan een `undersize` opgeven (de gewenste ondermaat van de elektrode per zijde, hoogstens 1 mm en niet kleiner dan de vonkspleet); ze geeft nooit een `wire_diameter` op ("wire_diameter is a wire field; this is a sinker EDM machine"). Het branden leest alleen de vonkspleet: de punt van de elektrode stopt op die afstand boven de brandbodem.

**Orbits.** Een Sinker Burn kan op de bodem een orbit uitvoeren. Het machinebestand vermeldt onder `edm.orbits` welke patronen de besturing ervan biedt (elk met een `kind` - `circular`, `vector` of `planetary` - en het eigen `word` van de besturing ervoor), en onder `edm.max_orbit_radius` de grootste orbitstraal die het toestaat. Geen van beide wordt aangenomen: een machine die geen orbits vermeldt, accepteert er geen, en een machine die geen maximum opgeeft, accepteert er ook geen.

**Postprocessing.** De postprocessor "Sinker EDM (ISO)" is bedoeld voor een zinkvonkmachine, en hij is de enige: elke andere postprocessor stopt met "... does not serve ..., a sinker EDM machine". Hij schrijft de bewegingswoorden zelf en haalt elke EDM-code uit `edm.codes` in het machinebestand: het eenheidswoord (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, optioneel `{f}`) en `end`. Bij een code die de machine niet vermeldt, stopt de postprocessor met een melding die de code bij naam noemt. Hij schrijft een rechte Sinker Burn en, voor een Sinker Side Burn, zijdelingse aanzetbewegingen evenwijdig aan een as. Een zijdelingse aanzetbeweging moet een constante Z en een positieve aanzet behouden. De machine moet `edm.codes.side` bevatten met `{x}`, `{y}`, `{z}` en `{f}`. Een zijdelingse beweging kleiner dan de programmaresolutie wordt geweigerd. Een conditie die niet in `edm.conditions` van de machine staat en een orbit worden geweigerd met een melding die ze bij naam noemt. Niet beproefd op een echte EDM-besturing.

**Verificatie.** Het programmaoordeel laat bij elke beweging het vlak van de elektrode, vergroot met de vonkspleet, in het uitgangsmateriaal snijden. Een elektrode in de vorm van een body gebruikt zijn werkelijke omtrek; een rechthoekige elektrode gebruikt zijn omhullende blok. De materiaalweergave tekent nog geen zinkvonkelektrode en meldt dat: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (de materiaalweergave kan de zinkvonkelektrode nog niet weergeven; het programmaoordeel beoordeelt de vonkbewerking).

## Sinker Burn

<!-- catalog:examples:start -->
**Voorbeelden**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Zijaanzicht van een elektrode die in een indruk insteekt en zich terugtrekt.](../../../operation-paths.svg#SinkerBurn)

**Waarvoor:** het vonken van een indruk in de vorm van het vlak van de elektrode, recht omlaag in Z. De elektrode gaat in ijlgang naar het benaderingsvlak boven het vonkpunt, beweegt met aanzet omlaag tot de vonkdiepte (met de punt een vonkspleet boven de vonkbodem), orbiteert daar eventueel om de indruk zijdelings te verruimen, en gaat in ijlgang weer omhoog. Kies deze bewerking voor een blinde indruk, een rib of een detail dat een frees bij het frezen niet kan bereiken; één bewerking is één keer insteken op één punt.

**Selecties:** het vonkpunt wordt ingetypt als X en Y; het is het middelpunt van het vlak van de elektrode. Een orbit heeft ook de optionele rijen **Orbit start stated** en **Orbit exit stated** met ingetypte X- en Y-coördinaten. Een Sinker Side Burn heeft de rijen **Side move start stated** en **Side move exit stated**. Dit zijn ingetypte punten, geen selecties in de viewport. Recht insteken zonder orbit gebruikt geen start- of uitgangspunten.

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Vonken op X / Vonken op Y | 0 / 0 |
| Geometrie | EDM-conditie | (leeg) - typ de conditie-id van de machine |
| Hoogtes | Benaderingsvlak | het vlak op veiligheidsafstand dat in het concept is ingesteld |
| Hoogtes | Bovenkant werkstuk | bovenkant van het model |
| Hoogtes | Referentie-oppervlakte van de indrukbodem | onderkant van het model |
| Gangen | Diepte vanaf | Bovenkant werkstuk (diepte omlaag); of Indrukbodem (stand-off omhoog); of Elektrodepunt (omlaag vanaf de benadering) |
| Gangen | Diepte | 5 mm |
| Gangen | Roteren | Geen (gewoon insteken); of Circulair, Vector, Planetair |
| Gangen | Orbitradius | 0.1 mm wanneer voor het eerst een patroon wordt gekozen |
| Gangen | Vectoren (alleen Vector) | 4, van 1 tot 72 |
| Gangen | Omwentelingen (alleen Planetair) | 1, van 1 tot 20 |
| Voedingen | Servo-aanzet | 50 mm/min |

Er is geen tabblad Lead in / Lead out (contour benaderen / contour verlaten): de elektrode komt recht van boven binnen.

**Diepte.** De diepte wordt gemeten vanaf de referentie die u kiest: omlaag vanaf de bovenkant van het werkstuk, omhoog vanaf de referentie-oppervlakte van de indrukbodem (met een stand-off die erboven blijft staan; 0 vonkt precies tot aan die oppervlakte), of omlaag vanaf het benaderingsvlak. Wat u ook kiest, de vonkbodem mag niet voorbij de referentie-oppervlakte van de indrukbodem of het laagste punt van het model komen, en moet onder de bovenkant van het werkstuk liggen.

**Orbit.** Een circulaire orbit doorloopt op de vonkbodem één keer een cirkel met de orbitradius; een vectororbit gaat heen en terug in het opgegeven aantal gelijkmatig verdeelde richtingen; een planetaire orbit loopt in een spiraal naar buiten over het opgegeven aantal omwentelingen en doorloopt daarna de cirkel. Elke orbit keert terug naar het middelpunt vóór het terugtrekken. Het patroon moet er een zijn dat de machine vermeldt, en de radius moet binnen het maximum van de machine liggen.

De opmerkingen bij de gegenereerde baan geven de diepte en de referentie, de vonkbodem en de Z van de punt, de vonkspleet en de referentie-oppervlakte van de indrukbodem, en het patroon, de radius en het aantal bewegingen van de orbit.

**Maatvoering voor grove verwerking en eindbewerking.** **Electrode pass** selecteert Enkele elektrode, Grove verwerking (ondermaats) of Eindbewerking (op maat). Bij Grove verwerking en Eindbewerking geeft u ook **Finished cavity X/Y** op. De ondermaat van de conditie bepaalt de maat van de elektrode. De maatcontrole telt tweemaal de som van de vonkspleet en de XY-orbitradius mee. Een grove verwerking moet binnen de afgewerkte indruk blijven; een eindbewerking moet de maat ervan bereiken. De afstand van de elektrodepunt tot de bodem is de ondermaat min de orbitradius. Een vectororbit voor eindbewerking heeft een aantal richtingen nodig dat deelbaar is door vier om alle vier wanden te bereiken. Een orbit die te ver vonkt of bij een eindbewerking de maat niet haalt, wordt geweigerd.

**Lagen en slijtage.** **Layer step** kan het insteken in lagen verdelen. **Measured wear** en **Measured over** geven de verloren lengte over de gevonkte diepte op. Beide waarden zijn samen vereist. De gemeten slijtage heeft voorrang op de slijtagewaarde van de conditie; als ze allebei ontbreken, wordt de vonkbewerking zonder correctie uitgevoerd. De opmerkingen bij de baan vermelden de slijtagewaarde, de laagstap, de diepste aangestuurde punt en de resterende elektrodelengte. De correctie moet nog steeds voldoen aan de controles op de bodem en de elektrodelengte.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Voorbeelden**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Zijaanzicht van een elektrode die insteekt, naar één wand beweegt en terugkeert.](../../../operation-paths.svg#SinkerSideBurn)

**Waarvoor:** het na het insteken over een kleine afstand naar buiten verplaatsen van één wand van een gevonkte indruk. De elektrode steekt in zoals bij een Sinker Burn, beweegt daarna met aanzet zijdelings langs één as over de afstand die u opgeeft, keert terug naar het middelpunt en gaat in ijlgang omhoog. Kies deze bewerking voor de eindbewerking of het op maat brengen van één zijde van een indruk met een elektrode die ondermaats is gemaakt; voor een gelijkmatige vergroting aan alle zijden laat u in plaats daarvan een Sinker Burn orbiteren.

De tabbladen Geometry, Heights en Feeds (aanzetten), en **Depth from** en **Depth** op Passes, zijn die van de Sinker Burn, met dezelfde standaardwaarden. In plaats van de orbit heeft Passes:

| Tabblad | Instelling | Standaard |
|---|---|---|
| Gangen | Te vonken wand | +X-wand; of -X-wand, +Y-wand, -Y-wand |
| Gangen | Wand verplaatst met | 0.1 mm |
| Gangen | Ondermaat van de elektrode | 0.2 mm (per zijde) |

**Toegave.** De elektrode is aan elke zijde met zijn ondermaat kleiner dan de afgewerkte indruk; de vonkspleet gebruikt daar al een deel van. Daarom mag de wand hoogstens verplaatsen over de ondermaat min de vonkspleet van de conditie. Een grotere beweging zou in het stuk vonken en wordt geweigerd met een melding die de beweging bij naam noemt; ze wordt nooit voor u ingekort. De vooraf ingevulde getallen zijn een voorlopige opzet om aan te passen, geen waarden voor uw machine.

De opmerkingen bij de gegenereerde baan geven de beweging en de bijbehorende wand, de vonk-Z en de Z van de punt, de ondermaat, de vonkspleet en de resterende toegave.

Side Burn biedt ook **Layer step**, **Measured wear** en **Measured over**. Alleen de gemeten axiale slijtage wordt toegepast; de slijtagewaarde van de conditie alleen corrigeert een zijdelingse vonkbewerking niet. De zijdelingse beweging en de terugkeer worden uitgevoerd op de laatste gecorrigeerde punt. Zijdelingse slijtage maakt de zijdelingse beweging niet langer.

## Weigeringen bij zinkvonken

Bij **Apply** of bij het aanmaken, de getallen van een zijdelingse vonkbewerking (elke melding begint met "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (een zijdelingse waarde van ... verplaatst geen wand - geef een positieve, eindige waarde op);
- "an electrode undersize of ... per side is not a finite, non-negative number" (een elektrode-ondermaat van ... per zijde is geen eindig, niet-negatief getal);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (een zijdelingse beweging van ... richting ... vonkt in het stuk - ze is groter dan de ondermaat van de elektrode ... per zijde);
- zodra een conditie is genoemd, ook de weigeringen over de conditie en de toegave die hieronder onder Generate staan.

Bij **Generate**, over de machine en de conditie (de meldingen van de zijdelingse vonkbewerking zeggen "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (een Sinker Burn vonkt op een zinkvonkmachine; de machine van de opspanning is een ...);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (de Sinker Burn noemt geen EDM-conditie - noem een van de condities van de machine; de vonkspleet daarvan bepaalt de positie van de elektrode) - typ er een op het tabblad Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (de machine heeft geen EDM-sectie, dus geen conditie) - voeg een sectie `edm` met `conditions` toe aan het machinebestand;
- "machine ... states no EDM condition \"...\"" (de machine vermeldt deze EDM-conditie niet) - de id staat niet in het machinebestand;
- "machine ...: EDM condition \"...\" states no gap" (de EDM-conditie vermeldt geen vonkspleet) - voeg de vonkspleet toe aan die conditie.

Over de orbit (alleen Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (de machine vermeldt deze orbit niet onder edm.orbits - vonk zonder orbit, of kies een patroon dat de machine aanbiedt);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (de machine vermeldt geen maximale orbitradius - een orbit kan daar niet aan worden getoetst);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (de orbitradius is groter dan de maximale orbitradius van de machine);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (een orbit met deze radius geeft geen beweging - geef een positieve radius op).

Over de diepte en de elektrode (elke melding begint met "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (een diepte van ... vanaf ... vonkt niets - geef een positieve diepte op);
- "the servo feed ... must be positive" (de servo-aanzet moet positief zijn);
- "the cavity floor datum (...) stands above the work top (...)" (de referentie-oppervlakte van de indrukbodem ligt boven de bovenkant van het werkstuk);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (de diepte komt voorbij de referentie-oppervlakte van de indrukbodem) - vonk minder diep, of verlaag de referentie als de indruk werkelijk dieper gaat;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (de diepte komt voorbij de bodem van het model);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (de vonkbodem komt niet in het werkstuk);
- "the approach plane Z ... must stand above the work top Z ..." (het benaderingsvlak moet boven de bovenkant van het werkstuk liggen) - verhoog het benaderingsvlak op het tabblad Heights;
- Een vonkspleet die even groot is als de vonkdiepte: vonk dieper of kies een kleinere spleet, zodat de elektrode in het werkstuk komt.
- Een vonkbewerking die dieper is dan de lengte van de elektrode: gebruik een langere elektrode of vonk minder diep, zodat de houder boven het werkstuk blijft.

Over de toegave van de zijdelingse vonkbewerking (elke melding begint met "sinker side burn:"):

- Een spleet die groter is dan de ondermaat van de elektrode: kies een conditie waarvan de spleet bij de ondermaat past.
- Een verplaatsing die groter is dan de ondermaat min de spleet: verplaats de wand minder of gebruik een elektrode met meer ondermaat.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (een Sinker Side Burn beweegt langs één as en gebruikt geen orbit; gebruik voor een orbit een Sinker Burn).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
