+++
title = "Daudzasu operācijas"
description = "Viena sadaļa katram daudzasu veidam: kam tas paredzēts, galvenie iestatījumi un noklusējuma vērtības, ko tas atlasa, sasniedzamības un sadursmju pārbaudes un atteikumi, ar kuriem visdrīzāk saskarsieties."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa ir uzziņa par veidiem, kas atrodas [operāciju](@/guide/operations/_index.md) lentes grupā **Multi-axis**: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough un Multi-Axis Deburr. Par pašām cilnēm un to, ko atlasa klikšķis, skatiet minēto lapu; par to, ko kopumā nozīmē atteikums, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir mm (collās collu dokumentā), padeves mm/min (in/min), leņķi grādos. Tālāk norādītās noklusējuma vērtības ir tās, ar kurām sākas tikko izveidota operācija: padeve 1200, iegremdēšanas padeve 300, līdzfrēzēšana (vienvirziena frēzēšana) ieslēgta, drošais augstums 25 virs sagataves augšas, augša modeļa augšā, apakša modeļa apakšā, pielikšanas dziļums 5, sānu pielikšana 3 un pielaide 0.05. Operācija, kurai mainīts veids, saglabā skaitļus, kas tai jau bija; mainot veidu indeksētai (3+2 apstrādes) operācijai, tās sasvērums tiek atmests.

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

## Kas kopīgs visiem daudzasu veidiem

