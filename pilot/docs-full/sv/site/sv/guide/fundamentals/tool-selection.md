+++
title = "Verktygsval och räckvidd"
description = "Att välja det kortaste verktyget som når, och hur CamCraft kontrollerar räckvidd och verktygshållare."
weight = 2
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Principerna

**Det kortaste verktyget som når.** Ett verktygs styvhet minskar med kuben på dess ostödda längd. Använd det kortaste verktyget och det minsta utsticket (längden från verktygshållarens framsida till spetsen) som når den djupaste detaljen i geometrin med säkerhetsavstånd för verktygshållaren. Se [Styvhet](@/guide/fundamentals/rigidity.md).

**Diameter i förhållande till detaljen.** Ett verktyg kan inte skära ett innerhörn som är skarpare än verktygets egen radie, så den minsta inre hörnradien begränsar hur stort verktyg som kan användas för färdigbearbetning av det hörnet. Grovbearbetning kan göras med ett större verktyg; ett mindre rensar sedan upp det som blir kvar (restbearbetning, se [Strategi för verktygsbanor](@/guide/fundamentals/toolpath-strategy.md)). I en smal ficka måste verktyget också få plats i den smalaste bredden med utrymme att röra sig.

**Skäreggar och material.** Färre skäreggar lämnar mer plats för spån, vilket passar mjuka, kladdiga material och djupa spår. Fler skäreggar tillåter högre matning vid samma spånbelastning och ger en finare yta i hårdare material. Hårdmetall kan köras snabbare och är styvare än HSS men flisas lättare vid stötar.

**Säkerhetsavstånd för verktygshållaren.** Verktygshållaren är bredare än det skärande verktyget. När man når ned längs en vägg eller in i en ficka kan verktygshållaren eller skaftet slå i detaljen eller en klämma innan spetsen gör det.

## Vad CamCraft gör

Ett verktyg lagrar sin diameter, skärlängd, skaftets diameter och längd, verktygshållarens diameter och längd, antal skäreggar, eggmaterial och om det kan skära till centrum. En verktygshållare kan också vara en modellerad kropp, ett gallernät eller en ritad profil, och kontrollerna läser då av kroppen i stället för en enkel cylinder.

- **Räckvidden kontrolleras när banan genereras för borrning.** En borr får inte gå djupare in i materialet än dess användbara skärlängd, och dess verktygshållare måste gå fri från detaljämnet längs varje rörelse. Båda kontrollerna säger nej och anger vid namn vad det gäller, innan banan kan nå postprocessningen.
- **Räckviddsanmärkningar för fräsning** pekar ut en ficka, Adaptive, Offset eller 2D-kontur som skär djupare än verktygets skärlängd. Anmärkningen stoppar inte i sig postprocessningen; det avgörs av kollisionskontrollerna för skaft och verktygshållare.
- **Kollisioner kontrolleras på det simulerade programmet.** Simuleringen flaggar rörelser där skaftet eller verktygshållaren går genom material, där en rörelse kör verktyget genom en fixtur och där en snabbmatning går genom detaljämnet. De flaggade rörelserna markeras i vyporten, och ett flaggat program postprocessas inte. En rörelse avläses på höjden för var och en av sina punkter, även bågar och helixar: en helixformad återdragning eller ett gängfräsningsverktyg som stiger från botten av ett hål namnges där dess skaft eller verktygshållare passerar en vägg under väggens överkant, och en båge som går ned förbi en vägg först efter att den har gått fri från väggen namnges inte.
- **Maskinens verktygsgränser** (verktygslängd och diameter som magasinet tar emot) kontrolleras mot den monterade maskinen när den anger dem.

Det CamCraft inte har är en separat rapport om ”den minsta inre radien i den här detaljen jämfört med ditt verktyg”. Ett verktyg som är för stort för ett hörn lämnar helt enkelt kvar material där; **Deviate** visar det kvarlämnade materialet, och restbearbetning med ett mindre verktyg kan ta bort det.

Se [Operationer](@/guide/operations/_index.md) och [ordlistan](@/guide/reference/glossary.md) för termer om verktygshållare och utstick.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
