+++
title = "Fleraxliga operationer"
description = "Ett avsnitt per fleraxlig typ: vad den är till för, dess viktigaste inställningar och standardvärden, vad den väljer, kontrollerna av räckvidd och kollision samt de avvisningar du troligast stöter på."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för typerna i gruppen **Multi-axis** i menyfliksområdet för [operationer](@/guide/operations/_index.md): 5-axlig kontur, 5-axlig parallell, 5-axligt flöde, Fleraxlig kontur, Swarf, Avancerad swarf, Kontur med rotationsaxel, Parallell med rotationsaxel, Offset med rotationsaxel, Flöde med rotationsaxel, Styrd bearbetning med rotationsaxel, Fleraxlig grovbearbetning och Fleraxlig avgradning. För själva flikarna och vad ett klick väljer, se den sidan; för vad en avvisning innebär i allmänhet, se [Läsa en avvisning](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett tumdokument), matningar i mm/min (in/min) och vinklar i grader. Standardvärdena nedan är de som en nyskapad operation börjar med: matning 1200, nedmatning 300, medfräsning på, frigångsplan 25 ovanför detaljämnets överkant, topp vid modellens överkant, botten vid modellens underkant, skärdjup 5, sidosteg 3 och tolerans 0.05. En operation vars typ ändras behåller de värden den redan hade; en typändring från en indexerad (3+2) operation tar bort dess lutning.

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

## Vad alla fleraxliga typer har gemensamt

