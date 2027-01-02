> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Posta ett Agie Classic Cut 2S-jobb

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

CamCraft skriver den nominella konturen, resursmanifestet och detaljskriptet direkt. Jobbet öppnas med noll erosionssteg. Det begär kallarbetsstål (material 0001), Berco Cut 0.25 mm tråd och en målsatt ytfinhet på Ra 0.30 µm. Kontrollera den effektiva arbetsteknologin på det installerade styrsystemet innan du tilldelar några skärsteg. Styrsystemet beräknar offseten och trimningarna. CamCrafts förhandsvisning av trådcentrum använder en representativ färdigbearbetningsspalt på 0.005 mm.

## Posta från Wire EDM-arbetsytan

1. Montera **AGIECUT Classic 2S (template)** som uppställningsmaskin. Öppna **EDM** i maskinredigeraren och lägg till ett villkor med ID **AGIE_QN2**, roll **rough** för grovbearbetning, tråddiameter **0.25 mm** och förhandsvisningsspalt **0.005 mm**. Tillämpa den här ändringen på den monterade maskinen. Välj **Agie Wire EDM (AgieVision)** i postväljaren.
2. Definiera ett axelinriktat rektangulärt detaljämne på högst 350 × 250 mm i plan. Välj en detaljämnestjocklek på 15, 20, 40 eller 80 mm. Detaljämnet och arbetsorigot måste tillsammans rymmas i det spannet. Verifiera den installerade arbetsreferenspunkten och det tillgängliga axelrörelseområdet på styrsystemet Agie Control. CamCraft avvisar profiler med en angiven rörelsegräns för X eller Y eftersom dess förhandsvisning inte kan kontrollera hela den residenta verktygsbanan mot den gränsen. Placera det första, oroterade arbetsorigot på detaljämnets ovansida. Dess XY-position bestämmer jobbets koordinater.
3. Använd ett modellerat arbetsstycke och skapa en **Wire Contour**. För två till nio stansar på samma detaljämne, följ **Gruppera infångade stansar** nedan. För en dynöppning, följ **Välj en dynöppning** nedan. För två öppningar i en platta, följ **Gruppera två dynöppningar i en platta** nedan. För en stans, välj hela stansmodellen. Använd en stans med raka sidor, vertikala väggar och plana ändar vid detaljämnets plan. Vinklade ytor stöds. Lämna minst 0.4 mm detaljämne runt den nominella polygonen. Spetsiga hörn kan behöva mer detaljämne: posten kontrollerar också skärningspunkten mellan de två ytornas offsetlinjer och den svepta tråden i det hörnet. CamCraft kontrollerar varje hörn med den uppmätta grovbearbetningsoffseten för den valda detaljämnestjockleken. Detaljämnesmarginalen inkluderar trådradien 0.125 mm. Vissa inåtgående konturer stöds. Ett snävt innerhörn underkänns om grovbearbetningsoffseten för den valda detaljämnestjockleken lämnar mer än 0.002 mm vid den nominella hörnpunkten. Korta segment och tätt liggande ytor underkänns om intilliggande verktygsbanor för grovbearbetning skulle kunna mötas. Stansen måste ha en rak yttre yta som tillåter att anloppet stannar helt på spillsidan. Ytterligare kroppar, valda underprofiler, hål och steg avvisas. Välj en tråd på 0.25 mm och villkoret **AGIE_QN2**. Ställ in arbetsplanen till detaljämnets ovansida och undersida, och ange hur stansen fångas. Fångstinställningen bekräftar stöd för stansen när den släpps. Håll tråden vertikal. Kona, fyraaxlig, urbränning, explicita skimpass, bryggor och fixturmodeller stöds inte.
4. Placera centrum för ett förborrat trädningshål på 2 mm i spillet. Hela hålet måste ligga inuti detaljämnet. Tillåt ett vinkelrätt anlopp mot det inre av en rak yta, med minst 3 mm anloppslängd och minst 3 mm rak yta på varje sida om inkörningen. Generera operationen.
5. Öppna **Post**, välj **One program** och behåll de allmänna postinställningarna på sina standardvärden. Under **Wire EDM technology**, sätt **Separation cut length (mm)** till **1.0**. För en sluten kontur lämnar noll separationen ospecificerad och blockerar posten. För en öppen avskärning, se **Posta en rak öppen avkapning**. Den här längden gäller det separationssegment som Agie Control genererar. Kontrollera dess position, trimningar och släppsekvens i styrsystemets förhandsvisning av jobbet. Ange den överordnade mappen och ett nytt **Job folder name** såsom `PUNCH40`. Använd högst åtta versaler eller siffror, som börjar med en bokstav. Posten publicerar hela katalogen efter validering. För att behålla ett tidigare jobb, ge det nya ett annat namn.

