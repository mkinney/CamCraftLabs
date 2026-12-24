+++
title = "Operationernas ordning"
description = "Hur du ordnar följden på ett jobbs operationer och hur CamCraft hjälper dig att kontrollera ordningen."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Ordningen i ett program är ett bearbetningsbeslut, och det är en av de viktigaste färdigheterna inom CAM. Samma operationer i en annan ordning kan skära snabbare, hålla fast bättre, lämna en finare färdigbearbetning eller bryta ett verktyg. CamCraft postprocessar operationerna i den ordning bläddraren visar dem, så den ordning du väljer är den ordning maskinen kör.

## Principer och varför

- **Planskär först.** Planskärning ger en plan referensnivå och ett känt Z. Varje djup därefter mäts från en yta som du har skurit, inte från en grov sågskärning.
- **Grovbearbetning före färdigbearbetning.** Grovbearbetningen tar bort det mesta av materialet och lämnar en jämn arbetsmån. Sticket för färdigbearbetning skär sedan med en lätt, konstant belastning, vilket håller utböjningen och verktygets slitage jämna och ytan enhetlig.
- **Tunga skär medan detaljen är styv.** Avverka huvuddelen medan detaljämnet fortfarande är ett massivt block. Tunna väggar, höga förstärkningsribbor och små knastar tas sist, eftersom de när de väl står fritt böjer sig, vibrerar och kan flytta sig under skäret.
- **Stora verktyg först, sedan små verktyg för det som de lämnat kvar.** En stor fräs rensar snabbt men kommer inte in i trånga hörn. En mindre rensar sedan bara upp det som återstår, så den tillbringar lite tid i skär och får mindre slitage.
- **Hål i steg.** Punktborra eller centrumborra först så att borren börjar rätt, borra sedan och därefter brotscha, gör urborrning, gänga med gängtapp eller använd gängfräsning. Om du ska borra före eller efter en ficka på samma ställe beror på spånevakueringen och på genombrottet: borrar du först får fickfräsen ett starthål, borrar du efteråt möter borren en plan botten i stället för en avbruten.
- **Fasar och avgradning sist.** Bryt en kant först när ytorna som bildar den är färdiga, annars lämnar nästa stick en ny grad eller tar bort fasen.
- **Verktygsbyten mot gruppering efter geometrielement.** Att göra alla operationer för ett verktyg i följd sparar verktygsbyten. Att göra alla operationer för ett geometrielement i följd kan spara omplaceringar och håller elementets grovbearbetning och färdigbearbetning nära varandra i tid. Ingetdera vinner alltid: föredra färre byten, om inte detaljen flyttar sig eller svalnar mellan de stick som måste stämma överens.
- **Gruppera efter uppställning.** Gör i den första uppställningen allt som den andra behöver för att hålla och positionera detaljen: en ren yta som referensnivå, en rätvinklig kant, en urborrning för positionering. Se [Uppställningar](@/guide/set-up/setups.md).
- **Svarvning.** Planskär änden, grovbearbeta utsidan, färdigbearbeta utsidan, svarva spår, gänga och kapa sedan av detaljen. Gör invändig bearbetning (borrning och urborrning) innan detaljen försvagas av djupa spår eller ett långt utstick.
- **Fleraxligt.** Gruppera de stick som har samma vinkel för lutningsbar axel eller indexeringsvinkel, och ordna indexeringarna så att rotationsaxeln rör sig så lite som möjligt.

Det här är vanor, inte lagar. En tunn, lång detalj kan vara bättre att färdigbearbeta mitt i programmet för att den ska förbli styv, och ett mjukt material kanske inte behöver någon separat färdigbearbetning alls. Välj efter den detalj du har framför dig.

## Hur CamCraft stöder ordningen

### Ändra ordningen

Dra en operation i bläddraren för att flytta den, eller anropa MCP-verktyget `reorder_operation` för att flytta en före eller efter en annan operation i samma uppställning. Båda kör samma kommando, som kan ångras, så en enda ångring återställer flytten. Att flytta en operation till en annan uppställning avvisas: operationen tillhör en uppställning, så skapa den där i stället.

Ordningen sparas med projektet och är den enda programordningen. Postprocessningen läser den, och det gör även simuleringen och restmaterialet, så det du ser i bläddraren är det som postprocessas och simuleras. Se [Postprocessning](@/guide/check-and-post/posting.md).

### Senare operationer ser de tidigare

För själva operationstyperna, se [Operationer](@/guide/operations/_index.md).

CamCraft skär detaljämnet framåt i programordning, så en operation ser det material som de tidigare har lämnat:

