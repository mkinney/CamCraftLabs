+++
title = "API för postprocessorer"
description = "Manifestet, hookarna, posterna, hjälpfunktionerna och felsökningsflödet för .cps."
weight = 8
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

En CamCraft-postprocessor är en vanlig JavaScript-fil med filändelsen `.cps`. Motorn utvärderar den en gång och anropar sedan dess hookar för varje indatapost. Det finns inga importer, filsystemanrop eller anslutningar till kontrollsystem. Använd den här referensen för att granska en postprocessor som laddats via **Load post (.cps)**.

Den här sidan beskriver CamCrafts eget format. Källorna är `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` och `crates/post/src/post/`. Koden definierar det aktuella beteendet.

## Manifest

Ange manifestvärdena på toppnivå, före hookarna. Booleska kapacitetsflaggor måste vara `true`. Sätt en flagga först när postprocessorn implementerar och testar beteendet. En deklaration implementerar inte stöd i kontrollsystemet.

| Egenskap | Värde och syfte |
|---|---|
| `description` | Läsbart namn på postprocessorn, används även i avvisningar. |
| `vendor` | Text om författare eller leverantör. Nya postprocessorer i projektet använder `"Camcraft"`. |
| `legal` | Juridisk text eller ursprungstext. |
| `certificationLevel` | Beskrivande metadata om kompatibilitet; de intygar inte maskinens säkerhet. |
| `minimumRevision` | Beskrivande metadata om revision; de väljer inte motorns semantik. |
| `extension` | Filändelse för utdata, till exempel `"nc"`, för filnamn som appen genererar. Den fristående CLI:n använder sin uttryckligen angivna sökväg för utdata. |
| `setCodePage` | Tilldelning av kompatibilitetsmetadata som används av befintliga postprocessorer; den konfigurerar ingen kodare för utdata. |
| `capabilities` | Numerisk mask: 1 för fräsning, 2 för svarvning. Appen använder den för att avgöra vilken spindel postprocessorn driver. |
| `serves` | Sträng eller array med maskintyp: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Inbyggda har även en identitet i registret. |
| `programUnits` | Programenheter som stöds, normalt `"mm inch"` eller `"mm"`. En begäran om tum kräver `inch`. |
| `endUnits` | Enhetsord, till exempel `"G20 G21"` eller `"G700 G710"`; `"note"` ger i stället stöd för en anmärkning. Krävs för alternativet EndUnits. |
| `coolantModes` | Läser `Coolant` och skriver maskinens kod för det valda kylmedlet. Utan den avvisas begäranden om annat än flödeskylning. |
| `afterModes` | Implementerar `AfterOperation`, inklusive begärda stopp eller förflyttningar till nolläget och stopp vid byte av uppställning. |
| `liveTooling` | Implementerar radiell bearbetning med drivna verktyg med C-vinklar för spindeln. |
| `partInSpindle` | Skriver en sektion med detaljen i spindeln på en fräs: detaljämnets `G43 H`, bordsstationens arbetsoffset och `M3` eller `M4`, inget verktygsbyte och X som radie. |
| `axisInversion` | Implementerar motorns speglade X/Y-ström, inklusive ändringar av bågar och kompensering. Krävs även för vändningar av arbetsstyckskoordinatsystemet (WCS). |
| `probeAxisInversion` | Implementerar verifierad probning på speglade maskinaxlar. |
| `threadHands` | Läser `SpindleDirection` och skriver den spindelriktning som behövs för gängans riktning. |
| `workOffsetIndex` | Får `WorkOffset` som ett 1-baserat nummer. Utan den kommer offset 1–6 in som `G54`–`G59`. |
| `workOffsetMax` | Högsta offsetnummer som stöds; standardvärdet är 6. En giltig deklaration är ett heltal från 1 till 1000. |
| `failOnWarning` | `true` avvisar hela programmet om motorn eller skriptet rapporterar en varning. |
| `continuousThreading` | Implementerar spånbrytande neddykningar som en enda synkroniserad kedja. Kontrollsystemets manual måste ge stöd för synkronisering över på varandra följande block. |
| `taperThreading` | Läser `TaperThread` och gängans `Taper` (diameterändring per längd längs gängan) och skriver en konisk gänga med styrsystemets ord för kona (`G32 X Z F`-stick, eller `R`-ordet i `G76`, i Fanuc-postprocessorn för svarv). Utan den avvisas en konisk gänga; den postas aldrig som rak. |
| `rotariesBeforeTraverse` | `true` anger att skriptet vrider rotationsaxlarna till varje sektions läge vid säker Z-höjd före den första förflyttningen i X/Y. Kontrollen av den första förflyttningen läser då arbetsstycket i operationens eget läge. Utan den läser kontrollen alla lägen som det föregående programmet kan lämna efter sig. En användares eget skript som deklarerar den får en anmärkning på verktygsbanan. |
| `uprightReturn` | `true` anger att skriptet gör en återdragning till säker höjd och vrider rotationsaxlarna till nollpunkten i början av varje sektion som följer efter en tippad sektion, före dess första förflyttning i X/Y. Utan den avvisar motorn en sektion som börjar utan angiven vinkel efter en sektion som lämnade en rotationsaxel utanför nollpunkten, och meddelandet namnger sektionen. |
| `uprightReturnModel` | Namnet på den maskinmodell för vilken `uprightReturn` gäller, för ett skript som skriver en rotationsaxel endast på en viss maskinmodell, till exempel `"FluidNC 4-axis"`. På alla andra maskiner läser motorn skriptet som ett som inte deklarerar `uprightReturn`. Utan den gäller deklarationen på alla maskiner. |
| `traverseAtAxisTop` | `true` anger att skriptet i varje sektion gör en återdragning längs verktygsaxeln till toppen av dess rörelseområde, stannar så att operatören kan kontrollera spetsens höjd och banan i X/Y, gör den första förflyttningen i X/Y på den höjden och sedan går ned till den programmerade starten i kolumnen vid startpunkten. Vid postningen läser kontrollen av den första förflyttningen då frigångsplanets höjd mot detaljämnets överkant och endast mot fixturerna i den kolumnen. Utan den läser kontrollen frigångsplanets höjd mot varje fixtur i uppställningen. Denna deklaration godtas endast för en medföljande postprocessor: en användares eget skript läses utan den. Postprocessorn för Heidenhain Klartext sätter den. |
| `manualToolChange` | En lista över de lägen för manuellt verktygsbyte för vilka skriptet skriver ett stopp, så att operatören kan kontrollera varje verktygsbyte, till exempel `["manual-retract-top"]`. Lägena är de som finns i maskinens `tooling.tool_change`: `manual` och `manual-retract-top`. Om maskinen anger ett manuellt läge som skriptet inte listar, avvisar motorn innan någon hook körs, och meddelandet namnger läget, postprocessorn och maskinen. Ett skript som listar ett läge kan också avvisa varje maskin som dess stoppsekvens inte har kontrollerats på, eftersom återdragningen och stoppet beror på maskinparametrar. |
| `trunnionInverseKinematics` | `true` anger att skriptet postar en simultan 5-axlig sektion på en AC-maskin av typen bord-bord utan RTCP (`controller.rtcp: false`). Motorn löser varje block till maskinens `X Y Z A C` (B är 0) och ger varje matningsblock dess inverstidsmatning som `InverseTimeFeed` (min^-1, för G93; null vid en snabbmatning och i det första positioneringsblocket). `FeedRate` behåller mm/min. Motorn avvisar följande och namnger det i meddelandet: en båge, en fast cykel, fräskompensering, en post för probning, gängning, brännare eller stråle, ofullständig trunniongeometri och ett löst läge utanför det angivna linjära rörelseområdet. Utan den får skriptet strömmen oförändrad. |
| `trunnionDatum` | `true` anger att skriptet läser uppställningens trunnionfäste (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, vardera `X Y Z` i mm) och skriver varje block i sektionen utifrån den arbetsnollpunkten. En PARAM som saknas behåller sitt standardvärde: `A.pivot` i maskinfilen, en detaljoffset på noll, nollpunkten i C-skivans centrum. Utan den avvisar motorn en sektion som anger någon av de tre, och meddelandet namnger sektionen. Undantaget är en simultan sektion som steget `trunnionInverseKinematics` postar. |
| `lineEnding` | `"lf"` (standard) eller `"crlf"`: slutet på varje programrad. Motorn läser den efter `onClose`, så `onOpen` kan ställa in den utifrån ett deklarerat alternativ. Andra värden avvisas, och meddelandet namnger dem. |
| `linearizeArcs` | `true` skriver varje bågpost som raka kordor via `onLinear`, för ett styrsystem utan G2/G3. Kordans pilhöjd är `chordTolerance` (mm, 0.01 när den inte anges). Motorn läser båda efter `onOpen`; en `chordTolerance` som inte är ett positivt tal avvisas, och meddelandet namnger den. |
| `explains` | `"paren"` eller `"semi"`. Postprocessorn måste lägga till `explain(...)` i sina block. |
| `commentMax` | Största längd på en förklarande kommentar, avgränsarna inräknade; standardvärdet är 60. Värdet måste vara ett heltal från 8 till 255 när Explain är på. |
| `explainWords` | Valfria dialektbetydelser: text, `""` för att utelämna en betydelse eller `{said: "...", takes: "S"}` för att ta med ett värdeord. |
| `explainTool` | `"station-offset"` för verktygsord för svarv, till exempel T0101; använd annars den gemensamma verktygstolkningen. |
| `declaredOptions` | Typade alternativ som värdprogrammet visar och som tas emot via CLI, MCP och skript. Se nedan. |
| `wireEdm` | Implementerar trådsektioner, inklusive deras EDM-skärdata (generatorinställningar). |
| `floatingTapping` | Implementerar uttryckligen begärd gängning med flytande gängchuck. Den ändrar inte stel gängning till flytande gängning. |
| `tapChipBreak` | Skriver stickdjupet för en gängtappning med spånbrytning (en gängtappningscykel med `Q` större än noll) i en cykel som håller spindeln och matningen synkroniserade, eller avvisar den och namnger den i meddelandet. Utan den avvisas en gängtappning med spånbrytning. Endast Fanuc-postprocessorn sätter den: `Q` på `G84` efter `M29 S`, med dess alternativ **Rigid tap M29 before G84** på. |
| `fineBoring` | Implementerar en finarborrningscykel med dess uppmätta sidoförskjutning. |
| `millSpindleReverse` | Implementerar M04 för ett vänsterskärande verktyg för fräsning. |
| `leftHandTapping` | Läser `TapHand left` och skriver en cykel för vänstergängning (G74 under M04 i Haas-postprocessorn). Utan den avvisas en vänstergängtapp. |
| `wcsRotation` | Implementerar rotation av arbetsstyckskoordinatsystemet (WCS) i styrsystemet. Maskinen måste också ange stöd för koordinatrotation. |
| `toolChangeMacros` | Valfria NC-strängar `{before: "...", after: "..."}` runt det första verktygsbytet och varje nytt verktygsnummer. Upprepade verktygsnummer anropar fortfarande hooken. |