### Välj en dynöppning

Använd en 20 mm tjock kvarhållen platta med en genomgående öppning, plana lockytor och vertikala väggar. Andra plattjocklekar avvisas: styrsystemet kontrollerade dyncykeln endast vid 20 mm. I fliken **Geometry** för konturen Wire Contour, välj **Edges** och dubbelklicka på en kant i öppningens övre rand för att ta hela randen, eller Ctrl+klicka eller Shift+klicka på dess sammanhängande kanter en i taget. Ställ trådsidan till **Die** och ställ in **Freed piece captured** när uppställningen håller den släppta kärnan. CamCraft jämför den valda randen med plattans öppning i full höjd. En ej genomgående ficka, en ytterkant eller en ofullständig rand avvisas.

De runda hörnen på en solid (en STEP-modell) skrivs som bågar. CamCraft läser av varje båge från modellens gallernät, som Wire Contour gör, och ISO-objektet har samma `G03`-block som för en ritning av öppningen. Då gäller villkoren i **Dynöppning från en DXF-kedja av linjer och bågar**. Om bågarna inte kan skrivas använder CamCraft fasetterna som raka väggar, och ett underkännande säger också varför bågarna inte skrevs.

En öppning av raka väggar måste vara konvex. Styrsystemet lägger en offset på en dyna in mot öppningens insida, så varje hörn i öppningen är ett innerhörn i plattan. Varje hörn underkänns om grovbearbetningsoffseten för 20 mm-raden (0.245 mm) lämnar mer än 0.002 mm vid den nominella hörnpunkten. Ett fyrkantigt hörn underkänns. Fasetterna i ett gallernät, som på exemplets fasetterade ändar, godkänns när de är tillräckligt långa för att hålla sina grovbearbetningshörn åtskilda. Lämna minst 0.4 mm platta och detaljämne mellan varje vägg och detaljämnets kant.

Placera hela trädningshålet på 2 mm inuti öppningen. CamCraft går in i den närmaste raka väggen som har minst 3 mm anlopp från hålet och minst 3 mm rak vägg på varje sida om den vinkelräta inkörningen. Inkörningspunkten förblir minst 0.4 mm från varje annan vägg. ISO-objektet listar den nominella öppningen moturs från inkörningen, och uppställningsskriptet anger dynsidan (`c_die`).

### Gruppera två dynöppningar i en platta

Använd en kvarhållen platta med exakt två genomgående öppningar, en uppställning, 20 mm detaljämne och samma trådvillkor **AGIE_QN2** för båda operationerna. Plattan måste vara den enda modellen, utan någon placerad ritning. Skapa en **Wire Contour** för varje öppning. Välj varje öppnings övre rand, ange dess eget trädningshål inuti den öppningen och bekräfta infångningen av dess kärna. Varje öppning måste uppfylla reglerna i **Välj en dynöppning** ovan. Lämna ett fritt band av platta längs X eller Y mellan de två skärområdena. Skärområdet för varje arbete omfattar öppningen, dess trädningshål, anloppet på 3 mm, det yttersta grovbearbetningshörnet och trådradien 0.125 mm. Generera båda operationerna och posta till en ny jobbmapp med ett namn på högst sju tecken. CamCraft avvisar en stans och en dyna i en grupp, samma öppning vald två gånger, en platta med ett annat antal öppningar och AGIE_BERCO_RA035.

