+++
title = "3D frēzēšanas operācijas"
description = "Pa vienai sadaļai katram 3D frēzēšanas veidam: kam tas paredzēts, tā galvenie iestatījumi un noklusējumi, ko tas atlasa un kādus atteikumus jūs visticamāk sastapsiet."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa ir uzziņa par veidiem, kas ietilpst [operāciju](@/guide/operations/_index.md) lentes grupā **Milling 3D**: 3D Pocket, 3D Finish (galapstrāde) un Deburr (atskarpju noņemšana). Par pašām cilnēm un to, ko atlasa klikšķis, skatiet minēto lapu; par to, ko atteikums nozīmē kopumā, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir mm (collās collu dokumentā), padeves mm/min (in/min). Tālāk norādītie noklusējumi ir tie, ar kuriem sāk tikko izveidota operācija: padeve 1200, iegremdēšanas padeve 300, līdzfrēzēšana ieslēgta, drošais augstums 25 virs sagataves augšas, augša pie modeļa augšas, apakša pie modeļa apakšas, pielikšanas dziļums 5 un sānu pielikšana 3. Operācija, kurai mainīts veids, saglabā skaitļus, kas tai jau bija. Jauna 3D Pocket operācija, kas izveidota ar instrumentu, nosaka ieiešanas spirāles izmēru kā 0.4 x instrumenta rādiuss, noapaļotu līdz 0.01 mm un ierobežotu ar instrumenta rādiusu. Bez instrumenta sākotnējais spirāles rādiuss ir 1.

Visi trīs veidi strādā pēc paša modeļa: apgabals, kurā tie strādā, ir modeļa ēna, skatoties no augšas, bet līmeņi, virsmas un malas tiek ņemtas no modeļa fasetēm. Deburr (atskarpju noņemšana) var sašaurināt savu malu kopu ar atlasītām ķēdēm, kā aprakstīts tālāk. 3D Pocket un 3D Finish (galapstrāde) izmanto cilnes Geometry iestatījumus Boundary (ierobežošanu, nobīdi, papildu robežas), lai apstrādātu mazāku apgabalu; **3D Pocket** atbalsta arī **Do not touch** aizsargātas skaldnes un malas (turot asmeņus, kātu un turētāju drošā attālumā katrā griezumā, ieiešanā, čaulas pacēlumā, atlikuma gājienā un ātrajā savienojošajā kustībā ar iestatīto **Clearance** plus **Stock to leave**; kamēr tās ir atlasītas, tās ir izceltas skata logā). Deburr nav apgabala, ko ierobežot.

**Nesaderīgas faila izmaiņas:** Do not touch aizsardzība izmanto projekta formāta versiju 73. Būvējumi, kas lasa tikai versiju 72 vai vecāku, jaunāko failu noraida, nevis atmet aizsardzību. Vecāki projekti tiek ielādēti ar tukšu aizsardzību. Ja jums vajadzīgs vecāks būvējums, saglabājiet vecāku kopiju.

Pēc detaļas orientētā frēzēšanas uzstādījumā **3D Pocket**, **3D Adaptive** un **3D Finish** nolasa modeli, augstumus un apgabala vadīklas šī uzstādījuma koordinātu sistēmā. Tajā tiek atbalstītas atlasītas avota skaldnes un Boundary vadīklas. Tas neiespējo operācijas plaknes sagāšanu vai citus nepārbaudītus veidus; tie joprojām saņem atteikumus, kuros tie ir nosaukti. Skatiet [Uzstādījumi](@/guide/set-up/setups.md).

