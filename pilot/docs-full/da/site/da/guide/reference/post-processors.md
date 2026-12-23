+++
title = "Postprocessor-API"
description = ".cps-manifestet, hooks, records, hjælpefunktioner og arbejdsgangen ved fejlfinding."
weight = 8
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

En CamCraft-post er en almindelig JavaScript-fil med filtypenavnet `.cps`. Motoren evaluerer den én gang og kalder derefter dens hooks for hver inputrecord. Der er ingen imports, filsystemkald eller forbindelser til en styring. Brug denne reference til at undersøge en post, der er indlæst via **Load post (.cps)**.

Denne side beskriver CamCrafts eget format. Dens kilder er `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` og `crates/post/src/post/`. Koden definerer den aktuelle adfærd.

## Manifest

Angiv manifestværdier på øverste niveau, før hooks. Booleske kapabilitetsflag skal være `true`. Sæt kun et flag, når posten implementerer og tester den pågældende adfærd. En erklæring implementerer ikke understøttelse i styringen.

| Egenskab | Værdi og formål |
|---|---|
| `description` | Postens navn i læsbar form, som også bruges i afvisninger. |
| `vendor` | Tekst om forfatter eller leverandør. Nye projektposter bruger `"Camcraft"`. |
| `legal` | Juridisk tekst eller tekst om oprindelse. |
| `certificationLevel` | Beskrivende metadata om kompatibilitet; de certificerer ikke maskinsikkerheden. |
| `minimumRevision` | Beskrivende metadata om revision; de vælger ikke motorens semantik. |
| `extension` | Filendelse for output, f.eks. `"nc"`, til filnavne, som appen genererer. Den selvstændige CLI bruger sin eksplicitte outputsti. |
| `setCodePage` | Tildeling af kompatibilitetsmetadata, som bruges af eksisterende poster; den konfigurerer ikke en outputkoder. |
| `capabilities` | Numerisk maske: 1 for fræsning, 2 for drejning. Appen bruger den til at vurdere, hvilken spindel posten driver. |
| `serves` | Maskintype som streng eller array: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. De indbyggede har også en identitet i registret. |
| `programUnits` | Understøttede programenheder, normalt `"mm inch"` eller `"mm"`. En anmodning om tommer kræver `inch`. |
| `endUnits` | Enhedsord, f.eks. `"G20 G21"` eller `"G700 G710"`; `"note"` giver i stedet mulighed for en note. Påkrævet for indstillingen EndUnits. |
| `coolantModes` | Læser `Coolant` og skriver maskinens kode for det valgte kølemiddel. Uden den afvises anmodninger om andet end overskylningskøling. |
| `afterModes` | Implementerer `AfterOperation`, herunder ønskede stop eller kørsler til hjemmeposition og stop ved skift af opspænding. |
| `liveTooling` | Implementerer radial bearbejdning med drevne værktøjer med C-vinkler på spindlen. |
| `partInSpindle` | Skriver en sektion med maskindelen i spindlen på en fræsemaskine: råemnets `G43 H`, bordstationens nulpunktforskydning og `M3` eller `M4`, intet værktøjsskift og X som radius. |
| `axisInversion` | Implementerer motorens spejlede X/Y-datastrøm, herunder ændringer for buer og korrektur. Kræves også ved spejlvending af WCS. |
| `probeAxisInversion` | Implementerer verificeret probning på spejlede maskinakser. |
| `threadHands` | Læser `SpindleDirection` og skriver den spindelretning, som gevindretningen kræver. |
| `workOffsetIndex` | Modtager `WorkOffset` som et tal, der tæller fra 1. Uden den ankommer nulpunktforskydningerne 1–6 som `G54`–`G59`. |
| `workOffsetMax` | Højeste understøttede nummer for nulpunktforskydning; standard 6. En gyldig erklæring er et helt tal fra 1 til 1000. |
| `failOnWarning` | `true` afviser hele programmet, hvis motoren eller scriptet rapporterer en advarsel. |
| `continuousThreading` | Implementerer spånbrydningsdyk som én synkroniseret kæde. Styringens manual skal angive, at synkronisering på tværs af på hinanden følgende blokke understøttes. |
| `taperThreading` | Læser `TaperThread` og gevindets `Taper` (ændring i diameter pr. længde langs gevindet) og skriver et gevind med konus med styringens ord for konus (`G32 X Z F`-gennemløb eller ordet `R` i `G76` på Fanuc-drejebænkposten). Uden den afvises et gevind med konus; det postes aldrig cylindrisk. |
| `rotariesBeforeTraverse` | `true` angiver, at scriptet drejer drejeakserne til hver sektions stilling ved sikker Z før den første X/Y-forflytning. Kontrollen af den første forflytning kontrollerer derefter emnet i operationens egen stilling. Uden den kontrollerer den alle de stillinger, som det foregående program kan efterlade. En brugers eget script, der erklærer den, får en note på banen. |
| `uprightReturn` | `true` angiver, at scriptet ved starten af hver sektion, der følger efter en vippet sektion, foretager tilbagekørsel til en sikker højde og drejer drejeakserne til nul før sektionens første X/Y-forflytning. Uden den afviser motoren en sektion, der starter uden en angivet vinkel efter en sektion, som har efterladt en drejeakse væk fra nul, og nævner sektionen ved navn. |
| `uprightReturnModel` | Navnet på den maskinmodel, som `uprightReturn` gælder for, til et script, der kun skriver en drejeakse på én maskinmodel, f.eks. `"FluidNC 4-axis"`. På alle andre maskiner læser motoren scriptet som et, der ikke erklærer `uprightReturn`. Uden den gælder erklæringen på alle maskiner. |
| `traverseAtAxisTop` | `true` angiver, at scriptet i hver sektion foretager tilbagekørsel af værktøjsaksen til toppen af dens vandring, stopper, så operatøren kan kontrollere spidsens højde og X/Y-banen, udfører den første X/Y-forflytning i denne tophøjde og derefter kører ned til den programmerede start i søjlen ved startpunktet. Ved postning kontrollerer kontrollen af den første forflytning derefter højden for sikkerhedsafstanden mod råemnets overside og kun mod emneholderne i den søjle. Uden den kontrolleres højden for sikkerhedsafstanden mod hver emneholder i opspændingen. Kun en medleveret post får denne erklæring godtaget: en brugers eget script læses uden den. Heidenhain Klartext-posten sætter den. |
| `manualToolChange` | En liste over de tilstande for manuelt værktøjsskift, som scriptet skriver et stop for, så operatøren kan kontrollere hvert værktøjsskift, f.eks. `["manual-retract-top"]`. Tilstandene er dem i maskinens `tooling.tool_change`: `manual` og `manual-retract-top`. Hvis maskinen angiver en manuel tilstand, som scriptet ikke har på listen, afviser motoren den, før nogen hook køres, og nævner tilstanden, posten og maskinen ved navn. Et script, der har en tilstand på listen, kan også afvise enhver maskine, som dets stopsekvens ikke er kontrolleret på, fordi tilbagekørslen og stoppet afhænger af maskinparametre. |
| `trunnionInverseKinematics` | `true` angiver, at scriptet poster en simultan 5-akset sektion på en AC-maskine af typen bord-bord uden RTCP (`controller.rtcp: false`). Motoren omregner hver blok til maskinens `X Y Z A C` (B er 0) og giver hver tilspændingsblok dens inverse tidstilspænding som `InverseTimeFeed` (min^-1, til G93; null ved en ilgang og i den første positioneringsblok). `FeedRate` beholder mm/min. Motoren afviser følgende og nævner det ved navn: en bue, en fast cyklus, fræserkorrektur, en record for probning, gevindskæring, brænder eller stråle, ufuldstændig trunnion-geometri og en beregnet stilling uden for den angivne lineære vandring. Uden den får scriptet datastrømmen uændret. |
| `trunnionDatum` | `true` angiver, at scriptet læser opspændingens trunnion-montering (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, hver som `X Y Z` i mm) og skriver hver blok i sektionen ud fra dette emnenulpunkt. En PARAM, der mangler, beholder sin standardværdi: maskinfilens `A.pivot`, en maskindelsforskydning på nul, nulpunktet i centrum af C-planskiven. Uden den afviser motoren en sektion, der angiver en af de tre, og nævner den ved navn. Undtagelsen er en simultan sektion, som `trunnionInverseKinematics`-gennemløbet poster. |
| `lineEnding` | `"lf"` (standard) eller `"crlf"`: afslutningen på hver programlinje. Motoren læser den efter `onClose`, så `onOpen` kan sætte den ud fra en erklæret indstilling. Andre værdier afvises og nævnes ved navn. |
| `linearizeArcs` | `true` skriver hver buerecord som rette korder gennem `onLinear`, til en styring uden G2/G3. Kordens pilhøjde er `chordTolerance` (mm, 0.01 når den ikke er angivet). Motoren læser begge efter `onOpen`; en `chordTolerance`, der ikke er et positivt tal, afvises og nævnes ved navn. |
| `explains` | `"paren"` eller `"semi"`. Posten skal føje `explain(...)` til sine blokke. |
| `commentMax` | Maksimal længde af en forklarende kommentar, inklusive skilletegn; standard 60. Den skal være et helt tal fra 8 til 255, når Explain er slået til. |
| `explainWords` | Valgfrie dialektbetydninger: tekst, `""` for at udelade en betydning eller `{said: "...", takes: "S"}` for at medtage et værdiord. |
| `explainTool` | `"station-offset"` til drejebænkes værktøjsord såsom T0101; ellers bruges den fælles værktøjsfortolkning. |
| `declaredOptions` | Typebestemte indstillinger, som værtsprogrammet viser, og som kan angives via CLI, MCP og scripts. Se nedenfor. |
| `wireEdm` | Implementerer trådsektioner, herunder deres EDM-bearbejdningsparametre. |
| `floatingTapping` | Implementerer gevindtapning med flydende holder, når der udtrykkeligt anmodes om det. Den ændrer ikke stiv gevindtapning til flydende gevindtapning. |
| `tapChipBreak` | Skriver de trinvise hak (peck) ved en gevindskæring med spånbrud (en gevindskæringscyklus med `Q` over nul) i en cyklus, der holder spindel og tilspænding synkroniseret, eller afviser den og nævner den ved navn. Uden den afvises en gevindskæring med spånbrud. Kun Fanuc-postprocessoren sætter den: `Q` på `G84` efter `M29 S`, når dens indstilling **Rigid tap M29 before G84** er slået til. |
| `fineBoring` | Implementerer en cyklus til finudboring med dens målte sideforskydning. |
| `millSpindleReverse` | Implementerer M04 til et venstreskærende værktøj til fræsning. |
| `leftHandTapping` | Læser `TapHand left` og skriver en cyklus til venstregevindskæring (G74 under M04 på Haas-postprocessoren). Uden den afvises en venstregevindskæring. |
| `wcsRotation` | Implementerer WCS-rotation i styringen. Maskinen skal også angive, at den understøtter koordinatrotation. |
| `toolChangeMacros` | Valgfri `{before: "...", after: "..."}` NC-strenge omkring det første værktøjsskift og hvert anderledes værktøjsnummer. Gentagne værktøjsnumre kalder stadig hooket. |

