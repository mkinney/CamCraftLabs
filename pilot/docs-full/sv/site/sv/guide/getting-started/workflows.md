+++
title = "Vanliga arbetsflöden"
description = "Recept för olika uppgifter, från planskärning av ett block till ny postning för en annan maskin."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Korta instruktionsrecept, ett per uppgift. De är ingen referens: varje recept länkar till sidan som förklarar skärmen på djupet. Varje recept slutar på samma sätt: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** och sedan {{ <icon name="act-post" /> }} **Post**, som vägrar och nämner problemet vid namn om något är osäkert (se [Att läsa en vägran](@/guide/reference/refusals.md)). En godkänd postning är ingen garanti; läs programmet och torrkör det ([Postning](@/guide/check-and-post/posting.md)).

Recepten använder en exempeldetalj: `testdata/models/Milling-test.step` i kodförrådet, en liten STEP-modell. Vilken egen STEP-detalj som helst fungerar på samma sätt.

Alla recept börjar på samma sätt: {{ <icon name="folder-open" /> }} **Model** för att importera detaljen, {{ <icon name="tree-stock" /> }} **Stock** för att beskriva blocket, {{ <icon name="tree-wcs" /> }} **Origin** för att placera nollpunktsförskjutningen och {{ <icon name="tools" /> }} **Tools** > **New tool…** för att skapa fräsarna ([Första körningen](@/guide/getting-started/first-run.md)).

## Planfräsning av detaljämnets ovansida

1. På sidan **Stock** väljer du Box och använder **Fit to Models** så att blocket täcker detaljen. Fit to Models tillämpar först detaljämnets axel, form, placering och vridning som du har angett som utkast på sidan, så du behöver inte klicka på Apply före. Varje sida på boxen har sin egen arbetsmån: ge ovansidan det extra material som du vill ta bort med planfräsning.
2. Skapa en plan fräs eller en fräs för planfräsning under **Tools** > **New tool…**, större än den stickbredd du vill ha.
3. Lägg till **Face** på fliken **2D**. Den skär från detaljämnets ovansida ned till detaljens ovansida, i steg om 0.5 mm. För att ändra detta använder du **Cut Z** och, under **Levels**, **Stepdown** på **Heights**. På **Passes** ställer du in **Stepover (Y spacing)**.
4. Klicka på **Generate** och sedan på **Simulate**: verktyget måste bearbeta bort allt på detaljämnets hela ovansida. **Deviate** visar eventuellt kvarvarande material.

Mer: [Operationer](@/guide/operations/_index.md).

## Bearbeta ett block fyrkantigt i två uppställningar

1. Ställ upp den första sidan enligt ovan: **Face** och sedan **Contour** runt utsidan, så att det material du vill behålla till det sista sticket lämnas kvar.
2. Setup > **Setups** > **New setup**, med **Carry stock and WCS over** förbockat. Den nya uppställningen utgår från en kopia av den förstas detaljämne och nollpunktsförskjutning.
3. Placera om detaljämnet och nollpunktsförskjutningen så att de beskriver det vända blocket (uppställningens Settings-sida har uppriktningen, inklusive vändningar som **Flip over X**).
4. På den nya uppställningens Settings-sida anger du som källa för detaljämnet det som den första uppställningen lämnar efter sig, så att verifieringen ser det planfrästa och profilerade blocket.
5. Lägg till **Face** ned till den slutliga tjockleken. **Generate**, **Simulate**.
6. **Post** skriver programmet för varje uppställning. CamCraft vägrar ett överfört detaljämne som det inte kan verifiera, till exempel mellan uppställningar på olika maskiner.

Mer: [Uppställningar](@/guide/set-up/setups.md).

## Fickfräsning och konturfräsning av en 2D-detalj

1. Importera STEP-modellen och ställ in detaljämnet enligt ovan.
2. Lägg till **Pocket** på fliken **2D**. På **Geometry** väljer du fickans bottenyta eller dess slinga i vyporten (ett klick väljer hela ytan).
3. På **Heights** ställer du in **Bottom Z** vid fickans botten och ställer in **Stepdown** under **Levels**. På **Passes** ställer du in **Stepover** och **Stock to leave** så att grovbearbetningen lämnar material för ett färdigbearbetningsstick.
4. Klicka på **Generate**. Lägg till en andra **Pocket** eller en **Contour** på samma geometri med **Stock to leave** satt till noll för färdigbearbetningssticket, och **Contour** runt utsidan på samma sätt. För färdigbearbetning av en vägg med ett enda verktyg kan du också slå på **Finish in this operation** i **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** och **Spring passes**) i stället för att lägga till en andra operation; behåll separata operationer för grovbearbetning och färdigbearbetning när du behöver ett annat verktyg, en annan inkörningsstrategi eller ett separat färdigbearbetningsstick med **Pocket**.
5. **Simulate** och **Deviate**; knapparna **Frame gouge** och **Frame rest** tar vyn till de värsta ställena.

## Borra ett hålmönster och gänga det med gängtapp