Definiera `workOffsetName(n)` för att visa kontrollsystemets namn på indexerad offset `n` i gränssnittet. Det är en hjälpfunktion för visning, inte en rörelsehook. En uppställning med detaljen i spindeln postar varje sektion i arbetsoffset för bordsstationen för sektionens verktyg, inte i uppställningens plats för arbetsoffset. Meddelandet som avvisar ett vridet arbetsoffset namnger det stationsordet. NC-simuleringen gör detsamma för en aktiv uppställning med detaljen i spindeln: ett program som anger ett stationsord avvisas, och meddelandet namnger det (ordet, bordsverktyget och uppställningen, och ett origo som anroparen anger häver inte avvisningen), och ett ord som ingen använd station anger avvisas som en avvikelse, med ett meddelande som namnger stationsorden. Postprocessorn lägger en sådan sektion i XZ-meridianen och speglar en `+X`-station, vilket simuleringens referenssystem inte kan invertera. Den postade G-koden ändras inte. Ett vridet arbetsoffset i en uppställning med detaljen i spindeln avvisas med angiven orsak: bordsstationens sektion är detaljens läge sett från verktyget på bordet, och den har ingen rotation av arbetsstyckskoordinatsystemet. NC-simuleringen avvisar också ett vridet arbetsstyckskoordinatsystem, eftersom den endast avbildar ett rätvinkligt sådant (ett origo och ett axeltecken, ingen rotation).

