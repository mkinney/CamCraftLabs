+++
title = "Postprocesora API"
description = ".cps manifests, āķfunkcijas, ieraksti, palīgfunkcijas un atkļūdošanas darbplūsma."
weight = 8
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

CamCraft postprocesors ir parasts JavaScript fails ar paplašinājumu `.cps`. Dzinis to izpilda vienu reizi un pēc tam katram ievades ierakstam izsauc tā āķfunkcijas. Tajā nav importu, failu sistēmas izsaukumu vai savienojumu ar vadības sistēmu. Izmantojiet šo uzziņu, lai pārbaudītu postprocesoru, kas ielādēts ar **Load post (.cps)**.

Šajā lapā ir aprakstīts paša CamCraft formāts. Tās avoti ir `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` un `crates/post/src/post/`. Pašreizējo darbību nosaka kods.

## Manifests

Manifesta vērtības iestatiet augšējā līmenī, pirms āķfunkcijām. Būla tipa spēju karodziņiem jābūt `true`. Iestatiet karodziņu tikai pēc tam, kad postprocesors īsteno šo darbību un ir to pārbaudījis. Deklarācija neīsteno vadības sistēmas atbalstu.

| Īpašība | Vērtība un nolūks |
|---|---|
| `description` | Cilvēkam lasāms postprocesora nosaukums, ko izmanto arī atteikumos. |
| `vendor` | Autora vai piegādātāja teksts. Jaunos projekta postprocesoros izmanto `"Camcraft"`. |
| `legal` | Juridisks vai izcelsmes teksts. |
| `certificationLevel` | Aprakstoši saderības metadati; tie neapliecina darbgalda drošību. |
| `minimumRevision` | Aprakstoši versijas metadati; tie neizvēlas dziņa semantiku. |
| `extension` | Izvades faila paplašinājums, piemēram, `"nc"`, lietotnes ģenerētajiem failu nosaukumiem. Atsevišķais CLI izmanto tam tieši norādīto izvades ceļu. |
| `setCodePage` | Saderības metadatu piešķīrums, ko izmanto esošie postprocesori; tas nekonfigurē izvades kodētāju. |
| `capabilities` | Skaitliska maska: 1 frēzēšanai, 2 virpošanai. Lietotne pēc tās nosaka, kuru vārpstu postprocesors vada. |
| `serves` | Darbgalda veida virkne vai masīvs: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Iebūvētajiem ir arī identitāte reģistrā. |
| `programUnits` | Atbalstītās programmas mērvienības, parasti `"mm inch"` vai `"mm"`. Pieprasījumam collās ir vajadzīgs `inch`. |
| `endUnits` | Mērvienību vārdi, piemēram, `"G20 G21"` vai `"G700 G710"`; `"note"` to vietā atbalsta piezīmi. Nepieciešams opcijai EndUnits. |
| `coolantModes` | Nolasa `Coolant` un ieraksta izvēlēto darbgalda dzesēšanas šķidruma kodu. Bez tā pieprasījumus, kas nav pilnas plūsmas dzesēšana (flood), noraida. |
| `afterModes` | Īsteno `AfterOperation`, tostarp pieprasītās apstāšanās vai pārvietošanos uz darbgalda atsauces punktu un apstāšanās uzstādījuma maiņai. |
| `liveTooling` | Īsteno radiālu apstrādi ar piedziņas instrumentiem, izmantojot vārpstas C leņķus. |
| `partInSpindle` | Frēzmašīnā ieraksta sadaļu ar detaļu darbvārpstā: sagataves `G43 H`, galda pozīcijas darba koordinātu sistēmas nulles punktu un `M3` vai `M4`, bez instrumenta maiņas, un X kā rādiusu. |
| `axisInversion` | Īsteno dziņa spoguļoto X/Y plūsmu, tostarp loku un kompensācijas izmaiņas. Nepieciešams arī WCS apvēršanai. |
| `probeAxisInversion` | Īsteno pārbaudītu zondēšanu uz spoguļotām darbgalda asīm. |
| `threadHands` | Nolasa `SpindleDirection` un ieraksta vārpstas griešanās virzienu, kas nepieciešams vītnes virzienam. |
| `workOffsetIndex` | Saņem `WorkOffset` kā numuru, kas sākas no 1. Bez tā nulles punkti 1–6 pienāk kā `G54`–`G59`. |
| `workOffsetMax` | Lielākais atbalstītais nulles punkta numurs; noklusējums ir 6. Derīga deklarācija ir vesels skaitlis no 1 līdz 1000. |
| `failOnWarning` | `true` noraida visu programmu, ja dzinis vai skripts ziņo par brīdinājumu. |
| `continuousThreading` | Īsteno skaidas laušanas iegremdējumus kā vienu sinhronizētu ķēdi. Vadības sistēmas rokasgrāmatā jābūt norādītam, ka sinhronizācija pāri secīgiem vadības programmas ierakstiem tiek atbalstīta. |
| `taperThreading` | Nolasa `TaperThread` un vītnes `Taper` (diametra izmaiņa uz garuma vienību gar vītni) un ieraksta konusveida vītni ar vadības sistēmas konusa vārdiem (`G32 X Z F` gājieni vai `G76` vārds `R` Fanuc virpas postprocesorā). Bez tā konusveida vītni noraida, to nekad neizvada kā taisnu. |
| `rotariesBeforeTraverse` | `true` norāda, ka skripts pie droša Z pagriež rotācijas asis katras sadaļas pozā pirms pirmās X/Y pārvietošanās. Pirmās pārvietošanās pārbaude tad nolasa sagatavi pašas operācijas pozā. Bez tā pārbaude nolasa visas pozas, ko var atstāt iepriekšējā programma. Lietotāja paša skripts, kas to deklarē, saņem piezīmi pie trajektorijas. |
| `uprightReturn` | `true` norāda, ka skripts katras tādas sadaļas sākumā, kura seko sasvērtai sadaļai, pirms tās pirmās X/Y pārvietošanās atvirza instrumentu līdz drošam augstumam un pagriež rotācijas asis nulles punktā. Bez tā dzinis noraida sadaļu, kas sākas bez norādīta leņķa pēc sadaļas, kura atstāja kādu rotācijas asi ārpus nulles punkta, un ziņojumā to nosauc. |
| `uprightReturnModel` | Darbgalda modeļa nosaukums, kuram `uprightReturn` ir spēkā, ja skripts raksta rotācijas asi tikai vienam darbgalda modelim, piemēram, `"FluidNC 4-axis"`. Uz jebkura cita darbgalda dzinis lasa skriptu kā tādu, kas nedeklarē `uprightReturn`. Bez tā deklarācija ir spēkā uz visiem darbgaldiem. |
| `traverseAtAxisTop` | `true` norāda, ka skripts katrā sadaļā atvirza instrumenta asi līdz tās gājiena augšējam punktam, apstājas, lai operators pārbaudītu instrumenta gala augstumu un X/Y trajektoriju, veic pirmo X/Y pārvietošanos šajā augšējā punktā un pēc tam pa sākumpunkta vertikāli nolaižas līdz programmētajam sākumam. Postprocesēšanas laikā pirmās pārvietošanās pārbaude tad salīdzina drošo augstumu ar sagataves augšu un tikai ar tām palīgierīcēm, kas atrodas šajā vertikālē. Bez tā pārbaude salīdzina drošo augstumu ar katru uzstādījuma palīgierīci. Šo deklarāciju ņem vērā tikai komplektā iekļautam postprocesoram: lietotāja paša skriptu lasa bez tās. Heidenhain Klartext postprocesors to iestata. |
| `manualToolChange` | Saraksts ar manuālās instrumenta maiņas režīmiem, kuriem skripts ieraksta apstāšanos, lai operators varētu pārbaudīt katru instrumenta maiņu, piemēram, `["manual-retract-top"]`. Režīmi ir tie, kas norādīti darbgalda `tooling.tool_change`: `manual` un `manual-retract-top`. Ja darbgaldam ir norādīts manuāls režīms, kura skripta sarakstā nav, dzinis atsaka, pirms tiek izpildīta kāda āķfunkcija, un ziņojumā nosauc režīmu, postprocesoru un darbgaldu. Skripts, kura sarakstā režīms ir, var arī noraidīt jebkuru darbgaldu, uz kura tā apstāšanās secība nav pārbaudīta, jo atvirzīšana un apstāšanās ir atkarīga no darbgalda parametriem. |
| `trunnionInverseKinematics` | `true` norāda, ka skripts ar postprocesoru izvada vienlaicīgu 5 asu sadaļu AC galda-galda darbgaldam bez RTCP (`controller.rtcp: false`). Dzinis katru programmas ierakstu pārrēķina darbgalda `X Y Z A C` (B ir 0) un katram padeves ierakstam piešķir apgrieztā laika padevi kā `InverseTimeFeed` (min^-1, priekš G93; null ātrajā pārvietošanā un pirmajā pozicionēšanas ierakstā). `FeedRate` saglabā mm/min. Dzinis noraida loku, fiksēto ciklu, frēzes kompensāciju, zondēšanas, vītņgriešanas, degļa vai strūklas datu ierakstu, nepilnīgu sasveramā rotācijas galda ģeometriju un aprēķinātu pozu ārpus norādītā lineāro asu gājiena, un ziņojumā to nosauc. Bez tā skripts saņem plūsmu nemainītu. |
| `trunnionDatum` | `true` norāda, ka skripts nolasa uzstādījuma abās pusēs balstītā sasveramā rotācijas galda stiprinājumu (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, katrs `X Y Z` milimetros) un katru sekcijas vadības programmas ierakstu raksta no šī darba koordinātu sistēmas nulles punkta. Ja PARAM nav, paliek tā noklusējuma vērtība: darbgalda apraksta faila `A.pivot`, detaļas nobīde nulle, darba koordinātu sistēmas nulles punkts C galda centrā. Bez šīs deklarācijas dzinis noraida sekciju, kurā norādīts kāds no šiem trim, nosaucot to vārdā. Izņēmums ir vienlaicīgas apstrādes sekcija, ko ar postprocesoru izvada `trunnionInverseKinematics` solis. |
| `lineEnding` | `"lf"` (noklusējums) vai `"crlf"`: katras programmas rindas beigas. Dzinis to nolasa pēc `onClose`, tāpēc `onOpen` var to iestatīt no deklarētas opcijas. Citas vērtības tiek noraidītas, nosaucot tās vārdā. |
| `linearizeArcs` | `true` katru loka ierakstu izvada kā taisnas hordas, izmantojot `onLinear`, vadības sistēmai bez G2/G3. Hordas izliekuma augstums ir `chordTolerance` (mm, 0.01, ja nav norādīts). Dzinis abus nolasa pēc `onOpen`; `chordTolerance`, kas nav pozitīvs skaitlis, tiek noraidīts, nosaucot to vārdā. |
| `explains` | `"paren"` vai `"semi"`. Postprocesoram saviem vadības programmas ierakstiem jāpievieno `explain(...)`. |
| `commentMax` | Maksimālais paskaidrojuma komentāra garums, ieskaitot norobežotājus; noklusējums 60. Kad Explain ir ieslēgts, tam jābūt veselam skaitlim no 8 līdz 255. |
| `explainWords` | Neobligātas dialekta nozīmes: teksts, `""`, lai nozīmi izlaistu, vai `{said: "...", takes: "S"}`, lai iekļautu vērtības vārdu. |
| `explainTool` | `"station-offset"` virpas instrumentu vārdiem, piemēram, T0101; citādi izmantojiet kopīgo instrumenta interpretāciju. |
| `declaredOptions` | Tipizētas opcijas, ko rāda resursdatora lietotne un ko pieņem caur CLI, MCP un skriptiem. Skatiet tālāk. |
| `wireEdm` | Realizē stieples sekcijas, arī to EDM elektroerozijas režīma iestatījumu kopu. |
| `floatingTapping` | Realizē tieši pieprasītu vītņošanu ar peldošo patronu. Tas nepārvērš stingro vītņošanu peldošajā vītņošanā. |
| `tapChipBreak` | Izvada vītņošanas ar skaidu laušanu pakāpienus (vītņošanas cikls, kurā `Q` ir lielāks par nulli) ciklā, kas saglabā vārpstas un padeves sinhronizāciju, vai noraida šādu vītņošanu, nosaucot to vārdā. Bez šīs deklarācijas vītņošana ar skaidu laušanu tiek noraidīta. To iestata tikai Fanuc postprocesors: `Q` pie `G84` pēc `M29 S`, kad ir ieslēgta tā opcija **Rigid tap M29 before G84**. |
| `fineBoring` | Realizē smalkās izvirpošanas ciklu ar tā izmērīto sānu nobīdi. |
| `millSpindleReverse` | Realizē M04 kreisā griezuma frēzēšanas instrumentam. |
| `leftHandTapping` | Nolasa `TapHand left` un izvada kreisās vītnes vītņošanas ciklu (G74 ar M04 Haas postprocesorā). Bez šīs deklarācijas kreisais vītņurbis tiek noraidīts. |
| `wcsRotation` | Realizē WCS pagriešanu vadības sistēmas pusē. Darbgaldam arī jānorāda koordinātu pagriešanas atbalsts. |
| `toolChangeMacros` | Neobligātas `{before: "...", after: "..."}` NC virknes ap pirmo instrumenta maiņu un katru atšķirīgu instrumenta numuru. Atkārtoti instrumentu numuri tāpat izsauc āķi. |

