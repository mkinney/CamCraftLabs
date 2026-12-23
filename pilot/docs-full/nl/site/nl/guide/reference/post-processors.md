+++
title = "API voor postprocessors"
description = "Het .cps-manifest, de hooks, records, hulpfuncties en de werkwijze voor het debuggen."
weight = 8
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Een CamCraft-post is een gewoon JavaScript-bestand met de extensie `.cps`. De engine evalueert het één keer en roept daarna voor elk invoerrecord de hooks ervan aan. Er zijn geen imports, aanroepen van het bestandssysteem of verbindingen met een besturing. Gebruik dit naslagwerk om een post te inspecteren die via **Load post (.cps)** is geladen.

Deze pagina beschrijft het eigen formaat van CamCraft. De bronnen ervan zijn `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` en `crates/post/src/post/`. De code bepaalt het huidige gedrag.

## Manifest

Stel de waarden van het manifest in op het hoogste niveau, vóór de hooks. Booleaanse capaciteitsvlaggen moeten `true` zijn. Stel zo'n vlag pas in nadat de post dat gedrag implementeert en test. Een declaratie implementeert geen ondersteuning door de besturing.

| Eigenschap | Waarde en doel |
|---|---|
| `description` | Voor mensen leesbare naam van de post, ook gebruikt in weigeringen. |
| `vendor` | Tekst over de auteur of leverancier. Nieuwe posts van het project gebruiken `"Camcraft"`. |
| `legal` | Juridische tekst of tekst over de herkomst. |
| `certificationLevel` | Beschrijvende metadata over compatibiliteit; die certificeert de veiligheid van de machine niet. |
| `minimumRevision` | Beschrijvende metadata over de revisie; die selecteert niet de semantiek van de engine. |
| `extension` | Achtervoegsel van de uitvoer, zoals `"nc"`, voor bestandsnamen die de app genereert. De zelfstandige CLI gebruikt het expliciet opgegeven uitvoerpad. |
| `setCodePage` | Toewijzing van compatibiliteitsmetadata die bestaande posts gebruiken; die configureert geen encoder voor de uitvoer. |
| `capabilities` | Numeriek masker: 1 voor frezen, 2 voor draaien. De app gebruikt het om te beoordelen welke spil de post aandrijft. |
| `serves` | Tekenreeks of array met het soort machine: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Ingebouwde posts hebben ook een identiteit in het register. |
| `programUnits` | Ondersteunde programma-eenheden, normaal `"mm inch"` of `"mm"`. Een verzoek om inches vereist `inch`. |
| `endUnits` | Woorden voor eenheden, zoals `"G20 G21"` of `"G700 G710"`; `"note"` ondersteunt in plaats daarvan een opmerking. Vereist voor de optie EndUnits. |
| `coolantModes` | Leest `Coolant` en schrijft de geselecteerde koelvloeistofcode van de machine. Zonder deze eigenschap worden verzoeken om iets anders dan overvloedige koeling (flood) geweigerd. |
| `afterModes` | Implementeert `AfterOperation`, inclusief gevraagde stops of verplaatsingen naar de thuispositie en stops bij een wisseling van opspanning. |
| `liveTooling` | Implementeert radiaal werk met aangedreven gereedschap, met C-hoeken van de spil. |
| `partInSpindle` | Schrijft op een freesmachine een sectie voor een werkstuk in de spil: de `G43 H` van het ruwe materiaal, de nulpuntverschuiving van het tafelstation en `M3` of `M4`, geen gereedschapswissel, en X als radius. |
| `axisInversion` | Implementeert de gespiegelde X/Y-stroom van de engine, inclusief de wijzigingen in bogen en correctie. Ook vereist voor het omklappen van een coördinatenstelsel (WCS). |
| `probeAxisInversion` | Implementeert geverifieerd tasten op gespiegelde machineassen. |
| `threadHands` | Leest `SpindleDirection` en schrijft de draairichting van de spil die nodig is voor de gangrichting van de schroefdraad. |
| `workOffsetIndex` | Ontvangt `WorkOffset` als een nummer dat bij 1 begint. Zonder deze vlag komen de nulpuntverschuivingen 1–6 binnen als `G54`–`G59`. |
| `workOffsetMax` | Hoogste ondersteunde nummer van een nulpuntverschuiving; standaard 6. Een geldige declaratie is een geheel getal van 1 tot en met 1000. |
| `failOnWarning` | `true` weigert het volledige programma als de engine of het script een waarschuwing meldt. |
| `continuousThreading` | Implementeert dips voor spaanbreken als één gesynchroniseerde keten. De handleiding van de besturing moet synchronisatie over opeenvolgende NC-regels ondersteunen. |
| `taperThreading` | Leest `TaperThread` en de `Taper` van de schroefdraad (diameterverandering per lengte langs de schroefdraad) en schrijft een kegelschroefdraad met de kegelwoorden van de besturing (`G32 X Z F`-gangen, of het `R`-woord van `G76`, op de Fanuc-draaibankpost). Zonder deze vlag wordt een kegelschroefdraad geweigerd en nooit als rechte schroefdraad gepost. |
| `rotariesBeforeTraverse` | `true` geeft aan dat het script de rotatieassen op de veilige Z naar de stand van elke sectie draait, en dit doet vóór de eerste X/Y-verplaatsing. De controle van de eerste verplaatsing leest het werkstuk dan in de eigen stand van de bewerking. Zonder deze declaratie leest de controle elke stand die het vorige programma kan achterlaten. Een eigen script van een gebruiker dat dit declareert, krijgt een opmerking bij de baan. |
| `uprightReturn` | `true` geeft aan dat het script aan het begin van elke sectie die op een gekantelde sectie volgt, het gereedschap naar een veilige hoogte terugtrekt en de rotatieassen naar nul draait, vóór de eerste X/Y-verplaatsing van die sectie. Zonder deze declaratie weigert de engine, met vermelding van de naam, een sectie die zonder opgegeven hoek begint na een sectie die een rotatieas buiten de nulstand heeft achtergelaten. |
| `uprightReturnModel` | De naam van het machinemodel waarvoor `uprightReturn` geldt, voor een script dat een rotatieas op slechts één machinemodel schrijft, bijvoorbeeld `"FluidNC 4-axis"`. Op elke andere machine leest de engine het script als een script dat `uprightReturn` niet declareert. Zonder deze eigenschap geldt de declaratie op elke machine. |
| `traverseAtAxisTop` | `true` geeft aan dat het script in elke sectie de gereedschapsas laat terugtrekken tot het einde van zijn slag aan de bovenkant, stopt zodat de operator de hoogte van de punt en de X/Y-baan kan controleren, de eerste X/Y-verplaatsing op die bovenste positie uitvoert en daarna in de kolom van het startpunt afdaalt naar de geprogrammeerde start. Bij het posten leest de controle van de eerste verplaatsing de hoogte van de veiligheidsafstand dan alleen tegen de bovenkant van het materiaal en tegen de werkstukhouders in die kolom. Zonder deze declaratie leest de controle de hoogte van de veiligheidsafstand tegen elke werkstukhouder van de opspanning. Alleen bij een meegeleverde post wordt deze declaratie aangenomen: een eigen script van een gebruiker wordt zonder deze declaratie gelezen. De Heidenhain Klartext-post stelt deze in. |
| `manualToolChange` | Een lijst van de modi voor handmatige gereedschapswissel waarvoor het script een stop schrijft, zodat de operator elke gereedschapswissel kan controleren, bijvoorbeeld `["manual-retract-top"]`. De modi zijn die van `tooling.tool_change` van de machine: `manual` en `manual-retract-top`. Als de machine een handmatige modus opgeeft die het script niet vermeldt, weigert de engine voordat een hook wordt uitgevoerd, met een melding die de modus, de post en de machine noemt. Een script dat een modus vermeldt, kan ook elke machine weigeren waarop zijn stopvolgorde niet is gecontroleerd, omdat het terugtrekken en de stop van machineparameters afhangen. |
| `trunnionInverseKinematics` | `true` geeft aan dat het script een simultane 5-assige sectie post op een AC-tafel-tafelmachine zonder RTCP (`controller.rtcp: false`). De engine rekent elke NC-regel om naar machinecoördinaten `X Y Z A C` (B is 0) en geeft elke NC-regel met voeding zijn inverse-tijdvoeding als `InverseTimeFeed` (min^-1, voor G93; null bij een ijlgang en bij de eerste positioneerregel). `FeedRate` blijft in mm/min. De engine weigert, met vermelding van de naam, een boog, een vaste cyclus, freesradiuscorrectie, een record voor tasten, schroefdraadsnijden, toorts of waterstraal, onvolledige geometrie van de kantel-draaitafel (trunnion) en een berekende stand buiten de opgegeven lineaire slag. Zonder deze declaratie krijgt het script de stroom ongewijzigd. |
| `trunnionDatum` | `true` geeft aan dat het script de montage van de kantel-draaitafel (trunnion) van de opspanning leest (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, elk `X Y Z` in mm) en elke NC-regel van de sectie vanaf dat referentiepunt van het werkstuk schrijft. Een ontbrekende PARAM behoudt zijn standaardwaarde: de `A.pivot` van het machinebestand, een verschuiving van nul voor het stuk, het referentiepunt in het midden van het C-plateau. Zonder deze declaratie weigert de engine, met vermelding van de naam, een sectie die een van de drie opgeeft. De uitzondering is een simultane sectie die via de verwerkingsstap `trunnionInverseKinematics` van de engine wordt gepost. |
| `lineEnding` | `"lf"` (de standaardwaarde) of `"crlf"`: het einde van elke programmaregel. De engine leest dit na `onClose`, zodat `onOpen` het vanuit een gedeclareerde optie kan instellen. Andere waarden worden geweigerd, met vermelding van de naam. |
| `linearizeArcs` | `true` schrijft elk boogrecord als rechte koorden via `onLinear`, voor een besturing zonder G2/G3. De pijlhoogte van de koorde is `chordTolerance` (mm, 0.01 als niets is opgegeven). De engine leest beide na `onOpen`; een `chordTolerance` die geen positief getal is, wordt geweigerd, met vermelding van de naam. |
| `explains` | `"paren"` of `"semi"`. De post moet `explain(...)` aan zijn NC-regels toevoegen. |
| `commentMax` | Maximale lengte van het toelichtende commentaar, inclusief scheidingstekens; standaard 60. Het moet een geheel getal van 8 tot en met 255 zijn als Explain aan staat. |
| `explainWords` | Optionele betekenissen voor het dialect: tekst, `""` om een betekenis weg te laten, of `{said: "...", takes: "S"}` om een waardewoord op te nemen. |
| `explainTool` | `"station-offset"` voor gereedschapswoorden van de draaibank, zoals T0101; gebruik anders de gedeelde interpretatie van het gereedschap. |
| `declaredOptions` | Getypeerde opties die de host toont en die via CLI, MCP en scripts worden geaccepteerd. Zie hieronder. |
| `wireEdm` | Implementeert secties voor draadvonken, inclusief hun EDM-conditie. |
| `floatingTapping` | Implementeert tappen met een zwevende houder wanneer daar uitdrukkelijk om wordt gevraagd. Het verandert star tappen niet in zwevend tappen. |
| `tapChipBreak` | Schrijft de stapdiepte van een tapbewerking met spaanbreken (een tapcyclus met `Q` groter dan nul) in een cyclus die de spil en de voeding gesynchroniseerd houdt, of weigert die bewerking met vermelding van de naam. Zonder deze vlag wordt een tapbewerking met spaanbreken geweigerd. Alleen de Fanuc-post stelt deze in: `Q` op `G84` na `M29 S`, met zijn optie **Rigid tap M29 before G84** aan. |
| `fineBoring` | Implementeert een cyclus voor fijn uitboren met zijn gemeten zijdelingse verplaatsing. |
| `millSpindleReverse` | Implementeert M04 voor een linkssnijdend gereedschap voor het frezen. |
| `leftHandTapping` | Leest `TapHand left` en schrijft een cyclus voor links tappen (G74 onder M04 op de Haas-post). Zonder deze vlag wordt een linkse tap geweigerd. |
| `wcsRotation` | Implementeert rotatie van het coördinatenstelsel (WCS) aan de kant van de besturing. De machine moet ook ondersteuning voor coördinatenrotatie opgeven. |
| `toolChangeMacros` | Optionele NC-tekenreeksen `{before: "...", after: "..."}` rond de eerste gereedschapswissel en bij elk ander gereedschapsnummer. Herhaalde gereedschapsnummers roepen nog steeds de hook aan. |