Definer `workOffsetName(n)` for at vise styringens navn for den indekserede nulpunktforskydning `n` i brugerfladen. Det er en hjælpefunktion til visning, ikke et bevægelseshook. En opspænding med maskindelen i spindlen skriver hver sektion ved nulpunktforskydningen for bordstationen til sektionens værktøj, ikke ved opspændingens plads til nulpunktforskydning. Afvisningen af en drejet nulpunktforskydning nævner det stationsord. NC-simuleringen gør det samme for en aktiv opspænding med maskindelen i spindlen: et program, der angiver et stationsord, afvises med en meddelelse, der navngiver det (ordet, bordværktøjet og opspændingen, og et nulpunkt, som kalderen leverer, ophæver ikke afvisningen), og et ord, som ingen station i brug angiver, afvises som en uoverensstemmelse, der navngiver stationsordene. Postprocessoren lægger en sådan sektion på XZ-meridianen og spejler en `+X`-station, hvilket simuleringens koordinatramme ikke kan invertere. Den udskrevne G-kode ændres ikke. En drejet nulpunktforskydning på en opspænding med maskindelen i spindlen afvises med en begrundelse: bordstationens sektion er maskindelens position set fra værktøjet på bordet, og den har ingen WCS-rotation. NC-simuleringen afviser også et drejet WCS, fordi den kun kan afbilde et retvinklet WCS (et nulpunkt og et aksefortegn, ingen rotation).