Definējiet `workOffsetName(n)`, lai lietotāja saskarnē parādītu vadības sistēmas nosaukumu indeksētajam nulles punktam `n`. Tas ir attēlošanas palīgs, nevis kustības āķis. Uzstādījumā ar detaļu vārpstā postprocesors katru sekciju izvada ar tās instrumenta galda pozīcijas darba koordinātu sistēmas nulles punktu, nevis ar uzstādījuma darba koordinātu sistēmas nulles punkta vietu. Atteikumā par pagrieztu darba koordinātu sistēmas nulles punktu ir nosaukts šis pozīcijas vārds. NC simulācija dara to pašu aktīvam uzstādījumam ar detaļu vārpstā: programma, kurā norādīts pozīcijas vārds, tiek noraidīta, atteikumā nosaucot konkrētos elementus (vārdu, galda instrumentu un uzstādījumu, un izsaucēja dots nulles punkts šo atteikumu neatceļ), un vārds, ko nenorāda neviena izmantotā pozīcija, tiek noraidīts kā neatbilstība, kurā nosaukti pozīciju vārdi. Postprocesors šādu sekciju izvieto XZ meridiānā un spoguļo `+X` pozīciju, ko simulācijas koordinātu sistēma nevar apgriezt atpakaļ. Postprocesora izvadītais G-kods nemainās. Pagriezts darba koordinātu sistēmas nulles punkts uzstādījumā ar detaļu vārpstā tiek noraidīts, norādot iemeslu: galda pozīcijas sekcija ir detaļas novietojums, skatoties no instrumenta, kas atrodas uz galda, un tajā nav WCS pagrieziena. NC simulācija noraida arī pagrieztu WCS, jo tā attēlo tikai nepagrieztu (ar asīm saskaņotu) WCS (sākumpunkts un ass zīme, bez pagrieziena).

