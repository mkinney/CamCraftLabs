+++
title = "Byta från ett annat CAM-system"
description = "Vad du kan ta med till CamCraft från ditt nuvarande CAM-system, hur du tar med det och vad du får göra om."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

CamCraft läser sina egna format och neutrala format. Det läser inte verktygsbiblioteksfiler, projektfiler eller postprocessorer från något annat CAM-system, och ingenting här kräver att det gör det. Du för över en detalj och en verktygslista i enkla format, och du återskapar resten. Den här sidan går igenom hur det går till, med verktygen först.

## Uppgradera till 0.26.0

CamCraft 0.26.0 sparar projektformat **78**. Det öppnar äldre projekt som stöds och konverterar dem vid inläsning. Äldre versioner, inklusive 0.25.0, vägrar att öppna ett projekt som sparats av 0.26.0. Spara en äldre kopia om någon annan fortfarande behöver en äldre version. Denna formatändring omfattar innebörden av kordabredd i Deburr, ordningen i vilken uppställningar skapats och sparade verktygsreservationer.

Generera varje **part-off**-operation på nytt innan du postar ett äldre projekt. Skåran ligger nu helt på stångsidan av avstickningsplanet; en tidigare cachad bana kan inte postas förrän den har genererats på nytt.

Senare versioner har ändrat projektformatet igen. Versionsinformationen listar varje ändring, och en äldre CamCraft avvisar ett nyare projekt.

