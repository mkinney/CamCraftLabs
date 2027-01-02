> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Agie Classic Cut 2S uzdevuma izvade ar postprocesoru

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

CamCraft tieši ieraksta nominālo kontūru, resursu manifestu un detaļas skriptu. Uzdevumā sākumā ir nulle erozijas soļu. Tas pieprasa aukstās štancēšanas instrumentu tēraudu (materiāls 0001), Berco Cut 0.25 mm stiepli un mērķa virsmas raupjumu Ra 0.30 µm. Pirms piešķirat jebkādus griešanas soļus, uzstādītajā vadības sistēmā pārbaudiet faktiski spēkā esošo apstrādes tehnoloģiju. Vadības sistēma aprēķina nobīdes un apdares gājienus. CamCraft stieples centra priekšskatījumā izmanto reprezentatīvu 0.005 mm spraugu galapstrādei.

## Izvade ar postprocesoru no Wire EDM darbvietas

1. Uzstādiet **AGIECUT Classic 2S (template)** kā uzstādījuma darbgaldu. Darbgalda redaktorā atveriet **EDM** un pievienojiet režīma iestatījumu kopu (condition) ar identifikatoru **AGIE_QN2**, lomu **rough**, stieples diametru **0.25 mm** un priekšskatījuma spraugu **0.005 mm**. Lietojiet šo izmaiņu uzstādītajam darbgaldam. Postprocesora izvēlnē izvēlieties **Agie Wire EDM (AgieVision)**.
2. Definējiet pret asīm izlīdzinātu taisnstūra sagatavi, kuras izmēri plānā nepārsniedz 350 × 250 mm. Izvēlieties sagataves biezumu 15, 20, 40 vai 80 mm. Sagatavei kopā ar darba nulles punktu jāietilpst šajā laukumā. Programmā Agie Control pārbaudiet uzstādīto darba nulles punktu un pieejamo ass gājienu. CamCraft noraida profilus, kuros norādīts X vai Y ass gājiena ierobežojums, jo tā priekšskatījums nevar pārbaudīt visu vadības sistēmā glabāto trajektoriju pret šo ierobežojumu. Novietojiet pirmo, nepagriezto darba nulles punktu uz sagataves augšējās virsmas. Tā XY pozīcija nosaka uzdevuma koordinātas.
3. Izmantojiet vienu modelētu apstrādājamo detaļu un izveidojiet vienu **Wire Contour**. Diviem līdz deviņiem puansoniem no vienas sagataves izpildiet tālāk sadaļā **Noturētu puansonu grupēšana** aprakstītos soļus. Matricas atverei izpildiet tālāk sadaļā **Matricas atveres atlasīšana** aprakstītos soļus. Divām atverēm vienā plāksnē izpildiet tālāk sadaļā **Divu matricas atveru grupēšana vienā plāksnē** aprakstītos soļus. Puansonam atlasiet visu puansona modeli. Izmantojiet puansonu ar taisnām malām, vertikālām sienām un plakaniem galiem sagataves plaknēs. Skaldnes leņķī pret asīm ir atbalstītas. Ap nominālo daudzstūri atstājiet vismaz 0.4 mm sagataves materiāla. Šauriem stūriem var būt nepieciešams vairāk sagataves materiāla: postprocesors pārbauda arī abu nobīdīto skaldņu līniju krustpunktu un laukumu, ko šajā stūrī noklāj kustībā esošā stieple. CamCraft pārbauda katru stūri ar izmērīto rupjapstrādes nobīdi izvēlētajam sagataves biezumam. Sagataves rezervē ir iekļauts stieples rādiuss 0.125 mm. Dažas kontūras ar ieliektiem stūriem ir atbalstītas. Šaurs iekšējais stūris neiztur pārbaudi, ja rupjapstrādes nobīde izvēlētajam sagataves biezumam nominālajā virsotnē atstāj vairāk nekā 0.002 mm. Īsi posmi un cieši novietotas skaldnes neiztur pārbaudi, ja blakus esošās rupjapstrādes trajektorijas varētu saskarties. Puansonam jābūt taisnai ārējai skaldnei, kas ļauj ievadceļam pilnībā palikt atgriezuma pusē. Papildu ķermeņi, atlasīti apakšprofili, caurumi un pakāpes tiek noraidīti. Atlasiet 0.25 mm stiepli un režīma iestatījumu kopu **AGIE_QN2**. Iestatiet darba plaknes uz sagataves augšējo un apakšējo virsmu un norādiet, kā puansons tiek noturēts. Noturēšanas iestatījums apstiprina, ka puansons brīdī, kad tas tiek atbrīvots, ir atbalstīts. Stieplei jāpaliek vertikālai. Konusa griešana, četru asu apstrāde, pilnīga izdedzināšana (burnout), atsevišķi norādīti viegli apdares gājieni, materiāla tiltiņi un palīgierīču modeļi netiek atbalstīti.
4. Atgriezuma daļā novietojiet iepriekš izurbtas 2 mm stieples ievēršanas atveres centru. Visai atverei jāatrodas sagataves robežās. Nodrošiniet perpendikulāru pieeju taisnas skaldnes iekšējai daļai ar vismaz 3 mm garu ievadceļu un vismaz 3 mm taisnas skaldnes katrā ieejas pusē. Ģenerējiet operāciju.
5. Atveriet **Post**, izvēlieties **One program** un atstājiet vispārīgos postprocesora iestatījumus pēc noklusējuma. Sadaļā **Wire EDM technology** iestatiet **Separation cut length (mm)** uz **1.0**. Slēgtai kontūrai vērtība nulle atstāj atdalīšanu nenorādītu un bloķē postprocesoru. Par atvērtu nogriešanu skatiet **Taisnas atvērtas nogriešanas izvade ar postprocesoru**. Šis garums attiecas uz atdalīšanas posmu, ko ģenerē Agie Control. Vadības sistēmas uzdevuma priekšskatījumā pārbaudiet tā pozīciju, apdares gājienus un atbrīvošanas secību. Ievadiet virsmapi un jaunu **Job folder name**, piemēram, `PUNCH40`. Izmantojiet ne vairāk kā astoņus lielos burtus vai ciparus, sākot ar burtu. Pēc validācijas postprocesors publicē visu direktoriju. Lai saglabātu iepriekšēju uzdevumu, jaunajam piešķiriet citu nosaukumu.

