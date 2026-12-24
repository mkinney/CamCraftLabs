+++
title = "Styvhet, vibrationer och utböjning"
description = "Varför långa verktyg, tunna väggar och ostyva uppställningar skär dåligt, och vad du ska ändra."
weight = 4
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Principerna

**Verktygslängd mot diameter.** Ett verktyg böjs som en konsolbalk: utböjningen ökar med kuben på utsticket och minskar med fjärde potensen av diametern. Med ett utstick över ungefär fyra gånger diametern behöver verktyget lättare skär, och över ungefär sex gånger behöver det mycket lättare skär. Ett utböjt verktyg skär en konisk vägg, så att detaljen blir bredare nedtill än upptill.

**Tunna väggar och bottnar.** En tunn vägg ger efter för verktyget, fjädrar tillbaka och skärs sedan igen, vilket ger vibrationer, dålig måttnoggrannhet och en grov yta. En tunn botten gör på samma sätt under axiell belastning.

**Lämna material för styvhetens skull, och gör färdigbearbetningen sist.** Gör grovbearbetningen medan detaljen fortfarande är ett tjockt, styvt block. Lämna en arbetsmån för färdigbearbetning, och skär de tunna partierna till mått i ett sista lätt stick, helst i flera grunda stick så att väggen stöds av obearbetat material under verktyget.

**Detaljens rörelse.** Skärningen frigör spänningar i materialet, och fastspänningen kan deformera en tunn detalj. Vanliga sätt att låta den sätta sig är att göra grovbearbetningen på båda sidor före färdigbearbetningen av någon av dem, och att lossa och spänna fast lätt igen före ett sista stick.

**När det vibrerar.** Vibrationerna är självalstrade: märken med jämnt avstånd och en vågig yta. Ändra en sak i taget: minska det radiella ingreppet, korta utsticket, kontrollera fastspänningsdonen och ändra sedan spindelvarvtalet lite uppåt eller nedåt (det varvtal som undviker en resonans hittar man genom att prova). Lägre matning vid samma varvtal gör det oftast värre eftersom spånet blir för tunt.

## Vad CamCraft gör

- **Stock to leave** på fliken Passes är arbetsmånen för färdigbearbetning: grovbearbetningen stannar det måttet utanför modellen, och en senare operation gör färdigbearbetningen. Lägg färdigbearbetningen sist; se [Operationernas ordningsföljd](@/guide/check-and-post/order-of-operations.md).
- **Konturflikar** (antal flikar, bredd och höjd) håller en profilbearbetad detalj kvar i detaljämnet medan dess kontur skärs.
- **Sidosteg, skärdjup och ingrepp** anges per operation, så ett lätt färdigbearbetningsstick på en tunn vägg är en separat operation med egna inställningar.
- **Verktygshållare och utstick** lagras på verktyget, och kollisioner med dem kontrolleras ([Verktygsval](@/guide/fundamentals/tool-selection.md)).
- **Workholding** och fixturer hör till uppställningen, och kollisioner med fixturer kontrolleras; se [Fastspänningsdon](@/guide/set-up/workholding.md).

CamCraft modellerar inte verktygsutböjning, eftergivlighet hos detaljen eller vibrationer. Programmet kan inte varna dig för att en vägg är för tunn eller ett verktyg för långt för ett skär. Den bedömningen, och kontrollen av första skäret, är ditt ansvar.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
