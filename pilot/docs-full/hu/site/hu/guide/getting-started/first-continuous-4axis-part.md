+++
title = "Az első folyamatos 4 tengelyes programja"
description = "Rotary Parallel program beállítása, posztolása és üresjárati próbája a Tormach 770MX gépen a microARC 4 egységgel, ahol az A tengely az előtolásos mozgások közben forog."
weight = 7
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az útmutató egy kis munkát vezet végig az elejétől a végéig egy **Tormach 770MX** gépen, **microARC 4** forgótengely-asztallal: egy Rotary Parallel fogást egy kör keresztmetszetű rúd mentén. A munka *folyamatos* 4 tengelyes: az A tengely a műveleten belül fordul, és egyes előtolásos mozgásoknál az X, Y és Z tengellyel együtt mozog. Az *indexelt* megmunkálásról, ahol az A minden fogás előtt megáll, lásd: [Az első 4 tengelyes alkatrésze](@/guide/getting-started/first-4axis-part.md).

**Végezzen üresjárati próbát ezzel a programmal, mielőtt rudat forgácsolna vele.** Az útmutató végigmegy egy futtatáson a PathPilot szimulátorban és egy üresjárati próbán, amikor nincs rúd a tokmányban, és csak ezután következik a fogás. Ez a két futtatás igazolja azt, amit egy folyamatos programnak először igazolnia kell: hogy a vezérlő az A szavakat, a `G93` előtolásokat és a `G94` módba való visszatérést úgy olvassa, ahogyan a posztprocesszor kiírta őket.

