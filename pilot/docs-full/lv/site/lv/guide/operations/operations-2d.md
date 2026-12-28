+++
title = "2D frēzēšanas operācijas"
description = "Pa vienai nodaļai katram 2D frēzēšanas un urbumu apstrādes veidam: kam tas paredzēts, tā galvenie iestatījumi un noklusējuma vērtības, ko tas izvēlas un atteikumi, ar kuriem visticamāk saskarsieties."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa ir uzziņa par veidiem, kas ietilpst [operāciju](@/guide/operations/_index.md) lentes grupās **Milling 2D** un **Drilling** (par Probe skatiet [Mērīšana ar taustu](@/guide/operations/operations-probing.md)). Par pašām cilnēm un to, ko izvēlas klikšķis, skatiet minēto lapu; par to, ko vispār nozīmē atteikums, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir mm (collās collu dokumentā), padeves mm/min (in/min). Tālāk norādītās noklusējuma vērtības ir tās, ar kurām sākas tikko izveidota operācija: padeve 1200, iegremdēšanas padeve 300, līdzfrēzēšana (vienvirziena frēzēšana) ieslēgta, drošais augstums 25 virs sagataves augšas, augšējais līmenis pie modeļa augšas, apakšējais līmenis pie modeļa apakšas, pielikšanas dziļums 5, sānu pielikšana 3 un, ja veidam tāda ir, atvirzīšanas plakne 10 virs sagataves augšas. Operācija, kurai mainīts veids, saglabā skaitļus, kas tai jau bija. Pocket, 2D Adaptive un 2D Offset, ja tās izveidotas ar instrumentu, ieiešanas spirāles izmēru nosaka kā 0.4 x instrumenta rādiuss.

Katrs operācijas veids pārbauda savu instrumentu. Gala virsma (Face), kontūru frēzēšana (Contour), kabata (Pocket), adaptīvā apstrāde (Adaptive), nobīde (Offset), rieva (Slot), trohoidāla rieva (Trochoidal slot), apļveida apstrāde (Circular) un urbums (Bore) griež ar plakanu gala frēzi vai gala frēzi ar noapaļotiem stūriem (bull-nose); rieva (Slot) ar **Floor radius** (rieva ar apaļu apakšu) griež ar lodveida gala frēzi; līknes apvilkšana (Trace) un gravēšana (Engrave) pieņem jebkuru frēzi vai konusveida instrumentu; V-Carve pieņem tikai fāzīšu frēzi (V-bit); rievas apakšgriezums (Slot Undercut) pieņem tikai T veida rievu, ierievju rievu (keyseat), bezdelīgastes vai lollipop frēzi. Nepareizu instrumentu noraida ar ziņojumu, kurā tas nosaukts ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), un, ja dokumentā nav piemērota instrumenta, tiek norādīts pievienot to instrumentu bibliotēkai.

Izmantojiet Ctrl+click, lai izveidotu elementu atlasi no vairākām šķautnēm. CamCraft pieņem pirmo šķautni arī tad, ja ar šo šķautni vien nevar noteikt apgabalu; **Generate** pārbauda pabeigto atlasi. Aktivizēta rinda Boundary pieņem skaldnes un šķautnes neatkarīgi no rīkjoslas atlases režīma. Tās atvērtajā robežā var būt atsevišķas ķēdes, kas saglabā laukumu starp tām. Krustojošās, saskarošās vai neviennozīmīgas ķēdes tiek noraidītas; kontūru frēzēšana (Contour) joprojām iet pa vienu atvērtu robežas ķēdi. Include un Exclude robežām jāpaliek noslēgtām. Include vai Exclude robeža var būt arī noslēgta ķēde vai vesels novietotas DXF skices slānis. Atvērtu ķēdi tur noraida ar ziņojumu, kurā tā nosaukta ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Robeža ierobežo trajektoriju vai tiek noraidīta. Attīrīšanas operācijā, piemēram, 2D Pocket, Include robeža, kas pilnībā atrodas jau apstrādātā laukuma iekšpusē, "adds no area, so it limits nothing" (nepievieno laukumu, tāpēc neko neierobežo) un, ģenerējot, tiek noraidīta ar ziņojumu, kurā tā nosaukta: lai griešana paliktu šīs cilpas iekšpusē, tā vietā iestatiet to kā **Boundary**. Robeža, kas skatā pa operācijas instrumenta asi redzama no sāna, tur neierobežo nekādu laukumu, un tā tiek noraidīta, kad to iestatāt. Instrumenta trajektorija, kas saglabāta pirms šī noteikuma, vienu reizi rāda **Stale** un tiek ģenerēta no jauna.

Sadaļā **Geometry > Boundary > Tool** iestatījums **Inside boundary offset** pārvieto atlasīto šķautņu vai skaldnes cilpu pirms instrumenta trajektorijas ierobežošanas: pozitīva vērtība paplašina laukumu uz āru, bet negatīva to sašaurina. **Outside boundary offset** pārvieto tikai atvērtas robežas sagataves puses ierobežojumu; atlasītā šķautne paliek uz vietas. Piemēram, Outside boundary offset -2 mm pavelk gājienus ārpus materiāla par 2 mm uz iekšu, nepārvietojot detaļas puses šķautni. Noslēgtam laukumam nav ārējās puses, tāpēc šim iestatījumam tur nav ietekmes. Krustojošās vai neviennozīmīgas robežas joprojām tiek noraidītas; labojiet atlasi, nevis pievienojiet nobīdi.

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

<a id="dxf-profiles"></a>

## DXF profili

