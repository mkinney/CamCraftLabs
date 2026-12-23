+++
title = "Ordlista"
description = "Vad CamCrafts termer betyder, med de ord som appen använder, och den sida i handboken som tar upp var och en."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Varje uppslagsord beskriver hur CamCraft använder termen och länkar till den sida i handboken som går igenom den på djupet. Termerna står i alfabetisk ordning.

**Adaptive.** En operationstyp för fräsning i Milling 2D som utför grovbearbetning av ett område med adaptiva stick, och även en av strategierna för 3D Pocket (fickfräsning). Se [Operationer](@/guide/operations/_index.md).

**Förmågor.** Den mask som en `.cps`-postprocessor deklarerar i sitt manifest: 1 för fräsning och 2 för svarvning. En postprocessor som inte deklarerar någon mask tolkas som att den inte klarar svarvning, så CamCraft gissar aldrig vad en dialekt kan. Se [Postning](@/guide/check-and-post/posting.md#post-processors).

**Överfört detaljämne.** Det material som en uppställning lämnar efter sig. En senare uppställning kan använda det som källa för sitt detaljämne i stället för råämnet, så att verifiering och restbearbetning ser det material som redan har avverkats. Nya uppställningar kan också ta över detaljämne och nollpunktsförskjutning från den aktiva uppställningen. Se [Uppställningar](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Kollision.** En rörelse som slår i en fixtur. Postprocessorn kontrollerar hela programmet för kollisioner och vägrar att skriva det om en rörelse träffar en fixtur. Se [Postning](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL-data.** Skärlägesdata (cutter location data): den neutrala lista med verktygspositioner som CAM tar fram innan någon postprocessor gör om den till G-kod. Se [Från modell till maskin](@/guide/model-to-machine.md#the-five-steps).

**Dialekt.** Kontrollsystemets egen variant av G-kod, som ett postprocessorskript skriver. Sidan Post erbjuder dialekterna efter namn. Se [Postning](@/guide/check-and-post/posting.md#post-processors).

**Torrkörning.** Att köra ett program utan att skära (ett tomskär), för att på ett säkert sätt hitta larm och felaktiga rörelser. Se [Från modell till maskin](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** En separat konverterare från CAD-programs egna filer till SolidCraft-konstruktioner (`.sc`). Den är inte en del av CamCraft. Se [Från modell till maskin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generera.** Beräknar verktygsbanan för en operation och kontrollerar den. En generering som inte kan skapa en säker bana stoppas med ett meddelande som namnger den inställning eller geometri som är felet, och lämnar aldrig en ofullständig bana. Se [Operationer](@/guide/operations/_index.md#generating).

**Överskärning.** Material som avverkas från detaljen där programmet skär in i modellen. Postprocessorn avvisar ett program med en överskärning, och Deviate visar var den finns. Se [Att tolka en vägran](@/guide/reference/refusals.md#common-post-refusals).

**Hållare.** Den verktygshållare som spänner fast fräsverktyget. En hållarprofil ritas i verktygsredigeraren eller hämtas från hållarbiblioteket, och en hållare som slår i detaljen flaggas som en varning på operationen. Guiden beskriver detta närmare i [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md#holders-and-profiles).

**Hållarkropp.** Hållarens kropp, avsnittet ovanför dess nos, som ritas på fliken Body i verktygsredigeraren. Den kontrolleras mot detaljen på samma sätt som resten av hållaren. Se [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Drivna verktyg.** Ett drivet verktyg i revolvern på en svarv eller en Mill-turn-maskin. När en verktygsbana anger C-vinklar för spindeln är det bearbetning med drivet verktyg: S-ordet driver det drivna verktyget, och arbetsstycket vrids endast med C. Se [Uppställningar](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` tillhandahåller CamCraft som en MCP-server, så att en AI-agent kan styra det utan grafiskt gränssnitt med samma ångringsbara kommandon som fönstret använder. Se [Postning](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** I CamCraft en svarv (ett multitasking-svarvcentrum) som även fräser med drivna verktyg, vanligtvis på en C-axel, så att den fräser och svarvar i en och samma uppställning. Mill-turning i gruppen Setup visar operationsgrupperna för både fräsning och svarvning. Den inbyggda maskinen är `millturn.mch` (Multitasking 5-axis). Samma ord används ibland om svarvning i en fräs, vilket är en annan uppställning: se det uppslagsordet. Se [Uppställningar](@/guide/set-up/setups.md#machines).

**Modell.** Ett importerat 3D-gallernät, en STEP-fil eller en SolidCraft-konstruktion (STL, OBJ, STEP, `.sc` eller `.solidcraft`) som beskriver detaljen. Importera den med **Model** i gruppen File. Se [Första körningen](@/guide/getting-started/first-run.md#a-first-toolpath).

**Originalfil.** Ett CAD-programs egen fil (`.f3d`, `.sldprt`), med sin redigerbara funktionshistorik. CamCraft öppnar den inte: exportera STEP, eller konvertera den med Dutchman. Se [Från modell till maskin](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operation.** Ett bearbetningssteg: ett verktyg, ett område att skära och hur det ska skäras, inställt på dess flikar Geometry, Heights, Passes, Lead in / Lead out, Feeds och (för några få typer) Machine. Se [Operationer](@/guide/operations/_index.md).

**Detalj.** Det fysiska stycke som bearbetas. Modellerna beskriver den, detaljämnet skärs till den och Deviate jämför det bearbetade detaljämnet med den. Se [Första körningen](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocessor.** Ett `.cps`-skript som gör om operationerna till NC-programmet för ett visst kontrollsystem. En uppställning väljer sin postprocessor på sidan Post, eller läser in en egen med **Load post (.cps)**. Se [Postning](@/guide/check-and-post/posting.md#post-processors).

**Reducerad noggrannhet.** En STEP-modell som importerats med ett grövre gallernät än importfunktionen utlovar. Modellsidan flaggar den, och programspärren vägrar att posta på utslag som den inte kan stå för förrän modellen har importerats på nytt med en högre stegbudget. Se [Första körningen](@/guide/getting-started/first-run.md#a-first-toolpath).

**Vägran.** CamCraft avböjer en åtgärd som det inte kan göra säker. En vägrad postning, ändring eller generering skriver ingenting och anger orsaken; det är inte en krasch. Se [Att tolka en vägran](@/guide/reference/refusals.md).

**Restmaterial.** Det material som ännu inte är bortskuret efter de tidigare operationerna, och som senare operationer och restbearbetning utgår från. **Frame rest** flyttar vyn till det värsta obearbetade stället. Se [Operationer](@/guide/operations/_index.md#checking).

**Uppställning.** Ett sätt att hålla detaljen i en maskin: dess detaljämne, nollpunktsförskjutning, maskin, postprocessor, fixturer, verktyg och operationer. Se [Uppställningar](@/guide/set-up/setups.md).

**Uppställningsblad.** En textsida för en uppställning som listar dess verktyg i bytesordning, med skärlängder, snabbmatningslängder och beräknad tid. **Export setup sheets…** skriver dem; postningen gör det inte. Se [Uppställningar](@/guide/set-up/setups.md#setup-sheets).

**Enkelblock.** Ett läge i styrsystemet som kör en rad och sedan väntar. Det är det säkra sättet att stega igenom ett nytt program. Se [Inkörning av program](@/guide/fundamentals/proving-out.md).

**Inaktuell.** En operation vars verktygsbana inte längre stämmer med sina indata: modellen, detaljämnet, verktyget, nollpunktsförskjutningen eller dess egna inställningar har ändrats efter att den genererades. En inaktuell operation förhindrar postning tills den har genererats på nytt. Se [Operationer](@/guide/operations/_index.md#generating).

**Skärdjup.** Skärdjupet per stick längs verktygsaxeln, en inställning på fliken Passes. Se [Operationer](@/guide/operations/_index.md#the-settings-tabs).

**Sidosteg.** Avståndet i sidled mellan intilliggande stick, en inställning på fliken Passes. Auto tillämpar kamhöjdslagen där operationstypen erbjuder det. Se [Operationer](@/guide/operations/_index.md#the-settings-tabs).

**Utstick.** Längden från verktygsspetsen till hållarens nosyta: den spårade delen plus skaftet, som visas på verktygets hållarprofil. Se [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md#holders-and-profiles).

**Detaljämne.** Det råa block som detaljen skärs ut ur: en låda, en cylinder eller en kopia av en modell, inställt med **Stock** i gruppen Setup. Verifiering och simulering skär i det. Se [Uppställningar](@/guide/set-up/setups.md).

**Bearbetningstillägg.** Material som lämnas kvar på detaljen för att en senare operation ska avverka det, inställt som **Stock to leave** på fliken Passes. Se [Operationer](@/guide/operations/_index.md#the-settings-tabs).

**Verktygsnummer.** Det `T`-nummer som ett program anropar (även kallat ficknummer). Det måste stämma med verktyget som sitter på den platsen i maskinen och med verktygets rad i styrsystemets verktygstabell. Se [Verktyg och verktygsbibliotek](@/guide/set-up/tools.md).

**Verktygsoffset.** Ett verktygs uppmätta längd (`H`) och radie (`D`), lagrade i styrsystemet under dess verktygsnummer. Se [Från modell till maskin](@/guide/model-to-machine.md#at-the-machine).

**Verktygsspindel.** Den spindel som roterar fräsverktyget, till skillnad från arbetsspindeln som bär chucken. S-värdet från en postprocessor för fräsning driver den. Se [Uppställningar](@/guide/set-up/setups.md#machines).

**Verktygsbana.** De fräsrörelser som en operation genererar och cachar på operationen. **Paths** visar alla cachade verktygsbanor på en gång. Se [Operationer](@/guide/operations/_index.md#generating).

**Svarvning i en fräs.** En fräs som används som svarv: detaljen roterar i fräsens spindel, svarvverktygen står på bordet och varje verktyg har sin egen nollpunktsförskjutning. Vissa verkstäder kallar även detta för "mill-turn", men det är inte CamCrafts typ Mill-turn (drivna verktyg i en svarv). CamCraft har ett läge för detaljen i spindeln för detta i en fräsuppställning, som endast ställs in via MCP. Spännhylsans nos och de intilliggande verktygen på bordet kontrolleras ännu inte för kollisioner: kontrollera själv de säkerhetsavstånden.

**Verifiera.** Kontrollen av hela programmet innan det skrivs: det simulerade detaljämnet har ingen överskärning, ingen rörelse slår i en fixtur och ingen rörelse överskrider en gräns som den monterade maskinen anger. Se [Postning](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Det arbetsstyckskoordinatsystem som programmet är skrivet i. Varje uppställning har ett eget, och postprocessorn betecknar det G54 till G59. Se [Uppställningar](@/guide/set-up/setups.md#work-offset).

**Nollpunktsförskjutning.** Placeringen av arbetsstyckskoordinatsystemet (WCS) på detaljämnet, inställd med **Origin** i gruppen Setup. Höjder som mäts från nollpunktsförskjutningen läser uppställningens offset. Se [Uppställningar](@/guide/set-up/setups.md#work-offset).

**Arbetsspindel.** Den spindel som bär chucken på en svarv eller en Mill-turn-maskin. Ett svarvningsavsnitt inleds på den, och ett konstant varvtal (G97) över uppställningens tillåtna chuckvarvtal avvisas i stället för att begränsas. Se [Uppställningar](@/guide/set-up/setups.md#machines).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