Nedeklarēts `serves` neatļauj plazmas vai EDM darbus. Citos darbgaldos lietotne pārbauda arī to, vai postprocesors izmanto frēzēšanas vai virpošanas dialektu.

Katram `declaredOptions` ierakstam ir `type` un tam atbilstošs `default`. Tipi ir `boolean`, `integer`, `number`, `string` un `enum`. Neobligātie lauki ir `title`, `description`, `group`, `min` un `max`. Uzskaitījumam (enum) vajag netukšu `choices`: virknes vai `{id, title}` objektus. Piemēram: `declaredOptions = { pauses: {type: "boolean", default: false} };`. Postprocesors nolasa iegūto vērtību kā `postOptions.pauses`. Resursdatora lietotnes opciju nosaukumi, tostarp `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` un `BetweenSetups`, ir rezervēti.

## Āķu secība un argumenti

Inicializācija ielādē skriptu, pārbauda opcijas un atbalstītās koordinātu transformācijas un pēc tam publicē `machine`, `program`, `programTools` un `postOptions`. Tā vienu reizi izsauc `onOpen()`. Pēc tam ieraksti tiek izpildīti plūsmas secībā. Tabulā aprakstīti notikumi, nevis prasība izsaukt katru rindu. `onClose()` izpildās vienu reizi pēc pēdējā ieraksta.

