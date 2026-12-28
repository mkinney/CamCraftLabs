+++
title = "2D-operationer för fräsning"
description = "Ett avsnitt för varje typ av 2D-fräsning och hålbearbetning: vad den är till för, dess viktigaste inställningar och standardvärden, vad den väljer och de avvisningar du troligast stöter på."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för typerna i grupperna **Milling 2D** och **Drilling** i menyfliksområdet för [operationer](@/guide/operations/_index.md) (se [Sondering](@/guide/operations/operations-probing.md) för Probe). Information om själva flikarna och om vad ett klick väljer finns på den sidan. Vad en avvisning innebär i allmänhet beskrivs i [Tolka en avvisning](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett dokument i tum), matningar i mm/min (in/min). Standardvärdena nedan är de som en nyskapad operation börjar med: matning 1200, matning vid nedstick 300, medfräsning på, frigångsplan 25 ovanför detaljämnets överyta, överkant vid modellens överkant, botten vid modellens botten, skärdjup 5, sidosteg 3 och, för de typer som har ett sådant, ett återdragningsplan 10 ovanför detaljämnets överyta. En operation som byter typ behåller de värden den redan hade. Fickfräsning, 2D Adaptive och 2D Offset sätter sin spiralformade inkörning till 0.4 x verktygsradien när de skapas med ett verktyg.

Varje typ kontrollerar sitt verktyg. Planfräsning, Kontur, Fickfräsning, Adaptive, Offset, Spår, Spår med trochoidfräsförfarande, Circular och Urborrning skär med en ändfräs med plan ände eller en fräs med hörnradie. Ett spår med en **Floor radius** (ett spår med rundad botten) skär med en ändfräs med kulände. Trace och Gravering godtar vilken fräs som helst eller ett koniskt verktyg. V-Carve godtar endast en fasfräs (V-stickel). Spår med motsläppning (Slot Undercut) godtar endast en T-spårfräs, kilspårsfräs, laxstjärtsfräs eller lollipop-fräs. Ett felaktigt verktyg avvisas med ett meddelande som nämner verktyget vid namn ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), och för ett dokument utan lämpligt verktyg visas en uppmaning att lägga till ett i verktygsbiblioteket.

Använd Ctrl+klick för att bygga upp ett val av geometri från flera kanter. CamCraft godtar den första kanten även om den kanten ensam inte kan definiera ett område; **Generate** kontrollerar det färdiga valet. En aktiverad begränsningsrad (Boundary) godtar ytor och kanter oavsett verktygsfältets valläge. Dess öppna begränsning kan innehålla separata kedjor som behåller området mellan sig. Kedjor som korsar eller vidrör varandra eller är tvetydiga avvisas; Kontur följer fortfarande en enda öppen begränsningskedja. Include- och Exclude-begränsningar måste fortfarande vara slutna. En Include- eller Exclude-begränsning kan också vara en sluten kedja eller ett helt lager i en placerad DXF-skiss. En öppen kedja där avvisas med ett meddelande som anger den ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

En begränsning begränsar verktygsbanan, annars avvisas den. I en urfräsande operation, till exempel 2D Pocket (fickfräsning), gäller att en Include som ligger helt inom det område som redan bearbetas "adds no area, so it limits nothing" (tillför ingen area och begränsar därför ingenting) och avvisas, med ett meddelande som anger den, när du genererar: ange den i stället som **Boundary** för att hålla skäret innanför den slingan. En begränsning som ses från kanten längs operationens verktygsaxel avgränsar ingen area där, och den avvisas när du anger den. En verktygsbana som sparades före den här regeln visas som **Stale** en gång och genereras sedan igen.

Under **Geometry > Boundary > Tool** flyttar **Inside boundary offset** den valda kanten eller ytslingan före verktygets inneslutning: ett positivt värde utvidgar området utåt och ett negativt värde krymper det. **Outside boundary offset** flyttar endast gränsen på detaljämnets sida för en öppen begränsning; den valda kanten ligger kvar. Till exempel drar Outside boundary offset -2 mm in tomskärssticken 2 mm utan att flytta kanten på detaljsidan. Ett slutet område har ingen yttersida, så inställningen har ingen effekt där. Korsande eller tvetydiga begränsningar avvisas fortfarande; rätta till valen i stället för att lägga till en offset.

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

<a id="dxf-profiles"></a>

## DXF-profiler