DXF profils pieder uzstādījuma sagatavei; tas nav cietķermeņa modelis. Skatiet [DXF profila novietošana](@/guide/set-up/setups.md#place-a-dxf-profile). 2D operācija var norādīt profilu kā savu avotu. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive un 2D Offset tiek ģenerētas no atlasītām ķēdēm vai slāņiem.** Citi 2D veidi, tostarp gala virsma (Face), to noraida ar ziņojumu, kurā tie nosaukti, un neizveido instrumenta trajektoriju. 2D Contour, 2D Chamfer, Trace un Engrave tiek ģenerētas arī no vesela profila. Fāzītei (Chamfer) nepieciešamas noslēgtas zīmētas ķēdes: atvērts rasējums nenosaka, kurā pusē ir materiāls. Lai noņemtu fāzīti atvērtai detaļas šķautnei, tā vietā atlasiet šo šķautni modelī; atvērtai modeļa šķautnei pusi nosaka siena zem tās. Kontūru frēzēšana (Contour), līknes apvilkšana (Trace) un gravēšana (Engrave) atbalsta arī atvērtas ķēdes ar saviem ierobežojumiem. Veselu profilu kā 2D Pocket, Adaptive un Offset avotu noraida. Tā vietā atlasiet vajadzīgās noslēgtās ķēdes vai slāni. Rievas (Slot) un trohoidālās rievas (Trochoidal slot) operācijām nepieciešama viena atlasīta rievas kontūra vai viduslīnija, nevis viss profils. Viena operācija griež vienu ķēdi: izveidojiet vienu operāciju katrai slāņa rievai. Viduslīnija var būt taisna vai liekta (taisnes un tangenciāli loki, skatiet Slot zemāk). Noslēgta ķēde vienmēr tiek uzskatīta par rievas kontūru, nekad par viduslīniju. Wire Contour, kas nepieder frēzēšanas grupai, atbalsta vienu atlasītu noslēgtu ķēdi, ja tā iztur stieples un sagataves pārbaudes. Profilam nav modeļa augšas vai apakšas: izmantojiet sagataves vai fiksētas augstuma atsauces. Sasvērtas 3+2 apstrādes operācijas ar profiliem tiek noraidītas.

[2D Chamfer](#2d-chamfer) operācijā zīmēta ķēde nedod atļauju noņemt fāzīti saglabājamai detaļai. Pārklāšanās pārbaude visai atlasei izmanto diskretizētos apgabalus ar tālāk aprakstīto līkņu un režģa pielaidi. Tā nav precīza sākotnējo līkņu krustošanās pārbaude. Tiek noraidītas arī identiskas ķēdes un ligzdotas ķēdes ar kopīgu robežu. Šīs pārbaudes tiek veiktas pirms ģenerēšanas pie jebkuras instrumenta gala nobīdes un materiāla puses, tostarp Auto. Atsevišķi, stingri ligzdoti, ar šķautnēm saskarošies un punktā saskarošies diskretizētie apgabali joprojām ir pieļaujami, ja iztur tālāk minētās puses, instrumenta un nobīdes brīvās vietas pārbaudes. Analītiski ligzdotām līknēm, kas atrodas tuvāk viena otrai par to diskretizācijas kļūdu, diskretizētās robežas var krustoties, un tās var tikt noraidītas. Arī sīkas režģa neprecizitātes var īstu saskaršanos pārvērst par noraidījumu sakrītošu robežu dēļ; tas negarantē, ka katra īsta saskaršanās vai ligzdota līkne tiks ģenerēta.

## Uzlaide apakšā (Floor stock)

Sadaļā **Heights** operācijā **Face**, **2D Contour (kontūru frēzēšana)** vai **2D Pocket** iestatiet **Uzlaide apakšā (Floor stock)**, lai pielāgotu pēdējo griešanas līmeni. Pozitīva vērtība atstāj materiālu virs **Bottom Z** vai **Cut Z**. Negatīva vērtība griež zemāk par šo augstumu, ja to atļauj detaļas, sagataves un palīgierīces pārbaudes. Nulle saglabā parastos griešanas līmeņus. **Stock to leave** joprojām nosaka sienas radiālo uzlaidi. CamCraft noraida pēdējo līmeni, kas ir operācijas **Top Z** augstumā vai virs tā. Ja **Face** uzlaide nav nulle, ieslēdziet **Stage down to Cut Z** un iestatiet **Top Z** un **Stepdown**. **Top Z** dod CamCraft nepārprotamu robežu pēdējam griezumam. Vienas plaknes **Face** operācijā bez **Top Z** atstājiet **Uzlaide apakšā (Floor stock)** vērtību nulle.

Vecāki projekti un griešanas receptes, kurās nav saglabāta **Uzlaide apakšā (Floor stock)** vērtība, ielādējas ar nulli. Bibliotēka, kurā ir kāda uzlaide, kas nav nulle, izmanto griešanas recepšu 2. versiju. Vecāka CamCraft versija noraida visu bibliotēku, kamēr kādā tās receptē ir uzlaide, kas nav nulle. Bibliotēka, kurā visas uzlaides ir nulle, izmanto 1. versiju.

## Gala virsma (Face)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Skats no augšas uz paralēliem plakanfrēzēšanas gājieniem pāri sagataves augšai.](../../../operation-paths.svg#Face)

**Paredzēts:** sagataves noņemšanai virs detaļas, parasti kā pirmā operācija. Jauna gala virsmas (Face) operācija griež pakāpēs no sagataves augšas līdz detaļas augšai. Sākums un izeja ir **Automatic**. Atvērtajā grupā **Geometry** **Pick start** vai **Pick exit** un klikšķis uz detaļas vai sagataves ieraksta punktu; ģenerators to piesaista skaldnes stūrim. **Type X Y** sākas no automātiskā stūra. Izvēlieties šo operāciju, nevis kabatu, ja attīrāmais laukums ir visa sagataves augša, nevis apgabals detaļas iekšpusē.

**Atlase:** nav nepieciešama. Pēc noklusējuma operācija apstrādā gala virsmu visā sagataves kontūrā; atlase to ierobežo līdz mazākam laukumam.

Kad atlasāt skaldni, augstumu leģendā skata logā zem **Cut** parādās rinda **Picked face**: skaldnes augstums un sagatave virs tās. Šī rinda nemaina nevienu augstumu. Ja atlase nedod plakni, rindā norādīts, kāpēc un kas jāatlasa tā vietā. Piemēram, "open body" (atvērtam ķermenim) režģī ir caurums: salabojiet režģi vai atlasiet noslēgta ķermeņa skaldni. Šaurā skatā rinda aizņem divas līnijas vai rāda tikai augstumu vai iemeslu.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Cut Z | modeļa augša + 0 (sagataves augša + 0, ja nav ielādēta detaļa) |
| Augstumi | Stage down to Cut Z (Top Z, Stepdown) | ieslēgts: Top Z tukšs (no sagataves augšas), Stepdown 0.5 mm |
| Augstumi | Uzlaide apakšā (Floor stock) | 0 |
| Gājieni | Stepover (Y spacing) | 3 |
| Gājieni | Holes | Lift over (vai Cut across air, lift over islands; Cut straight through) |
| Gājieni | Pass starts at | Auto, netiek izmantots: rindas iet no malas līdz malai, tāpēc nav secības no iekšpuses vai no ārpuses |

Sadaļā **Passes** ieslēdziet **Arc turns at row ends**, lai noapaļotu pagriezienus starp plakanfrēzēšanas rindām. Ar **Arc radius = half the row spacing** pagrieziens ir pusaplis, kur tas ietilpst. Lai iestatītu mazāku **Arc radius**, noņemiet šīs izvēles rūtiņas atzīmi. Kur ir vieta, CamCraft savieno divus ceturtdaļlokus ar taisnu pārvietojumu ārpus plakanfrēzēšanas laukuma.

**Do not touch** atrodas sadaļā **Geometry > Boundary > Boundaries**. Izvēlieties **Pick protected**, atlasiet modeļa skaldnes vai šķautņu ķēdes, pēc tam izvēlieties **Done** un **Apply**. **Clearance** pievieno brīvu vietu ap visu instrumenta kopsalikumu (griezējdaļu, kātu un turētāju). Plakanfrēzēšanas rindas beidzas pirms aizsargātajiem elementiem, ja katrā līmenī paliek droša vieta; materiāls tur paliek neapstrādāts. Ja aizsargāts elements bloķē vienu vai vairākus zemākos plakanfrēzēšanas līmeņus tā, ka gala virsmas apstrāde apstātos virs **Cut Z**, CamCraft noraida operāciju ar ziņojumu, kurā nosaukti šie elementi (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), nevis apstājas agrāk, tikai pievienojot piezīmi. Ja nevienā līmenī nav drošas vietas plakanfrēzēšanai, CamCraft noraida operāciju ar `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Aizsargātie elementi paliek izcelti, kamēr operācija ir atlasīta.

**Platākā sānu pielikšana.** Gala virsmas operācija noraida sānu pielikšanu, kas ir platāka par joslu, ko tās instruments nofrēzē vienā rindā: starp divām rindām paliktu riba. Gala frēze nofrēzē savu diametru. Gala frēze ar noapaļotiem stūriem nofrēzē savu plakano daļu, tas ir, diametru mīnus divus stūra rādiusus: 10 mm gala frēzei ar noapaļotiem stūriem, kuras stūra rādiuss ir 1 mm, sānu pielikšana ir ne vairāk kā 8 mm. Gala virsmu frēze ar maināmām plāksnītēm nofrēzē savu griešanas diametru galā (DC) mīnus divus griežņa virsotnes rādiusus, nevis platāko diametru griezuma augšā: 45 grādu frēzei ar DC 50 un 0.8 mm griežņa virsotnes rādiusu sānu pielikšana ir ne vairāk kā 48.4 mm. Jaunai gala virsmas operācijai sākotnējā sānu pielikšana ir 3 mm jebkuram instrumentam, tāpēc 2 mm gala frēzei iestatiet mazāku sānu pielikšanu. Gala virsmas operācija, kurai vajag tikai vienu rindu, sānu pielikšanu neņem vērā.

**Ko plakanā daļa neaizsniedz.** Gala frēze ar noapaļotiem stūriem vai frēze ar uzstādīšanas leņķi atstāj materiālu virs Cut Z tur, kur tās plakanā daļa neaizsniedz: gar sānu sienu, gar tādas skaldnes malām, kura ir platāka par plakano daļu un kurai vajag vienu rindu, un blakus caurumam, ko gājieni šķērso bez pacelšanas. Tad operācija tiek rādīta kā nepilnīga, un tās piezīme norāda izmēru: joslas platumu, stūra grēdas augstumu un platumu vai laukumu blakus caurumiem. Plakana gala frēze šādu grēdu neatstāj.

**Biežākie atteikumi:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (sānu pielikšana atstāj joslas, ko instruments nevar aizsniegt); "staged facing needs a positive stepdown" (pakāpeniskai plakanfrēzēšanai vajag pozitīvu pielikšanas dziļumu); "Top Z (first cut level) is below Cut Z" (pirmais griešanas līmenis ir zem Cut Z); "clearance plane not above the first cut level" (drošības plakne nav virs pirmā griešanas līmeņa); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (gala virsmu nevar nofrēzēt līdz Cut Z, neskarot aizsargātos elementus).

<a id="2d-contour"></a>

## 2D Contour (kontūru frēzēšana)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Skats no augšas uz vienu nobīdītu profilu, kas apiets gar sienu.](../../../operation-paths.svg#Contour)

**Paredzēts:** vienai sienai, iekšpusē vai ārpusē, ko apiet vairākos līmeņos: profiliem, izciļņiem un urbumiem. Izvēlieties to kabatas operācijas vietā, ja jāgriež tikai siena.

**Izvēle:** sienas skaldnes vai noslēgtas malu ķēdes; atvērtu ķēdi var pievienot kā atvērtu robežu.

**Lapa Contour.** 2D kontūru frēzēšanas operācijai ir vienas kolonnas lapa, nevis cilnes. Statusa josla augšā rāda vienu stāvokļa apzīmējumu: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** vai **Blocked**. Zem tās sešas sakļaujamas grupas satur iestatījumus: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** un **Accuracy and output**. Sakļauta grupa rāda savu vērtību kopsavilkumu vienā rindā, un grupai ar problēmu ir brīdinājuma zīme. Katra augstuma rinda (**Clearance**, **Retract**, **Top**, **Bottom**) zem sevis rāda rezultātu kā Z attiecībā pret uzstādījuma darba koordinātu sistēmas nulles punktu; ja Z attiecībā pret nulles punktu nevar norādīt (pagriezta, apgriezta WCS vai WCS, kurā detaļa ir vārpstā), tā rāda globālo Z un paskaidro iemeslu. **Generate**, **Apply** un **Close** atrodas lapas apakšā; **Rename**, **Clear toolpath**, **Discard edits** un **Delete operation** ir lapas papildu izvēlnē.

**Finish in this operation** (grupa Passes) pēc rupjapstrādes gājiena izpilda galapstrādes secību. Ja tas ir izslēgts, operācijai nav galapstrādes ieraksta. Ja ieslēgts, sākotnējās vērtības ir **Finish allowance** (`A`) 0.25 mm (radiālais materiāls, ko galapstrādes gājieni noņem virs **Stock to leave** `S` slāņa), **Finishing passes** (`N`) 1 (no 1 līdz 64) un **Spring passes** 0 (no 0 līdz 4).

- **Radiālās joslas:** rupjapstrādes josla griež pie `S + A`, katrs galapstrādes gājiens `i` (`1..=N`) griež pie `S + A * ((N - i) / N)`, tā ka pēdējais galapstrādes gājiens nonāk pie `S`, un katrs atkārtotais gājiens atkārto šo galīgo sienas trajektoriju pie `S`. Galīgais **Stock to leave** (`S`) paliek uz sienas un griezuma pamatnes. Piemēram, `S = 0` mm, `A = 0.30` mm, `N = 2` un `1` atkārtotais gājiens dod šādas joslu uzlaides `0.30, 0.15, 0, 0` mm: rupjapstrādes josla atstāj `0.30` mm, 1. galapstrādes gājiens atstāj `0.15` mm, 2. galapstrādes gājiens griež līdz `0` mm (`S`), un atkārtotais gājiens atkārto šo `0` mm sienas trajektoriju. Ja `S = 0.10` mm un `A`, `N` un atkārtotais gājiens ir tādi paši, katra josla ir par `0.10` mm lielāka (`0.40, 0.25, 0.10, 0.10`) un paliek `0.10` mm atstājamā materiāla; galapstrādes uzlaide `A` ir materiāls starp rupjapstrādes joslu un `S`, nevis galīgais atstājamais materiāls.
- **Finish feed:** **Override finish feed** (grupa Tool), kad to ieslēdz, iekopē pašreizējo padeves vērtību **Feed** laukā **Finish feed** un pēc tam saglabā to neatkarīgu no vēlākām **Feed** izmaiņām; to izslēdzot, galapstrādes un atkārtotie gājieni atkal pārmanto **Feed**. Atsevišķi iestatītā galapstrādes padeve paliek operācijā, kamēr secība ir izslēgta.
- **Ieejas un izejas kustības, atvirzīšana un atteikumi:** katra josla izmanto tos pašus operācijas ieejas un izejas kustību iestatījumus un starp radiālajām joslām atvirza instrumentu līdz drošības plaknei. Ir spēkā esošie frēzes kompensācijas (G41/G42) ierobežojumi, un, ja kādu vēlāku joslu nevar tīri nogriezt, operācija tiek noraidīta, un ziņojumā tā tiek nosaukta.
- **Kad izmantot atsevišķu operāciju:** izmantojiet atsevišķu rupjapstrādes un galapstrādes operāciju, ja galapstrādei vajag citu instrumentu vai citu ieiešanas materiālā stratēģiju, un kabatas laukuma izņemšanai izmantojiet atsevišķu **2D Pocket** galapstrādes gājienu, nevis atkārtojiet laukuma izņemšanas trajektoriju. Apply nosūta vērtības ar to pašu atsaucamo labojumu kā MCP, un kļūdaina vērtība tiek noraidīta, un ziņojumā tā tiek nosaukta.

Novietotam DXF profilam katrai atvērtai skices ķēdei sadaļā **Per-chain overrides** ir izvēle **Centerline**, **Left** vai **Right**. Left un Right novieto instrumenta centru no ķēdes attālumā, kas ir viens frēzes rādiuss plus **Stock to leave**. Ķēdes virzienu nosaka pirmais tai piederošais primitīvs importēšanas secībā. Tiešie elementi ir pirms izvērstajiem INSERT; bloka paša elementi ir pirms ligzdotajiem INSERT. Spoguļošana tiek piemērota pirms šīs izvēles. Ja primitīvu virzieni ir jaukti, nav viena zīmēšanas virziena, tāpēc pārbaudiet paziņotos galapunktus un priekšskatījumu. Left un Right izmanto šo virzienu pēc **Reverse**; operācijas līdzfrēzēšanas iestatījuma maiņa maina griešanas virzienu, nevis izvēlēto fizisko pusi. Centerline saglabā esošo virzību pa ķēdi. Skaidri norādīta Left/Right izvēle šai ķēdei ir prioritāra pār operācijas Side iestatījumu. Noslēgtām skices ķēdēm paliek izvēles Auto, Inside un Outside.

Atkārtota ģeometrijas izvēle vai avota maiņa noņem pārmantotās Left/Right izvēles ķēdēm, kas vairs nav izvēlētas; Undo atjauno avotu un tā izvēles kopā. Vecām neaktīvām Inside/Outside vai Reverse rindām nav ietekmes. Skaidri norādītā Left/Right rindā jābūt nosauktai izvēlētai atvērtai ķēdei; pretējā gadījumā tā tiek noraidīta, un ziņojumā tā tiek nosaukta, arī pēc projekta atvēršanas. Ja izvēlēto profilu nevar nolasīt, CamCraft saglabā tā izvēles un paziņo par nolasīšanas kļūdu, nevis klusi tās notīra.

MCP izmanto to pašu iestatījumu komandā `set_operation_geometry`: `sketch_chain` izvēle var saturēt `"side":"left"` vai `"side":"right"`, kā arī neobligātu `"reverse":true`. Atvērtai viduslīnijai izlaidiet `side` vai norādiet `null`. Atvērtai skices ķēdei `list_features` atgriež `drawn_start` un `drawn_end` globālajās koordinātās. Izvēlieties Left/Right, skatoties no `drawn_start` uz `drawn_end`, un pēc tam piemērojiet Reverse. Noslēgtai ķēdei abi lauki ir null. Vecākie lauki `start` un `end` saglabā savu kanonisko secību esošajiem klientiem un nemainītam neiestatītas viduslīnijas gājienam; tie nenorāda zīmēšanas virzienu. Inside/Outside atvērtai ķēdei un Left/Right noslēgtai ķēdei tiek noraidīti, un ziņojumā tiek nosaukta ķēde. Šīs atsevišķu ķēžu izvēles nemaina **Boundaries** materiāla puses vadīklas un neattiecas uz 2D Chamfer.

Skices ķēde ar izvēlētu pusi, kas pieskaras pati sev, iet atpakaļ pa to pašu ceļu vai kurai ir salocīta nobīde, tiek noraidīta, un ziņojumā tiek nosaukta ķēde. Tās galvenajai virzībai, iegremdēšanai, ieejas un izejas kustībām un to pagarinājumiem griešanas dziļumā jāpaliek no izvēlētajām noslēgtajām sienām un atvērtajām sienām ar izvēlētu pusi vismaz frēzes rādiusa plus **Stock to leave** attālumā. Pieskāriena pieļāvums ir mazākā no vērtībām: 0.01 mm vai puse no šīs nobīdes; faktisks kontakts joprojām tiek noraidīts. Ieejas vai izejas kustība, kas šķērso citu šīs sienas posmu, tiek noraidīta pat uzdevumos, kuros ir tikai sagatave. Noslēgtu ķēžu trajektorijas tiek pārbaudītas arī pret atvērtajām sienām ar izvēlētu pusi, ieskaitot to avota augšas augstumu, kad tas tiek pārnests griezumā. Atteikumā tiek nosaukta siena un griežamā ķēde vai, ja vienā gājienā griež vairākas noslēgtas cilpas, norādīts, ka tā ir grupa. Neiestatītas atvērtas viduslīnijas nav sienas un saglabā pieprasīto kustību, taču to galīgajiem griezumiem arī jāpaliek drošā attālumā no sienas ar izvēlētu pusi tajā pašā operācijā. Ja šķērsošana ir tīša, izmantojiet atsevišķu viduslīnijas operāciju. Ja nav nevienas atvērtas ķēdes ar izvēlētu pusi, esošā darbība nemainās. Neiestatītām viduslīnijām paliek arī to esošie atteikuma ziņojumi. Šai virzībai tiek noraidīti arī materiāla tiltiņi un avota sākuma/izejas punktu izvēles. Joprojām ir spēkā esošās atvērtu ķēžu vadības sistēmas/nodiluma kompensācijas pārbaudes; ieejas un izejas kustības, dziļuma līmeņi, ieiešana materiālā un savienojošās kustības darbojas kā līdz šim. Pirms postprocesēšanas pārbaudiet priekšskatījumu un ģenerēto trajektoriju.

Šīs pievienotās sienu pārbaudes izmanto hordu tuvinājumus, nevis precīzu attālumu līdz līknei. CL lokiem tiek pieprasīts 0.001 mm hordas bultas augstums; DXF ķēžu paraugpunktiem tiek pieprasīts 0.0001-0.0005 mm atkarībā no operācijas pielaides. Katrs paraugošanas algoritms loku dala ne vairāk kā 1024 segmentos. Kad šīs pieprasītās kļūdas ir sasniegtas, faktiskais drošības attālums līdz sienai var būt aptuveni par 0.0015 mm mazāks nekā pēc paraugpunktiem aprēķinātais, papildus pieskāriena pieļāvumam. Ļoti lielam lokam paraugošanas ierobežojumi var padarīt tā hordas mazāk precīzas. Tad pārbaude prasa lielāku drošības attālumu, tāpēc šī robeža joprojām ir spēkā. Vertikālu (XZ vai YZ) ieiešanas loku var noraidīt tieši virs materiāla, ja attālums ir tā divkāršas hordas kļūdas robežās. Ja atvērtas ķēdes ar izvēlētu pusi hordas ir pārāk neprecīzas, lai pārbaudītu pašas ķēdes virzību, ķēde tiek noraidīta, un ziņojumā tā tiek nosaukta. Sadaliet šo līkni īsākos lokos. Noslēgta ķēde tikai šī iemesla dēļ netiek noraidīta, bet tikai tad, ja tai tuvojas griezums ar izvēlētu pusi.

Ja avota rasējumā maina importēto ģeometriju, slāņus vai zīmēšanas secību, operācija ar Left/Right ķēdi kļūst novecojusi. Tas attiecas arī uz ķēdēm, kuras neizvēlējāties, un uz izmaiņām, kas saglabā visus ķēžu identifikatorus. Ģenerējiet to vēlreiz.

Ar **Do not touch** priekšskatījumā joprojām redzama nominālā virzība. Tas nolasa aizsargātos elementus, lai atbilstu ģenerēšanas lēmumam; Generate pārbauda griešanas trajektoriju, kas paliek pēc tam, kad aizsargātie apgabali to ir apgriezuši. Uzstādījumā ar sasvērtu darba koordinātu sistēmas nulles punktu priekšskatījumā var būt redzama virzība, ko Generate noraida.

| Grupa | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Puse | Auto (Inside, Outside); Auto pēc izvēlētajiem gredzeniem var izvēlēties Inside, un par to paziņo |
| Augstumi | Atvirzīšana (starp darba gājieniem) | sagataves augša + 10 |
| Augstumi | Pielikšanas dziļums | 5 |
| Augstumi | Uzlaide apakšā (Floor stock) | 0 |
| Gājieni | Galapstrādei atstātais materiāls | 0 |
| Gājieni | Tiltiņu skaits / platums / augstums | 0 / 5 / 1 |
| Lead in / Lead out | Pievirzīšana/atvirzīšana | Linear, garums 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out | Ieiešana materiālā | Iegremdēšana, spirāles rādiuss 1 |
| Precizitāte un izvade | Pielaide | 0.01 |

Tiltiņš nedrīkst būt augstāks par griezuma dziļumu. Ja tiltiņi ir ieslēgti, tiltiņa augstums, kas pārsniedz griezuma dziļumu (Top Z mīnus Bottom Z), tiek noraidīts, ziņojumā to nosaucot, piemēram, "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", tāpēc pārlēciens pār tiltiņu nekad nevar pacelties virs drošības plaknes.

**Tiltiņu pozīcijas.** Pēc noklusējuma tiltiņi tiek vienmērīgi izkārtoti pa katru noslēgto gredzenu. Lai katru tiltiņu novietotu tur, kur tas uzdevumā vajadzīgs, norādiet tā pozīciju kā modeļa X/Y punktu: MCP izmantojiet `edit_operation` ar `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (skaitam jāsakrīt ar pozīciju skaitu); projekta fails tās glabā zem `picks.tabs`, un šāds fails tiek saglabāts kā 104. versija, lai vecāka CamCraft versija to noraidītu, nevis izkārtotu tiltiņus vienmērīgi. Lapā Contour pagaidām redzams tikai tiltiņu skaits. Katra pozīcija pieder tai tuvākajam noslēgtajam gredzenam - norādiet punktu uz sienas vai blakus tai, ne tālāk par pusotru instrumenta diametru plus galapstrādei atstātais materiāls no frēzes trajektorijas - un tur tiek centrēts viens tiltiņš. Katram gredzenam, kuram tiltiņus liktu tiltiņu skaits, - katram gredzenam, kas tiek griezts zem tiltiņa augšas, bet visa modeļa kontūru frēzēšanā katras dziļuma joslas gredzeniem - vajag vismaz vienu pozīciju: gredzens bez tās varētu atbrīvot savu detaļu, tāpēc kontūru frēzēšana tiek noraidīta, un atteikuma norādītā vieta iezīmē šo gredzenu. Tikai gredzens, kurā neviens tiltiņš neietilpst, paliek viss stāvam zem tiltiņa augšas, tāpat kā ar tiltiņu skaitu. Atteikuma ziņojumā tiltiņš tiek nosaukts pēc tā numura sarakstā. Uz tiltiņu attiecas tas pats noteikums, kas uz tiltiņu, kurš izvietots pēc skaita: zem tiltiņa augšas paliek negriezts tā platums plus instrumenta diametrs, platāk tur, kur stūrim vai pieejai/atvirzei tas vajadzīgs, lai saglabātu platumu, un tiltiņš nekad netiek pārvietots. Pozīcija, kurā šo noteikumu nevar izpildīt, tiek noraidīta, ziņojumā to nosaucot, un nekas netiek griezts: pozīcija, kas neatrodas ne uz viena gredzena, divi tiltiņi, kas pārklājas vai saplūst vienā, tiltiņš, kas garāks par savu gredzenu, gredzens, kas netiek griezts zem tiltiņa augšas, tiltiņš, kurā iegriežas cits griezums. Sākumpunkts kopā ar norādītām pozīcijām, sasvērta (3+2 apstrāde) kontūru frēzēšana, DXF skices avots, atvērti posmi un **Do not touch** elementi pagaidām norādītas pozīcijas noraida; to izvēle skata logā un saraksts lapā Contour parādīsies nākamajā izstrādes posmā.

**Side Auto izvēlētam gredzenam** nolasa detaļu paša gredzena līmenī. Tas skatās tieši zem izvēlēto elementu augstuma diapazona augšas un tieši virs tā apakšas un pārbauda, kurā pusē ir materiāls. Tāpēc necaurejoša urbuma mala tiek griezta no iekšpuses, lai gan, skatoties no augšas, urbuma dibens aizpilda detaļas kontūru. Ja abi līmeņi nesakrīt vai materiāls ir abās pusēs, Auto atsakās un ziņojumā to nosauc: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Tādā gadījumā iestatiet Side pats. Ja nevienā līmenī nevienā pusē nav materiāla (loksnes detaļa), izšķir detaļas kontūra.

Tiek noraidīts arī izvēlēts gredzens, kura izvēlētā puse katrā līmenī atrodas detaļā, nevis tiek griezta tikai augšējā plakne gaisā. Piemēram, Outside uz cauruma sienas: ziņojumā ir nosaukts gredzens, detaļas augša un labojums: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Visa modeļa kontūru frēzēšana nemainās. Ja visa modeļa kontūru frēzēšana atstāj neapstrādātu sagataves materiālu starp divu kontūru apgājieniem, piezīmē ir nosaukta vieta un augstums ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Instrumenta trajektorija ir tā pati; noņemiet šo sagataves materiālu ar kabatas frēzēšanu vai pārbaudiet, vai siena var noturēties.

Uz detaļas izvēlēts atvērts posms tiek griezts tā brīvajā pusē (bez materiāla), ar nobīdi, kas vienāda ar instrumenta rādiusu plus galapstrādei atstātais materiāls. Ja posms izvēlēts uz sagataves, nobīdes pusi nosaka **Side**: Inside ir virzienā uz sagatavi, bet Outside ir prom no tās. Auto ir virzienā prom no detaļas; tam vajag detaļu, kurai katrā līmenī ir nepārprotami skaidrs, kurā pusē tā atrodas. Neviennozīmīga puse tiek noraidīta. Pirms postprocesēšanas pārbaudiet ģenerēto trajektoriju. CamCraft noraida atvērtu posmu, kura brīvā puse mainās vai kura nobīde iegriežas saglabājamajā detaļā. Posms ar detaļas avotu, kuram blakus nav detaļas materiāla, paliek kā kustība pa viduslīniju, un trajektorijas piezīmēs tas ir norādīts.

Cilnē **Passes** ieslēdziet **Arc turns at corners**, lai noapaļotu stūrus, kas pagriežas uz brīvo pusi (bez materiāla). Stūri, kas pagriežas pret detaļu, paliek asi, un trajektorijas piezīmēs tie ir norādīti. **Arc radius = tool radius** ir automātiskais iestatījums. Noņemiet to, lai ievadītu **Arc radius**.

Iekšējā **Ramp** ieiešana nolaižas pa pieeju un gredzenu ieiešanas leņķī. Neiestatīts ieiešanas leņķis nozīmē 3 grādus neatkarīgi no savienojošās kustības leņķa. Ja šai slīpajai ieiešanai ir par maz vietas, trajektorijā tiek ziņots par aizstāšanu un tiek izmantota iegremdēšanas padeve. Izlasiet ģenerētās piezīmes par ieiešanu.

Ārējā kontūru frēzēšanā **Ramp** arī nolaižas pa pievirzīšanas kustību un gredzenu uz katru līmeni. **Helix** izmanto to pašu slīpo ieiešanu, nevis spirālveida kustību; trajektorijas piezīme vienreiz paskaidro šo aizstāšanu. Noklusējuma **Plunge** nemainās. Ja līmenī ir tiltiņi vai pievirzīšanas kustība un gredzens ir par īsu slīpās ieiešanas leņķim, trajektorija tā vietā izmanto lēzenu, tikko skarošu iegremdēšanu pie pievirzīšanas kustības un nosauc iemeslu. Pārbaudiet šīs piezīmes un ģenerēto nolaišanos. Tas nesola slīpu ieiešanu starp visiem gredzeniem vienā dziļumā.

**Arc** ieiešana ārējā kontūru frēzēšanā nolaižas blakus sienai pa loku, kas beidzas pirmā griezuma virzienā. Ātrā pārvietošana apstājas **Plunge height** augstumā virs sagataves augšas (pēc noklusējuma 2 mm), tāpat kā citiem ieiešanas veidiem. Pēc tam instruments ar iegremdēšanas padevi nolaižas līdz loka sākumam. Viss loks tiek izpildīts ar griešanas padevi, ieskaitot tā stāvo pirmo daļu. Lai loku izpildītu lēnāk, iestatiet **Entry feeds > Ramp / helix / arc feed**.

Slīpā ieiešana pa izliektu vai loka veida pievirzīšanas kustību paliek pievirzīšanas brīvajā telpā (bez materiāla), ja nolaišanās augstums tur ietilpst, un turpinās pa gredzenu tikai tad, ja pievirzīšanas kustība ir tukša vai par īsu. Slīpās ieiešanas loka posmi tiek ierakstīti kā spirālveida loki ar operācijas pielaidi, nevis kā daudzas īsas taisnas hordas; slīpās ieiešanas leņķis tiek ievērots abos gadījumos. Tas aizstāj iepriekšējo slīpo ieiešanu, kas turpinājās arī pa sienu.

Ar vadības sistēmas vai nodiluma kompensāciju (**In control (G41/G42)** vai **Wear (G41/G42)** sadaļā **Accuracy and output > Cutter compensation > Compensation**) Ramp un Helix ieiešana (**Entry > Type**) vai pārejas starp līmeņiem (**Linking > Level to level**) tiek noraidītas, ziņojumā tās nosaucot (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Tā kā slīpā ieiešana nolaižas pa pievirzīšanas kustību un gredzenu, pirms ieslēdzas G41/G42, vadības sistēmas frēzes rādiusa vai nodiluma reģistrs uz šo nolaišanos neattiecas, un tā varētu iegriezties gatavajā sienā. Izmantojiet **Plunge** vai **Arc** ieiešanu un pāreju, vai arī pārslēdzieties uz **In computer** kompensāciju; nenoņemiet kompensācijas pārbaudi, lai iegūtu trajektoriju.

**Vadības sistēmas un nodiluma kompensācija atvērtai kontūrai.** **In control** un **Wear** darbojas arī atvērtai kontūrai, kurai ir zināma materiāla puse: skices ķēde, kas iestatīta uz Left vai Right, atvērta robeža ar Inside vai Outside ierobežojumu un uz detaļas izvēlēts atvērts šķautņu posms, kuram blakus ir materiāls. Atvērtai viduslīnijai nav sienas, no kuras veikt nobīdi, un tā joprojām tiek noraidīta, ziņojumā to nosaucot: neiestatīta skices ķēde, atvērta robeža uz tās viduslīnijas (ierobežojums On) vai posms, kuram blakus nav detaļas materiāla. Šādos gadījumos izvēlieties **In computer**. G41/G42 ieslēdzas ieejot un G40 atceļ izejot, tāpēc pieejām un atvirzēm vajag vietu: Perpendicular vai Linear pieeja/atvirze, kas ir vismaz instrumenta rādiusa garumā, vai, ja ir Arc vai Tangential pieeja/atvirze, **Before lead-in** un **After lead-out** pagarinājums (**Lead in / Lead out > Extensions**), katrs vismaz instrumenta rādiusa garumā. Linear pieeja/atvirze sniedzas aiz atvērtajiem galiem ārpus materiāla, tāpēc šaurā atvērtā rievā joprojām var ieiet un no tās iziet pa paralēlām joslām. Tiltiņi, stūru noapaļošanas pārejas, **Overlap past the start**, savienojošās kustības, paliekot dziļumā, Ramp un Helix ieiešana un sasvērti (3+2 apstrāde) uzstādījumi vadības sistēmas vai nodiluma kompensācijas gadījumā joprojām tiek noraidīti, tāpat kā apgriešana ar **Do not touch** un iekšējais stūris vai loks, kas vadības sistēmas kompensācijas režīmā ir par šauru frēzei.

<div class="guide-pair">

![2D kontūru frēzēšanas instrumenta trajektorija bez pievirzīšanas, iegremdējoties tieši sagataves stūrī](../../../images/guide/op-2d-lead-before.png) *Pirms: Lead iestatīts uz None, iegremdēšana notiek tieši uz kontūras.*

![2D kontūru frēzēšanas instrumenta trajektorija ar sešu milimetru loka pievirzīšanu, kas pa pieskari ieliecas sienā](../../../images/guide/op-2d-lead-after.png) *Pēc: loka pievirzīšana ieiet pa pieskari no brīvās sagataves daļas.*

</div>

**Biežākie atteikumi:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (urbums ir šaurāks par instrumentu – pārslēdziet Side uz Outside vai izvēlieties mazāku instrumentu); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (spraugu nevar izgriezt: tā ir šaurāka par instrumenta diametru); "a Contour's open boundary must be an open chain" (kontūru frēzēšanas atvērtajai robežai jābūt atvērtai ķēdei); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>".

2D Contour (kontūru frēzēšana) izmanto **Do not touch** skaldnes un šķautnes (grupa Geometry, **Boundaries**). Viss instruments paliek brīvs no tām griešanas, pieejas un atejas kustību, savienojošo kustību un iegremdēšanas laikā. Griezums, kas nevar palikt no tām brīvs, tiek noraidīts, ziņojumā to nosaucot.

**Galapstrādes secība.** Kad ir ieslēgts **Finish in this operation** (grupa Passes), kontūru frēzēšana izpilda galapstrādes secību izvēlētos slēgtos gredzenos, izvēlētos atvērtos posmos, kā arī visa modeļa un sagataves avotos. Rupjapstrādes josla griež pie atstājamās uzlaides plus **Finish allowance**. Pēc tam galapstrādes gājieni vienādās daļās pakāpeniski pietuvojas līdz atstājamajai uzlaidei, un katrs atkārtotais gājiens griež pie atstājamās uzlaides. Dibenā visās joslās paliek atstājamā uzlaide. Rupjapstrādes josla griež ar **Feed**; galapstrādes un atkārtoto gājienu joslas griež ar **Finish feed** vai ar Feed, ja nav iestatīta cita vērtība, un pievirzīšanas un atvirzīšanas kustību padeves atbilst to joslas padevei. Katra josla tiek plānota no jauna ar savām pievirzīšanas un atvirzīšanas kustībām un dziļuma līmeņiem, un starp joslām instruments paceļas līdz drošajai plaknei. Viena radiālā josla tiek izgriezta pilnībā, ar visiem tās gredzeniem, posmiem un dziļuma līmeņiem, pirms sākas nākamā josla. Ja kādu joslu nevar izgriezt, operācija tiek noraidīta, ziņojumā to nosaucot, norādot joslu un tās attālumu no sienas, piemēram, `rough band 1 of 2 at 6.0000 mm from the wall`.

Vienā izvēles sarakstā var būt gan slēgti gredzeni, gan atvērti posmi. Tad katra radiālā josla vispirms griež savus gredzenus un pēc tiem savus posmus, un starp tiem instruments paceļas līdz drošajai plaknei. Tiltiņi, **Do not touch** elementi, kompensācija vadības sistēmā (Control) vai nodiluma kompensācija (Wear), 3+2 apstrādes sagāšana un DXF skices avots kopā ar šo secību tiek noraidīti, ziņojumā tos nosaucot, un netiek griezti kā viens gājiens.

**Sākumpunkts atvērtā posmā.** Sākumpunkts, ko izvēlaties detaļas vai sagataves atvērtā posmā, tiek pieņemts tajā posma galā, kur sākas griešana. Šis punkts ir posma punkts, nevis instrumenta trajektorijas punkts. Izvēle otrā galā, gar posmu vai sākumā, kas varētu piederēt diviem galiem, tiek noraidīta, ziņojumā to nosaucot, un atteikumā ir norādīts, kurš gals jāizvēlas.

**Nenolasāmas detaļas tiek noraidītas.** Kontūru frēzēšana (Contour) vairs neziņo par griezumu vai to, ka "the part is solid below it" (detaļa zem tā ir viengabalaina), ja detaļas šķērsgriezumu kādā dziļumā nevar nolasīt. Visa modeļa, detaļas, apiešanas un izvēlētās trajektorijas tiek noraidītas, ziņojumā nosaucot, ka šķērsgriezumu nevar nolasīt (piemēram, atvērta vai nemanifolda čaula). Ārējā kontūra, kas pēc normalizēšanas kļūst tukša, vairs netiek uzskatīta par brīvu. Salabojiet vai importējiet modeli no jauna un tad ģenerējiet vēlreiz.

**Instrumenti, kas negriež ar centru.** Instruments, kas negriež ar centru, pievirzīšanas kustībā vai pārejā no līmeņa uz līmeni iegremdējas tikai tur, kur viss tā disks ir brīvs no deklarētās uzstādījuma sagataves. CamCraft to pierāda pret piesardzīgu sagataves pārklājumu, kas palielināts par sagataves režģa kļūdu (apaļstienim tas ietver patieso apli starp režģa hordām). Ja sagatave nav deklarēta vai disks pārklājas ar šo pārklājumu, iegremdēšana tiek noraidīta, ziņojumā to nosaucot, un tāpat tiek noraidīta sagatave, kuras režģa precizitāte nav zināma.

**Padeves sākuma augstums.** Grupu **Feed start** cilnē Lead in / Lead out, kas nosaka, kur iegremdēšana pāriet no ātrgaitas uz padevi, nolasa tikai 2D Contour (kontūru frēzēšana) un 2D Pocket. Jebkurš cits operācijas veids noraida norādītu augstumu, ziņojumā to nosaucot (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** joprojām tiek pieņemts visos veidos. Projekts, kas saglabāts agrākā laidienā ar norādītu augstumu cita veida operācijā, atveras ar augstumu, kas nolasīts kā Auto, un ar ielādes piezīmi, kurā nosaukta operācija.

## 2D Pocket

<!-- catalog:examples:start -->
**Piemēri**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Skats no augšas uz gājieniem, kas iztīra kabatas iekšpusi.](../../../operation-paths.svg#Pocket)

**Paredzēts:** slēgtas zonas iekšpuses iztīrīšanai līdz dibenam, atstājot salas. **Detect pockets / slots** lapā Model atrod kabatas un katrai rindai izveido vienu.

**Izvēle:** dibena skaldne vai slēgta šķautņu ķēde; atvērta ķēde kā iekļaušanas vai izslēgšanas robeža tiek noraidīta.

DXF profilā izvēlieties slēgtas ķēdes vai profila slāni. Ķēde, kas atrodas citas izvēlētas tā paša profila ķēdes iekšpusē, ir sala. Dažādu profilu ķēdes nekad neveido salas cita citā. Izvēlēta viena profila cilpa, kas aptver cita profila salu, iztīra arī šo salu. Atvērtas ķēdes un daļēji pārklājošās ķēdes tiek noraidītas, ziņojumā tās nosaucot, kad tās izvēlaties. Kabata uz DXF ķēdēm nepieļauj sagāšanu. Noņemiet sagāšanu. Iestatiet augstumus no sagataves, jo DXF profilam nav modeļa augstumu. 2D Adaptive un 2D Offset pieņem tādu pašu izvēli.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Gājieni | Stratēģija | Auto (Zigzag, Waterline, Offset rings); Auto apaļai kontūrai izvēlas Waterline, citādi Zigzag |
| Gājieni | Sānu pielikšana (stepover) | 3 |
| Gājieni | Galapstrādei atstātais materiāls | 0 |
| Gājieni | Optimal load (% no D) | apmēram 14.6 (izmanto Offset rings) |
| Gājieni | Pass starts at | Auto (Inside, Outside); izmanto Waterline un Offset rings |
| Augstumi | Pielikšanas dziļums | 5 |
| Augstumi | Uzlaide apakšā (Floor stock) | 0 |
| Lead in / Lead out | Ieiešana materiālā | Helix, rādiuss 1 (Plunge – iegremdēšana, Ramp, Arc) |

**Pārāk mazs solis, lai to izvadītu ar postprocesoru.** Attālumam starp gājieniem (sānu pielikšanai vai solim, ko dod **Optimal load**) jābūt vismaz 0.001 mm; tas ir mazākais solis, ko var parādīt postprocesora izvadīta koordināta. Mazāks solis izvadītu kustības, kas noapaļojas līdz vienam un tam pašam vārdam, tāpēc tas tiek noraidīts, ziņojumā to nosaucot, pirms tiek veidota jebkāda ģeometrija ("stepover ... mm is below the 0.001 mm posting lattice" vai "optimal-load step ...").

**Ramp bez slīpuma leņķa.** **Ramp** ieiešana bez iestatīta slīpuma leņķa nolaižas 3 grādu leņķī gar pirmo griezumu, nekad stāvāk. Ja šī slīpā ieiešana neietilpst, to aizstāj spirāle, un trajektorijas piezīme to nosauc. Ja neietilpst arī neviena spirāle, operācija tiek noraidīta, ziņojumā to nosaucot ("entry refused: no ramp at the default ramp angle and no helix fits"); mēģiniet mazāku spirāles rādiusu vai citu ieiešanas veidu. Ieiešana nekad neaizstāj slīpo ieiešanu ar iegremdēšanu viengabalainā sagatavē.

![Izvēlēta 2D kabatas operācija ar Passes parametru paneli un vairāklīmeņu kabatas trajektoriju skata logā](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![2D zigzaga kabatas trajektorija ar platu sānu pielikšanu (četri komats pieci milimetri), kas atstāj rupju attālumu starp gājieniem](../../../images/guide/op-2d-stepover-before.png) *Pirms: platāka sānu pielikšana (4.5 mm) izvieto gājienus tālāk citu no cita.*

![2D zigzaga kabatas trajektorija ar smalku sānu pielikšanu (viens komats astoņi milimetri), kas blīvi aizpilda dibenu ar gājieniem](../../../images/guide/op-2d-stepover-after.png) *Pēc: mazāka sānu pielikšana (1.8 mm) izvieto gājienus cieši pa visu dibenu.*

</div>

<div class="guide-pair">

![2D kabatas Waterline trajektorija ar tiešu vertikālu iegremdēšanu taisni kabatas dibenā](../../../images/guide/op-2d-entry-before.png) *Pirms: Plunge ieiešana iegremdējas taisni pa Z.*

![2D kabatas Waterline trajektorija ar spirālveida ieiešanu, kas pakāpeniski nolaižas katrā kabatas dziļumā](../../../images/guide/op-2d-entry-after.png) *Pēc: Helix ieiešana nolaižas pa spirāli ar ieprogrammēto rādiusu.*

</div>

**Pass starts at** (cilne Passes) nosaka, kur sākas katrs gredzenu līmenis. Tā ir tā pati opcija, kas 2D Offset:

- **Auto** griež gredzenus no zonas vidus uz āru. Ja zonā ir sala un zonas ārējā mala visapkārt atrodas ārpus sagataves, Auto sāk pie ārējās malas, tāpat kā **Outside**. Tad caurejošs griezums neatbrīvo sagataves joslu starp salu un sagataves malu.
- **Outside** sāk pie zonas ārējās malas un virzās uz iekšu. Ja ierobežojums (containment) ir Outside, ārējā mala ir sagataves mala.
- **Inside** sāk pie salas vai detaļas sienas un virzās uz āru.

Gredzenu secība ir tikai gredzenu stratēģijām (Waterline, Offset rings). Gredzenveida gājienos ap detaļu savienojošā kustība starp gredzeniem, kas nevar palikt dziļumā, paceļas līdz **Between passes** plaknei (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** paceļ līdz drošajam augstumam, bet **Retract plane** vai **Keep down** paceļ līdz atvilkšanas plaknei, un plakne ir nosaukta apkopotajā piezīmē par pacelšanu. Ja Waterline vai Offset rings ar **Inside** vai **Outside** izvēlaties **Helix**, **Ramp** vai **Plunge**, šī ieiešana tiek saglabāta un parādās viens informatīvs brīdinājums (`entry_not_recommended`), kas iesaka **Arc**. Zigzag rindas un atlikušā materiāla apstrāde saglabā savu secību un iepriekšējās savienojošās kustības. Ja tām iestatāt Inside vai Outside, trajektorijas piezīmēs ir teikts, ka šī opcija netiek izmantota.

**Do not touch** attiecas arī uz 2D Pocket, ieskaitot atlikušā materiāla apstrādi. Sadaļā **Geometry > Boundary > Boundaries** izvēlieties **Pick protected** un atlasiet modeļa skaldnes vai šķautņu ķēdes. Izvēlieties **Done**, iestatiet **Clearance** un izvēlieties **Apply**. Aizliegtā zona aizsargā asmeņus, kātu un instrumentu turētāju griezumos, ieiešanas kustībās, savienojošajās kustībās, kas paliek dziļumā, ātrgaitas savienojošajās kustībās un noslēdzošajā pacelšanā drošā augstumā. Clearance pievieno papildu atstatumu pie **Stock to leave**. Griezums, kuram nav drošas vietas, tiek noraidīts, ziņojumā to nosaucot; pārbaudiet atlikušo sagataves materiālu ap aizsargātajiem elementiem. MCP rīks `set_operation_do_not_touch` iestata tādu pašu aizsardzību.

Plānots stūra izgriezums, ko neviens gājiens nevar sasniegt, nav pabeigts griezums. Operācijas piezīmes norāda robežas stūri: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Katrs izlaistais stūris tiek nosaukts vienu reizi, pat ja tas atkārtojas vairākos līmeņos. Materiāls šajā stūrī paliek. Pārbaudiet trajektoriju un pēc vajadzības mainiet instrumentu, robežu vai izgriezuma izvēli; pirms izvades ar postprocesoru ģenerējiet no jauna un pārbaudiet.

**Entry positions (pre-drilled)** (cilne Lead in / Lead out): slēdža uzvirzes tekstā teikts, ka instruments iegremdējas taisni lejup iepriekš izurbtā caurumā no agrākas urbšanas operācijas šajā uzstādījumā, ja caurums ir pietiekams, lai instruments brīvi nonāktu līdz šim līmenim; citos līmeņos saglabājas virs tā norādītā Entry metode.

**Brīdinājums rediģēšanas laikā par instrumenta ietilpšanu:** ja 2D Pocket instrumentam nav nevienas pozīcijas tieši tajā apgabalā, ko grieztu Generate (pēc instrumenta rādiusa un **Stock to leave** atņemšanas), CamCraft brīdina jau rediģēšanas laikā, nevis gaida, kad ģenerēšana tiks noraidīta. Tas pats ieteikums lietotnē parādās operācijas cilnē **Geometry** un kā augšējā līmeņa lauks `warning` MCP `add_operation`, `edit_operation`, `set_tool` un `set_operation_area` atbildēs (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Rediģēšana tik un tā izdodas, un to var atsaukt. Brīdinājums neparādās, ja instruments ietilpst (piemēram, ar **Outside** ierobežojuma robežu, kas ļauj griezt, ienākot no brīvas telpas ārpus materiāla), ja ir ieslēgta atlikušā materiāla apstrāde vai ja ģeneratora apgabalu rediģēšanas laikā nevar izveidot (piemēram, sagāzta 3+2 apstrādes koordinātu sistēma, pagriezta WCS vai skices kontūra), tāpēc par derīgu kabatu nekad nebrīdina, balstoties uz aptuvenu novērtējumu.

**Biežākie noraidījumi:** "pocket is narrower than the tool" (kabata ir šaurāka par instrumentu) (joslai ap detaļu, kuras avots ir sagatave, noraidījumā nosaukta sagataves josla, instrumenta diametrs, galapstrādei atstātais materiāls uz katru sienu un, taisnstūra joslai, minimālais sānu platums, un ieteikts mazāks instruments, platāka sagataves uzlaide vai 2D Contour kontūru frēzēšana); "stepover leaves bands the tool cannot reach" (sānu pielikšana atstāj joslas, kuras instruments nevar sasniegt); izvēle, kas "projects to a line from above and bounds no area" (skatā no augšas projicējas par līniju un neierobežo nevienu laukumu).

Pocket, 2D Adaptive un 2D Offset kā joslas sienas var izmantot arī divas vaļējas detaļas malas. Sagataves kontūra noslēdz joslas galus. Abām sienām jābūt horizontālām vienā augstumā un jāiet vienai gar otru, nekrustojoties. **Extend past** pagarina joslas vaļējos galus gar sienām, joslu nepaplašinot. Ja pagarinājums ir nulle, instrumenta centrs apstājas viena rādiusa attālumā sagataves malas iekšpusē; pagarinājums, kas ir vismaz viens rādiuss, šo malu pilnībā šķērso. Jauktas vaļēju un noslēgtu elementu izvēles, neviennozīmīgas joslas un instrumenta ierobežojums On vai Outside tiek noraidīti.

U veida necaurejošai rievai var izmantot tās apakšas skaldni vai visas trīs augšmalas šķautnes. Abas sānu sienas un noslēgtais gals nosaka rievu; sagataves kontūra noslēdz tās vaļējo galu. **Extend past** atver šo galu aiz sagataves malas. Trūkstoša siena, atšķirīgi sienu augstumi vai neviennozīmīgs vaļējais gals tiek noraidīts.

**Arc turns at corners and links** noapaļo kabatu grupas operāciju stūrus. Tā neobligātais **Arc radius**, ja nav norādīts, pēc noklusējuma ir vienāds ar instrumenta rādiusu. Norādītajam rādiusam jābūt vismaz 0.01 mm un ne lielākam par instrumenta rādiusu. Trajektorijas piezīmēs ir norādīts materiāls, kas noapaļošanas dēļ paliek stūros. Adaptive trohoidālā (Trochoidal) metode šo opciju noraida, jo tās cilpas jau nodrošina loka kustību.

**Rest machining** cilnē **Passes** ļauj mazākam instrumentam nogriezt to, ko atstājusi iepriekšējā rupjapstrāde. Ieslēdziet to, izvēlieties **Rest stock from > Previous operations** un pēc tam nospiediet **Apply**. CamCraft nolasa sagatavi, ko šī uzstādījuma iepriekšējās operācijas atstājušas katrā griešanas dziļumā; ievadītie iepriekšējā instrumenta izmēri tiek paslēpti. **Rest allowance** palielina atlikušā materiāla laukumu, lai tas pārklātos ar iepriekšējo griezumu. Piemēram, veiciet kabatas rupjapstrādi ar 12 mm frēzi un pēc tās novietojiet 6 mm Pocket, lai iztīrītu atlikušos stūrus. Ģenerējiet programmu secīgi. Ja iepriekšējās operācijas šajos dziļumos neko nav nogriezušas, tiek izgriezta visa kabata; ja nekas nav palicis, ģenerēšana ziņo "no rest material" (nav atlikušā materiāla).

Atlikušā materiāla apstrāde atbalsta Waterline, Offset rings un Zigzag; Auto izmanto Waterline. Vecā Pocket Adaptive stratēģija tiek noraidīta. Trūkstošas vai novecojušas iepriekšējās instrumenta trajektorijas tiek noraidītas, un ziņojumā tas ir nosaukts: "generate the program in order" (ģenerējiet programmu secīgi) vai "regenerate the program in order" (ģenerējiet programmu secīgi vēlreiz). Noraidījums ir arī tad, ja ir iepriekšēja atspējota operācija ar reģistrētu griezumu; atceliet tās atspējošanu vai izvēlieties **Entered tool**, kas paļaujas uz jūsu ievadītajiem izmēriem, nevis nolasa iepriekšējos griezumus. Atlikušā materiāla apstrāde pēc iepriekšējām operācijām (Previous operations) sagāztai Pocket operācijai tiek noraidīta; noņemiet sagāšanu vai izmantojiet Entered tool. Ieiešanu iepriekš urbtā caurumā un atlikušā materiāla apstrādi nevar apvienot; izslēdziet vienu no tām.

**Caurums apakšā nav sala.** Caurumam, kas atveras kabatas izvēlētajā apakšā, frēze griežot iet pāri, nevis atstāj to stāvam kā salu: cilindrisks padziļinājums virs caurejoša cauruma tiek apstrādāts kā kabata ar instrumentu, kas ietilpst šajā padziļinājumā, un rievai ar caurumiem apakšā nepaliek šķērsām ribas. **Detect pockets / slots** (un MCP rīks `detect_pockets`) par salām uzskata tikai tos iekšējos gredzenus, kuros materiāls paceļas virs apakšas, un pārējos uzskaita kā `holes`.

**Vaļēja kabata tiek griezta pāri tās vaļējai malai.** 2D Pocket uz izvēlētas apakšas iziet pāri katrai vaļējai malai, aiz kuras nav detaļas materiāla: instrumenta centrs iziet aiz malas par pusi instrumenta rādiusa, tāpēc frēze to pārsniedz par pusotru rādiusu un neatstāj ne plānu materiāla kārtu gar malu, ne materiālu stūros, kur tai pievienojas siena. **Stock to leave** attiecas tikai uz sienām, nevis uz vaļējo malu. Noslēgtai kabatai nekas nemainās, tāpat arī laukumam, ko pats uzzīmējāt ar **Boundaries**. Vaļējs iegriezums, kas ir nedaudz platāks par instrumentu, tiek izgriezts; par instrumentu šaurāks iegriezums tiek noraidīts, un ziņojumā tas ir nosaukts (tāpat arī vaļēja izvēlēta apakša ar asu iekšējo stūri, kas mazāks par apmēram 84 grādiem). 3D Pocket to pašu likumu piemēro savām izvēlētajām skaldnēm.

<a id="pre-drilled-entry"></a>

### Ieiešana iepriekš urbtā caurumā

Ja ir ieslēgts **Entry positions (pre-drilled)**, 2D Pocket, 2D Adaptive, 3D Pocket un Slot veic iegremdēšanu taisni lejup caurumā, ko izveidojusi Drill urbšanas operācija, kas tajā pašā uzstādījumā ir pirms tām. Jebkurš cits operācijas veids šo slēdzi noraida, un ziņojumā tas ir nosaukts. Caurumu izmanto tikai tad, ja tas ir pierādīts:

- urbtais caurums ir vismaz instrumenta diametrā plus 0.1 mm katrā pusē;
- sagatave, ko atstājusi iepriekšējā programmas daļa, zem instrumenta diska ir atvērta līdz pat līmenim, kurā ieiet;
- urbja smailes konuss tiek ņemts vērā tikai tur, kur tas ir platāks par disku.

Nepierādīts caurums nekad netiek uzskatīts par tukšu telpu. Ja neviens caurums nav pierādīts (pirms tam nav Drill operācijas, urbis ir par šauru, caurums beidzas virs līmeņa, instruments negriež pa centru, 3+2 apstrādes pozīcija), paliek spēkā jūsu izvēlētā Entry metode, un trajektorijas piezīme paskaidro iemeslu.

- **2D Pocket:** tiek izmantots pierādītais caurums, no kura griešana var virzīties tālāk ārā; katrā līmenī iegremdēšana notiek šajā caurumā.
- **Slot:** gājiens tiek sadalīts punktā, kas ir vistuvāk caurumam: beigu daļa tiek griezta virzienā uz priekšu, pēc tam sākuma daļa tiek griezta pretējā virzienā pēc jaunas ieiešanas caur caurumu. Rieva ar apaļu apakšu (**Floor radius** lielāks par 0) caurumus vēl nenolasa un to pasaka, nosaucot to ziņojumā.
- **2D Adaptive:** Spiral plāns izplešas no cauruma, par urbumu pieņemot instrumenta disku, un katrā līmenī iegremdēšana notiek šajā caurumā bez spirāles un bez slīpas ieiešanas. Tam nepieciešams caurums, par kuru pierādīts, ka tas ir atvērts līdz pēdējam griešanas līmenim, centrs vismaz 0.05 mm frēzes centra apgabala iekšpusē, instruments, kas griež pa centru, un **Pass starts at** iestatījums Auto. Atlikušā materiāla apstrāde, trohoidālā (Trochoidal) metode un **Do not touch** elementi caurumus vēl nenolasa, un katrs no tiem to norāda piezīmē.
- **3D Pocket:** vienkāršā līmeņu secībā katrā līmenī iegremdēšana notiek caurumā, kas ir atvērts līdz līmeņa plaknei, kura centrs atrodas līmeņa frēzes centra apgabala iekšpusē un no kura viena horda šī apgabala iekšpusē sasniedz plānu, nešķērsojot nevienu plānotu darba gājienu. **Pass starts at** Inside vai Outside, kā arī līmeņi, kurus apkalpo HSM plāns, saglabā savu ieiešanu.

**Ar roku ievadīts ieiešanas punkts (2D Pocket).** Caurumu, ko nav izveidojusi neviena Drill urbšanas operācija, var norādīt ar roku, izmantojot MCP `edit_operation` ar `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` un `hole_exists`). Punktu pieņem tikai ar skaidri norādītu izvēli `hole_exists: true`, kas apliecina, ka caurums tur tiešām ir, un tikai 2D Pocket operācijai ar ieslēgtu ieiešanu iepriekš urbtā caurumā. Bez šīs izvēles, cita veida operācijā vai ar nederīgu skaitli tas tiek noraidīts, un ziņojumā tas ir nosaukts. Ģenerēšanas laikā punktu noraida, ziņojumā norādot skaitļus, ja diametrs ir mazāks par instrumenta diametru plus 0.1 mm katrā pusē, ja tā centrs atrodas ārpus apgabala, ko griež kabatas operācija, ja `bottom_z` ir augstāk par dziļāko griezumu, ja kabata ir 3+2 apstrādes pozīcijā vai ja tā iegremdēšanas kolonna ieiet **Do not touch** aizsargzonā. Punkts, kas iztur pārbaudi, tiek pievienots iepriekšējo Drill operāciju caurumiem; trajektorijai ir viena piezīme, kurā nosaukts šis punkts un pateikts, ka tas balstās uz jūsu izvēli, jo neviena operācija to nepierāda. Rediģējot punktu, trajektorija kļūst novecojusi.

## 2D Adaptive

<!-- catalog:examples:start -->
**Piemēri**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Skats no augšas uz cilpveida kabatas darba gājieniem ar mazu radiālo saķeri.](../../../operation-paths.svg#Adaptive2D)

**Paredzēts:** kabatas rupjapstrādei ar nemainīgu instrumenta sānu slodzi, lai instruments varētu strādāt dziļāk un ātrāk, nekā to ļauj fiksēta sānu pielikšana. Izvēlieties to Pocket vietā cietiem materiāliem vai dziļai rupjapstrādei; tas ir Pocket mehānisms, kurā gājienu atstatumu nosaka slodze.

**Izvēle:** tāpat kā Pocket. DXF profilam ir spēkā 2D Pocket izvēles un noraidījumi.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Gājieni | Optimal load (% no D) | apmēram 14.6 |
| Gājieni | Galapstrādei atstātais materiāls | 0 |
| Augstumi | Pielikšanas dziļums | 5 |
| Lead in / Lead out | Ieiešana materiālā | Helix, rādiuss 1 |

Adaptive un Offset rings darba gājienu atstatumu nosaka kā **Optimal load** x instrumenta diametrs, nevis ar sānu pielikšanu. MCP vai skripta izsaukums, kurā norādīts `stepover` operācijai 2D Adaptive vai 2D vai 3D Pocket ar Adaptive vai Offset rings, tiek noraidīts, un ziņojumā tas ir nosaukts: iestatiet `optimal_load` (sānu pielikšana / instrumenta diametrs, ne vairāk kā 0.5) un nenorādiet `stepover`. Sānu pielikšana, ko saglabājis agrāks izsaukums, netiek noraidīta.

Spirālveida ieiešana tiek veidota pietiekami lēzena, lai pirmais aplis pēc tās nepārsniegtu plānotāja slodzes ierobežojumu. Stāvāks solis tiek ierobežots līdz šai robežai, un instrumenta trajektorija to paziņo ("adaptive: helix pitch held at ... mm"). Ja ierobežojums prasa vairāk vijumu, nekā spirālei spēj izvadīt postprocesors, kabata tiek noraidīta, un ziņojumā tā ir nosaukta; izmantojiet slīpu ieiešanu vai iegremdēšanu, vai dziļāku līmeni.

2D un 3D Adaptive trohoidālie attīrīšanas gājieni tiek pārbaudīti attiecībā pret saskares ierobežojumu. Ja attīrīšanas gājiens pārsniedz šo ierobežojumu, gājiens pats sadalās dziļuma soļos, un instrumenta trajektorija parāda nosauktu informatīvu brīdinājumu.

Ja ir ieslēgts **Entry positions (pre-drilled)**, Spiral plāns var sākties pierādītā urbtā caurumā, ko izveidojusi agrāka urbšanas operācija šajā uzstādījumā; skatiet [Ieiešana iepriekš urbtā caurumā](#pre-drilled-entry).

**Method** izvēlas Spiral vai Trochoidal. Trohoidālā metode (Trochoidal) seko kabatas vidusjoslām, tostarp paralēliem atzarojumiem ap salām, un pēc tam attīra stūrus. Ar **Method = Trochoidal** parādās šādas papildu vadīklas:

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Gājieni | Maksimālā saskare | 90 grādi; solis uz priekšu tiek samazināts, lai ievērotu šo ierobežojumu |
| Gājieni | Cilpas platums | Visa pieejamā vieta; pēc izvēles var ierobežot joslu, ko noklāj cilpu centri |
| Gājieni | Atgriešanās | Auto: 0.3 mm mikropacēlums, ja to atļauj drošais augstums, citādi Retract |
| Gājieni | Mikropacēluma augstums | 0.3 mm, ja izvēlēts Microlift |
| Padeves | Atgriešanās padeve | Griešanas padeve; pēc izvēles var norādīt citu padevi |

Maksimālajai saskarei jābūt lielākai par 0 un ne lielākai par 180 grādiem. Norādītajam cilpas platumam jābūt pozitīvam; faktisko platumu ierobežo pieejamais kanāls. Mikropacēlums virs drošā augstuma tiek noraidīts. Izvēlieties Retract, ja atgriešanās laikā jāpaceļas augstāk. Šīs vadīklas neattiecas uz Spiral.

**Pass starts at** (cilne Passes) nosaka, kur sākas katrs līmenis. Tā ir tā pati opcija, kas 2D Offset:

- **Auto** ir plāns, pēc kura 2D Adaptive vienmēr ir griezis.
- **Outside** sāk pie laukuma ārējās malas un virzās uz iekšu. Kur laukums sniedzas pāri sagataves malai un ir vieta ieiešanai gaisā (ārpus materiāla), adaptīvais plāns nogriež joslu virzienā no brīvās telpas uz iekšu un beidz pie detaļas sienas. Kur tas tā nav (piemēram, Outside robeža, kas beidzas vietā, kur instruments pieskaras sagatavei, vai slēgta kabata), Offset rings gredzeni apstrādā laukumu no tā ārējās malas uz iekšu, un operācijas piezīmes to norāda.
- **Inside** sāk kabatas bez salām vidū un paplašinās uz āru līdz tās sienai (adaptīvais plāns). Laukums, kurā ir salas vai detaļa, tiek apstrādāts ar Offset rings gredzeniem virzienā no salas vai detaļas sienas uz āru, un piezīmes to norāda.

Trohoidālajai metodei (Trochoidal) nav gredzenu secības: tā noraida Inside un Outside.

**Do not touch** (cilne Geometry, **Boundaries**): tāpat kā 2D Offset, ar abām metodēm. 2D Adaptive plāno vienu laukumu visiem līmeņiem, tāpēc tā aizliegtā zona aptver katru līmeni no apakšas līdz drošajam augstumam. Blakus aizsargātam elementam, kas ir zemāks par griezuma augšu, tas atstāj vairāk sagataves materiāla nekā 2D Offset, kas aizliegto zonu ievēro katrā līmenī atsevišķi.

**Biežākie atteikumi:** tādi paši kā Pocket. Ar **Method = Trochoidal** (trohoidālā metode) – **Pass starts at** vērtība, kas nav Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Koncentrisku nobīdes gājienu skats no augšas kabatā.](../../../operation-paths.svg#Offset2D)

**Paredzēts:** kabatas rupjapstrādei koncentriskos gredzenos no robežas uz iekšu ar nemainīgu sānu pielikšanu. Izvēlieties to Adaptive vietā, ja nepieciešams vienmērīgs nobīžu raksts, nevis nemainīga slodze.

**Atlase:** tāda pati kā Pocket. **Iestatījumi:** sānu pielikšana 3, pielikšanas dziļums 5, galapstrādei atstātais materiāls 0, ieiešana Helix (spirāle) ar rādiusu 1.

DXF profilam 2D Offset izmanto tādu pašu atlasi kā 2D Pocket.

**Zināma problēma versijā 0.26.0:** **Inside** un **Outside** operācijā 2D Offset paredzēto līmeņu gredzenu vietā var izveidot slīpus lineārus griezumus un pacēlumus. Pirms postprocesēšanas pārbaudiet šīs trajektorijas; ja tas ietekmē uzdevumu, izmantojiet **Auto**. Šī laidiena piezīme ir spēkā, līdz tiek izlaista versija ar labojumiem.

**Pass starts at** (cilne Passes) nosaka, kur sākas katrs līmenis:

- **Auto** apstrādā slēgtas kabatas gredzenus virzienā no laukuma vidus uz āru. Šādā secībā 2D Offset vienmēr ir griezis. Ap detaļu **Auto** izvēlas Inside vai Outside (skatīt tālāk).
- **Outside** sāk pie laukuma ārējās malas un virzās uz iekšu. Katrs gredzens ir par vienu sānu pielikšanu tālāk uz iekšu nekā iepriekšējais. Detaļas siena tiek apstrādāta pēdējā. Ar Outside robežu ārējā mala ir sagataves mala: katrs līmenis sākas ārpus sagataves un beidzas pie detaļas sienas. Izmantojiet to, lai sagatavē nebūtu pilna platuma rievu.
- **Inside** sāk pie detaļas vai salas sienas un virzās uz āru. Katrs gredzens seko sienām, un ārējā mala tiek apstrādāta pēdējā.
- Kur saplūst divu daivu nobīdes gredzeni, gredzeni saplūšanas vietā vairs negriež pilna platuma gājienu.
- Daži griezumi joprojām notiek ar pilnu instrumenta platumu. Tad instrumenta trajektorija parāda **Pass start** brīdinājumu, kurā nosaukts gadījums:
  - **Outside** slēgtā kabatā: pirmais gredzens iet gar kabatas sienu.
  - **Inside** ar Outside robežu: pirmais gredzens iet gar detaļas sienu.
  - **Inside** ap salu: pirmais gredzens iet gar salas sienu.
  - Vieta, kas ir šaurāka par instrumentu plus vienu sānu pielikšanu, vai sagataves daļa, ko sākuma mala nesasniedz.
- Materiāls cauruma iekšpusē (doba izciļņa urbums, sagatave gredzenveida detaļas iekšpusē) sākas no savas malas. Ar **Inside** tam nav cauruma, no kura sākt, tāpēc tas tiek griezts no vidus uz āru, tāpat kā to griež **Auto**, un piezīme to norāda.
- Ja gredzeni no sākuma puses atstātu nenogrieztu materiālu, šis laukums tā vietā tiek apstrādāts **Auto** secībā, un **Pass start** brīdinājums norāda, cik lielu laukumu gredzeni būtu atstājuši.

Kur laukums iet apkārt detaļai (Outside robeža), Auto, Inside un Outside griež vienus un tos pašus gredzenus. Gredzeni ir detaļas nobīdes, kas apgrieztas līdz laukumam, kuru var sasniegt instrumenta centrs. Kur saplūst gredzeni no divām detaļas pusēm, aizpildošie gredzeni ar mazāku soli nogriež joslu starp tiem. Izvēle maina tikai sākuma pusi un gredzenu secību:

- **Inside** vispirms apstrādā detaļas sienu un virzās uz āru.
- **Outside** griež tos pašus gredzenus pretējā secībā. Ārējā mala ir pirmā, un detaļas siena ir pēdējā. Neviens gredzens neapstājas pie detaļas sienas.
- **Auto** izvēlas Outside, ja sagatave ir zināma un laukuma ārējā mala visapkārt ir gaisā (ārpus materiāla). Visos citos gadījumos tas izvēlas Inside.

Katrs griezums ar pilnu instrumenta platumu ir nosaukts trajektorijā. Izlasiet šīs piezīmes, pirms palaižat postprocesoru.

**Start** un **Exit** (grupa Entry and exit) nosaka, kur katrā līmenī instruments ieiet un iziet. Noklikšķiniet uz **Type X Y** un ievadiet modeļa X un Y vai noklikšķiniet uz **Pick start** vai **Pick exit** un pēc tam uz skatloga.

- Katra līmeņa pirmais gredzens sākas tā punktā, kas ir vistuvāk sākumpunktam. Iegremdēšana, spirāle vai slīpā ieiešana nolaižas tur. Arc ieiešana nolaižas gaisā ārpus sagataves, un tās loks tur sasniedz gredzenu. **Pass starts at** izvēlas, kurš gredzens ir pirmais.
- Katra līmeņa pēdējais gredzens turpinās līdz tā punktam, kas ir vistuvāk izejas punktam, un tur instruments paceļas.
- Punkts var atrasties līdz 1.5 instrumenta diametriem no sava gredzena. Tālāks punkts vai ieiešana, kas tur neietilpst, tiek noraidīta, un ziņojumā tā ir nosaukta. Punkts netiek pārvietots.
- Sasvērta (3+2 apstrāde) 2D Offset operācija šos punktus nepieņem.

**Approach distance** (cilne **Lead in / Lead out**, grupa **Approach**) darbojas, ja **Pass starts at** ir **Inside** vai **Outside**. Tas ir attālums ārpus sagataves malas, kurā instruments gaisā nolaižas līdz griešanas dziļumam, pirms virzās uz pirmo griezumu. Noklusējuma vērtība ir 2 mm, un nulle ir atļauta. Ar Auto šī rinda ir paslēpta. 2D Pocket un 2D Adaptive ir tāda pati rinda. Viena izmaiņa ir viens atsaukšanas solis, un projekta fails saglabā vērtību. Aģenti to iestata kā `links.approach.approach_distance` ar `edit_operation` vai `add_operation`. Negatīva vērtība tiek noraidīta, un ziņojumā tā ir nosaukta: "the approach distance outside the stock must be zero or a positive length in mm" (pieejas attālumam ārpus sagataves jābūt nullei vai pozitīvam garumam milimetros).

**Gredzenu savienojumi plaknē un nosauktie pacēlumi:** Waterline un Offset gredzenu darba gājieniem ap detaļu (operācijās 2D Offset, 2D Pocket un 2D Adaptive rezerves gredzenos), kad **Pass starts at** ir iestatīts uz **Inside**, **Outside** vai **Auto**, gredzeni paliek dziļumā un tiek savienoti griešanas plaknē. Iestatījumos **Inside** un **Outside**, kur sagataves mala atrodas tuvu liektai detaļas sienai, CamCraft uztver detaļas sienu kā vienu sienu (izmantojot 10 um robežas pielaidi, kas aptver loku iztaisnošanas atšķirības abās pusēs), nevis atdala sīkus sienas posmus; tādējādi instruments netiek pacelts pāri detaļai uz sīkiem posmiem un tur netiek iegremdēts materiālā. CamCraft pierāda vai nu taisnu padeves hordu, kas iet pa tukšu vietu vai jau nogrieztu materiālu, vai arī pārvietošanos gar apgabala malu **Max stay-down distance** robežās, kas negriež ar pilnu instrumenta platumu. Instruments tiek pacelts tikai tad, ja nevar pierādīt nevienu savienojumu plaknē, un tas notiek saskaņā ar **Lead in / Lead out > Linking > Between passes**: tas paceļas līdz drošajam augstumam, ja **Between passes** ir **Clearance plane**, vai līdz atvirzīšanas plaknei, ja **Between passes** ir **Retract plane** vai **Keep down**. Pacēlumi tiek grupēti pēc iemesla un plaknes. Katra grupa pievieno vienu piezīmi, kurā nosaukta plakne (`the tool lifted to the clearance height` vai `the tool lifted to the retract plane`), pacēlumu skaits, pirmā pacēluma pozīcija un iemesls (iziešana no brīvā apgabala, sadursme ar Do not touch palīgierīci, plānota griezuma šķērsošana, nenogrieztas sagataves griešana ar pilnu instrumenta platumu, maksimālā attāluma pārsniegšana bez instrumenta pacelšanas vai arī apstiprināta apgabala neesamība). Slēgtās kabatas, Zigzag rindas un Adaptive spirāles saglabā iepriekšējos savienojumus.

**Loka ieiešana tukšā vietā:** gredzenu darba gājienos ap detaļu, kad **Pass starts at** ir iestatīts uz **Inside** vai **Outside** (vai **Auto**, kad tas ir atrisināts), izvēle **Entry > Type = Arc** dod **Arc** ieiešanu, kas iegremdējas tukšā vietā ārpus sagataves gabarītkastes par instrumenta rādiusu plus **Approach distance**, ar padevi nolaižas līdz griešanas dziļumam un griešanas plaknē pa tangenciālu G17 loku pāriet uz pirmo gredzenu. **Arc radius** pēc noklusējuma ir instrumenta diametrs (`Auto`), un **Arc sweep** pēc noklusējuma ir 90 degrees (`Auto`, līdz 90 degrees); ja nominālais rādiuss neietilpst, CamCraft mēģina līdz četrām secīgām dalīšanām uz pusēm un pievieno piezīmi, ja izmanto mazāku rādiusu. Nominālais rādiuss un šie četri mazākie rādiusi dod ne vairāk kā piecus mēģinājumus. Ja ar **Outside** un **Arc** neietilpst neviena ieiešana no tukšas vietas, ģenerēšana tiek atteikta ar konkrētu ziņojumu (`entry refused: no air room for an Outside entry...`), nevis pāriet uz spirāli vai slīpo ieiešanu; atkārtotā ieiešanā pēc pacelšanas uz materiāla vispirms tiek mēģināta pievade no tukšas vietas, pēc tam iegremdēšana uz pamatnes, kas šajā dziļumā jau ir nogriezta, un, ja neietilpst neviena no tām, tiek atteikts ar konkrētu ziņojumu. Tukšā vieta tiek noteikta pēc visa sagataves silueta, skatoties gar instrumentu, tāpēc arī modeļa sagataves plāns atloks tiek ņemts vērā: 2D Offset un 2D Adaptive, kas pāriet uz saviem gredzeniem, nekad nenolaižas tam cauri. Ja neviena pievade no tukšas vietas nesasniedz detaļu aiz atloka, līmenis tiek noraidīts ar konkrētu ziņojumu ("no air room for an Outside entry"). Vienpusējs atloks, kas ir platāks par ķermeni, iestatījumam **Outside** tiek noraidīts, un arī 2D Offset ar **Auto** šāda atloka tuvumā atsaka, nepārejot uz Inside. Ja ar **Inside** un **Arc** neietilpst neviena ieiešana no tukšas vietas, CamCraft izmanto nosauktu aizstājēju Helix vai Ramp (ieteikuma brīdinājums `entry_stand_in`) vai, ja neietilpst neviens no tiem, atsaka ar konkrētu ziņojumu.

**Brīdinājums par aizstājošo iegremdēšanu:** operācijā 2D Pocket un citās plakano līmeņu secībās, kur izvēlētā ieiešana (spirāle, slīpā ieiešana vai loks) kādā līmenī neietilpst, to aizstāj aksiāla iegremdēšana ar iegremdēšanas padevi. Tādā gadījumā operācijai ir viens ieteikuma brīdinājums (`stand_in_dive` caur MCP), kas saskaita līmeņus un nosauc pirmo kustību; instrumenta trajektorijas piezīmēs ir nosaukts, kur notiek katra iegremdēšana. Agrāk to norādīja tikai piezīmes. Postprocesors netiek bloķēts, jo griezums joprojām ir pārbaudīts. Izmantojiet mazāku spirāles rādiusu, slīpās ieiešanas leņķi vai loka rādiusu vai platāku apgabalu, lai izvēlētā ieiešana ietilptu, bet, ja saglabājat aizstājēju, izmantojiet instrumentu, kas spēj griezt iegremdējoties.

**Automātiska pārslēgšanās uz Arc operācijā 2D Offset:** ja **Pass starts at** maināt no **Auto** uz **Inside** vai **Outside**, kamēr **Entry > Type** joprojām ir noklusējuma **Helix**, tad, izvēloties **Apply** vai **Generate**, **Entry** automātiski pārslēdzas uz **Arc** (viens Undo solis atjauno gan **Auto**, gan **Helix**). Tāda pati pārslēgšanās notiek MCP `add_operation` un `edit_operation`, ja `"entry"` nav norādīts. CamCraft saglabā jūsu izvēlēto ieiešanu, ja `"entry"` ir tieši iestatīts tajā pašā MCP izsaukumā, ja tiek lietota griešanas recepte, ja jau bija izvēlēts **Plunge** vai **Ramp**, ja pārslēdzaties atpakaļ uz **Auto** vai ja pēc pārejas uz **Inside** vai **Outside** vēlreiz izvēlaties **Helix**.

**Tieši izvēlēta Helix, Ramp vai Plunge ieiešana:** visi četri ieiešanas veidi (**Plunge**, **Ramp**, **Helix** un **Arc**) paliek izvēlami laukā **Lead in / Lead out > Entry > Type**. Ja **Pass starts at** ir **Inside** vai **Outside** un jūs paturat **Helix**, **Ramp** vai **Plunge**, CamCraft izpilda izvēlēto ieiešanu tā, kā tā izvēlēta (automātiskas pārejas uz strupceļa slīpo ieiešanu nav), parāda ieteikumu izmantot Arc tieši zem **Type** operācijas **2D Offset** lapā **Lead in / Lead out** un ģenerēšanas laikā izdod vienu nebloķējošu ieteikuma brīdinājumu (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Kad griezums ir pārbaudīts, šis ieteikuma brīdinājums nebloķē postprocesoru.

**Do not touch** (cilne Geometry, **Boundaries**): atlasiet skaldnes vai šķautņu ķēdes, kas jāaizsargā no katra griezuma, iegremdēšanas, slīpās ieiešanas, spirāles, pārejas bez instrumenta pacelšanas un ātrās savienojošās kustības visam instrumenta kopsalikumam (griezējdaļai, kātam un turētājam). **Clearance** nosaka papildu 3D atstatumu papildus **Stock to leave**. Kamēr operācija ir atlasīta, aizsargātās skaldnes un šķautnes skatlogā paliek izceltas.

**Nesaderīga faila izmaiņa:** aizsargātām operācijām nepieciešama projekta formāta versija 73. Vecāka programmas versija, kas atbalsta tikai versiju 72 vai agrāku, atsakās pieņemt jaunāko failu. Tā nevar to atvērt, ignorējot aizsardzību. Vecāki projekti tiek ielādēti bez aizsargātām atlasēm. Ja jums jāatgriežas pie vecākas programmas versijas, saglabājiet vecāku kopiju.

**Biežākie atteikumi:** tādi paši kā Pocket; tāda elementa atlasīšana, kas jau ir operācijas apstrādes atlasē vai Include robežā; vai arī ap aizsargāto elementu neatstāta droša vieta griešanai.

## Slot (rieva)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Skats no augšas uz taisniem darba gājieniem starp rievas galapunktiem.](../../../operation-paths.svg#Slot)

**Paredzēts:** taisnai noteikta platuma rievai starp diviem punktiem. Rievu ievada ar roku vai aizpilda no piemērotas atlasītas rievas ģeometrijas; **Detect pockets / slots** var izveidot rievu pa atpazītas rievas viduslīniju.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Ģeometrija | Rievas platums | 4 |
| Ģeometrija | Pagarināt aiz A / Pagarināt aiz B | 0 / 0 |
| Ģeometrija | Pamatnes rādiuss | 0 (plakana pamatne) |
| Gājieni | Sānu pielikšana / galapstrādei atstātais materiāls | 3 / 0 |
| Gājieni | Pass starts at | Auto (nemaināms) |
| Augstumi | Pielikšanas dziļums | 5 |
| Lead in / Lead out | Ieiešana materiālā | Iegremdēšana, spirāles rādiuss 1 |

Operācija Rieva katrā dziļumā veic vienu nepārtrauktu darba gājienu. Ja griešanas platums ir vienāds ar instrumenta diametru, tā seko viduslīnijai. Platāks griezums savieno rindas un beigās veic apli gar sienām.

**Izliekta viduslīnija no DXF profila.** Atlasiet vienu vaļēju līniju un tangenciālu loku ķēdi. Rievas gali tiek ņemti no ķēdes galiem, un ievadītais platums paliek spēkā. Slot un Trochoidal slot seko ķēdei, un apstrādes apgabals ir kanāls, ko platums aptver, virzoties gar ķēdi. Tālāk minētais tiek noraidīts ar konkrētu ziņojumu: ass stūris ķēdē ("the picked centerline has a sharp corner"), loks, kura rādiuss ir mazāks par pusi no rievas platuma ("the picked centerline bends at a radius of ..."), un rieva, kas ir šaurāka par instrumentu. Izliektai viduslīnijai pagaidām nav pieejami galu pagarinājumi, apaļa pamatne, sākuma vai izejas punktu atlase, ieiešana iepriekš izurbtā caurumā un loka pagriezieni rindu galos. Liekumā Trochoidal slot var noraidīt cilpas, kas aizpilda visu kanālu ("the centre line turns too tightly for loops this wide"): iestatiet cilpas platumu, kas ir nedaudz mazāks par kanāla platumu.

Cilnē **Passes** ieslēdziet **Arc turns at row ends**, lai noapaļotu stūrus vietās, kur savienojas rievas rindas. **Arc radius = tool radius** ir automātiskais iestatījums. Noņemiet tā atzīmi, lai ievadītu **Arc radius**. Vienas rindas rievai nav neviena pagrieziena, ko noapaļot. Platākām rievām izlasiet trajektorijas piezīmes par materiālu, kas paliek noapaļošanas dēļ.

Gala virsmas, 2D kontūru frēzēšanas un rievas operācijās loka pagriezieni pēc noklusējuma ir izslēgti. Tieši norādītam rādiusam jābūt vismaz 0.01 mm un ne lielākam par instrumenta rādiusu.

Lauki A un B atrodas atsevišķā sadaļā **Manual** cilnē Geometry; rievas platuma un pagarinājumu rindas ir ārpus tās. Kamēr operācijai ir atvērta cilne Geometry, nekas nav atlasīts un Properties ir redzams, skatlogs atzīmē A un B ar krustiņiem un novelk līniju starp tiem. Atzīmes seko katrai izmaiņai, pirms izvēlaties Apply. Tās ir tikai attēlojumam; apstiprinātā izmaiņa ir atsaucamā parametra maiņa.

**Platuma un uzlaides pārbaude rediģēšanas laikā:** mainot **Slot width**, **Stock to leave** vai **Floor radius**, izmaiņas apstiprināšanas brīdī (lietotnē, nospiežot **Apply**, un caur MCP `edit_operation`) tiek pārbaudīts, vai instruments ietilpst, un, ja tas neietilpst, dokuments paliek nemainīts. Pieejamā vieta ir `width - 2 * stock_to_leave`; pilna platuma griezums pa viduslīniju, kur instrumenta diametrs ir vienāds ar šo vietu, ir atļauts, bet jebkurš platāks instruments tiek noraidīts ar konkrētu ziņojumu (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less` vai `no tool fits - make the stock to leave smaller`, ja `width - 2 * stock_to_leave <= 0`). Nesaistītu lauku, piemēram, padevju vai augstumu, rediģēšana esošai šaurai rievai joprojām izdodas, tāpēc vecākas operācijas paliek rediģējamas.

**Biežākie atteikumi:** "slot is narrower than the tool" (rieva ir šaurāka par instrumentu); "slot width must be positive" (rievas platumam jābūt pozitīvam); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (instruments ir pārāk plats rievai: izvēlieties mazāku instrumentu).

**Floor radius** izveido rievu ar apaļu apakšu (rādiusa rievu), ko frēzē ar lodveida gala frēzi. Nulle nozīmē plakanu apakšu. Bottom Z ir apaļās apakšas zemākais punkts: lodes gals to sasniedz uz viduslīnijas, un lodes centrs atrodas vienu lodes rādiusu virs tā. Ja apakšas rādiuss ir vienāds ar lodes rādiusu, katrā dziļumā ir viens gājiens pa viduslīniju. Lielāks apakšas rādiuss dod gājienu rindas, starp kurām attālums nav lielāks par **Stepover**. Viena rinda vienmēr ir uz viduslīnijas, un rindas abās pusēs ir tās spoguļattēls. Katru rindu frēzē līdz dziļumam, kurā lode pieskaras apakšai, un starp rindām instruments paceļas drošības augstumā. Mazāka sānu pielikšana atstāj uz apakšas zemākas grēdiņas. **Stock to leave** paliek uz sienām un uz apaļās apakšas, un to mēra pa apakšas normāli.

Abos galos katra rinda iet pilnā dziļumā līdz noapaļotajai gala sienai. Tāpēc apaļais šķērsgriezums turpinās līdz gala sienai: apakšas gals nav rotācijas (sfēriska) forma. Ja detaļai vajadzīgs sfērisks gals, izmantojiet 3D operāciju.

Tiek noraidīti ar ziņojumu, kurā problēma ir nosaukta: lodveida gala frēze uz plakanas apakšas (apakšas stūri paliek neizfrēzēti), plakana gala frēze vai gala frēze ar noapaļotiem stūriem (bull-nose) uz apaļas apakšas, apakšas rādiuss, kas mazāks par lodes rādiusu, apakšas rādiuss, kas mazāks par pusi no rievas platuma, un rieva, kas ir pārāk sekla savai apaļajai apakšai.

Ja ir ieslēgts **Entry positions (pre-drilled)**, rievas operācija (Slot) veic iegremdēšanu caurumā, kura atvērtību pierāda tajā pašā uzstādījumā pirms tās esoša urbšanas operācija (Drill); pretējā gadījumā paliek spēkā jūsu pieprasītā Entry metode, un piezīme paskaidro iemeslu. Skatiet [Ieiešana iepriekš izurbtā caurumā](#pre-drilled-entry).

**Extend past A** un **Extend past B** turpina gājienu aiz katra gala pa rievas garumu. Vērtībām jābūt galīgām un nenegatīvām. Uz pagarinājumiem joprojām attiecas detaļas pārbaudes. Pagarinājums saglabājamā materiālā bloķē postprocesēšanu.

## Trochoidal slot (trohoidāla rieva)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Skats no augšas: cilpas, kas pārklājas un virzās pa rievu.](../../../operation-paths.svg#TrochoidalSlot)

**Paredzēts:** rievai, kas ir platāka par instrumentu un ko iztīra ar maziem cilpveida gājieniem, kuri uztur mazu instrumenta saskari ar materiālu. Izvēlieties to operācijas Rieva (Slot) vietā cietā materiālā vai tad, ja rievas griezums pilnā platumā pārslogotu instrumentu.

**Ģeometrija:** ievada tāpat kā operācijā Rieva (Slot).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | A / B | (-20, 0) / (20, 0) |
| Ģeometrija | Rievas platums | 16 |
| Ģeometrija | Cilpas platums | Visa brīvā vieta (platums mīnus instruments) |
| Augstumi | Pielikšanas dziļums | 5 |
| Gājieni | Solis uz priekšu | 1 |
| Gājieni | Maksimālā saskare | 90 deg |
| Gājieni | Atgriešanās | Microlift, augstums 0.3 (vai Retract) |
| Gājieni | Nogludināšanas rādiuss | 1 |
| Gājieni | Pass starts at | Auto (nemaināms) |
| Padeves | Atgriešanās padeve | 2 x griešanas padeve |

Katrā dziļumā instruments izveido ieejas urbumu un frēzē cilpas, kas pārklājas, pa rievu. Microlift atgriešanās atkārto tikko izfrēzēto loku nedaudz augstākā Z. Griešana virzās šādā secībā, lai katra cilpa sāktos no materiāla, ko iztīrījis iepriekšējais griezums.

**Garākais solis uz priekšu.** Starp divām cilpām uz sienas paliek maza grēdiņa, un sprauga no ieejas urbuma līdz pirmajai cilpai ir vēl platāka: platā kanālā tā ir platāka par vienu instrumenta rādiusu. Operācija noraida soli uz priekšu, kura grēdiņas ir augstākas par 6.7 % no instrumenta diametra (0.67 mm 10 mm instrumentam), un nosauc garāko derīgo soli. Viena instrumenta rādiusa solis der šaurā kanālā; platā kanālā vajadzīgs īsāks solis, un ļoti platā kanālā neder neviens solis uz priekšu – atteikuma ziņojumā tiek nosaukts lielāks instruments vai operācija Pocket vai Adaptive. Noklusējuma saskares ierobežojums 90 grādi garāku soli saīsina. Piezīme nosauc grēdiņu, ja ir vērts veikt galapstrādes kontūru frēzēšanu.

**Biežākie atteikumi:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanāls ir pārāk šaurs, lai instruments tajā veidotu cilpas; frēzējiet to kā parastu rievu); "a loop width of ... leaves the channel" (cilpa ar šādu platumu iziet ārpus kanāla); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (solis uz priekšu atstāj joslas, ko instruments nevar sasniegt); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (ar šādu microlift atgriešanās padeve notiktu virs drošības plaknes; augstākam lēcienam izmantojiet Retract).

<a id="slot-undercut"></a>

## Rievas apakšgriezums (Slot Undercut)

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Šķērsgriezuma skats: frēze nolaižas ārpus sienas, ar padevi virzās sāniski zem pārkares un atpakaļ ārā.](../../../operation-paths.svg#SlotUndercut)

**Paredzēts:** tai rievas daļai, kas apakšā ir platāka nekā pie atveres: T veida rievai, ierievja rievai, bezdelīgastes rievai, apaļai apakšgriezuma rievai. Frēzes galva ir platāka par tās kakliņu, tāpēc frēze nevar ieiet rievā no augšas. Tā nolaižas ārpus sienas, dziļumā ar padevi sāniski ieiet rievā, veic tur visus gājienus, pa to pašu ceļu ar padevi iziet ārā un tikai tad paceļas.

**Instruments:** T veida rievu frēze, ierievju rievu frēze, bezdelīgastes frēze vai lodveida frēze ar kakliņu (lollipop). Instrumentu bibliotēkā diametrs ir galvas diametrs, griezējdaļas garums ir galvas augstums, bet kāta diametrs un garums ir kakliņa diametrs un garums. Bezdelīgastes frēzes gala leņķis ir leņķis starp tās apakšējo gala virsmu un sānu virsmu (60 – 60 grādu bezdelīgastei). Lodveida (lollipop) frēzes griezējdaļas garums beidzas tur, kur kakliņš atiet no lodes.

**Ģeometrija:** ievada ar skaitļiem. A un B ir rievas viduslīnijas gali. Bulge 0 ir taisna rieva; jebkura cita vērtība padara viduslīniju par loku no A līdz B (ceturtdaļas no loka leņķa tangenss, pozitīvs pretēji pulksteņrādītāja virzienam).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | A / B | (-20, 0) / (20, 0) |
| Ģeometrija | Izliekums | 0 (taisna) |
| Ģeometrija | Apakšgriezuma platums | 20 |
| Ģeometrija | Ieejas pieejas attālums | 15 |
| Ģeometrija | Kakliņa rievas platums | 0 (virs kakliņa nekā nav) |
| Augstumi | Bottom Z | apakšgriezuma apakša (frēzes gals) |
| Gājieni | Sānu pielikšana (stepover) | 3 |

Apakšgriezuma platumu mēra frēzes platākajā vietā: T veida rievu vai ierievju rievu frēzes ārmalā, bezdelīgastes frēzes gala stūrī, lodveida (lollipop) frēzes ekvatorā. Pirmais gājiens iet pa viduslīniju. Katrs nākamais gājienu pāris paplašina apakšgriezumu par sānu pielikšanu.

**Platākā sānu pielikšana.** Slot Undercut noraida sānu pielikšanu, kas atstāj joslu starp diviem darba gājieniem. T veida rievu vai ierievju rievu frēze nofrēzē plakano daļu savā apakšā: galviņas diametru mīnus divus stūra rādiusus, tāpēc 10 mm frēzei ar 1 mm stūra rādiusu sānu pielikšana ir ne vairāk kā 8 mm. Bezdelīgastes frēze nofrēzē savas galviņas šauro galu: 20 mm, 60 grādu bezdelīgastes frēzei ar 5 mm augstu galviņu sānu pielikšana ir ne vairāk kā 14.226 mm. Lollipop frēzei tā ir ne vairāk kā lodes diametrs; lode atstāj apakšā grēdas, un piezīme tās nosauc, ja tās ir augstas. Rieva, kas ir pārāk šaura joslai, pieņem jebkuru sānu pielikšanu.

Ieejas pieejas attālums ir attālums no A, atpakaļ pa rievas līniju, līdz punktam, kurā frēze nolaižas un paceļas. Novietojiet šo punktu ārpus sagataves vai kabatā, ko izfrēzējusi iepriekšēja operācija.

Vispirms ar operāciju Rieva (Slot) izfrēzējiet rievu kakliņam un ievadiet tās platumu kā kakliņa rievas platumu. Bezdelīgastes rievai vai ierievja rievai, kas augšā ir atvērta, kakliņa rieva nav vajadzīga.

**Pārbaudes, kas aptur postprocesoru:** Z kustība, kamēr frēzes galvā vai virs tās ir materiāls ("moves the undercut cutter in Z with material in or over its head"); kakliņš vai turētājs materiālā virs galvas ("shank/ holder ... collides with the uncut stock"), kas notiek, ja kakliņa rievas nav vai tā ir pārāk šaura; galva vai kakliņš detaļas iekšienē.

**Biežākie atteikumi:** "entry slot ... mm is too narrow for the ... mm cutter neck" (ieejas rieva ir pārāk šaura frēzes kakliņam); "undercut width ... mm is narrower than the ... mm cutter head" (apakšgriezuma platums ir mazāks par frēzes galvu); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (sānu pielikšana atstāj joslas, ko instruments nevar sasniegt); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (Slot Undercut griež ar T veida rievu, ierievju rievu, bezdelīgastes vai lollipop frēzi).

**Simulācija:** sagataves skats noņem materiālu atbilstoši patiesajai galvas un kakliņa formai, tāpēc apakšgriezums ir redzams zem tā pārkares. Programmas pārbaude, kas tiek veikta pirms postprocesora palaišanas, nolasa sagatavi no augšas un atstāj apakšgriezuma sagatavi tādu, kāda tā bija; apakšgriezumu tās vietā izvērtē iepriekš minētās pārbaudes.

## Trace

<!-- catalog:examples:start -->
**Piemēri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Skats no augšas: viduslīnijas trajektorija, kas seko izvēlētai ķēdei.](../../../operation-paths.svg#Trace)

**Paredzēts:** instrumenta centra vadīšanai precīzi pa izvēlētajām šķautnēm noteiktā dziļumā: rievām, ievilktām līnijām, griešanai pa ķēdi. Instrumenta nobīde netiek piemērota, tāpēc var izmantot jebkuru frēzi vai konusveida instrumentu.

**Izvēle:** šķautņu ķēdes, atvērtas vai slēgtas. **Iestatījumi:** Top Z, Bottom Z un Stepdown 5 cilnē Heights, padeves cilnē Feeds. Cilnes Passes tai nav. **Biežs atteikums:** "empty trace region", ja nav izvēlēts nekas izmantojams.

Lai iezīmētu sagatavi bez 3D detaļas, novietojiet uz sagataves skici un izvēlieties profilu, atsevišķas ķēdes vai slāni. Trace un gravēšana (Engrave) seko atvērtām un slēgtām ķēdēm un saglabā apļa lokus. Starp atsevišķiem vilcieniem instruments paceļas. Verifikācija pārbauda iezīmējumu attiecībā pret sagatavi un var bloķēt postprocesēšanu, ja griezums nav drošs.

**Do not touch** sadaļā **Geometry > Boundary > Boundaries** aizsargā modeļa skaldnes vai šķautņu ķēdes. Izvēlieties **Pick protected**, pabeidziet izvēli un nospiediet **Apply**. Trace sadala griešanas posmus ap aizsargātajiem elementiem un pārbauda ieiešanu, pacelšanos un ātrās savienojošās kustības attiecībā pret visu instrumenta kopsalikumu. **Clearance** pievieno papildu atstarpi; pilnībā bloķēts griezums tiek noraidīts ar ziņojumu, kurā tas ir nosaukts. Atteikuma ziņojumā ir nosaukts katrs aizsargātais elements, ar kuru instruments saskaras, ne tikai pirmais, tāpēc visus varat novērst vienā reizē. Neievietojiet vienu un to pašu elementu gan apstrādes, gan aizsargāto elementu atlasē.

Operācijai Trace var norādīt **Start point** un **Exit point**, ko ievada modeļa X un Y koordinātās (tās pašas rindas kā 2D kontūru frēzēšanā) vai iestata ar MCP `edit_operation`. Vispirms tiek apvilkta sākumpunktam tuvākā cilpa, sākot no vietas, kur punkts to skar; izejas punktam tuvākā cilpa tiek apvilkta pēdējā un beidzas vietā, kur to skar izejas punkts. Norādītais punkts maina tikai slēgto cilpu sākumpunktus un cilpu secību, tāpēc griezums ir tāds pats kā bez norādītiem punktiem. Norādīto punktu noraida, to nosaucot ziņojumā, ja tas ir ārpus sasniedzamības (tālāk par 1.5 instrumenta diametriem no cilpas), ja tas ir vienādā attālumā no divām vietām, ja vienā slēgtā cilpā nevar būt gan sākums, gan izeja, kā arī sasvērtā Trace operācijā vai tādā, kas atlasīta no skices.

## Engrave (gravēšana)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Skats no augšas: gravēšanas trajektorija, kas seko marķējuma viduslīnijai.](../../../operation-paths.svg#Engrave)

**Paredzēts:** tādai pašai kustībai pa viduslīniju kā Trace, tikai nosauktai teksta un marķējumu gravēšanai ar V veida frēzi. Izvēlieties gravēšanas operāciju Engrave, ja uzdevums ir marķēšana, un Trace, ja tā ir funkcionāla rieva; trajektorija ir tā pati.

**Atlase un iestatījumi:** kā operācijai Trace.

**Do not touch** sadaļā **Geometry > Boundary > Boundaries** attiecas arī uz gravēšanas operāciju Engrave. Atlasiet aizsargājamās modeļa skaldnes vai šķautņu ķēdes un iestatiet **Clearance** tāpat kā operācijai Trace. Trajektorija atstāj ap tām pārtraukumus un notur asmeņus, kātu un turētāju drošā attālumā, arī ieiešanas materiālā, pacelšanās un ātro savienojošo kustību laikā. Griezumu, kuram nav drošas vietas, noraida. Izvēlieties **Apply**, lai apstiprinātu atlasīto.

Gravēšanas operācijai Engrave ir tāds pats **Start point** un **Exit point** kā operācijai Trace, ar to pašu sasniedzamību 1.5 instrumenta diametri un tiem pašiem atteikumiem: vispirms tiek griezta sākumpunktam tuvākā cilpa, sākot no vietas, kur punkts to skar, un izejas punktam tuvākā cilpa tiek griezta pēdējā. Norādīto punktu kopā ar **Do not touch** elementiem, skices līniju gravēšanā vai sasvērtā (3+2 apstrāde) gravēšanā noraida, nosaucot to ziņojumā, nevis klusējot atmet. Bez norādītiem punktiem trajektorija nemainās.

<a id="typed-text"></a>

### Ierakstīts teksts

Lai gravētu detaļas numuru vai uzrakstu, ierakstiet to lapā Engrave. Sarakstā **Source** izvēlieties **New text…**. Zem rindas Source atveras veidlapa: teksts, lielo burtu augstums, atstarpe starp burtiem, sagataves X un Y un leņķis. **Pick on stock** aizpilda X un Y no punkta uz sagataves augšas. **Engrave this text** novieto tekstu kā profilu uz sagataves augšas un padara to par šīs operācijas Source, un to visu var atsaukt vienā solī.

Veidlapa noraida tos pašus ievades datus, ko lapa Stock, un nosauc katru no tiem: tukšu tekstu, rakstzīmi bez glifa (arī mazos burtus), augstumu vai atstarpi ārpus ierobežojumiem, vai sagataves neesamību. Noraidīts teksts paliek veidlapā, lai jūs to varētu izlabot.

Ja Source ir ierakstīts teksts, **Update text** maina šo profilu vienā atsaucamā solī. Jauna vieta nozīmē profila pārvietošanu; jauns teksts, augstums vai atstarpe izveido profilu no jauna ar to pašu nosaukumu. Profils ir parasts sagataves profils: tas ir uzskaitīts sadaļā **Stock → Profiles**, un to var izmantot arī cita operācija. Atjaunināšana to maina visās operācijās, kas to izmanto, un tās jāģenerē no jauna. **Close text** aizver veidlapu; **Edit text** to atver vēlreiz. Veidlapa zina šajā sesijā izveidota teksta vērtības; pēc projekta atkārtotas atvēršanas izvēlieties **New text…**, lai izveidotu jaunu tekstu.

## V-Carve

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Skats no augšas: V veida frēzes gals seko atlasītas kontūras viduslīnijai.](../../../operation-paths.svg#VCarve)

**Paredzēts:** burtu, logotipu un citu slēgtu figūru izgriešanai ar V veida frēzes konusu. Frēzes gals seko katras atlasītās kontūras viduslīnijai un iegrimst tik dziļi, cik figūra tajā vietā ir plata, tāpēc konuss vienlaikus pieskaras abām sienām. Izvēlieties to gravēšanas operācijas Engrave vietā, ja figūrai ir platums, nevis tikai viena līnija.

Viduslīnija ir **mediālā ass**: to riņķu centri, kuri ietilpst kontūrā un pieskaras tās sienām. To lokālais rādiuss un V veida frēzes ietvertais leņķis nosaka gala dziļumu zem Top Z. Piemēram, 90 grādu V veida frēzei taisnā 2 mm platā līnijā vajag aptuveni 1 mm dziļumu (trajektorija saglabā nelielu uzlaidi uz sienas); šaurākā līnijā trajektorija paceļas virsmas virzienā. **Bottom Z** cilnē **Heights** ierobežo šo dziļumu. Ja Bottom Z ir tikai 0.5 mm zem Top Z, šajā līnijā paliek neiztīrīta plakanā apakša, ja vien cilnē **Passes** nav ieslēgts **Flat clearing**. Atlasiet slēgtas kontūras un V veida frēzi; tālāk minētie atteikumi par instrumentu un trūkstošu augstumu nosauc, kas jāizlabo.

**Instruments:** fāzīšu frēze (V veida frēze). Tās gala leņķis nosaka konusu, un tās skaidrievai jānosedz dziļākais griezums.

**Atlase:** slēgtas kontūras. V veida frēze griež to iekšpusē.

Ja avots ir viss modelis, V veida frēze griež kontūras iekšpusē, kāda modelim ir augstumā Top Z. Šim nolūkam izmantojiet modeli, kurā ir tikai burti, un katram burta caurumam (kā burtā O) jābūt atvērtam līdz modeļa apakšai. Detaļa, kurā burti ir iegravēti vai kurai blakus kontūrai ir zemāka plakana skaldne, tiek noraidīta: gravēšana iegrieztu tās gatavajā augšējā skaldnē. Tā vietā izvēlieties gravējuma šķautnes.

Ja avots ir sagatave, V veida frēze griež sagataves kontūras iekšpusē. Sagatave, kurā ir šāda detaļa, arī tiek noraidīta, ja gravēšana ir tik dziļa, ka sasniedz detaļu. Tas pats attiecas uz detaļu ar slīpu vai apaļu skaldni virs Bottom. Ziņojumā detaļa ir nosaukta. Lai gravētu tikai sagatavi virs detaļas, iestatiet Bottom virs detaļas.

Atlase uz sagataves, piemēram, tās augšējās skaldnes, ievēro to pašu noteikumu, ja atlasītais laukums pārklāj šādas detaļas augšējo skaldni, arī tad, ja tā ir atlasīta detaļa blakus sagatavei. Tiek gravētas gravējuma šķautnes un fons ap izceltiem burtiem. Iestatiet Bottom uz gravējuma apakšu vai uz fonu: dziļāks Bottom tiek noraidīts. V veida frēzei jāseko arī gravējuma sānu sienām. Ja sānu siena ir lēzenāka par V veida frēzes sānu virsmu vai ja atlasītajā padziļinājumā ir stāva skaldne, V-Carve tiek noraidīta, un ziņojumā ir norādīts griezuma dziļums. V veida frēze ar platāku leņķi var sekot lēzenākai sānu sienai. Ja divas sānu sienas satiekas detaļas stūrī, kas vērsts gravējumā, tām jābūt stāvākām par frēzes sānu virsmu. Iestatiet Top uz detaļas augstumu blakus atlasītajai kontūrai: ja detaļa tur ir augstāka par Top, V veida frēzes sānu virsma tajā iegriež, un V-Carve tiek noraidīta.

Modeļa vai sagatavē esošas detaļas režģim jāparāda, kura tā puse ir ārpuse. Ķermenis ar skaldnēm, kuru apiešanas virziens ir dažāds, vai ar nenoslēgtu čaulu tiek noraidīts, jo tajā esošu gravējumu var nepamanīt. Sprauga režģī, kas ir platāka par 0.005 mm, veido nenoslēgtu čaulu. Noraida arī modeli ar noslēgtu dobumu virs Bottom. Salabojiet režģi vai eksportējiet modeli vēlreiz, vai izvēlieties gravējuma šķautnes. Tas pats attiecas uz atlasi uz sagataves, kas pārklāj šādas detaļas augšējo skaldni.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Top Z | modeļa augša (sākuma dziļums) |
| Augstumi | Bottom Z | 2 zem Top Z (gala maksimālais dziļums) |
| Augstumi | Pielikšanas dziļums | 5 |
| Gājieni | Flat clearing | izslēgts |
| Gājieni | Floor stepover | 0.25 (rāda tikai tad, ja ir ieslēgts Flat clearing) |

Vietās, kur figūra ir platāka par konusu maksimālajā dziļumā, gals apstājas pie Bottom Z. Tad Flat clearing nofrēzē šo apakšu plakanu ar apakšas sānu pielikšanu; ja tas ir izslēgts, platajās vietās paliek materiāls, ko konuss nesasniedz.

**Lielākā apakšas sānu pielikšana.** Flat clearing noraida tādu apakšas sānu pielikšanu, kas var atstāt ribu pilnā dziļumā. Robeža ir puse no platuma, ko konuss izgriež maksimālajā dziļumā: 90 grādu V veida frēzei 2 mm dziļumā tas ir ne vairāk kā 1.990 mm. Asais gals pie katras sānu pielikšanas atstāj nelielas grēdiņas; ja tās ir augstas, par tām informē piezīme.

**Biežākie atteikumi:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve griež ar V veida frēzes konusu, tai vajag fāzīšu frēzi); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (konusa griezējdaļa ir īsāka par šīs operācijas maksimālo dziļumu); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (apakšas sānu pielikšana atstāj joslas, ko instruments nevar sasniegt); "V-Carve needs Top of Part Z: set the height" (vajadzīgs detaļas augšas Z: iestatiet augstumu); "this model has a flat floor ... mm under Top beside that outline"; "this model closes a hole of that outline under Top"; "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" vai "that is wound inside-out" (arī noslēgts dobums virs Bottom of Part Z: iestatiet Bottom virs tā); "the picked recess has a steep finished face that the V-bit cannot follow"; "this part stands over Top of Part Z beside the picked area".

<a id="2d-chamfer"></a>

## 2D Chamfer (fāzēšana)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Šķērsgriezuma skats: fāzēšanas instrumenta konuss piekļaujas fāzītes skaldnei.](../../../operation-paths.svg#Chamfer2D)

**Paredzēts:** augšējās šķautnes nofāzēšanai ar fāzīšu frēzi vienā darba gājienā: instrumenta konuss piekļaujas fāzītes skaldnei. Izvēlieties to atskarpju noņemšanas operācijas vietā, ja 2D šķautnēm vajag norādīta platuma fāzīti.

**Atlase:** šķautnes vai skaldnes, kuru augšējai šķautnei veido fāzīti. Vajadzīgs instruments ar konusu (fāzēšanai), kura konuss atbilst leņķim.

Nesasvērtai 2D Chamfer operācijai uz slēgtām cilpām ar nulles instrumenta gala nobīdi var norādīt **Start point** un **Exit point** gan operācijas lapā, gan ar MCP. Katra cilpa joprojām tiek izgriezta pilnā apļā savā virzienā, ieejot un izejot atlasītajā savienojuma vietā. Ja abi norādītie punkti ir uz dažādām cilpām, sākuma cilpu griež pirmo un izejas cilpu pēdējo. Divas atsevišķas vietas vienā cilpā, atvērtus vai jauktus posmus, skices ievadi, sasvērtu instrumentu un gala nobīdi noraida, nosaucot ziņojumā.

Nesasvērtā uzstādījumā ar sagatavi operāciju bez detaļas modeļa var vadīt novietots DXF profils vai atlasītas slēgtas skices ķēdes. **Auto** nosaka, kā katrā profilā kontūras atrodas cita citā: ārējās cilpas ir izciļņa šķautnes, un caurumi ir urbuma šķautnes. **Inside** un **Outside** izmanto norādīto materiāla pusi. Katrai atlasītajai ķēdei jābūt slēgtai un režģī ar soli 0.000001 mm jāsaglabā netukšs apgabals. Atvērtas ķēdes vai tādas ķēdes dēļ, kuras apgabals režģī sarūk līdz tukšam, tiek noraidīta visa atlase, ziņojumā nosaucot šo ķēdi, nevis tā klusējot pazūd blakus citai ķēdei.

Skice nedod atļauju griezt saglabājamu detaļu. Ir spēkā esošās konusa, sasniedzamības, instrumenta gala nobīdes, drošā attāluma un postprocesora pārbaudes. Apļveida skices ķēdēm izmanto XY loku pietuvināšanu pielaides robežās, un postprocesors var izvadīt G2/G3; taisnās malas paliek lineāras. Pirms jebkuras trajektorijas ģenerēšanas katru atlasīto pāri pārbauda pie visām gala nobīdēm un materiāla pusēm. Sakrītošas ķēdes, pretrunīgas paraugotās robežas un ietvertas ķēdes ar kopīgu malu noraida, nosaucot abas. Citas puses izvēle neļauj apiet šo pārbaudi.

Pārbaude izmanto paraugotās, līdz režģim noapaļotās kontūras, nevis precīzas sākotnējo līkņu savstarpējās attiecības. Sakarīgu robežu, kas kādā vietā atrodas stingri ārpus cita apgabala, bet citur ir tā iekšpusē tālāk par pāra pieļaujamo novirzi, noraida pat tad, ja Būla attīrīšana zaudē tās šauro nogriezto laukumu. Ir spēkā arī esošās šķēluma dziļuma un iespiešanās uz iekšu pārbaudes. Nederīgu vai pārpildītu pārbaudīto režģa aritmētiku noraida, nosaucot ziņojumā.

Pāra pieļaujamā novirze ir summa, ko veido abu ķēžu faktiskās hordas kļūdas, izvietošanas aritmētikas rezerves un 0.000016 mm režģa ietekmei. Pieprasītā hordas kļūda ir no 0.0001 līdz 0.0005 mm, taču 1,024 (tūkstoš divdesmit četru) soļu ierobežojuma dēļ liela loka faktiskā kļūda var būt lielāka. Ja pielaide ir 0.01, vienādiem R4 riņķiem pieļaujamā novirze ir aptuveni 0.001012884 mm; vienādiem R200 riņķiem aptuveni 0.001898476 mm. Daži krustojumi, kas mazāki par pieļaujamo novirzi, joprojām tiek pieņemti; netiek atrastas visas pārklāšanās.

Saskaršanās un stingra atrašanās vienai kontūrai otrā netiek pieņemta visos gadījumos. Konkrēti:

- R4 riņķiem, kas pārklājas par 0.0001 mm, paraugotās kontūras var būt atsevišķas, un postprocesors tos var izvadīt.
- Forma, kas uzzīmēta citas formas iekšpusē un pieskaras tai vai atrodas no tās ar niecīgu spraugu, var tikt noraidīta, ja, diskretizējot jebkura atbalstīta veida līkni taisnos posmos, kontūras krustojas vēl pirms noapaļošanas uz režģi. Ja pielaide ir 0.01 mm, starp R4 punktā `(0,0)` un R2 punktā `(1.19994,1.59992)` ir uzzīmēta 0.0001 mm sprauga, tomēr to diskretizētās kontūras krustojas un tiek noraidītas. Netiek solīta nekāda lielākā sprauga un netiek garantēts, ka jebkura lielāka sprauga derēs; lielām līknēm pie 1,024 (tūkstoš divdesmit četru) soļu ierobežojuma diskretizācijas kļūdas var būt lielākas.
- Niecīgi reāli taisnu šķautņu pieskārieni var tikt noapaļoti līdz sakrītošām režģa robežām un tikt noraidīti.
- Forma ar taisnām malām **tāda, kā uzzīmēta**, var pieskarties citai no iekšpuses vai veidot pozitīvu spraugu, kas mazāka par režģi, un pēc noapaļošanas daļēji nonākt ārpusē. Ja tā pati savienotā kontūra citviet sniedzas iekšpusē tālāk par pieļaujamo atkāpi, tā tiek noraidīta. Maza uzzīmētā sprauga var pazust; netiek norādīta precīza lielākā zūdošā sprauga un netiek dota garantija katram pieskārienam vai ietvertai formai. Tas attiecas uz noapaļošanu uz režģi, atsevišķi no līkņu diskretizācijas. Šis noapaļošanas ierobežojums neizraisa jaunus atteikumus pieskārieniem tikai no ārpuses un diskretizētai formai, kas pēc noapaļošanas paliek iekšpusē.

Režģa kontrolpiemērus ar taisnu sienu, ar slīpu šķautni, kas paliek iekšpusē, ar atsevišķām un ar ietvertām formām var ģenerēt un izvadīt ar postprocesoru. Kontrolpiemērus ar loku un slīpu sienu arī var izvadīt ar postprocesoru gan ar noklusējuma, gan ar 0.00001 mm savienošanas pielaidi. Kontrolpiemērs, kurā riņķis pieskaras otram riņķim no iekšpuses ass virzienā, tiek ģenerēts, taču esošais konstatējums "cross in XY at shared depth" bloķē tā izvadi ar postprocesoru. Iekšējs slīps elements ārpus režģa un iekšējs riņķu pieskāriens virzienā, kurā nav diskretizācijas punkta, tiek noraidīti. Šie ir konkrēti kontrolpiemēri, nevis solījums par katru rasējumu, kas atbilst tam pašam vispārīgajam aprakstam. Pārskatiet atteikumu, kurā nosaukts iemesls, un ģenerētās kustības; ģenerēšana vien negarantē atļauju izvadīt ar postprocesoru.

Ja smailes nobīde nav nulle, nobīdīta konusa gaita, kas pārklājas ar blakus esošu izvēlētu gaitu, arī tiek noraidīta, nosaucot ķēdi; diskretizācijas pieļaujamā atkāpe neatvieglo esošo drošā attāluma pārbaudi. Arī esošajai nobīdes joslas pārbaudei ir režģa ierobežojums: par režģi smalkāka joslu pārklāšanās vai sprauga noapaļojot var pazust. Sienām pie X=0 un X=2 ar minimālo konusa rādiusu 1.0000002 mm ideāla 0.0000004 mm joslu pārklāšanās ir zem šī režģa. Jaunā izvēles pārbaude šo esošo ierobežojumu nemaina. Atstājiet **Boundary** iestatījumus ar noklusējuma vērtībām: nošķēluma konuss atrodas uz izvēlētās sienas, tāpēc tā gaitu nevar nobīdīt vai apgriezt. Šis esošais atteikums attiecas gan uz modeļa, gan skices avotiem; tā vietā izvēlieties citas ķēdes.

Izmantojot MCP, norādiet profilu kā `add_operation` avotu vai izmantojiet `list_features` un `set_operation_geometry`, lai izvēlētos tā ķēžu vai slāņu ID. Puse un virziens joprojām ir operācijas parametri. Pirms izvades ar postprocesoru ģenerējiet un pārbaudiet rezultātu. Saglabājot un atkārtoti atverot, izvēlētās ķēdes un trajektorija saglabājas. Jaunā nospieduma komponente, kas attiecas tikai uz skices Chamfer, padara agrāku PR būvējumu saglabātās trajektorijas par novecojušām, tāpēc vecu trajektoriju, kas pārklājas, nevar izvadīt ar postprocesoru tikai tāpēc, ka tās ievaddati nav mainījušies. Ģenerējiet to no jauna ar jaunajām izvēles pārbaudēm. Skices Chamfer arī vienreiz pieraksta katra izmantotā rasējuma precīzās primitīvu ģeometrijas nospiedumu. Aizstājot rasējumu ar citu ar tādu pašu nosaukumu, vecā trajektorija vairs nevar palikt aktuāla tikai tāpēc, ka tā ķēžu ID nav mainījušies. Arī jebkuras citas tā paša rasējuma daļas rediģēšana var padarīt operāciju novecojušu; ģenerējiet to no jauna. Izvēlei izmantotie ķēžu ID paliek nemainīgi. Modeļa Chamfer, Deburr (atskarpju noņemšana) un citu operāciju nospiedumi nav mainīti.

Lai nofāzētu tikai daļu no cietķermeņa modeļa šķautņu cilpas, izvēlieties vienu vai vairākas atvērtas ķēdes. Savienotas izvēles veido vienu gaitu. Atsevišķas ķēdes veido atsevišķas gaitas. Griezējinstruments katrā gaitā ieiet un iziet no tās puses, kur nav materiāla. Katrai gaitai nošķēluma dziļumā ir nepieciešama modeļa siena. Ja **Top of Part Z** atrodas virs izvēlētās šķautnes un nošķēluma dziļumā zem tā siena netiek atrasta, gaita tā vietā nolasa sienu tieši zem izvēlētās šķautnes, un konuss strādā no pašas šķautnes augstuma. Gaita, kurai sienas nav nevienā no šīm vietām, tiek noraidīta: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Atvērtām ķēdēm atstājiet laukumu veidojošos **Boundary** iestatījumus izslēgtus.

**Do not touch** cilnē Geometry aizsargā modeļa skaldnes vai šķautņu ķēdes no operācijas 2D Chamfer. Izvēlieties **Pick protected**, atlasiet elementus un nospiediet **Apply**. **Clearance** pievieno papildu atstarpi. Pārējie Boundary iestatījumi joprojām netiek piemēroti. Konusa gaita ir izvēlētā šķautne, tāpēc tā netiek pārvietota vai apgriezta ap elementu. Katrs griezums, iegremdēšana un savienojošā kustība tiek pārbaudīta pret visu instrumentu: konusu, asmeņiem virs tā, kātu un turētāju. Konuss tiek uzskatīts par konusu, nevis par tam apvilktu cilindru. Nesasvērtā uzstādījumā ātrās savienojošās kustības paceļas pāri aizsargātam elementam. Gaita, kas tomēr pienāk tuvāk par drošo attālumu, tiek noraidīta, nosaucot elementu (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), un nekas netiek izvadīts ar postprocesoru. Izvēlieties atvērtas ķēdes, lai nofāzētu tikai tās šķautnes, kas saglabā drošo attālumu. Pašas nofāzējamās šķautnes skaldni nevar aizsargāt: konuss tajā griež, un atteikumā tā ir nosaukta.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Nošķēluma platums | 0.8 |
| Ģeometrija | Nošķēluma leņķis | 45° |
| Ģeometrija | Puse | Auto |
| Ģeometrija | Pielaide | 0.01 |

Apakša netiek iestatīta: tā izriet no platuma un leņķa. Šai operācijai nav cilnes Passes.

**Biežākie atteikumi:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (operācija apstrādā skaldni ar konusu, tāpēc vajag nošķēlumu frēzi); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (nošķēlumam vajag atbilstoša leņķa konusu, bet instrumentam ir cits leņķis); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (konusa asmens garums ir mazāks par dziļumu, kurā atrodas šī skaldne).

Slēgtā gājienā no modeļa avota 2D Chamfer raksta lokus ar apļveida interpolāciju (G2/G3), ja aproksimācija iekļaujas pielaidē.

## Apļveida apstrāde (Circular)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Skats no augšas uz koncentriskiem gājieniem, kas iztīra apaļu kabatu.](../../../operation-paths.svg#Circular)

**Paredzēts:** apaļai kabatai ar dotu centru un rādiusu, ko griež gredzenos, ar plakanu vai kupolveida apakšu (**Vault - dome floor**). Izvēlieties to Pocket vietā, ja aplis ir izmērs, nevis modeļa skaldne.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Centrs X / Centrs Y | 0 / 0 |
| Ģeometrija | Rādiuss | 25 |
| Ģeometrija | Velve - kupolveida apakša | izslēgts |
| Gājieni | Sānu pielikšana / galapstrādei atstātais materiāls | 3 / 0 |
| Augstumi | Pielikšanas dziļums | 5 |
| Lead in / Lead out | Ieiešana materiālā | Iegremdēšana, spirāles rādiuss 1 |

Plakana Circular visus viena līmeņa gredzenus izgriež vienā nepārtrauktā gājienā dziļumā, ar vienu ieiešanu materiālā katrā līmenī – pirmajā gredzenā pēc **Pass starts at** secības. Savienojums no viena gredzena uz nākamo ir radiāla padeve griešanas plaknē, kuras brīvumu pierāda gredzenu likums, tāpēc instruments katrā gredzenā nepaceļas un neieiet no jauna. Ja savienojuma brīvumu nevar pierādīt, instruments tā vietā paceļas, un piezīme pie trajektorijas nosauc iemeslu. Gredzenu rādiusi un katra gredzena loki nemainās.

Plakanai Circular var norādīt sākumpunktu un izejas punktu (cilnē Geometry vai ar klikšķi skatlogā). Katrs punkts tiek nolasīts kā stars no apļa centra; nozīme ir tikai tā X un Y. Pirmais gredzens pēc **Pass starts at** secības sākas uz sākuma stara, un katrs nākamais gredzens sākas uz pretējā stara. Pēdējā līmenī pēdējais gredzens izgriež pilnu apgriezienu un tad griešanas virzienā turpina līdz izejas staram. Punkts centrā, ārpus apļa, velves Circular vai sasvērtai Circular tiek noraidīts, to nosaucot. Ja neviens punkts nav norādīts, trajektorija nemainās.

Ar **Perpendicular** atvirzīšanu katra līmeņa pēdējais gredzens pirms instrumenta pacelšanās atstāj sienu ar griešanas padevi, virzoties taisni uz apļa centru. Gredzenā, kas ir pārāk mazs atvirzīšanas kustībai, nav vietas atiet sāņus: tur instruments ar padevi iziet taisni uz augšu no sava griezuma, un trajektorijā tas ir norādīts. Ja atvirzīšana nav iestatīta, trajektorija nemainās.

Pacelta savienojošā kustība atgriežas lejā ar jūsu izvēlēto Ramp vai Helix. Ja tas nav iespējams, instruments tā vietā veic iegremdēšanu. Ja šī iegremdēšana nonāk vertikālā zonā, ko neviens iepriekšējs griezums nav iztīrījis, trajektorija brīdina ar `EntryStandIn` (saskaitot katru šādu iegremdēšanu), un piezīmē ir rakstīts "plunged into material at the plunge feed" (iegremdēšana materiālā ar iegremdēšanas padevi). Brīdinājums ir informatīvs: izvade ar postprocesoru netiek aizturēta. Instruments, kas negriež centrā, šādu iegremdēšanu nekad neveic; tā paceltās savienojošās kustības atgriežas lejā pa spirāli. Centrs, kas ir nobīdīts no mikronu režģa par mikrona daļu, savieno savus gredzenus plaknē tāpat kā jebkurš cits.

**Vault** apakša saglabā secību gredzenu pa gredzenam: katram gredzenam ir savas dziļuma pakāpes, un Circular paceļas vertikāli līdz **Clearance** plaknei, kas iestatīta cilnē **Heights**, tur pāriet un ieiet nākamajā gredzenā. Piemēram, ja Top Z ir 0 un Clearance Z ir 10 mm, pāreja starp velves gredzeniem notiek Z 10 augstumā arī tad, kad gredzeni griež zem Z 0. "clearance plane below the first cut level" (drošā plakne zem pirmā griešanas līmeņa) tiek noraidīta; pirms ģenerēšanas paceliet Clearance.

**Biežākie atteikumi:** "circle radius must be positive" (apļa rādiusam jābūt pozitīvam); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (sānu pielikšana nedrīkst pārsniegt griezējinstrumenta rādiusu, citādi pēdējais gredzens var atstāt neizgrieztu serdi).

## Vītne (Thread)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Skats uz instrumenta spirālveida gājienu ap iekšējo vītni.](../../../operation-paths.svg#Thread)

**Paredzēts:** iekšējās vītnes frēzēšanai ar spirālveida vītņfrēzi. Izvēlieties to vītņurbja cikla vietā lielām vītnēm, cietiem materiāliem vai mašīnai, kuras vārpsta nenodrošina stingro vītņošanu (rigid tap). Vītnes soli nosaka instruments.

**Izvēle:** urbumi, kas atrasti ar **Detect holes**. Instruments: vītņfrēze (vītņurbja tipa instruments, kurā norādīts vītnes solis).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Bottom Z | katra urbuma paša apakša (pārrakstīšana nav obligāta) |
| Gājieni | Radiālā pielikšana vienā gājienā | 0.1 |
| Padeves | Līdzfrēzēšana | ieslēgta (labā vītne) |

**Vītni zem cilindriskā padziļinājuma** griež no padziļinājuma apakšas uz leju, šaurākajā urbumā zem tā. Trīs gadījumos operācija tiek noraidīta, paziņojumā nosaucot iemeslu un urbuma X Y: urbums nesniedzas nepārtraukti līdz vītnes apakšai ("thread milling cuts only a bore it can see" (vītnes frēzēšana griež tikai tādu urbumu, ko tā redz)); vītne iesniedzas pakāpē, kur šaurā urbuma dziļums virs vītnes apakšas ir mazāks par vienu soli; un pakāpe atrodas vītnes ārējā diametra iekšpusē, kur tajā iegrieztos frēzes zobi.

**Caurejošam urbumam** vītni griež līdz tā izejai. Frēze iziet aiz izejas par **Break-through** (cilne Heights). Noklusējuma vērtība ir viens vītnes solis vai ceturtdaļa no vītnes kāpuma vītnei ar vairāk nekā 4 sākumiem, jo pievirzīšanas loks pirms vītnes sākuma paceļas par ceturtdaļu no kāpuma. Ja norādāt Break-through, kas ir īsāks par šo loka pacēlumu, operācijai ir piezīme, kurā pateikts, cik liela urbuma daļa pie izejas ir bez vītnes. Frēzei vajag tik daudz brīvas vietas zem detaļas.

**Biežākie noraidījumi:** "thread milling needs at least one hole" (vītnes frēzēšanai vajag vismaz vienu urbumu); "a thread mill needs a positive pitch to time its helix against" (vītņfrēzei vajag pozitīvu vītnes soli, pēc kura veidot spirāli); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (pielikšanai jābūt starp nulli un vītnes dziļumu, kas atbilst šim vītnes solim); "the thread at (...) reaches into the step ..." (vītne iesniedzas pakāpē); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (pakāpe virs vītnes atrodas vītnes ārējā diametra iekšpusē).

## Drill (urbšana)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Aksiāla urbšanas gājiena un instrumenta atvirzīšanas skats no sāniem.](../../../operation-paths.svg#Drill)

**Paredzēta:** urbšanai, centrēšanas urbšanai, vītņošanai ar vītņurbi un izvirpošanai ar standarta cikliem. **Detect holes** aizpilda urbumu sarakstu no modeļa; jauna urbšanas operācija sākumā ir tukša un atsakās ģenerēt, kamēr tajā nav urbumu.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | R plakne (šeit sākas padeve) (MCP: `top_z`) | modeļa augša + 2 mm |
| Augstumi | Bottom Z | katra urbuma paša apakša; lai iestatītu citu, izmantojiet **Override the hole floors** |
| Gājieni | Cikls | Auto: izlemj griezējinstruments (vītņurbis griež vītni, izvirpošanas grieznis izvirpo, urbis izvēlas pēc urbuma dziļuma materiālā attiecībā pret savu diametru); vai Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder) (peldošais turētājs), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) (ar skaidas laušanu) |
| Gājieni | Pakāpiena dziļums (peck) | Auto (pēc cikla) |
| Gājieni | Aiztures laiks apakšā | 0 s |

Griezējinstrumenti: urbis, vītņurbis vai izvirpošanas grieznis.

MCP (`add_operation`, `edit_operation` un `list_operation_types`) parametrs `top_z` ir urbšanas ciklu R plakne: augstums, kurā beidzas ātrā pārvietošana un sākas padeves kustība, nevis urbuma mute. Jaunai urbšanas operācijai `top_z` pēc noklusējuma ir 2 mm virs modeļa augšas, lai griezējinstruments pietuvotos, neskarot gala virsmu, un vītņurbim būtu ieskrējiens. Ja R plakni iestatāt urbuma augšā, CamCraft tik un tā ģenerē operāciju, apstrādā to ar postprocesoru un pievieno piezīmi (`R plane on hole top:`), kas brīdina, ka nav pietuvošanās atstarpes vai vītņurbja ieskrējiena.

Auto mēra katra urbuma dziļumu no tā mutes, nevis no R plaknes. Tukšā telpa starp R plakni un urbumu netiek ieskaitīta. Urbim līdz viena diametra dziļumam materiālā izmanto urbšanas ciklu (`G81`), līdz četriem diametriem – pakāpenisko urbšanu ar skaidas laušanu (`G73`), bet dziļāk – pakāpenisko urbšanu ar pilnu urbja izvilkšanu (`G83`). Izvēlieties **Deep peck (full retract)**, lai iegūtu `G83` jebkuram urbumam, piemēram, lipīgā materiālā, kurā skaidas sablīvējas.

Izvēlieties **Tap (rigid, chip break)** (MCP: `chip_break_tap`) vītņurbim, kam dziļā urbumā vai stīgrā materiālā jāpārlauž skaida. Vītņurbis iegriež vienu **Peck depth** soli, iziet atpakaļ pa vītni un turpina griezt. Tas ir droši tikai ar tādu vadības sistēmu, kas saglabā vārpstas un padeves sinhronizāciju, kamēr vītņurbis iet atpakaļ. Tāpēc šis cikls nekad netiek izvēlēts automātiski, un tam jāievada pakāpiena dziļums: vērtība Auto tiek noraidīta, paziņojumā to nosaucot. To izraksta tikai Fanuc postprocesors kā `Q` pie `G84` pēc `M29 S`, un tikai tad, ja ir ieslēgta tā opcija **Rigid tap M29 before G84**. Jebkurš cits postprocesors noraida operāciju, nosaucot to, un neizraksta failu. Vadības sistēma nosaka, cik tālu iet katra atvirzīšana (īsu attālumu vai līdz R plaknei; Fanuc parametrs 5200, bits 5). Instrumenta trajektorija un simulācija rāda katru atvirzīšanu līdz R plaknei, kas ir garākā no abām.

Urbšana noraida lēciena augstumu, apakšu, pakāpiena dziļumu vai aprēķināto apakšu, kas nav galīgs skaitlis, nosaucot to, pirms tiek plānoti urbšanas pakāpieni. Cross Drill operācija arī pārbauda pret sagataves rādiusu katru ātro pārvietojumu, kas pāriet padevē, un noraida ātro pārvietojumu, kas šķērso vārpstu vai novieto urbja šķautni sagataves rādiusa iekšpusē.

Šķērsām detaļas asij urbtie urbumi ir darbs piedziņas instrumentiem: tiem vajag virpu vai virpošanas-frēzēšanas mašīnu ar revolvergalvu. Frēzmašīnā, plazmas, ūdens strūklas, lāzera, stieples EDM vai iegremdēšanas EDM mašīnā **Generate** noraida Cross Drill operāciju, nosaucot to ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (šķērsurbumi ir darbs piedziņas instrumentiem, bet uzstādītajai mašīnai nav revolvergalvas)). **Detect holes** frēzmašīnā izlaiž radiālu urbumu un pasaka, kur tas ir un kas jādara: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (radiālais urbums izlaists: mašīna ir frēzmašīna bez revolvergalvas – urbiet to uzstādījumā, kurā urbums ir vērsts pret instrumentu).

Šķērsurbšanā var izmantot samazinātas precizitātes modeli, ja pēc tā režģa kļūdas vēl paliek pozitīva verifikācijas pielaide. CamCraft palielina nepieciešamo atstatumu, ieiešanas attālumu, sniedzamību un turētāja drošo attālumu, lai ņemtu vērā šo kļūdu. Tas arī padara stingrākas detaļas un radiālo ātro pārvietojumu pārbaudes. Ja kļūda izmanto visu pielaidi, importējiet modeli vēlreiz ar lielāku soļu limitu.

Ciklam **Bore** (izvirpošanas cikls, kas izvērsts atsevišķās kustībās: iekšā ar padevi, tad ārā ātrgaitā) pirms atvirzīšanas jāaptur vārpsta. Heidenhain, TinyG un Carvera to nevar, tāpēc tie šo ciklu noraida – gan ar pauzi, gan bez tās: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (ciklam vajag vārpstas apturēšanu pirms atvirzīšanas ātrgaitā; šis postprocesors neatbalsta atsevišķās kustībās izvērstu izvirpošanu, tāpēc tā noraidīta un nav izrakstīta). Parastā urbšana šajos postprocesoros joprojām ir pieejama. Izvēlieties citu postprocesoru vai citu ciklu.

Urbumu noteikšana nošķir koaksiālus urbumus atsevišķās plāksnēs. Divi urbumi, kas atrodas uz vienas ass abpus slēgtam dobumam (dobumam, kura siena ir platāka par sienām abās tā pusēs, tāpēc neviens taisns griezējinstruments to nevar sasniegt ne no viena gala), ir divi urbumi, katrs necaurejošs pie dobuma, nevis viens pakāpjveida caurejošs urbums, kas iet pāri tukšumam.

Operācijās Drill, Bore un Thread katrā grupā Start point un Exit point ir poga **Pick**: klikšķis uz urbuma ieraksta šī urbuma centru. Klikšķis vietā, kur nav urbuma, neko neieraksta, un statusa rinda to paziņo. Urbšanas operācija, kas griež vītni (**Tap (rigid)**, **Tap (floating holder)** (peldošais turētājs) vai Auto ar vītņurbi), noraida urbumu, kuru nekas nav izurbis. CamCraft pārbauda sākotnējo sagatavi vītnes iekšējā diametra apļa iekšpusē no augšas līdz vītņurbja zemākajam punktam un, ja sākotnējā sagatave traucē, to sagatavi, ko atstāj iepriekšējās šī uzstādījuma operācijas. Joprojām aizvērts urbums tiek noraidīts, paziņojumā to nosaucot, kopā ar tā pozīciju, traucējošo augstumu un urbjamo iekšējo diametru: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (pirms vītņošanas pievienojiet urbšanas operāciju vismaz ar vītnes iekšējo diametru, dziļāku par vītņurbja gājienu). Ja iepriekš nekas nav izgriezts vai iepriekšējo programmu nevar nolasīt, urbumu uzskata par neatvērtu. Uzstādījumā bez sagataves nekas netiek uzskatīts par tukšu telpu, tāpēc tur urbumu var atvērt tikai iepriekšējā programma. Pārvietojot urbšanas operāciju aiz vītņošanas operācijas, vītņošana tiek atzīmēta kā novecojusi.

Operācijas Drill (urbšana), Bore (urbuma izfrēzēšana) un Thread (vītne) vairs neziņo par nevēlamu iegriešanos detaļā katrā kustībā, ja necaurejošam urbumam ir plāns dibens virs zemāk esoša atvēruma un griezējinstruments urbumā ietilpst. Plānais dibens vairs neparāda zemāk esošo atvērumu kā urbuma sienu. Siena, kas atrodas urbumā, piemēram, D formas urbuma plakne, vai modeļa urbums, kas ir šaurāks par deklarēto, joprojām neļauj palaist postprocesoru.

**Biežākie noraidījumi:** "no holes to drill" (nav urbjamu urbumu); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (smaile sastop tēraudu aiz mutes, pirms prasītā dziļuma – saskaņojiet dziļumu un izmēru ar modeli); "tap leaves no thread core" (vītņurbis neatstāj vītnes serdi); vītņurbis neizurbtā urbumā.

## Urbuma izfrēzēšana (Bore)

<!-- catalog:examples:start -->
**Piemēri**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Riņķveida interpolācijas skats urbuma iekšpusē.](../../../operation-paths.svg#Bore)

**Paredzēta:** urbuma izfrēzēšanai un galapstrādei ar gala frēzi, kas ir mazāka par urbumu. Stratēģija **Rings** griež platus urbumus koncentriskos gredzenos, līmeni pa līmenim: katrā līmenī griezējinstruments iegremdējas centrā, radiāli gājieni atver katru gredzena joslu, un pēdējais gredzens veic sienas galapstrādi. Stratēģija **Helical** griež cilindrisku padziļinājumu vai urbumu, kura diametrs nepārsniedz divus instrumenta diametrus, bez iegremdēšanas (skatīt tālāk). Izvēlieties operāciju Bore (urbuma izfrēzēšana), nevis Drill izvirpošanas ciklu, ja nav vajadzīgā izmēra izvirpošanas griežņa.

**Atlasa:** urbumus, ko atrod ar **Detect holes**.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Pielikšanas dziļums (stratēģijā Helical – spirāles solis) | 5 |
| Augstumi | Bottom Z | katra urbuma paša apakša |
| Gājieni | Stratēģija | Rings (līmeni pa līmenim) |
| Gājieni | Atkārtotais gājiens (tikai Helical) | izslēgts |
| Gājieni | Gājiena sākums (tikai Rings) | Auto |
| Gājieni | Galapstrādei atstātais materiāls | 0 |
| Gājieni | Pielaide | 0.01 |

**Pass starts at** nosaka gredzenu secību katrā līmenī. **Auto** griež no centra uz āru un beidz pie sienas. Urbumam nav iekšējās sienas, tāpēc **Inside** dod to pašu secību. **Outside** vispirms griež gredzenu pie sienas un tad virzās uz centru. Katrs līmenis joprojām sākas ar iegremdēšanu centrā.

**Biežākie noraidījumi:** "boring needs at least one hole" (izvirpošanai vajag vismaz vienu urbumu); "clearance plane below a hole entry" (drošā plakne ir zemāk par urbuma ieeju).

Necaurejošam urbumam gredzenu atstarpi nosaka pēc tā, cik tālu griezējinstruments aizsniedz pie apakšas, tāpēc gala frēze ar noapaļotiem stūriem neatstāj izciļņus apakšas iekšienē. Maziem urbumiem paliek viens gredzens, ja tā joslas pie apakšas saskaras. Plānu, kam vajag vairāk nekā 4,096 gredzenus (četrus tūkstošus deviņdesmit sešus), noraida pirms ģenerēšanas; pārbaudiet urbuma un griezējinstrumenta izmērus.

Urbuma apstrādes lapā Bore ir grupa **Entry**: nolaišana (noklusējums), **Ramp** vai **Helix**. Pieejas slīpās ieiešanas un spirāles leņķi ierobežo katru nolaišanos. Slīpā vai spirālveida ieiešana darbojas līdz pat caurumam, kas ir par 0.025 mm platāks nekā instruments. Arc ieiešana tiek noraidīta, ziņojumā to nosaucot.

Urbuma apstrādes Bore **Ramp** ieiešana virzās zigzagā gar pirmo radiālo gājienu. Ja ieiešanas leņķis nav iestatīts, tas ir 3 grādi. Atsevišķs savienojošās kustības leņķis to nepadara stāvāku. Ja gājiens ir pārāk īss, trajektorijā ir norādīts, ka tā vietā tiek izmantota nolaišana ar iegremdēšanas padevi; arī atgriešanās nolaišanās līdz gredzenam ir nosaukta ieiešanas piezīmēs.

### Spirālveida stratēģija

Cilnē Passes iestatiet **Strategy** uz **Helical**. Katram caurumam instruments drošajā augstumā pārvietojas virs cauruma un nolaižas līdz iegremdēšanas augstumam virs materiāla. Pēc tam tas griež vienu nepārtrauktu spirāli, frēzes asmenim ejot pa gatavo sienu, no šī augstuma līdz cauruma apakšai. Apakšā tas veic vienu pilnu plakanu apli, lai noņemtu slīpās kustības pakāpienu. Tad tas atvirzās no sienas uz centru un paceļas prom. **Spring pass** pievieno otru apli pa apakšu bez papildu dziļuma. Caurejoša cauruma spirāle turpinās aiz apakšas par caururbšanas pārsniegumu.

Cilnē Heights pielikšanas dziļumu sauc **Helix pitch**: tas ir nolaidums katrā spirāles apgriezienā. **Climb milling** cilnē Feeds nosaka virzienu (līdzfrēzēšana ir pretēji pulksteņrādītāja virzienam, G3). Spirāle izmanto cilnes Lead-in slīpās ieiešanas padevi, ja esat to iestatījis, pretējā gadījumā griešanas padevi. Kad cilnes Lead-in ierobežojums **Engagement** ir ieslēgts, spirāles padeve un pirmā apakšas apļa padeve tiek mērogota atbilstoši ierobežojumam, un trajektorijas piezīmēs tas ir norādīts. Atkārtotais apdares gājiens saglabā griešanas padevi. Cilnes Lead-in līmeņu savienojošās kustības netiek piemērotas, jo spirālei nav līmeņu.

Viena spirāle notīra apakšu tikai tad, ja frēzes iekšējā mala sasniedz centru. Ar plakanu gala frēzi lielākais caurums ir divi instrumenta diametri (plus divkāršs galapstrādei atstātais materiāls): Ø6 gala frēze griež caurumus līdz Ø12. **Detect holes** izlaiž platāku caurumu un to nosauc. Šādam caurumam izmantojiet Rings stratēģiju vai lielāku instrumentu.

Frēzei, kas negriež centrā, pie tās ass ir negriežošs serdenis (ceturtdaļa no tās diametra, tas pats noteikums kā iegremdēšanai). Spirāle izgriež cauruma asi tikai tad, ja sienas aplis paliek vismaz tik tālu no tās, tāpēc mazākais caurums šādai frēzei ir tās diametrs plus puse no diametra (plus divkāršs galapstrādei atstātais materiāls): Ø9 ar Ø6 gala frēzi. Instrumentam, kas griež centrā, šāda ierobežojuma nav.

**Pass starts at** neattiecas uz Helical stratēģiju, jo vienai spirālei katrā caurumā nav gredzenu secības. Atstājiet to uz **Auto**.

Piemērs: M6 cilindrisks padziļinājums, Ø11 x 7 dziļumā, ar Ø6 plakanu gala frēzi un spirāles soli 1 mm. Instruments sāk spirāli 2 mm virs materiāla (noklusējuma iegremdēšanas augstums) un līdz apakšai veic deviņus apgriezienus. Pēc tam tas izgriež vienu apli pa apakšu.

**Spirālveida apstrādes atteikumi:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor"; "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (spirāle ir pārāk stāva; samaziniet pielikšanas dziļumu, tas ir, spirāles soli) (vērtība ir noapaļota uz leju, tāpēc to var ierakstīt tādu, kāda tā parādīta). Spirāle, kas ir stāvāka par 15 grādiem, ir tuva iegremdēšanai. Tā rodas caurumā, kas ir tikai nedaudz platāks nekā instruments. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting"; "Pass starts at ... is not available with the Helical strategy".

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
