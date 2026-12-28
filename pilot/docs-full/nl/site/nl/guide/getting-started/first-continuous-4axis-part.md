+++
title = "Uw eerste doorlopende 4-assige programma"
description = "Stel een Rotary Parallel-programma in voor de Tormach 770MX en de microARC 4, post het en draai een lege snede, met de A-as draaiend tijdens de voedingsbewegingen."
weight = 7
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze handleiding doorloopt één kleine opgave van begin tot eind op een **Tormach 770MX** met een **microARC 4**-draaitafel: een Rotary Parallel-gang langs een ronde staaf. Het werk is *doorlopend* 4-assig: de A-as draait binnen de bewerking, en bij sommige voedingsbewegingen draait hij samen met X, Y en Z. Voor *geïndexeerd* werk, waarbij A vóór elke gang stopt, zie [Uw eerste 4-assige werkstuk](@/guide/getting-started/first-4axis-part.md).

**Draai met dit programma eerst een lege snede voordat u er een staaf mee freest.** De handleiding behandelt een run in de PathPilot-simulator en een lege snede zonder staaf in de klauwplaat, en pas daarna het frezen. Die twee runs bewijzen wat bij een doorlopend programma eerst bewezen moet worden: dat de besturing de A-woorden, de `G93`-voedingen en de terugkeer naar `G94` leest zoals de post ze heeft geschreven.

