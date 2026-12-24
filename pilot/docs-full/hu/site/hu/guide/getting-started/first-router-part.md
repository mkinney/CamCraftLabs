+++
title = "Az első felsőmarós alkatrésze"
description = "Készítsen programot egy lapanyagból készülő alkatrészhez a Sienci AltMill 4x4 (grblHAL) gépen, és készítsen elő kimenetet RichAuto DSP A11 műhelyi felsőmarókhoz."
weight = 5
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az útmutató végigvezet egy lapanyagos CNC felsőmarós munkán az előgyártmány beállításától az ellenőrzött `.nc` fájlig, a CamCraft **Sienci AltMill 4x4** gépprofiljával és a beépített **grblHAL** posztprocesszorral (`assets/posts/grblhal.cps`), valamint műhelytanácsokat ad a kézi vezérlős **RichAuto DSP A11** felsőmarókhoz.

Kísérőprojekt a tárolóban: `examples/first-router-part.camproj` (`140 × 100 × 12 mm` méretű tartólemez egy `200 × 160 × 12 mm` méretű lapanyag-előgyártmány közepén). Megnyithatja az alkalmazásban az **Open** gombbal, vagy futtathatja grafikus felület nélkül a [CLI útmutató](@/guide/automate/cli.md) szerint:

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Lépésről lépésre: a 2D műszaki rajztól a felsőmaró programjáig

Az alábbi szakaszok részletesen végigvezetnek a kísérőprojekt alkatrészén. Ugyanezek a lépések alkalmazhatók bármely lapalkatrészre, amelyet 2D műszaki rajz alapján vágnak ki:

1. **Állítsa be a lapanyagot és a gépet.** Töltse be a felsőmaró gépét (például **Tormach 24R** vagy **Sienci AltMill 4x4**), a **Stock** oldalon adjon meg a lemez vastagságának és méreteinek megfelelő **Box** előgyártmányt, majd importálja a 2D DXF profilt az előgyártmány tetejére.
2. **Marja ki a körvonalat tartófülekkel.** Adjon hozzá egy **2D Contour** kontúr-műveletet a külső profilláncra, válasszon egy sík végű marót (például `EM-0400-2FL`), majd a **Passes** lapon állítsa be a **Tab count**, **Tab width** és **Tab height** értékét, hogy az alkatrész a legalsó fogásnál is a lemezhez rögzítve maradjon. A tartófülek akkor aktívak, ha a `Tab count` nagyobb, mint `0`; nincs külön kapcsoló. Kattintson a **Generate** gombra, és ellenőrizze a szerszámpályát a nézetablakban.
3. **Posztolás és üresjárati próba.** Kattintson a **Post** gombra a G-kód fájl kiírásához a router vezérlője számára. Anyag forgácsolása előtt mindig futtasson száraz üresjárati próbát az áldozati lap fölött.

## Gép, lemez előgyártmány és sarokra helyezett G54

1. **Válassza ki a router profilját és a posztprocesszort.** Nyissa meg a gépválasztót, és válassza a **Sienci AltMill 4x4** gépet (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, orsó `1200–24000 RPM`). Posztprocesszornak a **grblHAL** (`grblhal.cps`) legyen beállítva. Lásd: [Gépek](@/guide/check-and-post/machines.md) arról, hogyan modellezi a CamCraft a routereket a `mill` géptípuson belül.
2. **Adja meg a lemez előgyártmányt (`Setup > Stock`).** Használjon `200 × 160 × 12 mm` méretű `Box` előgyártmányt a `140 × 100 × 12 mm` méretű modell körül. Így mind a négy oldalon `30 mm` széles leszorítási perem marad a kerület menti leszorítóknak, sárgaréz csavaroknak vagy kétoldalas ragasztószalagnak az MDF áldozati lapon.
3. **Modellezze a leszorítókat, ha fogás közelében vannak.** A CamCraftben routerekhez még nincs külön generátor áldozati laphoz, vákuumasztalhoz vagy leszorítóhoz – a valódi leszorítókat befogókészülékként modellezze (lásd: [Munkadarab-befogás](@/guide/set-up/workholding.md)), vagy tartsa a visszahúzási magasságot biztonságosan a rögzítőelemek feje fölött.
4. **Állítson be egy sarokra helyezett nullponteltolást (`G54`).** A **Setup > Origin** helyen tegye a `G54` pontot a lemez előgyártmány **elülső bal felső sarkára** (`X = -100`, `Y = -80`, `Z = 12` a dokumentum koordinátáiban). A posztolt G-kódban (`G54`) minden X/Y koordináta pozitív marad a `0..200 mm × 0..160 mm` tartományon belül. A forgácsolási mélységek a lemez tetejéhez képest negatívak: a kontúr a `-12 mm` mélységig ér, a fúró pedig az átfúráshoz a `-14.803 mm` mélységig (`1 mm` túlfutás a teljes átmérővel, plusz `1.803 mm` a `118°`-os fúrócsúcs miatt a `12 mm` vastag előgyártmány alatt). Ez megfelel a lemezen nyugvó sarok Z-érintőlapnak vagy nullapont-érzékelő korongnak. Az MKR tájolásáról bővebben lásd: [Mértékegységek és koordináták](@/guide/reference/units-and-coordinates.md).

