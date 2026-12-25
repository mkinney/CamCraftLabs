+++
title = "No modeļa līdz darbgaldam"
description = "Kā detaļa nonāk no 3D modeļa līdz strādājošam darbgaldam: CAD, CAM, postprocesors, vadības sistēma un darbgalds, un kur iederas darbgalda apraksta fails (.mch) un postprocesora fails (.cps)."
weight = 0
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī lapa atbild uz jautājumiem, ko jauni lietotāji uzdod vispirms. Kas ir postprocesors? Ar ko tas atšķiras no darbgalda apraksta faila? Kurš postprocesors der manai vadības sistēmai? Kuru failu man ņemt no savas CAD programmas? Kur iederas 3D drukāšana? Katrā sadaļā ir saite uz lapu ar sīkāku informāciju.

<a id="the-five-steps"></a>

## Pieci soļi

Detaļa iziet piecus soļus. Katrs solis nodod vienu lietu nākamajam.

| Solis | Ko tā dara | Piemēri | Nodod tālāk |
|---|---|---|---|
| 1. **CAD** | Zīmē formu. Par instrumentiem un darbgaldiem tas neko nezina. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Iestata sagatavi, sagataves nostiprināšanu, instrumentus un operācijas. Ģenerē instrumenta trajektoriju, pēc tam pārbauda, vai tajā nav nevēlamu iegriezumu detaļā un sadursmju. | CamCraft | CL dati (projekta iekšienē), saglabāti kā `.cc` |
| 3. **Post** | Pārveido neitrālo instrumenta trajektoriju vienas vadības sistēmas G koda dialektā: vārdi, skaitļu formāts, galvene, instrumenta maiņa, dzesēšanas šķidrums. | `.cps` postprocesori, ko piegādā CamCraft | G kods (`.nc` un citi paplašinājumi) |
| 4. **Vadības sistēma** | Lasa G kodu rindu pa rindai un darbina motorus. Katrs zīmols runā savā dialektā un atsakās no tā, ko nepazīst. | PathPilot, Mach3 un Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | Izpildāmā programma ar operatora iestatītajām korekcijām |
| 5. **Machine** | Asis, vārpsta vai stieple, instrumentu mainītājs, apaļais galds. Darbgalda izmērs un robežas nosaka, kas ir iespējams. | Tormach, Sienci AltMill, Haas | Skaidas (vai dzirksteles) |

CamCraft aptver 2. un 3. soli. CAD programma aptver 1. soli. 4. un 5. solis ir darbnīcas ziņā: vadības sistēma tiek piegādāta kopā ar darbgaldu.

Postprocesors ir tulks un nekas vairāk. Ja instrumenta trajektorija ir nepareiza, postprocesors precīzi uzraksta nepareizu kodu. Tāpēc CamCraft pārbauda programmu pirms postprocesēšanas. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md) un [Postprocesora un darbgalda īpatnības](@/guide/fundamentals/post-and-machine.md).

## Dialoga programmēšana: īsākais ceļš pie darbgalda

**Dialoga programmēšana** izlaiž 1. līdz 3. soli. Vadības sistēmā operators aizpilda veidlapu vienkāršam darbam (nofrēzēt līdzenu bloka augšējo virsmu, izfrēzēt taisnstūra kabatu, veikt urbšanu pa skrūvju apli, iegriezt vītni), un vadības sistēma pati uzraksta G kodu. Nav ne CAD modeļa, ne CAM, ne postprocesora.

- **Labi noder:** ātriem vienreizējiem darbiem un vienkāršām formām. Pie darbgalda tas ir ātri, un dators nav vajadzīgs.
- **CAD un CAM tā vietā izmantojiet:** īstām 3D formām, daudzām operācijām, atkārtoti izgatavojamām detaļām un visam, ko pirms griešanas vēlaties simulēt un pārbaudīt, vai instruments neiegriežas detaļā, kur nevajag.