Ett odeklarerat `serves` tillåter inte plasma- eller EDM-arbete. På andra maskiner kontrollerar appen även om postprocessorn använder en dialekt för fräsning eller svarvning.

Varje element i `declaredOptions` har en `type` och ett matchande `default`. Typerna är `boolean`, `integer`, `number`, `string` och `enum`. Valfria fält är `title`, `description`, `group`, `min` och `max`. En enum kräver `choices` som inte är tom: strängar eller `{id, title}`-objekt. Till exempel: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprocessorn läser det upplösta värdet som `postOptions.pauses`. Värdprogrammets alternativnamn, däribland `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` och `BetweenSetups`, är reserverade.

## Hookarnas ordning och argument

Initieringen läser in skriptet, validerar alternativ och koordinattransformationer som stöds och publicerar sedan `machine`, `program`, `programTools` och `postOptions`. Den anropar `onOpen()` en gång. Posterna körs sedan i strömmens ordning. Tabellen beskriver händelser och är inte ett krav på att varje rad ska anropas. `onClose()` körs en gång efter den sista posten.

| Händelse | Hookar och argument |
|---|---|
| Programstart | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. En `SpindleSpeed`-parameter anropar därefter `onSpindleSpeed()` utan argument. |
| `TOOL` | `onToolChange(number, name)`, inuti eventuella makron för verktygsbyte. |
| Sektionsgränser | `onSection()` och `onSectionEnd()`. Etiketten är inte ett argument. |
| Rörelse | Först `onCommand(name)`: `Rapid`, `Linear` eller `Circular`; därefter `onRapid()`, `onLinear()` eller `onCircular()`. En nedmatning använder `onPlunge()` om den är definierad, annars `onLinear()`. |
| Cykel | `onCommand("Drilling")`, därefter `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` vid positiv fördröjning och `onCycleEnd()`. |
| Varning | `onComment(text)`. Den räknas fortfarande som en varning även om hooken inte matar ut något. |
| Kompensering | `onRadiusCompensation(side)`, där side är `left`, `right` eller `off`. |
| Gängcykelns gränser (start och slut) | `onThreadCycle()` och `onThreadCycleEnd()`. Explicita rörelsestick följer fortfarande; en postprocessor med inbyggd cykel måste själv filtrera bort dessa stick. |
| Detaljhantering | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Mätbegäran | `onProbe()`. Detta är skilt från sonderingsrörelsen. |
| Sonderingsrörelse och resultat | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plasmaheader och brännare | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Märkning | `onMark()`: ett märke i den punkt där den senaste rörelseposten slutade, under en `PLASMA`-header som anger `MARK<ms>`. `properties.MarkDwell` är tiden i sekunder. `properties.MarkHead` är `torch` eller `marker`; för `marker` ger `machine.markingHead` värdena `dx`, `dy` (mm), `on` och `off`, eller är `null` när maskinfilen inte anger något märkhuvud. Motorn avvisar en `MARK` när skriptet saknar `onMark`, när ingen header anger fördröjningen eller när brännaren är tänd. |
| THC-lås för plasma | `onThcOff()` startar låsningen av höjdregleringen före dess första rörelse. `onThcOn()` avslutar låsningen efter dess sista rörelse. Ingen av hookarna tar några argument. |
| Fördröjning med plasmabrännaren | `onTorchDwell(seconds)`: den tända brännaren står stilla i `seconds` (0.001 till 60) i den punkt där den senaste rörelseposten slutade – hörnregelns fördröjning vid ett skarpt hörn. Motorn avvisar en `DWELL` när skriptet saknar `onTorchDwell` eller när ingen brännare är tänd. |
| Namngiven plasmasignal | `onSignalOn()` startar signalen före dess första rörelse. `onSignalOff()` avslutar den efter dess sista rörelse. Ingen av hookarna tar några argument; namnet finns i `properties.Signal`. |
| Vattenskärningens stråle | `onJetOn()` och `onJetOff()`: strålen öppnas före nästa rörelsepost och stängs efter den föregående, under sektionens `WATERJET`-header. |
| Programslut | `onClose()` |

