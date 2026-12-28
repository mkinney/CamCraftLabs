+++
title = "Operācijas"
description = "Operāciju veidi, to iestatījumu cilnes un instrumenta trajektoriju ģenerēšana."
sort_by = "weight"
weight = 3
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Operācija ir viens apstrādes solis: instruments, apstrādājamais laukums un tas, kā to griezt. Lentē redzamas operāciju grupas, ko var izpildīt uzstādītais darbgalds, tāpēc frēzmašīnas dokumentā nav virpošanas operāciju, bet virpas dokumentā nav 3D frēzēšanas. Virpošanas-frēzēšanas darbgaldam (virpai ar piedziņas instrumentiem) redzamas abas.

## Operāciju veidi

| Grupa | Operācijas |
|---|---|
| 2D frēzēšana | Face (gala virsma), Contour (kontūru frēzēšana), Pocket (kabata), Slot (rieva), Trochoidal slot (trohoidāla rieva), Slot Undercut (rievas apakšgriezums), Trace (līknes apvilkšana), Adaptive (adaptīvā apstrāde), Offset (nobīde), Engrave (gravēšana), V-Carve (V veida gravēšana), Chamfer (fāzīte), Circular (apļveida apstrāde), Thread (vītne) |
| 3D frēzēšana | 3D Pocket (kabata), 3D Finish (galapstrāde), Deburr (atskarpju noņemšana) |
| Urbumu apstrāde | Urbšana, Urbuma izvirpošana, Zondēšana |
| Daudzasu apstrāde | 5-Axis Contour (piecu asu kontūru frēzēšana), 5-Axis Parallel (piecu asu paralēlā apstrāde), Swarf, Adv. Swarf, Rotary Contour (rotācijas kontūru frēzēšana), Rotary Parallel (rotācijas paralēlā apstrāde), Rotary Offset (rotācijas nobīde), Rotary Flow (rotācijas plūsma), Rotary Guided (rotācijas vadītā apstrāde), Multi-Axis Rough (daudzasu rupjapstrāde), 5-Axis Flow (piecu asu plūsma), Multi-Axis Contour (daudzasu kontūru frēzēšana), Multi-Axis Deburr (daudzasu atskarpju noņemšana) |
| Virpošana | Facing (gala virsmas apvirpošana), Profile Rough (profila rupjapstrāde), Profile Finish (profila galapstrāde), Groove Rough (rievas rupjapstrāde), Groove Finish (rievas galapstrāde), Part (detaļas nogriešana), Threading (vītņgriešana), Chamfer (fāze), Taper (konuss), Multi-Pass (vairāku gājienu virpošana), Form (formas virpošana), Bore (urbuma izvirpošana) |
| Plazma | Plazmas profils, Centrpunkta iesišana |
| Stieples EDM | Wire Contour (stieples kontūrgriešana) |
| Iegremdēšanas EDM | Sinker Burn (tilpuma erozija), Side Burn (sānu tilpuma erozija) |
| Ūdens strūkla | Ūdens strūklas profils |
| Lāzers | Lāzera profils |

Katram 3D frēzēšanas veidam ir sava sadaļa ar tā iestatījumiem, noklusējumiem un biežākajiem atteikumiem lapā [3D frēzēšanas operācijas](@/guide/operations/operations-3d.md).

Dažiem veidiem ir vairākas stratēģijas. 3D veidi aptver adaptīvo rupjapstrādi pa līmeņiem, apstrādi nemainīgā Z augstumā, paralēlo, grēdiņu, radiālo, spirālveida, morfēšanas, plūsmas, iekšējo stūru un stāvo/lēzeno virsmu galapstrādi. Urbšana aptver centrēšanas, urbšanas, pakāpeniskās urbšanas, dziļurbšanas, vītņurbja un urbuma izvirpošanas ciklus, un **Detect holes** jūsu vietā atrod modelī urbumus. Frēzēšanas operācijas var arī indeksēt (3+2 apstrāde) sasvērtā plaknē uz darbgalda, kas spēj sagāzt.

