+++
title = "Plasmaskärning"
description = "Operationen Plasma Profile: skåra, skärriktning, ingångar och utgångar, små hål, det plasmabord och den postprocessor som behövs och de avvisningar du troligast stöter på."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för **Plasma Profile** och **Center Punch** i gruppen **Plasma** i menyfliksområdet [operationer](@/guide/operations/_index.md). Om själva flikarna och vad ett klick väljer, se den sidan; om vad en avvisning betyder i allmänhet, se [Att läsa en avvisning](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett tumdokument), matningar i mm/min (in/min).

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

## Maskinen, verktyget och postprocessorn

**Ett plasmabord.** Plasma Profile kräver en uppställning vars maskin är ett plasmabord, till exempel det inbyggda **Tormach 1300PL**; en fräs, en svarv eller en fräs-svarv (drivna verktyg) avvisas ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Ett plasmabord tar i sin tur inga andra slags operationer ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**En brännare.** Verktyget är en plasmabrännare, och dess diameter är skårans bredd. Allt annat avvisas ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); en brännare anger inget varvtal ("a plasma torch turns no spindle - its rpm must be 0 ...").

**En plasmapostprocessor.** Postprocessorn **Tormach PathPilot Plasma** betjänar plasmabord, och bara dem. Maskinkontrollen bedömer rörelseområdet i X/Y och matningen mot bordet, och avvisar ett spindelord, en lutad eller vriden rörelse eller fler verktyg än bordet rymmer. Z är brännarlyften: styrsystemet ställer in håltagningshöjden och skärhöjden, så skärdjupet och rörelsen i Z bedöms inte, och 3D-simuleringen av materialet körs inte för en brännare. Det genomgående skäret bedöms i stället av plasmareglerna vid spärren före postning (nedan).

## Plasma Profile

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vy ovanifrån av brännarens rörelse från en håltagningspunkt längs inkörningen och plattans ytterprofil.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile tar en startpunkt och en utkörningspunkt. Håltagningen sker vid den inkörning som slutar i startpunkten. Utkörningen och släckningen av brännaren sker vid utkörningspunkten. Ett val där en plasmaregel inte kan uppfyllas avvisas, och meddelandet namnger det.

<a id="stored-torch-recipes"></a>

### Sparade brännarrecept

En plasmabrännare kan lagra recept med skärdata efter material och exakt tjocklek på plattan. Varje recept anger sin skärmatning och skåra. Det kan också innehålla skärhöjd, håltagningshöjd och överföringshöjd, fördröjning vid håltagning, procentvärde och fördröjning för puddle jump, strömstyrka, bågspänning, håltagningskapacitet och en flagga för kantstart. Tomma valfria värden betyder kontrollsystemets egen tabell; inga värden från skärtabeller tillhandahålls eller härleds.

Recept kommer in via ett projekt, ett verktygsbibliotek eller en MCP-verktygsdefinition. Verktygsredigeraren bevarar dem men har ännu ingen receptredigerare. **Sparade recept ställer ännu inte in operationsparametrar, verktygsbanor eller postade utdata.** Fortsätt att uttryckligen ställa in operationen eller kontrollsystemets tabell.

Ett felaktigt recept avvisas, och meddelandet anger verktygets namn. Tjocklek, skåra och matning måste vara positiva. Dubbla poster med samma material och tjocklek avvisas. En platta som är tjockare än den angivna håltagningskapaciteten kräver kantstart. Enbart materialet väljer aldrig ett tjockleksrecept, och ingen närmaste tjocklek används.

### Operationsinställningar

**Används för:** att skära ut detaljer ur en plan platta: ett genomgående skär per kontur, med skårans offset mot spillsidan, bågformade in- och utkörningar, hålen före den ytterkontur som frigör detaljen, och ett långsammare skär med håltagning i mitten för små hål.