## Szerszámválasztás (sík végű szármaró és fúró)

Nyissa meg a **Setup > Tools** helyet, és vegyen fel két katalógusszerszámot:

- **Sík végű szármaró (`EM-0600-4FL`):** átmérő `6 mm`, sarokrádiusz `0 mm`, élhossz `15 mm`, szárátmérő `8 mm`, `9500 RPM`, előtolás `1800 mm/min`. A sík vég ugyanazzal a szerszámmal munkálja meg a zseb fenekét és a külső profilt. Profilmarás előtt mindig vesse össze a használható élhosszt a lemezvastagsággal: itt a `15 mm` élhossz tartalékkal elegendő a `12 mm` vastag lemezhez, míg egy `18 mm` vastag lemeznél a szélesebb, `8 mm` átmérőjű szár a meg nem munkált előgyártmányfalnak nyomódna, és elérés miatti elutasítást váltana ki.
- **Fúró (`DR-0600`):** `6 mm` átmérőjű csigafúró (élhossz `18 mm`, `7500 RPM`, előtolás `620 mm/min`) a négy `Ø6.2 mm` méretű sarok-rögzítőfurathoz. A csigafúró még azelőtt elkészíti az átmenő furatokat, hogy a marási fogások meglazítanák az alkatrészt.

Száraz fa, MDF vagy rétegelt lemez esetén minden műveletben kapcsolja ki a hűtő-kenő folyadékot (**Coolant = Off**), hogy a posztprocesszor ne kapcsolja be az elárasztásos hűtést (`M8`). Lásd: [Szerszámok](@/guide/set-up/tools.md) és [Felfogások](@/guide/set-up/setups.md).

## A fogások sorrendje és a műveletek

