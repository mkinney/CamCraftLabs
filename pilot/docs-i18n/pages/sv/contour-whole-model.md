> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D-kontur på en hel modell

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

En **2D Contour** där inga ytor eller kanter är valda skär runt hela detaljen. När detaljen växer utåt under Top Z (en ansats, ett steg, en fas) följer konturen varje lägre, bredare ytterkontur ned till Bottom Z.

## En ny ytterkontur stegar ned från Top Z

Konturen känner inte till detaljämnets ytterkontur. Den räknar med att materialet utanför detaljen står upp till Top Z, eller upp till detaljämnets överkant när detaljämnet står över Top Z. En ytterkontur som når utanför varje stick som skärs före den, skärs från Top Z och ned, ett skärdjup i taget. Första sticket för den nya ytterkonturen är aldrig begravt på den nivå där den ytterkonturen uppträder.

## Den tunna remsan av en fas som växer långsamt

En ytterkontur som når mindre än 0.05 mm utanför de stick som skärs före den, stegas inte ned från Top Z. Den skärs bara på sin egen nivå. Det sticket skär också den tunna remsan utanför de tidigare sticken, hela höjden från Top Z ned till sticket, i ett skär.

Detta händer vid en fas som växer långsamt eller en svag släppning: varje djupband växer då med mindre än 0.05 mm. Ett uppmätt fall: en rund fas som växer 0.02 mm för varje mm djup, med ett skärdjup på 2 mm, lämnar remsor 0.04 mm breda. Det sista bandet skär sin remsa 20 mm hög, från Top Z ned till Bottom Z.

Det radiella ingreppet för ett sådant skär är under 0.05 mm, som vid ett lätt slutbearbetningsstick, men över hela den spånkanalslängd som är i ingrepp. Om ditt verktyg eller material inte kan ta det, använd ett mindre skärdjup, eller skär fasen med en egen operation.

## Notiser som konturen ger

- "the outline changes between Z a and Z b but has no floor level there" (ytterkonturen ändras mellan Z a och Z b men har ingen bottennivå där): en vägg mellan två djupband har ingen nivå där verktyget kan stå fri från detaljen. Den väggen skärs inte. Använd ett mindre skärdjup.
- "the ring at (x, y) has no floor level between Z a and Z b" (ringen vid (x, y) har ingen bottennivå mellan Z a och Z b): samma för en ytterkontur hos ett band som skär andra ytterkonturer.
- "stock stays near (x, y) between the sweeps of two outlines" (detaljämne blir kvar nära (x, y) mellan svepen för två ytterkonturer): konturen tar inte bort detaljämnet mellan sticken runt två ytterkonturer.
- "levels below skipped" (nivåer nedanför överhoppas): en ytterkontur slutar på solitt detaljmaterial, och inget senare band skär nivåerna under den. Där detaljen inte kan snittas stannar konturen där i stället, och meddelandet säger varför. En urborrning som smalnar av nedåt ger ingen sådan notis: den smalare urborrningen skärs i nästa band.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=sv&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=sv&commit=1a74f4d42a5a5ab6aa53d997ccf10b1f3e9b7f98).
