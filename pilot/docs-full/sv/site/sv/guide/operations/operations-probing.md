+++
title = "Sondning"
description = "Operationen Probe (sond): vad den hittar, dess inställningar och standardvärden, vad den skriver i programmet och skydden kring mätspetsen."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

Den här sidan är referensen för **Probe**, i gruppen **Drilling** i menyfliksområdet för [operationer](@/guide/operations/_index.md). För själva flikarna och vad ett klick väljer, se den sidan; för vad ett avvisande betyder i allmänhet, se [Att läsa ett avvisande](@/guide/reference/refusals.md).

Längder anges i mm (tum i ett tumdokument), matningar i mm/min (in/min).

Blått visar operationens förflyttning; streckad orange visar tillkörning och återdragning; grått visar arbetsstycket. Dessa scheman är inte genererade NC-banor och är inte skalenliga.

## Sond

<!-- catalog:examples:start -->
**Exempelfall**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vy av en sond som närmar sig en yta, mäter och backar undan.](../../../operation-paths.svg#Probe)

**Används för:** att mäta detaljen i maskinen med en beröringssond i spindeln och antingen ställa in ett arbetsoffset utifrån det den hittar eller kontrollera detaljen mot modellen. Den skär ingenting och avverkar inget material.

**Verktyget.** En beröringssond; allt annat avvisas: "a probe operation mounts a touch probe, not a ..." (en sondoperation använder en beröringssond, inte ...). Mätkulans diameter är verktygets diameter.

**Val i modellen.** Ett element på fliken Geometry ligger till grund för operationen; valet skriver in läget, riktningarna och den förväntade kontakten, och en enda ångring tar tillbaka det:

- en plan yta: en **Face**-avkänning mot dess utåtriktade normal;
- en rak kant: en **Edge**-avkänning mot sidoytan under den;
- ett hörn: ett **Outside corner**, en avkänning i X och en i Y;
- en rund vertikal vägg eller kant: en **Bore centre** eller **Boss centre**.

Det som sonden inte kan känna av på ett tillförlitligt sätt avvisas: "the picked face is not planar - a face touch needs a flat face" (den valda ytan är inte plan – en ytavkänning kräver en plan yta); "the picked face looks down - the stylus only descends in Z; probe it from a side" (den valda ytan är vänd nedåt – mätspetsen går bara nedåt i Z; känn av den från en sida); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (den valda ytan står ... snett mot X, Y och Z – en sond känner av längs en axel); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (den valda väggen är inte vertikal (en kon, avrundning eller lutande vägg) – centrum för en urborrning eller knast hittas på en vertikal rund vägg).

| Flik | Inställning | Standard |
|---|---|---|
| Geometry | Hitta | Yta (Kant, Ytterhörn, Urborrningens centrum, Knastens centrum, Rektangulär knast / liv, Rektangulär ficka / spår) |
| Geometry | Avkänningsriktning | -Z (ett hörn: avkänningsriktningar i X och Y, +Y för Y) |
| Geometry | Radie (urborrning / knast) | 10 |
| Geometry | Längd i X / Bredd i Y (rektangel) | 0 / 0 (0 hoppar över den axeln) |
| Geometry | Förväntad kontakt X / Y / Z | 0, 0, 0 (valet ställer in den) |
| Höjder | Frigångsplan (säkert plan) | 25 ovanför materialets ovansida |
| Stick | Säkerhetsavstånd vid anflygning | 5 |
| Stick | Sondavstånd | 1 |
| Stick | Tillbakagång | 1 |
| Stick | Djup under kanten / Indrag från hörnet | 3 / 5 |
| Matningar | Sökmatning / Mätmatning | 300 / 30 |
| Maskin | Resultat | Ställ in G54 (Rapportera och stoppa, Ställ in G54 till G59) |
| Maskin | Tolerans | 0.5 |

Varje avkänning består av en snabb sökning, en tillbakagång och en långsam mätande ny avkänning; ett centrum är medelvärdet av avkänningarna mot motstående väggar. En **rektangulär knast** (eller ett liv) känns av inåt utifrån, med två avkänningar tvärs över X och två tvärs över Y; en **rektangulär ficka** (eller ett spår) går man in i vid dess centrum och känner av utåt. En storlek på 0 hoppar över sin axel, så ett liv eller ett spår sonderas bara i en axel. En rektangel ger också storleksfelet för varje sonderad axel: avståndet mellan de två utlösningarna minus det nominella avståndet (mätkulan tar ut sig själv). Ett positivt värde innebär ett större element. Storleksfelet rapporteras endast; **Tolerance** gäller centrumet. **Probe distance** är en sökgräns bortom den förväntade kontakten, inte en målpunkt: sonden stannar där den får kontakt, och larmar om inget har löst ut den före dess.

**Vad den skriver.** Postprocessorn skriver varje avkänning som en sonderingsrörelse (skip), tillbakagången som en inkrementell förflyttning från den punkt där mätspetsen löste ut, och förflyttningarna mellan avkänningarna som skyddade förflyttningar som stannar vid en oväntad kontakt. Därefter resultatet: med **Set G54..G59** skrivs den funna positionen in i det arbetsoffsetet; med **Report and stop** ställs inget in. I båda fallen stoppar en funnen position som ligger längre än **Tolerance** från modellen programmet med ett meddelande, och en avkänning som inte hittar något ger larm.

**Värdena som ett Tormach-program (PathPilot) rapporterar.** Alla värden är i programmets enhet (tum i ett G20-program, mm i ett G21-program). Varje värde har en `DEBUG`-rad i statusvisningen som anger enheten; programmet stannar inte för den.

| Parameter | Hitta | Värde |
|---|---|---|
| `#190`, `#191` | alla lägen | avvikelsen för varje hittad axel, i ordningen X, Y, Z: den hittade positionen minus den förväntade positionen. En urborrning eller knast ger centrumfelet i X (`#190`) och i Y (`#191`) |
| `#192` | Centrum för urborrning, centrum för knast, en rektangel som sonderats i X och Y | felet i X-diametern (eller X-måttet): den uppmätta diametern över X-beröringarna minus två gånger **Radius**, eller för en rektangel den uppmätta längden minus **Length in X** |
| `#193` | Centrum för urborrning, centrum för knast, en rektangel som sonderats i X och Y | felet i Y-diametern (eller Y-måttet), på samma sätt över Y-beröringarna |

Ett positivt diameterfel är en urborrning eller en knast som är större än sitt nominella mått. Diametern är avståndet mellan de två motsatta utlösningarna plus mätstiftets kuldiameter (urborrning) eller minus den (knast). Kuldiametern är sondverktygets diameter. Diameterfelet rapporteras bara: ingen tolerans gäller för det, och det ändrar aldrig ett arbetsoffset. En rektangels måttfel är samma värde över dess två motsatta beröringar, och även på dess `DEBUG`-rad står det `DIA ERROR`. En rektangel som sonderats i bara en axel (ett liv eller ett spår) har en hittad axel: dess avvikelse är `#190` och dess måttfel är `#191`.

Postprocessorerna för Fanuc, Haas, Sinumerik, Mazak, Doosan DNM och Tormach skriver sondning. Postprocessorerna för Heidenhain och Carvera avvisar sondning. Ett postskript som inte kan skriva en sondningsrörelse avvisas med ett meddelande som namnger det ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused"). Postprocessorn för Tormach rapporterar måttfelen för en urborrning, en knast och en rektangel. De övriga postprocessorerna ställer in eller kontrollerar bara centrum.

**Skyddsspärrarna.**

- Varje rörelse med mätstiftet bedöms mot modellen: en kula som någonstans före eller efter den förväntade kontakten kommer närmare detaljen än sin radie är ett mätstift som drivs genom material. Detta flaggas som en överskärning, och postningen hålls inne. En modellerad sondkropp bedöms också ovanför mätstiftet.
- Ett sondavstånd över 2 mm flaggas ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)").

**Vanliga avvisningar:** "the back-off must not exceed the approach clearance" (tillbakagången får inte överskrida säkerhetsavståndet vid ansättningen); "probe feeds must be positive and the measuring feed no faster than the seek" (sondens matningar måste vara positiva och mätmatningen får inte vara snabbare än sökmatningen); "an edge is probed along X or Y, not Z" (en kant sonderas längs X eller Y, inte Z); "a corner takes one X touch and one Y touch" (ett hörn kräver en beröring i X och en i Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (en urborrning med radien ... mm har inte plats för en mätstiftskula på ... mm och dess tillbakagång); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (en rektangulär knast eller ficka behöver ett mått i X eller i Y; noll hoppar över en axel); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (en ficka som är ... mm bred i X har inte plats för en mätstiftskula på ... mm och dess tillbakagång); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (säkerhetsplanet Z ... går inte fritt från det sonderade elementet (överkant ...) med mätstiftets kula och ansättningen); "the probe tolerance must be positive" (sondens tolerans måste vara positiv); "the work offset to set must be one of G54..G59" (det arbetsoffset som ska ställas in måste vara ett i det angivna intervallet).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