| Notikums | Āķi un argumenti |
|---|---|
| Programmas sākums | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Pēc tam `SpindleSpeed` parametrs izsauc `onSpindleSpeed()` bez argumentiem. |
| `TOOL` | `onToolChange(number, name)` jebkuru instrumenta maiņas makro iekšpusē. |
| Sekciju robežas | `onSection()` un `onSectionEnd()`. Etiķete nav arguments. |
| Kustība | Vispirms `onCommand(name)`: `Rapid`, `Linear` vai `Circular`; pēc tam `onRapid()`, `onLinear()` vai `onCircular()`. Iegremdēšanai izmanto `onPlunge()`, ja tas ir definēts, citādi `onLinear()`. |
| Cikls | `onCommand("Drilling")`, tad `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` pozitīvam aiztures laikam un `onCycleEnd()`. |
| Brīdinājums | `onComment(text)`. Tas joprojām ir saskaitīts brīdinājums, pat ja āķis neko neizvada. |
| Kompensācija | `onRadiusCompensation(side)`, kur side ir `left`, `right` vai `off`. |
| Vītnes cikla robežas | `onThreadCycle()` un `onThreadCycleEnd()`. Tiešie kustību darba gājieni joprojām seko; postprocesoram, kas izmanto iebūvētu ciklu, šie gājieni pašam jāatfiltrē. |
| Detaļas pārvietošana | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Mērījuma pieprasījums | `onProbe()`. Tas ir nošķirts no zondēšanas kustības. |
| Zondēšanas kustība un rezultāts | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plazmas galvene un deglis | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Atzīme | `onMark()`: viena atzīme punktā, kur beidzās pēdējais kustības ieraksts, zem `PLASMA` galvenes, kurā norādīts `MARK<ms>`. `properties.MarkDwell` ir laiks sekundēs. `properties.MarkHead` ir `torch` vai `marker`; ja tas ir `marker`, `machine.markingHead` dod `dx`, `dy` (mm), `on` un `off` vai arī ir `null`, ja darbgalda apraksta failā nav norādīta marķēšanas galva. Dzinis noraida `MARK`, ja skriptā nav `onMark`, ja neviena galvene nenorāda aiztures laiku vai ja deglis ir aizdedzināts. |
| Plazmas THC bloķēšana | `onThcOff()` ieslēdz augstuma regulēšanas bloķēšanu pirms tās pirmās kustības. `onThcOn()` izbeidz bloķēšanu pēc tās pēdējās kustības. Abiem āķiem nav argumentu. |
| Plazmas degļa aiztures laiks | `onTorchDwell(seconds)`: aizdedzinātais deglis stāv uz vietas `seconds` (0.001 līdz 60) punktā, kur beidzās pēdējais kustības ieraksts, – tas ir stūra noteikuma aiztures laiks asā stūrī. Dzinis noraida `DWELL`, ja skriptā nav `onTorchDwell` vai ja neviens deglis nav aizdedzināts. |
| Plazmas nosauktais signāls | `onSignalOn()` ieslēdz signālu pirms tā pirmās kustības. `onSignalOff()` to izbeidz pēc tā pēdējās kustības. Abiem āķiem nav argumentu; nosaukums ir `properties.Signal`. |
| Ūdens griešanas strūkla | `onJetOn()` un `onJetOff()`: strūkla atveras pirms nākamā kustības ieraksta un aizveras pēc iepriekšējā, zem sekcijas `WATERJET` galvenes. |
| Programmas beigas | `onClose()` |

Šo kustību vai ciklu atfiltrē tikai burtiska vērtība `false` no `onCommand`. Dzinis saskaita atfiltrētos ierakstus un parāda tos trasējumā. Atfiltrēta kustība nepārvieto dziņa pozīciju: nākamais ieraksts sākas pēdējā punktā, ko programma ir ierakstījusi. Atfiltrēts cikls joprojām sāk nākamo ķēdi pie urbuma (X, Y, R). Programma ar atfiltrētu ierakstu ir nepilnīga. Lietotne to noraida un neraksta failu; atteikumā norādīts skaits un katrs postprocesora `message()`. Arī rīks `post` to noraida, ja vien nenorādāt `--allow-swallowed`. Dzīves cikla āķi, tostarp zondēšanas un degļa notikumi, apiet `onCommand`. Vairuma āķu var nebūt, taču dzinis noraida trūkstošus kompensācijas, aizsargātas zondēšanas vai degļa vadības āķus, kad parādās šie ieraksti. THC bloķēšanai un nosauktajiem signāliem ir nepieciešami abi pāra āķi un aizdedzināts deglis. Citai neatbalstītai darbībai jāizsauc `message()` ar skaidru iemeslu.

## Ievades ieraksti

`.cnc` plūsma sākas ar `; HSMW-CNC v1`. Bez šīs galvenes parsētājs pieņem mantoto `.cl` formātu. Ģeometrijā izmanto veselus mikrometrus; padeves ir mm/min, reizinātas ar 1000; rotācijas vārdos izmanto milligrādus. Āķi saņem milimetrus, mm/min, grādus un sekundes. Parsētājs mantotos cikla marķierus sakārto programmas secībā, pirms piešķir ierakstu indeksus trasējumam.