**Val:** de slutna konturer och öppna sträckor som ska skäras, på fliken Geometry. Utan val skärs modellens genomgående silhuett. En sluten kontur skärs med skåran på spillsidan; en öppen sträcka skärs på sin mittlinje, utan skårsida och utan in- och utkörningar.

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Skårans bredd | Brännare: brännarens diameter |
| Geometry | Kompensering | I datorn (offsetbana); eller i styrsystemet (G41/G42) |
| Geometry | Riktning | Ytterkontur medurs, hål moturs; eller omvänt: ytterkontur moturs, hål medurs |
| Höjder | Säkerhetsavstånd (släckt brännare) | 25 ovanför materialets ovansida |
| Höjder | Plattans ovansida / Plattans undersida | modellens överkant / modellens underkant |
| Höjder | Håltagningshöjd / Skärhöjd | Kontrollsystemet (tomt) |
| Stick | Litet hål under | 32 |
| Stick | Matning för små hål | 65 % |
| Stick | Överbränning | 0 |
| Stick | Håll med flikar | av |
| Inkörning / utkörning | Ingångslängd / Utgångslängd | 5 / 3 |
| Matningar | Skärmatning / Fördröjning vid håltagning | AutoFS (tomt: kontrollsystemets materialtabell) |

**Skåra.** Banan är brännarens centrum: varje rörelse med tänd brännare ligger en halv skårbredd från detaljen på spillsidan. **In control** postar detaljens kontur med G41/G42 och låter styrsystemet göra offseten; det kräver raka in- och utkörningar som är minst lika långa som skårans radie.

**Riktning.** Som standard körs ytterkonturer medurs och hål moturs, så att bågens rätvinkliga kant hamnar på detaljen och den fasade kanten på spillet. **Reversed** byter plats på båda, och banan anger det.

**In- och utkörningar.** Bågar på spillsidan. En in- eller utkörning som inte får plats bredvid detaljen kortas, och banan namnger den ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). Utrymmet prövas längs hela in- eller utkörningen, korda för korda, så att en tunn granndetalj mellan två punkter på den aldrig korsas: in- eller utkörningen kortas, eller avvisas och namnges i meddelandet när ingen längd får plats. Samma prövning gäller för in- och utkörningar vid vattenskärning och laserskärning, inkörningen för små hål och håltagningslinjen.

**Små hål.** Ett hål med en diameter under **Small hole below**, eller under 1.5x plattans tjocklek, har inkörningen från nära sitt centrum, får ingen utkörning (**Overburn** går i stället förbi startpunkten) och skärs med **Small hole feed** av skärmatningen.

**Hållflikar.** **Hold with tabs** lämnar oskurna mellanrum med bredden **Tab width** som håller kvar en detalj i plattan, så att den inte kan tippa upp mot brännaren. **Automatic tabs** lägger ut ett antal flikar, eller en flik för varje delningsavstånd, jämnt runt varje ytterkontur, på avstånd från skarpa hörn. Med ett delningsavstånd är inget skär mellan två flikar längre än detta avstånd: om en flik måste flyttas bort från ett hörn lägger CamCraft till en flik till. En flikposition gäller den kontur som ligger närmast dess X, Y. En åsidosättning för en kontur ger konturen närmast dess punkt egna automatiska flikar, eller inga. En kontur med flikar skärs i delsträckor: brännaren släcks vid varje flik och tänds igen efter den, med raka in- och utkörningar. En flik på ett litet hål, eller på en kontur med en startpunkt eller utkörningspunkt, avvisas och namnges i meddelandet. Varje delsträcka får sin konturs längder för in- och utkörning, inklusive åsidosättningen av dem; en in- eller utkörningstyp som skulle gå över fliken läggs vinkelrätt mot skäret. Med kantstart börjar varje delsträcka för sig utanför plattans kant, och en delsträcka som ingen rak bana från plattans kant når avvisas och namnges i meddelandet.

**Undertrycka en automatisk flik.** Flikraderna på fliken Passes visar **Suppress an automatic tab** medan en kontur har automatiska flikar. Ange en punkt: den automatiska flik vars mellanrumsmitt ligger närmast punkten, inom flikbredden plus skårans radie, utelämnas, och de övriga flikarna behåller sina platser. **Remove suppressed tab** tar bort punkten igen. En punkt som inte pekar ut någon automatisk flik, två punkter som pekar ut samma flik, en punkt som inte är ändlig och ett undertryckande på en operation utan automatiska flikar avvisas och namnges i meddelandet. MCP `edit_operation` anger listan med `{"tabs": {"suppress": [[x, y]]}}` och rensar den med en tom lista.