**Instruments.** Tālāk minētie galapstrādes un rupjapstrādes veidi izmanto instrumentu ar lodveida galu. Rotary Parallel, Rotary Flow un Rotary Guided pieņem arī plakanu gala frēzi vai gala frēzi ar noapaļotiem stūriem, taču programmai ar kādu no tām postprocesors vēl nevar izveidot izvadi (skatiet [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) un [Rotary Guided](#rotary-guided)). Multi-Axis Deburr to vietā izmanto fāzīšu frēzi (chamfer mill). Nepareizs instruments tiek noraidīts, nosaucot to vārdā.

**Poza: apsteidze, sānu sasvērums un maksimālais sasvērums.** Katram veidam cilnē Passes ir tie paši trīs leņķi. Noklusējuma vērtības ir 0 / 0 / 90, izņemot Multi-Axis Deburr, kura maksimālais sasvērums sākas ar 30 grādiem:

| Iestatījums | Ko tā dara |
|---|---|
| Instrumenta apsteidzes leņķis | ar zīmi, padeves virzienā: pozitīva apsteidze sasver instrumentu uz priekšu padeves virzienā, prom no virsmas normāles (rotācijas veidiem — prom no radiālā virziena). Negatīva apsteidze sasver to atpakaļ, aiz griezuma: to mehāniķi sauc par atpalicību (lag) |
| Sānu sasvēruma leņķis | šķērsām padevei: pozitīva vērtība sasver vārpstas galu pa labi no padeves virziena, skatoties no vārpstas; negatīva vērtība sasver to pa kreisi |
| Maksimālais sasvērums | konuss, kura robežās vārpsta drīkst atvirzīties no normāles; kur virsma prasa vairāk, sasvērums tiek pielocīts pie konusa malas |

Projekta fails un MCP sānu sasvērumam saglabā glabāto nosaukumu `lag_deg`, tāpēc vecāki projekti un skripti saglabā savas vērtības. Multi-Axis Deburr atšķiras: tā apsteidze un **Tool lag angle** abi sasver gar gājienu, un instruments kustībā ir sasvērts par apsteidzi mīnus atpalicību ([Multi-Axis Deburr](#multi-axis-deburr)).

Instrumentam sasveroties, lodes centrs nepārvietojas: poza nosaka, kurp vērsta vārpsta, nevis to, kur nonāk griezums. Veidi ar lodveida instrumentu pārbauda savus griezumus pret modeli kā lodes aprakstīto tilpumu, veida pielaides robežās. Multi-Axis Deburr tā vietā pārbauda instrumenta konusu, kātu un turētāju.

**Pamatplāna piezīmes.** Kontūru frēzēšana 5-Axis Contour, kā arī 5-Axis Parallel, 5-Axis Flow, Swarf un rupjapstrāde Multi-Axis Rough vispirms saplāno griešanas punktus un pēc tam tajos piešķir instrumentam pozu. Trajektorija ar pozām saglabā šī plāna piezīmes, tās liekot pirmās un tādā pašā secībā, tāpēc tāda piezīme kā noraidīts paraugpunkts vai neapstrādāta stāva sānu virsma parādās statusa rindā un pie operācijas un nepazūd, kad instrumentam piešķir pozu.

**Avoid shank collisions** (kontūru frēzēšana 5-Axis Contour un Multi-Axis Contour, rupjapstrāde Multi-Axis Rough, kā arī 5-Axis Parallel un 5-Axis Flow; pēc noklusējuma izslēgts). Vietās, kur instrumenta ar piešķirto pozu kāts pieskartos detaļai, vārpsta sagāžas līdz tuvākajam brīvajam leņķim maksimālās sagāšanas konusa robežās; pozīcijas nekad nemainās. Ja neviens leņķis konusā nav brīvs, ģenerēšana apstājas: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (instrumenta kāts trajektorijā ar pozām pieskaras detaļai, un neviena poza konusā to nenovērš: paplašiniet konusu, saīsiniet instrumentu vai izslēdziet izvairīšanos no kāta sadursmēm). Ja slēdzis ir izslēgts, kāta pieskaršanos tik un tā atklāj pārbaude postprocesora posmā.

**Pozas maiņas notiek brīvā telpā, ārpus materiāla.** Ja starp kustībām zem drošības plaknes poza mainās vairāk nekā par 30 grādiem, tas tiek noraidīts ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (pozas pagrieziens, kas lielāks par norādīto robežu, notiek brīvā telpā, nekad griešanas laikā)); tā vietā savienojošās kustības atvirza instrumentu, maina pozu un veic iegremdēšanu.

**Darbgaldam jāspēj ieņemt šo pozu.** Kustībai ar sagāztu instrumentu ir nepieciešams darbgalds ar sagāžamām griešanās asīm. Darbgalda pārbaude noraida katru kustību, kuru uzstādītais darbgalds nespēj izpildīt, un to nosauc: "move ... tilts the tool; <machine> states no tilting rotary" (kustība sagāž instrumentu, bet darbgaldam nav norādīta sagāžama griešanās ass), "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ..." (norādīts arī ass gājiens). Darbgaldu, kura vienīgā griešanās ass griežas ap X (4. ass galds), vērtē pēc šīs vienas ass: "<machine>'s only rotary, A about X, cannot reach that pose". Iebūvētais darbgalds **Tilt-head 5-axis** spēj ieņemt šīs pozas; parastais VMC to nespēj, tāpēc daudzasu darbus apstrādājiet ar postprocesoru tādam darbgaldam, kuram ir norādītas tā griešanās asis.

## 5-Axis Contour (piecu asu kontūru frēzēšana)

<!-- catalog:examples:start -->
**Piemēri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Skats: gājieni nemainīgā Z augstumā (waterline) ar sagāztu instrumenta asi.](../../../operation-paths.svg#Contour5D)

**Paredzēts:** stāvu sienu galapstrādei ar gredzeniem nemainīgā Z augstumā, instrumentu sagāžot prom no sienas. Izvēlieties to 3D Finish gājienu nemainīgā Z augstumā vietā, ja vertikālā pozā instrumentu turētājs vai kāts berztos gar dziļu sienu.

**Izvēle:** nav; gredzeni aptver visu modeli.

Tā apstrādā tikai modeļa ārpusi. Vietās, kur tās Z josla sastop iekšēju sienu, kas ir atvērta no augšas (caurejošs logs, urbums vai kabata), šī siena paliktu neapstrādāta, tāpēc operācija noraida šo līmeni, to nosaucot un norādot atveres Z un X Y: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (kontūru frēzēšana apstrādā tikai modeļa ārpusi, bet norādītajā Z augstumā josla sastop iekšēju sienu). Pārvietojiet joslu (Top Z un Bottom Z) ārpus atveres vai apstrādājiet iekšējo sienu ar kontūru frēzēšanu 2D Contour vai kabatas frēzēšanu 2D Pocket. Atvere, kurā instruments nevar iekļūt no augšas (kabata, kas atvērta tikai no apakšas), netiek noraidīta.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Clearance Z / Top Z / Bottom Z | Top ir pirmā gredzena plakne, Bottom – pēdējā līmeņa plakne |
| Augstumi | Pārlēciens zem drošības augstuma (Retract Z) | izslēgts |
| Gājieni | Sasvērums padeves virzienā / sānu sagāšana / maks. sagāšana | 0 / 0 / 90 |
| Gājieni | Avoid shank collisions (izvairīties no kāta sadursmēm) | izslēgts |
| Gājieni | Grēdiņas augstums (cusp height) | 0.05: līmeņi pazeminās par 2 x sqrt(instrumenta rādiuss x grēdiņas augstums) |
| Padeves | Padeve / iegremdēšanas padeve / līdzfrēzēšana (vienvirziena frēzēšana) | 1200 / 300 / ieslēgts |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Skats: paralēli gājieni pa virsmu ar sagāztu instrumenta asi.](../../../operation-paths.svg#Parallel5D)

**Paredzēts:** atvērtu, lēzenu līdz vidēji slīpu virsmu galapstrādei ar paralēliem gājieniem turp un atpakaļ (raster) un sagāztu instrumentu. Izvēlieties to 3D Finish paralēlo gājienu vietā, ja sasvēruma leņķis padeves virzienā (lead angle) uz gandrīz līdzenas virsmas neļauj griezt ar pašu lodveida gala centru.

**Izvēle:** nav; tiek apstrādāts viss modelis.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Gājieni | Sānu pielikšana (stepover) | Auto: no grēdiņas augstuma un instrumenta pēc grēdiņas augstuma sakarības (scallop), reizināts ar slīpuma kosinusu |
| Gājieni | Sasvērums padeves virzienā / sānu sagāšana / maks. sagāšana | 0 / 0 / 90 |
| Gājieni | Avoid shank collisions (izvairīties no kāta sadursmēm) | izslēgts |
| Gājieni | Grēdiņas augstums (cusp height) | 0.05 |
| Padeves | Padeve / iegremdēšanas padeve / līdzfrēzēšana (vienvirziena frēzēšana) | 1200 / 300 / ieslēgts |

Norādītā sānu pielikšana ir attālums starp gājieniem uz līdzenas virsmas; uz slīpuma tā mainās atbilstoši reljefa kosinusam.

Operācijai 5-Axis Parallel var norādīt sākumpunktu un atvirzīšanas punktu (exit point). Griešana sākas tajā paralēlo gājienu laukuma stūrī, kas ir vistuvāk sākumpunktam. Pēdējais gājiens beidzas stūrī, kas ir vistuvāk atvirzīšanas punktam. Ja izvēlētā punkta tuvumā nav neviena stūra, šī izvēle tiek noraidīta, to nosaucot.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Piemēri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Skats: gājieni pa izliektu virsmu, kas seko virsmas virzienam.](../../../operation-paths.svg#Flow5D)

**Paredzēts:** tādām pašām līnijām kā 5-Axis Parallel, tikai tās seko pašas virsmas vismazākā izliekuma virzienam, nevis taisniem paralēliem gājieniem. Izvēlieties to plūstošām, gludi savienotām virsmām, kur taisnas līnijas šķērso virsmas plūsmu; līdzenus laukumus apstrādā ar taisniem gājieniem. Iestatījumi un noklusējumi ir tādi paši kā 5-Axis Parallel; virzienu nolasa no modeļa, to neiestata.

## Multi-Axis Contour (daudzasu kontūru frēzēšana)

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Skats: sagāzts instruments seko izvēlētai telpiskai ķēdei.](../../../operation-paths.svg#MultiAxisContour)

**Paredzēts:** lodveida gala vadīšanai pa izvēlētām modeļa šķautnēm, lai kur tās atrastos, ar sagāztu instrumentu: fāzītei vai apvilkšanai gar 3D šķautni. Izvēlieties to 2D Trace vietā, ja šķautne neatrodas vienā plaknē.

**Izvēle:** viena vai vairākas šķautņu ķēdes cilnē Geometry. Jauna operācija neko negriež, kamēr nav izvēlētas ķēdes: "multi-axis contour needs at least one picked edge chain of two distinct points" (daudzasu kontūru frēzēšanai nepieciešama vismaz viena izvēlēta šķautņu ķēde ar diviem atšķirīgiem punktiem).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Clearance Z / Top Z / Bottom Z | apstrādes logs; ķēde ārpus tā tiek noraidīta, nevis apgriezta |
| Gājieni | Sasvērums padeves virzienā / sānu sagāšana / maks. sagāšana | 0 / 0 / 90 |
| Gājieni | Avoid shank collisions (izvairīties no kāta sadursmēm) | izslēgts |
| Gājieni | Pielaide | 0.05 (tikai pārbaudē atļautā novirze; pati tā neko neizveido) |
| Padeves | Padeve / iegremdēšanas padeve / līdzfrēzēšana (vienvirziena frēzēšana) | 1200 / 300 / ieslēgts |

**Biežākie atteikumi:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (daudzasu kontūru frēzēšanai nepieciešams instruments ar lodveida galu); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (izvēlētā ķēde ir ārpus loga: paplašiniet detaļas Z augšējo vai apakšējo robežu vai izvēlieties no jauna); "multi-axis contour found no model to ride" (daudzasu kontūru frēzēšana neatrada modeli, pa kuru virzīties).

## Swarf

<!-- catalog:examples:start -->
**Piemēri**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Skats: gājieni gar līnijveida sānu virsmu ar sagāztu instrumentu.](../../../operation-paths.svg#Swarf)

**Paredzēts:** līnijveida sānu virsmu (virsmu, kas vienā virzienā ir taisnas, piemēram, sienas ar slīpumu) galapstrādei ar gājieniem gar veiduli. Izvēlieties to līnijveida sienām; divos virzienos izliektas virsmas ir 5-Axis Parallel darbs.

**Izvēle:** nav; veiduli nolasa no modeļa.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Clearance Z / Top Z / Bottom Z | Top ir pirmās līnijas plakne, Bottom – pēdējās līnijas plakne |
| Gājieni | Sānu pielikšana (stepover) | Auto: pēc grēdiņas augstuma sakarības (scallop), šķērsām veidulei |
| Gājieni | Sasvērums padeves virzienā / sānu sagāšana / maks. sagāšana | 0 / 0 / 90 |
| Gājieni | Grēdiņas augstums (cusp height) | 0.05 |
| Padeves | Padeve / iegremdēšanas padeve / līdzfrēzēšana (vienvirziena frēzēšana) | 1200 / 300 / ieslēgts |

![Nedrošs CamCraft piecu asu swarf piemērs ar sarkanām sadursmju trajektorijām gar cilindrisku lāpstiņu](../../../images/guide/op-multiaxis-swarf.png)

**Nedrošs piemērs — neapstrādājiet to ar postprocesoru un neapstrādājiet uz darbgalda.** Failā `examples/guide-multiaxis.camproj` operācijai `Swarf1` ir **1197 brīdinājumi par kāta trāpījumu** (kāts vai instrumentu turētājs šķērso materiālu), **19 brīdinājumi par trāpījumu pozas maiņā** (instrumenta kopsalikums pozas maiņas laikā šķērso materiālu), **9 brīdinājumi par ātrajām kustībām sagatavē** (ātrās kustības ieiet atlikušajā materiālā) un **6 brīdinājumi par ātrajām kustībām detaļā** (instruments ātrās kustības laikā skar detaļu). Sarkanās trajektorijas rāda šo nedrošo stāvokli; šī nav pārbaudīta swarf recepte. Postprocesors noraida projektu un nosauc šīs sadursmes. Šis atteikums ir pareizs. Pirms izmantojat šo uzstādījumu, ar rupjapstrādi noņemiet traucējošo sagataves materiālu un izvēlieties instrumenta kopsalikumu ar pietiekamu izmantojamo garumu, lai tas neskartu detaļu. Koriģējiet sasvērumu padeves virzienā vai sānu sagāšanu vai arī sadaliet un pārorientējiet gājienus vietās, kur kopsalikums nevar iziet gar sānu virsmu, to neskarot. Iestatiet drošības un atvirzīšanas augstumus tā, lai ātrās kustības un pozas maiņas notiktu, neskarot atlikušo sagatavi, detaļu un palīgierīces. Pirms apstrādes ar postprocesoru vai uz darbgalda ģenerējiet instrumenta trajektoriju no jauna un pārbaudiet, vai koriģētajai operācijai nav brīdinājumu par kāta trāpījumu, ātrajām kustībām sagatavē, trāpījumu pozas maiņā vai nevēlamu instrumenta iegriešanos detaļā. Programma ar pozām, par kuru sagataves simulācija ziņo "not judged" (nav novērtēts), nav izturējusi drošības pārbaudi; skatiet [Pārbaudes](@/guide/multi-axis/checks.md).

**Biežākie atteikumi:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (nav atrasta veidule, kurai sekot: virsma visos virzienos izliecas apmēram vienādi; divkārši izliektas virsmas jāapstrādā ar paralēlo vai grēdiņu apstrādi); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (šī modeļa veidule iet gar Z, sienas ir vertikālas: to sānu virsmas jāapstrādā ar nemainīga Z augstuma gredzeniem, un tā ir kontūru frēzēšana piecās asīs); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (veidule apgabalā maina virzienu, un neviens taisns darba gājiena virziens tai neseko: sadaliet līnijveida skaldnes vai veiciet galapstrādi ar paralēlo apstrādi piecās asīs); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (režģis ir pārāk rupjš, lai veiduli kaut kur varētu saskatīt: padariet to smalkāku vai veiciet galapstrādi ar paralēlo apstrādi piecās asīs).

Katrs izejas pacēlums, kad instruments atrodas guļus, tiek pierādīts ar precīzu pārvilktā instrumenta attālumu. Ātrā atvirzīšanas kustība, kas nevar celties taisni augšup, vispirms attālinās pa saskares normāli.

## Advanced Swarf

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Skats: secīgi rupji un smalki gājieni gar līnijveida sānu virsmu.](../../../operation-paths.svg#AdvancedSwarf)

**Paredzēts:** Swarf izpildei no rupjiem gājieniem uz smalkiem. Katrs rupjapstrādes gājiens četrkārt palielina pieļaujamo grēdiņas augstumu un divkāršo attālumu starp gājieniem; pēdējais gājiens griež līdz norādītajam grēdiņas augstumam. Izvēlieties to Swarf vietā, ja viens gājiens noņemtu pārāk daudz uzreiz.

Iestatījumi kā Swarf, un papildus **Pass count** cilnē Passes (Gājieni): jaunā operācijā 2, no 1 līdz 4 (panelis ierobežo vērtību šajās robežās). Atteikumi kā Swarf.

## Rotary Contour (kontūru frēzēšana ar griešanās asi)

<!-- catalog:examples:start -->
**Piemēri**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Skats: gredzenveida gājieni ap pielāgoto rotācijas asi.](../../../operation-paths.svg#RotaryContour)

**Paredzēts:** virpotas sagataves galapstrādei ar gredzeniem ap tās asi, instrumenta pozu nosakot attiecībā pret radiālo virzienu. Asi nosaka pēc operācijas iestatījuma **Rotation axis**, ja tāda nav, pēc uzstādītā darbgalda, ja arī tā nav, pielāgojot asi modelim. Izvēlieties to detaļai, kas stāv uz savas ass; guļus novietots stienis ir Rotary Parallel darbs. Kontūru frēzēšanas Rotary Contour un operācijas Rotary Parallel rīkjoslas ikonas parāda šo atšķirību: vertikāla detaļas ass Z un horizontāla detaļas ass X.

**Izvēle:** nav.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Clearance Z / Top Z / Bottom Z | pārnesti uz pozīcijām gar pielāgoto asi: Top ir tur, kur gājienu virkne sākas, Bottom – kur tā beidzas |
| Augstumi | Clearance radius (drošības rādiuss) | izslēgts; kamēr tas ir ieslēgts, rādiuss nosaka ātrgaitas un savienojošās kustības, un pie Clearance Z paliek piezīme. Turiet Clearance Z virs sagataves: vērtība zem tās var mainīt programmu. Top Z un Bottom Z paliek: tās ir pozīcijas gar asi |
| Gājieni | Sasvērums padeves virzienā / sānu sagāšana / maks. sagāšana | 0 / 0 / 90, skaitot no radiālā virziena |
| Gājieni | Grēdiņas augstums (cusp height) | 0.05: pozīcijas virzās lejup ar soli, ko nosaka grēdiņu likums |
| Lead in / Lead out | Lead in/out / Lead arc radius | None: radiāla iegremdēšana, ieejot, un radiāla pacelšana, izejot (Tangential sākumā iestata 2 mm rādiusu) |
| Padeves | Padeve / iegremdēšanas padeve / līdzfrēzēšana (vienvirziena frēzēšana) | 1200 / 300 / ieslēgts |

**Pievirzīšanas un atvirzīšanas kustības.** Ja **Lead in/out** ir iestatīts uz **Tangential**, katrs gājiens (operācijā Rotary Contour – katrs gredzens), kurā ieiet ar radiālu iegremdēšanu, uziet uz detaļas pa pusaploci ar **Lead arc radius**, kas ir pieskare gājienam tā sākumā. Katrs gājiens, ko pamet ar radiālu pacelšanu, noiet pa spoguļattēla pusaploci. Aplocis atrodas gājiena un radiālā virziena plaknē, tāpēc iegremdēšana apstājas divu rādiusu attālumā no detaļas. Pievirzīšanas vai atvirzīšanas kustības laikā instruments saglabā vienu pozu, tāpēc rotācijas ass negriežas. Katra pievirzīšanas un atvirzīšanas kustība tiek pārbaudīta pret detaļu ar to pašu lodes drošā attāluma pārbaudi kā gājieni, un tai jāpaliek zem atvirzīšanas rādiusa. Ja operācijā Rotary Parallel ir **Stock to leave**, pārbaude ņem vērā par šo vērtību palielinātu lodi, kātu un turētāju, tāpēc arī pievirzīšanas vai atvirzīšanas kustība saglabā uzlaidi. Ja operācijā Rotary Parallel ir **Do not touch** elementi, katrai pievirzīšanas un atvirzīšanas kustībai jāievēro arī to drošais attālums. Ja instruments negriež centrā, pievirzīšanas kustība, kas iegremdētos sagatavē, netiek ierakstīta. Pievirzīšanas vai atvirzīšanas kustība, kas neiztur pārbaudi, tiek izlaista: šajā gājienā paliek iegremdēšana vai pacelšana, un piezīmē ir nosaukts gājiens un iemesls. Piezīmēs ir arī ierakstīto pievirzīšanas un atvirzīšanas kustību skaits. Savienojošajai kustībai, kas nav radiāla, pievirzīšanas un atvirzīšanas kustību nepievieno, piemēram, stāvošas detaļas aksiālajām savienojošajām kustībām bez radiāliem augstumiem. Rādiuss, kas nav skaitlis, lielāks par 0, tiek noraidīts, ziņojumā to nosaucot. Operācijā Rotary Parallel Tangential pievirzīšanas vai atvirzīšanas kustība tiek noraidīta, ziņojumā to nosaucot, arī ar plakano gala frēzi vai gala frēzi ar noapaļotiem stūriem ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), kā arī kopā ar **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): rupjapstrādes līmeņiem izslēdziet pievirzīšanas un atvirzīšanas kustības vai atstājiet pielikšanas dziļumu tukšu. **None** ir programma bez pievirzīšanas un atvirzīšanas kustībām, nemainīta.

**Noteiktā rotācijas ass.** Cilnē **Passes** operācijas Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow un Rotary Guided rāda **Resolved rotation axis** ar tās avotu (**Stated by operation**, **Stated by machine** vai **Fitted from model**), kā arī **Axis point (setup frame)** un **Axis direction**. Šīs rindas nolasa pašreizējo melnrakstu un izmanto to pašu ass noteikšanas mehānismu, ko ģenerēšana. Tās rāda **Unavailable**, ja šis mehānisms nevar noteikt taisni.

**Biežākie atteikumi:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (modeļa normālēm nav kopīgas rotācijas ass – virpota sagatave ir rotācijas apstrādes darbs; brīvas formas virsmas galapstrādi veiciet ar piecu asu veidiem); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (katra ass šim modelim atbilst vienādi – tas visos virzienos ir liekts vienādi; kupolveida virsma ir darbs piecu asu kontūru frēzēšanai vai Parallel); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (sagataves ass guļ plakaniski uz galda – guloša stieņa galapstrādi veic ar gājieniem gar to: Rotary Parallel).

**Detaļa, kas nav rotācijas ķermenis.** Ap norādītu rotācijas taisni (pašas operācijas vai darbgalda asi) Rotary Contour veic ovālas, daivainas vai ar noplacinājumiem veidotas detaļas galapstrādi ar gredzeniem. Katrā aksiālajā pozīcijā lode vienu reizi apiet detaļu, pa radiālo virzienu nolaista uz tās, un lodes noslaucītā tilpuma pārbaude pārbauda katru kustību. Gredzens apstājas tur, kur radiāli vērstā lode nevar veikt galapstrādi: pie skaldnes lodes ekvatora līmenī, virsmas apgabalā, kas šaurāks par lodi, vai tur, kur norādītais kāts vai turētājs ir 0.5 mm robežās no detaļas. Piezīmē ir nosaukts katrs apstāšanās veids ar tā aksiālajām pozīcijām un tur atlikušo materiālu. Pārbaude pret modeli neziņo par trūkstošu gājienu, tāpēc šī materiāla galapstrādi veiciet ar citu operāciju. Šādai detaļai apsteidzes leņķis, sānu sagāšana, radiāla josla, izvēlētas skaldnes un Do not touch elementi tiek noraidīti, ziņojumā tos nosaucot. Katrs noslēgts gredzens pagriež A par vienu pilnu apgriezienu vienā un tajā pašā virzienā, tāpēc A leņķis gredzenu pēc gredzena uzkrājas, un nākamā operācija to attin atpakaļ. Tas maksā cikla laiku: ja A ātrums ir 360 grādi minūtē, katrs gredzens aizņem vismaz vienu minūti. Programmas piezīmē ir norādīti apgriezieni.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Rotācijas operāciju veidu augstumu cilindri

Augstums, kas ir rādiuss ap rotācijas asi, 3D skatā redzams kā caurspīdīgs cilindrs ap šo asi. Tam ir sava augstuma (Clearance, Retract, Top, Bottom) krāsa, aplis katrā galā, līnijas visā garumā, gaišs aizpildījums un nosaukuma birka. Tas sākas nedaudz pirms sagataves un beidzas nedaudz aiz tās. Ja sagataves nav, tas aptver modeļa garumu.

- Operācijās Rotary Contour, Rotary Parallel un Rotary Offset cilindrs atrodas tur, kur nonāk **instrumenta gals**. Augstums bez rādiusa ir Z, un tas ir redzams kā plakana plakne. Kamēr **Clearance radius** ir ieslēgts, ātrās kustības izmanto šo rādiusu, nevis Clearance Z, kas lapā atrodas virs tā.
- Operācijā Rotary Parallel ar **Stock to leave** ātrās kustības un savienojošās kustības atrodas par uzlaides tiesu tālāk uz āru nekā cilindrs. Piemēram, ja atstāj 0.5 mm, Clearance cilindram pie 16.2 mm ātrās kustības ir pie 16.7 mm.
- Operācijās Rotary Flow un Rotary Guided cilindrs atrodas tur, kur nonāk **lodes centrs**. Nosaukuma birkā un augstumu leģendā ir rakstīts "(ball center)".
- Operācijās Rotary Contour un Rotary Parallel savienojošās kustības pārlec pa mazāko no abiem rādiusiem. Ja tur iestatāt Retract augstāk par Clearance, tā cilindrs tiek parādīts pie Clearance rādiusa.
- Kamēr rediģējat vērtību, cilindrs tai seko. Augstumu leģendā vērtība ir norādīta ar "R".
- Klikšķis iet cauri cilindram līdz detaļai. Cilindrs nemaina nevienu instrumenta trajektoriju.
- Ja skatā nav redzams cilindrs, asi vai rādiusu nevar nolasīt. Piemēram, "Stock OD" ir nepieciešama sagatave.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Piemēri**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Skats ar gājieniem gar stieni secīgās rotācijas pozīcijās.](../../../operation-paths.svg#RotaryParallel)

**Paredzēts:** virpota stieņa galapstrādei ar gājieniem gar tā piemeklēto asi, kas izvietoti pa apkārtmēru. Izvēlieties to stienim, kas guļ uz galda.

Iestatījumi kā operācijā Rotary Contour (ieskaitot piezīmi par **Clearance radius** cilnē Heights), un papildus **Stepover** (Auto: pēc grēdiņu likuma, pa apkārtmēru; norādīta vērtība ir attālums starp gājieniem pa apkārtmēru). Tās augstumus nolasa kā rādiusus ap stieņa asi. 3D skatā iestatīts rādiuss redzams kā caurspīdīgs cilindrs (skatiet [Augstumu cilindri](#height-cylinders-of-the-rotary-kinds)).

**Instruments.** Instruments ar lodveida galu, plakana gala frēze vai gala frēze ar noapaļotiem stūriem. Pēdējie divi seko lodes gājieniem, katru punktu pavirzot uz āru, līdz īstā frēze balstās uz detaļas.

> Programmu ar plakanu gala frēzi vai gala frēzi ar noapaļotiem stūriem **vēl nevar izvadīt ar postprocesoru**. Pārbaude atrod īstās frēzes nevēlamu iegriešanos detaļā, taču nenomēra sagataves materiālu, ko frēze atstāj, tāpēc izvade ar postprocesoru tiek atteikta. Detaļai, kuru vēlaties griezt, izmantojiet instrumentu ar lodveida galu.

Ar šiem diviem instrumentiem operācija atsaka, ziņojumā nosaucot iemeslu:

- detaļu, kas nav apaļa;
- atstājamu uzlaidi;
- **Do not touch** elementus;
- apsteidzes vai atpalikšanas leņķi;
- izvēlētas skaldnes;
- radiālu augšējo vai apakšējo augstumu;
- sagatavi, kas turpinās aiz kāda modeļa gala;
- instrumentu, kas negriež centrā, ja tam būtu nepieciešama slīpa ieiešana materiālā.

**Stock to leave** cilnē Passes (mm, pēc noklusējuma 0) atstāj uz detaļas radiālu uzlaidi, tāpat kā operācijā Rotary Flow (skatiet tur [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Pielikšanas dziļums operācijā Rotary Parallel

**Stepdown (radial)** cilnē Passes (mm, pēc noklusējuma tukšs) veic stieņa rupjapstrādi pa līmeņiem ar tiem pašiem gājieniem, ar kuriem veic tā galapstrādi, tāpat kā operācijā Rotary Flow (par līmeņiem, izlaistajām kustībām pa gaisu, savienojošo kustību cilindriem un **Max passes** skatiet [Pielikšanas dziļums operācijā Rotary Flow](#stepdown-on-rotary-flow)). Atšķirības:

- Gājienus saplāno vienu reizi ar operācijas **Stock to leave**. Katrs līmenis notur šos gājienus ārpus sava cilindra ap rotācijas asi, tāpēc katrs līmenis ir galapstrādes rastrs, kas pacelts tur, kur detaļa atrodas cilindra iekšpusē.
- Izlaižot kustības pa gaisu, sagatavi uztver kā cilindru ap uzstādījuma sagatavi, nevis nosaka to katrā pozīcijā atsevišķi. Tāpēc virs pakāpjveida stieņa ar padevi pa gaisu tiek veikts vairāk kustību nekā operācijā Rotary Flow, nekad mazāk. Ar apsteidzes vai atpalikšanas leņķi kustības, ko iepriekšējais līmenis jau ir nogriezis, tiek izpildītas ar padevi vēlreiz.
- Katrs līmenis katrā tā grieztajā posmā ieiet pa rādiusu. Tāpēc pielikšanas dziļumam nepieciešama lodveida gala frēze, kas griež centrā: instruments, kam materiālā jāieiet slīpi, tiek noraidīts, ziņojumā to nosaucot.
- Līmeņu virkne augšējo robežu nolasa no uzstādījuma sagataves un apakšējo – no detaļas. Cilnē Heights norādīts radiāls **Top** vai **Bottom** tiek noraidīts, ziņojumā to nosaucot; Z josla (Top un Bottom no Part Z) joprojām ierobežo gājienus gar stieni. Ja ir izvēlētas skaldnes, katra līmeņa griešana paliek virs izvēlētā.
- **Do not touch** elementus apiet tikai viena gājiena apstrāde. Pielikšanas dziļums kopā ar jebkādu šādu elementu tiek noraidīts, ziņojumā to nosaucot: noņemiet šo elementu izvēli operācijā vai atstājiet pielikšanas dziļumu tukšu. Arī detaļai, kas nav rotācijas forma (aptīšanas gājieni), pielikšanas dziļumu nevar izmantot.
- Katru līmeni pārbauda pret detaļu ar plānoto lodveida instrumentu. Pie sienas, kas vērsta šķērsām rādiusam (ierievja rievas sāns), līmenis, kuram atvirzoties būtu jāieiet sienā, tiek noraidīts, ziņojumā to nosaucot, un nekad netiek griezts.
- Tukšs lauks dod to pašu programmu kā iepriekš, un projekta failā šīs atslēgas netiek ierakstītas. Izmantojot MCP, iestatiet `stepdown` un `max_passes` sadaļā `params`, kas pieder `add_operation` vai `edit_operation`. Pielikšanas dziļums, kas nav lielāks par 0, Max passes vērtība, kas mazāka par 1, vai Max passes bez pielikšanas dziļuma tiek noraidīta, kad to piemērojat vai atverat failu.

**Biežākie atteikumi:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour"; "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it"; "Rotary Parallel: a stepdown needs the setup's stock ..."; "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..."; "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..."; "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..."; "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..."; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (tāpat ar "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty".

**Do not touch** sadaļā **Geometry > Boundary** aizsargā modeļa skaldnes vai šķautņu ķēdes, tāpat kā 3D Finish (par to, kā gājieni pie tām apstājas, skatiet [Rotary Guided](#rotary-guided)).

## Rotary Offset

<!-- catalog:examples:start -->
**Piemēri**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Skats ar rupjapstrādes gājieniem, kas aptinas ap virpotu sagatavi.](../../../operation-paths.svg#RotaryOffset)

**Paredzēts:** virpota stieņa rupjapstrādei ar aptīšanu: katrs līmenis no ārējās virsmas noņem radiālās pielikšanas slāni, un gājieni ir izvietoti ap stieni. Izvēlieties to rupjapstrādei pirms Rotary Contour vai Rotary Parallel.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Clearance Z / Top Z / Bottom Z | pozīcijas gar piemeklēto asi; līmeņu kāpnes veic rupjapstrādi tikai starp tām |
| Augstumi | Clearance radius (drošības rādiuss) | izslēgts; kamēr tas ir ieslēgts, rinda Clearance Z ir paslēpta: Rotary Offset nenolasa Clearance Z, un tās vērtība atgriežas, kad rādiuss ir izslēgts. Top Z paliek: tā ir pozīcija gar asi |
| Augstumi | Pielikšanas dziļums (radiāli) | 5 |
| Gājieni | Sānu pielikšana (stepover) | 3, izklātā loka garumā ap stieni |
| Gājieni | Galapstrādei atstātais materiāls | 0 |
| Gājieni | Stratēģija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gājieni | Sasvērums padeves virzienā / sānu sagāšana / maks. sagāšana | 0 / 0 / 90 |
| Gājieni | Pielaide | 0.05 (verify pielaides robeža) |
| Lead in / Lead out | Ieiešana materiālā | Plunge (iegremdēšana), pa rādiusu uz leju (arī Ramp, Helix, Arc) |
| Lead in / Lead out | Līmeņa beigas | Taisns pacēlums (arī Arc) |

**Ieiešana materiālā un līmeņa beigas.** Ja **Entry** ir iestatīts uz **Plunge**, katrs līmenis sākas ar iegremdēšanos sagatavē pa rādiusu. **Ramp** un **Helix** katrā līmenī ieiet lejup gar griezumu vai ap urbumu. Rampas leņķis un spirāles leņķis ir patiesie leņķi instrumenta galā, katra līmeņa rādiusā, nevis uz izklātās loksnes, tāpēc neviena ieiešanas daļa nav stāvāka par jūsu iestatīto leņķi (lodes centrs, kas atrodas tālāk no ass, virzās lēzenāk). Ar soli iestatīta spirāle saglabā šo nolaišanos uz vienu apgriezienu. Ramp bez sava leņķa iet zigzagā ar rampas leņķi starp līmeņiem. Ja **Entry** ir iestatīts uz **Plunge**, nekas netiek pārrēķināts: Keep down līmeņu savienojošā kustība, kas pa rampu virzās gar gredzenu, saglabā savu rampas leņķi starp līmeņiem tādu, kāds tas izmērīts uz izklātās loksnes. Ja **Level end** ir iestatīts uz **Arc**, katrs līmenis taisna pacēluma vietā beidzas ar ceturtdaļloku, kas paceļas gar tā pēdējo griezumu. Tā rādiuss ir loka rādiuss vai, ja loka rādiuss nav iestatīts, instrumenta diametrs.

Katrai ieiešanai un katrai atvirzīšanas kustībai jāietilpst apgabalā, ko līmenis ir iztīrījis, zem drošības rādiusa, un tā nedrīkst skart detaļu programmā ar instrumenta pozām. Ja kāda neietilpst, attiecīgais līmenis saglabā iegremdēšanu vai taisno pacēlumu. Statusa rindā līmenis tiek nosaukts pēc tā rādiusa un norādīts iemesls, piemēram, "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Ja ieiešana vai atvirzīšanas kustība programmā ar instrumenta pozām pienāk pārāk tuvu detaļai (lode vai instruments virs tās gar savu pozu, sagāzies ar jebkādu apsteidzes vai sānu sagāzumu: tā zobotā daļa, kāts un turētājs ar saviem diametriem vai instrumenta uzzīmētais sašaurinājums un modelētais turētāja ķermenis, ja tādi ir), visos līmeņos izmanto iegremdēšanu un taisno pacēlumu, un statusa rindā norādīts, kāpēc. Šo programmu pārbauda tāpat; ja arī tā neiztur pārbaudi, operācija tiek noraidīta, norādot abus iemeslus. **Level end: Arc** ir pieejams tikai Rotary Offset. MCP tas ir operācijas parametrs `links.approach.level_exit_arc` (lokam `true`). Projekta failā šī atslēga tiek ierakstīta tikai tad, ja loks ir ieslēgts.

Ja **Strategy** ir iestatīts uz **Zigzag**, katrs līmenis pie sienām noslēdzas ar noslēdzošu gredzenu gar tām. Tas noņem grēdiņas starp rindu galiem uz plakanām virsmām un citām sienām, kas ir perpendikulāras rindām. Gredzens, kas aptver pilnu apgriezienu, izlaiž šuves dublētās šķautnes, tāpēc tas negriež vienu un to pašu šuves līniju divreiz. Robeža, kas neaptver šuvi, noslēdzas normāli. Pārbaudiet ģenerēto trajektoriju; tas nemaina tālāk minētos Adaptive šuves atteikumus.

Aptīšana atver detaļu pa vienu šuvi. Ja neviens šuves leņķis neiet brīvi garām detaļas elementiem, piemēram, pakāpjveida trumulim no STEP faila, kura ārējā virsmā ir aptīta kabata, aptīšana novelk šuvi taisni cauri gludai ārējās virsmas joslai vai gala noslēgvirsmai, platākās šādas joslas vidū, tālu no visiem elementiem. Detaļu noraida tikai tad, ja kāds elements iet pilnīgi apkārt un tāpēc to šķērso jebkurš leņķis.

**Biežākie atteikumi:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)"; "at every angle the seam could take (a feature all the way round), ..."; "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..."; "the wrapped work has no radial extent to rough"; "the height window leaves no station of the work to rough".

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Skats ar plūsmas gājieniem, kas pakāpeniski pāriet starp divām izvēlētām spirālveida šķautnēm uz virpota rotora.](../../../operation-paths.svg#RotaryFlow)

**Paredzēts:** spirālveida joslas galapstrādei uz virpotas detaļas, piemēram, skrūves rotora sānu virsmai vai spirālveida rievai, uz 4 asu darbgalda ar nepārtraukti vadāmu rotācijas asi. Gājieni pakāpeniski pāriet no vienas izvēlētās vadošās šķautnes uz nākamo, tāpēc katrs gājiens seko spirālei. Izvēlieties to, ja gredzeni (Rotary Contour) vai taisni gājieni (Rotary Parallel) šķērso joslu neizdevīgā leņķī.

**Izvēles:** viena vai vairākas šķautņu ķēdes cilnē Geometry: joslas malas. Nav ne Top Z, ne Bottom Z: joslu ierobežo izvēlētās ķēdes. Izvēlētās ķēdes tiek nolasītas kā viena sakārtota kopa:

- Divas ķēdes apstrādā vienu joslu starp tām.
- Trīs vai vairāk ķēdes apstrādā vienu joslu katram blakus esošam pārim. Kopīgu robežķēdi griež vienreiz, nevis divreiz.
- Viena spirālveida ķēde apstrādā pilnu apgriezienu: tās otrā mala ir tās pašas ķēdes nākamais vijums.
- Ķēdi, kas vērsta pretēji savam pārim, iziet atpakaļvirzienā, un piezīmēs tas ir norādīts. Izvēle nav jāapvērš.

Rotary Flow noraida vadošo ķēžu kopu, kurā jebkuras divas vadošās ķēdes saskaras vai krustojas, ne tikai blakus esošās. Atteikumā ir nosauktas abas vadošās ķēdes un krustošanās punkts.

**Rotācijas ass.** Ass tiek norādīta, ne tikai piemeklēta: pašas operācijas ass, citādi darbgalda rotācijas ass caur darba koordinātu sistēmas nulles punktu. Ja nav nevienas no tām, asi piemeklē modelim tāpat kā Rotary Contour.

Norādītai asij nav vajadzīga rotācijas ķermeņa forma. Slīpi nogriezts cilindrs (viens gals perpendikulārs, otrs nogriezts leņķī), skrūves rotors, ovāla vai daivaina detaļa un detaļa ar D veida plakanumu izmanto norādīto taisni neatkarīgi no tā, vai tā ir pašas operācijas ass vai darbgalda griešanās ass taisne. Pārbaude lasa pašu norādīto taisni un nekad no jauna pielāgotu. Ja detaļai uzticami pielāgotā ass sakrīt ar šo pašu taisni, norādītā taisne tiek pieņemta. Ja uzticami pielāgotā ass ir uz citas taisnes, operācija tiek noraidīta ar tekstu, kurā nosaukta pašas detaļas pielāgotā ass un jūs esat aicināts izlīdzināt detaļu, un norādītā taisne nekad netiek klusi aizstāta. Detaļa bez uzticamas rotācijas formas (brīvformas detaļa) pieņem pirmo norādīto taisni. Ja detaļa ir rotācijas ķermenis ar dažiem elementiem galos, piemēram, slīpu gala plakni, pārbaude pieļauj to skaldņu mazākumu, kas neatbilst. Lode sasniedz daivainas detaļas ieplakas, un lodes noietā tilpuma pārbaude joprojām pierāda katru izvadīto kustību pret katru fasetu. Pārējie rotācijas operāciju veidi joprojām noraida detaļu, kurai nav rotācijas ķermeņa formas.

**Netuviniet griešanu instrumenta galam.** Frēzei ar lodveida galu pašā galā griešanas ātrums ir gandrīz nulle, tāpēc tā berž, nevis griež. Šī rinda cilnē Passes pārvieto griešanu prom no instrumenta viduslīnijas ar vienu no divām metodēm, kas dara to pašu darbu. Izvēlieties vienu tās nolaižamajā sarakstā; zem tā tiek rādītas tikai šīs metodes rindas ar vienu teikumu, kas pasaka, ko tā dara darbgaldā:

- **Off** (noklusējums): instruments atrodas virs ass un griež uz savas viduslīnijas.
- **Tilt the tool**: rindas **Tool lead angle**, **Side tilt angle** un **Max tilt**. Instruments tiek sagāzts no radiālā virziena par šiem leņķiem; **Max tilt** ir konuss, kuru sagāšana drīkst aizņemt, un tas neko citu neierobežo. Darbgaldā ar divām griešanās asīm abas pārvietojas, lai noturētu sagāzumu. Darbgaldā ar vienu griešanās asi (4 asu galds) apsteidzes leņķis pagriež instrumentu ap šo asi, sagāžot to uz to pusi, uz kuru katrs gājiens griežas ap asi; gājiens, kas iet gar asi vai griežas abos virzienos (S veida vadlīnija), ģenerēšanas laikā tiek noraidīts, to nosaucot, un tāpat arī sānu sagāšana, kas sagāž instrumentu griešanās ass virzienā. Virpošanas-frēzēšanas darbgaldā, kura vienīgā griešanās ass ir vārpstas C ass, C ieraksts notur dzīto instrumentu tā radiālajā pozīcijā, tāpēc jebkura sagāšana ģenerēšanas laikā tiek noraidīta, to nosaucot. Instruments ieņem gājiena sagāzto stāvokli gaisā, virs detaļas, un iegremdēšanu veic šajā stāvoklī.
- **Shift the tool**: rinda **Lateral shift**. Instruments paliek vertikāls, radiālajā virzienā, un lode atrodas šādā attālumā sānis no ass, tāpēc griež tās sāns, nevis gals: pozitīva vērtība ir priekšpuse (darbgalda -Y, A asij, kas griežas ap +X), negatīva vērtība ir aizmugure. Augstumi joprojām ir radiālā daļa. Nobīdei vajadzīga norādīta ass (pašas operācijas vai darbgalda griešanās ass); ar pielāgotu asi tā tiek noraidīta, jo pielāgotai asij nav priekšpuses un aizmugures. Nobīde, kas ir pārāk liela, lai lode sasniegtu detaļu, tiek noraidīta, to nosaucot.

Metodes maiņa nolaižamajā sarakstā nemaina nevienu vērtību: vecā metode paliek programmā, līdz iestatāt kādu jaunās metodes vērtību, un tad vecā tiek atlikta malā. **Off** iestata abas metodes uz 0; kamēr lapa paliek pie šīs operācijas, atkārtota metodes izvēle atjauno tās vērtības. Projekts, kurā norādīta gan sagāšana, gan nobīde (saglabāts, pirms tās viena otru izslēdza, vai iestatīts caur MCP), rāda izvēli kā labojamu, ar atvērtām abu metožu rindām, un ģenerēšana to noraida: "Rotary Flow: lead/side tilt and shift both set; pick one" (iestatīta gan sagāšana, gan nobīde; izvēlieties vienu). Iestatiet vienu no tām uz 0 vai izvēlieties paturamo metodi.

**Instruments.** Instruments ar lodveida galu, plakana gala frēze vai gala frēze ar noapaļotiem stūriem. Pēdējās divas seko lodveida instrumenta plūsmas darba gājieniem: katrs punkts tiek pārbīdīts uz āru gar instrumenta asi, līdz īstais griezējinstruments balstās uz detaļas. Uz plakanas skaldnes instruments stāv perpendikulāri plaknei, tāpat kā lodveida instrumenta pozā, un šķērso to vienā kustībā.

> Programmu ar plakanu gala frēzi vai gala frēzi ar noapaļotiem stūriem **vēl nevar izvadīt ar postprocesoru**. Pārbaude atrod īstās frēzes nevēlamu iegriešanos detaļā, taču nenomēra sagataves materiālu, ko frēze atstāj, tāpēc izvade ar postprocesoru tiek atteikta. Detaļai, kuru vēlaties griezt, izmantojiet instrumentu ar lodveida galu.

Ar šiem diviem instrumentiem operācija atsaka, ziņojumā nosaucot iemeslu:

- atstājamu uzlaidi;
- pielikšanas dziļums;
- darba gājiena pievirzīšanas vai atvirzīšanas kustība: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- apsteidzes vai atpalikšanas leņķi;
- sānu nobīdi;
- savienošanas stili **Spiral** un **Spiral lap** (izmantojiet **Lift**).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Clearance radius (drošības rādiuss) | 25 virs sagataves augšas, tiek lasīts kā lodes centra rādiuss ap asi; tas tiek parādīts kā [cilindrs](#height-cylinders-of-the-rotary-kinds) |
| Augstumi | Atvirzīšanas rādiuss | izslēgts: savienojošās kustības notiek drošajā rādiusā |
| Gājieni | Griešanās ass | atbilst darbgaldam |
| Gājieni | Netuvināt griešanu instrumenta galam | Off: lode atrodas virs ass |
| Gājieni | Galapstrādei atstātais materiāls | 0: lode iet pa detaļu |
| Gājieni | Pielikšanas dziļums (radiāli) | Viens gājiens: viss dziļums vienā līmenī (sk. [Pielikšanas dziļums operācijā Rotary Flow](#stepdown-on-rotary-flow)) |
| Gājieni | Maks. gājienu skaits | Bez ierobežojuma; tiek rādīts, kad iestatīts pielikšanas dziļums |
| Gājieni | Sānu pielikšana (stepover) | Auto: pēc grēdiņu likuma; norādīta vērtība ir attālums starp gājieniem joslas ārējā rādiusā |
| Gājieni | Savienojuma veids | Lift |
| Gājieni | Apsteidze / sānu sagāšana / maks. sagāšana (Tilt) | 0 / 0 / 90 |
| Gājieni | Sānu nobīde (Shift) | 0 |
| Gājieni | Grēdiņas augstums (cusp height) | 0.05: pieļaujamais grēdiņu augstums starp gājieniem |
| Lead in / Lead out | Tangenciāla ieeja/izeja | izslēgts: radiāla iegremdēšana katrā gājienā un radiāla pacelšanās no tā; ieslēgts: rādiuss mm (2, kad aktivizēts) |
| Padeves | Padeve / iegremdēšanas padeve / līdzfrēzēšana (vienvirziena frēzēšana) | 1200 / 300 / ieslēgts |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Atstājamais materiāls rotācijas operāciju veidos ar lodveida frēzi

**Stock to leave** cilnē Passes (mm, pēc noklusējuma 0) atstāj uz detaļas materiālu vēlākam gājienam. Tas ir vienāds operācijās Rotary Flow, Rotary Guided un Rotary Parallel. Lodes centrs atrodas par tik tālāk no detaļas virsmas normāles virzienā: operācija plāno uz detaļas lodi ar rādiusu `r + stock to leave`. Apstāšanās pie stāvajiem galiem, apstāšanās pie tievajiem galiem un lodes noietā tilpuma aizsargpārbaudes tiek aprēķinātas šai lielākajai lodei, tāpēc katra kustība saglabā uzlaidi. NC programma joprojām norāda īstās lodes galu.

- Izmantojiet to, lai ar lielu lodveida frēzi veiktu rupjapstrādi vai pusgludo apstrādi, un pēc tam veiciet galapstrādi ar tā paša veida operāciju un mazāku lodveida frēzi ar vērtību 0.
- Verify vērtē programmu pret detaļu, kas palielināta par uzlaidi. Uzlaide netiek uzrādīta kā atlikušais materiāls. Ja lode iegriežas uzlaidē, tā ir nevēlama iegriešanās detaļā. Grēdiņas augstums starp gājieniem tiek mērīts īstajai lodei uz palielinātās virsmas, tāpēc grēdiņa ir tāda, kādu atstāj īstā lode.
- Sānu pielikšanas robeža ir īstās lodes robeža. Sānu pielikšana, kas īstajai lodei ir pārāk liela ar vērtību 0, tiek noraidīta arī ar uzlaidi.
- 0 dod tādu pašu programmu kā iepriekš, un projekta fails šo atslēgu neieraksta.
- Negatīva vērtība tiek noraidīta, kad to lietojat vai atverat failu. Tik liela vērtība, ka palielinātajai lodei nav galīga izmēra, tiek noraidīta, kad veicat ģenerēšanu.
- Piezīmēs ir norādīta uzlaide.
- Drošais un atvirzīšanas rādiuss ir lodes centra rādiusi, tāpēc tie nemainās. Operācijā Rotary Parallel tie ir instrumenta gala rādiusi: ātrās pārvietošanas un savienojošās kustības tad atrodas par uzlaidi tālāk uz āru.
- Operācijā Rotary Parallel norādīta radiālā josla ierobežo griešanu: gājieni ar uzlaidi paliek starp norādītajiem Top R un Bottom R. Ja gājiens nevar palikt joslā, operācija tiek noraidīta un kustība tiek nosaukta. Operācijā Rotary Guided josla ir dota lodes centra rādiusos, tāpēc uzlaide to nemaina.
- Nākamā operācija tiek vērtēta pret deklarēto sagatavi, nevis pret sagatavi, ko atstāja gājiens ar uzlaidi. Tas ir droši, taču nākamā operācija var ziņot par savienojošo kustību vai turētāju sagataves materiālā, kas jau ir noņemts.

<a id="stepdown-on-rotary-flow"></a>

### Pielikšanas dziļums operācijā Rotary Flow

**Stepdown (radial)** cilnē Passes (mm, pēc noklusējuma tukšs) veic joslas rupjapstrādi pa līmeņiem ar to pašu plūsmas rakstu, ar kādu veic tās galapstrādi. Katrs līmenis ir galapstrādes raksts, kas tiek noturēts ārpus cilindra ap griešanās asi:

- Pirmā līmeņa cilindrs ir par vienu pielikšanas dziļumu uz iekšu no uzstādījuma sagataves ārējā rādiusa. Katrs nākamais līmenis ir vēl par vienu pielikšanas dziļumu dziļāk uz iekšu. Pēdējais līmenis ir pats galapstrādes raksts ar pašas operācijas **Stock to leave** vērtību (vai uz detaļas, ja tā ir 0).
- Kur detaļa atrodas līmeņa cilindra iekšpusē, šis līmenis iet pa cilindru. Kur detaļa izvirzās ārpus tā, līmenis iet pa detaļu. Tāpēc nevienā pozīcijā neviens līmenis negriež vairāk par vienu pielikšanas dziļumu zem iepriekšējā līmeņa, mērot radiāli. Tas ir spēkā gan rievā, kas ir pārāk šaura augšējiem līmeņiem, gan atklātā diametrā.
- Katrs līmenis tiek pārbaudīts pret detaļu, kas palielināta par atstājamo materiālu, pēc tā paša likuma kā Stock to leave. Verify noņem sagataves materiālu kustību pa kustībai, tāpēc katra līmeņa kāts un turētājs tiek pārbaudīti pret sagatavi, ko atstājuši iepriekšējie līmeņi.
- **Kustības tukšā gaisā tiek izlaistas.** Kustība, kurā viss instruments paliek ārpus sagataves, netiek veikta ar padevi. Arī kustība, kuru augstāks līmenis jau ir izgriezis, netiek atkārtoti veikta ar padevi. Ar savienojuma veidu **Lift** gājiens tiek griezts posmos, kuros tiešām notiek griešana. Starp diviem posmiem instruments atvirzās uz savienojumu cilindru, notiek pagriešana vajadzīgajā leņķī un iegremdēšana, tāpat kā starp diviem gājieniem. Līmenis, kas neko negriež, tiek atmests.
  - Sagatave tiek nolasīta ap asi, pozīciju pa pozīcijai: pakāpjveida stienis vai stienis, kurā iepriekšēja rupjapstrāde atstājusi rievu vai plakanumu, tiek nolasīts tāds, kāds tas ir, nevis kā to aptverošais cilindrs. Katra sagataves režģa fasete tiek ņemta vērā pēc tās vistālāk uz āru esošā stūra, jo apaļa stieņa režģis ir hordu daudzstūris un īstais stienis sniedzas līdz stūriem. Tāpēc taisnstūra vai sešstūra sagataves plakanās malas visā to platumā tiek ņemtas vērā pēc to stūriem.
  - Pārbaude nolasa visu instrumentu visas kustības garumā: lodi, asmeņus, kātu un turētāju (tā, kā tos norāda instrumentu bibliotēka; neko virs turētāja). Ar apsteidzes leņķi vai sānu sagāzumu instruments ir noliekts no radiālā virziena, un kustība pāri zemai pakāpei tomēr var ievadīt asmeņus vai kātu blakus esošā augstā pakāpē. Šāda kustība tiek griezta.
  - Bez apsteidzes leņķa un bez sānu sagāzuma kustība tiek uzskatīta par augstāk esošā līmeņa paša kustību, ja abi tās lodes centri atrodas ārpus tā līmeņa cilindra. Ar apsteidzes leņķi vai sānu sagāzumu instrumenta poza ir atkarīga no kustības virziena, tāpēc kustība tiek uzskatīta par augstāk esošā līmeņa paša kustību tikai tad, ja kāds augstāks līmenis ir veicis tieši tādu pašu kustību: ar tiem pašiem instrumenta galapunktiem un tām pašām instrumenta pozām.
  - Sagataves režģim jābūt slēgtam. Ja tas nav slēgts, pielikšanas dziļuma aprēķins nolasa ap to apvilktu cilindru, un Notes to norāda.
  - Arī tas, ko noņēmušas tā paša uzstādījuma agrākās frēzēšanas operācijas, ir tukša telpa: indeksēta rupjapstrāde (3+2 apstrāde), rupjapstrāde ar griešanās asi vai 3 asu rupjapstrāde ar monolītu gala frēzi, gala frēzi ar noapaļotiem stūriem vai frēzi ar lodveida galu. Notes norāda, cik operācijas ir nolasītas. Tiek ieskaitīts tikai tas, ko šie instrumenti noteikti nogriež, dažas milimetra simtdaļas uz iekšu no to trajektorijām. Šaubu gadījumā kustība tiek griezta.
  - Instrumentu nolasa pēc tā skaitliskajiem datiem (diametrs, stūra rādiuss, darba garums), nevis pēc uzzīmētas frēzes formas.
  - Netiek nolasīti urbumu cikli, virpošana, frēzes ar maināmām plāksnītēm, apspiestas operācijas, masīva mapes elementi un trajektorijas ar kompensāciju vadības sistēmā. Netiek nolasīta arī operācija, kas vēl nav ģenerēta. Pielikšanas dziļums masīva mapē nenolasa nevienu agrāku operāciju.
  - Netiek nolasīts nekas, ja programma ļauj vadības sistēmai nogludināt vai sapludināt trajektoriju: **Smoothing** ir ieslēgts aktīvā uzstādījuma vai paša pielikšanas dziļuma uzstādījuma postprocesora opcijās (neatkarīgi no agrākās operācijas veida); Fanuc ar AI contour control; LinuxCNC ar G64 P trajektorijas vadību (tā noklusējuma režīms); Tormach PathPilot, Mach3, Mach4 un TinyG, kuru programmas galvenē vienmēr tiek rakstīts G64; postprocesora skripta fails, šeit nenosaukts postprocesors vai komplektā iekļauta postprocesora rediģēta kopija. Lai pielikšanas dziļuma aprēķins nolasītu agrākos griezumus, izmantojiet LinuxCNC ar G61 trajektorijas vadību vai postprocesoru, kas neraksta nevienu sapludināšanas vārdu.
  - Postprocesors vai postprocesora opcijas, kas izvēlētas tikai izvades brīdī (skripta `cam.post` vai `--cps` un `--post-option` komandrindā), tiek pārbaudītas tajā brīdī. Ja tās sapludina trajektoriju un pielikšanas dziļuma aprēķins ir nolasījis agrākus griezumus, izvade ar postprocesoru tiek noraidīta, un paziņojumā ir nosaukts šis pielikšanas dziļums. Izvēlieties uzstādījumam šo postprocesoru un šīs opcijas un ģenerējiet pielikšanas dziļumu vēlreiz: tad tas griež arī šo tukšo telpu.
  - Netiek nolasīts nekas, kas griezts pirms zondēšanas, kura iestata darba koordinātu sistēmas nulles punktu: zondēšana pārbīda koordinātu sistēmu. Apspiesta zondēšana netiek izvadīta ar postprocesoru un neko nepārbīda.
  - Tiek pieņemts, ka instrumenta garuma un nodiluma korekcijas, kā arī nogludināšanu, ko vadības sistēma veic pēc saviem iestatījumiem, ir iestatījis operators, tāpat kā visām citām operācijām. Vadības sistēmā, kas nogludina pēc noklusējuma (piemēram, Haas ar pēc noklusējuma ieslēgtu G187 vai Fanuc, kura AI contour control iestata ar parametru), izslēdziet to vai neizmantojiet pielikšanas dziļumu pēc agrākām operācijām.
  - Tukša telpa, kas ir dziļāk, nekā var aizsniegt lodes asmeņi, netiek izlaista.
  - Ja agrāka operācija mainās, tiek pārvietota programmā vai apspiesta vai ja mainās postprocesors, tā opcijas vai **Smoothing**, pielikšanas dziļums kļūst novecojis: ģenerējiet to vēlreiz.
  - Ja agrākās operācijas nav atstājušas neko griežamu, pielikšanas dziļums tiek plānots tā, it kā tās neko nebūtu nogriezušas, un Notes to norāda.
- Savienojošās kustības cilindrs un drošā attāluma cilindrs vajadzības gadījumā tiek palielināti, lai lode neskartu sagatavi. Notes norāda, kad tie ir palielināti.
- **Max passes** ierobežo līmeņu skaitu. Sagatave, kurai vajag vairāk līmeņu, tiek noraidīta, un tā nekad netiek griezta mazākā līmeņu skaitā. Šo ierobežojumu var iestatīt tikai kopā ar pielikšanas dziļumu: atgriežot pielikšanas dziļumu uz vienu darba gājienu, šis ierobežojums tiek notīrīts.
- Notes norāda pielikšanas dziļumu, līmeņus un to cilindrus, katrā līmenī izlaistās kustības un visus atmestos līmeņus.
- Tukšs lauks dod tādu pašu programmu kā iepriekš, un projekta failā šīs atslēgas netiek ierakstītas. Izmantojot MCP, iestatiet `stepdown` un `max_passes` `add_operation` vai `edit_operation` sadaļā `params`.
- **Ar spirālveida savienojuma stilu** katrs līmenis ir visa spirāle, kas tiek turēta ārpus līmeņa cilindra, un līmeņa iekšienē instruments netiek pacelts. Pēdējais līmenis ir pati galapstrādes spirāle. Starp diviem līmeņiem instruments atiet uz drošā attāluma cilindru, tiek pagriezts vajadzīgajā leņķī un veic iegremdēšanu ar iegremdēšanas padevi.
  - Tukša telpa tiek izlaista tikai pirms līmeņa pirmā griezuma un pēc tā pēdējā griezuma. Starp tiem instruments paliek lejā ar griešanas padevi, arī tur, kur augstāk esošais līmenis šo vietu jau ir pabeidzis. Notes norāda, cik katra līmeņa kustību un cik milimetru tiek veikti ar padevi, lai gan sagataves materiāla tur vairs nav.
  - **Lift** izlaiž šo tukšo telpu, bet katrā pārtraukumā veic instrumenta atvirzīšanu un iegremdēšanu. Apaļstienim apaļā sagatavē izlaižamā ir maz vai nav nemaz, un ar spirāli programma ir īsāka. Ovālai detaļai vai detaļai ar plakni apaļā sagatavē dziļie līmeņi griež tikai daļu no katra apgrieziena, un atlikušo daļu spirāle iziet ar padevi.
  - Visi līmeņi griež griešanās asi vienā virzienā, tāpēc ass leņķis no līmeņa uz līmeni turpina pieaugt.
  - Kur spirāle radiāli iet lejup gar sienu, piemēram, gredzenveida rievā, katrs līmenis tajā pašā vietā ieiet dziļāk nekā augstāk esošais, un dziļāk esoša lode aptver platāku leņķi. Tur lodes sāns plānā materiāla strēmelē gar sienu var saskarties ar vairāk nekā viena pielikšanas dziļuma sagataves materiālu, un lodes serde – ar nedaudz vairāk nekā vienu pielikšanas dziļumu. 3 mm rievā, kas griezta ar 2.5 mm lodi un 1 mm pielikšanas dziļumu, mēs ar **Spiral** izmērījām līdz 1.06 mm serdē un 2.56 mm sānā, bet ar **Spiral lap** – 1.13 mm un 2.68 mm. Katrs līmenis, kas šādi iet lejup, rada brīdinājumu: operācijai parādās **Review**, tās lapa un Issues saraksts nosauc līmeni, un izvade ar postprocesoru netiek aizturēta. Brīdinājums nolasa tikai instrumenta trajektoriju, nevis sagatavi līdzās lejupejošajai kustībai, tāpēc tas ir piesardzīgs: tas var nosaukt līmeni, kura sāns nepārsniedz vienu pielikšanas dziļumu. Izmantojiet **Lift**, ja šī slodze ir svarīga: tā darba gājieni šādi neiet lejup.
- Pielikšanas dziļumam ir vajadzīga uzstādījuma sagatave. Pielikšanas dziļums, kas nav lielāks par 0, Max passes vērtība, kas mazāka par 1, vai Max passes bez pielikšanas dziļuma tiek noraidīti brīdī, kad piemērojat šo iestatījumu vai atverat failu.

**Pielikšanas dziļuma ierobežojumi.**

- Līmeņi griež tikai joslu. Sagataves materiāls blakus joslai, kas neaptver visu detaļu, paliek pilnā augstumā. Dziļa līmeņa kāts vai turētājs var atdurties pret šo sienu. Tad Verify ziņo par kāta vai turētāja triecienu un bloķē izvadi ar postprocesoru. Izmantojiet joslu, kas nosedz sagatavi, instrumentu ar garāku skaidrievu vai vispirms veiciet pārējā materiāla rupjapstrādi.
- Pielikšanas dziļums ierobežo katra līmeņa radiālo dziļumu. Uz sienas, kas ir slīpa šķērsām darba gājienam, lode griež arī sāniski, kā jebkurā galapstrādes darba gājienā. Griešanas slodze netiek pārbaudīta.
- Apsteidzes leņķis vai sānu sagāzums, ko galapstrādes darba gājienā nevar pierādīt kā drošu, tiek noraidīts katrā līmenī, un paziņojumā tas ir nosaukts.

**Link style.** **Lift**, noklusējuma stils, pēc katra darba gājiena atvirza instrumentu uz savienojošās kustības cilindru un pārvirza to par sānu pielikšanu. **Spiral** patur instrumentu griezumā. Pilnā joslā, kur abas malas ir slēgtas cilpas, kas satiekas sānu pielikšanas robežās, josla ir viena nepārtraukta spirāle: tā ieiet pie pirmās malas, griežas tikai vienā virzienā, ar katru apgriezienu pavirzās par vienu sānu pielikšanu un iziet pie otrās malas. Nav ne šuves, ne savienojošās kustības, ne apiešanas pa garāko ceļu apkārt, tāpēc pie šuves nepaliek neapgriezta šaura strēmele. Atvērtu malu pārim **Spiral** katrā aplī ar slīpu pāreju šķērso joslas virsmu par vienu sānu pielikšanu; kur virsma neļauj pierādīt, ka šī šķērsošana ir droša, tās vietā ir **Lift** pārlēciens. **Spiral lap** saglabā šo apļa un slīpās pārejas shēmu arī pilnā joslā. Ja josla griežas uz C ass, kuras ass gājiens ir ierobežots, abi spirāles stili tiek noraidīti, un paziņojumā tie ir nosaukti: tiem nav atvirzīšanas savienojošās kustības, kurā attīt C asi. Tur izmantojiet **Lift** vai darbgaldu, kura C ass griežas bez ierobežojuma.

**Tangential lead.** Cilnē Lead in / Lead out ir tāda pati pievirzīšanas/atvirzīšanas kustība kā Rotary Guided. Kad pievirzīšanas/atvirzīšanas kustība ir ieslēgta, instruments vairs neveic iegremdēšanu taisni lejup katra gājiena sākumā un neatceļas taisni augšup tā beigās, kur šādas pēdas paliktu uz gatavās joslas. Tas pieiet pa norādītā rādiusa pusloku, kas sastopas ar gājienu, virzoties tā virzienā, un aiziet pa spoguļsimetrisku pusloku. Aplis atrodas plaknē, ko veido gājiens un radiālā taisne no ass, un instruments tā laikā saglabā savu orientāciju: pievirzīšanas/atvirzīšanas kustības laikā rotācijas ass negriežas. Ja ir apsteidzes vai atpalikuma leņķis vai sānu nobīde, pievirzīšanas/atvirzīšanas kustība saglabā arī šo orientāciju. Pievirzīšanas/atvirzīšanas kustība tiek izmantota visur, kur instruments paceļas: uz pirmā gājiena, starp gājieniem ar **Lift** savienojumu, starp joslām un no pēdējā gājiena. **Spiral** savienojumam, kas paliek griezumā, pievirzīšanas/atvirzīšanas kustības nav: spirālei ir viena pievirzīšanas kustība uz to un viena atvirzīšanas kustība no tās. Ja **Spiral** savienojuma vietā tiek izmantots **Lift** pārlēciens, pievirzīšanas/atvirzīšanas kustība ir šim pārlēcienam. Katra pievirzīšanas/atvirzīšanas kustība pirms ierakstīšanas tiek pārbaudīta tāpat kā Rotary Guided kustības: tai jāpaliek zem atvirzīšanas rādiusa (vai drošības rādiusa), un neviena instrumenta daļa - lode, skaidrieva, kāts un turētājs, katrs ar savu diametru un ar savu plakano galu - nedrīkst skart detaļu nevienā vietā iegremdēšanas vai pacelšanas laikā, puslokā vai sagāzta instrumenta pagriezienā gaisā. Pievirzīšanas/atvirzīšanas kustības tiek pārbaudītas pret modeli, nevis pret sagatavi. Ja pievirzīšanas/atvirzīšanas kustība neiztur pārbaudi, tā tiek izlaista: šis gājiens saglabā savu iegremdēšanu vai pacelšanu, un piezīmēs ir nosaukts gājiens (1. joslas 3. gājiens) un iemesls. Pēdējā piezīmē ir saskaitītas ierakstītās pievirzīšanas/atvirzīšanas kustības. Rādiuss, kas nav lielāks par 0, tiek noraidīts, un paziņojumā tas ir nosaukts. Pievirzīšanas/atvirzīšanas kustību pagaidām nevar apvienot ar **Stepdown** vai **Stock to leave**, kas lielāks par 0: katrs no tiem tiek noraidīts, un paziņojumā tas ir nosaukts ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), jo līmeņa pievirzīšanas/atvirzīšanas kustība vēl netiek pārbaudīta pret sagataves materiālu, ko atstāj iepriekšējais līmenis virs tā, un pievirzīšanas/atvirzīšanas kustība ar uzlaidi vēl nav pilnībā pārbaudīta visā operācijā. Šiem gājieniem izslēdziet pievirzīšanas/atvirzīšanas kustību.

**Biežākie atteikumi:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band"; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface"; "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it"; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (plakana gala frēze vai gala frēze ar noapaļotiem stūriem uz detaļas, kas pagriežas ap Y, kur instrumenta pagrieziens liktu `B` pāriet pāri 180 grādiem); "Rotary Flow: a stepdown needs the setup's stock ..."; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty".

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Piemēri**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Skats uz gājieniem, kas iet visā virpota stieņa garumā, katrs izliekts tāpat kā izvēlētā vadošā šķautne, kas to virza.](../../../operation-paths.svg#RotaryGuided)

**Paredzēts:** savērptas vai rievotas detaļas galapstrādei nepārtrauktā 4 asu rotācijas apstrādē, piemēram, spirālurbja sagatavei, savērptam stienim vai skrūvei ar mainīgu vītnes gājienu, ar gājieniem, kas iet visā detaļas garumā. Katrs gājiens seko izvēlēto vadlīniju vērpumam, tāpēc instruments griež gar rievām, nevis šķērsām tām. Izvēlieties to, ja Rotary Parallel taisnie gājieni šķērso vērpumu sliktā leņķī vai ja vērpuma virziens gar detaļu mainās.

**Izvēle:** viena vai vairākas šķautņu ķēdes cilnē Geometry: vadlīnijas. Vadlīnija ir šķautne, kas iet gar detaļu vienā virzienā pa asi, tajā virzienā, kurā iet gājieni: rievas šķautne, locījuma līnija vai šuve gar stieni. Neizvēlieties gala cilpu vai apmali, kas iet apkārt detaļai. Rotary Flow tās izmanto kā savas joslas malas, bet vadlīnija tāda nevar būt: tā pagriežas atpakaļ pa asi, un Rotary Guided to noraida, paziņojumā to nosaucot. To pasaka cilnes Geometry grupas Selection pirmā rinda, un tās uznirstošais padoms sniedz pilnu noteikumu.

Ķēdes, kurām ir kopīgs gals, savienojas vienā vadlīnijā, un cilne Geometry tās nosauc par **Guide 1**, **Guide 2** un tā tālāk: Ctrl+klikšķis (Cmd+klikšķis operētājsistēmā macOS) pievieno nākamo šuves posmu. Skaldne vai punkts tiek noraidīts. STEP modeļa tangenciālu šuvi (kur noapaļojums saskaras ar sienu) var izvēlēties tikai tad, ja modelim ir sava B-rep skaldņu tabula. Ja šuve neizgaismojas, importējiet modeli vēlreiz.

**Vadlīnijas virza, bet neierobežo.** Atšķirībā no Rotary Flow vadlīnijas neiezīmē apgabala malas. Gājieni pārklāj visu detaļu visapkārt un no viena gala līdz otram pa asi. Starp divām vadlīnijām katra gājiena vērpums pakāpeniski pāriet no vienas vadlīnijas uz nākamo. Lai apstrādātu tikai daļu no garuma, norādiet **Axial window**.

- Katrs gājiens iet vienā virzienā pa asi un griež līdzfrēzēšanā (vai pretfrēzēšanā) vienādi. Starp gājieniem instruments paceļas līdz atvirzīšanas rādiusam (vai drošības rādiusam) un atgriežas sākuma pusē.
- Kur vērpuma virziens mainās, gājieni tam seko, un A ass tur maina griešanās virzienu; piezīmēs ir norādīts, kurā pozīcijā.
- Vadlīnija, kas pagriežas atpakaļ pa asi (piemēram, gala cilpa), tiek noraidīta, un paziņojumā tā ir nosaukta: gājiens nevar tai sekot no gala līdz galam. Tiek noraidīta arī vadlīnija, kas pa asi ir īsāka par vienu lodes diametru (asij perpendikulāra gala apmale pa asi neaptver neko). Abos atteikumos ir pateikts, ko izvēlēties tā vietā.

**Rotation axis.** Tāpat kā Rotary Flow: pašas operācijas norādītā ass, citādi darbgalda rotācijas ass caur darba koordinātu sistēmas nulles punktu, citādi modelim pielāgotā ass. **Lateral shift** nepieciešama norādīta ass.

**Keep the cut off the tool's tip.** Tā pati rinda, kas [Rotary Flow](#rotary-flow), ar izslēgtu **Tilt the tool**: šim veidam instrumenta sagāšanas vēl nav, un projektā norādīta apsteidze vai sānu sagāzums tiek noraidīts ģenerēšanas laikā (tad izvēlē redzams Tilt ar atvērtām rindām, lai tās varētu iestatīt uz 0). **Shift the tool** atver **Lateral shift**.

**Do not touch.** Cilnē Geometry sadaļā **Boundary** izvēlieties **Pick protected**, izvēlieties skaldnes vai šķautņu ķēdes, no kurām instrumentam jāturas pa gabalu (gatava skaldne, bāzes skaldne, iespīlētais gals), izvēlieties **Done**, iestatiet **Clearance** un nospiediet **Apply**. Gājiens, kas pietuvinātu lodi, rievoto daļu vai kātu aizsargātam elementam tuvāk par drošo atstarpi, apstājas pirms tā, paceļas līdz atvirzīšanas rādiusam un sākas atkal aiz tā. Piezīmēs ir nosaukts katrs aizsargātais elements un tas, cik posmu pie tā apstājās. Tiek pārbaudīts arī savienojums pāri elementam: ja atvirzīšanas rādiuss ir tik mazs, ka pacelšana, pārvietošanās pāri vai iegremdēšana pietuvojas tuvāk par drošo atstarpi, operācija tiek noraidīta ar "raise the retract"; palieliniet **Retract** (un **Clearance**) vai samaziniet drošo atstarpi. Pēc tam katra kustība tiek pārbaudīta pret aizsargātajiem elementiem ar visu instrumentu, ieskaitot turētāju; kustība, kas joprojām ir pārāk tuvu, tiek noraidīta, paziņojumā to nosaucot, un to nevar izvadīt caur postprocesoru. Rotācijas ass un vadlīnijas joprojām tiek nolasītas no visa modeļa. Ar **Stock to leave** instruments no aizsargātā elementa turas drošās atstarpes un galapstrādei atstātā materiāla summas attālumā, tāpat kā citos veidos. Rotary Parallel darbojas tāpat.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Clearance radius (drošības rādiuss) | 25 virs sagataves augšas, tiek lasīts kā lodes centra rādiuss ap asi; tas tiek parādīts kā [cilindrs](#height-cylinders-of-the-rotary-kinds) |
| Augstumi | Atvirzīšanas rādiuss | izslēgts: savienojošās kustības notiek drošajā rādiusā |
| Gājieni | Griešanās ass | atbilst darbgaldam |
| Gājieni | Netuvināt griešanu instrumenta galam | Off; Shift the tool atver **Lateral shift** (0). Tilt the tool nevar izvēlēties: šim veidam instrumenta sagāšanas vēl nav |
| Gājieni | Galapstrādei atstātais materiāls | 0: lode slīd pa detaļu (kā [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Gājieni | Pielikšanas dziļums (radiāli) | Viens gājiens: viss dziļums vienā līmenī (sk. [Pielikšanas dziļums operācijā Rotary Guided](#stepdown-on-rotary-guided)) |
| Gājieni | Maks. gājienu skaits | Bez ierobežojuma; tiek rādīts, kad iestatīts pielikšanas dziļums |
| Gājieni | Sānu pielikšana (stepover) | Auto: pēc grēdiņu augstuma likuma; norādīta vērtība ir lielākais attālums starp blakus gājienu lodes centriem katrā pozīcijā (gājieni ir izvietoti nevienmērīgi) |
| Gājieni | Grēdiņas augstums (cusp height) | 0.05: pieļaujamais grēdiņu augstums starp gājieniem |
| Gājieni | Aksiālais logs | izslēgts: visa detaļa pa asi; no un līdz (mm) pa asi no darba koordinātu sistēmas nulles punkta sākumpunkta |
| Lead in / Lead out | Tangenciāla ieeja/izeja | izslēgts: radiāla iegremdēšana katrā gājienā un radiāla pacelšanās no tā; ieslēgts: rādiuss mm (2, kad aktivizēts) |
| Padeves | Padeve / iegremdēšanas padeve / līdzfrēzēšana (vienvirziena frēzēšana) | 1200 / 300 / ieslēgts |

**Instruments.** Instruments ar lodveida galu, plakangala gala frēze vai instruments ar noapaļotiem stūriem. Plakangala gala frēze un gala frēze ar noapaļotiem stūriem seko lodveida instrumenta gājieniem, katru punktu pārbīdot uz āru pa tā radiālo taisni, līdz īstais griezējinstruments (tā plakanā gala virsma, apmale vai stūris) balstās uz detaļas. Katra kustība starp diviem šādiem punktiem tiek pārbaudīta ar īsto griezējinstrumentu un vajadzības gadījumā sadalīta īsākos gabalos. Kur gājiens šķērso plakanu laukumu ar nekustīgu rotācijas asi, uz vienas taisnes esošie gabali tiek atkal savienoti, tā ka gājiens paliek viena gara kustība. Instruments ar noapaļotiem stūriem, kura rievotās daļas garums ir mazāks par stūra rādiusu, tiek noraidīts, un paziņojumā tas ir nosaukts: pārbaude nespēj nolasīt šāda instrumenta stūri gājienā, kas griežas.

> Programmu ar plakanu gala frēzi vai gala frēzi ar noapaļotiem stūriem **vēl nevar izvadīt ar postprocesoru**. Pārbaude atrod īstās frēzes nevēlamu iegriešanos detaļā, taču nenomēra sagataves materiālu, ko frēze atstāj, tāpēc izvade ar postprocesoru tiek atteikta. Detaļai, kuru vēlaties griezt, izmantojiet instrumentu ar lodveida galu.

Ar plakanu gala frēzi vai instrumentu ar noapaļotiem stūriem operācija noraida tālāk minēto, ziņojumā to nosaucot:

- sānu nobīdi;
- atstājamu uzlaidi;
- pielikšanas dziļumu vai maksimālo gājienu skaitu;
- tangenciālo pieeju un atiešanu;
- **Do not touch** elementus;
- sagatavi, kas turpinās aiz kāda modeļa gala, ja vien aksiālais logs nebeidzas pirms šī gala vismaz attālumā, kas vienāds ar instrumenta diametru plus pielaidi;
- sagāšanas leņķi uz priekšu vai uz sāniem (šajā veidā to noraida visiem instrumentiem).

Instruments stāv uz radiālās līnijas no ass. Sagāšana uz priekšu un uz sāniem šajā veidā vēl nav pieejama; projektu, kurā tās norādītas, noraida, ziņojumā tās nosaucot, un cilne Passes tad parāda abus leņķus, lai jūs varētu iestatīt tos uz 0.

**Tangential lead.** Kad pievirzīšanas/atvirzīšanas kustība ir ieslēgta, instruments vairs neiegremdējas taisni lejup katra gājiena sākumā un nepaceļas taisni augšup tā beigās, kur šīs pēdas paliktu uz gatavās virsmas. Tas ieiet pa norādītā rādiusa pusloku, kas pieslēdzas gājienam, virzoties tā virzienā, un iziet pa spoguļattēla pusloku. Loks atrodas plaknē, ko veido gājiens un radiālā līnija no ass, tāpēc tas paceļas no detaļas tāpat kā iegremdēšanas kustība, un instruments tajā saglabā savu pozu: rotācijas ass pievirzīšanas/atvirzīšanas kustības laikā negriežas. Pievirzīšanas/atvirzīšanas kustību izmanto visur, kur instruments paceļas: pirmajā gājienā ieejot, starp gājieniem, vietās, kur gaisa sprauga sadala gājienu, un no pēdējā gājiena izejot. Katru pievirzīšanas/atvirzīšanas kustību pārbauda, pirms to ieraksta: tai jāpaliek zem atvirzīšanas rādiusa (vai drošības rādiusa), un neviena instrumenta daļa - lode, skaidrieva, kāts un turētājs, katrs ar savu diametru un savu plakano galu, palielināts uz visām pusēm par galapstrādei atstāto materiālu (arī tā plakanais gals) - nedrīkst pieskarties detaļai nevienā iegremdēšanas vai pacelšanas vietā, puslokā vai sagāzta instrumenta pagriezienā gaisā. Pievirzīšanas/atvirzīšanas kustības pārbauda pret modeli, nevis pret sagatavi: pievirzīšanas kustība spraugā, kur vēl ir sagatave, ar padevi iet tai cauri, tāpat kā to darītu iegremdēšana. Pievirzīšanas/atvirzīšanas kustību, kas neiztur pārbaudi, izlaiž: šis gājiens saglabā savu iegremdēšanu vai pacelšanu, un piezīmēs ir nosaukts gājiens un iemesls. Pēdējā piezīmē norādīts ierakstīto pievirzīšanas/atvirzīšanas kustību skaits. Rādiusu, kas nav lielāks par 0, noraida, ziņojumā to nosaucot.

<a id="stepdown-on-rotary-guided"></a>

### Pielikšanas dziļums operācijā Rotary Guided

**Stepdown (radial)** cilnē Passes (mm, pēc noklusējuma tukšs) veic detaļas rupjapstrādi pa līmeņiem ar tiem pašiem vadītajiem gājieniem, ar kuriem to apstrādā galapstrādē. Līmeņi atbilst tam pašam likumam kā [Pielikšanas dziļums operācijā Rotary Flow](#stepdown-on-rotary-flow):

- Pirmajā līmenī gājieni atrodas ārpus cilindra, kas ir vienu pielikšanas dziļumu uz iekšu no uzstādījuma sagataves ārējā rādiusa; katrā nākamajā līmenī tie ir vēl par vienu pielikšanas dziļumu dziļāk. Pēdējais līmenis ir pats galapstrādes gājiens ar operācijas paša **Stock to leave** (vai pa detaļu, ja tā vērtība ir 0). Tādējādi neviens līmenis negriež vairāk par vienu pielikšanas dziļumu zem iepriekšējā līmeņa, mērot radiāli.
- **Tukšās vietas izlaiž.** Gājiena posmu, kas atrodas ārpus sagataves vai ko jau nogriezis iepriekšējais līmenis, neiet ar padevi. Katru gājienu izpilda tajos posmos, kuros tiek griezta sagatave. Starp diviem posmiem instruments atvirzās pa radiālo līniju līdz savienojumu cilindram, pagriežas vajadzīgajā leņķī un iegremdējas pa nākamo radiālo līniju, tāpat kā starp diviem gājieniem. Līmeni, kurā nekas netiek griezts, atmet, un tas ir norādīts piezīmēs. Šī versija par sagatavi uzskata cilindru ap uzstādījuma sagatavi, nevis to sagatavi, no kuras iepriekšējās operācijas jau noņēmušas materiālu.
- Katru līmeni pārbauda pret detaļu, kas palielināta par galapstrādei atstāto materiālu, un visu programmu vēlreiz pārbauda ar īsto lodi pret detaļu. Verify noņem sagataves materiālu kustību pa kustībai, tāpēc katra līmeņa kātu un turētāju pārbauda pret sagatavi, kādu to atstājuši iepriekšējie līmeņi.
- **Do not touch** darbojas katrā līmenī tāpat kā galapstrādes gājienā: katrs līmenis apstājas pirms aizsargāta elementa un turpinās aiz tā, un katru savienojošo kustību un katru pāreju starp līmeņiem pārbauda pret šiem elementiem. Līmeni, kurā aizsargāto elementu dēļ nepaliek nekā ko griezt, atmet, un tas ir norādīts piezīmēs.
- Savienojošās kustības cilindrs un drošā attāluma cilindrs vajadzības gadījumā tiek palielināti, lai lode neskartu sagatavi. Notes norāda, kad tie ir palielināti.
- **Max passes** ierobežo līmeņu skaitu. Sagatave, kurai vajag vairāk līmeņu, tiek noraidīta, un tā nekad netiek griezta mazākā līmeņu skaitā. Šo ierobežojumu var iestatīt tikai kopā ar pielikšanas dziļumu: atgriežot pielikšanas dziļumu uz vienu darba gājienu, šis ierobežojums tiek notīrīts.
- Sadaļā Notes norādīts pielikšanas dziļums, līmeņi un to cilindri, kā arī visi atmestie līmeņi.
- Tukšs lauks dod tādu pašu programmu kā iepriekš, un projekta failā šīs atslēgas netiek ierakstītas. Izmantojot MCP, iestatiet `stepdown` un `max_passes` `add_operation` vai `edit_operation` sadaļā `params`.
- Pielikšanas dziļumam vajadzīga uzstādījuma sagatave un lode, kas griež centrā: katrā posmā ieiet ar iegremdēšanu pa rādiusu sagatavē, ko atstājis iepriekšējais līmenis. **Lateral shift** darbojas kopā ar pielikšanas dziļumu; sagāšanu uz priekšu un uz sāniem šajā veidā joprojām noraida gan ar to, gan bez tā.
- Pielikšanas dziļumu ar ieslēgtu **Tangential lead** noraida, ziņojumā to nosaucot. Pievirzīšanas/atvirzīšanas kustību pārbauda pret detaļu, nevis pret sagatavi, ko atstājuši iepriekšējie līmeņi, un tās loks sniedzas tālāk par posma sākumu: aiz detaļas gala tā ir sagatave, ko neviens līmenis nav griezis. Rupjapstrādes līmeņiem izslēdziet pievirzīšanas/atvirzīšanas kustību; galapstrādes gājiens bez pielikšanas dziļuma var to saglabāt. Pielikšanas dziļumu, kas nav lielāks par 0, Max passes vērtību, kas mazāka par 1, vai Max passes bez pielikšanas dziļuma noraida, kad to lietojat vai atverat failu.

**Biežākie atteikumi:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided apstrādā izvēlētās malu ķēdes; izvēlieties tās sadaļā Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (vajadzīga lodveida gala frēze, plakana gala frēze vai instruments ar noapaļotiem stūriem); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (instrumenta darba garums ir mazāks par stūra rādiusu; izmantojiet frēzi, kuras darba garums aptver visu stūri); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (galapstrādei atstātais materiāls plakanam instrumentam vai instrumentam ar noapaļotiem stūriem vēl nav pierādīts); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (vadošā ķēde pagriežas atpakaļ gar asi; izvēlieties malu, kas iet gar detaļu gājiena virzienā, nevis gala cilpu vai apmali); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (vadošā ķēde gar asi ir īsāka par vienu lodes diametru; izvēlieties garāku vadošo malu); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (vadošās ķēdes nesakrīt kādā aksiālā pozīcijā; izvēlieties ķēdes, kas seko vienai rievai vai atrodas dažādās pozīcijās); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (lode šķērsotu rotācijas asi; izmantojiet mazāku lodi); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (sānu nobīdei jānorāda rotācijas ass); "Rotary Guided: a stepdown needs the setup's stock ..." (pielikšanas dziļumam vajadzīga uzstādījuma sagatave); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (katrā posmā ieiet ar iegremdēšanu, bet šī lode negriež centrā); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (līmeni pret atstāto sagatavi pārbauda tikai pa iegremdēšanas radiālo līniju; izslēdziet tangenciālo pieeju vai atstājiet pielikšanas dziļumu tukšu); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (vajag vairāk līmeņu, nekā atļauj maksimālais gājienu skaits; palieliniet to vai pielikšanas dziļumu); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes ierobežo līmeņu skaitu; iestatiet stepdown vai notīriet max_passes). Mašīnā ar ierobežotu rotācijas ass gājienu gājienu, kas pagriežas tālāk par šo ass gājienu, noraida, un postprocesora izvade tiek bloķēta, ziņojumā to nosaucot.

## Multi-Axis Rough (daudzasu rupjapstrāde)

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Skats uz rupjapstrādes līmeņiem ar instrumenta asīm, kas sagāžas sienu tuvumā.](../../../operation-paths.svg#MultiAxisRough)

**Paredzēts:** 3D Pocket rupjapstrādei pa līmeņiem, kustību pa kustībai, ar vārpstu sagāztu tur, kur to prasa siena vai stūris, un vertikālu tur, kur grīda to neprasa. Izvēlieties to 3D Pocket vietā, ja vertikālā pozā kāts vai turētājs aizsniegtu dziļu sienu.

**Izvēle:** nav; tā veic rupjapstrādi ap visu modeli. Tāpat kā visa modeļa [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket), tā iztīra materiālu līdz sagataves kontūrai, arī sagatavi tālu no silueta, un turpinās pāri atvērtām ierobu mutēm, neatstājot instrumenta rādiusa platuma grēdu. Citas detaļas joprojām aizsargā tās pašas pārbaudes.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Augstumi | Pielikšanas dziļums | 5 |
| Gājieni | Sānu pielikšana / galapstrādei atstātais materiāls | 3 / 0 |
| Gājieni | Stratēģija | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Gājieni | Sasvērums padeves virzienā / sānu sagāšana / maks. sagāšana | 0 / 0 / 90 |
| Gājieni | Avoid shank collisions (izvairīties no kāta sadursmēm) | izslēgts |
| Gājieni | Pielaide | 0.05 (verify pielaides robeža) |
| Lead in / Lead out | Ieiešana materiālā | Iegremdēšana |

Tās atteikumi ir tādi paši kā 3D Pocket, un klāt nāk iepriekš minētās pozas pārbaudes.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr (daudzasu atskarpju noņemšana)

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Šķērsgriezums: fāzēšanas instruments, sagāzts pret malas fāzīti, ar vienu sānu virsmu fāzītes plaknē.](../../../operation-paths.svg#MultiAxisDeburr)

**Paredzēts:** [atskarpju noņemšanas (Deburr)](@/guide/operations/operations-3d.md#deburr) malu fāzītei ar instrumenta asi, kas sagāzta pret katru fāzīti. Viena konusa sānu virsma atrodas fāzītes plaknē, tāpēc malas, kuras vertikāls konuss nevar aizsniegt, iegūst tādu pašu fāzīti.

**Izvēle:** nav; tāpat kā atskarpju noņemšana (Deburr), tā atrod modeļa atklātās malas ar tiem pašiem malu filtriem un fāzītes izmēru. Sagatavei jābūt pašam avota modelim. Uzstādījumā var būt arī citas detaļas. Katru kustību pārbauda pret tām ar tās sagāšanu, kā arī sagāšanas maiņas laikā. Instruments neapiet citu detaļu: trajektoriju, kas tajā ieiet, tik un tā izveido, bet verify to atzīmē un postprocesors to noraida. Tā pati pārbaude notiek vēlreiz postprocesorā, tāpēc tiek atrasta arī detaļa, ko pievienojat vai pārvietojat vēlāk.

Slēgtu šķautņu cilpu, kas pagriežas pret instrumentu, piemēram, loga atveri vai kabatas malu, apgriež visapkārt vienā gabalā. Katrā stūrī instruments pagriežas tur, kur satiekas abu šķautņu instrumenta gala līnijas (slīpsalaiduma vietā), nevis virsotnē, tāpēc nošķēlumu iegūst gan stūris, gan abi katras taisnās šķautnes gali.

**Instruments:** fāzīšu frēze. Cita veida instrumentu noraida ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (daudzasu atskarpju noņemšana novieto konusa sānu virsmu uz nošķēluma, tāpēc vajadzīga fāzīšu frēze).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Nošķēluma platums | 0.5 |
| Ģeometrija | Minimālais šķautnes leņķis | 40 |
| Ģeometrija | Nesasniedzamās šķautnes | Izlaist ar piezīmi (vai Noraidīt) |
| Gājieni | Asu režīms | 5 asu sagāšana (vai 4 asu apstrāde ar griešanās asi, A ap X) |
| Gājieni | Apsteidze / atpalicība / maks. sagāzums | 0 / 0 / 30 |
| Gājieni | Kāta un turētāja aizsardzība | Vienmēr ieslēgta |

Sagāzuma ierobežojums, apsteidze un atpalicība katrs ir ierobežots no 0 līdz 85 grādiem, un 0 ir atļauts. Vērtību ārpus diapazona noraida, nosaucot lauku, diapazonu un vērtību, piemēram, "max_tilt_deg must be from 0 to 85 degrees (got 86)". Noliekumu, tas ir, apsteidzes un atpalicības starpību, kas pārsniedz sagāzuma ierobežojumu, noraida, norādot visas trīs vērtības. MCP `list_operation_types` norāda šo trīs lauku diapazonu.

**Sasniedzamība.** Šeit maksimālo sagāzumu mēra no šķautnes dabiskās pozas, un apsteidzei mīnus atpalicībai jāpaliek tā robežās. Šķautne, kurai maksimālā sagāzuma robežās nav nevienas brīvas pozas, ir nesasniedzama: **Skip with note** to atstāj un apstrādā pārējās, **Refuse** aptur operāciju. Konusu, kātu un turētāju katrā pozā pārbauda attiecībā pret detaļu. Ja ir atsegtas šķautnes, bet neviena poza nesasniedz nevienu no tām, operāciju noraida ar "no pose reaches the picked edges" (neviena poza nesasniedz izvēlētās šķautnes) (vai par atsegtajām šķautnēm ieprogrammētajā logā). Ziņojumā norādīts maksimālais sagāzums, segmentu skaits ārpus tā un to segmentu skaits, kurus bloķē kāts, turētājs vai konuss, katrā gadījumā ar pirmo vietu. Palieliniet **Max tilt**, izmantojiet Axis5, izmantojiet instrumentu, kas sniedzas tālāk no turētāja, vai apstrādājiet šīs šķautnes citā uzstādījumā.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
