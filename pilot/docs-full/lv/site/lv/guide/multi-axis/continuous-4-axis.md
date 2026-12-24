+++
title = "Nepārtrauktā 4 asu apstrāde: rotācijas operācijas"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow un Rotary Guided: galapstrāde un rupjapstrāde ar rotācijas asi."
weight = 3
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Nepārtrauktā 4 asu apstrādē rotācijas ass griežas, kamēr instruments griež. CamCraft programmā tajā ietilpst piecas **Rotary** operācijas: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow un Rotary Guided. Pirmās trīs apstrādā rotācijas formu, piemēram, vārpstas vai izciļņa sagatavi. Rotary Flow apstrādā joslu starp izvēlētām vadošajām ķēdēm; Rotary Guided veic darba gājienus visā detaļas garumā, un tos virza izvēlētas vadošās ķēdes. To iestatījumi, noklusējuma vērtības un atteikumi ir aprakstīti uzziņā [Daudzasu operācijas](@/guide/multi-axis/operations-multiaxis.md); šajā lapā ir aprakstīts tas, kā tajā nav: kā ass saistās ar darbgaldu, padeve, postprocesori un izstrādāts piemērs.

## Kā tiek noteikta ass

Cilnē Passes iestatījums **Rotation axis** norāda operācijas ass virzienu. Ja operācijai ass nav norādīta, CamCraft izmanto uzstādītā darbgalda rotācijas ass līniju caur darba koordinātu sistēmas nulles punktu. Ja nav norādīts ne viens, ne otrs, programma pielāgo asi režģim. Modelim jāatbilst noteiktajai asij. Neatbilstība tiek noraidīta, un atteikumā tā ir nosaukta.

Novietojiet darba koordinātu sistēmas nulles punktu uz rotācijas ass viduslīnijas. A galdam ap X ass iet pa X virzienu. Postprocesora izvadītais burts ir atkarīgs no uzstādītā darbgalda: A darbgaldā Doosan DNM, microARC 4 vai HRT210 un C failā `millturn.mch`. Darbgalda pārbaude postprocesora izvades laikā joprojām izvērtē sniedzamību un gājienu.

## Padeve rotācijas pārvietojumā

`tormach.cps` vienlaicīgiem A ap X pārvietojumiem izmanto apgrieztā laika padevi (`G93`). Pārvietojuma laiks ir garākais no diviem: laiks, kurā instruments ar operācijas padevi noiet postprocesora izvadīto trajektoriju, un laiks, kurā A pagriežas ar darbgalda apraksta failā norādīto ātrumu. Pārvietojums, kas griež tikai A, paliek režīmā `G94` ar F grādos minūtē. `G94` atgriežas pirms katra pārvietojuma, kas nav `G93` padeve, un sekcijas beigās. Darbgalda apraksta failā jābūt norādītam A ātrumam (`max_normal_speed`), citādi postprocesors atsaka. [Jūsu pirmā nepārtrauktā 4 asu programma](@/guide/getting-started/first-continuous-4axis-part.md) izskaidro šādu programmu rindu pa rindai.

`haas.cps` A asij ap X izmanto to pašu laika noteikumu, ar trim atšķirībām, kas izriet no Haas rokasgrāmatām. Arī pārvietojums, kas griež tikai A, ir `G93` pārvietojums: režīmā `G94` vadības sistēma pārvērš F par A ātrumu, izmantojot Setting 34 (detaļas diametru), ko postprocesors nevar redzēt. Ātrā pārvietošana, kas griež A, ir `G93 G1` ar darbgalda lielāko norādīto lineāro padevi, nevis `G0`: ātrajā pārvietošanā Haas asis nonāk galā dažādos laikos. F vārda vērtība nepārsniedz 45000 — tas ir lielākais `G93` F, ko atļauj Haas NGC rokasgrāmata. Ar opciju **Use rotary brake codes** M11 ir pirms pirmā `G93` pārvietojuma un M10 pēc `G94`.

Pārējie komplektā iekļautie postprocesori griešanās kustībai raksta parastu F vārdu bez pārrēķina uz apgriezta laika padevi vai grādiem minūtē. Ja darbgalda apraksta failā ir norādīts griešanās ass ātrums, darbgalda pārbaude novērtē kustību pēc tā, un `fanuc-lathe.cps` noraida C ass ātro pārvietošanu, ja darbgaldam nav norādīts C ass ātrums. Ja vadības sistēmai vienlaicīgām kustībām vajadzīga apgriezta laika padeve, šo postprocesoru izveidoto programmu nevar izmantot tādu, kāda tā ir.

## Postprocesori nepārtrauktām griešanās ass kustībām