Definieer `workOffsetName(n)` om in de UI de naam te tonen die de besturing gebruikt voor de geïndexeerde nulpuntverschuiving `n`. Het is een hulpfunctie voor de weergave, geen bewegingshook. Een opspanning met een stuk in de spil post elke sectie op de nulpuntverschuiving van het tafelstation van het bijbehorende gereedschap, niet op de positie voor de nulpuntverschuiving van de opspanning. De weigering van een gedraaide nulpuntverschuiving noemt dat stationswoord. De NC-simulatie doet hetzelfde voor een actieve opspanning met een stuk in de spil: een programma dat een stationswoord opgeeft, wordt geweigerd met vermelding van de naam (het woord, het gereedschap op de tafel en de opspanning, en een door de aanroeper opgegeven oorsprong heft dit niet op), en een woord dat geen enkel gebruikt station opgeeft, wordt geweigerd als een afwijking die de stationswoorden noemt. De post legt zo'n sectie op de XZ-meridiaan en spiegelt een `+X`-station, wat het assenstelsel van de simulatie niet kan terugdraaien. De geposte G-code verandert niet. Een gedraaide nulpuntverschuiving op een opspanning met een stuk in de spil wordt geweigerd met de reden: de sectie van het tafelstation is de positie van het stuk gezien vanaf het gereedschap op de tafel, en die bevat geen rotatie van het coördinatenstelsel (WCS). De NC-simulatie weigert ook een gedraaid coördinatenstelsel (WCS), omdat ze alleen een haaks coördinatenstelsel (WCS) afbeeldt (een oorsprong en een teken per as, geen rotatie).