Kör det ursprungliga exemplet med två öppningar från projektroten.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

Mappen `DUODI20` innehåller två ISO-filer, en SBR och en SBL. Det vänstra arbetet `CUT1` träder tråden vid X−35.5 Y0. Det högra arbetet `CUT2` träder tråden vid X24.5 Y0. Båda arbetena anger dynsidan (`c_die`) och hänvisar till en CCB030-kvalitet. Tilldela TECCUT-raden till varje arbete.

I offline-kontrollen av styrsystemet visade varje arbete **Matrijs** och `CCB030[4]` efter TECCUT, med offset på 0.245, 0.155, 0.140 och 0.134 mm inuti sin öppning. Den formella kontrollen rapporterade inga fel. Plottningen skar huvudsticket för båda öppningarna först, sedan de två separationerna på 1 mm, sedan de tre trimningarna av `CUT1` och de tre trimningarna av `CUT2`. Ingen skärrörelse korsade plattan mellan öppningarna. Stöd båda kärnorna innan styrsystemet släpper varje separationsavsnitt. Kontrollera varje inåtriktad offset och släppet av båda kärnorna i styrsystemets förhandsvisning innan jobbet körs.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2-offset efter detaljämnestjocklek

Agie Control beräknade dessa trådcentrumsoffset på de raka utvändiga ytorna av en syntetisk rektangulär stans. Alla mått är i millimeter. AgieVision-jobbet skickar nominell geometri. Den residenta teknologin tillämpar varje offset. Postgranskningen namnger offseten för den valda tjockleken. Kontrollera dem i styrsystemet före GRAFICHECK och FORMALCHECK.

| Detaljämnestjocklek | Grovbearbetning | Trimning 1 | Trimning 2 | Trimning 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

Kontrollen av säkerhetsavstånd rundar upp grovbearbetningsoffseten plus trådradien till nästa tiondel av en millimeter. För dessa fyra tjocklekar ger detta 0.4 mm på en rak yta. Vid ett spetsigt hörn kontrollerar posten geringen för den tjockleken separat. Andra tjocklekar avvisas. De behöver egna mätningar i styrsystemet.

### Begär Ra 0.35 µm för en stans på 20 mm

För en sluten polygonstans i 20 mm kallarbetsstål kan du begära kvaliteten **CCB035** i stället för CCB030. Lägg till ett monterat maskinvillkor med ID **AGIE_BERCO_RA035**, roll **rough** för grovbearbetning, tråddiameter **0.25 mm** och förhandsvisningsspalt **0.005 mm**. Välj **AGIE_BERCO_RA035** i villkorsfältet för konturen Wire Contour. Projektfilen behåller valet. Jobbet begär **Ra 0.35**, **Te 1.50** och **Tkm 1.00**, med hastighetsalternativet (**Snelheid** på styrsystemet) aktiverat och de andra två alternativen inaktiverade. Jobbet aktiverar ingen teknologi: efter import visar arbetet **CCB035[0]**. Alla andra filer i jobbet är desamma som för CCB030.

På offlinestyrsystemet visar TECCUT-rubriken för den här begäran **TYPE:VS**, och TECCUT förväljer Ra 0.35-teknologin **`estbca25nsn060b035020`**. Identifiera teknologin på det här namnet. Talet i den första TECCUT-kolumnen är ett matchningsavstånd som ändras med begäran; det är inte ett radnummer. När den här teknologin är tilldelad har arbetet **5 stick** (huvudskäret och fyra trimningar) vid dessa offset: **0.234, 0.189, 0.154, 0.139 och 0.129 mm**. Den sista trimningen går i huvudskärets riktning och slutar på konturytan. Om rubriken, den förvalda teknologin, antalet stick eller offseten skiljer sig, stanna och skär inte. Ra är det begärda värdet; ytjämnheten kan endast mätas efter en verklig provskärning.