### Matricas atveres atlasīšana

Izmantojiet 20 mm biezu paliekošo plāksni ar vienu caurejošu atveri, plakanām gala virsmām un vertikālām sienām. Citi plāksnes biezumi tiek noraidīti: vadības sistēma matricas ciklu pārbaudīja tikai ar 20 mm. Wire Contour cilnē **Geometry** izvēlieties **Edges** un veiciet dubultklikšķi uz vienas atveres augšējās apmales šķautnes, lai paņemtu visu apmali, vai ar Ctrl+klikšķi vai Shift+klikšķi pa vienai atlasiet tās savienotās šķautnes. Iestatiet stieples pusi uz **Die** un iestatiet **Freed piece captured**, ja uzstādījums notur atbrīvoto izgriezto gabalu. CamCraft salīdzina atlasīto apmali ar plāksnes pilna augstuma atveri. Necaurejoša kabata, ārēja šķautne vai nepilnīga apmale tiek noraidīta.

Cietķermeņa (STEP modeļa) apaļie stūri ir rakstīti kā loki. CamCraft katru loku izlasa atpakaļ no modeļa režģa, tāpat kā to dara Wire Contour, un ISO objektam ir tādi paši `G03` ieraksti kā atveres rasējumam. Tad spēkā ir **Matricas atvērums no DXF ķēdes ar taisnēm un lokiem** nosacījumi. Ja lokus nevar rakstīt, CamCraft izmanto fasetes kā taisnas sānu sienas, un noraidījums arī pasaka, kāpēc loki netika rakstīti.

Atverei no taisnām sienām jābūt izliektai (convex). Vadības sistēma matricai nobīda trajektoriju uz atveres iekšpusi, tāpēc katrs atveres stūris ir plāksnes iekšējais stūris. Katrs stūris neiztur pārbaudi, ja 20 mm rindas rupjapstrādes nobīde (0.245 mm) nominālajā virsotnē atstāj vairāk nekā 0.002 mm. Stūris ar perpendikulārām malām neiztur pārbaudi. Režģa fasetes, piemēram, piemēra fasetētajos galos, iztur pārbaudi, ja tās ir pietiekami garas, lai rupjapstrādes stūrus saglabātu atstatus vienu no otra. Starp katru sienu un sagataves malu atstājiet vismaz 0.4 mm plāksnes un sagataves materiāla.

Novietojiet visu 2 mm stieples ievēršanas atveri atveres iekšpusē. CamCraft ieiet tuvākajā taisnajā sienā, kurai ir vismaz 3 mm garš ievadceļš no ievēršanas atveres un vismaz 3 mm taisnas sienas katrā perpendikulārās ieejas pusē. Ieejas punkts paliek vismaz 0.4 mm no katras citas sienas. ISO objektā nominālā atvere ir uzskaitīta pretēji pulksteņrādītāja virzienam, sākot no ieejas, un uzstādījuma skripts norāda matricas pusi (`c_die`).

### Divu matricas atveru grupēšana vienā plāksnē

