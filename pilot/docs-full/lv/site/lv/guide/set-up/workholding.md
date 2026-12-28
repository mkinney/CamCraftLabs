+++
title = "Sagataves nostiprināšana un palīgierīces"
description = "Skrūvspīles, plāksnes, piederumi, patronas un importētās palīgierīces, un ko ar tām dara pārbaudes."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Palīgierīce ir tērauds, pret kuru darbgalds nedrīkst atsisties. CamCraft to iekļauj sadursmju pārbaudēs: postprocesora kontrole palīgierīces nolasa tiešraidē, tāpēc instruments vai turētājs, kas ietriektos skrūvspīļu žoklī vai spīlēs, tiek noraidīts, nosaucot to vārdā, pirms postprocesors kaut ko izvada. Sagataves nostiprināšanas modelēšana ir veids, kā apstrādes rezultāta pārbaude pret modeli kļūst uzticama. Palīgierīci nekad neapstrādā; operācija, kuras avots ir palīgierīce, tiek noraidīta.

Viss tālāk aprakstītais tiek pievienots uzstādījuma {{ <icon name="tree-fixture" /> }} **Fixtures** mezglā pārlūkā (katram uzstādījumam ir savas), un katra novietošana vai labošana ir viens atsaukšanas solis. Katrai darbībai ir arī MCP rīks, kas nosaukts pie katra veida.

## Iebūvētās skrūvspīles

**Add built-in vise…** atver dialoglodziņu ar izmēru (žokļu platuma) sarakstu un **5-axis self-centering** sarakstu. Standarta skrūvspīlēm ir nekustīgais žoklis un kustīgais žoklis; pašcentrējošās skrūvspīles abus žokļus aizver pret savu centru, tāpēc sagatave atrodas centrēta. **Place** novieto tās uz darbgalda, pielāgotas uzstādījuma sagatavei: pirms novietošanas dialoglodziņš parāda, kur skrūvspīles atradīsies un cik tālu atvērsies žokļi, vai arī paziņo, ka uzstādījumam vēl nav sagataves (tas piedāvā **Open the Stock page**). Ja ir atzīmēts **Fit to the stock**, **Turn about Z (yaw)** pieņem ceturtdaļapgriezienus (`0`, `90`, `180` vai `270` grādus), lai žokļi iespīlētu pa Y vai X; ja pašreizējā pagriezienā sagatave ir par platu un pagrieziens par 90 grādiem derētu, atteikumā šis pagrieziens ir nosaukts.

Skrūvspīļu rindā **Jaw opening** ar **Set opening** maina atvērumu, bet **Open to stock** pievirza kustīgo žokli pie sagataves. MCP: `add_builtin_vise` (ar neobligātu `turn_deg`, ja `fit_to_stock` ir true), `set_vise`.

## Piederumi

**Add accessory…** pievieno paralēles, 1-2-3 bloku, pakāpienu bloku, plakanās spīles vai mīksto žokli; katru no tiem ģenerē pēc dažiem izmēriem, kurus vēlāk var labot. MCP: `add_accessory`, `set_accessory`.

Mīksto žokli var sākt no viena no deviņiem standarta priekšiestatījumiem: 4 in žokļi ar izmēriem 4 x 2 x 1 un 4 x 1.5 x 1, 5 in žoklis 5.2 x 2 x 1, 6 in žokļi 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 un 6 x 2.5 x 1, kā arī 8 in žokļi 8 x 3 x 1 un 8 x 3 x 1.5 (garums x augstums x biezums, collās). Šis saraksts ir ērtībai, nevis ražotāja katalogs. Žoklim saglabā arī tā skrūvju centru attālumu, skrūvi (vienkāršs teksts, ne vairāk kā 40 rakstzīmes) un materiālu, `aluminum` vai `steel`. Skrūvju centru attālumam jābūt pozitīvam un mazākam par žokļa platumu. Materiālu pagaidām nekas neizmanto. MCP `add_accessory` pieņem `preset`; `add_accessory` un `set_accessory` pieņem `bolt_centres`, `screw` un `material`. Vecāki projekti ielādējas bez izmaiņām.

![Iebūvētas sešu collu skrūvspīles tur sagatavi uz paralēlēm, un gala virsmas un kontūru frēzēšanas trajektorijas neskar žokļus](../../../images/guide/workholding-vise-toolpath.png)

Tas pats dialoglodziņš pievieno virpas patronu: 3 žokļu patronu, 4 žokļu patronu vai cangu patronu. Ja ir atzīmēts **Fit to the stock**, patrona aizveras ap uzstādījuma apaļo sagatavi, un tās gala virsma atrodas pie sagataves apakšpuses; ja sagatave ir apaļa, izvēles rūtiņa atveras jau atzīmēta. Žokļu patronai ir vēl divas izvēles:

- **Grip**: **Outside** (žokļi aizveras ap sagatavi) vai **Inside (in a bore)** (žokļi atveras sagataves urbumā; satvēriena diametrs ir šis urbums, un žokļu korpuss no tā stiepjas uz iekšu). Iekšēju satvērienu novieto pēc pozīcijas, jo sagatave nenorāda savu urbumu.
- **Step height** un **Step depth**: pakāpienveida žokļi. Sagatave balstās uz pakāpiena, tāpēc pielāgotas patronas gala virsma atrodas pakāpiena augstumā zem sagataves. Gludiem žokļiem atstājiet abus 0.

## Stiprinājuma plāksnes un moduļu skrūvspīles

**Add fixture plate…** pievieno plāksni ar urbumu tīklu (montāžas plāksni): izmērs, urbumu solis, pirmā urbuma nobīde un vītne. Vietas tīklā apzīmē tāpat kā izklājlapas šūnas. Plāksnes rindā ir pieejams **Add mod vise pair…**: nekustīgā žokļa bloks un regulējams bloks, kas pieskrūvēti izvēlētos tīkla urbumos, ar **Place pair**. **Edit jaw block…** piedāvā **Set figures** un **Re-fit to stock**. Importētai plāksnei var noteikt tās urbumu tīklu. Iebūvētās plāksnes attēlo kā viengabala (urbumi aizpildīti), un pārbaudēm tā ir drošākā puse. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importētās palīgierīces un bibliotēka