CamCraft avvisar AGIE_BERCO_RA035 för andra tjocklekar hos detaljämnet, en dynöppning, en öppen avkapning, en stansgrupp och en DXF-cirkel eller racetrack. Ingen fil skrivs. Använd AGIE_QN2 för de jobben.

Kör `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` till en ny `FINE20`-katalog.

### Begär Cobra Cut D 0.25 mm för en 40 mm stans

För en sluten polygonstans i 40 mm kallarbetsstål kan du använda tråden Cobra Cut D 0.25 mm. Lägg till ett monterat maskinvillkor med roll **rough** för grovbearbetning, tråddiameter **0.25 mm** och förhandsvisningsspalt **0.005 mm**, och välj det i villkorsfältet för konturen Wire Contour. Varje villkor begär sitt eget kvalitetsnamn:

| Villkor | Kvalitet | Begäran | Stick | Offset i mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tre alternativ inaktiverade | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tre alternativ inaktiverade | 3 | 0.245, 0.165, 0.140 |

Stycket och arbetet ställer båda in tråden **Cobra Cut D 0.25**. Jobbet behåller separationen på 1 mm. CamCraft använder kvalitetens första offset för sina kontroller av säkerhetsavstånd vid grovbearbetning. Offseten kommer från två syntetiska offlinejobb. De är rörelsevärden; endast en fysisk detalj kan mäta ytan. Innan du tilldelar TECCUT, kontrollera att styrsystemet visar Cobra Cut D 0.25, den begärda kvaliteten och antalet stick. Om ett av dem skiljer sig, stanna och skär inte.

CamCraft avvisar AGIE_COBRA_RA030 och AGIE_COBRA_RA070 för andra tjocklekar hos detaljämnet, en dynöppning, en öppen avkapning, en stansgrupp och en DXF-cirkel eller racetrack. Ingen fil skrivs.

## Prova den syntetiska stansen

Från projektroten kör du det medföljande skriptet med ett lokalt bygge av CamCrafts skrivbords-CLI.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

Skriptet importerar en ursprunglig rektangulär stans på 40 × 20 × 20 mm, placerar den i ett 80 × 60 × 20 mm detaljämne och ställer in trädningspunkten vid X−30 Y0. Dess postanrop väljer separationsskäret med `options: {separationLengthMm: 1.0}`. Detaljämnets översida är Z0 i jobbet. Katalogen `PUNCH40` innehåller den nominella konturen i `PUNCH40.ISO`, dess importreferens i `PUNCH40.SBR` och stycket, startpunkten och den begärda kvaliteten i `PUNCH40.SBL`. Befintliga destinationer avvisas. Redigera skriptets utdatanamn för att göra ett annat jobb.

För en sned inkörning, kör `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` med en ny destination `POLY20`. Den här femkantiga stansen har en 3:4 lutande inkörningsyta. Dess trädningshål vid X−20.5 Y6 närmar sig X−12.5 Y0 vinkelrätt mot mitten av den ytan.

Kör `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` för en 7:10-inkörningsyta. Jobbet `SLOPE20` behåller det borrade hålet vid X−20.5 Y6. Dess vinkelräta inkörning hamnar mellan femdecimaliga ISO-koordinater. CamCraft kan flytta inkörningen upp till 0.00001 mm mot spillet och samtidigt behålla anloppet, separationsutrymmet och grovbearbetningsstickets säkerhetsavstånd. Båda jobben öppnas med noll erosionssteg, liksom det rektangulära jobbet.

Kör `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` för ett 20 mm brett, 1 mm djupt inåtgående hack. Jobbet `NOTCH20` går in vid X−20 Y0 från hålet vid X−30 Y0. Den nominella hackspetsen ligger vid X0 Y9. Jobbet öppnas med noll erosionssteg, liksom de andra jobben.

