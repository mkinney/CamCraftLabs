+++
title = "Operationer för 3D-fräsning"
description = "Ett avsnitt per typ av 3D-fräsning: vad den används för, dess viktigaste inställningar och standardvärden, vad den väljer och de avslag du mest sannolikt stöter på."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för typerna i gruppen **Milling 3D** i menyfliksområdet för [operationer](@/guide/operations/_index.md): 3D-fickfräsning, 3D-färdigbearbetning och Gradning. För själva flikarna och vad ett klick väljer, se den sidan; för vad ett avslag betyder i allmänhet, se [Att läsa ett avslag](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett tumdokument) och matningar i mm/min (in/min). Standardvärdena nedan är de som en nyskapad operation börjar med: matning 1200, nedmatning 300, medfräsning på, frigångsplan 25 över detaljämnets ovansida, överkant vid modellens överkant, nederkant vid modellens nederkant, skärdjup 5 och sidosteg 3. En operation som har bytt typ behåller de tal den redan hade. En ny 3D-fickfräsning som skapas med ett verktyg sätter radien för inkörningens skruvlinje till 0.4 x verktygsradien, avrundad till 0.01 mm och begränsad till verktygsradien. Utan verktyg är skruvlinjens radie från början 1.

De tre typerna utgår från själva modellen: området de arbetar i är modellens skugga sedd ovanifrån, och nivåerna, ytorna och kanterna kommer från modellens facetter. Gradning kan begränsa sin uppsättning kanter med valda kedjor, enligt beskrivningen nedan. 3D-fickfräsning och 3D-färdigbearbetning använder inställningarna Boundary på fliken Geometry (inneslutning, offset, extra begränsningar) för att arbeta i ett mindre område; **3D Pocket** stöder även skyddade ytor och kanter med **Do not touch** (skäreggar, skaft och verktygshållare hålls fria vid varje skär, inkörning, skallyft, reststick och snabbmatningslänk på det inställda avståndet **Clearance** plus **Stock to leave**, och ytorna och kanterna markeras i vyporten när de är valda). Gradning har inget område att begränsa.

**Inkompatibel ändring av filformatet:** skyddet Do not touch använder projektformat version 73. Byggen som bara läser version 72 eller tidigare avvisar den nyare filen i stället för att ta bort skyddet. Äldre projekt läses in med tomt skydd. Spara en äldre kopia när du behöver ett äldre bygge.

I en detaljorienterad uppställning för fräsning läser **3D Pocket**, **3D Adaptive** och **3D Finish** modellen, höjderna och områdesreglagen i den uppställningens koordinatsystem. Valda källytor och reglagen för Boundary stöds där. Detta aktiverar inte ett lutningsbart operationsplan eller andra overifierade typer; de får fortfarande avslag som namnger dem. Se [Uppställningar](@/guide/set-up/setups.md).

Varje typ kontrollerar sitt verktyg: 3D-fickfräsning skär med en plan ändfräs, fullradiefräs eller hörnradiefräs, 3D-färdigbearbetning med en fullradiefräs (eller, endast i mönstret Waterline, en plan ändfräs eller hörnradiefräs), Gradning med en fasfräs. Ett felaktigt verktyg avvisas med ett meddelande som namnger det ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), och ett dokument utan något lämpligt verktyg får uppmaningen att lägga till ett i verktygsbiblioteket.

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

<a id="3d-pocket"></a>

## 3D-fickfräsning

