+++
title = "Continu 4-assig: draaitafelbewerkingen"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow en Rotary Guided: afwerking en afruwen op een draaitafel."
weight = 3
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Bij continu 4-assig werk draait de draaitafel terwijl het gereedschap aan het snijden is. In CamCraft omvat dit vijf **Rotary**-bewerkingen: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow en Rotary Guided. De eerste drie bewerken een omwentelingsvorm, zoals een onbewerkt stuk voor een as of een nok. Rotary Flow bewerkt de band tussen gekozen geleideketens; Rotary Guided maakt gangen over de lengte van het stuk, gestuurd door gekozen geleideketens. De instellingen, standaardwaarden en weigeringen ervan staan in de naslag [Meerassige bewerkingen](@/guide/multi-axis/operations-multiaxis.md); deze pagina behandelt wat de naslag niet behandelt: hoe de as aansluit op de machine, de voeding, de posts en een uitgewerkt recept.

## Hoe de as wordt gevonden

Op het tabblad Passes vermeldt **Rotation axis** de asrichting van de bewerking. Zonder as van de bewerking gebruikt CamCraft de lijn van de draaitafel van de gemonteerde machine door de nulpuntverschuiving. Als geen van beide is vermeld, bepaalt CamCraft de as uit het raster. Het model moet overeenstemmen met de zo bepaalde as. Een afwijking wordt geweigerd, met vermelding ervan bij naam.

Plaats de nulpuntverschuiving op de hartlijn van de draaitafel. Op een A-tafel om X loopt de as langs X. De geposte letter komt van de gemonteerde machine: A op de Doosan DNM, microARC 4 of HRT210, en C op `millturn.mch`. De machinecontrole bij het posten beoordeelt nog steeds bereik en slag.

## Voeding bij een draaitafelbeweging

`tormach.cps` gebruikt inverse-tijdvoeding (`G93`) voor simultane A-om-X-bewegingen. De tijd van zo'n beweging is de langste van twee: de tijd die het gereedschap nodig heeft om de geposte baan af te leggen met de voeding van de bewerking, en de tijd die A nodig heeft om te draaien met de snelheid die het machinebestand opgeeft. Een beweging die alleen A draait, blijft in `G94` met F in graden per minuut. `G94` komt terug vóór elke beweging die geen `G93`-voeding is, en aan het einde van de sectie. Het machinebestand moet de A-snelheid (`max_normal_speed`) opgeven, anders weigert de postprocessor. [Uw eerste programma met continue 4 assen](@/guide/getting-started/first-continuous-4axis-part.md) leest zo'n programma regel voor regel.

`haas.cps` gebruikt dezelfde tijdregel voor een A om X, met drie verschillen die uit de handleidingen van Haas komen. Een beweging die alleen A draait, is ook een `G93`-beweging: in `G94` rekent de besturing F om naar een A-snelheid via Setting 34 (de stukdiameter), die de postprocessor niet kan zien. Een ijlgang die A draait, is een `G93 G1` met de hoogste opgegeven lineaire voeding van de machine, geen `G0`: in ijlgang komen de Haas-assen op verschillende tijdstippen aan. Het F-woord is ten hoogste 45000, de grootste `G93`-F die de Haas NGC-handleiding toestaat. Met de optie **Use rotary brake codes** komt M11 vóór de eerste `G93`-beweging en M10 na de `G94`.

De andere meegeleverde postprocessors schrijven voor een draaibeweging een gewoon F-woord zonder omrekening naar inverse tijd of graden per minuut. Waar het machinebestand de snelheid van een draaitafel opgeeft, toetst de machinecontrole de beweging daaraan, en `fanuc-lathe.cps` weigert een ijlgang van de C-as wanneer de machine geen C-snelheid opgeeft. Bij die postprocessors kan een besturing die inverse-tijdvoeding vereist voor simultane bewegingen, het geposte programma niet gebruiken zoals het is.

## Postprocessors voor continue draaitafelbewegingen