Et ikke-erklæret `serves` tillader ikke plasma- eller EDM-arbejde. På andre maskiner kontrollerer appen også, om postprocessoren bruger en dialekt til fræsning eller drejning.

Hver post i `declaredOptions` har en `type` og en `default`, der passer til typen. Typerne er `boolean`, `integer`, `number`, `string` og `enum`. Valgfrie felter er `title`, `description`, `group`, `min` og `max`. En enum kræver en ikke-tom `choices`: strenge eller `{id, title}`-objekter. For eksempel: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprocessoren læser den fastlagte værdi som `postOptions.pauses`. Værtens indstillingsnavne, herunder `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` og `BetweenSetups`, er reserverede.

## Rækkefølge og argumenter for hooks

Initialiseringen indlæser scriptet, validerer indstillingerne og de understøttede koordinattransformationer og offentliggør derefter `machine`, `program`, `programTools` og `postOptions`. Den kalder `onOpen()` én gang. Derefter køres inputrecords i strømmens rækkefølge. Tabellen beskriver hændelser og er ikke et krav om at kalde hver række. `onClose()` køres én gang efter den sidste record.

| Hændelse | Hooks og argumenter |
|---|---|
| Programstart | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. En `SpindleSpeed`-parameter kalder derefter `onSpindleSpeed()` uden argumenter. |
| `TOOL` | `onToolChange(number, name)`, inden i eventuelle makroer til værktøjsskift. |
| Sektionsgrænser | `onSection()` og `onSectionEnd()`. Etiketten er ikke et argument. |
| Bevægelse | `onCommand(name)` først: `Rapid`, `Linear` eller `Circular`; derefter `onRapid()`, `onLinear()` eller `onCircular()`. En indstikning bruger `onPlunge()`, hvis den er defineret, ellers `onLinear()`. |
| Cyklus | `onCommand("Drilling")`, derefter `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` ved positiv dvæletid og `onCycleEnd()`. |
| Advarsel | `onComment(text)`. Den forbliver en optalt advarsel, selv om hooket ikke udskriver noget. |
| Korrektur | `onRadiusCompensation(side)`, hvor siden er `left`, `right` eller `off`. |
| Start og slut på en gevindcyklus | `onThreadCycle()` og `onThreadCycleEnd()`. Eksplicitte bevægelsesgennemløb følger stadig; en postprocessor med indbygget cyklus skal selv filtrere disse gennemløb fra. |
| Håndtering af maskindele | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Anmodning om måling | `onProbe()`. Dette er adskilt fra probningsbevægelser. |
| Probningsbevægelse og resultat | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plasmaheader og brænder | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Mærkning | `onMark()`: ét mærke i det punkt, hvor den sidste bevægelsespost sluttede, under en `PLASMA`-header, der angiver `MARK<ms>`. `properties.MarkDwell` er tiden i sekunder. `properties.MarkHead` er `torch` eller `marker`; for `marker` giver `machine.markingHead` `dx`, `dy` (mm), `on` og `off`, eller er `null`, når maskinfilen ikke angiver et mærkehoved. Motoren afviser en `MARK`, når scriptet ikke har `onMark`, når ingen header angiver dvæletiden, eller når brænderen er tændt. |
| THC-lås ved plasma | `onThcOff()` starter låsen af højdereguleringen før dens første bevægelse. `onThcOn()` afslutter låsen efter dens sidste bevægelse. Ingen af de to hooks tager argumenter. |
| Dvæletid for plasmabrænder | `onTorchDwell(seconds)`: den tændte brænder står stille i `seconds` (0.001 til 60) i det punkt, hvor den sidste bevægelsespost sluttede - hjørnereglens dvæletid i et skarpt hjørne. Motoren afviser en `DWELL`, når scriptet ikke har `onTorchDwell`, eller når ingen brænder er tændt. |
| Navngivet plasmasignal | `onSignalOn()` starter signalet før dets første bevægelse. `onSignalOff()` afslutter det efter dets sidste bevægelse. Ingen af de to hooks tager argumenter; navnet står i `properties.Signal`. |
| Stråle ved vandskæring | `onJetOn()` og `onJetOff()`: strålen åbner før den næste bevægelsespost og lukker efter den forrige, under sektionens `WATERJET`-header. |
| Programslut | `onClose()` |

