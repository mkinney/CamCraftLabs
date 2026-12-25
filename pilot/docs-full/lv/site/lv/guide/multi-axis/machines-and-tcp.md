+++
title = "Darbgaldi, kinemātika un TCP"
description = "Galds-galds, galva-galva un sasveramas galvas darbgaldi, kuri asu ierobežojumi ir spēkā un ko katrs postprocesors dara ar sasvērtām kustībām."
weight = 1
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

## Ko darbgalda apraksta fails pasaka CamCraft

Darbgalda apraksta faila `parts` koks norāda visas asis tādā secībā, kādā tās pārvietojas. Rotācijas elementam ir `axis` virziens (līnija, ap kuru tas griežas), `travel` grādos un zem tā esošie elementi. No tā izriet trīs lietas:

- **Vai darbgalds sasver instrumentu?** CamCraft uz to atbild ģeometriski. Darbgalds var sasvērt, ja kāda rotācijas ass norāda virzienu, kas nav Z kolonna. C galds (ass gar Z) neko nesasver. Rotācijas ass bez norādīta virziena tiek uzskatīta par tādu, kas neko nesasver: spēja ir jādeklarē, tā nekad netiek pieņemta.
- **Vai rotācijas ass griež sagatavi vai instrumentu?** Rotācijas ass, zem kuras kokā atrodas galva, griež instrumentu; rotācijas ass bez tās griež sagatavi. [Indeksēšanas pagrieziena pārbaude](@/guide/multi-axis/checks.md) attiecas tikai uz rotācijas asīm, kas griež sagatavi.
- **Kuri ierobežojumi ir spēkā?** Katras rotācijas ass gājiens tiek vērtēts katrai kustībai, un lineārās asis tiek vērtētas pēc to pašu gājieniem.

## Darbgaldi ar galdu, galvu un sasveramu galvu

- **Galds-galds vai tikai galds (abās pusēs balstīts sasverams rotācijas galds vai 4. ass galds).** Rotācijas ass griež sagatavi. Komplektā iekļautajiem `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` un `haas-vf2-hrt210.mch` katram ir viens A galds ap X. Parauga abās pusēs balstītajam sasveramajam rotācijas galdam `ac-trunnion-mach4.mch` ir A ap X, kas nes C planšaibu; tā skaitļi ir izdomāti. Detaļa atrodas uz rotācijas ass, tāpēc darba koordinātu sistēmas nulles punktam jāatrodas uz rotācijas ass viduslīnijas (skatiet [Indeksētā apstrāde](@/guide/multi-axis/indexed.md)).
- **Galva-galva vai sasverama galva.** Rotācijas asis nes vārpstu, tāpēc detaļa paliek nekustīga. `tilthead.mch` ir šāds: A ap X, tad B ap Y, tad galva, katra ass ierobežota līdz -120..120 grādiem.
- **Virpošana-frēzēšana (piedziņas instrumenti).** `millturn.mch` ir C ass ap Z. Tā ir vārpstas rotācijas ass darbam ar piedziņas instrumentiem un rotācijas apstrādei, nevis sasvēršanai.

Kāpēc tas ir svarīgi:

- **Sasniedzamība.** Darbgalda pārbaude vērtē aprēķinātos rotācijas leņķus pēc to gājieniem un lineārās kustības pēc to gājieniem.
- **Kuri ierobežojumi ir spēkā.** Darbgalds, kura vienīgā rotācijas ass ir ap X, tiek vērtēts pēc instrumenta ass: norādīta poza, piemēram, A0 B180, tiek nolasīta kā tā A180. Atbalstītai ķēdei ar A ap X un B ap Y CamCraft aprēķina asu leņķus tādā secībā, kādu norāda darbgalda apraksta fails. Postprocesors, gājiena pārbaude un atskaņošana izmanto to pašu risinājumu.
- **Singularitātes un zaru maiņas.** Atbalstītais A/B risinātājs saglabā iepriekšējo asu stāvokli un noraida griešanas kustību, kurai nepieciešama pārlēkšana uz citu zaru. Tas nav katras vadības sistēmas rotācijas asu dinamikas modelis. Pārbaudiet programmu vadības sistēmas simulācijā un pārbaudiet darbgalda faktiskos ierobežojumus.

