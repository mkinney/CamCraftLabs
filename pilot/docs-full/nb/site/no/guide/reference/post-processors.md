+++
title = "API for postprosessorer"
description = "Manifestet, krokene, oppføringene, hjelpefunksjonene og arbeidsflyten for feilsøking i .cps."
weight = 8
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

En CamCraft-postprosessor er en vanlig JavaScript-fil med filtypen `.cps`. Motoren evaluerer den én gang og kaller deretter krokene i den for hver inndatapost. Det finnes ingen importer, filsystemkall eller tilkoblinger til styringen. Bruk denne referansen til å undersøke en postprosessor som er lastet inn med **Load post (.cps)**.

Denne siden beskriver CamCrafts eget format. Kildene er `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` og `crates/post/src/post/`. Koden definerer den gjeldende oppførselen.

## Manifest

Angi manifestverdiene på øverste nivå, før krokene. Boolske funksjonsflagg må være `true`. Sett et flagg først etter at postprosessoren har implementert og testet den oppførselen. En erklæring implementerer ikke støtte i styringen.

| Egenskap | Verdi og formål |
|---|---|
| `description` | Lesbart navn på postprosessoren, brukes også i avvisninger. |
| `vendor` | Tekst om forfatter eller leverandør. Nye postprosessorer i prosjektet bruker `"Camcraft"`. |
| `legal` | Juridisk tekst eller tekst om opphav. |
| `certificationLevel` | Beskrivende metadata om kompatibilitet; de sertifiserer ikke maskinsikkerheten. |
| `minimumRevision` | Beskrivende metadata om revisjon; de velger ikke motorens semantikk. |
| `extension` | Filendelse for utdata, for eksempel `"nc"`, for filnavn som genereres av appen. Den frittstående CLI-en bruker den eksplisitte banen for utdata. |
| `setCodePage` | Tilordning av kompatibilitetsmetadata som brukes av eksisterende postprosessorer; den konfigurerer ikke noen enkoder for utdata. |
| `capabilities` | Numerisk maske: 1 for fresing, 2 for dreiing. Appen bruker den til å vurdere hvilken spindel postprosessoren driver. |
| `serves` | Streng eller matrise med maskintype: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Innebygde postprosessorer har også en identitet i registeret. |
| `programUnits` | Programenheter som støttes, vanligvis `"mm inch"` eller `"mm"`. En forespørsel om tommer krever `inch`. |
| `endUnits` | Enhetsord, for eksempel `"G20 G21"` eller `"G700 G710"`; `"note"` gir støtte for en merknad i stedet. Påkrevd for alternativet EndUnits. |
| `coolantModes` | Leser `Coolant` og skriver maskinens kode for den valgte kjølevæsken. Uten den avvises forespørsler om annet enn flomkjøling. |
| `afterModes` | Implementerer `AfterOperation`, inkludert forespurte stopp eller bevegelser til hjemmeposisjon og stopp ved bytte av oppspenning. |
| `liveTooling` | Implementerer radial bearbeiding med drevne verktøy med C-vinkler på spindelen. |
| `partInSpindle` | Skriver en del-i-spindel-seksjon på en fresemaskin: emnets `G43 H`, bordstasjonens nullpunktsforflytning og `M3` eller `M4`, uten verktøyskift, og X som radius. |
| `axisInversion` | Implementerer motorens speilede X/Y-strøm, inkludert endringer av buer og korrigering. Kreves også for vending av WCS. |
| `probeAxisInversion` | Implementerer verifisert probing på speilede maskinakser. |
| `threadHands` | Leser `SpindleDirection` og skriver spindelretningen som trengs for gjengeretningen. |
| `workOffsetIndex` | Mottar `WorkOffset` som et tall som starter på 1. Uten den kommer forskyvningene 1–6 inn som `G54`–`G59`. |
| `workOffsetMax` | Høyeste forskyvningsnummer som støttes; standard er 6. En gyldig erklæring er et heltall fra 1 til 1000. |
| `failOnWarning` | `true` avviser hele programmet hvis motoren eller skriptet rapporterer en advarsel. |
| `continuousThreading` | Implementerer sponbrytingsdykk som én synkronisert kjede. Håndboken for styringen må angi støtte for synkronisering over påfølgende blokker. |
| `taperThreading` | Leser `TaperThread` og gjengens `Taper` (diameterendring per lengde langs gjengen) og skriver en konisk gjenge med styringens ord for konisk gjenge (`G32 X Z F`-passeringer, eller `R`-ordet i `G76`, i Fanuc-postprosessoren for dreiebenk). Uten den avvises en konisk gjenge; den postprosesseres aldri som sylindrisk. |
| `rotariesBeforeTraverse` | `true` angir at skriptet dreier roteringsaksene til stillingen for hver seksjon på sikker Z før den første X/Y-forflytningen. Kontrollen av første forflytning leser da arbeidsstykket i bearbeidingens egen stilling. Uten den leser kontrollen alle stillinger som det forrige programmet kan etterlate. En brukers eget skript som erklærer den, får en merknad på banen. |
| `uprightReturn` | `true` angir at skriptet gjør retur til en sikker høyde og dreier roteringsaksene til null i starten av hver seksjon som følger etter en skråstilt seksjon, før den første X/Y-forflytningen. Uten den avviser motoren en seksjon som starter uten angitt vinkel etter en seksjon som etterlot en roteringsakse utenfor null, og meldingen nevner seksjonen ved navn. |
| `uprightReturnModel` | Navnet på maskinmodellen som `uprightReturn` gjelder for, for et skript som skriver en roteringsakse bare på én maskinmodell, for eksempel `"FluidNC 4-axis"`. På alle andre maskiner leser motoren skriptet som et skript som ikke erklærer `uprightReturn`. Uten den gjelder erklæringen på alle maskiner. |
| `traverseAtAxisTop` | `true` angir at skriptet i hver seksjon kjører verktøyaksen i retur til toppen av vandringen, stopper slik at operatøren kan kontrollere spisshøyden og X/Y-banen, utfører den første X/Y-forflytningen på denne toppen og deretter går ned til den programmerte starten i kolonnen over startpunktet. Ved postprosessering sammenligner kontrollen av første forflytning da sikkerhetshøyden med toppen av emnet og med fiksturene bare i denne kolonnen. Uten den sammenligner kontrollen sikkerhetshøyden med hver fikstur i oppspenningen. Denne erklæringen godtas bare fra en medfølgende postprosessor: en brukers eget skript leses uten den. Postprosessoren for Heidenhain Klartext setter den. |
| `manualToolChange` | En liste over modusene for manuelt verktøyskift der skriptet skriver et stopp, slik at operatøren kan kontrollere hvert verktøyskift, for eksempel `["manual-retract-top"]`. Modusene er de samme som i maskinens `tooling.tool_change`: `manual` og `manual-retract-top`. Hvis maskinen angir en manuell modus som skriptet ikke har i listen, avviser motoren før noen krok kjøres, og meldingen navngir postprosessoren og maskinen. Et skript som har en modus i listen, kan også avvise enhver maskin som stoppsekvensen ikke er kontrollert på, fordi returen og stoppet avhenger av maskinparametere. |
| `trunnionInverseKinematics` | `true` angir at skriptet postprosesserer en simultan 5-akset seksjon på en AC-maskin av typen bord/bord uten RTCP (`controller.rtcp: false`). Motoren løser hver blokk til maskinens `X Y Z A C` (B er 0) og gir hver blokk med mating den inverse tidsmatingen som `InverseTimeFeed` (min^-1, for G93; uten verdi, altså JavaScript-verdien «null» og ikke tallet null, i en hurtiggang og i den første posisjoneringsblokken). `FeedRate` beholder mm/min. Motoren avviser følgende og nevner det ved navn: en bue, en fast syklus, verktøyradiuskorrigering, en oppføring for probing, gjenging, brenner eller stråle, ufullstendig vuggegeometri og en beregnet stilling utenfor den angitte lineære vandringen. Uten den får skriptet strømmen uendret. |
| `trunnionDatum` | `true` angir at skriptet leser vuggemonteringen i oppspenningen (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, hver `X Y Z` i mm) og skriver hver blokk i seksjonen fra dette arbeidsnullpunktet. En PARAM som mangler, beholder standardverdien: `A.pivot` i maskinfilen, en delforskyvning lik null, nullpunktet i sentrum av C-platen. Uten den avviser motoren en seksjon som angir en av de tre, og meldingen nevner den ved navn. Unntaket er en simultan seksjon som postprosesseres av behandlingstrinnet `trunnionInverseKinematics` i motoren. |
| `lineEnding` | `"lf"` (standard) eller `"crlf"`: avslutningen på hver programlinje. Motoren leser den etter `onClose`, slik at `onOpen` kan sette den fra et erklært alternativ. Andre verdier avvises, og meldingen nevner dem ved navn. |
| `linearizeArcs` | `true` skriver hver buepost som rette korder gjennom `onLinear`, for en styring uten G2/G3. Kordens pilhøyde er `chordTolerance` (mm, 0.01 når den ikke er angitt). Motoren leser begge etter `onOpen`; en `chordTolerance` som ikke er et positivt tall, avvises, og meldingen nevner den ved navn. |
| `explains` | `"paren"` eller `"semi"`. Postprosessoren må føye `explain(...)` til blokkene sine. |
| `commentMax` | Største lengde på en forklarende kommentar, skilletegn medregnet; standard er 60. Den må være et heltall fra 8 til 255 når Explain er på. |
| `explainWords` | Valgfrie betydninger i dialekten: tekst, `""` for å utelate en betydning, eller `{said: "...", takes: "S"}` for å ta med et verdiord. |
| `explainTool` | `"station-offset"` for verktøyord på dreiebenk, for eksempel T0101; ellers brukes den felles tolkningen av verktøy. |
| `declaredOptions` | Typede alternativer som vises av vertsprogrammet og godtas gjennom CLI, MCP og skript. Se nedenfor. |
| `wireEdm` | Implementerer trådseksjoner, inkludert EDM-skjæredataene (gnistinnstillingene) for dem. |
| `floatingTapping` | Implementerer gjenging med flytende holder når det er eksplisitt forespurt. Den endrer ikke stiv gjenging til flytende gjenging. |
| `tapChipBreak` | Skriver det trinnvise steget i en gjenging med sponbryting (en gjengesyklus med `Q` over null) i en syklus som holder spindelen og matingen synkronisert, eller avviser den med en melding som navngir den. Uten den avvises gjenging med sponbryting. Bare Fanuc-postprosessoren setter den: `Q` på `G84` etter `M29 S`, med alternativet **Rigid tap M29 before G84** slått på. |
| `fineBoring` | Implementerer en finboringssyklus med den målte sideforflytningen. |
| `millSpindleReverse` | Implementerer M04 for et verktøy for fresing med venstreskjær. |
| `leftHandTapping` | Leser `TapHand left` og skriver en syklus for venstregjenging (G74 under M04 i Haas-postprosessoren). Uten den avvises en venstregjengetapp. |
| `wcsRotation` | Implementerer WCS-rotasjon på styringssiden. Maskinen må også oppgi støtte for koordinatrotasjon. |
| `toolChangeMacros` | Valgfrie NC-strenger `{before: "...", after: "..."}` rundt det første verktøyskiftet og hvert nye verktøynummer. Gjentatte verktøynummer kaller fortsatt hook-funksjonen. |

