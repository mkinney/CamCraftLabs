+++
title = "Pirmā palaišana"
description = "Logs, lente un pirmā instrumenta trajektorija."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Vispirms izmēģiniet pārlūkprogrammā

Ja šīs vietnes laidienam ir pārlūkprogrammas versija, [CamCraft pārlūkprogrammā](@/app.md) to atver, neko neinstalējot (nepieciešama pārlūkprogramma ar WebGL2: aktuāla Chrome, Firefox, Edge vai Safari versija), tāpēc varat apskatīt tālāk aprakstīto logu; ja šādas versijas nav, tas minētajā lapā ir norādīts, un sākumlapā ir pateikts, kurš gadījums ir spēkā. Pārlūkprogrammas versija atver modeli vai projektu ar pārlūkprogrammas failu atlasītāju. Save un Save As lejupielādē projektu. Post lejupielādē programmu, ja Output ir iestatīts uz vienu apvienotu programmu; atsevišķs fails katrai operācijai tiek noraidīts. Arī iestatīšanas karte, instrumentu saraksts, apstrādātās sagataves STL un instrumentu bibliotēkas eksports tiek lejupielādēti kā faili. Failu komandas, kurām nepieciešama mape vai atlasītājs, kāda pārlūkprogrammai vēl nav (nesenie faili, motīvu faili, palīgierīču faili un palīgierīču bibliotēka, kā arī daži eksporti, piemēram, Agie pārbaudes fails, profila DXF un turētāju faili), ir pelēkotas vai tiek noraidītas, norādot iemeslu statusa rindā. Reālam darbam instalējiet [darbvirsmas versiju](@/guide/getting-started/install.md).

## Logs

Šajā lapā īsinājumtaustiņi ir norādīti ar Ctrl. Sistēmā macOS tā vietā spiediet Cmd (Cmd+N, Cmd+O un tā tālāk): tur CamCraft tos piesaista komandu taustiņam.

