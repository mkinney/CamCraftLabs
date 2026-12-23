+++
title = "Kontinuerlig 4-axlig bearbetning: operationer för rotationsaxel"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow och Rotary Guided: färdigbearbetning och grovbearbetning på en rotationsaxel."
weight = 3
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Vid kontinuerlig 4-axlig bearbetning vrider sig rotationsaxeln medan verktyget skär. I CamCraft ingår här fem **Rotary**-operationer: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow och Rotary Guided. De tre första bearbetar en rotationsform, till exempel en axel eller ett kamämne. Rotary Flow bearbetar bandet mellan valda styrkedjor; Rotary Guided kör stick längs detaljens längd, styrda av valda styrkedjor. Deras inställningar, standardvärden och avvisningar beskrivs i referensen [Fleraxliga operationer](@/guide/multi-axis/operations-multiaxis.md); den här sidan tar upp det som referensen inte tar upp: hur axeln hänger ihop med maskinen, matning, postprocessorer och ett genomarbetat recept.

## Så hittas axeln

På fliken Passes anger **Rotation axis** operationens axelriktning. Utan en operationsaxel använder CamCraft den monterade maskinens rotationsaxellinje genom arbetsoffseten. Om ingen av dem är angiven anpassar programmet axeln efter gallernätet. Modellen måste stämma överens med den fastställda axeln. En avvikelse avvisas med ett meddelande som namnger den.

Placera arbetsoffseten på rotationsaxelns centrumlinje. På ett A-bord kring X går axeln längs X. Den postade bokstaven kommer från den monterade maskinen: A på Doosan DNM, microARC 4 eller HRT210, och C på `millturn.mch`. Maskinkontrollen vid postningen bedömer fortfarande räckvidd och rörelseområde.

## Matning vid en rörelse med rotationsaxeln

`tormach.cps` använder invers tidsmatning (`G93`) för simultana A-kring-X-rörelser. Rörelsens tid är den längsta av två: tiden för verktyget att följa den postade banan med operationens matning, och tiden för A att vrida sig med den hastighet som maskinfilen anger. En rörelse som bara vrider A stannar kvar i `G94` med F i grader per minut. `G94` kommer tillbaka före varje rörelse som inte är en `G93`-matning och vid sektionens slut. Maskinfilen måste ange A-hastigheten (`max_normal_speed`), annars avvisar postprocessorn. [Ditt första kontinuerliga 4-axliga program](@/guide/getting-started/first-continuous-4axis-part.md) går igenom ett sådant program rad för rad.

`haas.cps` använder samma tidsregel för en A kring X, med tre skillnader som kommer från Haas manualer. En rörelse som bara vrider A är också en `G93`-rörelse: i `G94` räknar styrsystemet om F till en A-hastighet via Setting 34 (detaljens diameter), som postprocessorn inte kan se. En snabbmatning som vrider A är en `G93 G1` med maskinens högsta angivna linjära matning, inte en `G0`: vid snabbmatning kommer Haas-axlarna fram vid olika tidpunkter. F-ordet är högst 45000, det största `G93`-F som Haas NGC-manualen tillåter. Med alternativet **Use rotary brake codes** kommer M11 före den första `G93`-rörelsen och M10 efter `G94`.

De övriga medföljande postprocessorerna skriver ett vanligt F-ord utan omräkning till invers tid eller grader per minut för en vridande rörelse. Där maskinfilen anger en rotationsaxels hastighet bedömer maskinkontrollen rörelsen mot den, och `fanuc-lathe.cps` avvisar en snabbmatning med C-axeln när maskinen inte anger någon C-hastighet. För de postprocessorerna gäller att ett styrsystem som kräver invers tidsmatning för simultana rörelser inte kan använda det postade programmet som det är.

## Postprocessorer för kontinuerliga rörelser med rotationsaxel

