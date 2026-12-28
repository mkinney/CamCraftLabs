+++
title = "Din første 4-aksede del"
description = "Frés fire flater og en tverrnot på en rund stang med Tormach 770MX og microARC 4, én indeksert flate om gangen (3+1)."
weight = 6
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne veiledningen lager én liten del fra start til slutt på en **Tormach 770MX** med et **microARC 4**-roteringsaksebord: en rund stang med en planfrest flate på hver av fire sider og en tverrnot på en av dem. Arbeidet er *indeksert*, også kalt 3+1: A-aksen dreier stangen til en vinkel og stopper, og deretter kjøres et vanlig 3-akset snitt. A-aksen dreier aldri under et snitt.

Du trenger maskinfilen `tormach-770mx-microarc4.mch` og postprosessoren `tormach.cps`. Begge følger med CamCraft, som maskinen `Tormach 770MX + microARC 4` og postprosessoren `Tormach PathPilot`.

Tilhørende filer i repositoriet:

- `examples/first-4axis-part.camproj`: det ferdige prosjektet.
- `examples/models/first-4axis-part.obj`: modellen av den ferdige delen.
- `examples/first-4axis-part.nc`: programmet som prosjektet poster. Hvert G-kodeutdrag på denne siden er kopiert fra denne filen.