Definer `workOffsetName(n)` for å vise styringens navn på den indekserte forskyvningen `n` i brukergrensesnittet. Det er en hjelpefunksjon for visning, ikke en hook-funksjon for bevegelse. En oppspenning med delen i spindelen legger ut hver seksjon på nullpunktsforflytningen til bordstasjonen for verktøyet sitt, ikke på plassen for nullpunktsforflytning i oppspenningen. Avvisningen av en dreid nullpunktsforflytning navngir dette stasjonsordet. NC-simuleringen gjør det samme for en aktiv oppspenning med delen i spindelen: et program som oppgir et stasjonsord, avvises med en melding som navngir det (ordet, bordverktøyet og oppspenningen, og et origo oppgitt av den som kaller, opphever ikke avvisningen), og et ord som ingen stasjon i bruk oppgir, avvises som et avvik med en melding som navngir stasjonsordene. Postprosessoren legger en slik seksjon på XZ-meridianen og speiler en `+X`-stasjon, som simuleringsrammen ikke kan invertere. Den genererte G-koden endres ikke. En dreid nullpunktsforflytning i en oppspenning med delen i spindelen avvises med begrunnelse: bordstasjonsseksjonen er delens posisjon sett fra verktøyet på bordet, og den har ingen WCS-rotasjon. NC-simuleringen avviser også et dreid WCS, fordi den bare avbilder et rettvinklet WCS (et origo og et aksefortegn, ingen rotasjon).

