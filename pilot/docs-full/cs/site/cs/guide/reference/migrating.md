+++
title = "Přechod z jiného systému CAM"
description = "Co můžete do CamCraft přenést ze svého současného systému CAM, jak to přenést a co musíte vytvořit znovu."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

CamCraft čte vlastní a neutrální formáty. Nečte soubory knihoven nástrojů, soubory projektů ani postprocesory žádného jiného systému CAM a nic v tomto návodu to po něm nežádá. Součást a seznam nástrojů přenesete v jednoduchých formátech a zbytek vytvoříte znovu. Tato stránka vás tím provede, nejprve nástroji.

## Aktualizace na 0.26.0

CamCraft 0.26.0 ukládá projekty ve formátu **78**. Otevírá podporované starší projekty a při načtení je převede. Starší sestavení, včetně 0.25.0, odmítnou projekt uložený verzí 0.26.0. Pokud někdo jiný stále potřebuje starší sestavení, uchovejte starší kopii. Tato změna formátu zahrnuje význam šířky tětivy u Deburr, pořadí vytváření upnutí a uložené rezervace nástrojů.

Před postprocesingem staršího projektu znovu vygenerujte každou operaci **upichování**. Řezná spára nyní leží celá na té straně roviny upíchnutí, kde je tyč; dříve uloženou dráhu nelze zpracovat postprocesorem, dokud se znovu nevygeneruje.

Pozdější verze formát projektu znovu změnily. Poznámky k vydání uvádějí každou změnu a starší CamCraft novější projekt odmítne.