Postprocessors met TCP-uitvoer schrijven een draaitafel die tijdens het snijden verandert: `fanuc.cps` en `doosan-dnm.cps`. `tormach.cps` schrijft zonder TCP een A om X die binnen een bewerking verandert: hij zet zelf elk punt om naar het assenstelsel van de tafel, laat A voorbij 360 doortellen (PathPilot laat A niet opnieuw bij nul beginnen), en schrijft de bewegingen die A draaien in inverse tijd (`G93`), begrensd door de voeding en door de opgegeven A-snelheid van de machine. `haas.cps` post ook continue A-om-X-bewegingen zonder TCP, met de bovenstaande voedingsregels. Postprocessors die deze modus niet ondersteunen, weigeren die. Zie [Machines, kinematica en TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

De draaitafelbewerkingen voeren een radiale veldcontrole uit: de band van de frees wordt getoetst aan de gefitte buitenhuid, het materiaal en het stuk, om ongewenste insnijdingen te vinden. Bij een raster dat grover is geïmporteerd dan toegezegd, gaat het teveel van de toegave af, en is dat teveel groter dan de toegave, dan wordt de bewerking geweigerd. Het materiaal is het materiaallichaam van de opspanning.

## Kopvlakken en de klauwplaat

Rotary Parallel voert de eindbewerking uit op het hele model, inclusief de twee kopvlakken, tot aan de as. Een staaf op een draaitafel is aan één einde ingespannen. Als het model eindigt waar de staaf doorloopt in de klauwplaat, is een gang op dat kopvlak een snede door de staaf. Daarom leest Rotary Parallel het materiaal. Waar het materiaal meer dan één gereedschapsdiameter voorbij een einde van het model doorloopt, gaat het middelpunt van de kogel niet voorbij dat einde: het kopvlak wordt overgeslagen, en een opmerking bij de bewerking noemt dat einde. Waar het materiaal samen met het model eindigt, of één gereedschapsdiameter of minder doorloopt, wordt het kopvlak tot aan de as gesneden. Maak het materiaal even lang als de werkelijke staaf, zodat CamCraft ziet welk materiaal er aanwezig is, en test een programma met een lege snede. Geen enkele instelling verandert deze regel.

Rotary Offset gebruikt twee omwentelingen van de draaitafel voor elk niveau dat snijdt. Het meegeleverde microARC 4-bestand geeft geen slaglimiet voor A op en staat een doorlopende A-telling toe. De vroegere weigering bij een slag buiten -360..360 geldt niet meer. Een eigen machinebestand kan de slag van A opgeven; de postprocessor weigert een A-waarde voorbij die limiet. Dit verifieert niet de instellingen van de besturing, de kabels of de werkstukhouders van een werkelijke machine.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Een draaitafel aan de rechterkant van de tafel

In de stapsgewijze voorbeelden ([geïndexeerd](@/guide/getting-started/first-4axis-part.md) en [continu](@/guide/getting-started/first-continuous-4axis-part.md)) zit de klauwplaat aan het -X-einde: X0 ligt op het vrije kopvlak van de staaf en de staaf loopt naar -X. Een microARC 4 kan ook aan de rechterkant van de tafel staan. Dan zit de klauwplaat aan het +X-einde en loopt de staaf vanaf X0 naar +X. Wat er verandert:

1. **Machinebestand.** Het teken van de `axis`-vector van de draaitafel bepaalt de draairichting van A (`assets/machines/AGENTS.md`). Aan de rechterkant staat de unit omgekeerd, met de einden verwisseld, zodat een positieve A het stuk in de andere richting om de +X-richting van de machine draait. Monteer **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Dit is het bestand voor de linkerkant `tormach-770mx-microarc4.mch` met `"axis": [-1.0, 0.0, 0.0]` op het onderdeel `arc4`. De Tormach-postprocessor keert voor dit bestand het teken van zijn A-woorden om: een helling van 90 graden wordt gepost als `G0 A-90` (vastgelegd door `a_reversed_a_vector_posts_the_angle_negated` in `crates/app/tests/tormach_fourth_axis.rs`). Beslis niet alleen op basis van de kant van de tafel: beslis op basis van de MDI-controle hieronder.
2. **Oriëntatie van het stuk.** Leg het vrije kopvlak van de staaf op G54 X0 en het einde aan de klauwplaatkant naar +X. Y0 en Z0 blijven zoals eerder op de hartlijn van A. Plaats het model en het materiaal zo dat de staaf vanaf X0 naar +X loopt, zoals die op de machine ligt. Rotary Parallel slaat het kopvlak van het model aan de klauwplaatkant, nu het +X-einde, over wanneer het materiaal er meer dan één gereedschapsdiameter voorbij doorloopt; de opmerking bij de bewerking noemt dat einde. Maak het materiaal even lang als de werkelijke staaf.
3. **Controleer de A-richting op de machine.** Voer in MDI, met het gereedschap ruim vrij, `G0 A90` uit vanaf A0. Als de kant die naar de voorkant van de machine (-Y) wijst, boven komt, gebruik dan `tormach-770mx-microarc4.mch`. Als de achterkant (+Y) omhoog komt, gebruik dan het bestand voor de rechterkant. Post opnieuw na een wijziging. Voer het programma niet uit voordat deze controle is geslaagd.

**Wat de postprocessor oplevert.** Het stuk uit het [geïndexeerde stapsgewijze voorbeeld](@/guide/getting-started/first-4axis-part.md), met de einden verwisseld aan de rechterkant geplaatst en met het bestand voor de rechterkant, geeft het programma voor de linkerkant met het teken van elk X-, Y-, I- en J-woord omgekeerd. De Z-woorden veranderen niet. De A-woorden voor de linkerkant zijn `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Aan de rechterkant zijn ze hetzelfde, maar voor het vlak onder de staaf wordt `G0 A-180` gepost. Dat is dezelfde positie als A180, maar vanaf A90 draait de draaitafel 270 graden in de andere richting, niet 90 graden. Vóór elke indexering staat Z op `G53 G0 Z0`. De test `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) legt dit vast.