En `serves` som ikke er deklarert, slipper ikke inn plasma- eller EDM-arbeid. På andre maskiner kontrollerer appen også om postprosessoren bruker en dialekt for fresing eller dreiing.

Hvert element i `declaredOptions` har en `type` og en tilsvarende `default`. Typene er `boolean`, `integer`, `number`, `string` og `enum`. Valgfrie felt er `title`, `description`, `group`, `min` og `max`. En enum krever `choices` som ikke er tom: strenger eller `{id, title}`-objekter. For eksempel: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprosessoren leser den oppløste verdien som `postOptions.pauses`. Vertens alternativnavn, inkludert `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` og `BetweenSetups`, er reservert.

## Rekkefølgen på hook-funksjonene og argumentene deres

Initialiseringen laster inn skriptet, validerer alternativene og de støttede koordinattransformasjonene, og publiserer deretter `machine`, `program`, `programTools` og `postOptions`. Den kaller `onOpen()` én gang. Deretter behandles oppføringene i strømmens rekkefølge. Tabellen beskriver hendelser, den er ikke et krav om å kalle hver rad. `onClose()` kjøres én gang etter den siste oppføringen.

| Hendelse | Hook-funksjoner og argumenter |
|---|---|
| Programstart | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. En `SpindleSpeed`-parameter kaller deretter `onSpindleSpeed()` uten argumenter. |
| `TOOL` | `onToolChange(number, name)`, innenfor eventuelle makroer for verktøyskift. |
| Seksjonsgrenser | `onSection()` og `onSectionEnd()`. Etiketten er ikke et argument. |
| Bevegelse | Først `onCommand(name)`: `Rapid`, `Linear` eller `Circular`; deretter `onRapid()`, `onLinear()` eller `onCircular()`. En nedstikksbevegelse bruker `onPlunge()` hvis den er definert, ellers `onLinear()`. |
| Syklus | `onCommand("Drilling")`, deretter `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` ved positiv forsinkelse, og `onCycleEnd()`. |
| Advarsel | `onComment(text)`. Den telles fortsatt som en advarsel selv om hook-funksjonen ikke skriver ut noe. |
| Korrigering | `onRadiusCompensation(side)` der siden er `left`, `right` eller `off`. |
| Grenser for gjengesyklusen (start og slutt) | `onThreadCycle()` og `onThreadCycleEnd()`. De eksplisitte bevegelsespasseringene følger fortsatt; en postprosessor med innebygd syklus må selv filtrere bort disse passeringene. |
| Håndtering av del | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Forespørsel om måling | `onProbe()`. Dette er atskilt fra probebevegelsene. |
| Probebevegelse og resultat | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plasmaheader og brenner | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Merke | `onMark()`: ett merke i punktet der den siste bevegelsesoppføringen sluttet, under en `PLASMA`-header som oppgir `MARK<ms>`. `properties.MarkDwell` er tiden i sekunder. `properties.MarkHead` er `torch` eller `marker`; for `marker` gir `machine.markingHead` verdiene `dx`, `dy` (mm), `on` og `off`, eller er `null` når maskinfilen ikke oppgir noe markeringshode. Motoren avviser en `MARK` når skriptet ikke har noen `onMark`, når ingen header oppgir forsinkelsen, eller når brenneren er tent. |
| THC-lås for plasma | `onThcOff()` starter låsen av høydekontrollen før den første bevegelsen. `onThcOn()` avslutter låsen etter den siste bevegelsen. Ingen av de to hook-funksjonene tar argumenter. |
| Forsinkelse med plasmabrenner | `onTorchDwell(seconds)`: den tente brenneren står stille i `seconds` (0.001 til 60) i punktet der den siste bevegelsesoppføringen sluttet – hjørneregelens forsinkelse i et skarpt hjørne. Motoren avviser en `DWELL` når skriptet ikke har noen `onTorchDwell`, eller når ingen brenner er tent. |
| Navngitt plasmasignal | `onSignalOn()` starter signalet før den første bevegelsen. `onSignalOff()` avslutter det etter den siste bevegelsen. Ingen av de to hook-funksjonene tar argumenter; navnet står i `properties.Signal`. |
| Vannjetstråle | `onJetOn()` og `onJetOff()`: strålen åpnes før neste bevegelsesoppføring og lukkes etter den forrige, under seksjonens `WATERJET`-header. |
| Programslutt | `onClose()` |