A műveleteket belülről kifelé rendezze, hogy a környező lemez a legutolsó fogásig mereven tartsa az alkatrészt (lásd: [A műveletek sorrendje](@/guide/check-and-post/order-of-operations.md) és [2D műveletek](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill lap > Drill).** Kattintson a **Detect holes** gombra a `router-part` elemen, hogy felvegye a négy átmenő furatot, amíg a lemez még teljesen ép. A **Cycle** mezőt hagyja `Auto` értéken (a `grblhal.cps` `G73` forgácstörő mélyfúrást posztol, ha `4 mm` fúrási lépés van megadva), a **Clearance** biztonsági távolság legyen `Top of stock + 15 mm`, a **Retract** visszahúzási magasság `Top of stock + 5 mm`, a hűtő-kenő folyadék pedig kikapcsolva (**Coolant = Off**). Az észlelt átmenő furatok a teljes átmérővel `1 mm` túlfutást tartalmaznak (plusz a `118°`-os fúrócsúcs `1.803 mm` hosszát) a `12 mm` vastag előgyártmány alatt: a posztolt furatfenék `-14.803 mm` a `G54` rendszerben (az első furatnál `G73 X53 Y50 Z-14.803 R0 Q4 F115`). A fúrás futtatása előtt ellenőrizze ezt a mélységet.
2. **`2D Pocket1` (2D lap > Pocket).** Válassza ki a `50 × 30 × 4 mm` méretű középső mélyedés fenéklapját, a szerszám legyen `EM-0600-4FL`. Használjon `Waterline` stratégiát, **Entry = Helix** beállítást (`1.2 mm` csavarvonal-sugár), `3 mm` oldallépést, `2 mm` fogásmélységet, `400 mm/min` bemerülési előtolást, a zseb megmunkálásánál pedig a hűtő-kenő folyadék legyen kikapcsolva (**Coolant = Off**).
3. **`2D Contour1` (2D lap > Contour – utolsóként, tartófülekkel).** Válassza ki a `router-part` külső alsó élláncait, ugyanazzal a `EM-0600-4FL` sík végű szármaróval, hogy a `Drill` -> `Pocket` -> `Contour` sorrend csak egy kézi szerszámcserét igényeljen (`T1 M6` -> `T2 M6`):
   - Maradjon a **Side = Outside** beállítás és a számítógépben végzett sugárkorrekció, **In computer** (`G40`).
   - Állítsa a **Top** értékét erre: `Top of stock (0 mm)`, a **Bottom** értékét erre: `Bottom of stock (0 mm)`, a **Stepdown** értékét pedig erre: `4 mm` (három mélységi fogás: `-4`, `-8`, `-12 mm`).
   - A **Passes** lapon állítsa be a tartófüleket: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. Az utolsó, teljes mélységű fogásnál a maró a kerületen négy `8 mm` széles tartófül fölött halad át, és meghagyja azokat, így a kész tartóelem a lemezhez rögzítve marad, és nem szakad le, nem kerül bele a marószerszámba.

## Szimuláció, a biztonsági távolságok ellenőrzése és posztolás `.nc` fájlba

Kattintson a **Simulate** gombra, léptessen végig a `Drill1` -> `2D Pocket1` -> `2D Contour1` műveleteken, és ellenőrizze a **Deviate** nézetet:

- Ellenőrizze, hogy a belemarások száma `0`, és győződjön meg arról, hogy a négy kerületi tartófül továbbra is a külső lemezhulladékhoz kapcsolódik.
- Az éles, `90°`-os zsebsarkokban kis, `3 mm` sugarú belső sarok-lekerekítések maradnak megmunkálatlanul (ez a `6 mm` átmérőjű kerek szármaró után maradó anyag, nem belemarás).
- Ellenőrizze a biztonsági távolságot mind a kontúrnál (`-12 mm` Z a `G54` rendszerben), mind a fúró átfúrásánál (`-14.803 mm` Z: `1 mm` túlfutás a teljes átmérővel, plusz a `1.803 mm` hosszú fúrócsúcs a `12 mm` vastag előgyártmány alatt). Győződjön meg arról, hogy az áldozati lap megengedi ezt a behatolást, és hogy minden csavar és egyéb rögzítőelem a teljes forgácsolási mélységben kívül esik a fúró és a kontúr pályáján.

Kattintson a **Post** gombra (a **grblHAL** legyen kiválasztva) a `first-router-part.nc` fájl kiírásához. Az érvényes program a `grblhal.cps` metrikus fejlécével kezdődik, minden `T<n> M6` előtt a `G53 G0 Z0` mondattal emel, futtatja a `G54` parancsot, a `Drill1` műveletnél `G73` mélyfúrást, a `2D Pocket1` műveletnél csavarvonalas belépést, a `2D Contour1` műveletnél tartófüles kerületi fogásokat, és szabályosan a `G53 G0 Z0` / `M30` mondatokkal fejeződik be (és nem ad ki `G43`, `G49` vagy `%` sort):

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

## Gyakori elutasítások routereknél

Több biztonsági ellenőrzés védi a routeres munkákat, mielőtt a `.nc` fájl kiírásra kerül (lásd: [Posztolás és ellenőrzés](@/guide/check-and-post/posting.md) és [Elutasítások referenciája](@/guide/reference/refusals.md)):

- **`G41` / `G42` sugárkorrekció:** a `grblhal.cps` elutasítja a vezérlő által végzett (Control) és a kopás szerinti (Wear) korrekciót, és az üzenetben meg is nevezi azt (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Maradjon kiválasztva az **In computer** beállítás.
- **Merevszárú menetfúrás (`G84`):** a `grblhal.cps` elutasítja a `G84` menetfúró ciklusokat (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Hiányzó biztonsági távolság vagy visszahúzási magasság / `AfterOperation::Home`:** a `grblhal.cps` elutasítja azt a műveletet, amelyhez nincs megadva biztonsági vagy visszahúzási sík, és elutasítja a művelet utáni `Home` műveletvégi mozgást is.
- **Orsófordulatszám-határok:** a `24000` feletti (illetve negatív vagy nem véges) RPM-értékeket a program a `Sienci AltMill 4x4` orsótartománya alapján elutasítja.
- **Tapintás grblHAL esetén:** a tapintási műveleteket a `grblhal.cps` elutasítja.
- **Szárelérés és ütközés a gépasztallal / befogókészülékkel:** a használható `flute_len` értéket nagyobb szárral meghaladó mély kivágások, illetve a befogókészülékekkel ütköző vagy a Z-határokat túllépő szerszámpályák megbuknak az ellenőrzésen, és megakadályozzák a posztolást.

## Műhelyi routerek RichAuto DSP A11 vezérlővel

A CamCraft külön `richauto.cps` posztprocesszort tartalmaz a **RichAuto DSP A11** vezérlőhöz. Ez metrikus `.mmg` fájlokat ír. A Laguna és a Grizzly gépprofilok még nincsenek mellékelve; állítson be és ellenőrizzen egy gépfájlt a saját routeréhez. A fenti grblHAL program nem RichAuto program.

A RichAuto posztprocesszor alapértelmezés szerint programonként egy szerszámot használ. A programon belüli kézi szerszámcseréhez a `ReadT` posztbeállítás, Read T módra állított kézi vezérlőegység és kézi szerszámcserét megadó gépfájl szükséges. Kövesse a nyilvános RichAuto DSP A11 OEM kezelői kézikönyvek alábbi, a vezérlő előkészítésére vonatkozó gyakorlatait:

- **USB-meghajtó formázása (`FAT16` / `FAT32`) és `8.3` fájlnevek:** Formázza az USB flash meghajtót **`FAT32`** (vagy `FAT16`) fájlrendszerre (általában a `2–8 GB` kapacitású meghajtók a legmegbízhatóbbak; kerülje az exFAT és az NTFS használatát), és minden fájlt szigorú **`8.3`** formátumú, nagybetűs ASCII, szóköz nélküli névvel lásson el (például `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). A néhány száz kilobájtnál nagyobb programokat az indítás előtt másolja át a `U-Disk` meghajtóról a DSP belső memóriájába (`512 MB`), hogy az USB-kapcsolat megszakadása ne állíthassa le a mozgást fogás közben.
- **Ellenőrizze a `G Code Setup` beállításait (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Állítsa be: **`AbsCntr = Off`**, hogy a vezérlő inkrementális ívközéppontokat (`I`/`J`, a `G91.1` szerint) használjon, és ne abszolút középpont-koordinátaként értelmezze az `I`/`J` értékeket, mert ez a kis íveket nagy körívekké torzítja.
  - Az előgyártmány forgácsolása előtt vesse össze a `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` és `Ign G40` beállítást a router bekötésével.
- **Kalibrálja a Z-érintőkorongot (`C.A.D Thickness`):** Mérje meg tolómérővel milliméterben az alumínium vagy sárgaréz érintőkorong magasságát, és mentse pontosan ezt az értéket itt: **`MENU -> Machine Setup -> C.A.D Thickness`**. Léptesse az X és Y tengelyt a lemez elülső bal sarkához (`G54` `(0, 0)`), és nyomja meg a **`XY→0`** gombot az X/Y munkadarab-origó beállításához. Az **`ORIGIN/OK`** a meglévő munkadarab-origóra áll vissza; nem állítja be az origót. Lásd: [RichAuto A11 OEM kézikönyv, 2.3 és 5.4.1 szakasz](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Helyezze a korongot laposan a lemez felületére a szerszám alá (szükség esetén csatlakoztassa a földelőcsipeszt), majd nyomja meg az **`ON/OFF + MENU`** gombkombinációt a Z automatikus nullázásához (vagy végezzen papírlapos érintést, és a Z nullapontját kézzel állítsa be).
- **Az alapértelmezett posztbeállításokkal szerszámonként egy `.mmg` fájlt használjon.** A CamCraftben tiltsa le a másik szerszám műveleteit, válassza a RichAuto DSP A11 posztprocesszort, és marónként egy-egy **egyszerszámos** fájlt posztoljon: `DRILL1.MMG` a `DR-0600` szerszámhoz, majd `MILL1.MMG` az `EM-0600-4FL` szerszámhoz. A munkadarab fölötti **üresjárati próba** előtt ellenőrizze a program és a kézi vezérlőegység beállításait a szándékolt munkadarab-origó és biztonsági távolság szempontjából. A programon belüli kézi szerszámcsere feltételeit fentebb ismertettük.

## Képernyőképek ellenőrzőlistája

A felhasználói felület fej nélküli (headless) rögzítése elérhető. Az útmutató következő képeit még el kell készíteni és ellenőrizni kell:

- Előgyártmány-doboz (`200 × 160 × 12 mm`), a tartóelem modellje és az elülső bal `G54` origó
- A `2D Pocket1` csavarvonalas bemerülése és koncentrikus Waterline fogásai a középső mélyedésben
- A `2D Contour1` kerületi pályája, amely az utolsó fogásnál a négy `8 mm` széles tartófület mutatja
- A `Simulate` + `Deviate` anyagleválasztási nézete a kész, tartófüles tartóelemről

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
