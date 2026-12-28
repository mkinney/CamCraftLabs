+++
title = "Ditt första kontinuerliga 4-axliga program"
description = "Ställ in, postprocessa och kör tomskär med ett Rotary Parallel-program på Tormach 770MX och microARC 4, där A-axeln vrider sig under matningsrörelserna."
weight = 7
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här guiden tar ett litet jobb från början till slut på en **Tormach 770MX** med ett **microARC 4**-rundmatningsbord: ett Rotary Parallel-stick längs en rund stång. Bearbetningen är *kontinuerlig* 4-axlig: A-axeln vrider sig inne i operationen, och i vissa matningsrörelser vrider den sig samtidigt med X, Y och Z. För *indexerad* bearbetning, där A stannar före varje skär, se [Din första 4-axliga detalj](@/guide/getting-started/first-4axis-part.md).

**Kör det här programmet som tomskär innan du skär en stång med det.** Guiden går igenom en körning i PathPilot-simulatorn och ett tomskär utan stång i chucken, och först därefter ett skär. De två körningarna visar det som ett kontinuerligt program måste visa först: att styrsystemet läser A-orden, matningarna i `G93` och återgången till `G94` så som postprocessorn skrev dem.

Stången fortsätter förbi modellen in i chuckens spännbackar. Rotary Parallel lämnar därför modellens ändyta på chucksidan obearbetad: ett stick ned längs den ytan skulle bli en genomgående skärning genom stången. Se [Ändytan på chucksidan](#the-chuck-side-end-face).

Den kontinuerliga utmatningen från `tormach.cps` har skrivits utifrån fyra teströrelser i PathPilot-simulatorn. Inget komplett program har ännu körts i simulatorn eller i en maskin.

Du behöver maskinfilen `tormach-770mx-microarc4.mch` och postprocessorn `tormach.cps`. Båda följer med CamCraft, som maskinen `Tormach 770MX + microARC 4` och postprocessorn `Tormach PathPilot`.

Tillhörande filer i kodförrådet:

- `examples/first-continuous-4axis-part.camproj`: det färdiga projektet.
- `examples/models/first-continuous-4axis-part.obj`: modellen.
- `examples/first-continuous-4axis-part.nc`: programmet som projektet postprocessar. Varje G-kodsutdrag på den här sidan är kopierat från den här filen.

Öppna projektet i appen med **Open**, eller postprocessa det från [kommandoraden](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Genomgången placerar chucken på bordets vänstra sida. För ett rundmatningsbord på höger sida, se [Ett rundmatningsbord på bordets högra sida](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Jobbet och hur stången hålls fast

Detaljämnet är en 3/4 in rund stång i microARC 4-chucken, med 2 in utanför spännbackarna. Modellen är en enkel cylinder, 0.680 in i diameter och 1.25 in lång, vid stångens fria ände. En operation, ett Rotary Parallel-stick med en 1/8 in ändfräs med kulformad nos, slutbearbetar modellen.

![Sidovy och ändvy av stången i chucken: G54 X0 på den fria ändytan, Y0 och Z0 på A-axelns centrumlinje och modellen som en streckad kontur.](../../../guide-pictures/first-continuous-4axis-setup.svg)

Stångens axel är X-axeln, eftersom microARC 4 vrider sig kring X. Nollpunktsförskjutningen G54 ligger vid stångens fria ände, på A-axelns centrumlinje.

## Maskin, postprocessor och enhet

1. **Montera maskinen.** Klicka på raden **Machine** i projektträdet. Välj `Tormach 770MX + microARC 4` i listan **Library**.
2. **Välj postprocessorn.** Klicka på raden **Post** i trädvyn och välj `Tormach PathPilot` i listan.
3. **Ställ in enheten.** Välj **Inches** på raden **Program units** på samma sida. Det här programmet börjar med `G20`.

Maskinfilen anger fyra saker om A-axeln. Jämför var och en med din maskin innan du litar på ett program:

| I maskinfilen | Värde | Vad som använder det |
|---|---|---|
| A-rotationsaxel kring X | `axis` 1, 0, 0 | Operationens anpassade axel måste ligga på den här linjen. Bokstaven som postprocessas är A. |
| A-axelns rörelseområde | Anges inte | Den medföljande filen tillåter att A räknar kontinuerligt. Den anger ingen gräns för A-läget för maskinkontrollen eller postprocessorn. |
| `nose_to_axis` | 10.6 (tum) | [Svängkontrollen vid indexering](@/guide/multi-axis/checks.md). Det är katalogavståndet från spindelnosen till A-axelns centrumlinje i toppen av Z. |
| A `max_normal_speed` | 360 (grader per minut) | Postprocessorn håller varje vridning av A inom den här hastigheten. En maskinfil utan A-matning avvisas. |

A-matningen på 360 grader per minut är den hastighet som PathPilot-simulatorn körde i teströrelserna. Det är inte en uppgift från Tormach. A-axelns rörelseområde anges varken i den medföljande filen eller i det här exempelprojektet. Detta verifierar inte PathPilots inställningar eller maskinens kablar och fixturer. Om din maskin har andra värden, redigera en kopia av maskinfilen: se [Maskintyper](@/guide/check-and-post/machines.md).

## Modell, detaljämne och nollpunktsförskjutning

1. **Importera modellen.** Välj **File** > **Import model…** och välj `examples/models/first-continuous-4axis-part.obj`. En OBJ-fil har ingen enhet och CamCraft läser dess tal som millimeter. Modellens axel är X-axeln. Dess fria ände ligger vid X 0 och axeln går genom Y 0, Z 0.
2. **Ställ in detaljämnet.** Öppna menyn för gruppen **Setup** (klicka på gruppens namn under knapparna) och välj {{ <icon name="tree-stock" /> }} **Stock**. Välj **Box** och **Fixed size**. Skriv **Length (X)** 2, **Width (Y)** 0.75 och **Height (Z)** 0.75 och sedan, under **Position and rotation**, **X center** -1, **Y center** 0 och **Z bottom** -0.375. Varje värde börjar gälla när du lämnar dess fält. Rätblocket är de 2 in av stången som sticker ut ur spännbackarna. Ett detaljämne av typen Cylinder står alltid längs Z, så det kan inte vara en stång längs X.
3. **Kontrollera nollpunktsförskjutningen.** Klicka på {{ <icon name="tree-wcs" /> }} **Origin**. Behåll origovärdena **X origin**, **Y origin** och **Z origin** på 0.

Du anger inte för CamCraft var rundmatningsbordet finns. En operation för rundmatningsbord gör en inpassning av omvridningsaxeln utifrån modellen, och den axeln måste ligga på linjen för maskinens A-axel. Postprocessorn vrider sedan varje punkt kring nollpunktsförskjutningen. Därför måste G54 Y0 och Z0 ligga på den linje som bordet vrider sig kring. På maskinen:

- Sätt G54 X0 vid stångens fria ändyta.
- Hitta A-centrumlinjen i Y: indikera de två sidorna av en rund stång i chucken och ta mitten. Sätt G54 Y0 där.
- Hitta A-centrumlinjen i Z: tuscha ovansidan av stången och dra ifrån dess radie, 0.375 in. Sätt G54 Z0 där. Z0 är stångens centrum, inte dess ovansida.
- Kontrollera det: vrid A 180 grader och indikera stången igen. Om de två avläsningarna är olika går stången inte runt utan kast i chucken, och halva skillnaden är felet i din centrumlinje.
- Sätt A till 0 där du vill ha det. Det här jobbet har inget geometrielement som kräver en viss vinkel, men programmets första A-rörelse är absolut.

## Verktyget

Använd en 1/8 in ändfräs med kulformad nos. Dess rundade spets följer stickets radiella kontaktpunkter. Rotary Parallel planerar även med en plan ändfräs eller ett verktyg med hörnradie, men ett sådant program kan ännu inte postprocessas: det material som det lämnar kvar mäts inte. För en detalj som du vill skära ska du använda verktyget med kulformad nos.

Klicka på {{ <icon name="tools" /> }} **Tools**, sedan på **New...** och **New tool…**. Ställ in **Type** på **Ball nose** och skriv dessa värden:

| Fält | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Matning (in/min) | 8 |

Välj **Add tool**. Varvtalet och matningarna i det här projektet är exemplets tal. De är ingen rekommendation för din maskin, ditt verktyg eller ditt material.

Skärlängden är längre än stångens radie, 0.375 in, eftersom verktyget går ned längs den fria ändytan till A-centrumlinjen. Se [Kontrollera det](#check-it).

## Operationen

Lägg till en {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** från gruppen **Multi-axis** i menyfliksområdet. Ställ in dess **Tool** på `BN 1/8`, fullradiefräsen (en pinnfräs med kulformad nos), och dess **Source** på modellen, `first-continuous-4axis-part`. Klicka på **Rename**, skriv `Journal` och välj **Apply name**. Ställ sedan in dessa värden:

| Flik | Inställning | Värde |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (stäng av **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | på |

Klicka på {{ <icon name="act-generate" /> }} **Generate**.

Följande punkter förklarar talen:

- **Frigångsplanet är en radie.** Rotary Parallel läser **Clearance Z** som ett avstånd från stångens axel. 0.875 in är 1/2 in utanför stångens mantelyta. Verktyget går ut till denna radie innan A vrids mellan två stick.
- **Överkant och underkant tar med hela stången.** **Bottom Z** är den lägsta punkten där verktyget vidrör stången så som den ligger. Vid -0.375 går sticken hela vägen runt stången. En Bottom Z ovanför axeln begränsar skäret till stångens övre båge.
- **Toleransen och sidosteget är grova.** De håller programmet kort (2871 rader) för en första körning. De ger ingen bra yta.

Följande punkter visar vad som skiljer de andra kontinuerliga operationerna från denna:

- **Rotary Contour** skär ringar runt en stång som står på sin axel. Den avvisar en stång som ligger längs X och hänvisar till Rotary Parallel.
- **Rotary Offset** utför grovbearbetning i ringar runt stången. Varje nivå som skär kräver två varv på A. Den medföljande maskinfilen tillåter nu kontinuerlig räkning av A, så den tidigare vägran på grund av rörelseområdet -360..360 gäller inte längre. Den här guiden använder Rotary Parallel för sitt stick för färdigbearbetning. Ingen maskinkörning med Rotary Offset är belagd här.
- Ingen operation lindar en ritning (text eller ett spårmönster) runt en cylinder. Se [Kontinuerlig 4-axlig bearbetning](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Kontrollera

Klicka på {{ <icon name="act-show-paths" /> }} **Paths** och titta på verktygsbanan. Bilden nedan visar varje rörelse i det postprocessade programmet, med X längs stången och A-vinkeln uppåt på sidan.

![Programmets alla rörelser, utrullade: stick med matning som går längs stången vid en A-vinkel, vrider A tvärs över den fria ändytan och går tillbaka vid en annan vinkel, med snabbmatning i änden på chucksidan.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Matningsrörelserna gör stick längs stången. Ett stick går längs stången vid en A-vinkel. Vid den fria änden går det förbi modellens ände, vrider A tvärs över ändytan och går tillbaka vid en annan vinkel. I änden på chucksidan stannar verktyget vid X-1.25, går ut till frigångsplanets radie, vrider A där med snabbmatning i små steg och går in igen.

**Den fria ändytan.** Vid den fria änden går sticken 1/16 in (verktygets radie) förbi modellen, och där går verktyget ned längs ändytan till A-centrumlinjen: programmet har matningsrörelser vid X0.0625 med Z under 0. Detta är tomskär, eftersom detaljämnet slutar vid X0.

<a id="the-chuck-side-end-face"></a>

### Ändytan på chucksidan

I änden vid chucken fortsätter detaljämnet 3/4 in förbi modellen, in i spännbackarna. Ett stick ned längs den ändytan skulle bli ett 1/8 in brett spår från stångens mantelyta till dess centrum, och detaljen skulle lossna från stången. Rotary Parallel läser detaljämnet och lämnar den ändytan. Programmet har ingen matningsrörelse förbi X-1.25, och vid X-1.25 stannar verktyget kvar på modellens radie. Operationen anger detta i en anmärkning, i millimeter:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

Regeln är denna. Där detaljämnet fortsätter förbi en ände på modellen med mer än en verktygsdiameter går kulans centrum inte förbi den änden på modellen. Halva kulan går förbi den, och där skär den inte djupare än modellens yta. Där detaljämnet slutar tillsammans med modellen, eller fortsätter med en verktygsdiameter eller mindre, skärs ändytan till centrumlinjen på samma sätt som vid den fria änden.

Operationen har en andra anmärkning. Den säger att sticken går hela vägen runt stången, så maskinen måste vrida detaljen ett helt varv på A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft känner bara till det detaljämne som du ställer in. Gör detaljämnet lika långt som den del av stången som sticker ut ur spännbackarna. Om detaljämnet slutar där modellen slutar, räknar CamCraft med tomskär där och programmet gör ett genomgående skär genom stången.

När du postprocessar kör CamCraft även dessa kontroller:

- **Maskinkontrollen.** Om en maskinfil anger ett rörelseområde för A måste varje A-vinkel ligga inom det området. Den medföljande filen och det här exemplet anger inget rörelseområde för A, så denna kontroll ger ingen positionsgräns för A.
- **Den radiella kontrollen.** Fräsen kontrolleras mot modellen så att den inte skär in i den oavsiktligt, när operationen genereras.

Visningen av detaljämnet kan visa materialavverkning medan detaljen vrids. Bedömningen av detaljämnet omfattar inte ett program för rundmatningsbord. En bild från {{ <icon name="act-simulate" /> }} **Simulate** är ingen kontroll av oavsiktliga ingrepp i modellen. **Deviate** och postresultatet rapporterar att detaljämnet inte har bedömts. Postresultatet börjar:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Detta är ett besked om att detaljämnet inte har bedömts. Det är inget godkännande. Programmet postprocessas ändå. Se [Kontroller](@/guide/multi-axis/checks.md).

## Posta programmet

Klicka på {{ <icon name="act-post" /> }} **Post** och spara `first-continuous-4axis-part.nc`. Programmet börjar på samma sätt som ett indexerat program: Z går till toppen av sitt rörelseområde, och A går till sin första vinkel på en egen rad.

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

Efter den första A-rörelsen är Z avståndet från A-centrumlinjen. Det första sticket ligger vid Z0.3399, modellens radie. En rörelse som inte vrider A är en vanlig `G94`-rörelse: dess F-ord är tum per minut.

### En rörelse som vrider A med X, Y och Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

Postprocessorn skriver `G93` vid den första matningsrörelsen som vrider A tillsammans med X, Y eller Z. `G93` är invers tidsmatning: F-ordet är ingen hastighet. Det är 1 dividerat med rörelsens tid i minuter, och varje `G93`-rad har sitt eget F-ord.

- `F7.347` är 1/7.347 minut, ungefär 8.2 sekunder, för en rörelse på 1.089 in. Det är operationens matning på 8 in/min.
- En kort rörelse har ett stort F-ord. `F812.641` är en rörelse på 0.07 sekunder. Ett stort F-ord i `G93` är inte en hög hastighet.

Postprocessorn använder `G93` på grund av vad PathPilot-simulatorn gjorde i det andra läget. I `G94` tog `G1 X4 A180 F20` 12 sekunder: styrsystemet tillämpade F enbart på X-, Y-, Z-sträckan, och A följde med under samma tid (Hub-avläsning 2). En rörelse med en kort X-, Y-, Z-sträcka och en stor A-vridning skulle då köra A så snabbt som den korta sträckan tillåter. Med `G93` anger postprocessorn tiden för varje rörelse. Simulatorn accepterade `G93` och körde `G93 G1 X4 A180 F5` på 12 sekunder, vilket är 1/5 minut (Hub-avläsning 3).

### Hastighetstaket för A, och en rörelse som vrider endast A

Postprocessorn ger varje rörelse den längre av två tider: tiden för verktyget att gå längs sin bana med operationens matning, och tiden för A att vrida sig med A-hastigheten i maskinfilen. Gränsen för banlängden inkluderar den krökta banan relativt detaljen mellan de avrundade XYZ- och A-orden. Avrundningen gör en rörelse långsammare, inte snabbare.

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

- Dessa rörelser ligger på den fria ändytan, där banan är kort och vridningen av A är stor. A-hastigheten bestämmer tiden: från A186.086 till A183.75 är det 2.336 grader, och 2.336 x 154.109 är 360 grader per minut.
- `G94` står på en egen rad före en rörelse som inte är en `G93`-matning.
- `G1 A182.334 F360` vrider endast A. Den ligger kvar i `G94`, och dess F-ord är grader per minut: i simulatorn tog `G1 A180 F360` 30 sekunder (Hub-avläsning 4).
- `G93` står på nästa rörelse som vrider A tillsammans med X, Y eller Z.

### A räknar vidare

Samma utdrag passerar 180 grader: A182.334, A180, A178.582. Postprocessorn skriver inte A-177.666 för vinkeln före 180. I simulatorn vred rörelsen `G1 A10 F360` från A350 tillbaka A genom 340 grader och stannade på 10 (Hub-avläsning 1): PathPilot läser A som ett vanligt antal grader. Den slår inte om vid 360 och den tar inte den korta vägen. Varje A-ord är alltså den vinkel som ligger närmast den förra, och räkningen fortsätter förbi 180 och förbi 360.

![A-ordet på varje rad i programmet: det håller sig mellan -85.741 och 265.687 grader; diagrammets skala är inte en maskingräns, och raderna i G93 är markerade nedanför.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

I det här programmet håller sig A mellan -85.741 och 265.687 grader. Ett program som vrider förbi en gräns i en anpassad maskinfil avvisas. Den medföljande filen har ingen sådan A-gräns. Postprocessorn skriver ingen tillbakarullning inuti en operation.

### Operationens slut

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

`G94` återkommer före den sista snabbmatningen, så ingen operation slutar i `G93`. Programmet slutar med Z högst upp i rörelseområdet och A på sin sista vinkel, 265.686. Nästa operation i ett längre program lyfter Z och anger sitt eget första A mellan -180 och 180.

<a id="what-the-post-refuses"></a>

## Vad postprocessorn avvisar

`tormach.cps` avvisar följande fall, anger fallet vid namn och skriver ingen fil:

| Fall | Avvisningen innehåller |
|---|---|
| A ändras inom en operation, men maskinfilen anger ingen A-matning | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A vrider förbi det A-rörelseområde som anges i en anpassad maskinfil | `A counts on through 360 (PathPilot does not roll A over)` |
| En båge, en fast cykel eller en sondrörelse som skulle vrida A | `the post writes a turning A on straight G0 / G1 moves only` |
| En rörelse som vrider A från en startpunkt som postprocessorn inte känner till | `its path and time cannot be judged` |
| En rörelse som vrider A och inte kan delas tillräckligt fint för att hålla sig på sin bana | `still bows` |
| En lutning som en A-axel kring X inte kan åstadkomma (en lutning i B eller C) | `the A axis about X cannot reach it` |

Den näst sista raden handlar om banan mellan två punkter. Maskinen flyttar X, Y och Z i en rät linje medan A vrider sig, så verktyget går inte rakt över detaljen. Postprocessorn delar varje sådan rörelse i kortare rörelser tills felet är mindre än 0.0002 in. Därför har programmet många korta `G93`-rader.

En vägran är inte ett fel i ditt projekt. Den talar om att postprocessorn inte kan skriva ett säkert program för det fallet. Se [Att läsa en vägran](@/guide/reference/refusals.md).

## Verifiera det i PathPilot-simulatorn

Kör programmet i en PathPilot-simulator före maskinen. Tormachs PathPilot HUB har en 770MX-simulator.

1. Starta en 770MX-simulator. Aktivera den 4:e axeln i PathPilots inställningar. De fyra teströrelserna kördes med PathPilot v2.14.4 och typen `4" 4th Axis` för den 4:e axeln. Tormachs dokument för microARC 4 anger stegen för maskinen.
2. Lägg in T1 i verktygstabellen, med en längd.
3. Ställ in G54 så att programmet får plats: Z0 är A-centrumlinjen, och verktyget går från Z0.875 ned till strax under Z0.
4. Läs in `first-continuous-4axis-part.nc` och kör den.

Kontrollera följande punkter. För att rapportera ett resultat, öppna ett nytt ärende med CamCraft- och PathPilot-versionerna, det program som användes och vad du observerade:

- Programmet läses in utan fel på någon `G93`- eller `G94`-rad och körs fram till `M30`.
- På rad 2686 är A-positionen 180. På raderna före den är A 183.75 och 182.334. På de följande raderna går den ned till 178.582 och 176.25. Den går inte genom 0.
- A-positionen håller sig mellan -85.741 och 265.687.
- Rad 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, tar ungefär 8 sekunder.
- Efter programmet är styrsystemet i `G94`.

## I maskinen: enkelblock, sedan ett tomskär

Simulatorn visar inte din chuck, din verktygslängd eller åt vilket håll ditt bord vrider sig. Ställ in arbetsoffseten med stången i chucken, enligt ovan. Ta sedan ut stången och utför följande steg i ordning.

1. **Kontrollera A-riktningen.** Sätt en stång eller en pekare i chucken enbart för detta steg. Kör `G0 A90` i MDI från A0, med verktyget långt undan. Den sida som var vänd mot dig (framsidan) måste komma överst. Om baksidan kommer upp, stoppa: riktningen är omvänd för den här postprocessorn. Kör inte programmet.
2. **Töm chucken.** Programmet går till X-1.25, och spännbackarna är vid X-2. Säkerställ att spännhylsans mutter går fri från chuckens kropp och spännbackarna vid det X-läget med verktyget på stångens radie.
3. **Känn till din G30-position.** Verktygsbytet går till den lagrade G30-positionen, och A kan vrida sig där. Håll det lagrade G30 Z högst upp i rörelseområdet.
4. **Kör starten i enkelblock.** Ställ överstyrningarna för matning och snabbmatning lågt. Stega genom raderna till den första `G93`-raden (rad 255). Kontrollera att `G53 G0 Z0` lyfter Z före `G0 A44.604`, och att varje snabbmatning mellan två stick sker vid Z0.875.
5. **Kör hela programmet som tomskär.** Håll chucken tom och överstyrningarna låga, med en hand på matningsstoppet. Se att A-positionen passerar 180 nära rad 2686 utan hopp.
6. **Skär först efter ett godkänt tomskär.** Om något steg ovan inte blev som beskrivet, stoppa: sätt inte någon stång i chucken för det här programmet.

Om varje steg blir som beskrivet läser din maskin kontinuerlig A, `G93` och `G94` så som postprocessorn skriver dem. Notera PathPilot-versionen och resultatet i ett nytt ärende, med CamCraft-versionen och det program som användes.

## Innan du skär i stången

Programmet lämnar ändytan på chucksidan, så det gör inget genomgående skär i stången. Inget fullständigt kontinuerligt program har ännu körts med skärning i en maskin. Följande punkter är ditt ansvar:

- Detaljämnet i projektet måste vara den stång som sitter i chucken: 3/4 in i tvärmått, 2 in utanför spännbackarna, med sin fria ände vid G54 X0. Med en längre eller tjockare stång, ändra detaljämnet och generera på nytt.
- Sticket tar bort 0.035 in från stångens radie i ett enda skär. Ett stick som börjar vid X-1.25 börjar med en neddykning i stångens ytskikt.
- Hastigheten och matningarna är exemplets värden. De är inte en rekommendation.
- Kör det första skäret med låga överstyrningar och en hand på matningsstoppet.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