Een niet-gedeclareerde `serves` laat geen plasma- of EDM-werk toe. Op andere machines controleert de app ook of de post een dialect voor frezen of draaien gebruikt.

Elk item van `declaredOptions` heeft een `type` en een bijpassende `default`. De typen zijn `boolean`, `integer`, `number`, `string` en `enum`. Optionele velden zijn `title`, `description`, `group`, `min` en `max`. Een enum heeft niet-lege `choices` nodig: tekenreeksen of objecten `{id, title}`. Bijvoorbeeld: `declaredOptions = { pauses: {type: "boolean", default: false} };`. De post leest de vastgestelde waarde als `postOptions.pauses`. De namen van hostopties, waaronder `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` en `BetweenSetups`, zijn gereserveerd.

## Volgorde en argumenten van hooks

Bij de initialisatie wordt het script geladen, worden de opties en ondersteunde coördinatentransformaties gevalideerd en worden daarna `machine`, `program`, `programTools` en `postOptions` beschikbaar gemaakt. `onOpen()` wordt één keer aangeroepen. Daarna worden de records in de volgorde van de stroom verwerkt. De tabel beschrijft gebeurtenissen en is geen eis om elke rij aan te roepen. `onClose()` wordt één keer uitgevoerd na het laatste record.

| Gebeurtenis | Hooks en argumenten |
|---|---|
| Start van het programma | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Een parameter `SpindleSpeed` roept daarna `onSpindleSpeed()` aan zonder argumenten. |
| `TOOL` | `onToolChange(number, name)`, binnen eventuele macro's voor de gereedschapswissel. |
| Begrenzingen van secties | `onSection()` en `onSectionEnd()`. Het label is geen argument. |
| Beweging | Eerst `onCommand(name)`: `Rapid`, `Linear` of `Circular`; daarna `onRapid()`, `onLinear()` of `onCircular()`. Bij insteken wordt `onPlunge()` gebruikt als die is gedefinieerd, anders `onLinear()`. |
| Cyclus | `onCommand("Drilling")`, daarna `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` bij een positieve stilstandtijd en `onCycleEnd()`. |
| Waarschuwing | `onComment(text)`. Het blijft een getelde waarschuwing, ook als de hook niets naar het programma schrijft. |
| Correctie | `onRadiusCompensation(side)`, waarbij side `left`, `right` of `off` is. |
| Begrenzingen van de schroefdraadcyclus | `onThreadCycle()` en `onThreadCycleEnd()`. Daarna volgen nog steeds expliciete bewegingsgangen; een post met een eigen cyclus van de besturing moet die gangen zelf filteren. |
| Hantering van het stuk | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Meetverzoek | `onProbe()`. Dit staat los van de tastbeweging. |
| Tastbeweging en tastresultaat | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plasmaheader en toorts | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Markering | `onMark()`: één markering op het punt waar het laatste bewegingsrecord eindigde, onder een header `PLASMA` die `MARK<ms>` opgeeft. `properties.MarkDwell` is de tijd in seconden. `properties.MarkHead` is `torch` of `marker`; voor `marker` geeft `machine.markingHead` `dx`, `dy` (mm), `on` en `off`, of is het `null` wanneer het machinebestand geen markeerkop opgeeft. De engine weigert een `MARK` wanneer het script geen `onMark` heeft, wanneer geen header de stilstandtijd opgeeft of wanneer de toorts brandt. |
| THC-vergrendeling bij plasma | `onThcOff()` start de vergrendeling van de hoogteregeling vóór de eerste beweging ervan. `onThcOn()` beëindigt de vergrendeling na de laatste beweging ervan. Beide hooks hebben geen argumenten. |
| Stilstandtijd van de plasmatoorts | `onTorchDwell(seconds)`: de brandende toorts staat `seconds` (0.001 tot 60) stil op het punt waar het laatste bewegingsrecord eindigde - de stilstandtijd van de hoekregel op een scherpe hoek. De engine weigert een `DWELL` wanneer het script geen `onTorchDwell` heeft of wanneer geen toorts brandt. |
| Benoemd signaal bij plasma | `onSignalOn()` start het signaal vóór de eerste beweging ervan. `onSignalOff()` beëindigt het na de laatste beweging ervan. Beide hooks hebben geen argumenten; de naam staat in `properties.Signal`. |
| Straal bij waterstraalsnijden | `onJetOn()` en `onJetOff()`: de straal gaat open vóór het volgende bewegingsrecord en sluit na het vorige, onder de header `WATERJET` van de sectie. |
| Einde van het programma | `onClose()` |

