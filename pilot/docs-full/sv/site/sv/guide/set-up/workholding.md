+++
title = "Fastspänningsdon och fixturer"
description = "Skruvstycken, plattor, tillbehör, chuckar och importerade fixturer, och vad kontrollerna gör med dem."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

En fixtur är stål som maskinen inte får träffa. CamCraft tar med den i kollisionskontrollerna: spärren före postningen läser fixturerna direkt i deras aktuella skick, så ett verktyg eller en verktygshållare som skulle slå i en spännback på ett skruvstycke eller i ett spännjärn avvisas, med namnet angivet, innan något postas. Det är genom att modellera fastspänningsdonen som en verifiering blir värd att lita på. En fixtur bearbetas aldrig; en operation vars källa är en fixtur avvisas.

Allt nedan läggs till på uppställningens nod {{ <icon name="tree-fixture" /> }} **Fixtures** i programmets trädpanel (varje uppställning har sin egen), och varje placering eller redigering är ett ångringssteg. Varje åtgärd har också ett MCP-verktyg, som anges under respektive slag.

## Inbyggda skruvstycken

**Add built-in vise…** öppnar en dialogruta med en lista över storlekar (backbredd) och en lista **5-axis self-centering**. Ett standardskruvstycke har en fast back och en rörlig back; ett självcentrerande skruvstycke för båda spännbackarna mot sin mitt, så att detaljämnet hamnar centrerat. **Place** sätter det på maskinen, anpassat till uppställningens detaljämne: dialogrutan visar var skruvstycket hamnar och hur långt spännbackarna öppnar innan du placerar, eller säger att uppställningen inte har något detaljämne än (den erbjuder **Open the Stock page**). Med **Fit to the stock** förbockat godtar **Turn about Z (yaw)** kvartsvarv (`0`, `90`, `180` eller `270` grader) så att spännbackarna spänner i Y- eller X-led; om detaljämnet är för brett vid den aktuella vridningen och en vridning på 90 grader skulle få det att passa, anger avvisningen den vridningen.

På skruvstyckets rad redigerar **Jaw opening** med **Set opening** öppningen, och **Open to stock** för den rörliga backen mot detaljämnet. MCP: `add_builtin_vise` (med valfritt `turn_deg` när `fit_to_stock` är true), `set_vise`.

## Tillbehör

**Add accessory…** lägger till parallellunderlägg, ett 1-2-3-block, ett trappblock, ett spännjärn eller en mjuk back, alla skapade från några få mått som du kan redigera senare. MCP: `add_accessory`, `set_accessory`.

En mjuk back kan utgå från en av nio färdiga förinställningar: backar på 4 in med måtten 4 x 2 x 1 och 4 x 1.5 x 1, en back på 5 in med måtten 5.2 x 2 x 1, backar på 6 in med måtten 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 och 6 x 2.5 x 1, och backar på 8 in med måtten 8 x 3 x 1 och 8 x 3 x 1.5 (längd x höjd x tjocklek, i tum). Listan är till för bekvämlighetens skull och är ingen leverantörskatalog. En back registrerar också sina bultcentrum, sin skruv (ren text på högst 40 tecken) och sitt material, `aluminum` eller `steel`. Bultcentrumen måste vara positiva och mindre än backbredden. Ingenting läser materialet än. MCP `add_accessory` tar `preset`; `add_accessory` och `set_accessory` tar `bolt_centres`, `screw` och `material`. Äldre projekt läses in oförändrade.

![Inbyggt sextumsskruvstycke som håller detaljämnet på parallellunderlägg, med verktygsbanor för planfräsning och kontur som går fria från spännbackarna](../../../images/guide/workholding-vise-toolpath.png)

Samma dialogruta lägger till en svarvchuck: en 3-backschuck, en 4-backschuck eller en spännhylsechuck. Med **Fit to the stock** förbockat spänner chucken om uppställningens runda detaljämne, med chuckens framsida vid detaljämnets undersida; rutan är förbockad när den öppnas om detaljämnet är runt. En backchuck har ytterligare två val:

- **Grip**: **Outside** (spännbackarna spänner utvändigt om arbetsstycket) eller **Inside (in a bore)** (spännbackarna öppnar ut i arbetsstyckets urborrning; greppdiametern är den urborrningen och spännbackarna går inåt från den). Ett invändigt grepp placeras efter position, eftersom detaljämnet inte anger sin urborrning.
- **Step height** och **Step depth**: stegade spännbackar. Arbetsstycket vilar på steget, så framsidan på en anpassad chuck står steghöjden under detaljämnet. Låt båda stå på 0 för släta spännbackar.

## Fixturplattor och modulskruvstycken