| Ieraksts | Saturs |
|---|---|
| `PARAM name value` | Nosaukta vērtība; virknēs var būt atstarpes. Reālajām vērtībām rakstītājs izmanto sešas zīmes aiz komata. |
| `WARN text` | Verifikācijas brīdinājums, saskaitīts un nodots `onComment`. |
| `TOOL number name` | Bibliotēkas instrumenta numurs, skaitot no 1, un tā nosaukums. |
| `SECTION label` / `ENDSECTION` | Operācijas robežas. |
| `Rapid X i Y i Z i` | Ātrās pārvietošanas absolūtais galapunkts. |
| `Feed X i Y i Z i F i` | Padeves kustības absolūtais galapunkts un padeve. |
| `Plunge X i Y i Z i F i` | Iegremdēšanas absolūtais galapunkts un padeve. |
| `Arc CW` vai `Arc CCW`, kam seko XYZ/F un divi centra vārdi | `I J` izvēlas XY, `I K` izvēlas XZ, `J K` izvēlas YZ. Centri ir absolūti, neraugoties uz īpašības nosaukumu `IJKIncrement`. |
| Kustības sufikss `A i B i C i` | Uzdotie instrumenta leņķi. Tie nosaka instrumenta gala atrašanās vietu; tie nenozīmē pagrieziena punkta kompensāciju. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Iebūvētais cikls. R ir atvirzīšanas augstums, ENTRY ieiešanas augstums, Q pakāpiena dziļums, P aiztures laiks milisekundēs, AT ķēdes enkurpunkts. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Ieslēgt vai atcelt kompensāciju nākamajā kustībā. Bez WEAR tālākā trajektorija ir detaļas kontūra; ar WEAR (nodilums) tā ir griezēja centra trajektorija. |
| `THREAD …` / `THREAD END` | Iebūvētā vītnes griešanas cikla apraksts ap tieši norādītiem darba gājieniem. Obligātie vārdi ir uzskaitīti tālāk. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Detaļas pārvietošana; pārneses pozīcijas numurē no 1. |
| `PROBE i` | Mērījuma pielaides pieprasījums. |
| `GUARD x y z F feed` | Aizsargāta zondes pozicionēšana ar apstāšanos pie saskares. |
| `TOUCH x y z EXPECT x y z F feed M index` | Zondēšanas mērķis, gaidāmais nostrādes punkts, padeve un mērījuma indekss. Ja mērījuma nav, lietojiet `-`. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementāla atvirzīšanās pēc zondes nostrādes, gaidāmais galapunkts un padeve. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Zondēšanas rezultāts: iestatīt nulles punktu n (0–5) vai tikai apstiprināt. Izmērītajām asīm atkārtojiet AXIS grupas. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Sekcijas griezuma platums, augstumi, aizture, kompensācija un padeves režīms. Nenorādītie augstumi un aizture ir vadības sistēmas automātikas ziņā. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, pēc izvēles `PARENTid SMALLfactor` | Sākt kontūru; SMALL ir padeves koeficients, reizināts ar 1000. |
| `TORCH OFF Cid` | Beigt to pašu kontūru. Kamēr deglis ir aizdedzināts, ātrā pārvietošana nav atļauta. |
| `MARK` | Viena atzīme (centra punktējums) iepriekšējā kustības ieraksta beigās. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Plazmas degļa augstuma fiksācija un nosaukti signāli. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Ūdens strūklas sadaļas galvene pirms tās `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Atver vai aizver strūklu vienai kontūrai. |
| `START X i Y i Z i` / `END` | Mantoti pozīcijas marķieri, ko apstrādā bez āķa. |

Ciklu veidi ir `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` un `FINEBORE`. Parsētājs pieņem arī kopā vai atsevišķi rakstītus atslēgvārdus ar vērtībām, piemēram, `X1000`, `X 1000`, `X:1000` vai `X=1000`. Vītnes ierakstiem ir nepieciešams `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; neobligātie karodziņi ir `ALT 1`, `REP 1`, `DIP 1` un `AIR 1` (cikla ātrā pielikšana notiek brīvā gaisā). LEAD ir decimāla vērtība milimetros; ANGLE ir grādos. Pārējie ģeometrijas vārdi ir mikrometros. HAND ir `right` vai `left`.

## Āķiem pieejamās īpašības

`properties` (arī `W`) satur uzkrātos parametrus un pašreizējā ieraksta vērtības. Pirms neobligāto vērtību izmantošanas pārbaudiet tās. Trūkstošu rotācijas asu vārdu nav vispār, nevis tie ir nulle. Izvadei darba koordinātu sistēmā atņemiet `OriginX/Y/Z` no absolūtajām pozīcijām. Neatņemiet sākumpunktu no inkrementiem. Dzinis pirms āķiem piemēro deklarētās WCS un darbgalda asu transformācijas.