De staaf loopt voorbij het model door tot in de klauwen van de klauwplaat. Rotary Parallel slaat daarom het eindvlak van het model aan de kant van de klauwplaat over: een gang omlaag langs dat vlak zou dwars door de staaf frezen. Zie [Het eindvlak aan de kant van de klauwplaat](#the-chuck-side-end-face).

De doorlopende uitvoer van `tormach.cps` is geschreven op basis van vier testbewegingen in de PathPilot-simulator. Er is nog geen volledig programma in de simulator of op een machine gedraaid.

U hebt het machinebestand `tormach-770mx-microarc4.mch` en de postprocessor `tormach.cps` nodig. Beide worden met CamCraft meegeleverd, als de machine `Tormach 770MX + microARC 4` en de postprocessor `Tormach PathPilot`.

Bijbehorende bestanden in de repository:

- `examples/first-continuous-4axis-part.camproj`: het voltooide project.
- `examples/models/first-continuous-4axis-part.obj`: het model.
- `examples/first-continuous-4axis-part.nc`: het programma dat het project post. Elk G-codefragment op deze pagina is uit dit bestand gekopieerd.

Open het project in de app met **Open**, of post het vanaf de [opdrachtregel](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

In deze doorloop staat de klauwplaat aan de linkerkant van de tafel. Voor een draaitafel aan de rechterkant, zie [Een draaitafel aan de rechterkant van de tafel](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## De opgave en hoe de staaf wordt vastgehouden

Het uitgangsmateriaal is een ronde staaf van 3/4 in in de klauwplaat van de microARC 4, die 2 in uit de klauwen steekt. Het model is een eenvoudige cilinder, 0.680 in in doorsnede en 1.25 in lang, aan het vrije uiteinde van de staaf. Eén bewerking, een Rotary Parallel-gang met een vingerfrees van 1/8 in van het type kogelfrees, doet de nabewerking van het model.

![Zij- en eindaanzicht van de staaf in de klauwplaat: G54 X0 op het vrije eindvlak, Y0 en Z0 op de hartlijn van A, en het model als gestreepte omtrek.](../../../guide-pictures/first-continuous-4axis-setup.svg)

De as van de staaf is de X-as, omdat de microARC 4 om X draait. De nulpuntverschuiving G54 ligt aan het vrije uiteinde van de staaf, op de hartlijn van A.

## Machine, postprocessor en eenheid

1. **Monteer de machine.** Klik in de browser op de rij **Machine**. Kies in de lijst **Library** `Tormach 770MX + microARC 4`.
2. **Kies de postprocessor.** Klik in de browser op de rij **Post** en kies `Tormach PathPilot` in de lijst.
3. **Stel de eenheid in.** Kies op dezelfde pagina in de rij **Program units** voor **Inches**. Dit programma begint met `G20`.

Het machinebestand vermeldt vier dingen over de A-as. Vergelijk elk daarvan met uw machine voordat u op een programma vertrouwt:

| In het machinebestand | Waarde | Waardoor het wordt gebruikt |
|---|---|---|
| Een draaitafel om X | `axis` 1, 0, 0 | De as die voor de bewerking is bepaald, moet op deze lijn liggen. De geposte letter is A. |
| Slag van A | Niet vermeld | Het meegeleverde bestand staat doorlopende A-tellingen toe. Het geeft geen positielimiet voor A aan de machinecontrole of de post. |
| `nose_to_axis` | 10.6 (inch) | De [zwaaicontrole van de indextafel](@/guide/multi-axis/checks.md). Het is de catalogusafstand van de spilneus tot de hartlijn van A boven in Z. |
| A `max_normal_speed` | 360 (graden per minuut) | De post begrenst elke draaiing van A tot deze snelheid. Een machinebestand zonder snelheid voor A wordt geweigerd. |

De A-snelheid van 360 graden per minuut is de snelheid waarmee de PathPilot-simulator de testbewegingen heeft uitgevoerd. Het is geen cijfer van Tormach. De slag van A is niet vermeld, niet in het meegeleverde bestand en niet in dit voorbeeldproject. Dit verifieert niet de instellingen van PathPilot of de kabels en werkstukhouders van de machine. Als uw machine andere waarden heeft, bewerk dan een kopie van het machinebestand: zie [Machinetypen](@/guide/check-and-post/machines.md).

## Model, ruw materiaal en nulpuntverschuiving

1. **Importeer het model.** Kies **File** > **Import model…** en kies `examples/models/first-continuous-4axis-part.obj`. Een OBJ-bestand heeft geen eenheid en CamCraft leest de getallen erin als millimeters. De as van het model is de X-as. Het vrije uiteinde ligt op X 0 en de as gaat door Y 0, Z 0.
2. **Stel het uitgangsmateriaal in.** Open het menu van de groep **Setup** (klik op de naam onder de knoppen) en kies {{ <icon name="tree-stock" /> }} **Stock**. Kies **Box** en **Fixed size**. Typ **Length (X)** 2, **Width (Y)** 0.75 en **Height (Z)** 0.75, daarna onder **Position and rotation** **X center** -1, **Y center** 0 en **Z bottom** -0.375. Elke waarde wordt toegepast wanneer u het veld verlaat. Het blok is de 2 in staaf die uit de klauwen steekt. Uitgangsmateriaal van het type Cylinder staat altijd langs Z, dus het kan geen staaf langs X zijn.
3. **Controleer de nulpuntverschuiving.** Klik op {{ <icon name="tree-wcs" /> }} **Origin**. Laat **X origin**, **Y origin** en **Z origin** op 0 staan.

U geeft CamCraft niet op waar de draaitafel staat. Een draaitafelbewerking bepaalt de omwentelingsas uit het model, en die as moet op de lijn van de A-as van de machine liggen. De post draait daarna elk punt om de nulpuntverschuiving. Daarom moeten G54 Y0 en Z0 op de lijn liggen waar de tafel om draait. Op de machine:

- Zet G54 X0 op het kopvlak aan het vrije uiteinde van de staaf.
- Bepaal de hartlijn van A in Y: tast met een meetklok de twee zijden van een ronde staaf in de klauwplaat af en neem het midden. Stel G54 Y0 daar in.
- Bepaal de hartlijn van A in Z: raak de bovenkant van de staaf aan en trek de straal ervan, 0.375 in, af. Stel G54 Z0 daar in. Z0 is het midden van de staaf, niet de bovenkant.
- Controleer het: draai A 180 graden en meet de staaf opnieuw met de meetklok. Als de twee aflezingen verschillen, loopt de staaf niet zuiver rond in de klauwplaat, en de helft van het verschil is de fout van uw hartlijn.
- Stel A in op 0 waar u dat wilt. Deze opgave heeft geen kenmerk dat een bepaalde hoek vereist, maar de eerste A-beweging van het programma is absoluut.

## Het gereedschap

Gebruik een vingerfrees van 1/8 in van het type kogelfrees. De afgeronde punt ervan volgt de radiale contactpunten van de gang. Rotary Parallel plant ook met een vlakke vingerfrees of een bull-nose-gereedschap, maar zo'n programma kan nog niet worden gepost: het materiaal dat het laat staan, wordt niet gemeten. Gebruik voor een werkstuk dat u wilt frezen het gereedschap van het type kogelfrees.

Klik op {{ <icon name="tools" /> }} **Tools**, daarna op **New...** en **New tool…**. Stel **Type** in op **Ball nose** en typ deze waarden:

| Veld | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Voeding (in/min) | 8 |

Kies **Add tool**. Het toerental en de voedingen in dit project zijn de getallen van het voorbeeld. Ze zijn geen aanbeveling voor uw machine, gereedschap of materiaal.

De spaangroef is langer dan de straal van de staaf, 0.375 in, omdat het gereedschap langs het vrije eindvlak omlaaggaat tot de hartlijn van A. Zie [Controleer het](#check-it).

## De bewerking

Voeg een {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** toe vanuit de groep **Multi-axis** van het lint. Stel **Tool** ervan in op `BN 1/8`, de vingerfrees van het type kogelfrees, en **Source** op het model, `first-continuous-4axis-part`. Klik op **Rename**, typ `Journal` en kies **Apply name**. Stel daarna deze waarden in:

| Tabblad | Instelling | Waarde |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (zet **Auto** uit) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | aan |

Klik op {{ <icon name="act-generate" /> }} **Generate**.

Deze punten lichten de getallen toe:

- **De veiligheidsafstand is een straal.** Rotary Parallel leest **Clearance Z** als een afstand tot de as van de staaf. 0.875 in is 1/2 in buiten de mantel van de staaf. Het gereedschap gaat naar buiten tot deze straal voordat A tussen twee gangen draait.
- **Boven en onder behouden de hele staaf.** **Bottom Z** is het laagste punt waar het gereedschap de staaf raakt zoals die ligt. Bij -0.375 gaan de gangen helemaal rond de staaf. Een Bottom Z boven de as beperkt de bewerking tot de bovenste boog van de staaf.
- **De tolerantie en de zijdelingse aanzet zijn grof.** Ze houden het programma kort (2871 regels) voor een eerste run. Ze geven geen goede oppervlakte.

Deze punten onderscheiden de andere continue bewerkingen:

- **Rotary Contour** freest ringen om een staaf die op zijn as staat. Het weigert een staaf die langs X ligt en verwijst naar Rotary Parallel.
- **Rotary Offset** voert de voorbewerking uit in ringen rond de staaf. Elk niveau waarop wordt gefreesd, vraagt twee omwentelingen van A. Het meegeleverde machinebestand staat nu continue A-tellingen toe, dus de vroegere weigering vanwege de slag van -360..360 is niet meer van toepassing. Deze handleiding gebruikt Rotary Parallel voor zijn nabewerkingsgang. Een machinerun met Rotary Offset is hier niet aangetoond.
- Geen enkele bewerking wikkelt een tekening (tekst of een patroon van gleuven) rond een cilinder. Zie [Continue 4-assige bewerking](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Controleer het

Klik op {{ <icon name="act-show-paths" /> }} **Paths** en bekijk de gereedschapsbaan. De afbeelding hieronder toont elke beweging van het geposte programma, met X langs de staaf en de A-hoek omhoog op de pagina.

![Elke beweging van het programma, uitgerold: gangen met voeding die bij één A-hoek langs de staaf lopen, A draaien over het vrije kopvlak en bij een andere hoek teruglopen, met ijlgangen aan het uiteinde bij de klauwplaat.](../../../guide-pictures/first-continuous-4axis-paths.svg)

De voedingsbewegingen maken gangen langs de staaf. Een gang loopt bij één A-hoek langs de staaf. Aan het vrije uiteinde gaat hij voorbij het einde van het model, draait A over het kopvlak en loopt bij een andere hoek terug. Aan het uiteinde bij de klauwplaat stopt het gereedschap op X-1.25, gaat naar buiten tot de straal van de veiligheidsafstand, draait A daar in ijlgang in kleine stappen en komt weer naar binnen.

**Het vrije kopvlak.** Aan het vrije uiteinde gaan de gangen 1/16 in (de gereedschapsstraal) voorbij het model, en daar gaat het gereedschap langs het kopvlak omlaag tot de A-hartlijn: het programma heeft voedingsbewegingen op X0.0625 met Z onder 0. Dit is lucht, omdat het materiaal bij X0 eindigt.

<a id="the-chuck-side-end-face"></a>

### Het kopvlak aan de kant van de klauwplaat

Aan de kant van de klauwplaat loopt het materiaal 3/4 in voorbij het model door, tot in de klauwen. Een gang langs dat kopvlak omlaag zou een groef van 1/8 in breed zijn van de mantel van de staaf tot het midden, en het werkstuk zou van de staaf loskomen. Rotary Parallel leest het materiaal en laat dat kopvlak staan. Het programma heeft geen voedingsbeweging voorbij X-1.25, en op X-1.25 blijft het gereedschap op de straal van het model. De bewerking meldt dit in een opmerking, in millimeters:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

De regel is als volgt. Waar het materiaal meer dan één gereedschapsdiameter voorbij een uiteinde van het model doorloopt, gaat het middelpunt van de kogel niet voorbij dat uiteinde van het model. De helft van de kogel gaat er wel voorbij, en daar freest die niet dieper dan de oppervlakte van het model. Waar het materiaal samen met het model eindigt, of één gereedschapsdiameter of minder doorloopt, wordt het kopvlak tot de hartlijn gefreesd, zoals aan het vrije uiteinde.

De bewerking heeft een tweede opmerking. Die zegt dat de gangen helemaal rond de staaf gaan, dus de machine moet het werkstuk een volledige omwenteling van A draaien:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft kent alleen het materiaal dat u instelt. Maak het materiaal zo lang als het deel van de staaf dat uit de klauwen steekt. Als het materiaal eindigt waar het model eindigt, gaat CamCraft ervan uit dat daar lucht is (geen materiaal) en freest het programma door de staaf heen.

Wanneer u post, voert CamCraft ook deze controles uit:

- **De machinecontrole.** Als een machinebestand een A-slag vermeldt, moet elke A-hoek binnen die slag liggen. Het meegeleverde bestand en dit voorbeeld vermelden geen A-slag, dus deze controle levert geen grens voor de A-positie.
- **De radiale controle.** De frees wordt tegen het model gecontroleerd op ongewenste insnijdingen wanneer de bewerking wordt gegenereerd.

De materiaalweergave kan de materiaalafname tonen terwijl het werkstuk draait. Het materiaaloordeel beoordeelt geen rotatieprogramma (een programma waarin het werkstuk tijdens het frezen draait). Een afbeelding van {{ <icon name="act-simulate" /> }} **Simulate** is geen controle op ongewenste insnijdingen. **Deviate** en het resultaat van het posten melden dat het materiaal niet is beoordeeld. Het resultaat van het posten begint met:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Dit is een melding dat het materiaal niet is beoordeeld. Het is geen goedkeuring. Het programma wordt toch gepost. Zie [Controles](@/guide/multi-axis/checks.md).

## Post het programma

Klik op {{ <icon name="act-post" /> }} **Post** en sla `first-continuous-4axis-part.nc` op. Het programma begint zoals een geïndexeerd programma: Z gaat naar de bovenkant van de slag, en A gaat op een eigen regel naar zijn eerste hoek.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Na de eerste A-beweging is Z de afstand tot de A-hartlijn. De eerste gang ligt op Z0.3399, de straal van het model. Een beweging die A niet draait, is een gewone `G94`-beweging: het F-woord ervan is in inch per minuut.

### Een beweging die A samen met X, Y en Z draait: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

De postprocessor schrijft `G93` bij de eerste voedingsbeweging die A samen met X, Y of Z draait. `G93` is inverse-tijdvoeding: het F-woord is geen snelheid. Het is 1 gedeeld door de duur van de beweging in minuten, en elke `G93`-regel heeft een eigen F-woord.

- `F7.347` is 1/7.347 minuut, ongeveer 8.2 seconden, voor een beweging van 1.089 in. Dat is de voeding van 8 in/min van de bewerking.
- Een korte beweging heeft een groot F-woord. `F812.641` is een beweging van 0.07 seconde. Een groot F-woord in `G93` is geen hoge snelheid.

De postprocessor gebruikt `G93` vanwege wat de PathPilot-simulator in de andere modus deed. In `G94` duurde `G1 X4 A180 F20` 12 seconden: de besturing paste F alleen toe op de X-, Y-, Z-afstand, en A ging in dezelfde tijd mee (Hub-meting 2). Een beweging met een kleine X-, Y-, Z-afstand en een grote A-draaiing zou A dan zo snel laten draaien als de korte afstand toelaat. Met `G93` vermeldt de postprocessor de duur van elke beweging. De simulator accepteerde `G93` en voerde `G93 G1 X4 A180 F5` uit in 12 seconden, wat 1/5 minuut is (Hub-meting 3).

### De begrenzing van de A-snelheid, en een beweging die alleen A draait

De postprocessor geeft elke beweging de langste van twee tijden: de tijd die het gereedschap nodig heeft om zijn baan af te leggen met de voeding van de bewerking, en de tijd die A nodig heeft om te draaien met de A-snelheid uit het machinebestand. De bovengrens van de baanlengte omvat de gekromde beweging ten opzichte van het werkstuk tussen de afgeronde XYZ- en A-woorden. Door afronding wordt een beweging langzamer, niet sneller.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Deze bewegingen liggen op het vrije kopvlak, waar de baan kort is en de draaiing van A groot. De A-snelheid bepaalt de tijd: van A186.086 naar A183.75 is 2.336 graden, en 2.336 x 154.109 is 360 graden per minuut.
- `G94` staat op een eigen regel vóór een beweging die geen `G93`-voeding is.
- `G1 A182.334 F360` draait alleen A. De beweging blijft in `G94`, en het F-woord ervan is in graden per minuut: in de simulator duurde `G1 A180 F360` 30 seconden (Hub-meting 4).
- `G93` staat bij de volgende beweging die A samen met X, Y of Z draait.

### A telt door

Hetzelfde fragment gaat door 180 graden: A182.334, A180, A178.582. De postprocessor schrijft niet A-177.666 voor de hoek vóór 180. In de simulator draaide de beweging `G1 A10 F360` vanaf A350 A over 340 graden terug en stopte op 10 (Hub-meting 1): PathPilot leest A als een gewoon aantal graden. Het begint niet opnieuw bij 360 en neemt niet de kortste weg. Dus elk A-woord is de hoek die het dichtst bij de vorige ligt, en de telling gaat door voorbij 180 en voorbij 360.

![Het A-woord van elke regel van het programma: het blijft tussen -85.741 en 265.687 graden; de schaal van de grafiek is geen machinegrens, en de regels in G93 zijn eronder gemarkeerd.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

In dit programma blijft A tussen -85.741 en 265.687 graden. Een programma dat voorbij een grens in een aangepast machinebestand draait, wordt geweigerd. Het meegeleverde bestand heeft geen dergelijke A-grens. De postprocessor schrijft binnen een bewerking geen terugdraaiing (unwind).

### Het einde van de bewerking

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` komt terug vóór de laatste ijlgang, zodat geen enkele bewerking in `G93` eindigt. Het programma eindigt met Z aan de bovenkant van de slag en A op zijn laatste hoek, 265.686. De volgende bewerking van een langer programma brengt Z omhoog en vermeldt een eigen eerste A tussen -180 en 180.

<a id="what-the-post-refuses"></a>

## Wat de post weigert

`tormach.cps` weigert deze gevallen, noemt ze bij naam en schrijft geen bestand:

| Geval | De weigeringsmelding bevat |
|---|---|
| A verandert binnen één bewerking, maar het machinebestand vermeldt geen snelheid voor A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A draait voorbij de A-slag die in een aangepast machinebestand is vermeld | `A counts on through 360 (PathPilot does not roll A over)` |
| Een boog, een voorgeprogrammeerde cyclus of een beweging met de sonde waarbij A zou draaien | `the post writes a turning A on straight G0 / G1 moves only` |
| Een beweging die A draait vanaf een startpunt dat de postprocessor niet kent | `its path and time cannot be judged` |
| Een beweging die A draait en niet fijn genoeg kan worden opgesplitst om op haar baan te blijven | `still bows` |
| Een helling die een A-as om X niet kan maken (een kanteling in B of C) | `the A axis about X cannot reach it` |

De op één na laatste rij gaat over de baan tussen twee punten. De machine beweegt X, Y en Z in een rechte lijn terwijl A draait, zodat het gereedschap niet recht over het stuk gaat. De postprocessor splitst elke zulke beweging op in kortere bewegingen totdat de fout kleiner is dan 0.0002 in. Daarom heeft het programma veel korte `G93`-regels.

Een weigering is geen fout in uw project. Ze zegt dat de postprocessor voor dit geval geen veilig programma kan schrijven. Zie [Een weigering lezen](@/guide/reference/refusals.md).

## Test het in de PathPilot-simulator

Voer het programma uit in een PathPilot-simulator vóór u het op de machine doet. De PathPilot HUB van Tormach heeft een 770MX-simulator.

1. Start een 770MX-simulator. Zet in de instellingen van PathPilot de 4e as aan. De vier testbewegingen zijn uitgevoerd met PathPilot v2.14.4 en het type 4e as `4" 4th Axis`. De microARC 4-documenten van Tormach geven de stappen voor de machine.
2. Voer T1 in de gereedschapstabel in, met een lengte.
3. Stel G54 zo in dat het programma ruimte heeft: Z0 is de hartlijn van de A-as, en het gereedschap gaat van Z0.875 omlaag tot iets onder Z0.
4. Laad `first-continuous-4axis-part.nc` en voer het uit.

Controleer deze punten. Om een resultaat te melden, opent u een nieuw issue met de versies van CamCraft en PathPilot, het gebruikte programma en wat u hebt waargenomen:

- Het programma laadt zonder fout op een `G93`- of `G94`-regel en loopt tot `M30`.
- Bij regel 2686 is de A-positie 180. Op de regels daarvoor is A 183.75 en 182.334. Op de volgende regels gaat hij omlaag naar 178.582 en 176.25. Hij gaat niet door 0.
- De A-positie blijft tussen -85.741 en 265.687.
- Regel 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, duurt ongeveer 8 seconden.
- Na het programma staat de besturing in `G94`.

## Op de machine: NC-regel voor NC-regel, daarna een lege snede

De simulator toont niet uw klauwplaat, uw gereedschapslengte of de richting waarin uw tafel draait. Stel de nulpuntverschuiving in met de staaf in de klauwplaat, zoals hierboven. Haal daarna de staaf eruit en voer deze stappen op volgorde uit.

1. **Controleer de A-richting.** Plaats alleen voor deze stap een staaf of een aanwijzer in de klauwplaat. Voer in MDI, met het gereedschap ruim uit de weg, `G0 A90` uit vanaf A0. De zijde die naar u toe was gericht (de voorkant) moet naar boven komen. Als de achterkant omhoog komt, stop dan: de richting is omgekeerd voor deze postprocessor. Voer het programma niet uit.
2. **Maak de klauwplaat leeg.** Het programma gaat naar X-1.25, en de klauwen staan op X-2. Controleer of de moer van de spantang bij die X vrij blijft van de klauwplaatbody en de klauwen, met het gereedschap op de straal van de staaf.
3. **Ken uw G30-positie.** De gereedschapswissel gaat naar de opgeslagen G30-positie, en A kan daar draaien. Houd de opgeslagen G30 Z aan de bovenkant van de slag.
4. **Voer het begin NC-regel voor NC-regel uit.** Zet de overrides voor voeding en ijlgang laag. Stap door de regels tot de eerste `G93`-regel (regel 255). Let erop dat `G53 G0 Z0` Z omhoog brengt vóór `G0 A44.604`, en dat elke ijlgang tussen twee gangen op Z0.875 is.
5. **Voer het hele programma uit als lege snede.** Houd de klauwplaat leeg en de overrides laag, met een hand bij de voedingsstop. Let erop dat de A-positie nabij regel 2686 zonder sprong door 180 gaat.
6. **Ga pas frezen na een goede lege snede.** Als een stap hierboven niet verliep zoals beschreven, stop dan: plaats voor dit programma geen staaf in de klauwplaat.

Als elke stap verloopt zoals beschreven, leest uw machine doorlopende A, `G93` en `G94` zoals de postprocessor ze schrijft. Noteer de PathPilot-versie en het resultaat in een nieuw issue, met de CamCraft-versie en het gebruikte programma.

## Voordat u de staaf gaat frezen

Het programma laat het eindvlak aan de kant van de klauwplaat staan, dus het freest niet door de staaf heen. Er is nog geen enkel doorlopend programma in zijn geheel op een machine gefreesd. Deze punten blijven uw verantwoordelijkheid:

- Het uitgangsmateriaal in het project moet de staaf zijn die in de klauwplaat zit: 3/4 in dik, 2 in uit de klauwen, met het vrije uiteinde op G54 X0. Wijzig bij een langere of dikkere staaf het uitgangsmateriaal en genereer opnieuw.
- De gang neemt in één keer 0.035 in van de straal van de staaf af. Een gang die op X-1.25 begint, begint met insteken in de buitenlaag van de staaf.
- De snelheid en de voedingen zijn de getallen van het voorbeeld. Ze zijn geen aanbeveling.
- Voer de eerste gang uit met lage overrides en een hand bij de voedingsstop.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=nl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
