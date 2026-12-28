+++
title = "Az első 4 tengelyes alkatrésze"
description = "Marjon négy lapolást és egy keresztirányú hornyot egy kör keresztmetszetű rúdra a Tormach 770MX géppel és a microARC 4 forgóasztallal, egyszerre egy indexelt oldalon (3+1)."
weight = 6
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az útmutató elejétől a végéig elkészít egy kis alkatrészt egy **Tormach 770MX** gépen, **microARC 4** forgótengely-asztallal: egy kör keresztmetszetű rudat, négy oldalán egy-egy lapolással és az egyiken egy keresztirányú horonnyal. A megmunkálás *indexelt*, más néven 3+1: az A tengely egy adott szögbe forgatja a rudat és megáll, majd egy szokásos 3 tengelyes fogás következik. Az A tengely fogás közben soha nem forog.

Szüksége lesz a `tormach-770mx-microarc4.mch` gépfájlra és a `tormach.cps` posztprocesszorra. Mindkettő a CamCraft része: a `Tormach 770MX + microARC 4` gép és a `Tormach PathPilot` posztprocesszor.

Kísérőfájlok a tárolóban:

- `examples/first-4axis-part.camproj`: a kész projekt.
- `examples/models/first-4axis-part.obj`: a kész alkatrész modellje.
- `examples/first-4axis-part.nc`: a program, amelyet a projekt posztol. Az oldalon szereplő minden G-kód-részlet ebből a fájlból származik.

