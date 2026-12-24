+++
title = "Vattenskärning"
description = "Operationen Waterjet Profile (profilskärning med vattenstråle): skåra, skärriktning, in- och utgångsbanor, flikar, den vattenskärningsmaskin och postprocessor som den kräver och de vägransmeddelanden som du troligast stöter på."
weight = 7
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för **Vattenskärningsprofil** (vattenskärning av profil), den enda typen i gruppen **Waterjet** i menyfliksområdet för [operationer](@/guide/operations/_index.md). Om själva flikarna och vad ett klick väljer, se den sidan; om vad en vägran betyder i allmänhet, se [Tolka en vägran](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett dokument i tum), matningar i mm/min (in/min), tider i sekunder.

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

## Maskinen, verktyget och postprocessorn

**En vattenskärningsmaskin.** Waterjet Profile (profilskärning) kräver en uppställning vars maskin är en vattenskärningsmaskin (se [Maskiner](@/guide/check-and-post/machines.md)).

**Ett munstycke.** Verktyget är ett **Waterjet nozzle**, och dess diameter är skårans bredd. En annan verktygstyp nekas ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (en profil för vattenskärning använder ett vattenskärningsmunstycke, inget annat verktyg – dess diameter är skårans bredd)).

**En postprocessor för vattenskärning.** Den generiska ISO-postprocessorn för abrasiv vattenskärning (`waterjet-iso.cps`) är endast för vattenskärningsmaskiner. Den slår på och av strålen för varje kontur, och den kan skicka bågar som räta linjer till ett styrsystem utan G2/G3. När en postprocessor utan krokarna för strålen stöter på en sektion för vattenskärning, namnges den i postprocessorns varningar ("... does not define onJetOn / onJetOff - use a waterjet post" (definierar inte onJetOn / onJetOff – använd en postprocessor för vattenskärning)).

## Vattenskärningsprofil

{{ <icon name="op-waterjet-profile" /> }} ![Vy uppifrån av strålens rörelse från en håltagningspunkt i spillet längs en bågformad ingångsbana och runt den yttre plåtprofilen.](../../../operation-paths.svg#WaterjetProfile)

**För:** att skära ut detaljer ur plan plåt: en genomgående skärning per kontur, med skårans offset mot spillsidan, ingångsbanor som börjar i spillet och hål som skärs före den kontur som frigör detaljen.

**Val:** de slutna konturer och öppna banor som ska skäras, på fliken Geometry. Utan val skär operationen modellens genomgående siluett.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Skårans bredd | Nozzle: munstyckets diameter |
| Geometry | Kompensering | I datorn (offsetbana); eller i styrsystemet (G41/G42) |
| Geometry | Riktning | Ytterkontur medurs, hål moturs; eller omvänt: ytterkontur moturs, hål medurs |
| Geometry | Sida för öppen sträcka | På centrumlinjen |
| Geometry | Skicka bågar som linjer | av (linjetolerans 0.01 när på) |
| Höjder | Frigångsplan (strålen av) / Plåtens översida / Plåtens undersida | från uppställningen |
| Stick | Håll med flikar | av |
| Inkörning / utkörning | Form på in- och utgång | Båge |
| Inkörning / utkörning | Ingångslängd / Utgångslängd | 3 / 2 |
| Matningar | Skärmatning | 100 |
| Matningar | Håltagningstid / Fördröjning för abrasivmedel | 1 / 0 |

**Skåra.** Banan är strålens centrum: varje skärrörelse ligger en halv skåra från detaljen, på spillsidan. En genomgående skärning görs vid plåtens översida; det finns inga djupsteg.

**Flikar.** **Hold with tabs** lämnar oskurna avbrott med bredden **Tab width** som håller kvar en detalj i plåten. **Automatic tabs** lägger ut ett antal flikar, eller en flik per delningsavstånd, jämnt runt varje ytterkontur, på avstånd från skarpa hörn. Med ett delningsavstånd är inget skär mellan två flikar längre än delningsavståndet: om en flik måste flyttas bort från ett hörn lägger CamCraft till en flik till. En flikposition håller den kontur som ligger närmast dess X, Y. En konturåsidosättning ger den kontur som ligger närmast dess punkt egna automatiska flikar, eller inga. **Suppress an automatic tab** (fliken Passes) utelämnar den automatiska flik som ligger närmast en punkt som du anger, inom flikbredden plus skårans radie; de andra flikarna behåller sina platser. En punkt som inte pekar ut någon automatisk flik, eller två punkter som pekar ut samma flik, avvisas, och meddelandet namnger dem. MCP `edit_operation` ställer in listan med `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (fliken Passes) flyttar den första automatiska fliken på varje kontur så här långt längs dess skär från mitten av dess längsta kant; de andra följer med, antalet förblir detsamma och offseten går runt konturen. 0 (standardvärdet) lägger flikarna där de alltid har legat. MCP `edit_operation` ställer in den med `{"tabs": {"start_offset": 10}}`.

**Hörnöglor och överskärning.** Liksom i [Plasma Profile](@/guide/operations/operations-plasma.md) kan ett ytterhörn som svänger skäret med en angiven vinkel eller mer få en triangel- eller bågögla i spillet, och **överskärning** fortsätter skäret på varje sluten kontur förbi dess startpunkt. De ställs in via MCP (`corner_loops` och `overcut`), avvisas med kompensering i styrsystemet (**In control**) och bedöms mot detaljen och dess grannar med hänsyn till skåran. En ögla som inte får plats kortas, eller avvisas och namnges i meddelandet.

**Ingångs- och utgångsbanor.** Håltagningen görs i spillet. En ingångs- eller utgångsbana som inte får plats bredvid detaljen förkortas, och i ett trångt hål görs håltagningen i hålets centrum.

**Matningar.** Ange skärdata för materialet och plåttjockleken enligt munstyckets recept. Standardvärdena för matning och håltagningstid är bara en säker utgångspunkt.

**Vanliga vägransmeddelanden:** "waterjet profile: no contour to cut" (profil för vattenskärning: ingen kontur att skära); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (profil för vattenskärning: plåtens undersida ligger ovanför dess översida); "the kerf width must be a positive number (it is ...)" (skårans bredd måste vara ett positivt tal); "the cut feed must be a positive number (it is ...)" (matningen vid skärning måste vara ett positivt tal).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