Bare selve verdien `false` fra `onCommand` filtrerer bort den bevegelsen eller syklusen. Motoren teller oppføringene som er filtrert bort, og viser dem i sporingen. En bortfiltrert bevegelse flytter ikke motorens posisjon: neste oppføring starter i det siste punktet som programmet skrev. En bortfiltrert syklus starter likevel neste kjede i hullet (X, Y, R). Et program med en bortfiltrert oppføring er ufullstendig. Appen avviser det og skriver ingen fil; avvisningen oppgir antallet og hver `message()` fra postprosessoren. Verktøyet `post` avviser det også, med mindre du angir `--allow-swallowed`. Livssyklusens hook-funksjoner, inkludert probe- og brennerhendelser, går utenom `onCommand`. De fleste hook-funksjonene kan utelates, men motoren avviser manglende hook-funksjoner for korrigering, beskyttet probing eller styring av brenneren når slike oppføringer forekommer. THC-låser og navngitte signaler krever begge hook-funksjonene i paret og en tent brenner. Annen oppførsel som ikke støttes, må kalle `message()` med en tydelig årsak.

## Inndataoppføringer

Strømmen `.cnc` starter med `; HSMW-CNC v1`. Uten denne headeren godtar tolkeren det eldre formatet `.cl`. Geometrien bruker heltall i mikrometer; matehastigheter bruker mm/min multiplisert med 1000; ord for roteringsakser bruker tusendels grader. Hook-funksjonene mottar millimeter, mm/min, grader og sekunder. Tolkeren normaliserer eldre syklusmarkører til programrekkefølge før den tildeler oppføringsindekser for sporingen.

