+++
title = "Meten met de sonde"
description = "De bewerking Probe (sonde): wat die vindt, de instellingen en standaardwaarden, wat die in het programma schrijft en de beveiligingen rond de taststift."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze pagina is het naslagwerk voor **Probe**, in de groep **Drilling** van het lint [bewerkingen](@/guide/operations/_index.md). Zie die pagina voor de tabbladen zelf en voor wat een klik selecteert; zie [Een weigering lezen](@/guide/reference/refusals.md) voor wat een weigering in het algemeen betekent.

Lengtes zijn in mm (inches in een inchdocument), voedingen in mm/min (in/min).

Blauw toont de verplaatsing van de bewerking; gestreept oranje toont het aanlopen en terugtrekken; grijs toont het werkstuk. Deze schema's zijn geen gegenereerde NC-banen en hebben geen schaal.

## Probe (sonde)

<!-- catalog:examples:start -->
**Voorbeelden**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Aanzicht van een sonde die een oppervlakte nadert, meet en zich terugtrekt.](../../../operation-paths.svg#Probe)

**Doel:** het stuk op de machine meten met een meetsonde in de spil, en daarna óf een nulpuntverschuiving instellen op basis van wat de sonde vindt, óf het stuk met het model vergelijken. De bewerking verspaant niets en verwijdert geen materiaal.

**Het gereedschap.** Een meetsonde; al het andere wordt geweigerd: "a probe operation mounts a touch probe, not a ..." (een sondebewerking gebruikt een meetsonde, niet een ...). De diameter van de kogel van de taststift is de diameter van het gereedschap.

**Selecties.** Eén kenmerk op het tabblad Geometry vormt het uitgangspunt van de bewerking; de selectie schrijft de modus, de richtingen en het verwachte contact, en met één keer ongedaan maken draait u dit terug:

- een plat vlak: een **Face**-aanraking tegen de naar buiten gerichte normaal;
- een rechte rand: een **Edge**-aanraking op het zijvlak eronder;
- een hoek: een **Outside corner**, één aanraking in X en één aanraking in Y;
- een ronde verticale wand of rand: een **Bore centre** of **Boss centre**.

Wat de sonde niet betrouwbaar kan aanraken, wordt geweigerd: "the picked face is not planar - a face touch needs a flat face" (het gekozen vlak is niet vlak - een aanraking van een vlak vereist een plat vlak); "the picked face looks down - the stylus only descends in Z; probe it from a side" (het gekozen vlak is naar beneden gericht - de taststift daalt alleen in Z; meet het met de sonde vanaf een zijkant); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (het gekozen vlak staat scheef ten opzichte van X, Y en Z - een sonde raakt langs een as aan); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (de gekozen wand is niet verticaal (een kegel, afronding of schuine wand) - het midden van een boring of nok wordt op een verticale ronde wand gevonden).

| Tabblad | Instelling | Standaard |
|---|---|---|
| Geometrie | Zoeken | Vlak (Rand, Buitenhoek, Midden van boring, Midden van nok, Rechthoekige nok / dam, Rechthoekige pocket / gleuf) |
| Geometrie | Aanraken in de richting | -Z (een hoek: aanraakrichtingen in X en Y, +Y voor Y) |
| Geometrie | Radius (boring / nok) | 10 |
| Geometrie | Lengte in X / Breedte in Y (rechthoek) | 0 / 0 (0 slaat die as over) |
| Geometrie | Verwacht contact X / Y / Z | 0, 0, 0 (de selectie stelt dit in) |
| Hoogtes | Veiligheidsafstand (veilig vlak) | 25 boven de bovenkant van het ruwe materiaal |
| Gangen | Veiligheidsafstand bij benadering | 5 |
| Gangen | Sondeafstand | 1 |
| Gangen | Terugtrekafstand | 1 |
| Gangen | Diepte onder rand / Inspringing vanaf hoek | 3 / 5 |
| Voedingen | Zoekvoeding / Meetvoeding | 300 / 30 |
| Machine | Resultaat | G54 instellen (Melden en stoppen, G54 tot G59 instellen) |
| Machine | Tolerantie | 0.5 |

Elke aanraking bestaat uit snel zoeken, terugtrekken en langzaam opnieuw meten; een middelpunt is het gemiddelde van de aanrakingen van tegenoverliggende wanden. Een **rechthoekige nok** (of een dam) wordt van buitenaf naar binnen aangeraakt, met twee aanrakingen in X en twee in Y; een **rechthoekige pocket** (of een gleuf) wordt in het midden binnengegaan en naar buiten toe aangeraakt. Een maat van 0 slaat de bijbehorende as over, dus een dam of een gleuf wordt maar in één as met de sonde gemeten. Een rechthoek geeft ook de maatfout op elke gemeten as: de afstand tussen de twee schakelpunten min de nominale afstand (de kogel van de taststift valt daarbij weg). Een positieve waarde betekent een groter kenmerk. De maatfout wordt alleen gemeld; **Tolerance** geldt voor het middelpunt. De **Probe distance** is een zoekgrens voorbij het verwachte contact, geen bestemming: de sonde stopt waar die aanraakt, en geeft een alarm als er tegen dat punt niets schakelt.

**Wat de bewerking schrijft.** De postprocessor schrijft elke aanraking als een meetbeweging (skip), het terugtrekken als een incrementele beweging vanaf de plaats waar de taststift heeft geschakeld, en de bewegingen tussen de aanrakingen als beveiligde bewegingen die bij een onverwacht contact stoppen. Daarna volgt het resultaat: met **Set G54..G59** wordt de gevonden positie in die nulpuntverschuiving geschreven; met **Report and stop** wordt niets ingesteld. In beide gevallen stopt een gevonden positie die verder dan **Tolerance** van het model ligt het programma met een melding, en een aanraking die niets vindt, geeft een alarm.

**De waarden die een Tormach-programma (PathPilot) meldt.** Alle waarden staan in de eenheid van het programma (inch in een G20-programma, mm in een G21-programma). Elke waarde heeft een `DEBUG`-regel in de statusweergave die de eenheid noemt; het programma stopt er niet voor.

| Parameter | Zoeken | Waarde |
|---|---|---|
| `#190`, `#191` | elke modus | de afwijking van elke gevonden as, in de volgorde X, Y, Z: de gevonden positie min de verwachte positie. Een boring of nok geeft de middelpuntsfout in X (`#190`) en in Y (`#191`) |
| `#192` | Midden van boring, Midden van nok, een rechthoek die in X en Y is gemeten | de diameterfout (of maatfout) in X: de gemeten diameter over de aanrakingen in X min tweemaal de **Radius**, of voor een rechthoek de gemeten lengte min **Length in X** |
| `#193` | Midden van boring, Midden van nok, een rechthoek die in X en Y is gemeten | de diameterfout (of maatfout) in Y, op dezelfde manier over de aanrakingen in Y |

Een positieve diameterfout betekent een boring of een nok die groter is dan de nominale maat. De diameter is de afstand tussen de twee tegenoverliggende schakelpunten plus de diameter van de kogel van de taststift (boring) of min die diameter (nok). De kogeldiameter is de diameter van het sondegereedschap. De diameterfout wordt alleen gemeld: er geldt geen tolerantie voor, en die fout wijzigt nooit een nulpuntverschuiving. De maatfout van een rechthoek is dezelfde waarde over de twee tegenoverliggende aanrakingen, en de `DEBUG`-regel ervan vermeldt ook `DIA ERROR`. Een rechthoek die maar in één as is gemeten (een dam of een gleuf), heeft één gevonden as: de afwijking ervan is `#190` en de maatfout is `#191`.

De postprocessors van Fanuc, Haas, Sinumerik, Mazak, Doosan DNM en Tormach schrijven sondebewegingen. De postprocessors van Heidenhain en Carvera weigeren het meten met de sonde. Een postscript dat geen sondebeweging kan schrijven, wordt geweigerd met vermelding van de naam ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (meten met de sonde: dit postscript definieert onProbeMove niet - het kan geen meetbeweging (skip) schrijven, dus de sondebewerking wordt geweigerd)). De postprocessor van Tormach meldt de maatfouten van een boring, een nok en een rechthoek. De andere postprocessors stellen alleen het middelpunt in of controleren het.

