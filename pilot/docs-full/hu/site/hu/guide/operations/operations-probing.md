+++
title = "Tapintás"
description = "A Probe tapintóművelet: mit talál meg, milyen beállításai és alapértékei vannak, mit ír a programba, és milyen védelmek óvják a tapintószárat."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a **Probe** művelet referenciája; a művelet a [műveletek](@/guide/operations/_index.md) menüszalag **Drilling** csoportjában található. Magukról a fülekről és arról, hogy egy kattintás mit jelöl ki, az említett oldalon olvashat; arról, hogy egy elutasítás általában mit jelent, lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben (hüvelykes dokumentumban hüvelykben), az előtolások mm/min (in/min) egységben értendők.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

## Tapintó

<!-- catalog:examples:start -->
**Példák**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Egy felülethez közelítő, mérő, majd visszahúzódó tapintó képe.](../../../operation-paths.svg#Probe)

**Mire való:** az alkatrész mérése a gépen, orsóba fogott érintő tapintóval, majd a mért eredmény alapján vagy egy nullponteltolás beállítása, vagy az alkatrész ellenőrzése a modellhez képest. Nem vesz fogást, és nem távolít el anyagot az előgyártmányból.

**A szerszám.** Érintő tapintó; minden mást elutasít a rendszer: "a probe operation mounts a touch probe, not a ..." (a tapintóművelet érintő tapintót fog be, nem mást). A tapintószár golyójának átmérője a szerszám átmérője.

**Kijelölések.** A Geometry fülön egyetlen elem adja a művelet kiindulását; a kijelölés beírja a módot, az irányokat és a várt érintkezést, és egyetlen visszavonás mindezt visszaállítja:

- sík lap: **Face** érintés a lap kifelé mutató normálisával szemben;
- egyenes él: **Edge** érintés az alatta lévő oldallapon;
- sarok: **Outside corner**, egy érintés X és egy érintés Y irányban;
- kerek, függőleges fal vagy perem: **Bore centre** vagy **Boss centre**.

Amit a tapintó nem tud megbízhatóan megérinteni, azt a rendszer elutasítja: "the picked face is not planar - a face touch needs a flat face" (a kijelölt lap nem sík – a lapérintéshez sík lap kell); "the picked face looks down - the stylus only descends in Z; probe it from a side" (a kijelölt lap lefelé néz – a tapintószár Z-ben csak lefelé halad; tapintsa oldalról); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (a kijelölt lap ferdén áll az X, Y és Z irányhoz képest – a tapintó egy tengely mentén érint); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (a kijelölt fal nem függőleges (kúp, lekerekítés vagy döntött fal) – furat vagy dudor középpontja függőleges, kerek falon határozható meg).

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Keresés | Lap (Él, Külső sarok, Furatközép, Dudorközép, Téglalap alakú dudor / borda, Téglalap alakú zseb / horony) |
| Geometry | Érintés iránya | -Z (sarok: X és Y érintési irány, Y esetén +Y) |
| Geometry | Sugár (furat / dudor) | 10 |
| Geometry | Hossz X-ben / Szélesség Y-ban (téglalap) | 0 / 0 (a 0 kihagyja az adott tengelyt) |
| Geometry | Várt érintkezés X / Y / Z | 0, 0, 0 (a kijelölés állítja be) |
| Magasságok | Biztonsági távolság (biztonságos sík) | 25 az előgyártmány teteje fölött |
| Fogások | Megközelítési biztonsági távolság | 5 |
| Fogások | Tapintótávolság | 1 |
| Fogások | Visszahúzás | 1 |
| Fogások | Mélység az él alatt / Behúzás a saroktól | 3 / 5 |
| Előtolások | Kereső előtolás / Mérő előtolás | 300 / 30 |
| Gép | Eredmény | G54 beállítása (Jelentés és leállás, G54–G59 beállítása) |
| Gép | Tűrés | 0.5 |

Minden érintés egy gyors keresőmozgásból, egy visszahúzásból és egy lassú, mérő újratapintásból áll; a középpont a szemközti falak érintéseinek átlaga. A **téglalap alakú dudort** (vagy bordát) a gép kívülről befelé érinti, két érintéssel X-ben és kettővel Y-ban; a **téglalap alakú zsebbe** (vagy horonyba) a közepén lép be, és kifelé érint. A 0 méret kihagyja a hozzá tartozó tengelyt, így a bordát vagy a hornyot csak egy tengely mentén tapintja. A téglalap a mérethibát is megadja minden tapintott tengelyen: a két kapcsolási pont közötti távolságból le kell vonni a névleges távolságot (a tapintógolyó kiesik a számításból). A pozitív érték nagyobb elemet jelent. A mérethiba csak kijelzésre kerül; a **Tolerance** a középpontra vonatkozik. A **Probe distance** a várt érintkezésen túli keresési határ, nem célpont: a tapintó ott áll meg, ahol érint, és riaszt, ha addig semmi sem váltja ki a kapcsolást.

**Mit ír ki.** A posztprocesszor minden érintést tapintó (skip) mozgásként ír ki, a visszahúzást növekményes mozgásként onnan, ahol a tapintócsúcs éppen kapcsolt, az érintések közötti mozgásokat pedig védett mozgásként, amelyek váratlan érintkezésre megállnak. Ezután jön az eredmény: **Set G54..G59** esetén a talált pozíció az adott nullponteltolásba íródik; **Report and stop** esetén semmi sem kerül beállításra. Mindkét esetben, ha a talált pozíció a **Tolerance** értékénél távolabb van a modelltől, a program üzenettel megáll, és az az érintés, amely semmit sem talál, riasztást ad.

**A Tormach (PathPilot) program által jelentett értékek.** Minden érték a program mértékegységében értendő (G20 programban hüvelyk, G21 programban mm). Minden értékhez tartozik egy `DEBUG` sor az állapotkijelzőn, amely megnevezi a mértékegységet; a program emiatt nem áll meg.

| Paraméter | Keresés | Érték |
|---|---|---|
| `#190`, `#191` | minden mód | minden megtalált tengely eltérése, X, Y, Z sorrendben: a talált pozíció mínusz a várt pozíció. Furat vagy dudor esetén a középpont hibája X-ben (`#190`) és Y-ban (`#191`) |
| `#192` | Furatközéppont, dudorközéppont, X-ben és Y-ban tapintott téglalap | az X átmérő- (vagy méret-) hiba: az X irányú érintések között mért átmérő mínusz a **Radius** kétszerese, téglalapnál pedig a mért hossz mínusz **Length in X** |
| `#193` | Furatközéppont, dudorközéppont, X-ben és Y-ban tapintott téglalap | az Y átmérő- (vagy méret-) hiba, ugyanígy az Y irányú érintésekből |

A pozitív átmérőhiba a névleges méreténél nagyobb furatot vagy dudort jelent. Az átmérő a két szemközti kapcsolási pont közötti távolság, plusz a tapintógolyó átmérője (furat), illetve mínusz az átmérője (dudor). A golyó átmérője a tapintószerszám átmérője. Az átmérőhiba csak kijelzésre kerül: nem vonatkozik rá tűrés, és soha nem módosít nullponteltolást. A téglalap mérethibája ugyanez az érték a két szemközti érintéséből, és a hozzá tartozó `DEBUG` sorban szintén `DIA ERROR` olvasható. A csak egy tengely mentén tapintott téglalapnak (borda vagy horony) egy megtalált tengelye van: az eltérése `#190`, a mérethibája `#191`.

A Fanuc, Haas, Sinumerik, Mazak, Doosan DNM és Tormach posztprocesszorok kiírják a tapintást. A Heidenhain és Carvera posztprocesszorok elutasítják a tapintást. Az olyan posztszkriptet, amely nem tud tapintó mozgást kiírni, a program elutasítja, és az üzenet megnevezi az okot ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (tapintás: ez a posztszkript nem definiálja az onProbeMove függvényt, ezért nem tud tapintó (skip) mozgást kiírni, így a tapintóművelet elutasításra kerül)). A Tormach posztprocesszor a furat, a dudor és a téglalap mérethibáit is jelenti. A többi posztprocesszor csak a középpontot állítja be vagy ellenőrzi.