Kun den bogstavelige værdi `false` fra `onCommand` filtrerer den pågældende bevægelse eller cyklus fra. Motoren tæller de frafiltrerede records og viser dem i sporingen. En frafiltreret bevægelse flytter ikke motorens position: den næste record starter i det sidste punkt, som programmet skrev. En frafiltreret cyklus starter stadig den næste kæde ved hullet (X, Y, R). Et program med en frafiltreret record er ufuldstændigt. Appen afviser det og skriver ingen fil; afvisningen angiver antallet og hver `message()` fra postprocessoren. Værktøjet `post` afviser det også, medmindre du angiver `--allow-swallowed`. Livscyklushooks, herunder probnings- og brænderhændelser, går uden om `onCommand`. De fleste hooks kan udelades, men motoren afviser manglende hooks til korrektur, beskyttet probning eller styring af brænderen, når de pågældende records forekommer. THC-låse og navngivne signaler kræver begge hooks i deres par og en tændt brænder. Anden adfærd, der ikke understøttes, skal kalde `message()` med en klar årsag.

## Inputposter

Strømmen i `.cnc` starter med `; HSMW-CNC v1`. Uden denne header accepterer parseren det ældre `.cl`-format. Geometrien bruger heltal i mikrometer; tilspændinger bruger mm/min ganget med 1000; ord for drejeakser bruger tusindedele af en grad. Hooks modtager millimeter, mm/min, grader og sekunder. Parseren normaliserer ældre cyklusmarkører til programrækkefølge, før den tildeler recordindekser til sporingen.