**De beveiligingen.**

- Elke beweging van de taststift wordt aan de hand van het model beoordeeld: een kogel die ergens vóór of na het verwachte contact dichter dan zijn radius bij het stuk komt, is een taststift die door materiaal wordt gedreven; dit wordt gemarkeerd als een beschadiging van het stuk (gouge) en de postprocessor wordt tegengehouden. Een gemodelleerde sondebody wordt boven de taststift ook beoordeeld.
- Een sondeafstand van meer dan 2 mm wordt gemarkeerd ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (sondeafstand bij de genoemde beweging: de zoekbeweging kan zo ver voorbij het verwachte contact doorlopen, verder dan de overloop die een taststift betrouwbaar aankan (de postprocessor wordt niet tegengehouden))).

**Veelvoorkomende weigeringen:** "the back-off must not exceed the approach clearance" (de terugtrekafstand mag niet groter zijn dan de veiligheidsafstand bij het aanlopen); "probe feeds must be positive and the measuring feed no faster than the seek" (de voedingen van de sonde moeten positief zijn en de meetvoeding niet sneller dan de zoekvoeding); "an edge is probed along X or Y, not Z" (een rand wordt met de sonde langs X of Y gemeten, niet Z); "a corner takes one X touch and one Y touch" (een hoek vraagt één aanraking in X en één in Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (een boring met deze radius heeft geen ruimte voor de tasterkogel en de terugtrekafstand ervan); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (een rechthoekige nok of kamer heeft een maat in X of in Y nodig; nul slaat een as over); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (een kamer met deze breedte in X heeft geen ruimte voor de tasterkogel en de terugtrekafstand ervan); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (het veilige vlak in Z ligt niet ver genoeg boven het te meten kenmerk om de tasterkogel en de aanloop vrij te houden); "the probe tolerance must be positive" (de tolerantie van de sonde moet positief zijn); "the work offset to set must be one of G54..G59" (de in te stellen nulpuntverschuiving moet een van de genoemde zijn).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
