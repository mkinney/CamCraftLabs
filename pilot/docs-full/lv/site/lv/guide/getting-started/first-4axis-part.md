+++
title = "Jūsu pirmā 4 asu detaļa"
description = "Nofrēzējiet četras plakanas virsmas un šķērsrievu uz apaļstieņa ar Tormach 770MX un microARC 4, pa vienai indeksētai skaldnei (3+1)."
weight = 6
+++

> **Darbs turpinās.** Šis ir tulkojuma priekšskatījums, nevis oficiālā dokumentācija. Īstā dokumentācija ir šeit: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Šī lapa ir mašīntulkojums. Neviens, kam šī ir dzimtā valoda, to vēl nav pārbaudījis. Ja tā atšķiras no angļu lapas, pareiza ir angļu lapa. Šīs valodas ražošanas termini ir mazāk droši nekā citu valodu termini.

Šī pamācība no sākuma līdz beigām izveido vienu nelielu detaļu uz **Tormach 770MX** ar **microARC 4** apaļo galdu: apaļstieni ar plakanu virsmu uz katras no četrām skaldnēm un šķērsrievu vienā no tām. Apstrāde ir *indeksēta*, to sauc arī par 3+1: A ass pagriež stieni noteiktā leņķī un apstājas, un tad notiek parasta 3 asu griešana. Griešanas laikā A ass nekad negriežas.

Jums vajag darbgalda failu `tormach-770mx-microarc4.mch` un postprocesoru `tormach.cps`. Abi ir iekļauti CamCraft komplektā kā darbgalds `Tormach 770MX + microARC 4` un postprocesors `Tormach PathPilot`.

Papildu faili repozitorijā:

- `examples/first-4axis-part.camproj`: pabeigtais projekts.
- `examples/models/first-4axis-part.obj`: gatavās detaļas modelis.
- `examples/first-4axis-part.nc`: programma, ko projekts izveido ar postprocesoru. Katrs G koda fragments šajā lapā ir nokopēts no šī faila.

