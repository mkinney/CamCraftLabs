+++
title = "Plazmas griešana"
description = "Operācija Plasma Profile: griezuma platums, griešanas virziens, pieejas un atvirzīšanās gājieni, mazi caurumi, tai nepieciešamais plazmas galds un postprocesors, kā arī noraidījumi, ar kuriem saskarsieties visbiežāk."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lappuse ir uzziņa par **Plasma Profile** un **Center Punch** [operāciju](@/guide/operations/_index.md) lentes grupā **Plasma**. Par pašām cilnēm un to, ko atlasa klikšķis, skatiet minēto lappusi; par to, ko noraidījums nozīmē vispār, skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

Garumi ir mm (collu dokumentā — collās), padeves — mm/min (in/min).

Zilā krāsa rāda operācijas gājienu; oranža raustīta līnija rāda pieeju un atvirzīšanu; pelēkā krāsa rāda sagatavi. Šīs shēmas nav ģenerētas NC trajektorijas, un tām nav mēroga.

## Darbgalds, instruments un postprocesors

**Plazmas galds.** Plasma Profile ir nepieciešams uzstādījums, kura mašīna ir plazmas galds, piemēram, iebūvētais **Tormach 1300PL**; frēzmašīna, virpa vai virpošanas-frēzēšanas mašīna (ar piedziņas instrumentiem) tiek noraidīta ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Savukārt plazmas galds nepieņem nekādas citas operācijas ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Deglis.** Instruments ir plazmas deglis, un tā diametrs ir griezuma platums. Jebkas cits tiek noraidīts ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); deglim nenorāda apgriezienus minūtē ("a plasma torch turns no spindle - its rpm must be 0 ...").

**Plazmas postprocesors.** Postprocesors **Tormach PathPilot Plasma** apkalpo plazmas galdus, un tikai tos. Mašīnas pārbaude izvērtē X/Y ass gājienu un padevi attiecībā pret galdu un noraida vārpstas komandu, sasvērtu vai pagrieztu kustību, kā arī vairāk instrumentu, nekā galdam ir. Z ir degļa pacēlājs: caurdedzes un griešanas augstumu iestata vadības sistēma, tāpēc griešanas dziļums un Z ass gājiens netiek vērtēti, un degļim netiek veikta 3D sagataves simulācija. Tā vietā caurejošo griezumu vērtē plazmas noteikumi postprocesora pārbaudes posmā (skatīt tālāk).

## Plasma Profile

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Skats no augšas uz degļa gājienu no caurdedzes punkta pa pieejas gājienu un plāksnes ārējo profilu.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile izmanto sākumpunktu un izejas punktu. Caurdedze notiek tās pievirzīšanas sākumā, kas nonāk sākumpunktā. Atvirzīšana un degļa izslēgšana notiek izejas punktā. Atlase, kuru nevar izpildīt atbilstoši kādam plazmas noteikumam, tiek noraidīta ar paziņojumu, kurā tā nosaukta.

<a id="stored-torch-recipes"></a>

### Saglabātās degļa receptes

Plazmas deglis var saglabāt griešanas datu receptes pēc materiāla un precīza plāksnes biezuma. Katrā receptē norādīta tās griešanas padeve un griezuma platums. Tajā var būt arī griešanas, caurdedzes un pārvietošanās augstumi, caurdedzes aizture, peļķes pārlēciena (puddle jump) procentuālā vērtība un aiztures laiks, strāvas stiprums, loka spriegums, caurdedzes spēja un sākuma no malas pazīme. Tukšas neobligātās vērtības nozīmē, ka tiek izmantota pašas vadības sistēmas tabula; griešanas tabulas vērtības netiek piegādātas vai secinātas.

Receptes tiek ievadītas ar projektu, instrumentu bibliotēku vai MCP instrumenta definīciju. Instrumentu redaktors tās saglabā, taču tajā vēl nav recepšu redaktora. **Saglabātās receptes pagaidām neiestata operācijas parametrus, instrumenta trajektorijas vai postprocesora izvadi.** Joprojām iestatiet operācijas vai vadības sistēmas tabulu tieši.

Nederīga recepte tiek noraidīta, norādot instrumenta nosaukumu. Biezumam, griezuma platumam un padevei jābūt pozitīviem. Dublēti materiāla un biezuma ieraksti tiek noraidīti. Plāksnei, kas ir biezāka par norādīto caurdedzes spēju, nepieciešams sākums no malas. Materiāls viens pats nekad neizvēlas biezuma recepti, un tuvākais biezums netiek izmantots.