Endast det bokstavliga värdet `false` från `onCommand` filtrerar bort den rörelsen eller cykeln. Motorn räknar bortfiltrerade poster och visar dem i spårningen. En bortfiltrerad förflyttning flyttar inte motorns position: nästa post börjar i den sista punkt som programmet skrev. En bortfiltrerad cykel börjar fortfarande nästa kedja vid hålet (X, Y, R). Ett program med en bortfiltrerad post är ofullständigt. Appen avvisar det och skriver ingen fil; avvisningen anger antalet och varje `message()` från postprocessorn. Även verktyget `post` avvisar det, om du inte anger `--allow-swallowed`. Livscykelhookar, inklusive sonderings- och brännarhändelser, går förbi `onCommand`. De flesta hookar kan saknas, men motorn avvisar avsaknaden av hookar för kompensering, skyddad sondering eller styrning av brännaren när sådana poster förekommer. THC-lås och namngivna signaler kräver båda hookarna i sitt par och en tänd brännare. Annat beteende som inte stöds måste anropa `message()` med en tydlig orsak.

## Indataposter

Strömmen `.cnc` börjar med `; HSMW-CNC v1`. Utan denna header accepterar tolken det äldre formatet `.cl`. Geometrin använder heltal i mikrometer; matningshastigheter anges i mm/min multiplicerat med 1000; ord för rotationsaxlar anges i milligrader. Hookarna får millimeter, mm/min, grader och sekunder. Tolken normaliserar äldre cykelmarkörer till programordning innan den tilldelar postindex för spårningen.