| Record | Indhold |
|---|---|
| `PARAM name value` | Navngivet værdi; strenge kan indeholde mellemrum. Reelle værdier bruger seks decimaler i skriveren. |
| `WARN text` | Verifikationsadvarsel, der tælles og sendes til `onComment`. |
| `TOOL number name` | Værktøjsnummer i biblioteket, talt fra 1, og værktøjets navn. |
| `SECTION label` / `ENDSECTION` | Grænser for en operation. |
| `Rapid X i Y i Z i` | Absolut slutpunkt for ilgang. |
| `Feed X i Y i Z i F i` | Absolut slutpunkt for tilspændingsbevægelse og tilspænding. |
| `Plunge X i Y i Z i F i` | Absolut slutpunkt for indstikning samt tilspændingen. |
| `Arc CW` eller `Arc CCW`, efterfulgt af XYZ/F og to centerord | `I J` vælger XY, `I K` vælger XZ, `J K` vælger YZ. Centrene er absolutte, trods egenskabsnavnet `IJKIncrement`. |
| Bevægelsessuffiks `A i B i C i` | Kommanderede værktøjsvinkler. De placerer spidsen; de indebærer ikke korrektur for drejepunktet. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Fast cyklus. R er højden for tilbagekørsel, ENTRY er indkørselshøjden, Q er dybden pr. hak (peck), P er dvæletid i millisekunder, AT er kædens ankerpunkt. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Aktivér eller annullér korrektur ved den næste bevægelse. Uden WEAR er den efterfølgende bane maskindelens kontur; med WEAR er den banen for fræserens centrum. |
| `THREAD …` / `THREAD END` | Beskrivelse af en indbygget gevindskæringscyklus omkring eksplicitte gennemløb. De påkrævede ord er anført nedenfor. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Håndtering af maskindele; overførselsstationer tælles fra 1. |
| `PROBE i` | Anmodning om måletolerance. |
| `GUARD x y z F feed` | Beskyttet positionering af sonden med stop ved kontakt. |
| `TOUCH x y z EXPECT x y z F feed M index` | Sondens mål, forventet udløsningspunkt, tilspænding og måleindeks. Brug `-`, når der ikke skal måles. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementel tilbagetrækning fra en udløsning af sonden, forventet slutpunkt og tilspænding. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Resultat fra sonden: sæt nulpunktforskydning n (0–5), eller bekræft kun. Gentag AXIS-grupper for de målte akser. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Sektionens snitfuge, højder, forsinkelse, korrektur og tilspændingstilstand. Højder og forsinkelse, der ikke er angivet, hører under styringsenhedens automatik. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, eventuelt `PARENTid SMALLfactor` | Start en kontur; SMALL er en tilspændingsfaktor ganget med 1000. |
| `TORCH OFF Cid` | Afslut den samme kontur. Ingen ilgang er tilladt, mens der er tændt. |
| `MARK` | Ét mærke (et kørnerslag) ved afslutningen af den forrige bevægelsespost. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Højdelås for plasmabrænderen og navngivne signaler. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Headeren for en vandskæringssektion, før dens `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Åbn eller luk strålen for én kontur. |
| `START X i Y i Z i` / `END` | Ældre positionsmarkører, der forbruges uden et hook. |

Cyklustyperne er `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` og `FINEBORE`. Parseren accepterer også sammenskrevne eller adskilte nøgleord, såsom `X1000`, `X 1000`, `X:1000` eller `X=1000`. Gevindposter kræver `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; valgfrie flag er `ALT 1`, `REP 1`, `DIP 1` og `AIR 1` (cyklussens tilføring i ilgang sker i fri luft). LEAD er stigningen som decimalværdi i millimeter; ANGLE er i grader. De øvrige geometriord er i mikrometer. HAND er `right` eller `left`.

## Egenskaber, der er tilgængelige for hooks

`properties` (også `W`) indeholder akkumulerede parametre og den aktuelle records værdier. Test valgfrie værdier før brug. Manglende ord for drejeakser er fraværende, ikke nul. Træk `OriginX/Y/Z` fra absolutte positioner ved udskrivning i nulpunktforskydningen. Træk ikke nulpunktet fra inkrementer. Motoren anvender erklærede transformationer for WCS og maskinakser før hooks.