Izmantojiet vienu paliekošo plāksni ar tieši divām caurejošām atverēm, vienu uzstādījumu, 20 mm sagatavi un vienu un to pašu **AGIE_QN2** stieples režīma iestatījumu kopu abām operācijām. Plāksnei jābūt vienīgajam modelim, un nedrīkst būt ievietota rasējuma. Katrai atverei izveidojiet vienu **Wire Contour**. Atlasiet katras atveres augšējo apmali, katrai atverei ievadiet savu atsevišķu stieples ievēršanas atveri šīs atveres iekšpusē un apstipriniet tās izgrieztā gabala noturēšanu. Katrai atverei jāatbilst iepriekš sadaļā **Matricas atveres atlasīšana** minētajiem noteikumiem. Starp abiem griešanas laukumiem gar X vai Y atstājiet brīvu plāksnes joslu. Katra darba griešanas laukumā ietilpst atvere, tās stieples ievēršanas atvere, 3 mm ievadceļš, tālākais rupjapstrādes stūris un stieples rādiuss 0.125 mm. Ģenerējiet abas operācijas un ar postprocesoru izvadiet tās jaunā uzdevuma mapē, kuras nosaukumā ir ne vairāk kā septiņas rakstzīmes. CamCraft noraida puansonu un matricu vienā grupā, vienu un to pašu atveri, kas atlasīta divas reizes, plāksni ar citu atveru skaitu un AGIE_BERCO_RA035.

Palaidiet oriģinālo divu atveru piemēru no projekta saknes direktorija.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Mapē `DUODI20` ir divi ISO faili, viens SBR un viens SBL. Kreisajā darbā `CUT1` stiepli ievērš punktā X−35.5 Y0. Labajā darbā `CUT2` stiepli ievērš punktā X24.5 Y0. Abi darbi norāda matricas pusi (`c_die`) un atsaucas uz vienu CCB030 kvalitāti. Katram darbam piešķiriet TECCUT rindu.

Bezsaistes vadības sistēmas pārbaudē pēc TECCUT katram darbam bija redzams **Matrijs** un `CCB030[4]` ar nobīdēm 0.245, 0.155, 0.140 un 0.134 mm uz tā atveres iekšpusi. Formālā pārbaude neziņoja par kļūdām. Grafiskajā attēlojumā vispirms tika izgriezts abu atveru galvenais gājiens, pēc tam abas 1 mm atdalīšanas, tad trīs `CUT1` apdares gājieni un trīs `CUT2` apdares gājieni. Neviena griešanas kustība nešķērsoja plāksni starp atverēm. Atbalstiet abus izgrieztos gabalus, pirms vadības sistēma atbrīvo katru atdalīšanas posmu. Pirms uzdevuma palaišanas vadības sistēmas priekšskatījumā pārbaudiet katru uz iekšpusi vērsto nobīdi un abu izgriezto gabalu atbrīvošanu.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2 nobīdes atkarībā no sagataves biezuma

Agie Control aprēķināja šīs stieples centra nobīdes uz sintētiska taisnstūra puansona taisnajām ārējām skaldnēm. Visi izmēri ir milimetros. AgieVision uzdevums nosūta nominālo ģeometriju. Vadības sistēmā glabātā tehnoloģija pielieto katru nobīdi. Postprocesora pārskatā ir nosauktas izvēlētā biezuma nobīdes. Pārbaudiet tās vadības sistēmā pirms GRAFICHECK un FORMALCHECK.

| Sagataves biezums | Rupjapstrāde | Apdares gājiens 1 | Apdares gājiens 2 | Apdares gājiens 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Drošības attāluma pārbaude noapaļo rupjapstrādes nobīdes un stieples rādiusa summu uz augšu līdz nākamajai milimetra desmitdaļai. Šiem četriem biezumiem uz taisnas skaldnes tas dod 0.4 mm. Smailā stūrī postprocesors atsevišķi pārbauda nobīdīto līniju savienojuma smaili (miter) šim biezumam. Citi biezumi tiek noraidīti. Tiem nepieciešami savi mērījumi vadības sistēmā.

### Ra 0.35 µm pieprasīšana vienam 20 mm puansonam

Vienam slēgtas daudzstūra formas puansonam no 20 mm bieza aukstās štancēšanas instrumenttērauda CCB030 vietā varat pieprasīt kvalitāti **CCB035**. Pievienojiet uzstādītu mašīnas režīmu ar ID **AGIE_BERCO_RA035**, rupjapstrādes lomu **rough**, stieples diametru **0.25 mm** un priekšskatījuma spraugu **0.005 mm**. Wire Contour režīma laukā atlasiet **AGIE_BERCO_RA035**. Projekta fails saglabā šo izvēli. Uzdevums pieprasa **Ra 0.35**, **Te 1.50** un **Tkm 1.00** ar ieslēgtu ātruma opciju (vadības sistēmā **Snelheid**) un atspējotām pārējām divām opcijām. Uzdevums neaktivizē nevienu tehnoloģiju: pēc importēšanas darbā redzams **CCB035[0]**. Visi pārējie uzdevuma faili ir tādi paši kā CCB030 gadījumā.