| Post | Innehåll |
|---|---|
| `PARAM name value` | Namngivet värde; strängar kan innehålla mellanslag. Reella värden skrivs med sex decimaler av den programkomponent som skriver strömmen. |
| `WARN text` | Verifieringsvarning som räknas och skickas till `onComment`. |
| `TOOL number name` | Verktygsnummer i biblioteket (räknat från 1) och verktygets namn. |
| `SECTION label` / `ENDSECTION` | Operationsgränser. |
| `Rapid X i Y i Z i` | Absolut slutpunkt för snabbmatning. |
| `Feed X i Y i Z i F i` | Absolut slutpunkt för matningsrörelse och matningshastighet. |
| `Plunge X i Y i Z i F i` | Absolut slutpunkt för nedmatning och matningshastighet. |
| `Arc CW` eller `Arc CCW`, följt av XYZ/F och två centrumord | `I J` väljer XY, `I K` väljer XZ, `J K` väljer YZ. Centrumen är absoluta, trots egenskapsnamnet `IJKIncrement`. |
| Rörelsesuffix `A i B i C i` | Beordrade verktygsvinklar. Dessa anger spetsens läge; de innebär inte pivotkompensering. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Fast cykel. R är återdragningshöjden, ENTRY inkörningshöjden, Q stickdjupet, P fördröjningen i millisekunder, AT kedjans ankarpunkt. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Koppla in eller avbryt kompensering vid nästa förflyttning. Utan WEAR (slitage) är den följande banan detaljens kontur; med WEAR är den fräsens centrumbana. |
| `THREAD …` / `THREAD END` | Beskrivning av en inbyggd gängningscykel kring explicita stick. Obligatoriska ord anges nedan. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Detaljhantering; överföringsstationerna numreras från 1. |
| `PROBE i` | Begäran om mättolerans. |
| `GUARD x y z F feed` | Skyddad positionering av sonden med stopp vid kontakt. |
| `TOUCH x y z EXPECT x y z F feed M index` | Sondens mål, förväntad utlösningspunkt, matningshastighet och mätindex. Använd `-` för ingen mätning. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementell tillbakagång från en utlösning av sonden, förväntad slutpunkt och matningshastighet. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Sondresultat: ställ in offset n (0–5) eller bekräfta endast. Upprepa AXIS-grupper för uppmätta axlar. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Sektionens skåra, höjder, fördröjning, kompensering och matningsläge. Höjder och fördröjning som inte anges hör till kontrollsystemets automatik. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, valfritt `PARENTid SMALLfactor` | Starta en kontur; SMALL är en matningsfaktor multiplicerad med 1000. |
| `TORCH OFF Cid` | Avsluta samma kontur. Ingen snabbmatning är tillåten medan brännaren är tänd. |
| `MARK` | Ett märke (ett körnslag) i slutet av föregående rörelsepost. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Höjdlås för plasmabrännaren och namngivna signaler. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Headern för en vattenskärningssektion, före dess `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Öppna eller stäng strålen för en kontur. |
| `START X i Y i Z i` / `END` | Äldre positionsmarkörer som läses in utan någon hook. |

Cykeltyperna är `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` och `FINEBORE`. Tolken accepterar även nyckelord som skrivs ihop eller isär, till exempel `X1000`, `X 1000`, `X:1000` eller `X=1000`. Gängposter kräver `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; valfria flaggor är `ALT 1`, `REP 1`, `DIP 1` och `AIR 1` (cykelns ansättning i snabbmatning sker fritt i luften, som tomskär). Stigningen LEAD är ett decimalvärde i millimeter; ANGLE anges i grader. De övriga geometriorden anges i mikrometer. HAND är `right` eller `left`.

## Egenskaper som är tillgängliga för hookar

`properties` (även `W`) innehåller ackumulerade parametrar och den aktuella postens värden. Testa valfria värden före användning. Ord för rotationsaxlar som saknas är frånvarande, inte noll. Subtrahera `OriginX/Y/Z` från absoluta positioner för utmatning i arbetsoffset. Subtrahera inte origo från inkrement. Motorn tillämpar deklarerade transformationer för arbetsstyckskoordinatsystem och maskinaxlar före hookarna.