Postprocessorer med TCP-utmatning skriver en rotationsaxel som ändras under skärningen: `fanuc.cps` och `doosan-dnm.cps`. `tormach.cps` skriver en A kring X som ändras inom en operation utan TCP: den räknar själv om varje punkt till bordets koordinatsystem, låter A fortsätta räkna förbi 360 (PathPilot rullar inte över A) och skriver rörelserna som vrider A i invers tid (`G93`), begränsade av matningen och maskinens angivna A-hastighet. `haas.cps` postar också kontinuerliga A-kring-X-rörelser utan TCP, med matningsreglerna ovan. Postprocessorer som inte stöder det läget avvisar det. Se [Maskiner, kinematik och TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Operationerna för rotationsaxel kör en radiell fältkontroll: fräsens band mot den anpassade ytan, detaljämnet och detaljen, för att hitta ställen där fräsen skär in för djupt. För ett gallernät som importerats grövre än utlovat tas överskottet tillbaka ur arbetsmånen, och utöver det avvisas operationen. Detaljämnet är uppställningens ämneskropp.

## Ändytor och chucken

Rotary Parallel färdigbearbetar hela modellen, och det omfattar dess två ändytor, ända ned till axeln. En stång på en rotationsaxel hålls i ena änden. Om modellen slutar där stången fortsätter in i chucken är ett stick på den ändytan ett skär genom stången. Därför läser Rotary Parallel av detaljämnet. Där detaljämnet fortsätter förbi en ände av modellen med mer än en verktygsdiameter går kulans centrum inte förbi den änden: ändytan lämnas, och en anmärkning på operationen namnger änden. Där detaljämnet slutar vid modellens ände, eller fortsätter med en verktygsdiameter eller mindre, skärs ändytan ända in till axeln. Gör detaljämnet lika långt som den verkliga stången, så att CamCraft ser det material som finns där, och provkör ett program med tomskär. Ingen inställning ändrar den här regeln.

Rotary Offset gör två varv med rotationsaxeln för varje nivå som skär. Den medföljande filen för microARC 4 anger ingen rörelsegräns för A och tillåter kontinuerlig räkning av A. Den tidigare avvisningen för rörelseområdet -360..360 gäller inte längre. En egen maskinfil kan ange A-axelns rörelseområde; postprocessorn avvisar en räkning förbi den gränsen. Detta verifierar inte styrsystemets inställningar, kablar eller fixturer på en verklig maskin.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Ett rundmatningsbord på bordets högra sida

I genomgångarna ([indexerad](@/guide/getting-started/first-4axis-part.md) och [kontinuerlig](@/guide/getting-started/first-continuous-4axis-part.md)) sitter chucken i -X-änden: X0 ligger vid stångens fria ändyta och stången går mot -X. En microARC 4 kan också sitta på bordets högra sida. Då sitter chucken i +X-änden och stången går mot +X från X0. Det som ändras:

1. **Maskinfil.** Tecknet på rotationsaxelns vektor `axis` är A-axelns riktningssinne (`assets/machines/AGENTS.md`). På höger sida är enheten vänd ände för ände, så ett positivt A vrider detaljen åt andra hållet kring maskinens +X. Montera **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Det är filen för vänster sida `tormach-770mx-microarc4.mch` med `"axis": [-1.0, 0.0, 0.0]` på delen `arc4`. Tormach-postprocessorn byter tecken på sina A-ord för den här filen: en lutning på 90 grader med den lutningsbara axeln postas som `G0 A-90` (låst av testet `a_reversed_a_vector_posts_the_angle_negated` i `crates/app/tests/tormach_fourth_axis.rs`). Avgör inte enbart utifrån vilken sida av bordet enheten sitter på: avgör med MDI-kontrollen nedan.
2. **Detaljens orientering.** Placera stångens fria ändyta vid G54 X0 och änden på chucksidan vid +X. Y0 och Z0 ligger kvar på A-axelns centrumlinje som tidigare. Placera modellen och detaljämnet så att stången går mot +X från X0, så som den sitter i maskinen. Rotary Parallel lämnar modellens ändyta på chucksidan, nu änden vid +X, när detaljämnet fortsätter förbi den med mer än en verktygsdiameter; anmärkningen på operationen anger vilken ände. Gör detaljämnet lika långt som den verkliga stången.
3. **Kontrollera A-axelns riktning på maskinen.** Kör `G0 A90` från A0 i MDI, med verktyget väl fritt. Om den sida som är vänd mot maskinens framsida (-Y) kommer upp, använd `tormach-770mx-microarc4.mch`. Om baksidan (+Y) kommer upp, använd filen för höger sida. Postprocessa igen efter en ändring. Kör inte programmet innan denna kontroll är godkänd.

**Vad postprocessorn ger.** Detaljen i [genomgången för indexerad bearbetning](@/guide/getting-started/first-4axis-part.md), vänd ände för ände till höger sida med filen för höger sida, postprocessas till programmet för vänster sida med ändrat tecken på varje X-, Y-, I- och J-ord. Z-orden ändras inte. A-orden för vänster sida är `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. På höger sida är de desamma, men ytan under stången postprocessas till `G0 A-180`. Det är samma läge som A180, men från A90 vrider sig rotationsaxeln 270 grader åt andra hållet, inte 90 grader. Z står vid `G53 G0 Z0` före varje indexering. Testet `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) låser fast detta.

Den här sidan har ännu ingen simulatoravläsning för ett program för höger sida, och ingen för en PathPilot-inställning som också vänder A. Om du gör en sådan inställning i styrsystemet vänds A två gånger (en gång i postprocessorn, en gång i styrsystemet), så använd bara den ena av de två, och prova det med MDI-kontrollen ovan och ett tomskär.

## Recept: färdigbearbetning av en axel på ett A-bord

1. Montera maskinen Doosan DNM eller microARC 4 och dess postprocessor.
2. Importera axeln med dess centrumaxel längs X, och placera arbetsoffseten på rotationsaxelns centrumlinje.
3. Lägg till **Rotary Offset** för grovbearbetning: ställ in radiellt **Stepdown** och de övre och nedre stationerna.
4. Lägg till **Rotary Parallel** med det kulformade verktyget, Cusp height 0.05, framåtlutning och sidolutning noll.
5. Kör båda och läs avvisningarna, om det finns några. Postprocessa med Doosan-postprocessorn.