**Flytta de automatiska flikarna.** **Automatic tabs start offset** (fliken Passes, visas medan en kontur har automatiska flikar) flyttar den första automatiska fliken på varje kontur så här långt längs dess skär, moturs, från mitten av konturens längsta kant. De övriga flikarna följer med samma delning, och antalet ändras inte. Offseten går runt konturen, och varje flik flyttas fortfarande bort från ett skarpt hörn eller en manuell flik som tidigare. 0 (standard) lägger flikarna där de alltid har legat. Ett värde som inte är ett tal, ett negativt värde, ett värde över 100000 mm och en offset utan automatiska flikar avvisas och namnges i meddelandet. MCP `edit_operation` ställer in den med `{"tabs": {"start_offset": 10}}`.

**Hörnöglor och överskärning.** Varje ytterhörn som ändrar skärets riktning med en angiven vinkel eller mer kan få en ögla i spillet, som en triangel eller som en båge: skäret fortsätter rakt förbi hörnet, vänder i spillet och kommer tillbaka in på nästa kant, så att brännaren inte saktar ner och får en fördröjning på detaljen vid hörnet. **Overcut** fortsätter skäret på varje sluten kontur förbi dess start; utkörningen utgår från slutet av överskärningen. Båda ställs in via MCP (`corner_loops` med `min_angle`, `size` och `shape`, och `overcut` i mm); fliken Passes visar dem inte. Varje ögla prövas mot detaljen och dess grannar, förstorade med skårans radie. En ögla som inte får plats kortas (fyra försök totalt, den angivna storleken först), och banans anmärkningar anger det; om inget försök får plats avvisas operationen, och meddelandet namnger den. Banans anmärkning anger den största räckvidden för de utlagda öglorna: kontrollera den mot plattans kant och spännjärnen. Båda avvisas med kompenseringen **In control**. En kontur med flikar får ingen ögla och ingen överskärning, och ett litet hål får ingen ögla (ett litet hål behåller **Overburn**). En utkörningspunkt för plasma måste ligga vid eller bortom överskärningen.

**Banregler och åtgärdspunkter.** Rader på fliken Passes och fliken Lead in / Lead out visar och redigerar regler som ändrar matningen längs skäret. Varje regel är en rad med en omkopplare; dess rader visas bara när den är på, och en matningsfaktor visas som en procentandel av skärmatningen.

- **Lock THC on small holes** låser brännarens höjdreglering på små hål.
- **Corner rule:** ett hörn under **Corner under angle** skärs med **Corner feed**, från **Corner before** före hörnet till **Corner after** efter det, med ett valfritt **Corner THC lock**. **Corner dwell** (av som standard) stoppar den tända brännaren vid varje sådant hörn under **Corner dwell time**, 0.001 till 60 s. Tormach PathPilots postprocessor för plasma skriver `G4 P<seconds>` där; en postprocessor som inte kan skriva en fördröjning avvisar den och namnger den i meddelandet. En fördröjning i hörn kan inte kombineras med hörnöglor.
- **Cut end rule:** den sista **Cut end distance** av ett skär körs med **Cut end feed**, med ett valfritt lås.
- **Lead-in rule** (fliken Lead in / Lead out): inkörningen körs med **Lead-in feed**, med ett valfritt lås.
- **Action points:** **Add action point** ger en punkt (X, Y), en längd, en matningsfaktor, ett THC-lås och ett valfritt signalnamn (A-Z, 0-9, `_`). Punkten verkar på den sträcka av skäret som ligger närmast dess position, över dess längd. Högst 256 punkter sparas; **Remove action point** tar bort en.

Reglerna kräver datorns offset för skåran, inte G41/G42. Apply verkställer dem som en enda redigering som kan ångras.

**Höjder och matningar.** Ett genomgående skär vid plattans ovansida; det finns inga djupsteg. Höjder, matning och fördröjning vid håltagning som lämnas tomma överlåts åt kontrollsystemet (AutoFS); ett angivet värde måste vara positivt ("a stated feed must be positive - leave it blank for the controller's" (en angiven matning måste vara positiv – lämna den tom för att använda kontrollsystemets)).