### Operācijas iestatījumi

**Paredzēts:** detaļu izgriešanai no plakanas plāksnes: viens caurejošs griezums katrai kontūrai ar griezuma platuma nobīdi uz atkritumu pusi, loka pieejas un atvirzīšanās gājieni, caurumi pirms ārējās kontūras, kas atbrīvo detaļu, un lēnāks griezums ar caurdedzi centrā maziem caurumiem.

**Atlase:** griežamās slēgtās kontūras un vaļējie posmi cilnē Geometry. Bez atlases tiek griezts modeļa caurejošais siluets. Slēgtu kontūru griež ar griezuma platumu atgriezuma pusē; vaļēju posmu griež pa tā viduslīniju, bez griezuma platuma puses un bez pieejas un atvirzīšanās gājieniem.

| Cilne | Iestatījums | Noklusējums |
|---|---|---|
| Ģeometrija | Griezuma platums | Deglis: degļa diametrs |
| Ģeometrija | Kompensācija | Datorā (nobīdīta trajektorija); vai vadības sistēmā (G41/G42) |
| Ģeometrija | Virziens | Ārējās kontūras CW, caurumi CCW; vai apgriezti: ārējās kontūras CCW, caurumi CW |
| Augstumi | Drošais augstums (deglis izslēgts) | 25 virs sagataves augšas |
| Augstumi | Plāksnes augša / Plāksnes apakša | modeļa augša / modeļa apakša |
| Augstumi | Caurdedzes augstums / Griešanas augstums | Vadības sistēma (tukšs) |
| Gājieni | Mazs caurums zem | 32 |
| Gājieni | Mazo caurumu padeve | 65 % |
| Gājieni | Pārdedzināšana | 0 |
| Gājieni | Noturēt ar materiāla tiltiņiem | izslēgts |
| Lead in / Lead out | Pievirzīšanas garums / Atvirzīšanas garums | 5 / 3 |
| Padeves | Griešanas padeve / Caurdedzes aizture | AutoFS (tukšs: vadības sistēmas materiālu tabula) |

**Griezuma platums.** Trajektorija ir degļa centrs: katrs gājiens ar ieslēgtu loku atrodas pusi griezuma platuma nost no detaļas atkritumu pusē. **In control** postprocesorā izvada detaļas kontūru ar G41/G42 un ļauj vadības sistēmai to nobīdīt; tam nepieciešami taisni pieejas un atvirzīšanās gājieni, kuru garums ir vismaz griezuma rādiuss.

**Virziens.** Pēc noklusējuma ārējās kontūras griež pulksteņrādītāja virzienā, bet caurumus — pretēji pulksteņrādītāja virzienam, tāpēc loka veidotā perpendikulārā mala ir detaļas pusē, bet slīpā mala — atgriezuma pusē. **Reversed** apmaina abus, un trajektorija to norāda.

**Pievirzīšanas un atvirzīšanas gājieni.** Loki atgriezuma pusē. Gājiens, kuram blakus detaļai nav vietas, tiek saīsināts, un trajektorija to nosauc ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Vietu pārbauda visā gājiena garumā, hordu pa hordai, tāpēc plāna kaimiņu detaļa starp diviem gājiena punktiem nekad netiek šķērsota: gājiens tiek saīsināts vai, ja neder neviens garums, noraidīts ar paziņojumu, kurā tas nosaukts. Tāda pati pārbaude attiecas uz ūdens strūklas un lāzera pievirzīšanas un atvirzīšanas gājieniem, mazā cauruma pievirzīšanu un caurdedzes līniju.

**Mazi caurumi.** Caurumā, kura šķērsizmērs ir mazāks par **Small hole below** vai mazāks par 1.5x plāksnes biezuma, pieeja sākas tuvu tā centram, atvirzīšanās gājiena nav (tā vietā **Overburn** turpina griezumu aiz sākuma), un griešana notiek ar **Small hole feed** no griešanas padeves.

