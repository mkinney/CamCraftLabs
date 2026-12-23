+++
title = "Overstappen van een ander CAM-systeem"
description = "Wat u uit uw huidige CAM-systeem kunt overnemen in CamCraft, hoe u dat doet en wat u opnieuw moet doen."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

CamCraft leest zijn eigen formaten en neutrale formaten. Het leest niet de gereedschapsbibliotheekbestanden, projectbestanden of postprocessors van enig ander CAM-systeem, en niets hier vraagt dat ook. U brengt een werkstuk en een gereedschapslijst over in eenvoudige formaten, en de rest maakt u opnieuw aan. Deze pagina legt dat uit, te beginnen met de gereedschappen.

## Upgraden naar 0.26.0

CamCraft 0.26.0 slaat projecten op in projectformaat **78**. Het opent ondersteunde oudere projecten en converteert ze bij het laden. Oudere builds, waaronder 0.25.0, weigeren een project dat met 0.26.0 is opgeslagen. Bewaar een oudere kopie als iemand anders nog een oudere build nodig heeft. Deze formaatwijziging omvat de betekenis van de koordebreedte bij afbramen, de aanmaakvolgorde van opspanningen en de opgeslagen gereedschapsreserveringen.

Genereer elke **part-off**-bewerking opnieuw voordat u een ouder project post. De snijvoeg ligt nu volledig aan de staafzijde van het afsteekvlak; een eerder in de cache bewaarde baan kan niet worden gepost totdat die opnieuw is gegenereerd.

Latere versies hebben het projectformaat opnieuw gewijzigd. De releaseopmerkingen vermelden elke wijziging, en een oudere CamCraft weigert een nieuwer project.

