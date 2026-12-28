+++
title = "Ditt første kontinuerlige 4-aksede program"
description = "Sett opp, post og prøvekjør i luft et Rotary Parallel-program på Tormach 770MX og microARC 4, der A-aksen dreier under matingsbevegelsene."
weight = 7
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

Denne veiledningen tar en liten jobb fra start til slutt på en **Tormach 770MX** med roteringsaksebordet **microARC 4**: en Rotary Parallel-passering langs en rundstang. Arbeidet er *kontinuerlig* 4-akset: A-aksen dreier inne i operasjonen, og i noen matingsbevegelser dreier den sammen med X, Y og Z. For *indeksert* arbeid, der A stopper før hvert snitt, se [Din første 4-aksede del](@/guide/getting-started/first-4axis-part.md).

**Prøvekjør dette programmet i luft, uten kontakt med materialet, før du tar snitt i en stang med det.** Veiledningen går gjennom en kjøring i PathPilot-simulatoren og en prøvekjøring i luft uten stang i chucken, og først deretter et snitt. Disse to kjøringene beviser det et kontinuerlig program må bevise først: at styringen leser A-ordene, `G93`-matingene og tilbakegangen til `G94` slik postprosessoren skrev dem.

Stangen fortsetter forbi modellen og inn i bakkene på chucken. Rotary Parallel lar derfor endeflaten på modellen på chuck-siden stå: En passering ned den flaten ville blitt et snitt gjennom stangen. Se [Endeflaten på chuck-siden](#the-chuck-side-end-face).

Det kontinuerlige utdataet fra `tormach.cps` ble skrevet på grunnlag av fire testbevegelser i PathPilot-simulatoren. Ingen komplette programmer er ennå kjørt i simulatoren eller på en maskin.

Du trenger maskinfilen `tormach-770mx-microarc4.mch` og postprosessoren `tormach.cps`. Begge følger med CamCraft, som maskinen `Tormach 770MX + microARC 4` og postprosessoren `Tormach PathPilot`.

Tilhørende filer i repositoriet:

- `examples/first-continuous-4axis-part.camproj`: det ferdige prosjektet.
- `examples/models/first-continuous-4axis-part.obj`: modellen.
- `examples/first-continuous-4axis-part.nc`: programmet som prosjektet poster. Hvert G-kodeutdrag på denne siden er kopiert fra denne filen.

Åpne prosjektet i appen med **Open**, eller post det fra [kommandolinjen](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Gjennomgangen setter chucken på venstre side av maskinbordet. For en roteringsakse på høyre side, se [En roteringsakse på høyre side av maskinbordet](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Jobben og hvordan stangen holdes

Emnet er en rundstang på 3/4 in i microARC 4-chucken, med 2 in utenfor bakkene. Modellen er en enkel sylinder, 0.680 in i diameter og 1.25 in lang, ved den frie enden av stangen. Én operasjon, en Rotary Parallel-passering med en 1/8 in endefres av typen kulefres, finbearbeider modellen.

![Side- og enderiss av stangen i chucken: G54 X0 ved den frie endeflaten, Y0 og Z0 på A-senterlinjen, og modellen som et stiplet omriss.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Stangaksen er X-aksen, fordi microARC 4 dreier om X. Nullpunktsforflytningen G54 er ved den frie enden av stangen, på A-senterlinjen.

## Maskin, postprosessor og enhet

1. **Monter maskinen.** Klikk på raden **Machine** i trepanelet (browser) i appen. Velg `Tormach 770MX + microARC 4` i listen **Library**.
2. **Velg postprosessoren.** Klikk på raden **Post** i prosjekttreet i appen og velg `Tormach PathPilot` i listen.
3. **Velg enhet.** På den samme siden velger du **Inches** i raden **Program units**. Dette programmet starter med `G20`.

Maskinfilen oppgir fire ting om A-aksen. Sammenlign hver av dem med maskinen din før du stoler på et program:

| I maskinfilen | Verdi | Hva som bruker den |
|---|---|---|
| A-roteringsakse om X | `axis` 1, 0, 0 | Operasjonens tilpassede akse må ligge på denne linjen. Bokstaven som postes, er A. |
| A-vandring | Ikke oppgitt | Filen som følger med, tillater kontinuerlig A-telling. Den gir verken kontrollen av maskinen eller postprosessoren noen grense for A-posisjonen. |
| `nose_to_axis` | 10.6 (tommer) | [Svingkontrollen ved indeksering](@/guide/multi-axis/checks.md). Det er katalogavstanden fra spindelnesen til A-senterlinjen på toppen av Z. |
| A `max_normal_speed` | 360 (grader per minutt) | Postprosessoren holder hver dreiing av A til denne hastigheten. En maskinfil uten A-hastighet avvises. |

A-hastigheten på 360 grader per minutt er hastigheten PathPilot-simulatoren kjørte i testbevegelsene. Det er ikke et tall fra Tormach. A-vandringen er ikke oppgitt verken i filen som følger med, eller i dette eksempelprosjektet. Dette verifiserer ikke innstillingene i PathPilot eller maskinens kabler og fiksturer. Hvis maskinen din har andre verdier, rediger en kopi av maskinfilen: se [Maskintyper](@/guide/check-and-post/machines.md).

## Modell, emne og nullpunktsforflytning

1. **Importer modellen.** Velg **File** > **Import model…** og velg `examples/models/first-continuous-4axis-part.obj`. En OBJ-fil har ingen enhet, og CamCraft leser tallene i den som millimeter. Modellens akse er X-aksen. Den frie enden ligger i X 0, og aksen går gjennom Y 0, Z 0.
2. **Definer emnet.** Åpne menyen til gruppen **Setup** (klikk på navnet under knappene) og velg {{ <icon name="tree-stock" /> }} **Stock**. Velg **Box** og **Fixed size**. Skriv inn **Length (X)** 2, **Width (Y)** 0.75 og **Height (Z)** 0.75, deretter, under **Position and rotation**, **X center** -1, **Y center** 0 og **Z bottom** -0.375. Hver verdi tas i bruk når du går ut av feltet. Boksen er de 2 in av stangen som stikker ut av bakkene. Et Cylinder-emne står alltid langs Z, så det kan ikke være en stang langs X.
3. **Kontroller nullpunktsforflytningen.** Klikk {{ <icon name="tree-wcs" /> }} **Origin**. La **X origin**, **Y origin** og **Z origin** stå på 0.

Du forteller ikke CamCraft hvor roteringsaksen er. En operasjon for roteringsakse finner omdreiningsaksen ved tilpasning til modellen, og den aksen må ligge på linjen til maskinens A-akse. Postprosessoren dreier deretter hvert punkt rundt nullpunktsforflytningen. Derfor må G54 Y0 og Z0 ligge på linjen som bordet dreier rundt. På maskinen:

- Sett G54 X0 på endeflaten i den frie enden av stangen.
- Finn A-senterlinjen i Y: mål med måleur på de to sidene av en rund stang i chucken, og ta midtpunktet. Sett G54 Y0 der.
- Finn A-senterlinjen i Z: berør toppen av stangen og trekk fra radiusen, 0.375 in. Sett G54 Z0 der. Z0 er sentrum av stangen, ikke toppen.
- Kontroller den: drei A 180 grader og mål stangen med måleuret igjen. Hvis de to avlesningene er forskjellige, går ikke stangen uten kast i chucken, og halvparten av differansen er feilen i senterlinjen din.
- Sett A til 0 der du vil ha det. Denne jobben har ingen detalj som krever en bestemt vinkel, men programmets første A-bevegelse er absolutt.

## Verktøyet

Bruk en 1/8 in kulefres (endefres med kuleformet ende). Den avrundede spissen følger de radiale kontaktpunktene i passeringen. Rotary Parallel planlegger også med en flat endefres eller et verktøy med hjørneradius, men et slikt program kan ikke postprosesseres ennå: emnet som det etterlater, blir ikke målt. For en del som du vil ta snitt i, bruker du kulefresen.

Klikk {{ <icon name="tools" /> }} **Tools**, deretter **New...** og **New tool…**. Sett **Type** til **Ball nose** og skriv inn disse verdiene:

| Felt | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Mating (in/min) | 8 |

Velg **Add tool**. Turtallet og matehastighetene i dette prosjektet er eksempelets tall. De er ikke en anbefaling for din maskin, ditt verktøy eller ditt materiale.

Skjærlengden er større enn radiusen til stangen, 0.375 in, fordi verktøyet går ned den frie endeflaten til A-senterlinjen. Se [Kontroller det](#check-it).

## Operasjonen

Legg til en {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** fra gruppen **Multi-axis** på båndet. Sett **Tool** for den til `BN 1/8`, kulefresen (endefresen med kuleformet ende), og **Source** til modellen, `first-continuous-4axis-part`. Klikk **Rename**, skriv inn `Journal` og velg **Apply name**. Sett deretter disse verdiene:

| Fane | Innstilling | Verdi |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (slå av **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | på |

Klikk på {{ <icon name="act-generate" /> }} **Generate**.

Disse punktene forklarer tallene:

- **Sikkerhetshøyden er en radius.** Rotary Parallel leser **Clearance Z** som en avstand fra stangens akse. 0.875 in er 1/2 in utenfor overflaten på stangen. Verktøyet går ut til denne radiusen før A dreier mellom to passeringer.
- **Topp og bunn beholder hele stangen.** **Bottom Z** er det laveste punktet der verktøyet berører stangen slik den ligger. Ved -0.375 går passeringene hele veien rundt stangen. En Bottom Z over aksen begrenser snittet til den øvre buen av stangen.
- **Toleransen og sideforskyvningen mellom passeringene er grove.** De holder programmet kort (2871 linjer) for en første kjøring. De gir ikke en god overflate.

Disse punktene viser hvordan de andre kontinuerlige operasjonene skiller seg ut:

- **Rotary Contour** tar ringformede snitt rundt en stang som står på aksen sin. Den avviser en stang som ligger langs X, og henviser til Rotary Parallel.
- **Rotary Offset** grovbearbeider i ringer rundt stangen. Hvert nivå med snitt krever to omdreininger av A. Maskinfilen som følger med, tillater nå kontinuerlig A-telling, så den tidligere avvisningen for vandringen -360..360 gjelder ikke lenger. Denne veiledningen bruker Rotary Parallel til finbearbeidingspasseringen. Ingen maskinkjøring med Rotary Offset er dokumentert her.
- Ingen operasjon vikler en tegning (tekst eller et notmønster) rundt en sylinder. Se [Kontinuerlig 4-akse](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Kontroller det

Klikk {{ <icon name="act-show-paths" /> }} **Paths** og se på verktøybanen. Bildet nedenfor viser hver bevegelse i det postprosesserte programmet, med X langs stangen og A-vinkelen oppover på siden.

![Hver bevegelse i programmet, rullet ut: matingspasseringer som går langs stangen ved én A-vinkel, dreier A tvers over den frie endeflaten og går tilbake ved en annen vinkel, med hurtigbevegelser i enden på chucksiden.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Matingsbevegelsene danner passeringer langs stangen. En passering går langs stangen ved én A-vinkel. I den frie enden går den forbi enden av modellen, dreier A tvers over endeflaten og går tilbake ved en annen vinkel. I enden på chucksiden stopper verktøyet ved X-1.25, går ut til sikkerhetsradiusen, dreier A der med hurtigbevegelser i små steg og går inn igjen.

**Den frie endeflaten.** I den frie enden går passeringene 1/16 in (verktøyradiusen) forbi modellen, og der går verktøyet ned endeflaten til A-senterlinjen: programmet har matingsbevegelser ved X0.0625 med Z under 0. Her er det bare luft, fordi emnet slutter ved X0.

<a id="the-chuck-side-end-face"></a>

### Endeflaten på chucksiden

I chuckenden fortsetter emnet 3/4 in forbi modellen, inn i bakkene. En passering ned den endeflaten ville blitt et spor med bredde 1/8 in fra overflaten på stangen til sentrum, og delen ville løsnet fra stangen. Rotary Parallel leser emnet og lar den endeflaten stå. Programmet har ingen matingsbevegelse forbi X-1.25, og ved X-1.25 blir verktøyet stående ved modellens radius. Operasjonen sier fra om dette i en merknad, i millimeter:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Regelen er denne. Der emnet fortsetter forbi en ende av modellen med mer enn én verktøydiameter, går ikke sentrum av kulen forbi den enden av modellen. Halve kulen går forbi den, og der går snittet ikke dypere enn overflaten på modellen. Der emnet slutter sammen med modellen, eller fortsetter med én verktøydiameter eller mindre, går snittet i endeflaten til senterlinjen, slik som i den frie enden.

Operasjonen har en merknad til. Den sier at passeringene går hele veien rundt stangen, så maskinen må dreie delen gjennom en hel omdreining av A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft kjenner bare til emnet som du definerer. Gjør emnet like langt som stangen som stikker ut av bakkene. Hvis emnet slutter der modellen slutter, leser CamCraft tomrom der, og programmet tar et snitt tvers gjennom stangen.

Når du postprosesserer, kjører CamCraft også disse kontrollene:

- **Maskinkontrollen.** Hvis en maskinfil oppgir A-vandring, må hver A-vinkel ligge innenfor den vandringen. Filen som følger med, og dette eksempelet oppgir ingen A-vandring, så denne kontrollen gir ingen grense for A-posisjonen.
- **Den radiale kontrollen.** Fresen kontrolleres mot modellen for utilsiktede innskjæringer når operasjonen genereres.

Emnevisningen kan vise materialfjerning mens delen dreier. Emnevurderingen bedømmer ikke et program for roteringsakse. Et bilde fra {{ <icon name="act-simulate" /> }} **Simulate** er ikke en kontroll av utilsiktede innskjæringer. **Deviate** og resultatet fra postprosesseringen melder at emnet ikke ble bedømt. Resultatet fra postprosesseringen begynner slik:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Dette er en melding om at emnet ikke ble bedømt. Det betyr ikke at det er godkjent. Programmet blir likevel postprosessert. Se [Kontroller](@/guide/multi-axis/checks.md).

## Postprosesser programmet

Klikk {{ <icon name="act-post" /> }} **Post** og lagre `first-continuous-4axis-part.nc`. Programmet starter slik et indeksert program gjør: Z går til toppen av vandringen, og A går til sin første vinkel på en egen linje.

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

Etter den første A-bevegelsen er Z avstanden fra A-senterlinjen. Den første passeringen ligger på Z0.3399, radiusen til modellen. En bevegelse som ikke dreier A, er en vanlig `G94`-bevegelse: F-ordet for den er i tommer per minutt.

### En bevegelse som dreier A sammen med X, Y og Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprosessoren skriver `G93` på den første matingsbevegelsen som dreier A sammen med X, Y eller Z. `G93` er invers tidsmating: F-ordet er ikke en hastighet. Det er 1 delt på bevegelsens tid i minutter, og hver `G93`-linje har sitt eget F-ord.

- `F7.347` er 1/7.347 minutt, omtrent 8.2 sekunder, for en bevegelse på 1.089 in. Det er operasjonens matehastighet på 8 in/min.
- En kort bevegelse har et stort F-ord. `F812.641` er en bevegelse på 0.07 sekund. Et stort F-ord i `G93` er ikke en høy hastighet.

Postprosessoren bruker `G93` på grunn av det PathPilot-simulatoren gjorde med den andre modusen. I `G94` tok `G1 X4 A180 F20` 12 sekunder: styringen brukte F bare på X-, Y- og Z-avstanden, og A fulgte med på samme tid (Hub-avlesning 2). En bevegelse med liten X-, Y- og Z-avstand og stor A-dreining ville da kjøre A så fort som den korte avstanden tillater. Med `G93` angir postprosessoren tiden for hver bevegelse. Simulatoren godtok `G93` og kjørte `G93 G1 X4 A180 F5` på 12 sekunder, som er 1/5 minutt (Hub-avlesning 3).

### Grensen for A-hastigheten, og en bevegelse som bare dreier A

Postprosessoren gir hver bevegelse den lengste av to tider: tiden det tar for verktøyet å gå langs banen sin med operasjonens matehastighet, og tiden det tar for A å dreie med A-hastigheten i maskinfilen. Den øvre grensen for banelengden tar med den krumme banen i forhold til delen mellom de avrundede XYZ- og A-ordene. Avrunding gjør en bevegelse langsommere, ikke raskere.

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

- Disse bevegelsene er på den frie endeflaten, der banen er kort og A-dreiningen er stor. A-hastigheten bestemmer tiden: fra A186.086 til A183.75 er det 2.336 grader, og 2.336 x 154.109 er 360 grader per minutt.
- `G94` står på en egen linje foran en bevegelse som ikke er en `G93`-mating.
- `G1 A182.334 F360` dreier bare A. Den forblir i `G94`, og F-ordet er i grader per minutt: i simulatoren tok `G1 A180 F360` 30 sekunder (Hub-avlesning 4).
- `G93` står på den neste bevegelsen som dreier A sammen med X, Y eller Z.

### A teller videre

Det samme utdraget går gjennom 180 grader: A182.334, A180, A178.582. Postprosessoren skriver ikke A-177.666 for vinkelen før 180. I simulatoren dreide bevegelsen `G1 A10 F360` fra A350 A tilbake gjennom 340 grader og stoppet på 10 (Hub-avlesning 1): PathPilot leser A som et vanlig antall grader. Den starter ikke på nytt ved 360, og den tar ikke den korteste veien. Derfor er hvert A-ord den vinkelen som ligger nærmest den forrige, og tellingen fortsetter forbi 180 og forbi 360.

![A-ordet på hver linje i programmet: det holder seg mellom -85.741 og 265.687 grader; diagrammets skala er ikke en maskingrense, og linjene i G93 er markert nedenfor.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

I dette programmet holder A seg mellom -85.741 og 265.687 grader. Et program som dreier forbi en grense i en egendefinert maskinfil, blir avvist. Den medfølgende filen har ingen slik A-grense. Postprosessoren skriver ingen tilbakevikling (unwind) inne i en operasjon.

### Slutten av operasjonen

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

`G94` kommer tilbake før den siste hurtiggangen, så ingen operasjon slutter i `G93`. Programmet slutter med Z øverst i vandringen og A på sin siste vinkel, 265.686. Den neste operasjonen i et lengre program løfter Z og angir sin egen første A mellom -180 og 180.

<a id="what-the-post-refuses"></a>

## Hva postprosessoren avviser

`tormach.cps` avviser disse tilfellene med en melding som navngir tilfellet, og skriver ingen fil:

| Tilfelle | Avvisningen inneholder |
|---|---|
| A endres inne i én operasjon, men maskinfilen oppgir ingen A-hastighet | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A dreier forbi A-vandringen som er angitt i en egendefinert maskinfil | `A counts on through 360 (PathPilot does not roll A over)` |
| En bue, en fast syklus eller en touch-probe-bevegelse som ville dreie A | `the post writes a turning A on straight G0 / G1 moves only` |
| En bevegelse som dreier A fra et startpunkt som postprosessoren ikke kjenner | `its path and time cannot be judged` |
| En bevegelse som dreier A og ikke kan deles fint nok opp til å holde seg på banen sin | `still bows` |
| En tilt som en A om X ikke kan lage (en helling om B eller C) | `the A axis about X cannot reach it` |

Den nest siste raden handler om banen mellom to punkter. Maskinen beveger X, Y og Z i en rett linje mens A dreier, så verktøyet går ikke rett over delen. Postprosessoren deler hver slik bevegelse opp i kortere bevegelser til feilen er mindre enn 0.0002 in. Derfor har programmet mange korte `G93`-linjer.

En avvisning er ikke en feil i prosjektet ditt. Den sier at postprosessoren ikke kan skrive et sikkert program for tilfellet. Se [Slik leser du en avvisning](@/guide/reference/refusals.md).

## Bevis det i PathPilot-simulatoren

Kjør programmet i en PathPilot-simulator før du kjører det på maskinen. Tormachs PathPilot HUB har en 770MX-simulator.

1. Start en 770MX-simulator. Slå på den 4. aksen i innstillingene til PathPilot. De fire testbevegelsene ble kjørt med PathPilot v2.14.4 og typen `4" 4th Axis` for den 4. aksen. Tormachs dokumenter for microARC 4 gir trinnene for maskinen.
2. Legg inn T1 i verktøytabellen, med en lengde.
3. Sett G54 slik at programmet har plass: Z0 er senterlinjen til A, og verktøyet går fra Z0.875 ned til litt under Z0.
4. Last inn `first-continuous-4axis-part.nc` og kjør den.

Kontroller disse punktene. For å rapportere et resultat, opprett en ny sak (issue) med CamCraft- og PathPilot-versjonene, programmet som ble brukt, og det du observerte:

- Programmet lastes inn uten feil på en `G93`- eller `G94`-linje, og kjører til `M30`.
- På linje 2686 er A-posisjonen 180. På linjene før den er A 183.75 og 182.334. På de neste linjene går den ned til 178.582 og 176.25. Den går ikke gjennom 0.
- A-posisjonen holder seg mellom -85.741 og 265.687.
- Linje 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, tar omtrent 8 sekunder.
- Etter programmet står styringen i `G94`.

## På maskinen: enkeltblokk, deretter en prøvekjøring i luft

Simulatoren viser ikke chucken din, verktøylengden din eller retningen bordet ditt dreier. Sett nullpunktsforflytningen med stangen i chucken, som ovenfor. Ta deretter ut stangen, og utfør disse trinnene i rekkefølge.

1. **Kontroller A-retningen.** Sett en stang eller en peker i chucken bare for dette trinnet. Kjør `G0 A90` fra A0 i MDI, med verktøyet i god avstand fra chucken og stangen eller pekeren. Siden som vendte mot deg (forsiden), må komme opp til toppen. Hvis baksiden kommer opp, stopp: retningen er reversert for denne postprosessoren. Ikke kjør programmet.
2. **Tøm chucken.** Programmet går til X-1.25, og bakkene er på X-2. Forsikre deg om at spennhylsemutteren går klar av chuckhuset og bakkene ved den X-posisjonen med verktøyet på stangens radius.
3. **Kjenn G30-posisjonen din.** Verktøyskiftet går til den lagrede G30-posisjonen, og A kan dreie der. Hold den lagrede G30 Z øverst i vandringen.
4. **Kjør starten i enkeltblokk.** Still overstyringene for mating og hurtiggang lavt. Gå trinnvis gjennom linjene til den første `G93`-linjen (linje 255). Se etter at `G53 G0 Z0` løfter Z før `G0 A44.604`, og at hver hurtiggang mellom to passeringer er på Z0.875.
5. **Prøvekjør hele programmet i luft, uten kontakt med materialet.** Hold chucken tom og overstyringene lavt, med en hånd på feed hold (stopp av matingen). Se at A-posisjonen går gjennom 180 nær linje 2686 uten et hopp.
6. **Ta snitt bare etter en vellykket prøvekjøring i luft.** Hvis ett av trinnene ovenfor ikke var som beskrevet, stopp: ikke sett en stang i chucken for dette programmet.

Hvis hvert trinn er som beskrevet, leser maskinen din kontinuerlig A, `G93` og `G94` slik postprosessoren skriver dem. Registrer PathPilot-versjonen og resultatet i en ny sak (issue), med CamCraft-versjonen og programmet som ble brukt.

## Før du tar snitt i stangen

Programmet lar endeflaten på chucksiden stå, så snittet går ikke gjennom stangen. Det er ennå ikke tatt snitt på en maskin med noe komplett kontinuerlig program. Disse punktene er fortsatt ditt ansvar:

- Emnet i prosjektet må være stangen som sitter i chucken: 3/4 in i tverrmål, 2 in ut fra bakkene, med den frie enden på G54 X0. Med en lengre eller tykkere stang, endre emnet og generer på nytt.
- Passeringen tar 0.035 in av stangens radius i ett snitt. En passering som starter på X-1.25, starter med et innstikk i ytterhuden på stangen.
- Turtallet og matehastighetene er tallene fra eksempelet. De er ikke en anbefaling.
- Kjør det første snittet med lave overstyringer og en hånd på feed hold (stopp av matingen).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
