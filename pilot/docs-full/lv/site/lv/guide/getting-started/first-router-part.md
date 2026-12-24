+++
title = "Jūsu pirmā detaļa uz CNC frēzera"
description = "Izveidojiet programmu detaļai no loksnes materiāla uz Sienci AltMill 4x4 (grblHAL) un sagatavojiet izvadi RichAuto DSP A11 darbnīcas CNC frēzeriem."
weight = 5
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī pamācība izved cauri loksnes materiāla CNC frēzēšanas uzdevumam no sagataves iestatīšanas līdz pārbaudītam `.nc` failam, izmantojot CamCraft **Sienci AltMill 4x4** darbgalda profilu un iebūvēto **grblHAL** postprocesoru (`assets/posts/grblhal.cps`), kā arī sniedz piezīmes darbnīcai par CNC frēzeriem ar rokas pulti **RichAuto DSP A11**.

Pavadošais projekts repozitorijā: `examples/first-router-part.camproj` (`140 × 100 × 12 mm` kronšteina plāksne, centrēta uz `200 × 160 × 12 mm` loksnes sagataves). To var atvērt lietotnē ar **Open** vai palaist bez grafiskās saskarnes, kā aprakstīts [CLI pamācībā](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Soli pa solim: no 2D rasējuma līdz CNC frēzera programmai

Turpmākajās sadaļās pavadošā projekta detaļa ir aplūkota sīkāk. Tie paši soļi der jebkurai detaļai no loksnes, ko izgriež pēc 2D rasējuma:

1. **Iestatiet loksni un darbgaldu.** Ielādējiet savu CNC frēzeri (piemēram, **Tormach 24R** vai **Sienci AltMill 4x4**), lapā **Stock** iestatiet **Box** sagatavi, kas atbilst jūsu loksnes biezumam un izmēriem, un importējiet savu 2D DXF profilu uz sagataves augšas.
2. **Izgrieziet kontūru ar noturošajiem tiltiņiem.** Pievienojiet **2D Contour** kontūru frēzēšanas operāciju ārējā profila ķēdei, izvēlieties plakano gala frēzi (piemēram, `EM-0400-2FL`) un cilnē **Passes** iestatiet **Tab count**, **Tab width** un **Tab height**, lai apakšējā darba gājienā detaļa paliktu piestiprināta loksnei. Tiltiņi ir ieslēgti, ja `Tab count` ir lielāks par `0`; atsevišķa slēdža nav. Noklikšķiniet uz **Generate** un apskatiet instrumenta trajektoriju skata logā.
3. **Apstrādājiet ar postprocesoru un izmēģiniet gaisā.** Noklikšķiniet uz **Post**, lai ierakstītu G-koda failu savai CNC frēzera vadības sistēmai. Pirms materiāla griešanas vienmēr veiciet sausu izmēģinājumu gaisā virs aizsargplāksnes.

## Darbgalds, loksnes sagatave un stūra G54

1. **Izvēlieties CNC frēzera profilu un postprocesoru.** Atveriet darbgalda izvēlni un izvēlieties **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, vārpsta `1200–24000 RPM`). Iestatiet postprocesoru uz **grblHAL** (`grblhal.cps`). Par to, kā CamCraft modelē CNC frēzerus ar darbgalda veidu `mill`, skatiet [Darbgaldi](@/guide/check-and-post/machines.md).
2. **Definējiet loksnes sagatavi (`Setup > Stock`).** Ap `140 × 100 × 12 mm` modeli izmantojiet `Box` sagatavi ar izmēriem `200 × 160 × 12 mm`. Tā visās četrās pusēs paliek `30 mm` mala nostiprināšanai: perimetra spīlēm, misiņa skrūvēm vai abpusējai līmlentei virs jūsu MDF aizsargplāksnes.
3. **Modelējiet spīles, ja tās atrodas tuvu griezumam.** CamCraft CNC frēzeriem vēl nav atsevišķa aizsargplāksnes, vakuuma galda vai spīļu ģeneratora — modelējiet fiziskās spīles kā palīgierīces (skatiet [Sagataves nostiprināšana](@/guide/set-up/workholding.md)) vai turiet atvirzīšanas augstumu droši virs stiprinājumu galviņām.
4. **Iestatiet stūra darba koordinātu sistēmas nulles punktu (`G54`).** Sadaļā **Setup > Origin** novietojiet `G54` loksnes sagataves **priekšējā kreisajā augšējā stūrī** (`X = -100`, `Y = -80`, `Z = 12` dokumenta koordinātās). Izvadītajā G-kodā (`G54`) katra X/Y koordināta paliek pozitīva robežās `0..200 mm × 0..160 mm`. Griešanas dziļumi attiecībā pret loksnes augšu ir negatīvi: kontūru frēzēšana sasniedz `-12 mm`, un urbis sasniedz `-14.803 mm`, lai izurbtu cauri (`1 mm` aiz pilnā diametra plus `1.803 mm` `118°` urbja smailei zem `12 mm` sagataves). Tas atbilst stūra Z pieskāriena plāksnei vai nullpunkta iestatīšanas ripai, kas novietota uz loksnes. Vairāk par WCS orientāciju skatiet [Mērvienības un koordinātas](@/guide/reference/units-and-coordinates.md).

