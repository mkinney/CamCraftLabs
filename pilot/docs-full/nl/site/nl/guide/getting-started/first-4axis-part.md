+++
title = "Uw eerste 4-assige werkstuk"
description = "Vier vlakke kanten en een dwarsgleuf in een ronde staaf frezen met de Tormach 770MX en de microARC 4, één geïndexeerd vlak per keer (3+1)."
weight = 6
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze handleiding maakt van begin tot eind één klein werkstuk op een **Tormach 770MX** met een **microARC 4**-draaitafel: een ronde staaf met een vlakke kant op elk van vier zijden en een dwarsgleuf in een daarvan. Het werk is *geïndexeerd*, ook 3+1 genoemd: de A-as draait de staaf naar een hoek en stopt, en daarna wordt een gewone 3-assige freesbewerking uitgevoerd. De A-as draait nooit tijdens het frezen.

U hebt het machinebestand `tormach-770mx-microarc4.mch` en de postprocessor `tormach.cps` nodig. Beide worden met CamCraft meegeleverd, als de machine `Tormach 770MX + microARC 4` en de postprocessor `Tormach PathPilot`.

Bijbehorende bestanden in de repository:

- `examples/first-4axis-part.camproj`: het voltooide project.
- `examples/models/first-4axis-part.obj`: het model van het voltooide werkstuk.
- `examples/first-4axis-part.nc`: het programma dat het project post. Elk G-code-fragment op deze pagina is uit dit bestand gekopieerd.

