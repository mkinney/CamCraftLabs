+++
title = "Glosārijs"
description = "Ko nozīmē CamCraft termini, lietojot lietotnes vārdus, ar norādi uz rokasgrāmatas lapu, kas apraksta katru no tiem."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Katrā šķirklī ir pateikts, kā CamCraft lieto terminu, un dota saite uz rokasgrāmatas lapu, kurā tas aprakstīts padziļināti. Termini sakārtoti alfabētiskā secībā.

**Adaptive.** Milling 2D operācijas veids, kas veic laukuma rupjapstrādi ar adaptīviem gājieniem, un arī viena no 3D Pocket stratēģijām. Skatiet [Operācijas](@/guide/operations/_index.md).

**Iespējas.** Maska, ko `.cps` postprocesors deklarē savā manifestā: 1 frēzēšanai un 2 virpošanai. Ja postprocesors masku nedeklarē, uzskata, ka tas neveic virpošanu, tāpēc CamCraft nekad nemin, ko dialekts prot. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md#post-processors).

**Pārnestā sagatave.** Materiāls, kas paliek pēc uzstādījuma. Vēlāks uzstādījums to var ņemt par sagataves avotu neapstrādātās sagataves vietā, tāpēc pārbaude un atlikušā materiāla apstrāde redz jau noņemto materiālu. Jauni uzstādījumi var arī pārņemt sagatavi un darba koordinātu sistēmas nulles punktu no aktīvā uzstādījuma. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Sadursme.** Kustība, kas trāpa palīgierīcei. Postprocesors pārbauda, vai visā programmā nav sadursmju, un atsakās to ierakstīt, ja kāda kustība izraisa sadursmi. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL dati.** Griezēja pozīcijas dati (cutter location data): neitrāls instrumenta pozīciju saraksts, ko CAM izveido, pirms kāds postprocesors to pārvērš G kodā. Skatiet [No modeļa līdz darbgaldam](@/guide/model-to-machine.md#the-five-steps).

**Dialekts.** Vadības sistēmas pašas G koda paveids, ko raksta postprocesora skripts. Post lapa piedāvā dialektus pēc nosaukuma. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md#post-processors).

**Sausais izmēģinājums.** Programmas palaišana bez griešanas (gājiens gaisā), lai droši atrastu trauksmes un nepareizas kustības. Skatiet [No modeļa līdz darbgaldam](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Atsevišķs pārveidotājs no natīvajiem CAD failiem uz SolidCraft konstrukcijām (`.sc`). Tas nav CamCraft daļa. Skatiet [No modeļa līdz darbgaldam](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Aprēķina operācijas instrumenta trajektoriju un pārbauda to. Ja ģenerēšana nevar izveidot drošu trajektoriju, tā apstājas ar ziņojumu, kurā nosaukts vainīgais iestatījums vai ģeometrija, un nekad neatstāj daļēju trajektoriju. Skatiet [Operācijas](@/guide/operations/_index.md#generating).

**Nevēlama iegriešanās.** Materiāls, kas noņemts no detaļas tur, kur programma iegriežas modelī. Postprocesors atsakās no programmas ar šādu iegriešanos, un Deviate parāda, kur tā ir. Skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md#common-post-refusals).

**Turētājs.** Instrumentu turētājs, kurā iestiprina griezēju. Turētāja profilu uzzīmē instrumentu redaktorā vai ņem no turētāju bibliotēkas, un turētājs, kas trāpa detaļai, operācijā tiek atzīmēts ar brīdinājumu. Sīkāka informācija rokasgrāmatā ir sadaļā [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md#holders-and-profiles).

**Turētāja ķermenis.** Turētāja ķermenis ir daļa virs tā priekšgala, ko zīmē instrumentu redaktora cilnē Body. Tāpat kā pārējo turētāju, to pārbauda attiecībā pret detaļu. Skatiet [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Piedziņas instrumenti.** Darbināms instruments virpas vai virpošanas-frēzēšanas darbgalda revolvergalvā. Ja trajektorijā norādīti vārpstas C leņķi, tas ir darbs ar piedziņas instrumentu: vārds S darbina piedziņas instrumentu, un sagatave griežas tikai pa C. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol (modeļa konteksta protokols). `camcraft-cli mcp` darbina CamCraft kā MCP serveri, lai MI aģents to varētu vadīt bez grafiskās saskarnes ar tām pašām atsaucamajām komandām, ko izmanto logs. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md#headless-posting).

**Virpošana-frēzēšana.** CamCraft tā ir virpa (daudzfunkciju virpošanas centrs), kas arī frēzē ar piedziņas instrumentiem, parasti uz C ass, tāpēc tā frēzē un virpo vienā uzstādījumā. Komanda Mill-turning grupā Setup parāda gan frēzēšanas, gan virpošanas operāciju grupas. Iebūvētais darbgalds ir `millturn.mch` (Multitasking 5-axis). To pašu vārdu dažkārt lieto virpošanai uz frēzmašīnas, kas ir cits uzstādījums: skatiet atsevišķo šķirkli par virpošanu uz frēzmašīnas. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#machines).

**Modelis.** Importēts 3D režģis, STEP fails vai SolidCraft konstrukcija (STL, OBJ, STEP, `.sc` vai `.solidcraft`), kas apraksta detaļu. Importējiet to ar **File > Import model…**. Skatiet [Pirmā palaišana](@/guide/getting-started/first-run.md#a-first-toolpath).

**Natīvais fails.** CAD programmas pašas fails (`.f3d`, `.sldprt`) ar rediģējamu modelēšanas operāciju vēsturi. CamCraft to neatver: eksportējiet STEP vai pārveidojiet to ar Dutchman. Skatiet [No modeļa līdz darbgaldam](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operācija.** Viens apstrādes solis: instruments, apstrādājamais laukums un tas, kā to griezt, ko iestata operācijas cilnēs Geometry, Heights, Passes, Lead in / Lead out, Feeds (padeves) un (dažiem veidiem) Machine. Skatiet [Operācijas](@/guide/operations/_index.md).

**Detaļa.** Fiziskais priekšmets, ko apstrādā. Modeļi to apraksta, to izgriež no sagataves, un Deviate ar to salīdzina apstrādāto sagatavi. Skatiet [Pirmā palaišana](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocesors.** `.cps` skripts, kas pārvērš operācijas vienas vadības sistēmas NC programmā. Uzstādījumam postprocesoru izvēlas lapā Post, vai arī tas ielādē savu ar **Load post (.cps)**. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md#post-processors).

**Samazināta precizitāte.** STEP modelis, kas importēts ar rupjāku režģi, nekā sola importētājs. Modeļa lapa to atzīmē, un programmas pārbaudes vārti atsakās palaist postprocesoru, pamatojoties uz slēdzieniem, par kuriem nevar galvot, līdz modelis tiek importēts vēlreiz ar lielāku soļu budžetu. Skatiet [Pirmā palaišana](@/guide/getting-started/first-run.md#a-first-toolpath).

**Atteikums.** CamCraft atsakās veikt darbību, ko nevar padarīt drošu. Ja tiek atteikta postprocesora izvade, izmaiņa vai ģenerēšana, nekas netiek ierakstīts un tiek nosaukts iemesls; tā nav avārija. Skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

**Atlikušais materiāls.** Materiāls, kas pēc iepriekšējām operācijām vēl nav nogriezts un ar ko strādā vēlākās operācijas un atlikušā materiāla apstrāde. **Frame rest** pārvieto skatu uz sliktāko nenogriezto vietu. Skatiet [Operācijas](@/guide/operations/_index.md#checking).

**Uzstādījums.** Viens veids, kā detaļa tiek turēta vienā darbgaldā: tā sagatave, darba koordinātu sistēmas nulles punkts, darbgalds, postprocesors, palīgierīces, instrumenti un operācijas. Skatiet [Uzstādījumi](@/guide/set-up/setups.md).

**Iestatīšanas karte.** Viena uzstādījuma teksta lapa, kurā uzskaitīti tā instrumenti maiņas secībā, ar griešanas un ātro pārvietojumu garumiem un aprēķināto laiku. **Export setup sheets…** tās ieraksta; postprocesēšana to nedara. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#setup-sheets).

**Single block.** Vadības sistēmas režīms, kurā tiek izpildīta viena rinda un pēc tam gaidīts. Tas ir drošs veids, kā soli pa solim iziet jaunu programmu. Skatiet [Programmas pārbaude darbgaldā](@/guide/fundamentals/proving-out.md).

**Novecojusi.** Operācija, kuras instrumenta trajektorija vairs neatbilst ievaddatiem: pēc tās ģenerēšanas ir mainīts modelis, sagatave, instruments, darba koordinātu sistēmas nulles punkts vai pašas operācijas iestatījumi. Novecojusi operācija bloķē postprocesēšanu, līdz tā tiek ģenerēta vēlreiz. Skatiet [Operācijas](@/guide/operations/_index.md#generating).

**Pielikšanas dziļums.** Griešanas dziļums vienā gājienā gar instrumenta asi, iestatījums cilnē Passes. Skatiet [Operācijas](@/guide/operations/_index.md#the-settings-tabs).

**Sānu pielikšana.** Sānu attālums starp blakus gājieniem, iestatījums cilnē Passes. Auto piemēro grēdiņas augstuma likumsakarību tur, kur operācijas veids to piedāvā. Skatiet [Operācijas](@/guide/operations/_index.md#the-settings-tabs).

**Instrumenta izvirzījums.** Garums no instrumenta gala līdz turētāja priekšgala gala virsmai: skaidrieva plus kāts, parādīts instrumenta turētāja profilā. Skatiet [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md#holders-and-profiles).

**Sagatave.** Neapstrādātais bloks, no kura izgriež detaļu: paralēlskaldnis, cilindrs vai modeļa kopija, ko iestata ar **Stock** grupā Setup. Pārbaude un simulācija tajā griež. Skatiet [Uzstādījumi](@/guide/set-up/setups.md).

**Galapstrādei atstātais materiāls.** Materiāls, kas atstāts uz detaļas, lai to noņemtu vēlāka operācija; iestata kā **Stock to leave** cilnē Passes. Skatiet [Operācijas](@/guide/operations/_index.md#the-settings-tabs).

**Instrumenta numurs.** `T` numurs, ko izsauc programma (saukts arī par ligzdas numuru). Tam jāatbilst instrumentam, kas ievietots šajā vietā darbgaldā, un instrumenta rindai vadības sistēmas instrumentu tabulā. Skatiet [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md).

**Instrumenta korekcija.** Instrumenta izmērītais garums (`H`) un rādiuss (`D`), kas saglabāti vadības sistēmā zem tā instrumenta numura. Skatiet [No modeļa līdz darbgaldam](@/guide/model-to-machine.md#at-the-machine).

**Instrumenta vārpsta.** Vārpsta, kas griež griezējinstrumentu, atšķirībā no sagataves vārpstas, uz kuras ir patrona. Frēzēšanas postprocesora S vada tieši to. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#machines).

**Instrumenta trajektorija.** Griezējinstrumenta kustības, ko operācija ģenerē un saglabā operācijas kešatmiņā. **Paths** parāda visas kešatmiņā saglabātās trajektorijas uzreiz. Skatiet [Operācijas](@/guide/operations/_index.md#generating).

**Virpošana ar frēzmašīnu.** Frēzmašīna, ko izmanto kā virpu: detaļa griežas frēzmašīnas vārpstā, virpošanas instrumenti stāv uz galda, un katram instrumentam ir savs darba koordinātu sistēmas nulles punkts. Dažas darbnīcas arī to sauc par „mill-turn”, taču tas nav CamCraft Mill-turn veids (piedziņas instrumenti uz virpas). CamCraft frēzmašīnas uzstādījumam ir režīms ar detaļu vārpstā, ko var iestatīt tikai, izmantojot MCP. Cangas priekšgalam un blakus esošajiem uz galda novietotajiem instrumentiem sadursmes vēl netiek pārbaudītas: šos drošības attālumus pārbaudiet pats.

**Verify.** Visas programmas pārbaude pirms tās ierakstīšanas: simulētajā sagatavē nav nevēlamu instrumenta iegriezumu detaļā, neviena kustība neietriecas palīgierīcē un neviena kustība nepārsniedz ierobežojumu, ko nosaka uzstādītā mašīna. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Sagataves koordinātu sistēma, kurā ir rakstīta programma. Katram uzstādījumam ir sava, un postprocesors to apzīmē ar G54 līdz G59. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#work-offset).

**Darba koordinātu sistēmas nulles punkts.** WCS novietojums uz sagataves, ko iestata ar **Origin** Setup grupā. Augstumi, kas mērīti no darba koordinātu sistēmas nulles punkta, izmanto uzstādījuma nulles punktu. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#work-offset).

**Sagataves vārpsta.** Vārpsta, uz kuras virpai vai virpošanas-frēzēšanas mašīnai ir patrona. Virpošanas sadaļa tiek atvērta uz tās, un nemainīgu apgriezienu (G97) ātrums, kas pārsniedz uzstādījuma patronas pieļaujamo, tiek noraidīts, nevis ierobežots. Skatiet [Uzstādījumi](@/guide/set-up/setups.md#machines).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