## Instrumentu izvēle (plakanā gala frēze un urbis)

Atveriet **Setup > Tools** un pievienojiet divus griezējinstrumentus no kataloga:

- **Plakanā gala frēze (`EM-0600-4FL`):** diametrs `6 mm`, stūra rādiuss `0 mm`, darba daļas garums `15 mm`, kāta diametrs `8 mm`, `9500 RPM`, padeve `1800 mm/min`. Ar vienu un to pašu instrumentu plakanais gals apstrādā kabatas dibenu un ārējo profilu. Pirms profila griešanas vienmēr salīdziniet izmantojamo darba daļas garumu ar loksnes biezumu: šeit `15 mm` darba daļa ar rezervi pārsniedz `12 mm` loksni, turpretī `18 mm` loksnē resnākais `8 mm` kāts atdurtos pret nenogrieztās sagataves sienu un izraisītu atteikumu sasniedzamības dēļ.
- **Urbis (`DR-0600`):** `6 mm` spirālurbis (darba daļas garums `18 mm`, `7500 RPM`, padeve `620 mm/min`) četriem `Ø6.2 mm` stūra montāžas urbumiem. Spirālurbis izurbj caurejošos urbumus, pirms frēzēšanas griezieni atbrīvo detaļu.

Sausai koksnei, MDF vai saplāksnim katrā operācijā iestatiet **Coolant = Off**, lai postprocesors neieslēgtu dzesēšanas šķidruma padevi (`M8`). Skatiet [Instrumenti](@/guide/set-up/tools.md) un [Uzstādījumi](@/guide/set-up/setups.md).

## Griešanas secība un operācijas

Sakārtojiet operācijas no iekšpuses uz āru, lai apkārtējā loksne turētu detaļu stingri līdz pašam pēdējam griezienam (skatiet [Operāciju secība](@/guide/check-and-post/order-of-operations.md) un [2D operācijas](@/guide/operations/operations-2d.md)):

1. **`Drill1` (cilne Drill > Drill).** Noklikšķiniet uz **Detect holes** detaļai `router-part`, lai pievienotu četrus caurejošos urbumus, kamēr loksne vēl ir pilnīgi vesela. Atstājiet **Cycle** vērtībā `Auto` (`grblhal.cps` izvada `G73` pakāpenisko urbšanu ar skaidas laušanu, ja iestatīts `4 mm` urbšanas solis), **Clearance** — `Top of stock + 15 mm`, **Retract** — `Top of stock + 5 mm` un **Coolant = Off**. Atrastajos caurejošajos urbumos ir iekļauta `1 mm` izeja cauri aiz pilnā diametra (plus `1.803 mm` `118°` urbja smailei) zem `12 mm` sagataves: izvadītais urbuma apakšējais punkts ir `-14.803 mm` sistēmā `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` pirmajam urbumam). Pirms urbšanas palaišanas pārbaudiet šo dziļumu.
2. **`2D Pocket1` (cilne 2D > Pocket).** Izvēlieties `50 × 30 × 4 mm` centrālā padziļinājuma dibena skaldni, izmantojot `EM-0600-4FL`. Izmantojiet stratēģiju `Waterline`, **Entry = Helix** (spirāles rādiuss `1.2 mm`), sānu pielikšanu `3 mm`, pielikšanas dziļumu `2 mm`, iegremdēšanas padevi `400 mm/min` un **Coolant = Off**.
3. **`2D Contour1` (cilne 2D > Contour, kontūru frēzēšana — pēdējā, ar noturošajiem tiltiņiem).** Izvēlieties detaļas `router-part` ārējās apakšējās šķautņu ķēdes, izmantojot to pašu plakano gala frēzi `EM-0600-4FL`, lai secībā `Drill` -> `Pocket` -> `Contour` būtu tikai viena manuāla instrumenta maiņa (`T1 M6` -> `T2 M6`):
   - Atstājiet **Side = Outside** un frēzes kompensāciju **In computer** (`G40`).
   - Iestatiet **Top** uz `Top of stock (0 mm)`, **Bottom** uz `Bottom of stock (0 mm)` un **Stepdown** uz `4 mm` (trīs gājieni dziļumā: `-4`, `-8`, `-12 mm`).
   - Cilnē **Passes** iestatiet noturošos tiltiņus: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Pēdējā pilna dziļuma gājienā frēze perimetrā atstāj četrus `8 mm` tiltiņus, lai gatavais kronšteins paliktu piestiprināts loksnei, nevis atrautos un nonāktu instrumentā.

