+++
title = "Når du kommer fra et andet CAM-system"
description = "Hvad du kan tage med over i CamCraft fra dit nuværende CAM-system, hvordan du gør det, og hvad du skal lave om."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

CamCraft læser sine egne formater og neutrale formater. Det læser ikke værktøjsbiblioteksfiler, projektfiler eller postprocessorer fra noget andet CAM-system, og intet her beder det om det. Du tager en maskindel og en værktøjsliste med over i almindelige formater, og resten genskaber du. Denne side gennemgår det, med værktøjerne først.

## Opgradering til 0.26.0

CamCraft 0.26.0 gemmer projektformat **78**. Det åbner ældre projekter, der understøttes, og konverterer dem ved indlæsning. Ældre versioner, herunder 0.25.0, afviser et projekt, der er gemt af 0.26.0. Behold en ældre kopi, hvis en anden person stadig har brug for en ældre version. Denne formatændring omfatter betydningen af kordebredden ved afgratning, rækkefølgen for oprettelse af opspændinger og gemte værktøjsreservationer.

Generér hver **afstiknings**operation igen, før du poster et ældre projekt. Snitfugen ligger nu helt på stangsiden af afstiksplanet; en tidligere bane i cachen kan ikke postes, før den er genereret igen.

Senere udgivelser har ændret projektformatet igen. Udgivelsesnoterne opremser hver ændring, og en ældre CamCraft afviser et nyere projekt.

