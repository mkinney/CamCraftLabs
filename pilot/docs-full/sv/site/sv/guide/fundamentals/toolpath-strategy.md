+++
title = "Strategi för verktygsbanor"
description = "Adaptiv och konventionell grovbearbetning, medfräsning och motfräsning, strategier för färdigbearbetning samt restbearbetning."
weight = 3
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Principerna

**Konventionell grovbearbetning** rensar en ficka i offsetringar eller ett rastermönster. I hörn och när en ring sluts går verktyget plötsligt in i mer material, så att belastningen får en topp. Matning och djup måste ställas in efter den värsta punkten.

**Adaptiv grovbearbetning (konstant ingrepp)** formar banan så att verktygets ingrepp håller sig nära en inställd gräns överallt, med bågar i stället för skarpa svängar. Eftersom belastningen är jämn tillåter den ett djupare axiellt skär och en högre matning, och den sprider slitaget längs hela skärlängden.

**Medfräsning jämfört med motfräsning.** Vid medfräsning roterar verktyget med matningen i kontaktpunkten: spånet börjar tjockt och slutar tunt. Det ger vanligtvis en bättre ytfinhet och mindre gnidning, och drar in verktyget i skärningen, så det kräver en maskin utan glapp. Motfräsning börjar tunt och slutar tjockt, och trycker bort verktyget. Grovbearbetning av ett hårt glödskal på ytan talar ibland för motfräsning. Medfräsning är det vanliga standardvalet.

**Val av strategi för färdigbearbetning efter yta.** Branta väggar passar för stick som följer konstanta Z-nivåer (waterline). Flacka och plana områden passar för stick som följer ytan i ett rastermönster, eftersom avståndet mellan sticken i en waterline-bearbetning växer när ytan blir flackare. Bottnar passar för ett enda plant stick. De flesta 3D-detaljer behöver båda: dela upp efter lutning, så att varje strategi skär de ytor den är bra på.

**Restbearbetning.** Efter ett stort verktyg blir material kvar i hörn och smala områden. En senare operation med ett mindre verktyg kan begränsas till just de områdena i stället för att skära om allt.

## Vad CamCraft gör

- **Adaptive** är en operationstyp (2D). Dess **Method** väljer **Spiral** eller **Trochoidal**, med **Optimal load** och **Stock to leave** på fliken Passes. Metoden Trochoidal har också **Max engagement**, **Loop width** och **Return** (**Auto**, **Microlift** eller **Retract**). **Forward step** hör till den separata operationen Trochoidal Slot. 3D-fickan har också en adaptiv strategi per nivå.
- **Climb milling** är en kryssruta på fliken Feeds för fräsningstyperna.
- **3D Finish** erbjuder Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph och Flow. **Steep and shallow** delar upp ytan efter lutning, med en inställning för varje sida.
- **Rest roughing** är en kryssruta för 3D-fickan: en avslutande stege av nivåer skär bort det som nivåerna lämnar kvar. Mellan uppställningar kan detaljämnet föras över från föregående uppställning så att senare kontroller ser vad den tidigare lämnade.
- Färdigbearbetning med Pencil följer de konkava hörn som en större referenskula lämnar kvar.

Den fullständiga listan över typer och deras inställningar finns på sidan [Operationer](@/guide/operations/_index.md); ordningen mellan dem tas upp i [Operationernas ordningsföljd](@/guide/check-and-post/order-of-operations.md).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