Alleen een letterlijke `false` van `onCommand` filtert die beweging of cyclus weg. De engine telt de weggefilterde records en toont ze in de trace. Een weggefilterde beweging verplaatst de positie van de engine niet: het volgende record begint in het laatste punt dat het programma heeft geschreven. Een weggefilterde cyclus laat de volgende keten toch bij het gat beginnen (X, Y, R). Een programma met een weggefilterd record is onvolledig. De app weigert het en schrijft geen bestand; de weigering vermeldt het aantal en elke `message()` van de post. Het hulpprogramma `post` weigert het ook, tenzij u `--allow-swallowed` opgeeft. Lifecycle-hooks, waaronder die voor sonde- en toortsgebeurtenissen, gaan buiten `onCommand` om. De meeste hooks kunnen ontbreken, maar de engine weigert ontbrekende hooks voor correctie, beveiligd tasten met de sonde of toortsbesturing wanneer die records voorkomen. THC-vergrendelingen en benoemde signalen vereisen beide hooks van hun paar en een brandende toorts. Ander niet-ondersteund gedrag moet `message()` aanroepen met een duidelijke oorzaak.

## Invoerrecords

De `.cnc`-stroom begint met `; HSMW-CNC v1`. Zonder deze header accepteert de parser het oude formaat `.cl`. Geometrie gebruikt gehele micrometers; voedingen gebruiken mm/min vermenigvuldigd met 1000; woorden voor rotatieassen gebruiken millidegrees (duizendsten van een graad). Hooks ontvangen millimeters, mm/min, graden en seconden. De parser zet oude cyclusmarkeringen om naar de programmavolgorde voordat hij recordindexen voor de trace toekent.