Deze pagina heeft nog geen simulatoruitlezing voor een programma voor de rechterkant, en ook geen voor een PathPilot-instelling die A eveneens omkeert. Als u zo'n instelling op de besturing activeert, wordt A twee keer omgekeerd (een keer in de postprocessor, een keer in de besturing). Gebruik daarom slechts een van de twee, en test dit met de bovenstaande MDI-controle en een lege snede.

## Recept: eindbewerking van een as op een A-tafel

1. Monteer de machine Doosan DNM of microARC 4, en de bijbehorende postprocessor.
2. Importeer de as met de aslijn langs X, en plaats de nulpuntverschuiving op de hartlijn van de draaitafel.
3. Voeg **Rotary Offset** toe voor de grove verwerking: stel de radiale **Stepdown** en de bovenste en onderste stations in.
4. Voeg **Rotary Parallel** toe met het kogelgereedschap, Cusp height 0.05, voorloophelling en zijwaartse helling op nul.
5. Voer beide uit en lees de weigeringen, als die er zijn. Post met de Doosan-postprocessor.

Om de grove verwerking uit te voeren met dezelfde gangen die de eindbewerking van het stuk doen, stelt u op het tabblad Passes van een Rotary Parallel een **Stepdown (radial)** in, in plaats van Rotary Offset te gebruiken, met een **Stock to leave** voor de eindbewerking. De bewerking snijdt dan haar gangen in niveaus, van de buitenradius van het materiaal omlaag tot het achter te laten materiaal, en slaat de bewegingen over die alleen een lege snede zouden maken. Voer de eindbewerking uit met een tweede Rotary Parallel zonder snedediepte. Zie [Snedediepte bij Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Kies **Rotary Flow** in de groep **Multi-axis** van de desktopapp, of maak via MCP een bewerking `rotary_flow` aan. Gebruik een kogelfrees als gereedschap en kies geleidingsketens op het model. Twee ketens begrenzen één band; met drie of meer worden opeenvolgende banden bewerkt. Eén schroeflijnvormige keten kan een volledige omwenteling definiëren. De bewerking controleert de baan die de kogel bestrijkt ten opzichte van het stuk. De asopties, instellingen en weigeringen staan in de [naslag voor Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Voor de grove verwerking van een stuk dat niet rond is (een ovaal, een stuk met nokken, een schoep) uit staafmateriaal stelt u op het tabblad Passes een **Stepdown (radial)** in. De bewerking snijdt dan hetzelfde patroon in niveaus, elk één snedediepte binnen het niveau erboven, van de buitenradius van het materiaal omlaag tot het achter te laten materiaal, en slaat de bewegingen over die alleen een lege snede zouden maken. Een band die niet al het materiaal bestrijkt, laat ernaast een wand staan, die de schacht op een diep niveau kan raken: de verificatie blokkeert dan het posten. Voer daarna de eindbewerking uit met een tweede Rotary Flow zonder snedediepte. Zie [Snedediepte bij Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Kies **Rotary Guided** in de groep **Multi-axis** van de desktop, naast Rotary Flow, of maak via MCP een bewerking `rotary_guided`. Gebruik een kogelfrees als gereedschap en selecteer een of meer geleidingsketens op het model, zoals een groefrand van een getordeerde staaf. Elke gang loopt in één richting over de lengte van het stuk en is gebogen zoals de geleidingen: de geleidingen sturen de gangen en begrenzen het gebied niet. De gangen bedekken het stuk helemaal rondom; een **Axial window** op het tabblad Passes begrenst ze langs de as.

Een uitgewerkt recept voor een staaf waarvan de torsie van draairichting wisselt:

1. Monteer de staaf op de A-as zoals voor Rotary Parallel, met rond materiaal eroverheen.
2. Voeg **Rotary Guided** toe met een kogelfrees als gereedschap (bijvoorbeeld een kogel van 6 mm).
3. Selecteer op het tabblad Geometry de randketens van één groef: randen die in de richting van de gangen langs de staaf lopen, niet de eindlussen (die neemt Rotary Flow). Met Ctrl+klik voegt u elk stuk van de groefrand toe, en de labels tonen **Guide 1**. Selecteer een tweede keten voor **Guide 2** waar de eerste langs de as niet ver genoeg reikt; geleidingen die elkaar langs de as overlappen, moeten op dezelfde manier torderen, anders weigert de bewerking ze en noemt ze bij naam.
4. Stel **Cusp height** (of een opgegeven **Stepover**) in en, om een deel van de lengte te bewerken, het **Axial window**.
5. Genereer. De opmerkingen geven aan waar de torsie van draairichting wisselt; de A-as keert daar om. Voer de postverwerking uit met de Tormach PathPilot-post: op die post zijn het referentieprogramma (golden program) van dit type en de catalogustestcase vastgelegd.

Voor de grove verwerking van de staaf met dezelfde gangen vóór de eindbewerking stelt u een **Stepdown (radial)** in op het tabblad Passes van een eerste Rotary Guided, met een **Stock to leave** voor de eindbewerking. Deze bewerking snijdt de gangen in niveaus, elk op één snijdiepte binnen het niveau erboven, vanaf de buitenradius van het materiaal naar beneden, en slaat de lege snede over. Ze heeft het materiaal van de opspanning en een door het centrum snijdende kogelfrees nodig. Voer daarna de eindbewerking uit met een tweede Rotary Guided zonder snijdiepte. Zie [Snijdiepte bij Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Een eindlus of een andere geleiding die langs de as terugkeert, twee geleidingen die op één station niet overeenstemmen, een vlak gereedschap en een opgegeven voorloophelling of zijwaartse helling worden geweigerd, en de melding noemt ze bij naam. De instellingen en de volledige lijst staan in de [referentie van Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## Niet geïmplementeerd

- Een 2D-tekening (graveertekst of een patroon) om een cilinder wikkelen. Engrave en Trace snijden platte vlakken; geen enkele bewerking rolt een tekening af op een draaitafel.
- Inverse-tijdvoeding voor willekeurige configuraties met een draaitafel. De continue modi van Tormach en Haas dekken een A-tafel om X.
- Een instelling voor een axiale limiet van Rotary Parallel. Alleen het materiaal bepaalt welk eindvlak overblijft.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
