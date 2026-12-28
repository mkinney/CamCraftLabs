+++
title = "Din første 4-aksede maskindel"
description = "Fræs fire plane flader og en tværgående not på en rund stang med Tormach 770MX og microARC 4, én indekseret flade ad gangen (3+1)."
weight = 6
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne vejledning fremstiller en lille maskindel fra start til slut på en **Tormach 770MX** med et **microARC 4**-drejeaksebord: en rund stang med en plan flade på hver af fire sider og en tværgående not på en af dem. Arbejdet er *indekseret*, også kaldet 3+1: A-aksen drejer stangen til en vinkel og stopper, og derefter køres et almindeligt 3-akset snit. A-aksen drejer aldrig under et snit.

Du skal bruge maskinfilen `tormach-770mx-microarc4.mch` og postprocessoren `tormach.cps`. Begge følger med CamCraft, som maskinen `Tormach 770MX + microARC 4` og postprocessoren `Tormach PathPilot`.

Tilhørende filer i repositoriet:

- `examples/first-4axis-part.camproj`: det færdige projekt.
- `examples/models/first-4axis-part.obj`: modellen af den færdige maskindel.
- `examples/first-4axis-part.nc`: det program, som projektet postprocesserer. Hvert G-kodeuddrag på denne side er kopieret fra denne fil.