| Record | Inhoud |
|---|---|
| `PARAM name value` | Benoemde waarde; tekenreeksen kunnen spaties bevatten. Reële waarden gebruiken zes decimalen in de writer. |
| `WARN text` | Verificatiewaarschuwing, geteld en doorgegeven aan `onComment`. |
| `TOOL number name` | Gereedschapsnummer in de bibliotheek, genummerd vanaf 1, en de naam ervan. |
| `SECTION label` / `ENDSECTION` | Begrenzingen van een bewerking. |
| `Rapid X i Y i Z i` | Absoluut eindpunt van een ijlgang. |
| `Feed X i Y i Z i F i` | Absoluut eindpunt van een voedingsbeweging en voeding. |
| `Plunge X i Y i Z i F i` | Absoluut eindpunt van het insteken en voeding. |
| `Arc CW` of `Arc CCW`, gevolgd door XYZ/F en twee middelpuntwoorden | `I J` selecteert XY, `I K` selecteert XZ, `J K` selecteert YZ. Middelpunten zijn absoluut, ondanks de eigenschapsnaam `IJKIncrement`. |
| Bewegingssuffix `A i B i C i` | Gecommandeerde gereedschapshoeken. Deze bepalen de positie van de punt; ze houden geen correctie voor het draaipunt in. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Vaste cyclus. R is de hoogte voor terugtrekken, ENTRY de intreehoogte, Q de stap bij universeel-diepboren, P de stilstandtijd in milliseconden, AT het ankerpunt van de keten. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Schakel de correctie in of uit bij de volgende beweging. Zonder WEAR is de volgende baan de contour van het stuk; met WEAR (slijtage) is het de baan van het freesmiddelpunt. |
| `THREAD …` / `THREAD END` | Beschrijving van de eigen cyclus voor schroefdraadsnijden rond expliciete gangen. De vereiste woorden staan hieronder. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Stukhandling; overdrachtsstations zijn genummerd vanaf 1. |
| `PROBE i` | Verzoek om meettolerantie. |
| `GUARD x y z F feed` | Beveiligde positionering van de sonde met stop bij contact. |
| `TOUCH x y z EXPECT x y z F feed M index` | Doel van de sonde, verwacht schakelpunt, voeding en meetindex. Gebruik `-` voor geen meting. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Incrementele terugloop vanaf een schakelpunt van de sonde, verwacht eindpunt en voeding. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Sonderesultaat: stel nulpuntverschuiving n (0–5) in of alleen bevestigen. Herhaal de AXIS-groepen voor gemeten assen. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Snijvoeg, hoogtes, vertraging, correctie en voedingsmodus van de sectie. Niet-opgegeven hoogtes en vertraging vallen onder de automatische regeling van de controller. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, optioneel `PARENTid SMALLfactor` | Start een contour; SMALL is een voedingsfactor vermenigvuldigd met 1000. |
| `TORCH OFF Cid` | Beëindig dezelfde contour. Zolang de toorts brandt, is geen ijlgang toegestaan. |
| `MARK` | Eén markering (een centerpunt) aan het einde van het vorige bewegingsrecord. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Hoogtevergrendeling van de plasmatoorts en benoemde signalen. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | De header van een waterstraalsectie, vóór de `SECTION` ervan. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Open of sluit de straal voor één contour. |
| `START X i Y i Z i` / `END` | Oude positiemarkeringen, verwerkt zonder hook. |

