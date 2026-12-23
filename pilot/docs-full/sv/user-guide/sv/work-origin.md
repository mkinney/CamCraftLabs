> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Var arbetsorigot är, och hur du ändrar det

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Varje uppställning har ett arbetsorigo (arbetsstyckskoordinatsystem). Det är den punkt som programmet kallar X0 Y0 Z0, och den punkt du tar noll mot på maskinen. Om maskinens nollpunkt och CamCrafts origo inte är samma punkt, skär programmet på fel ställe, till exempel i tomskär ovanför detaljen. Kontrollera det före den första skärningen.

## Var CamCraft säger att origo är

- **Sidan för arbetsstyckskoordinatsystemet** (klicka på uppställningens **WCS**-rad i bläddraren). Raden under rubriken säger med ord var origo ligger, till exempel `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Uppställningsbladet** har samma ord på sin `origin:`-rad, under arbetsstyckskoordinatsystemets tal.
- **Vyporten** ritar origo som arbetsstyckskoordinatsystemets axeltriad.

Orden anger origo i förhållande till detaljämneslådan, eller i förhållande till modellens yttergränser när det inte finns något detaljämne. Vänster och höger går längs X, fram och bak längs Y (du står framtill, vid -Y), och nederkant och överkant längs Z. Ett origo som inte ligger på ett hörn, mitten av en kant eller lådans mitt anges i stället som avstånd från lådans vänstra sida, framsida och ovansida.

Orden benämner alltid detaljämnet så som det sitter på maskinbordet, sett från maskinens framsida. Det gäller en uppställning vars detalj är inriktad eller omspänd (vänd eller vriden), och med ett vridet arbetsorigo: detaljämneslådan placeras på bordet, och vridning av origo ändrar programmets axlar, inte hörnet som nollpunkten ligger på.

Origot för en ny uppställning ligger i världsorigo tills du placerar det.

## Hur du ändrar det

På sidan för arbetsstyckskoordinatsystemet, antingen:

- klicka på en av de nio **Anchor on**-punkterna (efter att du valt dess Z-nivå), vilket placerar origo genast; eller
- skriv **X / Y / Z origin** och vinklarna för origo, och klicka sedan på **Set origin** vid foten av sidan, bredvid **Close**. Knappen är gråmarkerad medan inget inskrivet väntar på att tillämpas.

Medan inskrivna värden ännu inte är tillämpade, visar sidfoten **Origin not applied**. Att stänga sidan tillämpar dem inte. Kvartsvarven och **Level** tillämpas genast.

Rullgardinsmenyn för arbetsoffset (G54-G59) under sidan väljer bara det ord som postprocessorn skriver. Den flyttar inte origo.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