| Oppføring | Innhold |
|---|---|
| `PARAM name value` | Navngitt verdi; strenger kan inneholde mellomrom. Skrivemodulen bruker seks desimaler for reelle tall. |
| `WARN text` | Verifikasjonsadvarsel, som telles og sendes til `onComment`. |
| `TOOL number name` | Verktøynummer i biblioteket, regnet fra 1, og verktøyets navn. |
| `SECTION label` / `ENDSECTION` | Operasjonsgrenser. |
| `Rapid X i Y i Z i` | Absolutt endepunkt for hurtiggang. |
| `Feed X i Y i Z i F i` | Absolutt endepunkt for mating og matehastighet. |
| `Plunge X i Y i Z i F i` | Absolutt endepunkt for nedstikk og matehastighet. |
| `Arc CW` eller `Arc CCW`, etterfulgt av XYZ/F og to senterord | `I J` velger XY, `I K` velger XZ, `J K` velger YZ. Sentrene er absolutte, til tross for egenskapsnavnet `IJKIncrement`. |
| Bevegelsessuffikset `A i B i C i` | Kommanderte verktøyvinkler. Disse bestemmer hvor spissen er; de innebærer ikke korrigering for dreiepunktet. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Fast syklus. R er returhøyden, ENTRY innkjøringshøyden, Q det trinnvise boresteget, P forsinkelsen i millisekunder, AT kjedens ankerpunkt. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Slår på eller opphever korrigeringen ved neste bevegelse. Uten WEAR er den påfølgende banen delens kontur; med WEAR (slitasje) er den banen til freserens sentrum. |
| `THREAD …` / `THREAD END` | Beskrivelse av en innebygd gjengesyklus rundt de eksplisitte passeringene. De påkrevde ordene er oppført nedenfor. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Håndtering av del; overføringsstasjonene nummereres fra 1. |
| `PROBE i` | Forespørsel om måletoleranse. |
| `GUARD x y z F feed` | Beskyttet posisjonering av touch-proben som stopper ved kontakt. |
| `TOUCH x y z EXPECT x y z F feed M index` | Touch-probens mål, forventet utløsningspunkt, matehastighet og måleindeks. Bruk `-` for ingen måling. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementell tilbaketrekking etter at touch-proben er utløst, forventet endepunkt og matehastighet. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Resultat fra touch-proben: sett forskyvning n (0–5) eller bare bekreft. Gjenta AXIS-gruppene for hver målte akse. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Seksjonens snittbredde (kerf), høyder, forsinkelsestid, korrigering og matemodus. Høyder og forsinkelsestid som ikke er oppgitt, overlates til styringens automatikk. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, eventuelt `PARENTid SMALLfactor` | Starter en kontur; SMALL er en matehastighetsfaktor multiplisert med 1000. |
| `TORCH OFF Cid` | Avslutter den samme konturen. Hurtiggang er ikke tillatt mens brenneren er tent. |
| `MARK` | Ett merke (et kjørnerslag) ved slutten av forrige bevegelsesoppføring. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Høydelås for plasmabrenneren og navngitte signaler. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Headeren til en vannjetseksjon, foran seksjonens `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Åpner eller lukker strålen for én kontur. |
| `START X i Y i Z i` / `END` | Eldre posisjonsmarkører, som leses uten noen hook-funksjon. |

Syklustypene er `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` og `FINEBORE`. Tolkeren godtar også nøkkelord skrevet sammen med eller atskilt fra verdien, som `X1000`, `X 1000`, `X:1000` eller `X=1000`. Gjengeoppføringer krever `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; valgfrie flagg er `ALT 1`, `REP 1`, `DIP 1` og `AIR 1` (syklusens tilførsel i hurtiggang går klar av materialet). LEAD er en desimalverdi i millimeter; ANGLE er i grader. De andre geometriordene er i mikrometer. HAND er `right` eller `left`.

## Egenskaper som hook-funksjonene har tilgang til

`properties` (også `W`) inneholder de akkumulerte parameterne og verdiene i den gjeldende oppføringen. Test valgfrie verdier før bruk. Ord for roteringsakser som mangler, er fraværende, ikke null. Trekk `OriginX/Y/Z` fra absolutte posisjoner for utdata med nullpunktsforflytning. Ikke trekk origo fra inkrementer. Motoren bruker de deklarerte transformasjonene for WCS og maskinakser før hook-funksjonene kalles.

