+++
title = "Mērīšana ar zondi"
description = "Operācija Probe: ko tā atrod, tās iestatījumi un noklusējumi, ko tā ieraksta programmā un kādi aizsardzības pasākumi attiecas uz mērtaustu."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa ir uzziņa par **Probe**, kas atrodas [operāciju](@/guide/operations/_index.md) lentes grupā **Drilling**. Par pašām cilnēm un to, ko izvēlas klikšķis, skatiet minēto lapu; par to, ko kopumā nozīmē noraidījums, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir mm (collu dokumentā — collās), padeves — mm/min (in/min).

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

## Probe

<!-- catalog:examples:start -->
**Piemēri**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Skats ar zondi, kas pietuvojas virsmai, mēra un atvirzās.](../../../operation-paths.svg#Probe)

**Paredzēts:** detaļas mērīšanai uz darbgalda ar vārpstā iestiprinātu skārienzondi, lai pēc izmērītā vai nu iestatītu darba koordinātu sistēmas nulles punktu, vai pārbaudītu detaļu attiecībā pret modeli. Tā neko negriež un nenoņem materiālu no sagataves.

**Instruments.** Skārienzonde; viss cits tiek noraidīts: "a probe operation mounts a touch probe, not a ..." (zondēšanas operācijā iestiprina skārienzondi, nevis citu instrumentu). Mērtausta lodītes diametrs ir instrumenta diametrs.

**Izvēle.** Viens elements cilnē Geometry nosaka operācijas sākuma iestatījumus; izvēle ieraksta režīmu, virzienus un sagaidāmo saskares punktu, un viena atsaukšana to visu atceļ:

- plakana skaldne: **Face** pieskāriens pretēji tās ārējai normālei;
- taisna šķautne: **Edge** pieskāriens sānu skaldnei zem tās;
- stūris: **Outside corner**, viens pieskāriens pa X un viens pa Y;
- apaļa vertikāla siena vai apmale: **Bore centre** vai **Boss centre**.

To, kam zonde nevar korekti pieskarties, programma noraida: "the picked face is not planar - a face touch needs a flat face" (izvēlētā skaldne nav plakana); "the picked face looks down - the stylus only descends in Z; probe it from a side" (izvēlētā skaldne ir vērsta uz leju; zondējiet no sāniem); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (izvēlētā skaldne ir sasvērta pret asīm; zonde pieskaras pa asi); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (izvēlētā siena nav vertikāla; urbuma vai izciļņa centru nosaka pa vertikālu apaļu sienu).

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Meklēt | Skaldne (šķautne, ārējais stūris, urbuma centrs, izciļņa centrs, taisnstūra izcilnis / tiltiņš, taisnstūra kabata / rieva) |
| Ģeometrija | Pieskāriena virziens | -Z (stūrim: pieskāriena virzieni pa X un Y, +Y virzienam pa Y) |
| Ģeometrija | Rādiuss (urbums / izcilnis) | 10 |
| Ģeometrija | Garums pa X / platums pa Y (taisnstūrim) | 0 / 0 (0 nozīmē, ka šo asi izlaiž) |
| Ģeometrija | Sagaidāmais saskares punkts X / Y / Z | 0, 0, 0 (to iestata izvēle) |
| Augstumi | Drošais attālums (drošā plakne) | 25 virs sagataves augšas |
| Gājieni | Pieejas drošības attālums | 5 |
| Gājieni | Zondēšanas attālums | 1 |
| Gājieni | Atvirzīšanās | 1 |
| Gājieni | Dziļums zem šķautnes / atkāpe no stūra | 3 / 5 |
| Padeves | Meklēšanas padeve / mērīšanas padeve | 300 / 30 |
| Darbgalds | Rezultāts | Set G54 (Report and stop, Set G54 līdz G59) |
| Darbgalds | Pielaide | 0.5 |

Katrs pieskāriens ir ātra meklēšana, atvirzīšanās un lēna atkārtota mērīšanas zondēšana; centrs ir vidējā vērtība no pieskārieniem pretējām sienām. **Taisnstūra izcilnim** (vai tiltiņam) pieskaras no ārpuses uz iekšu: divi pieskārieni pa X un divi pa Y; **taisnstūra kabatā** (vai rievā) zonde ieiet tās centrā un pieskaras virzienā uz āru. Izmērs 0 nozīmē, ka tā asi izlaiž, tāpēc tiltiņu vai rievu zondē tikai pa vienu asi. Taisnstūrim iegūst arī izmēra kļūdu pa katru zondēto asi: attālums starp abām nostrādes vietām mīnus nominālais attālums (irbuļa lodīte savstarpēji saīsinās). Pozitīva vērtība nozīmē lielāku elementu. Par izmēra kļūdu tikai ziņo; **Tolerance** attiecas uz centru. **Probe distance** ir meklēšanas robeža aiz sagaidāmā saskares punkta, nevis galamērķis: zonde apstājas tur, kur pieskaras, un izraisa trauksmi, ja līdz tai robežai nekas nenostrādā.

**Ko ieraksta programmā.** Postprocesors katru pieskārienu ieraksta kā zondēšanas (skip) kustību, atvirzīšanos kā inkrementālu kustību no vietas, kur irbulis nostrādāja, un kustības starp pieskārieniem kā aizsargātas kustības, kas apstājas negaidītas saskares gadījumā. Pēc tam seko rezultāts: ar **Set G54..G59** atrasto pozīciju ieraksta attiecīgajā darba koordinātu sistēmas nulles punktā; ar **Report and stop** neko neiestata. Abos gadījumos, ja atrastā pozīcija atšķiras no modeļa vairāk par **Tolerance**, programma apstājas ar paziņojumu, un pieskāriens, kas neko neatrod, izraisa trauksmi.

**Vērtības, ko ziņo Tormach (PathPilot) programma.** Visas vērtības ir programmas mērvienībās (collas G20 programmā, mm G21 programmā). Katrai vērtībai stāvokļa displejā ir `DEBUG` rinda, kurā nosaukta mērvienība; programma tās dēļ neapstājas.

| Parametrs | Meklēt | Vērtība |
|---|---|---|
| `#190`, `#191` | visi režīmi | katras atrastās ass novirze secībā X, Y, Z: atrastā pozīcija mīnus sagaidāmā pozīcija. Urbumam vai izcilnim tā ir centra kļūda pa X (`#190`) un pa Y (`#191`) |
| `#192` | Urbuma centrs, izciļņa centrs, pa X un Y zondēts taisnstūris | diametra (vai izmēra) kļūda pa X: izmērītais diametrs pēc pieskārieniem pa X mīnus divkāršs **Radius** vai, taisnstūrim, izmērītais garums mīnus **Length in X** |
| `#193` | Urbuma centrs, izciļņa centrs, pa X un Y zondēts taisnstūris | diametra (vai izmēra) kļūda pa Y, tāpat pēc pieskārieniem pa Y |

Pozitīva diametra kļūda nozīmē, ka urbums vai izcilnis ir lielāks par nominālo izmēru. Diametrs ir attālums starp abām pretējām nostrādes vietām plus irbuļa lodītes diametrs (urbumam) vai mīnus tas (izcilnim). Lodītes diametrs ir zondes instrumenta diametrs. Par diametra kļūdu tikai ziņo: uz to neattiecas neviena pielaide, un tā nekad nemaina darba koordinātu sistēmas nulles punktu. Taisnstūra izmēra kļūda ir tāda pati vērtība pēc tā diviem pretējiem pieskārieniem, un arī tā `DEBUG` rindā ir rakstīts `DIA ERROR`. Taisnstūrim, kas zondēts tikai pa vienu asi (tiltiņam vai rievai), ir viena atrastā ass: tās novirze ir `#190`, un izmēra kļūda ir `#191`.

Zondēšanu programmā ieraksta Fanuc, Haas, Sinumerik, Mazak, Doosan DNM un Tormach postprocesori. Heidenhain un Carvera postprocesori zondēšanu noraida. Postprocesora skripts, kas nevar ierakstīt zondēšanas kustību, tiek noraidīts, un paziņojumā tas ir nosaukts ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Tormach postprocesors ziņo urbuma, izciļņa un taisnstūra izmēra kļūdas. Pārējie postprocesori iestata vai pārbauda tikai centru.

**Aizsardzības pārbaudes.**

- Katru irbuļa kustību pārbauda pret modeli: ja lodīte jebkur pirms vai pēc sagaidāmā saskares punkta pietuvojas detaļai tuvāk par savu rādiusu, irbulis tiek virzīts caur materiālu; to atzīmē kā nevēlamu iegriešanos detaļā, un postprocesora izvade tiek aizturēta. Ja zondes ķermenis ir modelēts, virs irbuļa pārbauda arī to.
- Zondēšanas attālumu, kas lielāks par 2 mm, atzīmē ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)"; meklēšana var aiziet tik tālu aiz sagaidāmā saskares punkta, tālāk, nekā irbulim uzticami atļauts pārskriet; postprocesora izvade netiek aizturēta).

**Biežākie atteikumi:** "the back-off must not exceed the approach clearance" (atvirzīšanās nedrīkst pārsniegt pieejas attālumu); "probe feeds must be positive and the measuring feed no faster than the seek" (zondēšanas padevēm jābūt pozitīvām, un mērīšanas padeve nedrīkst būt ātrāka par meklēšanas padevi); "an edge is probed along X or Y, not Z" (šķautni zondē pa X vai Y asi, nevis Z); "a corner takes one X touch and one Y touch" (stūrim vajag vienu pieskārienu pa X un vienu pa Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (urbumā ar šādu rādiusu nav vietas irbuļa lodītei un tās atvirzīšanai); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (taisnstūra izcilnim vai kabatai vajag izmēru pa X vai Y; nulle izlaiž asi); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (kabatā ar šādu platumu pa X nav vietas irbuļa lodītei un tās atvirzīšanai); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (drošā plakne nav pietiekami augstu virs zondējamā elementa augšas, ņemot vērā irbuļa lodīti un pieeju); "the probe tolerance must be positive" (zondēšanas pielaidei jābūt pozitīvai); "the work offset to set must be one of G54..G59" (iestatāmajam nulles punktam jābūt vienam no norādītā diapazona).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