Kör `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` för en dynöppning. Skriptet väljer den kompletta övre randen av en 60 × 60 × 20 mm platta i ett 70 × 70 × 20 mm detaljämne. Den 38-sidiga öppningen har raka väggar vid X±12.5 och fasetterade halvcirkelformade ändar. Jobbet `DIE20` går in i väggen vid X−12.5 Y0 från hålet vid X−5.5 Y0. Det öppnas med noll erosionssteg. Dess uppställningsskript är stansuppställningen med dynsidan.

## Gruppera infångade stansar

Använd en uppställning med 20 mm detaljämne och två till nio kompletta modellerade stansar. Skapa en **Wire Contour** för varje stans. Välj stansmodellen, trådsidan **Punch** och samma trådverktyg och villkor **AGIE_QN2** för alla. Ge varje operation ett eget trädningshål, och bekräfta infångningen separat för varje stans. Varje modell måste vara stansen för en operation. En annan modell, en placerad ritning, en dynöppning, en öppen avkapning eller en tionde operation avvisas.

Håll ett fritt band längs X eller Y mellan de kompletta skärområdena för varje par av stansar, även av två stansar som inte ligger intill varandra i programmet. Området för varje stans omfattar soliden, trädningshålet, anloppet på 3 mm, grovbearbetningens yttersta hörn i 20 mm-raden och den 0.125 mm trådradien. CamCraft avvisar jobbet när två områden inte är åtskilda, och meddelandet namnger de två arbetena. Den här kontrollen kan avvisa vissa säkra nästlade eller diagonala upplägg.

Välj ett nytt jobbnamn med upp till sju bokstäver och siffror. Posten lägger till en siffra till namnet för varje ISO-objekt, till exempel `PAIR201.ISO` och `PAIR202.ISO`. Den enda SBR listar alla ISO-objekt, och den enda SBL har en grupp med arbetena `CUT1`, `CUT2` och så vidare i programmets ordning. Alla arbeten använder detaljämnets origo och den enda begärda kvaliteten. Varje arbete öppnas med noll erosionssteg. Tilldela TECCUT till varje arbete. I styrsystemets förhandsvisning, kontrollera profil- och separationssekvensen och trädningshålet för varje arbete. Styrsystemet kan slutföra profilsticken för alla stansar innan det startar deras separationsskär.

Kör originalexemplet från repositoriets rot:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

Den vänstra rektangulära stansen startar vid X-30 Y0. Den högra femsidiga stansen startar vid X1 Y0. Kopiera alla fyra filer i katalogen `PAIR20` tillsammans.

Exemplet med tre stansar skriver ett jobb `TRIO20` med fem filer. Rutnätsexemplet placerar nio rektangulära stansar på 32 mm delning på ett 120 × 100 × 20 mm detaljämne och skriver elva filer i katalogen `NINE20`. Varje stans startar 13 mm till vänster om sitt centrum.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Posta en rak öppen avkapning

Använd 20 mm kallarbetsstål, Berco Cut 0.25 mm och AGIE_QN2. Modellera den behållna soliden som ett prisma med full höjd. Välj den raka väggkanten som är parallell med X eller Y och som når det rektangulära detaljämnets motsatta ytor. I **Geometry**, välj **Left** eller **Right** så att skåran ligger på spillsidan när den valda kedjan genomlöps. Avmarkera **Start hole stated**. AgieVision-posten förlänger varje ände av det nominella skäret med 4 mm in i tomskär. Den använder ett separat vinkelrätt anlopp i varje ände.

Spänn fast de båda resulterande styckena var för sig med klämmor. Håll klämmorna fria från hela trådens verktygsbana, 4 mm-svansarna och båda 3 mm-anloppen. Grovbearbetningssticket skär av kapbiten före tre ytterligare trimningar. Med bara en fångare kan kapbiten fortfarande röra sig. Centrera detaljämnet på mittpunkterna av de installerade X- och Y-slaglängderna. I **Passes**, bekräfta **Both pieces clamped through all passes** och **Stock centered in installed XY travel**. Posten kontrollerar tomskärssvansarna, anloppspunkterna, arbetets origo och trådens arbetsområde mot det centrerade rörelseområdet på 350 × 250 mm. Den använder grovbearbetningens offset i 20 mm-raden (0.245 mm) plus den 0.125 mm trådradien. Använd ett säkerhetsavstånd för utlopp på 3.6 mm eller mindre.

