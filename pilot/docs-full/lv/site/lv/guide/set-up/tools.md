+++
title = "Instrumenti un instrumentu bibliotēkas"
description = "Izveidojiet instrumentus, iestatiet turētājus un instrumentu numurus un apmainieties ar CamCraft instrumentu bibliotēkām."
weight = 3
aliases = ["guide/tools/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

<a id="create-and-edit-a-tool"></a>

## Instrumenta izveide un rediģēšana

Atveriet {{ <icon name="tools" /> }} **Tools** lentes kreisajā pusē. Izvēlieties **New...**, pēc tam **New tool…**, piešķiriet instrumentam unikālu nosaukumu un izvēlieties tā tipu. Ievadiet tā griezējdaļas, skaidrievu, kāta, turētāja, vārpstas ātruma un padeves vērtības. Izvēlieties **Add tool**, lai to saglabātu.

**Tools** atver atsevišķu logu **Tool library**, nevis dokojamu paneli. To var turēt atvērtu blakus skata logam, kamēr Properties rāda citu objektu. Vecās Tool library dokojamās cilnes vairs nav. Logu atver arī **View > Tool library…**. Lapā **Cutting tools** izvēlieties **Document**, lai redzētu uzdevuma instrumentus, vai **Catalog**, lai redzētu iebūvētos instrumentus. Instrumenta tipa un nosaukuma filtri attiecas uz abiem avotiem. **My library** rāda jūsu paša instrumentu komponentes (skatiet [Instrumentu komponentes un salikumi](#tool-components-and-stacks)).

Logam katrā lapā ir viena galvene un viena kājene. Galvenē ir atpakaļceļš, lapas nosaukums un cilnes **Cutting tools** (griezējinstrumenti) un **Holders** (turētāji). Kājenē ir padoms un lapas pogas: sarakstā **Close**, bet atvērtam instrumentam **Duplicate**, **More**, **Revert** un **Apply**. Jaunam instrumentam tur ir **Cancel** un **Add tool**.

**Duplicate** ir atspējota, kamēr redaktorā ir melnraksts, ko neesat piemērojis: instrumenta lauki, turētāja izvēle vai Custom turētāja kontūra, importēts vai no jauna novietots ķermenis vai komponenšu salikums, kas atšķiras no saglabātā. Virs pogas parādītais teksts nosauc katru melnrakstu ar nepiemērotām izmaiņām. **Apply** tos visus ieraksta. Klikšķis uz atspējotās pogas neko nedara un saglabā melnrakstu. Kad melnraksts ir piemērots, Duplicate atkal darbojas. Tā paša iemesla dēļ gaida arī **Export…** un **Save to My tools** izvēlnē **More**: tie ieraksta saglabāto instrumentu, nevis jūsu ievadītās vērtības.

Instrumentu sarakstā ir viena galvenes rinda ar vienu meklēšanas lauku **Search tools**. Meklēšana pārbauda nosaukumu, tipu, diametru, turētāju, instrumenta numuru, kataloga numuru un piegādātāju. Galvenē redzams "N of M tools". Josla kreisajā pusē rāda katru instrumentu kategoriju. Sarakstā ir kolonna **Recipes** un kolonna **in document**.

Noklikšķiniet uz kolonnas virsraksta, lai kārtotu sarakstu: pirmais klikšķis kārto no A līdz Z, nākamais no Z līdz A, bet trešais atgriež uzskaitījuma secību. Kolonnas ar virsrakstiem no **T** līdz **Recipes** var kārtot; rasējuma un atzīmju kolonnas nevar. Kārtošana maina tikai skatu: tā nemaina nevienu instrumentu un neko nepievieno Undo.

Sarakstā Document kolonna **Holder** norāda, kāds turētājs ir instrumentam:

| Turētājs | Instrumentam ir | Bāzes garums |
|---|---|---|
| Nosaukums, piemēram, "BT40 ER32 x 115" | turētājs no bibliotēkas | bāzes garums plus izvirzījums no turētāja |
| **Drawn** | uzzīmēts turētāja profils | **Unknown** |
| **Body** un faila nosaukums | importēts ķermenis | **Unknown** vai domuzīme, ja tas ir virpas instrumenta ķermenis |
| **Assembly** | komponenšu salikums | domuzīme: atveriet instrumentu, lai redzētu tā salikumu |
| **No holder** | nav turētāja | domuzīme |

Uzzīmēts profils un importēts ķermenis nenorāda bāzes garumu, un CamCraft to nemēģina uzminēt pēc kontūras. Novietojiet rādītāju uz šūnas kolonnā Holder, lai redzētu, ko izmanto sadursmju pārbaudes. Frēzēšanas instrumentam ar **No holder** tās izmanto turētāja cilindru, kas iegūts no instrumenta izmēriem, un tekstā ir norādīts tā lielums.

Lai šajā logā mainītu dokumenta instrumentu, atlasiet to sarakstā Document un izvēlieties **Edit...**. Instruments aizņem visu logu, un tā rasējums ir blakus laukiem; **‹ List** atgriež sarakstā. Lauki ir sadaļās **Tool**, **Geometry**, **Holder**, **Cutting data** un **Details** (materiāla grupa un kataloga dati). Mainiet laukus un izvēlieties **Apply**: skaitļi, turētājs un nosaukums ir viens atsaukšanas solis. Ja kāds no tiem tiek noraidīts, nekas netiek saglabāts un visas ievadītās vērtības paliek. Kad instrumentu atstājat ar **‹ List**, citu lapu vai **Close**, jūsu izmaiņas arī tiek piemērotas. **Revert** tās atmet. Logs glabā savu melnrakstu; rakstīšana tajā nepārraksta atsevišķu Properties melnrakstu. Instrumenta atlasīšana logā nepārslēdz Properties uz to.

Atvērts instruments rāda nosaukumu, instrumenta numuru, skaidrievu skaitu, spirāles leņķi, instrumenta materiālu un spēju griezt ar centru. Tas rāda arī izvirzījumu no turētāja un bāzes garumu, kas no tā izriet. Iespīlēšanas diapazona pārbaude paziņo, ja kāts ir ārpus turētāja iespīlēšanas diapazona. Izvirzījums seko instrumenta garumam ārpus turētāja (skaidrievas un kāts kopā), līdz ievadāt savu mērījumu. Tas nekad nevar būt lielāks par šo garumu: lapa to pasaka, kad īsāks instruments to samazina. Noklusējuma skats ir instrumenta sānskata rasējums mērogā.

Kad pievienojat instrumentu darbgaldam ar rezervētām ligzdām, logs rāda to pašu nākamo instrumenta numuru, ko piešķir **Add tool**. Darbgalds, kuram visas zondes ligzdas ir aizņemtas, saņem atteikumu, kurā pateikts, kas jādara. Ja instrumenta apgriezieni ir ārpus uzstādītā darbgalda vārpstas diapazona, logs un MCP rīks `add_tool` uzreiz brīdina. Darbgalda pārbaude nosauc labojumu: rediģējiet instrumenta apgriezienus vai lietojiet griešanas režīmus.

Dokumenta instrumentu joprojām var atlasīt pārlūkā, lai rediģētu tā iestatījumus panelī Properties. **Edit tool shape** atver esošo formas logu; ja Properties rāda citu instrumentu, vispirms notiek pāreja uz šo instrumentu formas rediģēšanai. Labojumi un importi tiek ierakstīti atsaukšanas vēsturē. Ģeometrijas izmaiņa var padarīt novecojušas operācijas, kas izmanto šo instrumentu. Pirms postprocesēšanas ģenerējiet šīs operācijas no jauna.

Avots **Catalog** instrumentu bibliotēkas logā piedāvā iebūvētos instrumentus. Izvēlieties **Add** blakus pieejamam ierakstam, lai to kopētu dokumentā. Pēc tam kopiju var rediģēt. Redaktora sadaļā **Details** glabājas materiāla grupa, kataloga numurs, piegādātājs, pārklājums un piezīmes; spirāles leņķis ir sadaļā **Geometry**. Tie pārvietojas kopā ar instrumentu projektā un bibliotēkā. Importējot instrumentus salīdzina pēc nosaukuma, nevis pēc kataloga numura.

Vītņurbim tiek saglabāts tā griešanas virziens. Vītņurbja redaktorā ir izvēles rūtiņa **Left-hand tap**. Rindas padoms norāda, ka postprocesors, kas nedeklarē `leftHandTapping`, postprocesēšanas laikā noraida šo vītņurbi. Vecāki instrumenti ir labā griezuma. Haas postprocesors kreiso stingro vītņgriešanu izvada kā G74 ar M04. Neviens cits iebūvētais postprocesors neizvada kreisās vītnes griešanas ciklu, tāpēc CamCraft tajā postprocesēšanas laikā noraida kreiso vītņurbi, pirms tiek ierakstīts jebkāds NC fails. Ziņojumā ir nosaukta operācija: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Labā griezuma izvade nemainās. Griešanas virziens pārvietojas kopā ar instrumentu projektos, instrumentu bibliotēkās un atsaukšanas vēsturē.

Arī frēzei vai citam griezējam tiek saglabāts tā griešanas virziens. Katram instrumenta veidam, kas darbojas ar rotējošu vārpstu, ir rinda **Left-hand cutter (M4)**. Kreisā griezuma instrumentam postprocesors izvada `M4`. Postprocesors, kas nevar reversēt vārpstu, gan izveides, gan postprocesēšanas laikā noraida kreisā griezuma instrumentu, nosaucot to vārdā. Griešanas virziena maiņa padara novecojušas operācijas, kas izmanto šo instrumentu. Projektam ar kreisā griezuma instrumentu ir vajadzīga projekta faila versija 83 vai jaunāka.

Izvēlieties **Edit tool shape**, lai atvērtu `Tool shape: <name>`. Vispirms ir turētāju bibliotēka, tai seko cilnes **Body** un **Profile**. Tur rediģē ķermeņu importus un zīmētos profilus; instrumenta iestatījumi paliek panelī Properties. **Close** aizver formas logu, bet pats instruments paliek.

Sānu priekšskatījumā ir zīmētas turētāja joslas, ko izmanto sadursmju pārbaude. Mašīnas noklusējuma turētājam, kuru neesat mainījis, tajā ietilpst arī konservatīvais parametru cilindra minimums, ko izmanto pārbaudes. 3D ķermeņa skats parādās, kamēr ir aktivizēta poga Pick gala vai ass izvēlei.

Instrumentu bibliotēkas loga 3D priekšskatījumā spirālveida rievas ir zīmētas katram instrumentam ar griezējdaļu: gala frēzēm, lodveida frēzēm un frēzēm ar noapaļotiem stūriem, konusa (fāžu) frēzei, ierievju rievu, T veida rievu, bezdelīgastes un lollipop frēzēm, formas frēzei, vītņfrēzēm, spirālurbim un vītņurbim. Zobu skaits un spirāles leņķis tiek ņemts no instrumenta. Virpošanas instrumentiem, taustam, elektrodam, kā arī staru un stieples instrumentiem paliek vienkāršs rotācijas modelis. Rievas ir tikai attēls: sadursmju, nevēlamas iegriešanās un apstrādes rezultāta pārbaudes, simulācija un instrumenta trajektorijas saglabā pilnu instrumenta rotācijas apvalku. Tēma iekrāso turētāju, kātu un rievas ar atslēgām `tool_model_holder`, `tool_model_shank` un `tool_model_flute`.

**Waterjet nozzle** ir instrumenta veids ūdens strūklas griešanas mašīnām (skatiet [Mašīnu veidi](@/guide/check-and-post/machines.md)).

**T-slot, keyseat and dovetail cutters** izgriež no augšas nepieejamu iedziļinājumu ar operāciju [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut) (rievas apakšgriezums). Diametrs ir galviņas diametrs, darba garums ir galviņas augstums, bet kāta diametrs un garums ir sašaurinājuma diametrs un garums. Bezdelīgastes frēzei ir arī **Flank angle** (leņķis starp tās apakšējo skaldni un sānu virsmu) un **Corner radius** (tās gala stūra rādiuss). Galviņa ir visplatākā šī stūra ekvatorā, vienu stūra rādiusu virs gala; stūra rādiuss 0 nozīmē asu stūri. Apakšgriezuma ģeometrija, nevēlamas iegriešanās pārbaudes un sagataves simulācija ņem vērā stūra rādiusu, un instrumenta redaktors to parāda.

**Lollipop cutter** ir lodveida galviņa uz šaurāka sašaurinājuma. Diametrs ir lodes diametrs. Darba garums norāda, kur sašaurinājums atdalās no lodes, nevis lodes augstumu: lode turpinās līdz vienam diametram virs gala. 10 mm lodei ar 4 mm sašaurinājumu darba garums var būt no 5 mm līdz aptuveni 9.583 mm; darba garums 10 mm tiek noraidīts. Kāta diametrs un garums ir sašaurinājuma diametrs un garums, un norādītajā griezējā jāietilpst visai lodei. Nevēlamas iegriešanās pārbaudes un sagataves simulācija vērtē visu lodi.

**Centre cutting** norāda, vai griezējs var veikt iegremdēšanu materiālā. Iestatiet to atbilstoši reālā instrumenta specifikācijai. Virpošanas instrumentiem ir arī orientācijas vai piemērītā stūra iestatījumi. Tie apraksta punktu, kas piemērīts darbgaldā; skatiet [Virpošana](@/guide/operations/operations-turning.md).

### Virpošanas instrumenti katalogā

Pieciem iebūvētā kataloga virpošanas instrumentiem (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` un `TD-1732-60`) kā instrumenta materiāls ir norādīts cietsakausējums, tāpēc griešanas režīmu ieteikumi tiem darbojas. `TN-1600-0R8` sākuma vērtība ir 2500 rpm, kas ietilpst Tormach 15L Slant-PRO vārpstas ierobežojumā, tāpēc pirmo gala virsmas virpošanas (Facing) operāciju šai mašīnai postprocesors izvada.

## Griešanas režīmi kokam un plastmasām

Operācijas cilnē **Feeds** atveriet **Cutting data** un izvēlieties **Workpiece material**. Izvēlē ir **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** un **HDPE**. Sarakstā ir arī metāls **Copper (C11000)** ar savām griešanas režīmu rindām. Norādiet arī instrumenta **Tool material** un **Flutes**. Ieteikumā ir redzams griešanas ātrums, skaidu slodze, vārpstas apgriezieni (rpm) un padeve. **Apply suggestion** ieraksta vārpstas apgriezienus un padevi kā vienu atsaucamu izmaiņu; vispirms pielietojiet vai atceliet visus citus labojumus operācijas lapā.

Piemēram, saplākšņa kabatai ar cietsakausējuma gala frēzi izvēlieties Plywood, Carbide un griezēja faktisko zobu skaitu. Pirms pielietošanas izlasiet ieteiktos apgriezienus (rpm) un padevi, kā arī visas piezīmes par mašīnas ierobežojumiem. Rūteru materiālu tabulas izvēlas skaidu slodzi pēc griezēja diametra. Vārpstas ierobežojums maina ieteiktos apgriezienus un pārrēķina padevi šiem apgriezieniem, lai saglabātu skaidu slodzi; rādījumā ir pateikts, kad tas notiek. Šie ir sākuma ieteikumi: pārbaudiet tos pēc griezēja un mašīnas specifikācijām.

Ja trūkst materiāla, instrumenta materiāla vai zobu skaita, parādās **No suggestion** un iemesls. Ievadiet nosaukto datu; CamCraft to neuzmin. Instrumenta redaktora grupā **Cutting data** ir arī **Add material row**, lai saglabātu savus apgriezienus (rpm) un padevi katram materiālam. **Apply** saglabā šīs rindas. Atkārtotu materiālu vai nepozitīvus apgriezienus vai padevi noraida, nosaucot instrumenta nosaukumu. Rindas un materiāla izvēle pārvietojas kopā ar projektu.

## Receptes

Instrumentu bibliotēkas logā atvērta instrumenta sadaļā **Cutting data** ir viena recepte katram apstrādājamajam materiālam. Recepte ir instrumenta vārpstas ātrums un padeve šim materiālam. Sadaļas augšpusē tas ir paskaidrots. Sagataves materiāla rindai ir zvaigznīte. Katrā rindā ir redzams arī griešanas ātrums un skaidu slodze, kas izriet no tās vārpstas ātruma un padeves.

- **Add material…** pievieno rindu materiālam, kuram instrumentam vēl nav rindas.
- **Suggest feeds and speeds** (ieteikt padevi un ātrumus) aizpilda rindu no griešanas režīmu tabulām.
- **Copy recipes from tool…** kopē cita instrumenta rindas.

Izvēlieties **Apply**, lai saglabātu rindas. Pārbaudiet katru ieteikto vērtību pēc griezēja un mašīnas specifikācijām.

<a id="holders-and-profiles"></a>

## Turētāji un profili

Frēzēšanas instrumentam bez pielāgota ķermeņa izmanto turētāja cilindru, ko nosaka tā diametrs un garums. Redaktora cilne **Profile** piedāvā **Draw holder** un **Draw cutter**. Pielāgots turētāja profils ir aksiālo pozīciju, rādiusu un neobligātu loku rādiusu tabula. Izvēlieties **Apply profile**, lai to saglabātu. **Draw cutter** rediģē griezēja, sašaurinājuma un kāta kontūru; izvēlieties **Apply cutter**, lai saglabātu šo kontūru.

**Holder library** zem turētāja profila piedāvā iebūvētos BT30, BT40, CAT40, Tormach TTS un cilindriskā kāta turētājus. Izvēlieties **Library holder**, iestatiet bāzes garumu un izvirzījumu un izvēlieties **Apply holder**. Bāzes garumu (gauge length) mēra no vārpstas bāzes līnijas līdz turētāja priekšgalam. Izvirzījumu mēra no instrumenta gala līdz turētāja priekšgalam. Izvēlnē tiek pārbaudīts, vai instrumenta kāts der izvēlētajam turētāja iespīlējumam (clamp). Instrumentā pielietotais turētājs tiek saglabāts ar tā bibliotēkas nosaukumu, un Properties rāda šī ieraksta turētāja diametru un garumu. Profila tabulā redzama tā kontūra. Ja rediģējat punktu un izvēlaties **Apply profile**, turētājs kļūst par pielāgotu profilu.

Bibliotēkas turētājs ir atsauce: tā ieraksta nosaukums, bāzes garums un izvirzījums pārvietojas kopā ar instrumentu. Tāpēc labots bibliotēkas ieraksts nonāk arī instrumentos, kas uz to atsaucas pēc nosaukuma. Nezināmu ierakstu vai nederīgu sēžu noraida, nosaucot to vārdā; CamCraft neaizstāj to ar citu turētāju. Ja pielieto nemainītu kontūru, atsauce saglabājas. Punkta rediģēšana padara to par pielāgotu.

**Nesaderīga faila formāta izmaiņa:** turētāju atsaucēm ir vajadzīga projekta formāta versija 70 vai jaunāka un `.camtools` versija 4 vai jaunāka. Vecāki būvējumi, kas atbalsta tikai projekta versiju 69 vai instrumentu bibliotēkas versiju 3, šos jaunākos failus noraida. Vecāka zīmēta kopija tiek ielādēta kā pielāgots profils ar tādu pašu kontūru. Vecāks turētāja cilindrs saglabā pats savus izmērus; neviens no tiem netiek nemanāmi pārveidots par bibliotēkas atsauci.

Turētāju bibliotēkā tagad ir vairāk konusu un turētāju:

- HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 un rūteru ISO30 turētāji, katram no tiem ir ER cangu patronas un Weldon turētāji ar sānu fiksāciju. Katrs HSK konuss ir arī vārpstas stiprinājums, ko var norādīt mašīnas failā.
- BT50 un CAT50 turētāji ar ER un Weldon priekšgaliem.
- SK50 turētāji (ER16 līdz ER50, Weldon) un ER50 cangu patronas BT40, CAT40, SK40, BT50, CAT50 un SK50 konusiem.
- DIN 69882-8 termosēžas patronas katram konusam, izņemot TTS, HSK-A125 un HSK-E25. Izvēles saraksts tās apvieno vienā ierakstā "<taper> Shrink", piemēram, "HSK-A100 Shrink".
- Hidrauliskās izplešanās patronas uz HSK-A63 urbumiem no 6 līdz 32 mm. Izvēles saraksts rāda vienu rindu "HSK-A63 Hydraulic". Ķermenis ir attēlots kā viens taisns cilindrs, kas ir platāks par īsto patronu, tāpēc iespējamā pārbaudes kļūda ir drošajā virzienā.
- Iebūvētās ER cangas no ER11 līdz ER40. Iebūvēta ER patrona, canga un iebūvēts monolīts instruments veido instrumenta komplektu.

Instrumentu bibliotēkas loga cilne **Holders** atver lapu **Holders**. Tās meklēšanas lauks **Search taper, clamp, size or name** meklē pēc konusa, iespīlējuma veida, izmēra un nosaukuma. Bibliotēkas turētāji atrodas sakļaujamās sadaļās, pa vienai katram konusam; jūsu pašu turētāji ir atsevišķā sarakstā. Noklikšķiniet uz turētāja vai nospiediet Enter vai Space fokusētajā rindā, lai redzētu tā datus un instrumentus, kas to izmanto. Iebūvētu turētāju nevar rediģēt. Izvēlieties **Copy as user holder**, lai izveidotu turētāju, ko varat rediģēt. Lietotāja turētājs atveras veidlapā: konuss, iespīlējuma veids, iespīlēšanas diapazons, bāzes garums un diametri. Rasējumā redzams vārpstas priekšgals un kāta diametru diapazons. **Apply** vienā atsaukšanas solī atjaunina katru instrumentu, kas izmanto šo turētāju. CamCraft noraida labojumu, kas sabojā kāda instrumenta sēžu, un nosauc šo instrumentu.

Veidlapā **Body diameter** ir ķermeņa platākā tērauda daļa zem atloka. To rediģē tikai termosēžas turētājam: ER vai Weldon ķermenis ir tikpat plats kā tā priekšgals, tāpēc tur rediģējiet **Nose diameter**. **Largest diameter** ir tikai lasāms un rāda rasējuma vērtību: atloku vai ķermeni, atkarībā no tā, kurš ir platāks. Termosēžas turētāju, kura ķermeni nosedz atloks, nevar nolasīt atpakaļ ar ķermeni, kas ir mazāks par tā tēraudu: veidlapa un MCP rīks `edit_user_holder` to noraida, ziņojumā to nosaucot, vai arī turētājs atveras komponentu redaktorā.

**Export…** ieraksta dokumenta lietotāja turētājus turētāju failā (`.camcomponents`). **Import…** nolasa šādu failu un vienā atsaukšanas solī pievieno tā turētājus kā dokumenta lietotāja turētājus. MCP rīki `export_holders` un `import_holders` dara to pašu.

Lietotāja turētāja veidlapā kontūru var rediģēt arī punktu pa punktam. **Edit outline…** atver režģi **Outline points**: viena rinda katram punktam ar tā **Height** un **Radius** (mm) un atkritumu tvertnes ikonu punkta noņemšanai. **Add point** pievieno rindu, un **Cancel outline** atmet labojumu. Katrā šūnā var ievadīt garumu no 0 līdz 1000 mm; vērtība, kas nav garums vai ir ārpus šī diapazona, tiek noraidīta, nosaucot šūnu (piemēram, "Point 3 radius must be from 0 to 1000 mm"), un neko nemaina. Diviem punktiem uz ass, kā arī jebkuram punktam, kuru noņemot paliktu mazāk nekā trīs punkti, atkritumu tvertnes ikonas nav. **Apply outline** pieņem arī vērtību, kuru vēl rakstāt; tas ir viens atsaukšanas solis, un tas atjaunina katru instrumentu, kas izmanto šo turētāju. **Import model (STEP)…** ņem kontūru no `.step` vai `.stp` faila. Turētājam, kas iespīlē (ER canga, Weldon urbums vai termosēžas urbums), kontūrai jāaptver turētājs no priekšgala gala virsmas līdz bāzes līnijai, un visā šajā posmā tās rādiusam jābūt lielākam par lielākā kāta rādiusu, ko turētājs iespīlē. Kontūra vai STEP ķermenis, kas atrodas urbuma, kuru tas iespīlē, iekšpusē, tiek noraidīts, to nosaucot un norādot augstumu un rādiusu, un nekas netiek lietots. Abas pogas ir atspējotas, kamēr laukos ir nelietotas izmaiņas.

Salīdziniet izmērus ar reālo kopsalikumu. Bibliotēkas ieraksts neizmēra jūsu mašīnā uzstādīto turētāju.

<a id="imported-and-modular-tool-bodies"></a>

## Importēti un moduļu instrumentu ķermeņi

Pirms ķermeņa importēšanas pievienojiet instrumentu. Cilnē **Body** izvēlieties **Import body…** un atlasiet STEP, STL vai OBJ turētāja vai kopsalikuma modeli. Vārpstā stiprināmam instrumentam iestatiet **Tool axis (model direction, tip to spindle)** un **Tip offset (model origin above the tip)**. Ar **Pick tip** un **Pick axis** tos var norādīt priekšskatījumā. Izvēlieties **Apply body**, lai saglabātu novietojumu. Skata pagriešana, tālummaiņa un norādīšana maina priekšskatījumu, līdz izmaiņas tiek lietotas.

Virpošanas turētājs izmanto radiālo un vārpstas virzienu un virsotnes punktu virpošanas koordinātu sistēmā. Izvirpošanas stienim var izvēlēties tā ķermeņa koordinātu sistēmu. Pirms ķermeņa lietošanas pārbaudiet priekšskatījumu un visus maināmās plāksnītes zonas iestatījumus.

Importētā ķermenī var būt vairāki moduļu elementi. Sadaļā **Assembly** ir uzskaitīts katrs elements un tā nosauktās koordinātu sistēmas. Izvēlieties **Attach piece…**, lai pievienotu STEP, STL vai OBJ adapteri vai iespīlēšanas bloku. Ja lauki **Target CSYS** un **Piece CSYS** ir tukši, tiek pieprasīts automātisks salāgojums starp unikālu ISO 13399 `MCS` un `CSW` pāri. Lai atrisinātu neviennozīmīgu salāgojumu, izvēlieties **Target piece** un ievadiet abu koordinātu sistēmu nosaukumus. Elementu sarakstā indeksi sākas no nulles. **Remove** noņem vienu elementu kā atsaucamu izmaiņu; pēdējo elementu ar to noņemt nevar.

STL un OBJ nesatur nosauktas STEP koordinātu sistēmas. Ja automātiskajai kopsalikuma izveidei nav piemērotu koordinātu sistēmu, izmantojiet piemērotus STEP modeļus ar nosauktām sistēmām vai tiešās novietošanas opcijas, kas pieejamas caur [MCP](@/guide/automate/mcp.md). CamCraft noraida trūkstošus vai neviennozīmīgus salāgojumus, nevis min. Apvienotais ķermenis tiek saglabāts kopā ar projektu un instrumentu bibliotēku.

**Clear body** noņem lietotu ķermeni. Pēc tam frēzēšanas instruments atgriežas pie sava turētāja cilindra. Virpošanas instrumentam bez ķermeņa turētājs netiek vērtēts. Izlasiet operācijas brīdinājumus un [atteikumus](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Instrumentu komponenti un komplekti

Instrumentu var izveidot no komponentiem: piemēram, no turētāja, cangas un griezēja ķermeņa vai no virpošanas turētāja un maināmās plāksnītes. Komponentu saraksts, no kuriem instruments ir izveidots, ir tā komponentu komplekts. Dokumentā ir koplietoto komponentu tabula. Viena komponenta labojums vienā atsaukšanas solī atjaunina katru instrumentu, kas to izmanto, un šo instrumentu operācijas kļūst Stale. CamCraft noraida tāda komponenta dzēšanu, kuru izmanto kāds instruments, un komplektu, kura detaļas nesader, ziņojumā nosaucot attiecīgo vienumu.

CamCraft nolasa ISO 1832 maināmo plāksnīšu kodus un ISO 5608 turētāju kodus. Tā pārbauda, vai maināmā plāksnīte der turētāja ligzdā un vai kāts der savienojumā. Katrai neatbilstībai ir nosaukts iemesls.

Instrumentu bibliotēkas logā:

- Cilne **Tool** rāda instrumenta **Component stack**. **Apply stack** to lieto kā vienu atsaukšanas soli. **Detach to standalone tool** saglabā instrumentu bez tā saitēm ar komponentiem.
- Komplektam tiek rādīts visa komplekta bāzes garums, griešanas diametrs un stūra rādiuss. **Swap** vienā atsaukšanas solī vienas detaļas vietā ieliek citu, kas der.
- Avots **My library** rāda jūsu komponentu bibliotēku un dokumenta komponentu tabulu. **Show compatible parts** rāda tikai tās detaļas, kas der atlasītajai detaļai.
- Komponentu redaktorā var rediģēt nosaukumu, maināmās plāksnītes kodu un turētāja bāzes garumu. Tā **Apply** vienā atsaukšanas solī atjaunina katru instrumentu, kas izveidots no šīs detaļas.

Daudzligzdu gala virsmas frēzes un galafrēzes ar maināmām plāksnītēm visu savu instrumenta ierakstu ņem no dokumenta komponentiem: zobu skaitu, darba garumu, centra griešanu, instrumenta materiālu un griešanas datu rindas. Viens koplietotās maināmās plāksnītes labojums atjaunina katru šādu instrumentu.

Izvirpošanas stienis VDI čaulā ar apaļu vai Weldon urbumu arī veido virpošanas instrumentu. Komplekts atrodas aksiālajā pozīcijā, orientācija tiek noteikta pēc ligzdas un maināmās plāksnītes virziena (labais vai kreisais), un stienis balstās pret čaulā norādīto urbuma atduri vai atrodas tā norādītajā izvirzījumā. Izvirzījums ir stieņa rindas **Stick-out** vērtība: attālums no urbuma priekšējās gala virsmas līdz griešanas punktam. Tas darbojas arī caurejošā urbumā bez atdures; tad norādīta atdure tikai ierobežo, cik dziļi stieni var ievietot. Norādīts izvirzījums ir noteicošāks par urbuma atduri, un to var norādīt arī urbumā ievietots adapteris. Komplekta vērtībās ir redzams izvirzījums un tā attiecība pret stieņa diametru. Drošā attāluma joslas tiek nolasītas pēc visa komplekta ķermeņiem, čaulas un stieņa kopā, ar stieni tā norādītajā izvirzījumā. Izvirzījums, kas ir 0 vai mazāks, kas neatstāj urbumā kāta daļu vai kas pabīda kātu aiz urbuma atdures, tiek noraidīts, ziņojumā to nosaucot. Urbums, kas neiet gar čaulas asi, VDI bloks un komplekts, kurā vienam komponentam ir virpošanas turētāja ķermenis, bet citam tā nav, tiek noraidīti, ziņojumā tos nosaucot; skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

CamCraft arī brīdina, neko nebloķējot, ja stienis vai adapteris apaļā vai Weldon urbumā izvirzās vairāk nekā 4 x tā kāta diametrs (D) vai ja urbumā ir iespīlēts mazāk nekā 3 x D no tā kāta. Šīs ir ieteicamās robežvērtības, ko CamCraft norāda tērauda izvirpošanas stienim. Komplektā tiek parādīts brīdinājums (piemēram, "overhang 4.6 x D exceeds 4 x D"), un MCP `get_tool_assembly` atbilde pie šīs sēžvietas dod `warnings` sarakstu. Kātam, kura diametrs nav zināms, brīdinājums netiek rādīts. Pārbaudiet sava stieņa faktiskā ražotāja noteiktās robežvērtības.

Virpošanas instrumentu var izveidot no virpas turētāja vai izvirpošanas stieņa un maināmās plāksnītes. **Component stack** piedāvā virpas turētājus un tiem derīgās maināmās plāksnītes. Tas parāda virsotnes rādiusu, orientāciju un ievilkto riņķi. Komplekts dod virsotnes centra punktu, orientāciju (1 līdz 8), virsotnes rādiusu un vienu drošās atstarpes ķermeni visam komplektam. Maināmās plāksnītes rediģēšana atjaunina katru instrumentu, kas to izmanto.

Projekts saglabā savu komponentu tabulu un katra instrumenta komponentu komplektu (projekta faila versija 84). Jūsu paša komponenti atrodas lietotāja komponentu bibliotēkā `components.camcomponents` blakus iebūvētajiem turētājiem un sākuma instrumentiem. **Save to My library** pievieno tai komponentu. Bibliotēkā veikta izmaiņa nonāk projektā tikai tad, kad izvēlaties **Sync from library**, un tas ir viens atsaukšanas solis. Projekta atvēršana nekad pati nepiemēro bibliotēkas izmaiņas.

Komponentu bibliotēka kā neobligātus ierakstus glabā arī komponenta frēzes datus un maināmās plāksnītes darba datus. **Sync from library** iekopē dokumentā vērtības, kuras norāda bibliotēkas ieraksts, ar to pašu komponenta rediģēšanu un vienā atsaukšanas solī ar instrumentiem, kas no tā ir atkarīgi. Vecāks bibliotēkas ieraksts, kurā kāda lauka nav, saglabā dokumenta vērtību. Bibliotēka joprojām noraida virpas ķermeni un režģa ierakstu.

**My library** rāda "My library is empty" un nosauc ceļu, kur pirmā saglabāšana izveidos failu, līdz šis fails pastāv. **Change location…** šajā rindā atver mapju atlasītāju un pārvieto **My library** uz jūsu izvēlētu mapi; **Default location** atgriež to atpakaļ. Izvēle saglabājas arī pēc restartēšanas. CamCraft vispirms pārbauda jauno mapi: relatīvs ceļš, neesoša mape vai tajā esošs bibliotēkas fails, kas nav nolasāms, tiek noraidīts ar "My library location not changed: ...", un vecā vieta paliek spēkā. Jaunā mapē, kurā nav bibliotēkas faila, tiek izveidota jūsu paša ierakstu kopija; vecais fails netiek aiztikts.

**Body from file…** komponentu redaktorā iestata komponenta ķermeni no STEP, STL vai OBJ faila kā vienu atsaukšanas soli, kurā katrs no komponenta izveidotais instruments tiek atvasināts no jauna. Izvēlieties ķermeņa vērtētāju: Spindle vai Lathe. STEP fails satur savas ISO 13399 koordinātu sistēmas; STL vai OBJ failam grupā **Mesh body** katrai koordinātu sistēmai norāda nosaukumu, sākumpunktu, Z asi un X asi (**Add frame**, **Remove frame**). Grupa parāda saglabāto faila nosaukumu un koordinātu sistēmas kā tikai lasāmu tekstu. Noraidījums tiek parādīts redaktora kļūdu rindā ar prefiksu "mesh body not set:". Ķermeņa rediģēšana ar roku atmet faila ierakstu. Pārlūkprogrammas versijā šī poga ir atspējota, tāpat kā **Attach piece…**.

Aģenti izmanto tās pašas komandas, lietojot `list_tool_components` un citus [MCP](@/guide/automate/mcp.md) rīkus.

## Plazmas degļa receptes

Plazmas deglim var būt griešanas režīmu receptes noteiktam materiālam un precīzam plāksnes biezumam. Receptē glabājas griešanas padeve, griezuma platums un neobligāti caurduršanas un augstuma dati. Projekti, instrumentu bibliotēkas un MCP instrumentu definīcijas šīs rindas saglabā. Instrumenta lapa tās saglabā, bet vēl nerāda tās kā parastas materiālu rindas un vēl nepiedāvā recepšu redaktoru.

Saglabātā recepte pagaidām nemaina operāciju vai ar postprocesoru izveidoto programmu. Laukus, validāciju un pašreizējos ierobežojumus skatiet sadaļā [Saglabātās degļa receptes](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Imports un eksports

**Export library…** ieraksta visus dokumenta instrumentus `.camtools` failā, Tormach PathPilot `.csv` instrumentu tabulā vai Hurco WinMax `.TCM` bibliotēkā (izvēlas ar saglabāšanas filtru vai paplašinājumu). Ja izvēlētajam faila nosaukumam nav paplašinājuma, CamCraft pievieno `.camtools`. Natīvais formāts ir JSON ar `format: "camcraft-tools"`, `version`, `units: "mm"` un `tools` masīvu, kurā ir `{name, definition}` ieraksti. Rakstītājs izvēlas versiju, kādu prasa saglabātie instrumentu dati; bibliotēkai ar atsaucēm uz turētājiem vajadzīga vismaz 4. versija. Bibliotēkai ar kreisās rotācijas griezējinstrumentu vajadzīga 7. versija. 8. versija ietver instrumentu komponentus un instrumentu komplektus. Imports pievieno instrumentu komponentus tajā pašā atsaukšanas solī un atkārtoti izmanto komponentu ar tādu pašu saturu. Tas noraida atšķirīgu komponentu ar tādu pašu id. Garumi `.camtools` failā paliek milimetros pat tad, ja displejā tiek lietotas collas. Vadības sistēmas instrumentu numuri pieder dokumentam un netiek glabāti `.camtools` definīcijās.

**Import library…** pieņem `.camtools` vai `.json` failus šajā natīvajā formātā, Tormach PathPilot `.csv` frēzmašīnas instrumentu tabulas un Hurco WinMax `.TCM` instrumentu bibliotēkas. Tas pieņem arī vienkāršu JSON masīvu ar `{name, definition}` ierakstiem, piemēram, instrumentus, ko uzskaita MCP `get_job`. `.json` paplašinājums vien nepadara piegādātāja bibliotēku saderīgu. Fusion un HSMWorks bibliotēku formāti netiek atbalstīti.

Pirms faila atvēršanas izvēlieties importa režīmu:

| Režīms | Ietekme |
| --- | --- |
| **Add (rename duplicates)** | Esošie instrumenti tiek saglabāti. Identisks instruments tiek izlaists. Atšķirīgs instruments ar jau izmantotu nosaukumu tiek pārdēvēts par `Name (2)`, pēc tam ar nākamo brīvo sufiksu. |
| **Update same-named** | Instrumenti ar sakrītošiem nosaukumiem tiek atjaunināti uz vietas. To vadības sistēmas numuri un atsauces no operācijām tiek saglabātas. Jaunie nosaukumi tiek pievienoti. |
| **Replace library** | Sakrītošie nosaukumi tiek atjaunināti, un jaunie nosaukumi tiek pievienoti. Dokumenta instrumenti, kuru failā nav, tiek noņemti, ja vien tos neizmanto kāda operācija. |

**Import tool holders** (sadaļā **Settings > Tools and import**; izvēlnē **Import…** ir saite uz to) nosaka, vai kopā ar instrumentiem tiek importēti ķermeņi. Pēc noklusējuma tas ir atzīmēts un tiek atcerēts kā lietotāja iestatījums. Režīmā Add, noņemot atzīmi, tiek pievienoti tikai instrumentu ieraksti bez ķermeņiem. Režīmā Update vai Replace, noņemot atzīmi, tiek saglabāts esošais dokumenta turētājs; arī fails bez ķermeņa saglabā šo turētāju. Saglabātajam turētājam jāder ienākošajam instrumentam. Importēta ķermeņa izmaiņa var padarīt operācijas novecojušas.

Tajā pašā darbvirsmas lietotnes sadaļā ir rinda **cadmpeg program**: pilns ceļš uz cadmpeg pārveidotāju natīvajiem CAD failiem. Atstājiet to tukšu, lai pārveidotājs tiktu meklēts PATH norādītajās mapēs. Ceļam jābūt absolūtam; noraidīts ceļš tiek nosaukts statusa rindā un neko nemaina. Pagaidām ar to netiek pārveidots neviens natīvais formāts.

Pirms jebkādām izmaiņām tiek pārbaudīts viss fails un plānotais imports. Imports ir viens atsaukšanas solis. Rezultātā ir norādīts, kuri instrumenti tika pievienoti, pārdēvēti, izlaisti, atjaunināti, aizstāti vai noņemti un kuri turētāji tika saņemti. Par datu apmaiņu bez grafiskās saskarnes skatiet [CLI](@/guide/automate/cli.md) un [MCP](@/guide/automate/mcp.md).

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Darbgaldu instrumentu tabulas (Tormach PathPilot un Hurco WinMax)

CamCraft importē un eksportē vadības sistēmas instrumentu tabulas, lai instrumentu numuri un diametri jūsu uzdevumā atbilstu jūsu darbgaldam vai simulatoram, nepārrakstot katru rindu.

### Tormach PathPilot (.csv)

**Instrumentu pārnešana no PathPilot uz CamCraft:**

1. PathPilot vadības sistēmā (vai PathPilot Hub) atveriet cilni **Offsets** un izvēlieties **Export**.
2. Ievadiet faila nosaukumu un saglabājiet `.csv` failu. Darbgaldā no cilnes **File** nokopējiet failu USB atmiņā.
3. Programmā CamCraft saskaņojiet dokumenta mērvienības (**mm** vai **Inches**) ar sava PathPilot darbgalda mērvienībām (vai MCP/skriptu izsaukumos nododiet `"units"`).
4. Atveriet **Tool library**, izvēlieties importa režīmu (izmantojiet **Replace library**, ja aizstājat esošu instrumentu komplektu, kuram ir tie paši `T` numuri) un izvēlieties **Import library…**, lai atlasītu `.csv` failu.

CamCraft no katras aizpildītās rindas nolasa instrumenta numuru (1–1000), diametru, aprakstu un neobligātos apzīmējumus (`R:` stūra rādiuss, `loc:` darba garums, `<n>FL` zobu skaits, materiāls un Tormach `[part]` numurs). Tas saglabā PathPilot `Description` kā instrumenta nosaukumu un izlaiž tukšās instrumentu pozīcijas. PathPilot `Z offset` vērtības ir darbgalda vietturi un netiek uzskatītas par instrumenta garumu ārpus turētāja; negatīvas `Max RPM` vērtības (piemēram, `-2.0` skenēšanas sistēmai) ir marķieri, nevis vārpstas ātrumi. Pirms instrumenta trajektoriju ģenerēšanas programmā CamCraft aizpildiet trūkstošos laukus, piemēram, zobu skaitu, darba garumu, ātrumus/padeves un turētāja ģeometriju.

**CamCraft instrumentu nosūtīšana uz PathPilot Hub vai darbgaldu:**

1. Piešķiriet katram instrumentam vadības sistēmas numuru, ko vēlaties izvadīt ar postprocesoru (`1`–`1000`). Izvadot ar postprocesoru, CamCraft šos vadības sistēmas instrumentu numurus ieraksta kā `T<n>` (un `H<n>` garuma korekcijas).
2. Logā **Tool library** izvēlieties **Export library…** un saglabājiet ar `.csv` paplašinājumu (lietojot dokumenta mērvienības, kas atbilst jūsu PathPilot darbgaldam vai Hub profilam). CamCraft ieraksta vajadzīgo `Mill Tool Table` galvenes rindu un `Tool number,Description,Z offset,Diameter,...` kolonnas ar nulles korekcijām.
3. PathPilot vai PathPilot Hub atveriet cilni **Offsets**, izvēlieties **Import** un atlasiet eksportēto `.csv` failu, lai simulatorā vai darbgaldā būtu tie paši instrumentu numuri un diametri kā jūsu ar postprocesoru izveidotajā `.nc` programmā. Pirms griešanas vadības sistēmā nomēriet ar pieskaršanos vai ievadiet instrumentu Z korekcijas.

### Hurco WinMax (.TCM)

**Import library…** nolasa arī Hurco WinMax `.TCM` XML instrumentu bibliotēkas, saglabājot instrumentu numurus, nosaukumus, diametrus, zobu skaitu, darba garumus un instrumentu garumus, leņķus, virsotnes rādiusus, vītnes soļus, ražotāju nosaukumus un `AbsoluteGaugeLength` (kā turētāja garumu no vārpstas bāzes līnijas). Hurco `ToolType` kodi tiek stingri piesaistīti CamCraft instrumentu veidiem; jebkurš WinMax instrumenta tips, kuram CamCraft nav atbilstoša veida (piemēram, ierievjrievu, bezdelīgastes, stūru noapaļošanas vai apakšpuses cekošanas (back spotface) frēzes), tiek noraidīts, nosaucot to vārdā, nevis uzminēts.

**Export library…** ar paplašinājumu `.TCM` ieraksta UTF-8 XML ar BOM un CRLF rindu beigām, kurā ir tikai tie instrumenta ģeometrijas lauki, kas pieder CamCraft. Vadības sistēmas stāvokļa dati (`UsedTime`, `Flags`, `GeometryFlags` un skenēšanas sistēmas korekciju indeksi) netiek iekļauti, lai importēšana WinMax neatiestatītu instrumenta kalpošanas laika vai skenēšanas sistēmas datus. Vai WinMax 9.01 vadības sistēma pieņem eksportētos daļējos `.TCM` failus, vēl jāpārbauda uz darbgalda.

Tas, ko fails norāda kā `AbsoluteGaugeLength`, ir atkarīgs no instrumenta turētāja:

| Turētājs | `AbsoluteGaugeLength` |
| --- | --- |
| Nav turētāja ķermeņa | Instrumenta turētāja garums, kāds ievadīts instrumentam |
| Bibliotēkas turētājs (izvēlēts vai darbgalda noklusējuma) | Bibliotēkā norādītais garums no vārpstas bāzes līnijas |
| Virpas turētāja ķermenis (izvirpošanas grieznis) | Instrumenta turētāja garums, kāds ievadīts instrumentam |
| Uzzīmēts turētāja profils, importēts turētāja ķermenis, komponentu salikums | Nav faila: eksports noraida instrumentu |

Zīmēts vai importēts turētājs vai komponenšu salikums nenorāda instrumenta garumu no vārpstas bāzes līnijas, un nav zināms, ko WinMax vadības sistēma dara ar instrumentu, kuram šī elementa nav. Eksports šādu instrumentu noraida, nosaucot to vārdā, un neieraksta failu. Eksportējiet to uz `.camtools`, kas saglabā turētāju pilnībā.

Eksports arī noraida instrumentu, kura turētāja diametru fails nevar saglabāt: importējot instrumentam ar garumu no vārpstas bāzes līnijas tiek piešķirts turētājs, kura diametrs ir divkāršs kāta diametrs, bet vismaz 20 mm. Platāks turētājs, piemēram, bibliotēkas turētājs, tiek noraidīts, nosaucot to vārdā; lai to saglabātu, izmantojiet `.camtools`.

## Instrumentu numerācija

**Tool number** nosaka numuru darbgalda vadības sistēmā. Nulle nozīmē instrumenta vietu dokumenta instrumentu sarakstā, skaitot no viena. Tieši norādītam numuram jābūt no 1 līdz 99999. Darbgaldam var būt norādīts mazāks vadības sistēmas ierobežojums (`tooling.max_tool_number`, skatiet [Machines](@/guide/check-and-post/machines.md)); katrs postprocesors noraida instrumenta numuru, kas to pārsniedz. Instrumenta numurs nosaka postprocesora izvadīto `T` vārdu un garuma korekcijas numuru, ja attiecīgais postprocesors to izmanto. Instrumenti, kas importēti no PathPilot `.csv` vai Hurco `.TCM` tabulas, saglabā sava faila vadības sistēmas numurus (`T<n>`), un importēšana ir viens atsaucams solis.

Diviem dažādiem instrumentiem nevar būt viens un tas pats tieši norādīts numurs. Vēlāka postprocesora pārbaude atklāj arī sadursmi starp tieši norādītu numuru un automātisku numuru pēc vietas sarakstā. Pārbaude attiecas uz instrumentiem, ko izmanto katrā darbgaldā, arī uz instrumentiem, ko šajā darbgaldā izmanto dažādi uzstādījumi. Pirms postprocesēšanas piešķiriet atšķirīgus numurus, kas atbilst reālā darbgalda instrumentu tabulai.

## Biežākie atteikumi

| Ziņojums vai situācija | Darbība |
| --- | --- |
| `the document has no tools to export` | Pirms eksportēšanas pievienojiet instrumentu. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, neatbalstīta versija vai neatbalstītas mērvienības | Izmantojiet derīgu `.camtools`, PathPilot `.csv` vai Hurco `.TCM` failu. PathPilot rindu 1 atstājiet neskartu. |
| Instruments parādās divreiz, tam nav nosaukuma vai ir nederīgi izmēri | Izlabojiet nosaukto ierakstu. Izmēriem jābūt galīgiem skaitļiem un derīgiem attiecīgajam instrumenta tipam. |
| Hurco instrumenta tipam nav atbilstoša CamCraft instrumenta veida | Noņemiet vai pārveidojiet nosaukto neatbalstīto Hurco instrumenta tipu (piemēram, ierievjrievu frēzi, bezdelīgastes frēzi vai apakšpuses cekošanas (back spotface) instrumentu). |
| `tool number T<n> is already '<other>'s` | Izmantojiet režīmu **Replace library** vai vispirms pārnumurējiet konfliktējošo dokumenta instrumentu. |
| `nothing to import` | Katrs importētais instruments jau sakrīt ar dokumentu. Izmaiņas nav vajadzīgas. |
| `replace would remove tool` | Atstājiet šo instrumentu bibliotēkā vai piešķiriet nosauktajai operācijai citu instrumentu. |
| Saglabāts vai importēts ķermenis neder | Izlabojiet instrumenta un ķermeņa izmērus vai novietojumu. Imports neko nepiemēro. |
| Salāgojuma (mate) trūkst vai tas nav viennozīmīgs | Norādiet vajadzīgās koordinātu sistēmas (frames) un izvēlieties nosauktās mērķa un daļas koordinātu sistēmas. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Izmantojiet Haas postprocesoru, kas kreisās vītnes vītņurbi izvada kā G74. Ar jebkuru citu postprocesoru izmantojiet labās vītnes vītņurbi vai izgrieziet vītni citā veidā. |
| `would both post as T` | Piešķiriet abiem nosauktajiem instrumentiem atšķirīgus vadības sistēmas numurus. |

Šīs pārbaudes neaizstāj mērīšanu, pareizu darbgalda instrumentu tabulu vai [programmas izmēģināšanu uz darbgalda](@/guide/fundamentals/proving-out.md).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