De cyclustypes zijn `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` en `FINEBORE`. De parser accepteert ook aaneengeschreven of gescheiden woorden met sleutel, zoals `X1000`, `X 1000`, `X:1000` of `X=1000`. Records voor schroefdraad vereisen `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; optionele vlaggen zijn `ALT 1`, `REP 1`, `DIP 1` en `AIR 1` (de dwarsaanzet in ijlgang van de cyclus verloopt in lege snede). LEAD, de spoed, is een decimale waarde in millimeter; ANGLE is in graden. De andere geometriewoorden zijn in micrometers. HAND is `right` of `left`.

## Eigenschappen die beschikbaar zijn voor hooks

`properties` (ook `W`) bevat de verzamelde parameters en de waarden van het huidige record. Controleer optionele waarden vóór gebruik. Ontbrekende woorden voor rotatieassen zijn afwezig, niet nul. Trek `OriginX/Y/Z` af van absolute posities voor uitvoer ten opzichte van de nulpuntverschuiving. Trek de oorsprong niet af van incrementen. De engine past de gedeclareerde transformaties van het coördinatenstelsel (WCS) en van de machine-assen toe vóór de hooks.

| Eigenschappen | Betekenis |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punt vóór het record en het eindpunt ervan, in mm. Bij een cyclus is XYZ het middelpunt in XY en de onderste Z. |
| `A`, `B`, `C` | Optionele gecommandeerde hoeken in graden. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Object voor het absolute middelpunt `{I,J}`, `{I,K}` of `{J,K}`; vlak `XY`, `XZ`, `YZ`; richting `CW` of `CCW`. |
| `FeedRate` | Voeding in mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identiteit en geometrie van het gereedschap. De afrondingsstraal wordt alleen opgenomen wanneer die positief is. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | Toerental (RPM); optionele `reverse`-verzoeken voor de spil; optioneel `radial` werk met aangedreven gereedschap. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Offsetnummer of oud G-woord, en de oorsprong van de opspanning in mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Grenzen van het ruwe materiaal en zwaaistraal bij het draaien, in mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Omgekeerde X/Y-letters; yaw-hoek van het coördinatenstelsel (WCS) in graden; rotatiemodus `bake` of `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Verzoek om koelvloeistof, actie aan het einde van de sectie en naam van de volgende opspanning bij een wissel van opspanning. Niet-opgegeven koelvloeistof betekent flood; een niet-opgegeven actie betekent doorgaan. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Hoogtes van de sectie in mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identiteit en commentaar; de oriëntatie 1–9 van het draaigereedschap bepaalt ook het referentiepunt op de neus voor de secties voor draaien waarop dit van toepassing is. |
| `command` | Naam van de bewegings- of lifecycle-gebeurtenis. |
| `Advance`; `From`, `To`; `Tolerance` | Doorvoer bij het laden in mm, overdrachtsstations, meettolerantie in mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Zijde, straal in mm, en `control` of `wear`. |
| `CycleType`, `TappingMode` | Bedoeling van de cyclus; FLOATINGTAP wordt `TAP` met `floating`, terwijl TAP (tappen) `rigid` gebruikt. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Hoogtes voor terugtrekken en intrede van de cyclus, stap bij universeel-diepboren in mm, stilstandtijd in seconden, voeding; de voeding van een oude cyclus kan null zijn. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Voeding en laagste Z van de uitgeschreven keten; zijdelingse verschuiving bij fijnkotteren. Deze kunnen null zijn wanneer ze niet beschikbaar zijn. |
| `LinearMovementIncludeOpts` | `{L:[1]}` bij insteken. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Eindpunt en afmetingen van de schroefdraadcyclus. Hoeken zijn in graden, lengtes in mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Booleaanse waarden van de schroefdraadcyclus. Een voorafgaande PARAM kan ook ChipBreakDips benoemen. |
| `SetWorkOffset` | Bestemming van het sonderesultaat: **geteld vanaf 0**, 0–5 voor G54–G59; -1 stelt niets in. Dit verschilt van WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Nominaal schakelpunt van de tastbeweging van de sonde in mm, tastvoeding in mm/min en meetindex (-1 voor geen). De beveiligde sondebeweging gebruikt ook Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Incrementele terugloop in mm bij het terugtrekken van de sonde. Het EXPECT-punt ervan werkt de positie van de engine bij. |
| `Axes` | Array met sonderesultaten van `{Axis, Expected, Measures}`: asletter, verwachte coördinaat in mm en meetindexen. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Snijvoeg in mm; `control`/`computer`; optionele hoogtes in mm en vertraging in seconden; `auto`/`stated`; omgekeerde richting. Wordt gewist bij ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id van de toortscontour, `outer`/`inner`/`open`, optionele bovenliggende contour en voedingsfactor. |
| `EdmCondition`, `WireSide` | Id van de draadconditie en commentaar `die`/`punch`. Draadbewegingen beschrijven de baan van het draadmiddelpunt. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Conditie voor zinkvonken, pickup in mm, soort en straal van de orbitering. De huidige post voor zinkvonken weigert orbitering. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Coniciteit in graden, verschuivingen van de bovenste geleiding in mm, of beschrijving van de 4-assige koppeling. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Coniciteit via hoekwoorden: `angle`, `mitre`/`cone`, geprogrammeerd vlak Z, hoek met teken. Deze vervangen U/V waar van toepassing. |

## Globale variabelen en hulpfuncties van de prelude

`currentPosition` is de positie `{X,Y,Z}` vóór het huidige bewegingsrecord. `program` bevat `{number, numbered, comment}`; `programNumber` is hetzelfde nummer. Het standaardnummer is 1; het standaardcommentaar is leeg. `programTools` is een array van `{number, name, diameter, kind}` voor headers. `postOptions` bevat de keuzes van de host en de vastgestelde waarden van de gedeclareerde opties. Gebruik `postOptions.Units` (standaard `mm`) voor de eenheid van het programma. Deel voor uitvoer in inch de lengtes en voedingen door 25.4 en schrijf de eenheidsmodus vóór de beweging. `machine.units` beschrijft de eigen eenheden van het machinebestand.

`machine` levert naam/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` en `safeRetractZ`. Het machinetype en de EDM-gegevens zijn opgenomen wanneer van toepassing. Een onbekende hoogte voor terugtrekken is null. Ga er nooit van uit dat Z0 van de machine veilig is. RTCP-uitvoer vereist de geometrische ondersteuning van de machine.

| Hulpfunctie | Gedrag |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Voegt toe aan een regel die nog in behandeling is. writeWord negeert null, undefined en lege tekenreeksen. |
| `writeln(s)` | Voegt toe en schrijft de niet-lege regel in behandeling weg. |
| `writeBlock(...parts)` | Schrijft een regel in behandeling weg, voegt niet-lege delen samen met spaties en voert een NC-regel uit. |
| `writeAddress(letter, value, dp)` | Voegt een letter en een opgemaakt getal toe; negeert null- en undefined-waarden. Het voegt geen spatie toe. |
| `writeComment(s)` | Voert haakjes uit; vervangt ingesloten haakjes en stuurtekens door spaties. |
| `writeBlankLine()`; `linesWritten()` | Voert een lege regel uit; schrijft weg en geeft het aantal uitvoerregels terug. |
| `getProperty(k)`; `setProperty(k,v)` | Leest of wijzigt het huidige object properties. |
| `message(s)` | Voegt een waarschuwing toe. Het voert geen NC-tekst uit en verhindert dat de app schrijft. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Vaste decimalen waarbij de nullen aan het einde worden verwijderd; standaard 3 decimalen. Ongeldige getallen worden `"0"`; valideer eerst. Deze functies rekenen geen eenheden om. |
| `formatFeed(v)` | Rondt een positieve, eindige voeding af op een geheel getal; ongeldige of niet-positieve waarden worden `"0"`. |
| `setLanguageVersion(v)` | Wordt geaccepteerd en genegeerd. |
| `explain(...words)` | Toelichtend commentaar, of lege tekst wanneer Explain uit staat. Accepteert ook één array. De post moet het toevoegen. |
| `rotaryRate(letter)` | Voedingslimiet van de rotatieas van de machine, met de ijlganglimiet als terugvalwaarde, in graden/min; 0 wanneer niet opgegeven. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Begrenst de voeding op basis van de lineaire lengte in mm en paren `[degrees, degrees/min]`. De modus is `composite` of `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Geeft `{feed,capped}` of `{refuse:text}` terug voor de geposte geometrie. prev bevat de vorige hoeken; step en oorsprong beschrijven de afronding van de uitvoer. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Leest de afgeronde voeding in mm/min terug; levert een behoudend afgerond, begrensd F-woord, of lege tekst onder het bruikbare minimum. |

