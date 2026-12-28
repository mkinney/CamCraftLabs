+++
title = "Din första 4-axliga detalj"
description = "Skär fyra planytor och ett tvärgående spår på en rund stång med Tormach 770MX och microARC 4, en indexerad yta i taget (3+1)."
weight = 6
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här guiden tillverkar en liten detalj från början till slut i en **Tormach 770MX** med ett **microARC 4**-rundmatningsbord: en rund stång med en planyta på var och en av fyra sidor och ett tvärgående spår på en av dem. Arbetet är *indexerat*, även kallat 3+1: A-axeln vrider stången till en vinkel och stannar, och sedan körs ett vanligt 3-axligt skär. A-axeln vrids aldrig under ett skär.

Du behöver maskinfilen `tormach-770mx-microarc4.mch` och postprocessorn `tormach.cps`. Båda följer med CamCraft, som maskinen `Tormach 770MX + microARC 4` och postprocessorn `Tormach PathPilot`.

Tillhörande filer i kodförrådet:

- `examples/first-4axis-part.camproj`: det färdiga projektet.
- `examples/models/first-4axis-part.obj`: modellen av den färdiga detaljen.
- `examples/first-4axis-part.nc`: programmet som projektet postprocessar. Varje G-kodsutdrag på den här sidan är kopierat från den här filen.

