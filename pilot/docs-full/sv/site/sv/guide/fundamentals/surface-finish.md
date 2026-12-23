+++
title = "Ytans finhet och tolerans"
description = "Sidosteg och kamhöjd, arbetsmån för färdigbearbetning, toleransinställningar och att hålla mått mellan uppställningar."
weight = 6
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Principerna

**Kamhöjd.** Ett verktyg med kulformad eller rundad nos som stegar över en krökt yta lämnar en kam mellan sticken. För en kula med radien `R` och ett sidosteg `s` är kamhöjden `h = R - sqrt(R^2 - (s/2)^2)`, ungefär `s^2 / (8R)`. För att nå en viss höjd ska sidosteget vara ungefär `sqrt(8 R h)`. Halveras sidosteget minskar kammen till en fjärdedel, till priset av dubbelt så lång skärtid. På en plan botten med en plan ändfräs lämnar sidosteget ingen kam, men sticken måste ändå överlappa.

**Arbetsmån för färdigbearbetning.** Lämna ett litet, jämnt skikt för färdigbearbetningssticket och skär det med en lätt, konstant belastning. Med för lite skaver färdigbearbetningsverktyget på en ojämn grovbearbetning; med för mycket böjs det ut.

**Toleransen på modellen jämfört med verktygsbanan.** Modellen har måttoleranser (det som ritningen tillåter). Verktygsbanan har en egen tolerans: det största felet som uppstår när kurvor approximeras med korta rörelser. Håll verktygsbanans tolerans väl inom detaljens tolerans, till exempel en bråkdel av den. Ett snävare värde ger större program och långsammare rörelser i maskinen.

**Hålla tolerans mellan uppställningar.** Varje ny fastspänning lägger till ett positionsfel. Geometriska element på detaljen som måste ha ett snävt inbördes förhållande skärs helst i samma uppställning, eller positioneras från en gemensam referenspunkt, till exempel ett urborrat hål eller en bearbetad yta.

## Vad CamCraft gör

- **Cusp height** är en inställning i operationerna för fräsning. I 3D-typerna för färdigbearbetning är den budgeten för färdigbearbetningen: linjer och nivåer fördelas utifrån den, så att kammen blir ungefär lika hög som det inställda värdet (något högre vid ett grovt värde). Där sidosteget är **Auto** beräknar CamCraft det från kamhöjden och verktyget enligt kamhöjdsformeln; ett angivet sidosteg har företräde.
- **Chord tolerance** finns för de 3D-mönster för färdigbearbetning som erbjuder anpassade linjer och bågar. Den begränsar kordafelet när dessa rörelser följer modellen. **Auto** använder en fjärdedel av kamhöjden. Detta styr approximationen av kurvor, skilt från kamhöjden mellan sticken.
- **En kamkontroll** vid 3D-färdigbearbetningen rapporterar en kam som sticker ut utanför toleransen. Den visas och namnges på operationen, men den är en kvalitetsanmärkning och stoppar aldrig postprocessningen (den är varken en inskärning i detaljen eller en kollision).
- **Stock to leave** är arbetsmånen för färdigbearbetningen.
- **Setups** för med sig detaljämnet och arbetsoffseten mellan uppställningarna (**Carry stock and WCS over**), och en senare uppställning kan se det material som en tidigare har lämnat. Se [Uppställningar](@/guide/set-up/setups.md).

CamCraft läser inte toleranser från modellen och kontrollerar inte ett programmerat mått mot en ritning. Programmet är en bana mot modellens geometri; om detaljen uppfyller ritningen avgörs genom att mäta den. Uppställningens noggrannhet vid omspänningar beror på dina fastspänningsdon och din inmätning (touch-off), inte på något som CamCraft kan verifiera.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