Bezsaistes vadības sistēmā šī pieprasījuma TECCUT galvenē redzams **TYPE:VS**, un TECCUT iepriekš atlasa Ra 0.35 tehnoloģiju **`estbca25nsn060b035020`**. Identificējiet tehnoloģiju pēc šī nosaukuma. Skaitlis pirmajā TECCUT kolonnā ir atbilstības attālums, kas mainās atkarībā no pieprasījuma; tas nav rindas numurs. Kad šī tehnoloģija ir piešķirta, darbam ir **5 darba gājieni** (galvenais griezums un četri apdares gājieni) ar šādām nobīdēm: **0.234, 0.189, 0.154, 0.139 un 0.129 mm**. Pēdējais apdares gājiens virzās galvenā griezuma virzienā un beidzas uz kontūras skaldnes. Ja galvene, iepriekš atlasītā tehnoloģija, gājienu skaits vai nobīdes atšķiras, apstājieties un negrieziet. Ra ir pieprasītā vērtība; virsmu var izmērīt tikai pēc reāla griezuma.

CamCraft noraida AGIE_BERCO_RA035 citiem sagataves biezumiem, matricas atvērumam, atvērtai nogriešanai, puansonu grupai un DXF riņķa līnijai vai skrejceļa formai. Neviens fails netiek ierakstīts. Šiem uzdevumiem izmantojiet AGIE_QN2.

Palaidiet `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` ar izvadi jaunā mapē `FINE20`.

### Cobra Cut D 0.25 mm pieprasīšana vienam 40 mm puansonam

Vienam slēgtas daudzstūra formas puansonam no 40 mm bieza aukstās štancēšanas instrumenttērauda varat izmantot Cobra Cut D 0.25 mm stiepli. Pievienojiet uzstādītu mašīnas režīmu ar rupjapstrādes lomu **rough**, stieples diametru **0.25 mm** un priekšskatījuma spraugu **0.005 mm** un atlasiet to Wire Contour režīma laukā. Katrs režīms pieprasa savu kvalitātes nosaukumu:

| Režīms | Kvalitāte | Pieprasījums | Gājieni | Nobīdes, mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, trīs opcijas atspējotas | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, trīs opcijas atspējotas | 3 | 0.245, 0.165, 0.140 |

Gan gabalam, gan darbam ir iestatīta stieple **Cobra Cut D 0.25**. Uzdevums saglabā 1 mm atdalīšanas posmu. CamCraft rupjapstrādes drošo atstarpju pārbaudēm izmanto kvalitātes pirmo nobīdi. Nobīdes iegūtas no diviem sintētiskiem bezsaistes uzdevumiem. Tās ir kustības vērtības; virsmu var izmērīt tikai uz reālas detaļas. Pirms TECCUT piešķiršanas pārbaudiet, vai vadības sistēmā redzama Cobra Cut D 0.25, pieprasītā kvalitāte un gājienu skaits. Ja kaut kas no tā atšķiras, apstājieties un negrieziet.

CamCraft noraida AGIE_COBRA_RA030 un AGIE_COBRA_RA070 citiem sagataves biezumiem, matricas atvērumam, atvērtai nogriešanai, puansonu grupai un DXF riņķa līnijai vai skrejceļa formai. Neviens fails netiek ierakstīts.

## Izmēģiniet sintētisko puansonu

Projekta saknes mapē palaidiet pievienoto skriptu ar lokālu CamCraft darbvirsmas CLI būvējumu.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skripts importē oriģinālu 40 × 20 × 20 mm taisnstūra puansonu, novieto to 80 × 60 × 20 mm sagatavē un iestata stieples ievēršanas punktu X−30 Y0. Tā postprocesora izsaukums atlasa atdalošo griezumu ar `options: {separationLengthMm: 1.0}`. Uzdevumā sagataves augša ir Z0. Mapē `PUNCH40` ir nominālā kontūra failā `PUNCH40.ISO`, tās importēšanas atsauce failā `PUNCH40.SBR` un gabals, sākumpunkts un pieprasītā kvalitāte failā `PUNCH40.SBL`. Jau esoši galamērķi tiek noraidīti. Lai izveidotu citu uzdevumu, rediģējiet izvades nosaukumu skriptā.

Slīpai ieejai palaidiet `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` ar jaunu galamērķi `POLY20`. Šim piecstūra puansonam ir slīpa ieejas skaldne ar attiecību 3:4. No tā stieples ievēršanas cauruma X−20.5 Y6 pievirzīšanās punktam X−12.5 Y0 notiek perpendikulāri šīs skaldnes vidū.

Ieejas skaldnei ar attiecību 7:10 palaidiet `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript`. Uzdevumā `SLOPE20` urbtais caurums paliek punktā X−20.5 Y6. Tā perpendikulārā ieeja atrodas starp ISO koordinātām ar pieciem cipariem aiz komata. CamCraft var pārvietot ieeju līdz 0.00001 mm atkritumu virzienā, saglabājot pievirzīšanās posmu, vietu atdalīšanai un rupjapstrādes gājiena drošo atstarpi. Abi uzdevumi, tāpat kā taisnstūra puansona uzdevums, atveras ar nulle erozijas soļiem.