| Egenskaper | Betydning |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punktet før oppføringen og oppføringens endepunkt, i mm. For en syklus er XYZ senteret i XY og bunnen i Z. |
| `A`, `B`, `C` | Valgfrie kommanderte vinkler i grader. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Absolutt senterobjekt `{I,J}`, `{I,K}` eller `{J,K}`; plan `XY`, `XZ`, `YZ`; retning `CW` eller `CCW`. |
| `FeedRate` | Matehastighet i mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Verktøyets identitet og geometri. Hjørneradiusen tas bare med når den er positiv. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; valgfrie `reverse`-forespørsler for spindelen; valgfritt `radial` arbeid med drevet verktøy. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Indeks for forskyvningen eller eldre G-ord, og origo for oppspenningen i mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Emnets grenser og sveiperadius ved dreiing i mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Bokstavene for snudde X/Y-akser; WCS-ens girvinkel (yaw) i grader; rotasjonsmodus `bake` eller `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Forespørsel om kjølevæske, handling ved seksjonsslutt og navnet på neste oppspenning ved bytte av oppspenning. Uoppgitt kjølevæske betyr flom; uoppgitt handling betyr fortsett. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Seksjonens høyder i mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitet og kommentarer; dreiebenkorienteringen 1–9 definerer også kontrollpunktet på verktøynesen for de seksjonene for dreiing der det gjelder. |
| `command` | Navn på bevegelses- eller livssyklushendelsen. |
| `Advance`; `From`, `To`; `Tolerance` | Fremføring ved lasting i mm, overføringsstasjoner, måletoleranse i mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Side, radius i mm og `control` eller `wear`. |
| `CycleType`, `TappingMode` | Syklusens hensikt; FLOATINGTAP blir til `TAP` med `floating`, mens TAP bruker `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Syklusens retur- og innkjøringshøyder, peck i mm, forsinkelse i sekunder, matehastighet; matehastigheten i eldre sykluser kan være uten verdi (JavaScript-verdien «null», ikke tallet null). |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Matehastighet og laveste Z for den utvidede kjeden; sideforskyvning ved finboring. Disse kan være uten verdi (JavaScript-verdien «null», ikke tallet null) når de ikke er tilgjengelige. |
| `LinearMovementIncludeOpts` | `{L:[1]}` for innstikk. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Gjengesyklusens endepunkt og dimensjoner. Vinkler er i grader, lengder i mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Boolske verdier for gjengesyklusen. En foregående PARAM kan også angi ChipBreakDips. |
| `SetWorkOffset` | Målet for touch-probe-resultatet: **0-basert**, 0–5 for G54–G59; -1 setter ingen. Dette er forskjellig fra WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Nominelt utløsningspunkt i mm for touch-probens berøring, matehastighet for probing i mm/min og måleindeks (-1 for ingen). Touch-probe-vakten bruker også Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Inkrementell tilbaketrekking i mm når touch-proben går tilbake. EXPECT-punktet oppdaterer motorens posisjon. |
| `Axes` | Touch-probe-resultatets array av `{Axis, Expected, Measures}`: aksebokstav, forventet koordinat i mm og måleindekser. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Snittbredde i mm; `control`/`computer`; valgfrie høyder i mm og forsinkelse i sekunder; `auto`/`stated`; omvendt retning. Nullstilles ved ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | ID for brennerens kontur, `outer`/`inner`/`open`, valgfri overordnet kontur og matehastighetsfaktor. |
| `EdmCondition`, `WireSide` | ID for trådbetingelsen og kommentaren `die`/`punch`. Trådbevegelser beskriver banen til trådens senter. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Betingelse for senkgnisting, pickup i mm, orbittype og radius. Den nåværende postprosessoren for senkgnisting avviser orbit. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Konisk vinkel i grader, forskyvninger for øvre trådfører i mm eller beskrivelse av paringen for 4 akser. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Konisk skjæring med vinkelord: `angle`, `mitre`/`cone`, programmert plan i Z, vinkel med fortegn. Disse erstatter U/V der det er aktuelt. |

## Globale verdier og hjelpefunksjoner i preluden

`currentPosition` er posisjonen `{X,Y,Z}` før den gjeldende bevegelsesoppføringen. `program` inneholder `{number, numbered, comment}`; `programNumber` er det samme nummeret. Standardnummeret er 1; standardkommentaren er tom. `programTools` er en array av `{number, name, diameter, kind}` til headere. `postOptions` inneholder vertsprogrammets valg og de deklarerte alternativene med de endelige verdiene. Bruk `postOptions.Units` (`mm` som standard) for programmets enhet. Ved utdata i tommer må du dele lengder og matehastigheter på 25.4 og skrive enhetsmodusen før bevegelse. `machine.units` beskriver maskinfilens egne enheter.

`machine` gir navn/modell, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` og `safeRetractZ`. Maskintype og EDM-data tas med når det er aktuelt. En ukjent returhøyde er uten verdi (JavaScript-verdien «null», ikke tallet null). Anta aldri at maskinens Z0 er trygg. RTCP-utdata krever at maskinen har geometrisk støtte for det.

| Hjelpefunksjon | Virkemåte |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Legger til på en ventende linje. writeWord ignorerer null, undefined og tomme strenger. |
| `writeln(s)` | Legger til og skriver ut den ventende linjen hvis den ikke er tom. |
| `writeBlock(...parts)` | Skriver ut en ventende linje, slår sammen deler som ikke er tomme med mellomrom, og sender ut en blokk. |
| `writeAddress(letter, value, dp)` | Legger til en bokstav og et formatert tall; ignorerer verdiene null/undefined. Den legger ikke til mellomrom. |
| `writeComment(s)` | Sender ut parenteser; erstatter parenteser og kontrolltegn inne i teksten med mellomrom. |
| `writeBlankLine()`; `linesWritten()` | Sender ut en tom linje; skriver ut ventende innhold og returnerer antall utdatalinjer. |
| `getProperty(k)`; `setProperty(k,v)` | Leser eller endrer det gjeldende egenskapsobjektet. |
| `message(s)` | Legger til en advarsel. Den sender ikke ut NC-tekst, og den blokkerer appens skriving. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Faste desimaler der etterfølgende nuller fjernes; 3 desimaler som standard. Ugyldige tall blir til `"0"`; valider først. Disse konverterer ikke enheter. |
| `formatFeed(v)` | Avrunder en positiv, endelig matehastighet til et heltall; ugyldige eller ikke-positive verdier blir til `"0"`. |
| `setLanguageVersion(v)` | Godtas og ignoreres. |
| `explain(...words)` | Forklaringskommentar, eller tom tekst når Explain er av. Godtar også én array. Postprosessoren må selv legge den til. |
| `rotaryRate(letter)` | Maskinens matehastighetsgrense for roteringsaksen, med grensen for hurtiggang som reserve, i grader/min; 0 når den ikke er oppgitt. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Begrenser matehastigheten ut fra lineær lengde i mm og `[degrees, degrees/min]`-par. Modus er `composite` eller `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Returnerer `{feed,capped}` eller `{refuse:text}` for postet geometri. prev inneholder tidligere vinkler; step og origin beskriver avrundingen av utdata. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Leser tilbake avrundet matehastighet i mm/min; lager et konservativt avrundet, begrenset F-ord, eller tom tekst under laveste brukbare verdi. |