**Add fixture plate…** lägger till en rutnätsplatta (verktygsplatta): storlek, håldelning, första hålets offset och gänga. Lägen i rutnätet namnges som celler i ett kalkylblad. En plattrad erbjuder **Add mod vise pair…**: ett block med fast back och ett justerbart, fastskruvade i valda hål i rutnätet, med **Place pair**. **Edit jaw block…** har **Set figures** och **Re-fit to stock**. En importerad platta kan få sitt rutnät identifierat. Inbyggda plattor ritas solida (hålen fyllda), vilket är den säkra sidan för kontrollerna. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importerade fixturer och biblioteket

**Import fixture…** läser in ett gallernät eller en STEP-fil som fixtur. Stegen för en leverantörsmodell (kontroll av enheter, orientering, placering) finns på [sidan om leverantörsfixturer](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** sparar en fixtur (den frågar innan den ersätter en post med samma namn) och **Insert from library…** placerar en sparad fixtur i en annan uppställning eller ett annat dokument. MCP: `add_fixture`.

Biblioteksfönstren visar biblioteksfilen överst och har sina knappar i en fast sidfot. **Save fixture to library** har en kryssruta för varje fixtur i uppställningen, ett val **Placed by** (**Model origin** eller **Bottom centre**) och en valfri **Note**. **Insert from library** listar de sparade fixturerna med antal facetter och anteckning, och tar emot referenspunkten (X, Y, Z och tre vridningar) där fixturen ska placeras i uppställningen. Frågorna **Replace in the library** och **Delete from the library** öppnas ovanpå fönstret: en borttagning redigerar biblioteksfilen och kan inte ångras. Enter besvarar ingen av frågorna; klicka på **Replace** eller **Delete**, och Cancel eller Escape behåller fönstret och stänger bara frågan.

Placera en fixtur från dess rad med **Place…** (X, Y, Z och girvinkel) eller **Locate part…**, som kopplar en yta eller ett hörn på detaljen till en yta eller ett hörn på fixturen (ett till tre kopplingsvillkor, till exempel en botten, en spännback och ett anslag). En placering som gör att detaljen eller detaljämnet hamnar inuti fixturen ger en varning som namnger båda och anger en punkt nära överlappningen. Det är en varning, inte en avvisning, eftersom ett skruvstycke ofta ritas stängt mot en detalj med nominella mått.

## Fastspänningsdon för svarvning

En chuck är ett inbyggt tillbehör (ovan) eller en importerad fixtur eller biblioteksfixtur. Låt **Fixed (does not turn with the part)** vara avmarkerat för en chuck, som roterar med detaljen. Markera det för en dubbdocka eller ett bord, som står stilla medan ett rundmatningsbord vrider detaljen och som kontrolleras i maskinens koordinatsystem.

En uppställning för svarv eller fleroperationssvarv (drivna verktyg) har också **Workholding max rpm** på sidan Setups (**Apply rpm** / **Clear rpm**), det högsta varvtal som chucken eller spännhylsan är märkt för. Gränsen tillämpas så här:

- Konstant ythastighet (G96) begränsas till det lägsta av maskinens, verktygets och fastspänningsdonets maxvarvtal.
- En operation med konstant varvtal (G97) över gränsen avvisas vid postningen och begränsas aldrig i tysthet: skärningen planerades med det varvtalet, så det är du som måste rätta det.
- Vridning av arbetsstycket på C-axeln (drivna verktyg) bedöms genom att maskinens C-hastighet jämförs med gränsen.

MCP: `set_workholding_max_rpm`.

Kroppen på en stålhållare för svarv bedöms också mot uppställningens fastspänningsdon: chuckens spännbackar, som roterar med detaljen, och stål som står stilla, till exempel en dubbdocka eller en stödlünett. När en 4:e axel som vrider arbetsstycket kring X indexerar, kontrollerar postprocessorn att det roterande arbetsstycket går fritt från den yta som rundmatningsbordet är fastskruvat på och från de fasta fixturerna längs den. Vid en träff avvisas postningen med namnet angivet, och stillastående stål som svängkontrollen inte kan läsa namnges som ej bedömt.

## Överfräs och plasma

CamCraft har ingen modell för vakuumbord eller spjälbord. För en plan plåt i en överfräs anger [Plåtjobb](@/guide/check-and-post/machines.md) plåten, var Z-nollpunkten ligger (plåtens ovansida eller offerskivan), hur långt en genomgående skärning får gå ned i offerskivan och säkerhetsavståndet till spännjärnen. Fixturer är stål som ska undvikas, så en skruv eller ett spännjärn kan modelleras som en importerad fixtur eller en tillbehörsfixtur, och ingenting håller fast plåten åt dig.

## När detaljämnet ändras

En fixtur anpassas till detaljämnet en enda gång. Den flyttas inte när du senare ändrar detaljämnets storlek eller plats. Om ett skruvstycke, parallellunderlägg, en platta, ett block eller en chuck då står skilt från detaljämnet eller inne i det, anger kortet Issues vilken det är och hur mycket, och postprocessorn håller tillbaka programmet. Tryck på **Seat on the stock**, eller **Part hangs here** om ingenting bär detaljen och backarna håller den. När detaljämnet har flyttats helt ut ur det enda skruvstycket eller av det enda blocket anger raden avståndet: anpassa fixturen till detaljämnet igen, eller flytta den dit. En chuck som inte kan spänna det nya detaljämnet, till exempel ett rektangulärt block, gör också att postprocessorn håller tillbaka programmet: använd en chuck eller ett detaljämne som passar, eller visa de verkliga backarna med en importerad fixtur. Anläggningsytan för en importerad eller ritad fixtur kontrolleras inte här: kontrollera den själv.

## Fixturer som står på varandra

I maskinen står ett block eller ett skruvstycke på det som finns under det. När modellen visar en glipa mellan en fixtur under detaljen och fixturen under den, sitter den nedre högre i maskinen än i modellen, och ett skär kan nå den. Postprocessorn håller då tillbaka programmet: "is modelled 2.000 mm over fixture ... and stands on nothing". **Issues** visar samma rad. Rätta höjderna med **Place…**. Om glipan finns även i maskinen, tryck på **Gap is right**. Det svaret gäller bara för det här avståndet: en annan glipa frågar igen. När ett gallernät har för många ytor att läsa anger meddelandet varje fixtur som inte bedömdes: jämför de höjderna med maskinen innan du bekräftar. Den lägsta fixturen står på bordet och kräver inget svar. Ett stift, en bult eller en mutter som bara hänger i plattan bär ingenting: meddelandet säger då att fixturen "rests only on" den, "which is not shown to stand". Endast en plan, vågrät kontakt räknas. En rundstång, ett V-block eller en kil "touches ... on a line or a slope only" eller visar ett avstånd, även när dess höjd är riktig: jämför den med maskinen och tryck på **Gap is right**. Ett spännjärn med luft under sig bedöms inte. MCP: `confirm_fixture_gap`.

## Andra uppställningen

**New setup** med **Carry stock and WCS over** förbockat kopierar detaljämnet och arbetsoffseten; placera om kopian för att beskriva omspänningen. En uppställning vars källa för detaljämnet är det som den tidigare uppställningen lämnade läser sina fixturer mot den överförda kroppen. En spännback på ett skruvstycke eller ett spännjärn som sitter inuti material som den tidigare uppställningen lämnade kvar avvisas: uppställningens fixtur "stands inside the stock carried from" (står inuti det detaljämne som förts över från) den tidigare uppställningen, så flytta fixturen eller kontrollera fastspänningen igen.

**Fit to the stock**, **Open to stock** och anpassningarna för parallellunderlägg, chuck och mod-skruvstycke använder också den överförda kroppen. När den första uppställningen bearbetade ovansidan och den andra vänder detaljen, står skruvstycket under den bearbetade sidan och backarna spänner om det som finns mellan dem. Om en operation i den tidigare uppställningen är inaktuell avvisas anpassningen, och meddelandet anger den vid namn: generera den först, eller placera skruvstycket med en position.

Ett inbyggt skruvstycke i en sådan uppställning måste stå vid det detaljämnet. Detaljen måste ligga på skruvstyckets botten, eller på parallellunderlägg som står på botten, och båda backarna måste vidröra den. Annars anger kortet Issues vad som är fel och hur mycket, fixturkontrollen godkänns inte och postprocessorn håller tillbaka programmet. Det finns två svar:

- **Seat on the stock** flyttar skruvstycket med sina parallellunderlägg och stänger backarna, i ett enda ångra-steg. Ingenting flyttas innan du trycker på den.
- **Part hangs here** säger att ingenting bär detaljen och att backarna håller den på den här höjden, till exempel därför att du har tagit ut parallellunderläggen. Det gäller bara höjden. När detaljämnet, backarna, parallellunderläggen eller skruvstycket ändras frågar CamCraft igen.

En detalj som ligger på en platta, ett block eller parallellunderlägg utan skruvstycke måste vidröra något av dem. Ett spännjärn eller ett stopp på plattan ändrar inte det. Botten i urtaget på en mjuk back räknas också. CamCraft kontrollerar ännu inte vad fixturerna står på: när ett skruvstycke eller ett block står över en platta med en glipa säger postprocessorn åt dig att kontrollera de höjderna.

När den tidigare uppställningen skar loss detaljen från sin ram hålls bara stycket med detaljen. Ramen finns fortfarande i uppställningens detaljämne: ge uppställningen ett eget detaljämne för att spänna där ramen stod. Anläggningsytan för ett importerat skruvstycke kontrolleras inte, och postprocessorn anger det. Jämför modellen med maskinen och tryck på **I checked the seat**: raden försvinner tills detaljämnet, en detalj eller en fixtur ändras. En liggande rundstång som skurits i en tidigare uppställning har samma svar, eftersom dess runda sidor bara är kända på ungefär en halv millimeter när. Om något avviker mer än så håller postprocessorn tillbaka programmet, och meddelandet anger avståndet. MCP: `seat_fixture`.

Mjuka backar för op 2 är ett tillbehör i den andra uppställningen. Se [Uppställningar](@/guide/set-up/setups.md).

## Vanliga avslag

| Du gjorde | Du ser | Åtgärd |
|---|---|---|
| Ett verktyg eller en verktygshållare når fram till en fixtur | spärrkontrollens problemrad `<operation>: <hit>`, som anger rörelsen och stålet som träffas | flytta fixturen, eller ändra verktygsbanan eller verktyget |
| En fixtur kan inte bedömas (ett öppet gallernät) | fixturen bedöms efter sin omslutande box, vilket hellre ger en träff än missar en | reparera gallernätet, eller godta boxen |
| Placerade en fixtur inuti detaljen eller materialet | varning: detaljen "would sit inside the fixture" (skulle hamna inuti fixturen), eller materialet "would sink into the fixture" (skulle sjunka in i fixturen) | placera om den eller passa ihop den på nytt |
| Postning med en fixtur ritad inne i detaljen eller i det oskurna detaljämnet | fixturen "is drawn inside" detaljen eller detaljämnet, med en punkt | placera fixturen där den står i maskinen, eller rätta dess storlek, modellen eller detaljämnet |
| Fixtur för en senare uppställning ritad i detaljämne som en tidigare uppställning kan ha skurit | "not checked for steel inside the work", med fixturen och detaljämnet | kontrollera att fixturen står där detaljämnet är bortskuret |
| Chuckens spännback inuti materialet i en överförd uppställning | fixturen "stands inside the stock carried from" (står inuti materialet som förts över från) den tidigare uppställningen | flytta fixturen |
| En fixtur är modellerad över en glipa | fixturen "is modelled N mm over fixture ... and stands on nothing" | rätta höjderna, eller tryck på **Gap is right** i Issues |
| Skruvstycke anpassat innan den tidigare uppställningen planade dess anliggningssida | "the stock that 'NAME' leaves starts N mm over its floor" | **Seat on the stock** på dess rad i Issues |
| Ändrade detaljämnet efter att du hade anpassat skruvstycket | "the stock starts N mm over the parallels", eller "a jaw stands N mm off the stock" | **Seat on the stock** på dess rad i Issues |
| Anpassning i en uppställning vars tidigare operationer är inaktuella | detaljämnet som den tidigare uppställningen lämnar "is not known" | generera den operationen och anpassa sedan igen |
| G97 över chuckens märkvarvtal | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (roterar arbetsstycket med N rpm, över maxvarvtalet M rpm för fastspänningsdonen i uppställningen 'NAME') | sänk verktygets varvtal, eller ange chuckens verkliga märkvarvtal |
| Rotationen i C-axeln är över märkvärdet, eller ingen C-hastighet är angiven | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (roterar arbetsstycket i C-axeln ... över maxvärdet för fastspänningsdonen i uppställningen 'NAME'), eller "the machine states no C rate" (maskinen anger ingen C-hastighet) | ange chuckens verkliga märkvarvtal eller maskinens C-hastighet |
| Ändrade gapet på en importerad fixtur | "is not a built-in vise (an imported fixture has a fixed shape)" (är inte ett inbyggt skruvstycke; en importerad fixtur har en fast form) | modellera det gap som du ska använda, eller använd ett inbyggt skruvstycke |
| En gräns under 1 rpm eller över det tillåtna taket | "a workholding maximum must be at least 1 rpm" (ett maxvärde för fastspänningsdon måste vara minst ett varv per minut) | skriv in ett verkligt märkvarvtal |

## Utelämnas

Dubbar för dubbdockan och bearbetning av mjuka backar har inga egna modeller i CamCraft. Ett utstick som är kortare än ett skruvstyckes djup visar sig bara genom att verktygshållaren eller verktyget slår i backen, inte som ett eget meddelande.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=sv&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
