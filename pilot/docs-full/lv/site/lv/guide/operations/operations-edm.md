+++
title = "Stieples un iegremdēšanas EDM"
description = "Operācijas Wire Contour, Sinker Burn un Sinker Side Burn: tām nepieciešamais EDM darbgalds un režīmi, to iestatījumi un noklusējuma vērtības, kā arī atteikumi, ar kuriem visbiežāk nāksies saskarties."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šajā lapā ir uzziņas par [operāciju](@/guide/operations/_index.md) lentes EDM veidiem: **Wire Contour**, vienīgo veidu grupā **Wire EDM**, kā arī **Sinker Burn** un **Sinker Side Burn** (ar uzrakstu **Side Burn**), diviem veidiem grupā **Sinker EDM**. Par pašām cilnēm un to, ko izvēlas ar klikšķi, skatiet minēto lapu; par to, ko atteikums nozīmē kopumā, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir mm (collās, ja dokuments ir collās); padeves ir mm/min. Vispirms aprakstīti stieples veidi; iegremdēšanas veidi seko, sākot no sadaļas [Iegremdēšanas EDM](#sinker-edm).

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Stieples EDM: darbgalds, stieple un postprocesors

**Stieples EDM darbgalds.** Operācijai Wire Contour nepieciešams uzstādījums, kura darbgalda failā deklarēts veids `wire_edm`. Bibliotēkā ir iekļauts **Sodick ALC400G**; ir norādīti tā asu gājieni un konusa robežvērtība. Tajā ir arī sākuma piemēru komplekts: trīs režīmi, vadotņu augstumi un automātiska stieples ievēršana (skatiet **Režīmi** tālāk). Šie piemēri ļauj ģenerēt un apstrādāt ar postprocesoru pirmo Wire Contour operāciju. Tie nav Sodick dati: pirms griešanas tos nomainiet. Citam darbgaldam sagādājiet failu ar tā datiem (atslēgas ir aprakstītas sadaļā [Darbgaldu veidi](@/guide/check-and-post/machines.md)). Lentes grupa **Wire EDM** tiek rādīta tikai tad, ja ir uzstādīts šāds darbgalds. Uz jebkura cita darbgalda operācija tiek noraidīta ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), un savukārt stieples EDM darbgalds nepieņem nevienu citu veidu ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Nav bibliotēkas instrumenta.** Stieple nav griezējinstruments no instrumentu bibliotēkas: tās diametrs un dzirksteļsprauga tiek ņemti no darbgalda EDM **režīma**, kas ir vienīgais abu vērtību avots. Operācija, kurā norādīts instruments, tiek noraidīta ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Režīmi.** Darbgalda failā režīmi ir uzskaitīti sadaļā `edm.conditions`, katram ir `id` un, ja tas paredzēts griešanai ar stiepli, `gap` (katrā pusē) un `wire_diameter`, kas ņemti no jūsu darbgalda rokasgrāmatas. CamCraft nolasa tikai šos divus skaitļus; jauda un skalošana paliek vadības sistēmas ziņā, un tā tās izvēlas pēc režīma id.

**Sodick ALC400G** failā ir trīs režīmu piemēri 0.25 mm stieplei: `C110` (rupjapstrāde, sprauga 0.04 mm), `C120` (viegls apdares gājiens, sprauga 0.02 mm) un `C130` (galapstrāde, sprauga 0.01 mm). Katram ir piezīme "EXAMPLE - not a Sodick figure". Failā norādīti arī vadotņu augstumu piemēri (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) un `edm.awt: true`, tāpēc Sodick postprocesors ieraksta T91 / T90. Lai aizstātu piemērus:

1. Nokopējiet `sodick-alc400g.mch` un piešķiriet kopijai savu modeļa nosaukumu.
2. Sadaļā `edm.conditions` ierakstiet vienu rindu katram režīmam no jūsu vadības sistēmas tabulas: tā C numuru kā `id`, tā dzirksteļspraugu katrā pusē kā `gap` un tā stiepli kā `wire_diameter`.
3. Izdzēsiet tās piemēru rindas, kuru nav jūsu tabulā.
4. Iestatiet `edm.lower_guide_z` un `edm.upper_guide_z` atbilstoši saviem vadotņu augstumiem. Ja jūsu darbgaldam nav automātiskas stieples ievēršanas ierīces, iestatiet `edm.awt` uz `false`.
5. Pievienojiet kopiju uzstādījumam. Operācija, kurā norādīts izdzēsta piemēra id, tiek noraidīta, un paziņojumā šis id ir nosaukts.

**Postprocesēšana un pārbaudes.** Stieples EDM mašīnām paredzēti iebūvētie postprocesori **Generic ISO Wire EDM** un **Sodick Wire EDM (Mark 21)**. Lietotāja `.cps` postprocesors var deklarēt `wireEdm = true`; pirms postprocesēšanas tiek pārbaudīts tā manifests un mašīnas atbalsts. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md). Mašīnas EDM kodiem un režīmiem jābūt ņemtiem no reālās vadības sistēmas rokasgrāmatas. Programma pārbauda stieples griezuma platumu, profilu, stieples ievēršanas punktu, atbrīvošanas plānu un norādītos mašīnas ierobežojumus. Simulate stieples apstrādei nenoņem sagataves materiālu: to izvērtē stieples pārbaudes.

Sodick postprocesors atbalsta tikai vertikālus 2 asu griezumus. Tas noraida konusu, 4 asu profilus, neatbalstītas leņķa vārdu kustības un G41/G42 H reģistru nobīdes vadības sistēmas pusē, ziņojumā nosaucot operāciju. CamCraft pārbauda savu ģenerēto stieples centra trajektoriju, nevis nobīdi, kas atsevišķi izvēlēta vadības sistēmā. Apdares gājienu nobīdes pa to pašu trajektoriju netiek atbalstītas. Kad stieples mašīna mašīnas redaktorā norāda savu **Tank** (ar iegremdēšanu vai bez) un **Flushing** (augsta vai zema), Sodick postprocesors pēc katras stieples ievēršanas, pirms režīma vārda, ieraksta T94 / T89 un T84 / T85; ja tie nav norādīti, tie netiek ieprogrammēti un ir jāiestata vadības sistēmā. Vannas piepildīšanas, iztukšošanas, skalošanas sūkņa un stieples piedziņas vārdi nekad netiek ierakstīti. Sodick izvade joprojām nav pārbaudīta ar reālu vadības sistēmu.