Katram 2D frēzēšanas un urbumu apstrādes veidam ir sava sadaļa ar tā iestatījumiem, noklusējumiem un biežākajiem atteikumiem lapā [2D frēzēšanas operācijas](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Iestatījumu cilnes

Operācijas lapā iestatījumi ir sagrupēti cilnēs. Veidam redzamas tikai tās cilnes, kurās tam ir iestatījumi. Izņēmums ir 2D kontūru frēzēšana: tās lapa ir viena sakļaujamu grupu kolonna ar statusa joslu augšpusē (skatiet [2D kontūru frēzēšana](@/guide/operations/operations-2d.md#2d-contour)).

Cilnes ir šādas:

- **Geometry:** instruments un tas, ko griezt. Skata logā izvēlieties skaldnes, šķautnes vai cilpas, pēc tam, ja veidam ir apstrādes laukums, iestatiet ierobežojošo robežu, nobīdi, pagarinājumu un papildu vai atvērtās robežas. Ja **Source** ir iestatīts uz Selection (atlase), poga **Align WCS (3-2-1)** ir redzama tikai veidiem, kas pieņem bāzes elementu izvēli (plakana skaldne, taisnu šķautņu ķēde un virsotne vai urbums). Rotary Flow (rotācijas plūsma), Rotary Guided (rotācijas vadītā apstrāde), Multi-Axis Contour (daudzasu kontūru frēzēšana), Wire Contour (stieples kontūrgriešana), Sinker Burn (tilpuma erozija) un Sinker Side Burn (sānu tilpuma erozija) šādas izvēles nepieņem, tāpēc tām pogas nav.
- **Heights:** drošais augstums, atvirzīšanas augstums, augšējais un apakšējais augstums un tas, no kurienes katru mēra.
- **Passes:** sānu pielikšana, pielikšanas dziļums, galapstrādei atstātais materiāls un paša veida stratēģijas iestatījumi.
- **Lead in / Lead out:** kā instruments ieiet griezumā, pārvietojas starp līmeņiem un iziet no griezuma, kā arī savienojošās kustības starp griezumiem.
- **Feeds:** vārpstas ātrums un padeves ātrumi.
- **Machine:** tikai dažiem veidiem, kas vada savu darbgalda funkciju.

Izmaiņas lapā netiek piemērotas, līdz noklikšķināt uz **Apply** vai {{ <icon name="act-generate" /> }} **Generate**. Tās piemēro arī **Close** un pāreja uz citu lapu; **Discard edits** lapas papildu izvēlnē tās atmet. Piemērotas izmaiņas var atsaukt ar Ctrl+Z (Cmd+Z operētājsistēmā macOS).

Katram virpošanas veidam ir sava sadaļa ar tā iestatījumiem, noklusējumiem un biežākajiem atteikumiem lapā [Virpošanas operācijas](@/guide/operations/operations-turning.md).

## Ko izvēlas klikšķis

**Pick** pogām dīkstāvē ir viegls atlases krāsas tonis. Aktivizētai pogai ir pilna atlases krāsa un kontūra. Tā tiek atzīmēts aktīvais izvēles mērķis. Novietojiet kursoru virs izvēlētas skaldnes, šķautnes vai stūra skata logā, lai cilnē Geometry izceltu attiecīgo rindu.

Visas lapas, kurās izvēli veic skata logā (operācijas ģeometrija, robežas, uzstādījuma izlīdzināšana, palīgierīces salāgojumi, darba sākumpunkts), ievēro vienu un to pašu noteikumu:

- **Skaldne ir visa skaldne.** Klikšķis jebkurā vietā uz plakanas skaldnes vai gludas liektas sienas izvēlas to visu, nevis kādu no trijstūriem, ar kuriem modelis ir uzzīmēts.
- **Klikšķis izvēlas vienu skaldni; dubultklikšķis izvēlas tangenciālās skaldnes.** Vienkāršs klikšķis izvēlas vienu skaldni zem kursora. Dubultklikšķis pievieno skaldnes, kas no tās turpinās bez lūzuma (noapaļojumu un sienas, ko tas savieno), tajā pašā atsaukšanas solī kā pirmais klikšķis. Režīma Face padoms to pasaka: "Click: one face · Double-click: tangent faces" (klikšķis: viena skaldne · dubultklikšķis: tangenciālās skaldnes). Atlase ar rāmi paņem vienu elementu par katru plakanu vai liektu skaldni. **Do not touch** ievēro to pašu noteikumu: klikšķis aizsargā vienu skaldni, bet dubultklikšķis aizsargā tangenciālo joslu.
- **Šķautne ir īsta modeļa šķautne:** vieta, kur divas skaldnes satiekas ar lūzumu, vai loksnes atvērtā mala. Līnijas starp trijstūriem skaldnes iekšpusē vai apkārt gludai sienai nekad nevar izvēlēties.
- **Punkts ir stūris**, kur satiekas modeļa šķautnes, vai vaļējas šķautnes gals. Virsotne skaldnes iekšpusē vai uz apaļas šķautnes nav punkts.
- **Tikai tas, ko redzat.** Klikšķis izvēlas priekšā esošo virsmu, bet šķautni vai stūri tikai tad, ja tas tur ir redzams. Cauri detaļai nekas, kas atrodas aiz tās, netiek izvēlēts; pagrieziet skatu, lai tam piekļūtu.
- **Tikai tas, ko lapa prasa.** Pie modeļa elementa stūris ir prioritārs pār šķautni un šķautne pār skaldni, bet tikai starp tiem veidiem, ko lapa pieņem: plakni izvēlas ar skaldni, tāpēc tā nekad nepiesaistās šķautnei.

Šķautņu režīmā tiek izvēlēta skaldne starp šķautnēm, ja zem kursora nav šķautnes; Alt+click (operētājsistēmā macOS Option+click) izvēlas vienu šķautnes segmentu, nevis visu ķēdi. Tas pats noteikums attiecas uz izvēlēm, ko mākslīgā intelekta aģents veic caur MCP pēc elementa ID: ID, ko ar klikšķi nevarētu izvēlēties, tiek noraidīts, ziņojumā to nosaucot.

## Secība

Postprocesors izvada operācijas tādā secībā, kādā tās uzskaitītas pārlūkā. Kādu secību izvēlēties un kāpēc, aprakstīts sadaļā [Operāciju secība](@/guide/check-and-post/order-of-operations.md).

## Griešanas receptes

Griešanas recepte saglabā tādas operācijas iestatījumus, kas griezusi labi, lai tos varētu atkal izmantot citai ģeometrijai. Tajā ir operācijas veids, tās instruments, visi parametri (dziļumi, pielikšanas dziļums, padeves, materiāla tiltiņi, pievirzīšanās un atvirzīšanās kustības, slīpās ieiešanas) un spēkā esošais sagataves materiāls. Receptes tiek glabātas jūsu pašu recepšu bibliotēkā, nevis dokumentā.

- **Saglabāšana:** pārlūkā ar peles labo pogu noklikšķiniet uz operācijas un izvēlieties **Save as Cut Recipe**. Ierakstiet **Recipe name** un noklikšķiniet uz **Save**. Ja nosaukums bibliotēkā jau ir, pirms šīs receptes aizstāšanas tiek prasīts apstiprinājums.
- **Lietošana:** ar peles labo pogu noklikšķiniet uz rindas **Operations** un izvēlieties **Apply Cut Recipe…**. Izvēlieties recepti, pēc tam noklikšķiniet uz **Apply to Current Pick**, lai pievienotu operāciju modelim vai ģeometrijai, ko izvēlējāties pirms saraksta atvēršanas, vai uz **Apply to Stock**. Jaunā operācija ir viens atsaukšanas solis, un tā netiek ģenerēta, kamēr jūs to neģenerējat.

Recepte tiek noraidīta, ziņojumā to nosaucot, ja tās instrumenta dokumentā vairs nav vai ja tās materiāls nav spēkā esošais materiāls; attiecas arī visas jaunas operācijas pārbaudes. Caur MCP to pašu dara `save_cut_recipe`, `list_cut_recipes` un `apply_cut_recipe`. Atvērtajā logā aģenta `save_cut_recipe`, `rename_cut_recipe` vai `delete_cut_recipe` gaida, līdz jūs atļaujat faila rakstīšanu.

Šī recepte nav tas pats, kas ūdens strūklas vai lāzera instrumenta griešanas dati (katram materiālam un biezumam) lapā [Darbgaldi](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Ģenerēšana

{{ <icon name="act-generate" /> }} **Generate** aprēķina instrumenta trajektoriju un pārbauda to. Operācija var būt vienā no trim stāvokļiem (to rāda tās ikona pārlūkā):

- {{ <icon name="badge-never" /> }} **Never generated:** instrumenta trajektorija nekad nav ģenerēta.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** kopš ģenerēšanas ir mainījies kaut kas, no kā tā ir atkarīga (modelis, sagatave, instruments, darba koordinātu sistēmas nulles punkts vai pašas iestatījumi). Ģenerējiet to vēlreiz.
- {{ <icon name="badge-ok" /> }} **Up to date:** kešatmiņā saglabātā instrumenta trajektorija atbilst tās ievaddatiem.

Darbvirsmas lietotnē instrumenta trajektorija tiek ģenerēta fonā. Kamēr tas notiek, skatloga augšdaļas vidū esošā kartītē redzams **Ģenerēšana** ar operācijas nosaukumu, "(2 of 5)", ja savu kārtu gaida vēl citas operācijas, pagājušās sekundes, progresa josla un poga **Cancel generation**. Kartīte pazūd, kad trajektorija ir gatava, kad ģenerēšana tiek noraidīta (iemesls paliek kartītē **Issues**) vai kad jūs to atceļat. Atcelšana saglabā veco trajektoriju un atmet gaidošās operācijas.

Tikmēr logs paliek lietojams: varat griezt skatu, atlasīt un rediģēt. Ja operāciju tās ģenerēšanas laikā rediģējat, atsaucat vai dzēšat, tās rezultāts tiek atmests un ziņojums prasa ģenerēt to vēlreiz, tāpēc vecs rezultāts nekad nepārraksta jaunākus iestatījumus. **Regenerate all stale** izmanto to pašu fona procesu un progresa kartīti. Visa partija tiek pievienota kā viens atsaucams solis. **Cancel generation** aptur partiju, neaizstājot vecās trajektorijas. Atsevišķa Generate, ko tikmēr palaižat, gaida, līdz partija beidzas.

Ja CamCraft nevar aprēķināt drošu trajektoriju kādai operācijas daļai {{ <icon name="badge-warning" /> }}, tas jums nedod daļēju vai uzminētu: ģenerēšana apstājas ar ziņojumu, kurā nosaukts vainīgais iestatījums vai ģeometrija. Kustības, ko pārbaudes atzīmē kā nedrošas, ir iezīmētas skatlogā, un, noklikšķinot uz ziņojuma, kurā nosaukta vieta, to var parādīt skatā.

### Stāvoklis Failed, progress un Cancel

Noraidīta ģenerēšana rada ceturto stāvokli, **Failed**: operācija saglabā iemeslu un vietu, rāda iemeslu tur, kur tā rāda operācijas stāvokli, un postprocesors to nekad neizvada. Par to, kas šo stāvokli noņem, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Kamēr uzdevums tiek izpildīts, operācijas lapa un progresa kartīte rāda, cik tālu tas ir. 3D operācija rāda procentus vai "step 7" (solis), ja tiek skaitīti tikai soļi. 2D operācija procentus nerāda: kartīte skata augšā rāda operāciju, pagājušās sekundes un tukšu joslu, bet operācijas lapas statusa rindā ir tikai "Generating". Josla aizpildās un procenti parādās tikai tad, ja ģenerators zina kopējo apjomu. Procentu vērtība nekad neiet atpakaļ, un 100 % tā rāda tikai tad, kad trajektorija ir gatava.

**Cancel generation** pārklājumā aptur fona procesu tā nākamajā pārbaudē. Atcelts uzdevums neieraksta ne instrumenta trajektoriju, ne vēstures ierakstu, tāpēc nekad neģenerēta operācija tāda arī paliek, bet veca trajektorija saglabā savu statusu — aktuāla vai novecojusi. Cancel notīra arī rindā gaidošos uzdevumus un Regenerate All kārtu. 2D ģenerators tiek apturēts tikai tā divās pārbaudēs: atcelšana pēc otrās pārbaudes atmet rezultātu, bet aprēķins var tikt pabeigts fonā. Operācijas neatrisinātās problēmas, tostarp neizdevušās operācijas problēmas, tiek rādītas arī [kartītē Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Pārbaude

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }}, kad paslēptas) vienlaikus parāda visas kešatmiņā saglabātās instrumenta trajektorijas.
- {{ <icon name="act-simulate" /> }} **Simulate** atskaņo programmu uz sagataves. Atskaņošanas kartītē skata apakšā ir pogas atpakaļ, atskaņot vai pauzēt un uz priekšu, laika skala ar vienu nosauktu segmentu katrai operācijai, laiks, ātrums un **Stop**, ar ko iziet no simulācijas. Noklikšķiniet uz laika skalas vai velciet pa to, lai pārvietotu atskaņošanas pozīciju; noklikšķiniet uz operācijas nosaukuma, lai pārietu uz tās sākumu. Turiet peles kursoru virs laika skalas daļas, kas atbilst operācijai, lai izlasītu tās nosaukumu, laiku, sākumu un beigas. Visu operāciju laiki kopā veido kopējo laiku. Laika skala neieskaita instrumentu maiņas, pauzes un uzstādījumu maiņas. Tie ir simulācijas laiki: tajos izmantoti darbgalda ātrumi, un ātrā pārvietošana līdz operācijai tiek ieskaitīta šajā operācijā. Tie atšķiras no aplēsēm instrumentu sarakstā, operācijas lapā, iestatīšanas kartē un MCP, kur katras operācijas paša trajektorija tiek rēķināta ar ātro pārvietošanu 100 mm/s un katrai instrumenta maiņai pieskaitītas 20 s. Ja logs ir par zemu kartītei, Pause un Stop paliek nelielā joslā skata apakšējā labajā stūrī. **Next op** (Page Down) un **Previous op** (Page Up) aptur atskaņošanu operācijas sākumā, rādot sagatavi tādu, kādu to atstāj iepriekšējās operācijas. Rādījumā ir nosaukta operācija un instruments, kas griež, ar tā T numuru. Neliela atzīme laika skalā rāda katru instrumenta maiņu, un katra segmenta paskaidre norāda tā operācijas T numuru. Ja logs ir par zemu atskaņošanas vadībai, neliela josla skata apakšējā labajā stūrī saglabā **Pause** (vai **Play**) un **Stop**, tāpēc atskaņošanu vienmēr var apturēt.
- {{ <icon name="tree-stock" /> }} **Deviate** salīdzina apstrādāto sagatavi ar modeli un iekrāso vietas, kur palicis materiāls vai kur programma iegriezusies detaļā. **Frame rest** un **Frame gouge** pārvieto skatu uz attiecīgi sliktāko vietu katrā no šiem gadījumiem.

Daudzasu veidiem, Probe, Plasma Profile, Waterjet Profile, Laser Profile un EDM veidiem (Wire Contour, Sinker Burn, Sinker Side Burn) katram ir sava uzziņu lapa ar iestatījumiem, noklusējuma vērtībām un biežākajiem atteikumiem: [Daudzasu operācijas](@/guide/multi-axis/operations-multiaxis.md), [Mērīšana ar taustu](@/guide/operations/operations-probing.md), [Plazmas griešana](@/guide/operations/operations-plasma.md), [Ūdens strūklas griešana](@/guide/operations/operations-waterjet.md), [Lāzergriešana](@/guide/operations/operations-laser.md) un [Stieples un iegremdēšanas EDM](@/guide/operations/operations-edm.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