Åbn projektet i appen med **Open**, eller postprocesser det fra [kommandolinjen](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Kontinuerligt 4-akset arbejde, hvor A drejer under snittet, er en anden opgave og gennemgås ikke her. `tormach.cps` postprocesserer det. Fire håndskrevne bevægelsestest i PathPilot-simulatoren bekræfter styringens opførsel. Det postprocesserede kontinuerlige program kræver stadig en kørsel i simulatoren og en kontrol på hardwaren. Se [Dit første kontinuerlige 4-aksede program](@/guide/getting-started/first-continuous-4axis-part.md), [Kontinuerlig 4-akset bearbejdning](@/guide/multi-axis/continuous-4-axis.md) og [Hvad postprocessoren afviser](#what-the-post-refuses) nedenfor.

Gennemgangen placerer centrerpatronen i venstre side af bordet. For en drejeakse i højre side, se [En drejeakse i højre side af bordet](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Maskindelen, og hvordan den holdes

Råemnet er en 3/4 in rund stang af 6061-aluminium, mindst 2.5 in lang. Spænd den op i centrerpatronen på microARC 4, så 1.5 in stikker ud af bakkerne. Hvert snit er grundt, så en første kørsel har kun en lille risiko.

| Operation | Indeksering | Værktøj | Snit |
|---|---|---|---|
| Flade A-90 | `G0 A-90` | T1, 1/4 in skaftfræser med flad ende | En flade 0.020 in under stangens yderflade |
| Flade A0 | `G0 A0` | T1 | En flade 0.015 in under yderfladen på oversiden |
| Flade A90 | `G0 A90` | T1 | En flade 0.018 in under yderfladen, over for A-90 |
| Flade A180 | `G0 A180` | T1 | En flade 0.021 in under yderfladen, over for A0 |
| Tværnot A0 | `G0 A0` | T2, 1/8 in skaftfræser med flad ende | En not, 1/8 in bred, på tværs af den øverste flade, 1/2 in fra den frie ende, 0.030 in under stangens yderflade |

Tværnoten markerer den flade, der vendte opad ved A0.

Hver flade har runde ender, fordi 1/4 in-værktøjet laver den i ét gennemløb langs stangen. På en flades centerlinje rækker hver ende 0.125 in ud over det stykke, som værktøjets centrum bevæger sig over. Modellen `first-4axis-part.obj` har disse runde ender med.

CamCraft laver ikke én opspænding for hver vinkel. Én opspænding indeholder alle fem operationer, og hver operation har sin egen indeksering. Se [Indekseret bearbejdning](@/guide/multi-axis/indexed.md) for reglerne bag denne side.

## Maskine, postprocessor og enhed

1. **Montér maskinen.** Klik på rækken **Machine** i browseren. Vælg `Tormach 770MX + microARC 4` på listen **Library**. Maskinen monteres med det samme. Maskinfilen angiver en drejeakse ved navn A omkring X uden vandringsgrænse (PathPilot behandler A som kontinuerlig uden softwaregrænse). Den angiver også `nose_to_axis` 10.6 (tommer, fra spindelnæsen til A-centerlinjen med Z i toppen). [Kontrollen af svingrummet ved indeksering](@/guide/multi-axis/checks.md) bruger det tal.
2. **Vælg postprocessoren.** Klik på rækken **Post** i browseren, og vælg `Tormach PathPilot` på listen.
3. **Indstil enheden.** På samme side skal du i rækken **Program units** vælge **Inches**. Dokumentets enhed er også enheden i det postprocesserede program, så dette program starter med `G20`.

## Model, råemne og nulpunktforskydning

1. **Importér modellen.** Vælg **File** > **Import model…**, og vælg `examples/models/first-4axis-part.obj`. En OBJ-fil har ingen enhed, og CamCraft læser dens tal som millimeter. Siden Stock viser modellens størrelse: 1.5 x 0.75 x 0.75 in. Stangens akse er X-aksen. Den frie ende er ved X 0, og aksen går gennem Y 0, Z 0.
2. **Tilpas råemnet.** Åbn menuen for gruppen **Setup** (klik på dens navn under knapperne), og vælg {{ <icon name="tree-stock" /> }} **Stock**. Vælg **Box** og **Around the model**, og sæt **Add sides**, **Add top** og **Add bottom** til 0. Hver værdi anvendes, når du forlader dens felt. Råemnet er nu den kasse, som den runde stang passer ind i: **Length (X)** 1.5, **Width (Y)** 0.75 og **Height (Z)** 0.75, med (under **Position and rotation**) **X center** -0.75, **Y center** 0 og **Z bottom** -0.375. Et råemne af typen Cylinder står altid langs Z, så det kan ikke være en stang langs X. Kassen rører stangen på de fire flader, hvor jobbet tager snit.
3. **Kontrollér nulpunktforskydningen.** Klik på {{ <icon name="tree-wcs" /> }} **Origin**. Behold **X origin**, **Y origin** og **Z origin** på 0. Nulpunktforskydningen G54 ligger så ved stangens frie ende, på A-centerlinjen.

Nulpunktforskydningen skal ligge på A-centerlinjen. `tormach.cps` skriver hvert indekseret snit i det koordinatsystem, der følger maskindelen, når A-aksen har roteret den, og det er kun korrekt, når G54 Y0 og Z0 ligger på den linje, som maskindelen roterer om. På maskinen:

- Sæt G54 X0 ved stangens frie endeflade.
- Sæt G54 Y0 på centerlinjen: mål stangens to sider op med et måleur, og tag midten.
- Sæt G54 Z0 på centerlinjen: tast toppen af stangen, og træk radius, 0.375 in, fra. Z0 er stangens centrum, ikke dens top.
- Markér en streg på toppen af stangen ved A0. Tværnoten skal skære den streg.

## Værktøjer

Klik på {{ <icon name="tools" /> }} **Tools**, derefter på **New...** og **New tool…**. Editoren starter med en skaftfræser. Opret to værktøjer:

| Felt | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Tilspænding (in/min) | 15 | 8 |

T1 er en 1/4 in skaftfræser med flad ende. Dens flade ende laver hver af de grunde flader i ét gennemløb. T2 er en 1/8 in skaftfræser med flad ende. Dens diameter svarer til tværnotens bredde. Behold de gemte navne `EM 1/4` og `EM 1/8` i tabellen ovenfor.

Vælg **Add tool** for hvert af dem. Værktøjerne postes som T1 og T2 i listens rækkefølge. Hvis din maskines værktøjstabel bruger andre numre, skal du indstille **Tool number** på hvert værktøj (0 tager det næste ledige nummer). Se [Værktøjer og værktøjsbiblioteker](@/guide/set-up/tools.md).

## De fem operationer

Hver operation er en {{ <icon name="op-slot" /> }} **Slot** fra båndets gruppe **2D**: ét lige gennemløb mellem to indtastede punkter. For hver række i tabellerne nedenfor:

1. Tilføj en **Slot**. Indstil dens **Tool**, og behold **Source** på Stock.
2. Klik på **Rename**, indtast navnet, og vælg **Apply name**.
3. På fanen **Geometry** indtaster du de to ender i sektionen **Manual** (**A X**, **A Y**, **B X**, **B Y**) samt **Slot width**.
4. På fanen **Heights** indstiller du de tre højder og **Stepdown**. For hver højde sætter du **From** til **Top of stock** og indtaster **Offset**.
5. På fanen **Heights** sætter du flueben i **Tilted plane (3+2)** for en indekseret flade og indtaster **Tool axis A** og **Tool axis B**. Behold **Plane origin X**, **Plane origin Y** og **Plane origin Z** på 0: planets nulpunkt ligger så på A-centerlinjen. Fladen ved A0 og tværnoten kræver ingen vipning.
6. På fanen **Feeds** indtaster du **Feed** og **Plunge feed**.
7. Klik på {{ <icon name="act-generate" /> }} **Generate**.

Indekseringen for hver operation:

| Operation | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Flade A-90 | EM 1/4 | til | -90 | 0 |
| Flade A0 | EM 1/4 | fra | | |
| Flade A90 | EM 1/4 | til | 90 | 0 |
| Flade A180 | EM 1/4 | til | 0 | 180 |
| Tværnot A0 | EM 1/8 | fra | | |

Snittet i hver operation (tommer):

| Operation | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Flade A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Flade A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Flade A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Flade A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Tværnot A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Behold standardværdierne for de øvrige indstillinger. En ny operation har **Coolant** sat til Flood, så programmet skriver `M8`.

Tre forhold forklarer disse tal:

- **Toppen af råemnet er den samme på alle flader.** En vippet operation måler sine højder langs værktøjsaksen fra planets nulpunkt. Planets nulpunkt ligger på A-centerlinjen, og råemnets kasse er centreret om det, så toppen af råemnet er 0.375 in fra centerlinjen på alle fire flader. Hver flade bruger sin egen, forskellige bundforskydning.
- **Notens ender indtastes i det vippede plan.** For A-90, A90 og A 0 B 180 er planets X det samme som maskinens X, langs stangen. Brug X-udstrækningen for den pågældende flade, med Y sat til nul i begge ender.
- **Fladen over for toppen er A 0, B 180.** Siden accepterer kun **Tool axis A** fra -90 til 90; en vinkel uden for `-90..90` afvises med en meddelelse, der nævner den ved navn og henviser til A 0, B 180. Indtast A 0 og B 180 for den flade. Maskinkontrollen og postprocessoren læser denne stilling som A180.

En vippet operation tager indtastet geometri eller en hel model. Den afviser en udvalgt flade eller kant: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (et vippet plan kan endnu ikke indeksere et udvalg - vælg en hel model i stedet). Derfor bruger denne maskindel indtastede noter.

<a id="check-it"></a>

## Kontrollér det

Klik på {{ <icon name="act-show-paths" /> }} **Paths**, og se på hver værktøjsbane: ét gennemløb langs hver af de fire flader og ét gennemløb på tværs af toppen.

Når du postprocesserer, udfører CamCraft disse kontroller på det indekserede program:

- **Maskinkontrollen.** Hver A-vinkel skal ligge inden for den vandring, som maskinfilen angiver.
- **Svingrummet ved indeksering.** Før hver indeksering løfter programmet Z til toppen af vandringen. Kontrollen sikrer, at værktøjsspidsen går fri af den radius, som råemnet og maskindelen bestryger, når A drejer, med en margen på 5 mm. Den bruger maskinfilens `nose_to_axis`. Den kender ikke din centrerpatron eller dens bakker. Den har også brug for at vide, hvor G54 er i forhold til A-centerlinjen. Klik på opspændingens række **Machine**, og sæt flueben i **This setup states its WCS origin from the rotary pivot**. X, Y og Z starter på 0: G54 Y0 Z0 ligger på A-centerlinjen i dette job, så behold dem. Uden det flueben afvises postprocesseringen (`rotary pivot not stated`).
- **Skaft og holder.** Værktøjets skaft og holder kontrolleres mod råemnet og maskindelen langs de vippede bevægelser.

Visningen af råemnet kan vise, hvilket materiale det vippede værktøj fjerner. Råemnekontrollen bedømmer ikke et vippet program. Et billede fra {{ <icon name="act-simulate" /> }} **Simulate** er ikke en kontrol for, om værktøjet skærer ind i maskindelen. **Deviate** og resultatet fra postprocesseringen melder, at råemnet ikke blev bedømt. Resultatet fra postprocesseringen siger:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Dette er en meddelelse om, at råemnet ikke blev bedømt. Det er ikke en godkendelse. Programmet postes stadig. Eftervisningen for denne maskindel er PathPilot-simulatoren og et luftsnit, se nedenfor. Se [Kontroller](@/guide/multi-axis/checks.md).

## Postprocessér programmet

Klik på {{ <icon name="act-post" /> }} **Post**, og gem `first-4axis-part.nc`. Statuslinjen melder de fem operationer og gentager advarslen "did not judge" (ikke bedømt). Hvis du vil have en kommentar på hver blok, skal du først sætte flueben i **Explain G-code (add a comment to each block)** på siden Post.

Programmet starter i tommer, skifter til T1 og udfører den første indeksering:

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

Læs det i denne rækkefølge:

- **Indekseringen.** `G53 G0 Z0` løfter Z til toppen af vandringen. Derefter drejer `G0 A-90` bordet, alene på sin linje. Der står intet A-ord på en skærende bevægelse.
- **De to bemærkninger** før den første indeksering fortæller operatøren, hvor G54 skal være, og at programmet ikke skriver nogen kode for fastspænding af aksen. microARC 4 har ingen aksebremse.
- **Snittet.** Efter indekseringen er Z afstanden fra centerlinjen. Ved A-90 kører værktøjets centrum fra X-0.9 til X-0.4 ved Z0.355. Stangens overflade ved Z0.375 er toppen af råemnet.
- Spindlen bliver ved med at køre. De fire anfladninger bruger T1 ved 6000 rpm. Mellem dem skriver programmet ingen `M5`, ingen ny `S6000 M3` og ingen `M9`. Kun indekseringen løfter Z til toppen af vandringen.

Hver indeksering drejer sin flade hen til værktøjet. Sammenlign X-endepunkterne og Z-højden i de to `G1`-linjer for hver anfladning. Y forbliver nul, fordi hvert gennemløb går langs midten af sin flade. Stillingen A 0, B 180 postes som A180.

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

Den tværgående not skifter til T2. Værktøjsskiftet begynder med `G30`, og en `G30` uden akseord kører hver akse til den gemte G30-position, også A. Derfor angiver operationen sin indeksering igen efter værktøjsskiftet:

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

Noten går ned i trin på 0.010 in til Z0.345, og programmet slutter med Z øverst i vandringen. Det skriver ingen `G30` og ingen A-bevægelse til sidst. Den sidste operation er ved A0, så bordet bliver stående ved A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Afprøv det i PathPilot-simulatoren

CamCrafts råemnesimulering bedømmer ikke dette program, så kør det i en PathPilot-simulator, før du kører det på maskinen. Tormachs PathPilot HUB har en 770MX-simulator.

1. Start en 770MX-simulator. Vælg microARC 4 som 4. akse i PathPilots indstillinger. Tormachs dokumenter til microARC 4 beskriver trinnene.
2. Indtast T1 og T2 i værktøjstabellen med en længde for hver.
3. Indstil G54, så der er plads til programmet: Z0 er midten af stangen, og snittene ligger ved ca. Z0.36.
4. Indlæs `first-4axis-part.nc`, og kør det.

Kontrollér disse punkter:

- Programmet indlæses uden fejl og kører til `M30`.
- Der er fem indekseringslinjer i denne rækkefølge: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` er linjen før hver indeksering, og Z er øverst i vandringen, når A drejer.
- A drejer kun på sin egen linje. A-positionen ændres ikke under en `G1`-bevægelse.
- Ved hver A-vinkel følger anfladningen X-udstrækningen og Z-højden for den flade.

## På maskinen

Simulatoren viser ikke din centrerpatron, dine værktøjslængder eller den retning, dit bord drejer. Udfør disse trin i rækkefølge:

1. **Kontrollér A-retningen.** Kør `G0 A90` fra A0 i MDI, med værktøjet godt fri. Den side af stangen, der vendte mod dig (forsiden), skal komme op øverst. Hvis bagsiden kommer op, så stop: retningen er omvendt for denne postprocessor. Kør ikke programmet.
2. **Kontrollér spændetangsmøtrikken mod centrerpatronen.** Anfladningen ved A90 når længst hen mod centrerpatronen. Værktøjets centrum når X-1 ved Z0.357. Kontrollér møtrikkens sikkerhedsafstand i den position med 1.5 in af stangen ude af bakkerne.
3. **Kontrollér svinget øverst i Z.** Jog Z helt op (`G53 G0 Z0`), og sørg for, at værktøjsspidsen og møtrikken går fri af stangen, centrerpatronen og bakkerne gennem en hel omdrejning af A. Kontrollen af svinget ved indeksering kender kun råemnet og maskindelen.
4. **Kend din G30-position.** Hvert værktøjsskift går til den gemte G30-position, og A kan dreje dér. Hold den gemte G30 Z øverst i vandringen, og sørg for, at værktøjet går fri af maskindelen ved den gemte A.
5. **Prøvekør først i luften.** Flyt G54 Z 1 in op, og kør programmet med lav override for tilspænding og ilgang, blok for blok. Hold øje med hver `G0 A`-linje.
6. **Tag snittet.** Sæt derefter G54 Z tilbage, og bearbejd maskindelen. Hold en hånd på tilspændingsstop (feed hold). Ved X-0.68 in skal du måle 0.712 in på tværs af anfladningerne ved A-90 og A90. Ved X-0.35 in skal du måle 0.714 in på tværs af anfladningerne ved A0 og A180.

<a id="what-the-post-refuses"></a>

## Hvad postprocessoren afviser

`tormach.cps` indekserer A mellem operationer. Den poster også en operation, der drejer A, mens den tager snit (kontinuert 4-akse, for eksempel Rotary Parallel): A tæller videre forbi 360, og de bevægelser, der drejer A, kører i `G93`. Den afviser disse tilfælde med en meddelelse, der nævner tilfældet, og skriver ingen fil:

| Tilfælde | Afvisningen indeholder |
|---|---|
| A ændres inden for én operation, men maskinfilen angiver ingen A-hastighed | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A bliver ved med at dreje samme vej ud over A-vandringen (A tæller videre, PathPilot ruller den ikke over) | `A counts on through 360` |
| En vipning, som en A-akse om X ikke kan udføre (en hældning i B eller C) | `the A axis about X cannot reach it` |
| En A-vinkel uden for maskinfilens vandring | `is beyond the A axis travel` |
| En bue i en indekseret operation | `arc on an indexed A` ... `the indexed frame posts lines only` |

Kontinuert 4-akse-output til microARC 4 understøttes. Fire håndskrevne bevægelsestest i PathPilot-simulatoren bekræfter styringens opførsel. Det postede kontinuerte program mangler stadig en kørsel i simulatoren og en kontrol på hardwaren. Prøvekør et kontinuert program langsomt i luften, før du tager snit med det.

Andre begrænsninger ved indekseret bearbejdning i dag:

- Boreoperationen Drill understøtter ikke vipning, så et hul på en sideflade er ikke en borecyklus. Se [Indekseret bearbejdning](@/guide/multi-axis/indexed.md).
- Råemnesimuleringen bedømmer ikke et vippet program (se ovenfor).

## Billeder, der skal tilføjes

Optagelse af brugerfladen uden skærm (headless) er mulig. Disse billeder til vejledningen mangler stadig at blive optaget og kontrolleret:

- Stangen, råemneboksen og nulpunktforskydningen på A-centerlinjen.
- Fanen Heights med **Tilted plane (3+2)** markeret for Flat A90.
- De fem værktøjsbaner med **Paths** slået til.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