Open het project in de app met **Open**, of post het vanaf de [opdrachtregel](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

Continu 4-assig werk, waarbij A tijdens het frezen draait, is een andere opgave en wordt hier niet doorlopen. `tormach.cps` post het. Vier met de hand geschreven bewegingstests in de PathPilot-simulator bevestigen het gedrag van de besturing. Het geposte continue programma moet nog in de simulator worden uitgevoerd en op de hardware worden gecontroleerd. Zie [Uw eerste continue 4-assige programma](@/guide/getting-started/first-continuous-4axis-part.md), [Continu 4-assig](@/guide/multi-axis/continuous-4-axis.md) en [Wat de postprocessor weigert](#what-the-post-refuses) hieronder.

In deze doorloop staat de klauwplaat aan de linkerkant van de tafel. Voor een draaitafel aan de rechterkant, zie [Een draaitafel aan de rechterkant van de tafel](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Het werkstuk en hoe het wordt vastgehouden

Het ruwe materiaal is een 3/4 in ronde staaf van 6061-aluminium, minimaal 2.5 in lang. Span deze in de microARC 4-klauwplaat met 1.5 in buiten de klauwen. Elke gang is ondiep, dus een eerste run heeft een klein risico.

| Bewerking | Indexstand | Gereedschap | Gang |
|---|---|---|---|
| Vlakke kant A-90 | `G0 A-90` | T1, 1/4 in vlakke vingerfrees | Een vlakke kant 0.020 in onder de buitenhuid van de staaf |
| Vlakke kant A0 | `G0 A0` | T1 | Een vlakke kant 0.015 in onder de buitenhuid aan de bovenzijde |
| Vlakke kant A90 | `G0 A90` | T1 | Een vlakke kant 0.018 in onder de buitenhuid, tegenover A-90 |
| Vlakke kant A180 | `G0 A180` | T1 | Een vlakke kant 0.021 in onder de buitenhuid, tegenover A0 |
| Dwarsgleuf A0 | `G0 A0` | T2, 1/8 in vlakke vingerfrees | Een gleuf van 1/8 in breed dwars over de bovenste vlakke kant, 1/2 in vanaf het vrije uiteinde, 0.030 in onder de buitenhuid van de staaf |

De dwarsgleuf markeert het vlak dat bij A0 boven lag.

Elke vlakke kant heeft ronde uiteinden omdat het 1/4 in gereedschap deze in één gang langs de staaf maakt. Op de hartlijn van een vlakke kant steekt elk uiteinde 0.125 in uit voorbij het bereik van het midden van het gereedschap. Het model `first-4axis-part.obj` bevat deze ronde uiteinden.

CamCraft maakt niet voor elke hoek een aparte opspanning. Eén opspanning bevat alle vijf bewerkingen, en elke bewerking heeft een eigen indexstand. Zie [Geïndexeerd werk](@/guide/multi-axis/indexed.md) voor de regels achter deze pagina.

## Machine, postprocessor en eenheid

1. **Koppel de machine.** Klik in de browser op de rij **Machine**. Kies in de lijst **Library** `Tormach 770MX + microARC 4`. De machine wordt meteen gekoppeld. Het machinebestand vermeldt een draaitafel met de naam A rond X zonder begrenzing van de slag (PathPilot behandelt A als continu, zonder softwarelimiet). Het vermeldt ook `nose_to_axis` 10.6 (inches, van de spilneus tot de hartlijn van A bovenaan Z). De [controle van de zwaai bij het indexeren](@/guide/multi-axis/checks.md) gebruikt dat getal.
2. **Kies de postprocessor.** Klik in de browser op de rij **Post** en kies `Tormach PathPilot` in de lijst.
3. **Stel de eenheid in.** Kies op dezelfde pagina in de rij **Program units** voor **Inches**. De documenteenheid is ook de eenheid van het geposte programma, dus dit programma begint met `G20`.

## Model, ruw materiaal en nulpuntverschuiving

1. **Importeer het model.** Kies **File** > **Import model…** en kies `examples/models/first-4axis-part.obj`. Een OBJ-bestand heeft geen eenheid en CamCraft leest de getallen als millimeters. De pagina Stock toont de modelafmetingen: 1.5 x 0.75 x 0.75 in. De as van de staaf is de X-as. Het vrije uiteinde ligt op X 0 en de as gaat door Y 0, Z 0.
2. **Pas het uitgangsmateriaal aan.** Open het menu van de groep **Setup** (klik op de naam onder de knoppen) en kies {{ <icon name="tree-stock" /> }} **Stock**. Kies **Box** en **Around the model**, en zet **Add sides**, **Add top** en **Add bottom** op 0. Elke waarde wordt toegepast wanneer u het veld verlaat. Het uitgangsmateriaal is nu het blok waarin de ronde staaf past: **Length (X)** 1.5, **Width (Y)** 0.75 en **Height (Z)** 0.75, met (onder **Position and rotation**) **X center** -0.75, **Y center** 0 en **Z bottom** -0.375. Uitgangsmateriaal van het type Cylinder staat altijd langs Z en kan dus geen staaf langs X zijn. Het blok raakt de staaf op de vier vlakken die de job freest.
3. **Controleer de nulpuntverschuiving.** Klik op {{ <icon name="tree-wcs" /> }} **Origin**. Laat **X origin**, **Y origin** en **Z origin** op 0 staan. De nulpuntverschuiving G54 (de oorsprong van het programma) ligt dan aan het vrije uiteinde van de staaf, op de hartlijn van A.

De nulpuntverschuiving moet op de hartlijn van A liggen. `tormach.cps` schrijft elke geïndexeerde gang in het coördinatenstelsel van het geroteerde werkstuk, en dat is alleen juist als G54 Y0 en Z0 op de lijn liggen waar het werkstuk om draait. Op de machine:

- Zet G54 X0 op het kopvlak aan het vrije uiteinde van de staaf.
- Zet G54 Y0 op de hartlijn: tast beide zijkanten van de staaf aan en neem het midden.
- Zet G54 Z0 op de hartlijn: raak de bovenkant van de staaf aan en trek de straal, 0.375 in, af. Z0 is het midden van de staaf, niet de bovenkant.
- Zet bij A0 een streep op de bovenkant van de staaf. De dwarsgleuf moet door die streep snijden.

## Gereedschap

Klik op {{ <icon name="tools" /> }} **Tools**, daarna op **New...** en **New tool…**. De editor begint met een vingerfrees. Maak twee gereedschappen:

| Veld | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Voeding (in/min) | 15 | 8 |

T1 is een vlakke vingerfrees van 1/4 in. Het vlakke uiteinde maakt elke ondiepe aanvlakking in één gang. T2 is een vlakke vingerfrees van 1/8 in. De diameter komt overeen met de breedte van de dwarsgleuf. Houd de opgeslagen namen `EM 1/4` en `EM 1/8` uit de tabel hierboven aan.

Kies voor elk gereedschap **Add tool**. De gereedschappen worden gepost als T1 en T2, in de volgorde van de lijst. Als de gereedschapstabel van uw machine andere nummers gebruikt, stel dan bij elk gereedschap **Tool number** in (0 neemt het volgende ongebruikte nummer). Zie [Gereedschappen en gereedschapsbibliotheken](@/guide/set-up/tools.md).

## De vijf bewerkingen

Elke bewerking is een {{ <icon name="op-slot" /> }} **Slot** uit de groep **2D** van het lint: één rechte gang tussen twee ingetypte punten. Voor elke rij van de onderstaande tabellen:

1. Voeg een **Slot** toe. Stel **Tool** in en laat **Source** op Stock staan.
2. Klik op **Rename**, typ de naam en kies **Apply name**.
3. Typ op het tabblad **Geometry** de twee eindpunten in de sectie **Manual** (**A X**, **A Y**, **B X**, **B Y**) en de **Slot width**.
4. Stel op het tabblad **Heights** de drie hoogtes en de **Stepdown** in. Zet voor elke hoogte **From** op **Top of stock** en typ de **Offset**.
5. Vink op het tabblad **Heights** voor een geïndexeerd vlak **Tilted plane (3+2)** aan en typ **Tool axis A** en **Tool axis B**. Laat **Plane origin X**, **Plane origin Y** en **Plane origin Z** op 0 staan: de oorsprong van het vlak ligt dan op de hartlijn van A. De aanvlakking bij A0 en de dwarsgleuf hebben geen helling nodig.
6. Typ op het tabblad **Feeds** de **Feed** en de **Plunge feed**.
7. Klik op {{ <icon name="act-generate" /> }} **Generate**.

De indexering van elke bewerking:

| Bewerking | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Vlakke kant A-90 | EM 1/4 | aan | -90 | 0 |
| Vlakke kant A0 | EM 1/4 | uit | | |
| Vlakke kant A90 | EM 1/4 | aan | 90 | 0 |
| Vlakke kant A180 | EM 1/4 | aan | 0 | 180 |
| Dwarsgleuf A0 | EM 1/8 | uit | | |

De gang van elke bewerking (inch):

| Bewerking | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Vlakke kant A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Vlakke kant A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Vlakke kant A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Vlakke kant A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Dwarsgleuf A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Laat de andere instellingen op hun standaardwaarden staan. Bij een nieuwe bewerking staat **Coolant** op Flood, dus het programma schrijft `M8`.

Drie feiten verklaren deze getallen:

- **De bovenkant van het materiaal is op elk vlak gelijk.** Een gekantelde bewerking meet haar hoogtes langs de gereedschapsas vanaf de oorsprong van het vlak. De oorsprong van het vlak ligt op de hartlijn van A en het blok materiaal is daarop gecentreerd, dus de bovenkant van het materiaal ligt op alle vier de vlakken 0.375 in van de hartlijn. Elke aanvlakking gebruikt een andere verschuiving voor de bodem.
- **De uiteinden van de gleuf worden in het gekantelde vlak ingetypt.** Voor A-90, A90 en A 0 B 180 is de X van het vlak de X van de machine, langs de staaf. Gebruik het X-bereik voor dat vlak, met Y op beide uiteinden op nul.
- **Het vlak tegenover de bovenkant is A 0, B 180.** De pagina accepteert voor **Tool axis A** alleen waarden van -90 tot 90; een hoek buiten `-90..90` wordt geweigerd met een melding die de naam ervan noemt en naar A 0, B 180 verwijst. Typ voor dat vlak A 0 en B 180. De machinecontrole en de postprocessor lezen deze stand als A180.

Een gekantelde bewerking gebruikt ingetypte geometrie of een heel model. Ze weigert een aangeklikt vlak of een aangeklikte rand: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (een gekanteld vlak kan nog geen aangeklikte selectie indexeren; kies in plaats daarvan een heel model). Daarom gebruikt dit werkstuk ingetypte gleuven.

<a id="check-it"></a>

## Controleer het

Klik op {{ <icon name="act-show-paths" /> }} **Paths** en bekijk elke gereedschapsbaan: één gang langs elk van de vier vlakken, en één gang dwars over de bovenkant.

Wanneer u post, voert CamCraft deze controles uit op het geïndexeerde programma:

- **De machinecontrole.** Elke A-hoek moet binnen de slag liggen die het machinebestand opgeeft.
- **De zwaai bij het indexeren.** Vóór elke indexering zet het programma Z omhoog tot het einde van de slag. De controle gaat na of de punt van het gereedschap met een marge van 5 mm vrij blijft van de straal die het materiaal en het werkstuk bestrijken wanneer A draait. Ze gebruikt `nose_to_axis` uit het machinebestand. Ze kent uw klauwplaat en de klauwen ervan niet. Ze moet ook weten waar G54 ligt ten opzichte van de hartlijn van A. Klik op de rij **Machine** van de opspanning en vink **This setup states its WCS origin from the rotary pivot** aan. X, Y en Z beginnen op 0: G54 Y0 Z0 ligt in deze opgave op de hartlijn van A, dus laat ze zo staan. Zonder dit wordt het posten geweigerd (`rotary pivot not stated`).
- **Schacht en houder.** De schacht en de houder van het gereedschap worden langs de gekantelde bewegingen getoetst aan het materiaal en het werkstuk.

De weergave van het materiaal kan de materiaalafname door het gekantelde gereedschap tonen. Het oordeel over het materiaal beoordeelt geen gekanteld programma. Een beeld van {{ <icon name="act-simulate" /> }} **Simulate** is geen controle op ongewenst insnijden in het werkstuk. **Deviate** en het resultaat van het posten melden dat het materiaal niet is beoordeeld. Het resultaat van het posten meldt:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Dit is een mededeling dat het materiaal niet is beoordeeld. Het betekent niet dat de controle is geslaagd. Het programma wordt nog steeds gepost. Het bewijs voor dit werkstuk is de PathPilot-simulator en een lege snede, hieronder. Zie [Controles](@/guide/multi-axis/checks.md).

## Post het programma

Klik op {{ <icon name="act-post" /> }} **Post** en sla `first-4axis-part.nc` op. De statusregel meldt de vijf bewerkingen en herhaalt de waarschuwing "did not judge" (niet beoordeeld). Wilt u bij elke NC-regel commentaar krijgen, vink dan eerst **Explain G-code (add a comment to each block)** aan op de pagina Post.

Het programma begint in inches, wisselt naar T1 en voert de eerste indexering uit:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Lees het in deze volgorde:

- **De indexering.** `G53 G0 Z0` zet Z omhoog tot het einde van de slag. Daarna draait `G0 A-90` de tafel; er staat niets anders op die regel. Op geen enkele snijbeweging staat een A-woord.
- **De twee opmerkingen** vóór de eerste indexering vertellen de operator waar G54 moet liggen, en dat het programma geen code voor de klem schrijft. De microARC 4 heeft geen klem.
- **De gang.** Na de indexering is Z de afstand tot de hartlijn. Bij A-90 beweegt het midden van het gereedschap van X-0.9 naar X-0.4 op Z0.355. De buitenkant van de staaf op Z0.375 is de bovenkant van het materiaal.
- De spil blijft draaien. De vier aanvlakkingen gebruiken T1 bij 6000 rpm. Daartussen schrijft het programma geen `M5`, geen nieuwe `S6000 M3` en geen `M9`. Alleen bij de indexering gaat Z omhoog tot het einde van de slag.

Elke indexering brengt het bijbehorende vlak naar het gereedschap. Vergelijk de X-eindpunten en de Z-hoogte in de twee `G1`-regels van elke aanvlakking. Y blijft nul, omdat elke gang over het midden van het vlak loopt. De stand A 0, B 180 wordt gepost als A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

De dwarsgleuf wisselt naar T2. De gereedschapswissel begint met `G30`, en een `G30` zonder aswoorden beweegt elke as naar de opgeslagen G30-positie, ook A. Daarom geeft de bewerking na de gereedschapswissel haar indexering opnieuw op:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

De gleuf gaat in stappen van 0.010 in omlaag tot Z0.345, en het programma eindigt met Z aan het bovenste einde van de slag. Het schrijft aan het einde geen `G30` en geen A-beweging. De laatste bewerking staat op A0, dus de tafel blijft op A0 staan:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Test het in de PathPilot-simulator

De materiaalsimulatie van CamCraft beoordeelt dit programma niet, dus draai het vóór de machine in een PathPilot-simulator. De PathPilot HUB van Tormach heeft een 770MX-simulator.

1. Start een 770MX-simulator. Selecteer in de instellingen van PathPilot de microARC 4 als 4e as. De documenten van Tormach over de microARC 4 geven de stappen.
2. Voer T1 en T2 in de gereedschapstabel in, elk met een lengte.
3. Stel G54 zo in dat het programma ruimte heeft: Z0 is het midden van de staaf, en de gangen liggen op ongeveer Z0.36.
4. Laad `first-4axis-part.nc` en voer het uit.

Controleer deze punten:

- Het programma wordt zonder fout geladen en loopt door tot `M30`.
- Er zijn vijf regels voor de indexering, in deze volgorde: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` is de regel vóór elke indexering, en Z staat aan het bovenste einde van de slag wanneer A draait.
- A draait alleen op zijn eigen regel. De A-positie verandert niet tijdens een `G1`-beweging.
- Bij elke A-hoek volgt de aanvlakking het X-bereik en de Z-hoogte voor dat vlak.

## Op de machine

De simulator toont niet uw klauwplaat, uw gereedschapslengtes of de richting waarin uw tafel draait. Voer deze stappen in deze volgorde uit:

1. **Controleer de richting van A.** Voer in MDI, met het gereedschap ruim vrij, vanaf A0 `G0 A90` uit. De kant van de staaf die naar u toe wees (de voorkant), moet naar boven komen. Als de achterkant naar boven komt, stop dan: de richting is omgekeerd voor deze postprocessor. Voer het programma niet uit.
2. **Controleer de moer van de spantang ten opzichte van de klauwplaat.** De aanvlakking A90 reikt het verst richting de klauwplaat. Het midden van het gereedschap komt daar tot X-1 op Z0.357. Controleer de veiligheidsafstand van de moer op die positie, waarbij 1.5 in van de staaf uit de klauwen steekt.
3. **Controleer de zwaairuimte boven in Z.** Jog Z naar boven (`G53 G0 Z0`) en zorg ervoor dat de punt van het gereedschap en de moer gedurende één volle omwenteling van A vrij blijven van de staaf, de klauwplaat en de klauwen. De zwaaicontrole van de indextafel kent alleen het uitgangsmateriaal en het werkstuk.
4. **Ken uw G30-positie.** Elke gereedschapswissel gaat naar de opgeslagen G30-positie, en A kan daar draaien. Houd de opgeslagen G30 Z boven aan de slag, en zorg ervoor dat het gereedschap bij de opgeslagen A vrij blijft van het werkstuk.
5. **Eerst een lege snede.** Verplaats G54 Z 1 in omhoog en draai het programma met een lage voeding en een lage ijlgang-override, NC-regel voor NC-regel (single block). Let op elke `G0 A`-regel.
6. **Frezen.** Zet daarna G54 Z terug en frees het werkstuk. Houd een hand op de voedingsstop (feed hold). Meet bij X-0.68 in 0.712 in over de vlakke kanten A-90 en A90. Meet bij X-0.35 in 0.714 in over de vlakke kanten A0 en A180.

<a id="what-the-post-refuses"></a>

## Wat de post weigert

`tormach.cps` draait A als een indextafel tussen de bewerkingen. Hij post ook een bewerking die A draait terwijl er gefreesd wordt (doorlopend 4-assig, bijvoorbeeld Rotary Parallel): A telt door voorbij 360, en de bewegingen die A draaien, lopen in `G93`. In de volgende gevallen weigert hij, noemt hij het geval in de melding en schrijft hij geen bestand:

| Geval | De weigeringsmelding bevat |
|---|---|
| A verandert binnen één bewerking, maar het machinebestand vermeldt geen snelheid voor A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A blijft in één richting draaien tot voorbij de slag van A (A telt door, PathPilot laat de telling niet opnieuw beginnen) | `A counts on through 360` |
| Een helling die een A-as om X niet kan maken (een kanteling in B of C) | `the A axis about X cannot reach it` |
| Een A-hoek buiten de slag in het machinebestand | `is beyond the A axis travel` |
| Een boog in een geïndexeerde bewerking | `arc on an indexed A` ... `the indexed frame posts lines only` |

Doorlopende 4-assige uitvoer voor de microARC 4 wordt ondersteund. Vier met de hand geschreven bewegingstests in de PathPilot-simulator bevestigen het gedrag van de besturing. Voor het geposte doorlopende programma zijn nog een run in de simulator en een controle op de hardware nodig. Draai met een doorlopend programma eerst langzaam een lege snede voordat u ermee gaat frezen.

Andere beperkingen van geïndexeerd werk op dit moment:

- Drill accepteert geen helling, dus een gat in een zijvlak is geen boorcyclus. Zie [Geïndexeerd werk](@/guide/multi-axis/indexed.md).
- De materiaalsimulatie beoordeelt een programma met een helling niet (zie hierboven).

## Nog toe te voegen afbeeldingen

Headless vastleggen van de UI is beschikbaar. Deze afbeeldingen voor de handleiding moeten nog worden vastgelegd en gecontroleerd:

- De staaf, het materiaalblok en de nulpuntverschuiving op de hartlijn van A.
- Het tabblad Heights met **Tilted plane (3+2)** aangevinkt voor Flat A90.
- De vijf gereedschapsbanen met **Paths** ingeschakeld.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