Välj **Agie Wire EDM (AgieVision)**, sätt **Separation cut length (mm)** till noll och välj en ny utdatakatalog. Kontrollsystemet växlar förflyttningen tvärs över detaljen i på varandra följande stick. Efter TECCUT är de fyra sticken i 20 mm-raden offset 0.245, 0.155, 0.140 och 0.134 mm mot spillet. Granska den formella kontrollen och de plottade fyra skärsticken före bearbetning.

Kör valfritt originalexempel från repositoriets rot:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Exemplen väljer motsatta sidor av ett syntetiskt 80 × 60 × 20 mm detaljämne. Vart och ett skriver ett AgieVision-jobb, med namnet `LOWER20` eller `UPPER20`. Varje jobb öppnas med noll erosionssteg och inget separationsskär. Det vänstra jobbet har sidan `c_left` och det högra jobbet har `c_right`. Inkörningspunkten `stp1` och utkörningspunkten `stp2` ligger 4 mm bortom detaljämnets motsatta ytor och 3 mm åt spillsidan av linjen. Tilldela den matchande TECCUT-raden på styrsystemet före den formella kontrollen.

## Stans från en DXF-cirkel eller racetrack

Skapa ett lådformat detaljämne med 20 mm tjocklek, importera en DXF-profil och placera den på detaljämnets översida. Skapa en infångad vertikal **Wire Contour**-stans. I **Geometry**, välj den slutna kedjan av stansens kontur. Kedjan måste vara en DXF `CIRCLE`, eller en racetrack av två raka linjer och två tangerande halvcirkelformade `ARC`-entiteter med samma radie. De raka sidorna måste vara minst 6 mm långa. Övrig geometri i ritningen måste hålla sig fri från skäret.

Generatorn och trådlagarna använder en polygon som innesluter varje verklig båge inom 0.000025 mm. AgieVision-ISO-objektet har de nominella bågarna: `G03`-block med de exakta bågcentrumen som inkrementella `I`- och `J`-värden. Styrsystemet tillämpar sitt eget trådoffset. Uppställningsskriptet är den modellerade stansens.

AgieVision-jobbet har dessa begränsningar:

- Racetracken har raka sidor parallella med X eller Y. Placera trädningshålet minst 3 mm utanför en rak sida, med minst 3 mm av den sidan på var sida om den vinkelräta inkörningen.
- Cirkeln har en radie från 6 till 15 mm. Placera trädningshålet på en horisontell eller vertikal radie, minst 3 mm bortom cirkeln. ISO-objektet börjar vid den punkten på cirkeln och har två halvcirklar. Styrsystemet tillämpar 1 mm-separationen längs cirkeln.
- Centrumen, radien och bågändarna måste ligga på det femdecimaliga ISO-rutnätet.
- Detaljämnet måste ha minst 0.4 mm bortom varje bågextrempunkt, och det fullständiga hålet måste ligga inuti detaljämnet. Resten av ritningen måste förbli utanför samma område.

Dynöppningar med bågar, andra detaljämneshöjder och grupper avvisas. Kör originalexemplen från repositoriets rot, vart och ett med en ny destination:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

`RACE20`-jobbet har en R10-racetrack, flyttad och roterad 90 grader, med ändlockens centrum vid X−6 Y1 och X10 Y1. `CIRCLE20`-jobbet har en R10-cirkel med hålet vid X−17 Y0. `NORTH15`-jobbet har en R15-cirkel med hålet vid X0 Y22.

## Stans från en konvex DXF-slinga av tangerande linjer och bågar

