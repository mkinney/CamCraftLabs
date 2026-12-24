+++
title = "Uw eerste routerstuk"
description = "Programmeer een stuk van plaatmateriaal op de Sienci AltMill 4x4 (grblHAL) en maak uitvoer klaar voor RichAuto DSP A11-routers in de werkplaats."
weight = 5
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Deze handleiding doorloopt een CNC-routeropgave in plaatmateriaal, van de opspanning van het uitgangsmateriaal tot een gecontroleerd `.nc`-bestand, met CamCrafts machineprofiel **Sienci AltMill 4x4** en de ingebouwde **grblHAL**-postprocessor (`assets/posts/grblhal.cps`), plus werkplaatsnotities voor handheld **RichAuto DSP A11**-routers.

Bijbehorend project in de repository: `examples/first-router-part.camproj` (een dikke plaat als beugel van `140 × 100 × 12 mm`, gecentreerd op plaatmateriaal van `200 × 160 × 12 mm`). U kunt het in de app openen met **Open**, of het zonder gebruikersinterface uitvoeren via de [CLI-handleiding](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Stap voor stap: van een 2D-tekening naar een routerprogramma

De onderstaande secties doorlopen het stuk van het bijbehorende project in detail. Dezelfde stappen gelden algemeen voor elk plaatstuk dat vanuit een 2D-tekening wordt gesneden:

1. **Stel de plaat en de machine in.** Laad uw routermachine (bijvoorbeeld **Tormach 24R** of **Sienci AltMill 4x4**), stel op de pagina **Stock** een **Box**-uitgangsmateriaal in dat past bij de dikte en de afmetingen van uw plaat, en importeer uw 2D-DXF-profiel op de bovenkant van het uitgangsmateriaal.
2. **Snijd de buitenomtrek met bruggetjes.** Voeg een **2D Contour**-bewerking toe op de buitenste profielketen, kies een vlakke vingerfrees (bijvoorbeeld `EM-0400-2FL`) en stel op het tabblad **Passes** **Tab count**, **Tab width** en **Tab height** in, zodat het stuk bij de onderste gang aan de plaat vast blijft zitten. De bruggetjes staan aan als `Tab count` groter is dan `0`; er is geen aparte schakelaar. Klik op **Generate** en inspecteer de gereedschapsbaan in het weergavevenster.
3. **Postprocessen en lege snede.** Klik op **Post** om het G-code-bestand voor uw routerbesturing te schrijven. Voer altijd een droge lege snede boven de opofferplaat uit voordat u materiaal snijdt.

## Machine, plaatmateriaal en G54 op de hoek

1. **Selecteer het routerprofiel en de postprocessor.** Open de machinekiezer en kies **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, spil `1200–24000 RPM`). Stel de postprocessor in op **grblHAL** (`grblhal.cps`). Zie [Machines](@/guide/check-and-post/machines.md) voor hoe CamCraft routers modelleert onder het machinetype `mill`.
2. **Definieer het plaatmateriaal (`Setup > Stock`).** Gebruik een `Box`-uitgangsmateriaal van `200 × 160 × 12 mm` rond het model van `140 × 100 × 12 mm`. Zo blijft er aan alle vier zijden een rand van `30 mm` over om vast te zetten met klemmen langs de omtrek, messing schroeven of dubbelzijdig tape bovenop uw MDF-opofferplaat.
3. **Modelleer klemmen als ze dicht bij een snede zitten.** CamCraft heeft nog geen aparte generator voor opofferplaten, vacuümtafels of klemmen voor routers — modelleer fysieke klemmen als werkstukhouders (zie [Werkstukopspanning](@/guide/set-up/workholding.md)) of houd de hoogte voor het terugtrekken veilig boven de koppen van de bevestigingsmiddelen.
4. **Stel een nulpuntverschuiving op de hoek in (`G54`).** Plaats in **Setup > Origin** `G54` op de **bovenhoek linksvoor** van het plaatmateriaal (`X = -100`, `Y = -80`, `Z = 12` in documentcoördinaten). In de gegenereerde G-code (`G54`) blijft elke X/Y-coördinaat positief binnen `0..200 mm × 0..160 mm`. Snijdieptes zijn negatief ten opzichte van de bovenkant van de plaat: de contour reikt tot `-12 mm`, en de boor reikt tot `-14.803 mm` voor de doorbraak (`1 mm` voorbij de volle diameter plus `1.803 mm` voor de boorpunt van `118°` onder het uitgangsmateriaal van `12 mm`). Dit komt overeen met een Z-tastplaat op de hoek of een nulpuntblokje dat op de plaat rust. Zie [Eenheden en coördinaten](@/guide/reference/units-and-coordinates.md) voor meer over de oriëntatie van het werkstukcoördinatenstelsel (WCS).