Postprocesori ar TCP izvadi ieraksta griešanās asi, kas mainās griešanas laikā: `fanuc.cps` un `doosan-dnm.cps`. `tormach.cps` ieraksta A asi ap X, kas mainās operācijas iekšienē, bez TCP: tas pats pārrēķina katru punktu galda koordinātu sistēmā, turpina skaitīt A arī pāri 360 (PathPilot nepārnes A uz nulli) un kustības, kas griež A, ieraksta apgriezta laika režīmā (`G93`), ievērojot padevi un darbgaldam norādīto A ātrumu. Arī `haas.cps` veic postprocesēšanu nepārtrauktām A ass ap X kustībām bez TCP, ievērojot iepriekš aprakstītos padeves noteikumus. Postprocesori, kas šo režīmu neatbalsta, to noraida. Skatiet [Darbgaldi, kinemātika un TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Griešanās ass operācijas veic radiālā lauka pārbaudi: frēzes joslu salīdzina ar pielāgoto virsmu, sagatavi un detaļu, meklējot nevēlamu instrumenta iegriešanos. Ja režģis importēts rupjāks, nekā solīts, pārsniegumu atskaita no pārbaudē pieļaujamās novirzes, bet, ja pārsniegums ir lielāks par šo novirzi, operācija tiek noraidīta. Sagatave ir uzstādījuma sagataves cietķermenis.

## Gala virsmas un patrona

Rotary Parallel veic visa modeļa galapstrādi, arī abu tā gala virsmu galapstrādi līdz pat asij. Stienis uz griešanās ass ir iestiprināts vienā galā. Ja modelis beidzas tur, kur stienis turpinās patronā, gājiens pa šo gala virsmu nozīmē griezienu cauri stienim. Tāpēc Rotary Parallel nolasa sagatavi. Ja sagatave turpinās aiz kāda modeļa gala vairāk nekā par vienu instrumenta diametru, lodes centrs neiet tālāk par šo galu: gala virsma paliek neapstrādāta, un piezīme pie operācijas nosauc šo galu. Ja sagatave beidzas kopā ar modeli vai turpinās par vienu instrumenta diametru vai mazāk, gala virsmu apstrādā līdz asij. Veidojiet sagatavi tikpat garu kā īsto stieni, lai CamCraft redzētu materiālu, kas tur ir, un pārbaudiet programmu ar izmēģinājuma gājienu gaisā, bez griešanas. Neviens iestatījums šo noteikumu nemaina.

Rotary Offset katram līmenim, kurā griež, izmanto divus griešanās ass apgriezienus. Komplektā iekļautajā microARC 4 failā nav norādīts A ass gājiena ierobežojums, un tas atļauj nepārtrauktu A skaitīšanu. Agrākais noraidījums par -360..360 gājienu vairs nav spēkā. Pielāgotā darbgalda apraksta failā var norādīt A ass gājienu; postprocesors noraida vērtību, kas pārsniedz šo ierobežojumu. Tas nepārbauda īsta darbgalda vadības sistēmas iestatījumus, kabeļus vai palīgierīces.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Griešanās ass galda labajā pusē

Pamācībās ([indeksētā](@/guide/getting-started/first-4axis-part.md) un [nepārtrauktā](@/guide/getting-started/first-continuous-4axis-part.md)) patrona atrodas -X galā: X0 ir stieņa brīvajā gala virsmā, un stienis stiepjas uz -X. microARC 4 var atrasties arī galda labajā pusē. Tad patrona ir +X galā, un stienis stiepjas no X0 uz +X. Kas mainās:

1. **Darbgalda apraksta fails.** Griešanās ass `axis` vektora zīme nosaka, kurā virzienā griežas A ass (`assets/machines/AGENTS.md`). Labajā pusē ierīce ir apgriezta ar galiem otrādi, tāpēc pozitīva A vērtība griež detaļu ap darbgalda +X pretējā virzienā. Uzstādiet **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Tas ir kreisās puses fails `tormach-770mx-microarc4.mch` ar `"axis": [-1.0, 0.0, 0.0]` komponentei `arc4`. Ar šo failu Tormach postprocesors maina A vārdu zīmi uz pretējo: 90 grādu sagāšanu ieraksta kā `G0 A-90` (to fiksē `a_reversed_a_vector_posts_the_angle_negated` failā `crates/app/tests/tormach_fourth_axis.rs`). Neizlemiet tikai pēc galda puses: izlemiet pēc tālāk aprakstītās MDI pārbaudes.
2. **Detaļas orientācija.** Novietojiet stieņa brīvo gala virsmu pie G54 X0 un patronas puses galu +X virzienā. Y0 un Z0 paliek uz A ass viduslīnijas, kā iepriekš. Novietojiet modeli un sagatavi tā, lai stienis stieptos no X0 uz +X, tāpat kā tas atrodas uz darbgalda. Rotary Parallel atstāj neapstrādātu modeļa patronas puses gala virsmu, kas tagad ir +X galā, ja sagatave turpinās aiz tās vairāk nekā par vienu instrumenta diametru; piezīme pie operācijas nosauc šo galu. Veidojiet sagatavi tikpat garu kā īsto stieni.
3. **Pārbaudiet A ass virzienu uz darbgalda.** MDI režīmā, kad instruments ir drošā attālumā, no A0 izpildiet `G0 A90`. Ja augšā nonāk tā puse, kas bija vērsta pret darbgalda priekšpusi (-Y), izmantojiet `tormach-770mx-microarc4.mch`. Ja augšā nonāk aizmugure (+Y), izmantojiet labās puses failu. Pēc maiņas veiciet postprocesēšanu vēlreiz ar postprocesoru. Nepalaidiet programmu, pirms šī pārbaude nav izturēta.

**Ko dod postprocesors.** [Indeksētās pamācības](@/guide/getting-started/first-4axis-part.md) detaļai, kas ar galiem apgriezta otrādi un pārlikta uz labo pusi, ar labās puses failu postprocesors izveido kreisās puses programmu, kurā mainīta katra X, Y, I un J vārda zīme. Z vārdi nemainās. Kreisās puses A vārdi ir `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Labajā pusē tie ir tādi paši, izņemot to, ka skaldnei stieņa apakšpusē tiek ierakstīts `G0 A-180`. Tā ir tā pati pozīcija kā A180, taču no A90 griešanās ass pagriežas par 270 grādiem pretējā virzienā, nevis par 90 grādiem. Pirms katras pagriešanas jaunā leņķī Z ass atrodas pozīcijā `G53 G0 Z0`. Tests `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) to fiksē.