| Īpašības | Nozīme |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punkts pirms ieraksta un tā galapunkts, mm. Ciklam XYZ ir centra XY un apakšas Z. |
| `A`, `B`, `C` | Neobligātie komandētie leņķi grādos. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Absolūtā centra objekts `{I,J}`, `{I,K}` vai `{J,K}`; plakne `XY`, `XZ`, `YZ`; virziens `CW` vai `CCW`. |
| `FeedRate` | Padeve mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Instrumenta identitāte un ģeometrija. Stūra rādiuss ir iekļauts tikai tad, ja tas ir pozitīvs. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; neobligāti `reverse` vārpstas pieprasījumi; neobligāts `radial` darbs ar dzenamo instrumentu. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Nobīdes indekss vai mantots G vārds un uzstādījuma sākumpunkts mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Sagataves robežas un virpošanas rotācijas rādiuss mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Apvērstie X/Y burti; WCS pagrieziena leņķis grādos; rotācijas režīms `bake` vai `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Dzesēšanas šķidruma pieprasījums, darbība sadaļas beigās un nākamā uzstādījuma nosaukums uzstādījuma maiņai. Nenorādīts dzesēšanas šķidrums nozīmē Flood; nenorādīta darbība nozīmē turpināt. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Sadaļas augstumi mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitāte un komentāri; virpošanas instrumenta orientācija 1–9 nosaka arī virsotnes vadības punktu tām virpošanas sadaļām, kurām tas ir piemērojams. |
| `command` | Kustības vai dzīves cikla notikuma nosaukums. |
| `Advance`; `From`, `To`; `Tolerance` | Ielādes pabīdījums mm, pārvietošanas stacijas, mērījuma pielaide mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Puse, rādiuss mm un `control` vai `wear`. |
| `CycleType`, `TappingMode` | Cikla nolūks; FLOATINGTAP kļūst par `TAP` ar `floating`, savukārt TAP izmanto `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Cikla atvirzīšanas/ieiešanas augstumi, peck mm, aiztures laiks sekundēs, padeve; mantota cikla padeve var būt null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Izvērstās ķēdes padeve un zemākā Z vērtība; smalkās izvirpošanas sānu nobīde. Šīs vērtības var būt null, ja tās nav pieejamas. |
| `LinearMovementIncludeOpts` | `{L:[1]}` iegremdēšanas kustībām. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Vītnes cikla galapunkts un izmēri. Leņķi ir grādos, garumi mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Vītnes cikla loģiskās vērtības. Arī iepriekšējs PARAM var nosaukt ChipBreakDips. |
| `SetWorkOffset` | Zondēšanas rezultāta mērķis: **skaitot no 0**, 0–5 atbilst G54–G59; -1 neiestata nevienu. Tas atšķiras no WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Zondēšanas pieskāriena nominālais nostrādes punkts mm, zondēšanas padeve mm/min un mērījuma indekss (-1, ja nav). Arī zondēšanas aizsargkustība izmanto Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Zondes atkāpšanās inkrementālā kustība mm. Tās EXPECT punkts atjaunina dziņa pozīciju. |
| `Axes` | Zondēšanas rezultātu masīvs ar `{Axis, Expected, Measures}`: ass burts, sagaidāmā koordināta mm un mērījumu indeksi. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Griezuma platums mm; `control`/`computer`; neobligāti augstumi mm un aizture sekundēs; `auto`/`stated`; apgriezts virziens. Tiek notīrīts pie ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Degļa kontūras identifikators, `outer`/`inner`/`open`, neobligāta vecākkontūra un padeves koeficients. |
| `EdmCondition`, `WireSide` | Stieples režīma iestatījumu kopas identifikators un `die`/`punch` komentārs. Stieples kustības apraksta stieples centra trajektoriju. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Iegremdes elektroerozijas režīma iestatījumu kopa, elektroda uztveršana mm, orbitēšanas veids un rādiuss. Pašreizējais iegremdes elektroerozijas postprocesors atsaka orbitēšanu. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Konusa leņķis grādos, augšējās vadotnes nobīdes mm vai 4 asu savienojuma apraksts. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Konuss ar leņķa vārdu: `angle`, `mitre`/`cone`, programmētā plakne Z, leņķis ar zīmi. Attiecīgos gadījumos tie aizstāj U/V. |

## Globālie mainīgie un ievada palīgfunkcijas

`currentPosition` ir `{X,Y,Z}` pozīcija pirms pašreizējā kustības ieraksta. `program` satur `{number, numbered, comment}`; `programNumber` ir tas pats numurs. Noklusējuma numurs ir 1; noklusējuma komentārs ir tukšs. `programTools` ir `{number, name, diameter, kind}` masīvs galvenēm. `postOptions` satur izsaucošās programmas izvēles un atrisinātās deklarētās opcijas. Programmas mērvienībai izmantojiet `postOptions.Units` (pēc noklusējuma `mm`). Izvadei collās daliet garumus un padeves ar 25.4 un pirms kustības ierakstiet mērvienību režīmu. `machine.units` apraksta paša darbgalda apraksta faila mērvienības.

`machine` sniedz nosaukumu/modeli, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` un `safeRetractZ`. Darbgalda veids un EDM dati ir iekļauti, kad tas ir piemērojams. Nezināms atvirzīšanas augstums ir null. Nekad nepieņemiet, ka darbgalda Z0 ir drošs. RTCP izvadei ir nepieciešams darbgalda ģeometriskais atbalsts.

| Palīgfunkcija | Darbība |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Pievieno gaidošajai rindai. writeWord ignorē null, undefined un tukšas virknes. |
| `writeln(s)` | Pievieno un izvada gaidošo netukšo rindu. |
| `writeBlock(...parts)` | Izvada gaidošo rindu, savieno netukšās daļas ar atstarpēm un izvada vadības programmas ierakstu. |
| `writeAddress(letter, value, dp)` | Pievieno burtu un formatētu skaitli; ignorē null/undefined vērtības. Atstarpi nepievieno. |
| `writeComment(s)` | Izvada iekavas; iekšējās iekavas un vadības rakstzīmes aizstāj ar atstarpēm. |
| `writeBlankLine()`; `linesWritten()` | Izvada tukšu rindu; iztukšo buferi un atgriež izvades rindu skaitu. |
| `getProperty(k)`; `setProperty(k,v)` | Nolasa vai maina pašreizējo īpašību objektu. |
| `message(s)` | Pievieno brīdinājumu. Tas neizvada NC tekstu un bloķē lietotnes rakstīšanu failā. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Fiksēts decimālciparu skaits ar noņemtām beigu nullēm; pēc noklusējuma 3 cipari aiz komata. Nederīgi skaitļi kļūst par `"0"`; vispirms pārbaudiet tos. Šīs funkcijas nepārveido mērvienības. |
| `formatFeed(v)` | Noapaļo pozitīvu galīgu padevi līdz veselam skaitlim; nederīgas vai nepozitīvas vērtības kļūst par `"0"`. |
| `setLanguageVersion(v)` | Tiek pieņemts un ignorēts. |
| `explain(...words)` | Skaidrojuma komentārs vai tukšs teksts, ja Explain ir izslēgts. Pieņem arī vienu masīvu. Postprocesoram tas ir jāpievieno. |
| `rotaryRate(letter)` | Darbgalda rotācijas asu padeves ierobežojums, bet, ja tā nav, ātrās pārvietošanas ierobežojums, grādos/min; 0, ja nav norādīts. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Ierobežo padevi, izmantojot lineāro garumu mm un `[degrees, degrees/min]` pārus. Režīms ir `composite` vai `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Atgriež `{feed,capped}` vai `{refuse:text}` postprocesora izvadītajai ģeometrijai. prev satur iepriekšējos leņķus; step un origin apraksta izvades noapaļošanu. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Nolasa atpakaļ noapaļoto padevi mm/min; izveido piesardzīgi noapaļotu ierobežoto F vārdu vai tukšu tekstu, ja vērtība ir zem izmantojamā minimuma. |