Motoren eier utdatabufferen `OUT`, den ventende `LINE` og advarselsarrayen `MESSAGES`. Bruk hjelpefunksjonene i stedet for å endre disse bufferne direkte. Standardversjonen av `onComment` gjengir teksten. Standardhookene for deler skriver kommentarer; standardversjonen av `onProbe` skriver toleransen som en kommentar. Disse standardene implementerer ikke en mater, en stasjonsoverføring eller en måleprotokoll.

Ikke gjør noe avhengig av tid eller tilfeldighet. Like inndata må gi like utdata. Hooker har begrensede budsjetter for løkker, rekursjon, stakk og utdata. Når en grense overskrides, er det en feil, ikke en tillatelse til å publisere et ufullstendig program.

## Avvisninger: årsak og retting

Appen kontrollerer dokumentet før den kjører en postprosessor. Den avviser også enhver advarsel fra motoren. Ved avvisning lar den en eksisterende utdatafil være uendret. Det frittstående verktøyet behandler advarsler annerledes, som beskrevet nedenfor. Meldinger kan inneholde navnet på bearbeidingen, oppspenningen, maskinen eller postprosessoren foran teksten i denne tabellen. Les disse navnene for å finne den berørte innstillingen.

| Meldingstekst eller kjennetegnende ord | Årsak og retting |
|---|---|
| `no operations to post` / `every operation is suppressed` | Opprett en bearbeiding eller ta med en i programmet. |
| `fix the tool before posting` | Manglende eller uegnet verktøy. Velg et gyldig verktøy før generering. |
| `no toolpath yet - generate it first` | Generer den navngitte bearbeidingen. |
| `inputs moved since generation - regenerate before posting` | Inndata er endret. Generer bearbeidingen på nytt og verifiser den. |
| `post blocked -` etterfulgt av verifiseringsproblemer | Rett det navngitte problemet med overskjæring, kollisjon, grense, emneoppspenning, gjennomgang eller oppspenning. Se [Lese en avvisning](@/guide/reference/refusals.md). |
| Maskintype og postprosessor samsvarer ikke; `serves` | Velg en postprosessor for den faktiske maskintypen. En egendefinert postprosessor må oppgi hvilke typer den implementerer. |
| Programenhet / `programUnits` | Velg en støttet programenhet eller en testet postprosessor for den enheten. |
| `EndUnits` / `endUnits` | Fjern det forespurte enhetsbyttet ved slutten, eller bruk en postprosessor som implementerer det. |
| `Explain G-code is on` | Slå av Explain, eller implementer en støttet kommentarform. Rett en ugyldig commentMax eller forklaringstabell. |
| `does not declare coolantModes` | Bruk Flood eller en postprosessor som leser den forespurte kjølevæsken. En manglende maskinkode for kjølevæske må også rettes. |
| `does not declare afterModes` | Bruk Continue, velg en egnet modus for Between setups (mellom oppspenninger), eller bruk en postprosessor som skriver den nødvendige stoppen eller hjemkjøringen. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` eller `millSpindleReverse` | Postprosessoren kan ikke uttrykke den forespurte virkemåten for spindel eller gjenge. Velg en testet postprosessor som støtter den; ikke bare legg til et flagg. |
| `floatingTapping is not declared` / forskyvning eller funksjon ved finboring | Bruk en postprosessor som implementerer den syklusen. Ved finboring må du verifisere den genererte sideforskyvningen. Fanuc-postprosessoren skriver `G76` med `Q` bare når maskinfilen oppgir `spindle.orientation: true` og `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` eller `-Y`, slik styringens parameter No. 5101 angir det) og bearbeidingens forskyvning ligger i den retningen. |
| `does not declare tapChipBreak` | Bruk Fanuc-postprosessoren med alternativet **Rigid tap M29 before G84** slått på, eller velg den vanlige syklusen for gjengetapping. Ikke bare legg til flagget: styringen må holde spindelen og matingen synkronisert mens gjengetappen går ut. |
| `work offset … is not a work offset number` | Angi en forskyvning som er et heltall fra 1 til 1000, innenfor postprosessorens grense. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Velg en forskyvning som styringen/postprosessoren støtter, eller bruk en postprosessor som støtter den. |
| `axisInversion` / `probeAxisInversion` / avvisning på grunn av invertert akse | Bruk en postprosessor som er testet for den faktiske aksekonfigurasjonen. Rett en maskinaksedefinisjon som ikke støttes. |
| `WcsRotation Control` / `wcsRotation` | Bruk Bake into XY eller en støttet styring og postprosessor. Rotasjon i styringen kan ikke kombineres med inverterte akser. |
| `on a rotated work offset is not supported` | Bruk en oppspenning uten rotasjon for den navngitte virkemåten: probing, EDM, gjenging, drevet verktøy, roteringsakse eller bue utenfor XY. |
| `does not define onRadiusCompensation` | Bruk korrigering beregnet av datamaskinen, eller implementer hookene for styringens korrigering og sikre inn- og utkjøringer. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` eller `onProbeResult` | Bruk en postprosessor med den påkrevde protokollen for beskyttet probing. En vanlig mating er ikke en sikker erstatning. |
| `wireEdm` / `does not serve a sinker EDM` | Velg riktig EDM-postprosessor, og oppgi maskinens data for betingelser og koder. |
| Advarsel om brenner, header eller kontur | Rett strømmen: én header, samsvarende ID-er for ON/OFF, ingen hurtiggang mens brenneren er tent, og ingen tent brenner ved slutten av en seksjon eller av programmet. Implementer begge brennerhookene. |
| `post blocked - … warning(s)` | Undersøk hver advarsel, også WARN i strømmen og message-kall i skriptet. Rett årsaken og post på nytt. |
| `post engine:` / skriptfeil / tolkningsfeil | Rett den navngitte kildelinjen, inndataoppføringen, alternativet eller maskindataene. |
| `post output line limit exceeded` / grense for løkker eller rekursjon | Fjern ukontrollert ekspansjon eller rekursjon. Ikke bruk ufullstendige utdata. |

