+++
title = "Jūsu pirmā nepārtrauktā 4 asu programma"
description = "Iestatiet, izvadiet ar postprocesoru un izmēģiniet gaisā Rotary Parallel programmu darbgaldam Tormach 770MX un microARC 4, kurā A ass griežas padeves pārvietojumu laikā."
weight = 7
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šajā ceļvedī viens neliels apstrādes uzdevums ir izpildīts no sākuma līdz beigām uz **Tormach 770MX** ar **microARC 4** rotācijas galdu: Rotary Parallel darba gājiens gar apaļstieni. Tā ir *nepārtraukta* 4 asu apstrāde: A ass griežas operācijas laikā, un dažās padeves kustībās tā griežas vienlaikus ar X, Y un Z. Par *indeksētu* apstrādi, kurā A apstājas pirms katra griezuma, skatiet [Jūsu pirmā 4 asu detaļa](@/guide/getting-started/first-4axis-part.md).

**Pirms ar šo programmu griežat stieni, palaidiet to gaisā bez griešanas.** Ceļvedī vispirms ir palaišana PathPilot simulatorā un izmēģinājums gaisā bez stieņa patronā, un tikai pēc tam griešana. Šie divi izmēģinājumi pierāda to, kas nepārtrauktai programmai jāpierāda vispirms: ka vadības sistēma nolasa A vārdus, `G93` padeves un atgriešanos uz `G94` tā, kā tos ierakstījis postprocesors.