Åpne prosjektet i appen med **Open**, eller post det fra [kommandolinjen](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Kontinuerlig 4-akset arbeid, der A dreier under snittet, er en annen jobb og gjennomgås ikke her. `tormach.cps` poster det. Fire håndskrevne bevegelsestester i PathPilot-simulatoren bekrefter oppførselen til styringen. Det postede kontinuerlige programmet trenger fortsatt en simulatorkjøring og en kontroll på maskinvaren. Se [Ditt første kontinuerlige 4-aksede program](@/guide/getting-started/first-continuous-4axis-part.md), [Kontinuerlig 4-akset bearbeiding](@/guide/multi-axis/continuous-4-axis.md) og [Hva postprosessoren avviser](#what-the-post-refuses) nedenfor.

Gjennomgangen setter chucken på venstre side av maskinbordet. For en roteringsakse på høyre side, se [En roteringsakse på høyre side av maskinbordet](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Delen og hvordan den holdes

Emnet er en rundstang på 3/4 in i aluminium 6061, minst 2.5 in lang. Spenn den i microARC 4-chucken med 1.5 in utenfor bakkene. Hvert snitt er grunt, så en første kjøring har liten risiko.

| Operasjon | Indeksering | Verktøy | Snitt |
|---|---|---|---|
| Flate A-90 | `G0 A-90` | T1, 1/4 in endefres med flat ende | En flate 0.020 in under stangens ytterflate |
| Flate A0 | `G0 A0` | T1 | En flate 0.015 in under ytterflaten på oversiden |
| Flate A90 | `G0 A90` | T1 | En flate 0.018 in under ytterflaten, motsatt A-90 |
| Flate A180 | `G0 A180` | T1 | En flate 0.021 in under ytterflaten, motsatt A0 |
| Tverrnot A0 | `G0 A0` | T2, 1/8 in endefres med flat ende | En not, 1/8 in bred, på tvers av den øverste flaten, 1/2 in fra den frie enden, 0.030 in under stangens ytterflate |

Tverrnoten merker flaten som vendte opp ved A0.

Hver flate har runde ender fordi 1/4 in-verktøyet lager den i én passering langs stangen. På senterlinjen til en flate går hver ende 0.125 in lenger enn strekningen som verktøysenteret dekker. Modellen `first-4axis-part.obj` har med disse runde endene.

CamCraft lager ikke én oppspenning for hver vinkel. Én oppspenning inneholder alle fem operasjonene, og hver operasjon har sin egen indeksering. Se [Indeksert bearbeiding](@/guide/multi-axis/indexed.md) for reglene bak denne siden.

## Maskin, postprosessor og enhet

1. **Monter maskinen.** Klikk på raden **Machine** i prosjekttreet i appen. Velg `Tormach 770MX + microARC 4` i listen **Library**. Maskinen monteres med en gang. Maskinfilen angir en roteringsakse kalt A rundt X uten vandringsgrense (PathPilot behandler A som kontinuerlig, uten programvaregrense). Den angir også `nose_to_axis` 10.6 (tommer, fra spindelnesen til A-senterlinjen med Z øverst). [Kontrollen av svingradius ved indeksering](@/guide/multi-axis/checks.md) bruker det tallet.
2. **Velg postprosessoren.** Klikk på raden **Post** i prosjekttreet i appen og velg `Tormach PathPilot` i listen.
3. **Angi enheten.** På den samme siden velger du **Inches** i raden **Program units**. Dokumentenheten er også enheten i det postprosesserte programmet, så dette programmet starter med `G20`.

## Modell, emne og nullpunktsforflytning

1. **Importer modellen.** Velg **File** > **Import model…** og velg `examples/models/first-4axis-part.obj`. En OBJ-fil har ingen enhet, og CamCraft leser tallene i den som millimeter. Siden Stock (emne) viser modellstørrelsen: 1.5 x 0.75 x 0.75 in. Stangaksen er X-aksen. Den frie enden er ved X 0, og aksen går gjennom Y 0, Z 0.
2. **Tilpass emnet.** Åpne menyen til gruppen **Setup** (klikk på navnet under knappene) og velg {{ <icon name="tree-stock" /> }} **Stock**. Velg **Box** og **Around the model**, og sett **Add sides**, **Add top** og **Add bottom** til 0. Hver verdi tas i bruk når du går ut av feltet. Emnet er nå boksen som rundstangen passer inn i: **Length (X)** 1.5, **Width (Y)** 0.75 og **Height (Z)** 0.75, med (under **Position and rotation**) **X center** -0.75, **Y center** 0 og **Z bottom** -0.375. Et Cylinder-emne står alltid langs Z, så det kan ikke være en stang langs X. Boksen berører stangen på de fire flatene som jobben skjærer.
3. **Kontroller nullpunktsforflytningen.** Klikk på {{ <icon name="tree-wcs" /> }} **Origin**. La **X origin**, **Y origin** og **Z origin** stå på 0. Nullpunktsforflytningen G54 ligger da i den frie enden av stangen, på A-senterlinjen.

Nullpunktsforflytningen må ligge på A-senterlinjen. `tormach.cps` skriver hvert indekserte snitt i koordinatsystemet til den dreide delen, og det er riktig bare når G54 Y0 og Z0 ligger på linjen som delen dreier rundt. På maskinen:

- Sett G54 X0 på endeflaten i den frie enden av stangen.
- Sett G54 Y0 på senterlinjen: mål de to sidene av stangen med måleur og ta midten.
- Sett G54 Z0 på senterlinjen: tast toppen av stangen og trekk fra radien, 0.375 in. Z0 er sentrum av stangen, ikke toppen.
- Merk en strek på toppen av stangen ved A0. Tverrnoten må skjære den streken.

## Verktøy

Klikk på {{ <icon name="tools" /> }} **Tools**, deretter på **New...** og **New tool…**. Redigeringsvinduet starter med en endefres. Lag to verktøy:

| Felt | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Mating (in/min) | 15 | 8 |

T1 er en 1/4 in endefres med flat ende. Den flate enden lager hver grunne flate i én passering. T2 er en 1/8 in endefres med flat ende. Diameteren er lik bredden på tverrnoten. Behold de lagrede navnene `EM 1/4` og `EM 1/8` i tabellen ovenfor.

Velg **Add tool** for hvert av dem. Verktøyene postprosesseres som T1 og T2, i listerekkefølge. Hvis verktøytabellen på maskinen din bruker andre numre, angir du **Tool number** på hvert verktøy (0 tar det neste ledige nummeret). Se [Verktøy og verktøybibliotek](@/guide/set-up/tools.md).

## De fem operasjonene

Hver operasjon er en {{ <icon name="op-slot" /> }} **Slot** fra gruppen **2D** på båndet: én rett passering mellom to inntastede punkter. For hver rad i tabellene nedenfor:

1. Legg til en **Slot**. Angi **Tool** for den, og la **Source** stå på Stock (emne).
2. Klikk på **Rename**, skriv inn navnet og velg **Apply name**.
3. I fanen **Geometry** skriver du inn de to endene i delen **Manual** (**A X**, **A Y**, **B X**, **B Y**) og **Slot width**.
4. I fanen **Heights** angir du de tre høydene og **Stepdown**. For hver høyde setter du **From** til **Top of stock** og skriver inn **Offset**.
5. I fanen **Heights** krysser du av for **Tilted plane (3+2)** for en indeksert flate og skriver inn **Tool axis A** og **Tool axis B**. La **Plane origin X**, **Plane origin Y** og **Plane origin Z** stå på 0: planets origo ligger da på A-senterlinjen. Flaten ved A0 og tverrnoten trenger ingen tilting.
6. I fanen **Feeds** skriver du inn **Feed** og **Plunge feed**.
7. Klikk på {{ <icon name="act-generate" /> }} **Generate**.

Indekseringen for hver operasjon:

| Operasjon | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Flate A-90 | EM 1/4 | på | -90 | 0 |
| Flate A0 | EM 1/4 | av | | |
| Flate A90 | EM 1/4 | på | 90 | 0 |
| Flate A180 | EM 1/4 | på | 0 | 180 |
| Tverrnot A0 | EM 1/8 | av | | |

Snittet for hver operasjon (tommer):

| Operasjon | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Flate A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Flate A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Flate A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Flate A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Tverrnot A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

La de andre innstillingene stå på standardverdiene. En ny operasjon har **Coolant** på Flood, så programmet skriver `M8`.

Tre forhold forklarer disse tallene:

- **Toppen av emnet er den samme på hver flate.** En tiltet operasjon måler høydene langs verktøyaksen fra planets origo. Planets origo ligger på A-senterlinjen, og emneboksen er sentrert på denne senterlinjen, så toppen av emnet er 0.375 in fra senterlinjen på alle fire flatene. Hver flate bruker en ulik bunnforskyvning.
- **Notendene skrives inn i det tiltede planet.** For A-90, A90 og A 0 B 180 er planets X lik maskinens X, langs stangen. Bruk X-utstrekningen for den flaten med Y satt til null i begge ender.
- **Flaten motsatt toppen er A 0, B 180.** Siden godtar **Tool axis A** bare fra -90 til 90; en vinkel utenfor `-90..90` avvises med en melding som nevner den ved navn og viser til A 0, B 180. Skriv inn A 0 og B 180 for den flaten. Maskinkontrollen og postprosessoren leser denne stillingen som A180.

En tiltet operasjon tar imot inntastet geometri eller en hel modell. Den avviser en valgt flate eller kant: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (et tiltet plan kan ennå ikke indeksere et utvalg; velg en hel modell i stedet). Derfor bruker denne delen inntastede noter.

<a id="check-it"></a>

## Kontroller det

Klikk på {{ <icon name="act-show-paths" /> }} **Paths** og se på hver verktøybane: én passering langs hver av de fire flatene og én passering på tvers av toppen.

Når du postprosesserer, kjører CamCraft disse kontrollene på det indekserte programmet:

- **Maskinkontrollen.** Hver A-vinkel må ligge innenfor vandringen som maskinfilen angir.
- **Svingradius ved indeksering.** Før hver indeksering løfter programmet Z til toppen av vandringen. Kontrollen sikrer at verktøyspissen går klar av radien som emnet og delen sveiper over når A dreier, med en margin på 5 mm. Den bruker `nose_to_axis` fra maskinfilen. Den kjenner ikke chucken din eller bakkene på den. Den må også vite hvor G54 ligger i forhold til A-senterlinjen. Klikk på raden **Machine** for oppspenningen og kryss av for **This setup states its WCS origin from the rotary pivot**. X, Y og Z starter på 0: G54 Y0 Z0 ligger på A-senterlinjen i denne jobben, så behold dem. Uten dette avvises postprosesseringen (`rotary pivot not stated`).
- **Skaft og holder.** Verktøyets skaft og holder kontrolleres mot emnet og delen langs de tiltede bevegelsene.

Emnevisningen kan vise materiale som fjernes av det tiltede verktøyet. Emnevurderingen bedømmer ikke et tiltet program. Et bilde fra {{ <icon name="act-simulate" /> }} **Simulate** er ikke en kontroll av utilsiktet innskjæring i delen. **Deviate** og resultatet fra postprosesseringen melder at emnet ikke ble bedømt. Resultatet fra postprosesseringen sier:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Dette er en melding om at emnet ikke ble bedømt. Det er ikke en godkjenning. Programmet postprosesseres likevel. Beviset for denne delen er PathPilot-simulatoren og en prøvekjøring i luft, uten kontakt med materialet, nedenfor. Se [Kontroller](@/guide/multi-axis/checks.md).

## Postprosesser programmet

Klikk på {{ <icon name="act-post" /> }} **Post** og lagre `first-4axis-part.nc`. Statuslinjen melder de fem operasjonene og gjentar advarselen "did not judge" (ble ikke bedømt). For å få en kommentar til hver blokk, kryss først av for **Explain G-code (add a comment to each block)** på siden Post.

Programmet starter i tommer, skifter til T1 og utfører den første indekseringen:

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

Les det i denne rekkefølgen:

- **Indekseringen.** `G53 G0 Z0` løfter Z til toppen av vandringen. Deretter dreier `G0 A-90` bordet, alene på sin linje. Ingen A-ord står på en skjærende bevegelse.
- **De to merknadene** før den første indekseringen forteller operatøren hvor G54 må ligge, og at programmet ikke skriver noen kode for aksebremsen. microARC 4 har ingen aksebrems.
- **Snittet.** Etter indekseringen er Z avstanden fra senterlinjen. Ved A-90 går verktøysenteret fra X-0.9 til X-0.4 ved Z0.355. Stangens overflate ved Z0.375 er toppen av emnet.
- Spindelen fortsetter å gå. De fire planflatene bruker T1 ved 6000 rpm. Mellom dem skriver programmet ingen `M5`, ingen ny `S6000 M3` og ingen `M9`. Bare indekseringen løfter Z til toppen av vandringen.

Hver indeksering dreier sin flate frem til verktøyet. Sammenlign X-endepunktene og Z-høyden i de to `G1`-linjene for hver planflate. Y forblir null fordi hver passering går langs midten av sin flate. Stillingen A 0, B 180 postes som A180.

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

Tverrnoten bytter til T2. Verktøyskiftet starter med `G30`, og en `G30` uten akseord flytter hver akse til den lagrede G30-posisjonen, også A. Derfor oppgir operasjonen indekseringen sin på nytt etter verktøyskiftet:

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

Noten går ned i trinn på 0.010 in til Z0.345, og programmet slutter med Z på toppen av vandringen. Det skriver ingen `G30` og ingen A-bevegelse til slutt. Den siste operasjonen er ved A0, så bordet blir stående ved A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Bevis det i PathPilot-simulatoren

CamCrafts emnesimulering bedømmer ikke dette programmet, så kjør det i en PathPilot-simulator før du kjører det på maskinen. Tormachs PathPilot HUB har en 770MX-simulator.

1. Start en 770MX-simulator. Velg microARC 4 som 4. akse i innstillingene i PathPilot. Tormachs dokumenter for microARC 4 beskriver trinnene.
2. Legg inn T1 og T2 i verktøytabellen, med en lengde for hver.
3. Sett G54 slik at programmet har plass: Z0 er senteret av stangen, og snittene ligger ved omtrent Z0.36.
4. Last inn `first-4axis-part.nc` og kjør det.

Kontroller disse punktene:

- Programmet lastes inn uten feil og kjører til `M30`.
- Det er fem indekseringslinjer, i denne rekkefølgen: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` er linjen før hver indeksering, og Z er på toppen av vandringen når A dreier.
- A dreier bare på sin egen linje. A-posisjonen endres ikke under en `G1`-bevegelse.
- Ved hver A-vinkel følger planflaten X-strekningen og Z-høyden for den flaten.

## På maskinen

Simulatoren viser ikke chucken din, verktøylengdene dine eller retningen bordet ditt dreier. Utfør disse trinnene i rekkefølge:

1. **Kontroller A-retningen.** Kjør `G0 A90` fra A0 i MDI, med verktøyet godt unna. Den siden av stangen som vendte mot deg (forsiden), må komme opp til toppen. Hvis baksiden kommer opp, stopp: Retningen er reversert for denne postprosessoren. Ikke kjør programmet.
2. **Kontroller spennhylsemutteren mot chucken.** A90-planflaten når lengst inn mot chucken. Verktøysenteret der når X-1 ved Z0.357. Kontroller sikkerhetsavstanden til mutteren i den posisjonen med 1.5 in av stangen utenfor bakkene.
3. **Kontroller svingen på toppen av Z.** Jogg Z til topps (`G53 G0 Z0`) og forsikre deg om at verktøyspissen og mutteren går klar av stangen, chucken og bakkene gjennom en hel omdreining av A. Svingkontrollen ved indeksering kjenner bare til emnet og delen.
4. **Kjenn G30-posisjonen din.** Hvert verktøyskift går til den lagrede G30-posisjonen, og A kan dreie der. La den lagrede G30 Z være på toppen av vandringen, og forsikre deg om at verktøyet går klar av delen ved den lagrede A.
5. **Prøvekjør i luft først, uten kontakt med materialet.** Flytt G54 Z opp 1 in og kjør programmet med lav overstyring av mating og hurtiggang, i enkeltblokk. Følg med på hver `G0 A`-linje.
6. **Ta snittet.** Sett deretter G54 Z tilbake og maskiner delen. Hold en hånd på knappen for stans av mating (feed hold). Ved X-0.68 in måler du 0.712 in over A-90- og A90-planflatene. Ved X-0.35 in måler du 0.714 in over A0- og A180-planflatene.

<a id="what-the-post-refuses"></a>

## Hva postprosessoren avviser

`tormach.cps` indekserer A mellom operasjoner. Den poster også en operasjon som dreier A mens den tar snitt (kontinuerlig 4-akset, for eksempel Rotary Parallel): A fortsetter å telle forbi 360, og bevegelsene som dreier A, kjøres i `G93`. Den avviser disse tilfellene ved navn og skriver ingen fil:

| Tilfelle | Avvisningen inneholder |
|---|---|
| A endres inne i én operasjon, men maskinfilen oppgir ingen A-hastighet | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A fortsetter å dreie samme vei forbi A-vandringen (A teller videre, PathPilot nullstiller den ikke) | `A counts on through 360` |
| En tilt som en A om X ikke kan lage (en helling om B eller C) | `the A axis about X cannot reach it` |
| En A-vinkel utenfor vandringen i maskinfilen | `is beyond the A axis travel` |
| En bue i en indeksert operasjon | `arc on an indexed A` ... `the indexed frame posts lines only` |

Kontinuerlig 4-akset utdata for microARC 4 støttes. Fire håndskrevne bevegelsestester i PathPilot-simulatoren bekrefter hvordan styringen oppfører seg. Det postede kontinuerlige programmet trenger fortsatt en kjøring i simulator og en kontroll på maskinvaren. Prøvekjør et kontinuerlig program sakte i luft, uten kontakt med materialet, før du tar snitt med det.

Andre begrensninger for indeksert arbeid i dag:

- Drill godtar ikke tilt, så et hull på en sideflate er ikke en boresyklus. Se [Indeksert arbeid](@/guide/multi-axis/indexed.md).
- Emnesimuleringen bedømmer ikke et tiltet program (over).

## Bilder som skal legges til

Opptak av brukergrensesnittet uten skjerm (headless) er tilgjengelig. Disse bildene til veiledningen må fortsatt tas og kontrolleres:

- Stangen, emneboksen og nullpunktsforflytningen på A-senterlinjen.
- Fanen Heights med **Tilted plane (3+2)** avkrysset for Flat A90.
- De fem verktøybanene med **Paths** slått på.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