## TCP, RTCP un darbs bez TCP

TCP (saukts arī par RTCP vai TCPM) ir vadības sistēmas režīms, kurā programmētais punkts ir instrumenta gals un vadības sistēma pārvieto lineārās asis tā, lai gals paliktu uz trajektorijas, kamēr griežas rotācijas asis. Bez tā kompensējošajām lineārajām kustībām jābūt ietvertām programmā. `tormach.cps` un `haas.cps` tās aprēķina A galdam ap X. `mach4.cps` atbalsta indeksētu apstrādi uz abās pusēs balstīta sasverama AC rotācijas galda; tas noraida vienlaicīgu rotācijas asu kustību.

Postprocesors nolasa `machine.rtcp` no darbgalda apraksta faila (patiess, ja kāda rotācijas ass norāda virzienu, kas nav Z) un rīkojas šādi:

| Apstrāde ar postprocesoru | Sasvērtas kustības |
|---|---|
| `fanuc.cps` | Ja `machine.rtcp` ir patiess, aktivizē `G43.4 H<tool>` vienreiz katram instrumentam un modāli raksta rotācijas asu vārdus. Noraida (uzskaitīts brīdinājums, postprocesors bloķēts) sasvērumu darbgaldā bez sasveramas rotācijas ass, burtu, kuram darbgaldā nav norādīta rotācijas ass, sasvērumu standartcikla grupā un vienīgu rotācijas asi, kas norādīta gar -X. |
| `doosan-dnm.cps` | Tāds pats `G43.4` izvades režīms, ja `machine.rtcp` ir patiess. Ja tas ir aplams, režīms bez TCP indeksē tikai A galdu: tam nepieciešami darbgalda vai postprocesora opcijās deklarēti rotācijas ass nofiksēšanas un atbrīvošanas kodi, un tas noraida B vai C vārdus. |
| `tormach.cps` | Bez TCP. A galds ap X tiek indeksēts starp operācijām; A, kas griežas operācijas laikā, tiek pierakstīta ar `G93` kopā ar X Y Z kustībām, ko aprēķina postprocesors. Skatiet [Indeksētā apstrāde](@/guide/multi-axis/indexed.md) un [Nepārtraukta 4 asu apstrāde](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Bez TCP. A galds ap X tiek indeksēts starp operācijām; A, kas griežas operācijas laikā, tiek pierakstīta ar `G93` kopā ar X Y Z kustībām, ko aprēķina postprocesors; jebkurš cits sasvērums tiek noraidīts. Skatiet [Indeksētā apstrāde](@/guide/multi-axis/indexed.md) un [Nepārtraukta 4 asu apstrāde](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Bez TCP. Indeksē abās pusēs balstītu sasveramu AC galds-galds rotācijas galdu ar izmērītiem rotācijas centru datiem. Noraida vienlaicīgu rotācijas asu kustību. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Noraida jebkuru sasvērtu kustību: šiem postprocesoriem nav RTCP izvades. |
| `carvera.cps` | Noraida jebkuru sasvērtu kustību: postprocesors ir 3 asu. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Virpas postprocesori; `fanuc-lathe.cps` apstrādā C ass piedziņas instrumentu sadaļas un noraida A/B vārdus. |

Noraidīts sasvērums ir uzskaitīts brīdinājums, kas bloķē postprocesoru, tāpēc tas nevar nemanīti iekļūt failā.

### Ja jūsu vadības sistēmai nav TCP

Izmantojiet postprocesoru, kas atbalsta darbgalda faktisko konfigurāciju. Bez TCP `tormach.cps` un `haas.cps` atbalsta nepārtrauktu apstrādi ar A ap X, bet `mach4.cps` atbalsta tikai indeksētu AC apstrādi. Neattieciniet šos režīmus uz citu rotācijas asu izkārtojumu.

`doosan-dnm.cps` izvades režīmā bez TCP pirmā indeksēšana vienmēr tiek tieši ierakstīta programmā pat tad, ja tā ir A0, arī pēc instrumenta maiņas. Postprocesoram nepieciešami deklarēti rotācijas ass nofiksēšanas un atbrīvošanas kodi. Pirms izmantojat izvēlētā postprocesora izvadi, pārbaudiet tā prasības.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
