+++
title = "Dit første kontinuerte 4-akse-program"
description = "Opsæt, post og prøvekør i luften et Rotary Parallel-program på Tormach 770MX og microARC 4, hvor A-aksen drejer under tilspændingsbevægelserne."
weight = 7
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

Denne vejledning tager en lille opgave fra start til slut på en **Tormach 770MX** med et **microARC 4**-drejeaksebord: et Rotary Parallel-gennemløb langs en rund stang. Bearbejdningen er *kontinuert* 4-akse: A-aksen drejer inde i operationen, og i nogle tilspændingsbevægelser drejer den sammen med X, Y og Z. For *indekseret* bearbejdning, hvor A stopper før hvert snit, se [Din første 4-akse-maskindel](@/guide/getting-started/first-4axis-part.md).

**Prøvekør dette program i luften, før du tager snit i en stang med det.** Vejledningen går gennem en kørsel i PathPilot-simulatoren og en prøvekørsel i luften uden stang i centrerpatronen, og først derefter et snit. Disse to kørsler beviser det, et kontinuert program først skal bevise: at styringen læser A-ordene, `G93`-tilspændingerne og tilbagevenden til `G94`, sådan som postprocessoren har skrevet dem.

Stangen fortsætter forbi modellen ind i centrerpatronens bakker. Rotary Parallel lader derfor modellens endeflade mod centrerpatronen være: et gennemløb ned ad den flade ville være et snit, der skærer stangen over. Se [Endefladen mod centrerpatronen](#the-chuck-side-end-face).

Det kontinuerte output fra `tormach.cps` er skrevet ud fra fire testbevægelser i PathPilot-simulatoren. Intet komplet program er endnu blevet kørt i simulatoren eller på en maskine.

Du skal bruge maskinfilen `tormach-770mx-microarc4.mch` og postprocessoren `tormach.cps`. Begge følger med CamCraft, som maskinen `Tormach 770MX + microARC 4` og postprocessoren `Tormach PathPilot`.

Tilhørende filer i repositoriet:

- `examples/first-continuous-4axis-part.camproj`: det færdige projekt.
- `examples/models/first-continuous-4axis-part.obj`: modellen.
- `examples/first-continuous-4axis-part.nc`: det program, som projektet poster. Hvert G-kodeuddrag på denne side er kopieret fra denne fil.

Åbn projektet i appen med **Open**, eller postprocesser det fra [kommandolinjen](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Gennemgangen placerer centrerpatronen i venstre side af bordet. For en drejeakse i højre side, se [En drejeakse i højre side af bordet](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Opgaven, og hvordan stangen holdes

Råemnet er en 3/4 in rund stang i microARC 4-centrerpatronen med 2 in ude af bakkerne. Modellen er en simpel cylinder, 0.680 in i diameter og 1.25 in lang, ved den frie ende af stangen. Én operation, et Rotary Parallel-gennemløb med en 1/8 in kuglefræser (skaftfræser med kugleende), færdigbearbejder modellen.

![Stangen i centrerpatronen set fra siden og fra enden: G54 X0 på den frie endeflade, Y0 og Z0 på A-centerlinjen og modellen som en stiplet kontur.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Stangens akse er X-aksen, fordi microARC 4 drejer om X. Nulpunktforskydningen G54 ligger ved den frie ende af stangen, på A-centerlinjen.

## Maskine, postprocessor og enhed

1. **Monter maskinen.** Klik på rækken **Machine** i browseren. Vælg `Tormach 770MX + microARC 4` på listen **Library**.
2. **Vælg postprocessoren.** Klik på rækken **Post** i browseren, og vælg `Tormach PathPilot` på listen.
3. **Indstil enheden.** På samme side skal du i rækken **Program units** vælge **Inches**. Dette program begynder med `G20`.

Maskinfilen angiver fire ting om A-aksen. Sammenlign hver af dem med din maskine, før du stoler på et program:

| I maskinfilen | Værdi | Hvad der bruger den |
|---|---|---|
| A-drejeakse om X | `axis` 1, 0, 0 | Operationens tilpassede akse skal ligge på denne linje. Det postede bogstav er A. |
| A-vandring | Ikke angivet | Den medfølgende fil tillader, at A tæller kontinuert. Den giver ingen grænse for A-positionen til maskinkontrollen eller postprocessoren. |
| `nose_to_axis` | 10.6 (tommer) | [Kontrollen af svinget ved indeksering](@/guide/multi-axis/checks.md). Det er katalogafstanden fra spindelnæsen til A-centerlinjen øverst i Z. |
| A `max_normal_speed` | 360 (grader pr. minut) | Postprocessoren holder hver drejning af A på højst denne hastighed. En maskinfil uden A-hastighed afvises. |

A-hastigheden på 360 grader pr. minut er den hastighed, PathPilot-simulatoren kørte med i testbevægelserne. Det er ikke et tal fra Tormach. A-vandringen er ikke angivet, hverken i den medfølgende fil eller i dette eksempelprojekt. Dette verificerer ikke PathPilots indstillinger eller maskinens kabler og emneholdere. Hvis din maskine har andre værdier, så redigér en kopi af maskinfilen: se [Maskintyper](@/guide/check-and-post/machines.md).

## Model, råemne og nulpunktforskydning

1. **Importér modellen.** Vælg **File** > **Import model…**, og vælg `examples/models/first-continuous-4axis-part.obj`. En OBJ-fil har ingen enhed, og CamCraft læser dens tal som millimeter. Modellens akse er X-aksen. Dens frie ende er ved X 0, og aksen går gennem Y 0, Z 0.
2. **Indstil råemnet.** Åbn menuen for gruppen **Setup** (klik på dens navn under knapperne), og vælg {{ <icon name="tree-stock" /> }} **Stock**. Vælg **Box** og **Fixed size**. Indtast **Length (X)** 2, **Width (Y)** 0.75 og **Height (Z)** 0.75 og derefter, under **Position and rotation**, **X center** -1, **Y center** 0 og **Z bottom** -0.375. Hver værdi anvendes, når du forlader dens felt. Kassen er de 2 in af stangen, der stikker ud af bakkerne. Et råemne af typen Cylinder står altid langs Z, så det kan ikke være en stang langs X.
3. **Kontrollér nulpunktforskydningen.** Klik på {{ <icon name="tree-wcs" /> }} **Origin** (nulpunkt). Behold **X origin**, **Y origin** og **Z origin** på 0.

Du fortæller ikke CamCraft, hvor drejeaksen er. En drejeakseoperation bestemmer omdrejningsaksen ud fra modellen, og den akse skal ligge på linjen for maskinens A-akse. Postprocessoren drejer derefter hvert punkt omkring nulpunktforskydningen. Derfor skal G54 Y0 og Z0 ligge på den linje, som bordet drejer om. På maskinen:

- Sæt G54 X0 ved stangens frie endeflade.
- Find A-centerlinjen i Y: mål med måleur på de to sider af en rund stang i centrerpatronen, og tag midten. Sæt G54 Y0 dér.
- Find A-centerlinjen i Z: berør toppen af stangen, og træk dens radius, 0.375 in, fra. Sæt G54 Z0 dér. Z0 er stangens centrum, ikke dens top.
- Kontrollér det: drej A 180 grader, og mål stangen med måleuret igen. Hvis de to aflæsninger er forskellige, løber stangen ikke centrisk i centrerpatronen, og halvdelen af forskellen er fejlen på din centerlinje.
- Sæt A til 0, hvor du vil have det. Dette job har ingen feature, der kræver en bestemt vinkel, men programmets første A-bevægelse er absolut.

## Værktøjet

Brug en 1/8 in skaftfræser af typen kuglefræser. Dens afrundede spids følger gennemløbets radiale kontaktpunkter. Rotary Parallel planlægger også med en plan skaftfræser eller et værktøj med hjørneradius, men et sådant program kan endnu ikke postprocesseres: det materiale, det efterlader, bliver ikke målt. Til en maskindel, som du vil tage snit i, skal du bruge kuglefræseren.

Klik på {{ <icon name="tools" /> }} **Tools**, derefter på **New...** og **New tool…**. Indstil **Type** til **Ball nose**, og indtast disse værdier:

| Felt | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Tilspænding (in/min) | 8 |

Vælg **Add tool**. Hastigheden og tilspændingerne i dette projekt er eksemplets tal. De er ikke en anbefaling til din maskine, dit værktøj eller dit materiale.

Værktøjets spånspor er længere end stangens radius, 0.375 in, fordi værktøjet går ned ad den frie endeflade til A-centerlinjen. Se [Kontrollér det](#check-it).

## Operationen

Tilføj en {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** fra båndets gruppe **Multi-axis**. Indstil dens **Tool** til `BN 1/8`, skaftfræseren af typen kuglefræser, og dens **Source** til modellen, `first-continuous-4axis-part`. Klik på **Rename**, skriv `Journal`, og vælg **Apply name**. Indstil derefter disse værdier:

| Fane | Indstilling | Værdi |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (slå **Auto** fra) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | til |

Klik på {{ <icon name="act-generate" /> }} **Generate**.

Disse punkter forklarer tallene:

- **Sikkerhedsafstanden er en radius.** Rotary Parallel læser **Clearance Z** som en afstand fra stangens akse. 0.875 in er 1/2 in uden for stangens yderside. Værktøjet kører ud til denne radius, før A drejer mellem to gennemløb.
- **Top og bund omfatter hele stangen.** **Bottom Z** er det laveste punkt, hvor værktøjet berører stangen, som den ligger. Ved -0.375 går gennemløbene hele vejen rundt om stangen. En Bottom Z over aksen begrænser snittet til den øverste bue af stangen.
- **Tolerancen og den sideværts fremrykning er grove.** De holder programmet kort (2871 linjer) til en første kørsel. De giver ikke en god overflade.

Disse punkter kendetegner de andre kontinuerte operationer:

- **Rotary Contour** tager snit i ringe omkring en stang, der står på sin akse. Den afviser en stang, der ligger langs X, og henviser til Rotary Parallel.
- **Rotary Offset** skrubber i ringe rundt om stangen. Hvert niveau, der tager et snit, kræver to omdrejninger af A. Den medfølgende maskinfil tillader nu fortløbende A-tællinger, så den tidligere afvisning på grund af vandringen -360..360 gælder ikke længere. Denne vejledning bruger Rotary Parallel til sit færdigbearbejdningsgennemløb. Der er ikke her dokumenteret nogen kørsel på maskine med Rotary Offset.
- Ingen operation vikler en tegning (tekst eller et mønster af noter) rundt om en cylinder. Se [Kontinuert 4-akset](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Kontrollér det

Klik på {{ <icon name="act-show-paths" /> }} **Paths**, og se på værktøjsbanen. Billedet nedenfor viser hver bevægelse i det postprocesserede program, med X langs stangen og A-vinklen op ad siden.

![Hver bevægelse i programmet, rullet ud: gennemløb med tilspænding, der løber langs stangen ved én A-vinkel, drejer A hen over den frie endeflade og løber tilbage ved en anden vinkel, med ilgang i enden ved centrerpatronen.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Tilspændingsbevægelserne laver gennemløb langs stangen. Et gennemløb løber langs stangen ved én A-vinkel. I den frie ende går det forbi enden af modellen, drejer A hen over endefladen og løber tilbage ved en anden vinkel. I enden ved centrerpatronen stopper værktøjet ved X-1.25, kører ud til radius for sikkerhedsafstanden, drejer dér A med ilgang i små trin og kører ind igen.

**Den frie endeflade.** I den frie ende går gennemløbene 1/16 in (værktøjsradius) forbi modellen, og dér går værktøjet ned ad endefladen til A-centerlinjen: programmet har tilspændingsbevægelser ved X0.0625 med Z under 0. Her er der luft, fordi materialet slutter ved X0.

<a id="the-chuck-side-end-face"></a>

### Endefladen ved centrerpatronen

I enden ved centrerpatronen fortsætter materialet 3/4 in forbi modellen, ind i bakkerne. Et gennemløb ned ad den endeflade ville blive en 1/8 in bred not fra stangens yderside til dens centrum, og maskindelen ville falde af stangen. Rotary Parallel læser materialet og lader den endeflade være. Programmet har ingen tilspændingsbevægelse forbi X-1.25, og ved X-1.25 bliver værktøjet ved modellens radius. Operationen oplyser dette i en note, i millimeter:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Reglen er denne. Hvor materialet fortsætter mere end én værktøjsdiameter forbi en ende af modellen, går kuglens centrum ikke forbi den ende af modellen. Halvdelen af kuglen går forbi den, og dér tager den ikke et dybere snit end til modellens overflade. Hvor materialet slutter sammen med modellen eller fortsætter én værktøjsdiameter eller mindre, tages snittet på endefladen helt til centerlinjen som i den frie ende.

Operationen har en anden note. Den siger, at gennemløbene går hele vejen rundt om stangen, så maskinen skal dreje maskindelen en hel omdrejning på A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft kender kun det materiale, du indstiller. Gør materialet lige så langt som den del af stangen, der stikker ud af bakkerne. Hvis materialet slutter, hvor modellen slutter, læser CamCraft luft dér, og programmet lægger et snit tværs gennem stangen.

Når du postprocesserer, udfører CamCraft også disse kontroller:

- **Maskinkontrollen.** Hvis en maskinfil angiver vandring for A, skal hver A-vinkel ligge inden for den vandring. Den medfølgende fil og dette eksempel angiver ingen A-vandring, så denne kontrol giver ingen grænse for A-positionen.
- **Den radiale kontrol.** Fræseren kontrolleres mod modellen for utilsigtede indskæringer, når operationen genereres.

Materialevisningen kan vise fjernelse af materiale, mens maskindelen drejer. Materialevurderingen bedømmer ikke et drejeakseprogram. Et billede fra {{ <icon name="act-simulate" /> }} **Simulate** er ikke en kontrol for utilsigtede indskæringer. **Deviate** og postresultatet rapporterer, at materialet ikke blev vurderet. Postresultatet starter:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Dette er en oplysning om, at materialet ikke blev vurderet. Det er ikke en godkendelse. Programmet postprocesseres stadig. Se [Kontroller](@/guide/multi-axis/checks.md).

## Postprocessér programmet

Klik på {{ <icon name="act-post" /> }} **Post**, og gem `first-continuous-4axis-part.nc`. Programmet starter, som et indekseret program gør: Z kører til toppen af vandringen, og A kører til sin første vinkel på sin egen linje.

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

Efter den første A-bevægelse er Z afstanden fra A-centerlinjen. Det første gennemløb er ved Z0.3399, modellens radius. En bevægelse, der ikke drejer A, er en almindelig `G94`-bevægelse: dens F-ord er tommer pr. minut.

### En bevægelse, der drejer A sammen med X, Y og Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprocessoren skriver `G93` ved den første tilspændingsbevægelse, der drejer A sammen med X, Y eller Z. `G93` er invers tidstilspænding: F-ordet er ikke en hastighed. Det er 1 divideret med bevægelsens tid i minutter, og hver `G93`-linje har sit eget F-ord.

- `F7.347` er 1/7.347 minut, cirka 8.2 sekunder, for en bevægelse på 1.089 in. Det er operationens tilspænding på 8 in/min.
- En kort bevægelse har et stort F-ord. `F812.641` er en bevægelse på 0.07 sekund. Et stort F-ord i `G93` er ikke en høj hastighed.

Postprocessoren bruger `G93` på grund af det, PathPilot-simulatoren gjorde i den anden tilstand. I `G94` tog `G1 X4 A180 F20` 12 sekunder: styringen anvendte kun F på afstanden i X, Y, Z, og A fulgte med på den samme tid (Hub-aflæsning 2). En bevægelse med en lille afstand i X, Y, Z og en stor A-drejning ville så køre A så hurtigt, som den korte afstand tillader. Med `G93` angiver postprocessoren tiden for hver bevægelse. Simulatoren accepterede `G93` og kørte `G93 G1 X4 A180 F5` på 12 sekunder, hvilket er 1/5 minut (Hub-aflæsning 3).

### Loftet for A-hastigheden og en bevægelse, der kun drejer A

Postprocessoren giver hver bevægelse den længste af to tider: tiden, det tager værktøjet at køre langs sin bane med operationens tilspænding, og tiden, det tager A at dreje med maskinfilens A-hastighed. Grænsen for banelængden omfatter den krumme bane i forhold til maskindelen mellem de afrundede XYZ- og A-ord. Afrunding gør en bevægelse langsommere, ikke hurtigere.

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

- Disse bevægelser er på den frie endeflade, hvor banen er kort, og A-drejningen er stor. A-hastigheden bestemmer tiden: fra A186.086 til A183.75 er der 2.336 grader, og 2.336 x 154.109 er 360 grader pr. minut.
- `G94` står på sin egen linje før en bevægelse, der ikke er en `G93`-tilspænding.
- `G1 A182.334 F360` drejer kun A. Den forbliver i `G94`, og dens F-ord er grader pr. minut: i simulatoren tog `G1 A180 F360` 30 sekunder (Hub-aflæsning 4).
- `G93` står på den næste bevægelse, der drejer A sammen med X, Y eller Z.

### A tæller videre

Det samme uddrag går gennem 180 grader: A182.334, A180, A178.582. Postprocessoren skriver ikke A-177.666 for vinklen før 180. I simulatoren drejede bevægelsen `G1 A10 F360` fra A350 A baglæns gennem 340 grader og stoppede ved 10 (Hub-aflæsning 1): PathPilot læser A som et almindeligt antal grader. Den starter ikke forfra ved 360, og den tager ikke den korte vej. Derfor er hvert A-ord den vinkel, der er nærmest den forrige, og tællingen fortsætter forbi 180 og forbi 360.

![A-ordet på hver linje i programmet: det forbliver mellem -85.741 og 265.687 grader; diagrammets skala er ikke en maskingrænse, og linjerne i G93 er markeret nedenfor.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

I dette program forbliver A mellem -85.741 og 265.687 grader. Et program, der drejer forbi en grænse i en brugerdefineret maskinfil, afvises. Den medfølgende fil har ingen sådan A-grænse. Postprocessoren skriver ikke en tilbagedrejning inde i en operation.

### Afslutningen på operationen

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

`G94` kommer tilbage før den sidste ilgang, så ingen operation slutter i `G93`. Programmet slutter med Z øverst i vandringen og A ved sin sidste vinkel, 265.686. Den næste operation i et længere program løfter Z og angiver sin egen første A mellem -180 og 180.

<a id="what-the-post-refuses"></a>

## Hvad postprocessoren afviser

`tormach.cps` afviser disse tilfælde, nævner dem ved navn og skriver ingen fil:

| Tilfælde | Afvisningen indeholder |
|---|---|
| A ændres inden for én operation, men maskinfilen angiver ingen A-hastighed | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A drejer forbi den A-vandring, der er angivet i en brugerdefineret maskinfil | `A counts on through 360 (PathPilot does not roll A over)` |
| En bue, en fast cyklus eller en sondebevægelse, der ville dreje A | `the post writes a turning A on straight G0 / G1 moves only` |
| En bevægelse, der drejer A fra et startpunkt, som postprocessoren ikke kender | `its path and time cannot be judged` |
| En bevægelse, der drejer A og ikke kan opdeles fint nok til at blive på sin bane | `still bows` |
| En vipning, som en A-akse om X ikke kan udføre (en hældning i B eller C) | `the A axis about X cannot reach it` |

Den næstsidste række handler om banen mellem to punkter. Maskinen bevæger X, Y og Z i en ret linje, mens A drejer, så værktøjet går ikke lige hen over maskindelen. Postprocessoren opdeler hver sådan bevægelse i kortere bevægelser, indtil fejlen er mindre end 0.0002 in. Derfor har programmet mange korte `G93`-linjer.

En afvisning er ikke en fejl i dit projekt. Den siger, at postprocessoren ikke kan skrive et sikkert program til tilfældet. Se [Sådan læser du en afvisning](@/guide/reference/refusals.md).

## Afprøv det i PathPilot-simulatoren

Kør programmet i en PathPilot-simulator før maskinen. Tormachs PathPilot HUB har en 770MX-simulator.

1. Start en 770MX-simulator. Slå 4. akse til i PathPilots indstillinger. De fire testbevægelser blev kørt med PathPilot v2.14.4 og 4.-aksetypen `4" 4th Axis`. Tormachs microARC 4-dokumenter beskriver trinnene for maskinen.
2. Indtast T1 i værktøjstabellen med en længde.
3. Indstil G54, så programmet har plads: Z0 er A-aksens centerlinje, og værktøjet går fra Z0.875 ned til lidt under Z0.
4. Indlæs `first-continuous-4axis-part.nc`, og kør den.

Kontrollér disse punkter. For at rapportere et resultat skal du oprette en ny sag med CamCraft- og PathPilot-versionerne, det anvendte program og det, du observerede:

- Programmet indlæses uden fejl på en `G93`- eller `G94`-linje og kører til `M30`.
- Ved linje 2686 er A-positionen 180. På linjerne før den er A 183.75 og 182.334. På de næste linjer går den ned til 178.582 og 176.25. Den går ikke gennem 0.
- A-positionen forbliver mellem -85.741 og 265.687.
- Linje 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, tager cirka 8 sekunder.
- Efter programmet er styringen i `G94`.

## På maskinen: enkeltblok, derefter et luftsnit

Simulatoren viser ikke din centrerpatron, din værktøjslængde eller den retning, dit bord drejer. Indstil nulpunktforskydningen med stangen i centrerpatronen som ovenfor. Tag derefter stangen ud, og udfør disse trin i rækkefølge.

1. **Kontrollér A-retningen.** Sæt kun til dette trin en stang eller en viser i centrerpatronen. Kør `G0 A90` fra A0 i MDI, med værktøjet i god afstand. Den side, der vendte mod dig (forsiden), skal komme op på toppen. Hvis bagsiden kommer op, så stop: retningen er omvendt for denne postprocessor. Kør ikke programmet.
2. **Tøm centrerpatronen.** Programmet går til X-1.25, og kæberne er ved X-2. Sørg for, at spændetangsmøtrikken går fri af centrerpatronens hus og kæberne ved dette X med værktøjet ved stangens radius.
3. **Kend din G30-position.** Værktøjsskiftet går til den gemte G30-position, og A kan dreje dér. Hold den gemte G30 Z øverst i vandringen.
4. **Kør starten i enkeltblok.** Indstil override for tilspænding og ilgang lavt. Gå trinvist gennem linjerne til den første `G93`-linje (linje 255). Hold øje med, at `G53 G0 Z0` løfter Z før `G0 A44.604`, og at hver ilgang mellem to gennemløb er ved Z0.875.
5. **Kør hele programmet i luften.** Hold centrerpatronen tom og override lavt, med en hånd på tilspændingsstop (feed hold). Hold øje med, at A-positionen går gennem 180 nær linje 2686 uden et spring.
6. **Tag først snit efter et godt luftsnit.** Hvis et af trinnene ovenfor ikke var som beskrevet, så stop: sæt ikke en stang i centrerpatronen til dette program.

Hvis hvert trin er som beskrevet, læser din maskine kontinuerlig A, `G93` og `G94`, som postprocessoren skriver dem. Notér venligst PathPilot-versionen og resultatet i en ny sag, med CamCraft-versionen og det anvendte program.

## Før du tager snit i stangen

Programmet lader endefladen på centrerpatronens side blive siddende, så det tager ikke et snit gennem stangen. Intet komplet kontinuerligt program har endnu taget snit på en maskine. Disse punkter er dit ansvar:

- Råemnet i projektet skal være den stang, der sidder i centrerpatronen: 3/4 in i tværmål, 2 in ude af kæberne, med den frie ende ved G54 X0. Med en længere eller tykkere stang skal du ændre råemnet og generere igen.
- Gennemløbet tager 0.035 in af stangens radius i ét snit. Et gennemløb, der starter ved X-1.25, starter med en indstikning i stangens yderste lag.
- Hastigheden og tilspændingerne er eksemplets tal. De er ikke en anbefaling.
- Kør det første snit med lav override og en hånd på tilspændingsstop (feed hold).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=da&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