Katrs veids pārbauda savu instrumentu: 3D Pocket griež ar plakanu gala frēzi, ball-nose vai bull-nose frēzi, 3D Finish (galapstrāde) ar ball-nose frēzi (vai, tikai tā Waterline šablonā, ar plakanu gala frēzi vai bull-nose frēzi), Deburr (atskarpju noņemšana) ar fāzes frēzi (chamfer mill). Nepareizs instruments tiek noraidīts, ziņojumā to nosaucot ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), un, ja dokumentā nav piemērota instrumenta, tiek norādīts pievienot tādu instrumentu bibliotēkai.

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Piemēri**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Skats uz rupjapstrādes gājieniem secīgos līmeņos ap 3D modeli.](../../../operation-paths.svg#Pocket3D)

**Paredzēts:** 3D detaļas rupjapstrādei līmeni pa līmenim, no Top Z lejup līdz Bottom Z. Katrā līmenī instruments izņem materiālu ap to materiālu, kas paceļas virs šī līmeņa, tāpēc līmeņi seko modeļa formai, nevis vienai plakanai apakšai. Izvēlieties to 2D Pocket vietā, ja detaļai ir 3D forma, un atstājiet uz sagataves materiālu, ko noņemt ar 3D Finish (galapstrādi).

**Atlasa:** nekas nav jāatlasa; rupjapstrāde notiek ap visu modeli. Operācijas, kas programmā ir pirms šīs, tiek ņemtas vērā: tā griež tikai tur, kur to materiāls vēl ir palicis.

Visa modeļa rupjapstrādes trajektorija izņem materiālu līdz sagataves kontūrai, ieskaitot sagataves materiālu tālu ārpus modeļa silueta. Pie ierobojuma ar vaļēju malu tā iet tālāk par vaļējo malu, lai neatstātu instrumenta rādiusa izciļņu. Citas detaļas paliek aizsargātas; trajektorija, kas iegriež kādā no tām, rada brīdinājumu, un to nevar izvadīt caur postprocesoru. Atlasītie un ar Boundary ierobežotie apgabali saglabā savas norādītās robežas. **3D Adaptive** izmanto šo pašu rupjapstrādes trajektoriju ar savu adaptīvo stratēģiju.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Pielikšanas dziļums | 5 |
| Augstumi | Pārlēciens zem drošības augstuma (Retract Z) | izslēgts: katra savienojošā kustība paceļas līdz Clearance Z |
| Gājieni | Sānu pielikšana (stepover) | 3 |
| Gājieni | Galapstrādei atstātais materiāls | 0 |
| Gājieni | Stratēģija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gājieni | Pass starts at | Auto (Inside, Outside: nolasa Waterline, Offset rings un tie Adaptive līmeņi, kas rezerves variantā tiek griezti ar Offset rings) |
| Gājieni | Optimal load (% no D) | apmēram 14.6 (izmanto Adaptive un Offset rings) |
| Gājieni | Metode (tikai Adaptive) | Spiral (Trochoidal, trohoidāls) |
| Gājieni | Nobīdītās čaulas | izslēgts |
| Gājieni | Atlikuma rupjapstrāde | izslēgts |
| Gājieni | Padeves optimizācija | izslēgts |
| Lead in / Lead out | Ieiešana materiālā | Helix, rādiuss pēc instrumenta izmēra (1 bez instrumenta); pieejama arī nolaišana (Plunge), Ramp un Arc |
| Lead in / Lead out | Starp gājieniem / Starp līmeņiem | Palikt lejā / Drošā plakne |

Adaptive plāno katru līmeni ar nemainīgu slodzi; līmenis, ko tā plānotājs noraida, tiek griezts ar Offset rings, un trajektorijā tas ir norādīts. Šāds līmenis sāk gredzenus tur, kur norāda **Pass starts at** (Inside vai Outside); ar Auto tas saglabā Offset rings secību, un trajektorijas piezīmē ir nosaukta puse. Adaptive stratēģijā **Method** izvēlas Spiral vai Trochoidal (trohoidāls). Trochoidal notīra katru līmeni ar cilpām, kas paliek šī līmeņa apgabala iekšpusē. Cilpas ieiet materiālā pa savu spirālveida urbumu un savienojas pa atvirzīšanas plakni, tāpēc trohoidālā līmenī Entry un savienojošo kustību iestatījumi netiek nolasīti. Līmeni, ko cilpas nevar izgriezt, izgriež pēc Spiral plāna, un trajektorijā ir nosaukts tā Z. Offset shells un Rest roughing saglabā Offset rings. **Offset shells** ļauj gredzeniem starp līmeņiem sekot modeļa virsmai, tāpēc stāva siena tiek griezta kā ar waterline, nevis pakāpienveidā. **Rest roughing** pievieno noslēdzošu līmeņu virkni ar pusi soļa tam, ko līmeņi atstāj neizņemtu. **Feed optimization** smagākos griezumos samazina padevi zem programmētās (nekad nepaaugstina virs tās).

**Platākā sānu pielikšana.** Sānu pielikšana, kas ir platāka par to, ko nofrēzē instrumenta gals, atstāj grēdas starp Zigzag un Auto rindām vai neapstrādāta materiāla stabu Waterline gredzenu vidū. Tāpēc robeža ir atkarīga no instrumenta gala, un gredzeniem tā ir puse no rindu sānu pielikšanas:

| Instruments | Zigzag un Auto | Waterline |
|---|---|---|
| Gala frēze ar asiem stūriem | diametrs | puse no diametra |
| Gala frēze ar noapaļotiem stūriem | plakanā daļa (diametrs mīnus divi stūra rādiusi) vai 0.6 no diametra, atkarībā no tā, kas ir lielāks | puse no tā |
| Frēze ar lodveida galu | 0.6 no diametra | 0.3 no diametra |
| Frēze ar maināmām plāksnītēm, kuras galvenais leņķis plānā ir mazāks par 90 grādiem | plakanā daļa galā: 48.4 mm 45 grādu gala virsmu frēzei, lai gan tās norādītais diametrs ir 60 mm | puse no plakanās daļas galā: 24.2 mm |

Lodveida gala instruments vai gala frēze ar noapaļotiem stūriem un lielu stūra rādiusu pie savas robežas atstāj grēdas, kas nepārsniedz desmitdaļu no tā diametra.

Lielāka sānu pielikšana tiek noraidīta ar paziņojumu, kurā tā ir nosaukta ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"). Rotary Offset un Multi-Axis Rough ir tādi paši ierobežojumi.

Kad **3D Adaptive** pāriet atpakaļ uz Offset rings, tā parāda brīdinājumu **Adaptive fell back to Offset rings**, kurā saskaitīts pa vienam par katru līmeni (un apgabalu), kur notikusi šāda pāreja. Operācijas lapas statusā zem brīdinājuma ir uzskaitīta katra piezīme par pāreju: piezīmēs nosaukts katrs apgabals un iemesls, kāpēc adaptīvais plānotājs to nevarēja apstrādāt. Piemēram, nobīdīta čaula saglabā Offset rings, jo adaptīvā plāna paceltās atgriešanās kustības tiek pierādītas uz plaknes. Brīdinājums par pāreju ir informatīvs: **postprocesēšana netiek bloķēta**, jo gredzeni joprojām tiek pārbaudīti. Brīdinājums par sadursmi vai nevēlamu iegriešanos detaļā joprojām bloķē postprocesēšanu. Lai mainītu plānu, apskatiet nosaukto apgabalu, pielāgojiet tā stratēģiju vai parametrus un pēc tam ģenerējiet no jauna.

**Savienojošās kustības blakus atlikušajam sagataves materiālam.** Ja iepriekšēja operācija ir atstājusi sagataves materiālu uz sienas (piemēram, galapstrādei atstātu materiālu vai stūrī, kuram instruments ir par platu), savienojošā kustība, kas iet lejup blakus šai sienai, neiet caur to ātrgaitā. Tā ātrgaitā nolaižas līdz vietai tieši virs atlikušā sagataves materiāla un pa to pašu līniju turpina ar iegremdēšanas padevi. Ar lodveida gala frēzi vai gala frēzi ar noapaļotiem stūriem tiek ņemts vērā arī instrumenta stūris: ātrā kustība, kuras noapaļotais stūris ietu caur atlikušo sagataves materiālu blakus sienai, tāpat tiek izpildīta ar padevi. Trajektorijas piezīmēs tas ir norādīts, un Verify noraida, paziņojumā to nosaucot, tādu ātro kustību caur šādu sagataves materiālu, kas joprojām ir palikusi programmā.

**Biežākie atteikumi:** "nothing to cut: the model fills the pocket at every level" (nav ko griezt: modelis aizpilda kabatu visos līmeņos); "nothing left to cut - the operations ahead in the program already machined this area" (nav vairs ko griezt: programmas iepriekšējās operācijas šo apgabalu jau ir apstrādājušas); "helix radius must be positive and at most the tool radius" (spirāles rādiusam jābūt pozitīvam un ne lielākam par instrumenta rādiusu); "optimal load must be in (0, 50] % of the tool diameter" (optimālajai slodzei jābūt norādītajā instrumenta diametra procentu diapazonā); "retract plane sits inside the material" (atvirzīšanas plakne atrodas materiāla iekšpusē).

Ja vieta vēl ir palikusi, bet griezējs tajā neietilpst, atteikumā ir nosaukts instrumenta diametrs un galapstrādei atstātais materiāls. Izmantojiet mazāku instrumentu vai samaziniet uzlaidi tikai tad, ja uzdevums to atļauj. Tas atšķiras no gadījuma, kad modelis aizpilda visus līmeņus un nav ko izņemt.

Pirms vertikālas 3D Pocket ģenerēšanas CamCraft pārbauda, vai platāks kāts vai instrumentu turētājs nesasniegtu materiālu pie **Bottom of Part Z**. Arī saskare tiek noraidīta. Paziņojumā ir nosaukts instruments un tā kāta vai turētāja josla: paceliet Bottom of Part Z vai izmantojiet instrumentu ar lielāku izmantojamo garumu. Šī piesardzīgā dziļuma pārbaude neņem vērā ne sānu brīvvietu, ne iepriekš noņemto materiālu, tāpēc dziļš uzdevums var tikt noraidīts pat tad, ja šķiet, ka sānos ir drošības attālums.

3D Pocket pieņem sākumpunktu un atvirzīšanas punktu. Katrs līmenis nolaižas uz sava pirmā gredzena punktā, kas ir vistuvāk sākumpunktam. Zigzag rindas sākas no sava tuvākā gala. Operācija beidzas uz pēdējā gredzena punktā, kas ir vistuvāk atvirzīšanas punktam. Neiespējama izvēle tiek noraidīta, paziņojumā to nosaucot. Adaptive un Rest roughing šīs izvēles noraida, paziņojumā tās nosaucot.

Apaļš līmenis ar Adaptive izmanto īso spirāli. Nobīdes noapaļošanas radītais troksnis kontūrā vairs nerada trīs reizes par garu plānu.

Atlikušā materiāla operācija (3D Pocket, Multi-Axis Rough, atlikušā materiāla 2D Pocket vai 2D Adaptive) savā fona uzdevumā simulē iepriekšējās operācijas. GUI un MCP izsaukumi saglabā atsaucību, kamēr operācija tiek sagatavota.

Kad gājiens atsākas līmeņa iekšpusē pēc pārlēciena virs Retract Z vai Clearance Z (piemēram, salas tālākajā pusē), CamCraft pārbauda, vai kāda agrāka taisna griešanas kustība šajā dziļumā vai zemāk jau ir gājusi pāri atsākšanas punktam, lai pierādītu, ka viss instrumenta disks ir brīvs no materiāla (loki nepierāda, ka viss disks ir brīvs). Ja nav pierādīts, ka viss disks ir brīvs, un **Entry** nav **Plunge**, CamCraft secīgi izmēģina šādas nolaišanās, nešķērsojot agrāku kustību un neiegremdējoties pilnā materiālā: pašas operācijas **Entry** (**Helix**, **Ramp** vai **Arc**) no augstāk esošās griešanas plaknes; zigzagveida slīpu ieiešanu gar gājienu (piezīme `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); vai taisnu iegremdēšanu (piezīme `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Ja **Entry** ir **Plunge** ar instrumentu, kas griež centrā, vai ja ir pierādīts, ka viss disks ir brīvs, atsākšanā instruments iegremdējas bez piezīmes.

Ja instrumentam ir izslēgts iestatījums **Centre cutting**, darba gājiena atsākšanā līmeņa iekšpusē tiek pārbaudīts arī, vai agrākas griešanas kustības šajā dziļumā vai zemāk ir atbrīvojušas instrumenta serdi (puses instrumenta rādiusa jeb ceturtdaļas instrumenta diametra robežās no atsākšanas ass). Ja serde joprojām atrodas pilnā materiālā, CamCraft izmēģina **Helix** vai zigzagveida slīpu ieiešanu gar pirmo griezumu un, ja neder neviena no tām, noraida operāciju, paziņojumā to nosaucot (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Ja agrāki griezumi serdi ir atbrīvojuši, CamCraft joprojām vispirms izmēģina tīru **Helix** vai **Ramp**; ja neder neviena no tām, tā operāciju nenoraida, bet iegremdē instrumentu virs atbrīvotās serdes ar piezīmi `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Izvēlētās skaldnes ierobežo materiāla izņemšanu.** 3D Pocket ar skaldņu izvēli izņem materiālu tikai izvēlēto skaldņu aptvertajā laukumā, kas tiek noteikts tāpat, kā to nosaka 3D Finish, un apgriezts līdz apstrādes apgabalam. Izvēle, kas nevar ierobežot materiāla izņemšanu, tiek noraidīta, paziņojumā to nosaucot, nevis uztverta kā viss modelis: nav nevienas skaldnes, siena, kas gar instrumenta asi redzama tikai no šķautnes, izvēles vairākos modeļos vai laukums ārpus apstrādes apgabala. 3D Pocket bez izvēlēm vai ar izvēlētu visu objektu apstrādā visu modeli. Kabata, kas ir atvērta uz detaļas malu, tiek griezta pāri tās atvērtajai malai, tāpat kā 2D Pocket; iegriezums, kas ir šaurāks par instrumentu, tiek noraidīts, paziņojumā to nosaucot.

**Instruments, kas negriež centrā (gala virsmu frēze).** CamCraft ieiet katrā līmenī šādā secībā: no brīvas vietas ārpus detaļas, pēc tam ar padevi no sāniem; citādi ar slīpu ieiešanu; nekad ar iegremdēšanu metālā. Visa modeļa 3D Pocket katram šādam instrumentam ieiet katrā līmenī ar iegremdēšanu brīvā vietā ārpus sagataves Adaptive plānos, kā arī Offset rings un Waterline, kas sākti ar **Outside**. **Stock to leave** paplašina šo brīvās vietas joslu, tāpēc arī tad, ja materiāls ir atstāts, līmenī joprojām ieiet no brīvas vietas. Līmeņa iekšpusē gājiena atsākšana pēc pacelšanas vispirms nolaižas agrāka taisna griezuma tuvākajā galā, ne tālāk par vienu instrumenta diametru, kur disks jau ir atbrīvots, un no turienes ieiet ar padevi; ja šāds gals nav pierādīts, paliek spēkā iepriekš minētais ieiešanas noteikums. Savienojuma vai atsākšanas savienojošā kustība nekad nešķērso līmeņa dziļumā jau izpildītu padeves kustību. Instruments var arī iegremdēties tur, kur iepriekšējā programmas daļa (vai pašas operācijas atlikušā materiāla posms tās rupjajā gājienā) ir noņēmusi visu zem instrumenta diska, tāpēc gala virsmu frēze, kas veic galapstrādi pēc rupjapstrādes, nolaižas taisni lejup tur, kur rupjapstrāde ir noņēmusi sagataves materiālu, nevis ieiet slīpi no augšas.

Offset rings un Waterline līmeņos, kas sākti ar **Outside**, gredzenā, ko sasniedz brīvā vieta blakus sagatavei, ieiet no sāniem: instruments nolaižas brīvā vietā blakus sagatavei un taisni ievada no tuvākās sagataves malas slīpas ieiešanas vai spirāles vietā. Šī ievadīšana tiek izmantota tikai tur, kur ir pierādīts, ka tā ir brīva attiecībā pret visu sagataves kontūru, un tā nešķērso paša līmeņa griezumu; citādi gredzenam paliek iepriekš minētā ieiešana. Šo līmeņu gredzeni tiek postprocesēti kā pielāgoti loki, nevis kā daudzas īsas līnijas.

Ja ir ieslēgts **Entry positions (pre-drilled)**, katrs parastās līmeņu secības līmenis iegremdējas taisni lejup pierādītā urbumā, ko tajā pašā uzstādījumā iepriekš izveidojusi urbšanas operācija (Drill); skatiet [Ieiešana iepriekš izurbtā urbumā](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D kabatas rupjapstrādes nemainīga Z augstuma līmeņi, kas noņem sagataves materiālu virs izliektas kupolveida virsmas](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Piemēri**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Skats ar paralēliem galapstrādes gājieniem, kas seko izliektai virsmai.](../../../operation-paths.svg#Finish3D)

**Paredzēts:** 3D virsmu galapstrādei ar lodveida gala frēzi līdz norādītai pielaidei. Viens operācijas veids aptver visus galapstrādes rakstus; rakstu izvēlieties atbilstoši apstrādājamajam reljefam. Izmantojiet to pēc tam, kad 3D Pocket ir veikusi detaļas rupjapstrādi.

**Izvēles:** nav nepieciešamas; trajektorija aptver visu modeli. Ar Boundary iestatījumiem visa modeļa trajektorija tiek apgriezta līdz apgabalam, un tā iziet no tā un atgriežas caur drošā attāluma plakni.

**Do not touch** sadaļā **Geometry > Boundary > Boundaries** operācijā 3D Finish aizsargā arī modeļa skaldnes vai šķautņu ķēdes. Izvēlieties **Pick protected**, atlasiet elementus, izvēlieties **Done**, iestatiet **Clearance**, pēc tam nospiediet **Apply**. CamCraft ierobežo galapstrādes laukumu tā, lai viss instrumenta kopsalikums (asmeņu daļa, kāts un turētājs) paliktu brīvs no griešanas dziļumiem līdz pat drošajai plaknei. Clearance vērtība tiek pieskaitīta pozitīvai **Stock to leave** vērtībai. Galīgā pārbaude ietver griezumus, ieiešanas, pacelšanas un ātrgaitas savienojošās kustības; nedroša trajektorija tiek noraidīta, un to nevar apstrādāt ar postprocesoru. Aizsargātie elementi paliek izcelti, kamēr operācija ir atlasīta.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Augšējais Z / apakšējais Z | modeļa augša / modeļa apakša: pirmā gredzena plakne un pēdējā līmeņa plakne |
| Augstumi | Pārlēciens zem drošības augstuma (Retract Z) | izslēgts |
| Gājieni | Shēma | Parallel |
| Gājieni | Grēdiņas augstums (cusp height) | 0.05 |
| Gājieni | Hordas pielaide | Auto: ceturtdaļa no grēdiņas augstuma |
| Gājieni | Sānu pielikšana (stepover) | Auto: no grēdiņas augstuma un instrumenta pēc grēdiņu sakarības |
| Gājieni | Minimālais solis | Auto |
| Gājieni | Slīpa pāreja starp līnijām / slīpa ieiešana gredzenos | izslēgts / izslēgts |
| Gājieni | Slīpās ieiešanas leņķis (ja tiek ieiets slīpi) | 45° |
| Gājieni | Sānu pielikšana stāvās vietās (tikai Steep and shallow) | Auto |
| Gājieni | Atsauces lode (tikai Pencil) | Nav: visi ieliektie stūri |
| Padeves | Vispirms robežas gājiens (tikai Parallel) | izslēgts |
| Padeves | Robežas padeve (ar robežas gājienu) | Auto: operācijas padeve |

**Boundary pass first** pirms Parallel rastra līnijām veic vienu gājienu gar rastra malu ar **Boundary feed** padevi. Tad katra līnija sākas materiālā, ko šis gājiens jau ir nogriezis, tāpēc tā noņem tikai savu sānu pielikšanu. Gājiens seko taisnstūrim ap rastra līnijām. Tam ir šādi ierobežojumi:

- Tas darbojas tikai ar Parallel shēmu. Visas pārējās shēmas tiek noraidītas, kamēr izvēles rūtiņa ir atzīmēta.
- Tam nepieciešams instruments ar lodveida galu. Plakana gala frēze vai gala frēze ar noapaļotiem stūriem tiek noraidīta, kamēr izvēles rūtiņa ir atzīmēta.
- Taisnstūrim jābūt tā laukuma malai, ko griež līnijas. Apaļš vai L veida laukums, vai virziens, kas ir pagriezts attiecībā pret laukuma malām, tiek noraidīts: gājiens atstātu daļu no malas nenogrieztu. Ziņojumā ir nosaukts punkts, ko gājiens nesasniedz.
- Sākuma un izejas punkti tiek noraidīti, kamēr izvēles rūtiņa ir atzīmēta.
- Robežas iestatījumi, izvēlētās skaldnes un **Do not touch** elementi apgriež šo gājienu tāpat kā jebkuru citu kustību. Gājiens neseko malai, ko tie veido. Ja tie iegriežas rastrā, operācija tiek noraidīta, kamēr izvēles rūtiņa ir atzīmēta: mīkstiniet šos ierobežojumus vai noņemiet atzīmi.

Noņemiet izvēles rūtiņas atzīmi, lai ģenerētu operāciju bez šī gājiena.

**Chord tolerance** ierobežo kļūdu, kad pielāgotas līnijas un loki seko modelim. Tā ir nošķirta no **Cusp height**, kas nosaka attālumu starp gājieniem. Šī rinda ir paslēpta shēmām Pencil, Corner un Geodesic, kuras šo iestatījumu neizmanto.

Shēmām, kas pēc lēzenajiem gājieniem pievieno sienu gredzenus, iestatījuma **Passes > Steep flanks** noklusējuma vērtība ir **Waterlines**. Izvēlieties **Leave uncut** (`waterlines: false`), lai izlaistu gredzenus uz sānu virsmām, kas ir stāvākas par 45°. Operācija brīdina, ka stāvās sānu virsmas paliek nenogrieztas. Pirms nākamās operācijas pārbaudiet atlikušo sagataves materiālu. Ja nav neviena lēzena griezuma, ģenerēšana operāciju noraida. Shēmām Waterline, Blend un Morph šie gredzeni ir obligāti.

**Fill openings** pēc noklusējuma ir **Off**: trajektorija seko modelim ar visiem caurumiem. Norādiet platumu, un slēgtie caurumi un kabatas, kurās šāda platuma disks nevar ieiet, to malas līmenī tiek nosegti ar vāku, tāpēc gājieni iet pāri tiem un to sienas paliek nenogrieztas. Vāks pāri atverei seko apkārtējai virsmai, tāpēc gājieni pāri tam paliek gludi. Ja mala šādai pielāgošanai ir pārāk augsta, pārāk plata vai tajā ir pārāk maz punktu, atverei paliek plakans vāks, un trajektorijas piezīmē ir norādīts, cik atverēm tā noticis. Pārbaude pret nevēlamu iegriešanos detaļā joprojām izmanto īsto modeli. Geodesic, Pencil un Corner nevar aizpildīt atveres un tiek noraidītas, nosaucot tās ziņojumā; noņemiet **Fill openings** vai izvēlieties citu shēmu.

Ja ir ieslēgts **Ramp ring entries**, gredzena slīpā ieiešana, ko nevar izveidot, noraida operāciju; tā netiek aizstāta ar taisnu iegremdēšanu, jo nekas nepierāda, ka iegremdēšana neskars atlikušo sagataves materiālu. Atteikuma ziņojumā ir nosaukts noraidītās slīpās ieiešanas augstums ("ramp entry at z ... refused"). Izmantojiet pierādīti brīvu pieeju vai citu galapstrādes stratēģiju.

**Gap link** (`gap_link`) nosaka, kā galapstrādes operācija 3D Finish šķērso spraugu starp virsmas posmiem. **Jump**, noklusējuma variants, saglabā atvirzīšanas lēcienu. **Straight** mēģina izveidot savienojošo kustību ar padevi tajā augstumā, kādā posmos atrodas instrumenta gals, un pārbauda lodes aprakstīto tilpumu pret modeli. Ja šī līnija iegrieztos modelī, CamCraft saglabā Jump savienojumu. Tāpēc Straight negarantē nepārtrauktu padevi pāri katrai spraugai. Šī izvēle attiecas uz rastra posmiem; ģeodēziskie gredzeni saglabā savus lēcienus. Vecākos projektos saglabājas Jump.

Ja ir ieslēgts **Hop below clearance (Retract Z)**, savienojošā kustība starp diviem gredzeniem vienā līmenī notiek atvirzīšanas augstumā. CamCraft pārbauda šo savienojumu pret modeli ar lodes aprakstīto tilpumu. Ja savienojums pieskartos modelim, tas tā vietā notiek drošajā augstumā. Mainās tikai šī savienojuma augstums. Savienojums, kas neskar modeli, saglabā atvirzīšanas augstumu. Nolaišanās uz nākamo gredzenu tiek pārbaudīta no augstuma, ko izmanto savienojums.

Ar lodveida gala frēzi pielikšanas dziļuma nav: līmeņi pazeminās par 2 x sqrt(instrumenta rādiuss x Cusp height), tāpēc grēdiņa zem lodes ir aptuveni Cusp height lielumā (nedaudz lielāka, ja Cusp height ir rupjš).

**Plakana gala frēze vai gala frēze ar noapaļotiem stūriem (tikai Waterline).** Izvēlieties Waterline shēmu un norādiet **Stepdown**. Katrs līmenis no Top līdz Bottom tiek griezts kā pilnas cilpas ap detaļu ar taisnām kustībām, kas plānotas, ņemot vērā pašas frēzes formu, tāpēc lēzenās vietās starp līmeņiem paliek pakāpienu pēdas. Instruments ātrgaitā nenolaižas zemāk par 1 mm virs modeļa un sagataves augšas, un no turienes lejup un augšup pārvietojas ar padevi. Līmeņi tiek plānoti uz importētā režģa un pārbaudīti pret to, tāpat kā lodveida frēzei: noklusējuma STEP režģis var atrasties līdz 0.005 mm patiesās virsmas iekšpusē, tāpēc trajektorija, kas neskar režģi, var tikpat dziļi iesniegties CAD modelī. Verify pārbauda, vai šie griezumi ar īsto frēzi neiegriežas detaļā, un izmēra to atstāto materiālu. Pakāpienu pēdas starp līmeņiem tiek parādītas kā piezīme par grēdiņām un neaiztur postprocesoru, tāpēc tīru Waterline var apstrādāt ar postprocesoru. Materiāls stūrī, kas ir šaurāks par frēzi, tiek nosaukts ("... mm left near move <n> where the flat or bull-nose cannot form the model") un aiztur postprocesoru: izmantojiet instrumentu, kura rādiuss der stūrim. Visas pārējās shēmas šos instrumentus noraida, nosaucot tos ziņojumā. Arī atveru aizpildīšana, slīpās ieiešanas, taisnie spraugu savienojumi, norādīta hordas pielaide, laukuma vadības elementi, izvēlētās skaldnes, 'Do not touch' elementi un sākuma vai izejas punktu izvēle šiem instrumentiem tiek noraidīti, nosaucot tos ziņojumā.

![CamCraft 3D paralēlie galapstrādes gājieni, kas gludi iet pāri sfēriskam kupolam ar lodveida gala frēzi](../../../images/guide/op-3d-finish-parallel.png)

Shēmas tādā secībā, kādā tās ir sarakstā Pattern:

- **Waterline:** horizontāli gredzeni tikai uz sienām.
- **Parallel**, **Parallel - multi**, **Scallop:** vispirms līnijas pāri lēzenajām vietām (gar vienu asi, abām asīm vai diagonālēm), pēc tam gredzeni apstrādā sienas. **Ramp** ir Parallel ar vienmēr ieslēgtām slīpām ieiešanām.
- **Radial**, **Spiral**, **Morphed spiral:** hordas caur centru, viena līkne, kas tinas uz iekšu, vai šī līkne ar atstarpēm atbilstoši slīpumam zem tās.
- **Contour**, **Project:** koncentriskas modeļa kontūras cilpas vai kontūra, kas pacelta uz virsmas.
- **Steep and shallow:** gredzeni neiet lēzenajās vietās, un sienām ir savs attālums starp gājieniem (Steep stepover).
- **Blend:** līnijas patur lēzenās vietas, bet gredzeni – katru posmu vietās, kas ir stāvākas par 30 grādiem, tāpēc joslu līdz 45 grādiem griež abi un robežas pakāpienveida mala tiek nogriezta.
- **Flat:** tikai plakanie dibeni.
- **Pencil**, **Corner:** gar katru ieliekto stūri, notīrot to, ko tur atstāj resnāka atsauces lode (Pencil) vai pašas operācijas lode (Corner).
- **Geodesic:** gredzeni, kas virzās pa virsmu prom no modeļa vaļējās malas. Slēgtam cietķermenim vaļējas malas nav, un tas tiek noraidīts.
- **Morph:** waterline gredzeni un vadlīkne pusceļā starp katru līmeņu pāri.
- **Flow:** līnijas pa pašas virsmas struktūras virzienu; vietās, kur šāda virziena nav, tās pāriet taisnā rastrā.

**Biežākie atteikumi:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (galapstrādei nepieciešams instruments ar lodveida galu, bet norādītais instruments ir cita veida); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (instruments ir plakana gala frēze, bet galapstrādes shēma Parallel griež ar lodveida gala frēzi: izvēlieties Waterline shēmu un norādiet tās pielikšanas dziļumu vai izmantojiet lodveida gala frēzi); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (galapstrādes shēma Waterline ar plakanu gala frēzi nolaižas par norādītu lielumu: iestatiet pielikšanas dziļumu); "3D finish tolerance ... mm reaches the scallop ceiling" (galapstrādes pielaide sasniedz grēdiņu augstuma augšējo robežu); "no surface reaches within one ball radius of the requested depths" (neviena virsma nepienāk pieprasītajiem dziļumiem tuvāk par vienu lodes rādiusu); "... needs ... levels (cap ...): refine the spacing or the tolerance" (nepieciešams vairāk līmeņu, nekā atļauts: precizējiet atstarpi vai pielaidi); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (rastram nepieciešams vairāk līniju, nekā atļauts: palieliniet sānu pielikšanu vai pielaidi); "geodesic needs an open boundary to march from - this model is a closed shell" (ģeodēziskajai shēmai nepieciešama vaļēja robeža, no kuras virzīties, bet šis modelis ir slēgta čaula); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (plakano laukumu galapstrāde programmētajos dziļumos neatrada dibenu, kas būtu plakans vienas pielaides robežās); "pencil reference diameter ... does not exceed the op's ball" (Pencil atsauces diametrs nepārsniedz operācijas lodes diametru).

3D Finish pieņem sākuma punktu un atvirzīšanas punktu. Tie nosaka Parallel rastra stūri, kurā sākas griešana, un stūri, kurā beidzas tā pēdējais gājiens. Ja rastrs izvēlēto punktu nevar ievērot, izvēle tiek noraidīta, un paziņojumā tā ir nosaukta. Galapstrādes gājiens, kas beidzas uz sienas, var veikt atvirzīšanu: pārbaude šo atvirzīšanu vairs neuztver kā ātro pārvietojumu detaļā.

<a id="deburr"></a>

## Deburr (atskarpju noņemšana)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Skats uz instrumenta trajektoriju, kas seko 3D modeļa atklātajām šķautnēm.](../../../operation-paths.svg#Deburr)

**Paredzēts:** modeļa atklāto šķautņu noņemšanai ar fāzīšu frēzi: atvērta modeļa malai vai izliektai šķautnei, kurā satiekas divas skaldnes. Frēzes konuss piegulst noņēmumam. Izvēlieties šo operāciju, nevis 2D Chamfer, ja jāveic neliels noņēmums paša modeļa šķautnēm jebkurā augstumā; izvēlieties 2D Chamfer, ja izvēlētajām šķautnēm vajadzīga fāzīte ar norādītu platumu un leņķi.

**Izvēle:** izvēloties šķautņu ķēdes, tiek atlasītas tikai šo ķēžu atklātās šķautnes. Ja izvēlēts viss modelis vai izvēlē nav nevienas šķautņu ķēdes, atskarpju noņemšanas operācija šķautnes atrod automātiski. Skaldņu izvēle norāda modeli; tā neierobežo instrumenta gaitu ar šo skaldni. Robežas iestatījumi tiek noraidīti: nav laukuma, ko ierobežot. Izmēru un gājienu skaita iestatījumi atrodas cilnē Geometry; atsevišķas cilnes Passes vai Lead in / Lead out nav.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Šķautnes noņēmuma režīms | Constant width (vai Constant depth) |
| Ģeometrija | Nošķēluma platums | 0.5; redzams režīmā Constant width |
| Ģeometrija | Šķautnes noņēmuma dziļums | 0.25; redzams režīmā Constant depth |
| Ģeometrija | Šķautnes noņēmuma profils | Chamfer (Round ar pašreizējo fāzīšu frēzi tiek noraidīts) |
| Ģeometrija | Gājienu skaits | 1 (no 1 līdz 100) |
| Ģeometrija | Minimālais šķautnes leņķis | 40 grādi jaunai operācijai |
| Ģeometrija | Izlaist apaļos urbumus | izslēgts; pēc izvēles minimālais un maksimālais urbuma diametrs |
| Ģeometrija | Nesasniedzamās šķautnes | Izlaist ar piezīmi (vai Noraidīt) |
| Augstumi | Loga augšējais Z / Loga apakšējais Z | modeļa augša / modeļa apakša |
| Padeves | Padeve / Iegremdēšanas padeve | 1200 / 300 |

Cilnē **Geometry** režīms **Constant width** notur nemainīgu fāzītes **hordas platumu** pāri šķautnei. Režīms **Constant depth** notur nemainīgu perpendikulāro dziļumu no sākotnējās šķautnes līdz fāzītes skaldnei. Neviena no šīm vērtībām nav tieša instrumenta gala Z nobīde: CamCraft atrod konusa saskares punktus ar abām blakus esošajām skaldnēm. Atvērtai malai tiek izmantota ortogonāla virtuāla otra skaldne. Skaldne, uz kuras konusam nav derīga saskares punkta, tiek noraidīta, nevis tai tiek piešķirts aptuvens griezums.

Piemēram, 0.5 mm hordai uz 90 grādu šķautnes atbilst 0.25 mm perpendikulārais noņēmuma dziļums. Iestatiet **Number of passes** uz 2, lai šo noņēmumu sasniegtu divos vienāda lieluma soļos, no sekla līdz pilnam izmēram. Katrā gājienā instruments atvirzās līdz drošajam augstumam, pirms atkal ieiet materiālā. Režīms **Constant width** izlaiž ķīļus, kas ir asāki par 30 grādiem; režīms **Constant depth** izlaiž ķīļus, kas ir lēzenāki par 150 grādiem. Trajektorijas piezīmēs par šīm izlaistajām šķautnēm tiek ziņots.

Plaknes **Window Top Z / Window Bottom Z** ierobežo instrumenta galu, nevis pašu šķautni. Šķautne, kas iziet ārpus loga, tiek apgriezta pa savu līniju. Visiem gājieniem jāietilpst logā: "a pass leaves the tip window" nozīmē, ka jāpaplašina logs vai jāizmanto mazāk gājienu. **Round** joprojām nav pieejams ar fāzīšu frēzi, kurai ir ass konuss: "a Round break profile needs a ball-tipped cutter"; izvēlieties **Chamfer**.

**Nesaderīga faila izmaiņa:** projekta formāta 76. versija saglabā jaunos šķautnes noņēmuma izmērus. Ielādējot 75. vai vecākas versijas atskarpju noņemšanas operāciju, tās vecais platums tiek reizināts ar sqrt(2), veco atkāpi uz 90 grādu šķautnes pārvēršot hordas platumā, un tiek izvēlēts viens Constant width Chamfer gājiens. Piemēram, vecais 0.5 mm platums kļūst par aptuveni 0.7071 mm. Vecākas programmas versijas nevar nolasīt jaunāko projekta formātu; saglabājiet vecāku kopiju, ja tā nepieciešama. Pirms postprocesēšanas no jauna ģenerējiet atskarpju noņemšanas operāciju, lai pārbaudītu tās faktiskos saskares punktus ar skaldnēm.

Cilnē Geometry iestatījums **Exclude the picked edges** pievieno izvēlētās šķautņu ķēdes izslēgto sarakstam. Izslēgtās šķautnes paliek asas, arī tad, ja tās ir izvēlētas arī griešanai. Ja kādas izslēgtās ķēdes trūkst, tā tiek noraidīta, un paziņojumā šī ķēde ir nosaukta.

Minimālais šķautnes leņķis izslēdz lēzenas izliektas šķautnes no automātiski atrasto šķautņu kopas. Urbumu filtrs atstāj neapstrādātas atpazītās apaļo urbumu malas, kuru diametrs ir norādītajā diapazonā. Šie divi filtri neizslēdz tieši izvēlētu šķautni. Par katru izlaisto grupu instrumenta trajektorijai tiek pievienota piezīme. Vecākos failos, kuros nav minimālā leņķa, saglabājas nulle grādu, tāpēc to automātiski atrasto šķautņu kopa nemainās. Saglabāta šķautņu ķēžu izvēle tagad griež tikai šīs šķautnes, un operācija vienreiz jāģenerē no jauna.

Iestatījums **Unreachable edges** nosaka, kā rīkoties ar šķautnēm, kas ir stāvākas, nekā konuss spēj sasniegt. **Skip with note** tās atstāj neapstrādātas un ziņo izlaisto šķautņu skaitu. **Refuse** pārtrauc ģenerēšanu, nosauc šo skaitu un neatstāj nekādu instrumenta trajektoriju. Šķautnes ārpus augstuma loga netiek skaitītas. Pirms postprocesēšanas izlasiet piezīmes.

**Biežākie atteikumi:** "Deburr rides its cone over the edge - it needs a chamfer mill"; "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute"; "deburr found no exposed edge inside the programmed window"; "deburr clearance plane below the window top - the plunge would start inside the cut".

Atskarpju noņemšanas operācija pieņem sākuma punktu un atvirzīšanas punktu. Sākuma punktam tuvākā ķēde tiek griezta pirmā, sākot no tās tuvākā gala. Atvirzīšanas punktam tuvākā ķēde tiek griezta pēdējā. Neiespējama izvēle tiek noraidīta, un paziņojumā tā ir nosaukta. Tas attiecas arī uz gadījumu, kad sākuma punkts un atvirzīšanas punkts ir uz vienas ķēdes, bet vēl paliek citas ķēdes.

## Modelis ar samazinātu precizitāti

STEP modelis, kas importēts rupjāk, nekā sola importētājs, tiek atzīmēts kā modelis ar samazinātu precizitāti. 3D Pocket un 3D Finish joprojām tiek pārbaudītas pret to, bet to pielaides tiek sašaurinātas par tik, cik modelis ir rupjāks: stingrāk, nekad brīvāk. Ja šis pārsniegums izlieto visu pielaidi (operācijai 3D Finish tās pašas Cusp height), postprocesors operāciju noraida: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". Atskarpju noņemšanas pārbaudes šo pārsniegumu pagaidām neņem vērā, tāpēc šī operācija tiek noraidīta jebkurā modelī ar samazinātu precizitāti: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