**Tiltiņi.** **Hold with tabs** atstāj neizgrieztas spraugas **Tab width** platumā, kas notur detaļu plāksnē, lai tā nevarētu sasvērties uz augšu pret degli. **Automatic tabs** vienmērīgi izvieto noteiktu skaitu tiltiņu vai pa tiltiņam ik pēc noteikta attāluma ap katru ārējo kontūru, neskarot asos stūrus. Ja norādīts attālums, neviens griezums starp diviem tiltiņiem nav garāks par šo attālumu: ja tiltiņš jāpārbīda nost no stūra, CamCraft pievieno vēl vienu tiltiņu. Tiltiņa pozīcija attiecas uz kontūru, kas ir vistuvāk tās X, Y. Kontūras individuālais iestatījums piešķir kontūrai, kas ir vistuvāk tā punktam, savus automātiskos tiltiņus vai nevienu. Kontūru ar tiltiņiem griež pa posmiem: deglis izslēdzas pie katra tiltiņa un pēc tā tiek aizdedzināts no jauna, ar taisniem pieejas un atvirzīšanās gājieniem. Tiltiņš uz maza cauruma vai uz kontūras ar sākumpunktu vai izejas punktu tiek noraidīts ar paziņojumu, kurā tas nosaukts. Katrs posms izmanto savas kontūras pieejas un atvirzīšanās gājienu garumus, ieskaitot šo gājienu individuālo iestatījumu; gājiena veids, kas ietu pāri tiltiņam, tiek novietots perpendikulāri griezumam. Sākot no malas, katrs posms atsevišķi sākas ārpus plāksnes malas, un posms, kuru nevar sasniegt neviens taisns ceļš no plāksnes malas, tiek noraidīts ar paziņojumu, kurā tas nosaukts.

**Viena automātiskā tiltiņa atcelšana.** Kamēr kontūrai ir automātiskie materiāla tiltiņi, cilnes Passes tiltiņu rindās ir redzams **Suppress an automatic tab**. Norādiet tam punktu: tiek izlaists tas automātiskais tiltiņš, kura spraugas viduspunkts ir vistuvāk šim punktam un nav tālāk par tiltiņa platumu plus griezuma rādiusu, bet pārējie tiltiņi paliek savās vietās. **Remove suppressed tab** šo punktu atkal noņem. Punkts, kas nenorāda nevienu automātisko tiltiņu, divi punkti, kas norāda vienu un to pašu tiltiņu, punkts, kas nav galīgs skaitlis, un atcelšana operācijā bez automātiskajiem tiltiņiem tiek noraidīti, ziņojumā tos nosaucot. MCP `edit_operation` iestata sarakstu ar `{"tabs": {"suppress": [[x, y]]}}` un notīra to ar tukšu sarakstu.

**Automātisko tiltiņu pārvietošana.** **Automatic tabs start offset** (cilne Passes, redzams, kamēr kontūrai ir automātiskie materiāla tiltiņi) pārvieto katras kontūras pirmo automātisko tiltiņu par šo attālumu pa tās griezumu pretēji pulksteņrādītāja virzienam no kontūras garākās malas vidus. Pārējie tiltiņi seko ar to pašu soli, un to skaits nemainās. Nobīde turpinās apkārt pa kontūru, un katrs tiltiņš joprojām tāpat kā līdz šim tiek attālināts no asa stūra vai manuāla tiltiņa. 0 (noklusējums) izvieto tiltiņus tur, kur tie bija vienmēr. Vērtība, kas nav skaitlis, negatīva vērtība, vērtība, kas lielāka par 100000 mm, un nobīde bez automātiskajiem tiltiņiem tiek noraidītas, ziņojumā tās nosaucot. MCP `edit_operation` to iestata ar `{"tabs": {"start_offset": 10}}`.

**Cilpas stūros un pārgriešana.** Katrā ārējā stūrī, kurā griezums pagriežas par norādīto leņķi vai vairāk, atgriezuma daļā var izveidot cilpu trīsstūra vai loka formā: griezums turpinās taisni garām stūrim, pagriežas atgriezumā un atgriežas uz nākamās malas, lai deglis stūrī nepalēninātos un neaizkavētos uz detaļas. **Overcut** turpina katras noslēgtas kontūras griezumu tālāk aiz tās sākuma; atvirzīšanas gājiens sākas no pārgriešanas beigām. Abas funkcijas iestata, izmantojot MCP (`corner_loops` ar `min_angle`, `size` un `shape`, kā arī `overcut` mm); cilne Passes tās nerāda. Katra cilpa tiek pārbaudīta attiecībā pret detaļu un tās kaimiņiem, kas paplašināti par griezuma rādiusu. Cilpa, kurai nav vietas, tiek saīsināta (pavisam četri mēģinājumi, vispirms ar norādīto izmēru), un trajektorijas piezīmēs tas ir norādīts; ja neviens mēģinājums neder, operācija tiek noraidīta, ziņojumā to nosaucot. Trajektorijas piezīmē ir norādīts, cik tālu sniedzas vistālākā no izveidotajām cilpām: pārbaudiet to attiecībā pret plāksnes malu un spīlēm. Ar **In control** kompensāciju (kompensāciju vadības sistēmā) abas funkcijas tiek noraidītas. Kontūrai ar materiāla tiltiņiem netiek veidota ne cilpa, ne pārgriešana, un mazam caurumam netiek veidota cilpa (mazam caurumam paliek **Overburn**). Plazmas izejas punktam jāatrodas pārgriešanas beigās vai aiz tām.