En sluten DXF-kedja av `LINE`- och `ARC`-entiteter som inte är en cirkel eller en racetrack kan också vara en stans. Välj kedjan som för en racetrack. Dessa villkor gäller:

- Varje skarv måste vara tangerande, och slingan måste vara konvex: varje båge svänger moturs runt stansen, med högst 180 grader. Bågarna kan ha olika radier från 0.5 till 20 mm.
- Slingan har minst en rak sida och högst 128 segment.
- Minst en rak sida är parallell med X eller Y. Placera trädningshålet minst 3 mm utanför den sidan, med minst 3 mm av den sidan på var sida om den vinkelräta inkörningen. De andra sidorna kan vara snedställda.
- Alla skarvar och bågcentrum måste ligga på det femdecimaliga ISO-rutnätet. Postprocessorn kontrollerar den exakta kvadrerade radien i båda ändarna av varje båge och den tangerande riktningen vid varje skarv i rutnätsenheter.
- Detaljämnet måste ha minst 0.4 mm bortom varje extrempunkt på slingan, och det fullständiga hålet måste ligga inuti detaljämnet. Resten av ritningen måste förbli utanför samma område.

Generatorn och trådlagarna använder en polygon med upp till 2,048 (tvåtusenfyrtioåtta) hörn som innesluter varje verklig båge inom 0.000025 mm. AgieVision-ISO-objektet behåller varje nominell ändpunkt och varje bågcentrum. Styrsystemet tillämpar sitt eget trådoffset på varje båge och varje raksträcka.

Kör originalexemplen från repositoriets rot, vart och ett med en ny destination:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

`ROUND20`-jobbet har fyra hörnbågar med omväxlande radier på 6 och 4 mm, och hålet vid X0 Y−21. `THREEARC`-jobbet har tre bågar med R5 som spänner över ungefär 143.13, 126.87 och 90 grader, en snedställd rak sida, och hålet vid X12 Y−12.

## Dynöppning från en DXF-kedja av linjer och bågar

En sluten DXF-kedja av `LINE`- och `ARC`-entiteter kan vara en dynöppning i en 20 mm platta. Öppningen kan ha en inåtgående form: delar av plattan kan skjuta in i den. Sätt trådsidan till **Die**, välj kedjan som för en stans, lägg trädningshålet inuti öppningen och sätt **Freed piece captured**. Dessa villkor gäller:

- Varje båge ansluter tangerande till sina grannar. Bara två raka väggar kan mötas i ett skarpt hörn.
- Ett skarpt hörn där plattan skjuter in i öppningen godtas: styrsystemet för tråden runt det. Ett skarpt inre hörn i plattan underkänns om grovbearbetningsoffsetet (0.245 mm) lämnar mer än 0.002 mm vid vertex. Använd en avrundning där.
- En båge som svänger moturs i den motursgående öppningen (en inre avrundning i plattan) måste ha en radie större än grovbearbetningsoffsetet, 0.245 mm. Styrsystemet avvisar inte en mindre båge: det utelämnar den bågen ur varje stick vars offset är större, och skär ett skarpt hörn. CamCraft avvisar den. Alla bågar har radier från 0.5 till 20 mm.
- Väggar som inte är grannar ligger mer än två grovbearbetningsoffset plus det längsta grovbearbetningshörnet ifrån varandra, ungefär 1 till 1.2 mm.
- Minst en rak vägg är parallell med X eller Y. Placera hålet minst 3 mm innanför den väggen, med minst 3 mm av väggen på var sida om den vinkelräta inkörningen. Det fullständiga 2 mm-hålet är mer än 1 mm från varje vägg, och det raka anloppet håller sig mer än 0.4 mm från varje annan vägg. CamCraft går in vid den närmaste sådana väggen.
- Alla skarvar och bågcentrum måste ligga på det femdecimaliga ISO-rutnätet, med lika kvadrerade radier i båda ändarna av varje båge. Styrsystemet flyttar centrum för en båge vars radier skiljer sig något och plottar ingen verktygsbana när de skiljer sig mer.
- Lämna minst 0.4 mm platta mellan varje vägg och bågextrempunkt i öppningen och detaljämnets kant. Annan ritningsgeometri får inte röra vid eller gå in i öppningen.

