+++
title = "Bytte fra et annet CAM-system"
description = "Hva du kan ta med deg inn i CamCraft fra CAM-systemet du bruker nå, hvordan du tar det med, og hva du må gjøre på nytt."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

CamCraft leser sine egne formater og nøytrale formater. Det leser ikke verktøybibliotekfiler, prosjektfiler eller postprosessorer fra noe annet CAM-system, og ingenting her ber det om det. Du overfører en del og en verktøyliste i enkle formater, og resten lager du på nytt. Denne siden går gjennom dette, med verktøyene først.

## Oppgradere til 0.26.0

CamCraft 0.26.0 lagrer i prosjektformat **78**. Det åpner eldre prosjekter som støttes, og konverterer dem ved innlasting. Eldre versjoner, inkludert 0.25.0, avviser et prosjekt som er lagret med 0.26.0. Ta vare på en eldre kopi hvis en annen person fortsatt trenger en eldre versjon. Denne formatendringen omfatter betydningen av kordebredden for Deburr (avgrading), rekkefølgen oppspenningene ble opprettet i, og lagrede verktøyreservasjoner.

Generer hver **part-off**-operasjon på nytt før du poster et eldre prosjekt. Snittspalten ligger nå i sin helhet på stangsiden av avstikkingsplanet; en tidligere bufret bane kan ikke postes før den er generert på nytt.

Senere utgivelser har endret prosjektformatet igjen. Utgivelsesmerknadene lister opp hver endring, og en eldre CamCraft avviser et nyere prosjekt.