U souboru **STEP** bez délkové jednotky se desktopová aplikace zeptá, zda byl model nakreslen v **millimetres**, nebo v **inches**. Zvolte zamýšlenou jednotku; volba Cancel neimportuje nic. CamCraft už nepředpokládá milimetry. Importy přes MCP a skripty musí uvést `units` (`"mm"` nebo `"in"`). Stávající pravidla pro jednotky a omezení pro držáky nástrojů a upínací přípravky najdete v části [Jednotky a souřadnice](@/guide/reference/units-and-coordinates.md#imported-models).

## Nástroje

Postup je následující: exportujte seznam nástrojů ze svého současného systému CAM v neutrální podobě (většina systémů umí zapsat seznam nástrojů jako CSV nebo tabulku), přiřaďte jeho sloupce k polím nástroje v CamCraft, zapište soubor knihovny nástrojů CamCraft a ten importujte.

Tabulka nástrojů Tormach PathPilot (`.csv`) nebo tabulka Hurco WinMax (`.TCM`) žádný takový soubor nepotřebuje: CamCraft ji importuje přímo. Viz [Tabulky nástrojů stroje](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### Soubor knihovny nástrojů

Knihovna nástrojů je soubor JSON ve vlastním formátu CamCraft `camcraft-tools`, verze 1. Aplikace navrhuje příponu `.camtools`; funguje i název s příponou `.json`. Vypadá takto:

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

- `format` musí být přesně tak, jak je uvedeno. `version` je pro tuto jednoduchou podobu 1; CamCraft čte verze 1 až 11 (nástroj s uvedeným `max_chip_load` dělá ze souboru verzi 11). `units` je nepovinné, a pokud je uvedeno, musí být `"mm"`: všechny délky v souboru jsou v milimetrech bez ohledu na to, v jakých jednotkách je aplikace zobrazuje. Nástrojové listy v palcích převeďte na milimetry ještě před zápisem souboru.
- Každý nástroj potřebuje neprázdné, jedinečné `name`. Opakované jméno, chybějící definice nebo definice, která neprojde kontrolou smysluplnosti v CamCraft, způsobí odmítnutí celého souboru s uvedením příslušného jména; nic se neimportuje jen zčásti.
- Přijímá se také holý seznam objektů `{name, definition}` bez obalové struktury.

Položka `definition` nástroje obsahuje tato pole. Každé pole je povinné, pokud není označeno jako nepovinné; tam, kde se pole na daný druh nástroje nevztahuje, použijte `0`:

| Pole | Význam |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, druhy pro soustružení `turning`, `groove`, `thread` a `form` a další; u druhu, který zde není uveden, zkopírujte slovo z exportu nástroje tohoto druhu (viz níže). |
| `diameter` | Řezný průměr, mm. Musí být větší než 0 a nejvýše 500. |
| `corner_r` | Rádius rohu, mm. `0` pro stopkovou frézu s rovným čelem; nejvýše polovina průměru. |
| `tip_angle` | Vrcholový úhel špičky ve stupních, který se čte u vrtáků (například `118`). Nepovinné, výchozí hodnota je `0`. |
| `pitch` | Stoupání závitu v mm na otáčku, které se čte u závitníků. Nepovinné, výchozí hodnota je `0`. |
| `flute_len` | Délka řezných břitů, mm. |
| `shank_d`, `shank_len` | Průměr a délka stopky, mm. |
| `holder_d`, `holder_len` | Průměr a délka válce držáku nástroje, mm: jednoduché těleso držáku, které používají kontroly kolize. |
| `material_group` | Textové označení materiálu, pro který platí doporučené otáčky a posuvy. |
| `rpm`, `feed` | Doporučené otáčky vřetena (rpm) a posuvová rychlost (mm/min). |

Mezi nepovinná pole patří `flutes` (počet břitů, který se používá pro návrh posuvu na zub) a `number` (číslo nástroje v řídicím systému; bez něj se nástroj zapíše do programu podle své pozice v seznamu).

Nejrychlejší způsob, jak zobrazit všechna pole pro potřebný druh, je přidat jeden takový nástroj v aplikaci, spustit **Export library...** na stránce **Tool library** a otevřít soubor; export je přehledně formátovaný JSON, který můžete číst a ručně upravovat.

### Řešený příklad: z CSV do `camcraft-tools`

Předpokládejme, že export vašeho seznamu nástrojů vypadá takto (délky v mm; názvy sloupců jsou takové, jaké zapisuje váš systém, přiřadíte je jen jednou):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

Odpovídající soubor CamCraft obsahuje tytéž tři nástroje:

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

Všimněte si, o čem musel převod rozhodnout. Ze sloupce `stick_out` se stalo `shank_len`; velikost držáku nástroje v CSV není, takže skript doplní jeden výchozí válec držáku (zde 40 mm na 50 mm), který poté nahradíte svými skutečnými držáky; `tip_angle` je vrcholový úhel vrtáku, který CSV neobsahovalo, takže skript uvádí 118 stupňů. Každý z těchto údajů zkontrolujte podle svého nástrojového listu.

Převod provede krátký skript. Je to Python 3, bez dalších balíčků:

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

Spusťte jej jako `python convert.py tools.csv shop.camtools`. Pokud je váš nástrojový list v palcích, vynásobte ve skriptu délky číslem 25.4 a posuvové rychlosti (palce za minutu) číslem 25.4. Výstup skriptu zkontrolujte tak, že jej importujete: CamCraft odmítne soubor, kterému nerozumí, a uvede nástroj a pole, které jsou chybné.

### Import knihovny

Na stránce **Tool library** zvolte **Import library...** a vyberte soubor. Volba režimu vedle tlačítka určuje, co se má stát se jmény, která dokument již obsahuje:

- **Add (rename duplicates)**: nikdy nepřepisuje. Nástroj totožný s tím, který už máte, se přeskočí; nástroj se stejným jménem, který se liší, se přidá pod novým jménem, například `Name (2)`.
- **Update same-named**: nástroj se stejným jménem na svém místě převezme definici ze souboru a ponechá si své číslo nástroje, takže operace, které jej používají, k němu zůstanou přiřazené a zobrazují se jako zastaralé, dokud je znovu nevygenerujete. Jména, která v dokumentu chybí, se přidají.
- **Replace library**: soubor se stane celou sadou nástrojů dokumentu. Nástroje, které v souboru chybí, se odstraní; pokud některý z nich používá některá operace, odmítne se celý import a nic se nezmění.

Import oznámí, co provedl (přidáno, přejmenováno, přeskočeno, aktualizováno a u režimu Replace odstraněno), a každý import je jeden krok zpět. Stejný import je dostupný ze skriptu jako `cam.importTools(path, "add" | "update" | "replace")` a `cam.exportTools(path)` zapíše nástroje dokumentu zpět do souboru knihovny, což je zároveň praktická záloha. Skript spustíte pomocí `camcraft-cli script`; příkazy jsou uvedeny v `assets/scripts/cam.d.ts`.

### Držáky nástrojů

Nástroj má zpočátku prostý válec držáku podle `holder_d` a `holder_len`. Nástroj může mít také nakreslený profil držáku nebo umístěný model držáku, nastavený v sekci Body editoru nástroje (**Import body...**). Soubor knihovny taková tělesa obsahuje pod klíčem `body` a ve výchozím stavu je importuje (`holders` má v `cam.importTools` hodnotu true; předáním `false` je vynecháte a souhrn pak uvede počet vynechaných držáků). Model držáku importovaný ze souboru STEP od dodavatele podléhá stejným kontrolám jednotek a umístění, jaké popisuje [průvodce přípravky od dodavatelů](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md).

### Zkontrolujte před prvním řezem

Po importu porovnejte několik nástrojů se svým nástrojovým listem: průměr, délku břitů, vyložení a číslo nástroje. Nejdůležitější jsou čísla nástrojů. Nástroj bez `number` se zapíše do programu podle své pozice v seznamu a CamCraft odmítne vygenerovat program, ve kterém by se dva nástroje zapsaly se stejným číslem.

## Modely

Součást načtěte pomocí **File > Model**. Upřednostňovaným formátem je STEP; přijímají se také sítě STL a OBJ. Model se ukládá v milimetrech. Soubor STEP, který uvádí palce, se čte v palcích a zobrazuje v milimetrech, proto zkontrolujte jeden známý rozměr podle svého výkresu: pokud se liší 25.4krát, soubor před pokračováním opravte.

Model STEP se převede na trojúhelníkovou síť. Limitem pro tuto síť je rozpočet faset STEP, ve výchozím nastavení 30 milionů trojúhelníků. Model příliš velký pro tento rozpočet se importuje zjednodušený a CamCraft uvede, jak přesně jsou jeho povrchy aproximovány: kontroly vůči němu jsou přísnější a operace na modelu, který je pro kontrolu příliš hrubý, se při postprocesingu odmítnou. Chcete-li to odstranit, importujte jej znovu s větším rozpočtem: před importem nastavte na stránce modelu **STEP facet budget (next import)**, nebo jej předejte ze skriptu `cam.import(path, name, facetBudget)`. V obou případech lze zadat hodnotu od 1 000 do 60 000 000.

## Stroje a postprocesory

V **Setup** vyberte vestavěný stroj a postprocesor, které jsou nejbližší vašemu stroji; viz [Upnutí](@/guide/set-up/setups.md) a [Postprocesing](@/guide/check-and-post/posting.md). CamCraft se dodává se soubory strojů (`.mch`) pro obecné frézky, soustruh a soustružnicko-frézovací stroj (soustruh s poháněnými nástroji) a pro několik strojů Tormach a dalších a s postprocesory (skripty `.cps`) pro Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera a Fanuc Lathe. Pro stroj, který žádný nemá, popisuje příručka pro přispěvatele [Zavedení stroje](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md), co soubor stroje zaznamenává a odkud pocházejí jeho údaje.

Postprocesor vašeho současného systému se nepřenáší a jeho výstup by se neměl kopírovat. Stroj znovu vytvořte v souboru `.mch` podle vlastní příručky svého stroje a použijte nebo napište postprocesor CamCraft. Ze souborů strojů ani postprocesorů jiného systému se nic neimportuje.

První program, který CamCraft pro stroj vygeneruje, se ověřuje jako u každého nového postprocesoru: přečtěte G-kód, proveďte jeho běh naprázdno s vypnutým vřetenem a zvednutou osou Z a spusťte jej blok po bloku, než provede jakýkoli řez. Úspěšné absolvování kontrol CamCraft není potvrzením, že je váš stroj bezpečný.

## Pojmy

Váš současný systém pro ně má vlastní názvy; názvy v CamCraft jsou tyto:

| Pojem | V CamCraft |
|---|---|
| Způsob upnutí a orientace součásti | **Upnutí**, pokud chcete, s vlastním strojem a postprocesorem |
| Souřadný systém obrobku | **Posunutí počátku** daného upnutí, nastavené přes **Setup > Origin** |
| Výchozí materiál | **Stock**, který může navazovat na dřívější upnutí |
| Krok obrábění | **operation** v seznamu daného upnutí |
| Řezný nástroj | **tool** v knihovně nástrojů s číslem v řídicím systému |
| Zapisovač souborů NC | **Postprocesor** (`.cps`), spouštěný s údaji stroje ze souboru `.mch` |

CamCraft odmítne postprocesing, pokud nedokáže prokázat, že je program bezpečný vzhledem k modelu, polotovaru, upínacím přípravkům a údajům o stroji, které zná. Může to působit přísněji, než jste zvyklí; viz [Kdy CamCraft odmítne](@/guide/reference/refusals.md).

## Co se nepřenáší

Existující dráhy nástrojů a NC programy se neimportují. Operace se v CamCraft znovu vygenerují ze součásti a program se znovu vytvoří postprocesorem. Posuvové rychlosti, otáčky a všechny parametry operací se zadávají znovu; mějte přitom vedle obrazovky svůj starý seřizovací list. Stroje a postprocesory se vytvoří znovu tak, jak je popsáno výše.

## Kontrolní seznam pro první zakázku

1. Nainstalujte a zkontrolujte aplikaci ([Instalace](@/guide/getting-started/install.md), [První spuštění](@/guide/getting-started/first-run.md)).
2. Importujte svůj seznam nástrojů a porovnejte ho se svým nástrojovým listem.
3. Importujte součást a zkontrolujte jeden rozměr včetně jeho jednotky.
4. Nastavte stroj, postprocesor, polotovar a posunutí počátku ([Upnutí](@/guide/set-up/setups.md)).
5. Přidejte operace a vygenerujte je; přečtěte si diagnostická hlášení.
6. Spusťte postprocesor ([Postprocesing](@/guide/check-and-post/posting.md)). Odmítnutí je výsledek, ne závada: přečtěte si ho ([Odmítnutí](@/guide/reference/refusals.md)).
7. Přečtěte si G-kód. Proveďte zkušební běh naprázdno s vypnutým vřetenem a zdviženou osou Z a potom program před řezáním materiálu projeďte na řídicím systému blok po bloku.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