| Egenskaber | Betydning |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punktet før recorden og recordens slutpunkt, i mm. For en cyklus er XYZ centrum i XY og bunden i Z. |
| `A`, `B`, `C` | Valgfrie kommanderede vinkler i grader. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Absolut centerobjekt `{I,J}`, `{I,K}` eller `{J,K}`; plan `XY`, `XZ`, `YZ`; retning `CW` eller `CCW`. |
| `FeedRate` | Tilspænding i mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Værktøjets identitet og geometri. Hjørneradius medtages kun, når den er positiv. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; valgfrie anmodninger om `reverse` for spindlen; valgfrit `radial` arbejde med drevet værktøj. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indeks for nulpunktforskydningen eller ældre G-ord samt opspændingens nulpunkt i mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Råemnets grænser og svingradius ved drejning i mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Spejlvendte X/Y-bogstaver; WCS-drejning om Z (yaw) i grader; rotationstilstand `bake` eller `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Ønsket kølemiddel, handling ved sektionens afslutning og navnet på næste opspænding ved skift af opspænding. Uangivet kølemiddel betyder overskylning (flood); uangivet handling betyder, at der fortsættes. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Sektionens højder i mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitet og kommentarer; drejeværktøjets orientering 1–9 definerer også næsens kontrolpunkt for relevante sektioner med drejning. |
| `command` | Navn på bevægelses- eller livscyklushændelse. |
| `Advance`; `From`, `To`; `Tolerance` | Fremrykning ved ladning i mm, overførselsstationer, måletolerance i mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Side, radius i mm og `control` eller `wear`. |
| `CycleType`, `TappingMode` | Cyklussens hensigt; FLOATINGTAP bliver til `TAP` med `floating`, mens TAP bruger `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Cyklussens tilbagekørsels-/indkørselshøjder, dybden pr. trin (peck) i mm, dvæletid i sekunder, tilspænding; tilspændingen i ældre cyklusser kan være null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Tilspænding og laveste Z for den udfoldede kæde; sideforskydning ved finudboring. Disse kan være null, når de ikke er tilgængelige. |
| `LinearMovementIncludeOpts` | `{L:[1]}` for indstikninger. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Gevindcyklussens slutpunkt og mål. Vinkler er i grader, længder i mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Gevindcyklussens boolske værdier. En forudgående PARAM kan også angive ChipBreakDips. |
| `SetWorkOffset` | Destination for sondens resultat: **0-baseret**, 0–5 for G54–G59; -1 sætter ingen. Dette adskiller sig fra WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Det nominelle udløsningspunkt i mm for sondens berøring, tilspænding ved probning i mm/min og måleindeks (-1 for intet). Sondens overvågning bruger også Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Inkrementel frakørselsafstand i mm, når sonden trækkes tilbage. Dens EXPECT-punkt opdaterer motorens position. |
| `Axes` | Array med sondens resultater af `{Axis, Expected, Measures}`: aksebogstav, forventet koordinat i mm og måleindekser. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Snitfuge i mm; `control`/`computer`; valgfrie højder i mm og forsinkelse i sekunder; `auto`/`stated`; omvendt retning. Ryddes ved ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id for brænderens kontur, `outer`/`inner`/`open`, valgfri overordnet kontur og tilspændingsfaktor. |
| `EdmCondition`, `WireSide` | Id for trådbetingelsen og kommentaren `die`/`punch`. Trådbevægelser beskriver banen for trådens centrum. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Sænkgnistbetingelse, pickup i mm, type og radius for orbitalbevægelsen. Den nuværende postprocessor til sænkgnist afviser en orbitalbevægelse. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Konicitet i grader, forskydninger af den øvre trådføring i mm eller beskrivelse af 4-akset parring. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Konicitet med vinkelord: `angle`, `mitre`/`cone`, programmeret plan Z, vinkel med fortegn. Disse erstatter U/V, hvor det er relevant. |

## Globale variabler og hjælpefunktioner i preluden

`currentPosition` er positionen `{X,Y,Z}` før den aktuelle bevægelsesrecord. `program` indeholder `{number, numbered, comment}`; `programNumber` er det samme nummer. Standardnummeret er 1; standardkommentaren er tom. `programTools` er et array af `{number, name, diameter, kind}` til headere. `postOptions` indeholder værtens valg og de deklarerede indstillinger med deres endelige værdier. Brug `postOptions.Units` (`mm` som standard) til programmets enhed. Ved output i tommer skal du dividere længder og tilspændinger med 25.4 og skrive enhedstilstanden før bevægelse. `machine.units` beskriver maskinfilens egne enheder.

`machine` leverer navn/model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` og `safeRetractZ`. Maskintype og EDM-oplysninger medtages, når det er relevant. En ukendt højde for tilbagekørsel er null. Antag aldrig, at maskinens Z0 er sikker. RTCP-output kræver, at maskinen understøtter det geometrisk.

| Hjælpefunktion | Virkemåde |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Føj til en ventende linje. writeWord ignorerer null, undefined og tomme strenge. |
| `writeln(s)` | Føj til den ventende linje, og udskriv den, hvis den ikke er tom. |
| `writeBlock(...parts)` | Udskriv en ventende linje, saml ikke-tomme dele med mellemrum, og udsend en blok. |
| `writeAddress(letter, value, dp)` | Tilføj et bogstav og et formateret tal; ignorerer null/undefined-værdier. Den tilføjer ikke et mellemrum. |
| `writeComment(s)` | Udsend parenteser; erstat indlejrede parenteser og kontroltegn med mellemrum. |
| `writeBlankLine()`; `linesWritten()` | Udsend en tom linje; udskriv den ventende linje, og returnér antallet af outputlinjer. |
| `getProperty(k)`; `setProperty(k,v)` | Læs eller ændr det aktuelle properties-objekt. |
| `message(s)` | Tilføj en advarsel. Den udsender ingen NC-tekst og blokerer for, at appen skriver. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Faste decimaler, hvor efterstillede nuller fjernes; 3 decimaler som standard. Ugyldige tal bliver til `"0"`; validér først. Disse konverterer ikke enheder. |
| `formatFeed(v)` | Afrund en positiv, endelig tilspænding til et heltal; ugyldige eller ikke-positive værdier bliver til `"0"`. |
| `setLanguageVersion(v)` | Accepteres og ignoreres. |
| `explain(...words)` | Forklarende kommentar eller tom tekst, når Explain er slået fra. Accepterer også ét array. Postprocessoren skal tilføje den. |
| `rotaryRate(letter)` | Grænsen for tilspænding på maskinens drejeakse, ellers grænsen for ilgang, i grader/min; 0, når den ikke er angivet. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Begræns tilspændingen ud fra den lineære længde i mm og `[degrees, degrees/min]`-par. Tilstanden er `composite` eller `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Returnér `{feed,capped}` eller `{refuse:text}` for den postprocesserede geometri. prev indeholder de tidligere vinkler; trin og nulpunkt beskriver afrundingen af output. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Aflæs den afrundede tilspænding i mm/min; dan et begrænset F-ord med forsigtig afrunding, eller tom tekst, hvis værdien er under det brugbare minimum. |