## Gereedschapskeuze (vlakke vingerfrees en boor)

Open **Setup > Tools** en voeg twee snijgereedschappen uit de catalogus toe:

- **Vlakke vingerfrees (`EM-0600-4FL`):** diameter `6 mm`, afrondingsstraal `0 mm`, spaangroeflengte `15 mm`, schachtdiameter `8 mm`, `9500 RPM`, voeding `1800 mm/min`. Het vlakke uiteinde snijdt de bodem van de pocket en het buitenprofiel met hetzelfde gereedschap. Vergelijk vóór het profileren altijd de bruikbare spaangroeflengte met de plaatdikte: hier komen de spaangroeven van `15 mm` met marge voorbij de plaat van `12 mm`, terwijl een plaat van `18 mm` de bredere schacht van `8 mm` tegen de wand van niet-weggesneden uitgangsmateriaal zou duwen en een weigering vanwege het bereik zou veroorzaken.
- **Boor (`DR-0600`):** spiraalboor van `6 mm` (spaangroeflengte `18 mm`, `7500 RPM`, voeding `620 mm/min`) voor de vier montagegaten van `Ø6.2 mm` in de hoeken. De spiraalboor maakt de doorlopende gaten voordat de sneden bij het frezen het stuk losmaken.

Stel bij droog hout, MDF of multiplex in elke bewerking **Coolant = Off** in, zodat de postprocessor de overvloedige koelvloeistof (`M8`) niet inschakelt. Zie [Gereedschap](@/guide/set-up/tools.md) en [Opspanningen](@/guide/set-up/setups.md).

## Volgorde van de sneden en bewerkingen

Orden de bewerkingen van binnen naar buiten, zodat de omringende plaat het stuk stijf blijft vasthouden tot aan de allerlaatste snede (zie [Volgorde van bewerkingen](@/guide/check-and-post/order-of-operations.md) en [2D-bewerkingen](@/guide/operations/operations-2d.md)):

1. **`Drill1` (tabblad Drill > Drill).** Klik op **Detect holes** op `router-part` om de vier doorlopende gaten in te vullen terwijl de plaat nog volledig intact is. Laat **Cycle** op `Auto` staan (`grblhal.cps` genereert `G73`, universeel-diepboren met spaanbreken, wanneer een stapdiepte van `4 mm` voor het universeel-diepboren is ingesteld), **Clearance** op `Top of stock + 15 mm`, **Retract** op `Top of stock + 5 mm` en **Coolant = Off**. De gedetecteerde doorlopende gaten omvatten `1 mm` doorbraak voorbij de volle diameter (plus de boorpunt van `118°`, `1.803 mm`) onder het uitgangsmateriaal van `12 mm`: de bodem van de gegenereerde boring is `-14.803 mm` in `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` voor het eerste gat). Controleer deze diepte voordat u de boor laat lopen.
2. **`2D Pocket1` (tabblad 2D > Pocket).** Kies met `EM-0600-4FL` het bodemvlak van de centrale uitsparing van `50 × 30 × 4 mm`. Gebruik de strategie `Waterline`, **Entry = Helix** (radius van de schroeflijn `1.2 mm`), een zijdelingse aanzet van `3 mm`, een snedediepte van `2 mm`, een voeding bij het insteken van `400 mm/min` en **Coolant = Off**.
3. **`2D Contour1` (tabblad 2D > Contour — als laatste, met bruggetjes).** Kies de ketens van de buitenste onderranden van `router-part` en gebruik dezelfde vlakke vingerfrees `EM-0600-4FL`, zodat `Drill` -> `Pocket` -> `Contour` slechts één handmatige gereedschapswissel uitvoert (`T1 M6` -> `T2 M6`):
   - Houd **Side = Outside** aan en de freesradiuscorrectie op **In computer** (`G40`).
   - Stel **Top** in op `Top of stock (0 mm)`, **Bottom** op `Bottom of stock (0 mm)` en **Stepdown** op `4 mm` (drie dieptegangen: `-4`, `-8`, `-12 mm`).
   - Stel op het tabblad **Passes** de bruggetjes in: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Bij de laatste gang op volle diepte overbrugt de frees vier bruggetjes van `8 mm` op de omtrek, zodat de afgewerkte beugel aan de plaat vast blijft zitten in plaats van los te breken en in de frees te raken.