For en **STEP**-fil uten lengdeenhet spør skrivebordsappen om modellen ble tegnet i **millimetres** eller **inches**. Velg den tiltenkte enheten; Cancel importerer ingenting. CamCraft forutsetter ikke lenger millimeter. Import via MCP og skript må angi `units` (`"mm"` eller `"in"`). Se [Enheter og koordinater](@/guide/reference/units-and-coordinates.md#imported-models) for de gjeldende enhetsreglene og grensene for verktøyholdere og fiksturer.

## Verktøy

Fremgangsmåten er: Eksporter verktøylisten fra CAM-systemet du bruker nå, i en nøytral form (de fleste systemer kan skrive en verktøyliste som CSV eller regneark), koble kolonnene til verktøyfeltene i CamCraft, skriv en verktøybibliotekfil for CamCraft, og importer den.

En verktøytabell fra Tormach PathPilot (`.csv`) eller en tabell fra Hurco WinMax (`.TCM`) trenger ingen slik fil: CamCraft importerer den direkte. Se [Maskinens verktøytabeller](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Verktøybibliotekfilen

Et verktøybibliotek er en JSON-fil i CamCrafts eget format `camcraft-tools`, versjon 1. Appen foreslår filendelsen `.camtools`; et navn med `.json` fungerer også. Den ser slik ut:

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

- `format` må være nøyaktig som vist. `version` er 1 for denne enkle formen; CamCraft leser versjon 1 til 11 (et verktøy med angitt `max_chip_load` gjør filen til versjon 11). `units` er valgfri, og hvis den finnes, må den være `"mm"`: alle lengder i filen er i millimeter, uansett hvilke enheter appen viser. Hvis et verktøyark er i tommer, regner du det om til millimeter før du skriver filen.
- Hvert verktøy må ha en unik `name` som ikke er tom. Et navn som gjentas, en manglende definisjon eller en definisjon som ikke består CamCrafts plausibilitetskontroll, gjør at hele filen avvises, og meldingen oppgir navnet på det det gjelder; ingenting blir halvveis importert.
- En ren liste med `{name, definition}`-objekter uten den omsluttende strukturen godtas også.

`definition` for et verktøy inneholder disse feltene. Alle felt er obligatoriske med mindre de er merket som valgfrie; bruk `0` der et felt ikke gjelder for verktøytypen:

| Felt | Betydning |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, typene for dreiing `turning`, `groove`, `thread` og `form`, og flere; for en type som ikke er listet her, kopierer du ordet fra en eksport av et verktøy av den typen (se nedenfor). |
| `diameter` | Skjærediameter, mm. Må være over 0 og høyst 500. |
| `corner_r` | Hjørneradius, mm. `0` for en flat endefres; høyst halve diameteren. |
| `tip_angle` | Hele spissvinkelen (fra side til side) i grader, leses for bor (for eksempel `118`). Valgfri, standardverdien er `0`. |
| `pitch` | Gjengens stigning i mm per omdreining, leses for gjengetapper. Valgfri, standardverdien er `0`. |
| `flute_len` | Lengden på skjæresporene, mm. |
| `shank_d`, `shank_len` | Skaftets diameter og lengde, mm. |
| `holder_d`, `holder_len` | Diameter og lengde på verktøyholdersylinderen, mm: det enkle holderlegemet som kollisjonskontrollene bruker. |
| `material_group` | Tekstetikett for materialet de foreslåtte skjæredataene gjelder for. |
| `rpm`, `feed` | Foreslått turtall (rpm) og matehastighet (mm/min). |

Valgfrie felt omfatter `flutes` (antall skjærekanter, som forslaget til mating per tann leser) og `number` (verktøynummeret i styringen; uten det postes et verktøy med plassen sin i listen som nummer).

Den raskeste måten å se alle feltene for en type du trenger, er å legge til et slikt verktøy i appen, kjøre **Export library...** på siden **Tool library** og åpne filen; eksporten er pent formatert JSON som du kan lese og redigere for hånd.

### Et gjennomarbeidet eksempel: CSV til `camcraft-tools`

Anta at eksporten av verktøylisten din ser slik ut (lengder i mm; kolonnenavnene er det systemet ditt skriver, du kobler dem bare én gang):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Den tilsvarende CamCraft-filen inneholder de samme tre verktøyene:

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

Legg merke til hva konverteringen måtte avgjøre. Kolonnen `stick_out` ble til `shank_len`; holderstørrelsen finnes ikke i CSV-filen, så skriptet setter inn én standard holdersylinder (her 40 mm ganger 50 mm) som du etterpå erstatter med de virkelige verktøyholderne dine; `tip_angle` er spissvinkelen på et bor, som CSV-filen ikke hadde med, så skriptet angir 118 grader. Kontroller hver av disse mot verktøyarket ditt.

Et kort skript gjør konverteringen. Dette er Python 3, uten ekstra pakker:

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

Kjør det som `python convert.py tools.csv shop.camtools`. Hvis verktøyarket ditt er i tommer, multipliserer du lengdene med 25.4 og matehastighetene (tommer per minutt) med 25.4 i skriptet. Kontroller resultatet fra skriptet ved å importere det: CamCraft avviser en fil det ikke forstår, og oppgir hvilket verktøy og felt som har feil.

### Importere biblioteket

På siden **Tool library** velger du **Import library...** og velger filen. Ved siden av knappen bestemmer et modusvalg hva som skal gjøres med navn dokumentet allerede har:

- **Add (rename duplicates)**: overskriver aldri. Et verktøy som er identisk med et du allerede har, hoppes over; et verktøy med samme navn som er forskjellig, kommer inn under et nytt navn, for eksempel `Name (2)`.
- **Update same-named**: et verktøy med samme navn får definisjonen fra filen på samme plass og beholder verktøynummeret, slik at operasjonene som bruker det, forblir knyttet til det og vises som utdaterte til du genererer dem på nytt. Navn som dokumentet mangler, legges til.
- **Replace library**: filen blir dokumentets komplette verktøysett. Verktøy som filen mangler, fjernes; hvis en operasjon bruker et av dem, avvises hele importen, og ingenting endres.

Importen rapporterer hva den gjorde (lagt til, fått nytt navn, hoppet over, oppdatert og, for Replace, fjernet), og hver import er ett angretrinn. Den samme importen er tilgjengelig fra et skript som `cam.importTools(path, "add" | "update" | "replace")`, og `cam.exportTools(path)` skriver dokumentets verktøy ut igjen som en bibliotekfil, som også er en praktisk sikkerhetskopi. Kjør et skript med `camcraft-cli script`; kommandoene er listet opp i `assets/scripts/cam.d.ts`.

### Verktøyholdere

Et verktøy starter med den enkle holdersylinderen fra `holder_d` og `holder_len`. Et verktøy kan også ha en tegnet holderprofil eller en plassert holdermodell, som settes i Body-delen i verktøyredigereren (**Import body...**). En bibliotekfil har slike legemer under en `body`-nøkkel og importerer dem som standard (`holders` er true i `cam.importTools`; send `false` for å utelate dem, og sammendraget teller da verktøyholderne som er utelatt). En holdermodell som er importert fra en STEP-fil fra en leverandør, følger de samme enhets- og plasseringskontrollene som er beskrevet i [veiledningen for leverandørfiksturer](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Kontroller før du tar snitt

Etter importen sammenligner du en håndfull verktøy med verktøyarket ditt: diameter, sporlengde, utstikk og verktøynummer. Verktøynumrene er viktigst. Et verktøy uten `number` postes med plassen sin i listen som nummer, og CamCraft nekter å poste et program der to verktøy ville blitt postet med samme nummer.

## Modeller

Hent inn delen med **File > Model**. STEP er det foretrukne formatet; gitternett i STL og OBJ godtas også. Modellen lagres i millimeter. En STEP-fil som oppgir tommer, leses i tommer og vises i millimeter, så kontroller én kjent dimensjon mot tegningen din: hvis den avviker med en faktor på 25.4, retter du filen før du går videre.

En STEP-modell gjøres om til et gitternett av trekanter. Grensen for dette gitternettet er STEP-fasettbudsjettet, som standard 30 million trekanter. En modell som er for stor for budsjettet, importeres redusert, og CamCraft oppgir hvor nøyaktig overflatene er tilnærmet: kontroller mot den er strengere, og operasjoner på en modell som er for grov til å kontrolleres, avvises ved posting. Importer den på nytt med et større budsjett for å unngå dette: sett **STEP facet budget (next import)** på modellsiden før du importerer, eller send det fra et skript, `cam.import(path, name, facetBudget)`. Begge måter godtar 1 000 til 60 000 000.

## Maskiner og postprosessorer

Velg den innebygde maskinen og postprosessoren som ligger nærmest maskinen din, i **Setup**; se [Oppspenninger](@/guide/set-up/setups.md) og [Posting](@/guide/check-and-post/posting.md). CamCraft leveres med maskinfiler (`.mch`) for generiske fresemaskiner, en dreiebenk og en fres-dreiemaskin (en dreiebenk med drevne verktøy) og for flere Tormach-maskiner og andre maskiner, og postprosessorer (`.cps`-skript) for Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera og Fanuc Lathe. For en maskin som ikke har noen, beskriver bidragsyterveiledningen [Innføring av maskiner](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) hva en maskinfil registrerer, og hvor opplysningene i den kommer fra.

Postprosessoren til systemet du bruker nå, kan ikke overføres, og utdataene fra den bør ikke kopieres over. Lag maskinen på nytt i en `.mch`-fil ut fra maskinens egen håndbok, og bruk eller skriv en CamCraft-postprosessor. Ingenting importeres fra maskin- eller postfilene til et annet system.

Det første programmet CamCraft postprosesserer for en maskin, prøves ut som med enhver ny postprosessor: les G-koden, tørrkjør programmet med spindelen av og Z hevet, og kjør det blokk for blokk før det tar noe snitt. At CamCrafts kontroller er bestått, er ikke et sertifikat på at maskinen din er trygg.

## Begreper

Det nåværende systemet ditt har egne navn på disse; CamCrafts navn er:

| Idé | I CamCraft |
|---|---|
| En oppspenning og orientering av delen | En **oppspenning**, med egen maskin og postprosessor om du vil |
| Arbeidskoordinatsystemet | Oppspenningens **nullpunktsforflytning**, satt fra **Setup > Origin** |
| Råmaterialet | **Stock**, som kan føres videre fra en tidligere oppspenning |
| Et bearbeidingstrinn | En **operation** i oppspenningens liste |
| Et skjæreverktøy | Et **tool** i verktøybiblioteket, med et nummer i styringen |
| Programmet som skriver NC-filen | En **postprosessor** (`.cps`), kjørt med maskinens `.mch`-opplysninger |

CamCraft nekter å postprosessere når det ikke kan vise at et program er trygt ut fra det det vet om modellen, emnet, fiksturene og maskinen. Det kan føles strengere enn du er vant til; se [Når CamCraft avviser](@/guide/reference/refusals.md).

## Hva som ikke overføres

Eksisterende verktøybaner og NC-programmer importeres ikke. Bearbeidingene genereres på nytt i CamCraft ut fra delen, og programmet postprosesseres på nytt. Matehastigheter, turtall og alle bearbeidingsparametere legges inn på nytt; ha det gamle oppspenningsarket ved siden av skjermen mens du gjør det. Maskiner og postprosessorer opprettes på nytt som beskrevet ovenfor.

## Sjekkliste for første jobb

1. Installer og kontroller appen ([Installasjon](@/guide/getting-started/install.md), [Første oppstart](@/guide/getting-started/first-run.md)).
2. Importer verktøylisten din og sammenlign den med verktøyarket ditt.
3. Importer delen og kontroller én dimensjon, inkludert enheten.
4. Angi maskin, postprosessor, emne og nullpunktsforflytning ([Oppspenninger](@/guide/set-up/setups.md)).
5. Legg til bearbeidinger og generer dem; les diagnosemeldingene.
6. Postprosesser ([Postprosessering](@/guide/check-and-post/posting.md)). En avvisning er et resultat, ikke en feil: les den ([Avvisninger](@/guide/reference/refusals.md)).
7. Les G-koden. Tørrkjør med spindelen av og Z hevet, og kjør deretter blokk for blokk på styringen før du skjærer i materiale.

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=no&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