Bij een **STEP**-bestand zonder lengte-eenheid vraagt de desktopapp of het model in **millimetres** of **inches** is getekend. Kies de bedoelde eenheid; Cancel importeert niets. CamCraft gaat niet langer uit van millimeters. Bij importeren via MCP en scripts moet `units` worden opgegeven (`"mm"` of `"in"`). Zie [Eenheden en coördinaten](@/guide/reference/units-and-coordinates.md#imported-models) voor de bestaande regels voor eenheden en de grenzen voor gereedschapshouders en werkstukhouders.

## Gereedschap

De werkwijze is als volgt: exporteer uw gereedschapslijst uit uw huidige CAM-systeem in een neutrale vorm (de meeste systemen kunnen een gereedschapslijst als CSV of spreadsheet schrijven), koppel de kolommen aan de gereedschapsvelden van CamCraft, schrijf een gereedschapsbibliotheekbestand voor CamCraft en importeer dat.

Voor een gereedschapstabel van Tormach PathPilot (`.csv`) of een tabel van Hurco WinMax (`.TCM`) is zo'n bestand niet nodig: CamCraft importeert die rechtstreeks. Zie [Gereedschapstabellen van machines](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Het gereedschapsbibliotheekbestand

Een gereedschapsbibliotheek is een JSON-bestand in het eigen formaat `camcraft-tools` van CamCraft, versie 1. De app stelt de extensie `.camtools` voor; een naam met `.json` werkt ook. Het ziet er zo uit:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "name shown in the tool list", "definition": { "...": "..." } }
  ]
}
```

- `format` moet exact zijn zoals getoond. `version` is 1 voor deze eenvoudige vorm; CamCraft leest de versies 1 tot en met 11 (een gereedschap met een opgegeven `max_chip_load` maakt van het bestand versie 11). `units` is optioneel en moet, indien aanwezig, `"mm"` zijn: elke lengte in het bestand is in millimeters, welke eenheden de app ook weergeeft. Reken gereedschapsbladen die in inches zijn opgesteld om naar millimeters voordat u het bestand schrijft.
- Elk gereedschap heeft een niet-lege, unieke `name` nodig. Bij een dubbele naam, een ontbrekende definitie of een definitie die niet door de plausibiliteitscontrole van CamCraft komt, wordt het hele bestand geweigerd en noemt de melding het betreffende item bij naam; niets wordt half geïmporteerd.
- Een kale lijst van `{name, definition}`-objecten zonder het omhulsel wordt ook geaccepteerd.

De `definition` van een gereedschap bevat deze velden. Elk veld is verplicht, tenzij het als optioneel is gemarkeerd; gebruik `0` waar een veld niet van toepassing is op de gereedschapssoort:

| Veld | Betekenis |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, de soorten voor draaien `turning`, `groove`, `thread` en `form`, en meer; voor een soort die hier niet staat, kopieert u het woord uit een export van een gereedschap van die soort (zie hieronder). |
| `diameter` | Snijdiameter, mm. Moet groter zijn dan 0 en hoogstens 500. |
| `corner_r` | Afrondingsstraal, mm. `0` voor een vlakke vingerfrees; hoogstens de helft van de diameter. |
| `tip_angle` | Ingesloten punthoek in graden, gelezen bij een boor (bijvoorbeeld `118`). Optioneel, standaard `0`. |
| `pitch` | Spoed van de schroefdraad in mm per omwenteling, gelezen bij tappen. Optioneel, standaard `0`. |
| `flute_len` | Lengte van de snijdende spaangroeven, mm. |
| `shank_d`, `shank_len` | Diameter en lengte van de schacht, mm. |
| `holder_d`, `holder_len` | Diameter en lengte van de houdercilinder, mm: het eenvoudige houderlichaam dat de botsingscontroles gebruiken. |
| `material_group` | Tekstlabel van het materiaal waarvoor de voorgestelde snelheden gelden. |
| `rpm`, `feed` | Voorgesteld spiltoerental (rpm) en voorgestelde voeding (mm/min). |

Optionele velden zijn onder meer `flutes` (het aantal snijkanten, dat het voorstel voor de voeding per tand gebruikt) en `number` (het gereedschapsnummer in de besturing; zonder dit nummer wordt een gereedschap gepost als zijn positie in de lijst).

De snelste manier om alle velden te zien voor een soort die u nodig hebt, is in de app één zo'n gereedschap toe te voegen, op de pagina **Tool library** **Export library...** uit te voeren en het bestand te openen; de export is netjes opgemaakte JSON die u kunt lezen en met de hand kunt bewerken.

### Een uitgewerkt voorbeeld: van CSV naar `camcraft-tools`

Stel dat de export van uw gereedschapslijst er zo uitziet (lengtes in mm; de kolomnamen zijn wat uw systeem ook schrijft, u koppelt ze maar één keer):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Het bijbehorende CamCraft-bestand bevat dezelfde drie gereedschappen:

```json
{
  "format": "camcraft-tools",
  "version": 1,
  "units": "mm",
  "tools": [
    { "name": "10 mm flat", "definition": {
      "kind": "end_mill", "diameter": 10, "corner_r": 0, "tip_angle": 0,
      "pitch": 0, "flute_len": 22, "shank_d": 10, "shank_len": 40,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 8000, "feed": 1600, "flutes": 4, "number": 1 } },
    { "name": "6 mm ball", "definition": {
      "kind": "ball_nose", "diameter": 6, "corner_r": 3, "tip_angle": 0,
      "pitch": 0, "flute_len": 13, "shank_d": 6, "shank_len": 30,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 10000, "feed": 1200, "flutes": 2, "number": 2 } },
    { "name": "8.5 mm drill", "definition": {
      "kind": "drill", "diameter": 8.5, "corner_r": 0, "tip_angle": 118,
      "pitch": 0, "flute_len": 75, "shank_d": 8.5, "shank_len": 100,
      "holder_d": 40, "holder_len": 50, "material_group": "aluminium",
      "rpm": 3500, "feed": 350, "flutes": 2, "number": 3 } }
  ]
}
```

Let op wat de conversie moest beslissen. De kolom `stick_out` werd `shank_len`; de maat van de gereedschapshouder staat niet in de CSV, dus het script voegt één standaardcilinder voor de houder in (hier 40 mm bij 50 mm) die u daarna door uw echte gereedschapshouders vervangt; `tip_angle` is de punthoek van een boor, die niet in de CSV stond, dus het script geeft 118 graden op. Controleer elk van deze punten aan de hand van uw gereedschapsblad.

Een kort script doet de conversie. Dit is Python 3, zonder extra pakketten:

```python
import csv, json, sys

HOLDER_D, HOLDER_LEN = 40.0, 50.0   # placeholder holder; replace later
tools = []
with open(sys.argv[1], newline="") as f:
    for r in csv.DictReader(f):
        kind = r["kind"]
        tools.append({"name": r["name"], "definition": {
            "kind": kind,
            "diameter": float(r["diameter"]),
            "corner_r": float(r["corner_r"]),
            "tip_angle": 118.0 if kind == "drill" else 0.0,
            "pitch": 0.0,
            "flute_len": float(r["flute_len"]),
            "shank_d": float(r["shank_d"]),
            "shank_len": float(r["stick_out"]),
            "holder_d": HOLDER_D, "holder_len": HOLDER_LEN,
            "material_group": "aluminium",
            "rpm": float(r["rpm"]), "feed": float(r["feed"]),
            "flutes": int(r["flutes"]), "number": int(r["number"]),
        }})