Motoren ejer outputbufferen `OUT`, den ventende `LINE` og advarselsarrayet `MESSAGES`. Brug hjælpefunktionerne i stedet for at ændre disse buffere direkte. Som standard gengiver `onComment` teksten. Standardhooks for emnet skriver kommentarer; som standard skriver `onProbe` tolerancen som en kommentar. Disse standarder implementerer ikke en fremfører, en stationsoverførsel eller en måleprotokol.

Vær ikke afhængig af tid eller tilfældighed. Ens input skal give ens output. Hooks har begrænsede budgetter for løkker, rekursion, stak og output. Overskridelse af en grænse er en fejl, ikke en tilladelse til at udgive et delvist program.

## Afvisninger: årsag og rettelse

Appen kontrollerer dokumentet, før den kører en postprocessor. Den afviser også enhver advarsel fra motoren. Ved en afvisning lader den en eksisterende outputfil være uændret. Det selvstændige værktøj håndterer advarsler anderledes, som beskrevet nedenfor. Meddelelser kan indeholde navnet på operationen, opspændingen, maskinen eller postprocessoren før teksten i denne tabel. Læs disse navne for at finde den berørte indstilling.

| Meddelelsestekst eller kendetegnende ord | Årsag og rettelse |
|---|---|
| `no operations to post` / `every operation is suppressed` | Opret en operation, eller medtag en i programmet. |
| `fix the tool before posting` | Manglende eller uegnet værktøj. Vælg et gyldigt værktøj før generering. |
| `no toolpath yet - generate it first` | Generér den nævnte operation. |
| `inputs moved since generation - regenerate before posting` | Et input er ændret. Regenerér og verificér operationen. |
| `post blocked -` efterfulgt af verifikationsproblemer | Ret det nævnte problem med overskæring, kollision, grænse, emneopspænding, gennemgang eller opspænding. Se [Sådan læses en afvisning](@/guide/reference/refusals.md). |
| Maskintype og postprocessor passer ikke sammen; `serves` | Vælg en postprocessor til den faktiske maskintype. En brugerdefineret postprocessor skal angive de typer, den implementerer. |
| Programenhed / `programUnits` | Vælg en understøttet programenhed eller en testet postprocessor til den enhed. |
| `EndUnits` / `endUnits` | Fjern den ønskede ændring af enhed ved afslutningen, eller brug en postprocessor, der implementerer den. |
| `Explain G-code is on` | Slå Explain fra, eller implementér en understøttet kommentarform. Ret en ugyldig commentMax eller forklaringstabel. |
| `does not declare coolantModes` | Brug Flood eller en postprocessor, der læser det ønskede kølemiddel. En manglende kølemiddelkode for maskinen skal også rettes. |
| `does not declare afterModes` | Brug Continue, vælg en passende tilstand under Between setups (mellem opspændinger), eller brug en postprocessor, der skriver det krævede stop/home. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` eller `millSpindleReverse` | Postprocessoren kan ikke udtrykke den ønskede funktion for spindel/gevind. Vælg en testet postprocessor, der understøtter den; tilføj ikke blot et flag. |
| `floatingTapping is not declared` / forskydning eller understøttelse ved finudboring | Brug en postprocessor, der implementerer den pågældende cyklus. Ved finudboring skal du verificere den genererede sideforskydning. Fanuc-postprocessoren skriver kun `G76` med `Q`, når maskinfilen angiver `spindle.orientation: true` og `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` eller `-Y`, sådan som styringens parameter nr. 5101 fastsætter det), og operationens forskydning ligger i den retning. |
| `does not declare tapChipBreak` | Brug Fanuc-postprocessoren med indstillingen **Rigid tap M29 before G84** slået til, eller vælg den almindelige gevindskæringscyklus. Tilføj ikke blot flaget: styringen skal holde spindlen og tilspændingen synkroniseret, mens snittappen kører ud. |
| `work offset … is not a work offset number` | Angiv en nulpunktsforskydning som et heltal fra 1 til 1000, inden for postprocessorens grænse. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Vælg en nulpunktsforskydning, som styringen/postprocessoren understøtter, eller brug en postprocessor, der understøtter den. |
| `axisInversion` / `probeAxisInversion` / afvisning på grund af inverteret akse | Brug en postprocessor, der er testet til den faktiske aksekonfiguration. Ret en ikke-understøttet definition af maskinakser. |
| `WcsRotation Control` / `wcsRotation` | Brug Bake into XY eller en understøttet styring og postprocessor. Rotation i styringen kan ikke kombineres med inverterede akser. |
| `on a rotated work offset is not supported` | Brug en opspænding uden rotation til den nævnte funktion: probning, EDM, gevindskæring, drevet værktøj, drejeakse eller buer uden for XY. |
| `does not define onRadiusCompensation` | Brug computerkorrektur, eller implementér styringens korrekturhooks og sikre ind- og udkørselsbevægelser. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` eller `onProbeResult` | Brug en postprocessor med den krævede beskyttede probningsprotokol. En almindelig bevægelse med tilspænding er ikke en sikker erstatning. |
| `wireEdm` / `does not serve a sinker EDM` | Vælg den korrekte EDM-postprocessor, og angiv dens data for maskinens betingelser/koder. |
| Advarsel om brænder/header/kontur | Ret inputdatastrømmen: én header, matchende ON/OFF-id'er, ingen ilgang, mens brænderen er tændt, og ingen tændt brænder ved slutningen af en sektion eller af programmet. Implementér begge brænderhooks. |
| `post blocked - … warning(s)` | Undersøg hver advarsel, herunder WARN i strømmen og message-kald fra scriptet. Ret årsagen, og kør postprocessoren igen. |
| `post engine:` / scriptfejl / fortolkningsfejl | Ret den nævnte kildelinje, inputrecord, indstilling eller maskindata. |
| `post output line limit exceeded` / grænse for løkker eller rekursion | Fjern løbsk ekspansion eller rekursion. Brug ikke et delvist output. |