<!-- catalog:examples:start -->
**Exempelfall**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vy över grovbearbetningsstick på successiva nivåer runt en 3D-modell.](../../../operation-paths.svg#Pocket3D)

**Används för:** grovbearbetning av en 3D-detalj nivå för nivå, från Top Z ned till Bottom Z. På varje nivå rensar verktyget runt det material som står över den, så nivåerna följer modellens form i stället för en enda plan botten. Välj den framför 2D-fickfräsning när detaljen har en 3D-form, och lämna material som en 3D-färdigbearbetning kan ta bort.

**Val:** inga behövs; den utför grovbearbetning runt hela modellen. Operationer före den i programmet räknas: den skär bara där deras material fortfarande står kvar.

En verktygsbana för grovbearbetning av hela modellen rensar ända ut till detaljämnets kontur, även material långt utanför modellens silhuett. Vid ett urtag som är öppet i sidan går den förbi den öppna kanten så att den inte lämnar en rygg med verktygets radie. Andra detaljer förblir skyddade; en bana som skär i en sådan ger en varning och kan inte postprocessas. Valda områden och områden som styrs av Boundary behåller sina angivna gränser. **3D Adaptive** använder samma bana för grovbearbetning med sin adaptiva strategi.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Skärdjup | 5 |
| Höjder | Hopp under frigångsplanet (Återdragning Z) | av: varje länk går upp till frigångsplanet Clearance Z |
| Stick | Sidosteg | 3 |
| Stick | Bearbetningstillägg | 0 |
| Stick | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Stick | Sticket börjar vid | Auto (Inside, Outside: läses av Waterline, Offset rings och nivåer där Adaptive går över till reservmetoden) |
| Stick | Optimal belastning (% av D) | cirka 14.6 (används av Adaptive och Offset rings) |
| Stick | Metod (endast Adaptive) | Spiralformad (trochoidfräsförfarande) |
| Stick | Offsetskal | av |
| Stick | Restgrovbearbetning | av |
| Stick | Optimering av matningen | av |
| Inkörning / utkörning | Inkörning | Skruvlinje, radie anpassad efter verktyget (1 utan verktyg); Plunge, Ramp och Arc finns också |
| Inkörning / utkörning | Mellan stick / Mellan nivåer | Stanna nere / Frigångsplan |

Adaptive planerar varje nivå med konstant belastning; en nivå som dess planerare avvisar skärs med Offset rings, och verktygsbanan anger det. En sådan nivå börjar sina ringar där **Pass starts at** anger (Inside eller Outside); med Auto behåller den ordningen för Offset rings, och en anteckning för banan namnger sidan. Under Adaptive väljer **Method** Spiralformad eller Trochoidfräsförfarande. Trochoidfräsförfarandet rensar varje nivå med slingor som håller sig inom den nivåns område. Slingorna går in via sin egen skruvlinje för urborrning och länkas över återdragningsplanet, så inställningarna för inkörning och länkar läses inte på en trochoidal nivå. En nivå som slingorna inte kan skära skärs med den spiralformade planen, och banan anger dess Z. Offsetskal och Restgrovbearbetning behåller Offset rings. **Offset shells** låter ringarna följa modellens yta mellan nivåerna, så att en brant vägg skärs som med en vattenlinje i stället för som en trappa. **Rest roughing** lägger till en avslutande stege med halva steget för det som nivåerna lämnar kvar. **Feed optimization** sänker matningen vid tyngre ingrepp under den programmerade matningen (aldrig över den).

**Den största sidomatningen.** En sidomatning som är bredare än vad verktygets spets bearbetar lämnar ryggar mellan raderna i Zigzag och Auto, eller en kvarstående pelare mitt i ringarna i Waterline. Gränsen beror därför på spetsen, och ringar tar halva sidomatningen för rader:

| Verktyg | Zigzag och Auto | Waterline |
|---|---|---|
| Plan pinnfräs | diametern | halva diametern |
| Fräs med hörnradie | den plana delen (diametern minus två hörnradier) eller 0.6 av diametern, det större av dem | hälften av det |
| Fullradiefräs | 0.6 av diametern | 0.3 av diametern |
| Fräs med vändskär och en ställvinkel under 90 grader | den plana delen vid spetsen: 48.4 mm för 45-gradersfräsen för planfräsning, trots att dess angivna diameter är 60 mm | halva den plana delen vid spetsen: 24.2 mm |

En fullradiefräs, eller en fräs med stor hörnradie, lämnar vid sin gräns ryggar på högst en tiondel av sin diameter.

En bredare sidomatning avvisas, och meddelandet anger den vid namn ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"). Rotary Offset och Multi-Axis Rough har samma gränser.

När **3D Adaptive** går över till reservmetoden Offset rings utlöser den varningen **Adaptive fell back to Offset rings**, som räknar en för varje sådan nivå (och område). Operationssidans status listar varje anteckning om reservmetoden under varningen: anteckningarna namnger varje område och anger varför den adaptiva planeraren inte kunde skära det. Till exempel behåller ett offsetskal Offset rings eftersom den adaptiva planens lyfta returer verifieras på ett plan. Varningen om reservmetoden är endast rådgivande: **postprocessningen hålls inte tillbaka**, eftersom ringarna fortfarande verifieras. En varning om kollision eller om oavsiktligt ingrepp i detaljen stoppar fortfarande postprocessningen. Om du vill ändra planen, granska det namngivna området, justera dess strategi eller parametrar och generera sedan på nytt.

**Förbindelser intill kvarlämnat material.** Där en tidigare operation har lämnat material på en vägg (till exempel ett bearbetningstillägg, eller för att verktyget var för brett för ett hörn) går en förbindelse som går ned intill väggen inte i snabbmatning genom materialet. Den går i snabbmatning ned till strax ovanför det kvarlämnade materialet och fortsätter med nedmatningshastigheten längs samma linje. Med ett verktyg med kulformad nos eller hörnradie räknas även verktygets hörn: en snabbmatning vars rundade hörn skulle svepa genom det kvarlämnade materialet intill väggen matas på samma sätt. Anmärkningarna för verktygsbanan anger detta, och Verify avvisar en snabbmatning genom sådant material om en sådan snabbmatning fortfarande finns kvar i ett program, och namnger den.

**Vanliga avvisningar:** "nothing to cut: the model fills the pocket at every level" (inget att skära: modellen fyller fickan på varje nivå); "nothing left to cut - the operations ahead in the program already machined this area" (inget kvar att skära – tidigare operationer i programmet har redan bearbetat området); "helix radius must be positive and at most the tool radius" (skruvlinjens radie måste vara positiv och högst lika med verktygsradien); "optimal load must be in (0, 50] % of the tool diameter" (den optimala belastningen måste ligga inom det tillåtna intervallet i procent av verktygsdiametern); "retract plane sits inside the material" (återdragningsplanet ligger inne i materialet).

När det finns utrymme kvar men fräsen inte får plats anger avvisningen verktygsdiametern och bearbetningstillägget. Använd ett mindre verktyg eller minska arbetsmånen endast om jobbet tillåter det. Detta skiljer sig från en modell som fyller varje nivå, där det inte finns något mål att rensa.

Innan en upprätt fickfräsning 3D Pocket genereras kontrollerar CamCraft om ett bredare skaft eller en bredare verktygshållare skulle nå material vid **Bottom of Part Z**. Även beröring avvisas. Meddelandet namnger verktyget och dess skaft- eller hållarband: höj Bottom of Part Z eller använd ett verktyg med längre räckvidd. Denna försiktiga djupkontroll tar inte hänsyn till utrymme i sidled eller till material som avverkats tidigare, så ett djupt jobb kan avvisas även där det verkar finnas säkerhetsavstånd i sidled.

Fickfräsningen 3D Pocket tar en startpunkt och en utkörningspunkt. Varje nivå går ned på sin första ring i punkten närmast startpunkten. Zigzag-raderna börjar från sin närmaste ände. Operationen slutar på sin sista ring i punkten närmast utkörningspunkten. Ett omöjligt val avvisas, och meddelandet namnger det. Adaptive och restgrovbearbetningen (Rest roughing) avvisar punktvalen och namnger dem.

En rund nivå under Adaptive får den korta spiralformade banan. Avrundningsbrus från offset i konturen ger inte längre en plan som är tre gånger för lång.

En restoperation (fickfräsningen 3D Pocket, den fleraxliga grovbearbetningen Multi-Axis Rough, rest 2D Pocket eller 2D Adaptive) simulerar de föregående operationerna i sitt bakgrundsjobb. GUI- och MCP-anrop fortsätter att svara medan operationen förbereds.

När ett stick startar om inne på en nivå efter ett hopp över återdragningshöjden Retract Z eller frigångsplanet Clearance Z (till exempel på andra sidan av en ö) kontrollerar CamCraft om en tidigare rak skärrörelse på eller under det djupet redan har passerat över omstartspunkten och därmed bevisar att verktygets hela skiva går fri (bågar bevisar inte att hela skivan går fri). Om det inte är bevisat att hela skivan går fri och **Entry** inte är **Plunge**, provar CamCraft följande nedgångar i tur och ordning utan att korsa en tidigare rörelse eller dyka ned i massivt material: operationens egen **Entry** (**Helix**, **Ramp** eller **Arc**) från skärplanet ovanför; en sicksackramp längs sticket (anmärkning `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); eller en rak neddykning (anmärkning `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). När **Entry** är **Plunge** med ett verktyg som skär över centrum, eller när det är bevisat att hela skivan går fri, dyker omstarten ned utan anmärkning.

Om verktyget har **Centre cutting** avstängt kontrolleras vid en omstart av ett stick inne på en nivå också huruvida tidigare skärrörelser på eller under det djupet har rensat verktygets kärna (inom halva verktygsradien, eller en fjärdedel av verktygsdiametern, från omstartsaxeln). När kärnan fortfarande står i massivt material provar CamCraft en **Helix** eller en sicksackramp längs det första skäret och avvisar operationen, och namnger den, om ingen av dem får plats (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). När tidigare skär har rensat kärnan provar CamCraft ändå först en ren **Helix** eller **Ramp**; om ingen av dem får plats avvisar CamCraft inte operationen utan dyker ned över den rensade kärnan med anmärkningen `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Valda ytor begränsar rensningen.** En fickfräsning 3D Pocket med valda ytor rensar endast de valda ytornas fotavtryck, som bestäms på samma sätt som färdigbearbetningen 3D Finish bestämmer dem och beskärs till bearbetningsområdet. Ett val som inte kan begränsa rensningen avvisas, och meddelandet namnger det; det tolkas inte som hela modellen: ingen yta, en vägg som ses från kanten längs verktygsaxeln, val på flera modeller eller ett fotavtryck utanför bearbetningsområdet. En 3D Pocket utan val, eller med val av hela entiteten, rensar hela modellen. En ficka som är öppen mot detaljens kant skärs förbi sin öppna kant, som i 2D Pocket; ett spår som är smalare än verktyget avvisas, och meddelandet namnger det.

**Ett verktyg som inte skär över centrum (en fräs för planfräsning).** CamCraft går in på varje nivå i följande ordning: från tomskär, fritt från detaljen, och därefter en matning in i sidled; annars en ramp; aldrig en neddykning i metall. En fickfräsning 3D Pocket av hela modellen går in på varje nivå med en neddykning i tomskär utanför detaljämnet för alla sådana verktyg, med Adaptive-planer samt med Offset rings och Waterline som startar **Outside**. **Stock to leave** breddar det tomskärsbandet, så att inkörningen till en nivå fortfarande sker från tomskär när material lämnas kvar. Inne på en nivå går en omstart av ett stick efter ett lyft först ned vid den närmaste änden, inom en verktygsdiameter, av ett tidigare rakt skär, där skivan redan är rensad, och matar in därifrån; där ingen sådan ände är bevisad gäller inkörningsregeln ovan. En förbindelse vid sammanfogning eller omstart korsar aldrig en matning som redan har gjorts på nivåns djup. Verktyget får också dyka ned där de tidigare operationerna i samma program (eller operationens egen restdel, i dess grova stick) har rensat allt under verktygets skiva, så att en fräs för planfräsning som färdigbearbetar efter en grovbearbetning dyker rakt ned där grovbearbetningen har rensat materialet, i stället för att rampa uppifrån.

På nivåer med Offset rings och Waterline som startar **Outside** sker inkörningen från sidan i en ring som nås från tomskäret bredvid detaljämnet: verktyget går ned i tomskär bredvid detaljämnet och kör in rakt från detaljämnets närmaste kant, i stället för en ramp eller en skruvlinje. Denna raka inkörning används endast där det är bevisat att den går fri mot detaljämnets hela kontur och den inte korsar nivåns eget skär; annars behåller ringen inkörningen ovan. Ringarna på dessa nivåer postprocessas som anpassade bågar, inte som många korta linjer.

Med **Entry positions (pre-drilled)** aktiverat går inkörningen på varje nivå i den vanliga nivåtrappan rakt ned i ett bevisat hål från en tidigare borroperation (Drill) i samma uppställning; se [Förborrad inkörning](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D-fickfräsning: grovbearbetning med Waterline-nivåer som avverkar material ovanför en krökt kupolyta](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish (färdigbearbetning)

<!-- catalog:examples:start -->
**Exempelfall**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vy över parallella finbearbetningsstick som följer en krökt yta.](../../../operation-paths.svg#Finish3D)

**Användning:** färdigbearbetning av 3D-ytor med en fullradiefräs till en angiven tolerans. En och samma typ omfattar alla mönster för färdigbearbetning; välj mönster efter terrängen. Använd den efter att en fickfräsning 3D Pocket har grovbearbetat detaljen.

**Val:** inga behövs; verktygsbanan täcker hela modellen. Med begränsningsinställningar (Boundary) klipps banan för hela modellen till området, och den lämnar det och går in igen via frigångsplanet.

**Do not touch** under **Geometry > Boundary > Boundaries** skyddar även modellytor eller kantkedjor vid färdigbearbetningen 3D Finish. Välj **Pick protected**, välj objekten, välj **Done**, ställ in **Clearance** och sedan **Apply**. CamCraft begränsar området för finbearbetningen så att hela verktygsenheten (skäreggar, skaft och verktygshållare) går fri från skärdjupen upp till frigångsplanet. Säkerhetsavståndet Clearance läggs till ett positivt **Stock to leave**. Slutkontrollen omfattar skär, inkörningar, lyft och förbindelser i snabbmatning; en osäker verktygsbana avvisas och kan inte postprocessas. Skyddade objekt förblir markerade medan operationen är vald.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Top Z / Bottom Z | modellens topp / modellens botten: den första ringens plan och den sista nivåns |
| Höjder | Hopp under frigångsplanet (Återdragning Z) | av |
| Stick | Mönster | Parallel |
| Stick | Kamhöjd | 0.05 |
| Stick | Kordatolerans | Auto: en fjärdedel av kamhöjden |
| Stick | Sidosteg | Auto: från kamhöjd och verktyg enligt kamhöjdslagen |
| Stick | Minsta steg | Auto |
| Stick | Ramp mellan linjer / Rampinkörningar i ringar | av / av |
| Stick | Rampvinkel (vid rampning) | 45° |
| Stick | Sidosteg i branta partier (endast Steep and shallow) | Auto |
| Stick | Referenskula (endast Pencil) | Ingen: alla konkava hörn |
| Matningar | Begränsningsstick först (endast Parallel) | av |
| Matningar | Matning för begränsningen (med begränsningssticket) | Auto: operationens matning |

**Boundary pass first** skär ett stick längs kanten på Parallel-rastret före rastrets linjer, med matningen **Boundary feed**. Varje linje börjar då i material som sticket redan har skurit, så den tar endast sitt sidosteg. Sticket följer rektangeln runt rasterlinjerna. Det har följande begränsningar:

- Det körs endast med mönstret Parallel. Alla andra mönster avvisas medan rutan är markerad.
- Det kräver ett verktyg med kulformad nos. En plan ändfräs eller en hörnradiefräs avvisas medan rutan är markerad.
- Rektangeln måste vara kanten på det område som linjerna skär. Ett runt eller L-format område, eller en riktning som är vriden i förhållande till områdets sidor, avvisas: sticket skulle lämna en del av kanten oskuren. Meddelandet namnger den punkt som sticket inte når.
- Startpunkter och utkörningspunkter avvisas medan rutan är markerad.
- Begränsningsinställningar, valda ytor och **Do not touch**-objekt klipper sticket på samma sätt som alla andra förflyttningar. Sticket följer inte den kant som de skapar. Om de skär in i rastret avvisas operationen medan rutan är markerad: lätta på dem eller avmarkera rutan.

Avmarkera rutan för att generera operationen utan sticket.

**Chord tolerance** begränsar felet när anpassade linjer och bågar följer modellen. Den är skild från **Cusp height**, som styr avståndet mellan sticken. Raden är dold för Pencil, Corner och Geodesic, som inte använder denna inställning.

För mönster som lägger till ringar på väggarna efter de flacka sticken är **Passes > Steep flanks** som standard inställt på **Waterlines**. Välj **Leave uncut** (`waterlines: false`) för att hoppa över ringarna på sidor som är brantare än 45°. Operationen varnar för att de branta sidorna förblir obearbetade. Kontrollera det kvarvarande materialet före nästa operation. Genereringen avvisar operationen om det inte finns något flackt skär. Waterline, Blend och Morph kräver ringarna.

**Fill openings** är **Off** som standard: banan följer modellen, med hål och allt. Ange en bredd, så täcks slutna hål och fickor som en skiva med den bredden inte kan komma in i med ett lock vid kanten, så att sticken går över dem och deras väggar förblir obearbetade. Locket följer den omgivande ytan över öppningen, så att sticken förblir jämna över det. Där kanten är för hög, för bred eller har för få punkter för den anpassningen får öppningen ett plant lock, och banans anmärkning anger hur många som fick det. Kontrollen mot överskärning använder fortfarande den verkliga modellen. Geodesic, Pencil och Corner kan inte fylla öppningar och avvisas, och meddelandet namnger mönstret; rensa **Fill openings** eller välj ett annat mönster.

Med **Ramp ring entries** påslaget avvisas operationen om en ramp på en ring inte kan skapas; den ersätts inte av en rak nedstickning, eftersom inget bevisar att nedstickningen går fri från det kvarvarande materialet. Avvisningen anger höjden för den avvisade rampen ("ramp entry at z ... refused"). Använd en ansats som har bevisats vara fri eller en annan strategi för färdigbearbetning.

**Gap link** (`gap_link`) väljer hur 3D Finish korsar ett mellanrum mellan körningar på ytan. **Jump**, som är standard, behåller hoppet med återdragning. **Straight** försöker med en förbindelse i matning på körningarnas spetshöjder och kontrollerar den svepta kulan mot modellen. Där den linjen skulle skära i modellen behåller CamCraft förbindelsen av typen Jump. Straight garanterar därför inte en kontinuerlig matning över varje mellanrum. Detta val gäller rasterkörningarna; geodetiska ringar behåller sina hopp. Äldre projekt behåller Jump.

Med **Hop below clearance (Retract Z)** påslaget går en förbindelse mellan två ringar på samma nivå på återdragningshöjden. CamCraft kontrollerar den förbindelsen mot modellen med den svepta kulan. Om förbindelsen skulle vidröra modellen går den i stället på frigångsplanets höjd. Endast förbindelsens höjd ändras. En förbindelse som går fri från modellen behåller återdragningshöjden. Nedgången till nästa ring kontrolleras från den höjd som förbindelsen använder.

Med en fullradiefräs finns det inget skärdjup att ange: nivåerna sjunker med 2 x sqrt(verktygsradie x Cusp height), så att kammen under kulan är ungefär lika med Cusp height (något mer vid ett grovt värde på Cusp height).

**Cylindrisk fräs eller hörnradiefräs (endast Waterline).** Välj mönstret Waterline och ange en **Stepdown**. Varje nivå från Top till Bottom skärs som hela slingor runt detaljen med raka förflyttningar, planerade med fräsens egen form, så att flacka områden mellan nivåerna behåller stegmärken. Verktyget går med snabbmatning inte lägre än 1 mm över modellens och detaljämnets översida och går därifrån nedåt och uppåt med matning. Nivåerna planeras på det importerade gallernätet och kontrolleras mot det, liksom för fullradiefräsen: ett gallernät från STEP med standardinställningar kan ligga upp till 0.005 mm innanför den verkliga ytan, så en bana som går fri från gallernätet kan gå upp till så långt in i CAD-modellen. Verify kontrollerar dessa skär med den verkliga fräsen med avseende på överskärning och mäter det material som de lämnar. Stegmärken mellan nivåerna visas som en anmärkning om kammar och stoppar inte postprocessningen, så en felfri Waterline kan postprocessas. Material i ett hörn som är trängre än fräsen namnges ("... mm left near move <n> where the flat or bull-nose cannot form the model") och stoppar postprocessningen: använd ett verktyg vars radie passar hörnet. Alla andra mönster avvisar dessa verktyg, och meddelandet namnger verktyget. Fill openings, rampade inkörningar, raka förbindelser över mellanrum, en angiven kordatolerans, områdesreglage, valda ytor, 'Do not touch'-objekt och val av start- eller utkörningspunkt avvisas också för dessa verktyg, och meddelandet namnger det som avvisas.

![CamCraft med parallella stick för 3D-färdigbearbetning som löper jämnt över en sfärisk kupol med en fullradiefräs](../../../images/guide/op-3d-finish-parallel.png)

Mönstren, i samma ordning som i listan Pattern:

- **Waterline:** nivåringar endast på väggarna.
- **Parallel**, **Parallel - multi**, **Scallop:** först linjer över de plana områdena (längs en axel, båda axlarna eller diagonalerna), sedan tar ringarna väggarna. **Ramp** är Parallel med de lutande inkörningarna alltid påslagna.
- **Radial**, **Spiral**, **Morphed spiral:** kordor genom centrum, en kurva som går i varv inåt, eller den kurvan med ett avstånd som bestäms av lutningen under den.
- **Contour**, **Project:** koncentriska slingor av modellens kontur, eller konturen upplyft på ytan.
- **Steep and shallow:** ringarna håller sig borta från flacka områden, och väggarna får ett eget avstånd (Steep stepover).
- **Blend:** linjerna behåller de plana områdena och ringarna varje körning på områden som lutar mer än 30 grader, så att bandet upp till 45 grader skärs av båda och gränsens trappsteg skärs bort.
- **Flat:** endast bottnarna.
- **Pencil**, **Corner:** längs varje konkavt hörn, där det som en grövre referenskula (Pencil) eller operationens egen kula (Corner) lämnar kvar rensas bort.
- **Geodesic:** ringar som rör sig utåt längs ytan från modellens öppna kant. En sluten solid har ingen öppen kant och avvisas.
- **Morph:** ringarna från Waterline plus en styrkurva mitt emellan varje par av nivåer.
- **Flow:** linjer längs ytans egen flödesriktning; på områden utan flödesriktning blir de ett rakt raster.

**Vanliga avvisningar:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose"; "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown"; "3D finish tolerance ... mm reaches the scallop ceiling"; "no surface reaches within one ball radius of the requested depths"; "... needs ... levels (cap ...): refine the spacing or the tolerance"; "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance"; "geodesic needs an open boundary to march from - this model is a closed shell"; "flat-area finishing found no floor flatter than one tolerance inside the programmed depths"; "pencil reference diameter ... does not exceed the op's ball".

3D Finish tar en startpunkt och en punkt för utkörning. De väljer det hörn av rastret för Parallel där skäret börjar och där dess sista stick slutar. Ett val som rastret inte kan uppfylla avvisas, och meddelandet namnger valet. Ett stick för färdigbearbetning som slutar på en vägg kan göra en återdragning: kontrollen tolkar inte längre den återdragningen som en snabbmatning i detaljen.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Exempelfall**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vy av en verktygsbana som följer exponerade kanter på en 3D-modell.](../../../operation-paths.svg#Deburr)

**Används för:** att bryta exponerade kanter på modellen med en fasfräs: randen på en öppen modell, eller ett konvext veck där två ytor möts. Konen ligger mot kantbrytningen. Välj den framför 2D Chamfer för en lätt kantbrytning på modellens egna kanter på valfri höjd; välj 2D Chamfer för en fas med angiven bredd och vinkel på valda kanter.

**Val:** kedjor av kanter väljer endast de exponerade kanterna i dessa kedjor. Med en hel modell, eller val som inte innehåller någon kedja av kanter, hittar Deburr kanterna automatiskt. Val av ytor anger modellen; de begränsar inte körningen till den ytan. Begränsningsinställningar avvisas: det finns inget område att begränsa. Dimensionering och antal stick finns under Geometry; det finns ingen separat flik för Passes eller Lead in / Lead out.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Brytningsläge | Konstant bredd (eller Konstant djup) |
| Geometry | Kantbrytningens bredd | 0.5; visas i läget Konstant bredd |
| Geometry | Brytningsdjup | 0.25; visas i läget Konstant djup |
| Geometry | Brytningsprofil | Fas (Round avvisas med den nuvarande fasfräsen) |
| Geometry | Antal stick | 1 (1 till 100) |
| Geometry | Minsta kantvinkel | 40 grader för en ny operation |
| Geometry | Hoppa över runda hål | av; valfri minsta och största håldiameter |
| Geometry | Onåbara kanter | Hoppa över med notering (eller avvisa) |
| Höjder | Fönstrets övre Z / Fönstrets nedre Z | modellens överkant / modellens underkant |
| Matningar | Matning / Nedmatning | 1200 / 300 |

Under **Geometry** håller **Constant width** fasens **kordabredd** tvärs över kanten. **Constant depth** håller det vinkelräta djupet från den ursprungliga kanten till fasytan. Ingetdera är en direkt Z-offset för verktygsspetsen: CamCraft bestämmer konens kontakter med båda de angränsande ytorna. En öppen rand använder en ortogonal virtuell andra yta. En yta utan giltig konkontakt avvisas i stället för att tilldelas ett ungefärligt skär.

Till exempel har en korda på 0.5 mm på en 90-graderskant ett vinkelrätt brytdjup på 0.25 mm. Sätt **Number of passes** till 2 för att nå den kantbrytningen i två lika stora steg, från grund till full storlek. Varje stick gör en återdragning till frigångsplanet innan det går in igen. **Constant width** hoppar över kilar som är vassare än 30 grader; **Constant depth** hoppar över kilar som är flackare än 150 grader. Banans anmärkningar rapporterar dessa överhoppade kanter.

Planen **Window Top Z / Window Bottom Z** begränsar verktygsspetsen, inte själva kanten. En kant som går utanför fönstret klipps längs sin egen linje. Varje stick måste få plats: "a pass leaves the tip window" betyder att du ska vidga fönstret eller använda färre stick. **Round** är fortfarande inte tillgängligt med en fasfräs med skarp kon: "a Round break profile needs a ball-tipped cutter" (en rund brytprofil kräver en fräs med kulspets); välj **Chamfer**.

**Inkompatibel filändring:** projektformat version 76 lagrar den nya storleksangivelsen för kantbrytningen. När en Deburr från version 75 eller tidigare läses in multipliceras dess gamla bredd med sqrt(2), vilket omvandlar det gamla indraget till kordabredd på en 90-graderskant, och ett fasstick (Chamfer) med Constant width väljs. Till exempel blir en gammal bredd på 0.5 mm ungefär 0.7071 mm. Äldre versioner kan inte läsa det nyare projektformatet; behåll en äldre kopia vid behov och generera om Deburr för att kontrollera dess faktiska kontakter med ytorna före postprocessning.

Under Geometry lägger **Exclude the picked edges** till valda kantkedjor i listan över uteslutna. Uteslutna kanter förblir skarpa, även när de också är valda för skärning. Om en utesluten kedja saknas nekas den, och meddelandet namnger den.

Den minsta kantvinkeln tar bort flacka konvexa veck från den automatiska kantuppsättningen. Hålfiltret lämnar identifierade kanter på runda hål inom det angivna diameterintervallet. Dessa två filter tar inte bort en kant som har valts uttryckligen. Varje överhoppad grupp ger en anmärkning på verktygsbanan. Äldre filer utan minsta vinkel behåller noll grader, så deras automatiska kantuppsättning förblir oförändrad. Ett lagrat val av kantkedjor skär nu bara de kanterna och måste genereras om en gång.

**Unreachable edges** gäller kanter som är brantare än konen kan nå. **Skip with note** lämnar dem och rapporterar antalet överhoppade. **Refuse** stoppar genereringen, anger antalet och lämnar ingen verktygsbana. Kanter utanför höjdfönstret räknas inte. Läs anmärkningarna före postprocessning.

**Vanliga nekanden:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Deburr för sin kon över kanten och kräver en fasfräs); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (kantbrytningen når längre upp på konens mantelyta än skärlängden); "deburr found no exposed edge inside the programmed window" (ingen exponerad kant i det programmerade fönstret); "deburr clearance plane below the window top - the plunge would start inside the cut" (frigångsplanet ligger under fönstrets överkant, så nedmatningen skulle börja inne i skäret).

Deburr tar en startpunkt och en utkörningspunkt. Kedjan närmast startpunkten skärs först, från dess närmaste ände. Kedjan närmast utkörningspunkten skärs sist. Ett omöjligt val nekas, och meddelandet namnger det. Detta gäller även en startpunkt och en utkörningspunkt på samma kedja medan andra kedjor återstår.

## På en modell med reducerad noggrannhet

En STEP-modell som har importerats grövre än importfunktionen utlovar markeras med reducerad noggrannhet. Fickfräsningen 3D Pocket och slutbearbetningen 3D Finish kontrolleras fortfarande mot den, med toleranserna skärpta med så mycket som den är grövre: striktare, aldrig lösare. När överskottet förbrukar en hel tolerans (för 3D Finish dess egen Cusp height) nekar postprocessorn operationen: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (modellen importerades för grovt för att verifieras; importera om med en större facettbudget). Deburrs kontroller läser ännu inte överskottet, så den nekas på alla modeller med reducerad noggrannhet: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (denna typ av operation kan inte verifieras mot modellen).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
