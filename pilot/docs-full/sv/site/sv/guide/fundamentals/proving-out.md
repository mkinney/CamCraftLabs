+++
title = "Provköra ett program"
description = "Simulering, verifiering och vad dess avvisningar betyder, torrkörning, körning block för block och kontroll av den första detaljen."
weight = 7
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Principerna

Ett program är ett påstående om att en bana är säker och tar bort rätt material. Bevisa det i etapper, där varje etapp är billigare än en krasch:

1. **Simulate** hur detaljämnet skärs och jämför resultatet med modellen.
2. **Torrkörning** i maskinen med spindeln avstängd och verktyget väl ovanför detaljen (till exempel med höjd Z-offset), medan du följer hela banan och letar efter något oväntat.
3. **Kör block för block** under de första skären: en rad i taget, med nedvriden override för matning och snabbmatning, en hand på stoppknappen och blicken på återstående sträcka.
4. **Första detaljen.** Skär en detalj, mät den och kör serien först därefter.

Programvaran kontrollerar de uppgifter om modell, detaljämne, verktyg och maskin som den har fått. Den kan inte se en klämma som du glömt att ange eller en felaktig verktygslängd.

## Vad CamCraft gör

- **Simulate** spelar upp programmet mot detaljämnet. **Deviate** färgar där material finns kvar eller där programmet skar in i detaljen, och **Frame rest** och **Frame gouge** går till det värsta stället för vardera. **Paths** visar de cachade verktygsbanorna tillsammans.
- **Verify** körs vid **Post**. Programmet skrivs bara när varje operation är genererad och aktuell, ingen har en blockerande varning och hela programmet klarar kontrollen: ingen urgröpning i detaljen, ingen rörelse träffar en fixtur, ingen snabbmatning går genom detaljämnet och ingen rörelse överskrider en gräns som den monterade maskinen anger. Se [Postprocessning](@/guide/check-and-post/posting.md).
- **Vad en avvisning betyder.** Meddelandet anger operationen och problemet. En avvisning för urgröpning betyder att det simulerade verktyget tog bort material från modellen; en avvisning för en varning anger de flaggade rörelserna, som är markerade i visningsfönstret. Tabellen över vanliga meddelanden finns i [Tolka en avvisning](@/guide/reference/refusals.md) och [Felsökning](@/guide/reference/troubleshooting.md).
- **Varför neka i stället för att varna.** En varning i en dialogruta klickas bort och programmet postas ändå. Där utdata kan köra verktyget in i detaljen eller en fixtur skriver CamCraft ingenting och lämnar en befintlig fil orörd. Rådgivande anmärkningar visas vid operationen utan att stoppa postningen. Exempel är kamkvalitet, sondens söksträcka, skärdelens räckvidd, val av inkörning och ingrepp. Läs dessa anmärkningar före bearbetningen; en anmärkning ersätter inte kollisionskontrollerna.
- **"Not judged" (inte bedömd) är inte "fine" (bra).** En sökning efter dolt material som når sin budgetgräns rapporteras som inte bedömd och stoppar postningen. Den räknas aldrig som att inget material återstår. Om programmets simulering av detaljämnet inte kan slutföras rapporterar den orsaken. Postningen kan fortsätta endast när de aktuella operationskontrollerna täcker programmet och de övriga obligatoriska kontrollerna är godkända; annars nekas den. I läget Envelope kontrolleras ett rakt, upprätt skär med en plan ändfräs eller en hörnradiefräs mot modellens solid med avseende på inskärningar; varje bågformat eller lutat skär med dessa verktyg underkänns för säkerhets skull som en inskärning. För en 3D Finish Waterline med dessa fräsar mäter Envelope sedan det återstående materialet: stegmärken mellan nivåerna visas som en anmärkning om kammar, och material i ett hörn som är snävare än fräsen namnges (MCP-typ `rest_unformed`) och stoppar postningen. För alla andra skär med plan fräs eller hörnradiefräs mäter Envelope inte återstående material. När den upprätta geometrikontrollen är klar rapporterar den `flat or bull-nose rest unmeasured from move <n>` (MCP-typ `rest_unjudged`) och stoppar postningen i stället för att behandla det återstående materialet som obefintligt. Ett bågformat eller lutat skär som inte kan bedömas rapporterar i stället en inskärning, utan denna varning om restmaterial. (3D Finish tar en plan ändfräs eller hörnradiefräs endast i sitt Waterline-mönster; de andra Envelope-operationerna för fräsning kräver fortfarande fullradiefräsar.)
- **Material som en fullradiefräs inte når.** Vid ett upprätt stick med fullradiefräs kan material vara dolt under detaljens eget material, till exempel en sluten tvärgående urborrning eller en motsläppning, som fräsen inte kan nå i något läge uppifrån utan att skära i detaljen ovanför. Sådant material namnges med djup och plats (MCP-typ `beyond_reach`) och stoppar inte postningen: en annan uppställning eller en motsläppningsfräs måste skära bort det. Vid ett lutat stick förblir det materialet stickets återstående material och stoppar postningen; på en fullradiefräs med hals slutar räckvidden vid halsen, så material under ett tak som halsen skulle kunna gå in under stoppar också postningen.
- **Uppställningsblad** listar verktygen för varje uppställning i bytesordning, med beräknad tid, för operatören.

En grön spärr är ingen garanti. Gör torrkörningen, körningen block för block och förstadetaljskontrollen enligt ovan för varje nytt program.

## Simulering av detaljämnet i CamCraft

Dessa punkter beskriver vad simuleringen av detaljämnet gör i den här versionen:

- När raden Stock för den aktiva uppställningen är dold i Browser visar raden under simuleringens uppspelningskontroller: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (Detaljämnet är dolt, så materialavverkningen visas inte. Visa raden Stock i Browser för att se den.)
- När programmet har mer än en uppställning visar simuleringen det obearbetade detaljämnet. Detta är endast för visning. Uppspelningskortet visar "Uncut stock shown (display only)" (obearbetat detaljämne visas, endast för visning), och raden ovanför vyn anger vilket detaljämne operationerna använder, till exempel "the operations of Setup2 use what Setup1 leaves behind" (operationerna i den andra uppställningen använder det som den första lämnar kvar). Inställningssidan för en sådan uppställning anger det också.
- Fältmotorn skär långa stick och djupa instick med ett brett verktyg i delar. En kort rörelse med ett brett verktyg skär också. Tidigare nekade fältmotorn rörelser som kolumnmotorn skar.
- En sida på detaljämnet som är några få flyttalssteg längre än ett helt antal celler får ingen extra kolumn, skiva eller bedömningscell.
- En skuren botten som ligger på samplingsgittret blir till ett gallernät som bildar en giltig sluten solid med marching tetrahedra, även när dess samplingar ger mycket små värden med båda tecknen.
- Kontrollen av slutna gallernät underkänner en kant på fyra eller fler facetter, inte bara ett udda antal. Ett sådant gallernät återgår till marching tetrahedra.
- Exporten av detaljämnet skriver ett bearbetat detaljämnes gallernät som en sluten solid, även där dess hörn ligger närmare varandra än STL-filens flyttalsprecision. Den svetsar ihop och kontrollerar de hörn som sammanfaller i filen innan den skriver.
- En vertikal snabbmatning vid fräsning som korsar den färdiga detaljen blockeras. Äldre cachedata för färdigbearbetning måste genereras på nytt.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