Postprocessorer kan også afvise styringsspecifikke grænser: spindelomdrejningstal, sikker tilbagekørsel, sikkerhedsafstand, tilspænding i faste cyklusser, understøttelse af gevindskæring eller EDM-betingelse. Brug det nævnte forhold til at rette maskinen eller operationen. Bevar afvisningen, så længe styringens adfærd ikke er bekræftet.

## Kør en postprocessor alene

Fra et checkout af kildekoden kan du nøjes med at bygge det selvstændige værktøj:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Installerede builds kan kalde `post` direkte (`post.exe` på Windows). Tilføj `--machine path/to/machine.mch` for at angive oplysninger om maskinen. Tilføj `--option key=value`, som kan gentages, for deklarerede indstillinger; værktøjet validerer nøgle, type og interval. `--units` accepterer kun `mm` eller `inch`. `--program <n>` angiver O-ordets programnummer (1 til 99999), og `--comment <text>` programkommentaren på O-ordets linje. For eksempel giver `--option airTest=true` et lufttestprogram til Haas. De tre positionsbestemte stier er altid script, inputstrøm, outputprogram.

Læs `example.nc`, advarselslisten og `trace.txt`. En sporingsblok angiver inputrecorden og de linjer, den har produceret. En filtreret record viser `(no output)`; header- og slutblokke har intet recordindeks. JavaScript-diagnostik identificerer `user.cps` med 1-baserede kildepositioner.

**Dette værktøj kører ikke dokumentets verifikationskontrol.** Det skriver output og melder succes, også når motoren rapporterer advarsler. Der er én undtagelse: Når `onCommand` har filtreret en record fra, skriver værktøjet intet program og melder fejl. `--allow-swallowed` skriver det ufuldstændige program; en slugt bevægelse bliver stadig stående ved det sidst skrevne punkt, og en slugt cyklus starter stadig ved hullet. Advarsler går til stderr, eller til `--log` når den er angivet, også ved denne fejl, og sporingen skrives også. En log skrives kun, når der er advarsler, så en gammel log kan være forældet; brug nye stier til hver kørsel. Fejl i parsing, script, indstillinger og filer melder fejl. Værktøjet skriver programmet, loggen og sporingen til en midlertidig fil ved siden af målfilen og omdøber den derefter oven i målfilen. Hvis en skrivning mislykkes, nævner fejlen filen, og et program, der allerede lå på den sti, forbliver, som det var: Der efterlades ikke et halvt skrevet program under dets navn. Send ikke dette fejlfindingsoutput til en maskine som et verificeret program.

## Lille komplet eksempel

Denne postprocessor laver en tekstsporing, ikke kørbar G-kode. Den afviser bevidst andre bevægelsestyper, så en ikke-understøttet record forbliver synlig. Gem den som `example.cps`:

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

Gem dette som `example.cnc`, og kør kommandoen ovenfor:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Outputtet er præcis disse fire linjer, som hver slutter med et linjeskift:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