Atveriet projektu lietotnē ar **Open** vai apstrādājiet to ar postprocesoru no [komandrindas](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Nepārtraukta 4 asu apstrāde, kurā A griežas griešanas laikā, ir cits darbs, un šeit tā nav aprakstīta. To izvada postprocesors `tormach.cps`. Četri ar roku rakstīti kustību testi PathPilot simulatorā apstiprina vadības sistēmas uzvedību. Postprocesora izveidotajai nepārtrauktās apstrādes programmai vēl ir nepieciešama palaišana simulatorā un pārbaude uz iekārtas. Skatiet [Jūsu pirmā nepārtrauktā 4 asu programma](@/guide/getting-started/first-continuous-4axis-part.md), [Nepārtraukta 4 asu apstrāde](@/guide/multi-axis/continuous-4-axis.md) un [Ko postprocesors noraida](#what-the-post-refuses) tālāk.

Šajā pamācībā patrona atrodas galda kreisajā pusē. Ja apaļais galds ir labajā pusē, skatiet [Apaļais galds darbgalda galda labajā pusē](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Detaļa un tās nostiprināšana

Sagatave ir 3/4 in 6061 alumīnija apaļstienis, vismaz 2.5 in garš. Iestipriniet to microARC 4 patronā tā, lai 1.5 in būtu ārpus žokļiem. Katrs griezums ir sekls, tāpēc pirmajā palaišanā risks ir neliels.

| Operācija | Indeksēšana | Instruments | Griezums |
|---|---|---|---|
| Plakana virsma A-90 | `G0 A-90` | T1, 1/4 in plakana gala frēze | Plakana virsma 0.020 in zem stieņa ārējās virsmas |
| Plakana virsma A0 | `G0 A0` | T1 | Plakana virsma 0.015 in zem ārējās virsmas augšējā skaldnē |
| Plakana virsma A90 | `G0 A90` | T1 | Plakana virsma 0.018 in zem ārējās virsmas, pretī A-90 |
| Plakana virsma A180 | `G0 A180` | T1 | Plakana virsma 0.021 in zem ārējās virsmas, pretī A0 |
| Šķērsrieva A0 | `G0 A0` | T2, 1/8 in plakana gala frēze | 1/8 in plata rieva šķērsām augšējai plakanajai virsmai, 1/2 in no brīvā gala, 0.030 in zem stieņa ārējās virsmas |

Šķērsrieva iezīmē skaldni, kas pie A0 bija augšā.

Katrai plakanajai virsmai ir apaļi gali, jo 1/4 in instruments to izveido vienā gājienā gar stieni. Plakanās virsmas viduslīnijā katrs gals sniedzas 0.125 in aiz instrumenta centra noietā posma. Modelī `first-4axis-part.obj` šie apaļie gali ir iekļauti.

CamCraft neveido atsevišķu uzstādījumu katram leņķim. Vienā uzstādījumā ir visas piecas operācijas, un katrai operācijai ir savs indeksēšanas leņķis. Šīs lapas noteikumus skatiet sadaļā [Indeksēta apstrāde](@/guide/multi-axis/indexed.md).

## Darbgalds, postprocesors un mērvienība

1. **Uzstādiet darbgaldu.** Pārlūkā noklikšķiniet uz rindas **Machine**. Sarakstā **Library** izvēlieties `Tormach 770MX + microARC 4`. Darbgalds tiek uzstādīts uzreiz. Darbgalda failā ir norādīta griešanās ass ar nosaukumu A ap X, bez ass gājiena ierobežojuma (PathPilot uzskata A par nepārtrauktu asi bez programmatiskas robežas). Tajā norādīts arī `nose_to_axis` 10.6 (collās, no vārpstas gala līdz A viduslīnijai, kad Z ir augšējā stāvoklī). Šo skaitli izmanto [indeksēšanas pagrieziena telpas pārbaude](@/guide/multi-axis/checks.md).
2. **Izvēlieties postprocesoru.** Pārlūkā noklikšķiniet uz rindas **Post** un sarakstā izvēlieties `Tormach PathPilot`.
3. **Iestatiet mērvienību.** Tajā pašā lapā rindā **Program units** izvēlieties **Inches**. Dokumenta mērvienība ir arī postprocesora izveidotās programmas mērvienība, tāpēc šī programma sākas ar `G20`.

## Modelis, sagatave un darba koordinātu sistēmas nulles punkts

1. **Importējiet modeli.** Izvēlieties **File** > **Import model…** un atlasiet `examples/models/first-4axis-part.obj`. OBJ failam nav mērvienības, un CamCraft tā skaitļus nolasa kā milimetrus. Sagataves (Stock) lapā redzams modeļa izmērs: 1.5 x 0.75 x 0.75 in. Stieņa ass ir X ass. Brīvais gals ir pie X 0, un ass iet caur Y 0, Z 0.
2. **Pielāgojiet sagatavi.** Atveriet grupas **Setup** izvēlni (noklikšķiniet uz tās nosaukuma zem pogām) un izvēlieties {{ <icon name="tree-stock" /> }} **Stock**. Izvēlieties **Box** un **Around the model** un iestatiet **Add sides**, **Add top** un **Add bottom** uz 0. Katra vērtība tiek piemērota, kad izejat no tās lauka. Tagad sagatave ir paralēlskaldnis, kurā ietilpst apaļstienis: **Length (X)** 1.5, **Width (Y)** 0.75 un **Height (Z)** 0.75, ar (sadaļā **Position and rotation**) **X center** -0.75, **Y center** 0 un **Z bottom** -0.375. Cylinder sagatave vienmēr ir vērsta gar Z, tāpēc tā nevar būt stienis gar X. Paralēlskaldnis pieskaras stienim četrās skaldnēs, kuras šajā darbā apstrādā.
3. **Pārbaudiet darba koordinātu sistēmas nulles punktu.** Noklikšķiniet uz {{ <icon name="tree-wcs" /> }} **Origin**. Atstājiet **X origin**, **Y origin** un **Z origin** vērtību 0. Tad darba koordinātu sistēmas nulles punkts G54 ir stieņa brīvajā galā, uz A viduslīnijas.

Darba koordinātu sistēmas nulles punktam jābūt uz A viduslīnijas. `tormach.cps` katru indeksēto griezumu ieraksta pagrieztās detaļas koordinātu sistēmā, un tas ir pareizi tikai tad, ja G54 Y0 un Z0 ir uz līnijas, ap kuru detaļa griežas. Uz darbgalda:

- Iestatiet G54 X0 uz stieņa brīvā gala virsmas.
- Iestatiet G54 Y0 uz viduslīnijas: ar indikatoru nomēriet abas stieņa puses un ņemiet vidu.
- Iestatiet G54 Z0 uz viduslīnijas: pieskarieties stieņa augšai un atņemiet rādiusu, 0.375 in. Z0 ir stieņa centrs, nevis tā augša.
- Atzīmējiet līniju stieņa augšpusē pie A0. Šķērsrievai šī līnija ir jāpārgriež.

## Rīki

Noklikšķiniet uz {{ <icon name="tools" /> }} **Tools**, pēc tam uz **New...** un **New tool…**. Redaktors sākumā piedāvā gala frēzi. Izveidojiet divus instrumentus:

| Lauks | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Padeve (in/min) | 15 | 8 |

T1 ir 1/4 in plakana gala frēze. Tās plakanais gals katru seklo plakano virsmu izveido vienā gājienā. T2 ir 1/8 in plakana gala frēze. Tās diametrs atbilst šķērsrievas platumam. Saglabātos nosaukumus `EM 1/4` un `EM 1/8` atstājiet tādus, kā iepriekšējā tabulā.

Katram instrumentam izvēlieties **Add tool**. Postprocesors instrumentus izvada kā T1 un T2 saraksta secībā. Ja jūsu darbgalda instrumentu tabulā ir citi numuri, katram instrumentam iestatiet **Tool number** (0 piešķir nākamo neizmantoto numuru). Skatiet [Instrumenti un instrumentu bibliotēkas](@/guide/set-up/tools.md).

## Piecas operācijas

Katra operācija ir {{ <icon name="op-slot" /> }} **Slot** no lentes grupas **2D**: viens taisns darba gājiens starp diviem ievadītiem punktiem. Katrai tālāko tabulu rindai:

1. Pievienojiet **Slot**. Iestatiet tās **Tool** un atstājiet **Source** uz Stock (sagatave).
2. Noklikšķiniet uz **Rename**, ierakstiet nosaukumu un izvēlieties **Apply name**.
3. Cilnē **Geometry** sadaļā **Manual** ievadiet abus galapunktus (**A X**, **A Y**, **B X**, **B Y**) un **Slot width**.
4. Cilnē **Heights** iestatiet trīs augstumus un **Stepdown**. Katram augstumam iestatiet **From** uz **Top of stock** (sagataves augša) un ievadiet **Offset**.
5. Cilnē **Heights** indeksētai skaldnei atzīmējiet **Tilted plane (3+2)** un ievadiet **Tool axis A** un **Tool axis B**. Atstājiet **Plane origin X**, **Plane origin Y** un **Plane origin Z** vērtību 0: tad plaknes sākumpunkts ir uz A viduslīnijas. Plakanajai virsmai pie A0 un šķērsrievai sagāšana nav vajadzīga.
6. Cilnē **Feeds** ievadiet **Feed** un **Plunge feed**.
7. Noklikšķiniet uz {{ <icon name="act-generate" /> }} **Generate**.

Katras operācijas indeksēšanas leņķis:

| Operācija | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Plakana virsma A-90 | EM 1/4 | ieslēgts | -90 | 0 |
| Plakana virsma A0 | EM 1/4 | izslēgts | | |
| Plakana virsma A90 | EM 1/4 | ieslēgts | 90 | 0 |
| Plakana virsma A180 | EM 1/4 | ieslēgts | 0 | 180 |
| Šķērsrieva A0 | EM 1/8 | izslēgts | | |

Katras operācijas griezums (collās):

| Operācija | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Plakana virsma A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Plakana virsma A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Plakana virsma A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Plakana virsma A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Šķērsrieva A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Pārējos iestatījumus atstājiet noklusējuma vērtībās. Jaunai operācijai **Coolant** ir iestatīts uz Flood, tāpēc programmā tiek ierakstīts `M8`.

Šos skaitļus izskaidro trīs fakti:

- **Sagataves augša uz katras skaldnes ir vienāda.** Sagāzta operācija mēra savus augstumus pa instrumenta asi no plaknes sākumpunkta. Plaknes sākumpunkts atrodas uz A centra līnijas, un sagataves bloks ir centrēts uz to, tāpēc visās četrās skaldnēs sagataves augša ir 0.375 in no centra līnijas. Katra plakanā virsma izmanto atšķirīgu apakšas nobīdi.
- **Rievas galapunktus ievada sagāztajā plaknē.** Leņķiem A-90, A90 un A 0 B 180 plaknes X ir darbgalda X, pa stieni. Izmantojiet šīs skaldnes X diapazonu, abos galos iestatot Y uz nulli.
- **Augšai pretējā skaldne ir A 0, B 180.** Lapa pieņem **Tool axis A** tikai no -90 līdz 90; leņķi ārpus `-90..90` noraida, paziņojumā to nosaucot un norādot uz A 0, B 180. Šai skaldnei ievadiet A 0 un B 180. Darbgalda pārbaude un postprocesors šo pozu nolasa kā A180.

Sagāzta operācija pieņem ievadītu ģeometriju vai veselu modeli. Tā noraida atlasītu skaldni vai malu: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (sagāzta plakne vēl nevar indeksēt atlasi; tā vietā izvēlieties veselu modeli). Tāpēc šī detaļa izmanto ievadītas rievas.

<a id="check-it"></a>

## Pārbaudiet to

Noklikšķiniet uz {{ <icon name="act-show-paths" /> }} **Paths** un apskatiet katru instrumenta trajektoriju: viens darba gājiens pa katru no četrām skaldnēm un viens darba gājiens pāri augšai.

Kad izmantojat postprocesoru, CamCraft indeksētajai programmai veic šādas pārbaudes:

- **Darbgalda pārbaude.** Katram A leņķim jābūt darbgalda failā norādītajā ass gājienā.
- **Pagrieziena aploce.** Pirms katra pagrieziena programma paceļ Z līdz ass gājiena augšai. Pārbaude pārliecinās, ka instrumenta gals ar 5 mm rezervi atrodas ārpus rādiusa, ko A griešanās laikā apraksta sagatave un detaļa. Tā izmanto darbgalda faila `nose_to_axis`. Tā nezina jūsu patronu un tās žokļus. Tai arī jāzina, kur atrodas G54 attiecībā pret A centra līniju. Noklikšķiniet uz uzstādījuma rindas **Machine** un atzīmējiet **This setup states its WCS origin from the rotary pivot**. X, Y un Z sākumā ir 0: šajā darbā G54 Y0 Z0 atrodas uz A centra līnijas, tāpēc atstājiet tos. Bez šīs atzīmes postprocesors atsakās izvadīt programmu (`rotary pivot not stated`).
- **Kāts un turētājs.** Instrumenta kātu un turētāju sagāzto pārvietojumu laikā pārbauda attiecībā pret sagatavi un detaļu.

Sagataves attēlojums var parādīt materiāla noņemšanu ar sagāzto instrumentu. Sagataves pārbaudes spriedums nevērtē sagāztu programmu. Attēls no {{ <icon name="act-simulate" /> }} **Simulate** nav pārbaude, vai instruments neiegriežas detaļā, kur nevajag. **Deviate** un postprocesora rezultāts ziņo, ka sagatave netika vērtēta. Postprocesora rezultātā teikts:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Tas ir paziņojums, ka sagatave netika vērtēta. Tas nenozīmē, ka pārbaude ir izieta. Postprocesors programmu tik un tā izvada. Šīs detaļas pierādījums ir PathPilot simulators un izmēģinājums gaisā, kas aprakstīti tālāk. Skatiet [Pārbaudes](@/guide/multi-axis/checks.md).

## Programmas izvade ar postprocesoru

Noklikšķiniet uz {{ <icon name="act-post" /> }} **Post** un saglabājiet `first-4axis-part.nc`. Statusa rinda ziņo par piecām operācijām un atkārto brīdinājumu "did not judge" (netika vērtēts). Lai katram ierakstam iegūtu komentāru, vispirms postprocesora lapā atzīmējiet **Explain G-code (add a comment to each block)**.

Programma sākas collās, nomaina instrumentu uz T1 un veic pirmo pagriezienu:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Lasiet to šādā secībā:

- **Pagrieziens.** `G53 G0 Z0` paceļ Z līdz ass gājiena augšai. Pēc tam `G0 A-90` pagriež galdu, šī komanda ir viena pati savā rindā. Nevienā griešanas pārvietojumā nav A vārda.
- **Divas piezīmes** pirms pirmā pagrieziena pasaka operatoram, kur jāatrodas G54, un ka programma neraksta A ass fiksācijas (clamp) kodu. microARC 4 nav ass fiksatora.
- **Griešana.** Pēc pagrieziena Z ir attālums no centra līnijas. Pie A-90 instrumenta centrs pārvietojas no X-0.9 līdz X-0.4 augstumā Z0.355. Stieņa virsma pie Z0.375 ir sagataves augša.
- Vārpsta paliek ieslēgta. Četras plakanās virsmas izmanto T1 ar 6000 rpm. Starp tām programma neraksta ne `M5`, ne jaunu `S6000 M3`, ne `M9`. Tikai pagrieziens paceļ Z līdz ass gājiena augšai.

Katrs pagrieziens pavērš attiecīgo skaldni pret instrumentu. Salīdziniet X galapunktus un Z augstumu katras plakanās virsmas divās `G1` rindās. Y paliek nulle, jo katrs darba gājiens iet pa savas skaldnes vidu. Pozu A 0, B 180 postprocesors izvada kā A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

Šķērsrievai instrumentu nomaina uz T2. Instrumenta maiņa sākas ar `G30`, un `G30` bez asu vārdiem pārvieto katru asi, arī A, uz saglabāto G30 pozīciju. Tāpēc operācija pēc instrumenta maiņas vēlreiz norāda savu pagriezienu:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

Rieva iet lejup soļos pa 0.010 in līdz Z0.345, un programma beidzas ar Z ass gājiena augšā. Beigās tā neraksta ne `G30`, ne A pārvietojumu. Pēdējā operācija ir pie A0, tāpēc galds paliek pie A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Pārbaudiet to PathPilot simulatorā

CamCraft sagataves simulācija nevērtē šo programmu, tāpēc pirms darbgalda palaidiet to PathPilot simulatorā. Tormach PathPilot HUB ir 770MX simulators.

1. Palaidiet 770MX simulatoru. PathPilot iestatījumos izvēlieties microARC 4 kā 4. asi. Soļi ir aprakstīti Tormach microARC 4 dokumentos.
2. Instrumentu tabulā ievadiet T1 un T2, katram norādot garumu.
3. Iestatiet G54 tā, lai programmai būtu vieta: Z0 ir stieņa centrs, un griezumi ir aptuveni pie Z0.36.
4. Ielādējiet `first-4axis-part.nc` un palaidiet to.

Pārbaudiet šos punktus:

- Programma ielādējas bez kļūdām un izpildās līdz `M30`.
- Ir piecas pagriezienu rindas šādā secībā: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` ir rinda pirms katra pagrieziena, un, A griežoties, Z atrodas ass gājiena augšā.
- A griežas tikai savā atsevišķā rindā. A pozīcija nemainās `G1` pārvietojuma laikā.
- Katrā A leņķī plakanā virsma atbilst šīs skaldnes X diapazonam un Z augstumam.

## Uz darbgalda

Simulators nerāda jūsu patronu, instrumentu garumus un virzienu, kādā griežas jūsu galds. Veiciet šos soļus norādītajā secībā:

1. **Pārbaudiet A virzienu.** MDI režīmā, instrumentam esot drošā attālumā, no A0 izpildiet `G0 A90`. Stieņa pusei, kas bija vērsta pret jums (priekšpusei), jānonāk augšā. Ja augšā nonāk aizmugure, apstājieties: šim postprocesoram virziens ir apgriezts. Nepalaidiet programmu.
2. **Pārbaudiet cangas uzgriezni attiecībā pret patronu.** A90 plakanā virsma sniedzas vistālāk patronas virzienā. Tās instrumenta centrs sasniedz X-1 augstumā Z0.357. Pārbaudiet uzgriežņa drošības attālumu šajā pozīcijā, kad 1.5 in stieņa ir ārpus žokļiem.
3. **Pārbaudiet pagrieziena aploci Z augšā.** Manuāli (jog) pārvietojiet Z līdz ass gājiena augšai (`G53 G0 Z0`) un pārliecinieties, ka instrumenta gals un uzgrieznis visā pilnā A apgriezienā neskar stieni, patronu un žokļus. Pagrieziena aploces pārbaude zina tikai sagatavi un detaļu.
4. **Ziniet savu G30 pozīciju.** Katra instrumenta maiņa notiek saglabātajā G30 pozīcijā, un A tur var griezties. Saglabāto G30 Z turiet ass gājiena augšā un pārliecinieties, ka instruments neskar detaļu saglabātajā A leņķī.
5. **Vispirms izmēģiniet gaisā.** Pārbīdiet G54 Z uz augšu par 1 in un palaidiet programmu viena ieraksta režīmā (single block), iestatot zemus padeves un ātrās pārvietošanās procentus (feed override, rapid override). Vērojiet katru `G0 A` rindu.
6. **Grieziet.** Pēc tam atjaunojiet G54 Z un izgrieziet detaļu. Turiet roku uz padeves apturēšanas pogas (feed hold). Pie X-0.68 in izmēriet 0.712 in starp A-90 un A90 plakanajām virsmām. Pie X-0.35 in izmēriet 0.714 in starp A0 un A180 plakanajām virsmām.

<a id="what-the-post-refuses"></a>

## Ko postprocesors noraida

`tormach.cps` pagriež A starp operācijām. Tas izvada arī operāciju, kas griež A griešanas laikā (nepārtraukta 4 asu apstrāde, piemēram, Rotary Parallel): A turpina skaitīt tālāk par 360, un pārvietojumi, kas griež A, darbojas `G93` režīmā. Šos gadījumus tas noraida, paziņojumā tos nosaucot, un neraksta failu:

| Gadījums | Atteikuma paziņojumā ir |
|---|---|
| A mainās vienas operācijas laikā, bet darbgalda failā nav norādīts A ass ātrums | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A turpina griezties vienā virzienā ārpus A ass gājiena (A skaita tālāk, PathPilot to neatgriež uz skaitīšanas sākumu) | `A counts on through 360` |
| Sagāzums, ko A ass ap X nevar izveidot (B vai C sasvērums) | `the A axis about X cannot reach it` |
| A leņķis ārpus darbgalda failā norādītā ass gājiena | `is beyond the A axis travel` |
| Loks indeksētā operācijā | `arc on an indexed A` ... `the indexed frame posts lines only` |

Nepārtraukta 4 asu izvade microARC 4 ir atbalstīta. Četri ar roku rakstīti kustību testi PathPilot simulatorā apstiprina vadības sistēmas darbību. Ar postprocesoru izvadītajai nepārtrauktajai programmai vēl ir vajadzīga palaišana simulatorā un pārbaude uz aparatūras. Pirms griežat ar nepārtrauktu programmu, lēni izmēģiniet to gaisā.

Citi pašreizējie indeksētās apstrādes ierobežojumi:

- Urbšanas operācija nepieņem sagāzumu, tāpēc caurums sānu skaldnē nav urbšanas cikls. Skatiet [Indeksētā apstrāde](@/guide/multi-axis/indexed.md).
- Sagataves simulācija nevērtē sagāztu programmu (skatīt iepriekš).

## Pievienojamie attēli

Lietotāja saskarnes uzņemšana bez redzama loga (headless) ir pieejama. Šie rokasgrāmatas attēli vēl ir jāuzņem un jāpārbauda:

- Stienis, sagataves bloks un darba koordinātu sistēmas nulles punkts uz A centra līnijas.
- Cilne Heights ar atzīmētu **Tilted plane (3+2)** operācijai Flat A90.
- Piecas instrumenta trajektorijas ar ieslēgtu **Paths**.

---

**Ieteikt izmaiņu:** [labot tulkojumu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28lv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vai [labot angļu tekstu](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28lv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=lv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