Postprosessorer kan også avvise på grunn av grenser som er spesifikke for styringen: turtall, sikker retur, sikkerhetsavstand, matehastighet i faste sykluser, støtte for gjengetapping eller EDM-betingelse. Bruk den navngitte opplysningen til å rette maskinen eller bearbeidingen. Behold avvisningen så lenge styringens virkemåte ikke er bekreftet.

## Kjøre en postprosessor alene

Fra en utsjekket kildekode bygger du bare det frittstående verktøyet:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Installerte versjoner kan kalle `post` direkte (`post.exe` på Windows). Legg til `--machine path/to/machine.mch` for å gi opplysninger om maskinen. Legg til `--option key=value`, som kan gjentas, for deklarerte alternativer; verktøyet validerer nøkkelen, typen og området. `--units` godtar bare `mm` eller `inch`. `--program <n>` setter programnummeret i O-ordet (1 til 99999), og `--comment <text>` programkommentaren på linjen med O-ordet. For eksempel gir `--option airTest=true` et Haas-program for testkjøring i luften. De tre posisjonelle filstiene er alltid skript, inndatastrøm, utdataprogram.

Les `example.nc`, advarselslisten og `trace.txt`. En sporingsblokk navngir inndataoppføringen og linjene den ga. En filtrert oppføring viser `(no output)`; headerblokker og sluttblokker har ingen oppføringsindeks. JavaScript-diagnostikk identifiserer `user.cps` med kildeposisjoner som telles fra 1.

**Dette verktøyet kjører ikke verifiseringssperren for dokumentet.** Det skriver utdata og melder at det har lyktes, selv når motoren rapporterer advarsler. Det finnes ett unntak: Når `onCommand` har filtrert bort en oppføring, skriver verktøyet ikke noe program og melder feil. `--allow-swallowed` skriver det ufullstendige programmet; en bevegelse som er utelatt, blir fortsatt stående i det sist skrevne punktet, og en syklus som er utelatt, starter fortsatt ved hullet. Advarsler går til stderr, eller til `--log` når det er angitt, også ved denne feilen, og sporingen skrives også. En logg skrives bare når det finnes advarsler, så en gammel logg kan være utdatert; bruk nye filstier for hver kjøring. Ved feil i tolking, skript, alternativer og filer melder verktøyet at kjøringen mislyktes. Verktøyet skriver programmet, loggen og sporingen til en midlertidig fil ved siden av målfilen og gir den deretter navnet til målfilen, som blir erstattet. Hvis en skriving mislykkes, navngir feilmeldingen filen, og et program som allerede lå på den filstien, forblir som det var: Det blir ikke liggende igjen noe halvskrevet program under navnet. Ikke send disse feilsøkingsutdataene til en maskin som et verifisert program.

## Lite, komplett eksempel

Denne postprosessoren lager en tekstsporing, ikke kjørbar G-kode. Den avviser med vilje andre bevegelsestyper, slik at en oppføring som ikke støttes, forblir synlig. Lagre den som `example.cps`:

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

Lagre dette som `example.cnc` og kjør kommandoen ovenfor:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Utdataene er nøyaktig disse fire linjene, som hver avsluttes med et linjeskift:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