## Simulējiet, pārbaudiet drošos attālumus un ar postprocesoru izvadiet `.nc`

Noklikšķiniet uz **Simulate**, pārtiniet `Drill1` -> `2D Pocket1` -> `2D Contour1` un pārbaudiet **Deviate**:

- Pārliecinieties, ka nevēlamu iegriešanos detaļā ir `0`, un apstipriniet, ka četri perimetra noturošie tiltiņi joprojām ir savienoti ar ārējo loksnes atgriezumu.
- Mazi `3 mm` iekšējo stūru noapaļojumi paliek neizgriezti asos `90°` kabatas stūros (liekais materiāls, ko atstāj `6 mm` gala frēze ar apaļu šķērsgriezumu, nevis nevēlama iegriešanās detaļā).
- Pārbaudiet drošo attālumu gan kontūru frēzēšanai (`-12 mm` Z sistēmā `G54`), gan urbja izejai cauri (`-14.803 mm` Z: `1 mm` aiz pilnā diametra plus `1.803 mm` urbja smailei zem `12 mm` sagataves). Pārliecinieties, ka aizsargplāksne pieļauj šādu iegriešanos un ka visas skrūves un citi stiprinājumi visā griešanas dziļumā neatrodas urbšanas un kontūru frēzēšanas trajektorijās.

Noklikšķiniet uz **Post** (ar izvēlētu **grblHAL**), lai ierakstītu `first-router-part.nc`. Derīga programma sākas ar `grblhal.cps` metrisko galveni, pirms katra `T<n> M6` paceļ instrumentu ar `G53 G0 Z0`, izpilda `G54`, `G73` pakāpenisko urbšanu operācijai `Drill1`, spirālveida ieiešanu operācijai `2D Pocket1`, perimetra gājienus ar tiltiņiem operācijai `2D Contour1` un korekti beidzas ar `G53 G0 Z0` / `M30` (un neizvada `G43`, `G49` vai `%` rindas):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Biežākie CNC frēzera atteikumi

Vairākas drošības pārbaudes aizsargā CNC frēzera uzdevumus, pirms tiek ierakstīts `.nc` fails (skatiet [Izvade un pārbaude](@/guide/check-and-post/posting.md) un [Atteikumu uzziņa](@/guide/reference/refusals.md)):