För att grovbearbeta med samma stick som färdigbearbetar detaljen, ställ in ett **Stepdown (radial)** på fliken Passes i en Rotary Parallel i stället för Rotary Offset, med ett **Stock to leave** för slutbearbetningen. Den skär då sina stick i nivåer, från detaljämnets yttre radie ned till bearbetningstillägget, och hoppar över de rörelser som bara skulle ge tomskär. Slutbearbeta med en andra Rotary Parallel utan skärdjup. Se [Skärdjup i Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Välj **Rotary Flow** i skrivbordsappens grupp **Multi-axis**, eller skapa en `rotary_flow`-operation via MCP. Använd ett verktyg med kulformad nos och välj styrkedjor på modellen. Två kedjor avgränsar ett band; tre eller fler bearbetar band efter varandra. En enda spiralformad kedja kan definiera ett helt varv. Operationen kontrollerar den svepta kulan mot detaljen. Dess axelstyrning, inställningar och avvisningar beskrivs i [referensen för Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

För att grovbearbeta en detalj som inte är rund (en oval, en detalj med lober, ett blad) ur stångämne, ställ in ett **Stepdown (radial)** på fliken Passes. Operationen skär då samma mönster i nivåer, där varje nivå hålls ett skärdjup innanför nivån ovanför, från detaljämnets yttre radie ned till bearbetningstillägget, och hoppar över de rörelser som bara skulle ge tomskär. Ett band som inte täcker hela detaljämnet lämnar en vägg bredvid sig, som skaftet kan slå i på en djup nivå: verifieringen blockerar då postprocessningen. Slutbearbeta sedan med en andra Rotary Flow utan skärdjup. Se [Skärdjup i Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Välj **Rotary Guided** i skrivbordsappens grupp **Multi-axis**, bredvid Rotary Flow, eller skapa en `rotary_guided`-operation via MCP. Använd ett verktyg med kulformad nos och välj en eller flera styrkedjor på modellen, till exempel en spårkant på en vriden stång. Varje stick går längs detaljens längd åt ett håll, böjt som styrkedjorna: styrkedjorna styr sticken och avgränsar inte området. Sticken täcker detaljen hela vägen runt; ett **Axial window** på fliken Passes begränsar dem längs axeln.

Ett genomarbetat recept för en stång vars vridning växlar mellan höger och vänster:

1. Montera stången på A-axeln som för Rotary Parallel, med ett runt detaljämne över den.
2. Lägg till **Rotary Guided** med ett kulformat verktyg (till exempel en 6 mm kulfräs).
3. På fliken Geometry, välj kantkedjorna för ett spår: kanter som går längs stången i stickens riktning, inte ändslingorna (dem tar Rotary Flow). Ctrl+klick lägger till varje del av spårkanten, och etiketterna visar **Guide 1**. Välj en andra kedja för **Guide 2** där den första inte räcker längs axeln; styrkedjor som överlappar längs axeln måste vrida sig lika, annars avvisar operationen dem och anger dem med namn.
4. Ställ in **Cusp height** (eller ett angivet **Stepover**) och, för att bearbeta en del av längden, **Axial window**.
5. Generera. Anmärkningarna säger var vridningen byter riktning; A-axeln byter rörelseriktning där. Postprocessa med postprocessorn för Tormach PathPilot: det är den postprocessor som referensprogrammet för denna operationstyp och katalogfallet låser fast.

För att grovbearbeta stången med samma stick före slutbearbetningen, ställ in ett **Stepdown (radial)** på fliken Passes i en första Rotary Guided, med ett **Stock to leave** för slutbearbetningen. Den skär sticken i nivåer, där varje nivå hålls ett skärdjup innanför nivån ovanför, från detaljämnets yttre radie och nedåt, och hoppar över tomskären. Den kräver uppställningens detaljämne och en fullradiefräs med centrumskär. Slutbearbeta sedan med en andra Rotary Guided utan skärdjup. Se [Skärdjup i Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

En ändslinga eller en annan styrkedja som vänder tillbaka längs axeln, två styrkedjor som inte stämmer överens vid en och samma station, ett plant verktyg och en angiven framåtlutning eller sidolutning avvisas, och meddelandet namnger dem. Inställningarna och den fullständiga listan finns i [referensen för Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Inte implementerat

- Att linda en 2D-ritning (gravering av text eller ett mönster) runt en cylinder. Engrave och Trace skär i plana plan; ingen operation rullar ut en ritning på en rotationsaxel.
- Matning med invers tid för godtyckliga konfigurationer av rotationsaxlar. De kontinuerliga lägena för Tormach och Haas täcker ett A-bord kring X.
- En inställning för en axiell gräns för Rotary Parallel. Detaljämnet ensamt avgör vilken ändyta som lämnas.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