json.dump({"format": "camcraft-tools", "version": 1, "units": "mm",
           "tools": tools}, open(sys.argv[2], "w"), indent=2)
```

Voer het uit als `python convert.py tools.csv shop.camtools`. Als uw gereedschapsblad in inches is, vermenigvuldig dan in het script de lengtes met 25.4 en de voedingen (inches per minuut) met 25.4. Controleer de uitvoer van het script door die te importeren: CamCraft weigert een bestand dat het niet begrijpt en noemt het gereedschap en het veld waar de fout zit.

### De bibliotheek importeren

Kies op de pagina **Tool library** **Import library...** en selecteer het bestand. Met een moduskeuze naast de knop bepaalt u wat er gebeurt met namen die al in het document staan:

- **Add (rename duplicates)**: overschrijft nooit. Een gereedschap dat identiek is aan een gereedschap dat u al hebt, wordt overgeslagen; een gereedschap met dezelfde naam dat verschilt, komt binnen onder een nieuwe naam, zoals `Name (2)`.
- **Update same-named**: een gereedschap met dezelfde naam krijgt ter plaatse de definitie uit het bestand en houdt zijn gereedschapsnummer, zodat bewerkingen die het gebruiken eraan gekoppeld blijven en als verouderd worden getoond totdat u ze opnieuw genereert. Namen die in het document ontbreken, worden toegevoegd.
- **Replace library**: het bestand wordt de volledige gereedschapsset van het document. Gereedschappen die niet in het bestand staan, worden verwijderd; als een bewerking een daarvan gebruikt, wordt de hele import geweigerd en verandert er niets.

De import meldt wat er is gedaan (toegevoegd, hernoemd, overgeslagen, bijgewerkt en, bij Replace, verwijderd), en elke import is één stap voor ongedaan maken. Dezelfde import is vanuit een script beschikbaar als `cam.importTools(path, "add" | "update" | "replace")`, en `cam.exportTools(path)` schrijft de gereedschappen van het document weer weg als bibliotheekbestand, wat ook een handige reservekopie is. Voer een script uit met `camcraft-cli script`; de opdrachten staan in `assets/scripts/cam.d.ts`.

### Gereedschapshouders

Een gereedschap begint met de eenvoudige houdercilinder uit `holder_d` en `holder_len`. Een gereedschap kan ook een getekend profiel van de gereedschapshouder of een geplaatst model van de gereedschapshouder hebben, in te stellen in het onderdeel Body van de gereedschapseditor (**Import body...**). Een bibliotheekbestand bevat zulke lichamen onder een sleutel `body` en importeert ze standaard (`holders` is true in `cam.importTools`; geef `false` mee om ze weg te laten, en de samenvatting telt dan de weggelaten gereedschapshouders). Voor een model van een gereedschapshouder dat uit een STEP-bestand van een leverancier is geïmporteerd, gelden dezelfde controles van eenheden en plaatsing die in de [handleiding voor werkstukhouders van leveranciers](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) zijn beschreven.

### Controleer voordat u gaat snijden

Vergelijk na het importeren een handvol gereedschappen met uw gereedschapsblad: diameter, spaangroeflengte, uitsteeklengte en gereedschapsnummer. Gereedschapsnummers zijn het belangrijkst. Een gereedschap zonder `number` wordt gepost als zijn positie in de lijst, en CamCraft weigert een programma te posten waarin twee gereedschappen hetzelfde nummer zouden posten.

## Modellen

Haal het werkstuk binnen met **File > Model**. STEP is het voorkeursformaat; STL- en OBJ-rasters worden ook geaccepteerd. Het model wordt in millimeters opgeslagen. Een STEP-bestand dat inches aangeeft, wordt in inches gelezen en in millimeters getoond, controleer daarom één bekende maat aan de hand van uw tekening: als die een factor 25.4 afwijkt, herstel dan het bestand voordat u verdergaat.

Een STEP-model wordt omgezet in een driehoeksraster. De grens voor dat raster is het STEP-facetbudget, standaard 30 miljoen driehoeken. Een model dat te groot is voor het budget, wordt gereduceerd geïmporteerd, en CamCraft meldt hoe nauwkeurig de oppervlaktes ervan worden benaderd: de controles ertegen zijn strenger, en bewerkingen op een model dat te grof is om te controleren, worden bij het posten geweigerd. Importeer het opnieuw met een groter budget om dat op te heffen: stel vóór het importeren **STEP facet budget (next import)** in op de modelpagina, of geef het mee vanuit een script, `cam.import(path, name, facetBudget)`. In beide gevallen worden waarden van 1 000 tot 60 000 000 geaccepteerd.

## Machines en posts

Kies in **Setup** de ingebouwde machine en post die het dichtst bij uw machine liggen; zie [Opspanningen](@/guide/set-up/setups.md) en [Posten](@/guide/check-and-post/posting.md). CamCraft levert machinebestanden (`.mch`) voor generieke freesmachines, een draaibank en een freesdraaimachine (een draaibank met aangedreven gereedschap), en voor verschillende Tormach- en andere machines, en posts (`.cps`-scripts) voor Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera en Fanuc Lathe. Voor een machine waarvoor er geen is, beschrijft de handleiding voor bijdragers [Machine onboarding](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) wat een machinebestand vastlegt en waar de gegevens vandaan komen.

De postprocessor van uw huidige systeem gaat niet mee, en de uitvoer ervan zou niet moeten worden overgenomen. Maak de machine opnieuw aan in een `.mch`-bestand aan de hand van de eigen handleiding van uw machine, en gebruik of schrijf een CamCraft-post. Er wordt niets geïmporteerd uit de machine- of postbestanden van een ander systeem.

Het eerste programma dat CamCraft voor een machine post, wordt beproefd zoals elke nieuwe post: lees de G-code, laat het proefdraaien met de spil uit en Z omhoog, en voer het regel voor regel (single-block) uit voordat er iets wordt gesneden. Dat de controles van CamCraft slagen, is geen certificaat dat uw machine veilig is.

## Begrippen

Uw huidige systeem heeft hiervoor eigen namen; die van CamCraft zijn:

| Begrip | In CamCraft |
|---|---|
| De manier waarop het werkstuk is opgespannen en georiënteerd | Een **opspanning**, desgewenst met een eigen machine en post |
| Het werkstukcoördinatensysteem | De **nulpuntverschuiving** van de opspanning, ingesteld via **Setup > Origin** |
| Het ruwe materiaal | **Stock**, dat kan doorlopen vanuit een eerdere opspanning |
| Een verspaningsstap | Een **operation**, in de lijst van de opspanning |
| Een snijgereedschap | Een **tool** in de gereedschapsbibliotheek, met een nummer in de besturing |
| De schrijver van het NC-bestand | Een **post** (`.cps`), uitgevoerd met de `.mch`-gegevens van de machine |

CamCraft weigert te posten wanneer het niet kan aantonen dat een programma veilig is ten opzichte van het model, het ruwe materiaal, de werkstukhouders en de machinegegevens die het kent. Dat kan strenger aanvoelen dan u gewend bent; zie [Wanneer CamCraft weigert](@/guide/reference/refusals.md).

## Wat niet wordt gemigreerd

Bestaande gereedschapsbanen en NC-programma's worden niet geïmporteerd. Bewerkingen worden in CamCraft opnieuw gegenereerd vanuit het werkstuk, en het programma wordt opnieuw gepost. Voedingen, toerentallen en snelheden en alle bewerkingsparameters worden opnieuw ingevoerd; houd daarbij uw oude instelblad naast het scherm. Machines en posts worden opnieuw aangemaakt zoals hierboven beschreven.

## Een checklist voor de eerste opdracht

1. Installeer en controleer de app ([Installeren](@/guide/getting-started/install.md), [Eerste start](@/guide/getting-started/first-run.md)).
2. Importeer uw gereedschapslijst en vergelijk die met uw gereedschapsblad.
3. Importeer het werkstuk en controleer één maat, inclusief de eenheid ervan.
4. Stel de machine, de post, het ruwe materiaal en de nulpuntverschuiving in ([Opspanningen](@/guide/set-up/setups.md)).
5. Voeg bewerkingen toe en genereer ze; lees de diagnosemeldingen.
6. Post ([Posten](@/guide/check-and-post/posting.md)). Een weigering is een resultaat, geen storing: lees die ([Weigeringen](@/guide/reference/refusals.md)).
7. Lees de G-code. Laat proefdraaien met de spil uit en Z omhoog, en voer het programma daarna regel voor regel (single-block) uit op de besturing voordat u materiaal gaat snijden.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