**Import fixture…** nolasa režģa (mesh) vai STEP failu kā palīgierīci. Darbības ar ražotāja modeli (mērvienību pārbaude, orientācija, novietošana) ir aprakstītas [ražotāju palīgierīču lapā](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** saglabā palīgierīci (pirms aizstāt ierakstu ar tādu pašu nosaukumu, tiek jautāts), un **Insert from library…** novieto saglabātu palīgierīci citā uzstādījumā vai dokumentā. MCP: `add_fixture`.

Bibliotēkas logos augšā redzams bibliotēkas fails, un pogas atrodas nemainīgā apakšjoslā. Logā **Save fixture to library** ir izvēles rūtiņa katrai uzstādījuma palīgierīcei, izvēle **Placed by** (**Model origin** vai **Bottom centre**) un neobligāta piezīme **Note**. **Insert from library** uzskaita saglabātās palīgierīces ar to skaldņu skaitu un piezīmi un prasa bāzi (X, Y, Z un trīs pagriezienus), kur palīgierīce uzstādījumā jānovieto. Jautājumi **Replace in the library** un **Delete from the library** atveras virs loga: dzēšana maina bibliotēkas failu, un to nevar atsaukt. Taustiņš Enter neatbild ne uz vienu no šiem jautājumiem; noklikšķiniet uz **Replace** vai **Delete**, bet Cancel vai Escape atstāj logu atvērtu un aizver tikai jautājumu.

Novietojiet palīgierīci tās rindā ar **Place…** (X, Y, Z un pagrieziens ap Z) vai **Locate part…**, kas detaļas skaldni vai virsotni savieno ar palīgierīces skaldni vai virsotni (no viena līdz trim salāgojumiem, piemēram, palīgierīces pamatne, žoklis un atdure). Ja novietojums iebīda detaļu vai sagatavi palīgierīces iekšpusē, parādās brīdinājums, kurā nosaukti abi un punkts pārklāšanās vietas tuvumā. Tas ir brīdinājums, nevis atteikums, jo skrūvspīles bieži tiek zīmētas aizvērtas uz nominālās detaļas.

## Sagataves nostiprināšana virpošanā

Patrona ir iebūvēts piederums (skatīt iepriekš) vai importēta vai bibliotēkas palīgierīce. Patronai, kas griežas kopā ar detaļu, atstājiet **Fixed (does not turn with the part)** neatzīmētu. Atzīmējiet to aizmugurējai balstei vai galdam, kas stāv uz vietas, kamēr rotācijas ass rotē detaļu, un tiek pārbaudīts darbgalda koordinātu sistēmā.

Virpas vai virpošanas-frēzēšanas (piedziņas instrumenti) uzstādījumam lapā Setups ir arī **Workholding max rpm** (**Apply rpm** / **Clear rpm**) – patronas vai cangas nominālais maksimālais apgriezienu skaits. To ievēro šādi:

- Nemainīgs griešanas ātrums (G96) tiek ierobežots līdz mazākajam no darbgalda, instrumenta un sagataves nostiprināšanas maksimumiem.
- Operāciju ar nemainīgiem apgriezieniem (G97), kas pārsniedz šo maksimumu, postprocesors atsaka, nevis klusi ierobežo: griešana tika plānota ar šiem apgriezieniem, tāpēc labojums jāveic jums.
- Sagataves rotēšanu ap C asi (piedziņas instrumenti) salīdzina ar ierobežojumu pēc darbgalda C ass ātruma.

MCP: `set_workholding_max_rpm`.

Virpas turētāja ķermeni pārbauda arī attiecībā pret uzstādījuma sagataves nostiprināšanu: patronas žokļiem, kas griežas kopā ar detaļu, un nekustīgām tērauda daļām, piemēram, aizmugurējo balsti vai lineti. Kad 4. ass, kas rotē sagatavi ap X, pagriež to vajadzīgajā leņķī, postprocesors pārbauda, vai rotējošā sagatave neaizķer skaldni, pie kuras pieskrūvēta rotācijas ass ierīce, un nekustīgās palīgierīces gar to. Sadursmes gadījumā postprocesors atsaka izvadi un nosauc sadursmi, bet nekustīgās tērauda daļas, ko rotācijas brīvtelpas pārbaude nevar nolasīt, tiek nosauktas kā neizvērtētas.

## Frēzēšanas galds (router) un plazma

CamCraft nav vakuuma galda vai līstīšu galda modeļa. Plakanai loksnei uz frēzgalda (router) [Sheet job](@/guide/check-and-post/machines.md) norāda loksni, Z nulles punkta atrašanās vietu (loksnes augša vai aizsargplāksne), pieļaujamo caurejoša griezuma iedziļinājumu aizsargplāksnē un drošo attālumu virs spīlēm. Palīgierīces ir tērauds, no kura jāizvairās, tāpēc skrūvi vai spīles var modelēt kā importētu palīgierīci vai piederuma palīgierīci, un nekas netur loksni jūsu vietā.

## Ja mainās sagatave

Palīgierīci sagatavei pielāgo vienu reizi. Tā nepārvietojas, kad vēlāk maināt sagataves izmēru vai vietu. Ja skrūvspīles, paralēles, plāksne, bloks vai patrona tad atrodas atstatu no sagataves vai tajā, kartīte Issues pasaka, kura un par cik, un postprocesors tiek aizturēts. Nospiediet **Seat on the stock** vai, ja detaļu nekas nebalsta un žokļi to tur, nospiediet **Part hangs here**. Ja sagatave ir pārvietota pilnīgi ārā no vienīgajām skrūvspīlēm vai nost no vienīgā bloka, rindā ir norādīts attālums: pielāgojiet palīgierīci sagatavei vēlreiz vai pārvietojiet to turp. Arī patrona, kas nevar aizvērties ap jauno sagatavi, piemēram, ap taisnstūra bloku, aiztur postprocesoru: izmantojiet patronu vai sagatavi, kas der, vai parādiet īstos žokļus ar importētu palīgierīci. Importētas vai zīmētas palīgierīces balstvirsma šeit netiek pārbaudīta: pārbaudiet to pats.

## Palīgierīces, kas stāv viena uz otras

Darbgaldā bloks vai skrūvspīles stāv uz tā, kas ir zem tiem. Ja modelī ir redzama sprauga starp palīgierīci zem detaļas un palīgierīci zem tās, apakšējā darbgaldā ir augstāk nekā modelī, un griezums varētu to sasniegt. Tad postprocesors tiek aizturēts: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** rāda to pašu rindu. Izlabojiet augstumus ar **Place…**. Ja sprauga ir arī darbgaldā, nospiediet **Gap is right**. Šī atbilde attiecas tikai uz šo attālumu: cita sprauga jautā vēlreiz. Ja režģim ir pārāk daudz skaldņu, lai to nolasītu, ziņojumā ir nosaukta katra palīgierīce, kas netika izvērtēta: pirms apstiprināšanas salīdziniet šos augstumus ar darbgaldu. Zemākā palīgierīce stāv uz darba galda, un tai atbilde nav vajadzīga. Tapa, skrūve vai uzgrieznis, kas tikai karājas plāksnē, neko nenes: tad ziņojumā teikts, ka palīgierīce "rests only on" to, "which is not shown to stand" (balstās tikai uz to, par ko nav parādīts, ka tas stāv). Tiek ieskaitīts tikai plakans, horizontāls kontakts. Apaļš stienis, V veida bloks vai ķīlis "touches ... on a line or a slope only" (pieskaras tikai pa līniju vai slīpni) vai rāda attālumu, arī ja tā augstums ir pareizs: salīdziniet to ar darbgaldu un nospiediet **Gap is right**. Spīle, zem kuras ir gaiss, netiek izvērtēta. MCP: `confirm_fixture_gap`.

## Otrie uzstādījumi

**New setup** ar atzīmētu **Carry stock and WCS over** nokopē sagatavi un darba koordinātu sistēmas nulles punktu; novietojiet kopiju no jauna, lai aprakstītu pārstiprināšanu. Uzstādījums, kura sagataves avots ir tas, ko atstāja iepriekšējais uzstādījums, pārbauda savas palīgierīces attiecībā pret šo pārnesto ķermeni. Skrūvspīļu žoklis vai spīles, kas atrodas iepriekšējā uzstādījuma atstātā materiāla iekšpusē, tiek atteikti: uzstādījuma palīgierīce "stands inside the stock carried from" (atrodas no iepriekšējā uzstādījuma pārnestās sagataves iekšpusē), tāpēc pārvietojiet palīgierīci vai vēlreiz pārbaudiet nostiprinājumu.

Arī **Fit to the stock**, **Open to stock** un paralēļu, patronas un moduļu skrūvspīļu pielāgošana izmanto šo pārnesto ķermeni. Ja pirmajā uzstādījumā apstrādāta augšas gala virsma un otrajā detaļa tiek apgriezta, skrūvspīles atrodas zem apstrādātās puses un žokļi aizveras uz tā, kas atrodas starp tiem. Ja kāda iepriekšējā uzstādījuma operācija ir novecojusi, pielāgošana tiek atteikta, un ziņojumā šī operācija ir nosaukta: vispirms ģenerējiet to vai novietojiet skrūvspīles pēc pozīcijas.

Iebūvētām skrūvspīlēm šādā uzstādījumā jāatrodas pie šīs sagataves. Detaļai jāguļ uz skrūvspīļu pamatnes vai uz paralēlēm, kas stāv uz pamatnes, un abiem žokļiem tai jāpieskaras. Ja tā nav, kartīte Issues parāda, kas nav kārtībā un par cik, palīgierīču pārbaude Fixture netiek izturēta un postprocesors tiek aizturēts. Ir divi risinājumi:

- **Seat on the stock** pārvieto skrūvspīles kopā ar to paralēlēm pie sagataves un aizver žokļus vienā atsaucamā solī. Nekas nepārvietojas, kamēr to nenospiežat.
- **Part hangs here** norāda, ka detaļu nekas nebalsta un žokļi to tur šajā augstumā, piemēram, tāpēc, ka izņēmāt paralēles. Tas attiecas tikai uz augstumu. Ja mainās sagatave, žokļi, paralēles vai skrūvspīles, CamCraft jautā vēlreiz.

Detaļai, kas guļ uz plāksnes, bloka vai paralēlēm bez skrūvspīlēm, jāpieskaras kādam no šiem elementiem. Spīles vai atdure uz plāksnes to nemaina. Tiek ņemta vērā arī mīkstā žokļa ligzdas pamatne. CamCraft vēl nepārbauda, uz kā stāv palīgierīces: ja skrūvspīles vai bloks atrodas virs plāksnes ar spraugu, postprocesors liek pārbaudīt šos augstumus.

Ja iepriekšējais uzstādījums atdalīja detaļu no tās rāmja, tiek turēts tikai gabals ar detaļu. Rāmis joprojām ir uzstādījuma sagatavē: lai spīlētu vietā, kur atradās rāmis, piešķiriet uzstādījumam savu sagatavi. Importētu skrūvspīļu balstījums netiek pārbaudīts, un postprocesors to paziņo. Salīdziniet modeli ar darbgaldu un nospiediet **I checked the seat**: rinda pazūd, līdz mainās sagatave, kāda detaļa vai palīgierīce. Tāpat ir ar guļošu apaļstieni, kas apstrādāts iepriekšējā uzstādījumā, jo tā apaļās malas ir zināmas tikai ar aptuveni pusmilimetra precizitāti. Ja novirze ir lielāka, postprocesors tiek aizturēts un tiek norādīts attālums. MCP: `seat_fixture`.

Mīkstie žokļi 2. operācijai ir piederums otrajā uzstādījumā. Skatiet [Uzstādījumi](@/guide/set-up/setups.md).

## Biežākie atteikumi

| Jūsu darbība | Ko redzat | Risinājums |
|---|---|---|
| Instruments vai turētājs aizsniedz palīgierīci | pārbaudes problēmas rinda `<operation>: <hit>`, kurā nosaukta kustība un trāpītā tērauda daļa | pārvietojiet palīgierīci vai mainiet instrumenta trajektoriju vai instrumentu |
| Palīgierīci nevar izvērtēt (atvērts režģis) | palīgierīci izvērtē pēc tās ierobežojošā paralēlskaldņa, kas kļūdās par labu sadursmei | salabojiet režģi vai pieņemiet ierobežojošo paralēlskaldni |
| Novietojāt palīgierīci detaļas vai sagataves iekšpusē | brīdinājums: detaļa "would sit inside the fixture" (atrastos palīgierīces iekšpusē) vai sagatave "would sink into the fixture" (iegrimtu palīgierīcē) | novietojiet to no jauna vai izveidojiet saskares no jauna |
| Postprocesēts, kad palīgierīce ir iezīmēta detaļā vai neapstrādātajā sagatavē | palīgierīce "is drawn inside" (ir iezīmēta iekšā) detaļā vai sagatavē, ar punktu | novietojiet palīgierīci tur, kur tā stāv darbgaldā, vai izlabojiet tās izmēru, modeli vai sagatavi |
| Vēlāka uzstādījuma palīgierīce iezīmēta sagatavē, ko agrāks uzstādījums varēja nogriezt | "not checked for steel inside the work" (nav pārbaudīts, vai sagatavē nav tērauda), ar palīgierīci un sagatavi | pārliecinieties, ka palīgierīce stāv tur, kur sagatave ir nogriezta |
| Patronas žoklis uzstādījuma pārnestās sagataves iekšpusē | palīgierīce "stands inside the stock carried from" (atrodas pārnestās sagataves iekšpusē) no iepriekšējā uzstādījuma | pārvietojiet palīgierīci |
| Palīgierīce ir modelēta virs spraugas | palīgierīce "is modelled N mm over fixture ... and stands on nothing" (modelēta N mm virs palīgierīces un nestāv uz nekā) | izlabojiet augstumus vai nospiediet **Gap is right** kartītē Issues |
| Skrūvspīles pielāgotas, pirms iepriekšējais uzstādījums apstrādāja to balstīšanas puses gala virsmu | "the stock that 'NAME' leaves starts N mm over its floor" (sagatave, ko atstāj šis uzstādījums, sākas virs skrūvspīļu pamatnes) | **Seat on the stock** tās sagataves problēmas rindā kartītē Issues |
| Mainījāt sagatavi pēc tam, kad pielāgojāt skrūvspīles | "the stock starts N mm over the parallels" (sagatave sākas N mm virs paralēlēm) vai "a jaw stands N mm off the stock" (žoklis atrodas N mm atstatu no sagataves) | **Seat on the stock** tās sagataves problēmas rindā kartītē Issues |
| Pielāgošana uzstādījumā, kura iepriekšējās operācijas ir novecojušas | sagatave, ko atstāj iepriekšējais uzstādījums, "is not known" (nav zināma) | ģenerējiet šo operāciju un tad pielāgojiet vēlreiz |
| G97 pārsniedz patronas nominālo maksimumu | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (rotē sagatavi, pārsniedzot uzstādījuma sagataves nostiprināšanas maksimumu) | samaziniet instrumenta apgriezienus vai norādiet patronas patieso nominālo maksimumu |
| Rotēšana ap C asi pārsniedz nominālo maksimumu, vai nav norādīts C ass ātrums | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (rotēšana ap C asi pārsniedz sagataves nostiprināšanas maksimumu) vai "the machine states no C rate" (darbgaldam nav norādīts C ass ātrums) | norādiet patronas patieso nominālo maksimumu vai darbgalda C ass ātrumu |
| Rediģējāt importētas palīgierīces atvērumu | "is not a built-in vise (an imported fixture has a fixed shape)" (nav iebūvētas skrūvspīles; importētai palīgierīcei ir nemainīga forma) | modelējiet atvērumu, ko izmantosiet, vai izmantojiet iebūvētas skrūvspīles |
| Ierobežojums, kas mazāks par 1 rpm vai pārsniedz augšējo robežu | "a workholding maximum must be at least 1 rpm" (sagataves nostiprināšanas maksimumam jābūt vismaz vienam apgriezienam minūtē) | ievadiet patiesu nominālo maksimumu |

## Nav iekļauts

Mīksto žokļu griešanai un aizmugurējās balstes centriem CamCraft nav sava modeļa. Par skrūvspīļu dziļumu īsāks instrumenta garums ārpus turētāja atklājas tikai tā, ka turētājs vai instruments atduras pret žokli, nevis kā atsevišķs ziņojums.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