Stienis turpinās aiz modeļa patronas žokļos. Tāpēc Rotary Parallel atstāj neapstrādātu modeļa gala virsmu patronas pusē: darba gājiens lejup pa šo virsmu būtu griezums cauri stienim. Skatiet [Gala virsma patronas pusē](#the-chuck-side-end-face).

`tormach.cps` nepārtrauktās apstrādes izvade tika uzrakstīta, balstoties uz četrām testa kustībām PathPilot simulatorā. Neviena pilna programma vēl nav palaista ne simulatorā, ne uz darbgalda.

Jums vajag darbgalda failu `tormach-770mx-microarc4.mch` un postprocesoru `tormach.cps`. Abi ir iekļauti CamCraft komplektā kā darbgalds `Tormach 770MX + microARC 4` un postprocesors `Tormach PathPilot`.

Papildu faili repozitorijā:

- `examples/first-continuous-4axis-part.camproj`: gatavais projekts.
- `examples/models/first-continuous-4axis-part.obj`: modelis.
- `examples/first-continuous-4axis-part.nc`: programma, ko projekts izveido ar postprocesoru. Katrs G koda fragments šajā lapā ir kopēts no šī faila.

Atveriet projektu lietotnē ar **Open** vai apstrādājiet to ar postprocesoru no [komandrindas](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Šajā pamācībā patrona atrodas galda kreisajā pusē. Ja apaļais galds ir labajā pusē, skatiet [Apaļais galds darbgalda galda labajā pusē](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Uzdevums un stieņa iestiprināšana

Sagatave ir 3/4 in apaļstienis microARC 4 patronā, un 2 in no tā ir ārpus žokļiem. Modelis ir vienkāršs cilindrs ar diametru 0.680 in un garumu 1.25 in stieņa brīvajā galā. Viena operācija, Rotary Parallel darba gājiens ar 1/8 in lodveida gala frēzi, veic modeļa galapstrādi.

![Stieņa sānskats un gala skats patronā: G54 X0 uz brīvā gala virsmas, Y0 un Z0 uz A ass viduslīnijas, un modelis kā raustīta kontūra.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Stieņa ass ir X ass, jo microARC 4 griežas ap X. Darba koordinātu sistēmas nulles punkts G54 ir stieņa brīvajā galā, uz A ass viduslīnijas.

## Darbgalds, postprocesors un mērvienība

1. **Uzstādiet darbgaldu.** Pārlūka panelī noklikšķiniet uz rindas **Machine**. Sarakstā **Library** izvēlieties `Tormach 770MX + microARC 4`.
2. **Izvēlieties postprocesoru.** Pārlūkā noklikšķiniet uz rindas **Post** un sarakstā izvēlieties `Tormach PathPilot`.
3. **Iestatiet mērvienību.** Tajā pašā lapā rindā **Program units** izvēlieties **Inches**. Šī programma sākas ar `G20`.

Darbgalda failā par A asi ir norādītas četras lietas. Pirms uzticaties programmai, salīdziniet katru no tām ar savu darbgaldu:

| Darbgalda failā | Vērtība | Kas to izmanto |
|---|---|---|
| A rotācijas ass ap X | `axis` 1, 0, 0 | Operācijas noteiktajai asij jāatrodas uz šīs līnijas. Postprocesora izvadītais burts ir A. |
| A ass gājiens | Nav norādīts | Komplektā iekļautais fails atļauj nepārtrauktu A leņķa skaitīšanu. Tas nedod A pozīcijas ierobežojumu ne darbgalda pārbaudei, ne postprocesoram. |
| `nose_to_axis` | 10.6 (collas) | [Pagrieziena telpas pārbaude indeksējot](@/guide/multi-axis/checks.md). Tas ir kataloga attālums no vārpstas gala līdz A ass viduslīnijai Z augšējā stāvoklī. |
| A `max_normal_speed` | 360 (grādi minūtē) | Postprocesors neļauj nevienam A pagriezienam pārsniegt šo ātrumu. Darbgalda fails bez A ass ātruma tiek noraidīts. |

A ass ātrums 360 grādi minūtē ir ātrums, ar kādu PathPilot simulators izpildīja testa kustības. Tas nav Tormach sniegts skaitlis. A ass gājiens nav norādīts ne komplektā iekļautajā failā, ne šajā piemēra projektā. Tas nepārbauda PathPilot iestatījumus, darbgalda kabeļus un palīgierīces. Ja jūsu darbgaldam ir citas vērtības, rediģējiet darbgalda faila kopiju: skatiet [Darbgaldu tipi](@/guide/check-and-post/machines.md).

## Modelis, sagatave un darba koordinātu sistēmas nulles punkts

1. **Importējiet modeli.** Izvēlieties **File** > **Import model…** un atlasiet `examples/models/first-continuous-4axis-part.obj`. OBJ failam nav mērvienības, un CamCraft tā skaitļus nolasa kā milimetrus. Modeļa ass ir X ass. Tā brīvais gals ir pie X 0, un ass iet caur Y 0, Z 0.
2. **Iestatiet sagatavi.** Atveriet grupas **Setup** izvēlni (noklikšķiniet uz tās nosaukuma zem pogām) un izvēlieties {{ <icon name="tree-stock" /> }} **Stock**. Izvēlieties **Box** un **Fixed size**. Ievadiet **Length (X)** 2, **Width (Y)** 0.75 un **Height (Z)** 0.75, pēc tam sadaļā **Position and rotation** **X center** -1, **Y center** 0 un **Z bottom** -0.375. Katra vērtība tiek piemērota, kad izejat no tās lauka. Šis paralēlskaldnis ir tie 2 in stieņa, kas ir ārpus žokļiem. Cylinder tipa sagatave vienmēr stāv gar Z, tāpēc tā nevar būt stienis gar X.
3. **Pārbaudiet darba koordinātu sistēmas nulles punktu.** Noklikšķiniet uz {{ <icon name="tree-wcs" /> }} **Origin**. Atstājiet **X origin**, **Y origin** un **Z origin** vērtību 0.

Jūs nenorādāt CamCraft, kur atrodas rotācijas ass. Rotācijas operācija pēc modeļa nosaka rotācijas ķermeņa asi, un šai asij jāatrodas uz darbgalda A ass līnijas. Pēc tam postprocesors pagriež katru punktu ap darba koordinātu sistēmas nulles punktu. Tāpēc G54 Y0 un Z0 jāatrodas uz līnijas, ap kuru griežas galds. Uz darbgalda:

- Iestatiet G54 X0 uz stieņa brīvā gala virsmas.
- Atrodiet A ass viduslīniju Y virzienā: ar indikatoru izmēriet patronā iestiprināta apaļstieņa abas puses un ņemiet vidu. Tur iestatiet G54 Y0.
- Atrodiet A ass viduslīniju Z virzienā: pieskarieties stieņa augšai un atņemiet tā rādiusu, 0.375 in. Tur iestatiet G54 Z0. Z0 ir stieņa centrs, nevis tā augša.
- Pārbaudiet to: pagrieziet A par 180 grādiem un vēlreiz izmēriet stieni ar indikatoru. Ja abi rādījumi atšķiras, stienis patronā sit, un puse no starpības ir jūsu viduslīnijas kļūda.
- Iestatiet A uz 0 tur, kur vēlaties. Šajā uzdevumā nav neviena elementa, kam vajadzīgs noteikts leņķis, bet programmas pirmā A kustība ir absolūta.

## Instruments

Izmantojiet 1/8 in lodveida gala frēzi. Tās noapaļotais gals seko darba gājiena radiālajiem saskares punktiem. Rotary Parallel plāno arī ar plakanu gala frēzi vai instrumentu ar noapaļotiem stūriem, bet šādu programmu vēl nevar izvadīt ar postprocesoru: tās atstātais sagataves materiāls netiek mērīts. Detaļai, kuru vēlaties griezt, izmantojiet lodveida instrumentu.

Noklikšķiniet uz {{ <icon name="tools" /> }} **Tools**, pēc tam uz **New...** un **New tool…**. Iestatiet **Type** uz **Ball nose** un ievadiet šīs vērtības:

| Lauks | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Padeve (in/min) | 8 |

Izvēlieties **Add tool**. Apgriezieni un padeves šajā projektā ir piemēra skaitļi. Tie nav ieteikums jūsu darbgaldam, instrumentam vai materiālam.

Skaidrieva ir garāka par stieņa rādiusu, 0.375 in, jo instruments iet lejup gar brīvā gala virsmu līdz A ass viduslīnijai. Skatiet [Pārbaudiet to](#check-it).

## Operācija

Pievienojiet {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** no lentes grupas **Multi-axis**. Iestatiet tās **Tool** uz `BN 1/8`, lodveida gala frēzi, un tās **Source** uz modeli `first-continuous-4axis-part`. Noklikšķiniet uz **Rename**, ierakstiet `Journal` un izvēlieties **Apply name**. Pēc tam iestatiet šīs vērtības:

| Cilne | Iestatījums | Vērtība |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (izslēdziet **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | ieslēgts |

Noklikšķiniet uz {{ <icon name="act-generate" /> }} **Generate**.

Šie punkti izskaidro skaitļus:

- **Drošais attālums ir rādiuss.** Rotary Parallel nolasa **Clearance Z** kā attālumu no stieņa ass. 0.875 in ir 1/2 in ārpus stieņa virsmas. Instruments attālinās līdz šim rādiusam, pirms A pagriežas starp diviem darba gājieniem.
- **Augša un apakša aptver visu stieni.** **Bottom Z** ir zemākais punkts, kurā instruments pieskaras stienim tā pašreizējā stāvoklī. Pie -0.375 darba gājieni iet visapkārt stienim. Bottom Z virs ass ierobežo griešanu līdz stieņa augšējam lokam.
- **Pielaide un sānu pielikšana ir rupjas.** Ar tām programma pirmajai palaišanai ir īsa (2871 rindas). Tās nedod labu virsmu.

Šie punkti parāda, ar ko atšķiras pārējās nepārtrauktās operācijas:

- **Rotary Contour** griež gredzenus ap stieni, kas stāv uz savas ass. Tā noraida stieni, kas atrodas gar X, un norāda uz Rotary Parallel.
- **Rotary Offset** veic rupjapstrādi gredzenos ap stieni. Katrs līmenis, kurā notiek griešana, prasa divus A apgriezienus. Komplektā iekļautais darbgalda fails tagad atļauj nepārtrauktu A leņķa skaitīšanu, tāpēc agrākais atteikums -360..360 ass gājiena dēļ vairs nav spēkā. Šajā ceļvedī galapstrādes darba gājienam izmantota Rotary Parallel. Neviena Rotary Offset palaišana uz darbgalda šeit nav apstiprināta.
- Neviena operācija neaptin rasējumu (tekstu vai rievu rakstu) ap cilindru. Skatiet [Nepārtraukta 4 asu apstrāde](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Pārbaudiet to

Noklikšķiniet uz {{ <icon name="act-show-paths" /> }} **Paths** un apskatiet instrumenta trajektoriju. Attēlā zemāk parādīta katra ar postprocesoru izveidotās programmas kustība: X gar stieni un A leņķis lapā uz augšu.

![Katra programmas kustība izklājumā: padeves darba gājieni, kas iet gar stieni vienā A leņķī, pagriež A pāri brīvā gala virsmai un iet atpakaļ citā leņķī, ar ātrgaitas kustībām patronas puses galā.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Padeves kustības veido darba gājienus gar stieni. Darba gājiens iet gar stieni vienā A leņķī. Brīvajā galā tas paiet garām modeļa galam, pagriež A pāri gala virsmai un iet atpakaļ citā leņķī. Galā patronas pusē instruments apstājas pie X-1.25, attālinās līdz drošā attāluma rādiusam, tur ar ātrgaitu nelielos soļos pagriež A un atgriežas.

**Brīvā gala virsma.** Brīvajā galā darba gājieni iet 1/16 in (instrumenta rādiusu) aiz modeļa, un tur instruments iet lejup gar gala virsmu līdz A ass viduslīnijai: programmā ir padeves kustības pie X0.0625 ar Z zem 0. Tur ir tikai gaiss, jo sagatave beidzas pie X0.

<a id="the-chuck-side-end-face"></a>

### Gala virsma patronas pusē

Patronas galā sagatave turpinās 3/4 in aiz modeļa, iekšā žokļos. Darba gājiens lejup pa šo gala virsmu izveidotu 1/8 in platu rievu no stieņa ārējās virsmas līdz tā centram, un detaļa atdalītos no stieņa. Rotary Parallel nolasa sagatavi un atstāj šo gala virsmu neapstrādātu. Programmā nav nevienas padeves kustības tālāk par X-1.25, un pie X-1.25 instruments paliek modeļa rādiusā. Operācija to paziņo piezīmē, milimetros:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Noteikums ir šāds. Ja sagatave turpinās aiz modeļa gala vairāk nekā par vienu instrumenta diametru, lodes centrs neiet tālāk par šo modeļa galu. Puse lodes iet tam garām, un tur tā negriež dziļāk par modeļa virsmu. Ja sagatave beidzas kopā ar modeli vai turpinās par vienu instrumenta diametru vai mazāk, gala virsma tiek nogriezta līdz viduslīnijai tāpat kā brīvajā galā.

Operācijai ir otra piezīme. Tajā teikts, ka darba gājieni iet pilnībā apkārt stienim, tāpēc darbgaldam detaļa jāpagriež par pilnu A apgriezienu:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft zina tikai to sagatavi, ko iestatāt jūs. Iestatiet sagatavi tikpat garu kā stieņa daļu, kas ir ārpus žokļiem. Ja sagatave beidzas tur, kur beidzas modelis, CamCraft uzskata, ka tur ir gaiss, un programma pārgriež stieni.

Kad izvadāt programmu ar postprocesoru, CamCraft veic arī šīs pārbaudes:

- **Darbgalda pārbaude.** Ja darbgalda apraksta failā ir norādīts A ass gājiens, katram A leņķim jābūt šī gājiena robežās. Komplektā iekļautajā failā un šajā piemērā A ass gājiens nav norādīts, tāpēc šī pārbaude nedod nekādu A pozīcijas robežu.
- **Radiālā pārbaude.** Kad operācija tiek ģenerēta, frēze tiek pārbaudīta pret modeli, vai nav nevēlamas iegriešanās detaļā.

Sagataves attēlojums var parādīt materiāla noņemšanu, kamēr detaļa griežas. Sagataves pārbaudes slēdziens nevērtē programmu ar griešanās asi. Attēls no {{ <icon name="act-simulate" /> }} **Simulate** nav nevēlamas iegriešanās pārbaude. **Deviate** un postprocesora rezultāts ziņo, ka sagatave netika novērtēta. Postprocesora rezultāts sākas šādi:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Tas ir paziņojums, ka sagatave netika novērtēta. Tas nenozīmē, ka pārbaude ir izieta. Programma joprojām tiek izvadīta ar postprocesoru. Skatiet [Pārbaudes](@/guide/multi-axis/checks.md).

## Programmas izvade ar postprocesoru

Noklikšķiniet uz {{ <icon name="act-post" /> }} **Post** un saglabājiet `first-continuous-4axis-part.nc`. Programma sākas tāpat kā indeksētā programma: Z aiziet uz ass gājiena augšējo galu, un A pagriežas uz savu pirmo leņķi atsevišķā rindā.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Pēc pirmās A kustības Z ir attālums no A viduslīnijas. Pirmais darba gājiens ir pie Z0.3399, kas ir modeļa rādiuss. Kustība, kas nepagriež A, ir parasta `G94` kustība: tās F vārds ir collas minūtē.

### Kustība, kas pagriež A kopā ar X, Y un Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprocesors ieraksta `G93` pie pirmās padeves kustības, kas pagriež A kopā ar X, Y vai Z. `G93` ir apgrieztā laika padeve: F vārds nav ātrums. Tas ir 1, dalīts ar kustības laiku minūtēs, un katrai `G93` rindai ir savs F vārds.

- `F7.347` ir 1/7.347 daļa no minūtes, apmēram 8.2 sekundes, kustībai, kuras garums ir 1.089 in. Tā ir operācijas padeve 8 in/min.
- Īsai kustībai ir liels F vārds. `F812.641` ir kustība, kas ilgst 0.07 sekundes. Liels F vārds režīmā `G93` nenozīmē lielu ātrumu.

Postprocesors izmanto `G93` tā dēļ, ko PathPilot simulators darīja otrā režīmā. Režīmā `G94` komanda `G1 X4 A180 F20` aizņēma 12 sekundes: vadības sistēma piemēroja F tikai X, Y, Z attālumam, un A kustējās līdzi tajā pašā laikā (Hub nolasījums 2). Tad kustība ar mazu X, Y, Z attālumu un lielu A pagriezienu grieztu A tik ātri, cik to ļauj īsais attālums. Ar `G93` postprocesors norāda katras kustības laiku. Simulators pieņēma `G93` un izpildīja `G93 G1 X4 A180 F5` 12 sekundēs, kas ir 1/5 daļa no minūtes (Hub nolasījums 3).

### A ātruma ierobežojums un kustība, kas pagriež tikai A

Postprocesors katrai kustībai piešķir garāko no diviem laikiem: laiku, kurā instruments veic savu trajektoriju ar operācijas padevi, un laiku, kurā A pagriežas ar darbgalda apraksta failā norādīto A ātrumu. Trajektorijas garuma augšējā robeža ietver līkni, ko instruments apraksta attiecībā pret detaļu starp noapaļotajiem XYZ un A vārdiem. Noapaļošana padara kustību lēnāku, nevis ātrāku.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Šīs kustības ir uz brīvā gala virsmas, kur trajektorija ir īsa un A pagrieziens ir liels. Laiku nosaka A ātrums: no A186.086 līdz A183.75 ir 2.336 grādi, un 2.336 x 154.109 ir 360 grādi minūtē.
- `G94` ir atsevišķā rindā pirms kustības, kas nav `G93` padeves kustība.
- `G1 A182.334 F360` pagriež tikai A. Tā paliek režīmā `G94`, un tās F vārds ir grādi minūtē: simulatorā `G1 A180 F360` aizņēma 30 sekundes (HUB nolasījums 4).
- `G93` ir pie nākamās kustības, kas pagriež A kopā ar X, Y vai Z.

### A leņķa skaitīšana turpinās

Tas pats fragments iet cauri 180 grādiem: A182.334, A180, A178.582. Postprocesors neraksta A-177.666 leņķim pirms 180. Simulatorā no A350 kustība `G1 A10 F360` pagrieza A atpakaļ par 340 grādiem un apstājās pie 10 (HUB nolasījums 1): PathPilot nolasa A kā vienkāršu grādu skaitli. Tā nesāk skaitīt no jauna pie 360 un neizvēlas īsāko ceļu. Tāpēc katrs A vārds ir pēdējam leņķim tuvākais leņķis, un skaitīšana turpinās pāri 180 un pāri 360.

![Katras programmas rindas A vārds: tas paliek robežās no -85.741 līdz 265.687 grādiem; diagrammas mērogs nav darbgalda robeža, un rindas režīmā G93 ir atzīmētas zemāk.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Šajā programmā A paliek robežās no -85.741 līdz 265.687 grādiem. Programma, kas pagriežas pāri pielāgotā darbgalda apraksta failā noteiktai robežai, tiek noraidīta. Komplektā iekļautajā failā šādas A robežas nav. Postprocesors operācijas iekšienē neraksta A atgriešanu atpakaļ (atritināšanu).

### Operācijas beigas

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` atgriežas pirms pēdējās ātrās pārvietošanas, tāpēc neviena operācija nebeidzas režīmā `G93`. Programma beidzas ar Z ass gājiena augšējā galā un A pēdējā leņķī, 265.686. Garākas programmas nākamā operācija paceļ Z un norāda savu pirmo A leņķi robežās no -180 līdz 180.

<a id="what-the-post-refuses"></a>

## Ko postprocesors noraida

`tormach.cps` noraida šos gadījumus, nosaucot tos vārdā, un neraksta nekādu failu:

| Gadījums | Atteikuma paziņojumā ir |
|---|---|
| A mainās vienas operācijas laikā, bet darbgalda failā nav norādīts A ass ātrums | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A pagriežas tālāk par pielāgotā darbgalda apraksta failā norādīto A ass gājienu | `A counts on through 360 (PathPilot does not roll A over)` |
| Loks, iebūvētais cikls vai zondēšanas kustība, kas pagrieztu A | `the post writes a turning A on straight G0 / G1 moves only` |
| Kustība, kas pagriež A no sākumpunkta, kuru postprocesors nezina | `its path and time cannot be judged` |
| Kustība, kas pagriež A un ko nevar sadalīt pietiekami sīki, lai tā paliktu savā trajektorijā | `still bows` |
| Sagāzums, ko A ass ap X nevar izveidot (B vai C sasvērums) | `the A axis about X cannot reach it` |

Priekšpēdējā rinda attiecas uz trajektoriju starp diviem punktiem. Darbgalds pārvieto X, Y un Z pa taisnu līniju, kamēr A griežas, tāpēc instruments neiet taisni pāri detaļai. Postprocesors sadala katru šādu kustību īsākās kustībās, līdz kļūda ir mazāka par 0.0002 in. Tāpēc programmā ir daudz īsu `G93` rindu.

Noraidījums nav kļūda jūsu projektā. Tas nozīmē, ka postprocesors šim gadījumam nevar uzrakstīt drošu programmu. Skatiet [Kā lasīt atteikumu](@/guide/reference/refusals.md).

## Pārbaudiet to PathPilot simulatorā

Pirms darbgalda palaidiet programmu PathPilot simulatorā. Tormach PathPilot HUB vidē ir pieejams 770MX simulators.

1. Palaidiet 770MX simulatoru. PathPilot iestatījumos ieslēdziet 4. asi. Četras testa kustības tika izpildītas ar PathPilot v2.14.4 un 4. ass tipu `4" 4th Axis`. Darbgaldam veicamie soļi ir aprakstīti Tormach microARC 4 dokumentos.
2. Instrumentu tabulā ievadiet T1 ar garumu.
3. Iestatiet G54 tā, lai programmai būtu vieta: Z0 ir A viduslīnija, un instruments iet no Z0.875 uz leju līdz nedaudz zem Z0.
4. Ielādējiet `first-continuous-4axis-part.nc` un palaidiet to.

Pārbaudiet šos punktus. Lai ziņotu par rezultātu, atveriet jaunu problēmas pieteikumu (issue), norādot CamCraft un PathPilot versijas, izmantoto programmu un to, ko novērojāt:

- Programma ielādējas bez kļūdas `G93` vai `G94` rindā un izpildās līdz `M30`.
- Rindā 2686 A pozīcija ir 180. Rindās pirms tās A ir 183.75 un 182.334. Nākamajās rindās tā samazinās līdz 178.582 un 176.25. Tā neiet caur 0.
- A pozīcija paliek robežās no -85.741 līdz 265.687.
- Rinda 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, aizņem apmēram 8 sekundes.
- Pēc programmas beigām vadības sistēma ir režīmā `G94`.

## Uz darbgalda: izpilde pa vienam ierakstam, pēc tam izmēģinājums gaisā bez griešanas

Simulators neparāda jūsu patronu, instrumenta garumu vai virzienu, kurā griežas jūsu galds. Iestatiet darba koordinātu sistēmas nulles punktu ar stieni patronā, kā aprakstīts iepriekš. Pēc tam izņemiet stieni un veiciet šos soļus norādītajā secībā.

1. **Pārbaudiet A virzienu.** Tikai šim solim ielieciet patronā stieni vai rādītāju. MDI režīmā, kad instruments ir labi atvirzīts, izpildiet `G0 A90` no A0. Pusei, kas bija vērsta pret jums (priekšpusei), jānonāk augšā. Ja augšā nonāk aizmugure, apstājieties: šim postprocesoram virziens ir apgriezts. Nepalaidiet programmu.
2. **Iztukšojiet patronu.** Programma aiziet līdz X-1.25, un žokļi atrodas pie X-2. Pārliecinieties, ka cangas uzgrieznis pie šī X neskar patronas ķermeni un žokļus, kad instruments atrodas stieņa rādiusā.
3. **Zināt savu G30 pozīciju.** Instrumenta maiņai darbgalds dodas uz saglabāto G30 pozīciju, un tur A var pagriezties. Saglabāto G30 Z turiet ass gājiena augšējā galā.
4. **Sākumu izpildiet pa vienam ierakstam (single block).** Iestatiet zemus padeves un ātrās pārvietošanās procentus (override). Ejiet pa rindām līdz pirmajai `G93` rindai (rinda 255). Vērojiet, ka `G53 G0 Z0` paceļ Z pirms `G0 A44.604` un ka katra ātrā pārvietošanās starp diviem darba gājieniem notiek pie Z0.875.
5. **Izpildiet visu programmu gaisā (bez griešanas).** Turiet patronu tukšu un padeves un ātrās pārvietošanās procentus (override) zemus, ar roku uz padeves apturēšanas taustiņa (feed hold). Vērojiet, ka A pozīcija netālu no rindas 2686 iziet cauri 180 bez lēciena.
6. **Grieziet tikai pēc veiksmīga izmēģinājuma gaisā.** Ja kāds no iepriekšējiem soļiem nenotika, kā aprakstīts, apstājieties: neievietojiet patronā stieni šai programmai.

Ja katrs solis notiek, kā aprakstīts, jūsu darbgalds nolasa nepārtraukto A, `G93` un `G94` tā, kā tos raksta postprocesors. Lūdzu, ierakstiet PathPilot versiju un rezultātu jaunā problēmas pieteikumā (issue), norādot CamCraft versiju un izmantoto programmu.

## Pirms stieņa griešanas

Programma atstāj neapstrādātu patronas puses gala virsmu, tāpēc tā nepārgriež stieni. Neviena pilna nepārtrauktas apstrādes programma vēl nav izpildīta griešanā uz darbgalda. Par šiem punktiem atbildat jūs:

- Projekta sagatavei jābūt tam stienim, kas ir patronā: 3/4 in diametrā, 2 in ārpus žokļiem, ar brīvo galu pie G54 X0. Ja stienis ir garāks vai resnāks, mainiet sagataves iestatījumus projektā un ģenerējiet no jauna.
- Darba gājiens vienā griezienā noņem 0.035 in no stieņa rādiusa. Darba gājiens, kas sākas pie X-1.25, sākas ar iegremdēšanu stieņa virskārtā.
- Ātrums un padeves ir šī piemēra skaitļi. Tie nav ieteikums.
- Pirmo griezienu izpildiet ar zemiem padeves un ātrās pārvietošanās procentiem (override) un roku uz padeves apturēšanas taustiņa (feed hold).

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