- **Lietotnes josla** ir tumšā josla pašā augšā. Tās kreisajā pusē ir CamCraft nosaukums un izvēlnes **File**, **Edit**, **View**, **Operations**, **Window** un **Help**; pēc tam ātrās darbības **Save**, **Undo** un **Redo**, poga **Home** (sākuma lapa, skatīt tālāk) un atvērtā dokumenta cilne ar aizvēršanas pogu. Labajā pusē ir **Donate**, **Feedback**, **Help** un **Settings**. Katra izvēlne tiek veidota no tās pašas komandu tabulas kā lente, tāpēc komanda ir tikai vienā izvēlnē, un rinda, kas atver dialoglodziņu, beidzas ar "…". **Operations** uzskaita Setups, Stock un Origin, vienu apakšizvēlni katrai operāciju sadaļai, Generate, kā arī Simulate, Paths un Deviate. **View** ir apakšizvēlne **Panels** (parādīt vai paslēpt pārlūka, rekvizītu, darbgaldu un AI Chat rūtis, rūšu izkārtojumi, izkārtojuma atiestatīšana) un apakšizvēlne **Theme** (motīvi, **Browse…** un krāsu redzes režīmi). Ja logs ir pārāk šaurs, izvēlnes, kas neietilpst, tiek pārvietotas aiz izvēlnes **More**.
- **Lente** ir kartīte zem lietotnes joslas. Tās cilnes seko darba secībai: **Setup**, viena cilne katrai operāciju sadaļai, ko darbgalds spēj izpildīt, **Simulate** un **Post**. Frēzēšanas darbgaldam ir Setup, 2D, 3D, Drill, Multi-axis, Simulate un Post; virpai ir Setup, Drill, Turn, Simulate un Post. Atverot operāciju, tiek izvēlēta tās sadaļas cilne. Katras grupas nosaukums ir zem tās pogām (cilnē Setup: File, Setup, Edit un View; sadaļas cilnē: Create, Toolpath, Inspect un Output; cilnē Simulate: Playback, Stock un View; cilnē Post: Output un File). Noklikšķiniet uz grupas nosaukuma, lai atvērtu izvēlni ar visām grupas komandām. Logā, kura augstums ir vismaz 800 punkti, pogām ir uzraksti; zemākā logā rindā redzamas tikai ikonas, un katras pogas paskaidre norāda tās komandu. Šaurā logā pogas kļūst šaurākas, pēc tam grupa sakļaujas vienā pogā un tad izvēlnē **»** rindas galā; neviena komanda netiek izlaista. Ar kreiso un labo bulttaustiņu pārvietojas starp cilnēm.
  - **Setup:** grupā File ir {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (modeļa importēšana, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projekts, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) un **Save As** (Ctrl+Shift+S). Grupā Setup ir {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (darba koordinātu sistēmas nulles punkts) un {{ <icon name="tools" /> }} **Tools**. Grupā Edit ir **Undo** (Ctrl+Z) un **Redo** (Ctrl+Y). Grupā View ir **Panels** un **Theme**. **Panels** parāda vai paslēpj Browser, Properties, Machines un AI Chat. **Panel setups...** saglabā rūšu izkārtojumus; **Reset layout** atjauno noklusējuma izkārtojumu.
  - **Darbgalda režīms** (Milling, Turning, Mill-turning) ir viena poga ciļņu rindas kreisajā pusē. Noklikšķiniet uz tās un pēc tam uz rindas, lai pārslēgtu darbvietu.
  - **Operāciju cilnes** ir atkarīgas no darbgalda režīma. Frēzēšanas režīmā ir **2D**, **3D**, **Drill** un **Multi-axis**; virpai ir **Turn**. Grupā Create ir uzskaitītas operācijas. Ar peles labo pogu noklikšķiniet uz operācijas, lai to piespraustu (ne vairāk kā četras piespraustas). Grupā Toolpath ir {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) un **Delete**. Grupā Inspect ir {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) un {{ <icon name="act-frame-all" /> }} **Frame** (F). Grupā Output ir **Post** (Ctrl+P).
  - Sadaļas cilnē tās operācijas ir parādītas rindā. Ja cilne ir pārāk šaura, pēdējās sakļaujas aiz pogas **More**, kas uzskaita tās visas. Pelēkotas operācijas paskaidrē ir norādīts iemesls.
  - **Simulate:** atskaņojiet instrumenta trajektoriju ar **Simulate**, salīdziniet apstrādāto sagatavi, izmantojot **Deviate**, parādiet **Paths** vai izmantojiet **Frame**, lai ietilpinātu ainu skatā.
  - **Post:** {{ <icon name="act-post" /> }} **Post** izraksta programmu; **Save** un **Save As** saglabā projektu.
  - **Search commands** ir lauks ciļņu rindas labajā galā. Nospiediet **S** (kad tastatūras fokuss nav nevienā teksta laukā) vai noklikšķiniet uz lauka, ierakstiet daļu no nosaukuma, cilnes, grupas vai izvēlnes ceļa un nospiediet Enter vai noklikšķiniet uz rindas, lai izpildītu komandu neatkarīgi no tā, kurā cilnē tā ir. Komanda, ko pašlaik nevar izpildīt, sarakstā ir pelēkota.
  - **Fold** sakļauj lenti līdz tās ciļņu rindai, lai skats iegūtu komandu rindas vietu; **Open** to atgriež. CamCraft saglabā šo izvēli arī nākamajai palaišanai.
- **Pārlūks** uzskaita dokumenta saturu: {{ <icon name="tree-part" /> }} modeļus, {{ <icon name="tree-setup" /> }} uzstādījumus ar to {{ <icon name="tree-stock" /> }} sagatavi, {{ <icon name="tree-machine" /> }} darbgaldu, {{ <icon name="act-post" /> }} postprocesoru, {{ <icon name="tree-fixture" /> }} palīgierīces un {{ <icon name="tools" /> }} griezējinstrumentus, kā arī {{ <icon name="tree-op-group" /> }} operācijas.
  - Katrai operācijas rindai ir stāvokļa vārds: **current**, **never** (vēl nav ģenerēta), **stale**, **review**, **refused** (postprocesors to noraida) vai **blocked**. Klusa rinda vai rinda ar brīdinājumu rāda savu vārdu rindas galā; rindai ar stāvokli stale vai review, kā arī rindai ar brīdinājumiem ir arī brīdinājuma zīme. Noraidītai vai bloķētai rindai, kā arī rindai, kuras ģenerēšana neizdevās, vārda vietā ir kļūdas zīme un poga "Show ... in Issues" (ar operācijas nosaukumu). Šī poga atver kartīti Issues pie attiecīgās rindas, kur ir paskaidrots iemesls. Teksts, kas parādās, novietojot kursoru, sākas ar stāvokļa vārdu un operācijas veidu un satur rindas brīdinājumus.
  - Rindas sakļauj ar to bultiņām, un acs ikona rindā to paslēpj vai parāda. Radiopoga uzstādījuma rindā padara to par aktīvo uzstādījumu. Velciet operāciju, lai mainītu secību programmā: nometot uz rindas augšējiem 30 procentiem, operācija tiek novietota pirms šīs rindas, bet nometot uz pārējās daļas - pēc tās.
  - Kokā darbojas tastatūra: bulttaustiņi pārvietojas pa rindām, taustiņi Left un Right sakļauj un izvērš, Enter atver rindu tāpat kā klikšķis, un F2 pārdēvē modeļu grupu.
  - Dokumenta instrumenti ir loga **Tool library** pārziņā - to atver ar lentes šūnu Tools vai šī pārlūka izvēlni View: tajā ir uzskaitīti visi instrumenti, un katru var atvērt, rediģēt un dzēst. Zem uzstādījuma **Tools in this setup** uzskaita instrumentus, kurus izmanto uzstādījuma operācijas, kopā ar to instrumentu numuriem.
  - Ja uzstādījumam nav mašīnas, rindā Machine ir redzams **not set** ar brīdinājuma zīmi; klikšķis atver mašīnas lapu.
  - Kamēr programmā nav nevienas operācijas, pārlūka apakšā ir padoms "Setup first: machine, stock and work zero, then the operations in program order." (vispirms uzstādījums: mašīna, sagatave un darba koordinātu sistēmas nulles punkts, pēc tam operācijas programmas secībā).
  - Tas pats stāvoklis, brīdinājumu skaits un postprocesora atteikumu skaits ir redzams joslā Properties, kapsulās, pārlūka rindā un statusa rindā. Operācija, kuru postprocesors atsaka, nekad nerāda "OK" vai "up to date" (aktuāla).
- **Īpašību rūtī** ir redzama tā elementa lapa, ko esat atlasījis. Instrumentam tajā ir šī instrumenta iestatījumi; instrumentu bibliotēku pārlūko atsevišķā logā **Tool library** (skatiet [Instrumenti](@/guide/set-up/tools.md)).
- **Skatlogā** ir redzams modelis, sagatave, instrumenta trajektorijas un simulācija. Tas aizņem vietu, ko atstāj brīvu pārlūka un īpašību kartītes, un tiek zīmēts zem tām. Tam nav cilņu joslas.
- **Ziņojumi** parādās kā nelieli paziņojumi skatloga apakšējā labajā stūrī. Parasts ziņojums pēc dažām sekundēm pazūd; atteikums vai brīdinājums paliek, līdz to aizverat. Atteikta postprocesora izvade un neizdevies imports paliek arī kartītē **Issues**.
- **Statusa joslā** apakšā labajā pusē ir trīs etiķetes: **mērvienības**, **darba koordinātu sistēmas nulles punkts**, ko izmanto uzstādījuma postprocesors (piemēram, G54 vai `preset 1` Heidenhain postprocesorā), un **postprocesors**. Novietojiet kursoru virs etiķetes, lai izlasītu, kas tā ir. Josla nerāda operāciju skaitu. **Regenerate all stale** darbojas fonā ar norises kartīti un pogu **Cancel**, un logs paliek lietojams.

### Kartītes, sakļaušana un kapsulas

Pārlūks, īpašību rūts un pārējās rūtis ir kartītes ar noapaļotiem stūriem, nelielu atstarpi starp tām un maigu ēnu. Darbvieta izmanto SolidCraft paneļu pārvaldības komponentu: kartīti var atvērt, aizvērt, sakļaut, mainīt tās izmēru, sakraut kaudzē un padarīt peldošu, kā arī saglabāt izkārtojumu kā paneļu uzstādījumu (**View > Panels**). Vecākā būvējumā saglabātie paneļu uzstādījumi ielādes laikā tiek pārveidoti. Ja paneļu uzstādījumu nevar pārveidot, tas tiek noraidīts, paziņojumā nosaucot tā nosaukumu, un paliek noklusējuma izkārtojums; ielāde nekad nepārraksta saglabāto failu, tāpēc vecāks būvējums to joprojām var nolasīt.

Sakļaujiet sānu kartīti, un tā paliek savā vietā kā virsraksta josla: satveršanas rokturis, virsraksts ar stāvokli teksta veidā un izvēršanas bultiņa kolonnas augšpusē un atvērtās kartītes platumā. Pārējā kolonnas daļa atbrīvojas skatam. Viens klikšķis uz bultiņas atkal atver kartīti tajā pašā vietā un izmērā. Klikšķis vai vilkšana uz sakļautas joslas skatā neko neatlasa un to negroza. Sakļaušana ir skata stāvoklis: tā nav komanda un neko nepievieno atsaukšanas vēsturei (Undo).

### Skatlogā

- **Display kapsula** apakšā centrā ir skatloga rīkjosla. Tajā ir **Display** un pēc noklusējuma skata vadīklas: skats no priekšas, skats no augšas, skats no labās puses un izometriskais skats, orbitēšana, panoramēšana, tālummaiņa un visa ietilpināšana skatā. Instrumenta trajektorijas un karkasa attēlojuma slēdzis noklusējuma joslā nav iekļauti. Instrumenta trajektorijas parādiet ar **Paths** lentes grupā Inspect, bet karkasa attēlojumu izvēlieties izvēlnē Display, sadaļā **Display mode**. Abas pogas var atkal ielikt joslā. Noklikšķiniet ar peles labo pogu uz rīkjoslas vai atveriet **Settings > Viewport toolbar**, lai pievienotu pogu (citi skati, projekcija, instrumenta trajektorijas, karkass, Generate, Simulate, Post), noņemtu pogu, pārvietotu to pa kreisi vai pa labi vai atjaunotu noklusējuma pogas. Joslā var būt ne vairāk kā 12 pogas. Šī izvēle tiek saglabāta jums, nevis projektā. Pārējie rīki (Move, Rotate, atlasīšana caurskatot, Orbit, Pan, Zoom, pasaules asis, projekcija) ir izvēlnē Display, grupā **Tools** tās augšpusē. Šaurā skatā kapsula sarūk līdz vienai pogai Display, un tās izvēlnē rīkjoslas pogas ir uzskaitītas kā rindas. Tā paliek redzama, kamēr skats ir vismaz 128 punktus plats un 260 punktus augsts; mazākā skatā nav ne kapsulas, ne skata kompasa.
- **Measure features** (rinda izvēlnes Display grupā **Look at**, taustiņš **I** vai **Measure** komandu meklēšanā Search commands) atver paneli **Measure**. Kamēr rīks ir ieslēgts, rinda ir atzīmēta; izvēlieties to vai vēlreiz nospiediet **I**, lai rīku aizvērtu. Noklikšķiniet uz detaļas, palīgierīces vai sagataves skaldnes, šķautnes vai punkta: pirmā atlase nolasa tā elementu (skaldnes augstumu, laukumu un normāli, urbuma diametru un dziļumu, šķautnes garumu, punkta X Y Z), bet otra atlase pievieno dX, dY, dZ, taisnās līnijas attālumu un divām paralēlām plakanām skaldnēm - atstarpi starp tām. Rādījumi ir aktīvā uzstādījuma WCS (noklusējums) vai World koordinātās, un tie norāda, cik precīzs ir modeļa režģis. Mērīšana neko nemaina un nepievieno atsaukšanas soli. Caur MCP tos pašus rādījumus sniedz `measure`.
- **Padomu rinda** zem kapsulas nosauc aktīvo ievades veidu. Miera stāvoklī tajā ir uzskaitītas peles darbības. Skārienekrāna žesta gadījumā tā rāda pieskārienu, orbitēšanu ar vienu pirkstu, panoramēšanu ar diviem pirkstiem un tālummaiņu ar savilkšanas žestu. Precīzā skārienpaliktņa žesta gadījumā tā rāda panoramēšanu un tālummaiņu ar savilkšanas žestu. Vilkšanas laikā rinda nosauc arī kameras režīmu.
- **Augstumu leģenda** augšējā kreisajā stūrī uzskaita atvērtās operācijas augstumus, katru ar tā krāsu un vērtību. Z augstums skatā ir redzams kā plakana plakne. Rotācijas operācijā augstums, kas ir rādiuss, ir redzams kā caurspīdīgs cilindrs ap rotācijas asi, un tā vērtība sākas ar "R".
- **Move types leģenda** augšējā kreisajā stūrī uzskaita skatā redzamo instrumenta trajektoriju kustību veidus (Feed - padeve, Plunge - iegremdēšana, Rapid - ātrgaita), katru ar tā trajektorijas krāsu. Tā ir redzama, kad ir redzamas trajektorijas, un cilnē Simulate. Kamēr ir atvērta operācijas grupa Heights, tā dod vietu augstumu leģendai, tāpēc abas kartītes nekad neatrodas vienlaikus.
- **Virziena bultiņas** uz trajektorijas ir mazas aizpildītas bultiņas otrā krāsā (zilganzaļas tumšajā skatlogā). To izmērs visos tālummaiņas līmeņos paliek aptuveni vienāds, un garai trajektorijai garā padeves posmā ir viena bultiņa.
- **Skata kompasam** skata augšējā labajā stūrī ir seši asu gali. Noklikšķiniet uz gala, lai skatītos gar šo asi; noklikšķiniet uz tā vēlreiz, lai skatītos no pretējās puses. **Home** ietilpina skatā visu ainu, un vilkšana uz kompasa groza skatu. Izometriskais skats ir rīkjoslas poga **Iso**. Paraksts zem kompasa nosauc aktīvo darba koordinātu sistēmas nulles punktu un skatu.
- **Noklusējuma skats** ir no operatora puses, no priekšas un augšas (+X, -Y, +Z).
- **WCS page** pelēkotas ceturtdaļapgrieziena pogas uzvedņu tekstā paskaidro, kāpēc tā ir pelēkota. Rindas Flip X, Flip Y un Flip Z izskatās kā pogas.

### Izskats un kontrasts

Saskarnē izmantota SolidCraft krāsu palete, IBM Plex fonti un tā kontrasta noteikums: iebūvētajās tēmās pamatteksta kontrasts ir vismaz 4.5:1, bet sekundāro uzrakstu kontrasts - vismaz 3:1. Atvērtās operācijas cilnei un iespējotajām galvenajām pogām ir tumšāks akcenta aizpildījums, lai to uzraksti atbilstu šim noteikumam. Kapsula **Donate** ir vienkārša lietojumprogrammas joslas vadīkla pašas joslas tonī, lai **Generate** paliktu vienīgā galvenā darbība. Brīdinājumi, kļūdas un veiksmīgas izpildes paziņojumi saglabā savas krāsas. Logiem, dialoglodziņiem un izvēlnēm ir tieva apmale, apaļāki stūri un ēna, un veidlapu vadīklas (izvēles rūtiņas, pogas, nolaižamie saraksti, skaitļu lauki) ir no komplekta; skaitļu lauks, kuru atstājat, neko neierakstot, saglabā precīzu vērtību.

Novietojiet kursoru virs jebkuras lentes pogas, lai izlasītu, ko tā dara. Pelēkota operācija uzvednē paskaidro iemeslu, piemēram, "No tool yet - add one (Setup > Tools)" (vēl nav instrumenta - pievienojiet to) vai "No stock yet - set up stock first (Setup > Stock)" (vēl nav sagataves - vispirms iestatiet sagatavi).

Visi Windows, Linux un macOS īsinājumtaustiņi un peles žesti ir lapā [Tastatūra un pele](@/guide/getting-started/keyboard-and-mouse.md).

### Sākuma lapa

Ja palaižat CamCraft, nenorādot failu, tas no jauna atver projektu, kas bija atvērts pēdējās korektās aizvēršanas brīdī, ja ir ieslēgta opcija **Reopen the last project at start** (Settings > Appearance). Pretējā gadījumā tas paneļu vietā parāda sākuma lapu. Lapā ir uzskaitīti jūsu nesenie projekti, jaunākie vispirms. Noklikšķiniet uz projekta, lai to atvērtu. Projekta fails, kura vairs nav savā vietā, ir pelēkots un atzīmēts ar **(missing)**; novietojiet virs tā kursoru, lai redzētu, kur tas atradās. Lapā ir arī **Open project…**, **New project** un **Back to the project**.

Poga **Home** lietotnes joslā jebkurā laikā atkal parāda šo lapu. Lai atgrieztos pie dokumenta, nospiediet to vēlreiz vai izvēlieties **Back to the project**. Lapa aizveras pati, kad mainās dokuments, piemēram, kad tiek atvērts projekts. Atverot projektu no šīs lapas, vispirms tiek vaicāts, ja jums ir nesaglabātas izmaiņas, tāpat kā jebkurā projekta atvēršanas reizē. Lentē tiek rādīts versijas numurs, ja tam pietiek vietas.

### Projekta piemēra atvēršana

Laidiena pakotnē projektu piemēri ir mapē `examples` blakus programmai. Cilnes **Setup** grupā File izvēlieties {{ <icon name="file-import" /> }} **Open**, pēc tam **Open example** un izvēlieties projektu. Sarakstā šīs mapes projektu faili (`.cc` un `.camproj`) ir parādīti nosaukumu secībā. Ja mapē to nav, ierakstā ir teksts **No example projects**. Šī ieraksta nav, ja trūkst mapes, un pārlūka versijā. Atverot piemēru, vispirms tiek vaicāts, ja jums ir nesaglabātas izmaiņas, tāpat kā jebkurā projekta atvēršanas reizē.

### Faila atvēršana no komandrindas

Darbvirsmas izpildfails komandrindā pieņem vienu failu:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Modeļa fails tiek importēts; projekta fails tiek atvērts. Kopā ar ceļu var norādīt opcijas. Nelasāms fails, nezināms paplašinājums vai vairāki failu ceļi izraisa statusa ziņojumu `open refused` un atstāj tukšu projektu. Par atbalstītajiem paplašinājumiem un atšķirību no rīka bez grafiskās saskarnes skatiet [Komandrinda](@/guide/automate/cli.md#open-a-file-in-the-window). Ja bez grafiskās saskarnes atver projektu, kura saistītais modeļa fails kopš pēdējās saglabāšanas ir mainījies, projekts tik un tā tiek atvērts: mainītais fails tiek importēts no jauna, un atvēršana netiek uzskatīta par neizdevušos.

### Ko redzat pēc dokumenta atvēršanas

Atverot dokumentu, kamera tiek iestatīta uz atvērto detaļu un sagatavi, tāpēc skata griešana notiek ap detaļu, nevis ap iepriekšējā skata mērķa punktu. Lai jebkurā laikā atkal ietilpinātu tos kadrā, nospiediet F. Virpai skata logā darbvārpstas ass ir novietota no kreisās uz labo, bet šķērssuports – uz augšu (virpošanas-frēzēšanas darbgalds, t. i., virpa ar aktīvajiem instrumentiem, saglabā frēzēšanas skatu). Tas maina tikai skatu, nevis darba koordinātu sistēmas nulles punktu vai postprocesēto programmu.

### Paziņojumi par atjauninājumiem

Darbvirsmas lietotne startēšanas laikā pārbauda GitHub Releases, ne biežāk kā vienreiz 24 stundās. Kad tā atrod jaunāku versiju, lentē parādās **Update available: vX.Y.Z**. Atlasiet to, lai pārlūkā atvērtu laidiena piezīmes. Lai izslēgtu pārbaudes startēšanas laikā, noņemiet atzīmi **Check for updates** sadaļā **Settings**.

### Par programmu

**Settings** ir sadaļa **Par programmu**: kas ir CamCraft, uzturētāja un repozitorija saites, būvējuma **Version**, **Build time** un **Source commit**, saites uz trešo pušu paziņojumiem un CamCraft licenci, kā arī **Contributors** saraksts ar publiskajiem GitHub lietotājvārdiem. Saraksts ir saglabāts būvējumā un tiek rādīts bezsaistē; būvējumā, kurā tā nav, tas ir norādīts. Boti, uzturētājs un atteikumu sarakstā iekļautie lietotājvārdi netiek uzskaitīti. CamCraft nav atkarīgs no Autodesk, kam pieder preču zīme HSMWorks.

### Motīvi un ekrāna lasītāji

Lente, tās grupu uzraksti, operāciju cilnes un pārlūka koks izmērus un krāsas ņem no motīva, tāpēc teksts un simboli ir skaidri salasāmi gan motīvā Horizon Day, gan Teal Night. Pārlūka rindām, to acs slēdžiem un konteksta izvēlnes rindām ir pieejamības etiķetes, tāpēc ekrāna lasītājs vai automatizēts tests var tos nosaukt.

**Settings** lapas **Appearance** motīvu sarakstā vispirms ir **Dark** un **Light**, pēc tam SolidCraft izskata iebūvētie motīvi, piemēram, Nord, Gruvbox, Tokyo Night un SolidCraft 95. Īsie motīvu saraksti (**View > Theme** un lentes motīva poga) beidzas ar **More themes…**, kas atver šo lapu. Motīvs maina logus, izvēlnes un paneļus; 3D skats saglabā Dark vai Light fonu, tāpēc trajektorijas, kustības un brīdinājumi visos motīvos ir vienādi salasāmi. **Browse…** ielādē motīva failu paša CamCraft formātā vai SolidCraft motīvu formātā. Motīvs, ko aktīvais krāsu redzes režīms nevar nolasīt, tiek noraidīts jau izvēles brīdī, un ziņojumā tas ir nosaukts vārdā ("theme not selected: ..."), un nekas nemainās.

### Līniju platums un kropļojumu nogludināšana

Lietotnes joslā atveriet **Settings** un pēc tam atlasiet **Graphics**, lai iestatītu, kā skata logs zīmē:

- **Line width** (1, 1.5, 2 vai 3 pt; noklusējums ir 1.5) nosaka trajektoriju, augstuma plakņu, kontūru un asu līniju platumu. Šīm līnijām malas vienmēr ir gludas.
- **Anti-aliasing** (Off, 2x vai 4x; noklusējums ir 4x) nogludina modeļu un sagataves malas. 4x izmanto visvairāk grafikas atmiņas; ja integrētā grafikas mikroshēma ir lēna, samaziniet šo vērtību. Skaits, ko grafikas ierīce nepiedāvā, tiek parādīts, bet to nevar izvēlēties.

Abas izvēles tiek saglabātas nākamajai palaišanas reizei.

Logā **Settings** kreisajā pusē ir lapu saraksts un meklēšanas lauks, kas atrod iestatījumu jebkurā lapā. Izvēle ir redzama uzreiz, bet tā tiek ierakstīta tikai tad, kad noklikšķināt uz **Apply** vai **OK**. **Cancel** vai taustiņš Esc atceļ visas izmaiņas. **Restore page defaults** atjauno atvērtās lapas noklusējuma iestatījumus. Iestatījumi netiek iekļauti atsaukšanas vēsturē.

## Kartīte Issues

**Issues card** ir informācijas un kļūdu logs zem skata. Tā ir paneļu konteinera kartīte tāpat kā pārējās, tāpēc to var piestiprināt, sakļaut un atvienot kā peldošu. Jaunā izkārtojumā tā sākumā ir aizvērta, un aizvērta kartīte ir redzama kā kapsulas formas poga. Tās ciļņu rindā ir trīs cilnes: **Issues** ar atvērto problēmu skaitu; **Jobs** ar izpildē esošo un gaidošo ģenerēšanu skaitu; un **Checks**. Kartīte atveras cilnē Issues.

### Issues

Cilnē Issues ir viena rinda katrai atvērtai problēmai. Katra rinda ir ziņojuma kartīte: tās virsraksts ir cēlonis vienā teikumā, apakšvirsraksts – vārds, kas apzīmē līmeni (failed, stale, review vai note), un tai ir viena labošanas poga. Izvērsiet rindu, lai redzētu sīkāku informāciju; **Copy details** nokopē visu cēloņa aprakstu, un cēlonis ir redzams arī rindas uznirstošajā tekstā. Kartītes poga **Report** atver logu, kurā ziņot par problēmu. Tās poga **Delete** neko neizdzēš: problēma pazūd, kad tās cēlonis ir novērsts, un statusa rinda to pasaka. Neizdevušās rindas ir pirmās, un skaitlis uz cilnes ietver visas rindas.

| Cēlonis | Poga | Ko tā dara |
|---|---|---|
| Instruments neatbilst operācijai | **Choose tool** | Atver operācijas lapu pie instrumenta rindas Tool |
| Postprocesors noraida operāciju | **Show warnings** | Atver operācijas lapu |
| Operācijas pēdējā ģenerēšana neizdevās (saglabāts stāvoklis Failed, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md)) | **Regenerate** | Ģenerē operāciju vēlreiz, tāpat kā tās poga Generate |
| Ir atvērts logs **Post refused** | **Show refusal** | Izvirza šo logu priekšplānā |
| Trajektorija ir novecojusi | **Regenerate** | Ģenerē operāciju vēlreiz, tāpat kā tās poga Generate |
| Operācijai ir brīdinājumi, kas jāizlasa | **Show warnings** | Atver operācijas lapu |
| Operācijai ir tikai piezīmes par instrumenta ieiešanu materiālā | **Show warnings** | Atver operācijas lapu |
| Uzstādījumam nav darbgalda | **Choose machine** | Atver šī uzstādījuma lapu Machine |

Operācijai, kas nekad nav ģenerēta, rindas nav; pārlūkā tā ir parādīta kā **never**. Rindas nolasa to pašu operācijas stāvokli, ko pārlūks, josla Properties un statusa rinda, tāpēc šie četri nekad nav pretrunā. Kartīte ir vienīgā vieta, kur ir pateikts neveiksmes iemesls: neizdevusies ģenerēšana atver kartīti pie tās rindas, un josla un pārlūka rinda norāda uz to. Atteikuma rinda saglabājas arī pēc dokumenta rediģēšanas, un tajā tiek pievienots "The document has changed since." (dokuments kopš tā laika ir mainīts). Rinda pazūd, kad postprocesēšana izdodas, kad aizverat logu **Post refused** vai kad atverat vai sākat citu dokumentu.

### Jobs

Cilnē Jobs ir viena rinda izpildē esošajai ģenerēšanai: operācija, izpildes laiks, cik tālu tā ir (procentos vai kā solis, ja ģenerators nenorāda kopējo apjomu), josla un **Cancel**. Arī katram gaidošajam uzdevumam ir rinda ar **Cancel**. Rindas Cancel aptur tikai šo uzdevumu, un pārējo gaidošo uzdevumu izpilde turpinās; **Cancel generation** skata pārklājumā joprojām aptur izpildē esošo uzdevumu un atmet gaidošo uzdevumu rindu. Zem tiem cilnē ir uzskaitītas neizdevušās un noraidītās operācijas (katrā rakstīts "see Issues" (skatiet Issues)), neveiksme, ko nereģistrē neviens operācijas stāvoklis, ar pilnu cēloņa aprakstu, kā arī nesen pabeigtās ģenerēšanas un atceltās. Cilnes uzraksts neizdevušās un noraidītās skaita atsevišķi, piemēram, "Jobs 0 · 1 failed". Ja darbojas postprocesors, tam ir pirmā rinda.

### Checks

Cilnē Checks ir trīs rindas: **Collision**, **Machine travel** un **Fixture**. Katrā redzams: izturēta, neizturēta vai nav veikta. Pārbaude ir izturēta tikai tad, ja katrai operācijai ir aktuāla instrumenta trajektorija un nekas nav atrasts; citādi tā netiek veikta un norāda, cik operāciju tas skar. Ja mašīna nav izvēlēta, ass gājiena un palīgierīces pārbaudes netiek veiktas. Rindā Fixture tiek saskaitīti tās ķermeņi. Ja tā neatrod nevienu sadursmi un izlaiž kādu ķermeni, tā rāda **partly checked** un "Not checked: ghost (no geometry to read)." Neizturēta pārbaude ir redzama cilnes nosaukumā ("Checks · 1 failed"). Postprocesora bloķējošā pārbaude joprojām ir spēkā.

### Issues poga

Sakļaujiet vai aizveriet kartīti, un tā kļūst par **Issues pill** (Issues pogu) skata apakšējā kreisajā stūrī. Pogā ir uzraksts "Issues", pēc tā simbols un skaiti teksta veidā, piemēram, "1 failed · 1 note". Atvērts **Post refused** logs tiek skaitīts atsevišķi kā "refused", tāpēc "failed" skaits ir vienāds ar neizdevušos un noraidīto operāciju skaitu pārlūka pogā. Viens klikšķis uz pogas atkal atver kartīti. Pogas aizvēršanas poga to nenotīra ("Issues cannot be cleared"): problēmas pazūd, kad ir novērsti to cēloņi.

<a id="a-first-toolpath"></a>

## Pirmā instrumenta trajektorija

1. **Importējiet modeli.** Noklikšķiniet uz {{ <icon name="folder-open" /> }} **Model** un izvēlieties STL, OBJ vai STEP failu. Ja importētajā režģī ir caurumi, modeļa lapā ir **Repair mesh**, kas sapludina virsotnes, aizpilda caurumus un ziņo, ko ir mainījis. Slēgtas STL un OBJ čaulas, kuru skaldņu apiešanas virziens ir vērsts uz iekšu, importējot tiek apvērstas uz āru, lai cietķermeņa pārbaudēs tiktu izmantota detaļas ārpuse. STEP slēgta čaula, kuras režģī trūkst sienu, var tikt ielādēta kā **Incomplete** (nepilnīga) apskatei un uzstādīšanai. Modeļa lapā ir nosaukts caurums; postprocesors noraida katru šīs detaļas operāciju. Atkārtoti eksportējiet nebojātu modeli vai importējiet STL; skaldņu limita palielināšana neatjauno trūkstošās sienas.
2. **Iestatiet sagatavi.** Noklikšķiniet uz {{ <icon name="tree-stock" /> }} **Stock**. Sagatave ir taisnstūra bloks, cilindrs vai modeļa kopija.
3. **Novietojiet darba koordinātu sistēmas nulles punktu.** Noklikšķiniet uz {{ <icon name="tree-wcs" /> }} **Origin**, lai iestatītu sagataves koordinātu sistēmu (WCS), kurā tiek rakstīta programma.
4. **Pievienojiet instrumentu.** Noklikšķiniet uz {{ <icon name="tools" /> }} **Tools**, pēc tam uz **New tool…**. Ievadiet griezējinstrumenta tipu un izmēru, pēc tam izvēlieties **Add tool**. Par turētājiem, instrumentu numuriem un `.camtools` bibliotēku importēšanu un eksportēšanu skatiet [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md).
5. **Pievienojiet operāciju.** Izvēlieties operāciju kādā no operāciju grupām, piemēram, {{ <icon name="op-face" /> }} **Face** cilnē **2D**. Tās lapa atveras ar cilnēm: Geometry, Heights, Passes, Lead in / Lead out, Feeds (padeves) (un Machine dažiem operāciju veidiem). Katram veidam tiek rādītas tikai tās cilnes, kurās tam ir iestatījumi.
6. **Ģenerējiet.** Lapas apakšā noklikšķiniet uz {{ <icon name="act-generate" /> }} **Generate**. **Apply** apstiprina mainītos iestatījumus bez ģenerēšanas; **Clear toolpath** noņem trajektoriju, bet saglabā operāciju.
7. **Pārbaudiet.** Izmantojiet {{ <icon name="act-simulate" /> }} **Simulate**, lai atskaņotu programmu uz sagataves, un {{ <icon name="tree-stock" /> }} **Deviate**, lai salīdzinātu apstrādāto sagatavi ar modeli.
8. Ar {{ <icon name="device-floppy" /> }} **Save** saglabājiet projektu (`.cc`) un ar {{ <icon name="act-post" /> }} [postprocesoru](@/guide/check-and-post/posting.md) izveidojiet tā programmu.

Citi uzdevumi: [Biežākās darba gaitas](@/guide/getting-started/workflows.md).

Pilni pirmo detaļu piemēri, katrs uz vienas mašīnas: [Jūsu pirmā detaļa ar frēzmašīnu (router)](@/guide/getting-started/first-router-part.md) (lokšņu materiāla apstrādes uzdevums ar frēzmašīnu) un [Jūsu pirmā 4 asu detaļa](@/guide/getting-started/first-4axis-part.md) (indeksēta 3+1 apstrāde ar Tormach 770MX un microARC 4). Tai pašai mašīnai [Jūsu pirmā nepārtrauktā 4 asu programma](@/guide/getting-started/first-continuous-4axis-part.md) parāda, kā ar postprocesoru izveidot un gaisā (bez materiāla) izmēģināt programmu, kas padeves kustību laikā griež A asi.

## Atsaukšana

Katra dokumenta izmaiņa ir komanda, tāpēc ar Ctrl+Z un Ctrl+Y (Cmd+Z un Cmd+Y operētājsistēmā macOS) var soli pa solim pārvietoties pa importēšanas darbībām, sagataves, instrumentu un operāciju iestatījumu izmaiņām un uzstādījumiem. Motīva maiņa, skata pārvietošana, rādītāja novietošana virs elementiem un simulācijas atskaņošanas pozīcija netiek iekļauta vēsturē.

Pirms modeļa importēšanas izlasiet [Mērvienības un koordinātas](@/guide/reference/units-and-coordinates.md): STL vai OBJ failā nav mērvienības, un 25.4 reižu kļūdu ir viegli nepamanīt.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