Šajā lapā vēl nav simulatora rādījumu ne labās puses programmai, ne PathPilot iestatījumam, kas arī apvērš A ass virzienu. Ja vadības sistēmā iestatāt šādu iestatījumu, A tiek apvērsta divas reizes (vienreiz postprocesorā, vienreiz vadības sistēmā), tāpēc izmantojiet tikai vienu no abiem un pārbaudiet to ar iepriekš aprakstīto MDI pārbaudi un izmēģinājuma gājienu gaisā, bez griešanas.

## Recepte: vārpstas galapstrāde uz A ass galda

1. Uzstādiet Doosan DNM vai microARC 4 darbgaldu un tā postprocesoru.
2. Importējiet vārpstu ar tās asi gar X un novietojiet darba koordinātu sistēmas nulles punktu uz griešanās ass viduslīnijas.
3. Rupjapstrādei pievienojiet **Rotary Offset**: iestatiet radiālo **Stepdown** un augšējo un apakšējo staciju.
4. Pievienojiet **Rotary Parallel** ar lodveida instrumentu, Cusp height 0.05, lead un sānsveres leņķis ir nulle.
5. Palaidiet abas un izlasiet noraidījumus, ja tādi ir. Veiciet postprocesēšanu ar Doosan postprocesoru.

Lai veiktu rupjapstrādi ar tiem pašiem gājieniem, ar kuriem veic detaļas galapstrādi, Rotary Offset vietā Rotary Parallel operācijas cilnē Passes iestatiet **Stepdown (radial)** un norādiet **Stock to leave** galapstrādei. Tad tā griež savus gājienus līmeņos, no sagataves ārējā rādiusa lejup līdz galapstrādei atstātajam materiālam, un izlaiž kustības, kas grieztu tikai gaisu. Pēc tam veiciet galapstrādi ar otru Rotary Parallel bez pielikšanas dziļuma. Skatiet [Pielikšanas dziļums operācijā Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Darbvirsmas lietotnes grupā **Multi-axis** izvēlieties **Rotary Flow** vai izveidojiet `rotary_flow` operāciju, izmantojot MCP. Izmantojiet instrumentu ar lodveida galu un uz modeļa atlasiet vadošās ķēdes. Divas ķēdes ierobežo vienu joslu; ar trim vai vairāk ķēdēm apstrādā secīgas joslas. Viena spirālveida ķēde var noteikt pilnu apgriezienu. Operācija pārbauda lodes aprakstīto tilpumu attiecībā pret detaļu. Tās ass vadīklas, iestatījumi un noraidījumi ir aprakstīti [Rotary Flow uzziņā](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Lai no stieņa sagataves veiktu rupjapstrādi detaļai, kas nav apaļa (ovāls, detaļa ar izciļņiem, lāpstiņa), cilnē Passes iestatiet **Stepdown (radial)**. Tad operācija griež to pašu rakstu līmeņos, katru no tiem par vienu pielikšanas dziļumu uz iekšu no iepriekšējā līmeņa, no sagataves ārējā rādiusa lejup līdz galapstrādei atstātajam materiālam, un izlaiž kustības, kas grieztu tikai gaisu. Josla, kas nenosedz visu sagatavi, atstāj sev blakus sienu, pret kuru dziļākā līmenī var atsisties instrumenta kāts: tad apstrādes rezultāta pārbaude bloķē postprocesēšanu ar postprocesoru. Pēc tam veiciet galapstrādi ar otru Rotary Flow bez pielikšanas dziļuma. Skatiet [Pielikšanas dziļums operācijā Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Darbvirsmas lietotnes grupā **Multi-axis**, blakus Rotary Flow, izvēlieties **Rotary Guided** vai izveidojiet `rotary_guided` operāciju, izmantojot MCP. Izmantojiet instrumentu ar lodveida galu un uz modeļa atlasiet vienu vai vairākas vadošās ķēdes, piemēram, savīta stieņa rievas šķautni. Katrs gājiens iet visā detaļas garumā vienā virzienā, izliekts tāpat kā vadlīnijas: vadlīnijas vada gājienus, bet neierobežo apstrādājamo laukumu. Gājieni nosedz detaļu pa visu apkārtmēru; **Axial window** cilnē Passes ierobežo tos gar asi.

Izstrādāta recepte stienim, kura vērpumam mainās virziens:

1. Uzstādiet stieni uz A ass tāpat kā operācijai Rotary Parallel, ar apaļu sagatavi ap to.
2. Pievienojiet **Rotary Guided** ar lodveida instrumentu (piemēram, 6 mm lodi).
3. Cilnē Geometry atlasiet vienas rievas šķautņu ķēdes: šķautnes, kas iet gar stieni gājienu virzienā, nevis gala kontūras (tās izmanto Rotary Flow). Ctrl+klikšķis pievieno katru rievas šķautnes posmu, un uz atlases etiķetēm ir rakstīts **Guide 1**. Ja pirmā ķēde nesniedzas pietiekami tālu gar asi, atlasiet otru ķēdi vadlīnijai **Guide 2**; vadlīnijām, kas gar asi pārklājas, jābūt vienādi savītām, citādi operācija tās noraida, nosaucot tās vārdā.
4. Iestatiet **Cusp height** (vai norādītu **Stepover**) un, lai apstrādātu daļu no garuma, **Axial window**.
5. Ģenerējiet. Piezīmēs ir norādīts, kur mainās vērpuma virziens; tur A ass maina griešanās virzienu. Veiciet postprocesēšanu ar Tormach PathPilot postprocesoru: tieši šo postprocesoru fiksē šī operācijas veida etalonprogramma un kataloga testa gadījums.

Lai pirms galapstrādes veiktu stieņa rupjapstrādi ar tiem pašiem gājieniem, pirmās Rotary Guided operācijas cilnē Passes iestatiet **Stepdown (radial)** un **Stock to leave** galapstrādei. Tā veic gājienus pa līmeņiem, katru par vienu pielikšanas dziļumu dziļāk uz iekšu nekā iepriekšējo līmeni, sākot no sagataves ārējā rādiusa uz leju, un izlaiž kustības tukšā gaisā. Tai nepieciešama uzstādījuma sagatave un lodveida gala frēze, kas griež pa centru. Pēc tam veiciet galapstrādi ar otru Rotary Guided operāciju bez pielikšanas dziļuma. Skatiet [Pielikšanas dziļums operācijā Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Gala cilpa vai cita vadlīnija, kas pagriežas atpakaļ gar asi, divas vadlīnijas, kuras vienā un tajā pašā vietā gar asi nesakrīt, plakana gala instruments un norādīts priekšējais vai sānu sagāzums tiek noraidīti, ziņojumā tos nosaucot. Iestatījumi un pilns saraksts ir [Rotary Guided uzziņā](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Nav realizēts

- 2D rasējuma (gravējamā teksta vai raksta) aptīšana ap cilindru. Engrave un Trace griež plakanās plaknēs; neviena operācija neizklāj rasējumu uz rotācijas ass.
- Apgrieztā laika padeve patvaļīgām rotācijas asu konfigurācijām. Tormach un Haas nepārtrauktie režīmi aptver A galdu ap X asi.
- Iestatījums Rotary Parallel aksiālajai robežai. Tikai sagatave nosaka, kura gala virsma paliek.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