En DXF-profil hör till detaljämnet i en uppställning; den är inte en solidmodell. Se [Placera en DXF-profil](@/guide/set-up/setups.md#place-a-dxf-profile). En 2D-operation kan ange profilen som sin källa. **2D-kontur, 2D-fas, Trace, Gravering, Spår, Spår med trochoidfräsförfarande, 2D-fickfräsning, 2D Adaptive och 2D-offset genererar från valda kedjor eller lager.** Andra 2D-typer, däribland planfräsning, avvisar med ett meddelande som anger typen och lämnar ingen verktygsbana. 2D-kontur, 2D-fas, Trace och Gravering genererar även från en hel profil. Fasning kräver slutna ritade kedjor: en öppen ritning anger ingen materialsida. Om du vill fasa en öppen kant på detaljen väljer du i stället den kanten på modellen; en öppen modellkant får sin sida från väggen under den. Kontur, Trace och Gravering stöder även öppna kedjor, med sina egna begränsningar. En hel profil avvisas som källa för 2D-fickfräsning, Adaptive och Offset. Välj i stället de avsedda slutna kedjorna eller ett lager. Spår och Spår med trochoidfräsförfarande kräver en vald spårkontur eller centrumlinje, inte hela profilen. En operation skär en kedja: skapa en operation för varje spår i ett lager. En centrumlinje kan vara rak eller krökt (linjer och tangerande bågar, se Spår nedan). En sluten kedja tolkas alltid som en spårkontur, aldrig som en centrumlinje. Wire Contour, som ligger utanför fräsningsgruppen, stöder en vald sluten kedja, förutsatt att den klarar kontrollerna för tråd och detaljämne. En profil har varken överkant eller botten från en modell: använd höjdreferenser mot detaljämnet eller fasta höjdreferenser. Lutade 3+2-operationer på profiler avvisas.

För [2D Chamfer](#2d-chamfer) (fas) ger en ritad kedja inget tillstånd att fasa en detalj som ska behållas. Kontrollen av överlappning i hela valet använder de samplade områdena, med den marginal för kurvor och rutnät som beskrivs nedan. Den är inte ett exakt skärningstest för de ursprungliga kurvorna. Identiska kedjor och nästlade kedjor med en gemensam begränsning avvisas också. Dessa kontroller tillämpas före generering vid varje spetsoffset och materialsida, även Auto. Samplade områden som är åtskilda, strikt nästlade, vidrör varandra längs en kant eller i en punkt är fortfarande tillåtna, förutsatt att de klarar kontrollerna nedan av sida, verktyg och offsetfrigång. Analytiskt nästlade kurvor som ligger närmare varandra än deras samplingsfel kan få samplade begränsningar som korsar varandra och då avvisas. Mycket små vikningseffekter i rutnätet (aliasing) kan också göra att en verklig beröring avvisas som sammanfallande begränsningar; det finns ingen garanti för att varje verklig beröring eller nästlad kurva kan genereras.

## Bottenmaterial

Under **Heights** i **Face**, **2D-kontur** eller **2D-fickfräsning** ställer du in **Bottenmaterial** för att justera den sista skärnivån. Ett positivt värde lämnar material ovanför **Bottom Z** eller **Cut Z**. Ett negativt värde skär under den höjden där kontrollerna av detalj, detaljämne och fixtur tillåter det. Noll behåller de vanliga skärnivåerna. **Stock to leave** anger fortfarande den radiella arbetsmånen på väggen. CamCraft avvisar en sista nivå på eller ovanför operationens **Top Z**. Om arbetsmånen för **Face** inte är noll slår du på **Stage down to Cut Z** och ställer in **Top Z** och **Stepdown**. **Top Z** ger CamCraft en uttrycklig gräns för det sista skäret. För **Face** i ett enda plan utan **Top Z** låter du **Bottenmaterial** stå på noll.

Äldre projekt och skärrecept utan sparad **Bottenmaterial** läses in med noll. Ett bibliotek som innehåller någon arbetsmån som inte är noll använder version 2 av skärrecept. En äldre CamCraft avvisar hela biblioteket så länge något recept i det har en arbetsmån som inte är noll. Ett bibliotek där alla arbetsmåner är noll använder version 1.

## Planfräsning

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vy uppifrån av parallella planskärningsstick över detaljämnets överyta.](../../../operation-paths.svg#Face)

**Till för:** att avlägsna materialet ovanför detaljen, vanligtvis den första operationen. En ny planfräsning skär i steg från detaljämnets överyta ned till detaljens överkant. Starten och utkörningen är **Automatic**. I den öppna gruppen **Geometry** skriver **Pick start** eller **Pick exit** och ett klick på detaljen eller detaljämnet in punkten; generatorn fäster den vid ett hörn på ytan. **Type X Y** utgår från det automatiska hörnet. Välj denna operation framför en fickfräsning när det område som ska bearbetas är hela detaljämnets överyta, inte ett område inne i detaljen.

**Val:** inga krävs. Som standard planfräser den detaljämnets hela kontur; val begränsar den till ett mindre område.

När du väljer en yta visar höjdförklaringen i vyporten en rad **Picked face** under **Cut**: ytans höjd och materialet ovanför den. Raden ändrar ingen höjd. Om valet inte ger något plan anger raden varför och vad du ska välja i stället. Till exempel har en "open body" (öppen kropp) ett hål i sitt gallernät: reparera gallernätet eller välj en yta på en sluten kropp. I en smal vy använder raden två rader, eller visar bara höjden eller orsaken.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Cut Z | modellens överkant + 0 (detaljämnets överyta + 0 när ingen detalj är inläst) |
| Höjder | Stega ned till skärnivån Cut Z (Top Z, skärdjup) | på: Top Z tomt (från detaljämnets överyta), skärdjup 0.5 mm |
| Höjder | Bottenmaterial | 0 |
| Stick | Sidosteg (avstånd i Y) | 3 |
| Stick | Hål | Lyft över (eller Tomskär över luft, lyft över öar; Skär rakt igenom) |
| Stick | Sticket börjar vid | Auto, används inte: raderna går från kant till kant, så det finns ingen ordning inifrån eller utifrån |

Under **Passes** slår du på **Arc turns at row ends** för att runda av vändningarna mellan planskärningsraderna. Med **Arc radius = half the row spacing** blir vändningen en halvcirkel där den får plats. Om du vill ange en mindre **Arc radius** avmarkerar du den kryssrutan. Där det finns utrymme förbinder CamCraft två kvartsbågar med en rak rörelse utanför planskärningsområdet.

**Do not touch** finns under **Geometry > Boundary > Boundaries**. Välj **Pick protected**, välj ytor eller kantkedjor på modellen, välj sedan **Done** och **Apply**. **Clearance** lägger till ett säkerhetsavstånd runt hela verktygsenheten (spånkanaler, skaft och verktygshållare). Planskärningsraderna stannar före skyddade objekt när varje nivå behåller tillräckligt säkert utrymme; materialet där förblir inte planskuret. När ett skyddat objekt blockerar en eller flera av de lägre planskärningsnivåerna, så att planskärningen skulle stanna ovanför **Cut Z**, avvisar CamCraft operationen och anger dess namn (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) i stället för att stanna för tidigt med bara en anmärkning. När ingen nivå har säkert utrymme för planskärning avvisar CamCraft med `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Skyddade objekt förblir markerade medan operationen är vald.

**Den största sidomatningen.** En planfräsning avvisar en sidomatning som är bredare än vad dess verktyg bearbetar i en rad: en ribba av obearbetat material skulle bli stående mellan två rader. En pinnfräs bearbetar sin diameter. En fräs med hörnradie bearbetar sin plana del, det vill säga diametern minus två hörnradier: en 10 mm fräs med 1 mm hörnradie tar högst 8 mm. En planfräs med vändskär bearbetar sin skärdiameter vid spetsen (DC) minus två nosradier, inte den större diametern upptill på skäret: en 45 graders fräs med DC 50 och en 0.8 mm nos tar högst 48.4 mm. En ny planfräsning börjar på 3 mm för alla verktyg, så ange en mindre sidomatning för en 2 mm pinnfräs. En planfräsning som bara kräver en rad läser inte av någon sidomatning.

**Vad den plana delen inte når.** En fräs med hörnradie eller en fräs med ställvinkel lämnar material ovanför Cut Z där dess plana del inte når: längs en vägg, längs kanterna på en yta som är bredare än den plana delen men som tas i en enda rad, och bredvid ett överbryggat hål. Operationen visas då som ofullständig, och dess anmärkning anger storleken: bredden på ett band, höjden och bredden på en hörnrygg, eller ytan bredvid hålen. En plan pinnfräs lämnar ingen sådan rygg.

**Vanliga avvisningar:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (sidosteget lämnar band som verktyget inte kan nå); "staged facing needs a positive stepdown" (stegvis planskärning kräver ett positivt skärdjup); "Top Z (first cut level) is below Cut Z" (nivån för det första skäret ligger under Cut Z); "clearance plane not above the first cut level" (frigångsplanet ligger inte ovanför den första skärnivån); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (kan inte planskära ned till Cut Z utan att gå in på skyddade objekt).

<a id="2d-contour"></a>

## 2D-kontur

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vy uppifrån av en offsetprofil som följs runt en vägg.](../../../operation-paths.svg#Contour)

**Används för:** en vägg, invändig eller utvändig, som följs på en uppsättning nivåer: profiler, knastar och urborrningar. Välj den i stället för en fickfräsning när bara väggen behöver bearbetas.

**Val:** ytor eller slutna kantkedjor för väggen; en öppen kedja kan läggas till som en öppen begränsning.

**Sidan Contour.** 2D-kontur har en sida med en kolumn, inte flikar. Ett statusfält överst visar ett statusord: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** eller **Blocked**. Under det finns inställningarna i sex hopfällbara grupper: **Tool and cutting data** (verktyg och skärdata), **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** och **Accuracy and output**. En hopfälld grupp visar en sammanfattning av sina värden på en rad, och en grupp med ett problem visar en varningssymbol. Varje höjdrad (**Clearance**, **Retract**, **Top**, **Bottom**) visar under sig sitt resultat som Z i uppställningens arbetsoffset; där inget Z i arbetsoffset kan anges (ett vänt eller vridet koordinatsystem, eller ett för detalj i spindeln) visar den världskoordinatens Z och förklarar varför. **Generate**, **Apply** och **Close** finns längst ned på sidan; **Rename**, **Clear toolpath**, **Discard edits** och **Delete operation** finns i sidans meny för fler alternativ.

**Finish in this operation** (gruppen Passes) skär en färdigbearbetningssekvens efter sticket för grovbearbetning. När alternativet är av har operationen ingen post för färdigbearbetning. När det är på börjar den med en **Finish allowance** (`A`) på 0.25 mm (det radiella material som sticken för färdigbearbetning avverkar utöver **Stock to leave** `S`), **Finishing passes** (`N`) 1 (1 till 64) och **Spring passes** 0 (0 till 4).

- **Radiella band:** bandet för grovbearbetning skär vid `S + A`, varje stick för färdigbearbetning `i` (`1..=N`) skär vid `S + A * ((N - i) / N)` så att det sista sticket för färdigbearbetning hamnar på `S`, och varje fjäderstick upprepar den sista banan längs väggen vid `S`. Det slutliga **Stock to leave** (`S`) blir kvar på väggen och botten. Till exempel ger `S = 0` mm, `A = 0.30` mm, `N = 2` och `1` fjäderstick banden arbetsmånerna `0.30, 0.15, 0, 0` mm: bandet för grovbearbetning lämnar `0.30` mm, stick 1 för färdigbearbetning lämnar `0.15` mm, stick 2 för färdigbearbetning skär till `0` mm (`S`), och fjädersticket upprepar den banan längs väggen vid `0` mm. Med `S = 0.10` mm och samma `A`, `N` och fjäderstick är varje band `0.10` mm större (`0.40, 0.25, 0.10, 0.10`), och `0.10` mm bearbetningstillägg blir kvar; arbetsmånen för färdigbearbetning `A` är materialet mellan bandet för grovbearbetning och `S`, inte det slutliga materialet som lämnas kvar.
- **Matning för färdigbearbetning:** **Override finish feed** (gruppen Tool) kopierar det aktuella värdet för **Feed** till **Finish feed** när det aktiveras och håller det sedan oberoende av senare ändringar av **Feed**; om du avmarkerar det ärver sticken för färdigbearbetning och fjädersticken **Feed** igen. Det åsidosatta värdet finns kvar i operationen medan sekvensen är av.
- **In- och utkörningar, återdragningar och avvisningar:** varje band återanvänder operationens inställningar för in- och utkörning och gör en återdragning till frigångsplanet mellan de radiella banden. De befintliga begränsningarna för fräsens radiekompensering (G41/G42) gäller, och om ett senare band inte kan skäras rent avvisas operationen, och dess namn anges.
- **När du ska använda en separat operation:** använd separata operationer för grovbearbetning och färdigbearbetning när färdigbearbetningen kräver ett annat verktyg eller en annan strategi för inkörning, och använd ett separat stick för färdigbearbetning med **2D-fickfräsning** vid urfräsning av en ficka i stället för att upprepa en bana som rensar hela ytan. Apply skickar värdena via samma ångringsbara redigering som MCP, och ett felaktigt värde avvisas, och dess namn anges.

För en placerad DXF-profil har varje öppen skisskedja ett val mellan **Centerline**, **Left** och **Right** under **Per-chain overrides**. Left och Right placerar verktygets centrum en fräsradie plus **Stock to leave** från kedjan. Det första primitivet i importordningen som tillhör kedjan bestämmer dess riktning. Direkta element kommer före expanderade INSERT-element; ett blocks egna objekt kommer före nästlade INSERT-element. Spegling tillämpas före detta val. Primitiv med blandade riktningar har ingen entydig ritad riktning, så kontrollera de rapporterade ändpunkterna och förhandsvisningen. Left och Right använder den riktningen efter **Reverse**; om du ändrar operationens inställning för medfräsning ändras skärriktningen, inte den valda fysiska sidan. Centerline behåller den befintliga banan på kedjan. Ett uttryckligt val av Left eller Right har företräde framför operationens inställning Side för den kedjan. Slutna skisskedjor behåller sina val Auto, Inside och Outside.

Om du väljer geometri på nytt eller byter källa tas ärvda val av Left eller Right bort för kedjor som inte längre är valda; Undo återställer källan och dess val tillsammans. Gamla inaktiva rader med Inside, Outside eller Reverse har ingen effekt. En uttryckligen angiven rad med Left eller Right måste ange en vald öppen kedja; annars avvisas den och namnet anges, även efter att ett projekt har öppnats. Om den valda profilen inte kan läsas behåller CamCraft sina val och rapporterar läsfelet i stället för att rensa dem utan att meddela det.

MCP använder samma inställning i `set_operation_geometry`: ett val av typen `sketch_chain` kan innehålla `"side":"left"` eller `"side":"right"`, med valfritt `"reverse":true`. Utelämna `side`, eller ange `null`, för en öppen centrumlinje. För en öppen skisskedja returnerar `list_features` `drawn_start` och `drawn_end` i världskoordinater. Välj Left eller Right sett från `drawn_start` mot `drawn_end` och tillämpa sedan Reverse. Båda fälten är null för en sluten kedja. De äldre fälten `start` och `end` behåller sin kanoniska ordning för befintliga klienter och för oförändrad rörelse längs en centrumlinje utan angiven sida; de anger inte riktningen i ritningen. Inside eller Outside på en öppen kedja och Left eller Right på en sluten kedja avvisas, och kedjans namn anges. Dessa val per kedja ändrar inte reglagen för materialsida under **Boundaries** och gäller inte 2D-fasning.

En skisskedja med vald sida som vidrör sig själv, går tillbaka längs sig själv eller har en vikt offset avvisas, och kedjans namn anges. Dess huvudbana, nedmatning, in- och utkörningar och deras förlängningar måste på skärdjupet gå fria från de valda slutna väggarna och de öppna väggarna med vald sida med fräsradien plus **Stock to leave**. Toleransen för tangering är det minsta av 0.01 mm och halva den offseten; verklig kontakt avvisas fortfarande. En in- eller utkörning som korsar en annan del av den väggen avvisas även i jobb med enbart detaljämne. Banor för slutna kedjor kontrolleras också mot de öppna väggarna med vald sida, inklusive höjden på källans överkant när den förs ned i skärningen. En avvisning anger väggen och den kedja som skärs, eller säger att det är en grupp när flera slutna slingor skärs i ett stick. Öppna centrumlinjer utan angiven sida är inte väggar och behåller sin begärda rörelse, men deras slutliga skär måste också gå fria från en vägg med vald sida i samma operation. Använd en separat operation för centrumlinjen om korsningen är avsiktlig. Utan någon öppen kedja med vald sida är beteendet oförändrat. Centrumlinjer utan angiven sida behåller också sina befintliga felmeddelanden för avvisning. Hållflikar och val av start- och utkörningspunkter på källan avvisas också för den banan. De befintliga kontrollerna av styrsystemets kompensering och slitagekompensering för öppna kedjor gäller fortfarande; in- och utkörningar, djupnivåer, inkörningar och förbindningsrörelser fungerar som tidigare. Granska förhandsvisningen och den genererade banan före postprocessningen.

De här tillagda väggkontrollerna använder kordaapproximationer, inte exakta avstånd till kurvan. CL-bågar begär en pilhöjd mellan korda och båge på 0.001 mm; samplingen av DXF-kedjor begär 0.0001-0.0005 mm, beroende på operationens tolerans. Varje samplare begränsar en båge till högst 1024 segment. När de begärda felen uppnås kan det verkliga säkerhetsavståndet vara omkring 0.0015 mm mindre än det samplade resultatet, utöver det som tillåts för snudd. På en mycket stor båge kan samplarens begränsningar göra dess kordor mindre noggranna. Kontrollen kräver då ett större säkerhetsavstånd, så den här gränsen gäller fortfarande. En vertikal (XZ eller YZ) inkörningsbåge kan avvisas strax ovanför materialet, inom två gånger sitt eget kordafel. Om kordorna i en öppen kedja med vald sida avviker för mycket för att kedjans egen körning ska kunna kontrolleras, avvisas kedjan med ett meddelande som namnger den. Dela upp den kurvan i kortare bågar. En sluten kedja avvisas inte bara av det skälet, utan först när ett skär med vald sida kommer nära den.

Om du ändrar den importerade geometrin, lagren eller ritordningen i en källritning blir en operation med en Left/Right-kedja inaktuell. Det gäller även kedjor som du inte har valt, och ändringar som behåller alla kedje-ID. Generera den igen.

Med **Do not touch** visar förhandsvisningen fortfarande den nominella körvägen. Den läser de skyddade objekten för att stämma överens med genereringens beslut; Generate kontrollerar den skärande verktygsbana som återstår efter att skyddade områden har klippt den. I en uppställning med lutad nollpunktsförskjutning kan förhandsvisningen visa en körväg som Generate avvisar.

| Grupp | Inställning | Standard |
|---|---|---|
| Geometry | Sida | Auto (Inside, Outside); Auto kan komma fram till Inside utifrån de valda ringarna, och meddelar då det |
| Höjder | Återdragning (mellan stick) | detaljämnets överkant + 10 |
| Höjder | Skärdjup | 5 |
| Höjder | Bottenmaterial | 0 |
| Stick | Bearbetningstillägg | 0 |
| Stick | Antal flikar / bredd / höjd | 0 / 5 / 1 |
| Inkörning / utkörning | In-/utfart | Linear, längd 8 (None, Arc, Tangential, Perpendicular) |
| Inkörning / utkörning | Inkörning | Plunge, skruvlinjeradie 1 |
| Noggrannhet och utdata | Tolerans | 0.01 |

En flik får inte vara högre än skärningen. När flikar är aktiverade avvisas en flikhöjd större än skärdjupet (Top Z minus Bottom Z) med ett meddelande som anger detta, till exempel "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", så att ett hopp över en flik aldrig kan stiga över frigångsplanet.

**Flikpositioner.** Som standard fördelas flikarna jämnt runt varje sluten ring. För att placera varje flik där jobbet kräver det anger du dess position som en X/Y-punkt i modellen: i MCP, `edit_operation` med `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (antalet måste vara lika med antalet positioner); projektfilen sparar dem under `picks.tabs`, och en sådan fil sparas som version 104 så att en äldre CamCraft avvisar den i stället för att fördela flikarna jämnt. Sidan Contour visar tills vidare bara antalet flikar. Varje position hör till den slutna ring som ligger närmast den - välj på väggen eller bredvid den, inom en och en halv verktygsdiameter plus bearbetningstillägget från fräsens bana - och en flik centreras där. Varje ring som skulle få flikar med antalet flikar - varje ring som skärs under flikens överkant, på en kontur för hela modellen ringarna i varje djupband - behöver minst en position: en ring utan någon position skulle kunna skära loss sin detalj, så konturen avvisas och avvisningens plats markerar den ringen. Bara en ring där ingen flik får plats står kvar hel under flikens överkant, på samma sätt som med antalet flikar. En avvisning anger en flik med dess nummer i listan. Fliken följer samma regel som en flik som ges med antal: dess bredd plus verktygsdiametern lämnas oskuren under flikens överkant, bredare där ett hörn eller en in- eller utfart kräver det för att bredden ska behållas, och den flyttas aldrig. En position där regeln inte kan uppfyllas avvisas med ett meddelande som namnger den, och inget skärs: utanför alla ringar, två flikar som överlappar eller växer ihop till en, en flik som är längre än sin ring, en ring som inte skärs under flikens överkant, en flik som ett annat skär skär in i. En startpunkt tillsammans med angivna positioner, en lutad (3+2) kontur, en DXF-skisskälla, öppna sträckor och **Do not touch**-objekt gör att angivna positioner tills vidare avvisas; att välja dem i vyporten och en lista på sidan Contour kommer i nästa etapp.

**Side Auto på en vald ring** läser detaljen på ringens egen nivå. Den tittar strax under överkanten och strax över underkanten av valens höjdintervall och frågar vilken sida som har material. Kanten på en ej genomgående urborrning skärs därför inifrån, trots att urborrningens botten fyller detaljens kontur sett uppifrån. Om de två nivåerna inte stämmer överens, eller om det finns material på båda sidor, avvisar Auto med ett meddelande som säger varför: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Ställ då in Side själv. Om ingen nivå visar material på någon sida (en plåtdetalj) avgör detaljens kontur.

En vald ring vars valda sida ligger inne i detaljen på varje nivå avvisas också, i stället för att bara det översta planet skärs i tomskär. Till exempel Outside på en hålvägg: meddelandet namnger ringen, detaljens överkant och åtgärden: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". En konturoperation (Contour) på hela modellen är oförändrad. Där en sådan konturoperation lämnar detaljämne stående mellan svepningarna av två konturer anger en anmärkning platsen och höjden ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). Verktygsbanan är densamma; rensa bort det materialet med en ficka, eller kontrollera att väggen kan stå kvar.

En öppen sträcka som väljs på en detalj skärs på sin tomskärssida, med en offset på verktygsradien plus bearbetningstillägget. För en sträcka som i stället väljs på detaljämnet väljer **Side** offsetriktningen: Inside går mot detaljämnet och Outside går bort från det. Auto går bort från detaljen; det kräver en detalj vars sida är entydig på varje nivå. En tvetydig sida avvisas. Kontrollera den genererade verktygsbanan innan du postprocessar. CamCraft avvisar en öppen sträcka vars tomskärssida växlar eller vars offset skär i den detalj som ska behållas. En sträcka med detaljen som källa och utan detaljmaterial bredvid sig körs längs centrumlinjen, och anmärkningarna för verktygsbanan anger det.

På **Passes** aktiverar du **Arc turns at corners** för att avrunda hörn som svänger mot tomskär. Hörn som svänger mot detaljen förblir skarpa, och anmärkningarna för verktygsbanan pekar ut dem. **Arc radius = tool radius** är den automatiska inställningen. Avmarkera den för att ange **Arc radius**.

En invändig **Ramp**-inkörning går ner längs infarten och ringen med inkörningsvinkeln. En ej angiven inkörningsvinkel betyder 3 grader, oberoende av länkvinkeln. Om det finns för lite plats för den rampen rapporterar verktygsbanan vad den ersatts med och använder nedmatningshastigheten. Läs de genererade anmärkningarna om inkörningen.

På en utvändig kontur går **Ramp** också ner längs infarten och ringen till varje nivå. **Helix** använder samma ramp, inte en spiralformad rundbana; en anmärkning för verktygsbanan förklarar ersättningen en gång. Standardvalet **Plunge** är oförändrat. Där flikar står på nivån, eller där infarten och ringen är för korta för rampvinkeln, använder verktygsbanan i stället en snuddande nedkörning vid infarten och anger skälet. Kontrollera de här anmärkningarna och den genererade nedfarten. Detta utlovar ingen ramp mellan alla ringar på samma djup.

En **Arc**-inkörning på en utvändig kontur går ner bredvid väggen, på en båge som slutar i det första skärets riktning. Snabbmatningen stannar vid **Plunge height** ovanför detaljämnets överkant (2 mm som standard), liksom för de andra inkörningarna. Verktyget går sedan ner till bågens början med nedmatningshastigheten. Hela bågen körs med skärande matning, även dess branta första del. För att göra bågen långsammare ställer du in **Entry feeds > Ramp / helix / arc feed**.

En ramp över en krökt eller bågformad infart stannar i infartens tomskär när nedstigningen får plats där, och går på ringen bara när infarten är tom eller för kort. Rampens bågsträckor skrivs som skruvlinjeformade bågar med operationens tolerans, inte som många korta raka kordor; rampvinkeln gäller på båda. Detta ersätter den tidigare rampen som fortsatte in på väggen.

Med kompensering i styrsystemet eller slitagekompensering (**In control (G41/G42)** eller **Wear (G41/G42)** under **Accuracy and output > Cutter compensation > Compensation**) avvisas Ramp- och Helix-inkörningar (**Entry > Type**) eller nivåövergångar (**Linking > Level to level**) med ett meddelande som namnger dem (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Eftersom rampen går ner längs infarten och ringen innan G41/G42 kopplas in, gäller styrsystemets register för fräsradie eller slitage inte för den nedfarten, som kan skära in i den färdiga väggen. Använd en **Plunge**- eller **Arc**-inkörning och -övergång, eller byt till kompensering med **In computer**; ta inte bort kompenseringskontrollen för att få fram en verktygsbana.

**Kompensering i styrsystemet och slitagekompensering på en öppen kontur.** **In control** och **Wear** fungerar även på en öppen kontur där det är känt på vilken sida materialet ligger: en skisskedja inställd på Left eller Right, en öppen begränsning med inneslutningen Inside eller Outside, och en öppen kantsträcka som valts på en detalj med material intill. En öppen centrumlinje har ingen vägg att göra offset mot och avvisas fortfarande, med ett meddelande som namnger den: en skisskedja utan inställd sida, en öppen begränsning på sin centrumlinje (inneslutningen On) eller en sträcka utan detaljmaterial intill. Välj **In computer** för dessa. G41/G42 aktiveras på vägen in och G40 upphäver på vägen ut, så in- och utfarterna behöver plats: en Perpendicular- eller Linear-infart/utfart som är minst lika lång som verktygsradien, eller, med en Arc- eller Tangential-infart/utfart, en förlängning **Before lead-in** och **After lead-out** (**Lead in / Lead out > Extensions**) på minst verktygsradien vardera. En Linear-infart/utfart sträcker sig förbi de öppna ändarna i tomskär, så ett smalt öppet spår kan fortfarande köras in och ut i parallella banor. Flikar, hörnrundningar, **Overlap past the start**, länkar som håller verktyget nere, inkörningar av typen Ramp och spiralformade inkörningar (Helix) samt lutade (3+2) uppställningar avvisas fortfarande vid kompensering i styrsystemet eller slitagekompensering, liksom en trimning genom **Do not touch** och ett innerhörn eller en båge som är för snäv för fräsen när kompenseringen sker i styrsystemet.

<div class="guide-pair">

![Verktygsbana för 2D-kontur utan infart som sticker rakt ned på arbetsstyckets hörn](../../../images/guide/op-2d-lead-before.png) *Före: Lead inställt på None sticker rakt ned på konturen.*

![Verktygsbana för 2D-kontur med en bågformad infart på sex millimeter som svänger in tangentiellt i väggen](../../../images/guide/op-2d-lead-after.png) *Efter: Bågformad infart går in tangentiellt från fritt material.*

</div>

**Vanliga avvisningar:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (urborrningen är smalare än verktyget – byt Side till Outside eller välj ett mindre verktyg); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (kan inte skära i mellanrummet vid (x, y): det är smalare än verktygets diameter); "a Contour's open boundary must be an open chain" (en konturs öppna begränsning måste vara en öppen kedja); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (kompenseringen följer inte med den typen av inkörning eller nivåövergång).

2D-kontur tar ytor och kanter för **Do not touch** (gruppen Geometry, **Boundaries**). Hela verktyget hålls fritt från dem i skär, in- och utfarter, länkar och instickningar. Ett skär som inte kan hållas fritt avvisas, med ett meddelande som namnger det.

**Färdigbearbetningssekvens.** Med **Finish in this operation** på (gruppen Passes) skär konturoperationen en färdigbearbetningssekvens på valda slutna ringar, på valda öppna sträckor och på källor av typen hela modellen och detaljämne. Grovbearbetningsbandet skär vid bearbetningstillägget plus **Finish allowance**. Färdigbearbetningssticken stegar sedan ned i lika stora delar till bearbetningstillägget, och varje efterstick skär vid bearbetningstillägget. Botten ligger kvar vid bearbetningstillägget i alla band. Grovbearbetningsbandet skär med **Feed**; banden för färdigbearbetning och efterstick skär med **Finish feed**, eller med Feed när inget eget värde är angivet, och matningen för in- och utfarter följer matningen för deras band. Varje band planeras på nytt med egna in- och utfarter och djupnivåer, och verktyget går upp till frigångsplanet mellan banden. Ett radiellt band skärs helt, med alla sina ringar, sträckor och djupnivåer, innan nästa band startar. Ett band som inte kan skäras gör att operationen avvisas, med ett meddelande som anger bandet och dess avstånd från väggen, till exempel `rough band 1 of 2 at 6.0000 mm from the wall`.

En urvalslista kan innehålla slutna ringar tillsammans med öppna sträckor. Varje radiellt band skär då först sina ringar och därefter sina sträckor, och verktyget går upp till frigångsplanet mellan de två. Flikar, objekt för **Do not touch**, kompensering i styrsystemet (Control) eller slitagekompensering (Wear), en 3+2-lutning och en DXF-skiss som källa avvisas i kombination med sekvensen, med ett meddelande som namnger dem, och skärs inte som ett enda stick.

**Startpunkt på en öppen sträcka.** En startpunkt som du väljer på en öppen sträcka på detaljen eller detaljämnet tas vid den ände av sträckan där skäret startar. Punkten är en punkt på sträckan, inte på verktygets bana. Ett val i den andra änden, längs sträckan eller på en start som två ändar kan göra anspråk på avvisas med ett meddelande som namnger det, och avvisningen anger vilken ände du ska välja.

**Oläsbara detaljer avvisas.** En konturoperation rapporterar inte längre ett skär, eller "the part is solid below it" (detaljen är solid under det), när en djupsektion av detaljen inte kan läsas. Banor för hela modellen, detalj, undvikande och valda objekt avvisas med ett meddelande som anger att sektionen inte kan läsas (till exempel ett öppet eller icke-mångfaldigt skal). En yttre kontur som normaliseras till ingenting tolkas inte längre som fri. Reparera eller importera om modellen och generera sedan igen.

**Verktyg som inte skär över centrum.** Ett verktyg som inte skär över centrum sticker ned vid en infart, eller från nivå till nivå, endast där hela dess cirkelyta går fri från det deklarerade detaljämnet i uppställningen. CamCraft bevisar detta mot en försiktigt tilltagen täckning av detaljämnet, utökad med detaljämnets gallernätsfel (för en rund stång ingår den verkliga rundningen mellan gallernätets kordor). Utan deklarerat detaljämne, eller där cirkelytan överlappar täckningen, avvisas nedsticket med ett meddelande som namnger det, och det gäller även ett detaljämne vars gallernätsnoggrannhet är okänd.

**Höjd för matningsstart.** Gruppen **Feed start** på fliken Lead in / Lead out, där en instickning går över från snabbmatning till matning, läses endast av 2D-kontur och 2D-fickfräsning. Alla andra typer av operationer avvisar en angiven höjd, med ett meddelande som namnger det (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** godtas fortfarande för alla typer. Ett projekt som sparats i en tidigare version med en angiven höjd på en annan typ öppnas med höjden tolkad som Auto och en inläsningsnotering som namnger operationen.

## 2D-fickfräsning

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vy ovanifrån av stick som rensar ur insidan av en ficka.](../../../operation-paths.svg#Pocket)

**Används för:** att rensa ur insidan av ett slutet område ned till en botten, med öar kvarlämnade. **Detect pockets / slots** på sidan Model hittar fickor och skapar en per rad.

**Val:** en bottenyta eller en sluten kantkedja; en öppen kedja avvisas som begränsning för att inkludera eller exkludera.

På en DXF-profil väljer du slutna kedjor eller ett lager i profilen. En kedja inuti en annan vald kedja i samma profil är en ö. Kedjor från olika profiler bildar aldrig öar i varandra. En vald slinga från en profil som ligger runt en ö från en annan profil rensar även ur den ön. Öppna kedjor och delvis överlappande kedjor avvisas, med ett meddelande som namnger dem, när du väljer dem. En ficka på DXF-kedjor kan inte lutas. Ta bort lutningen. Ange höjderna utifrån detaljämnet, eftersom en DXF-profil inte har några modellhöjder. 2D Adaptive och 2D Offset tar samma val.

| Flik | Inställning | Standard |
|---|---|---|
| Stick | Strategi | Auto (Zigzag, Waterline, Offset rings); Auto väljer Waterline för en rund kontur, annars Zigzag |
| Stick | Sidosteg | 3 |
| Stick | Bearbetningstillägg | 0 |
| Stick | Optimal belastning (% av D) | cirka 14.6 (används av Offset rings) |
| Stick | Sticket börjar vid | Auto (Inside, Outside); används av Waterline och Offset rings |
| Höjder | Skärdjup | 5 |
| Höjder | Bottenmaterial | 0 |
| Inkörning / utkörning | Inkörning | Spiralformad (Helix), radie 1 (Plunge, Ramp, Arc) |

**Ett steg som är för litet för att postas.** Avståndet mellan sticken (sidosteget, eller det steg som **Optimal load** ger) måste vara minst 0.001 mm, det minsta steg som en postad koordinat kan visa. Ett mindre steg skulle ge postade förflyttningar som avrundas till samma ord, så det avvisas med ett meddelande som namnger det innan någon geometri byggs ("stepover ... mm is below the 0.001 mm posting lattice" eller "optimal-load step ...").

**Ramp utan rampvinkel.** En inkörning av typen **Ramp** utan angiven rampvinkel går ned med 3 grader längs det första skäret, aldrig brantare. Där den rampen inte får plats används en spiralformad inkörning i stället, och noteringen för verktygsbanan anger detta. Där ingen spiralformad inkörning heller får plats avvisas operationen, med ett meddelande som namnger orsaken ("entry refused: no ramp at the default ramp angle and no helix fits"); prova en mindre radie för den spiralformade inkörningen eller en annan inkörning. Inkörningen sticker aldrig ned i massivt material i stället för rampen.

![Operationen 2D-fickfräsning vald, med parameterpanelen Passes och en verktygsbana för ficka i flera nivåer i visningsfönstret](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Verktygsbana i sicksack för 2D-ficka med brett sidosteg på fyra komma fem millimeter som ger glest mellan sticken](../../../images/guide/op-2d-stepover-before.png) *Före: ett större sidosteg (4.5 mm) sprider sticken längre ifrån varandra.*

![Verktygsbana i sicksack för 2D-ficka med fint sidosteg på ett komma åtta millimeter som fyller botten med täta stick](../../../images/guide/op-2d-stepover-after.png) *Efter: ett mindre sidosteg (1.8 mm) lägger sticken tätt över botten.*

</div>

<div class="guide-pair">

![Verktygsbana av typen waterline för 2D-ficka med direkt vertikal inkörning genom instickning rakt ned i fickans botten](../../../images/guide/op-2d-entry-before.png) *Före: inkörningen Plunge sticker rakt ned längs Z.*

![Verktygsbana av typen waterline för 2D-ficka med spiralformad inkörning längs en skruvlinje som gradvis rampar ned till varje djup i fickan](../../../images/guide/op-2d-entry-after.png) *Efter: inkörningen Helix går spiralformat ned längs den programmerade radien.*

</div>

**Pass starts at** (fliken Passes) anger var varje nivå av ringar startar. Det är samma alternativ som i 2D Offset:

- **Auto** skär ringarna från mitten av området och utåt. När området har en ö och dess ytterkant ligger utanför detaljämnet hela vägen runt startar Auto vid ytterkanten, precis som **Outside**. Då skär ett genomgående skär inte loss remsan av material mellan ön och detaljämnets kant.
- **Outside** startar vid områdets ytterkant och arbetar sig inåt. Med inneslutningen Outside är ytterkanten detaljämnets kant.
- **Inside** startar vid öns eller detaljens vägg och arbetar sig utåt.

Endast ringstrategierna (Waterline, Offset rings) har en ringordning. För ringstick runt en detalj lyfter en ringlänk som inte kan stanna på djupet till det plan som anges av **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** lyfter till frigångsplanets höjd, och **Retract plane** eller **Keep down** lyfter till återdragningsplanet, med planet namngivet i den samlade noteringen om lyft. Om du väljer **Helix**, **Ramp** eller **Plunge** tillsammans med **Inside** eller **Outside** på Waterline eller Offset rings behålls den inkörningen, och en rådgivande varning (`entry_not_recommended`) ges som rekommenderar **Arc**. Zigzag-rader och restbearbetning behåller sin egen ordning och sina tidigare länkar. När du ställer in Inside eller Outside på dem anger noteringarna för verktygsbanan att alternativet inte används.

**Do not touch** gäller även 2D-fickfräsning, inklusive restbearbetning. Under **Geometry > Boundary > Boundaries** väljer du **Pick protected** och markerar modellytor eller kantkedjor. Välj **Done**, ställ in **Clearance** och välj **Apply**. Spärrområdet skyddar verktygets skäreggar, skaft och verktygshållare vid skär, inkörningar, länkar som stannar på djupet, länkar i snabbmatning och det avslutande lyftet till frigångsplanet. Säkerhetsavståndet lägger till extra avstånd utöver **Stock to leave**. Ett skär utan säkert utrymme avvisas, och meddelandet namnger det; kontrollera det kvarvarande materialet runt de skyddade objekten. MCP-verktyget `set_operation_do_not_touch` ställer in samma skydd.

En planerad hörnavlastning som inget stick kan nå är inte ett utfört skär. Operationens noteringar anger hörnet på begränsningen: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Varje missat hörn namnges en gång, även om det gäller flera nivåer. Materialet blir kvar i det hörnet. Kontrollera verktygsbanan och ändra verktyg, begränsning eller val av avlastning efter behov; generera om och verifiera före postning.

**Entry positions (pre-drilled)** (fliken Lead in / Lead out): hjälptexten som visas när muspekaren hålls över reglaget säger att verktyget går rakt ned i ett förborrat hål från en tidigare borroperation i denna uppställning när hålet ger verktyget fritt utrymme ned till den nivån; andra nivåer behåller den inkörningsmetod (Entry) som står ovanför.

**Varning om verktygets passning vid redigering:** när verktyget i en 2D-fickfräsning inte har någon position innanför exakt det område som Generate kommer att skära (efter att verktygsradien och **Stock to leave** har dragits ifrån) varnar CamCraft redan vid redigeringen i stället för att vänta på att genereringen avvisas. Samma råd visas på operationens flik **Geometry** i appen och som ett fält `warning` på översta nivån i MCP-svaren från `add_operation`, `edit_operation`, `set_tool` och `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). Ändringen genomförs ändå och kan fortfarande ångras. Ingen varning ges när verktyget får plats (till exempel med inneslutningen **Outside** som skär från tomskär), när restbearbetning är på eller när generatorns område inte kan byggas vid redigeringen (till exempel ett lutat 3+2-koordinatsystem, ett roterat WCS-koordinatsystem eller en skisskontur), så en tillåten ficka får aldrig en varning på grund av en grov uppskattning.

**Vanliga avvisningar:** "pocket is narrower than the tool" (fickan är smalare än verktyget) (för ett band runt en detalj med materialet som källa namnger avvisningen materialbandet, verktygsdiametern, bearbetningstillägget per vägg och, för ett rektangulärt band, den minsta sidbredden, och föreslår ett mindre verktyg, en bredare materialmarginal eller en 2D Contour-kontur); "stepover leaves bands the tool cannot reach" (sidosteget lämnar band som verktyget inte kan nå); en markering som "projects to a line from above and bounds no area" (projiceras till en linje uppifrån och avgränsar ingen area).

Fickfräsning, 2D Adaptive och 2D Offset kan också använda två öppna detaljkanter som väggar till ett band. Detaljämnets kontur sluter dess ändar. Båda väggarna måste ligga plant på samma höjd och löpa längs varandra utan att korsas. **Extend past** förlänger bandets öppna ändar längs väggarna utan att göra det bredare. Med förlängningen noll stannar verktygets centrum en radie innanför materialets kant; en förlängning på minst en radie går fri från den kanten. Blandade öppna och slutna markeringar, tvetydiga band och verktygsinneslutningen On eller Outside avvisas.

Ett U-format, ej genomgående spår kan använda sin bottenyta eller alla tre överkanterna. De två sidoväggarna och den slutna änden definierar spåret; detaljämnets kontur sluter dess öppna mynning. **Extend past** öppnar den mynningen förbi materialets kant. En saknad vägg, olika vägghöjder eller en tvetydig mynning avvisas.

**Arc turns at corners and links** rundar hörnen i operationer av fickfräsningstyp. Det valfria värdet **Arc radius** är verktygsradien när inget anges. En angiven radie måste vara minst 0.01 mm och får inte vara större än verktygsradien. Verktygsbanans noteringar rapporterar det material som blir kvar i hörnen på grund av avrundningen. Adaptives metod Trochoidal (trochoidfräsförfarande) avvisar detta alternativ eftersom dess slingor redan ger bågrörelsen.

**Rest machining** på **Passes** låter ett mindre verktyg skära det som tidigare grovbearbetning har lämnat. Aktivera det, välj **Rest stock from > Previous operations** och sedan **Apply**. CamCraft läser av det material som tidigare operationer i denna uppställning har lämnat på varje skärdjup; de inmatade måtten för föregående verktyg döljs. **Rest allowance** utökar restområdet så att det överlappar det tidigare skäret. Grovbearbeta till exempel en ficka med en 12 mm fräs och placera sedan en 6 mm fickfräsning efter den för att rensa de kvarvarande hörnen. Generera programmet i ordningsföljd. Om tidigare operationer inte har tagit bort något på de djupen skärs hela fickan; om inget återstår rapporterar genereringen "no rest material" (inget restmaterial).

Restbearbetning stöder Waterline, Offset rings och Zigzag; Auto använder Waterline. Den gamla strategin Pocket Adaptive avvisas. Saknade eller inaktuella tidigare verktygsbanor avvisas med ett meddelande som namnger dem: "generate the program in order" (generera programmet i ordningsföljd) eller "regenerate the program in order" (generera om programmet i ordningsföljd). En operation som ligger tidigare i programmet, är undertryckt och har ett registrerat skär leder också till avvisning; häv undertryckningen eller välj **Entered tool**, som litar på måtten du skriver in i stället för att läsa av tidigare skär. Restbearbetning baserad på tidigare operationer avvisas för en lutad fickfräsning; ta bort lutningen eller använd Entered tool. Förborrad inkörning och restbearbetning kan inte kombineras; stäng av en av dem.

**Ett genomgående hål i botten är inte en ö.** Ett hål som går genom den markerade botten i en ficka skärs över och lämnas inte kvar som en ö: en försänkning över ett genomgående hål fickfräses med ett verktyg som får plats i försänkningen, och ett spår med hål genom botten har inga ribbor kvar tvärs över sig. **Detect pockets / slots** (och MCP-verktyget `detect_pockets`) räknar endast de inre ringar som har material stående ovanför botten som öar och listar de övriga som `holes`.

**En öppen ficka skärs förbi sin öppna kant.** En 2D-fickfräsning på en markerad botten går förbi varje öppen kant där inget detaljmaterial står bortom den: verktygets centrum går en halv verktygsradie förbi kanten, så fräsen passerar den med en och en halv radie och lämnar ingen hinna längs kanten och inget material i hörnen där en vägg möter den. **Stock to leave** gäller endast väggarna, inte den öppna kanten. En sluten ficka är oförändrad, liksom ett område som du själv har ritat med **Boundaries**. Ett öppet urtag som är något bredare än verktyget skärs; ett urtag som är smalare än verktyget avvisas med ett meddelande som namnger det (det gäller även en markerad öppen botten med ett skarpt innerhörn på under cirka 84 grader). 3D-fickfräsning följer samma regel för sina markerade ytor.

<a id="pre-drilled-entry"></a>

### Förborrad inkörning

Med **Entry positions (pre-drilled)** på går 2D-fickfräsning, 2D Adaptive, 3D-fickfräsning och spårfräsning (Slot) rakt ned i ett hål som en borroperation före dem i samma uppställning har gjort. Alla andra operationstyper avvisar reglaget med ett meddelande som namnger det. Hålet används endast när det är bevisat:

- det borrade hålet är minst verktygsdiametern plus 0.1 mm på varje sida;
- det material som programmet har lämnat före denna punkt är öppet under verktygsskivan, ned till den nivå där inkörningen sker;
- borrspetsens kon räknas endast där den är bredare än skivan.

Ett obevisat hål tolkas aldrig som tomskär. Där inget hål är bevisat (ingen borroperation före, en för smal borr, ett hål som slutar ovanför nivån, ett verktyg som inte skär över centrum, en 3+2-inställning) gäller den inkörningsmetod (Entry) som du har valt, och en notering på verktygsbanan förklarar varför.

- **2D-fickfräsning:** det bevisade hål som skäret kan utgå från används; varje nivå går ned i det.
- **Spår:** rörelsen längs spåret delas i den punkt som ligger närmast hålet: den bakre delen skärs framåt, därefter skärs den främre delen baklänges efter en ny inkörning ned i hålet. Ett spår med rundad botten (ett **Floor radius** över 0) läser ännu inte av hålen och säger det med ett meddelande som namnger det.
- **2D Adaptive:** den spiralformade banplanen växer ut från hålet, med verktygsskivan som sin urborrning, och varje nivå går ned i det utan spiralformad inkörning och utan ramp. Detta kräver ett hål som är bevisat öppet till den sista skärnivån, ett hålcentrum minst 0.05 mm innanför området för fräsens centrum, ett verktyg som skär över centrum och **Pass starts at** Auto. Restbearbetning, metoden Trochoidal (trochoidfräsförfarande) och objekt för **Do not touch** läser ännu inte av hål, och var och en av dem säger det i en notering.
- **3D-fickfräsning:** på den vanliga nivåstegen går varje nivå ned i ett hål som är öppet till nivåns plan, vars centrum ligger innanför nivåns område för fräsens centrum, och från vilket en korda innanför det området når banplanen utan att korsa ett planerat stick. **Pass starts at** Inside eller Outside, och de nivåer som en HSM-plan betjänar, behåller sin egen inkörning.

**En inskriven ingångspunkt (fickfräsningen 2D Pocket).** Ett hål som ingen borroperation (Drill) har gjort kan anges för hand, via MCP `edit_operation` med `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` och `hole_exists`). Punkten godtas bara med det uttryckliga valet `hole_exists: true`, som säger att hålet verkligen finns där, och bara på en 2D Pocket-ficka med förborrad inkörning aktiverad. Utan det valet, på en annan typ av operation eller med ett tal som inte går att använda, avvisas den med ett meddelande som namnger den. Vid generering avvisas punkten, med talen angivna, när diametern är mindre än verktygsdiametern plus 0.1 mm på varje sida, när dess centrum ligger utanför det område som fickfräsningen skär, när `bottom_z` ligger ovanför det djupaste skäret, när fickan är 3+2-orienterad eller när dess nedmatningspelare går in i en förbjuden zon för **Do not touch**. En punkt som godkänns läggs till hålen från borroperationerna före; verktygsbanan får en anmärkning som namnger punkten och säger att den vilar på ditt val, eftersom ingen operation styrker den. Om punkten redigeras blir verktygsbanan inaktuell.

## 2D Adaptive

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vy ovanifrån av slingformade stick i en ficka med litet radiellt ingrepp.](../../../operation-paths.svg#Adaptive2D)

**Används för:** grovbearbetning av en ficka med konstant sidobelastning på verktyget, så att det kan gå djupare och snabbare än vad ett fast sidosteg tillåter. Välj den framför Pocket för hårda material eller djup grovbearbetning; den är samma maskineri som Pocket, men avståndet mellan sticken styrs av belastningen.

**Val:** som för Pocket (fickfräsning). På en DXF-profil gäller samma val och avslag som för 2D Pocket.

| Flik | Inställning | Standard |
|---|---|---|
| Stick | Optimal belastning (% av D) | cirka 14.6 |
| Stick | Bearbetningstillägg | 0 |
| Höjder | Skärdjup | 5 |
| Inkörning / utkörning | Inkörning | Helix (skruvlinje), radie 1 |

Adaptive och Offset rings fördelar sina stick efter **Optimal load** x verktygsdiametern, inte efter ett sidosteg. Ett MCP- eller skriptanrop som anger `stepover` för 2D Adaptive, eller för en 2D- eller 3D Pocket-ficka med Adaptive eller Offset rings, avvisas med ett meddelande som namnger det: ange `optimal_load` (sidosteg / verktygsdiameter, högst 0.5) och utelämna `stepover`. Ett sidosteg som ett tidigare anrop har sparat avvisas inte.

En inkörning i skruvlinje hålls så flack att det första varvet efter den håller sig inom planerarens belastningsgräns. En brantare stigning hålls vid den gränsen, och verktygsbanan säger det ("adaptive: helix pitch held at ... mm" (skruvlinjens stigning hålls vid gränsen)). När gränsen kräver fler varv än en skruvlinje kan postas med, avvisas fickfräsningen med ett meddelande som namnger den; använd inkörning med ramp eller rak nedmatning, eller en djupare nivå.

Renskärningssticken i trochoidfräsförfarandet (Trochoidal) i 2D och 3D Adaptive kontrolleras mot ingreppsgränsen. Om ett renskärningsstick tar mer än gränsen, trappas sticket ned av sig självt och verktygsbanan visar en namngiven rådgivande varning.

Med **Entry positions (pre-drilled)** aktiverat kan den spiralformade planen (Spiral) börja i ett styrkt borrat hål från en tidigare borroperation (Drill) i uppställningen; se [Förborrad inkörning](#pre-drilled-entry).

**Method** väljer Spiral (spiralformad bana) eller Trochoidal (trochoidfräsförfarande). Trochoidal följer fickans mittstråk, inklusive parallella grenar runt öar, och rensar sedan hörnen. Med **Method = Trochoidal** visas dessa ytterligare reglage:

| Flik | Inställning | Standard |
|---|---|---|
| Stick | Max ingrepp | 90 grader; steget framåt minskas för att hålla denna gräns |
| Stick | Slingbredd | Hela utrymmet; begränsa vid behov bandet som slingornas centrum sveper över |
| Stick | Retur | Auto: ett mikrolyft på 0.3 mm om frigångsplanet tillåter det, annars Retract (återdragning) |
| Stick | Höjd för mikrolyft | 0.3 mm när Microlift är valt |
| Matningar | Returmatning | Skärmatning; ange vid behov en annan matning |

Max ingrepp måste vara större än 0 och högst 180 grader. En angiven slingbredd måste vara positiv; den tillgängliga kanalen begränsar dess faktiska bredd. Ett mikrolyft över frigångsplanet avvisas. Välj Retract (återdragning) när returen måste gå högre. Dessa reglage gäller inte för Spiral (spiralformad bana).

**Pass starts at** (fliken Passes) anger var sticken på varje nivå börjar. Det är samma alternativ som i 2D Offset:

- **Auto** är den plan som 2D Adaptive alltid har skurit.
- **Outside** börjar vid områdets ytterkant och arbetar inåt. Där området når förbi detaljämnets kant med plats för en inkörning i tomskär, skär den adaptiva planen bandet från tomskäret och inåt och slutar på detaljens vägg. Där det inte gör det (till exempel en Outside-begränsning som slutar där verktyget rör detaljämnet, eller en sluten ficka), skär Offset rings området från ytterkanten och inåt, och operationens anmärkningar säger det.
- **Inside** börjar i mitten av en ficka utan öar och växer utåt till dess vägg (den adaptiva planen). Ett område med öar eller en detalj i skärs med Offset rings från öns eller detaljens vägg och utåt, och anmärkningarna säger det.

Trochoidfräsförfarandet (Trochoidal) har ingen ringordning: det avvisar Inside och Outside.

**Do not touch** (fliken Geometry, **Boundaries**): som i 2D Offset, med båda metoderna. 2D Adaptive planerar ett enda område för alla nivåer, så dess förbjudna zon täcker varje nivå från botten upp till frigångsplanets höjd. Intill ett skyddat objekt som är lägre än skärets överkant lämnar den mer material än 2D Offset, som håller sig undan nivå för nivå.

**Vanliga avslag:** som för Pocket (fickfräsning). Med **Method = Trochoidal** (trochoidfräsförfarande), ett annat värde för **Pass starts at** (stickets start) än Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vy ovanifrån av koncentriska offsetstick inuti en ficka.](../../../operation-paths.svg#Offset2D)

**Används för:** grovbearbetning av en ficka i koncentriska ringar från begränsningen och inåt med ett fast sidosteg. Välj den framför Adaptive när ett jämnt offsetmönster önskas snarare än en konstant belastning.

**Val:** som för Pocket (fickfräsning). **Inställningar:** Stepover (sidosteg) 3, Stepdown (skärdjup) 5, Stock to leave (bearbetningstillägg) 0, Entry (inkörning) Helix (skruvlinje) med radie 1.

På en DXF-profil tar 2D Offset samma val som fickfräsningen 2D Pocket.

**Känt problem i 0.26.0:** **Inside** och **Outside** i 2D Offset kan ge rampade raka skär och lyft i stället för de avsedda plana ringarna. Granska dessa verktygsbanor innan du postar; använd **Auto** om detta påverkar jobbet. Denna versionsanmärkning gäller tills en version med rättningarna har släppts.

**Pass starts at** (fliken Passes) anger var sticken på varje nivå börjar:

- **Auto** skär ringarna i en sluten ficka från områdets mitt och utåt. Det är den ordning som 2D Offset alltid har skurit i. Runt en detalj väljer **Auto** Inside eller Outside (se nedan).
- **Outside** börjar vid områdets ytterkant och arbetar inåt. Varje ring ligger ett sidosteg innanför ringen före. Detaljens vägg kommer sist. Med en Outside-begränsning är ytterkanten detaljämnets kant: varje nivå börjar utanför detaljämnet och slutar på detaljens vägg. Använd det för att undvika spår med full bredd i detaljämnet.
- **Inside** börjar vid detaljens eller öns vägg och arbetar utåt. Varje ring följer väggarna, och ytterkanten kommer sist.
- Där offsetringarna från två lober går ihop skär ringarna inte längre ett stick med full bredd vid sammanflödet.
- Vissa skär tar fortfarande hela verktygsbredden. Verktygsbanan visar då en varning **Pass start** (stickets start) som namnger fallet:
  - **Outside** på en sluten ficka: den första ringen går längs fickans vägg.
  - **Inside** med en Outside-begränsning: den första ringen går längs detaljens vägg.
  - **Inside** runt en ö: den första ringen går längs öns vägg.
  - Ett ställe som är smalare än verktyget plus ett sidosteg, eller detaljämne som startkanten inte når.
- Material inuti ett hål (urborrningen i en ihålig knast, detaljämnet inuti en ringformad detalj) börjar från sin egen kant. Med **Inside** har det inget hål att börja från, så det skärs från mitten och utåt, så som **Auto** skär det, och en anmärkning säger det.
- Om ringarna från startsidan skulle lämna material kvar, skärs det området i stället i **Auto**-ordningen, och en varning **Pass start** (stickets start) anger hur stor yta ringarna skulle ha lämnat.

Där området går runt en detalj (en Outside-begränsning) skär Auto, Inside och Outside samma ringar. Ringarna är offsetkurvor av detaljen, beskurna till det område som verktygets centrum kan nå. Där ringarna från två sidor av detaljen går ihop, skär utfyllnadsringar med ett mindre steg bandet mellan dem. Valet ändrar bara startsidan och ringordningen:

- **Inside** skär detaljens vägg först och arbetar utåt.
- **Outside** skär samma ringar i omvänd ordning. Ytterkanten är först och detaljens vägg är sist. Ingen ring stannar på detaljens vägg.
- **Auto** väljer Outside när detaljämnet är känt och områdets ytterkant ligger i tomskär runt om. I alla andra fall väljer det Inside.

Varje skär med hela verktygsbredden namnges på verktygsbanan. Läs dessa anmärkningar innan du postar.

**Start** och **Exit** (gruppen Entry and exit) anger var varje nivå går in och lämnar. Klicka på **Type X Y** och skriv in modellens X och Y, eller klicka på **Pick start** eller **Pick exit** och klicka sedan i vyporten.

- Den första ringen på varje nivå börjar i den av sina punkter som ligger närmast startpunkten. En rak nedmatning, en skruvlinje eller en ramp går ned där. En Arc-inkörning går ned i tomskär utanför detaljämnet, och dess båge möter ringen där. **Pass starts at** (stickets start) väljer vilken ring som är först.
- Den sista ringen på varje nivå fortsätter till den av sina punkter som ligger närmast utkörningspunkten, och verktyget lyfter där.
- En punkt kan ligga upp till 1.5 verktygsdiametrar från sin ring. En punkt längre bort, eller en inkörning som inte får plats där, avvisas med ett meddelande som namnger den. Punkten flyttas inte.
- En lutad (3+2) 2D Offset tar inte emot dessa punkter.

**Approach distance** (fliken **Lead in / Lead out**, gruppen **Approach**) gäller när **Pass starts at** är **Inside** eller **Outside**. Det är avståndet utanför detaljämnets kant där verktyget går ner till skärdjupet, i tomskär, innan det går in till det första skäret. Standardvärdet är 2 mm, och noll är tillåtet. Raden är dold för Auto. 2D Pocket och 2D Adaptive har samma rad. En redigering är ett ångra-steg, och projektfilen sparar värdet. Agenter anger det som `links.approach.approach_distance` med `edit_operation` eller `add_operation`. Ett negativt värde avvisas med ett meddelande som namnger felet: "the approach distance outside the stock must be zero or a positive length in mm" (ansättningsavståndet utanför ämnet måste vara noll eller en positiv längd i mm).

**Ringförbindelser i planet och namngivna lyft:** för stick med Waterline och Offset rings runt en detalj (i 2D Offset, 2D Pocket och 2D Adaptive när den går över till ringar) med **Pass starts at** satt till **Inside**, **Outside** eller **Auto** stannar ringarna på djupet och förbinds i skärplanet. Med **Inside** och **Outside**, där detaljämnets kant ligger nära en krökt detaljvägg, läser CamCraft detaljväggen som en enda vägg (med en begränsningstolerans på 10 um som täcker skillnader i bågutplaningen på båda sidor) i stället för att dela av mycket små väggsträckor; detta undviker lyft tvärs över detaljen till mycket små sträckor och nedstick i materialet där. CamCraft bevisar antingen en rak korda i matning genom tomskär eller redan bortskuret material, eller en förflyttning längs områdets kant inom **Max stay-down distance** som inte skär med hela verktygsbredden. Verktyget lyfter bara när ingen förbindelse i planet kan bevisas, enligt **Lead in / Lead out > Linking > Between passes**: det lyfter till frigångsplanet när **Between passes** är **Clearance plane**, eller till återdragningsplanet när **Between passes** är **Retract plane** eller **Keep down**. Lyften grupperas efter orsak och plan. Varje grupp lägger till en anmärkning som anger planet (`the tool lifted to the clearance height` eller `the tool lifted to the retract plane`), antalet lyft, det första lyftets läge och orsaken (att det fria området lämnas, att en Do not touch-fixtur träffas, att ett planerat skär korsas, att oskuret material skärs med hela verktygsbredden, att det maximala avståndet för att stanna nere överskrids eller att inget område är verifierat). Slutna fickor, Zigzag-rader och spiralformade Adaptive-banor behåller sina tidigare förbindelser.

**Bågformad inkörning i tomskär:** vid ringstick runt en detalj med **Pass starts at** satt till **Inside** eller **Outside** (eller **Auto** när det väl har avgjorts) ger valet **Entry > Type = Arc** en **Arc**-inkörning som sticker ner i tomskär utanför detaljämnets omslutande låda, på ett avstånd av verktygsradien plus **Approach distance**, matar ner till skärdjupet och rör sig inom skärplanet fram till den första ringen med en tangerande G17-båge. **Arc radius** är som standard verktygsdiametern (`Auto`) och **Arc sweep** är som standard 90 degrees (`Auto`, upp till 90 degrees); om den nominella radien inte får plats provar CamCraft upp till fyra på varandra följande halveringar och lägger till en anmärkning när en mindre radie används. Den nominella radien och dessa fyra mindre radier ger högst fem försök. När ingen inkörning i tomskär får plats med **Outside** och **Arc** avvisas genereringen med ett meddelande som namnger felet (`entry refused: no air room for an Outside entry...`) i stället för att gå över till en skruvlinje eller ramp; vid en ny inkörning efter ett lyft, ner på material, provas först en anslutning i tomskär, därefter nedstick på den botten som redan är skuren på det djupet, och om ingetdera får plats avvisas den med ett meddelande som namnger felet. Utrymmet för tomskär utgår från detaljämnets hela silhuett sedd längs verktyget, så en tunn fläns på ett modellerat ämne räknas: 2D Offset, och en 2D Adaptive som går över till sina ringar, går aldrig ner genom den. Där ingen anslutning från tomskär når detaljen förbi flänsen avvisas nivån med ett meddelande som namnger felet ("no air room for an Outside entry") (inget utrymme i tomskär för en inkörning utifrån). En ensidig fläns som är bredare än kroppen avvisas för **Outside**, och en 2D Offset med **Auto** nära en sådan fläns avvisas också, utan att gå över till Inside. Med **Inside** och **Arc**, när ingen inkörning i tomskär får plats, använder CamCraft en namngiven Helix- eller Ramp-ersättning (rådgivande varning `entry_stand_in`) eller avvisar med ett meddelande som namnger felet om ingendera får plats.

**Varning för ersättande nedstick:** i 2D Pocket och de andra plana nivåstegarna, där den valda inkörningen (skruvlinje, ramp eller båge) inte får plats på en nivå, ersätts den av ett axiellt nedstick med nedstickningsmatningen. Operationen får då en rådgivande varning (`stand_in_dive` över MCP) som räknar nivåerna och anger den första rörelsen; verktygsbanans anmärkningar anger var varje nedstick går ner. Tidigare var det bara anmärkningarna som sade det. Postprocessningen stoppas inte, eftersom skäret fortfarande är verifierat. Använd en mindre skruvlinjeradie, rampvinkel eller bågradie, eller ett bredare område, så att den valda inkörningen får plats, och ett verktyg som kan skära vid nedstick om du behåller ersättningen.

**Automatiskt byte till Arc i 2D Offset:** om du ändrar **Pass starts at** från **Auto** till **Inside** eller **Outside** medan **Entry > Type** fortfarande är standardvärdet **Helix** byts **Entry** automatiskt till **Arc** när du väljer **Apply** eller **Generate** (ett enda Undo-steg återställer både **Auto** och **Helix**). Samma byte sker med MCP `add_operation` och `edit_operation` när `"entry"` utelämnas. CamCraft behåller din valda inkörning när `"entry"` anges uttryckligen i samma MCP-anrop, när ett skärrecept tillämpas, när **Plunge** eller **Ramp** redan var valt, när du byter tillbaka till **Auto** eller när du väljer **Helix** igen efter att ha gått över till **Inside** eller **Outside**.

**Uttryckligt vald Helix-, Ramp- eller Plunge-inkörning:** alla fyra inkörningstyperna (**Plunge**, **Ramp**, **Helix** och **Arc**) går fortfarande att välja under **Lead in / Lead out > Entry > Type**. När **Pass starts at** är **Inside** eller **Outside** och du behåller **Helix**, **Ramp** eller **Plunge** kör CamCraft den valda inkörningen så som den valts (det sker ingen automatisk övergång till ramp vid återvändsgränd), visar rekommendationen om Arc direkt under **Type** på sidan **Lead in / Lead out** för **2D Offset** och ger en rådgivande varning som inte blockerar vid genereringen (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Postprocessningen stoppas inte på grund av denna rådgivande varning när skäret väl är verifierat.

**Do not touch** (fliken Geometry, **Boundaries**): välj ytor eller kantkedjor som ska skyddas mot alla skär, nedstick, ramper, skruvlinjer, förflyttningar nere på djupet och förbindelser i snabbtransport, för hela verktygsuppsättningen (skäreggar, skaft och verktygshållare). **Clearance** ger ett extra säkerhetsavstånd i 3D utöver **Stock to leave**. Skyddade ytor och kanter förblir markerade i vyporten medan operationen är vald.

**Inkompatibel filändring:** operationer med skydd kräver version 73 av projektformatet. En äldre version av programmet som bara stöder version 72 eller tidigare avvisar den nyare filen. Den kan inte öppna filen och bortse från skyddet. Äldre projekt läses in utan några skyddade val. Spara en äldre kopia om du måste kunna gå tillbaka till en äldre version av programmet.

**Vanliga avvisningar:** samma som för Pocket; att välja ett objekt som redan ingår i operationens bearbetningsurval eller Include-begränsning; eller att det inte lämnas något säkert utrymme för skärning runt ett skyddat objekt.

## Spår

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vy ovanifrån av raka stick mellan spårets ändpunkter.](../../../operation-paths.svg#Slot)

**För:** ett rakt spår med en given bredd mellan två punkter. Spåret matas in eller hämtas från lämplig vald spårgeometri; **Detect pockets / slots** kan skapa ett längs centrumlinjen på ett igenkänt spår.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry | Spårbredd | 4 |
| Geometry | Förläng förbi A / Förläng förbi B | 0 / 0 |
| Geometry | Bottenradie | 0 (plan botten) |
| Stick | Sidosteg / Bearbetningstillägg | 3 / 0 |
| Stick | Sticket börjar vid | Auto (fast) |
| Höjder | Skärdjup | 5 |
| Inkörning / utkörning | Inkörning | Plunge, skruvlinjeradie 1 |

Spåroperationen Slot skär ett sammanhängande stick på varje djup. Den följer centrumlinjen när skärbredden är lika med verktygsdiametern. Ett bredare skär förbinder raderna och avslutas med ett varv längs väggarna.

**Krökt centrumlinje från en DXF-profil.** Välj en öppen kedja av linjer och tangerande bågar. Spårets ändar hämtas från kedjans ändar, och den inmatade bredden gäller. Slot och Trochoidal slot följer kedjan, och bearbetningsområdet är den kanal som bredden sveper längs den. Följande avvisas med ett meddelande som namnger felet: ett skarpt hörn i kedjan ("the picked centerline has a sharp corner") (den valda centrumlinjen har ett skarpt hörn), en båge som är snävare än halva spårbredden ("the picked centerline bends at a radius of ...") (den valda centrumlinjen böjer med en radie på ...) och ett spår som är smalare än verktyget. På en krökt centrumlinje är ändförlängningar, rundad botten, val av start- eller utkörningspunkt, förborrad inkörning och bågvändningar vid radändarna ännu inte tillgängliga. I en böj kan Trochoidal slot avvisa slingor som fyller hela kanalen ("the centre line turns too tightly for loops this wide") (centrumlinjen svänger för snävt för så breda slingor): ange en slingbredd som är något mindre än kanalen.

På **Passes** slår du på **Arc turns at row ends** för att runda av hörnen där spårets rader möts. **Arc radius = tool radius** är den automatiska inställningen. Avmarkera den för att ange en **Arc radius**. Ett spår med en enda rad har ingen vändning att runda av. För bredare spår, läs banans anmärkningar om material som lämnas kvar på grund av avrundningen.

I Face, 2D Contour och Slot är bågvändningar avstängda som standard. En uttryckligt angiven radie måste vara minst 0.01 mm och högst verktygsradien.

Fälten A och B finns i ett eget avsnitt **Manual** på fliken Geometry. Spårbredden och raderna för förlängning ligger utanför det. När fliken Geometry är öppen för operationen, inget är valt och Properties syns, markerar vyfönstret A och B med kryss och ritar linjen mellan dem. Markeringarna följer varje ändring innan du väljer Apply. De är endast för visning. Den bekräftade ändringen är den parameterändring som kan ångras.

**Kontroll av bredd och arbetsmån vid redigering:** när du ändrar **Slot width**, **Stock to leave** eller **Floor radius** (bottenradien) kontrolleras verktygets passning när du bekräftar ändringen (i appen med **Apply** och via MCP `edit_operation`). Om verktyget inte får plats lämnas dokumentet oförändrat. Det tillgängliga utrymmet är `width - 2 * stock_to_leave`. Ett skär i full bredd längs centrumlinjen, där verktygsdiametern är lika med det utrymmet, är tillåtet. Alla bredare verktyg avvisas, och meddelandet namnger verktyget (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, eller `no tool fits - make the stock to leave smaller` när `width - 2 * stock_to_leave <= 0`). Redigering av andra fält, till exempel matningar eller höjder, på ett befintligt smalt spår går fortfarande igenom, så att äldre operationer kan redigeras.

**Vanliga avvisningar:** "slot is narrower than the tool" (spåret är smalare än verktyget); "slot width must be positive" (spårbredden måste vara positiv); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (verktyget är bredare än spåret tillåter: välj ett mindre verktyg).

**Floor radius** ger ett spår med rundad botten (ett radiespår), som skärs med en kuländfräs. Noll ger en plan botten. Bottom Z är den lägsta punkten på den rundade bottnen: kulans spets når den på centrumlinjen, och kulans centrum ligger en kulradie ovanför. En bottenradie lika med kulradien ger ett stick längs centrumlinjen på varje djup. En större bottenradie ger rader med högst **Stepover** mellan sig. En rad ligger alltid på centrumlinjen, och raderna på de två sidorna speglar varandra. Varje rad skärs till det djup där kulan nuddar bottnen, och verktyget lyfts till frigångsplanet mellan raderna. Ett mindre sidosteg lämnar lägre toppar på bottnen. **Stock to leave** blir kvar på väggarna och på den rundade bottnen, mätt vinkelrätt mot bottnen.

I de två ändarna går varje rad på sitt fulla djup fram till den runda ändväggen. Det runda tvärsnittet fortsätter därför till ändväggen: bottnens ände är inte en roterad (sfärisk) form. Använd en 3D-operation om detaljen behöver en sfärisk ände.

Följande avvisas, och meddelandet anger vad det gäller: en kuländfräs på en plan botten (bottnens hörn blir oskurna), en plan ändfräs eller hörnradiefräs på en rundad botten, en bottenradie som är mindre än kulradien, en bottenradie som är mindre än halva spårbredden och ett spår som är för grunt för sin rundade botten.

Med **Entry positions (pre-drilled)** aktiverat går ett Spår ner med en axiell inkörning i ett hål som en Borr-operation före det i samma uppställning säkerställer är öppet. Annars gäller den inkörningsmetod (Entry) som du har begärt, och en notering förklarar varför. Se [Förborrad inkörning](#pre-drilled-entry).

**Extend past A** och **Extend past B** låter sticket fortsätta förbi vardera änden, längs spårets längd. Värdena måste vara ändliga och får inte vara negativa. Förlängningarna går fortfarande igenom detaljkontrollerna. En förlängning in i material som ska vara kvar blockerar postningen.

## Spår med trochoidfräsförfarande

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Ovanifrån: överlappande slingor som rör sig framåt längs ett spår.](../../../operation-paths.svg#TrochoidalSlot)

**Används till:** ett spår som är bredare än verktyget och som rensas med små slingformade stick som håller verktygets ingrepp lågt. Välj den framför operationen Spår i hårt material eller när ett spårskär i full bredd skulle överbelasta verktyget.

**Geometry:** skrivs in på samma sätt som för Spår.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Spårbredd | 16 |
| Geometry | Slingbredd | Hela utrymmet (bredden minus verktyget) |
| Höjder | Skärdjup | 5 |
| Stick | Framåtsteg | 1 |
| Stick | Max ingrepp | 90 grader |
| Stick | Retur | Microlift, höjd 0.3 (eller Retract, återdragning) |
| Stick | Utjämningsradie | 1 |
| Stick | Sticket börjar vid | Auto (fast) |
| Matningar | Returmatning | 2 x skärmatningen |

På varje djup öppnar verktyget en urborrning för inkörningen och skär överlappande slingor längs spåret. En Microlift-retur följer tillbaka längs den båge som just har skurits, på ett något högre Z. Skärningen går framåt i denna ordning, så att varje slinga börjar från material som rensats av föregående skär.

**Det längsta framåtsteget.** Mellan två slingor blir en liten uddhöjd kvar på väggen, och gapet från ingångsurborrningen till den första slingan är ännu större: i en bred kanal är det större än en verktygsradie. Operationen avvisar ett framåtsteg vars uddar är högre än 6.7 % av verktygsdiametern (0.67 mm för ett 10 mm verktyg) och anger det längsta steg som fungerar. Ett steg på en verktygsradie fungerar i en smal kanal; en bred kanal kräver ett kortare steg, och i en mycket bred kanal fungerar inget framåtsteg - avvisningen anger ett större verktyg, eller en Pocket eller en Adaptive. Standardgränsen för ingrepp på 90 grader kortar ett längre steg. En anmärkning anger uddhöjden när ett färdigbearbetande konturstick är värt besväret.

**Vanliga avvisningar:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (kanalen är för smal för att verktyget ska kunna gå i slingor: skär den som ett vanligt spår); "a loop width of ... leaves the channel" (slingbredden går utanför kanalen); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (framåtsteget lämnar band som verktyget inte kan nå); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (mikrolyftet skulle ge en returmatning ovanför frigångsplanet: använd returen med återdragning för att hoppa högre).

<a id="slot-undercut"></a>

## Motsläppning i spår

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Snittvy av fräsen som går ner utanför väggen, matar i sidled in under taket och ut igen.](../../../operation-paths.svg#SlotUndercut)

**Används till:** den del av ett spår som är bredare längre ner än vid mynningen: ett T-spår, ett kilspår, en laxstjärt, ett runt spår med motsläppning. Fräsens huvud är bredare än dess hals, så den kan inte gå ner i spåret uppifrån. Den går ner utanför väggen, matar i sidled in i spåret på djupet, skär alla stick där, matar ut samma väg och lyfter först därefter.

**Verktyg:** en fräs för T-spår, kilspår eller laxstjärt eller en klotfräs (lollipop). I verktygsbiblioteket är diametern huvudets diameter, skärlängden är huvudets höjd och skaftets diameter och längd är halsens. Spetsvinkeln hos en laxstjärtfräs är vinkeln mellan dess undersida och dess sneda sida (60 för en laxstjärt på 60 grader). En klotfräs skärlängd slutar där halsen lämnar kulan.

**Geometry:** skrivs in. A och B är ändarna på spårets centrumlinje. Bulge 0 ger ett rakt spår. Alla andra värden gör centrumlinjen till en båge från A till B (tangens för en fjärdedel av bågens vinkel, positiv moturs).

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Utbuktning | 0 (rakt) |
| Geometry | Motsläppningens bredd | 20 |
| Geometry | Inkörningssträcka | 15 |
| Geometry | Spårbredd för halsen | 0 (inget ovanför halsen) |
| Höjder | Bottom Z | motsläppningens botten (fräsens spets) |
| Stick | Sidosteg | 3 |

Motsläppningens bredd mäts vid fräsens bredaste punkt: ytterkanten på en T-spårsfräs eller kilspårsfräs, spetshörnet på en laxstjärtfräs, ekvatorn på en klotfräs. Det första sticket går på centrumlinjen. Varje följande par av stick breddar motsläppningen med sidosteget.

**Den största sidomatningen.** Slot Undercut avvisar en sidomatning som lämnar en remsa mellan två stick. En fräs för T-spår eller kilspår bearbetar sin plana del vid botten: huvudets diameter minus två hörnradier, så en 10 mm fräs med 1 mm hörnradie tar högst 8 mm. En laxstjärtfräs bearbetar den smala änden av sitt huvud: en laxstjärtfräs på 20 mm och 60 grader med ett 5 mm högt huvud tar högst 14.226 mm. En klotfräs tar högst sin kuldiameter; kulan lämnar ryggar på botten, och en anmärkning anger dem när de är höga. Ett spår som är för smalt för en remsa godtar vilken sidomatning som helst.

Inkörningssträckan är avståndet från A, bakåt längs spårets linje, till den punkt där fräsen går ner och kommer upp. Lägg den punkten utanför detaljämnet eller i en ficka som en tidigare operation har skurit.

Skär först spåret för halsen med en spåroperation och ange dess bredd som spårbredd för halsen. En laxstjärt eller ett kilspår som är öppet uppåt behöver inget spår för halsen.

**Kontroller som stoppar postningen:** en Z-rörelse medan material står i eller över fräsens huvud ("moves the undercut cutter in Z with material in or over its head", motsläppningsfräsen flyttas i Z med material i eller över huvudet); halsen eller verktygshållaren i material ovanför huvudet ("shank/ holder ... collides with the uncut stock", skaftet eller verktygshållaren kolliderar med det oskurna detaljämnet), vilket blir följden när spåret för halsen saknas eller är för smalt; huvudet eller halsen inuti detaljen.

**Vanliga avvisningar:** "entry slot ... mm is too narrow for the ... mm cutter neck" (inkörningsspåret är för smalt för fräsens hals); "undercut width ... mm is narrower than the ... mm cutter head" (motsläppningens bredd är mindre än fräsens huvud); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (sidomatningen lämnar band som verktyget inte kan nå); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (operationen skär med en fräs för T-spår, kilspår eller laxstjärt eller en klotfräs).

**Simulering:** materialvyn tar bort material enligt huvudets och halsens verkliga form, så motsläppningen syns under sitt tak. Programkontrollen som körs före postning läser detaljämnet uppifrån och lämnar detaljämnet vid en motsläppning som det var. Kontrollerna ovan bedömer i stället motsläppningen.

## Följning

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Ovanifrån: en bana längs centrumlinjen som följer en vald kedja.](../../../operation-paths.svg#Trace)

**Används till:** att köra verktygets centrum exakt längs valda kanter på ett visst djup: spår, ritsade linjer, skärning längs en kedja. Ingen verktygsoffset tillämpas, så vilken fräs som helst eller ett koniskt verktyg kan användas.

**Val:** kantkedjor, öppna eller slutna. **Inställningar:** Top Z, Bottom Z och skärdjup (Stepdown) 5 på fliken Heights, matningar på fliken Feeds. Den har ingen flik Passes (stick). **Vanlig avvisning:** "empty trace region" (tomt område för följning) när inget användbart är valt.

För att märka ett detaljämne utan en 3D-detalj, placera en skiss på ämnet och välj profilen, enskilda kedjor eller ett lager. Följning och Gravering följer öppna och slutna kedjor och behåller cirkelbågar. Verktyget lyfts mellan separata drag. Verifieringen kontrollerar märkningen mot detaljämnet och kan blockera postningen om skäret är osäkert.

**Do not touch** under **Geometry > Boundary > Boundaries** skyddar modellytor eller kantkedjor. Välj **Pick protected**, avsluta valet och välj **Apply**. Följning delar upp de skärande körningarna runt skyddade objekt och kontrollerar inkörningar, lyft och förbindelser i snabbmatning mot hela verktygsenheten. **Clearance** lägger till extra säkerhetsavstånd. Ett helt blockerat skär avvisas, och meddelandet namnger det som är i vägen. Avvisningen namnger alla skyddade objekt som verktyget möter, inte bara det första, så att du kan åtgärda alla i ett och samma steg. Lägg inte samma objekt i både bearbetningsurvalet och det skyddade urvalet.

Trace har en **Start point** och en **Exit point** (startpunkt och utkörningspunkt), som skrivs in i modellens X och Y (samma rader som i konturoperationen 2D Contour) eller ställs in via MCP `edit_operation`. Slingan närmast startpunkten följs först, från det ställe där punkten möter den; slingan närmast utkörningspunkten följs sist och slutar där utkörningspunkten möter den. Ett val flyttar bara startpunkterna för slutna slingor och ändrar slingornas ordning, så skäret blir detsamma som utan val. Ett val avvisas, och meddelandet namnger det, när det är utom räckvidd (mer än 1.5 verktygsdiametrar från en slinga), när det är lika långt från två ställen, när en och samma slutna slinga inte kan rymma både start och utkörning, samt på en lutad Trace eller en som valts från en skiss.

## Gravering

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vy uppifrån av en verktygsbana för gravering som följer märkningens mittlinje.](../../../operation-paths.svg#Engrave)

**För:** samma körning längs mittlinjen som Trace, men namngiven för gravering av text och märkningar med en V-fräs. Välj Engrave när jobbet är märkning och Trace när det är ett funktionellt spår; verktygsbanan är densamma.

**Val och inställningar:** som för Trace.

**Do not touch** under **Geometry > Boundary > Boundaries** (begränsningar) gäller även gravering med Engrave. Välj skyddade modellytor eller kantkedjor och ställ in säkerhetsavståndet **Clearance** som för Trace. Verktygsbanan lämnar mellanrum runt dem och håller skärlängden, skaftet och verktygshållaren fria, även vid inkörningar, lyft och förflyttningar i snabbmatning. Ett skär utan säkert utrymme avvisas. Välj **Apply** för att bekräfta valen.

Graveringsoperationen Engrave har samma **Start point** och **Exit point** (startpunkt och utkörningspunkt) som Trace, med samma räckvidd på 1.5 verktygsdiametrar och samma avslag: slingan närmast startpunkten skärs först, från det ställe där punkten möter den, och slingan närmast utkörningspunkten skärs sist. Ett val tillsammans med **Do not touch**-objekt, på en Engrave-gravering av skisstreck eller på en lutad (3+2) Engrave avvisas med ett meddelande som namnger det; valet ignoreras inte. Utan val är verktygsbanan oförändrad.

<a id="typed-text"></a>

### Inskriven text

För gravering av ett artikelnummer eller en etikett skriver du in texten på sidan för gravering (Engrave). Välj **New text…** i listan **Source**. Ett formulär öppnas under raden Source: texten, versalhöjden, teckenavståndet, X och Y på detaljämnet samt vinkeln. **Pick on stock** fyller i X och Y från en punkt på detaljämnets ovansida. **Engrave this text** placerar texten som en profil på detaljämnets ovansida och gör den till Source för den här operationen, i ett enda ångringssteg.

Formuläret avvisar samma indata som sidan för detaljämnet (Stock) och namnger var och en: en tom text, ett tecken utan glyf (även gemener), en höjd eller ett avstånd utanför gränserna, eller att detaljämne saknas. En avvisad text ligger kvar i formuläret så att du kan rätta den.

Med en inskriven text som Source ändrar **Update text** den profilen i ett enda ångringssteg. En ny plats innebär att profilen flyttas; en ny text, höjd eller ett nytt avstånd skapar profilen på nytt under samma namn. Profilen är en vanlig profil på detaljämnet: den listas under **Stock → Profiles**, och även en annan operation kan använda den. En uppdatering ändrar den för varje operation som använder den, och de måste genereras på nytt. **Close text** stänger formuläret; **Edit text** öppnar det igen. Formuläret känner till värdena för en text som skapats under den här sessionen; när ett projekt har öppnats på nytt väljer du **New text…** för att skapa en ny.

## V-Carve

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vy uppifrån av V-fräsens spets som följer mittlinjen i en vald kontur.](../../../operation-paths.svg#VCarve)

**För:** skärning av bokstäver, logotyper och andra slutna former med konan på en V-fräs. Spetsen följer mittlinjen i varje vald kontur och går lika djupt som formen är bred på det stället, så att konan vidrör de två väggarna samtidigt. Välj den framför gravering med Engrave när formen har en bredd och inte bara är ett streck.

Mittlinjen är **medialaxeln**: mittpunkterna för de cirklar som får plats innanför konturen och vidrör dess väggar. Deras lokala radie och V-fräsens spetsvinkel bestämmer spetsens djup under Top Z. Till exempel behöver en 90-graders V-fräs i ett rakt, 2 mm brett streck ungefär 1 mm djup (verktygsbanan behåller en liten arbetsmån på väggen); ett smalare streck stiger mot ytan. **Bottom Z** under **Heights** begränsar det djupet. Om Bottom Z ligger bara 0.5 mm under Top Z får det här strecket en botten som inte är urfräst, om inte **Flat clearing** under **Passes** är aktiverat. Välj slutna konturer och en V-fräs; avslagen nedan för verktyg och saknad höjd anger vad som måste rättas.

**Verktyg:** en fasfräs (V-fräs). Dess spetsvinkel bestämmer konan, och skärlängden måste täcka det djupaste skäret.

**Val:** slutna konturer. V-fräsen skär innanför dem.

Med hela modellen som källa skär V-fräsen innanför den kontur som modellen har vid Top Z. Använd en modell med enbart bokstäverna för detta, där varje hål i en bokstav (som i ett O) är öppet ned till modellens botten. En detalj som har bokstäverna ingraverade, eller som har en lägre plan yta bredvid konturen, avvisas: gravyren skulle skära i dess färdiga ovansida. Välj i stället gravyrens kanter.

Med detaljämnet som källa skär V-fräsen innanför detaljämnets kontur. Ett detaljämne som innehåller en sådan detalj avvisas också, när gravyren går så djupt att den når detaljen. Detsamma gäller en detalj med en lutande eller rund yta ovanför Bottom. Meddelandet anger detaljen. För att gravera endast materialet ovanför detaljen, ställ in Bottom ovanför detaljen.

Ett val på detaljämnet, till exempel dess ovansida, följer samma regel när det valda området täcker ovansidan på en sådan detalj, även på en vald detalj bredvid detaljämnet. Gravyrens kanter, och bakgrunden kring upphöjda bokstäver, graveras. Ställ in Bottom till gravyrens botten, eller till bakgrunden: en djupare Bottom avvisas. V-fräsen måste också följa gravyrens väggar. När en vägg är flackare än V-fräsens flank, eller när en brant yta står i den valda försänkningen, avvisas V-Carve och meddelandet anger skärdjupet. En V-fräs med större spetsvinkel kan följa en flackare vägg. Där två väggar möts i ett hörn på detaljen som pekar in i gravyren måste de vara brantare än flanken. Ställ in Top till detaljens höjd bredvid den valda konturen: när detaljen är högre än Top där skär V-fräsens flank i den, och V-Carve avvisas.

Modellens gallernät, eller gallernätet för en detalj i detaljämnet, måste visa vilken sida av det som är utsidan. En kropp med facetter som är vända åt båda håll, eller med ett öppet skal, avvisas, eftersom en gravyr i den kan missas. En glipa i gallernätet som är bredare än 0.005 mm ger ett öppet skal. En modell med ett slutet ihåligt utrymme ovanför Bottom avvisas också. Reparera gallernätet eller exportera modellen igen, eller välj gravyrens kanter. Detsamma gäller ett val på detaljämnet som täcker ovansidan på en sådan detalj.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Top Z | modellens ovansida (startdjupet) |
| Höjder | Bottom Z | 2 under Top Z (spetsens största djup) |
| Höjder | Skärdjup | 5 |
| Stick | Flat clearing | av |
| Stick | Sidosteg på botten | 0.25 (visas bara när Flat clearing är på) |

Där formen är bredare än konan vid största djupet stannar spetsen vid Bottom Z. Flat clearing skär då den botten plan med sidosteget för botten; när funktionen är av behåller de breda ställena det material som konan inte når.

**Den största sidomatningen för botten.** Flat clearing avvisar en sidomatning för botten som kan lämna en ribba med fullt djup. Gränsen är halva den bredd som konan skär på största djupet: en 90-graders V-fräs 2 mm djupt tar högst 1.990 mm. Den skarpa spetsen lämnar små ryggar vid varje sidomatning; en anmärkning anger dem när de är höga.

**Vanliga avvisningar:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)"; "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve"; "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)"; "V-Carve needs Top of Part Z: set the height"; "this model has a flat floor ... mm under Top beside that outline"; "this model closes a hole of that outline under Top"; "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" eller "that is wound inside-out" (även ett slutet ihåligt utrymme ovanför Bottom of Part Z: ställ in Bottom ovanför det); "the picked recess has a steep finished face that the V-bit cannot follow"; "this part stands over Top of Part Z beside the picked area".

<a id="2d-chamfer"></a>

## 2D-fasning

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Snittvy av fasverktygets kona som ligger an längs fasytan.](../../../operation-paths.svg#Chamfer2D)

**För:** att bryta en överkant med en fasfräs i ett enda stick: verktygets kona ligger an mot fasytan. Välj den framför Deburr för en fas med angiven bredd på 2D-kanter.

**Val:** de kanter, eller de ytor vars överkant, som ska få fasen. Kräver ett koniskt verktyg (fasverktyg) vars kona stämmer med vinkeln.

En upprätt 2D-fasning på slutna slingor med spetsoffset noll har en **Start point** och en **Exit point** (startpunkt och utkörningspunkt), på operationssidan och via MCP. Varje slinga skärs fortfarande ett helt varv i sin egen riktning, med inkörning och utkörning vid den valda skarven. När de två valen hamnar på olika slingor skärs startslingan först och utkörningsslingan sist. Två separata ställen på en slinga, öppna eller blandade körningar, indata från en skiss, ett lutat verktyg och en spetsoffset avvisas med ett meddelande som namnger dem.

I en upprätt uppställning med detaljämne kan en placerad DXF-profil eller valda slutna skisskedjor styra operationen utan en detaljmodell. **Auto** tolkar nästlingen inom varje profil: yttre slingor är knastkanter och hål är kanter på urborrningar. **Inside** och **Outside** använder den angivna materialsidan. Varje vald kedja måste vara sluten och behålla ett område som inte är tomt på rutnätet med 0.000001 mm. En öppen kedja, eller en som faller ihop på rutnätet, gör att hela urvalet avvisas, med ett meddelande som namnger kedjan, i stället för att den försvinner obemärkt bredvid en annan kedja.

En skiss ger ingen tillåtelse att skära i en detalj som ska behållas. De befintliga kontrollerna för kona, räckvidd, spetsoffset, säkerhetsavstånd och postning gäller. Cirkulära skisskedjor använder bågpassning i XY begränsad av toleransen och kan postas som G2/G3; raka sidor förblir linjära. Innan någon verktygsbana genereras kontrolleras varje valt par med alla spetsoffsetar och materialsidor. Sammanfallande kedjor, motstridiga samplade begränsningar och inneslutna kedjor som delar en kant avvisas, och båda namnen anges. Att välja en annan sida kringgår inte kontrollen.

Kontrollen använder de samplade konturerna, avrundade till rutnätet, inte exakta samband mellan de ursprungliga kurvorna. En sammanhängande begränsning som någonstans ligger strikt utanför ett annat område och på ett annat ställe ligger längre in i det än parets marginal avvisas, även om den booleska rensningen tappar dess tunna bortklippta area. De befintliga kontrollerna av skärningsdjup och inträngning gäller också. Ogiltig kontrollerad rutnätsaritmetik, eller sådan som ger overflow, avvisas med ett meddelande som namnger felet.

Parets marginal summerar båda kedjornas faktiska kordafel, påslag för placeringsberäkningen och 0.000016 mm för rutnätseffekter. Det begärda kordafelet är 0.0001 till 0.0005 mm, men taket på 1,024 (ettusentjugofyra) steg kan göra det faktiska felet för en stor båge större. Vid toleransen 0.01 har två lika stora R4-cirklar en marginal på cirka 0.001012884 mm; två lika stora R200-cirklar cirka 0.001898476 mm. Vissa korsningar som är mindre än marginalen godtas fortfarande; alla överlapp hittas inte.

Beröring och strikt nästling godtas inte alltid. I synnerhet:

- R4-cirklar som överlappar med 0.0001 mm kan få åtskilda samplingar och postas.
- En form som ritats inuti en annan och vidrör den, eller har ett mycket litet gap till den, kan avvisas när samplingen av någon kurvtyp som stöds till raka segment gör att konturerna korsar varandra före avrundningen till rutnätet. Vid toleransen 0.01 mm har R4 i `(0,0)` och R2 i `(1.19994,1.59992)` ett ritat gap på 0.0001 mm, men deras samplade konturer korsar varandra och avvisas. Det utlovas inget största gap och det finns ingen garanti för att alla större gap fungerar; stora kurvor vid taket på 1,024 (ettusentjugofyra) steg kan få större samplingsfel.
- Mycket små verkliga beröringar mellan raka kanter kan avrundas till sammanfallande begränsningar på rutnätet och avvisas.
- En rätsidig form kan **så som den är ritad** tangera en annan inifrån eller ha ett positivt gap som är mindre än rutnätet, och sedan avrundas så att den delvis hamnar utanför. Om samma sammanhängande kontur når längre in än marginalen avvisas den. Ett litet ritat gap kan gå förlorat; ingen exakt gräns för det största förlorade gapet anges, och ingen garanti ges för varje tangering eller nästlad form. Detta gäller avrundningen till rutnätet, skilt från samplingen av kurvor. Tangeringar enbart utifrån och en samplad form som förblir innanför efter avrundningen får inga nya avvisningar av denna avrundningsgräns.

Rutnätets kontrollfall med rak vägg, med sned kant som stannar innanför, med separata former och med nästlade former kan genereras och postas. Kontrollfallen med båge mot sned vägg postar också med standardvärdet och med 0.00001 mm sammanfogningstolerans. Ett internt kontrollfall med en cirkel som tangerar vid en axel genereras, men det befintliga fyndet "cross in XY at shared depth" blockerar postningen. En invändig snedkant som inte ligger på rutnätets punkter och en invändig cirkeltangering i en riktning utan samplingspunkt avvisas. Detta är specifika kontrollfall, inte ett löfte för varje ritning med samma allmänna beskrivning. Granska den namngivna avvisningen och den genererade rörelsen; enbart generering garanterar inte att det är tillåtet att posta.

Vid en spetsoffset som inte är noll avvisas även, med kedjans namn, en offsetbana som överlappar en intilliggande vald bana; den befintliga kontrollen av säkerhetsavståndet lättas inte av samplingsmarginalen. Det befintliga testet av offsetbandet har också en rutnätsgräns: en överlappning eller ett gap mellan banden som är mindre än rutnätet kan försvinna vid avrundningen. För väggar vid X=0 och X=2 och minsta konradie 1.0000002 mm ligger en ideal bandöverlappning på 0.0000004 mm under det rutnätet. Den nya urvalskontrollen ändrar inte denna befintliga gräns. Behåll begränsningsinställningarna under **Boundary** på standardvärdena: konen för en fas ligger på den valda väggen, så dess bana kan varken offsetas eller klippas. Denna befintliga avvisning gäller både modellkällor och skisskällor; välj andra kedjor i stället.

Via MCP anger du profilen som källa i `add_operation`, eller använder `list_features` och `set_operation_geometry` för att välja dess kedje- eller lager-ID. Sida och riktning är fortfarande operationsparametrar. Generera och verifiera före postning. Spara och öppna igen bevarar de valda kedjorna och banan. Den nya stämpeltermen, som bara gäller fasning från skiss, gör att banor som sparats av tidigare PR-byggen blir inaktuella, så en gammal överlappande bana kan inte postas bara för att dess indata är oförändrade. Generera om den med de nya urvalskontrollerna. Fasning från skiss tar dessutom en gång ett fingeravtryck av den exakta primitivgeometrin i varje använd ritning. Om en ritning ersätts under samma namn kan den gamla banan inte längre förbli aktuell bara för att dess kedje-ID är oförändrade. Redigering av någon annan del av samma ritning kan också göra operationen inaktuell; generera om den. De kedje-ID som används för urval förblir stabila. Stämplarna för fasning från modell, avgradning och andra operationer är oförändrade.

Om du bara vill fasa en del av en kantslinga på en solid modell väljer du en eller flera öppna kedjor. Sammanhängande val ger en körning. Separata kedjor får separata körningar. Fräsen går in i och ut ur varje körning på tomskärssidan. Varje körning kräver en modellvägg på fasdjupet. När **Top of Part Z** står ovanför den valda kanten och ingen vägg hittas på fasdjupet under den, läser körningen i stället av väggen strax under den valda kanten, och konen arbetar från kantens egen höjd. En körning som saknar vägg på båda ställena avvisas: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Låt de områdesformande begränsningsinställningarna under **Boundary** vara avstängda för öppna kedjor.

**Do not touch** på fliken Geometry skyddar modellytor eller kantkedjor mot en 2D Chamfer. Välj **Pick protected**, markera objekten och **Apply**. **Clearance** lägger till ett extra avstånd. De övriga begränsningsinställningarna gäller fortfarande inte. Konens bana är den valda kanten, så den varken flyttas eller trimmas runt ett objekt. Varje skär, nedmatning och förbindning kontrolleras mot hela verktyget: konen, spårlängden ovanför den, skaftet och verktygshållaren. Konen tolkas som en kon, inte som cylindern runt den. Förbindningar i snabbmatning lyfter över ett skyddat objekt i en upprätt uppställning. En bana som ändå kommer närmare än säkerhetsavståndet avvisas med namn (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) och ingenting postas. Välj öppna kedjor för att bara fasa de kanter som går fria. En yta på själva den fasade kanten kan inte skyddas: konen skär i den, och avvisningen anger den med namn.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Fasbredd | 0.8 |
| Geometry | Fasvinkel | 45° |
| Geometry | Sida | Auto |
| Geometry | Tolerans | 0.01 |

Botten ställs inte in: den följer av bredden och vinkeln. Det finns ingen flik Passes.

**Vanliga avvisningar:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (fasoperationen låter sin yta följa en kon – den kräver en fasfräs); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees"; "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at".

I ett slutet stick från en modellkälla skriver 2D Chamfer bågar med cirkulär interpolation (G2/G3) där kurvanpassningen håller sig inom toleransen.

## Cirkulär

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vy uppifrån av koncentriska stick som rensar en cirkulär ficka.](../../../operation-paths.svg#Circular)

**Används till:** en rund ficka med angivet centrum och angiven radie, som skärs i ringar, med plan eller kupolformad botten (**Vault - dome floor**). Välj den framför Pocket när cirkeln är ett mått och inte en modellyta.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Centrum X / Centrum Y | 0 / 0 |
| Geometry | Radie | 25 |
| Geometry | Vault - kupolformad botten | av |
| Stick | Sidosteg / Bearbetningstillägg | 3 / 0 |
| Höjder | Skärdjup | 5 |
| Inkörning / utkörning | Inkörning | Plunge, skruvlinjeradie 1 |

En plan Circular skär alla ringar på en nivå i en enda genomgång på djupet, med en inkörning för varje nivå, på den första ringen i ordningen **Pass starts at**. Förbindningen från en ring till nästa är en radiell matning i skärplanet, som enligt ringregeln har bevisats vara fri, så att verktyget inte lyfter och går in igen vid varje ring. En förbindning som inte kan bevisas fri lyfter i stället, och en anmärkning på banan anger orsaken. Ringarnas radier och bågarna i varje ring ändras inte.

En plan Circular tar en startpunkt och en utkörningspunkt (fliken Geometry, eller ett klick i vyporten). Varje punkt läses som en stråle från cirkelns mitt; endast dess X och Y räknas. Den första ringen i ordningen **Pass starts at** börjar på startstrålen, och varje följande ring börjar på den motsatta strålen. På den sista nivån skär den sista ringen ett helt varv och fortsätter sedan, i skärriktningen, till utkörningsstrålen. En punkt i mitten, utanför cirkeln, på en välvd Circular eller på en lutad Circular avvisas, och meddelandet anger den vid namn. När ingen punkt är angiven ändras inte banan.

Med utkörningen **Perpendicular** lämnar den sista ringen på varje nivå väggen med skärande matning, rakt mot cirkelns mitt, innan verktyget lyfter. En ring som är för liten för utkörningen har ingen plats att gå ut i sidled: där matar verktyget rakt upp ur sitt eget skär, och banan anger det. Om ingen utkörning är inställd ändras inte banan.

En lyft förbindning går ner igen med den Ramp eller den skruvlinje (Helix) som du valt. Där det inte är möjligt matar verktyget i stället rakt ner. Om den nedmatningen går in i en pelare som inget tidigare skär har rensat varnar banan med `EntryStandIn` (som räknar varje sådan nedmatning), och anmärkningen säger "plunged into material at the plunge feed" (matade ner i materialet med nedmatningshastigheten). Varningen är rådgivande: postningen stoppas inte. Ett verktyg som inte är centrumskärande får aldrig den nedmatningen; dess lyfta förbindningar går ner igen längs en skruvlinje. Ett centrum som ligger en bråkdel av en mikrometer utanför mikrometerrutnätet förbinder sina ringar i planet som vilket annat som helst.

En **Vault**-botten behåller ordningen ring för ring: varje ring har sin egen djupstege, och Circular går lodrätt upp till frigångsplanet **Clearance** som ställs in under **Heights**, förflyttar sig över där och går in i nästa ring. Med Top Z 0 och Clearance Z 10 mm sker till exempel förflyttningen mellan valvringarna vid Z 10 även när ringarna skär under Z 0. Ett "clearance plane below the first cut level" (frigångsplan under den första skärnivån) avvisas; höj Clearance före generering.

**Vanliga avvisningar:** "circle radius must be positive" (cirkelns radie måste vara positiv); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (sidosteget måste hållas inom fräsens radie – den sista ringen kan lämna en oskuren kärna).

## Gänga

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vy av verktygets spiralformade rörelse runt en innergänga.](../../../operation-paths.svg#Thread)

**Används till:** fräsning av en innergänga med ett spiralformat gängfräsningsverktyg. Välj det framför en gängtappningscykel för stora gängor, hårda material eller en maskin utan spindel för synkroniserad gängning. Stigningen kommer från verktyget.

**Val:** hål, som hittas med **Detect holes**. Verktyg: ett verktyg för gängfräsning (ett verktyg av typen gängtapp som anger stigningen).

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Bottom Z | varje håls egen botten (kan åsidosättas) |
| Stick | Radiell ansättning per stick | 0.1 |
| Matningar | Medfräsning | på (en högergänga) |

**En gänga under en försänkning** skärs från försänkningens botten och nedåt, i den smalare urborrningen under den. Tre fall avvisas med ett meddelande som namnger fallet och anger hålets X Y: en urborrning som inte går obruten ner till gängans botten ("thread milling cuts only a bore it can see") (gängfräsning skär bara en urborrning som den kan se); en gänga som når in i steget, där den smala urborrningen är mindre än en stigning djup ovanför gängans botten; och ett steg som står innanför gängans ytterdiameter, där fräsens tänder skulle skära i det.

**Ett genomgående hål** gängas till sin utgång. Fräsen går förbi utgången med **Break-through** (fliken Heights). Standardvärdet är en gängdelning, eller en fjärdedel av stigningen (den axiella vägen på ett varv) för en gänga med fler än 4 ingångar, eftersom inkörningsbågen stiger en fjärdedel av stigningen innan gängan börjar. Om du anger en kortare Break-through än den höjningen har operationen en anmärkning som anger hur mycket av hålet vid utgången som saknar gänga. Fräsen behöver så mycket fritt utrymme under detaljen.

**Vanliga avvisningar:** "thread milling needs at least one hole" (gängfräsning kräver minst ett hål); "a thread mill needs a positive pitch to time its helix against" (ett verktyg för gängfräsning behöver en positiv stigning att tajma sin skruvlinje mot); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (ansättningen måste ligga mellan noll och det gängdjup i mm som den här stigningen ger); "the thread at (...) reaches into the step ..."; "the step above the thread at (...) stands inside the thread's ... mm major diameter ...".

## Borrning

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vy från sidan av en axiell borrörelse och återdragning.](../../../operation-paths.svg#Drill)

**Används till:** borrning, punktborrning, gängning och urborrning med fasta cykler. **Detect holes** fyller hållistan från modellen; en ny Drill är tom från början och vägrar att generera förrän den har hål.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | R-plan (matningen börjar här) (`top_z` i MCP) | modellens överkant + 2 mm |
| Höjder | Bottom Z | varje håls egen botten; **Override the hole floors** för att ange en |
| Stick | Cykel | Auto: verktyget avgör (en gängtapp gängar, en borrstång gör en urborrning, ett borr väljer efter djupet i material i förhållande till sin diameter); eller Punktborrning, Borrning, Stickborrning, Gängtappning (styv), Urborrning, Bakre urborrning, Gängtappning (flytande hållare), Brotschning, Finurborrning, Djup stickborrning (full återdragning), Gängtappning (styv, spånbrytning) |
| Stick | Stickdjup | Auto (efter cykeln) |
| Stick | Fördröjning i botten | 0 s |

Verktyg: borr, gängtapp eller borrstång.

I MCP (`add_operation`, `edit_operation` och `list_operation_types`) är `top_z` borrcyklernas R-plan: höjden där snabbmatningen upphör och matningen börjar, inte hålets mynning. I en ny Borra är `top_z` som standard 2 mm ovanför modellens överkant, så att verktyget närmar sig fritt från ytan och en gängtapp får en inlöpssträcka. Om du lägger R-planet på ett håls överkant genererar och postar CamCraft ändå operationen, och lägger till en anmärkning (`R plane on hole top:`) som varnar för att det inte finns något avstånd för ansättningen eller någon inlöpssträcka för gängtappen.

Auto mäter varje håls djup från dess mynning, inte från R-planet. Tomskäret mellan R-planet och hålet räknas inte. Ett borr får borrcykeln (`G81`) upp till en diameter i material, spånbrytande stickborrning (`G73`) upp till fyra diametrar och stickborrning med full återdragning (`G83`) därutöver. Välj **Deep peck (full retract)** för att få `G83` i vilket hål som helst, till exempel i ett kletigt material där spånorna packas.

Välj **Tap (rigid, chip break)** (`chip_break_tap` i MCP) för en gängtapp som måste bryta spånan i ett djupt hål eller i ett material som ger långa spånor. Gängtappen skär ett **Peck depth**, backar ur gängan och fortsätter att skära. Detta är säkert endast på ett styrsystem som håller spindeln och matningen synkroniserade medan gängtappen backar ur. Därför väljs det aldrig automatiskt, och det kräver ett inmatat stickdjup: Auto avvisas, och meddelandet nämner det vid namn. Endast Fanuc-postprocessorn skriver det, som `Q` på `G84` efter `M29 S`, och endast när dess alternativ **Rigid tap M29 before G84** är på. Alla andra postprocessorer avvisar operationen, nämner den vid namn och skriver ingen fil. Styrsystemet avgör hur långt varje urbackning går (en kort sträcka eller till R-planet; Fanuc-parameter 5200 bit 5). Verktygsbanan och simuleringen visar varje urbackning till R-planet, vilket är den längre av de två.

Borrningen avvisar en icke-ändlig hopphöjd, botten, stickdjup eller beräknad botten, och nämner den vid namn, innan den planerar sticken. En tvärborrning (Cross Drill) kontrollerar också varje snabbmatning som går över i matningen mot detaljämnets radie, och avvisar en snabbmatning som korsar spindeln eller för borrets egg innanför detaljämnets radie.

Tvärhål bearbetas med drivna verktyg: de kräver en svarv eller en svarvfräs med en revolver. På en maskin för fräsning, plasma, vattenskärning, laser, trådgnist eller sänkgnist avvisar **Generate** en Cross Drill och nämner den vid namn ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (tvärhål bearbetas med drivna verktyg - den monterade maskinen saknar revolver)). **Detect holes** på en fräs hoppar över ett radiellt hål och anger var det finns och vad du ska göra: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (det radiella hålet hoppades över: maskinen är en fräs utan revolver - borra det i en uppställning som är vänd mot hålet).

En tvärborrning kan använda en modell med reducerad noggrannhet när dess gallernätsfel lämnar en positiv verifieringstolerans. CamCraft ökar det erforderliga avståndet, inkörningen, räckvidden och säkerhetsavståndet för verktygshållaren för att ta hänsyn till det felet. CamCraft skärper också kontrollerna av detaljen och av radiella snabbmatningar. Om felet förbrukar hela toleransen, importera modellen igen med en högre stegbudget.

Cykeln **Bore** (en expanderande urborrning: matning in, sedan snabbmatning ut) kräver ett spindelstopp före återdragningen. Heidenhain, TinyG och Carvera kan inte göra det, så de avvisar den, med eller utan fördröjning: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (urborrning kräver ett spindelstopp före återdragning i snabbmatning - expanderande urborrning stöds inte av denna postprocessor; avvisad, inte postad). Vanlig borrning är fortfarande tillgänglig i de postprocessorerna. Välj en annan postprocessor eller en annan cykel.

Håldetekteringen håller isär koaxiala hål i skilda plattor. Två urborrningar som ligger i linje tvärs över ett inneslutet hålrum (en vägg som är vidare än väggarna på var sida om den, så att inget rakt verktyg når den från någondera änden) är två hål, båda ej genomgående vid hålrummet, och inte ett enda avsatt genomgående hål tvärs över tomrummet.

I Borra, Urborrning och Gänga har varje grupp för startpunkt och utkörningspunkt en knapp **Pick**: ett klick på ett hål skriver in hålets centrum. Ett klick där det inte finns något hål skriver ingenting, och statusraden talar om det. En Borra som gängar (**Tap (rigid)**, **Tap (floating holder)** eller Auto med en gängtapp) avvisar ett hål som ingenting har borrat. CamCraft läser av det obearbetade detaljämnet innanför gängans kärncirkel, uppifrån och ned till gängtappens lägsta punkt, och det material som uppställningens tidigare operationer lämnar kvar där det obearbetade detaljämnet är i vägen. Ett hål som fortfarande är stängt avvisas, och meddelandet namnger det med dess position, höjden där något är i vägen och den kärndiameter som ska borras: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (lägg till en borroperation med minst kärndiametern, djupare än gängtappen, före gängtappningen). Om inget har skurits tidigare, eller om ett tidigare program inte kan läsas, räknas hålet som inte öppet. En uppställning utan detaljämne räknas aldrig som tomskär, så där kan endast det tidigare programmet öppna hålet. Om Borra flyttas till efter gängtappningen markeras gängtappningen som inaktuell.

Borra, Urborrning och Gänga rapporterar inte längre ett oönskat ingrepp i detaljen vid varje rörelse när ett ej genomgående hål har en tunn botten som ligger över en lägre öppning och verktyget får plats i hålet. Den tunna botten visar inte längre öppningen under som en vägg i hålet. En vägg som står i hålet, till exempel den plana sidan i en D-urborrning, eller ett hål i modellen som är smalare än det deklarerade, stoppar fortfarande postningen.

**Vanliga avvisningar:** "no holes to drill" (inga hål att borra); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model"; "tap leaves no thread core" (gängtappen lämnar ingen gängkärna); gängtappning i ett hål som inte är borrat.

## Urborrning

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vy över cirkulär interpolation inuti ett hål.](../../../operation-paths.svg#Bore)

**Används för:** urfräsning och färdigbearbetning av ett hål med en ändfräs som är mindre än hålet. Strategin **Rings** skär vida hål i koncentriska ringar, nivå för nivå: på varje nivå går verktyget ned i centrum, radiella svepningar öppnar varje ringband och den sista ringen färdigbearbetar väggen. Strategin **Helical** skär en försänkning eller ett hål upp till två gånger verktygsdiametern utan rak nedmatning (se nedan). Välj Urborrning i stället för en urborrningscykel i Borra när det inte finns någon borrstång i rätt storlek.

**Val:** hål, som hittas med **Detect holes**.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Skärdjup (skruvlinjens stigning för Helical) | 5 |
| Höjder | Bottom Z | varje håls egen botten |
| Stick | Strategi | Rings (nivå för nivå) |
| Stick | Fjädringsstick (endast Helical) | av |
| Stick | Sticket börjar vid (endast Rings) | Auto |
| Stick | Bearbetningstillägg | 0 |
| Stick | Tolerans | 0.01 |

**Pass starts at** anger ringarnas ordning på varje nivå. **Auto** skär från centrum och utåt och slutar på väggen. Ett hål har ingen innervägg, så **Inside** ger samma ordning. **Outside** skär först ringen vid väggen och arbetar sig sedan in mot centrum. Varje nivå börjar ändå med nedgången i centrum.

**Vanliga avvisningar:** "boring needs at least one hole" (urborrning kräver minst ett hål); "clearance plane below a hole entry" (frigångsplanet ligger under ett håls ingångspunkt).

För ett ej genomgående hål utgår ringavståndet från fräsens räckvidd vid botten, så att en fräs med hörnradie inte lämnar en invändig ås på botten. Små hål får en enda ring när ringens bottenband möts. En plan som kräver fler än 4,096 (fyratusennittiosex) ringar avvisas före genereringen; se över hålets och verktygets mått.

Sidan för Urborrning har gruppen **Entry**: rak nedmatning (standard), **Ramp** eller **Helix** (skruvlinje). Ansättningens rampvinkel och skruvlinjevinkel begränsar varje nedgång. Inkörning med ramp eller skruvlinje fungerar ned till ett hål som är 0.025 mm vidare än verktyget. En Arc-inkörning avvisas, och meddelandet nämner den vid namn.

En **Ramp**-inkörning i Urborrning går i sicksack längs den första radiella svepningen. En inkörningsvinkel som inte är angiven betyder 3 grader. En separat länkvinkel gör den inte brantare. Om svepningen är för kort anger verktygsbanan att den ersätter rampen med en rak nedmatning med nedmatningshastigheten; återgången ned till en ring nämns också i anmärkningarna om inkörningen.

### Strategin Helical

Ställ in **Strategy** på **Helical** på fliken Passes. För varje hål förflyttar sig verktyget över hålet på frigångsplanets höjd och går ned till nedmatningshöjden ovanför materialet. Sedan skär det en enda sammanhängande skruvlinje med fräsens egg på den färdiga väggen, därifrån till hålets botten. Vid botten kör det ett helt plant cirkelvarv för att ta bort rampsteget. Sedan går det från väggen in till centrum och gör en återdragning. **Spring pass** lägger till ett andra cirkelvarv vid botten utan extra djup. I ett genomgående hål fortsätter skruvlinjen förbi botten med genombrottsmåttet.

Fliken Heights kallar skärdjupet **Helix pitch**: hur långt verktyget går ned för varje varv av skruvlinjen. **Climb milling** på fliken Feeds bestämmer riktningen (medfräsning är moturs, G3). Skruvlinjen använder rampmatningen på fliken Lead-in när du har angett en, annars skärmatningen. När gränsen **Engagement** på fliken Lead-in är på, skalas skruvlinjens matning och matningen för den första cirkeln på botten till gränsen, och anteckningarna för verktygsbanan anger det. Fjädringssticket behåller skärmatningen. Nivålänkarna på fliken Lead-in gäller inte, eftersom skruvlinjen inte har några nivåer.

En enda skruvlinje rensar botten bara när fräsens innersta egg når centrum. Med en plan ändfräs är det största hålet två gånger verktygsdiametern (plus två gånger bearbetningstillägget): en ändfräs på Ø6 skär hål upp till Ø12. **Detect holes** hoppar över ett bredare hål och namnger det. Använd strategin Rings eller ett större verktyg för det hålet.

En fräs som inte skär över centrum har en oskuren kärna vid sin axel (en fjärdedel av diametern, samma regel som vid nedstick). Skruvlinjen skär hålets axel bara när väggcirkeln hela tiden ligger minst så långt från den, så det minsta hålet för en sådan fräs är dess diameter plus halva diametern (plus två gånger bearbetningstillägget): Ø9 med en ändfräs på Ø6. Ett verktyg som skär över centrum har ingen sådan gräns.

**Pass starts at** gäller inte för strategin Helical, eftersom en enda skruvlinje per hål inte har någon ringordning för sticken. Låt den stå på **Auto**.

Exempel: en försänkning för M6, Ø11 x 7 djup, med en plan ändfräs på Ø6 och en stigning på 1 mm för skruvlinjen. Verktyget börjar skruvlinjen 2 mm ovanför materialet (standardhöjden för nedstick) och gör nio varv ned till botten. Sedan skär det en cirkel på botten.

**Avslag för Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (hålet är för brett för en enda skruvlinje med fräsen: skruvlinjen lämnar en kärna på botten); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (skruvlinjen i hålet går ned brantare än gränsen: ställ in skärdjupet, alltså skruvlinjens stigning, på det angivna värdet eller mindre) (värdet är avrundat nedåt, så att du kan skriva in det som det visas). En skruvlinje som är brantare än 15 grader är nästan ett nedstick. Det inträffar i ett hål som är bara lite bredare än verktyget. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (hålet är för litet för en skruvlinje med en fräs som inte skär över centrum); "Pass starts at ... is not available with the Helical strategy" (inställningen för var sticket börjar är inte tillgänglig med strategin Helical).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