**Verktyget.** Typerna för färdigbearbetning och grovbearbetning nedan använder en fullradiefräs. Parallell med rotationsaxel, Rotary Flow och Styrd bearbetning med rotationsaxel kan även använda en plan pinnfräs eller en fräs med hörnradie, men ett program med någon av dessa kan ännu inte postprocessas (se [Parallell med rotationsaxel](#rotary-parallel), [Rotary Flow](#rotary-flow) och [Styrd bearbetning med rotationsaxel](#rotary-guided)). Fleraxlig avgradning använder i stället en fasfräs. Ett felaktigt verktyg avvisas, och meddelandet anger det vid namn.

**Verktygsorienteringen: framåtlutning, sidolutning och max. lutning.** Varje typ har samma tre vinklar på sin flik för stick (Passes). Standardvärdena är 0 / 0 / 90, utom för Fleraxlig avgradning, vars max. lutning börjar på 30 grader:

| Inställning | Vad det gör |
|---|---|
| Verktygets framåtlutningsvinkel | med tecken, längs matningen: en positiv framåtlutning lutar verktyget framåt i matningsriktningen, bort från ytnormalen (bort från den radiella riktningen för typerna med rotationsaxel). En negativ framåtlutning lutar det bakåt, så att det släpar efter skärningen: det är detta maskinoperatörer kallar eftersläpning (lag) |
| Sidolutningsvinkel | tvärs matningen: ett positivt värde lutar spindeländen åt höger om matningsriktningen, sett från spindeln; ett negativt värde lutar den åt vänster |
| Max. lutning | den kon inom vilken spindeln får avvika från normalen; där ytan kräver mer läggs lutningen in mot konens kant |

Projektfilen och MCP behåller det lagrade namnet `lag_deg` för sidolutningen, så att äldre projekt och skript behåller sina värden. Fleraxlig avgradning är annorlunda: dess framåtlutning och **Tool lag angle** lutar båda längs förflyttningen, och under körningen lutar verktyget med framåtlutningen minus eftersläpningen ([Fleraxlig avgradning](#multi-axis-deburr)).

Kulans centrum flyttas inte när verktyget lutar: orienteringen bestämmer åt vilket håll spindeln pekar, inte var skärningen hamnar. Typerna med kulformat verktyg verifierar sina skärningar mot modellen som en svept kula, inom typens tolerans. Fleraxlig avgradning kontrollerar i stället sin kon, sitt skaft och sin verktygshållare.

**Anmärkningar från grundplanen.** 5-axlig kontur, 5-axlig parallell, 5-axligt flöde, Swarf och Fleraxlig grovbearbetning planerar först skärpunkterna och orienterar sedan verktyget i dem. Den orienterade banan behåller den planens anmärkningar, först och i ordning, så att en anmärkning som ett avvisat sampel eller en obearbetad brant sidoyta visas på statusraden och på operationen och inte går förlorad när verktyget orienteras.

**Avoid shank collisions** (5-axlig kontur, 5-axlig parallell, 5-axligt flöde, Fleraxlig kontur och Fleraxlig grovbearbetning; av som standard). Där det orienterade verktygets skaft skulle vidröra detaljen lutas spindeln till närmaste fria vinkel inom konen för max. lutning; positionerna flyttas aldrig. Där ingen vinkel i konen går fri stoppar genereringen: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (verktygets skaft vidrör detaljen vid en rörelse i den orienterade banan, och ingen orientering inom konen för max. lutning går fri; vidga konen, korta verktyget eller stäng av skaftundvikandet). Med funktionen avstängd fångas ett skaft som vidrör detaljen ändå upp av verifieringen vid postspärren.

**Orienteringssvängar sker i luften.** En ändring av orienteringen på mer än 30 grader mellan rörelser under frigångsplanet avvisas ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); förbindelserna gör i stället en återdragning, svänger och dyker ned.

**Maskinen måste nå orienteringen.** En lutande rörelse kräver en maskin med lutningsbara rotationsaxlar. Maskinkontrollen avvisar varje rörelse som den monterade maskinen inte kan hålla, och meddelandet namnger den: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". En maskin vars enda rotationsaxel vrider kring X (ett bord för en 4:e axel) bedöms via den enda axeln: "<machine>'s only rotary, A about X, cannot reach that pose". Den inbyggda maskinen **Tilt-head 5-axis** kan hålla orienteringarna; den vanliga VMC-maskinen kan det inte, så postprocessa fleraxliga arbeten med en maskin som anger sina rotationsaxlar.

## 5-axlig kontur

<!-- catalog:examples:start -->
**Exempelfall**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vy över stick längs vattenlinjer med lutande verktygsaxel.](../../../operation-paths.svg#Contour5D)

**Används för:** färdigbearbetning av branta väggar med ringar längs vattenlinjer, med verktyget lutat bort från väggen. Välj den framför vattenlinjen i 3D-färdigbearbetning när verktygshållaren eller skaftet skulle skava mot en djup vägg med lodrätt verktyg.

**Val:** inga; den lägger ringar runt hela modellen.

Den går endast på modellens utsida. Där dess Z-band möter en innervägg som är öppen uppifrån (ett genomgående fönster, ett hål eller en ficka) skulle den lämna väggen obearbetad, så den avvisar nivån, och meddelandet namnger den med Z och öppningens X Y: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Flytta bandet (Topp Z och Botten Z) bort från öppningen, eller bearbeta innerväggen med en 2D-kontur eller 2D-ficka. En öppning som verktyget inte kan gå in i uppifrån (en ficka som bara är öppen underifrån) avvisas inte.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Topp Z / Botten Z | Topp är den första ringens plan, Botten den sista nivåns |
| Höjder | Hopp under frigångsplanet (Återdragning Z) | av |
| Stick | Framåtlutning / sidolutning / max. lutning | 0 / 0 / 90 |
| Stick | Undvik skaftkollisioner | av |
| Stick | Kamhöjd | 0.05: nivåerna sänks med 2 x sqrt(verktygsradie x kamhöjd) |
| Matningar | Matning / Nedmatning / Medfräsning | 1200 / 300 / på |

## 5-axlig parallell

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vy över parallella stick på en yta med lutande verktygsaxel.](../../../operation-paths.svg#Parallel5D)

**Används för:** färdigbearbetning i raster av öppna, flacka till måttligt branta områden med ett lutande verktyg. Välj den framför parallellbanorna i 3D-färdigbearbetning när en framåtlutning håller kulan borta från dess döda centrum på någorlunda plana områden.

**Val:** inga; den täcker hela modellen.

| Flik | Inställning | Standard |
|---|---|---|
| Stick | Sidosteg | Auto: utifrån Kamhöjd och verktyg enligt kamformeln, gånger lutningens cosinus |
| Stick | Framåtlutning / sidolutning / max. lutning | 0 / 0 / 90 |
| Stick | Undvik skaftkollisioner | av |
| Stick | Kamhöjd | 0.05 |
| Matningar | Matning / Nedmatning / Medfräsning | 1200 / 300 / på |

Ett angivet sidosteg är avståndet på plan mark; i en sluttning följer det terrängens cosinus.

5-axlig parallell tar en startpunkt och en utkörningspunkt. Skärningen börjar i det rasterhörn som ligger närmast startpunkten. Det sista sticket slutar i hörnet närmast utkörningspunkten. Ett val som inget hörn ligger nära avvisas, och meddelandet namnger det.

## 5-axligt flöde

<!-- catalog:examples:start -->
**Exempelfall**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vy över stick på en krökt yta som följer ytans riktning.](../../../operation-paths.svg#Flow5D)

**Används för:** linjerna i 5-axlig parallell, men de följer ytans egen riktning med minst krökning i stället för ett rakt raster. Välj den på mjukt övergående, svepande områden där raka linjer korsar flödet; plana områden skärs i raka stick. Inställningarna och standardvärdena är desamma som för 5-axlig parallell; riktningen läses från modellen och ställs inte in.

## Fleraxlig kontur

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vy över ett lutande verktyg som följer en vald rumslig kedja.](../../../operation-paths.svg#MultiAxisContour)

**Används för:** att låta kulan följa valda modellkanter var de än ligger, med ett lutande verktyg: en fas eller spårning längs en 3D-kant. Välj den framför 2D Trace när kanten inte ligger i ett enda plan.

**Val:** en eller flera kantkedjor på fliken Geometry. En ny operation skär ingenting förrän kedjor har valts: "multi-axis contour needs at least one picked edge chain of two distinct points" (fleraxlig kontur kräver minst en vald kantkedja med två skilda punkter).

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Topp Z / Botten Z | bearbetningsfönstret; en kedja utanför det avvisas, den klipps aldrig av |
| Stick | Framåtlutning / sidolutning / max. lutning | 0 / 0 / 90 |
| Stick | Undvik skaftkollisioner | av |
| Stick | Tolerans | 0.05 (endast budgeten för verifieringen; den skapar ingenting) |
| Matningar | Matning / Nedmatning / Medfräsning | 1200 / 300 / på |

**Vanliga avvisanden:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (Fleraxlig kontur kräver en fullradiefräs som verktyg, '...' är en ...); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (vidga Top/Bottom för detaljens Z eller välj om); "multi-axis contour found no model to ride" (fleraxlig kontur hittade ingen modell att följa).

## Swarf

<!-- catalog:examples:start -->
**Exempelfall**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vy över stick längs en regelformad flank med ett lutande verktyg.](../../../operation-paths.svg#Swarf)

**Används för:** färdigbearbetning av regelformade flanker (ytor som är raka i en riktning, till exempel en vägg med släppning) med stick längs regellinjen. Välj den på regelformade väggar; dubbelkrökta områden är ett arbete för 5-axlig parallell.

**Val:** inga; regellinjen läses av från modellen.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Topp Z / Botten Z | Topp är den första linjens plan, Botten den sista linjens |
| Stick | Sidosteg | Auto: enligt kamhöjdslagen, tvärs över regellinjen |
| Stick | Framåtlutning / sidolutning / max. lutning | 0 / 0 / 90 |
| Stick | Kamhöjd | 0.05 |
| Matningar | Matning / Nedmatning / Medfräsning | 1200 / 300 / på |

![Osäkert femaxligt swarf-exempel i CamCraft med röda kollisionsbanor längs ett cylindriskt blad](../../../images/guide/op-multiaxis-swarf.png)

**Osäkert exempel — postprocessa inte och bearbeta inte.** I `examples/guide-multiaxis.camproj` har `Swarf1` **1197 varningar för skaftträff** (skaftet eller verktygshållaren går in i material), **19 varningar för svepningsträff** (verktygsenheten går in i material under en ändring av verktygets orientering), **9 varningar för snabbmatning i ämnet** (snabbmatningar går in i kvarvarande material) och **6 varningar för snabbmatning i detaljen** (verktyget träffar detaljen under en snabbmatning). De röda banorna visar detta osäkra tillstånd; detta är inte ett verifierat swarf-recept. Post avvisar projektet och namnger dessa kollisioner. Det avvisandet är korrekt. Innan du använder denna uppställning, ta bort material som är i vägen med grovbearbetning och välj en verktygsenhet med tillräcklig räckvidd för att gå fri från detaljen. Korrigera framlutningen eller sidolutningen, eller dela upp och rikta om sticken där verktygsenheten inte kan gå fri från flanken. Ställ in höjderna för frigångsplan och återdragning så att snabbmatningar och ändringar av orienteringen sker fritt från det kvarvarande ämnet, detaljen och fixturerna. Generera om verktygsbanan och verifiera att den korrigerade operationen inte har några varningar för skaftträff, snabbmatning i ämnet, svepningsträff eller oavsiktlig skärning i detaljen innan du postprocessar eller bearbetar. Ett program med verktygsorientering som ämnessimuleringen rapporterar som "not judged" (inte bedömt) är inte godkänt ur säkerhetssynpunkt; se [Kontroller](@/guide/multi-axis/checks.md).

**Vanliga avvisanden:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf hittade ingen regellinje att följa – ytan kröker ungefär lika mycket i alla riktningar; dubbelkrökta områden är ett arbete för femaxlig parallell eller Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (modellens regellinje går längs Z (lodräta väggar): dess flanker hör till vattenlinjeringarna, vilket är ett arbete för femaxlig kontur); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (regellinjen vrider sig över området – ingen enskild rak riktning för sticken följer den; dela de regelformade ytorna eller gör färdigbearbetningen med femaxlig parallell); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (gallernätet är för grovt för att regellinjen ska synas någonstans: förfina det eller gör färdigbearbetningen med femaxlig parallell).

Varje lyft vid utkörning under ett liggande verktyg bevisas med ett exakt avstånd till verktygets svepta volym. En snabbmatning för återdragning som inte kan gå rakt upp går först ut längs kontaktnormalen.

## Avancerad Swarf

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vy över successiva grova och fina stick längs en regelformad flank.](../../../operation-paths.svg#AdvancedSwarf)

**Används för:** Swarf körd från grovt till fint. Varje stick för grovbearbetning tillåter fyra gånger så stor kamhöjd och dubblar avståndet; det sista sticket skär till den angivna kamhöjden. Välj den framför Swarf när ett enda stick skulle ta för mycket på en gång.

Inställningar som för Swarf, plus **Pass count** på fliken Passes (stick): 2 i en ny operation, 1 till 4 (panelen begränsar värdet). Avvisanden som för Swarf.

## Kontur med rotationsaxel

<!-- catalog:examples:start -->
**Exempelfall**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vy över ringformade stick runt den anpassade rotationsaxeln.](../../../operation-paths.svg#RotaryContour)

**Används för:** färdigbearbetning av ett svarvat arbetsstycke i ringar runt dess axel, med verktyget ställt i förhållande till den radiella riktningen. Axeln följer operationens **Rotation axis**, annars den monterade maskinen, annars en passning mot modellen. Välj den för en detalj som står på sin axel; en liggande stång är ett arbete för Parallell med rotationsaxel. Ikonerna i verktygsfältet för Kontur med rotationsaxel och Parallell med rotationsaxel visar denna skillnad: en stående detaljaxel i Z och en vågrät detaljaxel i X.

**Val:** inga.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Topp Z / Botten Z | avbildas på positioner längs den anpassade axeln: Topp där körningen börjar, Botten där den slutar |
| Höjder | Frigångsplanets radie | av; när den är på bestämmer radien snabbmatningarna och förbindelserna, och frigångsplanet Clearance Z behåller en anteckning. Håll Clearance Z ovanför arbetsstycket: ett värde under det kan ändra programmet. Top Z och Bottom Z finns kvar: de är positioner längs axeln |
| Stick | Framåtlutning / sidolutning / max. lutning | 0 / 0 / 90, räknat från den radiella riktningen |
| Stick | Kamhöjd | 0.05: positionerna stegas ned enligt kamhöjdslagen |
| Inkörning / utkörning | Lead in/out / Lead arc radius | Ingen: en radiell nedmatning in och ett radiellt lyft ut (Tangential föreslår en radie på 2 mm) |
| Matningar | Matning / Nedmatning / Medfräsning | 1200 / 300 / på |

**Lead in / Lead out.** Med **Lead in/out** satt till **Tangential** löper varje stick (varje ring i Rotary Contour) som börjar med en radiell nedmatning in på detaljen längs en halvcirkel med **Lead arc radius**, som tangerar sticket i dess start. Varje stick som slutar med ett radiellt lyft löper ut längs den speglade halvcirkeln. Cirkeln ligger i planet för sticket och den radiella riktningen, så nedmatningen stannar två radier från detaljen. Verktyget behåller ett och samma läge genom in- och utkörningen, så rotationsaxeln vrids inte. Varje in- och utkörning kontrolleras mot detaljen med samma kontroll av kulans säkerhetsavstånd som sticken, och den måste hålla sig under återdragningsradien. Med en **Stock to leave** i Rotary Parallel läser kontrollen kulan, skaftet och verktygshållaren förstorade med den, så att även in- och utkörningen behåller arbetsmånen. Med objekt i **Do not touch** i Rotary Parallel måste varje in- och utkörning även hålla säkerhetsavståndet till dem. Med ett verktyg utan centrumskär skrivs ingen inkörning som skulle dyka in i detaljämnet. En in- eller utkörning som inte klarar en kontroll utelämnas: det sticket behåller sin nedmatning eller sitt lyft, och en anmärkning anger sticket och orsaken. Anmärkningarna räknar också de in- och utkörningar som skrivits. En förbindning som inte är radiell får ingen in- eller utkörning, till exempel de axiella förbindningarna för en upprättstående detalj utan radiella höjder. En radie som inte är ett tal större än 0 avvisas, och meddelandet anger den vid namn. I Rotary Parallel avvisas en inkörning av typen Tangential också vid namn med en plan pinnfräs eller en fräs med hörnradie ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), och tillsammans med ett **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): stäng av in- och utkörningen för grovbearbetningsnivåerna eller lämna skärdjupet tomt. **None** är programmet utan in- och utkörningar, oförändrat.

**Resolved rotation axis.** På fliken **Passes** visar Kontur med rotationsaxel, Parallell med rotationsaxel, Offset med rotationsaxel, Flöde med rotationsaxel och Styrd bearbetning med rotationsaxel **Resolved rotation axis** med dess källa (**Stated by operation**, **Stated by machine** eller **Fitted from model**), **Axis point (setup frame)** och **Axis direction**. Raderna läser det aktuella utkastet och använder samma lösare som genereringen. De visar **Unavailable** när lösaren inte kan ge någon linje.

**Vanliga avvisanden:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (modellens normaler har ingen gemensam rotationsaxel – ett svarvat arbetsstycke är ett arbete för rotationsaxel; gör färdigbearbetningen av en friformsyta med de femaxliga typerna); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (varje axel ger lika god passning mot modellen – den kröker lika mycket runt om; kupolformade områden är ett arbete för femaxlig kontur eller parallell); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (arbetsstyckets axel ligger plant på bordet – en liggande stång färdigbearbetas med stick längs den: Parallell med rotationsaxel).

**En detalj som inte är en rotationskropp.** På en angiven rotationsaxel (operationens egen axel eller maskinens) färdigbearbetar Kontur med rotationsaxel en oval, flerlobig eller avplanad detalj med ringar. Vid varje axiell position går kulan ett varv runt detaljen, nedsänkt mot den längs den radiella riktningen, och kontrollen av den svepta kulan bevisar varje rörelse. En ring stannar där den radiella kulan inte kan färdigbearbeta: en yta vid kulans ekvator, ett område som är tunnare än kulan, eller det angivna skaftet eller den angivna verktygshållaren inom 0.5 mm från detaljen. En anteckning namnger varje typ av stopp med dess axiella positioner och det material som lämnas kvar där. Verifieringen rapporterar inte ett saknat stick, så färdigbearbeta det materialet med en annan operation. På en sådan detalj avvisas framlutning, sidolutning, ett radiellt band, valda ytor och Do not touch-objekt, och meddelandet namnger dem. Varje sluten ring vrider A ett helt varv åt samma håll, så A fortsätter att vridas, ring efter ring, och nästa operation vrider tillbaka den. Detta kostar cykeltid: vid en A-hastighet på 360 grader per minut tar varje ring minst en minut. Programmets anteckning anger antalet varv.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Höjdcylindrar för typerna med rotationsaxel

En höjd som är en radie runt rotationsaxeln visas i 3D-vyn som en genomskinlig cylinder runt den axeln. Den har samma färg som sin höjd (frigångsplan, återdragning, topp, botten), en cirkel i varje ände, linjer längs sin längd, en ljus fyllning och en namnetikett. Den börjar lite före ämnesmaterialet och slutar lite efter det. Utan ämnesmaterial sträcker den sig över modellen.

- I Kontur med rotationsaxel, Parallell med rotationsaxel och Offset med rotationsaxel står cylindern där **verktygsspetsen** går. En höjd utan radie är ett Z-värde, och den visas som ett plant plan. När **Clearance radius** är på använder snabbmatningarna den radien och inte frigångsplanet Clearance Z ovanför den på sidan.
- I Parallell med rotationsaxel med **Stock to leave** ligger snabbmatningarna och förbindelserna arbetsmånen längre ut än cylindern. Med 0.5 mm att lämna har till exempel en cylinder för frigångsplanet (Clearance) vid 16.2 mm sina snabbmatningar vid 16.7 mm.
- I Flöde med rotationsaxel och Styrd bearbetning med rotationsaxel står cylindern där **kulans centrum** går. Namnetiketten och teckenförklaringen för höjderna anger "(ball center)" (kulans centrum).
- Förbindelserna hoppar vid den mindre av de två radierna i Kontur med rotationsaxel och Parallell med rotationsaxel. Om du där ställer in Retract (återdragning) över Clearance (frigångsplan) visas dess cylinder vid radien för Clearance.
- Cylindern följer ett värde medan du redigerar det. Teckenförklaringen för höjderna anger värdet med ett "R".
- Ett klick går igenom cylindern till detaljen. Cylindern ändrar ingen verktygsbana.
- Om vyn inte visar någon cylinder kan axeln eller radien inte läsas. Till exempel kräver "Stock OD" ett ämnesmaterial.

<a id="rotary-parallel"></a>

## Parallell med rotationsaxel

<!-- catalog:examples:start -->
**Exempelfall**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vy över stick längs en stång vid successiva lägen för rotationsaxeln.](../../../operation-paths.svg#RotaryParallel)

**Används för:** färdigbearbetning av en svarvad stång med stick längs dess anpassade axel, fördelade runt varvet. Välj den för en stång som ligger på bordet.

Inställningarna är som för Rotary Contour (även anmärkningen om **Clearance radius** på fliken Heights), plus **Stepover** (Auto: enligt kamhöjdslagen, runt varvet; ett angivet värde är avståndet runt varvet). Operationens höjder läses som radier kring stångens axel. 3D-vyn visar en inställd radie som en genomskinlig cylinder (se [Höjdcylindrar](#height-cylinders-of-the-rotary-kinds)).

**Verktyget.** En fullradiefräs, en plan ändfräs eller ett verktyg med hörnradie. De två sistnämnda följer kulans stick, där varje punkt flyttas ut tills den verkliga fräsen vilar mot detaljen.

> Ett program med en plan ändfräs eller ett verktyg med hörnradie **kan ännu inte postprocessas**. Kontrollen hittar ställen där den verkliga fräsen skär in i detaljen, men den mäter inte det material som fräsen lämnar kvar, så postprocessningen avvisas. Använd en fullradiefräs för en detalj som du vill skära.

Med dessa två verktyg avvisar operationen följande och nämner det vid namn:

- en detalj som inte är rund;
- ett bearbetningstillägg;
- objekt i **Do not touch**;
- en framåt- eller bakåtlutningsvinkel;
- valda ytor;
- en radiell övre eller nedre höjd;
- material som fortsätter förbi en ände av modellen;
- ett verktyg som inte skär i centrum, där det skulle behöva en rampad inkörning.

**Stock to leave** på fliken Passes (mm, 0 som standard) lämnar en radiell arbetsmån på detaljen, på samma sätt som i Rotary Flow (se [Bearbetningstillägg](#stock-to-leave-on-the-rotary-ball-kinds) där).

<a id="stepdown-on-rotary-parallel"></a>

### Skärdjup i Rotary Parallel

**Stepdown (radial)** på fliken Passes (mm, tomt som standard) grovbearbetar stången i nivåer med samma stick som färdigbearbetar den, på samma sätt som i Rotary Flow (se [Skärdjup i Rotary Flow](#stepdown-on-rotary-flow) för nivåerna, det överhoppade tomskäret, länkcylindrarna och **Max passes**). Det här skiljer:

- Sticken planeras en gång, med operationens **Stock to leave**. Varje nivå håller dessa stick utanför sin egen cylinder kring rotationsaxeln, så varje nivå är färdigbearbetningens raster, upplyft där detaljen ligger innanför cylindern.
- När tomskär hoppas över läses materialet som cylindern runt uppställningens ämne, inte position för position. Därför körs mer tomskär med matning över en avsatt stång än i Rotary Flow, aldrig mindre. Med en framåt- eller bakåtlutning körs på nytt, med matning, de rörelser som nivån ovanför redan har skurit.
- Varje nivå går in längs radien i varje sträcka som den skär. Därför kräver ett skärdjup en kulfräs som skär i centrum: ett verktyg som måste rampa in avvisas, och meddelandet nämner det vid namn.
- Nivåstegen läser sin topp från uppställningens detaljämne och sin botten från detaljen. En angiven radiell **Top** eller **Bottom** på fliken Heights avvisas, och meddelandet nämner den vid namn; Z-bandet (Top och Bottom för Part Z) avgränsar fortfarande sticken längs stången. Valda ytor håller varje nivås skär över de valda ytorna.
- Objekt i **Do not touch** hålls fria endast av det enda sticket. Ett skärdjup tillsammans med något sådant objekt avvisas, och meddelandet nämner det vid namn: rensa objekten eller lämna skärdjupet tomt. En detalj som inte är någon rotationsform (de lindade sticken) kan inte heller få något skärdjup.
- Varje nivå kontrolleras mot detaljen med den planerade kulan. Intill en vägg som är vänd tvärs mot radien (sidan av ett kilspår) avvisas en nivå som skulle behöva backa ut in i väggen, och meddelandet nämner den vid namn; den skärs aldrig.
- Ett tomt fält ger samma program som tidigare, och projektfilen skriver inte nycklarna. Via MCP ställer du in `stepdown` och `max_passes` i `params` för `add_operation` eller `edit_operation`. Ett skärdjup som inte är större än 0, ett Max passes under 1 eller ett Max passes utan skärdjup avvisas när du tillämpar det eller öppnar filen.

**Vanliga avvisningar:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour"; "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it"; "Rotary Parallel: a stepdown needs the setup's stock ..."; "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..."; "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..."; "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..."; "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..."; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (samma sak med "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty".

**Do not touch** under **Geometry > Boundary** skyddar modellens ytor eller kantkedjor, på samma sätt som i 3D Finish (se [Rotary Guided](#rotary-guided) för hur sticken stannar vid dem).

## Rotary Offset

<!-- catalog:examples:start -->
**Exempelfall**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vy över grovbearbetningsstick som löper runt ett svarvat arbetsstycke.](../../../operation-paths.svg#RotaryOffset)

**Används för:** grovbearbetning av en svarvad stång genom lindning: varje nivå skalar av en radiell ansättning från ytan, med sticken fördelade runt stången. Välj den för grovbearbetning före Rotary Contour eller Rotary Parallel.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplan Z / Topp Z / Botten Z | positioner längs den inpassade axeln; nivåstegen grovbearbetar endast mellan dem |
| Höjder | Frigångsplanets radie | av; när den är på är raden Clearance Z dold: Rotary Offset läser inte Clearance Z, och dess värde kommer tillbaka när radien är av. Top Z finns kvar: den är en position längs axeln |
| Höjder | Skärdjup (radiellt) | 5 |
| Stick | Sidosteg | 3, i utvecklad båglängd runt stången |
| Stick | Bearbetningstillägg | 0 |
| Stick | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Stick | Framåtlutning / sidolutning / max. lutning | 0 / 0 / 90 |
| Stick | Tolerans | 0.05 (verifieringens toleransutrymme) |
| Inkörning / utkörning | Inkörning | Plunge, nedåt längs den radiella riktningen (även Ramp, Helix (skruvlinje), Arc) |
| Inkörning / utkörning | Nivåslut | Rakt lyft (även Arc) |

**Inkörning och nivåslut.** Med **Entry** inställt på **Plunge** börjar varje nivå med en nedstickning längs radien in i materialet. **Ramp** och **Helix** går ned i varje nivå längs skäret eller runt en urborrning. Rampvinkeln och skruvlinjens vinkel är verkliga vinklar vid verktygsspetsen, vid varje nivås radie, inte på den utrullade ytan, så ingen del av en inkörning är brantare än den vinkel du har ställt in (kulans centrum, som ligger längre ut, går flackare). En skruvlinje som ställs in med sin stigning behåller den sänkningen per varv. En Ramp utan egen vinkel går i sicksack med rampvinkeln från nivå till nivå. Med **Entry** inställt på **Plunge** mappas ingenting: en Keep down-länk mellan nivåer som rampar längs en ring behåller sin rampvinkel från nivå till nivå så som den mäts på den utrullade ytan. Med **Level end** inställt på **Arc** slutar varje nivå med en kvartscirkelbåge som stiger längs sitt sista skär, i stället för ett rakt lyft. Bågens radie är bågradien, eller verktygsdiametern när ingen bågradie är inställd.

Varje inkörning och varje utkörning måste få plats i det område som nivån har frilagt, under frigångsplanets radie och fritt från detaljen i det poserade programmet. Där någon inte får plats behåller den nivån nedstickningen eller det raka lyftet. Statusraden anger nivån med dess radie och ger orsaken, till exempel "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Om en inkörning eller utkörning kommer för nära detaljen i det poserade programmet (kulan, eller verktyget ovanför den längs dess pose, lutat med en eventuell framåt- eller sidolutning: dess skärdel, skaft och verktygshållare med sina egna diametrar, eller verktygets ritade hals och modellerade hållarkropp där det har sådana), använder alla nivåer nedstickningen och det raka lyftet, och statusraden anger varför. Det programmet kontrolleras på samma sätt; om även det underkänns avvisas operationen med båda orsakerna. **Level end: Arc** finns endast i Rotary Offset. Via MCP är det operationsparametern `links.approach.level_exit_arc` (`true` för bågen). Projektfilen skriver denna nyckel endast när bågen är på.

Med **Strategy** inställt på **Zigzag** färdigbearbetar varje nivå sina väggar med en avslutande ring. Detta tar bort kammarna mellan radändarna på planytor och andra väggar som är vinkelräta mot raderna. En ring som går hela varvet runt hoppar över sömmens dubbla kanter, så den skär inte samma sömlinje två gånger. En begränsning som inte går över sömmen sluts normalt. Granska den genererade verktygsbanan; detta ändrar inte Adaptive-avvisningarna för sömmen nedan.

Lindningen öppnar detaljen längs en söm. Där ingen sömvinkel går fri från detaljens former, till exempel på en avsatt trumma från en STEP-fil med en ficka lindad in i ytan, skär lindningen sin söm rakt igenom ett slätt band på den yttre ytan eller en ändyta, mitt i det bredaste sådana bandet, på avstånd från alla former. Endast där en form går hela vägen runt, så att varje vinkel träffar den, avvisas detaljen.

**Vanliga avvisningar:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (utlindningen för rotationsaxeln kräver en sluten solid, men gallernätet är öppet: kanter som bara begränsar en facett, ett hål i skalet); "at every angle the seam could take (a feature all the way round), ..." (vid varje vinkel som sömmen kan få, ett geometrielement hela vägen runt); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (ett geometrielement som inte är svarvat, till exempel en plan yta, ett kilspår eller ett tvärhål, korsar sömmen); "the wrapped work has no radial extent to rough" (det utlindade arbetsstycket har ingen radiell utsträckning för grovbearbetning); "the height window leaves no station of the work to rough" (höjdfönstret lämnar inget läge på arbetsstycket att grovbearbeta).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vy över flödesstick som går gradvis mellan två valda skruvlinjeformade kanter på en svarvad rotor.](../../../operation-paths.svg#RotaryFlow)

**För:** färdigbearbetning av ett skruvlinjeformat band på en svarvad detalj, till exempel flanken på en skruvrotor eller ett spiralformat spår, på en kontinuerlig 4-axlig rotationsaxel. Sticken går gradvis från en vald styrkant till nästa, så att varje stick följer skruvlinjen. Välj den när ringar (Rotary Contour) eller raka stick (Rotary Parallel) korsar bandet i en dålig vinkel.

**Val:** en eller flera kantkedjor på fliken Geometry: bandets kanter. Det finns inget Top Z eller Bottom Z: de valda kedjorna avgränsar bandet. De valda kedjorna läses som en enda ordnad uppsättning:

- Två kedjor bearbetar ett band mellan sig.
- Tre eller fler kedjor bearbetar ett band för varje intilliggande par. En gemensam begränsningskedja skärs en gång, inte två.
- En enda skruvlinjeformad kedja bearbetar hela varvet: dess andra kant är nästa varv av samma kedja.
- En kedja som löper mot sin parkedja genomlöps baklänges, och anteckningarna anger det. Du behöver inte vända ett val.

Rotary Flow avvisar en uppsättning styrkurvor där två styrkedjor, vilka som helst, möts eller korsar varandra, inte bara intilliggande. Avvisningen namnger de två styrkurvorna och korsningspunkten.

**Rotationsaxel.** Axeln anges, den anpassas inte bara: operationens egen axel, annars maskinens rotationsaxel via nollpunktsförskjutningen. Om ingen av dem finns anpassas axeln till modellen på samma sätt som för Rotary Contour.

En angiven axel kräver ingen rotationsform. En geringsskuren cylinder (ena änden vinkelrät, den andra med ett snett skär), en skruvrotor, en oval eller lobformad detalj och en D-planyta använder den angivna linjen, oavsett om den är operationens egen axel eller maskinens rotationsaxellinje. Bedömningen läser själva den angivna linjen och aldrig en ny anpassning. När en tillförlitlig anpassning av detaljen ligger på samma linje godtas den angivna linjen. När en tillförlitlig anpassning ligger på en annan linje avvisas operationen med en text som namnger detaljens egen anpassade axel och ber dig rikta in detaljen, och den angivna linjen åsidosätts aldrig utan meddelande. En detalj utan tillförlitlig rotationsform (en friformsyta) tar den första angivna linjen. På en detalj som är en rotationsform med några få geometrielement i änden, till exempel det vinklade ändplanet, tolererar kontrollen den minoritet av ytor som avviker. Kulan når dalarna på en lobformad detalj, och kontrollen av den svepta kulan bevisar fortfarande varje utmatad rörelse mot varje facett. De andra rotationsaxeltyperna avvisar fortfarande en detalj som inte är en rotationsform.

**Håll skäret borta från verktygets spets.** Vid sin spets roterar en fullradiefräs med nästan ingen skärhastighet, så den gnider i stället för att skära. Den här raden på fliken Passes flyttar skäret bort från verktygets centrumlinje med en av två metoder som gör samma jobb. Välj en i dess listruta; endast den metodens rader visas under den, med en rad som anger vad den gör på maskinen:

- **Off** (standard): verktyget står över axeln och skär på sin centrumlinje.
- **Tilt the tool**: raderna **Tool lead angle**, **Side tilt angle** och **Max tilt**. Verktyget lutar bort från den radiella riktningen med dessa vinklar; **Max tilt** är konan som lutningen får öppna, och den begränsar ingenting annat. På en maskin med två rotationsaxlar rör sig båda för att hålla lutningen. På en maskin med en rotationsaxel (ett 4-axligt rundmatningsbord) vrider framlutningsvinkeln verktyget kring den rotationsaxeln och lutar det mot den sida som varje stick vrider sig kring axeln; ett stick som går längs axeln, eller som vrider åt båda håll (en styrkurva i S-form), avvisas vid genereringen och anges vid namn, och det gäller även en sidolutning, som lutar verktyget mot rotationsaxeln. På en fräs-svarv vars enda rotationsaxel är spindelns C håller det C-värde som programmet anger det drivna verktyget på dess radiella station, så varje lutning avvisas vid genereringen och anges vid namn. Verktyget intar stickets lutade läge i luften, ovanför detaljen, och matar i samma lutade läge ned till detaljen.
- **Shift the tool**: raden **Lateral shift**. Verktyget förblir upprätt, på den radiella riktningen, och kulan står så långt vid sidan av axeln, så att dess sida skär och inte dess spets: ett positivt värde är framsidan (maskinens -Y, på en A-axel kring +X), ett negativt värde baksidan. Höjderna är fortfarande den radiella delen. En förskjutning kräver en angiven axel (operationens egen eller maskinens rotationsaxel); med en anpassad axel avvisas den, eftersom en anpassad axel inte har någon framsida eller baksida. En förskjutning som är så stor att kulan inte kan nå detaljen avvisas, och meddelandet anger den vid namn.

Att byta metod i listrutan ändrar inget värde: den gamla metoden finns kvar i programmet tills du anger ett värde för den nya, och då läggs den åt sidan. **Off** sätter båda metoderna till 0; så länge sidan är kvar på operationen får du tillbaka värdena när du väljer en metod igen. Ett projekt som anger både en lutning och en förskjutning (sparat innan de uteslöt varandra, eller inställt via MCP) visar att valet behöver rättas, med båda metodernas rader öppna, och genereringen avvisar det: "Rotary Flow: lead/side tilt and shift both set; pick one". Sätt en av dem till 0, eller välj den metod som ska behållas.

**Verktyget.** En fullradiefräs, en plan pinnfräs eller en fräs med hörnradie. De två sista följer kulans flödesstick: varje punkt flyttas ut längs verktygsaxeln tills den verkliga fräsen vilar på detaljen. På en plan yta står verktyget vinkelrätt mot planet, liksom kulans läge gör, och korsar den i en enda rörelse.

> Ett program med en plan ändfräs eller ett verktyg med hörnradie **kan ännu inte postprocessas**. Kontrollen hittar ställen där den verkliga fräsen skär in i detaljen, men den mäter inte det material som fräsen lämnar kvar, så postprocessningen avvisas. Använd en fullradiefräs för en detalj som du vill skära.

Med dessa två verktyg avvisar operationen följande och nämner det vid namn:

- ett bearbetningstillägg;
- ett skärdjup;
- en in- eller utkörning för stick: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- en framåt- eller bakåtlutningsvinkel;
- en sidoförskjutning;
- förbindningsstilarna **Spiral** och **Spiral lap** (använd **Lift**).

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplanets radie | 25 ovanför detaljämnets ovansida, läst som en kulcentrumradie kring axeln; den visas som en [cylinder](#height-cylinders-of-the-rotary-kinds) |
| Höjder | Återdragningsradie | av: länkar vid frigångsplanets radie |
| Stick | Rotationsaxel | följer maskinen |
| Stick | Håll skäret borta från verktygets spets | Off: kulan står över axeln |
| Stick | Bearbetningstillägg | 0: kulan följer detaljen |
| Stick | Skärdjup (radiellt) | Ett stick: hela djupet i en nivå (se [Skärdjup i Rotary Flow](#stepdown-on-rotary-flow)) |
| Stick | Max antal stick | Ingen gräns; visas när ett skärdjup har angetts |
| Stick | Sidosteg | Auto: enligt kamhöjdslagen; ett angivet värde är avståndet vid bandets yttersta radie |
| Stick | Länktyp | Lyft |
| Stick | Lead / side tilt / max tilt (lutning) | 0 / 0 / 90 |
| Stick | Lateral shift (förskjutning) | 0 |
| Stick | Kamhöjd | 0.05: den tillåtna kamhöjden mellan stick |
| Inkörning / utkörning | Tangentiell in- och utkörning | av: den radiella nedstickningen till varje stick och det radiella lyftet från det; på, en radie i mm (2 när funktionen aktiveras) |
| Matningar | Matning / Nedmatning / Medfräsning | 1200 / 300 / på |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Bearbetningstillägg för kultyperna med rotationsaxel

**Stock to leave** på fliken Passes (mm, 0 som standard) lämnar material på detaljen för ett senare stick. Det fungerar på samma sätt i Rotary Flow, Rotary Guided och Rotary Parallel. Kulans centrum står så mycket längre ut från detaljen, längs ytans normal: operationen planerar en kula med radien `r + stock to leave` på detaljen. Stoppen vid den branta änden, stoppen vid den tunna änden och skydden för den svepta kulan beräknas för den större kulan, så att varje rörelse behåller arbetsmånen. NC-programmet anger fortfarande den verkliga kulans spets.

- Använd det för grovbearbetning eller mellanbearbetning med en stor kula, och gör sedan slutbearbetningen med samma typ och en mindre kula vid 0.
- Verify bedömer programmet mot detaljen utökad med arbetsmånen. Arbetsmånen rapporteras inte som restmaterial. En kula som går in i arbetsmånen skär för djupt i detaljen. Kammen mellan sticken mäts för den verkliga kulan på den utökade ytan, så kamhöjden är den som den verkliga kulan lämnar.
- Gränsen för sidosteget är den verkliga kulans. Ett sidosteg som är för stort för den verkliga kulan vid 0 avvisas även med en arbetsmån.
- 0 ger samma program som tidigare, och projektfilen skriver inte nyckeln.
- Ett negativt värde avvisas när du tillämpar det eller öppnar filen. Ett värde som är så stort att den utökade kulan inte får någon ändlig storlek avvisas när du genererar.
- Anteckningarna anger arbetsmånen.
- Frigångsplanets radie och återdragningsradien är kulcentrumradier, så de ändras inte. I Rotary Parallel är de spetsradier: snabbmatningsrörelserna och länkarna ligger då arbetsmånen längre ut.
- I Rotary Parallel begränsar ett angivet radiellt band skärningen: sticken håller sig mellan angivna Top R och Bottom R med arbetsmånen. Om ett stick inte kan hålla sig inom bandet avvisas operationen och rörelsen namnges. I Rotary Guided anges bandet i kulcentrumradier, så arbetsmånen ändrar det inte.
- Nästa operation bedöms mot det deklarerade detaljämnet, inte mot det material som sticket med arbetsmån lämnade. Det är säkert, men nästa operation kan rapportera en länk eller en verktygshållare i material som redan är borttaget.

<a id="stepdown-on-rotary-flow"></a>

### Skärdjup i Rotary Flow

**Stepdown (radial)** på fliken Passes (mm, tomt som standard) utför grovbearbetning av bandet i nivåer med samma flödesmönster som färdigbearbetar det. Varje nivå är färdigbearbetningsmönstret, hållet utanför en cylinder kring rotationsaxeln:

- Den första nivåns cylinder ligger ett skärdjup innanför ytterradien på uppställningens detaljämne. Varje nivå därefter ligger ytterligare ett skärdjup längre in. Den sista nivån är själva färdigbearbetningsmönstret, med operationens eget **Stock to leave** (eller på detaljen när det är 0).
- Där detaljen ligger innanför en nivås cylinder följer den nivån cylindern. Där detaljen sticker ut utanför den följer nivån detaljen. Vid varje station skär alltså ingen nivå mer än ett skärdjup under nivån ovanför, mätt radiellt. Detta gäller såväl i ett spår som är för smalt för de övre nivåerna som på den öppna diametern.
- Varje nivå kontrolleras mot detaljen utökad med bearbetningstillägget, enligt samma regel som för bearbetningstillägg. Verify avlägsnar materialet rörelse för rörelse, så skaftet och verktygshållaren på varje nivå kontrolleras mot det material som nivåerna före den har lämnat.
- **Tomskär hoppas över.** En rörelse där hela verktyget håller sig utanför detaljämnet matas inte. En rörelse som en nivå ovanför redan har skurit matas inte heller igen. Med länkstilen **Lift** skärs sticket i de delsträckor som faktiskt skär. Mellan två delsträckor gör verktyget en återdragning till länkcylindern, indexerar och sänks ned, som mellan två stick. En nivå som inte skär något utelämnas.
  - Detaljämnet läses av runt axeln, position för position: en avsatt stång, eller en stång där en tidigare grovbearbetning har lämnat ett spår eller en plan yta, läses av som den är, inte som cylindern runt den. Varje facett i detaljämnets gallernät räknas vid sitt yttersta hörn, eftersom en rundstångs gallernät är en polygon av kordor och den verkliga stången står vid hörnen. De plana sidorna på ett fyrkantigt eller sexkantigt ämne räknas därför vid sina hörn över hela sin egen bredd.
  - Kontrollen läser av hela verktyget längs rörelsen: kulan, skären, skaftet och verktygshållaren (så som verktygsbiblioteket anger dem; ingenting ovanför verktygshållaren). Med en framåtlutning eller en sidolutning lutar verktyget bort från den radiella riktningen, och en rörelse över ett lågt trappsteg kan ändå föra in skären eller skaftet i ett högt trappsteg bredvid. En sådan rörelse skärs.
  - Utan framåtlutning och sidolutning räknas en rörelse som den ovanliggande nivåns egen när båda dess kulcentrum ligger utanför den nivåns cylinder. Med en framåtlutning eller en sidolutning beror verktygets läge på rörelseriktningen, så en rörelse räknas som den ovanliggande nivåns egen endast när en nivå ovanför har gjort exakt samma rörelse: samma spetspositioner och samma verktygslägen.
  - Detaljämnets gallernät måste vara slutet. Om det inte är det läser skärdjupsfunktionen av cylindern runt det, och Notes anger detta.
  - Det som de tidigare fräsningsoperationerna i samma uppställning har avlägsnat är också tomskär: en indexerad (3+2) grovbearbetning, en grovbearbetning med rotationsaxel eller en 3-axlig, med en solid ändfräs, torusfräs eller fullradiefräs. Notes anger hur många operationer som har lästs av. Endast det som de verktygen säkert har skurit räknas, några hundradelar av en millimeter innanför deras banor. I tveksamma fall skärs rörelsen.
  - Ett verktyg läses av genom sina mått (diameter, hörnradie, skärlängd), inte genom en ritad fräsform.
  - Cykler för hål (fast cykel), svarvning, fräsar med vändskär, undertryckta operationer, medlemmar i en mönstermapp och banor med kompensering i styrsystemet läses inte av. En operation som ännu inte har genererats läses inte heller av. Ett skärdjup i en mönstermapp läser inte av någon tidigare operation.
  - Ingenting läses av när programmet låter styrsystemet glätta eller överblenda banan: **Smoothing** påslaget i postalternativen för den aktiva uppställningen eller för skärdjupets egen uppställning (oavsett vilken typ den tidigare operationen är); Fanuc med AI-konturstyrning; LinuxCNC med banstyrningen G64 P (dess standard); Tormach PathPilot, Mach3, Mach4 och TinyG, vars programhuvuden alltid skriver G64; en skriptfil för en postprocessor, eller en postprocessor som inte nämns här, eller en redigerad kopia av en medföljande postprocessor. Använd LinuxCNC med banstyrningen G61, eller en postprocessor som inte skriver något ord för överblendning, för att skärdjupet ska läsa av de tidigare skären.
  - En postprocessor eller postalternativ som väljs först när du postar (ett skripts `cam.post`, eller `--cps` och `--post-option` på kommandoraden) kontrolleras då. Om de överblendar banan och skärdjupet har läst av tidigare skär avvisas postningen, och meddelandet anger skärdjupet med namn. Välj den postprocessorn och de alternativen för uppställningen och generera skärdjupet på nytt: det skär då även det tomskäret.
  - Inget skär före en sond som sätter en nollpunktsförskjutning läses av: sonden flyttar koordinatsystemet. En undertryckt sond postas inte och flyttar ingenting.
  - Offset för verktygslängd och slitage, och den glättning som styrsystemet tillämpar enligt sina egna inställningar, förutsätts vara inställda av operatören, liksom för alla andra operationer. På ett styrsystem som glättar som standard (till exempel en Haas med G187 påslaget som standard, eller en Fanuc vars AI-konturstyrning ställs in med en parameter) ska du stänga av det, eller inte använda ett skärdjup efter tidigare operationer.
  - Tomskär djupare än vad kulans skär kan nå hoppas inte över.
  - När en tidigare operation ändras, flyttas i programmet eller undertrycks, eller när postprocessorn, dess alternativ eller **Smoothing** ändras, blir skärdjupet inaktuellt: generera det på nytt.
  - Om de tidigare operationerna inte har lämnat något att skära planeras skärdjupet som om de inte hade skurit något, och Notes anger detta.
- Länkcylindern och cylindern för frigångsplanet höjs vid behov, så att kulan går fri från detaljämnet. Notes anger när de höjs.
- **Max passes** begränsar antalet nivåer. Ett detaljämne som behöver fler nivåer avvisas, det skärs aldrig i färre. Gränsen kan endast anges tillsammans med ett skärdjup: om skärdjupet ställs tillbaka till ett enda stick rensas gränsen.
- Notes anger skärdjupet, nivåerna och deras cylindrar, de rörelser som hoppats över på varje nivå och eventuella utelämnade nivåer.
- Ett tomt fält ger samma program som tidigare, och projektfilen skriver inte nycklarna. Via MCP anger du `stepdown` och `max_passes` i `params` för `add_operation` eller `edit_operation`.
- **Med en spiralformad länkstil** är varje nivå hela den spiralformade banan, hållen utanför nivåns cylinder, och verktyget lyfter inte inom en nivå. Den sista nivån är själva den spiralformade färdigbearbetningsbanan. Mellan två nivåer går verktyget ut till cylindern för frigångsplanet, indexerar och sänks ned med nedmatningshastigheten.
  - Tomskär hoppas endast över före en nivås första skär och efter dess sista skär. Mellan dem stannar verktyget nere med skärmatning, även där nivån ovanför redan har färdigbearbetat ytan. Notes anger hur många rörelser på varje nivå, och hur många millimeter, som går med matning utan att något material finns kvar.
  - **Lift** hoppar över det tomskäret, men gör en återdragning och en nedmatning vid varje mellanrum. På en rundstång i ett runt ämne finns det lite eller ingenting att hoppa över, och den spiralformade banan ger det kortare programmet. På en oval eller en plan yta i ett runt ämne skär de djupa nivåerna endast en del av varje varv av detaljen, och den spiralformade banan går med matning runt resten.
  - Varje nivå vrider rotationsaxeln åt samma håll, så axelvinkeln fortsätter att växa från nivå till nivå.
  - Där den spiralformade banan dyker radiellt nedför en vägg, som ned i ett ringspår, dyker varje nivå djupare än nivån ovanför på samma ställe, och en kula som går djupare sveper över en större vinkel. Där kan kulans sida möta mer än ett skärdjup material, i en tunn strimla längs väggen, och dess kärna något mer. På ett 3 mm brett spår skuret med en 2.5 mm kula med 1 mm skärdjup mätte vi upp till 1.06 mm vid kärnan och 2.56 mm vid sidan med **Spiral**, och 1.13 mm och 2.68 mm med **Spiral lap**. Varje nivå som dyker ger en varning: operationen visar **Review**, dess sida och listan Issues anger nivån, och postningen hålls inte tillbaka. Varningen läser endast av verktygsbanan, inte materialet bredvid dykningen, så den är försiktig: den kan ange en nivå vars sida håller sig inom ett skärdjup. Använd **Lift** där den belastningen har betydelse: dess stick dyker inte.
- Ett skärdjup kräver uppställningens detaljämne. Ett skärdjup som inte är större än 0, ett Max passes under 1 eller ett Max passes utan skärdjup avvisas när du tillämpar det eller öppnar filen.

**Begränsningar för skärdjupet.**

- Nivåerna skär endast bandet. Material bredvid ett band som inte omsluter hela detaljen står kvar i full höjd. Skaftet eller verktygshållaren på en djup nivå kan stöta i den väggen. Verify rapporterar då en träff med skaftet eller verktygshållaren och blockerar postningen. Använd ett band som täcker detaljämnet, eller en längre skärlängd, eller grovbearbeta resten först.
- Skärdjupet begränsar det radiella djupet på varje nivå. På en vägg som lutar tvärs över sticket skär kulan även i sidled, som vid varje färdigbearbetningsstick. Skärbelastningen kontrolleras inte.
- En framåtlutning eller sidolutning som färdigbearbetningssticket inte kan verifiera avvisas på varje nivå, och meddelandet anger den med namn.

**Link style.** **Lift**, som är standard, gör en återdragning till länkcylindern efter varje stick och tar ett sidosteg. **Spiral** håller kvar verktyget i skäret. På ett helt band, där båda kanterna är slutna slingor som möts inom sidosteget, är bandet en enda sammanhängande spiralformad bana: den går in på den första kanten, vrider bara åt ett håll, flyttar fram ett sidosteg per varv och går ut på den andra kanten. Det finns ingen skarv, ingen länkrörelse och ingen omvridning den långa vägen runt, så ingen smal remsa lämnas oskuren vid en skarv. På ett öppet kantpar går **Spiral** snett över bandytan med ett sidosteg per varv; där ytan inte kan bevisa att den passagen är säker görs i stället hoppet från **Lift** där. **Spiral lap** behåller det mönstret med ett varv följt av en sned övergång, även på ett helt band. När bandet vrids på en C-axel med begränsat rörelseområde avvisas båda spiralstilarna, med ett meddelande som namnger dem: de har ingen länk med återdragning där C-axeln kan vridas tillbaka. Använd då **Lift**, eller en maskin vars C-axel vrider utan begränsning.

**Tangential lead.** Fliken Lead in / Lead out har samma in- och utgång som Rotary Guided. Med in- och utgången påslagen dyker verktyget inte längre rakt ned på starten av varje stick och lyfter inte rakt upp från dess slut, där de märkena skulle bli kvar på det färdiga bandet. Det går in längs en halvcirkel med angiven radie som möter sticket i dess rörelseriktning, och går ut längs den speglade halvcirkeln. Cirkeln ligger i det plan som spänns upp av sticket och den radiella riktningen från axeln, och verktyget behåller sin orientering genom hela cirkeln: rotationsaxeln vrids inte under en in- eller utgång. Med en framåt- eller bakåtlutningsvinkel, eller en sidoförskjutning, behåller in- och utgången även den orienteringen. En in- eller utgång används överallt där verktyget lyfter: in på det första sticket, mellan stick med länken **Lift**, mellan band och ut från det sista sticket. En **Spiral**-länk som stannar kvar i skäret får ingen in- eller utgång: den spiralformade banan får en ingång till sig och en utgång från sig. Där en **Spiral**-länk går över till hoppet från **Lift** får det hoppet in- och utgången. Varje in- och utgång kontrolleras innan den skrivs, på samma sätt som i Rotary Guided: den måste hålla sig under återdragningsradien (eller frigångsplanets radie), och ingen del av verktyget - kulan, skärdelen, skaftet och verktygshållaren, var och en med sin egen diameter och sin egen plana ände - får vidröra detaljen någonstans längs nedmatningen eller lyftet, halvcirkeln eller vridningen av ett lutat verktyg i luften. In- och utgångarna kontrolleras mot modellen, inte mot detaljämnet. En in- eller utgång som inte klarar kontrollen utelämnas: det sticket behåller sin nedmatning eller sitt lyft, och anmärkningarna namnger sticket (pass 3 of band 1) och orsaken. Den sista anmärkningen räknar de in- och utgångar som har skrivits. En radie som inte är större än 0 avvisas, med ett meddelande som namnger den. In- och utgången kan ännu inte kombineras med ett **Stepdown** eller ett **Stock to leave** över 0: vart och ett avvisas med ett meddelande som namnger det ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), eftersom en skärdjupsnivås in- och utgång ännu inte kontrolleras mot det material som nivån ovanför lämnar, och en in- och utgång med bearbetningstillägg ännu inte är bevisad hela vägen genom operationen. Stäng av in- och utgången för de sticken.

**Vanliga avvisningar:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band"; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface"; "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it"; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (en plan pinnfräs eller hörnradiefräs på en detalj som vrids kring Y, där en vridning av verktyget skulle få `B` att slå över vid 180 grader); "Rotary Flow: a stepdown needs the setup's stock ..."; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty".

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Exempelfall**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vy över stick som går längs en svarvad stång, vart och ett böjt som den valda styrkant som styr det.](../../../operation-paths.svg#RotaryGuided)

**För:** färdigbearbetning av en vriden eller spårad detalj på en kontinuerlig 4-axlig rotationsaxel, till exempel ett ämne till en spiralborr, en vriden stång eller en skruv vars stigning ändras, med stick som går längs detaljen. Varje stick följer vridningen hos de valda styrkanterna, så att verktyget skär längs spåren, inte tvärs över dem. Välj den när de raka sticken i Rotary Parallel korsar vridningen i en olämplig vinkel, eller när vridningen byter riktning längs detaljen.

**Val:** en eller flera kantkedjor på fliken Geometry: styrkanterna. En styrkant är en kant som går längs detaljen, åt ett håll längs axeln, i den riktning som sticken går: en spårkant, ett veck eller en skarv längs stången. Välj inte en ändslinga eller en kant som går runt detaljen. Rotary Flow använder sådana som sidorna på sitt band, men en styrkant kan inte vara en sådan: den vänder tillbaka längs axeln, och Rotary Guided avvisar den med ett meddelande som namnger den. Den första raden i gruppen Selection på fliken Geometry säger detta, och dess hovringstips ger den fullständiga regeln.

Kedjor som har en gemensam ände fogas samman till en styrkant, och fliken Geometry ger dem namnen **Guide 1**, **Guide 2** och så vidare: Ctrl+klick (Cmd+klick på macOS) lägger till nästa del av en skarv. En yta eller en punkt avvisas. En tangerande skarv i en STEP-modell (där en avrundning möter en vägg) kan väljas bara när modellen har sin B-rep-tabell över ytor. Om skarven inte tänds, importera modellen igen.

**Styrkanterna styr; de begränsar inte.** Till skillnad från i Rotary Flow markerar styrkanterna inte områdets kanter. Sticken täcker hela detaljen, hela vägen runt och från ände till ände längs axeln. Mellan två styrkanter övergår vridningen hos varje stick gradvis från den ena styrkanten till den andra. Ange ett **Axial window** för att bearbeta bara en del av längden.

- Varje stick går åt ett håll längs axeln och skär med medfräsning (eller motfräsning) på samma sätt. Mellan sticken lyfter verktyget till återdragningsradien (eller frigångsplanets radie) och går tillbaka till startsidan.
- Där vridningen byter riktning följer sticken med och A-axeln vänder där; anmärkningarna anger vid vilken station.
- En styrkant som vänder tillbaka längs axeln (till exempel en ändslinga) avvisas med ett meddelande som namnger den: ett stick kan inte följa den från ände till ände. En styrkant som är kortare än en kuldiameter längs axeln (en ändkant som ligger vinkelrätt mot axeln har ingen utsträckning längs den) avvisas också. Båda avvisningarna säger vad du ska välja i stället.

**Rotation axis.** Som för Rotary Flow: operationens egen angivna axel, annars maskinens rotationsaxel genom nollpunktsförskjutningen, annars den axel som har anpassats till modellen. En **Lateral shift** kräver en angiven axel.

**Håll skäret borta från verktygets spets.** Samma rad som i [Rotary Flow](#rotary-flow), med **Tilt the tool** spärrad: den här typen har ännu ingen lutning av verktyget, och en framlutning eller sidolutning som anges av ett projekt avvisas vid genereringen (valet visar då Tilt, med dess rader öppna så att de kan sättas till 0). **Shift the tool** öppnar **Lateral shift**.

**Do not touch.** På fliken Geometry, under **Boundary**, välj **Pick protected**, välj de ytor eller kantkedjor som verktyget måste hålla sig borta från (en färdigbearbetad yta, en referensnivåyta, den inspända änden), välj **Done**, ställ in **Clearance** och välj **Apply**. Ett stick som skulle föra kulan, skärdelen eller skaftet närmare ett skyddat objekt än säkerhetsavståndet stannar före det, lyfter till återdragningsradien och börjar igen efter det. Anmärkningarna namnger varje skyddat objekt och hur många sträckor som stannade vid det. Länken över objektet kontrolleras också: om återdragningsradien är så liten att lyftet, förflyttningen tvärs över eller nedmatningen kommer närmare än säkerhetsavståndet avvisas operationen med "raise the retract"; höj **Retract** (och **Clearance**) eller minska säkerhetsavståndet. Varje rörelse kontrolleras sedan mot de skyddade objekten med hela verktyget, inklusive verktygshållaren; en rörelse som fortfarande går för nära avvisas med ett meddelande som namnger den och kan inte postas. Rotationsaxeln och styrkanterna läser fortfarande hela modellen. Med ett **Stock to leave** håller sig verktyget på ett avstånd från ett skyddat objekt som är säkerhetsavståndet plus bearbetningstillägget, på samma sätt som för de andra typerna. Rotary Parallel fungerar på samma sätt.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Frigångsplanets radie | 25 ovanför detaljämnets ovansida, läst som en kulcentrumradie kring axeln; den visas som en [cylinder](#height-cylinders-of-the-rotary-kinds) |
| Höjder | Återdragningsradie | av: länkar vid frigångsplanets radie |
| Stick | Rotationsaxel | följer maskinen |
| Stick | Håll skäret borta från verktygets spets | Off; Shift the tool öppnar **Lateral shift** (0). Tilt the tool kan inte väljas: ännu ingen lutning av verktyget för den här typen |
| Stick | Bearbetningstillägg | 0: kulan löper i kontakt med detaljen (som i [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Stick | Skärdjup (radiellt) | Ett stick: hela djupet i en nivå (se [Skärdjup i Rotary Guided](#stepdown-on-rotary-guided)) |
| Stick | Max antal stick | Ingen gräns; visas när ett skärdjup har angetts |
| Stick | Sidosteg | Auto: enligt lagen för kamhöjd; ett angivet värde är det största avståndet mellan kulcentrum för intilliggande stick, vid varje station (sticken är ojämnt fördelade) |
| Stick | Kamhöjd | 0.05: den tillåtna kamhöjden mellan stick |
| Stick | Axiellt fönster | av: hela detaljen längs axeln; från och till i mm längs axeln från nollpunktsförskjutningens origo |
| Inkörning / utkörning | Tangentiell in- och utkörning | av: den radiella nedstickningen till varje stick och det radiella lyftet från det; på, en radie i mm (2 när funktionen aktiveras) |
| Matningar | Matning / Nedmatning / Medfräsning | 1200 / 300 / på |

**Verktyget.** En fullradiefräs, en plan pinnfräs eller en fräs med hörnradie. Den plana pinnfräsen och fräsen med hörnradie följer kulans stick, där varje punkt flyttas ut längs sin radiella riktning tills den verkliga fräsen (dess plana ändyta, dess kant eller dess hörn) vilar på detaljen. Varje rörelse mellan två sådana punkter kontrolleras med den verkliga fräsen och delas upp i kortare bitar där det måste ske. Där ett stick korsar en plan yta medan rotationsaxeln hålls stilla fogas bitarna på en linje ihop igen, så att sticket förblir en enda lång rörelse. En fräs med hörnradie vars skärlängd är kortare än dess hörnradie avvisas, och meddelandet anger den vid namn: kontrollen kan inte läsa av hörnet på ett sådant verktyg på ett stick som vrider.

> Ett program med en plan ändfräs eller ett verktyg med hörnradie **kan ännu inte postprocessas**. Kontrollen hittar ställen där den verkliga fräsen skär in i detaljen, men den mäter inte det material som fräsen lämnar kvar, så postprocessningen avvisas. Använd en fullradiefräs för en detalj som du vill skära.

Med ett verktyg av typen plan pinnfräs eller fräs med hörnradie avvisar operationen följande och anger det vid namn:

- en sidoförskjutning;
- ett bearbetningstillägg;
- ett skärdjup eller ett största antal stick;
- den tangentiella in- och utkörningen;
- objekt i **Do not touch**;
- material som fortsätter förbi en ände av modellen, såvida inte det axiella fönstret slutar minst verktygsdiametern plus toleransen före den änden;
- en framåtlutnings- eller sidolutningsvinkel (avvisas för alla verktyg för den här typen).

Verktyget står på den radiella linjen från axeln. Framåtlutning och sidolutning finns ännu inte för den här typen; ett projekt som anger dem avvisas, och meddelandet anger dem vid namn. Fliken Passes visar då de två vinklarna så att du kan ställa in dem på 0.

**Tangential lead.** Med in- och utkörningen på matar verktyget inte längre rakt ned på början av varje stick och lyfter inte heller rakt upp från dess slut, där sådana märken skulle bli kvar på den färdiga ytan. Det går in längs en halvcirkel med den angivna radien som möter sticket i dess rörelseriktning, och lämnar det längs den spegelvända halvcirkeln. Cirkeln ligger i det plan som bildas av sticket och den radiella linjen från axeln, så den stiger från detaljen på samma sätt som nedmatningen, och verktyget behåller sin ställning genom hela rörelsen: rotationsaxeln vrids inte under en in- eller utkörning. In- och utkörning används överallt där verktyget lyfter: in på det första sticket, mellan sticken, där ett tomskärsgap delar ett stick och ut från det sista sticket. Varje in- eller utkörning kontrolleras innan den skrivs: den måste hålla sig under återdragningsradien (eller frigångsplanets radie), och ingen del av verktyget - kulan, skärdelen, skaftet och verktygshållaren, var och en med sin egen diameter och med sin egen plana ände, utökad på alla sidor med ett eventuellt bearbetningstillägg (även på den plana änden) - får beröra detaljen någonstans längs nedmatningen eller lyftet, halvcirkeln eller vridningen av ett lutat verktyg i tomskär. In- och utkörningarna kontrolleras mot modellen, inte mot materialet: en inkörning i ett gap som fortfarande är material går med matning genom det, så som nedmatningen skulle göra. En in- eller utkörning som inte klarar kontrollen utelämnas: det sticket behåller sin nedmatning eller sitt lyft, och anteckningarna anger sticket och orsaken. Den sista anteckningen räknar de in- och utkörningar som skrivits. En radie som inte är större än 0 avvisas, och meddelandet anger den vid namn.

<a id="stepdown-on-rotary-guided"></a>

### Skärdjup för Rotary Guided

**Stepdown (radial)** på fliken Passes (mm, tomt som standard) grovbearbetar detaljen i nivåer med samma styrda stick som färdigbearbetar den. Nivåerna följer regeln för [Skärdjup för Rotary Flow](#stepdown-on-rotary-flow):

- Den första nivån håller sticken utanför en cylinder ett skärdjup innanför ytterradien på uppställningens detaljämne; varje nivå därefter håller dem ytterligare ett skärdjup längre in. Den sista nivån är själva färdigbearbetningssticket, med operationens eget **Stock to leave** (eller på detaljen när det är 0). Därför skär ingen nivå mer än ett skärdjup under nivån ovanför, mätt radiellt.
- **Tomskär hoppas över.** En sträcka av ett stick som ligger utanför materialet, eller som nivån ovanför redan har skurit, körs inte med matning. Varje stick skärs i de avsnitt där det skär material. Mellan två avsnitt gör verktyget en återdragning längs den radiella linjen till förflyttningscylindern, indexerar och matar ned längs nästa radiella linje, precis som mellan två stick. En nivå som inte skär något tas bort, och anteckningarna säger det. Den här versionen läser materialet som cylindern runt uppställningens detaljämne, inte som det material som tidigare operationer har avverkat.
- Varje nivå kontrolleras mot detaljen utökad med bearbetningstillägget, och hela programmet kontrolleras en gång till med den verkliga kulan mot detaljen. Verify avverkar materialet rörelse för rörelse, så skaftet och verktygshållaren på varje nivå kontrolleras mot det material som nivåerna före den har lämnat.
- **Do not touch** verkar på varje nivå på samma sätt som på färdigbearbetningssticket: varje nivå stannar före ett skyddat objekt och fortsätter efter det, och varje förflyttning och varje övergång mellan nivåer kontrolleras mot objekten. En nivå där de skyddade objekten inte lämnar något att skära tas bort, och anteckningarna säger det.
- Länkcylindern och cylindern för frigångsplanet höjs vid behov, så att kulan går fri från detaljämnet. Notes anger när de höjs.
- **Max passes** begränsar antalet nivåer. Ett detaljämne som behöver fler nivåer avvisas, det skärs aldrig i färre. Gränsen kan endast anges tillsammans med ett skärdjup: om skärdjupet ställs tillbaka till ett enda stick rensas gränsen.
- Notes anger skärdjupet, nivåerna och deras cylindrar samt eventuella borttagna nivåer.
- Ett tomt fält ger samma program som tidigare, och projektfilen skriver inte nycklarna. Via MCP anger du `stepdown` och `max_passes` i `params` för `add_operation` eller `edit_operation`.
- Ett skärdjup kräver uppställningens detaljämne och en centrumskärande kula: varje avsnitt påbörjas med en nedmatning längs radien, ned i det material som nivån ovanför har lämnat. En **Lateral shift** fungerar med ett skärdjup; framåtlutning och sidolutning avvisas fortfarande för den här typen, både med och utan skärdjup.
- Ett skärdjup med **Tangential lead** på avvisas, och meddelandet anger det vid namn. En in- eller utkörning kontrolleras mot detaljen, inte mot det material som nivåerna ovanför har lämnat, och dess båge går förbi avsnittets början: förbi detaljens ände är det material som ingen nivå har skurit. Stäng av in- och utkörningen för grovbearbetningsnivåerna; färdigbearbetningssticket utan skärdjup kan behålla den. Ett skärdjup som inte är större än 0, ett Max passes-värde under 1 eller ett Max passes-värde utan skärdjup avvisas när du tillämpar det eller öppnar filen.

**Vanliga avvisningar:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". På en maskin där rotationsaxeln har ett begränsat rörelseområde avvisas ett stick som vrider förbi rörelseområdet, och postningen spärras med ett meddelande som anger det vid namn.

## Fleraxlig grovbearbetning

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vy över grovbearbetningsnivåer med verktygsaxlar som lutar nära väggar.](../../../operation-paths.svg#MultiAxisRough)

**För:** grovbearbetningen nivå för nivå i 3D-fickfräsning, rörelse för rörelse, med spindeln ställd i vinkel där en vägg eller ett hörn kräver det och lodrät där en botten inte kräver det. Välj den framför 3D-fickfräsning när skaftet eller verktygshållaren skulle nå en djup vägg i lodrät ställning.

**Val:** inga; den grovbearbetar runt hela modellen. Liksom en [3D-fickfräsning](@/guide/operations/operations-3d.md#3d-pocket) av hela modellen rensar den ut till detaljämnets kontur, även material långt från silhuetten, och fortsätter över öppna urtagsmynningar utan att lämna en rygg lika bred som verktygsradien. Andra detaljer förblir skyddade av samma kontroller.

| Flik | Inställning | Standard |
|---|---|---|
| Höjder | Skärdjup | 5 |
| Stick | Sidosteg / Bearbetningstillägg | 3 / 0 |
| Stick | Strategi | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Stick | Framåtlutning / sidolutning / max. lutning | 0 / 0 / 90 |
| Stick | Undvik skaftkollisioner | av |
| Stick | Tolerans | 0.05 (verifieringens toleransutrymme) |
| Inkörning / utkörning | Inkörning | Nedmatning |

Dess avvisningar är desamma som för 3D-fickfräsning, plus kontrollerna av verktygets ställning ovan.

<a id="multi-axis-deburr"></a>

## Fleraxlig gradning

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Sektion av ett fasverktyg som lutats mot en kantbrytning, med ena sidan av konen i fasens plan.](../../../operation-paths.svg#MultiAxisDeburr)

**För:** kantbrytningen i [Gradning](@/guide/operations/operations-3d.md#deburr) med verktygsaxeln lutad mot varje kantbrytning. Konens ena sida ligger i fasens plan, så kanter som en lodrät kon inte kan nå får samma kantbrytning.

**Val:** inga; precis som Avgradning hittar den modellens exponerade kanter, med samma kantfilter och kantbrytningsstorlek. Materialet måste vara själva källmodellen. Uppställningen kan innehålla andra detaljer. Varje rörelse kontrolleras mot dem med sin egen lutning, och även medan lutningen ändras. Verktyget styr inte runt en annan detalj: en bana som går in i en sådan skapas ändå, men verifieringen markerar den och postprocessorn avvisar den. Samma kontroll körs igen vid postprocessningen, så en detalj som du lägger till eller flyttar senare hittas också.

En sluten kantslinga som vänder sig mot verktyget, till exempel öppningen till ett fönster eller randen på en ficka, skärs hela vägen runt i ett svep. Vid varje hörn svänger verktyget där de två kanternas spetslinjer möts (geringen), inte i hörnpunkten, så att hörnet och båda ändarna av varje rak kant får kantbrytningen.

**Verktyg:** en fasfräs. Andra verktygstyper avvisas ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (Fleraxlig avgradning lägger konens sida mot kantbrytningen och kräver en fasfräs).

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Kantbrytningens bredd | 0.5 |
| Geometry | Minsta kantvinkel | 40 |
| Geometry | Onåbara kanter | Hoppa över med notering (eller avvisa) |
| Stick | Axelläge | 5-axlig lutning (eller 4-axlig rotationsaxel, A kring X) |
| Stick | Framåtlutning / bakåtlutning / maximal lutning | 0 / 0 / 30 |
| Stick | Skydd för skaft och verktygshållare | Alltid på |

Lutningsgränsen, framåtlutningen och bakåtlutningen är var och en begränsade till 0 till 85 grader, och 0 är tillåtet. Ett värde utanför intervallet avvisas med ett meddelande som anger fältnamnet, intervallet och värdet, till exempel "max_tilt_deg must be from 0 to 85 degrees (got 86)". En snedställning, skillnaden mellan framåtlutning och bakåtlutning, som är större än lutningsgränsen avvisas med de tre värdena. MCP `list_operation_types` anger intervallet för de tre fälten.

**Räckvidd.** Här mäts den maximala lutningen från kantens naturliga verktygsställning, och framåtlutningen minus bakåtlutningen måste hålla sig inom den. En kant utan någon fri verktygsställning inom den maximala lutningen är utom räckhåll: **Skip with note** lämnar den och bryter de andra, **Refuse** stoppar operationen. Konen, skaftet och verktygshållaren kontrolleras mot detaljen i varje verktygsställning. När kanter är exponerade men ingen verktygsställning når någon av dem avvisas operationen med "no pose reaches the picked edges" (ingen verktygsställning når de valda kanterna) (eller de exponerade kanterna innanför det programmerade fönstret). Meddelandet anger den maximala lutningen, antalet segment utanför den och antalet som blockeras av skaftet, verktygshållaren eller konen, vart och ett med sin första plats. Höj **Max tilt**, använd Axis5, använd ett verktyg som når längre ut från sin verktygshållare, eller bryt de kanterna i en annan uppställning.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