Dzinim pieder izvades buferis `OUT`, gaidošā `LINE` un brīdinājumu masīvs `MESSAGES`. Izmantojiet palīgfunkcijas, nevis mainiet šos buferus tieši. Noklusējuma `onComment` atkārto tekstu. Noklusējuma detaļu āķi raksta komentārus; noklusējuma `onProbe` pielaidi ieraksta kā komentāru. Šīs noklusējuma funkcijas nerealizē padevēju, pārvietošanu starp stacijām vai mērīšanas protokolu.

Nepaļaujieties uz laiku vai nejaušību. Vienādai ievadei jādod vienāda izvade. Āķiem ir ierobežoti cilpu, rekursijas, steka un izvades budžeti. Ierobežojuma pārsniegšana ir kļūda, nevis atļauja publicēt nepilnīgu programmu.

## Atteikumi: cēlonis un labojums

Lietotne pārbauda dokumentu pirms postprocesora palaišanas. Tā noraida arī jebkuru dziņa brīdinājumu. Atteikuma gadījumā tā atstāj esošo izvades failu nemainītu. Atsevišķajam rīkam brīdinājumu apstrāde ir citāda, tā aprakstīta tālāk. Ziņojumos pirms šajā tabulā esošā teksta var būt operācijas, uzstādījuma, darbgalda vai postprocesora nosaukums. Izlasiet šos nosaukumus, lai atrastu skarto iestatījumu.

| Ziņojuma teksts vai vārdi, pēc kuriem to var atpazīt | Cēlonis un labojums |
|---|---|
| `no operations to post` / `every operation is suppressed` | Izveidojiet operāciju vai iekļaujiet kādu programmā. |
| `fix the tool before posting` | Trūkstošs vai nepiemērots instruments. Pirms ģenerēšanas izvēlieties derīgu instrumentu. |
| `no toolpath yet - generate it first` | Ģenerējiet nosaukto operāciju. |
| `inputs moved since generation - regenerate before posting` | Ir mainījušies ievaddati. Ģenerējiet operāciju no jauna un pārbaudiet to. |
| `post blocked -` un tam sekojošas pārbaudes problēmas | Novērsiet nosaukto nevēlamas instrumenta iegriešanās detaļā, sadursmes, ierobežojuma, sagataves nostiprināšanas, pārskatīšanas vai uzstādījuma problēmu. Skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md). |
| Darbgalda veida un postprocesora neatbilstība; `serves` | Izvēlieties postprocesoru faktiskajam darbgalda veidam. Pielāgotam postprocesoram jānorāda veidi, kurus tas realizē. |
| Programmas mērvienība / `programUnits` | Izvēlieties atbalstītu programmas mērvienību vai šai mērvienībai pārbaudītu postprocesoru. |
| `EndUnits` / `endUnits` | Noņemiet pieprasīto mērvienību maiņu beigās vai izmantojiet postprocesoru, kas to realizē. |
| `Explain G-code is on` | Atspējojiet Explain vai realizējiet atbalstītu komentāra formu. Izlabojiet nederīgu commentMax vai skaidrojumu tabulu. |
| `does not declare coolantModes` | Izmantojiet Flood vai postprocesoru, kas nolasa pieprasīto dzesēšanas šķidrumu. Arī trūkstošs darbgalda dzesēšanas šķidruma kods ir jālabo. |
| `does not declare afterModes` | Izmantojiet Continue, izvēlieties piemērotu Between setups režīmu vai izmantojiet postprocesoru, kas ieraksta nepieciešamo apturēšanu/atgriešanos atsauces punktā. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` vai `millSpindleReverse` | Postprocesors nevar izteikt pieprasīto vārpstas/vītnes darbību. Izvēlieties pārbaudītu postprocesoru, kas to atbalsta; nepievienojiet tikai karodziņu. |
| `floatingTapping is not declared` / smalkās izvirpošanas nobīde vai iespēja | Izmantojiet postprocesoru, kas realizē šo ciklu. Smalkajai izvirpošanai pārbaudiet ģenerēto sānu nobīdi. Fanuc postprocesors ieraksta `G76` ar `Q` tikai tad, ja darbgalda apraksta failā ir norādīts `spindle.orientation: true` un `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` vai `-Y`, kā to nosaka vadības sistēmas parametrs No. 5101) un operācijas nobīde ir šajā virzienā. |
| `does not declare tapChipBreak` | Izmantojiet Fanuc postprocesoru ar ieslēgtu tā opciju **Rigid tap M29 before G84** vai izvēlieties parasto vītņurbja ciklu. Nepievienojiet tikai karodziņu: vadības sistēmai jāsaglabā vārpstas un padeves sinhronizācija, kamēr vītņurbis tiek izgriezts ārā. |
| `work offset … is not a work offset number` | Iestatiet veselu nobīdes numuru no 1 līdz 1000, ievērojot postprocesora ierobežojumu. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Izvēlieties nobīdi, ko atbalsta vadības sistēma/postprocesors, vai izmantojiet postprocesoru, kas to atbalsta. |
| `axisInversion` / `probeAxisInversion` / atteikums invertētas ass dēļ | Izmantojiet postprocesoru, kas pārbaudīts faktiskajai asu konfigurācijai. Izlabojiet neatbalstītu darbgalda ass definīciju. |
| `WcsRotation Control` / `wcsRotation` | Izmantojiet Bake into XY vai atbalstītu vadības sistēmu un postprocesoru. Rotāciju vadības sistēmā nevar apvienot ar invertētām asīm. |
| `on a rotated work offset is not supported` | Nosauktajai zondēšanas, EDM, vītņgriešanas, dzenamā instrumenta, rotācijas ass vai ne-XY loka darbībai izmantojiet nepagrieztu uzstādījumu. |
| `does not define onRadiusCompensation` | Izmantojiet datora kompensāciju vai realizējiet vadības sistēmas kompensācijas āķus un drošas pieejas un atejas kustības. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` vai `onProbeResult` | Izmantojiet postprocesoru ar nepieciešamo aizsargātās zondēšanas protokolu. Parasta padeve nav drošs aizstājējs. |
| `wireEdm` / `does not serve a sinker EDM` | Izvēlieties pareizo EDM postprocesoru un norādiet tam darbgalda režīmu iestatījumu/kodu datus. |
| Degļa/galvenes/kontūras brīdinājums | Izlabojiet plūsmu: viena galvene, savstarpēji atbilstoši ON/OFF identifikatori, nekādas ātrās pārvietošanas, kamēr deglis deg, un neviens deglis nedrīkst degt sadaļas vai programmas beigās. Realizējiet abus degļa āķus. |
| `post blocked - … warning(s)` | Apskatiet katru brīdinājumu, arī plūsmas WARN un skripta message izsaukumus. Novērsiet cēloni un palaidiet postprocesoru vēlreiz. |
| `post engine:` / skripta kļūda / parsēšanas kļūda | Izlabojiet nosaukto pirmkoda rindu, ievades ierakstu, opciju vai darbgalda datus. |
| `post output line limit exceeded` / cilpas vai rekursijas ierobežojums | Novērsiet nekontrolētu izvēršanos vai rekursiju. Neizmantojiet nepilnīgu izvadi. |

