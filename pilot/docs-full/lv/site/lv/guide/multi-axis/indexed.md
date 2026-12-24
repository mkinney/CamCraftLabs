+++
title = "Indeksētā apstrāde: 3+1 un 3+2 apstrāde"
description = "Pagrieziet rotācijas asi fiksētā leņķī un pēc tam grieziet ar parastām 3 asu operācijām."
weight = 2
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Indeksētajā apstrādē rotācijas asis griešanas laikā nekustas. Instruments vai detaļa visu operāciju tiek turēta vienā orientācijā, tāpēc pati griešana ir parasta 3 asu apstrāde. Izmantojiet to vairāku vienas detaļas skaldņu apstrādei vienā uzstādījumā, lai piekļūtu slīpai skaldnei un lai dziļiem elementiem varētu lietot īsākus instrumentus.

CamCraft abiem veidiem ir viena vadīkla: plakanās operācijas grupa **Tilted plane (3+2)**. Tas nav atsevišķs darbgalda režīms.

## Iestatīšana

1. Pievienojiet darbgalda apraksta failu ar nepieciešamo rotācijas asi (skatiet [komplektā iekļauto failu sarakstu](@/guide/multi-axis/_index.md)).
2. Pievienojiet plakanu operāciju. Sagāzumu pieņem šādas operācijas: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer un Circular. Urbšanai, 3D un daudzasu operācijām, virpošanai, Trochoidal Slot, Probe un Plasma sagāzuma nav.
3. Operācijas rekvizītos atzīmējiet **Tilted plane (3+2)**. Iestatiet **Tool axis A** un **Tool axis B** (grādos), kā arī **Plane origin** X, Y un Z (punktu, kurā piesaistīta griešanas plakne, pasaules koordinātās, mm). Veidojot komandu, A ir ierobežots diapazonā -90..90, bet B diapazonā -180..180; viss pārējais tiek noraidīts. C tiek atstāts darbgalda ziņā.
4. Visas operācijas kustības saglabā šo vienu pozu. Operācijā izvēlētie elementi, nobīdes un robežas tiek nolasītas sagāztajā plaknē, izmantojot pašas plaknes X un Y.

Katrai operācijai ir savs sagāzums, tāpēc vienā uzstādījumā var būt vairākas indeksēšanas pozīcijas: iestatiet katrai operācijai citu sagāzumu. Sagāzuma maiņa ir parasta parametra rediģēšana, ko var atsaukt.