## Simuleren, veiligheidsafstanden controleren en posten naar `.nc`

Klik op **Simulate**, scrol door `Drill1` -> `2D Pocket1` -> `2D Contour1` en controleer **Deviate**:

- Controleer of er `0` ongewenste insnijdingen zijn en ga na of de vier bruggetjes op de omtrek nog vastzitten aan het restmateriaal van de plaat eromheen.
- Kleine binnenafrondingen van `3 mm` blijven ongefreesd in scherpe pockethoeken van `90°` (restmateriaal dat een ronde vingerfrees van `6 mm` achterlaat, geen ongewenste insnijding).
- Controleer de veiligheidsafstand voor zowel de contour (`-12 mm` Z in `G54`) als de doorbraak van de boor (`-14.803 mm` Z: `1 mm` voorbij de volle diameter plus de boorpunt van `1.803 mm` onder het ruwe materiaal van `12 mm`). Ga na of de opofferplaat (spoilboard) deze indringing toelaat en of alle schroeven en andere bevestigingsmiddelen vrij blijven van de banen van de boor en de contour over hun volle snijdiepte.

Klik op **Post** (met **grblHAL** geselecteerd) om `first-router-part.nc` te schrijven. Een geldig programma begint met de metrische programmakop van `grblhal.cps`, gaat vóór elke `T<n> M6` omhoog via `G53 G0 Z0`, voert `G54` uit, onderbroken boren met `G73` voor `Drill1`, een schroeflijnvormige ingang voor `2D Pocket1` en omtrekgangen met bruggetjes voor `2D Contour1`, en eindigt netjes met `G53 G0 Z0` / `M30` (en geeft geen regels met `G43`, `G49` of `%` uit):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Veelvoorkomende weigeringen bij routers

Verschillende veiligheidscontroles beschermen routeropdrachten voordat een `.nc`-bestand wordt geschreven (zie [Posten en verificatie](@/guide/check-and-post/posting.md) en [Overzicht van weigeringen](@/guide/reference/refusals.md)):