For en **STEP**-fil uden længdeenhed spørger desktopappen, om modellen er tegnet i **millimetres** eller **inches**. Vælg den tilsigtede enhed; Cancel importerer intet. CamCraft antager ikke længere millimeter. Import via MCP og scripts skal angive `units` (`"mm"` eller `"in"`). Se [Enheder og koordinater](@/guide/reference/units-and-coordinates.md#imported-models) for de eksisterende regler for enheder og grænserne for værktøjsholdere og emneholdere.

## Værktøjer

Fremgangsmåden er: Eksportér din værktøjsliste fra dit nuværende CAM-system i en neutral form (de fleste systemer kan skrive en værktøjsliste som CSV eller regneark), tilknyt dens kolonner til CamCrafts værktøjsfelter, skriv en CamCraft-værktøjsbiblioteksfil, og importér den.

En værktøjstabel fra Tormach PathPilot (`.csv`) eller en Hurco WinMax-tabel (`.TCM`) kræver ikke en sådan fil: CamCraft importerer den direkte. Se [Maskinens værktøjstabeller](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Værktøjsbiblioteksfilen

Et værktøjsbibliotek er en JSON-fil i CamCrafts eget format `camcraft-tools`, version 1. Appen foreslår filtypenavnet `.camtools`; et navn med `.json` virker også. Den ser sådan ud:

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

- `format` skal være nøjagtigt som vist. `version` er 1 for denne enkle form; CamCraft læser version 1 til 11 (et værktøj med en angivet `max_chip_load` gør filen til version 11). `units` er valgfri og skal, hvis den er med, være `"mm"`: alle længder i filen er i millimeter, uanset hvilke enheder appen viser. Omregn værktøjsskemaer i tommer til millimeter, før du skriver filen.
- Hvert værktøj skal have et entydigt `name`, der ikke er tomt. Et gentaget navn, en manglende definition eller en definition, der ikke består CamCrafts plausibilitetskontrol, får hele filen afvist, og meddelelsen nævner navnet; intet bliver halvt importeret.
- En ren liste af `{name, definition}`-objekter uden den omsluttende struktur accepteres også.

Et værktøjs `definition` indeholder disse felter. Alle felter er påkrævede, medmindre de er markeret som valgfrie; brug `0`, hvor et felt ikke gælder for værktøjstypen:

| Felt | Betydning |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, typerne til drejning `turning`, `groove`, `thread` og `form` samt flere; for en type, der ikke er nævnt her, skal du kopiere ordet fra en eksport af et værktøj af den type (se nedenfor). |
| `diameter` | Skærediameter, mm. Skal være over 0 og højst 500. |
| `corner_r` | Hjørneradius, mm. `0` for en flad skaftfræser; højst halvdelen af diameteren. |
| `tip_angle` | Den samlede spidsvinkel i grader, som læses for bor (for eksempel `118`). Valgfri, standardværdien er `0`. |
| `pitch` | Gevindets deling i mm pr. omdrejning, som læses for snittappe. Valgfri, standardværdien er `0`. |
| `flute_len` | Længden af de skærende spor, mm. |
| `shank_d`, `shank_len` | Skaftets diameter og længde, mm. |
| `holder_d`, `holder_len` | Værktøjsholdercylinderens diameter og længde, mm: det enkle holderlegeme, som kontrollerne for kollision bruger. |
| `material_group` | Tekstbetegnelse for det materiale, som de foreslåede skæredata gælder for. |
| `rpm`, `feed` | Foreslået spindelomdrejningstal (rpm) og tilspænding (mm/min). |

Valgfrie felter omfatter `flutes` (antallet af skær, som forslaget til tilspænding pr. tand læser) og `number` (værktøjsnummeret i styringen; uden det postes et værktøj med sin placering i listen som nummer).

Den hurtigste måde at se alle felter for en type, du har brug for, er at tilføje et sådant værktøj i appen, køre **Export library...** på siden **Tool library** og åbne filen; eksporten er pænt formateret JSON, som du kan læse og redigere i hånden.

### Et gennemregnet eksempel: CSV til `camcraft-tools`

Antag, at eksporten af din værktøjsliste ser sådan ud (længder i mm; kolonnenavnene er dem, dit system nu skriver, og du tilknytter dem kun én gang):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Den tilsvarende CamCraft-fil indeholder de samme tre værktøjer:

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

Læg mærke til, hvad konverteringen måtte afgøre. Kolonnen `stick_out` blev til `shank_len`; holderens størrelse står ikke i CSV-filen, så scriptet indsætter én standardcylinder for værktøjsholderen (her 40 mm gange 50 mm), som du bagefter erstatter med dine rigtige holdere; `tip_angle` er spidsvinklen på et bor, som CSV-filen ikke havde med, så scriptet angiver 118 grader. Kontrollér hver af disse mod dit værktøjsskema.

Et kort script udfører konverteringen. Dette er Python 3 uden ekstra pakker:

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

Kør det som `python convert.py tools.csv shop.camtools`. Hvis dit værktøjsskema er i tommer, skal du i scriptet gange længderne med 25.4 og tilspændingerne (tommer pr. minut) med 25.4. Kontrollér scriptets output ved at importere det: CamCraft afviser en fil, det ikke forstår, og nævner det værktøj og felt, der er fejl i.

### Import af biblioteket

På siden **Tool library** skal du vælge **Import library...** og vælge filen. Ved siden af knappen bestemmer et valg af tilstand, hvad der skal ske med navne, som dokumentet allerede har:

- **Add (rename duplicates)**: overskriver aldrig. Et værktøj, der er identisk med et, du allerede har, springes over; et værktøj med samme navn, der er anderledes, kommer ind under et nyt navn såsom `Name (2)`.
- **Update same-named**: et værktøj med samme navn overtager filens definition på sin plads og beholder sit værktøjsnummer, så operationer, der bruger det, forbliver tilknyttet og vises som forældede, indtil du genererer dem igen. Navne, som dokumentet mangler, tilføjes.
- **Replace library**: filen bliver dokumentets samlede værktøjssæt. Værktøjer, som filen mangler, fjernes; hvis en operation bruger et af dem, afvises hele importen, og intet ændres.

Importen rapporterer, hvad den gjorde (tilføjet, omdøbt, sprunget over, opdateret og, ved Replace, fjernet), og hver import er ét fortrydelsestrin. Den samme import er tilgængelig fra et script som `cam.importTools(path, "add" | "update" | "replace")`, og `cam.exportTools(path)` skriver dokumentets værktøjer ud igen som en biblioteksfil, hvilket også er en praktisk sikkerhedskopi. Kør et script med `camcraft-cli script`; kommandoerne er opført i `assets/scripts/cam.d.ts`.

### Værktøjsholdere

Et værktøj starter med den enkle værktøjsholdercylinder fra `holder_d` og `holder_len`. Et værktøj kan også have en tegnet holderprofil eller en placeret holdermodel, som indstilles i værktøjseditorens afsnit Body (**Import body...**). En biblioteksfil har sådanne holderlegemer med under en `body`-nøgle og importerer dem som standard (`holders` er true i `cam.importTools`; angiv `false` for at udelade dem, og så tæller opsummeringen de udeladte holdere). En holdermodel, der er importeret fra en leverandørs STEP-fil, følger de samme kontroller af enhed og placering, som er beskrevet i [vejledningen til leverandørers emneholdere](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Kontrollér, før du tager et snit

Sammenlign efter importen en håndfuld værktøjer med dit værktøjsskema: diameter, sporlængde, udhæng og værktøjsnummer. Værktøjsnumrene betyder mest. Et værktøj uden `number` postes med sin placering i listen som nummer, og CamCraft afviser at poste et program, hvor to værktøjer ville blive postet med samme nummer.

## Modeller

Hent maskindelen ind med **File > Model**. STEP er det foretrukne format; gitre i STL og OBJ accepteres også. Modellen gemmes i millimeter. En STEP-fil, der angiver tommer, læses i tommer og vises i millimeter, så kontrollér et kendt mål mod din tegning: Hvis det afviger med en faktor 25.4, skal du rette filen, før du går videre.

En STEP-model omdannes til et trekantgitter. Grænsen for det gitter er STEP-facetbudgettet, som standard 30 millioner trekanter. En model, der er for stor til budgettet, importeres reduceret, og CamCraft oplyser, hvor nøjagtigt dens overflader er tilnærmet: kontroller mod den er strengere, og operationer på en model, der er for grov til at kontrollere, afvises ved postningen. Importér den igen med et større budget for at undgå det: indstil **STEP facet budget (next import)** på modelsiden før importen, eller angiv det fra et script, `cam.import(path, name, facetBudget)`. I begge tilfælde accepteres 1 000 til 60 000 000.

## Maskiner og postprocessorer

Vælg i **Setup** den indbyggede maskine og postprocessor, der ligger tættest på din maskine; se [Opspændinger](@/guide/set-up/setups.md) og [Postning](@/guide/check-and-post/posting.md). CamCraft leveres med maskinfiler (`.mch`) til generiske fræsemaskiner, en drejebænk og en dreje-fræsemaskine (en drejebænk med drevne værktøjer) samt til flere Tormach-maskiner og andre maskiner, og med postprocessorer (`.cps`-scripts) til Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera og Fanuc Lathe. For en maskine, der ikke har nogen, beskriver bidragyderguiden [Tilføjelse af maskiner](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md), hvad en maskinfil registrerer, og hvor dens oplysninger kommer fra.

Postprocessoren fra dit nuværende system følger ikke med over, og dens output bør ikke kopieres over. Genskab maskinen i en `.mch`-fil ud fra din maskines egen manual, og brug eller skriv en CamCraft-postprocessor. Intet importeres fra et andet systems maskin- eller postprocessorfiler.

Det første program, som CamCraft poster til en maskine, prøves af som enhver ny post: læs G-koden, prøvekør det med spindlen slukket og Z hævet, og kør det blok for blok, før det udfører noget snit. At CamCrafts kontroller er bestået, er ikke et bevis på, at din maskine er sikker.

## Begreber

Dit nuværende system har sine egne navne for disse; CamCrafts er:

| Begreb | I CamCraft |
|---|---|
| En fastspænding og orientering af maskindelen | En **opspænding** med sin egen maskine og post, hvis du ønsker det |
| Emnets koordinatsystem | Opspændingens **nulpunktforskydning**, som indstilles fra **Setup > Origin** |
| Råmaterialet | **Stock**, som kan føres videre fra en tidligere opspænding |
| Et bearbejdningstrin | En **operation** på opspændingens liste |
| Et skæreværktøj | Et **tool** i værktøjsbiblioteket med et nummer i styringen |
| Det, der skriver NC-filen | En **post** (`.cps`), som køres med maskinens `.mch`-oplysninger |

CamCraft nægter at poste, når det ikke kan påvise, at et program er sikkert i forhold til den model, det råemne, de emneholdere og de maskinoplysninger, det kender. Det kan føles strengere, end du er vant til; se [Når CamCraft afviser](@/guide/reference/refusals.md).

## Det, der ikke kan overføres

Eksisterende værktøjsbaner og NC-programmer importeres ikke. Operationerne genereres på ny i CamCraft ud fra maskindelen, og programmet postes igen. Tilspændinger, hastigheder og alle operationsparametre indtastes igen; hav dit gamle opspændingsark liggende ved siden af skærmen, mens du gør det. Maskiner og poster oprettes på ny som beskrevet ovenfor.

## Tjekliste til det første job

1. Installér og kontrollér appen ([Installation](@/guide/getting-started/install.md), [Første start](@/guide/getting-started/first-run.md)).
2. Importér din værktøjsliste, og sammenlign den med dit værktøjsark.
3. Importér maskindelen, og kontrollér ét mål, herunder dets enhed.
4. Indstil maskine, post, råemne og nulpunktforskydning ([Opspændinger](@/guide/set-up/setups.md)).
5. Tilføj operationer, og generér dem; læs diagnosticeringsmeddelelserne.
6. Post ([Postning](@/guide/check-and-post/posting.md)). En afvisning er et resultat, ikke en fejl: læs den ([Afvisninger](@/guide/reference/refusals.md)).
7. Læs G-koden. Prøvekør med spindlen slukket og Z hævet, og kør derefter blok for blok på styringen, før du skærer i materiale.

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