20 mm platam un 1 mm dziļam uz iekšu vērstam robam palaidiet `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript`. Uzdevumā `NOTCH20` ieeja ir punktā X−20 Y0 no cauruma punktā X−30 Y0. Roba nominālā virsotne ir punktā X0 Y9. Uzdevums, tāpat kā pārējie uzdevumi, atveras ar nulle erozijas soļiem.

Matricas atvērumam palaidiet `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript`. Skripts atlasa visu augšējo malu 60 × 60 × 20 mm plāksnei 70 × 70 × 20 mm sagatavē. Atvērumam ar 38 malām ir taisnas sienas pie X±12.5 un fasetēti pusapaļi gali. Uzdevumā `DIE20` ieeja sienā ir punktā X−12.5 Y0 no cauruma punktā X−5.5 Y0. Tas atveras ar nulle erozijas soļiem. Tā uzstādījuma skripts ir puansona uzstādījums ar matricas pusi.

## Noturētu puansonu grupēšana

Izmantojiet vienu uzstādījumu ar 20 mm sagatavi un diviem līdz deviņiem pilniem modelētiem puansoniem. Katram puansonam izveidojiet **Wire Contour**. Visiem atlasiet puansona modeli, stieples pusi **Punch** un vienu un to pašu stieples instrumentu un režīmu **AGIE_QN2**. Katrai operācijai norādiet savu stieples ievēršanas caurumu un katram puansonam atsevišķi apstipriniet noturēšanu. Katram modelim jābūt vienas operācijas puansonam. Cits modelis, ievietots rasējums, matricas atvērums, atvērta nogriešana vai desmitā operācija tiek noraidīta.

Starp katra puansonu pāra pilnajām griešanas zonām saglabājiet brīvu joslu gar X vai Y, arī starp diviem puansoniem, kas programmā neatrodas blakus. Katra puansona zona ietver cietķermeni, stieples ievēršanas caurumu, 3 mm pievirzīšanās posmu, 20 mm rindas tālāko rupjapstrādes stūri un 0.125 mm stieples rādiusu. CamCraft noraida uzdevumu, ja divas zonas nav atdalītas, un ziņojumā ir nosaukti abi darbi. Šī pārbaude var noraidīt dažus drošus ieliktus vai diagonālus izkārtojumus.

Izvēlieties jaunu uzdevuma nosaukumu, kurā ir ne vairāk kā septiņi burti un cipari. Postprocesors katram ISO objektam nosaukumam pievieno vienu ciparu, piemēram, `PAIR201.ISO` un `PAIR202.ISO`. Vienīgajā SBR failā ir uzskaitīti visi ISO objekti, un vienīgajā SBL failā ir viena grupa ar darbiem `CUT1`, `CUT2` un tā tālāk programmas secībā. Visi darbi izmanto sagataves nulles punktu un vienu pieprasīto kvalitāti. Katrs darbs atveras ar nulle erozijas soļiem. Piešķiriet TECCUT katram darbam. Vadības sistēmas priekšskatījumā pārbaudiet katra darba profila un atdalīšanas secību un stieples ievēršanas caurumu. Vadības sistēma var pabeigt visu puansonu profila gājienus, pirms sāk to atdalošos griezumus.

Palaidiet oriģinālo piemēru no repozitorija saknes mapes:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Kreisais taisnstūra puansons sākas punktā X-30 Y0. Labais piecu malu puansons sākas punktā X1 Y0. Kopējiet visus četrus mapes `PAIR20` failus kopā.

Trīs puansonu piemērs izveido `TRIO20` uzdevumu ar pieciem failiem. Režģa piemērs novieto deviņus taisnstūra puansonus ar 32 mm soli uz 120 × 100 × 20 mm sagataves un ieraksta vienpadsmit failus mapē `NINE20`. Katrs puansons sākas 13 mm pa kreisi no sava centra.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Taisnas atvērtas nogriešanas izvade ar postprocesoru

Izmantojiet 20 mm biezu aukstās štancēšanas instrumenttēraudu, Berco Cut 0.25 mm un AGIE_QN2. Modelējiet paliekošo cietķermeni kā vienu prizmu pilnā augstumā. Atlasiet taisnu, X vai Y asij paralēlu sienas šķautni, kas sniedzas līdz taisnstūra sagataves pretējām skaldnēm. Sadaļā **Geometry** izvēlieties **Left** vai **Right** tā, lai, ejot pa atlasīto ķēdi, griezuma sprauga atrastos atkritumu pusē. Noņemiet atzīmi **Start hole stated**. AgieVision postprocesors katru nominālā griezuma galu pagarina par 4 mm ārpus materiāla, gaisā. Katrā galā tas izmanto atsevišķu perpendikulāru pievirzīšanos.