**A védelmek.**

- A program a tapintócsúcs minden mozgását a modellhez viszonyítva értékeli: ha a golyó a várt érintkezés előtt vagy után bárhol a sugaránál közelebb kerül az alkatrészhez, az az anyagon keresztülhajtott tapintócsúcsnak számít, belevágásként van megjelölve, és a posztolás visszatartásra kerül. A modellezett tapintótestet a program a tapintócsúcs felett is vizsgálja.
- A 2 mm-nél nagyobb tapintótávolságot a program megjelöli ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (a keresés ennyivel futhat túl a várt érintkezésen, meghaladva a tapintócsúcs megbízhatónak tekintett túlfutását; a posztolás nincs visszatartva)).

**Gyakori elutasítások:** "the back-off must not exceed the approach clearance" (a visszahúzás nem haladhatja meg a megközelítési biztonsági távolságot); "probe feeds must be positive and the measuring feed no faster than the seek" (a tapintó előtolásainak pozitívnak kell lenniük, és a mérő előtolás nem lehet gyorsabb a keresőnél); "an edge is probed along X or Y, not Z" (az élt X vagy Y mentén kell tapintani, nem Z mentén); "a corner takes one X touch and one Y touch" (a sarokhoz egy X és egy Y érintés tartozik); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (a furatban nincs hely a tapintógolyónak és a visszahúzásának); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (a téglalap alakú dudorhoz vagy zsebhez X vagy Y irányú méret kell; a nulla kihagyja a tengelyt); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (az X irányban ilyen széles zsebben nincs hely a tapintógolyónak és a visszahúzásának); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (a biztonsági sík nincs a tapintott elem felett a tapintógolyó és a megközelítés mértékével); "the probe tolerance must be positive" (a tapintási tűrésnek pozitívnak kell lennie); "the work offset to set must be one of G54..G59" (a beállítandó nullponteltolásnak a megengedettek egyikének kell lennie).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