**Trajektorijas noteikumi un darbības punkti.** Cilnes Passes un cilnes Lead in / Lead out rindas rāda un ļauj rediģēt noteikumus, kas maina padevi griezuma gaitā. Katrs noteikums ir rinda ar slēdzi; tā rindas ir redzamas tikai tad, kad noteikums ir ieslēgts, un padeves koeficients tiek rādīts procentos no griešanas padeves.

- **Lock THC on small holes** mazos caurumos bloķē degļa augstuma vadību.
- **Corner rule:** stūri, kas ir mazāks par **Corner under angle**, griež ar **Corner feed** padevi, sākot **Corner before** attālumā pirms stūra un beidzot **Corner after** attālumā aiz tā, pēc izvēles ar **Corner THC lock**. **Corner dwell** (pēc noklusējuma izslēgts) katrā šādā stūrī aptur iedegtu degli uz **Corner dwell time** laiku, no 0.001 līdz 60 s. Tormach PathPilot plazmas postprocesors tur ieraksta `G4 P<seconds>`; postprocesors, kas nevar ierakstīt aizturi, to noraida, ziņojumā to nosaucot. Aizturi stūros nevar apvienot ar cilpām stūros.
- **Cut end rule:** griezuma pēdējo **Cut end distance** posmu griež ar **Cut end feed** padevi, pēc izvēles ar bloķēšanu.
- **Lead-in rule** (cilne Lead in / Lead out): pievirzīšanas gājiens notiek ar **Lead-in feed**, pēc izvēles ar bloķēšanu.
- **Action points:** **Add action point** nosaka punktu (X, Y), garumu, padeves koeficientu, THC bloķēšanu un neobligātu signāla nosaukumu (A-Z, 0-9, `_`). Punkts iedarbojas uz griezuma posmu, kas ir vistuvāk tā atrašanās vietai, visā punkta garumā. Tiek saglabāti ne vairāk kā 256 punkti; **Remove action point** dzēš vienu.

Noteikumiem ir vajadzīga datora aprēķinātā griezuma platuma nobīde, nevis G41/G42. Apply tos apstiprina kā vienu atsaucamu labojumu.

**Augstumi un padeves.** Viens caurejošs griezums plāksnes augšpusē; dziļuma soļu nav. Tukši atstātus augstumus, padevi un caurduršanas aizturi nosaka vadības sistēma (AutoFS); norādītai vērtībai jābūt pozitīvai ("a stated feed must be positive - leave it blank for the controller's" (norādītajai padevei jābūt pozitīvai - atstājiet lauku tukšu, lai izmantotu vadības sistēmas vērtību)).

**Plazmas griešanas likumi.** Ģenerēšana noraida jebkuru gājienu ar iedegtu degli, kura griezuma platums sasniegtu detaļu, un jebkuru malu, ko griezums nekad nevar sasniegt. Postprocesora pārbaudē griešanas secība un griezumu krustošanās izraisa noraidījumu; griezuma platumu krustošanās un detaļas sasvēršanās izraisa brīdinājumu, kas ir nosaukts rindā:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (kontūra: gājiens ienestu griezuma platumu detaļā norādītajā vietā - noraidīts);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (kontūra: deglis norādītajā vietā nekad nepietuvojas detaļas malai griezuma platuma attālumā - rievu, iegriezumu vai ierievja rievu, kas šaurāka par griezuma platumu, nobīde pārlec un neizgriež; paplašiniet to tā, lai tā būtu platāka par griezuma platumu, vai izmantojiet šaurāku griezumu);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (griešanas secība: kontūra tiek griezta pēc kontūras, kas to aptver - caurums pēc tā ārējās kontūras (vai sala pēc tās cauruma) iegriežas jau atbrīvotā detaļā);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (griezumu krustošanās: vienas kontūras griezums krusto citas kontūras griezumu - griezuma platums iet cauri jau izgrieztai detaļai);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (griezuma platumu krustošanās: kontūra pietuvojas citas kontūras griezumam griezuma platuma attālumā - degļa augstuma vadība var ienirt atvērtajā griezumā).