Nostipriniet abus iegūtos gabalus neatkarīgi vienu no otra. Spīles nedrīkst atrasties nevienā vietā stieples trajektorijā, 4 mm galu posmos un abos 3 mm pievirzīšanās posmos. Rupjapstrādes gājiens atdala atgriezumu pirms trim turpmākajiem apdares gājieniem. Ja ir tikai uztvērējs, atgriezums var izkustēties. Centrējiet sagatavi uzstādīto X un Y asu gājienu viduspunktos. Sadaļā **Passes** apstipriniet **Both pieces clamped through all passes** un **Stock centered in installed XY travel**. Postprocesors pārbauda ārpus materiāla esošos galu posmus, pievirzīšanās punktus, darba nulles punktu un stieples darba apjomu attiecībā pret centrēto 350 × 250 mm asu gājienu. Tas izmanto 20 mm rindas rupjapstrādes nobīdi (0.245 mm) plus 0.125 mm stieples rādiusu. Izmantojiet izskrējiena drošības attālumu 3.6 mm vai mazāku.

Izvēlieties **Agie Wire EDM (AgieVision)**, iestatiet **Separation cut length (mm)** uz nulli un izvēlieties jaunu izvades mapi. CNC vadības sistēma secīgos gājienos pamīšus maina kustības virzienu pāri detaļai. Pēc TECCUT četri 20 mm rindas gājieni ir nobīdīti par 0.245, 0.155, 0.140 un 0.134 mm atkritumu virzienā. Pirms apstrādes apskatiet formālo pārbaudi un attēlotos četrus griešanas gājienus.

Palaidiet jebkuru no abiem oriģinālajiem piemēriem no repozitorija saknes mapes:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Piemēri atlasa sintētiskas 80 × 60 × 20 mm sagataves pretējās puses. Katrs no tiem ieraksta vienu AgieVision uzdevumu ar nosaukumu `LOWER20` vai `UPPER20`. Katrs uzdevums atveras ar nulle erozijas soļiem un bez atdalošā griezuma. Kreisajam uzdevumam ir puse `c_left`, un labajam uzdevumam ir `c_right`. Ieejas punkts `stp1` un izejas punkts `stp2` atrodas 4 mm aiz pretējām sagataves skaldnēm un 3 mm no līnijas uz atkritumu pusi. Pirms formālās pārbaudes vadības sistēmā piešķiriet atbilstošo TECCUT rindu.

## Puansons no DXF riņķa līnijas vai skrejceļa formas

Izveidojiet 20 mm biezu taisnstūra sagatavi, importējiet vienu DXF profilu un novietojiet to uz sagataves augšpuses. Izveidojiet vertikālu **Wire Contour** puansonu ar noturētu (captured) atbrīvoto gabalu. Sadaļā **Geometry** izvēlieties puansona kontūras noslēgto ķēdi. Ķēdei jābūt vienam DXF `CIRCLE` vai ovālai formai (racetrack) no divām taisnēm un diviem pieskarīgiem pusapaļiem `ARC` elementiem ar vienādu rādiusu. Taisnajām malām jābūt vismaz 6 mm garām. Pārējai rasējuma ģeometrijai jāpaliek nost no griezuma.

Ģenerators un stieples likumi izmanto daudzstūri, kas aptver katru patieso loku 0.000025 mm robežās. AgieVision ISO objektā ir nominālie loki: `G03` ieraksti ar precīziem loku centriem kā inkrementālām `I` un `J` vērtībām. Vadības sistēma pielieto savu stieples nobīdi. Uzstādījuma skripts ir tāds pats kā modelētajam puansonam.

AgieVision uzdevumam ir šādi ierobežojumi:

- Ovālajai formai (racetrack) taisnās malas ir paralēlas X vai Y. Novietojiet stieples ievēršanas atveri vismaz 3 mm ārpus taisnas malas tā, lai katrā perpendikulārās ieejas pusē būtu vismaz 3 mm šīs malas.
- Riņķa rādiuss ir no 6 līdz 15 mm. Novietojiet stieples ievēršanas atveri uz horizontāla vai vertikāla rādiusa, vismaz 3 mm aiz riņķa līnijas. ISO objekts sākas šajā riņķa līnijas punktā, un tajā ir divi pusloki. Vadības sistēma 1 mm atdalīšanu izpilda gar riņķa līniju.
- Centriem, rādiusam un loku galiem jāatrodas uz ISO režģa ar pieciem cipariem aiz komata.
- Sagatavei jāsniedzas vismaz 0.4 mm aiz katra loka galējā punkta, un visai atverei jāatrodas sagataves iekšpusē. Pārējai rasējuma daļai jāpaliek ārpus šī paša laukuma.

Matricas atvērumi ar lokiem, citi sagataves augstumi un grupas tiek noraidīti. Palaidiet oriģinālos piemērus no repozitorija saknes mapes, katru ar jaunu izvades vietu:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

Uzdevumā `RACE20` ir R10 ovālā forma (racetrack), pārvietota un pagriezta par 90 grādiem, ar noapaļoto galu centriem X−6 Y1 un X10 Y1. Uzdevumā `CIRCLE20` ir R10 riņķis ar atveri pie X−17 Y0. Uzdevumā `NORTH15` ir R15 riņķis ar atveri pie X0 Y22.

## Puansons no izliektas DXF cilpas ar pieskarīgām taisnēm un lokiem

