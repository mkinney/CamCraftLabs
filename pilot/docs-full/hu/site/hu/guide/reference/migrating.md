+++
title = "Áttérés másik CAM-rendszerről"
description = "Mit hozhat át a CamCraftba a jelenlegi CAM-rendszeréből, hogyan hozhatja át, és mit kell újra elkészítenie."
weight = 5
aliases = ["guide/migrating/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/migrating.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A CamCraft a saját formátumait és a semleges formátumokat olvassa. Más CAM-rendszerek szerszámkönyvtár-fájljait, projektfájljait és posztprocesszorait nem olvassa, és itt semmi sem kéri erre. Az alkatrészt és a szerszámlistát egyszerű formátumokban hozza át, a többit pedig újra elkészíti. Ez az oldal ezen vezeti végig, a szerszámokkal kezdve.

## Frissítés a 0.26.0 verzióra

A CamCraft 0.26.0 **78** számú projektformátumban ment. A támogatott régebbi projekteket megnyitja, és betöltéskor átalakítja. A régebbi buildek, köztük a 0.25.0, elutasítják a 0.26.0 által mentett projektet. Tartson meg egy régebbi másolatot, ha valaki másnak még régebbi buildre van szüksége. Ez a formátumváltozás érinti a sorjázás húrszélességének jelentését, a felfogások létrehozási sorrendjét és a tárolt szerszámfoglalásokat.

Régebbi projekt posztolása előtt generálja újra mindegyik **leszúrás** műveletet. A vágási rés most teljes egészében a leszúrási sík rúd felőli oldalán van; a korábban gyorsítótárazott pálya az újragenerálásig nem posztolható.

A későbbi kiadások ismét megváltoztatták a projektformátumot. A kiadási megjegyzések felsorolják az egyes változásokat, és a régebbi CamCraft elutasítja az újabb projektet.

Hosszegység nélküli **STEP** fájl esetén az asztali alkalmazás megkérdezi, hogy a modellt **millimetres** vagy **inches** egységben rajzolták-e. Válassza a szándékolt mértékegységet; a Cancel semmit sem importál. A CamCraft már nem feltételez millimétert. Az MCP- és a szkriptes importálásnak meg kell adnia a `units` értékét (`"mm"` vagy `"in"`). A mértékegységek meglévő szabályait, valamint a szerszámtartókra és befogókészülékekre vonatkozó korlátokat lásd itt: [Mértékegységek és koordináták](@/guide/reference/units-and-coordinates.md#imported-models).

## Eszközök

Az út a következő: exportálja a szerszámlistát a jelenlegi CAM-rendszeréből semleges formában (a legtöbb rendszer tud CSV vagy táblázatkezelős szerszámlistát írni), rendelje hozzá az oszlopait a CamCraft szerszámmezőihez, írjon CamCraft szerszámkönyvtár-fájlt, és importálja azt.

A Tormach PathPilot szerszámtáblázathoz (`.csv`) vagy a Hurco WinMax táblázathoz (`.TCM`) nem kell ilyen fájl: a CamCraft közvetlenül importálja. Lásd: [Szerszámgépek szerszámtáblázatai](@/guide/set-up/tools.md#machine-tool-tables-tormach-pathpilot-and-hurco-winmax).

### A szerszámkönyvtár-fájl

A szerszámkönyvtár a CamCraft saját `camcraft-tools` formátumú JSON-fájlja, 1-es verzióval. Az alkalmazás a `.camtools` kiterjesztést javasolja; a `.json` végű név is megfelel. Így néz ki:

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

- A `format` értékének pontosan a bemutatottnak kell lennie. A `version` ennél az egyszerű formánál 1; a CamCraft az 1–11 verziókat olvassa (egy megadott `max_chip_load` értékű szerszám a fájlt 11-es verziójúvá teszi). A `units` elhagyható, de ha szerepel, értéke csak `"mm"` lehet: a fájlban minden hosszúság milliméterben van, bármilyen mértékegységet jelenít is meg az alkalmazás. A hüvelykben megadott szerszámlapokat a fájl megírása előtt váltsa át.
- Minden szerszámnak nem üres, egyedi `name` szükséges. Ismétlődő név, hiányzó definíció vagy a CamCraft hihetőségi ellenőrzésén elbukó definíció esetén a CamCraft a teljes fájlt elutasítja, és név szerint megjelöli a hibát; semmi sem kerül félig importálásra.
- A `{name, definition}` objektumok burkoló nélküli, puszta listája is elfogadott.

A szerszám `definition` objektuma ezeket a mezőket tartalmazza. Minden mező kötelező, kivéve, ha elhagyhatóként van jelölve; ahol egy mező az adott szerszámtípusra nem vonatkozik, ott `0` értéket adjon meg:

| Mező | Jelentés |
|---|---|
| `kind` | `end_mill`, `ball_nose`, `bull_nose`, `drill`, `tap`, `bore`, az esztergálási típusok: `turning`, `groove`, `thread` és `form`, valamint továbbiak; az itt fel nem sorolt típusnál másolja a szót egy ilyen típusú szerszám exportjából (lásd alább). |
| `diameter` | Forgácsolóátmérő, mm. 0-nál nagyobbnak és legfeljebb 500-nak kell lennie. |
| `corner_r` | Sarokrádiusz, mm. Sík végű szármarónál `0`; legfeljebb az átmérő fele. |
| `tip_angle` | A csúcsszög (bezárt szög) fokban, a fúrók használják (például `118`). Elhagyható, alapértéke `0`. |
| `pitch` | Menetemelkedés mm/fordulatban, a menetfúrók használják. Elhagyható, alapértéke `0`. |
| `flute_len` | A forgácsolóélek hornyos részének hossza, mm. |
| `shank_d`, `shank_len` | Szárátmérő és szárhossz, mm. |
| `holder_d`, `holder_len` | A szerszámtartó-henger átmérője és hossza, mm: ez az egyszerű tartótest, amelyet az ütközésvizsgálatok használnak. |
| `material_group` | Szöveges címke arról az anyagról, amelyre a javasolt fordulatszám és előtolás vonatkozik. |
| `rpm`, `feed` | Javasolt orsófordulatszám (rpm) és előtolás (mm/min). |

Az elhagyható mezők közé tartozik a `flutes` (a forgácsolóélek száma, amelyet a fogankénti előtolás javaslata használ) és a `number` (a vezérlő szerszámszáma; enélkül a szerszám a listában elfoglalt helye szerinti számmal kerül a programba).

Egy adott típus összes mezőjét a leggyorsabban úgy láthatja, ha felvesz egy ilyen szerszámot az alkalmazásban, a **Tool library** oldalon futtatja az **Export library...** parancsot, és megnyitja a fájlt; az export tagoltan formázott JSON, amely olvasható és kézzel szerkeszthető.

### Kidolgozott példa: CSV-ből `camcraft-tools`

Tegyük fel, hogy a szerszámlista exportja így néz ki (a hosszúságok mm-ben; az oszlopnevek azok, amelyeket a rendszere ír, ezeket csak egyszer kell hozzárendelnie):

```csv
number,name,kind,diameter,corner_r,flutes,flute_len,shank_d,stick_out,rpm,feed
1,10 mm flat,end_mill,10,0,4,22,10,40,8000,1600
2,6 mm ball,ball_nose,6,3,2,13,6,30,10000,1200
3,8.5 mm drill,drill,8.5,0,2,75,8.5,100,3500,350
```

A megfelelő CamCraft-fájl ugyanazt a három szerszámot tartalmazza:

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

Figyelje meg, miről kellett dönteni az átalakításnál. A `stick_out` oszlopból `shank_len` lett; a szerszámtartó mérete nincs benne a CSV-ben, ezért a szkript egy alapértelmezett tartóhengert tesz be (itt 40 mm-szer 50 mm), amelyet utólag a valódi szerszámtartóira cserél; a `tip_angle` a fúró csúcsszöge, amelyet a CSV nem tartalmazott, ezért a szkript 118 fokot ad meg. Mindezeket vesse össze a szerszámlapjával.

Az átalakítást egy rövid szkript végzi el. Ez Python 3, külön csomagok nélkül:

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

Így futtassa: `python convert.py tools.csv shop.camtools`. Ha a szerszámlapja hüvelykben van, a szkriptben szorozza meg a hosszúságokat 25.4-gyel, és az előtolásokat (hüvelyk/perc) is 25.4-gyel. A szkript kimenetét importálással ellenőrizze: a CamCraft elutasítja azt a fájlt, amelyet nem ért meg, és megnevezi a hibás szerszámot és mezőt.

### A könyvtár importálása

A **Tool library** oldalon válassza az **Import library...** parancsot, és jelölje ki a fájlt. A gomb mellett egy módválasztó adja meg, mi történjen azokkal a nevekkel, amelyek a dokumentumban már szerepelnek:

- **Add (rename duplicates)**: soha nem ír felül semmit. A már meglévővel azonos szerszámot kihagyja; az azonos nevű, de eltérő szerszám új néven kerül be, például `Name (2)`.
- **Update same-named**: az azonos nevű szerszám helyben átveszi a fájlbeli definíciót, és megtartja a szerszámszámát, így az azt használó műveletek hozzárendelve maradnak, és elavultként jelennek meg, amíg újra nem generálja őket. A dokumentumból hiányzó neveket hozzáadja.
- **Replace library**: a fájl lesz a dokumentum teljes szerszámkészlete. A fájlból hiányzó szerszámokat eltávolítja; ha egy művelet ezek valamelyikét használja, a teljes importálást elutasítja, és semmi sem változik.

Az importálás jelenti, mit végzett (hozzáadott, átnevezett, kihagyott, frissített, illetve a Replace módnál eltávolított elemek), és minden importálás egyetlen visszavonási lépés. Ugyanez az importálás szkriptből is elérhető `cam.importTools(path, "add" | "update" | "replace")` formában, a `cam.exportTools(path)` pedig a dokumentum szerszámait könyvtárfájlként írja vissza, ami kényelmes biztonsági mentés is. A szkriptet a `camcraft-cli script` paranccsal futtathatja; az utasítások listája itt található: `assets/scripts/cam.d.ts`.

### Szerszámtartók

A szerszám kezdetben a `holder_d` és `holder_len` alapján képzett egyszerű tartóhengert kapja. A szerszámhoz rajzolt szerszámtartó-profil vagy elhelyezett tartómodell is tartozhat, amelyet a szerszámszerkesztő Body szakaszában lehet beállítani (**Import body...**). A könyvtárfájl az ilyen testeket a `body` kulcs alatt tárolja, és alapértelmezés szerint importálja őket (a `holders` értéke true a `cam.importTools` hívásban; a kihagyásukhoz adjon át `false` értéket, ekkor az összegzés megszámolja a kihagyott szerszámtartókat). A gyártói STEP-fájlból importált tartómodellre ugyanazok a mértékegység- és elhelyezés-ellenőrzések vonatkoznak, amelyeket a [gyártói befogókészülékek útmutatója](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) ír le.

### Ellenőrzés forgácsolás előtt

Importálás után néhány szerszámot vessen össze a szerszámlapjával: átmérő, forgácsolóél-hossz, kinyúlás és szerszámszám. A szerszámszámok a legfontosabbak. A `number` nélküli szerszám a listában elfoglalt helye szerinti számmal kerül a programba, és a CamCraft nem hajlandó olyan programot posztolni, amelyben két szerszám ugyanazt a számot kapná.

## Modellek

Az alkatrészt a **File > Model** paranccsal hozza be. Az előnyben részesített formátum a STEP; az STL és OBJ rácshálók is elfogadottak. A modell milliméterben tárolódik. A hüvelyket deklaráló STEP-fájlt a program hüvelykben olvassa be és milliméterben jeleníti meg, ezért ellenőrizzen egy ismert méretet a műszaki rajz alapján: ha 25.4-szeres az eltérés, javítsa a fájlt, mielőtt folytatja.

A STEP-modellből háromszög-rácsháló készül. Ennek a rácshálónak a korlátja a STEP lapkakeret, alapértelmezés szerint 30 millió háromszög. A keretnél nagyobb modell egyszerűsítve kerül importálásra, és a CamCraft megadja, milyen pontosan közelíti a felületeit: az ehhez viszonyított ellenőrzések szigorúbbak, és az ellenőrzéshez túl durva modellen végzett műveleteket posztoláskor elutasítja. Ennek megszüntetéséhez importálja újra nagyobb kerettel: importálás előtt állítsa be a **STEP facet budget (next import)** mezőt a modell oldalán, vagy adja át szkriptből: `cam.import(path, name, facetBudget)`. Mindkét módon 1 000 és 60 000 000 közötti értéket fogad el.

## Gépek és posztprocesszorok

A **Setup** részben válassza a gépéhez legközelebb álló beépített gépet és posztprocesszort; lásd: [Felfogások](@/guide/set-up/setups.md) és [Posztolás](@/guide/check-and-post/posting.md). A CamCraft gépfájlokat (`.mch`) tartalmaz általános marógépekhez, egy esztergához és egy eszterga-maró géphez (hajtott szerszámos eszterga), valamint több Tormach és egyéb géphez, továbbá posztprocesszorokat (`.cps` szkripteket) a következőkhöz: Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera és Fanuc Lathe. Olyan gépnél, amelyhez nincs ilyen, a közreműködői útmutató, a [Gép felvétele](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) írja le, mit rögzít a gépfájl, és honnan származnak az adatai.

A jelenlegi rendszere posztprocesszora nem vihető át, és annak kimenetét sem szabad átmásolni. Hozza létre újra a gépet egy `.mch` fájlban a gép saját kézikönyve alapján, és használjon vagy írjon CamCraft posztprocesszort. Más rendszer gép- vagy posztprocesszor-fájljaiból semmi sem kerül importálásra.

A CamCraft által egy géphez elsőként posztolt programot ugyanúgy be kell járatni, mint bármely új posztprocesszort: olvassa át a G-kódot, végezzen vele szárazfutást leállított orsóval és megemelt Z-vel, majd futtassa mondatonkénti üzemmódban, mielőtt bármilyen fogást venne vele. Az, hogy a program átmegy a CamCraft ellenőrzésein, nem tanúsítja, hogy az Ön gépe biztonságos.

## Fogalmak

A jelenlegi rendszerének saját elnevezései vannak ezekre; a CamCraft elnevezései a következők:

| Fogalom | A CamCraftban |
|---|---|
| Az alkatrész egy befogása és tájolása | Egy **felfogás**, amelynek igény szerint saját gépe és posztprocesszora lehet |
| A munkadarab-koordinátarendszer | A felfogás **nullponteltolása**, amely itt állítható be: **Setup > Origin** |
| A nyersanyag | **Stock**, amely egy korábbi felfogásból is továbbvihető |
| Egy forgácsolási lépés | Egy **operation** a felfogás listájában |
| Egy forgácsolószerszám | Egy **tool** a szerszámkönyvtárban, vezérlő szerinti számmal |
| Az NC-fájl írója | Egy **posztprocesszor** (`.cps`), amely a gép `.mch` adataival fut |

A CamCraft elutasítja a posztolást, ha nem tudja kimutatni, hogy a program biztonságos az általa ismert modellhez, előgyártmányhoz, befogókészülékekhez és gépadatokhoz képest. Ez szigorúbbnak tűnhet annál, mint amit megszokott; lásd: [Amikor a CamCraft elutasít](@/guide/reference/refusals.md).

## Ami nem vihető át

A meglévő szerszámpályák és NC-programok nem importálhatók. A műveleteket a CamCraft az alkatrész alapján újból előállítja, a programot pedig újra kell posztolni. Az előtolásokat, a fordulatszámokat és minden műveleti paramétert újra meg kell adni; közben tartsa a régi beállítólapját a képernyő mellett. A gépeket és a posztprocesszorokat a fent leírtak szerint újra létre kell hozni.

## Ellenőrzőlista az első munkához

1. Telepítse és ellenőrizze az alkalmazást ([Telepítés](@/guide/getting-started/install.md), [Első indítás](@/guide/getting-started/first-run.md)).
2. Importálja a szerszámlistáját, és vesse össze a szerszámlapjával.
3. Importálja az alkatrészt, és ellenőrizzen egy méretet, a mértékegységével együtt.
4. Állítsa be a gépet, a posztprocesszort, az előgyártmányt és a nullponteltolást ([Felfogások](@/guide/set-up/setups.md)).
5. Adjon hozzá műveleteket, és generálja őket; olvassa el a diagnosztikai üzeneteket.
6. Posztoljon ([Posztolás](@/guide/check-and-post/posting.md)). Az elutasítás eredmény, nem hiba: olvassa el ([Elutasítások](@/guide/reference/refusals.md)).
7. Olvassa át a G-kódot. Végezzen szárazfutást leállított orsóval és megemelt Z-vel, majd az anyag forgácsolása előtt futtassa a programot a vezérlőn mondatonkénti üzemmódban.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fmigrating.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fmigrating.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