A rúd a modellen túl is folytatódik, a tokmány pofái közé. A Rotary Parallel ezért meghagyja a modell tokmány felőli véglapját: az azon a lapon lefelé haladó fogás átvágná a rudat. Lásd: [A tokmány felőli véglap](#the-chuck-side-end-face).

A `tormach.cps` folyamatos kimenete a PathPilot szimulátorban végzett négy próbamozgás alapján készült. Teljes programot még sem a szimulátorban, sem gépen nem futtattak.

Szüksége lesz a `tormach-770mx-microarc4.mch` gépfájlra és a `tormach.cps` posztprocesszorra. Mindkettő a CamCraft része: a `Tormach 770MX + microARC 4` gép és a `Tormach PathPilot` posztprocesszor.

Kísérőfájlok a tárolóban:

- `examples/first-continuous-4axis-part.camproj`: az elkészült projekt.
- `examples/models/first-continuous-4axis-part.obj`: a modell.
- `examples/first-continuous-4axis-part.nc`: a projekt által posztolt program. Az ezen az oldalon lévő minden G-kód-részlet ebből a fájlból származik.

Nyissa meg a projektet az alkalmazásban az **Open** gombbal, vagy posztolja a [parancssorból](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Az útmutatóban a tokmány az asztal bal oldalán van. A jobb oldalon lévő forgótengelyhez lásd: [Forgótengely az asztal jobb oldalán](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## A munka és a rúd befogása

Az előgyártmány egy 3/4 in átmérőjű, kör keresztmetszetű rúd a microARC 4 tokmányában, amely 2 in hosszban nyúlik ki a pofákból. A modell egy egyszerű, 0.680 in átmérőjű és 1.25 in hosszú henger a rúd szabad végén. Egyetlen művelet, egy 1/8 in-es gömbvégű maróval (szármaró) végzett Rotary Parallel fogás simítja készre a modellt.

![A tokmányba fogott rúd oldal- és végnézete: G54 X0 a szabad véglapon, Y0 és Z0 az A középvonalon, a modell pedig szaggatott körvonallal.](../../../guide-pictures/first-continuous-4axis-setup.svg)

A rúd tengelye az X tengely, mert a microARC 4 az X körül forog. A G54 nullponteltolás a rúd szabad végén, az A középvonalon van.

## Gép, posztprocesszor és mértékegység

1. **Csatolja a gépet.** A böngészőben kattintson a **Machine** sorra. A **Library** listában válassza ezt: `Tormach 770MX + microARC 4`.
2. **Válassza ki a posztprocesszort.** A böngészőben kattintson a **Post** sorra, és válassza a listából a `Tormach PathPilot` elemet.
3. **Állítsa be a mértékegységet.** Ugyanezen az oldalon, a **Program units** sorban válassza az **Inches** lehetőséget. Ez a program `G20` utasítással kezdődik.

A gépfájl négy dolgot ad meg az A tengelyről. Mielőtt megbízna egy programban, hasonlítsa össze mindegyiket a saját gépével:

| A gépfájlban | Érték | Mi használja |
|---|---|---|
| X körüli A forgótengely | `axis` 1, 0, 0 | A művelet illesztett tengelyének ezen az egyenesen kell lennie. A posztolt betűjel A. |
| Az A mozgástartománya | Nincs megadva | A mellékelt fájl megengedi az A folyamatos számlálását. Nem ad meg A pozíciókorlátot sem a gépellenőrzés, sem a posztprocesszor számára. |
| `nose_to_axis` | 10.6 (hüvelyk) | Az [indexelési átfordulás-ellenőrzés](@/guide/multi-axis/checks.md). Ez a katalógus szerinti távolság az orsó orrától az A középvonalig, a Z legfelső helyzetében. |
| A `max_normal_speed` | 360 (fok per perc) | A posztprocesszor az A minden elfordulását erre a sebességre korlátozza. Az A sebességet nem tartalmazó gépfájlt visszautasítja. |

A 360 fok per perces A sebesség az a sebesség, amellyel a PathPilot szimulátor a próbamozgásokat futtatta. Ez nem a Tormach által megadott adat. Az A mozgástartománya sem a mellékelt fájlban, sem ebben a példaprojektben nincs megadva. Ez nem igazolja sem a PathPilot beállításait, sem a gép kábeleit és befogókészülékeit. Ha az Ön gépének más értékei vannak, szerkessze a gépfájl egy másolatát: lásd [Géptípusok](@/guide/check-and-post/machines.md).

## Modell, előgyártmány és nullponteltolás

1. **Importálja a modellt.** Válassza a **File** > **Import model…** parancsot, és jelölje ki a `examples/models/first-continuous-4axis-part.obj` fájlt. Az OBJ fájlnak nincs mértékegysége, és a CamCraft a benne lévő számokat milliméterként olvassa be. A modell tengelye az X tengely. A szabad vége X 0-nál van, a tengely pedig az Y 0, Z 0 ponton halad át.
2. **Adja meg az előgyártmányt.** Nyissa meg a **Setup** csoport menüjét (kattintson a gombok alatti nevére), és válassza a {{ <icon name="tree-stock" /> }} **Stock** elemet. Válassza a **Box** és a **Fixed size** lehetőséget. Írja be: **Length (X)** 2, **Width (Y)** 0.75 és **Height (Z)** 0.75, majd a **Position and rotation** alatt **X center** -1, **Y center** 0 és **Z bottom** -0.375. Minden érték akkor lép érvénybe, amikor elhagyja a mezőjét. A hasáb a rúdnak a pofákból kiálló 2 in hosszú része. A Cylinder típusú előgyártmány mindig Z irányban áll, ezért nem lehet X irányú rúd.
3. **Ellenőrizze a nullponteltolást.** Kattintson erre: {{ <icon name="tree-wcs" /> }} **Origin**. Az **X origin**, az **Y origin** és a **Z origin** értékét hagyja 0-n.

Nem kell megadnia a CamCraftnak, hogy hol van a forgótengely. A forgótengelyes művelet a forgástest tengelyét a modell alapján illeszti, és ennek a tengelynek a gép A tengelyének vonalában kell lennie. A posztprocesszor ezután minden pontot a nullponteltolás körül forgat el. Ezért a G54 Y0 és Z0 pontnak azon a vonalon kell lennie, amely körül az asztal forog. A gépen:

- Állítsa be a G54 X0 pontot a rúd szabad végének homloklapján.
- Keresse meg az A középvonalat Y irányban: indikátorórával mérje be a tokmányba fogott kerek rúd két oldalát, és vegye a közepét. Itt vegye fel a G54 Y0 értékét.
- Keresse meg az A középvonalat Z irányban: érintse meg a rúd tetejét, és vonja le a rúd sugarát, 0.375 in értéket. Itt vegye fel a G54 Z0 értékét. A Z0 a rúd közepe, nem a teteje.
- Ellenőrizze: forgassa el az A tengelyt 180 fokkal, és mérje meg újra a rudat indikátorórával. Ha a két leolvasás eltér, a rúd ütéssel fut a tokmányban, és a különbség fele a középvonal hibája.
- Az A tengelyt ott nullázza (A 0), ahol szeretné. Ebben a munkában nincs olyan elem, amely egy meghatározott szöghelyzetet igényelne, de a program első A mozgása abszolút.

## A szerszám

Használjon 1/8 in átmérőjű gömbvégű maró típusú szármarót. Lekerekített csúcsa követi a fogás sugárirányú érintkezési pontjait. A Rotary Parallel sík végű szármaróval vagy sarokrádiuszos (bull-nose) szerszámmal is tervez, de az ilyen program még nem posztprocesszálható: a visszamaradó előgyártmány-anyag nincs kimérve. Olyan alkatrészhez, amelyen ténylegesen fogást akar venni, a gömbvégű maró típusú szerszámot használja.

Kattintson erre: {{ <icon name="tools" /> }} **Tools**, majd a **New...** és a **New tool…** elemre. A **Type** mezőt állítsa erre: **Ball nose**, és írja be a következő értékeket:

| Mező | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Előtolás (in/min) | 8 |

Válassza ezt: **Add tool**. A projektben szereplő fordulatszám és előtolások a példa számai. Nem ajánlások az Ön gépéhez, szerszámához vagy anyagához.

A forgácsolóél hossza nagyobb a rúd 0.375 in sugaránál, mert a szerszám a szabad homloklap mentén lemegy az A középvonalig. Lásd: [Ellenőrzés](#check-it).

## A művelet

Adjon hozzá egy {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** műveletet a menüszalag **Multi-axis** csoportjából. A **Tool** mezőt állítsa erre: `BN 1/8` (ez a gömbvégű maró típusú szármaró), a **Source** mezőt pedig a modellre: `first-continuous-4axis-part`. Kattintson erre: **Rename**, írja be: `Journal`, majd válassza ezt: **Apply name**. Ezután állítsa be a következő értékeket:

| Lap | Beállítás | Érték |
|---|---|---|
| **Heights** | **Clearance Z** | **From**: Fixed value, **Offset**: 0.875 |
| **Heights** | **Top Z** | **From**: Fixed value, **Offset**: 0.375 |
| **Heights** | **Bottom Z** | **From**: Fixed value, **Offset**: -0.375 |
| **Passes** | **Stepover** | 0.1 (az **Auto** legyen kikapcsolva) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | bekapcsolva |

Kattintson a {{ <icon name="act-generate" /> }} **Generate** gombra.

A számok magyarázata:

- **A biztonsági távolság egy sugár.** A Rotary Parallel a **Clearance Z** értékét a rúd tengelyétől mért távolságként értelmezi. A 0.875 in a rúd palástján kívül 1/2 in távolságra van. A szerszám erre a sugárra húzódik ki, mielőtt az A tengely két fogás között elfordul.
- **A felső és az alsó érték a teljes rudat megtartja.** A **Bottom Z** az a legalsó pont, ahol a szerszám a rudat a felfogott helyzetében érinti. -0.375 értéknél a fogások körbemennek a rúd teljes kerületén. A tengely fölé állított Bottom Z a fogást a rúd felső ívére korlátozza.
- **A tűrés és a marási szélesség durva.** Ezek rövidre fogják a programot (2871 sor) az első futtatáshoz. Nem adnak jó felületet.

A többi folytonos művelet a következőkben különbözik:

- A **Rotary Contour** gyűrű alakú fogásokat vesz a tengelyén álló rúd körül. Az X irányban fekvő rudat elutasítja, és a Rotary Parallel műveletre utal.
- A **Rotary Offset** a rúd körüli gyűrűkben nagyol. Minden olyan szint, amelyen fogásvétel történik, az A tengely két körülfordulását igényli. A mellékelt gépfájl most már megengedi az A folytonos számlálását, ezért a korábbi, -360..360 mozgástartomány miatti elutasítás már nem érvényes. Ez az útmutató a Rotary Parallel műveletet használja a simítási fogáshoz. Rotary Offset művelet gépen történő futtatását itt nem igazoltuk.
- Egyetlen művelet sem teker rá rajzot (szöveget vagy horonyból álló mintát) hengerre. Lásd: [Folytonos 4 tengelyes megmunkálás](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Ellenőrzés

Kattintson erre: {{ <icon name="act-show-paths" /> }} **Paths**, és nézze meg a szerszámpályát. Az alábbi kép a posztprocesszált program minden mozgását mutatja: az X a rúd mentén halad, az A szög pedig a lapon felfelé.

![A program minden mozgása síkba terítve: előtolásos fogások, amelyek egy A szögnél a rúd mentén haladnak, a szabad homloklapon haladva elforgatják az A tengelyt, majd egy másik szögnél visszafelé haladnak, a tokmány felőli végen gyorsjáratokkal.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Az előtolásos mozgások a rúd mentén haladó fogásokat alkotnak. Egy fogás egy adott A szögnél halad végig a rúdon. A szabad végen túlmegy a modell végén, a homloklapon haladva elforgatja az A tengelyt, majd egy másik szögnél visszafelé halad. A tokmány felőli végen a szerszám X-1.25-nél megáll, kihúzódik a biztonsági távolság sugarára, ott gyorsjárattal, kis lépésekben elforgatja az A tengelyt, majd visszatér befelé, a rúdhoz.

**A szabad homloklap.** A szabad végen a fogások 1/16 in-nel (a szerszám sugarával) túlmennek a modellen, és ott a szerszám a homloklap mentén lemegy az A középvonalig: a programban X0.0625-nél 0 alatti Z értékű előtolásos mozgások vannak. Ez üresjárat, mert az előgyártmány X0-nál véget ér.

<a id="the-chuck-side-end-face"></a>

### A tokmány felőli homloklap

A tokmány felőli végen az előgyártmány 3/4 in hosszan túlnyúlik a modellen, be a pofákba. Egy azon a homloklapon lefelé haladó fogás 1/8 in széles hornyot vágna a rúd palástjától a közepéig, és az alkatrész leválna a rúdról. A Rotary Parallel figyelembe veszi az előgyártmányt, és azt a homloklapot nem munkálja meg. A programban nincs X-1.25-ön túlmenő előtolásos mozgás, és X-1.25-nél a szerszám a modell sugarán marad. A művelet ezt egy megjegyzésben jelzi, milliméterben:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

A szabály a következő. Ha az előgyártmány egy szerszámátmérőnél nagyobb mértékben nyúlik túl a modell valamelyik végén, a gömb középpontja nem megy túl a modellnek azon a végén. A gömb fele túlmegy rajta, és ott a fogás nem mélyebb a modell felületénél. Ha az előgyártmány a modellel együtt ér véget, vagy legfeljebb egy szerszámátmérővel nyúlik túl rajta, a homloklapon a fogás a középvonalig tart, ugyanúgy, mint a szabad végen.

A műveletnek van egy második megjegyzése is. Eszerint a fogások körbemennek a rúd teljes kerületén, ezért a gépnek az alkatrészt az A tengely teljes körülfordulásán át kell forgatnia:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

A CamCraft csak azt az előgyártmányt ismeri, amelyet Ön megad. Az előgyártmány legyen olyan hosszú, mint a rúdnak a pofákból kiálló része. Ha az előgyártmány ott ér véget, ahol a modell, a CamCraft ott üres teret (levegőt) feltételez, és a program fogása átvágja a rudat.

Posztprocesszáláskor a CamCraft a következő ellenőrzéseket is elvégzi:

- **A gépellenőrzés.** Ha egy gépfájl megadja az A tengely mozgástartományát, minden A szögnek ezen a tartományon belül kell lennie. A mellékelt fájl és ez a példa nem ad meg A mozgástartományt, ezért ez az ellenőrzés nem szab az A tengelyre pozíciókorlátot.
- **A sugárirányú ellenőrzés.** A művelet generálásakor a rendszer ellenőrzi a marót a modellhez képest, hogy nem vág-e bele a modellbe.

Az előgyártmány megjelenítése képes mutatni az anyagleválasztást, miközben az alkatrész forog. Az előgyártmány-kiértékelés nem bírálja el a forgótengelyes programot. A {{ <icon name="act-simulate" /> }} **Simulate** funkcióból származó kép nem belevágás-ellenőrzés. A **Deviate** és a posztprocesszálás eredménye jelzi, hogy az előgyártmányt nem bírálták el. A posztprocesszálás eredménye így kezdődik:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Ez annak a közlése, hogy az előgyártmányt nem bírálták el. Nem jelenti azt, hogy az ellenőrzés sikeres volt. A program ettől még posztprocesszálódik. Lásd: [Ellenőrzések](@/guide/multi-axis/checks.md).

## A program posztprocesszálása

Kattintson erre: {{ <icon name="act-post" /> }} **Post**, és mentse a `first-continuous-4axis-part.nc` fájlt. A program úgy indul, mint egy indexelt program: a Z a mozgástartomány tetejére megy, az A pedig külön sorban áll az első szögére.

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

Az első A mozgás után a Z az A középvonaltól mért távolság. Az első fogás Z0.3399-nél van, ez a modell sugara. Az a mozgás, amely nem forgatja az A tengelyt, közönséges `G94` mozgás: F szava hüvelyk per perc.

### Az A tengelyt X, Y és Z mozgással együtt forgató mozgás: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

A posztprocesszor az első olyan előtolásos mozgásnál írja ki a `G93` kódot, amely az A tengelyt az X, Y vagy Z mozgással együtt forgatja. A `G93` inverz idejű előtolás: az F szó nem sebesség. Értéke 1 osztva a mozgás percben mért idejével, és minden `G93` sornak saját F szava van.

- Az `F7.347` 1/7.347 percet, azaz körülbelül 8.2 másodpercet jelent egy 1.089 in hosszú mozgáshoz. Ez a művelet 8 in/min előtolása.
- A rövid mozgásnak nagy az F szava. Az `F812.641` egy 0.07 másodperces mozgás. A `G93` módban a nagy F szó nem jelent nagy sebességet.

A posztprocesszor azért használja a `G93` kódot, mert a PathPilot szimulátor így viselkedett a másik módban. `G94` módban a `G1 X4 A180 F20` mondat 12 másodpercig tartott: a vezérlő az F értéket csak az X, Y, Z úthosszra alkalmazta, az A pedig ugyanennyi idő alatt ment vele (2. Hub-mérés). Egy kis X, Y, Z úthosszú és nagy A elfordulású mozgás ekkor olyan gyorsan járatná az A tengelyt, amennyire a rövid úthossz engedi. A `G93` kóddal a posztprocesszor minden mozgás idejét megadja. A szimulátor elfogadta a `G93` kódot, és a `G93 G1 X4 A180 F5` mondatot 12 másodperc alatt futtatta le, ami 1/5 perc (3. Hub-mérés).

### Az A sebességkorlátja és a csak az A tengelyt forgató mozgás

A posztprocesszor minden mozgásnak a két idő közül a hosszabbat adja: azt, amennyi alatt a szerszám a művelet előtolásával végighalad a pályáján, és azt, amennyi alatt az A a gépfájlban megadott A sebességgel elfordul. A pályahossz felső korlátja magában foglalja a kerekített XYZ és A szavak között az alkatrészhez képest leírt görbe vonalú pályát is. A kerekítés lassabbá teszi a mozgást, nem gyorsabbá.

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

- Ezek a mozgások a szabad homlokfelületen vannak, ahol a pálya rövid, az A elfordulása pedig nagy. Az időt az A sebessége határozza meg: A186.086 és A183.75 között 2.336 fok van, és 2.336 x 154.109 az 360 fok percenként.
- A `G94` külön sorban áll az olyan mozgás előtt, amely nem `G93` előtolású.
- A `G1 A182.334 F360` mondat csak az A tengelyt forgatja. `G94` módban marad, és az F szava fok per percben értendő: a szimulátorban a `G1 A180 F360` mondat 30 másodpercig tartott (4. Hub-mérés).
- A `G93` a következő olyan mozgásnál áll, amely az A tengelyt X, Y vagy Z mozgással együtt forgatja.

### Az A tovább számol

Ugyanez a részlet áthalad a 180 fokon: A182.334, A180, A178.582. A posztprocesszor nem ír A-177.666 értéket a 180 előtti szög helyett. A szimulátorban A350 helyzetből a `G1 A10 F360` mozgás 340 fokkal visszaforgatta az A tengelyt, és 10-nél állt meg (1. Hub-mérés): a PathPilot az A értékét egyszerű fokszámként olvassa. Nem fordul át 360-nál, és nem a rövidebb úton megy. Ezért minden A szó az előzőhöz legközelebbi szög, és a számlálás 180 és 360 fölött is folytatódik.

![A program egyes sorainak A szava: -85.741 és 265.687 fok között marad; a diagram skálája nem gépi határérték, a G93 módú sorok pedig alul meg vannak jelölve.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Ebben a programban az A -85.741 és 265.687 fok között marad. Az olyan programot, amely egy egyedi gépfájlban megadott határon túlforog, a posztprocesszor visszautasítja. A mellékelt fájlban nincs ilyen A határérték. A posztprocesszor műveleten belül nem ír visszatekerést.

### A művelet vége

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

A `G94` az utolsó gyorsmenet előtt visszaáll, így egyetlen művelet sem `G93` módban ér véget. A program úgy ér véget, hogy a Z a mozgástartomány tetején, az A pedig az utolsó szögén, 265.686-on áll. Egy hosszabb program következő művelete felemeli a Z tengelyt, és megadja a saját első A értékét -180 és 180 között.

<a id="what-the-post-refuses"></a>

## Mit utasít vissza a posztprocesszor

A `tormach.cps` a következő eseteket az üzenetben megnevezve visszautasítja, és nem ír fájlt:

| Eset | Az elutasítás szövegében szerepel |
|---|---|
| Az A egy műveleten belül változik, de a gépfájl nem ad meg A sebességet | `simultaneous 4-axis motion` ... `states no A feed rate` |
| Az A túlfordul az egyedi gépfájlban megadott A mozgástartományon | `A counts on through 360 (PathPilot does not roll A over)` |
| Körív, beépített ciklus vagy tapintómozgás, amely elforgatná az A tengelyt | `the post writes a turning A on straight G0 / G1 moves only` |
| Az A tengelyt a posztprocesszor számára ismeretlen kezdőpontból forgató mozgás | `its path and time cannot be judged` |
| Az A tengelyt forgató mozgás, amely nem osztható elég finomra ahhoz, hogy a pályáján maradjon | `still bows` |
| Olyan döntés, amelyet egy X körüli A tengely nem tud megvalósítani (B vagy C irányú dőlés) | `the A axis about X cannot reach it` |

Az utolsó előtti sor a két pont közötti pályáról szól. A gép az X, Y és Z tengelyt egyenes vonalban mozgatja, miközben az A forog, ezért a szerszám nem egyenesen halad át az alkatrészen. A posztprocesszor minden ilyen mozgást rövidebb mozgásokra bont, amíg a hiba kisebb nem lesz, mint 0.0002 in. Ezért van a programban sok rövid `G93` sor.

A visszautasítás nem hiba a projektjében. Azt jelzi, hogy a posztprocesszor az adott esetre nem tud biztonságos programot írni. Lásd: [A visszautasítás értelmezése](@/guide/reference/refusals.md).

## Igazolja a PathPilot szimulátorban

Mielőtt a gépen futtatná, futtassa le a programot egy PathPilot szimulátorban. A Tormach PathPilot HUB-ja tartalmaz 770MX szimulátort.

1. Indítson el egy 770MX szimulátort. A PathPilot beállításaiban kapcsolja be a 4. tengelyt. A négy próbamozgást a PathPilot v2.14.4 verziójával és `4" 4th Axis` típusú 4. tengellyel futtatták. A géphez szükséges lépéseket a Tormach microARC 4 dokumentumai adják meg.
2. Vigye be a T1 szerszámot a szerszámtáblázatba, hosszértékkel együtt.
3. Úgy állítsa be a G54 nullpontot, hogy a programnak legyen helye: a Z0 az A tengely középvonala, és a szerszám a Z0.875 magasságról valamivel a Z0 alá megy le.
4. Töltse be a `first-continuous-4axis-part.nc` fájlt, és futtassa.

Ellenőrizze a következő pontokat. Az eredmény jelentéséhez nyisson új hibajegyet, amelyben megadja a CamCraft és a PathPilot verzióját, a használt programot és azt, amit megfigyelt:

- A program a `G93` és a `G94` soroknál hiba nélkül betöltődik, és a `M30` utasításig lefut.
- A 2686. sorban az A pozíció 180. Az előtte lévő sorokban az A 183.75 és 182.334. A következő sorokban 178.582 és 176.25 értékre csökken. Nem megy át 0-n.
- Az A pozíció -85.741 és 265.687 között marad.
- A 255. sor, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, körülbelül 8 másodpercig tart.
- A program után a vezérlő `G94` módban van.

## A gépen: mondatonkénti futtatás, majd üresjárati próba fogás nélkül

A szimulátor nem mutatja az Ön tokmányát, a szerszámhosszt, sem azt, hogy az asztala merre forog. A nullponteltolást a tokmányba fogott rúddal állítsa be, a fentiek szerint. Ezután vegye ki a rudat, és sorrendben végezze el a következő lépéseket.

1. **Ellenőrizze az A irányát.** Csak ehhez a lépéshez fogjon a tokmányba egy rudat vagy egy mutatót. MDI módban, miközben a szerszám biztonságos távolságban van, A0 helyzetből futtassa a `G0 A90` mondatot. Az Ön felé néző oldalnak (az elülsőnek) felülre kell kerülnie. Ha a hátoldal jön fel, álljon le: az irány ehhez a posztprocesszorhoz képest fordított. Ne futtassa a programot.
2. **Ürítse ki a tokmányt.** A program X-1.25 helyzetig megy, a pofák pedig X-2 helyen vannak. Győződjön meg arról, hogy a patronszorító anya ezen az X helyen, a szerszámmal a rúd sugarán, nem ér hozzá sem a tokmánytesthez, sem a pofákhoz.
3. **Ismerje a G30 pozícióját.** A szerszámcsere a tárolt G30 pozícióban történik, és az A ott elfordulhat. A tárolt G30 Z értékét tartsa a mozgástartomány tetején.
4. **Az indulást mondatonkénti üzemmódban futtassa.** Állítsa alacsonyra az előtolás és a gyorsmenet override-ját. Léptesse a sorokat az első `G93` sorig (255. sor). Figyelje, hogy a `G53 G0 Z0` a `G0 A44.604` előtt emelje fel a Z tengelyt, és hogy két menet között minden gyorsmenet a Z0.875 magasságon legyen.
5. **Futtassa le a teljes programot üresjáratban.** A tokmány maradjon üres, az override-ok alacsonyak, egyik kezét pedig tartsa az előtolás-stop gombon. Figyelje, hogy az A pozíció a 2686. sor közelében ugrás nélkül halad át a 180 értéken.
6. **Fogást csak sikeres üresjárati próba után vegyen.** Ha a fenti lépések valamelyike nem a leírtak szerint zajlott, álljon le: ehhez a programhoz ne fogjon rudat a tokmányba.

Ha minden lépés a leírtak szerint zajlik, a gépe a folytonos A mozgást, a `G93` és a `G94` kódot úgy értelmezi, ahogyan a posztprocesszor írja őket. Kérjük, rögzítse egy új hibajegyben a PathPilot verzióját és az eredményt, a CamCraft verziójával és a használt programmal együtt.

## Mielőtt fogást vesz a rúdon

A program nem munkálja meg a tokmány felőli homlokfelületet, ezért a fogás nem vágja át a rudat. Gépen még egyetlen teljes folytonos programmal sem vettek fogást. A következőkre Önnek kell figyelnie:

- A projektben szereplő előgyártmánynak meg kell egyeznie a tokmányban lévő rúddal: 3/4 in átmérőjű, 2 in hosszan áll ki a pofákból, a szabad vége pedig a G54 X0 helyen van. Hosszabb vagy vastagabb rúd esetén módosítsa az előgyártmányt, és generáljon újra.
- A menet egyetlen fogásban 0.035 in anyagot választ le a rúd sugarából. Az X-1.25 helyen kezdődő menet a rúd kérgébe való bemerüléssel indul.
- A fordulatszám és az előtolások a példa számai. Nem ajánlások.
- Az első fogást alacsony override-okkal futtassa, egyik kezét az előtolás-stop gombon tartva.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