| Egenskaper | Betydelse |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punkten före posten och postens slutpunkt, i mm. För en cykel är XYZ centrum i XY och botten i Z. |
| `A`, `B`, `C` | Valfria beordrade vinklar i grader. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objekt för absolut centrum `{I,J}`, `{I,K}` eller `{J,K}`; plan `XY`, `XZ`, `YZ`; riktning `CW` eller `CCW`. |
| `FeedRate` | Matningshastighet i mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Verktygets identitet och geometri. Hörnradien tas bara med när den är positiv. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; valfri begäran om `reverse` för spindeln; valfritt `radial` arbete med drivet verktyg. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Offsetindex eller äldre G-ord, och uppställningens origo i mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Detaljämnets gränser och svepradien vid svarvning i mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Omkastade X/Y-bokstäver; girvinkel för arbetsstyckskoordinatsystemet i grader; rotationsläge `bake` eller `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Begäran om kylmedel, åtgärd vid sektionens slut och nästa uppställnings namn vid byte av uppställning. Ej angivet kylmedel betyder flödande kylning; ej angiven åtgärd betyder fortsätt. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Sektionens höjder i mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitet och kommentarer; svarvorientering 1–9 definierar även nosens styrpunkt för tillämpliga sektioner för svarvning. |
| `command` | Namnet på rörelse- eller livscykelhändelsen. |
| `Advance`; `From`, `To`; `Tolerance` | Framskjutning vid laddning i mm, överföringsstationer, mättolerans i mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Sida, radie i mm och `control` eller `wear`. |
| `CycleType`, `TappingMode` | Cykelns avsikt; FLOATINGTAP blir `TAP` med `floating`, medan TAP använder `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Cykelns återdragnings- och inkörningshöjder, stick i mm, fördröjning i sekunder, matningshastighet; matningshastigheten för en äldre cykel kan vara null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Matningshastighet och lägsta Z för den expanderade kedjan; sidoförskjutning vid finborrning. Dessa kan vara null när de inte är tillgängliga. |
| `LinearMovementIncludeOpts` | `{L:[1]}` för nedmatningar. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Gängcykelns slutpunkt och mått. Vinklar anges i grader, längder i mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Booleska värden för gängcykeln. En föregående PARAM kan också ange ChipBreakDips. |
| `SetWorkOffset` | Mål för sondresultatet: **räknat från 0**, 0–5 för G54–G59; -1 ställer inte in något. Detta skiljer sig från WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Nominell utlösningspunkt i mm för sondens beröring, matningshastighet vid sondning i mm/min och mätindex (-1 för inget). Sondskyddet (probe guard) använder också Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Inkrementell backningssträcka i mm för sondens tillbakagång. Dess EXPECT-punkt uppdaterar motorns position. |
| `Axes` | Sondningsresultat som array av `{Axis, Expected, Measures}`: axelbokstav, förväntad koordinat i mm och mätindex. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Skåra i mm; `control`/`computer`; valfria höjder i mm och fördröjning i sekunder; `auto`/`stated`; omvänd riktning. Rensas vid ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id för brännarens kontur, `outer`/`inner`/`open`, valfri överordnad kontur och matningsfaktor. |
| `EdmCondition`, `WireSide` | Id för trådens gnistvillkor och kommentaren `die`/`punch`. Trådrörelserna beskriver banan för trådens centrum. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Gnistvillkor för sänkgnistning, pickup i mm, typ av orbitering och radie. Den nuvarande postprocessorn för sänkgnistning avvisar orbitering. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Konicitet i grader, offset i mm för den övre styrningen eller beskrivning av parningen för 4 axlar. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Konicitet med vinkelord: `angle`, `mitre`/`cone`, programmerat plan Z, vinkel med tecken. Dessa ersätter U/V där det är tillämpligt. |

## Globala variabler och hjälpfunktioner i prelude

`currentPosition` är positionen `{X,Y,Z}` före den aktuella rörelsedataposten. `program` innehåller `{number, numbered, comment}`; `programNumber` är samma nummer. Standardnumret är 1; standardkommentaren är tom. `programTools` är en array av `{number, name, diameter, kind}` för programhuvuden. `postOptions` innehåller värdprogrammets val och de deklarerade alternativens fastställda värden. Använd `postOptions.Units` (`mm` som standard) för programmets enhet. För utdata i tum dividerar du längder och matningar med 25.4 och skriver enhetsläget före rörelserna. `machine.units` beskriver maskinfilens egna enheter.

`machine` tillhandahåller namn/modell, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` och `safeRetractZ`. Maskintyp och EDM-uppgifter tas med när det är tillämpligt. Okänd återdragningshöjd är null. Anta aldrig att maskinens Z0 är säkert. RTCP-utdata kräver att maskinen har geometriskt stöd för det.

| Hjälpfunktion | Beteende |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Lägger till på en väntande rad. writeWord ignorerar null, undefined och tomma strängar. |
| `writeln(s)` | Lägger till och skriver ut den väntande, icke-tomma raden. |
| `writeBlock(...parts)` | Skriver ut en väntande rad, sammanfogar icke-tomma delar med blanksteg och matar ut ett block. |
| `writeAddress(letter, value, dp)` | Lägger till en bokstav och ett formaterat tal; ignorerar värdena null/undefined. Den lägger inte till något blanksteg. |
| `writeComment(s)` | Matar ut parenteser; ersätter inbäddade parenteser och styrtecken med blanksteg. |
| `writeBlankLine()`; `linesWritten()` | Matar ut en tom rad; skriver ut den väntande raden och returnerar antalet utdatarader. |
| `getProperty(k)`; `setProperty(k,v)` | Läser eller ändrar det aktuella egenskapsobjektet. |
| `message(s)` | Lägger till en varning. Den matar inte ut någon NC-text och hindrar appen från att skriva. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Fast antal decimaler med avslutande nollor borttagna; som standard 3 decimaler. Ogiltiga tal blir `"0"`; validera först. Dessa omvandlar inte enheter. |
| `formatFeed(v)` | Avrundar en positiv, ändlig matning till ett heltal; ogiltiga eller icke-positiva värden blir `"0"`. |
| `setLanguageVersion(v)` | Accepteras och ignoreras. |
| `explain(...words)` | Förklarande kommentar, eller tom text när Explain är av. Accepterar även en array. Postprocessorn måste lägga till den. |
| `rotaryRate(letter)` | Maskinens matningsgräns för rotationsaxeln, med snabbmatningsgränsen som reserv, i grader/min; 0 när den inte är angiven. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Begränsar matningen utifrån linjär längd i mm och `[degrees, degrees/min]`-par. Läget är `composite` eller `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Returnerar `{feed,capped}` eller `{refuse:text}` för postad geometri. prev innehåller tidigare vinklar; step och origo beskriver avrundningen i utdata. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Läser tillbaka den avrundade matningen i mm/min; skapar ett försiktigt avrundat, begränsat F-ord, eller tom text under det minsta användbara värdet. |