Dialoga vadības sistēmu piemēri ir PathPilot conversational (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS un Sodick stieples EDM vadības sistēmas dialoga daļa. Daudzas darbnīcas izmanto abus: dialoga programmēšanu ātriem darbiem, CAM pārējiem. CamCraft neaizstāj dialoga vadības sistēmu.

## CNC darbgaldu veidi

Pieci soļi ir vienādi visu veidu darbgaldiem. Atšķiras tas, kā darbgalds noņem materiālu, un tātad arī tas, kādas operācijas, kāds darbgalda fails un kāds postprocesors jums vajadzīgs. [Darbgaldu veidi](@/guide/check-and-post/machines.md) uzskaita, ko katrs veids atļauj.

| Veids | Materiālu noņem ar | Darbgaldu piemēri | Programmā CamCraft |
|---|---|---|---|
| Frēzmašīna (3 asu) | rotējošu frēzi, detaļa ir nekustīga | Tormach 770MX un 1100MX, Haas VF-2, Makera Carvera, LinuxCNC frēzmašīnas | Jā |
| Frēzmašīna ar 4. vai 5. asi | frēzi un rotācijas galdu vai sasveramu galvu | Tormach ar microARC 4 | Jā: 3+1, 4 asu un 5 asu apstrāde (skatiet [Daudzasu apstrāde](@/guide/multi-axis/_index.md)) |
| Rūteris | ātrgaitas vārpstu virs liela plakana galda | Sienci AltMill, Tormach 24R | Jā |
| Virpa | nekustīgu instrumentu, detaļai rotējot | Tormach 8L, 15L, 15LX | Jā: virpošana (skatiet [Virpošana](@/guide/operations/operations-turning.md)) |
| Plazma | elektrisko loku caur lokšņu metālu | Tormach 1300PL | Jā (skatiet [Plazma](@/guide/operations/operations-plasma.md)) |
| Ūdens strūkla | augstspiediena ūdens un abrazīva strūklu | Ūdens strūklas darbgaldu faili, ko uzrakstāt pats | Operācija Waterjet Profile un postprocesors `waterjet-iso.cps`. Neviens ūdens strūklas darbgalda fails komplektā nav iekļauts. Skatiet [Ūdens strūkla](@/guide/operations/operations-waterjet.md). |
| Stieples EDM | dzirkstelēm no tievas stieples, detaļai atrodoties ūdenī | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Jā: Wire Contour. Stieples postprocesori ir uzskaitīti sadaļā [Postprocesēšana](@/guide/check-and-post/posting.md#post-processors). Skatiet [EDM](@/guide/operations/operations-edm.md). |
| Iegremdēšanas EDM | dzirkstelēm no formēta elektroda | Jebkurš iegremdēšanas EDM darbgalds ar ISO stila vārdiem | Vispārīga veidne `sinker-edm.mch` un postprocesors `sinker-iso.cps`. Tā EDM kodus aizpildāt jūs. |

## 3D drukāšana ir cits ceļš

Lai detaļu **izdrukātu**, nevis izgrieztu, ķēde ir šāda: **CAD, tad STL (vai 3MF), tad sagriešanas programma (slicer), tad printeris**. Sagriešanas programma sadala modeli slāņos un uzraksta printera G kodu. Tas ir **ārpus CamCraft darbības jomas**. CamCraft veido instrumenta trajektorijas griešanai, nevis slāņus drukāšanai.

- **Atvērtā koda sagriešanas programmas:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Komerciālās sagriešanas programmas:** Simplify3D. Sveķu printeriem: Lychee Slicer un Chitubox.

Lielākā daļa printeru ražotāju iesaka kādu no šīm. Izmantojiet to, kurai ir jūsu printera profils.

<a id="design-files-native-and-neutral"></a>

## Konstrukcijas faili: natīvie un neitrālie

Katra CAD programma saglabā savu **natīvo** failu. Tajā ir pilna modelēšanas operāciju vēsture (skices, izspiešanas un noapaļojumi, ko joprojām var rediģēt). **Neitrālā** failā, piemēram, STEP, ir tikai galīgā forma, tāpēc to var nolasīt jebkura programma.

| Fails | No | Veids | Vai atveras programmā CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Natīvs | Jā, tieši |
| `.step`, `.stp` | Jebkura CAD programma (eksports) | Neitrāls, tikai forma | Jā, tieši |
| `.f3d` | Fusion | Natīvs | Nē. CamCraft to noraida un ziņojumā nosauc šo failu. Eksportējiet STEP vai konvertējiet to ar Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Natīvs | Nē. Eksportējiet STEP vai konvertējiet to ar Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Natīvs | Nē. Eksportējiet STEP vai konvertējiet to ar Dutchman. |
| `.stl`, `.obj` | 3D drukāšana, skenējumi | Tikai trīsstūri | Jā, bet tajā nav īstu līkņu un skaldņu. Skatiet [Pirmā palaišana](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D rasējumi | 2D profili | Jā, kā profils uz sagataves. Skatiet [DXF profila novietošana](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotipi, izkārtnes | 2D vektorgrafika | Jā, kā profils uz sagataves, izmantojot MCP un skripta komandas `import_svg`. Darbvirsmas logā vēl nav SVG izvēlnes vienuma. |

No kāda cita CAD programmas ir divi ceļi:

- **Eksportēt STEP.** Tas saglabā tikai formu un darbojas visur.
- **Konvertēt ar Dutchman.** Tas saglabā rediģējamu vēsturi programmā SolidCraft.

**Dutchman** ir atsevišķs konvertētājs no natīvajiem CAD failiem uz SolidCraft konstrukcijām. Tas nolasa vairāku CAD programmu natīvos failus un uzraksta SolidCraft konstrukciju (`.sc`). Tas saglabā rediģējamas modelēšanas operācijas, kur tās atbilst, un saglabā galīgo formu, kur neatbilst. Pēc tam SolidCraft rediģē konstrukciju, un CamCraft to apstrādā. Dutchman ir agrīnā izstrādes stadijā: pārbaudiet tā rezultātu, lai redzētu, kas ir pārnests. Tas nav CamCraft daļa.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Kurš aptver kurus soļus

| Komplekts | CAD | CAM | Apstrāde ar postprocesoru | Vadības sistēma | Darbgalds | Piezīme |
|---|---|---|---|---|---|---|
| SolidCraft un CamCraft | Jā | Jā | Jā | | | Divas lietotnes. CamCraft tieši atver `.sc` un STEP un tiek piegādāts ar saviem postprocesoriem. |
| Fusion | Jā | Jā | Jā | | | Viena lietotne konstruēšanai, CAM un postprocesoriem. |
| SolidWorks un CAM pievienojumprogramma | Jā | Jā | Jā | | | CAD no SolidWorks. CAM un postprocesori no pievienojumprogrammas. |
| Tormach un PathPilot | | | | Jā | Jā | Darbgalda ražotājs piegādā vadības sistēmu. PathPilot pamatā ir LinuxCNC. |
| Mach3 vai Mach4 | | | | Jā | | Datora vadības programma daudziem hobija un pārbūvētiem darbgaldiem. Tai vajadzīga kustības vadības plate. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Darbgalda fails un postprocesors: uz ko katrs atbild

Abi faili apraksta darbgalda pusi, bet dažādiem lasītājiem. **Darbgalda fails** ir domāts CamCraft. **Postprocesors** ir domāts vadības sistēmai.

**Darbgalda fails (`.mch`): "Ko šis darbgalds fiziski spēj?"**

- Asu gājieni un robežas (X, Y, Z, rotācijas asis A un B, stieples asis U un V).
- Kinemātika: kur atrodas rotācijas ass un kurā virzienā tā griežas.
- Vārpstas ātruma diapazons un jauda, kā arī padeves robežas.
- Instrumentu mainītāja ietilpība.
- Stieples EDM gadījumā: tā EDM kodi un stieples dati.
- Kuru postprocesoru CamCraft tam piedāvā, ja fails to norāda.

CamCraft to izmanto plānošanai un pārbaudei. Tas noraida trajektoriju, kuru darbgalds nevar sasniegt. **Show work envelope** skatā uzzīmē darbgalda asu gājienus kā kontūru. Piemērs ir `assets/machines/tormach-770mx-microarc4.mch`. Skatiet [Darbgaldu veidi](@/guide/check-and-post/machines.md).

**Postprocesors (`.cps`): "Kā šī vadības sistēma vēlas, lai to pieraksta?"**

- G, M un T vārdi un tas, kurus no tiem vadības sistēma pieņem.
- Skaitļu formāts (decimālpunkts, ciparu skaits, collas vai mm).
- Programmas galvene, instrumenta maiņa, dzesēšanas šķidrums un programmas beigas.
- Loki (I/J vai R), standartcikli un darba koordinātu sistēmas nulles punkti.
- Dialekta detaļas, piemēram, Heidenhain Klartext pretstatā DIN/ISO.

Piemērs ir `assets/posts/tormach.cps`. Skatiet [Postprocesēšana](@/guide/check-and-post/posting.md#post-processors).

Viens postprocesors var kalpot daudziem darbgaldiem. Piemēram, vairāki darbgaldu faili izmanto kopīgu Tormach PathPilot postprocesoru. Darbgaldam vajadzīgs tāds postprocesors, kas raksta tā vadības sistēmas valodā. Tas, ka ir darbgalda fails, vēl nenozīmē, ka pastāv atbilstošs postprocesors.

## Instrumenti: trešā lieta, kas vajadzīga postprocesoram

Papildus detaļai un darbgaldam CAM sistēmai vajadzīgi arī jūsu **griezējinstrumenti**: diametrs, zobu skaits, stūra rādiuss, garums un turētājs. Vadības sistēmai ir sava **instrumentu tabula**: ligzdu numuri, kā arī garumi un diametri, ko tā ir izmērījusi. Instrumenta **numurs** saista abus. Postprocesors uzraksta `T5 M6`, un vadības sistēma sameklē instrumentu 5.

| Programmā CamCraft | Imports un eksports |
|---|---|
| Iebūvēts izplatītāko instrumentu **katalogs**, no kura izvēlēties | `.camtools`: paša CamCraft bibliotēka ar turētājiem |
| Jūsu **bibliotēka**: saglabājiet instrumentus un izmantojiet tos atkārtoti dažādos projektos | `.csv`: Tormach PathPilot instrumentu tabula |
| **Turētāji**: izvēlieties no turētāju bibliotēkas vai uzzīmējiet turētāja profilu | `.TCM`: Hurco WinMax instrumentu bibliotēka |
| **Instrumentu numuri**, ko iestatāt atbilstoši sava darbgalda ligzdām | |

Importējot vadības sistēmas tabulu, tiek pārņemti arī tās instrumentu numuri, tāpēc postprocesētās programmas izsauc pareizos instrumentus. Soļus, importa režīmus un ierobežojumus skatiet sadaļā [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md).

## Kas nonāk CamCraft un kas iznāk no tā

| | Importē | Eksportē |
|---|---|---|
| **Detaļas modelis** | STEP, `.sc`, STL, OBJ | Paliek projektā |
| **Profili** | DXF, SVG | Paliek projektā |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, instrumentu ķermeņu modeļi | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch` darbgaldu faili | Tiek rediģēti un saglabāti projektā |
| **Fixtures** | Skrūvspīļu un palīgierīču modeļi. Skatiet [Sagataves nostiprināšana](@/guide/set-up/workholding.md). | |
| **Program** | | G kods caur izvēlēto postprocesoru un iestatīšanas kartes |
| **Projekts** | `.cc` (vecāki faili: `.camproj`) | `.cc` (viss iepriekš minētais vienā failā; `.camproj` failu joprojām var atvērt) |

## Darbgaldu un postprocesoru pāri

Šie darbgaldu faili un postprocesori tiek piegādāti kopā ar CamCraft. Darbgalda fails ir sākumpunkts: salīdziniet tā asu gājienus, instrumentus un drošo attālumu ar savu darbgaldu. Pilns saraksts ir sadaļā [Postprocesēšana](@/guide/check-and-post/posting.md#post-processors).

| Darbgalds | Vadības sistēma | Darbgalda fails | Apstrāde ar postprocesoru | Statuss |
|---|---|---|---|---|
| Tormach 770MX ar microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Iekļauts komplektā |
| Tormach 1300PL plazma | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Iekļauts komplektā |
| Sienci AltMill 2x4, 4x4 un 4x8 | grblHAL | `sienci-altmill-4x4.mch` un pārējie divi izmēri | `grblhal.cps` | Iekļauts komplektā |
| Haas frēzmašīnas | Haas | `haas-vf2.mch` un citi | `haas.cps` | Iekļauts komplektā |
| Frēzmašīna ar Heidenhain vadības sistēmu | Heidenhain TNC (DIN/ISO) | Īpaša faila nav | `heidenhain.cps` | Iekļauts komplektā |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Iekļauts komplektā |
| LinuxCNC frēzmašīna | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Iekļauts komplektā |
| Mach3 frēzmašīna | Mach3 | Mach3 laika veidnes: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Iekļauts komplektā. Izvēlieties postprocesoru manuāli un pārbaudiet uzstādīto vadības sistēmu. |
| Mach4 frēzmašīna | Mach4 | Īpaša faila nav | `mach4.cps` | Iekļauts komplektā |
| Sodick ALC400G stieples EDM | **Nav apstiprināts.** Postprocesors ir rakstīts Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Iekļauts komplektā. Izvēlieties postprocesoru manuāli. Nav apstiprināts, ka ALC400G vadības sistēma atbilst Mark 21 postprocesoram. |
| Sodick LN2W stieples EDM (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Iekļauts komplektā. Tikai milimetros. Pirms griešanas aizstājiet tehnoloģisko vērtību piemērus (elektroerozijas režīmus, vadotņu augstumus) ar savas vadības sistēmas vērtībām. |
| Brother HS-70A stieples EDM | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Uzmetums, nav pārbaudīts ar vadības sistēmu. Ievadiet asu gājienus un aizstājiet režīmu piemērus. Pirms pirmā griezuma izlasiet `docs/user-guide/brother-hs70a-first-test.md`. |

## Kuru postprocesoru izvēlēties?

1. **Atrodiet savu vadības sistēmu.** Vadības sistēmas sākuma ekrānā vai datu plāksnītē sameklējiet ražotāju un modeli: piemēram, Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL vai Sodick LN2W. Ar darbgalda zīmolu nepietiek: viena un tā paša modeļa frēzētāju (router) var piegādāt ar dažādām vadības sistēmām.
2. **Izmantojiet precīzu atbilstību.** Ja CamCraft ir postprocesors šai vadības sistēmai, izmantojiet to. Ja ir atbilstošs darbgalda fails, izmantojiet to.
3. **Citādi izvēlieties tuvāko dialektu.** Vairums Fanuc tipa frēzmašīnu lasa Fanuc postprocesora izvadi. LinuxCNC un PathPilot ir tuvi radinieki. Siemens un Heidenhain ir savi postprocesori.
4. **Vispirms izpilde gaisā.** Pirmo reizi izmēģinot postprocesoru, darbiniet programmu gaisā, negriežot (vārpsta izslēgta, Z pacelta). Pierakstiet katru rindu, kuru vadības sistēma noraida vai par kuru brīdina.
5. **Joprojām nekas neder?** Jautājiet [CamCraft Discord](https://discord.gg/bBWjkAgX5) vai izveidojiet problēmas pieteikumu (issue). Norādiet vadības sistēmas modeli un tās ziņojumus. Aprakstiet, ko vadības sistēma prasa. Nesūtiet programmas, kas izveidotas ar citu CAM programmatūru.

<a id="at-the-machine"></a>

## Pie darbgalda

Programma ir uzrakstīta. Pirms metāla griešanas pie vadības sistēmas jāpaveic trīs lietas.

1. **Ielādējiet programmu.** Izmantojiet USB zibatmiņu, tīkla koplietojuma mapi vai DNC. Dažiem darbgaldiem der SD karte. PathPilot, Mach4 un LinuxCNC atver failu tieši. Rūpnieciskajām vadības sistēmām var būt nepieciešams programmas numurs vai noteikts faila nosaukums.
2. **Iestatiet darba koordinātu sistēmas nulles punktu un instrumentu garumus.**
   - **Darba koordinātu sistēmas nulles punkts** (`G54` un citi) nosaka, kur atrodas detaļas nullpunkts. Atrodiet to ar malu meklētāju vai mērtaustu.
   - **Instrumentu garumus** nomēra ar pieskaršanos vai ar instrumentu mērīšanas ierīci un saglabā vadības sistēmas instrumentu tabulā pie katra instrumenta numura.
   - CamCraft iestatīšanas kartē norādīts, kādu nulles punktu un kādus instrumentus programma paredz. Skatiet [Iestatīšanas kartes](@/guide/set-up/setups.md#setup-sheets).
3. **Pārbaudiet programmu.** Veiciet **izpildi gaisā** virs detaļas (tukšgaitas pārbaudi). Pēc tam izpildiet programmu **pa vienam ierakstam**, pirmajām kustībām samazinot **padeves procentu (feed override)**, un turiet roku padeves apturēšanas pogas tuvumā. Pārbaudiet pirmo iegremdēšanu un katru instrumenta maiņu, pirms ļaujat programmai darboties. Skatiet [Programmas pārbaude](@/guide/fundamentals/proving-out.md).

## Kā jūs varat palīdzēt CamCraft atbalstīt jūsu darbgaldu

Vairums jaunu darbgaldu un postprocesoru rodas, pateicoties īpašniekiem, kuri mums pastāsta, ko dara viņu vadības sistēma. Pārbaudes uz īstiem darbgaldiem ir labākie pierādījumi, ko varam iegūt.

**Lūdzu, kopīgojiet:**

- **Jūsu darbgalds un vadības sistēma:** ražotājs, modelis, vadības sistēmas modelis un programmatūras versija no sākuma ekrāna vai datu plāksnītes.
- **Ražotāja rokasgrāmatas:** programmēšanas vai lietošanas rokasgrāmatas un G, M un T kodu saraksti no darbgalda vai vadības sistēmas ražotāja PDF formātā vai kā saite.
- **Ko pieņem jūsu vadības sistēma** – saviem vārdiem. Piemēram: „tā izdod trauksmi pie G21“, „pirms vītnes griešanas tai vajag Z0“, „lokiem vajag R, nevis I/J“.
- **Precīzi trauksmes ziņojumi** un rinda, kas izraisīja katru no tiem.
- **Izpildes gaisā un tukšgaitas pārbaudes rezultāti** CamCraft programmām, ko jums nosūtām.
- **Jūsu darbgalda skaitļi:** asu gājieni, vārpstas apgriezienu diapazons, instrumentu mainītāja ietilpība, rotācijas asu izkārtojums, stieples vadotņu augstumi.

**Lūdzu, nekopīgojiet:**

- Programmas, kas izveidotas ar citu CAM programmatūru.
- Postprocesoru faili no citiem CAM produktiem.
- Citas CAM programmatūras ekrānuzņēmumi vai dokumenti.
- Jebkas, uz ko attiecas NDA (konfidencialitātes līgums), vai faili, kurus nedrīkstat nodot tālāk.

CamCraft tiek veidots pēc „tīrās telpas“ (clean-room) principa. Tas var mācīties no darbgalda ražotāja dokumentiem un no tā, kā uzvedas jūsu darbgalds. Tas nekad nemācās no cita CAM produkta koda vai izvades.

Sūtiet to uz [CamCraft Discord](https://discord.gg/bBWjkAgX5) vai izveidojiet problēmas pieteikumu (issue) vietnē [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Vārdi, ko dzirdēsiet

Šie termini atrodami arī [vārdnīcā](@/guide/reference/glossary.md).

| Termins | Nozīme |
|---|---|
| **STEP** (`.step`, `.stp`) | Neitrāls 3D modeļu formāts, ko lasa vairums CAD un CAM programmu. |
| **Oriģinālais fails** (`.f3d`, `.sldprt`) | CAD programmas pašas fails ar rediģējamu modelēšanas operāciju vēsturi. |
| **Dutchman** | Pārveidotājs no oriģinālajiem CAD failiem uz SolidCraft konstrukcijām. |
| **`.sc`** | SolidCraft konstrukcijas fails. CamCraft to atver tieši. |
| **CL dati** | Griezēja atrašanās vieta (Cutter location): neitrāls instrumenta pozīciju saraksts, ko CAM izveido pirms jebkura postprocesora. |
| **G-kods** | Teksta programma, ko izpilda vadības sistēma, – viena kustība vai komanda katrā rindā. |
| **Dialekts** | Vienas vadības sistēmas G-koda paveids. Divas vadības sistēmas vienu un to pašu vārdu var saprast atšķirīgi. |
| **Work offset** (`G54` un citi) | Vieta uz galda, kur atrodas detaļas nullpunkts; to pie darbgalda iestata operators. |
| **Instrumenta korekcija** (`H`, `D`) | Instrumenta izmērītais garums un rādiuss, kas saglabāti vadības sistēmā pie tā instrumenta numura. |
| **Ligzdas vai instrumenta numurs** | `T` numurs, ko izsauc programma. Tam jāatbilst instrumentam, kas ielādēts attiecīgajā vietā darbgaldā. |
| **Izpilde pa vienam ierakstam** | Vadības sistēma izpilda vienu rindu un tad gaida. Tas ir drošs veids, kā soli pa solim iziet jaunu programmu. |
| **Tukšgaitas pārbaude jeb izpilde gaisā** | Programmas izpilde bez griešanas, lai droši atrastu trauksmes un nepareizas kustības. |

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