Nyissa meg a projektet az alkalmazásban az **Open** gombbal, vagy posztolja a [parancssorból](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

A folyamatos 4 tengelyes megmunkálás, amelynél az A tengely fogás közben forog, más feladat, és ez az útmutató nem vezeti végig. A `tormach.cps` posztolja. A PathPilot szimulátorban négy kézzel írt mozgásteszt igazolja a vezérlő viselkedését. A posztolt folyamatos programot még szimulátorban le kell futtatni, és a gépen is ellenőrizni kell. Lásd: [Az első folyamatos 4 tengelyes programja](@/guide/getting-started/first-continuous-4axis-part.md), [Folyamatos 4 tengelyes megmunkálás](@/guide/multi-axis/continuous-4-axis.md), valamint lent: [Amit a posztprocesszor elutasít](#what-the-post-refuses).

Az útmutatóban a tokmány az asztal bal oldalán van. A jobb oldalon lévő forgótengelyhez lásd: [Forgótengely az asztal jobb oldalán](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## Az alkatrész és a befogása

Az előgyártmány egy 3/4 in átmérőjű, legalább 2.5 in hosszú 6061 alumínium körrúd. Fogja be a microARC 4 tokmányába úgy, hogy 1.5 in álljon ki a pofákból. Minden fogás sekély, ezért az első futtatás kockázata kicsi.

| Művelet | Indexelés | Eszköz | Fogás |
|---|---|---|---|
| Síklap A-90 | `G0 A-90` | T1, 1/4 in sík homlokú szármaró | Síklap 0.020 in mélyen a rúd palástfelülete alatt |
| Síklap A0 | `G0 A0` | T1 | Síklap 0.015 in mélyen a palástfelület alatt a felső lapon |
| Síklap A90 | `G0 A90` | T1 | Síklap 0.018 in mélyen a palástfelület alatt, az A-90 oldallal szemben |
| Síklap A180 | `G0 A180` | T1 | Síklap 0.021 in mélyen a palástfelület alatt, az A0 oldallal szemben |
| Kereszthorony A0 | `G0 A0` | T2, 1/8 in sík homlokú szármaró | 1/8 in széles horony keresztben a felső síklapon, 1/2 in távolságra a szabad végtől, 0.030 in mélyen a rúd palástfelülete alatt |

A kereszthorony azt a lapot jelöli meg, amely A0-nál felül volt.

Minden síklap vége lekerekített, mert az 1/4 in szerszám egyetlen menetben készíti el a rúd mentén. A síklap középvonalán mindkét vég 0.125 in-nel nyúlik túl a szerszámközéppont által bejárt szakaszon. A `first-4axis-part.obj` modell tartalmazza ezeket a lekerekített végeket.

A CamCraft nem készít külön felfogást minden szöghöz. Egyetlen felfogás tartalmazza mind az öt műveletet, és minden művelet saját indexelést hordoz. Az oldal mögött álló szabályokat lásd itt: [Indexelt megmunkálás](@/guide/multi-axis/indexed.md).

## Gép, posztprocesszor és mértékegység

1. **Szerelje fel a gépet.** A böngészőben kattintson a **Machine** sorra. A **Library** listában válassza a `Tormach 770MX + microARC 4` elemet. A gép azonnal felszerelésre kerül. A gépfájl egy A nevű, X körüli forgótengelyt ad meg mozgáskorlát nélkül (a PathPilot az A tengelyt folyamatosként kezeli, szoftveres végállás nélkül). Megadja továbbá a `nose_to_axis` 10.6 értéket (hüvelykben, az orsóorrtól az A tengelyvonalig, a Z tengely felső helyzetében). Az [indexelési átfordulás ellenőrzése](@/guide/multi-axis/checks.md) ezt a számot használja.
2. **Válassza ki a posztprocesszort.** A böngészőben kattintson a **Post** sorra, és válassza a listából a `Tormach PathPilot` elemet.
3. **Állítsa be a mértékegységet.** Ugyanezen az oldalon, a **Program units** sorban válassza az **Inches** lehetőséget. A dokumentum mértékegysége egyben a posztolt program mértékegysége is, ezért ez a program a `G20` kóddal kezdődik.

## Modell, előgyártmány és nullponteltolás

1. **Importálja a modellt.** Válassza a **File** > **Import model…** parancsot, és jelölje ki a `examples/models/first-4axis-part.obj` fájlt. Az OBJ fájlnak nincs mértékegysége, és a CamCraft a számait milliméterként olvassa be. A Stock (előgyártmány) oldal mutatja a modell méretét: 1.5 x 0.75 x 0.75 in. A rúd tengelye az X tengely. A szabad vég az X 0 helyen van, a tengely pedig az Y 0, Z 0 ponton halad át.
2. **Az előgyártmány illesztése.** Nyissa meg a **Setup** csoport menüjét (kattintson a gombok alatti nevére), és válassza a {{ <icon name="tree-stock" /> }} **Stock** elemet. Válassza a **Box** és az **Around the model** lehetőséget, és állítsa 0 értékre az **Add sides**, **Add top** és **Add bottom** mezőt. Minden érték akkor lép érvénybe, amikor elhagyja a mezőjét. Az előgyártmány most az a hasáb, amelybe a körrúd belefér: **Length (X)** 1.5, **Width (Y)** 0.75 és **Height (Z)** 0.75, valamint (a **Position and rotation** alatt) **X center** -0.75, **Y center** 0 és **Z bottom** -0.375. A Cylinder típusú előgyártmány mindig a Z tengely mentén áll, ezért nem lehet X irányú rúd. A hasáb azon a négy lapon érinti a rudat, amelyeken a munka fogást vesz.
3. **Ellenőrizze a nullponteltolást.** Kattintson a {{ <icon name="tree-wcs" /> }} **Origin** gombra. Hagyja az **X origin**, **Y origin** és **Z origin** értékét 0 értéken. A G54 nullponteltolás ekkor a rúd szabad végén, az A tengelyvonalon van.

A nullponteltolásnak az A tengelyvonalon kell lennie. A `tormach.cps` minden indexelt fogást az elfordított alkatrész koordináta-rendszerében ír ki, és ez csak akkor helyes, ha a G54 Y0 és Z0 azon az egyenesen van, amely körül az alkatrész elfordul. A gépen:

- Állítsa be a G54 X0 pontot a rúd szabad végének homloklapján.
- Állítsa be a G54 Y0 pontot a tengelyvonalon: mérje be mérőórával a rúd két oldalát, és vegye a középértéket.
- Állítsa be a G54 Z0 pontot a tengelyvonalon: érintse meg a rúd tetejét, és vonja le a sugarat, 0.375 in. A Z0 a rúd közepe, nem a teteje.
- Jelöljön meg egy vonalat a rúd tetején A0-nál. A kereszthorony fogásának ezt a vonalat kell átvágnia.

## Eszközök

Kattintson a {{ <icon name="tools" /> }} **Tools** gombra, majd a **New...** és a **New tool…** elemre. A szerkesztő szármaróval indul. Hozzon létre két szerszámot:

| Mező | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Előtolás (in/min) | 15 | 8 |

A T1 egy 1/4 in sík homlokú szármaró. Sík homloka minden sekély síklapot egyetlen menetben készít el. A T2 egy 1/8 in sík homlokú szármaró. Átmérője megegyezik a kereszthorony szélességével. Tartsa meg a fenti táblázatban a mentett `EM 1/4` és `EM 1/8` neveket.

Mindegyiknél válassza az **Add tool** lehetőséget. A szerszámok a lista sorrendjében T1 és T2 számmal kerülnek a posztprocesszált programba. Ha a gép szerszámtáblázata más számokat használ, állítsa be a **Tool number** értékét minden szerszámnál (a 0 a következő szabad számot veszi). Lásd: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md).

## Az öt művelet

Minden művelet egy {{ <icon name="op-slot" /> }} **Slot** a menüszalag **2D** csoportjából: egy egyenes fogás két beírt pont között. Az alábbi táblázatok minden sorához:

1. Adjon hozzá egy **Slot** műveletet. Állítsa be a **Tool** mezőt, a **Source** mezőt pedig hagyja Stock (előgyártmány) értéken.
2. Kattintson a **Rename** gombra, írja be a nevet, majd válassza az **Apply name** lehetőséget.
3. A **Geometry** fülön írja be a két végpontot a **Manual** szakaszban (**A X**, **A Y**, **B X**, **B Y**), valamint a **Slot width** értékét.
4. A **Heights** fülön állítsa be a három magasságot és a **Stepdown** értékét. Minden magasságnál állítsa a **From** mezőt **Top of stock** (az előgyártmány teteje) értékre, és írja be az **Offset** értékét.
5. A **Heights** fülön indexelt lap esetén jelölje be a **Tilted plane (3+2)** jelölőnégyzetet, és írja be a **Tool axis A** és a **Tool axis B** értékét. Hagyja a **Plane origin X**, **Plane origin Y** és **Plane origin Z** értékét 0 értéken: a sík origója ekkor az A tengelyvonalon van. Az A0 síklaphoz és a kereszthoronyhoz nem kell döntés.
6. A **Feeds** fülön írja be a **Feed** és a **Plunge feed** értékét.
7. Kattintson a {{ <icon name="act-generate" /> }} **Generate** gombra.

Az egyes műveletek indexelése:

| Művelet | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Síklap A-90 | EM 1/4 | bekapcsolva | -90 | 0 |
| Síklap A0 | EM 1/4 | ki | | |
| Síklap A90 | EM 1/4 | bekapcsolva | 90 | 0 |
| Síklap A180 | EM 1/4 | bekapcsolva | 0 | 180 |
| Kereszthorony A0 | EM 1/8 | ki | | |

Az egyes műveletek fogásai (hüvelykben):

| Művelet | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Síklap A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Síklap A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Síklap A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Síklap A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Kereszthorony A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

A többi beállítást hagyja az alapértéken. Az új műveletnél a **Coolant** Flood értéken áll, ezért a program kiírja az `M8` kódot.

Három tény magyarázza ezeket a számokat:

- **Az előgyártmány teteje minden lapon azonos.** A döntött művelet a magasságait a szerszámtengely mentén, a sík origójától méri. A sík origója az A tengelyvonalon van, és az előgyártmány hasábja erre van központosítva, ezért az előgyártmány teteje mind a négy lapon 0.375 in távolságra van a tengelyvonaltól. Minden síklap más alsó eltolást használ.
- **A horony végpontjait a döntött síkban kell megadni.** Az A-90, az A90 és az A 0 B 180 esetén a sík X tengelye a gép X tengelye, a rúd mentén. Az adott laphoz tartozó X-szakaszt használja, mindkét végponton nullára állított Y értékkel.
- **A felső lappal szemközti lap az A 0, B 180.** Az oldal a **Tool axis A** mezőben csak -90 és 90 közötti értéket fogad el; a `-90..90` tartományon kívüli szöget elutasítja, az üzenet megnevezi a mezőt, és az A 0, B 180 beállításra utal. Ehhez a laphoz írjon be A 0 és B 180 értéket. A gépellenőrzés és a posztprocesszor ezt a helyzetet A180-ként olvassa.

A döntött művelet beírt geometriát vagy teljes modellt fogad el. A kiválasztott lapot vagy élt elutasítja: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (a döntött sík még nem tud kijelölt elemet indexelni – helyette válasszon teljes modellt). Ezért használ ez az alkatrész beírt hornyokat.

<a id="check-it"></a>

## Ellenőrzés

Kattintson a {{ <icon name="act-show-paths" /> }} **Paths** gombra, és nézze meg az egyes szerszámpályákat: egy-egy menet a négy lap mindegyike mentén, és egy menet keresztben a tetején.

Posztprocesszáláskor a CamCraft a következő ellenőrzéseket futtatja le az indexelt programon:

- **A gépellenőrzés.** Minden A szögnek a gépfájlban megadott mozgástartományon belül kell lennie.
- **Az indexelési átfordulás.** Minden indexelés előtt a program felemeli a Z tengelyt a mozgástartomány tetejére. Az ellenőrzés meggyőződik arról, hogy a szerszám csúcsa 5 mm biztonsági távolsággal elkerüli azt a sugarat, amelyet az előgyártmány és az alkatrész súrol az A elfordulásakor. Ehhez a gépfájl `nose_to_axis` értékét használja. A tokmányt és annak pofáit nem ismeri. Azt is tudnia kell, hogy a G54 hol van az A tengelyvonalhoz képest. Kattintson a felfogás **Machine** sorára, és jelölje be a **This setup states its WCS origin from the rotary pivot** jelölőnégyzetet. Az X, Y és Z kezdőértéke 0: ebben a munkában a G54 Y0 Z0 az A tengelyvonalon van, ezért hagyja meg ezeket. Enélkül a program a posztprocesszálást elutasítja (`rotary pivot not stated`).
- **Szár és szerszámtartó.** A program a szerszám szárát és szerszámtartóját a döntött mozgások mentén az előgyártmányhoz és az alkatrészhez képest vizsgálja.

Az előgyártmány megjelenítése meg tudja mutatni a döntött szerszám anyagleválasztását. Az előgyártmány értékelése a döntött programot nem bírálja el. A {{ <icon name="act-simulate" /> }} **Simulate** által készített kép nem túlvágás-ellenőrzés. A **Deviate** és a posztprocesszálás eredménye jelzi, hogy az előgyártmány elbírálása nem történt meg. A posztprocesszálás eredménye ezt írja:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Ez azt közli, hogy az előgyártmány elbírálása nem történt meg. Ez nem megfelelt minősítés. A program ettől még posztprocesszálódik. Ennek az alkatrésznek az igazolása a PathPilot szimulátor és egy üresjárati próbafogás, lásd alább. Lásd: [Ellenőrzések](@/guide/multi-axis/checks.md).

## A program posztprocesszálása

Kattintson a {{ <icon name="act-post" /> }} **Post** gombra, és mentse el a `first-4axis-part.nc` fájlt. Az állapotsor az öt műveletet jelzi, és megismétli a "did not judge" (nem történt elbírálás) figyelmeztetést. Ha minden mondathoz megjegyzést szeretne, előbb jelölje be a Post oldalon az **Explain G-code (add a comment to each block)** jelölőnégyzetet.

A program hüvelykben indul, T1-re vált, és elvégzi az első indexelést:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Olvassa ebben a sorrendben:

- **Az indexelés.** A `G53 G0 Z0` felemeli a Z tengelyt a mozgástartomány tetejére. Ezután a `G0 A-90` elforgatja az asztalt, egyedül a saját sorában. Egyetlen forgácsoló mozgáson sincs A szó.
- **A két megjegyzés** az első indexelés előtt közli a gépkezelővel, hogy hol kell lennie a G54 pontnak, és hogy a program nem ír ki rögzítőkódot. A microARC 4 forgóasztalon nincs rögzítő.
- **A fogás.** Az indexelés után a Z a középvonaltól mért távolság. A-90-nél a szerszám középpontja X-0.9-től X-0.4-ig halad Z0.355 magasságban. A rúd palástja Z0.375-nél az előgyártmány teteje.
- Az orsó bekapcsolva marad. A négy lapolás a T1 szerszámot használja 6000 rpm fordulaton. Közöttük a program nem ír `M5` kódot, sem új `S6000 M3` utasítást, sem `M9` kódot. Csak az indexelés emeli a Z-t a mozgástartomány felső végére.

Minden indexelés a hozzá tartozó lapot fordítja a szerszámhoz. Hasonlítsa össze az X végpontokat és a Z magasságot az egyes lapolások két `G1` sorában. Az Y nulla marad, mert minden fogás a saját lapjának közepén halad végig. Az A 0, B 180 helyzet A180-ként posztolódik.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

A keresztirányú horony a T2 szerszámra vált. A szerszámcsere `G30` utasítással kezdődik, és a tengelyszavak nélküli `G30` minden tengelyt a tárolt G30 pozícióba mozgat, az A-t is. Ezért a művelet a szerszámcsere után újra megadja az indexelését:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

A horony 0.010 in-es lépésekben mélyül Z0.345-ig, és a program úgy ér véget, hogy a Z a mozgástartomány felső végén van. A végén nem ír sem `G30` utasítást, sem A mozgást. Az utolsó művelet A0-n van, ezért az asztal A0-n marad:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Igazolja a PathPilot szimulátorban

A CamCraft előgyártmány-szimulációja nem bírálja el ezt a programot, ezért a gépen való futtatás előtt futtassa le egy PathPilot szimulátorban. A Tormach PathPilot HUB rendelkezik 770MX szimulátorral.

1. Indítson el egy 770MX szimulátort. A PathPilot beállításaiban válassza a microARC 4 egységet 4. tengelyként. A lépéseket a Tormach microARC 4 dokumentumai adják meg.
2. Vigye be a T1 és a T2 szerszámot a szerszámtáblázatba, mindegyiket egy hosszértékkel.
3. Állítsa be a G54-et úgy, hogy a programnak legyen helye: a Z0 a rúd közepe, és a fogások körülbelül Z0.36 magasságban vannak.
4. Töltse be a `first-4axis-part.nc` fájlt, és futtassa le.

Ellenőrizze a következőket:

- A program hiba nélkül betöltődik, és lefut a `M30` utasításig.
- Öt indexelő sor van, ebben a sorrendben: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- Minden indexelés előtti sor a `G53 G0 Z0`, és a Z a mozgástartomány felső végén van, amikor az A fordul.
- Az A csak a saját sorában fordul. Az A pozíció nem változik `G1` mozgás közben.
- Minden A szögnél a lapolás az adott laphoz tartozó X tartományt és Z magasságot követi.

## A gépen

A szimulátor nem mutatja sem az Ön tokmányát, sem a szerszámhosszait, sem azt, hogy az asztala melyik irányba fordul. Végezze el a következő lépéseket ebben a sorrendben:

1. **Ellenőrizze az A irányát.** MDI módban, úgy, hogy a szerszám jó messze legyen mindentől, futtassa a `G0 A90` utasítást A0-ról indulva. A rúdnak az Ön felé néző oldala (az eleje) felülre kell kerüljön. Ha a hátulja jön fel, álljon meg: az irány ennél a posztprocesszornál fordított. Ne futtassa a programot.
2. **Ellenőrizze a patronanyát a tokmányhoz képest.** Az A90 lapolás nyúlik a legközelebb a tokmányhoz. A szerszám középpontja itt eléri az X-1 pontot Z0.357 magasságban. Ellenőrizze az anya biztonsági távolságát ebben a helyzetben úgy, hogy a rúd 1.5 in hosszban nyúlik ki a pofákból.
3. **Ellenőrizze az átfordulást a Z tetején.** Léptesse a Z-t a legfelső helyzetbe (`G53 G0 Z0`), és győződjön meg arról, hogy a szerszám csúcsa és az anya az A egy teljes fordulata során sem ér hozzá a rúdhoz, a tokmányhoz és a pofákhoz. Az indexelési átfordulás-ellenőrzés csak az előgyártmányt és az alkatrészt ismeri.
4. **Ismerje a G30 pozícióját.** Minden szerszámcsere a tárolt G30 pozícióba megy, és az A ott elfordulhat. A tárolt G30 Z értéke maradjon a mozgástartomány felső végén, és győződjön meg arról, hogy a szerszám a tárolt A helyzetben nem ér hozzá az alkatrészhez.
5. **Először üresjárati próba.** Tolja a G54 Z értékét 1 in-nel felfelé, és futtassa a programot kis előtolás- és gyorsmenet-override értékkel, mondatonkénti üzemmódban. Figyeljen minden `G0 A` sort.
6. **Forgácsolás.** Ezután állítsa vissza a G54 Z értékét, és forgácsolja ki az alkatrészt. Tartsa a kezét az előtolás-állj (feed hold) gombon. X-0.68 in helyen mérjen 0.712 in méretet az A-90 és az A90 lapolás között. X-0.35 in helyen mérjen 0.714 in méretet az A0 és az A180 lapolás között.

<a id="what-the-post-refuses"></a>

## Mit utasít vissza a posztprocesszor

A `tormach.cps` a műveletek között indexeli az A tengelyt. Olyan műveletet is posztol, amely forgácsolás közben forgatja az A-t (folyamatos 4 tengelyes megmunkálás, például Rotary Parallel): az A 360 fölött is tovább számol, és az A-t forgató mozgások `G93` módban futnak. A következő eseteket a nevükön megnevezve visszautasítja, és nem ír fájlt:

| Eset | Az elutasítás szövegében szerepel |
|---|---|
| Az A egy műveleten belül változik, de a gépfájl nem ad meg A sebességet | `simultaneous 4-axis motion` ... `states no A feed rate` |
| Az A egy irányban tovább forog az A mozgástartományán túl (az A tovább számol, a PathPilot nem kezdi elölről) | `A counts on through 360` |
| Olyan döntés, amelyet egy X körüli A tengely nem tud megvalósítani (B vagy C irányú dőlés) | `the A axis about X cannot reach it` |
| A gépfájl mozgástartományán kívüli A szög | `is beyond the A axis travel` |
| Körív indexelt műveletben | `arc on an indexed A` ... `the indexed frame posts lines only` |

A folyamatos 4 tengelyes kimenet a microARC 4 egységhez támogatott. A PathPilot szimulátorban négy kézzel írt mozgáspróba igazolja a vezérlő viselkedését. A posztolt folyamatos programnál még szükség van szimulátoros futtatásra és a hardveren végzett ellenőrzésre. A folyamatos programot lassan, üresjáratban próbálja ki, mielőtt forgácsol vele.

Az indexelt megmunkálás további jelenlegi korlátai:

- A Drill (fúró) művelet nem kezel döntést, ezért az oldallapon lévő furat nem fúrási ciklus. Lásd: [Indexelt megmunkálás](@/guide/multi-axis/indexed.md).
- Az előgyártmány-szimuláció nem bírálja el a döntött programot (lásd fent).

## Hozzáadandó képek

Elérhető a kezelőfelület fej nélküli (headless) képrögzítése. Az útmutató következő képeit még el kell készíteni és ellenőrizni kell:

- A rúd, az előgyártmány hasábja és a nullponteltolás az A középvonalon.
- A Heights lap, bejelölt **Tilted plane (3+2)** beállítással a Flat A90 művelethez.
- Az öt szerszámpálya bekapcsolt **Paths** mellett.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