ISO-objektet listar den nominella öppningen moturs från inkörningen med `G01`-, `G02`- och `G03`-block och inkrementella `I`/`J`-centrum. Uppställningsskriptet är dynuppställningen (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

`REENT20`-jobbet har R2-hörn, en tand med två skarpa spetsar på den högra väggen, en tunga med en rund R4-spets på den övre väggen, och hålet vid X0 Y−7. På en offlinekopia av styrsystemets programvara importerade jobbet med noll steg, tog TECCUT-raden för 20 mm och klarade FORMALCHECK. Plotten visade grovbearbetningssticket inuti öppningen, en koncentrisk båge för varje avrundning, en rund sväng vid varje tandspets och 1 mm-separationen före inkörningen.

## Öppna jobbet i styrsystemet Agie Control

Håll alla filer i jobbkatalogen samlade. En stansgrupp har ett ISO-objekt för varje arbete: importera vart och ett av dem. I styrsystemets filhanterare, öppna **Imp/exp** och importera ISO-objektet till **ISO Sys**. Importera sedan SBL till **SBL Sys** och behåll matchande SBR bredvid SBL. I arbetsstyckeslistan, välj **New workpiece → Script Files**, markera den importerade SBL och bekräfta med **OK**.

Välj det nyskapade stycket. Efter en upprepad import kan ett tidigare stycke behålla sina bearbetningssteg. Stäm av det nya arbetets ISO-geometri och trädningshål mot uppställningen. Kontrollera att det nya arbetet visar **[0]**. I det här läget bör **FORMALCHECK** rapportera odefinierad teknologi.

1. Öppna **Work Details** för det nya arbetet. Verifiera stål **0001**, tråd **Berco Cut 0.25**, den detaljämneshöjd du valde (**15**, **20**, **40** eller **80 mm** för en stans, **20 mm** för en dyna) och den effektiva arbetskvaliteten. De begärda **CCB030**-värdena är **Ra 0.30**, **Te 1.50** och **Tkm 1.00**, med tre alternativ inaktiverade. För **CCB035** är det begärda Ra **0.35** och hastighetsalternativet är aktiverat. Kontrollera de två alternativ som styrsystemet visar. En resident kvalitet med samma namn kan ha olika värden.
2. Om något synligt värde avviker, använd **Quality → Define** på detta arbete för att välja de begärda värdena. Bekräfta de effektiva inställningarna innan du fortsätter.
3. Öppna **Technology**, välj **TECCUT** och välj **Assign** på den matchande raden. Granska de genererade stegen. Grovbearbetningsoffseten och trimoffseten måste stämma med raden för den valda detaljämnestjockleken i [QN2-offset efter detaljämnestjocklek](#qn2-offsets-by-stock-thickness), i den ordningen. Postgranskningen namnger samma fyra offset. För **CCB035**, kontrollera teknologinamnet och de fem offseten under **Begär Ra 0.35 µm för en stans på 20 mm** i stället. En dynplatta och en öppen avkapning är alltid 20 mm tjocka, så de använder raden för 20 mm. För 20 mm detaljämne är offseten **0.245, 0.155, 0.140 och 0.134 mm**.
4. Kör **FORMALCHECK**. Granska fel och varningar. Spara stycket och kör **GRAFICHECK**. Kontrollera den installerade XY-referenspunkten och rörelseområdet, anloppet från hålet och kompenseringen: utanför en stans, inuti en dynöppning. Verifiera 1 mm-separationsavsnittet, trimningssekvensen och stödet för frigöring av stansen eller kärnan. CamCraft kommenderar inte en manuell paus före skärningen av separationsavsnittet.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=sv&commit=485ba2026fa8702e87091060be95f53cab10e857) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=sv&commit=485ba2026fa8702e87091060be95f53cab10e857).