Puansons var būt arī noslēgta DXF ķēde no `LINE` un `ARC` elementiem, kas nav riņķis vai ovālā forma (racetrack). Izvēlieties ķēdi tāpat kā ovālajai formai. Jāievēro šādi nosacījumi:

- Katrā savienojumā jābūt pieskarei, un cilpai jābūt izliektai: katrs loks griežas pretēji pulksteņrādītāja virzienam ap puansonu, ne vairāk kā par 180 grādiem. Lokiem var būt dažādi rādiusi no 0.5 līdz 20 mm.
- Cilpai ir vismaz viena taisna mala un ne vairāk kā 128 segmenti.
- Vismaz viena taisna mala ir paralēla X vai Y. Novietojiet stieples ievēršanas atveri vismaz 3 mm ārpus šīs malas tā, lai katrā perpendikulārās ieejas pusē būtu vismaz 3 mm šīs malas. Pārējās malas var būt slīpas.
- Visiem savienojumiem un loku centriem jāatrodas uz ISO režģa ar pieciem cipariem aiz komata. Postprocesors režģa vienībās pārbauda precīzu rādiusa kvadrātu abos katra loka galos un pieskares virzienu katrā savienojumā.
- Sagatavei jāsniedzas vismaz 0.4 mm aiz katra cilpas galējā punkta, un visai atverei jāatrodas sagataves iekšpusē. Pārējai rasējuma daļai jāpaliek ārpus šī paša laukuma.

Ģenerators un stieples likumi izmanto daudzstūri ar līdz pat 2,048 (diviem tūkstošiem četrdesmit astoņām) virsotnēm, kas aptver katru patieso loku 0.000025 mm robežās. AgieVision ISO objekts saglabā katru nominālo galapunktu un loka centru. Vadības sistēma pielieto savu stieples nobīdi katram lokam un katrai taisnei.

Palaidiet oriģinālos piemērus no repozitorija saknes mapes, katru ar jaunu izvades vietu:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

Uzdevumā `ROUND20` ir četri stūru loki ar pārmaiņus 6 un 4 mm rādiusu un atvere pie X0 Y−21. Uzdevumā `THREEARC` ir trīs R5 loki, kas aptver aptuveni 143.13, 126.87 un 90 grādus, slīpa taisna mala un atvere pie X12 Y−12.

## Matricas atvērums no DXF ķēdes ar taisnēm un lokiem

Noslēgta DXF ķēde no `LINE` un `ARC` elementiem var būt viens matricas atvērums 20 mm plāksnē. Atvērumam var būt ieliekumi: plāksnes daļas var izvirzīties tajā iekšā. Iestatiet stieples pusi uz **Die**, izvēlieties ķēdi tāpat kā puansonam, novietojiet stieples ievēršanas atveri atvēruma iekšpusē un iestatiet **Freed piece captured**. Jāievēro šādi nosacījumi:

- Katrs loks tangenciāli savienojas ar blakus elementiem. Asā stūrī var satikties tikai divas taisnas sienas.
- Ass stūris, kurā plāksne izvirzās atvērumā, tiek pieņemts: vadības sistēma apved stiepli ap to. Plāksnes ass iekšējais stūris netiek pieņemts, ja rupjapstrādes nobīde (0.245 mm) virsotnē atstāj vairāk nekā 0.002 mm. Tur izmantojiet noapaļojumu.
- Lokam, kas pretēji pulksteņrādītāja virzienam ejošā atvērumā griežas pretēji pulksteņrādītāja virzienam (plāksnes iekšējais noapaļojums), rādiusam jābūt lielākam par rupjapstrādes nobīdi 0.245 mm. Vadības sistēma mazāku loku nenoraida: tā izlaiž šo loku katrā darba gājienā, kura nobīde ir lielāka, un izgriež asu stūri. CamCraft šādu loku noraida. Visu loku rādiusi ir no 0.5 līdz 20 mm.
- Sienas, kas neatrodas blakus viena otrai, ir viena no otras tālāk nekā divas rupjapstrādes nobīdes plus garākais rupjapstrādes stūris, apmēram 1 līdz 1.2 mm.
- Vismaz viena taisna siena ir paralēla X vai Y. Novietojiet atveri atvēruma iekšpusē vismaz 3 mm attālumā no šīs sienas tā, lai katrā perpendikulārās ieejas pusē būtu vismaz 3 mm šīs sienas. Visa 2 mm atvere atrodas vairāk nekā 1 mm no jebkuras sienas, un taisnais pievadceļš paliek vairāk nekā 0.4 mm no jebkuras citas sienas. CamCraft ieiet tuvākajā šādā sienā.
- Visiem savienojumiem un loku centriem jāatrodas uz ISO režģa ar pieciem cipariem aiz komata, un abos katra loka galos rādiusu kvadrātiem jābūt vienādiem. Vadības sistēma pārvieto centru lokam, kura rādiusi nedaudz atšķiras, un neattēlo trajektoriju, ja tie atšķiras vairāk.
- Starp katru atvēruma sienu un loka galējo punktu un sagataves malu atstājiet vismaz 0.4 mm plāksnes materiāla. Cita rasējuma ģeometrija nedrīkst pieskarties atvērumam vai ieiet tajā.