De engine beheert de uitvoerbuffer `OUT`, de nog openstaande `LINE` en de waarschuwingsarray `MESSAGES`. Gebruik helpers in plaats van die buffers rechtstreeks te wijzigen. De standaard-`onComment` geeft de tekst ongewijzigd door. De standaardhooks voor stukken schrijven commentaar; de standaard-`onProbe` schrijft de tolerantie als commentaar. Deze standaardinstellingen implementeren geen aanvoersysteem, geen overdracht tussen stations en geen meetprotocol.

Maak niets afhankelijk van tijd of toeval. Gelijke invoer moet gelijke uitvoer geven. Hooks hebben een begrensd budget voor lussen, recursie, stack en uitvoer. Het overschrijden van een limiet is een fout, geen toestemming om een onvolledig programma te publiceren.

## Weigeringen: oorzaak en oplossing

De app controleert het document voordat een post wordt uitgevoerd. Ze wijst ook elke waarschuwing van de engine af. Bij een weigering laat ze een bestaand uitvoerbestand ongewijzigd. Het zelfstandige gereedschap gaat anders om met waarschuwingen, zoals hieronder beschreven. Meldingen kunnen de naam van de bewerking, de opspanning, de machine of de post bevatten vóór de tekst in deze tabel. Lees die namen om de betreffende instelling te vinden.

| Tekst van de melding of onderscheidende woorden | Oorzaak en oplossing |
|---|---|
| `no operations to post` / `every operation is suppressed` | Maak een bewerking of neem er een op in het programma. |
| `fix the tool before posting` | Ontbrekend of ongeschikt gereedschap. Selecteer vóór het genereren een geldig gereedschap. |
| `no toolpath yet - generate it first` | Genereer de genoemde bewerking. |
| `inputs moved since generation - regenerate before posting` | Een invoergegeven is gewijzigd. Genereer de bewerking opnieuw en controleer ze. |
| `post blocked -` gevolgd door problemen uit de verificatie | Los het genoemde probleem op: ongewenste insnijding in het model, botsing, limiet, werkstukopspanning, controle door de gebruiker of opspanning. Zie [Een weigering lezen](@/guide/reference/refusals.md). |
| Machinetype en post komen niet overeen; `serves` | Selecteer een post voor het werkelijke machinetype. Een eigen post moet vermelden welke machinetypen hij implementeert. |
| Programma-eenheid / `programUnits` | Selecteer een ondersteunde programma-eenheid of een voor die eenheid geteste post. |
| `EndUnits` / `endUnits` | Verwijder de gevraagde eenheidswisseling aan het einde of gebruik een post die deze implementeert. |
| `Explain G-code is on` | Schakel Explain uit of implementeer een ondersteunde commentaarvorm. Corrigeer een ongeldige commentMax of uitlegtabel. |
| `does not declare coolantModes` | Gebruik Flood of een post die de gevraagde koelvloeistof leest. Een ontbrekende koelvloeistofcode van de machine moet ook worden gecorrigeerd. |
| `does not declare afterModes` | Gebruik Continue, selecteer een geschikte modus bij Between setups (tussen opspanningen) of gebruik een post die de vereiste stop/home schrijft. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` of `millSpindleReverse` | De post kan het gevraagde gedrag van spil of schroefdraad niet uitdrukken. Selecteer een geteste post die het ondersteunt; voeg niet alleen een vlag toe. |
| `floatingTapping is not declared` / verschuiving of mogelijkheid voor fijn uitdraaien | Gebruik een post die die cyclus implementeert. Controleer bij fijn uitdraaien de gegenereerde zijdelingse verschuiving. De Fanuc-post schrijft `G76` met `Q` alleen wanneer het machinebestand `spindle.orientation: true` en `spindle.fine_bore_shift` vermeldt (`+X`, `-X`, `+Y` of `-Y`, zoals parameter No. 5101 van de besturing dit instelt) en de verschuiving van de bewerking in die richting ligt. |
| `does not declare tapChipBreak` | Gebruik de Fanuc-post met de optie **Rigid tap M29 before G84** ingeschakeld, of kies de gewone tapcyclus. Voeg niet alleen de vlag toe: de besturing moet de spil en de voeding gesynchroniseerd houden terwijl de tap zich terugtrekt. |
| `work offset … is not a work offset number` | Stel een geheel nummer voor de nulpuntverschuiving in van 1 tot 1000, binnen de limiet van de post. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Selecteer een nulpuntverschuiving die de besturing/post ondersteunt of gebruik een post die ze ondersteunt. |
| `axisInversion` / `probeAxisInversion` / weigering wegens geïnverteerde as | Gebruik een post die voor de werkelijke asconfiguratie is getest. Corrigeer een niet-ondersteunde definitie van een machine-as. |
| `WcsRotation Control` / `wcsRotation` | Gebruik Bake into XY of een ondersteunde besturing en post. Rotatie door de besturing kan niet worden gecombineerd met geïnverteerde assen. |
| `on a rotated work offset is not supported` | Gebruik een niet-geroteerde opspanning voor het genoemde gedrag: tasten, EDM, schroefdraadsnijden, aangedreven gereedschap, rotatieassen of bogen buiten het XY-vlak. |
| `does not define onRadiusCompensation` | Gebruik computercorrectie of implementeer de hooks voor de correctie door de besturing en veilige in- en uitloopbewegingen. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` of `onProbeResult` | Gebruik een post met het vereiste beveiligde tastprotocol. Een gewone voedingsbeweging is geen veilige vervanging. |
| `wireEdm` / `does not serve a sinker EDM` | Selecteer de juiste EDM-post en lever de gegevens voor de machinecondities/codes. |
| Waarschuwing over toorts/header/contour | Corrigeer de stroom: één header, overeenkomende ON/OFF-id's, geen ijlgang terwijl de toorts brandt en geen brandende toorts aan het einde van een sectie of van het programma. Implementeer beide toortshooks. |
| `post blocked - … warning(s)` | Bekijk elke waarschuwing, ook WARN uit de stroom en message-aanroepen van het script. Verhelp de oorzaak en post opnieuw. |
| `post engine:` / scriptfout / parseerfout | Corrigeer de genoemde bronregel, het invoerrecord, de optie of de machinegegevens. |
| `post output line limit exceeded` / limiet voor lussen of recursie | Verwijder de uit de hand gelopen expansie of recursie. Gebruik geen onvolledige uitvoer. |