**Plasmalagarna.** Genereringen avvisar varje förflyttning med tänd brännare vars skåra skulle nå detaljen, och varje kant som skåran aldrig kan nå. Vid postningsspärren leder skärordning och korsande skär till avvisning; en korsande skåra och en uppvippning ger en varning, namngivna på raden:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (kontur C...: förflyttningen ... skulle föra skåran in i detaljen nära X... Y... – avvisad);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (kontur C...: brännaren kommer aldrig inom en skåra från detaljens kant nära X... Y... – ett spår, urtag eller kilspår som är smalare än skåran (... mm) överbryggas av offseten och skärs inte; gör det bredare än skåran eller använd en smalare skåra);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (skärordning: kontur C... skärs efter kontur C..., som omsluter den – ett hål efter sin yttre kontur (eller en ö efter sitt hål) skär in i en detalj som redan är frilagd);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (korsande skär: skäret för kontur C... korsar skäret för kontur C... – skåran går genom en detalj som redan är skuren);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (korsande skåra: kontur C... kommer inom en skåra från skäret för kontur C... – brännarens höjdstyrsystem kan dyka ned i den öppna skåran).

De två varningarna stoppar inte postningen. Verify listar var och en som ett fynd av typen `plasma_kerf_crossing` eller `plasma_tip_up`, med `blocks_post: false`. Samma text finns bland operationens varningar. Läs dem innan du postar: ett rent verifieringsresultat betyder inte att det inte finns några plasmavarningar.

**Vanliga avvisanden:** "plasma profile: no contour to cut" (plasmaprofil: ingen kontur att skära); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (den valda konturen ... korsar sig själv – en skärbana kan inte korsa sin egen skåra); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (den valda konturen ... har ingen area (en ring med längden noll eller med kollinjära punkter) – det finns inget att skära runt); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (kompensering i styrsystemet kräver en rak inkörning på minst skårans radie (... mm) – styrsystemet bygger upp offseten längs den; inkörningen är ... mm); "the clearance plane (...) must stand above the cut plane (...)" (frigångsplanet (...) måste ligga över skärplanet (...)); "plasma profile: the plate's bottom (...) stands above its top (...)" (plasmaprofil: plattans undersida (...) ligger över dess ovansida (...)).

## Center Punch

<!-- catalog:examples:start -->
**Exempelfall**

Inget katalogfall ännu.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vy uppifrån av huvudet i centrum av varje liten cirkel, med ett märke i varje centrum och inget märke i den stora cirkeln.](../../../operation-paths.svg#CenterPunch)

Center Punch märker centrum på varje hål som är för litet för en ren håltagning. En borr följer upp märket senare. Operationen skär ingenting.

- **Geometry.** Välj cirklarna, eller använd modellen: varje sluten cirkel i modellens kontur är en kandidat. **Minimum diameter** och **Maximum diameter** bildar ett intervall. En cirkel med en diameter inom intervallet får ett märke i sitt centrum. Andra cirklar och andra konturer får inget märke. Om ingen cirkel ligger inom intervallet avvisas operationen, och meddelandet namnger den.
- **Dwell.** Fördröjningens tid för varje märke, från 0.001 s till 60 s.
- **Mark with.** **Torch** tänder brännaren under fördröjningen: postprocessorn skriver `M200`, `M209 P<dwell>`, `G15`, `G16` och `M205`, utan någon skärande förflyttning. **Marking head** använder maskinens andra huvud. Maskinfilen anger det huvudet (se [Maskiner](../../check-and-post/machines/)). Postprocessorn skickar brännaren till märket minus huvudets offset och skriver huvudets tillkod, `G4 P<dwell>` och dess frånkod. Brännaren tänds inte.

Placera Center Punch före skären i dess uppställning. Programmet postas i trädets ordning. En Center Punch som ligger efter en Plasma Profile avvisas vid postningsspärren, och meddelandet namnger den: skäret har frilagt detaljen, så ett senare märke är inte säkert.

Maskinkontrollen bedömer vart brännaren går för varje märke, med huvudets offset tillämpad. Ett märke som placerar brännaren utanför rörelseområdet i X eller Y avvisas, och meddelandet namnger det. Ett märkhuvud som maskinfilen inte anger avvisas också, och meddelandet namnger det.

Uppställningar för vattenskärning och laser har inte den här operationen ännu.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