Motorn äger utdatabufferten `OUT`, den väntande `LINE` och varningsarrayen `MESSAGES`. Använd hjälpfunktionerna i stället för att ändra dessa buffertar direkt. Standardfunktionen `onComment` återger texten. Standardhookarna för detaljer skriver kommentarer; standardfunktionen `onProbe` skriver toleransen som en kommentar. Dessa standardfunktioner implementerar inte någon matare, stationsöverföring eller något mätprotokoll.

Var inte beroende av tid eller slump. Lika indata måste ge lika utdata. Hookar har begränsade budgetar för loopar, rekursion, stack och utdata. Att en gräns överskrids är ett fel, inte ett tillstånd att publicera ett ofullständigt program.

## Avslag: orsak och åtgärd

Appen kontrollerar dokumentet innan en postprocessor körs. Den avvisar även alla varningar från motorn. Vid ett avslag lämnar den en befintlig utdatafil oförändrad. Det fristående verktyget hanterar varningar annorlunda, vilket beskrivs nedan. Meddelanden kan innehålla namnet på operationen, uppställningen, maskinen eller postprocessorn före texten i den här tabellen. Läs dessa namn för att hitta den berörda inställningen.

| Meddelandetext eller kännetecknande ord | Orsak och åtgärd |
|---|---|
| `no operations to post` / `every operation is suppressed` | Skapa en operation eller ta med en i programmet. |
| `fix the tool before posting` | Verktyget saknas eller är olämpligt. Välj ett giltigt verktyg före genereringen. |
| `no toolpath yet - generate it first` | Generera den namngivna operationen. |
| `inputs moved since generation - regenerate before posting` | Ett indatavärde har ändrats. Generera om och verifiera operationen. |
| `post blocked -` följt av verifieringsproblem | Åtgärda det namngivna problemet med överskärning, kollision, gräns, fastspänningsdon, granskning eller uppställning. Se [Tolka ett avslag](@/guide/reference/refusals.md). |
| Maskintyp / postprocessor matchar inte; `serves` | Välj en postprocessor för den faktiska maskintypen. En anpassad postprocessor måste ange vilka typer den implementerar. |
| Programenhet / `programUnits` | Välj en programenhet som stöds eller en testad postprocessor för den enheten. |
| `EndUnits` / `endUnits` | Ta bort det begärda bytet av slutenhet eller använd en postprocessor som implementerar det. |
| `Explain G-code is on` | Stäng av Explain eller implementera en kommentarsform som stöds. Rätta ett ogiltigt commentMax eller en ogiltig förklaringstabell. |
| `does not declare coolantModes` | Använd Flood eller en postprocessor som läser det begärda kylmedlet. En saknad kylmedelskod i maskinen måste också rättas. |
| `does not declare afterModes` | Använd Continue, välj ett lämpligt läge för Between setups (mellan uppställningar) eller använd en postprocessor som skriver det stopp eller den körning till nolläge som krävs. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` eller `millSpindleReverse` | Postprocessorn kan inte uttrycka det begärda beteendet för spindel/gänga. Välj en testad postprocessor som stöder det; lägg inte bara till en flagga. |
| `floatingTapping is not declared` / förskjutning eller funktion för finurborrning | Använd en postprocessor som implementerar den cykeln. Vid finurborrning ska du verifiera den genererade förskjutningen i sidled. Fanuc-postprocessorn skriver `G76` med `Q` endast när maskinfilen anger `spindle.orientation: true` och `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` eller `-Y`, så som kontrollsystemets parameter No. 5101 ställer in det) och operationens förskjutning ligger i den riktningen. |
| `does not declare tapChipBreak` | Använd Fanuc-postprocessorn med alternativet **Rigid tap M29 before G84** på, eller välj den vanliga gängtappscykeln. Lägg inte bara till flaggan: kontrollsystemet måste hålla spindeln och matningen synkroniserade medan gängtappen backar ut. |
| `work offset … is not a work offset number` | Ange en offset som är ett heltal från 1 till 1000, inom postprocessorns gräns. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Välj en offset som kontrollsystemet/postprocessorn stöder eller använd en postprocessor som stöder den. |
| `axisInversion` / `probeAxisInversion` / avslag för inverterad axel | Använd en postprocessor som är testad för den faktiska axelkonfigurationen. Rätta en maskinaxeldefinition som inte stöds. |
| `WcsRotation Control` / `wcsRotation` | Använd Bake into XY eller ett kontrollsystem och en postprocessor som stöds. Rotation i kontrollsystemet kan inte kombineras med inverterade axlar. |
| `on a rotated work offset is not supported` | Använd en oroterad uppställning för det namngivna beteendet för sondning, EDM, gängning, drivna verktyg, rotationsaxel eller bågar utanför XY. |
| `does not define onRadiusCompensation` | Använd datorkompensering eller implementera kontrollsystemets hookar för kompensering och säkra in- och utkörningar. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` eller `onProbeResult` | Använd en postprocessor med det skyddade sondningsprotokoll som krävs. En vanlig matningsrörelse är inte en säker ersättning. |
| `wireEdm` / `does not serve a sinker EDM` | Välj rätt EDM-postprocessor och ange maskinens data för gnistvillkor/koder. |
| Varning för brännare/programhuvud/kontur | Rätta dataströmmen: ett programhuvud, matchande ON/OFF-id, ingen snabbmatning medan brännaren är tänd och ingen tänd brännare vid slutet av en sektion eller av programmet. Implementera båda brännarhookarna. |
| `post blocked - … warning(s)` | Granska varje varning, även WARN i dataströmmen och skriptets message-anrop. Åtgärda orsaken och kör postprocessorn igen. |
| `post engine:` / skriptfel / tolkningsfel | Rätta den namngivna källkodsraden, indataposten, alternativet eller maskindatan. |
| `post output line limit exceeded` / gräns för loopar eller rekursion | Ta bort den skenande expansionen eller rekursionen. Använd inte ofullständiga utdata. |