Posts kunnen ook weigeren op grond van limieten die specifiek zijn voor een besturing: spiltoerental, veilig terugtrekken, veiligheidsafstand, voeding in een vaste cyclus, ondersteuning voor tappen of EDM-conditie. Gebruik het genoemde gegeven om de machine of de bewerking te corrigeren. Behoud een weigering zolang het gedrag van de besturing niet bevestigd is.

## Een post afzonderlijk uitvoeren

Bouw vanuit een checkout van de broncode alleen het zelfstandige gereedschap:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Bij geïnstalleerde builds kunt u `post` rechtstreeks aanroepen (`post.exe` op Windows). Voeg `--machine path/to/machine.mch` toe om machinegegevens te leveren. Voeg voor gedeclareerde opties `--option key=value` toe, dat herhaald kan worden; het gereedschap valideert de sleutel, het type en het bereik. `--units` accepteert alleen `mm` of `inch`. `--program <n>` stelt het programmanummer van het O-woord in (1 tot 99999), en `--comment <text>` het programmacommentaar op de regel van het O-woord. Zo geeft `--option airTest=true` een Haas-programma voor een test in lege snede. De drie positionele paden zijn altijd script, invoerstroom en uitvoerprogramma.

Lees `example.nc`, de lijst met waarschuwingen en `trace.txt`. Een blok in de trace noemt het invoerrecord en de regels die het heeft opgeleverd. Bij een uitgefilterd record staat `(no output)`; header- en eindblokken hebben geen recordindex. JavaScript-diagnoses duiden `user.cps` aan met bronposities die vanaf 1 tellen.

**Dit gereedschap voert de verificatiecontrole van het document niet uit.** Het schrijft uitvoer en meldt succes, zelfs wanneer de engine waarschuwingen rapporteert. Er is één uitzondering: wanneer `onCommand` een record heeft uitgefilterd, schrijft het gereedschap geen programma en meldt het een mislukking. `--allow-swallowed` schrijft het onvolledige programma; een ingeslikte beweging blijft nog steeds op het laatst geschreven punt staan, en een ingeslikte cyclus begint nog steeds bij het gat. Waarschuwingen gaan naar stderr, of naar `--log` als dat is opgegeven, ook bij die mislukking, en de trace wordt ook geschreven. Een log wordt alleen geschreven als er waarschuwingen zijn, dus een oud log kan verouderd zijn; gebruik bij elke uitvoering nieuwe paden. Fouten bij het parseren, in het script, in opties en in bestanden geven een mislukking. Het gereedschap schrijft het programma, het log en de trace naar een tijdelijk bestand naast het doelbestand en hernoemt dat vervolgens over het doelbestand heen. Als een schrijfactie mislukt, noemt de fout het bestand, en een programma dat al op dat pad stond, blijft zoals het was: er blijft geen half geschreven programma onder die naam achter. Stuur deze debuguitvoer niet als geverifieerd programma naar een machine.

## Klein volledig voorbeeld

Deze post produceert een teksttrace, geen uitvoerbare G-code. Hij weigert bewust andere soorten bewegingen, zodat een niet-ondersteund record zichtbaar blijft. Sla hem op als `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Sla dit op als `example.cnc` en voer de bovenstaande opdracht uit:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

De uitvoer bestaat uit precies deze vier regels, die elk eindigen met een regeleinde:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