- **Freesradiuscorrectie `G41` / `G42`:** `grblhal.cps` weigert correctie in de besturing (Control) of slijtagecorrectie (Wear) en noemt die in de melding bij naam (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Laat **In computer** geselecteerd.
- **Synchroon tappen (`G84`):** `grblhal.cps` weigert tapcycli met `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Ontbrekende hoogtes voor veiligheidsafstand of terugtrekken / `AfterOperation::Home`:** `grblhal.cps` weigert een bewerking waarvoor geen vlak voor de veiligheidsafstand of voor het terugtrekken is opgegeven, en weigert een actie `Home` na een bewerking.
- **Limieten van het spiltoerental:** RPM-waarden boven `24000` (of negatieve/niet-eindige waarden) worden geweigerd op basis van het toerentalbereik van de spil van `Sienci AltMill 4x4`.
- **Tasten met grblHAL:** tastbewerkingen worden geweigerd door `grblhal.cps`.
- **Bereik van de schacht en botsingen met de tafel / werkstukhouders:** diepe uitsnijdingen die de bruikbare `flute_len` overschrijden met een dikkere schacht, of gereedschapsbanen die botsen met werkstukhouders of Z-limieten, komen niet door de verificatie en blokkeren het posten.

## Routers in de werkplaats met RichAuto DSP A11

CamCraft levert de speciale post `richauto.cps` voor **RichAuto DSP A11** mee. Deze schrijft metrische `.mmg`-bestanden. De machineprofielen voor Laguna en Grizzly worden nog niet meegeleverd; configureer en controleer een machinebestand voor uw router. Het bovenstaande grblHAL-programma is geen RichAuto-programma.

De RichAuto-post gebruikt standaard één gereedschap per programma. Voor een handmatige wissel binnen een programma zijn de postoptie `ReadT`, een handbedieningspaneel dat op Read T is ingesteld en een machinebestand dat handmatige gereedschapswissels vermeldt nodig. Volg deze werkwijzen voor het voorbereiden van de besturing uit openbare OEM-bedieningshandleidingen van de RichAuto DSP A11:

- **USB-stick formatteren (`FAT16` / `FAT32`) en `8.3`-bestandsnamen:** formatteer de USB-stick als **`FAT32`** (of `FAT16`; sticks van `2–8 GB` zijn doorgaans het betrouwbaarst — vermijd exFAT en NTFS) en geef elk bestand een naam strikt volgens **`8.3`**, in ASCII-hoofdletters en zonder spaties (bijvoorbeeld `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Kopieer programma's die groter zijn dan enkele honderden kilobytes van `U-Disk` naar het interne DSP-geheugen (`512 MB`) voordat u op start drukt, zodat het wegvallen van de USB-verbinding de beweging niet midden in een snede kan stilleggen.
- **Controleer `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Stel **`AbsCntr = Off`** in, zodat incrementele boogmiddelpunten (`I`/`J`, passend bij `G91.1`) worden gebruikt en `I`/`J` niet als absolute middelpuntcoördinaten worden geïnterpreteerd; die absolute interpretatie vervormt kleine bogen tot wijde cirkels.
  - Controleer `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` en `Ign G40` aan de hand van de bedrading van uw router voordat u in het materiaal gaat snijden.
- **Kalibreer uw Z-tastschijf (`C.A.D Thickness`):** meet de hoogte van de aluminium of messing tastschijf in millimeters met een schuifmaat en sla precies die waarde op in **`MENU -> Machine Setup -> C.A.D Thickness`**. Verplaats X en Y in jogmodus naar de linkervoorhoek van uw plaat (`G54` `(0, 0)`) en druk op **`XY→0`** om de X/Y-werkstukoorsprong in te stellen. **`ORIGIN/OK`** keert terug naar de bestaande werkstukoorsprong; hiermee stelt u de oorsprong niet in. Zie de [OEM-handleiding van de RichAuto A11, paragrafen 2.3 en 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Leg de schijf vlak op de oppervlakte van de plaat onder het gereedschap (bevestig indien nodig de massaklem) en druk op **`ON/OFF + MENU`** om het Z-nulpunt automatisch in te stellen (of raak de plaat aan met een strookje papier als voelmaat en stel het Z-nulpunt handmatig in).
- **Gebruik met de standaardinstellingen van de post één `.mmg`-bestand per gereedschap.** Onderdruk in CamCraft de bewerkingen van het andere gereedschap, selecteer de post RichAuto DSP A11 en post per frees een bestand met **één gereedschap**: `DRILL1.MMG` voor `DR-0600`, daarna `MILL1.MMG` voor `EM-0600-4FL`. Controleer vóór een **lege snede** boven het werkstuk het programma en de instellingen van het handbedieningspaneel op de beoogde werkstukoorsprong en veiligheidsafstand. De voorwaarden voor een handmatige wissel binnen één programma staan hierboven.

## Controlelijst voor schermafbeeldingen

Het vastleggen van de gebruikersinterface zonder beeldscherm (headless) is beschikbaar. De volgende afbeeldingen voor de handleiding moeten nog worden vastgelegd en gecontroleerd:

- Blok ruw materiaal (`200 × 160 × 12 mm`), model van de beugel en de `G54`-oorsprong linksvoor
- Schroeflijnvormige ingang van `2D Pocket1` en concentrische waterline-gangen binnen de centrale uitsparing
- Baan van `2D Contour1` langs de omtrek met de vier bruggetjes van `8 mm` in de laatste gang
- Weergave van de materiaalafname met `Simulate` + `Deviate` van de afgewerkte beugel met bruggetjes

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