Öppna projektet i appen med **Open**, eller postprocessa det från [kommandoraden](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Kontinuerlig 4-axlig bearbetning, där A vrids under skäret, är ett annat jobb och gås inte igenom här. `tormach.cps` postprocessar sådan bearbetning. Fyra handskrivna rörelsetester i PathPilot-simulatorn bekräftar styrsystemets beteende. Det postprocessade kontinuerliga programmet behöver fortfarande en körning i simulatorn och en kontroll på hårdvaran. Se [Ditt första kontinuerliga 4-axliga program](@/guide/getting-started/first-continuous-4axis-part.md), [Kontinuerlig 4-axlig bearbetning](@/guide/multi-axis/continuous-4-axis.md) och [Vad postprocessorn vägrar](#what-the-post-refuses) nedan.

Genomgången placerar chucken på bordets vänstra sida. För ett rundmatningsbord på höger sida, se [Ett rundmatningsbord på bordets högra sida](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Detaljen och hur den hålls fast

Detaljämnet är en rund stång på 3/4 in av aluminium 6061, minst 2.5 in lång. Spänn fast den i chucken på microARC 4 så att 1.5 in sticker ut ur spännbackarna. Varje skär är grunt, så risken vid en första körning är liten.

| Operation | Indexering | Verktyg | Skärning |
|---|---|---|---|
| Planyta A-90 | `G0 A-90` | T1, plan ändfräs 1/4 in | En planyta 0.020 in under stångens mantelyta |
| Planyta A0 | `G0 A0` | T1 | En planyta 0.015 in under mantelytan på den övre ytan |
| Planyta A90 | `G0 A90` | T1 | En planyta 0.018 in under mantelytan, mitt emot A-90 |
| Planyta A180 | `G0 A180` | T1 | En planyta 0.021 in under mantelytan, mitt emot A0 |
| Tvärspår A0 | `G0 A0` | T2, plan ändfräs 1/8 in | Ett spår, 1/8 in brett, tvärs över den övre planytan, 1/2 in från den fria änden, 0.030 in under stångens mantelyta |

Tvärspåret märker ut den yta som var vänd uppåt vid A0.

Varje planyta har runda ändar eftersom verktyget på 1/4 in gör den i ett enda stick längs stången. På en planytas centrumlinje går varje ände 0.125 in utanför den sträcka som verktygets centrum täcker. Modellen `first-4axis-part.obj` har med dessa runda ändar.

CamCraft gör inte en uppställning för varje vinkel. En enda uppställning innehåller alla fem operationerna, och varje operation har sin egen indexering. Se [Indexerad bearbetning](@/guide/multi-axis/indexed.md) för reglerna bakom den här sidan.

## Maskin, postprocessor och enhet

1. **Montera maskinen.** Klicka på raden **Machine** i trädvyn. Välj `Tormach 770MX + microARC 4` i listan **Library**. Maskinen monteras direkt. Maskinfilen anger en rotationsaxel med namnet A kring X utan gräns för rörelseområdet (PathPilot behandlar A som kontinuerlig, utan mjukvarugräns). Den anger också `nose_to_axis` 10.6 (tum, från spindelnosen till A-centrumlinjen i Z-axelns översta läge). [Kontrollen av svängrörelsen vid indexering](@/guide/multi-axis/checks.md) använder det talet.
2. **Välj postprocessorn.** Klicka på raden **Post** i trädvyn och välj `Tormach PathPilot` i listan.
3. **Ställ in enheten.** Välj **Inches** på raden **Program units** på samma sida. Dokumentets enhet är också enheten för det postade programmet, så det här programmet börjar med `G20`.

## Modell, detaljämne och nollpunktsförskjutning

1. **Importera modellen.** Välj **File** > **Import model…** och välj `examples/models/first-4axis-part.obj`. En OBJ-fil har ingen enhet, och CamCraft läser dess tal som millimeter. Sidan Stock visar modellens storlek: 1.5 x 0.75 x 0.75 in. Stångens axel är X-axeln. Den fria änden ligger vid X 0 och axeln går genom Y 0, Z 0.
2. **Anpassa detaljämnet.** Öppna menyn för gruppen **Setup** (klicka på gruppens namn under knapparna) och välj {{ <icon name="tree-stock" /> }} **Stock**. Välj **Box** och **Around the model** och sätt **Add sides**, **Add top** och **Add bottom** till 0. Varje värde börjar gälla när du lämnar dess fält. Detaljämnet är nu den låda som den runda stången ryms i: **Length (X)** 1.5, **Width (Y)** 0.75 och **Height (Z)** 0.75, med (under **Position and rotation**) **X center** -0.75, **Y center** 0 och **Z bottom** -0.375. Ett detaljämne av typen Cylinder står alltid längs Z, så det kan inte vara en stång längs X. Lådan ligger an mot stången på de fyra ytor som jobbet skär.
3. **Kontrollera nollpunktsförskjutningen.** Klicka på {{ <icon name="tree-wcs" /> }} **Origin**. Behåll **X origin**, **Y origin** och **Z origin** på 0. Nollpunktsförskjutningen G54 ligger då vid stångens fria ände, på A-centrumlinjen.

Nollpunktsförskjutningen måste ligga på A-centrumlinjen. `tormach.cps` skriver varje indexerat skär i den vridna detaljens koordinatsystem, och det är korrekt bara när G54 Y0 och Z0 ligger på den linje som detaljen vrids kring. På maskinen:

- Sätt G54 X0 vid stångens fria ändyta.
- Sätt G54 Y0 på centrumlinjen: mät in stångens två sidor med indikator och ta mitten.
- Sätt G54 Z0 på centrumlinjen: tangera stångens överkant och dra av radien, 0.375 in. Z0 är stångens centrum, inte dess överkant.
- Märk en linje ovanpå stången vid A0. Tvärspåret måste skära den linjen.

## Verktyg

Klicka på {{ <icon name="tools" /> }} **Tools**, sedan på **New...** och **New tool…**. Redigeraren börjar med en pinnfräs. Skapa två verktyg:

| Fält | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Matning (in/min) | 15 | 8 |

T1 är en plan ändfräs på 1/4 in. Dess plana ände gör varje grund planyta i ett enda stick. T2 är en plan ändfräs på 1/8 in. Dess diameter motsvarar tvärspårets bredd. Behåll de sparade namnen `EM 1/4` och `EM 1/8` i tabellen ovan.

Välj **Add tool** för vart och ett av dem. Verktygen postas som T1 och T2, i listans ordning. Om maskinens verktygstabell använder andra nummer, ange **Tool number** för varje verktyg (0 tar nästa oanvända nummer). Se [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md).

## De fem operationerna

Varje operation är en {{ <icon name="op-slot" /> }} **Slot** från gruppen **2D** i menyfliksområdet: ett enda rakt stick mellan två inskrivna punkter. För varje rad i tabellerna nedan:

1. Lägg till en **Slot**. Ställ in dess **Tool** och behåll **Source** på Stock.
2. Klicka på **Rename**, skriv in namnet och välj **Apply name**.
3. På fliken **Geometry** skriver du in de två ändarna i avsnittet **Manual** (**A X**, **A Y**, **B X**, **B Y**) samt **Slot width**.
4. På fliken **Heights** ställer du in de tre höjderna och **Stepdown**. För varje höjd, sätt **From** till **Top of stock** och skriv in **Offset**.
5. På fliken **Heights** markerar du **Tilted plane (3+2)** för en indexerad yta och skriver in **Tool axis A** och **Tool axis B**. Behåll **Plane origin X**, **Plane origin Y** och **Plane origin Z** på 0: planets origo ligger då på A-centrumlinjen. Planytan vid A0 och tvärspåret behöver ingen lutning.
6. På fliken **Feeds** skriver du in **Feed** och **Plunge feed**.
7. Klicka på {{ <icon name="act-generate" /> }} **Generate**.

Indexeringen för varje operation:

| Operation | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Planyta A-90 | EM 1/4 | på | -90 | 0 |
| Planyta A0 | EM 1/4 | av | | |
| Planyta A90 | EM 1/4 | på | 90 | 0 |
| Planyta A180 | EM 1/4 | på | 0 | 180 |
| Tvärspår A0 | EM 1/8 | av | | |

Skärningen för varje operation (tum):

| Operation | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Planyta A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Planyta A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Planyta A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Planyta A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Tvärspår A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Behåll standardvärdena för övriga inställningar. En ny operation har **Coolant** satt till Flood, så programmet skriver `M8`.

Tre fakta förklarar dessa tal:

- **Detaljämnets ovansida är densamma på varje yta.** En lutad operation mäter sina höjder längs verktygsaxeln från planets origo. Planets origo ligger på A-centrumlinjen och detaljämnets låda är centrerad på den linjen, så detaljämnets ovansida ligger 0.375 in från centrumlinjen på alla fyra ytorna. Varje planyta använder en egen offset för botten.
- **Spårets ändar skrivs in i det lutade planet.** För A-90, A90 och A 0 B 180 är planets X maskinens X, längs stången. Använd X-sträckan för den ytan med Y satt till noll i båda ändarna.
- **Ytan mitt emot ovansidan är A 0, B 180.** Sidan godtar **Tool axis A** endast från -90 till 90; en vinkel utanför `-90..90` avvisas med ett meddelande som anger den och hänvisar till A 0, B 180. Skriv in A 0 och B 180 för den ytan. Maskinkontrollen och postprocessorn läser detta läge som A180.

En lutad operation tar emot inskriven geometri eller en hel modell. Den avvisar en vald yta eller kant: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (ett lutat plan kan ännu inte indexera ett valt urval – välj en hel modell i stället). Därför använder den här detaljen inskrivna spår.

<a id="check-it"></a>

## Kontrollera

Klicka på {{ <icon name="act-show-paths" /> }} **Paths** och titta på varje verktygsbana: ett stick längs var och en av de fyra ytorna och ett stick tvärs över ovansidan.

När du postar kör CamCraft följande kontroller på det indexerade programmet:

- **Maskinkontrollen.** Varje A-vinkel måste ligga inom det rörelseområde som maskinfilen anger.
- **Svängrörelsen vid indexering.** Före varje indexering lyfter programmet Z till rörelseområdets översta läge. Kontrollen säkerställer att verktygsspetsen går fri från den radie som detaljämnet och detaljen sveper när A vrids, med 5 mm marginal. Den använder `nose_to_axis` i maskinfilen. Den känner inte till din chuck eller dess spännbackar. Den behöver också veta var G54 ligger i förhållande till A-centrumlinjen. Klicka på uppställningens rad **Machine** och markera **This setup states its WCS origin from the rotary pivot**. X, Y och Z börjar på 0: G54 Y0 Z0 ligger på A-centrumlinjen i det här jobbet, så behåll dem. Utan den avvisas postningen (`rotary pivot not stated`).
- **Skaft och verktygshållare.** Verktygets skaft och verktygshållare kontrolleras mot detaljämnet och detaljen längs de lutade rörelserna.

Visningen av detaljämnet kan visa det lutade verktygets materialavverkning. Utlåtandet om detaljämnet bedömer inte ett lutat program. En bild från {{ <icon name="act-simulate" /> }} **Simulate** är ingen kontroll av om verktyget skär in i detaljen där det inte ska. **Deviate** och postningsresultatet rapporterar att detaljämnet inte bedömdes. Postningsresultatet säger:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Detta är ett besked om att detaljämnet inte bedömdes. Det är inte ett godkännande. Programmet postas ändå. Beviset för den här detaljen är PathPilot-simulatorn och ett tomskär, se nedan. Se [Kontroller](@/guide/multi-axis/checks.md).

## Posta programmet

Klicka på {{ <icon name="act-post" /> }} **Post** och spara `first-4axis-part.nc`. Statusraden rapporterar de fem operationerna och upprepar varningen "did not judge" (bedömde inte). Om du vill få en kommentar till varje block, markera först **Explain G-code (add a comment to each block)** på sidan Post.

Programmet börjar i tum, byter till T1 och gör den första indexeringen:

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

Läs det i denna ordning:

- **Indexeringen.** `G53 G0 Z0` lyfter Z till rörelseområdets översta läge. Sedan vrider `G0 A-90` bordet, ensamt på sin rad. Inget A-ord finns på någon skärande rörelse.
- **De två kommentarerna** före den första indexeringen talar om för operatören var G54 måste ligga, och att programmet inte skriver någon kod för låsning av rotationsaxeln. microARC 4 har ingen axellåsning.
- **Skäret.** Efter indexeringen är Z avståndet från centrumlinjen. Vid A-90 går verktygets centrum från X-0.9 till X-0.4 på Z0.355. Stångens skinn på Z0.375 är materialets översida.
- Spindeln förblir igång. De fyra plana ytorna använder T1 vid 6000 rpm. Mellan dem skriver programmet ingen `M5`, ingen ny `S6000 M3` och ingen `M9`. Endast indexeringen lyfter Z till toppen av rörelseområdet.

Varje indexering för fram sin yta till verktyget. Jämför X-ändpunkterna och Z-höjden på de två `G1`-raderna för varje plan yta. Y förblir noll eftersom varje stick går längs mitten av sin yta. Läget A 0, B 180 postprocessas som A180.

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

Tvärspåret byter till T2. Verktygsbytet börjar med `G30`, och en `G30` utan axelord flyttar varje axel till den lagrade G30-positionen, även A. Därför anger operationen sin indexering igen efter verktygsbytet:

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

Spåret går ned till Z0.345 i steg om 0.010 in, och programmet slutar med Z i toppen av rörelseområdet. Det skriver ingen `G30` och ingen A-rörelse i slutet. Den sista operationen är på A0, så bordet står kvar på A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Verifiera det i PathPilot-simulatorn

CamCrafts materialsimulering bedömer inte det här programmet, så kör det i en PathPilot-simulator före maskinen. Tormachs PathPilot HUB har en 770MX-simulator.

1. Starta en 770MX-simulator. Välj microARC 4 som 4:e axel i PathPilots inställningar. Tormachs dokument om microARC 4 beskriver stegen.
2. Mata in T1 och T2 i verktygstabellen, med en längd för varje.
3. Ställ in G54 så att programmet får plats: Z0 är stångens centrum, och skären ligger på ungefär Z0.36.
4. Läs in `first-4axis-part.nc` och kör den.

Kontrollera följande punkter:

- Programmet läses in utan fel och körs till `M30`.
- Det finns fem indexeringsrader, i den här ordningen: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` är raden före varje indexering, och Z är i toppen av rörelseområdet när A vrider sig.
- A vrider sig endast på en egen rad. A-läget ändras inte under en `G1`-rörelse.
- Vid varje A-vinkel följer den plana ytan X-sträckan och Z-höjden för den ytan.

## I maskinen

Simulatorn visar inte din chuck, dina verktygslängder eller i vilken riktning ditt bord vrider sig. Utför följande steg i ordning:

1. **Kontrollera A-riktningen.** Kör `G0 A90` från A0 i MDI, med verktyget väl ur vägen. Den sida av stången som var vänd mot dig (framsidan) måste komma upp överst. Om baksidan kommer upp, stoppa: riktningen är omvänd för den här postprocessorn. Kör inte programmet.
2. **Kontrollera spännhylsans mutter mot chucken.** Den plana ytan vid A90 når längst in mot chucken. Dess verktygscentrum når X-1 på Z0.357. Kontrollera säkerhetsavståndet för muttern i det läget med 1.5 in av stången utanför spännbackarna.
3. **Kontrollera svängutrymmet i toppen av Z.** Jogga Z till toppen (`G53 G0 Z0`) och säkerställ att verktygsspetsen och muttern går fria från stången, chucken och spännbackarna under ett helt varv med A. Svängkontrollen vid indexering känner bara till detaljämnet och detaljen.
4. **Känn till din G30-position.** Varje verktygsbyte går till den lagrade G30-positionen, och A kan vrida sig där. Håll den lagrade G30 Z i toppen av rörelseområdet, och säkerställ att verktyget går fritt från detaljen vid det lagrade A-läget.
5. **Kör tomskär först.** Flytta G54 Z upp 1 in och kör programmet i enkelblock, med låg matning och låg override för snabbmatning. Bevaka varje `G0 A`-rad.
6. **Skär.** Flytta sedan tillbaka G54 Z och skär detaljen. Håll en hand vid matningsstoppet (feed hold). Mät 0.712 in tvärs över de plana ytorna vid A-90 och A90 på X-0.68 in. Mät 0.714 in tvärs över de plana ytorna vid A0 och A180 på X-0.35 in.

<a id="what-the-post-refuses"></a>

## Vad postprocessorn avvisar

`tormach.cps` indexerar A mellan operationer. Den postprocessar också en operation som vrider A medan den skär (kontinuerlig 4-axlig bearbetning, till exempel Rotary Parallel): A fortsätter att räkna förbi 360, och rörelserna som vrider A körs i `G93`. Den avvisar följande fall med ett meddelande som namnger fallet och skriver ingen fil:

| Fall | Avvisningen innehåller |
|---|---|
| A ändras inom en operation, men maskinfilen anger ingen A-matning | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A fortsätter att vrida sig åt ett håll förbi A-axelns rörelseområde (A räknar vidare, PathPilot börjar inte om räkningen) | `A counts on through 360` |
| En lutning som en A-axel kring X inte kan åstadkomma (en lutning i B eller C) | `the A axis about X cannot reach it` |
| En A-vinkel utanför maskinfilens rörelseområde | `is beyond the A axis travel` |
| En båge i en indexerad operation | `arc on an indexed A` ... `the indexed frame posts lines only` |

Kontinuerlig 4-axlig utmatning för microARC 4 stöds. Fyra handskrivna rörelsetester i PathPilot-simulatorn bekräftar styrsystemets beteende. Det postprocessade kontinuerliga programmet behöver fortfarande en körning i simulatorn och en kontroll på hårdvaran. Kör ett kontinuerligt program långsamt som tomskär innan du skär med det.

Andra begränsningar för indexerad bearbetning i dag:

- Borroperationen kan inte lutas, så ett hål på en sidoyta är inte en borrcykel. Se [Indexerad bearbetning](@/guide/multi-axis/indexed.md).
- Materialsimuleringen bedömer inte ett lutat program (se ovan).

## Bilder att lägga till

Headless-infångning av användargränssnittet är tillgänglig. Följande bilder till guiden behöver fortfarande fångas och kontrolleras:

- Stången, materiallådan och nollpunktsförskjutningen på A-axelns centrumlinje.
- Fliken Heights med **Tilted plane (3+2)** förbockad för Flat A90.
- De fem verktygsbanorna med **Paths** på.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