**3+1** ir sagāzums ar iestatītu A un B vienādu ar nulli darbgaldā ar vienu A galdu (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** apstrādē darbgaldā ar divām rotācijas asīm iestata gan A, gan B (`tilthead.mch`).

## Darba koordinātu sistēmas nulles punkts katrā indeksēšanas pozīcijā

Darbgaldā ar rotācijas galdu darba koordinātu sistēmas nulles punkts ir novietots uzstādījuma koordinātu sistēmā, un indeksēšanas postprocesors pagriež galdu ap rotācijas ass viduslīniju. `tormach.cps` un `haas.cps` raksta sagāzto trajektoriju indeksētajā koordinātu sistēmā, tāpēc darba koordinātu sistēmas nulles punkta Y0 un Z0 jāatrodas uz A ass viduslīnijas; katrs no tiem par to informē piezīmē pie pirmās indeksēšanas pozīcijas. Pagrieziena vēziena pārbaude pieņem to pašu: WCS sākumpunkts atrodas uz rotācijas ass līnijas. Uzstādījumā, kura WCS sākumpunkts ir citur (pirmā puse ar nulles punktu sagataves augšpusē), ir norādīts, cik tālu sākumpunkts ir no pagrieziena centra, un pārbaude mēra no turienes ([Pagrieziena vēziens](@/guide/multi-axis/checks.md#index-swing)).

Kā indeksēšanas pozīcija tiek izvadīta, ir atkarīgs no postprocesora:

- `tormach.cps` sadaļas sākumā raksta tikai A, kā `G0 A..` pēc atvirzīšanas uz darbgalda drošo Z. Indeksētā skaldnē tas griešanas kustībā neraksta A vārdu. Tas noraida B vai C sagāzumu, A ārpus norādītā ass gājiena, loku sagāzumā (sagāzta trajektorija sastāv no hordām), kustību, kas nav taisna `G0` / `G1` un griež A, kā arī sagāzumu darbgaldā, kuram nav A ass ap X. A, kas griežas operācijas iekšienē, tiek rakstīts režīmā `G93` (skatiet [Nepārtraukta 4 asu apstrāde](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` raksta A tāpat: sadaļas sākumā kā `G53 G0 Z` uz darbgalda drošo Z un pēc tam atsevišķi `G0 A..`, ar `M11` pirms tā un `M10` pēc tā, ja ir ieslēgta opcija **Use rotary brake codes**. Programmas beigās tas pagriež A atpakaļ uz 0. Tas noraida B vai C sagāzumu, A ārpus norādītā ass gājiena, loku, fiksēto ciklu vai zondēšanas kustību indeksētā A asī vai tādu, kas griež A, A, kas griežas operācijas iekšienē darbgaldā, kuram nav norādīts A ass ātrums, kā arī sagāzumu darbgaldā, kuram nav A ass ap X. A, kas griežas operācijas iekšienē, tiek rakstīts režīmā `G93` (skatiet [Nepārtraukta 4 asu apstrāde](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` un `doosan-dnm.cps`, ja `machine.rtcp` ir true, aktivizē `G43.4` un raksta leņķus (skatiet [Darbgaldi, kinemātika un TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` atbalsta indeksētu AC galds-galds apstrādi ar izmērītiem pagrieziena centra datiem. Tas noraida vienlaicīgu rotācijas asu kustību. Abās pusēs balstītā sasveramā rotācijas galda piemēru izmantojiet tikai pēc tam, kad tā izdomātos izmērus esat aizstājis ar izmērītām vērtībām.
- Citi postprocesori sagāzumu noraida.

## DXF 3+2 apstrādes uzstādījumā

Ja otrais uzstādījums pārņem sagatavi no modeļa un pagriež to ar detaļas izlīdzināšanu (piemēram, A -90), sagataves vecā augšējā skaldne atrodas sānos. `import_dxf` šajā uzstādījumā novieto profilu uz paša uzstādījuma augšējās plaknes: augstums ir pagrieztās sagataves lielākais Z uzstādījuma koordinātu sistēmā, un tā ir sagataves augšpuse, ko rāda `get_job`. Plaknei uzstādījuma koordinātu sistēmā jābūt horizontālai, tāpēc pagrieziens ir tikai ap Z. XY sākumpunkts un pagrieziens ap Z ir tādi, kādi sagatavei bija pirms izlīdzināšanas, tāpēc izlīdzināšana profilu nepārvieto. No modeļa pārņemta sagatave, kas ir sagāzta bez izlīdzināšanas, kura šo sagāzumu izskaidro, un sagatave bez galīgas augšpuses tiek noraidītas, ziņojumā tās nosaucot. `import_svg`, `insert_text` un `insert_outline_text` nosauc to pašu iemeslu, ja sagatavei nav plakanas augšpuses. Nesagāzta sagatave un katrs parasts 3 asu uzstādījums saglabā savu novietojumu.

## Kas tiek pārbaudīts

- Darbgalda pārbaude postprocesora darbības laikā: sagāzums darbgaldā, kuram nav norādīta sasverama rotācijas ass, leņķis ārpus rotācijas ass gājiena un poza, ko darbgalda vienīgā rotācijas ass nevar sasniegt, katrs tiek nosaukts un bloķē postprocesora izvadi.
- Vadības sistēmas puses frēzes kompensācija nedarbojas sagāztā 2D Contour (kontūru frēzēšanas) operācijā: izvēlieties **In computer**.
- Instrumenta kāts un turētājs attiecībā pret detaļu un palīgierīcēm sagāztu kustību laikā.
- Pagrieziena vēziens: skatiet [Pārbaudes](@/guide/multi-axis/checks.md).

![Nedrošs CamCraft indeksētas plakanfrēzēšanas piemērs ar brīdinājumiem par iegriešanos detaļā virs taisnstūra sagataves](../../../images/guide/op-indexed-3plus2.png)

**Nedrošs piemērs. Nelaidiet to caur postprocesoru un neapstrādājiet.** Ekrānuzņēmumā redzama agrāka trajektorija operācijai `Indexed Face1` failā `examples/guide-multiaxis.camproj`. Tajā redzami **30 brīdinājumi par iegriešanos detaļā**, kur frēze iegriežas aizsargātajā galapstrādes virsmā, un **1 brīdinājums par pārāk zemu pirmo pārvietojumu**. Pēc instrumenta maiņas pirmais pārvietojums var šķērsot jebkuru sagataves daļu. Ekrānuzņēmumā augstākais stūris atrodas 11.114 mm no plaknes sākumpunkta gar sagāzto instrumenta asi, bet drošais augstums gar šo asi ir tikai 10 mm.

Saglabātajā operācijā tagad drošais augstums ir 34 mm, Top Z ir 30 mm un pielikšanas dziļums ir 1.5 mm. Operācijas augstuma atskaites sistēmā sagataves augstākais stūris atrodas 31.114 mm augstumā. Pirmais griezums noņem ne vairāk kā 1.114 mm no sagataves, un drošais augstums ir virs šī stūra. Pārģenerētajā trajektorijā joprojām ir **51 brīdinājums par iegriešanos detaļā** vietās, kur tā šķērso aizsargāto galapstrādes virsmu. Kamēr šie brīdinājumi pastāv, postprocesors projektu noraida.

Apstrādes uzstādījumā iestatiet drošo augstumu virs sagataves un visām palīgierīcēm. Saskaņojiet sagāzto plakni un tās sākumpunktu ar paredzēto skaldni, pēc tam izlabojiet griešanas dziļumu un griešanas robežu, lai frēze neskartu aizsargāto gatavo modeli. Pārģenerējiet instrumenta trajektoriju un pirms postprocesora palaišanas vai apstrādes pārliecinieties, ka nav brīdinājumu par iegriešanos detaļā vai sadursmi. Programma ar sagāztu pozu, par kuru sagataves simulācija ziņo "not judged" (nav novērtēta), nav izturējusi drošības pārbaudi. Skatiet [Pārbaudes](@/guide/multi-axis/checks.md).

## Recepte: trīspusējs bloks, 3+1

Darbgaldā ar A galdu (piemēram, Tormach microARC 4 fails).

1. Nostipriniet bloku uz rotācijas ass un novietojiet darba koordinātu sistēmas nulles punktu uz tās viduslīnijas.
2. Operācija 1: 2D Pocket vai Face augšējā skaldnē, bez sagāzuma (A0).
3. Operācija 2: nokopējiet to, atzīmējiet **Tilted plane (3+2)**, A = 90, B = 0 un iestatiet Plane origin uz punktu šajā skaldnē.
4. Operācija 3: tas pats ar A = -90.
5. Palaidiet katru operāciju un pēc tam palaidiet postprocesoru (Post).

Uz galda ar vienu A asi šis sasvērtās plaknes iestatījums sasniedz A leņķus no -90 līdz 90 grādiem. Lai piekļūtu pretējai skaldnei, izmantojiet otru uzstādījumu ar detaļas izlīdzināšanu **Flip over X**. Šajā izlīdzinātajā uzstādījumā izmantojiet plakanās operācijas bez sasvērtas plaknes; uzstādījuma izlīdzināšanas apvienošana ar sasvērtu plakni tiek noraidīta.

## Recepte: slīps urbums, 3+2 apstrāde

CamCraft urbšanas (Drill) operācijai nav sasvēruma, tāpēc urbumu, kas nav vertikāls, izgriež kā apli: uz darbgalda ar sasveramu galvu pievienojiet **Circular** operāciju (apļveida kabatu ap norādītu centru un ar norādītu rādiusu), atzīmējiet **Tilted plane (3+2)**, iestatiet A un B tā, lai instrumenta ass būtu vērsta gar urbumu, iestatiet plaknes sākumpunktu (Plane origin) urbuma ieejas punktā un iestatiet dziļumu. Urbšanas cikls leņķī nav realizēts.

## Nav realizēts

- Sasvērti urbšanas cikli.
- Sasvērtas programmas novērtēšana sagataves simulācijā: par programmu ar pozām tiek nosaukti ziņots "not judged" (nav novērtēta), nevis tā tiek novērtēta tā, it kā instruments stāvētu vertikāli. Iepriekš minētās sasniedzamības un kāta pārbaudes joprojām tiek veiktas.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