För en **STEP**-fil utan längdenhet frågar skrivbordsappen om modellen ritades i **millimeter** eller **tum**. Välj den avsedda enheten; Cancel importerar ingenting. CamCraft förutsätter inte längre millimeter. Import via MCP och skript måste ange `units` (`"mm"` eller `"in"`). Se [Enheter och koordinater](@/guide/reference/units-and-coordinates.md#imported-models) för de befintliga enhetsreglerna och gränserna för verktygshållare och fixturer.

## Verktyg

Vägen är denna: exportera verktygslistan från ditt nuvarande CAM-system i ett neutralt format (de flesta system kan skriva en verktygslista som CSV eller kalkylblad), mappa dess kolumner till CamCrafts verktygsfält, skriv en CamCraft-fil med ett verktygsbibliotek och importera den.

En verktygstabell från Tormach PathPilot (`.csv`) eller en tabell från Hurco WinMax (`.TCM`) behöver ingen sådan fil: CamCraft importerar den direkt. Se [Maskinens verktygstabeller](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Filen med verktygsbiblioteket

Ett verktygsbibliotek är en JSON-fil i CamCrafts eget format `camcraft-tools`, version 1. Appen föreslår filändelsen `.camtools`; ett namn med `.json` fungerar också. Det ser ut så här:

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

- `format` måste vara exakt som visat. `version` är 1 för denna enkla form; CamCraft läser versionerna 1 till 11 (ett verktyg med angivet `max_chip_load` gör filen till version 11). `units` är valfritt, och om det finns måste det vara `"mm"`: alla längder i filen är i millimeter, oavsett vilka enheter appen visar. Räkna om verktygsblad i tum innan du skriver filen.
- Varje verktyg behöver ett unikt `name` som inte är tomt. Ett upprepat namn, en saknad definition eller en definition som inte klarar CamCrafts rimlighetskontroll gör att hela filen avvisas, och meddelandet anger namnet; ingenting importeras halvvägs.
- En ren lista med objekt av typen `{name, definition}` utan det omslutande höljet godtas också.

Ett verktygs `definition` innehåller dessa fält. Varje fält är obligatoriskt om det inte är markerat som valfritt; använd `0` där ett fält inte gäller för verktygstypen:

| Fält | Betydelse |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, typerna för svarvning `turning`, `groove`, `thread` och `form`, med flera; för en typ som inte listas här kopierar du ordet från en export av ett verktyg av den typen (se nedan). |
| `diameter` | Skärdiameter, mm. Måste vara större än 0 och högst 500. |
| `corner_r` | Hörnradie, mm. `0` för en plan ändfräs; högst halva diametern. |
| `tip_angle` | Spetsvinkel (inkluderad vinkel) i grader, läses för borrar (till exempel `118`). Valfritt, standardvärdet är `0`. |
| `pitch` | Gängstigning i mm per varv, läses för gängtappar. Valfritt, standardvärdet är `0`. |
| `flute_len` | Längden på de skärande spånkanalerna, mm. |
| `shank_d`, `shank_len` | Skaftets diameter och längd, mm. |
| `holder_d`, `holder_len` | Diameter och längd på verktygshållarens cylinder, mm: den enkla hållarkropp som kollisionskontrollerna använder. |
| `material_group` | Textetikett för det material som de föreslagna skärdata gäller för. |
| `rpm`, `feed` | Föreslaget spindelvarvtal (rpm) och matning (mm/min). |

Till de valfria fälten hör `flutes` (antalet skäreggar, som förslaget för matning per tand läser) och `number` (verktygsnumret i kontrollsystemet; utan det postas verktyget med sin plats i listan som nummer).

Det snabbaste sättet att se alla fält för en typ du behöver är att lägga till ett sådant verktyg i appen, köra **Export library...** på sidan **Tool library** och öppna filen; exporten är snyggt formaterad JSON som du kan läsa och redigera för hand.

### Ett genomarbetat exempel: CSV till `camcraft-tools`

Anta att exporten av din verktygslista ser ut så här (längder i mm; kolumnnamnen är de som ditt system skriver, du mappar dem bara en gång):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Motsvarande CamCraft-fil innehåller samma tre verktyg:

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

Lägg märke till vad konverteringen var tvungen att bestämma. Kolumnen `stick_out` blev `shank_len`; verktygshållarens storlek finns inte i CSV-filen, så skriptet lägger in en standardcylinder för verktygshållaren (här 40 mm gånger 50 mm) som du efteråt byter ut mot dina riktiga verktygshållare; `tip_angle` är spetsvinkeln på en borr, som CSV-filen inte innehöll, så skriptet anger 118 grader. Kontrollera vart och ett av dessa mot ditt verktygsblad.

Ett kort skript gör konverteringen. Det här är Python 3, utan extra paket:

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

Kör det som `python convert.py tools.csv shop.camtools`. Om ditt verktygsblad är i tum, multiplicera längderna med 25.4 och matningshastigheterna (tum per minut) med 25.4 i skriptet. Kontrollera skriptets utdata genom att importera den: CamCraft avvisar en fil som det inte förstår och namnger det verktyg och det fält som är felaktigt.

### Importera verktygsbiblioteket

På sidan **Tool library** väljer du **Import library...** och väljer filen. Bredvid knappen finns ett lägesval som anger vad som ska göras med namn som dokumentet redan har:

- **Add (rename duplicates)**: skriver aldrig över. Ett verktyg som är identiskt med ett du redan har hoppas över; ett verktyg med samma namn som skiljer sig läggs in under ett nytt namn, till exempel `Name (2)`.
- **Update same-named**: ett verktyg med samma namn får filens definition på plats och behåller sitt verktygsnummer, så operationer som använder det förblir kopplade och visas som inaktuella tills du genererar om dem. Namn som saknas i dokumentet läggs till.
- **Replace library**: filen blir dokumentets hela verktygsuppsättning. Verktyg som saknas i filen tas bort; om en operation använder något av dem avvisas hela importen och ingenting ändras.

Importen rapporterar vad den gjorde (tillagda, omdöpta, överhoppade, uppdaterade och, för Replace, borttagna), och varje import är ett ångra-steg. Samma import är tillgänglig från ett skript som `cam.importTools(path, "add" | "update" | "replace")`, och `cam.exportTools(path)` skriver ut dokumentets verktyg igen som en fil med ett verktygsbibliotek, vilket också är en praktisk säkerhetskopia. Kör ett skript med `camcraft-cli script`; verben listas i `assets/scripts/cam.d.ts`.

### Verktygshållare

Ett verktyg börjar med den enkla hållarcylindern för verktygshållaren från `holder_d` och `holder_len`. Ett verktyg kan även ha en ritad hållarprofil eller en placerad modell av verktygshållaren, som ställs in i verktygsredigerarens avsnitt Body (**Import body...**). En fil med ett verktygsbibliotek har sådana kroppar under nyckeln `body` och importerar dem som standard (`holders` är true i `cam.importTools`; skicka `false` för att utelämna dem, och sammanfattningen räknar då de utelämnade verktygshållarna). En modell av en verktygshållare som importeras från en leverantörs STEP-fil genomgår samma kontroller av enhet och placering som beskrivs i [guiden för leverantörers fixturer](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Kontrollera innan du skär

Jämför efter importen några verktyg med ditt verktygsblad: diameter, spånkanalslängd, utstick och verktygsnummer. Verktygsnumren är viktigast. Ett verktyg utan `number` postas med sin plats i listan som nummer, och CamCraft vägrar att posta ett program där två verktyg skulle postas med samma nummer.

## Modeller

Hämta in detaljen med **File > Model**. STEP är det rekommenderade formatet; gallernät i STL och OBJ godtas också. Modellen lagras i millimeter. En STEP-fil som anger tum läses i tum och visas i millimeter, så kontrollera ett känt mått mot din ritning: om det avviker med 25.4 gånger, rätta filen innan du går vidare.

En STEP-modell omvandlas till ett gallernät av trianglar. Gränsen för det gallernätet är STEP-fasettbudgeten, 30 miljoner trianglar som standard. En modell som är för stor för budgeten importeras reducerad, och CamCraft anger hur noggrant dess ytor är approximerade: kontrollerna mot den är strängare, och operationer på en modell som är för grov att kontrollera avvisas vid postningen. Importera den igen med en större budget för att komma ifrån det: ställ in **STEP facet budget (next import)** på modellsidan före importen, eller skicka värdet från ett skript, `cam.import(path, name, facetBudget)`. I båda fallen godtas 1 000 till 60 000 000.

## Maskiner och postprocessorer

Välj i **Setup** den inbyggda maskin och postprocessor som ligger närmast din maskin; se [Uppställningar](@/guide/set-up/setups.md) och [Postning](@/guide/check-and-post/posting.md). CamCraft levereras med maskinfiler (`.mch`) för generiska fräsmaskiner, en svarv och en frässvarv (en svarv med drivna verktyg), och för flera Tormach-maskiner och andra maskiner, samt postprocessorer (skript av typen `.cps`) för Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera och Fanuc Lathe. För en maskin som saknar sådana beskriver bidragsguiden [Lägga till en maskin](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) vad en maskinfil innehåller och var dess uppgifter kommer ifrån.

Postprocessorn i ditt nuvarande system följer inte med, och dess utdata bör inte kopieras över. Bygg upp maskinen på nytt i en `.mch`-fil utifrån maskinens egen manual, och använd eller skriv en CamCraft-postprocessor. Ingenting importeras från ett annat systems maskinfiler eller postfiler.

Det första programmet som CamCraft postar för en maskin provas in som med vilken ny postprocessor som helst: läs G-koden, torrkör det med spindeln avstängd och Z upphöjd, och kör det block för block innan det skär något. Att CamCrafts kontroller godkänns är inget intyg på att din maskin är säker.

## Begrepp

Ditt nuvarande system har egna namn på dessa; CamCrafts är:

| Begrepp | I CamCraft |
|---|---|
| En fastspänning och orientering av detaljen | En **uppställning**, med egen maskin och postprocessor om du vill |
| Arbetsstyckets koordinatsystem | Uppställningens **arbetsoffset**, som ställs in från **Setup > Origin** |
| Råmaterialet | **Stock**, som kan föras vidare från en tidigare uppställning |
| Ett bearbetningssteg | En **operation**, i uppställningens lista |
| Ett skärande verktyg | Ett **tool** i verktygsbiblioteket, med ett nummer i kontrollsystemet |
| Det som skriver NC-filen | En **postprocessor** (`.cps`), som körs med maskinens uppgifter i `.mch` |

CamCraft vägrar att posta när det inte kan visa att ett program är säkert mot den modell, det detaljämne, de fixturer och de maskinuppgifter som det känner till. Det kan kännas strängare än du är van vid; se [När CamCraft vägrar](@/guide/reference/refusals.md).

## Vad som inte följer med

Befintliga verktygsbanor och NC-program importeras inte. Operationerna genereras på nytt i CamCraft utifrån detaljen, och programmet postas igen. Matningar, varvtal och alla operationsparametrar matas in på nytt; ha ditt gamla uppställningsblad bredvid skärmen medan du gör det. Maskiner och postprocessorer skapas på nytt enligt beskrivningen ovan.

## Checklista för det första jobbet

1. Installera och kontrollera appen ([Installera](@/guide/getting-started/install.md), [Första körningen](@/guide/getting-started/first-run.md)).
2. Importera din verktygslista och jämför den med ditt verktygsblad.
3. Importera detaljen och kontrollera ett mått, inklusive dess enhet.
4. Ställ in maskin, postprocessor, detaljämne och arbetsoffset ([Uppställningar](@/guide/set-up/setups.md)).
5. Lägg till operationer och generera dem; läs diagnostiken.
6. Posta ([Postning](@/guide/check-and-post/posting.md)). En avvisning är ett resultat, inte ett fel: läs den ([Avvisningar](@/guide/reference/refusals.md)).
7. Läs G-koden. Torrkör med spindeln avstängd och Z upphöjd, och kör sedan block för block på styrsystemet innan du skär i material.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
