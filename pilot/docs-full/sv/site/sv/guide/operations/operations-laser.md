+++
title = "Laserskärning"
description = "Operationen Laser Profile: skåra, skärriktning, ingångar och utgångar, flikar, effekt, den laserskärare som behövs och de avvisningar du troligast stöter på."
weight = 8
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för **Laserprofil**, den enda typen i gruppen **Laser** i menyfliksområdet [operationer](@/guide/operations/_index.md). Om själva flikarna och vad ett klick väljer, se den sidan; om vad en avvisning betyder i allmänhet, se [Att läsa en avvisning](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett tumdokument), matningar i mm/min (in/min), tider i sekunder och effekt i procent av laserkällans maxeffekt.

Blått visar operationens rörelser, grått visar arbetsstycket. Schemat är inte en genererad NC-bana och har ingen skala.

## Maskinen, verktyget och postprocessorn

**En laserskärare.** Laser Profile kräver en uppställning vars maskin är en laserskärare (maskintyp `laser`, se [Maskiner](@/guide/check-and-post/machines.md)).

**Ett laserhuvud.** Verktyget är ett **Laser head**, och dess diameter är skårans bredd. Startkatalogen har `LZ-KERF-020` (0.2 mm skåra). Andra verktygstyper avvisas ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**Postprocessorn Grbl 1.1 Laser.** Den medföljande maskinmallen `Grbl laser cutter (template)` (maskinläget **Laser cutting**) anger postprocessorn `Grbl 1.1 Laser`, och det är den enda postprocessor som en laserskärare får. För varje skär skriver den en snabbmatning till håltagningspunkten, en håltagning med konstant effekt (`M3` med en `G4`-fördröjning lika med håltagningstiden, ingen när håltagningstiden är 0), därefter skäret med dynamisk effekt (`M4`) och `M5` före nästa snabbmatning. S-ordet är effekten: full effekt är S1000 om du inte ändrar postprocessoralternativet `maxPower`. Programhuvudet anger att du ska ställa in `$32=1` (laserläge) och sätta `$30` till det värdet på styrsystemet före körningen.

Postprocessorn avvisar följande och namnger det i meddelandet: en sektion utan lasereffekt (en bana för fräsning, plasma eller vattenskärning), en maskin som inte är en laserskärare, ett spindelvarvtal, kylmedel, kompensering i styrsystemet (**In control**, G41/G42), ett skär som ändrar Z, en fast cykel och ett skär utanför det angivna rörelseområdet. En annan postprocessor på en laserskärare avvisas, och meddelandet namnger den. Materialsimuleringen bedömer inte laserns materialavverkning.

## Laserprofil

{{ <icon name="op-laser-profile" /> }} ![Vy ovanifrån av strålen som först skär hålet från en håltagning inuti det och sedan plattans kontur från en håltagning i spillet.](../../../operation-paths.svg#LaserProfile)

**Till:** att skära ut detaljer ur plan plåt med en laserstråle: ett genomgående skär per kontur, med skårans offset mot spillsidan, ingångar som börjar i spillet och hål som skärs före den kontur som frigör detaljen. Skärningen följer samma regler som [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Val:** de slutna konturer och öppna sträckor som ska skäras, på fliken Geometry. Utan val skär den modellens genomgående silhuett. En hel placerad DXF-profil fungerar också som källa: varje kedja i skissen läses genom dess placering, skåran ligger på spillsidan (utanför konturen, inuti ett hål) och hålen skärs först. En ogiltig ring avvisas, och meddelandet namnger den. Valda kedjor i en DXF-profil avvisas fortfarande, och meddelandet namnger dem.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Skårans bredd | Laserhuvud: laserhuvudets diameter |
| Geometry | Kompensering | I datorn (offsetbana); eller i styrsystemet (G41/G42) |
| Geometry | Riktning | Ytterkontur medurs, hål moturs; eller omvänt: ytterkontur moturs, hål medurs |
| Geometry | Sida för öppen sträcka | På centrumlinjen |
| Geometry | Skicka bågar som linjer | av (linjetolerans 0.01 när på) |
| Höjder | Frigångsplan (strålen av) / Plåtens ovansida / Plåtens undersida | från uppställningen |
| Stick | Håll med flikar | av |
| Inkörning / utkörning | Form på in- och utgång | Båge |
| Inkörning / utkörning | Ingångslängd / Utgångslängd | 2 / 1 |
| Matningar | Skärmatning | 600 |
| Matningar | Effekt | 50 % |
| Matningar | Håltagningstid | 0.5 |

**Skåra.** Banan är strålens centrum: varje skärande rörelse ligger en halv skårbredd från detaljen på spillsidan. Ett genomgående skär görs vid plåtens ovansida; det finns inga djupsteg.

**Flikar.** **Hold with tabs** lämnar oskurna avbrott med bredden **Tab width** som håller kvar en detalj i plåten. **Automatic tabs** lägger ut ett antal flikar, eller en flik per delningsavstånd, jämnt runt varje ytterkontur, på avstånd från skarpa hörn. Med ett delningsavstånd är inget skär mellan två flikar längre än delningsavståndet: om en flik måste flyttas bort från ett hörn lägger CamCraft till en flik till. En flikposition håller den kontur som ligger närmast dess X, Y. En konturåsidosättning ger den kontur som ligger närmast dess punkt egna automatiska flikar, eller inga. **Suppress an automatic tab** (fliken Passes) utelämnar den automatiska flik som ligger närmast en punkt som du anger, inom flikbredden plus skårans radie; de andra flikarna behåller sina platser. En punkt som inte pekar ut någon automatisk flik, eller två punkter som pekar ut samma flik, avvisas, och meddelandet namnger dem. MCP `edit_operation` ställer in listan med `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (fliken Passes) flyttar den första automatiska fliken på varje kontur så här långt längs dess skär från mitten av dess längsta kant; de andra följer med, antalet förblir detsamma och offseten går runt konturen. 0 (standardvärdet) lägger flikarna där de alltid har legat. MCP `edit_operation` ställer in den med `{"tabs": {"start_offset": 10}}`.

**Hörnöglor och överskärning.** Liksom i [Plasma Profile](@/guide/operations/operations-plasma.md) kan ett ytterhörn som svänger skäret med en angiven vinkel eller mer få en triangel- eller bågögla i spillet, och **överskärning** fortsätter skäret på varje sluten kontur förbi dess startpunkt. De ställs in via MCP (`corner_loops` och `overcut`), avvisas med kompensering i styrsystemet (**In control**) och bedöms mot detaljen och dess grannar med hänsyn till skåran. En ögla som inte får plats kortas, eller avvisas och namnges i meddelandet.

**Effekt.** Effekten är en procentandel av källans maxeffekt: mer än 0 och högst 100. Sidan påpekar en effekt utanför det intervallet, och kommandot avvisar den.

**Matningar.** Ange effekten och matningen för materialet och plåttjockleken utifrån källans skärdata. Standardvärdena är bara en utgångspunkt.

**Vanliga avvisningar:** "laser profile: no contour to cut" (ingen kontur att skära); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (effekten ligger utanför det tillåtna intervallet för källan); "laser profile: the kerf width must be a positive number (it is ...)" (skårans bredd måste vara ett positivt tal); "laser profile: the sheet's bottom (...) stands above its top (...)" (plåtens undersida ligger ovanför dess ovansida).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