- **3D Pocket** har alternativet **Rest roughing**: en avslutande stege som skär det som nivåsticken har lämnat kvar, med halva steget.
- Kontrollerna av räckvidd och verktygshållare för **Drill** läser den yta som uppställningens tidigare operationer lämnar. Borrning efter en ficka bedöms mot fickans botten, inte mot detaljämnets ursprungliga ovansida.
- En ny uppställning kan ta sitt detaljämne från det som uppställningen före den lämnar kvar, så att verifieringen, restbearbetningen och fixturkontrollerna i den uppställningen ser den bearbetade detaljen. Se [Föra över detaljämnet till nästa uppställning](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Därför kan en flytt av en operation ändra vad en annan gör. Efter en ändrad ordning ska du återskapa operationerna efter den och kontrollera resultatet.

### Avvisningar som beror på ordningen

CamCraft avvisar hellre än att skära ett dåligt program (se [Läsa en avvisning](@/guide/reference/refusals.md)). Vissa avvisningar följer av ordningen, eftersom de bedömer verktyget mot det material som finns kvar vid den punkten:

- En borr vars spårlängd inte når hålets botten avvisas med ett meddelande som "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (verktyg ... skärdelen når ... mm – bortom det matas skaftet in i obearbetat material (en kollision)). Eftersom kontrollen läser de tidigare operationernas detaljämne kan avvisningen försvinna om borren flyttas till efter en ficka som har sänkt ytan, och komma tillbaka om den flyttas till före fickan.
- Ett skaft eller en verktygshållare som står i fria luften, eftersom en tidigare operation i uppställningen har rensat bort materialet där, underkänns inte. CamCraft läser om varje underkännande av skaft eller verktygshållare mot det som de tidigare operationerna har lämnat kvar, så som det görs för snabbmatningar och nedstick. Ett underkännande står fast för en snabbmatning, en lutande rörelse och den första rörelsen i en cykel, och överallt där det tidigare materialet inte kan läsas. En verktygshållare över material som fortfarande står kvar avvisas fortfarande.
- En gängtapp bedöms vid sin gängkärna. En gängtapp vars gängstigning är för grov för att lämna en kärna avvisas med ett meddelande som namnger den ("tap leaves no thread core" (gängtappen lämnar ingen gängkärna)).

Även ordningen bedöms. En gängtapp eller en gängfräsning kontrolleras mot det detaljämne som programmet före den lämnar: ett hål som ingen tidigare operation i uppställningen har öppnat tillräckligt djupt avvisas med ett meddelande som namnger hålet ("the hole at (x, y) is not drilled yet" (hålet vid (x, y) är inte borrat än)). Lägg i ordningen punktborrning, borrning och sedan gängning eller gängtappning, och använd simuleringen för att bekräfta.

Ett genomgående hål kan mynna ut i fria luften under detaljen. När borren har gått genom ett öra in i ett mellanrum, till exempel mellanrummet mellan de två öronen på en gaffel eller luften under ett överhäng, får gängtappen eller gängfräsningen gå ned i det mellanrummet. Kontrollen läser det material som de tidigare operationerna faktiskt har lämnat över hålet, inte bara den översta ytan. Detaljämne som ingen borr har öppnat avvisas fortfarande.

### Simuleringen som kontroll

Stega igenom **Simulate** i programordning före postprocessningen, och använd **Deviate** för att se var material har lämnats kvar eller var programmet har skurit in i detaljen. En fel ordning visar sig ofta där först: ett verktyg som går i tomskär, ett stick för färdigbearbetning som möter en tjock ansats, en borr som går in i obearbetat material.

## Ett genomarbetat exempel

En liten platta, 80 x 50 x 20 mm, med en ficka, fyra genomgående hål och en fasad ytterkant. Ett första utkast, i den ordning operationerna skapades:

| # | Operation | Verktyg |
|---|---|---|
| 1 | Fasa ytterkanten | 90 graders fasfräs |
| 2 | Ficka (färdigbearbetning, fullt djup) | 6 mm ändfräs |
| 3 | Borra fyra hål | 8 mm borr |
| 4 | Planskär ovansidan | 50 mm fräs för planfräsning |
| 5 | Ficka (grovbearbetning) | 12 mm ändfräs |

Efter omordning i operationsbläddraren (eller `reorder_operation`):

| # | Operation | Verktyg |
|---|---|---|
| 1 | Planskär ovansidan | 50 mm fräs för planfräsning |
| 2 | Ficka (grovbearbetning) | 12 mm ändfräs |
| 3 | Ficka (färdigbearbetning) | 6 mm ändfräs |
| 4 | Borra fyra hål | 8 mm borr |
| 5 | Fasa ytterkanten | 90 graders fasfräs |

Därför är den andra ordningen bättre:

- Planskärningen flyttas till början, så att varje senare djup mäts från ovansidan som skäret har skapat.
- Fickan delas upp i grovbearbetning och sedan färdigbearbetning. Den stora fräsen gör det mesta av arbetet och den lilla rensar bara upp och färdigbearbetar, i stället för att den lilla fräsen gör allt.
- Hålen kommer efter fickan, så att borren inte störs av en fickvägg som bara har genomgått grovbearbetning, och dess räckvidd kontrolleras mot den yta som nu finns kvar.
- Fasen kommer sist, efter att ovansidan och de fickkanter som den bryter har färdigbearbetats, så att inget senare stick lämnar en grad på den.
- De stora verktygen körs först, och den känsliga färdigbearbetningen körs sist.

För att komma från den första listan till den andra flyttar du "Planskärning av ovansidan" och grovbearbetningen av fickan överst, därefter färdigbearbetningen av fickan och borrningen, och "Fasning av ytterkanten" sist. Simulera sedan och kontrollera resultatet före postningen.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