Postprocessorer kan också avslå på grund av begränsningar som är specifika för kontrollsystemet: spindelvarvtal, säker återdragning, säkerhetsavstånd, matning i fasta cykler, stöd för gängning med gängtapp eller EDM-gnistvillkor. Använd den namngivna uppgiften för att rätta maskinen eller operationen. Behåll ett avslag när kontrollsystemets beteende fortfarande inte är bekräftat.

## Köra en postprocessor fristående

Från en utcheckning av källkoden bygger du endast det fristående verktyget:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Installerade versioner kan anropa `post` direkt (`post.exe` i Windows). Lägg till `--machine path/to/machine.mch` för att ange maskinuppgifter. Lägg till `--option key=value`, som kan upprepas, för deklarerade alternativ; verktyget validerar nyckeln, typen och intervallet. `--units` accepterar endast `mm` eller `inch`. `--program <n>` anger O-ordets programnummer (1 till 99999) och `--comment <text>` programkommentaren på O-ordets rad. Till exempel ger `--option airTest=true` ett Haas-program för testkörning i tomskär. De tre positionella sökvägarna är alltid skript, indataström och utdataprogram.

Läs `example.nc`, varningslistan och `trace.txt`. Ett block i spårningen anger indataposten och de rader den gav upphov till. För en filtrerad datapost står det `(no output)`; block för programhuvud och programslut har inget datapostindex. JavaScript-diagnostik anger `user.cps` med källpositioner räknade från 1.

**Det här verktyget kör inte dokumentets verifieringsspärr.** Det skriver utdata och rapporterar att körningen lyckades även när motorn rapporterar varningar. Det finns ett undantag: när `onCommand` har filtrerat bort en datapost skriver verktyget inget program och returnerar ett fel. `--allow-swallowed` skriver det ofullständiga programmet; en uppslukad rörelse stannar fortfarande vid den senast skrivna punkten, och en uppslukad cykel börjar fortfarande vid hålet. Varningar skickas till stderr, eller till `--log` när det anges, även vid det felet, och spårningen skrivs också. En logg skrivs endast när det finns varningar, så en gammal logg kan vara inaktuell; använd nya sökvägar för varje körning. Tolknings-, skript-, alternativ- och filfel returnerar ett fel. Verktyget skriver programmet, loggen och spårningen till en temporär fil bredvid målfilen och byter sedan namn på den så att den ersätter målfilen. Om en skrivning misslyckas anger felet filen, och ett program som redan fanns på den sökvägen förblir som det var: inget halvskrivet program lämnas under dess namn. Skicka inte dessa felsökningsutdata till en maskin som ett verifierat program.

## Litet komplett exempel

Den här postprocessorn skapar en textspårning, inte körbar G-kod. Den avvisar avsiktligt andra rörelsetyper så att en datapost som inte stöds förblir synlig. Spara den som `example.cps`:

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

Spara detta som `example.cnc` och kör kommandot ovan:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Utdata är exakt dessa fyra rader, som var och en slutar med en radbrytning:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