Postprocesori var atteikt arī konkrētas vadības sistēmas ierobežojumu dēļ: vārpstas ātrums, droša atvirzīšana, drošais augstums, fiksētā cikla padeve, vītņurbšanas atbalsts vai EDM režīma iestatījumu kopa. Izmantojiet nosaukto faktu, lai izlabotu darbgalda datus vai operāciju. Saglabājiet atteikumu, kamēr vadības sistēmas darbība nav apstiprināta.

## Postprocesora palaišana atsevišķi

No pirmkoda darba kopijas uzbūvējiet tikai atsevišķo rīku:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Instalētajās versijās `post` var izsaukt tieši (operētājsistēmā Windows `post.exe`). Pievienojiet `--machine path/to/machine.mch`, lai norādītu darbgalda datus. Deklarētajām opcijām pievienojiet `--option key=value`, ko var atkārtot; rīks pārbauda atslēgu, tipu un diapazonu. `--units` pieņem tikai `mm` vai `inch`. `--program <n>` iestata O-vārda programmas numuru (no 1 līdz 99999), bet `--comment <text>` — programmas komentāru O-vārda rindā. Piemēram, `--option airTest=true` dod Haas programmu pārbaudei gaisā (air-test). Trīs pozicionālie faila ceļi vienmēr ir skripts, ievades plūsma un izvades programma.

Izlasiet `example.nc`, brīdinājumu sarakstu un `trace.txt`. Izsekojuma blokā ir nosaukts ievades ieraksts un rindas, ko tas radījis. Pie izfiltrēta ieraksta ir rakstīts `(no output)`; galvenes un beigu blokiem nav ieraksta indeksa. JavaScript diagnostikas ziņojumi norāda uz `user.cps` ar pozīcijām, kas skaitītas no 1.

**Šis rīks neveic dokumenta verifikācijas pārbaudi.** Tas ieraksta izvadi un atgriež veiksmīgu rezultātu pat tad, ja dzinējs ziņo par brīdinājumiem. Ir viens izņēmums: ja `onCommand` ir izfiltrējis ierakstu, rīks programmu neieraksta un atgriež kļūmi. `--allow-swallowed` ieraksta nepilnīgo programmu; izfiltrētas kustības gadījumā pozīcija joprojām paliek pēdējā ierakstītajā punktā, un izfiltrēts cikls joprojām sākas pie urbuma. Brīdinājumi tiek izvadīti uz stderr vai uz `--log`, ja tas ir norādīts, arī šīs kļūmes gadījumā, un tiek ierakstīts arī izsekojums. Žurnāls tiek ierakstīts tikai tad, ja ir brīdinājumi, tāpēc vecs žurnāls var būt novecojis; katrai palaišanai izmantojiet jaunus faila ceļus. Parsēšanas, skripta, opciju un failu kļūdas atgriež kļūmi. Rīks ieraksta programmu, žurnālu un izsekojumu pagaidu failā blakus mērķa failam un pēc tam pārdēvē to, aizstājot mērķa failu. Ja rakstīšana neizdodas, kļūdas ziņojumā ir nosaukts fails, un programma, kas šajā ceļā jau bija, paliek, kāda tā bija: ar tās nosaukumu nepaliek līdz pusei uzrakstīta programma. Nesūtiet šo atkļūdošanas izvadi uz darbgaldu kā verificētu programmu.

## Neliels pilnīgs piemērs

Šis postprocesors izveido teksta izsekojumu, nevis izpildāmu G-kodu. Tas apzināti atsaka citus kustību veidus, lai neatbalstīts ieraksts paliktu redzams. Saglabājiet to kā `example.cps`:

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

Saglabājiet šo kā `example.cnc` un izpildiet iepriekš minēto komandu:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

Izvade ir tieši šīs četras rindas, un katra beidzas ar jaunas rindas rakstzīmi:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