ISO objektā nominālais atvērums ir uzskaitīts pretēji pulksteņrādītāja virzienam, sākot no ieejas, ar `G01`, `G02` un `G03` ierakstiem un inkrementāliem `I`/`J` centriem. Uzstādījuma skripts ir matricas uzstādījums (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

Uzdevumā `REENT20` ir R2 stūri, zobs ar diviem asiem galiem uz labās sienas, mēlīte ar R4 apaļu galu uz augšējās sienas un atvere pie X0 Y−7. Vadības sistēmas programmatūras bezsaistes kopijā uzdevums tika importēts ar nulle soļiem, pieņēma TECCUT rindu 20 mm biezumam un izturēja FORMALCHECK. Attēlojumā bija redzams rupjapstrādes gājiens atvēruma iekšpusē, koncentrisks loks katram noapaļojumam, apaļš pagrieziens pie katra zoba gala un 1 mm atdalīšanas posms pirms ieejas.

## Uzdevuma atvēršana vadības sistēmā Agie Control

Glabājiet visus uzdevuma mapes failus kopā. Puansonu grupā katram darbam ir viens ISO objekts: importējiet katru no tiem. Vadības sistēmas failu pārvaldniekā atveriet **Imp/exp** un importējiet ISO objektu mapē **ISO Sys**. Pēc tam importējiet SBL mapē **SBL Sys**, atstājot atbilstošo SBR blakus SBL. Detaļu sarakstā izvēlieties **New workpiece → Script Files**, atlasiet importēto SBL un apstipriniet ar **OK**.

Atlasiet jaunizveidoto detaļu. Pēc atkārtotas importēšanas agrāka detaļa var saglabāt savus apstrādes soļus. Salīdziniet jaunā darba ISO ģeometriju un stieples ievēršanas atveri ar uzstādījumu. Pārbaudiet, vai jaunajam darbam redzams **[0]**. Šajā brīdī **FORMALCHECK** jāziņo par nedefinētu tehnoloģiju.

1. Jaunajā darbā atveriet **Work Details**. Pārbaudiet tēraudu **0001**, stiepli **Berco Cut 0.25**, izvēlēto sagataves augstumu (**15**, **20**, **40** vai **80 mm** puansonam, **20 mm** matricai) un faktiski spēkā esošo darba kvalitāti. Pieprasītās **CCB030** vērtības ir **Ra 0.30**, **Te 1.50** un **Tkm 1.00**, ar trim atspējotām opcijām. Kvalitātei **CCB035** pieprasītais Ra ir **0.35**, un ātruma opcija ir ieslēgta. Pārbaudiet abas opcijas, ko parāda vadības sistēma. Sistēmā jau saglabātā kvalitātē ar tādu pašu nosaukumu var būt citas vērtības.
2. Ja kāda redzamā vērtība atšķiras, šajā darbā izmantojiet **Quality → Define**, lai izvēlētos pieprasītās vērtības. Pirms turpināt, apstipriniet spēkā esošos iestatījumus.
3. Atveriet **Technology**, izvēlieties **TECCUT** un atbilstošajā rindā izvēlieties **Assign**. Apskatiet izveidotos soļus. Rupjapstrādes un apdares gājienu nobīdēm jāsakrīt ar izvēlētā sagataves biezuma rindu sadaļā [QN2 nobīdes pēc sagataves biezuma](#qn2-offsets-by-stock-thickness) tādā pašā secībā. Postprocesora pārskatā ir nosauktas tās pašas četras nobīdes. Kvalitātei **CCB035** tā vietā pārbaudiet tehnoloģijas nosaukumu un piecas nobīdes sadaļā **Ra 0.35 µm pieprasīšana vienam 20 mm puansonam**. Matricas plāksne un atvērts nogriezums vienmēr ir 20 mm biezi, tāpēc tiem izmanto 20 mm rindu. 20 mm sagatavei nobīdes ir **0.245, 0.155, 0.140 un 0.134 mm**.
4. Palaidiet **FORMALCHECK**. Pārbaudiet kļūdas un brīdinājumus. Saglabājiet detaļu un palaidiet **GRAFICHECK**. Pārbaudiet iestatīto XY nullpunktu un ass gājienu, pievirzīšanos no urbuma un kompensāciju: puansonam ārpusē, matricas atvērumam iekšpusē. Pārbaudiet 1 mm atdalīšanas griezumu, tīrgriezumu secību un balstu puansona vai izgrieztās serdes atbrīvošanai. CamCraft neuzdod manuālu pauzi pirms atdalīšanas griezuma.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28lv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=lv&commit=485ba2026fa8702e87091060be95f53cab10e857) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28lv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=lv&commit=485ba2026fa8702e87091060be95f53cab10e857).