<a id="wire-contour"></a>

## Wire Contour (stieples kontūrgriešana)

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Skats no augšas uz stieples gājienu no sākuma cauruma ap matricas profilu.](../../../operation-paths.svg#WireContour)

**Paredzēts:** viena profila izgriešanai cauri sagatavei ar vertikālu vai slīpu stiepli. **Matricai** saglabā atvērumu (stieple virzās profila iekšpusē, un izgrieztā serde izkrīt); **puansonam** saglabā detaļu (stieple virzās ārpus tās). Griezums sākas sākuma caurumā, taisni pievada stiepli trajektorijai, vienu reizi apiet profilu pretēji pulksteņrādītāja virzienam un izvada stiepli atpakaļ pa to pašu ceļu.

**Izvēle:** viens griežamais slēgtais profils cilnē Geometry. Bez izvēles tiek griezts modeļa caurejošais siluets, kuram tad jābūt vienai kontūrai. Atvērtai nogriešanai izmanto vienu atvērtu posmu, kas abos galos sasniedz sagataves malu, un pusi **Left** vai **Right**. **Run-out clearance** norāda, cik tālu stieples ievēršanas punkts un izeja atrodas aiz sagataves.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Puse | Matrica - stieple virzās profila iekšpusē; vai Puansons - stieple virzās ārpus profila |
| Ģeometrija | Sākuma caurums norādīts | izslēgts |
| Ģeometrija | Sākuma cauruma X / Sākuma cauruma Y | 0 / 0, kad atzīmē pirmo reizi |
| Ģeometrija | Asi iekšējie stūri ar stieples rādiusu | pēc noklusējuma izslēgts |
| Ģeometrija | Konusa leņķis | 0 grādi (vertikāli) |
| Ģeometrija | 4 asis (augšējais un apakšējais profils) | izslēgts |
| Augstumi | Sagataves augša | modeļa augša |
| Augstumi | Sagataves apakša | modeļa apakša |
| Gājieni | Režīms | (nav izvēlēts) |

Nav ne Lead in / Lead out cilnes, ne padeves (Feeds) cilnes: pievadceļš ir taisna līnija no sākuma cauruma, un vadības sistēmas ģenerators nosaka griešanas ātrumu pēc režīma.

**Griezuma platums.** Trajektorija ir stieples centrs: tā atrodas stieples rādiusa + dzirksteļspraugas attālumā no profila, tajā pusē, ko norādāt. Puse nekad netiek uzminēta pēc ģeometrijas. Ģenerētās trajektorijas piezīmēs ir norādīta puse, nobīde un tās divi saskaitāmie, griezuma platums (divkārša nobīde) un sākuma caurums.

**Kompensācija.** Wire Contour ir kompensācijas režīms: datorā, vadības sistēmā vai nodiluma. Ar kompensāciju datorā postprocesors ieraksta stieples centra trajektoriju. Ar kompensāciju vadības sistēmā postprocesors, kas to atbalsta (Sodick LN2W postprocesors), ieraksta detaļas kontūru un ļauj vadības sistēmai piemērot stieples nobīdi ar G41 / G42. Stieples likumi katrā režīmā joprojām izvērtē stieples centra trajektoriju. Postprocesors, kas nevar ierakstīt vadības sistēmas nobīdi, to noraida, ziņojumā to nosaucot.

**Vadotņu sasniedzamība.** Detaļu, kuras sākumpunkts ir detaļas apakšā, postprocesors var apstrādāt, kad apakšējā vadotne ir pie Z0. Vadotņu sasniedzamības pārbaude neuztver peldošā komata noapaļošanas kļūdu kā spraugu, un tās ziņojumos nekad netiek izdrukāts "-0.000".

**Sākuma caurums.** Ierakstiet tā X un Y; to neizvēlas skata logā. Matricai tas ir caurums izkrītošajā serdē, profila iekšpusē; puansonam tas ir caurums vai sagataves mala ārpus profila. Abos gadījumos tam jāatrodas no profila tālāk par griezuma nobīdi.

**Augstumi.** Viens darba gājiens cauri sagatavei. Profils tiek nolasīts augšā, un trajektorija tiek programmēta apakšējā plaknē; apakšai jāatrodas zemāk par augšu.

**Režīms.** Sarakstā Condition ir piedāvāti režīmi, ko norāda uzstādītā mašīna. Režīms, ko mašīna vairs nenorāda, joprojām tiek rādīts kā "... (not stated by the machine)" (mašīna to nenorāda), līdz izvēlaties citu.

**Gājieni un atbrīvošana.** **Add skim** pievieno gājienu pēc rupjapstrādes griezuma. Izvēlieties katra apdares gājiena režīmu, apgriešanas pazīmi un secību sarakstā. Secību maina ar pārvietošanas un noņemšanas pogām. Apdares gājienus nevar apvienot ar konusu, 4 asīm, materiāla tiltiņiem vai izdedzināšanu. **Freed piece captured** norāda, ka atbrīvoto gabalu satver uztvērējs, magnēts vai mašīnas noturēšanas ierīce. Kā alternatīvai **Hold with tabs** nepieciešams skaidri norādīts skaits, platums, pozīcijas uz profila un **Tab cut-off condition**. **Burn out the pocket (no core)** noņem iekšējo materiālu ar nobīdītiem gredzeniem; **Wall clearance** jābūt vismaz tikpat lielam kā griezuma nobīde. Nepilnīgs atbrīvošanas plāns tiek noraidīts.

**Noslēguma pārklāšanās** (slēgtiem profiliem) pirms atvirzīšanas turpina griezumu pāri tā savienojuma vietai par norādīto garumu, lai sākumā nepaliktu redzama pēda. Apdares gājienam ir tāda pati pārklāšanās. To noraida kopā ar materiāla tiltiņiem, atvērtā posmā un ar negatīvu garumu. Atvērtam posmam puse **Centre** izgriež šķēlumu pa posma līniju: griezuma platums izdeg abās pusēs, un neviena puse netiek saglabāta. Apdares gājieni darbojas arī atvērtos posmos. Katrs apdares gājiens atkal ieiet no brīvas vietas ārpus materiāla posma sākuma galā. Apgrieztu apdares gājienu atvērtā posmā noraida, ziņojumā to nosaucot.

**Konuss.** Pozitīvs **Taper angle** paplašina profilu virzienā uz leju no augšējās plaknes; negatīvs to sašaurina. Mašīnai jānorāda maksimālais konuss. No nulles atšķirīga konusa iestatīšanu noraida, nospiežot Apply, ja trūkst `edm.max_taper_deg`, leņķis to pārsniedz vai U/V mašīnai nav vadotņu plakņu. U/V mašīnas izmanto savu vadotņu ģeometriju. Vadības sistēmām ar leņķa vārdiem turpretī `edm.taper_angle` skaidri jānorāda pozitīvā leņķa virziens un stūru likums, kā arī konusa kodi. CamCraft modelē `mitre` un `cone` stūru likumus. Pievirzīšanu ar cone stūru likumu, kas sastopas ar stūri, noraida; pārvietojiet sākuma caurumu. Vadības sistēma ar leņķa vārdiem nevar izgriezt atšķirīgu augšējo un apakšējo profilu.

**4 asu profili.** Izvēlieties vienu augšējo profilu augšējā plaknē un vienu apakšējo profilu apakšējā plaknē. Izvēlieties savietošanu pēc loka garuma vai **By sync points** un iestatiet **Twist tolerance**. Sinhronizācijas pārus var ierakstīt vai savākt ar **Pick sync points in the viewport**: noklikšķiniet uz augšējā profila virsotnes, pēc tam uz apakšējā profila virsotnes. **Apply** saglabā pārus. Vēdekļveida posmā viens galapunkts var palikt nekustīgs, kamēr otrs iziet laidumu. Krustotu pāru secību, identiskas veidules un neviennozīmīgu pilnu apgriezienu vienā galapunktā noraida. Atsevišķi atvērti posmi netiek savienoti profilā; izvēlieties skaldni vai vienu slēgtu šķautņu ķēdi.

Ja abi profili ir savērpti viens pret otru, taisna stieple nevar gulēt virsmā starp tiem: tā atkāpjas līdz pat savērpuma pielaidei. **Stand off** nosaka, kur. **Only where the surface twists** (noklusējums) izgriež katru taisno posmu precīzā izmērā un atvirza stiepli tikai savērpuma vietā. **The same all round** atvirza visus posmus tik tālu, cik nepieciešams sliktākajam. Savērpumu, kam nepieciešams vairāk par pielaidi, noraida, norādot vietu, kur tas atrodas.

**Pārbaudes pielaide.** Pārbaude pirms postprocesēšanas nolasa modeļa fasetes. Loftēta modeļa fasetes izvirzās aiz tā patiesās virsmas līdz pat tai hordas pielaidei, ar kādu modelis tika sadalīts fasetēs, tāpēc pareizu 4 asu griezumu var nolasīt kā dažu mikronu iegriešanos detaļā. Norādiet šo pielaidi kā griezuma **Verify tolerance**: pārbaude tad ļauj griezumam ieiet fasetēs tieši tik daudz un ne vairāk, un pārskatā ir norādīts dziļākais nolasījums, ko tā pieļāva. 0 (noklusējums) pārbauda fasetes tādas, kādas tās ir. Iegriešanos detaļā vienmēr noraida, norādot dziļāko nolasījumu jebkurā augstumā, lai jūs varētu redzēt, vai to izskaidro modeļa pielaide. Vērtībai jābūt mazākai par griezuma nobīdi un ne lielākai par 0.25 mm.

Griezumu, kuram norādīts **Taper angle**, izvērtē pēc paša importētāja solītās hordas pielaides, 0.005 mm. Modelis, kas importēts ar samazinātu precizitāti, šo pielaidi nekad nepaplašina: rupjš modelis padara pārbaudi stingrāku, nevis brīvāku. Modeli, kura precizitāti CamCraft nezina (projekts saglabāts, pirms CamCraft sāka pierakstīt režģa precizitāti), noraida ar ziņojumu, kurā nosaukts modelis; importējiet to vēlreiz, lai pārbaudei būtu zināma precizitāte.

**Iekšējie stūri.** Cilnē **Geometry** iestatījums **Sharp inside corners at the wire radius** pēc noklusējuma ir izslēgts: stūri, rievu vai sašaurinājumu, ko griezums nevar sasniegt, noraida. Ieslēdziet to tikai tad, ja paša stieples stūra rādiuss ir pieņemams. Trajektorija asā iekšējā stūrī saglabā stieples rādiusu + dzirksteļspraugu, un tās piezīmēs ir norādīts lielākais neizgrieztais atlikums un tā atrašanās vieta. Piemēram, 0.25 mm stieple ar 0.02 mm dzirksteļspraugu atstāj 0.145 mm stūra rādiusu. Šis atvieglojums pieļauj asus stūrus ar 60 grādiem vai vairāk; tas nepieļauj patvaļīgi šauras rievas vai šaurus leņķus. Atteikums ar tekstu "even with sharp inside corners stated" (pat ar atļautiem asiem iekšējiem stūriem) nozīmē, ka atlikums pārsniedz šo stieples rādiusu + spraugu. Atveriet stūri vismaz līdz 60 grādiem, noapaļojiet to modelī vai izvēlieties režīmu ar tievāku stiepli.

Piezīmē ir nosaukti arī šaurie iegriezumi: sekls iegriezums vai rieva, kas ir šaurāka par divkāršu stieples rādiusa un dzirksteles spraugas summu, paliek neizgriezta, un piezīmē tas ir pateikts, norādot šo platumu. Ja ir viegli apdares gājieni ar stiepli (skim), piezīmē ir norādīts, ko atstāj pēdējais gājiens, jo neviens gājiens neiet tuvāk profilam kā pēdējais; tā beidzas ar "(after the last pass, skim N)" (pēc pēdējā gājiena) un aizstāj rupjapstrādes gājiena piezīmi.

<a id="agie-wire-edm-agievision"></a>

## Agie stieples EDM (AgieVision)

Uzstādiet **AGIECUT Classic 2S (template)** un konfigurējiet to atbilstoši uzstādītajai mašīnai. Mašīnas **EDM** iestatījumos pievienojiet rupjapstrādes režīmu `AGIE_QN2` aukstās štancēšanas instrumentu tēraudam (materiāls 0001) un Berco Cut 0.25 mm stieplei. Iestatiet priekšskatījuma spraugu 0.005 mm. Izmantojiet taisnstūra sagatavi 350 × 250 mm XY laukuma robežās, pirmo, nepagriezto darba sākumpunktu novietojot uz sagataves augšas. Priekšskatījuma sprauga nosaka stieples novietojumu programmā CamCraft. Vadības sistēma nominālo kontūru nobīda ar savu tehnoloģiju.

Ģenerējiet vertikālu **Wire Contour** un sadaļā **Post** atlasiet **Agie stieples EDM (AgieVision)**. Izvēlieties **One program** un jaunu uzdevuma mapi. Iestatiet **Separation cut length (mm)** uz 1.0 slēgtiem griezumiem un uz 0 atvērtai nogriešanai. Uzdevums atveras ar nulle erozijas soļiem. Glabājiet tā ISO, SBR un SBL failus kopā. Pārbaudiet efektīvo kvalitāti un vadības sistēmā piešķiriet atbilstošo TECCUT tehnoloģiju. Pirms griešanas FORMALCHECK un GRAFICHECK pārbaudiet faktisko darba nullpunktu, asu gājienus un korekcijas. Slēgtiem griezumiem pārbaudiet katras atbrīvotās daļas atdalīšanu un atbalstu.

### QN2 sagataves biezums un nobīdes

Modelētam puansonam QN2 pieņem tālāk norādītos izmērītos sagataves biezumus. Matricai, taisnai nogriešanai, divu puansonu grupai un DXF loku puansonam katram ir vajadzīga 20 mm sagatave. Tabulā norādītie izmēri ir milimetros.

| Sagataves biezums | Rupjapstrāde | Apdares gājiens 1 | Apdares gājiens 2 | Apdares gājiens 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Stūru pārbaudei CamCraft izmanto izvēlētajam biezumam izmērīto rupjapstrādes nobīdi. Taisnās skaldnes rezerve ietver stieples rādiusu un šajos biezumos tiek noapaļota uz augšu līdz 0.4 mm. Asiem ārējiem stūriem var būt vajadzīgs vairāk vietas. Postprocesors noraida biezumus, kas nav tabulā.

### Modelēts puansons ar iekšējiem stūriem

Izmantojiet vienu slēgtu, vertikālu cietķermeni ar plakaniem galiem sagataves plaknēs. Atlasiet visu puansonu un iestatiet **Side** uz **Punch**. Apstipriniet **Freed piece captured**. Pilno 2 mm stieples ievēršanas caurumu novietojiet atgriezumā sagataves iekšpusē. Perpendikulārajam pievirzes ceļam ir vajadzīgi vismaz 3 mm no cauruma un vismaz 3 mm taisnas skaldnes katrā ieejas pusē.

Iegriezums uz iekšu var tikt pieņemts, ja rupjapstrādes nobīde sasniedz katru nominālo stūri ar precizitāti 0.002 mm. CamCraft pārbauda arī to, vai katrā segmentā var ietilpt tā stūru savienojumi un vai stieple savā kustībā neskar neblakus esošās skaldnes. Tas noraida pārāk šauru iegriezumu vai puansonu bez brīva pievirzes ceļa no ārējās skaldnes.

### Konvekss caurejošs atvērums

Sadaļā **Geometry** atlasiet visu augšējo malu vienam konveksam caurejošam atvērumam vertikālā 20 mm plāksnē un iestatiet **Side** uz **Die**. Apstipriniet **Freed piece captured**, ja uzstādījumā izgrieztā serde tiek noturēta. CamCraft salīdzina atlasīto malu ar pilna augstuma atvērumu un noraida necaurejošu dibenu, nepilnu malu vai plāksnes ārējo malu.

Visu 2 mm stieples ievēršanas caurumu novietojiet atvēruma iekšpusē. Pievirzes ceļam no atvēruma iekšpuses jāsasniedz taisna siena, un tas nedrīkst skart pārējās sienas. CamCraft pārbauda paliekošo plāksni un stūru sasniedzamību ar 0.245 mm rupjapstrādes nobīdi. Stūris ar perpendikulārām malām neiztur sasniedzamības pārbaudi. Uzdevumā ir norādīta matricas puse, tāpēc vadības sistēma veic nobīdi virzienā uz atvēruma iekšpusi.

### Taisna atvērta nogriešana

Sadaļā **Geometry** atlasiet vienu taisnu, X vai Y asij paralēlu pilna augstuma paliekošā cietķermeņa šķautni, kas sasniedz 20 mm sagataves pretējās skaldnes. Izvēlieties **Left** vai **Right**, lai griezuma platums būtu atgriezuma pusē, un noņemiet atzīmi **Start hole stated**. Iestatiet **Run-out clearance** ne lielāku par 3.6 mm.

Sadaļā **Passes** apstipriniet **Both pieces clamped through all passes** un **Stock centered in installed XY travel**. Postprocesors pagarina griezumu katrā galā par 4 mm gaisā (ārpus materiāla) un novieto atsevišķus ieejas un izejas punktus 3 mm uz atgriezuma pusi. Tas pārbauda sagataves stūrus un asu gājienus ar rupjapstrādes nobīdi un stieples rādiusu. Uzstādījumā tiek ierakstīta izvēlētā puse un divi galapunkti gaisā, bet atdalīšanas garums ir nulle.

### Divi puansoni vienā uzdevumā

Izmantojiet divas **Wire Contour** operācijas uz vienas un tās pašas 20 mm sagataves un vienā uzstādījumā. Katrai operācijai atlasiet citu pilnu puansonu. Izmantojiet to pašu stiepli un QN2 režīmu. Katram puansonam norādiet stieples ievēršanas caurumu un apstipriniet noturēšanu. Starp griešanas zonām jābūt brīvai atstarpei X vai Y virzienā. Katra zona ietver puansonu, tā caurumu un pievirzes ceļu, vistālāko rupjapstrādes stūri un stieples rādiusu. CamCraft noraida visu uzdevumu, ja zonas nevar atdalīt nevienas ass virzienā.

Izmantojiet uzdevuma nosaukumu, kurā ir ne vairāk kā septiņi lielie burti vai cipari un kurš sākas ar burtu. Uzdevumā ir divi ISO objekti, viens SBR un viens SBL. Vadības sistēmā katram darbam piešķiriet tehnoloģiju un pārbaudiet atbrīvošanas secību.

### DXF apļa vai iegarena ovāla (racetrack) puansons

Importējiet DXF, novietojiet to uz sagataves augšas un sadaļā **Geometry** atlasiet vienu slēgtu ķēdi noturētam vertikālam **Punch**. Izmantojiet 20 mm sagatavi un QN2. Aplim ir vajadzīgs rādiuss no 6 līdz 15 mm un horizontāls vai vertikāls radiāls pievirzes ceļš. Iegarenajam ovālam (racetrack) ir vajadzīgi divi vienādi tangenciāli pusapļi un divas X vai Y asij paralēlas taisnas malas, katra vismaz 6 mm gara. Caurumu novietojiet vismaz 3 mm no profila un iegarenajā ovālā ieejiet caur taisnu malu, lai katrā ieejas pusē būtu vismaz 3 mm taisnas sienas.

Postprocesoram centri, rādiusi un galapunkti ir vajadzīgi ISO režģī ar piecām zīmēm aiz komata. Tas pārbauda, vai rupjapstrādes griezums neskar pārējo rasējuma daļu un paliek sagataves robežās. Priekšskatījumā tiek izmantots ap lokiem apvilkts daudzstūris. AgieVision ISO objektā tiek ierakstīti nominālie `G03` loki pretēji pulksteņrādītāja virzienam ar inkrementāliem `I` un `J` centriem.

### CCB035 pieprasīšana vienam puansonam

Vienam slēgtam daudzstūra puansonam no 20 mm tērauda ar Berco Cut 0.25 mm stiepli pievienojiet rupjapstrādes režīmu `AGIE_BERCO_RA035` ar to pašu 0.005 mm priekšskatījuma spraugu un atlasiet to sadaļā **Passes**. Uzdevums pieprasa **CCB035** ar Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm un iespējotu ātruma opciju. Tas atveras ar nulle erozijas soļiem. Ar šo režīmu tiek noraidīti citi biezumi, matricas atvērumi, atvērtas nogriešanas, puansonu grupas un DXF loku puansoni.

Pirms tehnoloģijas piešķiršanas pārbaudiet, vai TECCUT rāda `TYPE:VS` un iepriekš atlasa `estbca25nsn060b035020`. Pārbaudiet piecas nobīdes šādā secībā: 0.234, 0.189, 0.154, 0.139 un 0.129 mm. CamCraft savās rupjapstrādes drošības attāluma pārbaudēs izmanto pirmo nobīdi. Apstājieties, ja tehnoloģija vai nobīdes atšķiras. Ra 0.35 µm ir pieprasītā virsmas apdares kvalitāte.

### Cobra Cut D 0.25 mm pieprasīšana vienam 40 mm puansonam

Vienam slēgtam daudzstūra puansonam no 40 mm tērauda ar Cobra Cut D 0.25 mm stiepli pievienojiet rupjapstrādes režīmu `AGIE_COBRA_RA030` (kvalitāte **CCD030**, Ra 0.30 µm, 4 gājieni) vai `AGIE_COBRA_RA070` (kvalitāte **CCD070**, Ra 0.70 µm, 3 gājieni) ar to pašu 0.005 mm priekšskatījuma spraugu. Gan detaļa, gan darbs nosaka Cobra stiepli. Pārbaudiet nobīdes šādā secībā: 0.250, 0.170, 0.145 un 0.135 mm režīmam CCD030; 0.245, 0.165 un 0.140 mm režīmam CCD070. Ar šiem režīmiem tiek noraidīti citi biezumi, matricas atvērumi, atvērtas nogriešanas, puansonu grupas un DXF loku puansoni.

### Classic Cut 2S nominālā pārbaude

Izmantojiet **Setup → Post → Agie nominal inspection**, lai no viena slēgta DXF atvēruma izveidotu pārbaudes uzstādījumu. Izmantojiet 10 mm atsauces sagatavi ar darba Z nullpunktu tās augšā un 0.25 mm stieples instrumentu. Norādiet centru 3 mm stieples ievēršanas caurumam, kas pilnībā ietilpst atvēruma iekšpusē. Atlasiet saglabāto operāciju un izmantojiet **Export Agie inspection setup**.

AgieVision eksportā ir nominālā ģeometrija un nulle darba soļu. Izmantojiet to, lai pārbaudītu ģeometriju vadības sistēmā. CLI un MCP komandas un vadības sistēmas pārbaudes ziņojumus skatiet sadaļā [pārbaudes eksporta procedūra](@/guide/automate/mcp.md#agie-nominal-inspection).

## Wire Contour atteikumi

Nospiežot **Apply** vai veidojot operāciju, par režīmu:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (Wire Contour operācijai tās uzstādījumā ir vajadzīga stieples EDM mašīna - mašīnas EDM režīmos ir norādīts stieples diametrs un dzirksteles sprauga);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (Wire Contour nav norādīts EDM režīms - izvēlieties vienu no mašīnas režīmiem) - izvēlieties to Passes cilnē; "it states none - add edm.conditions to the machine file" (tajā nav neviena - pievienojiet edm.conditions mašīnas failam) nozīmē, ka mašīnas failā nav norādīts neviens režīms;
- "machine ... states no EDM condition \"...\" (it states ...)" (mašīnā nav norādīts šāds EDM režīms) - šī id nav mašīnas failā;
- "machine ...: EDM condition \"...\" states no gap" (EDM režīmā nav norādīta sprauga) (vai "no wire_diameter") - pievienojiet šim režīmam trūkstošo skaitli.

Nospiežot **Generate**, par ģeometriju un sākuma caurumu (katrs sākas ar "wire contour:"):

- "no profile to cut" (nav profila, ko griezt);
- Atvērts profils ar Die vai Punch pusi: atbalstītam atvērtam griezumam izmantojiet Left vai Right. Vairākiem slēgtiem profiliem ir vajadzīgas atsevišķas operācijas un sākumi.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profils krusto pats sevi - stieples trajektorija nevar šķērsot savu griezumu);
- Profils bez laukuma vai sašaurinājums, rieva vai iekšējais stūris, kas ir šaurāks, nekā pieļauj griezuma platums: izlabojiet profilu vai izmantojiet režīmu ar tievāku stiepli.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (nav norādīts ievēršanas caurums – slēgtu profilu griež no stieples ievēršanas punkta; stiepli nevar ievērst caur viengabalainu materiālu) – atzīmējiet **Start hole stated** un norādiet X un Y;
- Ievēršanas caurums uz trajektorijas vai tās griezuma platuma nobīdes robežās: pārvietojiet caurumu tālāk no profila. Matricai stiepli ievērš izgriežamās serdes iekšpusē, puansonam – ārpus paturamās detaļas.
- "the workpiece's bottom (...) does not stand below its top (...)" (sagataves apakša neatrodas zemāk par tās augšpusi).

Uz ziņojuma, kurā nosaukta vieta, var noklikšķināt, lai šo vietu parādītu skatā. Par citiem ziņojumiem skatiet [Problēmu novēršana](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Iegremdēšanas EDM

Tilpuma (sinker, die-sink) EDM izdedzina dobumu, padodot formētu elektrodu sagatavē lejup pa Z asi; elektroda gala virsma tiek pārkopēta detaļā, par dzirksteļspraugu lielāka. CamCraft piedāvā divus tilpuma EDM veidus: **Sinker Burn** – iegremdēšanu līdz dziļumam (ar izvēles orbītu pie dibena) – un **Sinker Side Burn** – tādu pašu iegremdēšanu, kurai seko viena sāniska kustība, kas pabīda vienu sienu uz āru.

**Tilpuma EDM darbgalds.** Abiem veidiem vajag uzstādījumu, kura darbgalda failā deklarēts veids `sinker_edm`, un šajā failā jābūt norādītai Z asij ("Z axis: required for a sinker EDM machine"). Neviens tilpuma EDM darbgalda fails komplektā nav iekļauts. Lentes grupa **Sinker EDM** redzama tikai tad, ja uzstādīts šāds darbgalds. Uz jebkura cita darbgalda operācija tiek noraidīta ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), un tilpuma EDM darbgalds neveic frēzēšanas, virpošanas, plazmas vai stieples apstrādes darbus.

**Elektrods ir bibliotēkas instruments.** Atšķirībā no stieples elektrods ir instrumentu bibliotēkas instruments, kura veids ir **Sinker electrode**. Tā gala virsma var būt taisnstūra bloks ar asiem stūriem vai slēgta kontūra, kas izstiepta pa Z asi. MCP komanda `electrode_from_faces` izveido elektrodu no dobuma skaldnēm, tostarp noapaļotām kabatām, L formām un pagrieztiem taisnstūriem. Izmantojiet `list_features`, lai noteiktu horizontālo dibenu un katru plakano vertikālo sienu. Norādiet šīs izvēles, `undersize` vai darbgalda `condition` id (ne abus), turētāja `stub` un `pickup` nobīdi. Izvēles `orbit` rādiuss arī samazina elektroda kontūru. Izdedzināšanas pārbaude pielieto režīma dzirksteļspraugu atvasinātajai gala virsmai. Instrumenta lapā:

| Instrumenta lauks | Nozīme |
|---|---|
| Elektroda X izmērs | dedzinošās gala virsmas izmērs pa X asi |
| Elektroda Y izmērs | dedzinošās gala virsmas izmērs pa Y asi |
| Darba garums | elektroda garums zem turētāja: lielākais dziļums, kādā tas var dedzināt, neiegremdējot savu turētāju |
| Kāta garums | mērīšanas punkta (pickup) nobīde no elektroda augšējās skaldnes uz augšu līdz mērīšanas punktam, no kura vadības sistēma to mēra |

Elektrodam, kas veidots no ķermeņa, X un Y ir kontūras gabarīti. Projekts un instrumentu bibliotēka saglabā šo kontūru; izmēra maiņa bez atbilstošas kontūras tiek noraidīta. Instrumenta priekšskatījums paliek taisnstūrveida, tāpēc tas nerāda ķermeņa faktisko šķērsgriezumu.

Elektrods negriež vārpstu, tāpēc tā rpm ir 0 un tam nav stūra rādiusa. Instruments tiek noraidīts, ja tajā norādīts citādi:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (tilpuma EDM elektrods negriež vārpstu – tā rpm jābūt nullei);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (tilpuma EDM elektroda Y izmēru norāda tā platumā; tā diametrs ir X izmērs);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (tilpuma EDM elektroda gala virsmai ir asi stūri – stūra rādiuss netiek modelēts).

Tilpuma EDM operācijā uzstāda tikai tilpuma EDM elektrodu, un nevienā cita veida operācijā to neuzstāda: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (instrumentos nav tilpuma EDM elektroda – pievienojiet to instrumentu bibliotēkai) vai "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (Sinker Burn operācija griež ar tilpuma EDM elektrodu).

**Režīmi.** Darbgalda failā tā režīmi uzskaitīti zem `edm.conditions`, tāpat kā stieples EDM darbgaldam. Tilpuma EDM režīmā ir norādīts `gap` (dzirksteļsprauga katrā pusē, lielāka par 0 un ne vairāk kā 0.5 mm), un tajā var būt norādīts `undersize` (režīmam vajadzīgais elektroda samazinājums katrā pusē, ne vairāk kā 1 mm un ne mazāks par spraugu); tajā nekad nenorāda `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Izdedzināšanā tiek nolasīta tikai sprauga: elektroda gals apstājas šādā attālumā virs izdedzināšanas dibena.

**Orbītas.** Sinker Burn operācija pie dibena var veikt orbītu. Darbgalda failā zem `edm.orbits` norādīts, kādus orbītu tipus piedāvā tā vadības sistēma (katram ir `kind` – `circular`, `vector` vai `planetary` – un pašas vadības sistēmas `word` šim tipam), un lielākais atļautais orbītas rādiuss `edm.max_orbit_radius`. Ne viens, ne otrs netiek pieņemts pēc noklusējuma: darbgalds, kuram nav uzskaitīta neviena orbīta, nepieņem nevienu, un arī darbgalds, kuram nav norādīts maksimālais rādiuss, nepieņem nevienu.

**Postprocesēšana.** "Sinker EDM (ISO)" postprocesors apkalpo tilpuma EDM darbgaldu, un tas ir vienīgais, kas to dara: jebkurš cits postprocesors apstājas ar "... does not serve ..., a sinker EDM machine". Tas pats raksta kustību vārdus un visus EDM kodus ņem no darbgalda faila `edm.codes` – mērvienību vārdu (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, pēc izvēles `{f}`) un `end`. Ja darbgalds kādu kodu nenorāda, postprocesors apstājas un nosauc šo kodu. Tas raksta taisnu Sinker Burn kustību un, Sinker Side Burn operācijai, sāniskas padeves paralēli asīm. Sāniskajai padevei jāsaglabā nemainīgs Z un pozitīvs padeves ātrums. Darbgaldam jānodrošina `edm.codes.side` ar `{x}`, `{y}`, `{z}` un `{f}`. Sāniska kustība, kas mazāka par programmas izšķirtspēju, tiek noraidīta. Režīms, kas nav uzskaitīts darbgalda `edm.conditions`, un orbīta tiek noraidīti, un ziņojumā tie tiek nosaukti. Uz reālas EDM vadības sistēmas tas nav pārbaudīts.

**Verifikācija.** Programmas novērtējumā katrā kustībā sagatave tiek griezta ar elektroda gala virsmu, kas palielināta par dzirksteļspraugu. Elektrodam, kas veidots no ķermeņa, izmanto tā faktisko kontūru; taisnstūra elektrodam izmanto tā paralēlskaldni. Sagataves skats pagaidām nezīmē tilpuma EDM elektrodu un to arī paziņo: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Piemēri**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Sānskats: elektrods iegremdējas dobumā un atvirzās.](../../../operation-paths.svg#SinkerBurn)

**Paredzēts:** lai taisni lejup pa Z asi izdedzinātu dobumu elektroda gala virsmas formā. Elektrods ātrgaitā pārvietojas uz pieejas plakni virs izdedzināšanas punkta, ar padevi virzās lejup līdz izdedzināšanas dziļumam (tā gals ir par dzirksteļspraugu virs izdedzināšanas dibena), pēc izvēles tur veic orbītu, lai paplašinātu dobumu uz sāniem, un ātrgaitā atgriežas augšā. Izvēlieties to necaurejošam dobumam, ribai vai detalizētam elementam, kuru frēzēšanas instruments nevar sasniegt; viena operācija ir viena iegremdēšana vienā punktā.

**Izvēles:** izdedzināšanas punktu ievada kā X un Y; tas ir elektroda gala virsmas centrs. Orbītai ir arī izvēles rindas **Orbit start stated** un **Orbit exit stated** ar ievadāmām X un Y koordinātām. Sinker Side Burn operācijai ir rindas **Side move start stated** un **Side move exit stated**. Tie ir ievadīti punkti, nevis izvēles skatlogā. Taisnai iegremdēšanai bez orbītas sākuma un atvirzīšanas punktus nenorāda.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Dedzināt pie X / Dedzināt pie Y | 0 / 0 |
| Ģeometrija | EDM režīms | (tukšs) – ievadiet darbgalda režīma id |
| Augstumi | Pieejas plakne | melnraksta drošā augstuma plakne |
| Augstumi | Sagataves augšpuse | modeļa augša |
| Augstumi | Dobuma dibena bāze | modeļa apakša |
| Gājieni | Dziļums no | Sagataves augšpuses (dziļums uz leju); vai dobuma dibena (atstatums uz augšu); vai elektroda gala (uz leju no pieejas) |
| Gājieni | Dziļums | 5 mm |
| Gājieni | Orbitēšana | Nav (vienkārša iegremdēšana); vai apļveida, vektoru, planetārā |
| Gājieni | Orbītas rādiuss | 0.1 mm, kad pirmoreiz izvēlas orbītas tipu |
| Gājieni | Vektori (tikai vektoru orbītai) | 4, no 1 līdz 72 |
| Gājieni | Apgriezieni (tikai planetārajai orbītai) | 1, no 1 līdz 20 |
| Padeves | Servo padeve | 50 mm/min |

Cilnes Lead in / Lead out nav: elektrods ieiet materiālā taisni no augšas.

**Dziļums.** Dziļumu nolasa no jūsu izvēlētās bāzes: uz leju no sagataves augšpuses, uz augšu no dobuma dibena bāzes (virs tās atstātais atstatums; ar 0 izdedzina tieši līdz tai) vai uz leju no pieejas plaknes. Lai kuru izvēlētos, izdedzināšanas dibens nedrīkst sniegties zemāk par dobuma dibena bāzi vai modeļa zemāko punktu, un tam jāatrodas zemāk par sagataves augšpusi.

**Orbīta.** Apļveida orbīta vienu reizi apiet apli ar orbītas rādiusu pie izdedzināšanas dibena; vektoru orbīta iziet uz āru un atgriežas pa norādīto skaitu vienmērīgi izvietotu virzienu; planetārā orbīta spirālē virzās uz āru norādīto apgriezienu skaitu un pēc tam apiet apli. Katra no tām pirms atvirzīšanas atgriežas centrā. Orbītas tipam jābūt tādam, kas uzskaitīts darbgaldam, un rādiuss nedrīkst pārsniegt tā maksimumu.

Ģenerētās trajektorijas piezīmēs norādīts dziļums un bāze, izdedzināšanas dibena un elektroda gala Z, dzirksteļsprauga un dobuma dibena bāze, kā arī orbītas tips, rādiuss un kustību skaits.

**Izmēri rupjapstrādei un galapstrādei.** **Electrode pass** izvēlas vienu no: viens elektrods, rupjapstrāde (samazināts elektrods) vai galapstrāde (līdz izmēram). Rupjapstrādei un galapstrādei norāda arī **Finished cavity X/Y**. Režīma elektroda samazinājums nosaka elektroda izmēru. Izmēra pārbaudē ieskaita divkāršotu dzirksteļspraugas un XY orbītas rādiusa summu. Rupjapstrādei jāpaliek gatavā dobuma iekšpusē; galapstrādei jāsasniedz tā izmērs. Elektroda gala atstatums no dibena ir elektroda samazinājums mīnus orbītas rādiuss. Galapstrādes vektoru orbītai virzienu skaitam jādalās ar četri, lai sasniegtu visas četras sienas. Orbīta, kas izdedzina par daudz vai pēc kuras galapstrādē izmērs netiek sasniegts, tiek noraidīta.

**Slāņi un nodilums.** **Layer step** var sadalīt iegremdēšanu slāņos. **Measured wear** un **Measured over** norāda zaudēto garumu attiecībā pret izdedzināto dziļumu. Abas vērtības ir jānorāda kopā. Izmērītajam nodilumam ir prioritāte pār režīmā norādīto nodiluma ātrumu; ja nav neviena no tiem, apstrāde notiek bez kompensācijas. Trajektorijas piezīmēs ir norādīts nodiluma ātrums, slāņa solis, dziļākā uzdotā gala pozīcija un atlikušais elektroda garums. Arī ar kompensāciju joprojām ir spēkā apakšas un elektroda garuma pārbaudes.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Piemēri**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Skats no sāniem: elektrods iegremdējas, pārvietojas uz vienu sienu un atgriežas.](../../../operation-paths.svg#SinkerSideBurn)

**Paredzēts:** vienas izdedzināta dobuma sienas pārvietošanai uz āru par nelielu attālumu pēc iegremdēšanas. Elektrods iegremdējas tāpat kā operācijā Sinker Burn, pēc tam ar padevi pārvietojas sāniski pa vienu asi par jūsu norādīto attālumu, atgriežas centrā un ātrgaitā paceļas. Izvēlieties to, lai ar samazināta izmēra elektrodu veiktu vienas dobuma puses galapstrādi vai iegūtu tās izmēru; vienmērīgai palielināšanai visās pusēs tā vietā izmantojiet Sinker Burn ar orbitēšanu.

Cilnes Geometry, Heights un Feeds, kā arī **Depth from** un **Depth** cilnē Passes ir tādas pašas kā operācijai Sinker Burn, ar tām pašām noklusējuma vērtībām. Orbitēšanas vietā cilnē Passes ir:

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Gājieni | Apstrādājamā siena | +X siena; vai -X siena, +Y siena, -Y siena |
| Gājieni | Sienas pārvietojums | 0.1 mm |
| Gājieni | Elektroda izmēra samazinājums | 0.2 mm (katrā pusē) |

**Pieļaujamais pārvietojums.** Elektrods katrā pusē ir mazāks par gatavo dobumu par izmēra samazinājuma vērtību; daļu no tās jau aizņem dzirksteļsprauga. Tāpēc sienu var pārvietot ne vairāk kā par samazinājumu, no kura atņemta režīma sprauga. Lielāks pārvietojums iededzinātos detaļā, un tas tiek noraidīts, ziņojumā to nosaucot; tas nekad netiek jūsu vietā saīsināts. Sākotnējie skaitļi ir melnraksts, kas jārediģē, nevis vērtības jūsu darbgaldam.

Ģenerētās trajektorijas piezīmēs ir norādīts pārvietojums un tā siena, erozijas Z un gala Z, izmēra samazinājums, dzirksteļsprauga un atlikušais pieļaujamais pārvietojums.

Operācija Side Burn piedāvā arī **Layer step**, **Measured wear** un **Measured over**. Tiek ņemts vērā tikai izmērītais aksiālais nodilums; režīma nodiluma ātrums viens pats sānu apstrādi nekompensē. Sānu pārvietojums un atgriešanās notiek pēdējā kompensētā gala pozīcijā. Sānu nodilums nepagarina sānu pārvietojumu.

## Sinker atteikumi

Nospiežot **Apply** vai izveides brīdī, par sānu apstrādes skaitļiem (katrs sākas ar "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount";
- "an electrode undersize of ... per side is not a finite, non-negative number";
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side";
- kad režīms ir norādīts, arī atteikumi par režīmu un pieļaujamo pārvietojumu, kas uzskaitīti tālāk sadaļā par Generate.

Nospiežot **Generate**, par darbgaldu un režīmu (sānu apstrādes ziņojumos ir "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ...";
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" - ierakstiet kādu no tiem cilnē Geometry;
- "machine ... states no EDM section, so no condition \"...\"" - darbgalda apraksta failā pievienojiet sadaļu `edm` ar `conditions`;
- "machine ... states no EDM condition \"...\"" - šī identifikatora nav darbgalda apraksta failā;
- "machine ...: EDM condition \"...\" states no gap" - pievienojiet šim režīmam spraugu.

Par orbitēšanu (tikai Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers";
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it";
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ...";
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius".

Par dziļumu un elektrodu (katrs sākas ar "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth";
- "the servo feed ... must be positive";
- "the cavity floor datum (...) stands above the work top (...)";
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." - apstrādājiet mazākā dziļumā vai nolaidiet bāzi, ja dobums tiešām ir dziļāks;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ...";
- "the burn floor Z ... does not enter the work (its top is Z ...)";
- "the approach plane Z ... must stand above the work top Z ..." - paceliet pieejas plakni cilnē Heights;
- Dzirksteļsprauga, kas ir tikpat liela kā erozijas dziļums: apstrādājiet dziļāk vai izvēlieties mazāku spraugu, lai elektrods ieietu sagatavē.
- Erozijas dziļums, kas lielāks par elektroda garumu: izmantojiet garāku elektrodu vai apstrādājiet mazākā dziļumā, lai turētājs paliktu virs sagataves.

Par sānu apstrādes pieļaujamo pārvietojumu (katrs sākas ar "sinker side burn:"):

- Sprauga, kas lielāka par elektroda izmēra samazinājumu: izvēlieties režīmu, kura sprauga iekļaujas samazinājumā.
- Pārvietojums, kas lielāks par izmēra samazinājuma un spraugas starpību: pārvietojiet sienu mazāk vai izmantojiet elektrodu ar lielāku izmēra samazinājumu.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)".

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