1. Lägg till **Drill** på fliken **Drill**. Klicka på **Detect holes** för att hitta hålen i modellen, eller välj hålen själv: klicka på **Pick holes** på fliken Geometry, klicka sedan på ett håls vägg eller runda kant i vyn för att lägga till det, och klicka på ett hål som redan finns med i listan för att ta bort det. Varje val är ett ångra-steg. Klicken fungerar i standardmarkeringsläget Models, och det andra klicket i en dubbelklickning tar inte bort hålet igen. Klicka på **Stop picking holes** när du är klar. Operationerna för urborrning (Bore) och gänga (Thread) har samma knapp; över MCP gör `add_picked_hole` och `remove_picked_hole` detsamma.
2. Välj cykel (**Cycle**): centrumborrning, borrning, stickborrning, djuphålsborrning eller gängning med gängtapp. För stickborrning ställer du in **Peck depth**.
3. Lägg till en operation per verktyg: först en punktborr, sedan borren och sedan en gängtapp (eller en **Thread**-operation på fliken **2D** för gängfräsning).
4. Kör **Generate** för var och en, sedan **Simulate** och **Post**. Styv gängning kräver en maskin som anger att den stöder det; en maskin utan det stödet avvisas, och meddelandet namnger maskinen.

## Fasa och avgrada kanter

1. Lägg till **Chamfer** på fliken **2D** för kanter som du väljer, eller **Deburr** på fliken **3D** för att bryta alla kanter.
2. Använd ett fasverktyg eller en liten kulfräs; ställ in dess storlek under **Tools**.
3. Kör **Generate** och sedan **Deviate** för att kontrollera kantbrytningen mot modellen.

## 3D-grovbearbetning och färdigbearbetning av en yta

1. Lägg till **Adaptive** på fliken **2D** eller en strategi för 3D-grovbearbetning under **3D Pocket**, med **Stock to leave** under **Passes** för färdigbearbetningen.
2. Lägg till **3D Finish** och välj en strategi (parallel, scallop, waterline, pencil och andra). Använd en kulfräs.
3. För restbearbetning använder du inställningen **Rest roughing** i grovbearbetningen, så att den bearbetar det som den tidigare operationen lämnade kvar.
4. Kör **Generate** för var och en, sedan **Simulate** och **Deviate**: leta först efter överskärning och därefter efter restmaterial.

## Svarva en enkel detalj i en svarv

1. Klicka på knappen för maskinläge bredvid flikarna i menyfliksområdet och välj **Turning**. Menyfliksområdet innehåller nu fliken **Turn**.
2. Ställ in detaljämnet som en cylinder och arbetsoffset vid chucken eller ändytan.
3. Lägg till **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** och **Part**, i den ordningen, var och en med sitt eget verktyg.
4. Kör **Generate** för var och en i ordning, sedan **Simulate** och därefter **Post** med postprocessorn Fanuc Lathe.

## Skära en detalj ur plåt eller skiva

På en router: följ den fullständiga genomgången i [Din första detalj i en router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, hörnet `G54`, `Drill`, `2D Pocket` och `2D Contour` med hållflikar — **Tab count**, **Tab width** och **Tab height** under **Passes** — samt anteckningar om RichAuto DSP A11 för routern i verkstaden).

På ett plasmabord: klicka på knappen för maskinläge och välj **Plasma cutting**, lägg till en **Plasma Profile** och ställ in **Compensation** och **Direction** på dess sida. Skapa brännarverktyget med **Kerf width**; **Pierce height** finns på operationens sida.

Kör **Simulate** och **Post** som vanligt.

## Postprocessa ett jobb på nytt för en annan maskin

1. Öppna uppställningens sida **Machine** och välj **Load machine (.mch)**, eller välj en annan maskin, och välj sedan dess postprocessor på sidan **Post**.
2. Generera om de inaktuella operationerna (**Regenerate all stale**, eller **Generate** för var och en).
3. Kör **Post**. Läs vad som avvisas: ett avslag på grund av en maskingräns namnger axeln eller inställningen och gränsen. Rätta uppställningen, inte gränsen.

## Använda verktygsbiblioteket

**Tools** kan exportera ett verktygsbibliotek (**Export library…**) och **Import library…** läser in det igen, så att verktygen kan återanvändas i olika jobb.

## Spara ett panelupplägg

Öppna **View > Panels > Panel setups...** när du har ordnat panelerna. Ange ett namn och välj **Save current setup**. Välj **Load** bredvid ett sparat upplägg för att återställa det, eller **Delete** för att ta bort det. **Reset layout** går tillbaka till standardupplägget.

Det sparade upplägget behåller öppna paneler, delningsstorlekar, flikordning, aktiva flikar, hopfällda paneler och positioner för flytande fönster.

Du behöver inte något sparat upplägg för att panelerna ska stanna där du placerat dem. När CamCraft stängs sparar programmet upplägget som det ser ut i det ögonblicket, och nästa start öppnar med det: en Properties-panel som du har flyttat till vänster, under Browser, finns kvar där. **Open with the panels as they were at the last close** är aktiverat som standard. Stäng av det för att starta med standardlayouten. En återställning (**Reset layout**, eller **Reset to default** i det här fönstret) innan du stänger ger standardlayouten vid nästa start. Om upplägget från den senaste stängningen inte kan läsas används det upplägg som du senast sparade eller läste in, annars standardlayouten, och statusraden anger varför.

Panelupplägg är programinställningar i `panel-setups.json`, skilda från projektet. När ett upplägg läses in ändras vyns tillstånd, och det läggs inte till i ångrahistoriken.

## Ännu inte

Import av ett verktygsbibliotek från ett annat system och ett maskinläge för router (hållflikar fungerar i dag på en kontur för fräs) beskrivs inte här, eftersom de ännu inte finns på `main`.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