Šie divi brīdinājumi neaptur postprocesoru. Verify katru no tiem uzrāda kā atradi ar veidu `plasma_kerf_crossing` vai `plasma_tip_up` un ar `blocks_post: false`. Tas pats teksts ir operācijas brīdinājumos. Izlasiet tos, pirms palaižat postprocesoru: tīrs pārbaudes (verify) rezultāts nenozīmē, ka plazmas brīdinājumu nav.

**Biežākie noraidījumi:** "plasma profile: no contour to cut" (nav griežamas kontūras); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (izvēlētā kontūra krusto pati sevi - griešanas trajektorija nevar krustot savu griezuma platumu); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (izvēlētajai kontūrai nav laukuma (nulles garuma vai kolineārs gredzens) - nav, kam griezt apkārt); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (kompensācijai vadības sistēmā vajag taisnu pieejas gājienu, kas ir vismaz griezuma rādiusa garumā - vadības sistēma tā gaitā izveido nobīdi; norādīts arī pieejas gājiena garums); "the clearance plane (...) must stand above the cut plane (...)" (drošajai plaknei jābūt virs griešanas plaknes); "plasma profile: the plate's bottom (...) stands above its top (...)" (plāksnes apakša atrodas virs tās augšas).

## Center Punch

<!-- catalog:examples:start -->
**Piemēri**

Kataloga piemēra vēl nav.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Galvas skats no augšas katra mazā apļa centrā, ar vienu atzīmi katrā centrā un bez atzīmes lielajā aplī.](../../../operation-paths.svg#CenterPunch)

Center Punch atzīmē centru katram caurumam, kas ir pārāk mazs tīrai caurduršanai. Urbis seko atzīmei vēlāk. Šī operācija neko negriež.

- **Geometry.** Izvēlieties apļus vai izmantojiet modeli: katrs noslēgts aplis modeļa kontūrā ir kandidāts. **Minimum diameter** un **Maximum diameter** veido diapazonu. Aplis, kura diametrs ir šajā diapazonā, saņem vienu atzīmi centrā. Citi apļi un citas kontūras atzīmi nesaņem. Ja diapazonā nav neviena apļa, operācija tiek noraidīta, ziņojumā to nosaucot.
- **Dwell.** Katras atzīmes ilgums, no 0.001 s līdz 60 s.
- **Mark with.** **Torch** iededz degli uz aiztures laiku: postprocesors ieraksta `M200`, `M209 P<dwell>`, `G15`, `G16` un `M205` bez griešanas gājiena. **Marking head** izmanto darbgalda otro galvu. Šī galva ir norādīta darbgalda apraksta failā (skatiet [Darbgaldi](../../check-and-post/machines/)). Postprocesors nosūta degli uz atzīmes vietu, no kuras atņemta galvas nobīde, un ieraksta galvas ieslēgšanas kodu, `G4 P<dwell>` un tās izslēgšanas kodu. Deglis netiek iededzināts.

Novietojiet Center Punch pirms tā uzstādījuma griezumiem. Postprocesors izvada programmu koka secībā. Center Punch, kas atrodas pēc Plasma Profile, postprocesora pārbaudē tiek noraidīts, ziņojumā to nosaucot: griezums ir atbrīvojis detaļu, tāpēc vēlāka atzīmēšana nav droša.

Darbgalda pārbaude izvērtē, kurp deglis pārvietojas katrai atzīmei, ņemot vērā galvas nobīdi. Atzīme, kuras dēļ deglis nonāktu ārpus X vai Y ass gājiena, tiek noraidīta, ziņojumā to nosaucot. Arī marķēšanas galva, kas nav norādīta darbgalda apraksta failā, tiek noraidīta, ziņojumā to nosaucot.

Ūdens strūklas un lāzera uzstādījumiem šīs operācijas vēl nav.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