- **`G41` / `G42` frēzes kompensācija:** `grblhal.cps` noraida kompensāciju vadības sistēmā (Control) vai nodiluma kompensāciju (Wear), ziņojumā to nosaucot vārdā (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Atstājiet izvēlētu **In computer**.
- **Stingrā vītņošana (`G84`):** `grblhal.cps` noraida `G84` vītņošanas ciklus (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Trūkstošs drošais vai atvirzīšanas augstums / `AfterOperation::Home`:** `grblhal.cps` noraida operāciju, kurai nav norādīta drošā plakne vai atvirzīšanas plakne, un noraida `Home` darbību pēc operācijas.
- **Vārpstas ātruma ierobežojumi:** RPM vērtības virs `24000` (kā arī negatīvas vai nenoteiktas/bezgalīgas vērtības) tiek noraidītas, salīdzinot ar `Sienci AltMill 4x4` vārpstas diapazonu.
- **Mērīšana ar zondi grblHAL:** `grblhal.cps` noraida zondēšanas operācijas.
- **Kāta aizsniedzamība un sadursmes ar galdu / palīgierīcēm:** dziļi izgriezumi, kas pārsniedz izmantojamo `flute_len` instrumentam ar lielāku kātu, vai instrumenta trajektorijas, kas saduras ar palīgierīcēm vai pārsniedz Z ierobežojumus, neiztur pārbaudi un bloķē postprocesēšanu.

## Darbnīcu CNC frēzeri ar RichAuto DSP A11

CamCraft komplektā ir īpašs `richauto.cps` postprocesors vadības sistēmai **RichAuto DSP A11**. Tas raksta metriskus `.mmg` failus. Laguna un Grizzly darbgaldu profili vēl netiek piegādāti; konfigurējiet un pārbaudiet sava frēzera darbgalda apraksta failu. Iepriekš parādītā grblHAL programma nav RichAuto programma.

RichAuto postprocesors pēc noklusējuma paredz vienu griezējinstrumentu katrā programmā. Manuālai instrumenta maiņai programmas laikā ir nepieciešama postprocesora opcija `ReadT`, rokas pults, kurā iestatīts Read T, un darbgalda apraksta fails, kurā norādīta manuāla instrumentu maiņa. Ievērojiet šos vadības sistēmas sagatavošanas paņēmienus no publiski pieejamajām RichAuto DSP A11 OEM operatora rokasgrāmatām:

- **USB zibatmiņas formatēšana (`FAT16` / `FAT32`) un `8.3` failu nosaukumi:** formatējiet USB zibatmiņu kā **`FAT32`** (vai `FAT16`; `2–8 GB` zibatmiņas parasti ir visuzticamākās — neizmantojiet exFAT vai NTFS) un katram failam dodiet nosaukumu stingri **`8.3`** formātā ar lielajiem ASCII burtiem un bez atstarpēm (piemēram, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Programmas, kas lielākas par dažiem simtiem kilobaitu, pirms palaišanas pogas nospiešanas nokopējiet no `U-Disk` uz DSP iekšējo atmiņu (`512 MB`), lai USB savienojuma pārtrūkšana nevarētu apturēt kustību griešanas vidū.
- **Pārbaudiet `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Iestatiet **`AbsCntr = Off`**, lai tiktu izmantoti inkrementāli loku centri (`I`/`J`, atbilstoši `G91.1`), nevis `I`/`J` tiktu interpretēti kā absolūtās centra koordinātas, kas mazus lokus izkropļo par plašiem apļiem.
  - Pirms sagataves griešanas pārbaudiet `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` un `Ign G40` atbilstību sava frēzera elektroinstalācijai.
- **Kalibrējiet savu Z pieskāriena sensora ripu (`C.A.D Thickness`):** ar bīdmēru izmēriet alumīnija vai misiņa pieskāriena sensora ripas augstumu milimetros un saglabājiet tieši šo vērtību laukā **`MENU -> Machine Setup -> C.A.D Thickness`**. Ar manuālo pārvietošanu aizvirziet X un Y uz loksnes priekšējo kreiso stūri (`G54` `(0, 0)`) un nospiediet **`XY→0`**, lai iestatītu X/Y sagataves sākumpunktu. **`ORIGIN/OK`** atgriežas esošajā sagataves sākumpunktā; tas neiestata sākumpunktu. Skatiet [RichAuto A11 OEM rokasgrāmatu, sadaļas 2.3 un 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Novietojiet ripu plakaniski uz loksnes virsmas zem instrumenta (ja nepieciešams, pievienojiet zemējuma spaili) un nospiediet **`ON/OFF + MENU`**, lai automātiski iestatītu Z nullpunktu (vai arī pieskarieties, izmantojot papīra sloksni kā taustu, un iestatiet Z nullpunktu manuāli).
- **Ar noklusējuma postprocesora iestatījumiem katram griezējinstrumentam izmantojiet atsevišķu `.mmg` failu.** Programmā CamCraft atslēdziet otra instrumenta operācijas, izvēlieties RichAuto DSP A11 postprocesoru un ar to izveidojiet vienu **viena instrumenta** failu katram griezējinstrumentam: `DRILL1.MMG` instrumentam `DR-0600`, pēc tam `MILL1.MMG` instrumentam `EM-0600-4FL`. Pirms **izmēģinājuma gājiena gaisā** virs sagataves pārbaudiet programmas un rokas pults iestatījumus, vai sākumpunkts un drošais attālums ir tāds, kā paredzēts. Nosacījumi manuālai instrumenta maiņai vienas programmas laikā ir norādīti iepriekš.

## Ekrānuzņēmumu kontrolsaraksts

Ir pieejama lietotāja saskarnes tveršana bez displeja (headless). Vēl jāuzņem un jāpārbauda šādi pamācības attēli:

- Sagataves bloks (`200 × 160 × 12 mm`), kronšteina modelis un priekšējais kreisais `G54` sākumpunkts
- `2D Pocket1` spirālveida slīpā ieiešana materiālā un koncentriski nemainīga Z augstuma gājieni centrālajā padziļinājumā
- `2D Contour1` perimetra trajektorija, kurā pēdējā gājienā redzami četri `8 mm` materiāla tiltiņi detaļas noturēšanai
- `Simulate` + `Deviate` materiāla noņemšanas skats ar pabeigto kronšteinu ar tiltiņiem

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=lv&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
