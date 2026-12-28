+++
title = "2D marási műveletek"
description = "Egy-egy szakasz minden 2D marási és furattípushoz: mire való, a fő beállításai és alapértékei, mit lehet hozzá kijelölni, és a leggyakrabban előforduló elutasítások."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a [műveletek](@/guide/operations/_index.md) szalag **Milling 2D** és **Drilling** csoportjában található műveletfajták referenciája (a Probe leírását lásd: [Tapintóciklusok](@/guide/operations/operations-probing.md)). Magukról a fülekről, valamint arról, hogy egy kattintás mit választ ki, az említett oldalon olvashat; arról, hogy általában mit jelent egy elutasítás, lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben (hüvelykes dokumentumban hüvelykben), az előtolások mm/min (in/min) egységben értendők. Egy frissen létrehozott művelet az alábbi alapértékekkel indul: előtolás 1200, bemerülési előtolás 300, egyenirányú marás bekapcsolva, biztonsági távolság 25 az előgyártmány teteje fölött, felső szint a modell tetején, alsó szint a modell alján, fogásmélység 5, oldallépés 3, valamint, ahol a műveletfajtának van ilyen, visszahúzási sík 10 egységgel az előgyártmány teteje fölött. A más típusúra átállított művelet megtartja a már meglévő számértékeit. A Zseb, a 2D adaptív és a 2D eltolás a szerszámmal együtt történő létrehozáskor a belépő csavarvonal méretét a szerszámsugár 0.4 x értékére állítja.

Minden műveletfajta ellenőrzi a szerszámát. A Síkmarás, a Kontúr, a Zseb, az Adaptív, az Eltolás, a Horony, az Örvénymarásos horony, a Körmarás és a Furat síkvégű szármaróval vagy sarokrádiuszos maróval dolgozik; a **Floor radius** értékkel rendelkező Horony (lekerekített fenekű horony) gömbvégű szármaróval dolgozik; a Vonalkövetés és a Gravírozás bármilyen marót vagy kúpos szerszámot elfogad; a V-Carve csak élletörő marót (V-marót) fogad el; a Horony-alászúrás csak T-horony-, ékhorony-, fecskefark- vagy nyalóka (lollipop) marót fogad el. A nem megfelelő szerszámot a program a nevét megadva utasítja el ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a megfelelő szerszámot nem tartalmazó dokumentumnál pedig azt üzeni, hogy vegyen fel egyet a szerszámtárba.

Ha több élből szeretne elemkijelölést összeállítani, használja a Ctrl+click kombinációt. A CamCraft az első élt akkor is elfogadja, ha az az él egymagában nem határoz meg tartományt; a kész kijelölést a **Generate** ellenőrzi. Az aktivált Határolás sor az eszköztár kiválasztási módjától függetlenül fogad lapokat és éleket. A nyitott határolása tartalmazhat különálló láncokat, amelyek megtartják a köztük lévő területet. Az egymást keresztező, érintő vagy nem egyértelmű láncokat a program elutasítja; a Kontúr továbbra is egyetlen nyitott határolási láncon halad végig. Az Include és az Exclude határolásnak zártnak kell maradnia. Az Include vagy Exclude határolás lehet egy elhelyezett DXF-vázlat zárt lánca vagy teljes rétege is. Az itt megadott nyitott láncot a program a nevét megadva utasítja el ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

A határolás vagy korlátozza a pályát, vagy a program elutasítja. Területet kiürítő műveletnél, például 2D zsebmarásnál, a teljes egészében a már megmunkált területen belül fekvő Include határolás "adds no area, so it limits nothing", ezért a program generáláskor a nevét megadva elutasítja: ha azt szeretné, hogy a fogás a hurkon belül maradjon, adja meg azt **Boundary** határolásként. Az a határolás, amely a művelet szerszámtengelye mentén nézve élben látszik, ott nem zár közre területet, és a program már a megadásakor elutasítja. Az e szabály előtt mentett szerszámpálya egyszer **Stale** állapotot mutat, majd újra generálódik.

A **Geometry > Boundary > Tool** helyen az **Inside boundary offset** a kiválasztott élt vagy lapkontúrt tolja el, mielőtt a program a szerszám határoláson belül tartását alkalmazná: a pozitív érték kifelé növeli a területet, a negatív érték zsugorítja. Az **Outside boundary offset** csak a nyitott határolás előgyártmány felőli határát mozgatja; a kiválasztott él a helyén marad. Például a -2 mm értékű Outside boundary offset 2 mm-rel befelé húzza az üresjárati fogásokat, az alkatrész felőli él elmozdítása nélkül. A zárt területnek nincs külső oldala, ezért ott ennek a beállításnak nincs hatása. A keresztező vagy nem egyértelmű határolásokat a program továbbra is elutasítja; ilyenkor eltolás hozzáadása helyett javítsa a kiválasztást.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

<a id="dxf-profiles"></a>

## DXF-profilok

A DXF-profil egy felfogás előgyártmányához tartozik; nem szilárdtest-modell. Lásd: [DXF-profil elhelyezése](@/guide/set-up/setups.md#place-a-dxf-profile). Egy 2D művelet forrásként megadhatja a profilt. **A 2D kontúr, a 2D letörés, a Vonalkövetés, a Gravírozás, a Horony, az Örvénymarásos horony, a 2D zsebmarás, a 2D adaptív és a 2D eltolás kiválasztott láncokból vagy rétegekből generál.** A többi 2D műveletfajta, a Síkmarást is beleértve, a nevét megadva utasítja el a profilt, és nem hoz létre szerszámpályát. A 2D kontúr, a 2D letörés, a Vonalkövetés és a Gravírozás teljes profilból is generál. A letöréshez zárt, rajzolt láncok szükségesek: a nyitott műszaki rajz nem határozza meg az anyagoldalt. Az alkatrész nyitott élének letöréséhez inkább a modellen válassza ki az élt; a modell nyitott éle az alatta lévő fal alapján kapja meg az oldalát. A Kontúr, a Vonalkövetés és a Gravírozás a nyitott láncokat is támogatja, saját korlátozásokkal. A teljes profilt a program elutasítja a 2D zsebmarás, az Adaptív és az Eltolás forrásaként. Helyette válassza ki a kívánt zárt láncokat vagy egy réteget. A Horony és az Örvénymarásos horony egyetlen kiválasztott horonykörvonalat vagy középvonalat igényel, nem a teljes profilt. Egy művelet egy láncot mar meg: a réteg minden hornyához készítsen külön műveletet. A középvonal lehet egyenes vagy íves (egyenesek és érintő ívek, lásd alább a Horony leírását). A zárt láncot a program mindig horonykörvonalként értelmezi, soha nem középvonalként. A marási csoporton kívüli Huzalos kontúr egyetlen kiválasztott zárt láncot támogat, a huzalra és az előgyártmányra vonatkozó ellenőrzéseitől függően. A profilnak nincs modellteteje és modellalja: használjon előgyártmányhoz kötött vagy rögzített magassági referenciákat. A döntött 3+2 műveleteket a program profilokon elutasítja.

A [2D letörés](#2d-chamfer) esetében a rajzolt lánc nem ad engedélyt a megtartandó alkatrész élének letörésére. A teljes kijelölésre kiterjedő átfedés-ellenőrzés a mintavételezett tartományokat használja, az alább leírt görbe- és rácstűréssel. Ez nem az eredeti görbék pontos metszésvizsgálata. Az azonos láncokat és a közös határolással rendelkező, egymásba ágyazott láncokat a program szintén elutasítja. Ezek az ellenőrzések a generálás előtt minden csúcseltolásnál és anyagoldalnál érvényesek, az Auto beállítást is beleértve. A különálló, szigorúan egymásba ágyazott, élben érintkező és pontban érintkező mintavételezett tartományok továbbra is megfelelnek, az alábbi oldal-, szerszám- és eltolásihézag-ellenőrzésektől függően. Az analitikusan egymásba ágyazott, de a mintavételezési hibájuknál közelebb futó görbék mintavételezett határolásai keresztezhetik egymást, és ilyenkor a program elutasíthatja őket. Az apró rácshatások a valódi érintkezést is egybeeső határolás miatti elutasítássá alakíthatják; ez nem garancia arra, hogy minden valódi érintkezés vagy egymásba ágyazott görbe esetén létrejön a generálás.

## Fenékráhagyás

Az utolsó forgácsolási szint módosításához a **Heights** részen, a **Face**, a **2D kontúr** vagy a **2D Pocket (zseb)** műveletben állítsa be a **Fenékráhagyás** értéket. A pozitív érték anyagot hagy a **Bottom Z** vagy a **Cut Z** fölött. A negatív érték e magasság alá forgácsol, ahol az alkatrész, az előgyártmány és a befogókészülék ellenőrzései ezt megengedik. A nulla megtartja a szokásos forgácsolási szinteket. A fal radiális ráhagyását továbbra is a **Stock to leave** határozza meg. A CamCraft elutasítja azt az utolsó szintet, amely a művelet **Top Z** értékén vagy afölött van. Nullától eltérő **Face** ráhagyáshoz kapcsolja be a **Stage down to Cut Z** opciót, és állítsa be a **Top Z** és a **Stepdown** értékét. A **Top Z** kifejezett határt ad a CamCraft számára az utolsó fogáshoz. Egyetlen síkban dolgozó, **Top Z** nélküli **Face** esetén hagyja a **Fenékráhagyás** értékét nullán.

A régebbi projektek és a mentett **Fenékráhagyás** nélküli fogásreceptek nulla értékkel töltődnek be. A bármilyen nullától eltérő ráhagyást tartalmazó könyvtár a 2-es fogásrecept-verziót használja. A régebbi CamCraft a teljes könyvtárat elutasítja, amíg annak bármelyik receptjében nullától eltérő ráhagyás van. A csak nulla ráhagyásokat tartalmazó könyvtár az 1-es verziót használja.

## Síkmarás

<!-- catalog:examples:start -->
**Példák**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Párhuzamos síkmaró fogások felülnézete az előgyártmány tetején.](../../../operation-paths.svg#Face)

**Mire való:** az alkatrész fölötti előgyártmány-anyag eltávolítására, általában ez az első művelet. Az új Síkmarás az előgyártmány tetejétől az alkatrész tetejéig vesz fogást, lépcsőkben. A kezdőpont és a kilépési pont **Automatic**. A megnyitott **Geometry** csoportban a **Pick start** vagy a **Pick exit** gomb, majd egy kattintás az alkatrészre vagy az előgyártmányra beírja a pontot; a generátor a lap egyik sarkára illeszti. A **Type X Y** az automatikus sarokból indul. Zsebmarás helyett akkor válassza ezt, ha a megmunkálandó terület az előgyártmány teljes teteje, nem pedig az alkatrészen belüli tartomány.

**Picks:** nem szükséges. Alapértelmezés szerint a síkmarás az előgyártmány teljes körvonalára kiterjed; a kiválasztásokkal kisebb területre korlátozható.

Amikor kiválaszt egy lapot, a nézetablakban a magasságok jelmagyarázata a **Cut** alatt megjelenít egy **Picked face** sort: a lap magasságát és a fölötte lévő előgyártmány-anyagot. A sor egyetlen magasságot sem módosít. Ha a kiválasztás nem ad síkot, a sor megmondja, miért, és mit válasszon ki helyette. Például egy "open body" rácshálójában lyuk van: javítsa ki a rácshálót, vagy válassza ki egy zárt test egyik lapját. Keskeny nézetben a sor két sorban jelenik meg, vagy csak a magasságot vagy az okot mutatja.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Cut Z | modell teteje + 0 (előgyártmány teteje + 0, ha nincs betöltve alkatrész) |
| Magasságok | Lépcsőzés a Cut Z szintig (Top Z, fogásmélység) | be: Top Z üres (az előgyártmány tetejétől), fogásmélység 0.5 mm |
| Magasságok | Fenékráhagyás | 0 |
| Fogások | Oldallépés (Y irányú osztás) | 3 |
| Fogások | Furatok | Átemelés (vagy: áthaladás üresjáratban, átemelés a szigetek fölött; egyenes továbbmarás megszakítás nélkül) |
| Fogások | A fogás kezdete | Auto, nincs használatban: a sorok éltől élig futnak, így nincs belső vagy külső sorrend |

A **Passes** részen kapcsolja be a **Arc turns at row ends** opciót a síkmarási sorok közötti fordulók lekerekítéséhez. Az **Arc radius = half the row spacing** beállítással a forduló félkör, ahol elfér. Kisebb **Arc radius** megadásához törölje a jelölőnégyzet bejelölését. Ahol van hely, a CamCraft két negyedívet a síkmarási területen kívüli egyenes mozgással köt össze.

A **Do not touch** a **Geometry > Boundary > Boundaries** (határolás) alatt található. Válassza a **Pick protected** lehetőséget, jelöljön ki modellfelületeket vagy élláncokat, majd válassza a **Done** lehetőséget, és nyomja meg a **Apply** gombot. A **Clearance** (biztonsági távolság) helyet hagy a teljes szerszám-összeállítás (forgácshornyok, szár és szerszámtartó) körül. A síkmarás sorai a védett elemek előtt megállnak, ha minden szinten marad biztonságos hely; ott az anyag síkba munkálatlan marad. Ha egy védett elem egy vagy több alsó síkmarási szintet elzár, és ezért a síkmarás a **Cut Z** fölött állna meg, a CamCraft a védett elemet megnevező üzenettel (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) elutasítja a műveletet, ahelyett hogy csak egy megjegyzéssel idő előtt megállna. Ha egyik szinten sincs biztonságos hely a síkmaráshoz, a CamCraft ezzel az üzenettel utasítja el: `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. A védett elemek kiemelve maradnak, amíg a művelet ki van választva.

**A legnagyobb marási szélesség.** A síkmarás (Face) elutasítja azt a marási szélességet, amely nagyobb annál, amennyit a szerszáma egy sorban lemunkál: két sor között borda maradna. A szármaró az átmérőjének megfelelő sávot munkálja le. A sarokrádiuszos maró a sík homlokrészének megfelelő sávot, vagyis az átmérőt mínusz két sarokrádiuszt: egy 10 mm átmérőjű, 1 mm sarokrádiuszú sarokrádiuszos maró legfeljebb 8 mm-t enged. A váltólapkás síkmaró a csúcsnál mért forgácsolóátmérőjét (DC) mínusz két csúcssugarat munkálja le, nem pedig a fogás tetején lévő nagyobb átmérőt: egy 45 fokos maró DC 50 és 0.8 mm csúcssugár esetén legfeljebb 48.4 mm-t enged. Az új síkmarás minden szerszámnál 3 mm értékkel indul, ezért 2 mm-es szármaróhoz adjon meg kisebb marási szélességet. Az a síkmarás, amely csak egy sorból áll, nem veszi figyelembe a marási szélességet.

**Amit a sík homlokrész nem ér el.** A sarokrádiuszos maró vagy az elhelyezési szöggel rendelkező maró anyagot hagy a Cut Z fölött ott, ahová a sík homlokrésze nem ér el: fal mentén, a sík homlokrésznél szélesebb, egy sorból megmunkált lap élei mentén, valamint az áthidalt furat mellett. A művelet ekkor befejezetlennek mutatkozik, és a megjegyzése megadja a méretet: egy sáv szélességét, egy sarokgerinc magasságát és szélességét, illetve a furatok melletti területet. A sík végű szármaró nem hagy ilyen gerincet.

**Gyakori elutasítások:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (a marási szélesség olyan sávokat hagy, amelyeket a szerszám nem ér el); "staged facing needs a positive stepdown" (a lépcsőzetes síkmaráshoz pozitív fogásmélység kell); "Top Z (first cut level) is below Cut Z" (a Top Z, az első fogás szintje, a Cut Z alatt van); "clearance plane not above the first cut level" (a biztonsági távolság síkja nincs az első fogás szintje fölött); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (a síkmarás nem végezhető el a Cut Z szintig a védett elemek elkerülésével).

<a id="2d-contour"></a>

## 2D kontúr

<!-- catalog:examples:start -->
**Példák**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Felülnézet: egyetlen, eltolással kapott profil követése egy fal mentén.](../../../operation-paths.svg#Contour)

**Mire való:** egyetlen, belső vagy külső fal, több szinten követve: profilok, dudorok és furatok. Akkor válassza zseb helyett, ha csak a falat kell forgácsolni.

**Kijelölések:** lapok vagy zárt élláncok a falhoz; nyitott lánc nyitott határolásként adható hozzá.

**A kontúr (Contour) oldal.** A 2D Contour egyoszlopos oldallal rendelkezik, nem fülekkel. A felül lévő állapotsáv egyetlen állapotszót mutat: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** vagy **Blocked**. Alatta hat összecsukható csoport tartalmazza a beállításokat: **Tool and cutting data** (szerszám és forgácsolási adatok), **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** és **Accuracy and output**. Az összecsukott csoport egysoros összefoglalót mutat az értékeiről, a hibás csoport pedig figyelmeztető jelet. Minden magasságsor (**Clearance** – biztonsági távolság, **Retract** – visszahúzás, **Top**, **Bottom**) maga alatt a felfogás nullponteltolásában értett Z értékként mutatja az eredményét; ahol nem adható meg nullponteltolás szerinti Z (elforgatott, átfordított vagy az orsóban lévő alkatrészhez kötött MKR), ott a globális Z értéket mutatja, és megindokolja. A **Generate**, **Apply** és **Close** az oldal alján található; a **Rename**, **Clear toolpath**, **Discard edits** és **Delete operation** a további lehetőségek menüjében.

A **Finish in this operation** (a Passes csoportban) a nagyoló fogás után simító sorozatot forgácsol. Kikapcsolva a műveletnek nincs simítási bejegyzése. Bekapcsolva a következő értékekkel indul: **Finish allowance** (`A`) 0.25 mm (az a sugárirányú anyag, amelyet a simítás fogásai a **Stock to leave** `S` fölött választanak le), **Finishing passes** (`N`) 1 (1 és 64 között), valamint **Spring passes** 0 (0 és 4 között).

- **Sugárirányú sávok:** a nagyoló sáv `S + A` értéknél forgácsol, minden `i` simító fogás (`1..=N`) `S + A * ((N - i) / N)` értéknél, így az utolsó simító fogás `S` értékre érkezik, és minden kiszikráztató fogás ezt a végső falpályát ismétli `S` értéknél. A végső **Stock to leave** (`S`) a falon és a fenéken marad. Például `S = 0` mm, `A = 0.30` mm, `N = 2` és `1` kiszikráztató fogás esetén a sávráhagyások: `0.30, 0.15, 0, 0` mm: a nagyoló sáv `0.30` mm-t hagy, az 1. simító fogás `0.15` mm-t hagy, a 2. simító fogás `0` mm-ig (`S`) forgácsol, a kiszikráztató fogás pedig megismétli ezt a `0` mm-es falpályát. `S = 0.10` mm és azonos `A`, `N` és kiszikráztató fogás mellett minden sáv `0.10` mm-rel nagyobb (`0.40, 0.25, 0.10, 0.10`), és `0.10` mm ráhagyás marad; a `A` simítási ráhagyás a nagyoló sáv és `S` közötti anyag, nem a végső ráhagyás.
- **Simító előtolás:** az **Override finish feed** (a Tool csoportban) bekapcsoláskor az aktuális **Feed** értéket átmásolja a **Finish feed** mezőbe, majd azt a **Feed** későbbi módosításaitól függetlenül megtartja; a jelölés törlésekor a simítás fogásai és a kiszikráztató fogások ismét a **Feed** értékét öröklik. A felülírás a műveletben marad, amíg a simító sorozat ki van kapcsolva.
- **Rávezetések, visszahúzások és elutasítások:** minden sáv újra felhasználja a művelet rávezetési és elvezetési beállításait, és a sugárirányú sávok között a biztonsági távolság síkjára történik a visszahúzás. A szerszámsugár-korrekció (G41/G42) meglévő korlátozásai érvényesek, és ha egy későbbi sávban nem lehet tisztán fogást venni, a CamCraft a műveletet megnevezve elutasítja.
- **Mikor használjon külön műveletet:** használjon külön nagyoló és simító műveletet, ha a simítás más szerszámot vagy más belépési stratégiát igényel, a zsebkimunkáláshoz pedig használjon külön **2D Pocket (zseb)** simító fogást ahelyett, hogy a zsebet kimunkáló pályát ismételné. Az Apply ugyanazon a visszavonható módosításon keresztül küldi el az értékeket, mint az MCP, és a hibás értéket a CamCraft megnevezve utasítja el.

Elhelyezett DXF-profilnál minden nyitott vázlatlánchoz **Centerline**, **Left** vagy **Right** választható a **Per-chain overrides** alatt. A Left és a Right a szerszám középpontját a lánctól egy marósugár plusz **Stock to leave** távolságra helyezi. A lánc irányát az importálási sorrendben első, hozzá tartozó primitív határozza meg. A közvetlen elemek megelőzik a kibontott INSERT elemeket; egy blokk saját elemei megelőzik a beágyazott INSERT elemeket. A tükrözés e választás előtt lép érvénybe. Vegyes primitívirányok esetén nincs egyetlen rajzolt irány, ezért ellenőrizze a jelzett végpontokat és az előnézetet. A Left és a Right ezt az irányt a **Reverse** alkalmazása után használja; a művelet egyenirányú marási beállításának módosítása a forgácsolási irányt változtatja meg, nem a kiválasztott fizikai oldalt. A Centerline megtartja a láncon való eddigi haladást. A kifejezetten megadott Left/Right választás az adott láncnál elsőbbséget élvez a művelet Side beállításával szemben. A zárt vázlatláncok megtartják az Auto, Inside és Outside választási lehetőségeiket.

A geometria újbóli kijelölése vagy a forrás módosítása eltávolítja az örökölt Left/Right választásokat azoknál a láncoknál, amelyek már nincsenek kijelölve; az Undo a forrást és a hozzá tartozó választásokat együtt állítja vissza. A régi, inaktív Inside/Outside vagy Reverse soroknak nincs hatásuk. A kifejezetten megadott Left/Right sornak egy kijelölt nyitott láncot kell megneveznie; ellenkező esetben a CamCraft megnevezve elutasítja, a projekt megnyitása után is. Ha a kijelölt profil nem olvasható, a CamCraft megtartja a hozzá tartozó választásokat, és jelzi az olvasási hibát, ahelyett hogy csendben törölné őket.

Az MCP ugyanezt a beállítást használja a `set_operation_geometry` hívásban: a `sketch_chain` kijelölés tartalmazhatja a `"side":"left"` vagy a `"side":"right"` értéket, opcionálisan a `"reverse":true` értékkel. Nyitott középvonalhoz hagyja el a `side` mezőt, vagy adjon meg `null` értéket. Nyitott vázlatlánc esetén a `list_features` a `drawn_start` és a `drawn_end` értéket globális koordinátákban adja vissza. A Left/Right értéket a `drawn_start` pontból a `drawn_end` pont felé nézve válassza ki, majd alkalmazza a Reverse beállítást. Zárt láncnál mindkét mező értéke null. A régebbi `start` és `end` mező megtartja kanonikus sorrendjét a meglévő kliensek és a beállítás nélküli középvonal változatlan bejárása érdekében; ezek nem a rajzolás irányát adják meg. A nyitott láncon megadott Inside/Outside és a zárt láncon megadott Left/Right értéket a CamCraft a láncot megnevezve utasítja el. Ezek a lánconkénti választások nem módosítják a **Boundaries** anyagoldal-beállításait, és nem vonatkoznak a 2D Chamfer (letörés) műveletre.

Azt az oldalválasztásos vázlatláncot, amely önmagát érinti, önmagán visszafut, vagy amelynek az eltolása visszahajlik, a CamCraft a láncot megnevezve utasítja el. Fő bejárásának, bemerülésének, rávezetéseinek, elvezetéseinek és ezek meghosszabbításainak forgácsolási mélységben legalább a marósugár plusz **Stock to leave** távolságra kell maradniuk a kijelölt zárt falaktól és az oldalválasztásos nyitott falaktól. A súrolási tűrés a 0.01 mm és az eltolás fele közül a kisebb; a tényleges érintkezés továbbra is elutasítást okoz. Az a rávezetés vagy elvezetés, amely keresztezi ugyanannak a falnak egy másik szakaszát, még a csak előgyártmányt tartalmazó munkákban is elutasításra kerül. A zárt láncok pályáit a CamCraft az oldalválasztásos nyitott falakkal szemben is ellenőrzi, beleértve azok forrás szerinti felső magasságát is, ha azt a fogás átveszi. Az elutasítás megnevezi a falat és a forgácsolt láncot, vagy jelzi, hogy csoportról van szó, ha egy fogás több zárt hurkot forgácsol. A beállítás nélküli nyitott középvonalak nem falak, és megtartják a kért mozgásukat, de a végső fogásaiknak is el kell kerülniük az ugyanabban a műveletben lévő oldalválasztásos falat. Szándékos keresztezéshez használjon külön középvonalas műveletet. Ha nincs oldalválasztásos nyitott lánc, a meglévő viselkedés nem változik. A beállítás nélküli középvonalak a meglévő elutasítási üzeneteiket is megtartják. Ennél a bejárásnál a tartófülek és a forrás kezdő-/kilépőpontjának kijelölése is elutasításra kerül. A nyitott láncokra vonatkozó meglévő vezérlő-/kopáskorrekciós ellenőrzések továbbra is érvényesek; a rávezetések, elvezetések, mélységszintek, belépések és átkötések megtartják meglévő viselkedésüket. Posztprocesszálás előtt ellenőrizze az előnézetet és a generált pályát.

Ezek a kiegészítő falellenőrzések húrközelítést használnak, nem pontos görbetávolságot. A CL-ívek 0.001 mm húrmagasságot kérnek; a DXF-láncok mintavételezése a művelet tűrésétől függően 0.0001-0.0005 mm-t kér. Minden mintavételező legfeljebb 1024 szakaszra bont egy ívet. Ha a kért hibahatárok teljesülnek, a tényleges biztonsági távolság a megengedett súroláson felül még körülbelül 0.0015 mm-rel kisebb lehet a mintavételezett eredménynél. Nagyon nagy ívnél a mintavételező korlátai miatt a húrok pontatlanabbak lehetnek. Az ellenőrzés ekkor nagyobb biztonsági távolságot követel meg, így ez a határ továbbra is érvényes. A függőleges (XZ vagy YZ) belépő ívet a program közvetlenül az anyag fölött, a saját húrhibájának kétszeresén belül elutasíthatja. Ha egy oldalmegadásos nyitott lánc húrjai túlságosan eltérnek ahhoz, hogy a saját bejárását ellenőrizni lehessen, a program a láncot megnevezve elutasítja. Bontsa a görbét rövidebb ívekre. A zárt láncot pusztán emiatt nem utasítja el, csak akkor, ha egy oldalmegadásos fogás a közelébe ér.

Ha a forrás műszaki rajzban megváltozik az importált geometria, a rétegek vagy a rajzolási sorrend, a Left/Right láncot tartalmazó művelet elavulttá válik. Ez vonatkozik a ki nem választott láncokra és az olyan módosításokra is, amelyek minden láncazonosítót megtartanak. Generálja újra a műveletet.

**Do not touch** esetén az előnézet továbbra is a névleges bejárást mutatja. A védett elemeket azért olvassa be, hogy a generálás döntésével egyezzen; a Generate azt a forgácsolópályát ellenőrzi, amely a védett területek általi levágás után megmarad. Döntött nullponteltolású felfogásban az előnézet olyan bejárást is mutathat, amelyet a Generate elutasít.

| Csoport | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Oldal | Auto (Inside, Outside); az Auto a kiválasztott gyűrűk alapján Inside értékre is feloldódhat, és ezt jelzi |
| Magasságok | Visszahúzás (a fogások között) | előgyártmány teteje + 10 |
| Magasságok | Fogásmélység | 5 |
| Magasságok | Fenékráhagyás | 0 |
| Fogások | Ráhagyás | 0 |
| Fogások | Tartófülek száma / szélessége / magassága | 0 / 5 / 1 |
| Ráállás / leállás | Ráállás/leállás | Linear, hossz: 8 (None, Arc, Tangential, Perpendicular) |
| Ráállás / leállás | Belépés | Bemerülés, csavarvonal sugara: 1 |
| Pontosság és kimenet | Tűrés | 0.01 |

A tartófül nem lehet magasabb a fogásnál. Bekapcsolt tartófülek esetén a program a fogásmélységnél (Top Z mínusz Bottom Z) nagyobb tartófül-magasságot megnevezve elutasítja, például "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (a tartófül magassága nagyobb a fogásmélységnél, azaz a felső mínusz alsó értéknél), így a tartófül feletti átemelés soha nem emelkedhet a biztonsági távolság síkja fölé.

**A tartófülek pozíciója.** Alapértelmezés szerint a tartófülek egyenletesen oszlanak el minden zárt gyűrű mentén. Ha minden tartófület oda szeretne tenni, ahol a munka megkívánja, adja meg a pozícióját modellbeli X/Y pontként: MCP-ben az `edit_operation` paranccsal, a következővel: `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (a darabszámnak meg kell egyeznie a pozíciók számával); a projektfájl ezeket a `picks.tabs` alatt tárolja, és az ilyen fájl 104-es verzióként mentődik, hogy egy régebbi CamCraft inkább elutasítsa, mintsem egyenletesen ossza el a tartófüleket. A Contour oldal egyelőre csak a tartófülek számát mutatja. Minden pozíció a hozzá legközelebbi zárt gyűrűhöz tartozik – a falon vagy mellette válasszon pontot, a marópályától legfeljebb másfél szerszámátmérő és a ráhagyás összegének megfelelő távolságon belül –, és egy tartófül középpontja oda kerül. Minden olyan gyűrűhöz, amelyre a darabszám alapján tartófül kerülne – minden, a tartófül teteje alatt megmunkált gyűrűhöz, teljes modellre készülő kontúrnál pedig minden mélységi sáv gyűrűihez –, legalább egy pozíció szükséges: a pozíció nélküli gyűrű leválaszthatná az alkatrészét, ezért a program a kontúrt elutasítja, és az elutasításban megadott hely ezt a gyűrűt jelöli. Csak az a gyűrű marad teljes egészében állva a tartófül teteje alatt, amelyen egyetlen tartófül sem fér el, ugyanúgy, mint a darabszám megadásakor. Az elutasítás a tartófület a listában szereplő sorszámával nevezi meg. A tartófülre ugyanaz a szabály érvényes, mint a darabszám alapján elhelyezettre: a tartófül teteje alatt a szélességének és a szerszámátmérőnek az összege marad megmunkálatlanul, szélesebb sáv ott, ahol egy sarok vagy egy ráállás miatt ez a szélesség megtartásához szükséges, de a tartófület soha nem helyezi át. Az olyan pozíciót, amelyen a szabály nem tartható be, a program megnevezve elutasítja, és semmit sem vág: minden gyűrűn kívül eső pont, két egymást átfedő vagy egybeolvadó tartófül, a gyűrűjénél hosszabb tartófül, a tartófül teteje alatt nem megmunkált gyűrű, olyan tartófül, amelybe egy másik fogás belevág. Egyelőre nem használhatók megadott pozíciók, és a program elutasítja őket, ha a műveletben kezdőpont is meg van adva, továbbá döntött (3+2) kontúrnál, DXF-vázlat forrásnál, nyitott szakaszoknál és **Do not touch** elemeknél; a pozíciók nézetablakban való kiválasztása és a Contour oldalon megjelenő lista a következő fejlesztési lépésben érkezik.

**Side Auto kiválasztott gyűrűn:** az alkatrészt a gyűrű saját szintjén vizsgálja. A kiválasztott elemek magasságtartományának teteje alatt és alja fölött közvetlenül néz meg egy-egy szintet, és azt vizsgálja, melyik oldalon van anyag. Egy nem átmenő furat peremén ezért belülről veszi a fogást, noha a furat feneke felülnézetben kitölti az alkatrész körvonalát. Ha a két szint eredménye eltér, vagy mindkét oldalon van anyag, az Auto megnevezve elutasítja: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside" (a Side Auto nem tudja megállapítani, hogy a kiválasztott gyűrű melyik oldalán van az anyag – állítsa a Side értékét Inside vagy Outside értékre). Ekkor állítsa be saját maga a Side értékét. Ha egyik szinten sincs anyag egyik oldalon sem (lemezalkatrész), az alkatrész körvonala dönt.

Azt a kiválasztott gyűrűt, amelynek a választott oldala minden szinten az alkatrészbe esik, a program szintén elutasítja, ahelyett hogy csak a felső síkot járná be üresjáratban. Például Outside egy furat falán: az üzenet megnevezi a gyűrűt, az alkatrész tetejét és a javítás módját: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment" (a kiválasztott gyűrű az alkatrész teteje alatt egyetlen szinten sem éri el a falát: a gyűrűn kívül haladó maró az alkatrész anyagában áll – ha a gyűrű furatot határol, állítsa a Side értékét Inside értékre, különben ellenőrizze a szerszám határolását). A teljes modellre készülő Contour nem változik. Ahol a teljes modellre készülő Contour két körvonal söprési sávja között előgyártmány-anyagot hagy állva, egy megjegyzés megnevezi a helyet és a magasságot ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off" (teljes modell kontúr: két körvonal söprési sávja között előgyártmány-anyag marad – a kontúr nem távolítja el, és az ott lévő vékony fal letörhet)). A szerszámpálya ugyanaz; ezt az anyagot egy zseb művelettel távolítsa el, vagy ellenőrizze, hogy a fal állva tud-e maradni.

Az alkatrészen kiválasztott nyitott szakasz az anyagmentes oldalán vesz fogást, a szerszámsugár és a ráhagyás összegével eltolva. Ha a szakaszt az előgyártmányon választotta ki, az eltolás irányát a **Side** határozza meg: az Inside az előgyártmány felé, az Outside attól elfelé visz. Az Auto az alkatrésztől elfelé visz; ehhez olyan alkatrész kell, amelynél minden szinten egyértelmű, hogy melyik oldalon van. A nem egyértelmű oldalt a program elutasítja. Posztolás előtt ellenőrizze a generált pályát. A CamCraft elutasítja az olyan nyitott szakaszt, amelynek az anyagmentes oldala változik, vagy amelynek az eltolása belevág a megtartandó alkatrészbe. Ha egy alkatrész-forrású szakasz mellett nincs alkatrészanyag, a bejárás a középvonalon marad, és ezt a pályamegjegyzések jelzik.

A **Passes** lapon kapcsolja be az **Arc turns at corners** beállítást az anyagmentes tér felé forduló sarkok lekerekítéséhez. Az alkatrész felé forduló sarkok élesek maradnak, és a pályamegjegyzések megjelölik őket. Az **Arc radius = tool radius** az automatikus beállítás. Az **Arc radius** megadásához törölje a jelölését.

A belső **Ramp** belépés a belépési szögben süllyed a ráállás és a gyűrű mentén. A be nem állított belépési szög 3 fokot jelent, az átkötési szögtől függetlenül. Ha ehhez a rámpához túl kevés a hely, a pálya jelzi a helyettesítést, és a bemerülési előtolást használja. Olvassa el a generált belépési megjegyzéseket.

Külső kontúron a **Ramp** szintén a ráállás és a gyűrű mentén süllyed le minden szintre. A **Helix** ugyanazt a rámpát használja, nem csavarvonalas körpályát; a helyettesítést egy pályamegjegyzés egyszer elmagyarázza. Az alapértelmezett **Plunge** nem változik. Ahol a szinten tartófülek állnak, vagy a ráállás és a gyűrű túl rövid a rámpaszöghöz, a pálya helyette súroló bemerülést alkalmaz a ráállásnál, és megnevezi az okot. Ellenőrizze ezeket a megjegyzéseket és a generált süllyedést. Ez nem garantál rámpát az azonos mélységben lévő gyűrűk mindegyike között.

Külső kontúron az **Arc** belépés a fal mellett ereszkedik le, egy olyan íven, amely az első fogás irányában végződik. A gyorsmenet az előgyártmány teteje fölötti **Plunge height** magasságban áll meg (alapértelmezés szerint 2 mm), ahogy a többi belépésnél is. A szerszám ezután bemerülési előtolással ereszkedik le az ív kezdőpontjáig. A teljes ív a forgácsoló előtolással fut, a meredek első szakaszát is beleértve. Az ív lassításához állítsa be a következőt: **Entry feeds > Ramp / helix / arc feed**.

A görbült vagy íves ráállás mentén futó rámpa a ráállás anyagmentes terén belül marad, ha a süllyedés ott elfér, és csak akkor fut a gyűrűn, ha a ráállás üres vagy túl rövid. A rámpa íves szakaszai a művelet tűrésével csavarvonalas ívekként íródnak ki, nem sok rövid egyenes húrként; a rámpaszög mindkét esetben megmarad. Ez váltja fel a korábbi rámpát, amely továbbfutott a falra.

Vezérlő- vagy kopáskorrekcióval (**In control (G41/G42)** vagy **Wear (G41/G42)** az **Accuracy and output > Cutter compensation > Compensation** alatt) a Ramp és Helix belépéseket (**Entry > Type**), illetve szintátmeneteket (**Linking > Level to level**) a program megnevezve elutasítja (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Mivel a rámpa a G41/G42 bekapcsolása előtt süllyed a ráállás és a gyűrű mentén, a vezérlő marósugár- vagy kopásregisztere nem érvényes erre a süllyedésre, és az fogást vehetne a kész falból. Használjon **Plunge** vagy **Arc** belépést és átmenetet, vagy váltson **In computer** korrekcióra; ne szüntesse meg a korrekció ellenőrzését azért, hogy pályát kapjon.

**Vezérlő- és kopáskorrekció nyitott kontúron.** Az **In control** és a **Wear** olyan nyitott kontúron is működik, amelynek ismert az anyag felőli oldala: Left vagy Right értékre állított vázlatláncon, Inside vagy Outside tartalmazású nyitott határoláson, valamint egy alkatrészen kiválasztott olyan nyitott élsorozaton, amely mellett anyag van. A nyitott középvonalnak nincs fala, amelyhez képest az eltolás elvégezhető lenne, ezért a program továbbra is elutasítja, és megnevezi: ilyen a be nem állított vázlatlánc, a saját középvonalán vett nyitott határolás (containment On), vagy az az élsorozat, amely mellett nincs alkatrészanyag. Ezekhez válassza az **In computer** lehetőséget. A G41/G42 befelé menet lép működésbe, a G40 pedig kifelé menet kapcsolja ki, ezért a rá- és leállásoknak hely kell: egy Perpendicular vagy Linear rá-/leállás legyen legalább szerszámsugárnyi hosszú, Arc vagy Tangential rá-/leállásnál pedig egy **Before lead-in** és egy **After lead-out** hosszabbítás (**Lead in / Lead out > Extensions**) szükséges, mindegyik legalább szerszámsugárnyi. A Linear rá-/leállás az anyagon kívül, a levegőben nyúlik túl a nyitott végeken, így egy keskeny nyitott horonyba továbbra is párhuzamos sávokon lehet be- és kilépni. A tartófülek, a sarok-átmenetek, a **Overlap past the start**, a lent maradó összekötő mozgások, a Ramp és Helix bemenetek és a billentett (3+2) felfogások vezérlő- vagy kopáskorrekció mellett továbbra is elutasításra kerülnek, ahogyan a **Do not touch** miatti pályavágás, valamint a vezérlős módban a maró számára túl szűk belső sarok vagy ív is.

<div class="guide-pair">

![2D kontúr-szerszámpálya ráállás nélkül, közvetlenül a munkadarab sarkára bemerülve](../../../images/guide/op-2d-lead-before.png) *Előtte: None értékre állított Lead esetén a bemerülés közvetlenül a kontúrra történik.*

![2D kontúr-szerszámpálya hat milliméteres íves ráállással, amely érintőlegesen ívelve fut a falba](../../../images/guide/op-2d-lead-after.png) *Utána: az íves ráállás az előgyártmánytól szabad területről, érintőlegesen lép be.*

</div>

**Gyakori elutasítások:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (a furat keskenyebb a szerszámnál – állítsa a Side értékét Outside-ra, vagy válasszon kisebb szerszámot); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (a rés nem forgácsolható ki, mert keskenyebb a szerszám átmérőjénél, így ott nem lehet fogást venni); "a Contour's open boundary must be an open chain" (a kontúr nyitott határolásának nyitott láncnak kell lennie); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (ez a korrekció nem használható az adott bemenettel vagy szintváltással).

A 2D Contour kontúrművelet fogad **Do not touch** lapokat és éleket (Geometry csoport, **Boundaries**). A teljes szerszám távol marad tőlük a fogásoknál, a rá- és leállásoknál, az összekötő mozgásoknál és a bemerüléseknél. Azt a fogást, amely nem tud távol maradni, a program megnevezve elutasítja.

**Simítási sorozat.** Bekapcsolt **Finish in this operation** (Passes csoport) esetén a Contour kontúrművelet simítási sorozatot forgácsol a kiválasztott zárt gyűrűkön, a kiválasztott nyitott élsorozatokon, valamint a teljes modell és az előgyártmány forrásokon. A nagyoló sáv a ráhagyás plusz a **Finish allowance** értékén forgácsol. A simító fogások ezután egyenlő lépésekben közelítenek a ráhagyásig, és minden rugózási (spring) fogás a ráhagyáson forgácsol. A fenék minden sávban a ráhagyáson marad. A nagyoló sáv **Feed** értékkel forgácsol; a simító és a rugózási sávok **Finish feed** értékkel, illetve felülírás hiányában Feed értékkel, a rá- és leállási előtolások pedig a saját sávjuk előtolását követik. A program minden sávot újonnan tervez meg, saját rá- és leállásokkal és mélységi szintekkel, a szerszám pedig a sávok között a biztonsági távolság síkjára emelkedik. Egy radiális sáv teljesen elkészül, annak minden gyűrűjével, élsorozatával és mélységi szintjével, mielőtt a következő sáv elkezdődne. Ha egy sáv nem forgácsolható ki, a program a műveletet megnevezve elutasítja, a sáv és annak faltól mért távolsága megadásával, például `rough band 1 of 2 at 6.0000 mm from the wall`.

Egy kiválasztási lista zárt gyűrűket és nyitott élsorozatokat együtt is tartalmazhat. Ekkor minden radiális sáv először a gyűrűit, utánuk az élsorozatait forgácsolja, a szerszám pedig a kettő között a biztonsági távolság síkjára emelkedik. A tartófüleket, a **Do not touch** elemeket, a vezérlő (Control) vagy kopás (Wear) szerinti korrekciót, a 3+2 billentést és a DXF vázlatforrást a program a sorozattal együtt megnevezve elutasítja, és nem forgácsolja ki egyetlen fogásként.

**Kezdőpont nyitott élsorozaton.** Az alkatrész vagy az előgyártmány nyitott élsorozatán kiválasztott kezdőpontot a program az élsorozatnak azon a végén veszi figyelembe, ahol a fogás kezdődik. A pont az élsorozat pontja, nem a szerszámpályáé. A másik végen, az élsorozat mentén, vagy olyan kezdőponton végzett kiválasztást, amely két véghez is tartozhatna, a program megnevezve elutasítja, és az elutasítás megnevezi a kiválasztandó véget.

**A nem olvasható alkatrészeket a program elutasítja.** A Contour kontúrművelet többé nem jelez fogást, sem azt, hogy "the part is solid below it" (az alkatrész alatta tömör), ha az alkatrész valamelyik mélységi metszete nem olvasható. A teljes modellre, alkatrészre, elkerülésre és kiválasztásra épülő pályákat a program megnevezve elutasítja azzal, hogy a metszet nem olvasható (például nyitott vagy nem sokaságszerű héj esetén). A normalizálás után üressé váló külső körvonalat a program többé nem tekinti szabadnak. Javítsa ki vagy importálja újra a modellt, majd generáljon újra.

**Középen nem forgácsoló szerszámok.** A középen nem forgácsoló szerszám ráállásnál vagy szintről szintre csak ott merül be, ahol a teljes tárcsája nem érinti a megadott felfogási előgyártmányt. A CamCraft ezt az előgyártmánynak a biztonság javára becsült lefedésével szemben igazolja, amelyet az előgyártmány rácshálójának hibájával növel meg (körrúd esetén ez a rácsháló húrjai közötti valódi kört is magában foglalja). Megadott előgyártmány nélkül, vagy ha a tárcsa átfedi a lefedést, a program a bemerülést megnevezve elutasítja, és ugyanígy az olyan előgyártmányt is, amelynek a rácsháló-pontossága ismeretlen.

**Az előtolás kezdőmagassága.** A Lead in / Lead out (ráállás / leállás) lapon lévő **Feed start** csoportot, ahol a bemerülés gyorsmenetről előtolásra vált, csak a 2D Contour kontúrművelet és a 2D Pocket zsebművelet olvassa. Minden más művelettípus a megadott magasságot megnevezve elutasítja (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). Az **Auto** minden típusnál továbbra is elfogadott. Az a projekt, amelyet egy korábbi kiadás más típusnál megadott magassággal mentett el, úgy nyílik meg, hogy a magasság Auto értékként olvasódik be, és a műveletet megnevező betöltési megjegyzés jelenik meg.

## 2D Pocket (zseb)

<!-- catalog:examples:start -->
**Példák**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Felülnézet a zseb belsejét kitakarító fogásokról.](../../../operation-paths.svg#Pocket)

**Mire való:** egy zárt terület belsejének kitakarítása a fenékig úgy, hogy a szigetek állva maradnak. A Model oldalon lévő **Detect pockets / slots** megkeresi a zsebeket, és soronként egyet hoz létre.

**Kiválasztás:** egy fenéklap vagy egy zárt éllánc; befoglaló vagy kizáró határolásként a nyitott láncot a program elutasítja.

DXF profilon zárt láncokat vagy a profil egy rétegét válassza ki. Az ugyanazon profil másik kiválasztott láncán belül lévő lánc sziget. Különböző profilok láncai soha nem képeznek szigetet egymásban. Ha az egyik profil kiválasztott hurka egy másik profil szigetét veszi körül, azt a szigetet is kitakarítja. A nyitott és a részben átfedő láncokat a program már a kiválasztáskor megnevezve elutasítja. A DXF láncokon lévő zseb nem fogad billentést. Törölje a billentést. A magasságokat az előgyártmányból állítsa be, mert a DXF profilnak nincsenek modellmagasságai. A 2D Adaptive és a 2D Offset eltolásos művelet ugyanezeket a kiválasztásokat fogadja.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Fogások | Stratégia | Auto (Zigzag, Waterline, Offset rings (eltolásgyűrűk)); az Auto kerek körvonalnál a Waterline, egyébként a Zigzag stratégiát választja |
| Fogások | Marási szélesség | 3 |
| Fogások | Ráhagyás | 0 |
| Fogások | Optimal load (a D %-a) | kb. 14.6 (az Offset rings eltolásgyűrűs stratégia használja) |
| Fogások | A fogás kezdete | Auto (Inside, Outside); a Waterline és az Offset rings eltolásgyűrűs stratégia használja |
| Magasságok | Fogásmélység | 5 |
| Magasságok | Fenékráhagyás | 0 |
| Ráállás / leállás | Belépés | Helix, sugár 1 (Plunge (bemerülés), Ramp, Arc) |

**A posztoláshoz túl kicsi lépés.** A fogások osztásának (az oldallépésnek, vagy az **Optimal load** által adott lépésnek) legalább 0.001 mm-nek kell lennie, ez a legkisebb lépés, amelyet egy posztolt koordináta ki tud fejezni. Kisebb lépés olyan mozgásokat posztolna, amelyek ugyanarra a szóra kerekednek, ezért a program még bármilyen geometria felépítése előtt megnevezve elutasítja ("stepover ... mm is below the 0.001 mm posting lattice", vagy "optimal-load step ...").

**Ramp megadott rámpaszög nélkül.** A megadott rámpaszög nélküli **Ramp** bemenet 3 fokban süllyed az első fogás mentén, ennél meredekebben soha. Ahol ez a rámpa nem fér el, csavarvonal lép a helyére, és a pályához fűzött megjegyzés megnevezi. Ahol csavarvonal sem fér el, a program a műveletet megnevezve elutasítja ("entry refused: no ramp at the default ramp angle and no helix fits"); próbáljon kisebb csavarvonal-sugarat vagy másik bemenetet. A bemenet a rámpa helyett soha nem végez bemerülést a tömör előgyártmányba.

![Kiválasztott 2D zsebművelet a Passes paraméterpanellel és a többszintű zseb-szerszámpályával a nézetablakban](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![2D cikcakk zseb-szerszámpálya széles, négy egész öt tized milliméteres oldallépéssel, ritka fogásosztást hagyva](../../../images/guide/op-2d-stepover-before.png) *Előtte: a szélesebb oldallépés (4.5 mm) egymástól távolabb helyezi a fogásokat.*

![2D cikcakk zseb-szerszámpálya finom, egy egész nyolc tized milliméteres oldallépéssel, sűrű fogásokkal a fenéken](../../../images/guide/op-2d-stepover-after.png) *Utána: a kisebb oldallépés (1.8 mm) sűrűn egymás mellé helyezi a fogásokat a fenéken.*

</div>

<div class="guide-pair">

![2D zseb waterline szerszámpálya közvetlen, függőleges bemerülő bemenettel egyenesen a zseb fenekébe](../../../images/guide/op-2d-entry-before.png) *Előtte: a Plunge bemenet egyenesen a Z mentén merül be.*

![2D zseb waterline szerszámpálya csavarvonalas spirál bemenettel, amely fokozatosan süllyed a zseb minden mélységi szintjére](../../../images/guide/op-2d-entry-after.png) *Utána: a Helix bemenet a programozott sugár mentén spirálisan süllyed le.*

</div>

A **Pass starts at** (Passes lap) azt állítja be, hogy a gyűrűk minden szintje hol kezdődjön. Ez ugyanaz a beállítás, mint a 2D Offset eltolásos műveletnél:

- Az **Auto** a gyűrűket a terület közepétől kifelé forgácsolja. Ha a területen sziget van, és a külső éle körös-körül az előgyártmányon kívül esik, az Auto a külső élnél kezd, ahogyan az **Outside** is. Ekkor az átmenő fogás nem választja le a sziget és az előgyártmány széle közötti előgyártmánycsíkot.
- Az **Outside** a terület külső élénél kezd, és befelé halad. Outside tartalmazás esetén a külső él az előgyártmány széle.
- Az **Inside** a sziget vagy az alkatrész falánál kezd, és kifelé halad.

Gyűrűsorrendje csak a gyűrűs stratégiáknak (Waterline, Offset rings) van. Egy alkatrész körüli gyűrűs fogásoknál az a gyűrűk közötti átkötés, amely nem maradhat mélységben, a **Between passes** síkra emel ki (**Lead in / Lead out > Linking > Between passes**): a **Clearance plane** a biztonsági távolság magasságára emel, a **Retract plane** vagy a **Keep down** pedig a visszahúzási síkra, és a sík neve szerepel az összevont kiemelési megjegyzésben. Ha a **Helix**, **Ramp** vagy **Plunge** beállítást **Inside** vagy **Outside** mellett választja Waterline vagy Offset rings esetén, az a fogásvétel megmarad, és egy tájékoztató figyelmeztetés (`entry_not_recommended`) jelenik meg, amely az **Arc** beállítást javasolja. A Zigzag sorok és a maradékmegmunkálás megtartják a saját sorrendjüket és a korábbi átkötéseiket. Ha ezeknél Inside vagy Outside van beállítva, a pálya megjegyzései jelzik, hogy a program ezt a beállítást nem használja.

A **Do not touch** a 2D Pocket műveletre is érvényes, a maradékmegmunkálást is beleértve. A **Geometry > Boundary > Boundaries** helyen válassza a **Pick protected** lehetőséget, és jelöljön ki modellfelületeket vagy élláncokat. Válassza a **Done** gombot, adja meg a **Clearance** értékét, majd nyomja meg az **Apply** gombot. A tiltott zóna a fogásoknál, a fogásvételeknél, a mélységben maradó átkötéseknél, a gyorsmeneti átkötéseknél és a biztonsági távolságra való végső kiemelésnél védi a forgácsolóéleket, a szárat és a szerszámtartót. A biztonsági távolság további térközt ad a **Stock to leave** értékéhez. Azt a fogást, amelynek nincs biztonságos helye, a program elutasítja, és az üzenetben megnevezi; ellenőrizze a védett elemek körül megmaradt előgyártmány-anyagot. A `set_operation_do_not_touch` MCP-eszköz ugyanezt a védelmet állítja be.

Az a tervezett sarokkiengedés, amelyet egyetlen fogás sem tud elérni, nem elvégzett fogás. A művelet megjegyzései azonosítják a határolás sarkát: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Minden kimaradt sarok egyszer szerepel, akkor is, ha több szintet érint. Az anyag abban a sarokban megmarad. Vizsgálja meg a pályát, és szükség szerint módosítsa a szerszámot, a határolást vagy a kiengedés beállítását; a posztprocesszálás előtt generálja újra, és ellenőrizze.

**Entry positions (pre-drilled)** (Lead in / Lead out, azaz ráállás / leállás fül): a kapcsoló súgószövege szerint a szerszám egyenes bemerüléssel halad le egy előfúrt furatban, amelyet ugyanennek a felfogásnak egy korábbi fúróművelete készített, ha a furat az adott szintig elegendő helyet ad a szerszámnak; a többi szinten a kapcsoló felett beállított Entry módszer marad érvényben.

**Szerkesztéskori figyelmeztetés a szerszám beférésére:** ha egy 2D Pocket szerszámának nincs helye azon a pontos tartományon belül, amelyet a Generate megmunkál (a szerszámsugár és a **Stock to leave** levonása után), a CamCraft már szerkesztéskor figyelmeztet, és nem vár a generáláskori elutasításig. Ugyanez a tanács megjelenik az alkalmazásban a művelet **Geometry** fülén, valamint legfelső szintű `warning` mezőként az MCP `add_operation`, `edit_operation`, `set_tool` és `set_operation_area` válaszaiban (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). A szerkesztés ettől még sikeres, és visszavonható marad. Nem jelenik meg figyelmeztetés, ha a szerszám befér (például **Outside** határolás esetén, amely az anyagon kívüli szabad térből indulva vág), ha a maradékmegmunkálás be van kapcsolva, vagy ha a generátor tartománya szerkesztéskor nem építhető fel (például döntött 3+2 koordináta-rendszer, elforgatott MKR vagy vázlatkontúr esetén), így egy szabályos zsebre durva becslés alapján soha nem jön figyelmeztetés.

**Gyakori elutasítások:** "pocket is narrower than the tool" (a zseb keskenyebb a szerszámnál) (egy alkatrész körüli, az előgyártmányból adódó sáv esetén az elutasítás megnevezi az előgyártmánysávot, a szerszámátmérőt, a falankénti ráhagyást és téglalap alakú sávnál a legkisebb oldalszélességet, továbbá kisebb szerszámot, nagyobb előgyártmány-ráhagyást vagy 2D Contour műveletet javasol); "stepover leaves bands the tool cannot reach" (az oldallépés olyan sávokat hagy, amelyeket a szerszám nem ér el); olyan kijelölés, amely "projects to a line from above and bounds no area" (felülnézetben vonallá vetül, és nem határol területet).

A Pocket, a 2D Adaptive és a 2D Offset két nyitott alkatrészélt is használhat egy sáv falaiként. A sáv végeit az előgyártmány körvonala zárja le. Mindkét falnak vízszintesnek és azonos magasságúnak kell lennie, és egymás mellett kell haladniuk kereszteződés nélkül. Az **Extend past** a sáv nyitott végeit hosszabbítja meg a falak mentén, a sávot nem szélesíti. Nulla hosszabbításnál a szerszámközéppont az előgyártmány élén belül egy sugárnyira áll meg; a legalább egy sugárnyi hosszabbítás túljut azon az élen. A vegyesen nyitott és zárt kijelöléseket, a nem egyértelmű sávokat, valamint az On vagy Outside szerszámhatárolást a program elutasítja.

Egy U alakú, nem átmenő horonyhoz használható a fenékfelülete vagy mindhárom peremél. A két oldalfal és a zárt vég határozza meg a hornyot; a nyitott száját az előgyártmány körvonala zárja le. Az **Extend past** ezt a szájat az előgyártmány élén túlra nyitja. A hiányzó falat, a nem egyenlő falmagasságokat vagy a nem egyértelmű szájat a program elutasítja.

Az **Arc turns at corners and links** lekerekíti a zsebmarás-család sarkait. A választható **Arc radius** értéke, ha nincs megadva, a szerszámsugár. A megadott sugárnak legalább 0.01 mm-nek kell lennie, és nem lehet nagyobb a szerszámsugárnál. A pálya megjegyzései jelzik a lekerekítés miatt a sarkokban maradt anyagot. Az Adaptive Trochoidal (örvénymarás) módszere elutasítja ezt a beállítást, mert a hurkai már eleve biztosítják az íves mozgást.

A **Rest machining** a **Passes** fülön lehetővé teszi, hogy egy kisebb szerszám kimunkálja azt, amit a korábbi nagyolás meghagyott. Kapcsolja be, válassza a **Rest stock from > Previous operations** lehetőséget, majd nyomja meg az **Apply** gombot. A CamCraft minden fogásmélységnél beolvassa az ugyanezen felfogás korábbi műveletei által az előgyártmányon hagyott anyagot; a kézzel megadott előző szerszám méreteit elrejti. A **Rest allowance** megnöveli a maradékterületet, hogy átfedje a korábbi fogást. Például nagyoljon ki egy zsebet 12 mm-es marószerszámmal, majd helyezzen utána egy 6 mm-es Pocket műveletet a megmaradt sarkok kitakarítására. A programot sorrendben generálja. Ha a korábbi műveletek az adott mélységekben semmit sem munkáltak ki, a program a teljes zsebet kimarja; ha semmi sem marad, a generálás a "no rest material" (nincs maradék anyag) üzenetet adja.

A maradékmegmunkálás a Waterline, az Offset rings és a Zigzag stratégiát támogatja; az Auto a Waterline stratégiát használja. A régi Pocket Adaptive stratégiát a program elutasítja. A hiányzó vagy elavult korábbi szerszámpályák esetén a program megnevezett üzenettel utasít el: "generate the program in order" (generálja a programot sorrendben) vagy "regenerate the program in order" (generálja újra a programot sorrendben). Egy korábbi, rögzített fogással rendelkező, de letiltott művelet szintén elutasítást okoz; engedélyezze újra, vagy válassza az **Entered tool** lehetőséget, amely a korábbi fogások beolvasása helyett az Ön által beírt méreteket veszi alapul. A Previous-operations alapú maradékmegmunkálást döntött Pocket esetén a program elutasítja; törölje a billentést, vagy használja az Entered tool lehetőséget. Az előfúrt fogásvétel és a maradékmegmunkálás nem kombinálható; kapcsolja ki az egyiket.

**A fenéken átmenő furat nem sziget.** Ha egy furat a zseb kijelölt fenekén át nyílik, a program a furat felett is végighalad a marással, és nem hagyja meg szigetként: az átmenő furat feletti homloksüllyesztést a süllyesztésbe beférő szerszámmal zsebként marja ki, a fenekén furatokkal rendelkező horonyban pedig nem maradnak keresztben bordák. A **Detect pockets / slots** (és a `detect_pockets` MCP-eszköz) csak azokat a belső hurkokat számolja szigetnek, amelyekben a fenék fölé emelkedő anyag áll, a többit `holes` néven listázza.

**A nyitott zsebet a program a nyitott élén túl munkálja ki.** Egy kijelölt fenékre készített 2D Pocket minden olyan nyitott élen túlhalad, amelyen túl nem áll alkatrészanyag: a szerszámközéppont fél szerszámsugárral megy túl az élen, így a maró másfél sugárnyival halad túl rajta, és nem marad vékony héj az él mentén, sem anyag azokban a sarkokban, ahol fal találkozik vele. A **Stock to leave** csak a falakra érvényes, a nyitott élre nem. A zárt zseb nem változik, és az a terület sem, amelyet Ön rajzolt meg a **Boundaries** segítségével. A szerszámnál kicsit szélesebb nyitott bevágást a program kimarja; a szerszámnál keskenyebb bevágást elutasítja, és az üzenetben megnevezi (ugyanígy az olyan kijelölt nyitott feneket is, amelynek kb. 84 foknál kisebb éles belső sarka van). A 3D Pocket ugyanezt a szabályt alkalmazza a kijelölt felületein.

<a id="pre-drilled-entry"></a>

### Előfúrt fogásvétel

Ha az **Entry positions (pre-drilled)** be van kapcsolva, a 2D Pocket, a 2D Adaptive, a 3D Pocket és a Slot egyenes bemerüléssel halad le egy olyan furatban, amelyet ugyanabban a felfogásban előttük álló Drill (fúró) művelet készített. Minden más művelettípus elutasítja a kapcsolót, és az üzenetben megnevezi. A program csak akkor használja a furatot, ha az igazolt:

- a fúrt furat átmérője legalább akkora, mint a szerszámátmérő és oldalanként további 0.1 mm együtt;
- a program korábbi része által az előgyártmányon hagyott anyag a szerszám körlapja alatt nyitott, egészen addig a szintig, amelyre a szerszám belép;
- a fúró csúcsának kúpja csak ott számít, ahol szélesebb a körlapnál.

A nem igazolt furatot a program soha nem tekinti üres térnek. Ha egyetlen furat sem igazolt (nincs előtte Drill, a fúró túl keskeny, a furat a szint felett véget ér, a szerszám nem középen forgácsoló, 3+2 helyzet), az Ön által választott Entry módszer marad érvényben, és a pálya egyik megjegyzése megadja az okát.

- **2D Pocket:** a program azt az igazolt furatot használja, amelyből a fogás ki tud indulni; minden szint ebben a furatban merül be.
- **Slot:** a bejárást a furathoz legközelebbi pontján osztja ketté a program: a végső szakaszt előrefelé munkálja ki, majd a furatban való új fogásvétel után az első szakaszt visszafelé. A lekerekített fenekű horony (0-nál nagyobb **Floor radius**) még nem olvassa be a furatokat, és ezt megnevezve jelzi.
- **2D Adaptive:** a Spiral terv a furatból növekszik ki, a szerszám körlapját tekintve kiinduló furatnak, és minden szint csavarvonal és rámpa nélkül, egyenes bemerüléssel halad le benne. Ehhez az utolsó fogásszintig igazoltan nyitott furat, a szerszámközéppont területén belül legalább 0.05 mm-rel elhelyezkedő középpont, középen forgácsoló szerszám és **Pass starts at** Auto beállítás szükséges. A maradékmegmunkálás, a Trochoidal (örvénymarás) módszer és a **Do not touch** elemek még nem olvassák be a furatokat, és ezt mindegyik megjegyzésben jelzi.
- **3D Pocket:** az egyszerű szintsorozaton minden szint egy olyan furatban merül be, amely a szint síkjáig nyitott, amelynek középpontja a szint szerszámközéppont-területén belül van, és amelyből az ezen a területen belüli egyetlen húr eléri a tervezett pályát anélkül, hogy tervezett fogást keresztezne. A **Pass starts at** Inside vagy Outside beállítás, valamint a HSM terv által kiszolgált szintek megtartják a saját fogásvételüket.

**Beírt belépési pont (2D Pocket zsebmarás).** Olyan furat, amelyet nem Drill fúróművelet készített, kézzel is megadható az MCP `edit_operation` hívásával, a `links.approach.predrilled_point` mezővel (`x`, `y`, `diameter`, `bottom_z` és `hole_exists`). A program a pontot csak a kifejezett `hole_exists: true` választással fogadja el, amely kijelenti, hogy a furat valóban ott van, és csak olyan 2D Pocket műveletnél, amelyen az előfúrt belépés be van kapcsolva. E választás nélkül, más műveletfajtánál vagy nem használható számmal a program elutasítja, és az üzenet megnevezi. Generáláskor a program a számértékek megadásával elutasítja a pontot, ha az átmérő kisebb, mint a szerszámátmérő plusz oldalanként 0.1 mm, ha a középpontja azon a területen kívül esik, amelyen a zsebmarás fogást vesz, ha a `bottom_z` a legmélyebb fogás fölött van, ha a zseb 3+2 tengelyes helyzetben van, vagy ha a bemerülési oszlopa belép egy **Do not touch** tiltott zónába. Az elfogadott pont a megelőző Drill fúróműveletek furataihoz csatlakozik; a pályán egy megjegyzés megnevezi a pontot, és jelzi, hogy az az Ön döntésén alapul, mert egyetlen művelet sem igazolja. A pont szerkesztése elavulttá teszi a pályát.

## 2D Adaptive

<!-- catalog:examples:start -->
**Példák**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Hurkolt, kis radiális szerszámkapcsolódású zsebmarási fogások felülnézete.](../../../operation-paths.svg#Adaptive2D)

**Mire való:** zseb nagyolása a szerszámra ható állandó oldalirányú terheléssel, így mélyebben és gyorsabban dolgozhat, mint amit egy rögzített marási szélesség megenged. Kemény anyagokhoz vagy mély nagyoláshoz válassza a Pocket helyett; ugyanaz a gépezet, mint a Pocket zsebmarásé, de a fogások távolságát a terhelés határozza meg.

**Kijelölések:** mint a Pocket zsebmarásnál. DXF-profilon a 2D Pocket zsebmarás kijelölései és elutasításai érvényesek.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Fogások | Optimal load (a D %-a) | körülbelül 14.6 |
| Fogások | Ráhagyás | 0 |
| Magasságok | Fogásmélység | 5 |
| Ráállás / leállás | Belépés | Csavarvonal, sugár 1 |

Az Adaptive és az eltolásos gyűrűk (Offset rings) a fogásaik távolságát az **Optimal load** és a szerszámátmérő szorzatával, nem pedig marási szélességgel határozzák meg. Ha egy MCP- vagy szkripthívás `stepover` értéket ad meg 2D Adaptive művelethez, illetve Adaptive vagy eltolásos gyűrűket használó 2D vagy 3D Pocket zsebmaráshoz, a program elutasítja, és az üzenet megnevezi: adja meg az `optimal_load` értéket (marási szélesség / szerszámátmérő, legfeljebb 0.5), a `stepover` értéket pedig hagyja el. A korábbi hívás által eltárolt marási szélességet a program nem utasítja el.

A csavarvonalas belépés elég lapos marad ahhoz, hogy az utána következő első kör a tervező terhelési határán belül legyen. A meredekebb menetemelkedést a program ezen a határon tartja, és a szerszámpálya ezt jelzi ("adaptive: helix pitch held at ... mm"). Ha a határ több fordulatot követel, mint amennyit egy csavarvonal posztolni tud, a program elutasítja a zsebet, és az üzenet megnevezi; használjon rámpás vagy bemerülő belépést, vagy mélyebb szintet.

A 2D és 3D Adaptive örvénymarás (Trochoidal) tisztító fogásait a program a szerszámkapcsolódási határértékhez viszonyítva ellenőrzi. Ha egy tisztító fogás a határnál többet vesz, a fogás magától mélységben lépcsőzve halad lefelé, és a szerszámpálya névvel ellátott tájékoztató figyelmeztetést mutat.

Bekapcsolt **Entry positions (pre-drilled)** esetén a spirál (Spiral) terv a felfogás egy korábbi Drill fúróműveletének igazolt fúrt furatából indulhat; lásd: [Előfúrt belépés](#pre-drilled-entry).

A **Method** beállítás a spirál (Spiral) vagy az örvénymarás (Trochoidal) módszert választja. Az örvénymarás a zseb középvonali sávjait követi, a szigetek körüli párhuzamos ágakat is beleértve, majd kitisztítja a sarkokat. **Method = Trochoidal** esetén ezek a további vezérlőelemek jelennek meg:

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Fogások | Legnagyobb szerszámkapcsolódás | 90 fok; az előrelépés sűrűbbé válik, hogy ez a határ tartható legyen |
| Fogások | Hurokszélesség | A teljes hely; igény szerint korlátozható a hurkok középpontjai által bejárt sáv |
| Fogások | Visszatérés | Auto: 0.3 mm-es mikroemelés, ha a biztonsági távolság megengedi, egyébként visszahúzás (Retract) |
| Fogások | Mikroemelés magassága | 0.3 mm, ha a mikroemelés (Microlift) van kiválasztva |
| Előtolások | Visszatérési előtolás | Forgácsoló előtolás; igény szerint más előtolás is megadható |

A legnagyobb szerszámkapcsolódásnak 0-nál nagyobbnak és legfeljebb 180 foknak kell lennie. A megadott hurokszélességnek pozitívnak kell lennie; a tényleges szélességét a rendelkezésre álló csatorna korlátozza. A biztonsági távolság fölé érő mikroemelést a program elutasítja. Válassza a visszahúzás (Retract) lehetőséget, ha a visszatérésnek magasabbra kell emelkednie. Ezek a vezérlőelemek a spirál (Spiral) módszerre nem vonatkoznak.

A **Pass starts at** (Passes lap) határozza meg, hol kezdődik az egyes szintek megmunkálása. Ugyanaz a beállítás, mint a 2D Offset műveletnél:

- Az **Auto** az a terv, amely szerint a 2D Adaptive mindig is fogást vett.
- Az **Outside** a terület külső élénél kezd, és befelé halad. Ahol a terület túlnyúlik az előgyártmány élén, és van hely az anyagon kívüli, levegőben történő belépéshez, az adaptív terv a sávban az anyagon kívülről, a levegő felől befelé vesz fogást, és az alkatrész falán fejezi be. Ahol ez nem teljesül (például olyan Outside határolásnál, amely ott ér véget, ahol a szerszám érinti az előgyártmányt, vagy zárt zsebnél), eltolásos gyűrűk (Offset rings) vesznek fogást a területen a külső élétől befelé, és a művelet megjegyzései ezt jelzik.
- Az **Inside** a szigetek nélküli zseb közepén kezd, és kifelé halad a zseb faláig (az adaptív terv). Ha a területen szigetek vagy alkatrész van, abban eltolásos gyűrűk (Offset rings) vesznek fogást a sziget vagy az alkatrész falától kifelé, és a megjegyzések ezt jelzik.

Az örvénymarás (Trochoidal) módszernek nincs gyűrűsorrendje: az Inside és az Outside beállítást elutasítja.

**Do not touch** (Geometry lap, **Boundaries**): mint a 2D Offset műveletnél, mindkét módszerrel. A 2D Adaptive egyetlen területet tervez az összes szinthez, ezért a tiltott zónája minden szintet lefed a fenéktől a biztonsági távolság magasságáig. A fogás tetejénél alacsonyabb védett elem mellett több anyagot hagy az előgyártmányon, mint a 2D Offset, amely szintenként kerüli el az elemet.

**Gyakori elutasítások:** mint a Pocket zsebmarásnál. **Method = Trochoidal** (örvénymarás) esetén az Auto értéktől eltérő **Pass starts at** beállítás.

## 2D Offset

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Koncentrikus eltolásos fogások felülnézete egy zseben belül.](../../../operation-paths.svg#Offset2D)

**Mire való:** zseb nagyolása koncentrikus gyűrűkben, a határolástól befelé, rögzített marási szélességgel. Akkor válassza az Adaptive helyett, ha állandó terhelés helyett egyenletes eltolási mintára van szükség.

**Kijelölések:** mint a Pocket zsebmarásnál. **Beállítások:** marási szélesség 3, fogásmélység 5, ráhagyás 0, belépés: csavarvonal, sugár 1.

DXF-profilon a 2D Offset ugyanazokat a kijelöléseket fogadja, mint a 2D Pocket zsebmarás.

**Ismert hiba a 0.26.0 verzióban:** a 2D Offset **Inside** és **Outside** beállítása a tervezett vízszintes gyűrűk helyett rámpás egyenes fogásokat és kiemeléseket eredményezhet. Posztolás előtt ellenőrizze ezeket a pályákat; ha ez érinti a munkát, használja az **Auto** beállítást. Ez a kiadási megjegyzés addig érvényes, amíg meg nem jelenik a javításokat tartalmazó build.

A **Pass starts at** (Passes lap) határozza meg, hol kezdődik az egyes szintek megmunkálása:

- Az **Auto** a zárt zseb gyűrűiben a terület közepétől kifelé haladva vesz fogást. A 2D Offset mindig is ebben a sorrendben dolgozott. Alkatrész körül az **Auto** az Inside vagy az Outside beállítást választja (lásd alább).
- Az **Outside** a terület külső élénél kezd, és befelé halad. Minden gyűrű egy marási szélességgel beljebb van az előzőnél. Az alkatrész fala következik utoljára. Outside határolásnál a külső él az előgyártmány éle: minden szint az előgyártmányon kívül kezdődik, és az alkatrész falán fejeződik be. Ezzel elkerülhetők a teljes szélességű hornyok az előgyártmányban.
- Az **Inside** az alkatrész vagy a sziget falánál kezd, és kifelé halad. Minden gyűrű a falakat követi, és a külső él következik utoljára.
- Ahol két lebeny eltolásos gyűrűi összeolvadnak, a gyűrűk az összeolvadásnál már nem vesznek teljes szélességű fogást.
- Egyes fogások továbbra is a teljes szerszámszélességgel dolgoznak. A szerszámpálya ilyenkor **Pass start** figyelmeztetést jelenít meg, amely megnevezi az esetet:
  - **Outside** zárt zsebnél: az első gyűrű a zseb fala mentén halad.
  - **Inside** Outside határolásnál: az első gyűrű az alkatrész fala mentén halad.
  - **Inside** sziget körül: az első gyűrű a sziget fala mentén halad.
  - Olyan hely, amely keskenyebb, mint a szerszám plusz egy marási szélesség, vagy olyan előgyártmányrész, amelyet a kezdőél nem ér el.
- A lyukon belüli anyag (egy üreges dudor furata, egy gyűrű alakú alkatrészen belüli előgyártmány) a saját élétől indul. **Inside** beállításnál nincs lyuk, amelyből indulhatna, ezért a program a közepétől kifelé vesz benne fogást, ahogyan az **Auto** teszi, és ezt egy megjegyzés jelzi.
- Ha a kezdő oldalról induló gyűrűk anyagot hagynának állva, a program azon a területen az **Auto** sorrendben vesz fogást, és egy **Pass start** figyelmeztetés közli, mekkora területet hagytak volna meg a gyűrűk.

Ahol a terület körbeveszi az alkatrészt (Outside határolás), az Auto, az Inside és az Outside ugyanazokban a gyűrűkben vesz fogást. A gyűrűk az alkatrész eltolásai, arra a területre levágva, amelyet a szerszám középpontja elérhet. Ahol az alkatrész két oldala felől érkező gyűrűk összeolvadnak, kisebb lépésközű kitöltő gyűrűk vesznek fogást a köztük lévő sávban. A választás csak a kezdő oldalt és a gyűrűk sorrendjét változtatja meg:

- Az **Inside** először az alkatrész falánál vesz fogást, majd kifelé halad.
- Az **Outside** ugyanazokban a gyűrűkben ellentétes sorrendben vesz fogást. A külső él az első, az alkatrész fala az utolsó. Egyetlen gyűrű sem áll meg az alkatrész falán.
- Az **Auto** az Outside beállítást választja, ha az előgyártmány ismert, és a terület külső éle körben mindenhol a levegőben, az anyagon kívül van. Minden más esetben az Inside beállítást választja.

A pálya minden teljes szerszámszélességű fogást megnevez. Posztolás előtt olvassa el ezeket a megjegyzéseket.

A **Start** és az **Exit** (Entry and exit csoport) határozza meg, hol lép be és hol lép ki az egyes szinteken. Kattintson a **Type X Y** gombra, és írja be a modell X és Y koordinátáját, vagy kattintson a **Pick start** vagy a **Pick exit** gombra, majd kattintson a nézetablakba.

- Minden szint első gyűrűje a kezdőponthoz legközelebbi pontjában indul. A bemerülés, a csavarvonal vagy a rámpa ott halad lefelé. Az Arc (íves) belépés az előgyártmányon kívül, a levegőben süllyed le, és az íve ott csatlakozik a gyűrűhöz. A **Pass starts at** választja ki, melyik gyűrű az első.
- Minden szint utolsó gyűrűje továbbfut a kilépési ponthoz legközelebbi pontjáig, és a szerszám ott emelkedik ki.
- Egy pont legfeljebb 1.5 szerszámátmérőnyire lehet a gyűrűjétől. A távolabbi pontot, illetve az ott el nem férő belépést a program elutasítja, és az üzenetben megnevezi. A pontot nem helyezi át.
- A döntött (3+2) 2D Offset nem fogadja el ezeket a pontokat.

Az **Approach distance** (**Lead in / Lead out** lap, **Approach** csoport) akkor érvényes, ha a **Pass starts at** értéke **Inside** vagy **Outside**. Ez az előgyártmány szélén kívül mért távolság, ahol a szerszám a levegőben, anyagon kívül lemegy a fogásmélységre, mielőtt beáll az első fogásra. Az alapértelmezés 2 mm, és a nulla is megengedett. Auto esetén a sor rejtve van. A 2D Pocket és a 2D Adaptive ugyanezt a sort tartalmazza. Egy szerkesztés egy visszavonási lépés, és a projektfájl megőrzi az értéket. Az ügynökök `links.approach.approach_distance` néven állítják be az `edit_operation` vagy az `add_operation` paranccsal. A negatív értéket a program elutasítja, és az üzenetben megnevezi: "the approach distance outside the stock must be zero or a positive length in mm" (az előgyártmányon kívüli megközelítési távolság nulla vagy pozitív hossz legyen, mm-ben).

**Síkban maradó gyűrű-összekötések és megnevezett kiemelések:** az alkatrészt körülvevő Waterline és Offset rings fogásoknál (a 2D Offset, a 2D Pocket és a 2D Adaptive gyűrűs tartalékmegoldása esetén), ha a **Pass starts at** értéke **Inside**, **Outside** vagy **Auto**, a gyűrűk mélységben maradnak, és a fogás síkjában kapcsolódnak össze. **Inside** és **Outside** esetén, ahol az előgyártmány széle egy ívelt alkatrészfal közelében fut, a CamCraft az alkatrész falát egyetlen falként kezeli (10 um határolási tűréssel, amely mindkét oldalon lefedi az ívek egyenesekkel való közelítéséből adódó eltéréseket), és nem választ le róla apró falszakaszokat; így elkerüli, hogy a szerszám az alkatrész fölött átemelve apró szakaszokhoz menjen, és ott az anyagba merüljön. A CamCraft vagy egy levegőn, illetve már leforgácsolt anyag helyén át vezető egyenes előtolási húrt igazol, vagy a terület széle mentén, a **Max stay-down distance** értékén belül vezető olyan haladást, amely nem a szerszám teljes szélességében forgácsol. A szerszám csak akkor emelkedik ki, ha nem igazolható síkban maradó összekötés, mégpedig a **Lead in / Lead out > Linking > Between passes** beállítás szerint: a biztonsági távolság magasságára emelkedik, ha a **Between passes** értéke **Clearance plane**, illetve a visszahúzási síkra, ha a **Between passes** értéke **Retract plane** vagy **Keep down**. A kiemelések ok és sík szerint vannak csoportosítva. Minden csoport egy megjegyzést ad, amely megnevezi a síkot (`the tool lifted to the clearance height` vagy `the tool lifted to the retract plane`), a kiemelések számát, az első kiemelés helyét és az okot (a szabad terület elhagyása, ütközés egy Do not touch befogókészülékkel, egy tervezett fogás keresztezése, megmunkálatlan előgyártmány forgácsolása teljes szerszámszélességben, a legnagyobb lent maradási távolság túllépése, vagy nincs igazolt terület). A zárt zsebek, a Zigzag sorok és az Adaptive spirálok megtartják a korábbi összekötéseiket.

**Íves belépés a levegőben:** az alkatrészt körülvevő gyűrűs fogásoknál, ha a **Pass starts at** értéke **Inside** vagy **Outside** (vagy a már feloldott **Auto**), az **Entry > Type = Arc** választása olyan **Arc** belépést ad, amely a levegőben, az előgyártmány befoglaló dobozán kívül, attól a szerszámsugár és az **Approach distance** összegének megfelelő távolságra merül be, előtolással lemegy a fogásmélységre, majd a fogás síkjában, érintőleges G17 ívvel áll rá az első gyűrűre. Az **Arc radius** alapértéke a szerszámátmérő (`Auto`), az **Arc sweep** alapértéke pedig 90 fok (`Auto`, legfeljebb 90 fok); ha a névleges sugár nem fér el, a CamCraft legfeljebb négy egymást követő felezést próbál ki, és megjegyzést ad, ha kisebb sugarat használ. A névleges sugár és ez a négy kisebb sugár legfeljebb öt próbát jelent. Ha **Outside** és **Arc** esetén egyetlen levegőben végzett belépés sem fér el, a generálás elutasítással áll le, és az üzenet megnevezi az okot (`entry refused: no air room for an Outside entry...`), ahelyett hogy csavarvonalra vagy rámpára váltana; ha egy kiemelés után a szerszám anyag fölött lépne be újra, a program először levegőből induló ráfutást próbál, majd bemerülést az adott mélységben már megmunkált fenékre, és ha egyik sem fér el, elutasít, és az üzenetben megnevezi az okot. A levegőben rendelkezésre álló hely az előgyártmány szerszámtengely irányából látott teljes körvonalához igazodik, ezért a modellként megadott előgyártmány vékony karimája is számít: a 2D Offset, valamint a gyűrűire visszaváltó 2D Adaptive soha nem megy le rajta keresztül. Ahol a karimán túl egyetlen, a levegőből induló ráfutás sem éri el az alkatrészt, a program a szintet elutasítja, és az üzenetben megnevezi az okot ("no air room for an Outside entry", azaz nincs hely a levegőben az Outside belépéshez). A testnél szélesebb, egyoldali karimát a program **Outside** esetén elutasítja, és az ilyen karima közelében az **Auto** beállítású 2D Offset is elutasít, anélkül hogy Inside értékre váltana. **Inside** és **Arc** esetén, ha nem fér el levegőben végzett belépés, a CamCraft egy megnevezett Helix vagy Ramp helyettesítő belépést használ (tájékoztató figyelmeztetés: `entry_stand_in`), vagy ha egyik sem fér el, elutasít, és az üzenetben megnevezi az okot.

**Helyettesítő bemerülés figyelmeztetése:** a 2D Pocket és a többi, sík szintek sorozatán dolgozó művelet esetén, ha a kiválasztott belépés (csavarvonal, rámpa vagy ív) egy szinten nem fér el, a bemerülő előtolással végzett axiális bemerülés helyettesíti. A művelet ilyenkor egy tájékoztató figyelmeztetést kap (MCP-n keresztül: `stand_in_dive`), amely megszámolja a szinteket, és megnevezi az első mozgást; a szerszámpálya megjegyzései megnevezik, hol történik az egyes bemerülések mindegyike. Korábban ezt csak a megjegyzések jelezték. A posztprocesszálás nincs visszatartva, mert a fogás továbbra is ellenőrzött. Használjon kisebb csavarvonalsugarat, rámpaszöget vagy ívsugarat, illetve szélesebb területet, hogy a kiválasztott belépés elférjen, ha pedig megtartja a helyettesítő bemerülést, olyan szerszámot használjon, amely képes bemerülő fogásra.

**Automatikus váltás Arc belépésre a 2D Offset műveletnél:** ha a **Pass starts at** értékét **Auto** helyett **Inside** vagy **Outside** értékre állítja, miközben az **Entry > Type** még az alapértelmezett **Helix**, az **Entry** automatikusan **Arc** értékre vált, amikor az **Apply** vagy a **Generate** parancsot választja (egyetlen visszavonási lépés állítja vissza az **Auto** és a **Helix** értéket is). Ugyanez a váltás történik az MCP `add_operation` és `edit_operation` parancsánál, ha a `"entry"` nincs megadva. A CamCraft megtartja a választott belépést, ha a `"entry"` kifejezetten meg van adva ugyanabban az MCP-hívásban, ha fogásreceptet alkalmaz, ha a **Plunge** vagy a **Ramp** már ki volt választva, ha visszavált **Auto** értékre, vagy ha az **Inside** vagy **Outside** értékre váltás után újra a **Helix** belépést választja.

**Kifejezetten választott Helix, Ramp vagy Plunge belépés:** mind a négy belépéstípus (**Plunge**, **Ramp**, **Helix** és **Arc**) választható marad itt: **Lead in / Lead out > Entry > Type**. Ha a **Pass starts at** értéke **Inside** vagy **Outside**, és Ön megtartja a **Helix**, a **Ramp** vagy a **Plunge** belépést, a CamCraft a kiválasztott belépést a választás szerint futtatja (zsákutca esetén nincs automatikus váltás tartalék rámpára), az Arc ajánlást közvetlenül a **Type** alatt jeleníti meg a **2D Offset** **Lead in / Lead out** oldalán, és generáláskor egy nem blokkoló tájékoztató figyelmeztetést ad (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). Ha a fogás ellenőrzése megtörtént, ez a tájékoztató figyelmeztetés nem tartja vissza a posztprocesszálást.

**Do not touch** (Geometry lap, **Boundaries**): jelölje ki azokat a felületeket vagy élláncokat, amelyeket a teljes szerszámösszeállítás (vágóélek, szár és szerszámtartó) minden fogásától, bemerülésétől, rámpájától, csavarvonalától, lent maradó mozgásától és gyorsmeneti összekötésétől meg kell védeni. A **Clearance** további 3D biztonsági távolságot ad a **Stock to leave** értékén felül. A védett felületek és élek kiemelve maradnak a nézetablakban, amíg a művelet ki van jelölve.

**Visszafelé nem kompatibilis fájlváltozás:** a védett műveletekhez a projektformátum 73-as verziója szükséges. Az a régebbi kiadás, amely csak a 72-es vagy korábbi verziót támogatja, elutasítja az újabb fájlt. Nem képes úgy megnyitni, hogy a védelmet figyelmen kívül hagyja. A régebbi projektek védett kijelölések nélkül töltődnek be. Tartson meg egy régebbi másolatot, ha vissza kell térnie egy régebbi kiadáshoz.

**Gyakori elutasítások:** ugyanazok, mint a zseb műveletnél; olyan elem kijelölése, amely már szerepel a művelet megmunkálási kijelölésében vagy Include határolásában; vagy ha egy védett elem körül nem marad hely a biztonságos fogáshoz.

## Horony

<!-- catalog:examples:start -->
**Példák**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![A horony végpontjai közötti egyenes fogások felülnézete.](../../../operation-paths.svg#Slot)

**Mire való:** adott szélességű egyenes horony két pont között. A horony adatait be lehet írni, vagy megfelelő kijelölt horonygeometriából lehet átvenni; a **Detect pockets / slots** egy felismert horony középvonala mentén is létrehozhat ilyet.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry | Horonyszélesség | 4 |
| Geometry | Túlnyújtás A-n túl / Túlnyújtás B-n túl | 0 / 0 |
| Geometry | Fenéksugár | 0 (sík fenék) |
| Fogások | Marási szélesség / Ráhagyás | 3 / 0 |
| Fogások | A fogás kezdete | Auto (rögzített) |
| Magasságok | Fogásmélység | 5 |
| Ráállás / leállás | Belépés | Bemerülés, csavarvonal sugara: 1 |

A Horony művelet minden mélységben egyetlen folytonos fogást végez. Ha a forgácsolási szélesség megegyezik a szerszámátmérővel, a középvonalat követi. Szélesebb fogás esetén összeköti a sorokat, és a végén egyszer körbejár a falak mentén.

**Ívelt középvonal DXF profilból.** Jelöljön ki egy egyenesekből és érintőleges ívekből álló nyitott láncot. A horony végei a lánc végeiből adódnak, a beírt szélesség pedig megmarad. A Horony és az Örvénymarásos horony művelet követi a láncot, a megmunkálási terület pedig az a csatorna, amelyet a szélesség a lánc mentén végigsöpör. A program a következőket elutasítja, és az üzenetben megnevezi: éles sarok a láncban ("the picked centerline has a sharp corner", azaz a kijelölt középvonalon éles sarok van), a horonyszélesség felénél szűkebb ív ("the picked centerline bends at a radius of ...", azaz a kijelölt középvonal ekkora sugárral hajlik), valamint a szerszámnál keskenyebb horony. Ívelt középvonalon a végtúlnyújtás, a lekerekített fenék, a kezdő- és kilépőpont kijelölése, az előfúrt belépés és a sorvégi íves fordulók még nem érhetők el. Kanyarban az Örvénymarásos horony művelet elutasíthatja a teljes csatornát kitöltő hurkokat ("the centre line turns too tightly for loops this wide", azaz a középvonal túl élesen kanyarodik az ilyen széles hurkokhoz): a csatornánál valamivel kisebb hurokszélességet adjon meg.

A **Passes** lapon kapcsolja be a **Arc turns at row ends** lehetőséget a horonysorok csatlakozásánál lévő sarkok lekerekítéséhez. Az **Arc radius = tool radius** az automatikus beállítás. Törölje a jelölését, ha meg akarja adni az **Arc radius** értékét. Az egysoros horonynál nincs lekerekíthető forduló. Szélesebb hornyoknál olvassa el a pálya megjegyzéseit a lekerekítés miatt megmaradó anyagról.

A Face, a 2D Contour és a Horony műveletnél az íves fordulók alapértelmezés szerint ki vannak kapcsolva. A kézzel megadott sugár legalább 0.01 mm, és legfeljebb a szerszámsugár lehet.

Az A és B mező a Geometry lap saját **Manual** szakaszában található; a horonyszélesség és a hosszabbítás sorai ezen kívül maradnak. Amíg a művelet Geometry lapja nyitva van, semmi sincs kijelölve, és a Properties látható, a nézetablak kereszttel jelöli az A és B pontot, és meghúzza a közöttük lévő egyenest. A jelölések még az Apply választása előtt követnek minden szerkesztést. Ezek csak megjelenítésre szolgálnak; a véglegesített szerkesztés a visszavonható paramétermódosítás.

**Szélesség és ráhagyás ellenőrzése szerkesztéskor:** a **Slot width**, a **Stock to leave** vagy a **Floor radius** (fenék rádiusza) módosítása a szerkesztés véglegesítésekor (az alkalmazásban az **Apply** gombbal, MCP-n keresztül az `edit_operation` paranccsal) ellenőrzi a szerszám illesztését, és ha a szerszám nem fér be, a dokumentum változatlan marad. A rendelkezésre álló hely `width - 2 * stock_to_leave`; a középvonalon haladó, teljes szélességű fogás, amelynél a szerszámátmérő egyenlő ezzel a hellyel, megengedett, minden szélesebb szerszámot pedig a program a nevét megadva utasít el (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, illetve `no tool fits - make the stock to leave smaller`, ha `width - 2 * stock_to_leave <= 0`). Egy meglévő keskeny horonynál a nem kapcsolódó mezők, például az előtolások vagy a magasságok szerkesztése továbbra is sikerül, így a régebbi műveletek szerkeszthetők maradnak.

**Gyakori elutasítások:** "slot is narrower than the tool" (a horony keskenyebb a szerszámnál); "slot width must be positive" (a horony szélességének pozitívnak kell lennie); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (a szerszám szélesebb a megengedettnél: válasszon kisebb szerszámot).

A **Floor radius** lekerekített fenekű hornyot (rádiuszos hornyot) hoz létre, amelyet gömbvégű szármaró mar ki. A nulla sík feneket jelent. A Bottom Z a lekerekített fenék legalsó pontja: a gömb csúcsa a középvonalon éri el, a gömb középpontja pedig egy gömbsugárral e fölött van. A gömbsugárral egyenlő fenékrádiusz mélységenként egy fogást ad a középvonal mentén. Nagyobb fenékrádiusz esetén a sorok legfeljebb a **Stepover** értékének megfelelő távolságra vannak egymástól. Egy sor mindig a középvonalon van, a két oldal sorai pedig ennek tükörképei. Minden sor fogása addig a mélységig tart, ahol a gömb érinti a feneket, és a sorok között a szerszám a biztonsági távolság magasságára emelkedik. A kisebb oldallépés alacsonyabb barázdacsúcsokat hagy a fenéken. A **Stock to leave** a falakon és a lekerekített fenéken marad meg, a fenékre merőlegesen mérve.

A két végen minden sor a teljes mélységén fut a lekerekített végfalig. A lekerekített keresztmetszet ezért a végfalig folytatódik: a fenék vége nem forgásfelület (gömbfelület). Ha az alkatrészhez gömbös vég kell, használjon 3D műveletet.

A program a következőket a megnevezésükkel utasítja el: gömbvégű szármaró sík fenéken (a fenék sarkai megmunkálatlanul maradnak), sík homlokú vagy sarokrádiuszos szármaró lekerekített fenéken, a gömbsugárnál kisebb fenékrádiusz, a horonyszélesség felénél kisebb fenékrádiusz, valamint a lekerekített fenekéhez képest túl sekély horony.

Bekapcsolt **Entry positions (pre-drilled)** mellett a Horony művelet bemerülése olyan furatban történik, amelyről egy ugyanazon felfogásban előtte lévő fúró művelet igazolja, hogy szabad; egyébként a kért Entry módszer marad érvényben, és egy megjegyzés közli ennek okát. Lásd: [Előfúrt belépés](#pre-drilled-entry).

Az **Extend past A** és az **Extend past B** a fogást mindkét végen túlfuttatja, a horony hosszirányában. Az értékeknek végesnek és nem negatívnak kell lenniük. A hosszabbítások is átesnek az alkatrész-ellenőrzéseken. A megtartandó anyagba nyúló hosszabbítás megakadályozza a posztprocesszálást.

## Örvénymarásos horony

<!-- catalog:examples:start -->
**Példák**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Egy horony mentén haladó, egymást átfedő hurkok felülnézete.](../../../operation-paths.svg#TrochoidalSlot)

**Mire való:** a szerszámnál szélesebb horony, amelyet kis, hurkos fogások ürítenek ki, alacsonyan tartva a szerszámkapcsolódást. A Horony művelet helyett válassza kemény anyagban, vagy ha a teljes szélességű horonymarási fogás túlterhelné a szerszámot.

**Geometria:** ugyanúgy adható meg, mint a Horony műveletnél.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Horonyszélesség | 16 |
| Geometry | Hurokszélesség | A teljes hely (a szélesség mínusz a szerszám) |
| Magasságok | Fogásmélység | 5 |
| Fogások | Előrelépés | 1 |
| Fogások | Legnagyobb szerszámkapcsolódás | 90 deg |
| Fogások | Visszatérés | Microlift, magasság 0.3 (vagy Retract, azaz visszahúzás) |
| Fogások | Simítási rádiusz | 1 |
| Fogások | A fogás kezdete | Auto (rögzített) |
| Előtolások | Visszatérési előtolás | 2 x a forgácsoló előtolás |

A szerszám minden mélységben belépő furatot nyit, majd a horony mentén egymást átfedő hurkokat mar. A Microlift visszatérés az imént kimart íven halad vissza, kissé magasabb Z-n. A fogás ebben a sorrendben halad előre, így minden hurok az előző fogás által már eltávolított anyag helyéről indul.

**A leghosszabb előrelépés.** Két hurok között kis csúcs marad a falon, a belépő furat és az első hurok közötti hézag pedig még szélesebb: széles csatornában egy szerszámsugárnál is szélesebb. A művelet elutasítja azt az előrelépést, amelynek csúcsai magasabbak a szerszámátmérő 6.7 %-ánál (0.67 mm egy 10 mm-es szerszámnál), és megnevezi a még elférő leghosszabb lépést. Egy szerszámsugárnyi lépés keskeny csatornában elfér; a széles csatorna rövidebb lépést igényel, a nagyon széles csatornában pedig egyetlen előrelépés sem fér el: az elutasítás nagyobb szerszámot, zsebmarást (Pocket) vagy Adaptive műveletet nevez meg. Az alapértelmezett 90 fokos kapcsolódási határ a hosszabb lépést lerövidíti. Megjegyzés nevezi meg a csúcsot, ha érdemes simító kontúrt futtatni.

**Gyakori elutasítások:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (a csatorna túl keskeny ahhoz, hogy a szerszám hurkot írjon le benne: a fogást sima Horony műveletként végezze); "a loop width of ... leaves the channel" (a hurokszélesség kilép a csatornából); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (az előrelépés olyan sávokat hagy, amelyeket a szerszám nem ér el; nagyon széles csatornában egyetlen előrelépés sem tartható: nagyobb szerszám, zsebmarás vagy Adaptive művelet vágja ki); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (a microlift a visszatérést előtolással a biztonsági távolság síkja fölé vinné: magasabb átemeléshez használja a Retract, azaz visszahúzásos visszatérést).

<a id="slot-undercut"></a>

## Horony-alászúrás

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Metszeti nézet: a maró a falon kívül lemegy, a tető alatt oldalirányú előtolással halad, majd visszajön.](../../../operation-paths.svg#SlotUndercut)

**Mire való:** a horony azon része, amely lent szélesebb, mint a szájánál: T-horony, reteszhorony, fecskefarok, lekerekített alászúrásos horony. A maró feje szélesebb a nyakánál, ezért felülről nem tud lemenni a horonyba. A falon kívül megy le, a mélységben oldalirányú előtolással halad be a horonyba, ott végez el minden fogást, ugyanazon az úton előtolással jön ki, és csak ezután emelkedik fel.

**Szerszám:** T-horonymaró, reteszhoronymaró, fecskefarokmaró vagy gömbfejű (lollipop) maró. A szerszámtárban az átmérő a fej átmérője, a forgácshorony hossza a fej magassága, a szár átmérője és hossza pedig a nyaké. A fecskefarokmaró csúcsszöge az alsó felülete és az oldalfelülete közötti szög (60 egy 60 fokos fecskefaroknál). A gömbfejű (lollipop) maró forgácshorony-hossza addig tart, ahol a nyak elhagyja a gömböt.

**Geometria:** kézzel adható meg. Az A és a B a horony középvonalának két vége. A 0 értékű Bulge egyenes hornyot jelent; minden más érték a középvonalat A-tól B-ig tartó ívvé teszi (az érték az ív szöge negyedének tangense, az óramutató járásával ellentétes irányban pozitív).

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Ívtényező (Bulge) | 0 (egyenes) |
| Geometry | Alászúrás szélessége | 20 |
| Geometry | Belépő ráfutás | 15 |
| Geometry | Nyakhorony szélessége | 0 (semmi a nyak fölött) |
| Magasságok | Bottom Z | az alászúrás feneke (a maró csúcsa) |
| Fogások | Marási szélesség | 3 |

Az alászúrás szélessége a maró legszélesebb pontján értendő: T-horonymarónál vagy reteszhoronymarónál a peremen, fecskefarokmarónál a csúcssarkon, gömbfejű (lollipop) marónál az egyenlítőn. Az első fogás a középvonalon halad. Az utána következő minden fogáspár az oldallépés értékével szélesíti az alászúrást.

**A legnagyobb marási szélesség.** A Slot Undercut (horony-alászúrás) elutasítja azt a marási szélességet, amely két fogás között csíkot hagy. A T-horonymaró vagy reteszhoronymaró a fenekénél lévő sík részét munkálja le: a fej átmérőjét mínusz két sarokrádiuszt, így egy 10 mm-es, 1 mm sarokrádiuszú maró legfeljebb 8 mm-t enged. A fecskefarokmaró a fejének keskeny végét munkálja le: egy 20 mm-es, 60 fokos, 5 mm magas fejű fecskefarokmaró legfeljebb 14.226 mm-t enged. A gömbfejű (lollipop) maró legfeljebb a gömbátmérőjét engedi; a gömb bordákat hagy a fenéken, és megjegyzés nevezi meg őket, ha magasak. A csíkhoz túl keskeny horony bármilyen marási szélességet elfogad.

A belépő ráfutás az A ponttól a horony egyenese mentén visszafelé mért távolság addig a pontig, ahol a maró lemegy és feljön. Ezt a pontot az előgyártmányon kívülre helyezze, vagy egy olyan zsebbe, amelynek fogását egy korábbi művelet már elvégezte.

Először a nyak hornyának fogását végezze el egy Horony művelettel, és annak szélességét adja meg a nyakhorony szélességeként. A felül nyitott fecskefarokhoz vagy reteszhoronyhoz nem kell nyakhorony.

**A posztprocesszálást visszatartó ellenőrzések:** Z irányú mozgás, miközben anyag van a maró fejében vagy fölötte ("moves the undercut cutter in Z with material in or over its head"); a nyak vagy a szerszámbefogó a fej fölötti anyagban ("shank/ holder ... collides with the uncut stock"), amit a hiányzó vagy túl keskeny nyakhorony okoz; a fej vagy a nyak az alkatrész belsejében.

**Gyakori elutasítások:** "entry slot ... mm is too narrow for the ... mm cutter neck" (a belépő horony túl keskeny a maró nyakához); "undercut width ... mm is narrower than the ... mm cutter head" (az alászúrás keskenyebb a maró fejénél); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (a marási szélesség olyan sávokat hagy, amelyeket a szerszám nem ér el); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (a horony-alászúrás fogásait T-horonymaró, reteszhoronymaró, fecskefarokmaró vagy gömbfejű maró végzi).

**Szimuláció:** az előgyártmány nézete a fej és a nyak valós alakját távolítja el, így az alászúrás látszik a teteje alatt. A posztprocesszálás előtt futó programellenőrzés felülről olvassa az előgyártmányt, és az alászúrásnál az előgyártmányt változatlanul hagyja; az alászúrást helyette a fenti ellenőrzések bírálják el.

## Trace

<!-- catalog:examples:start -->
**Példák**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Egy kijelölt láncot követő középvonali pálya felülnézete.](../../../operation-paths.svg#Trace)

**Mire való:** a szerszám középpontjának vezetése pontosan a kijelölt élek mentén, adott mélységben: hornyok, karcolt vonalak, lánc menti vágás. A program nem alkalmaz szerszámeltolást, ezért bármilyen maró vagy kúpos szerszám használható.

**Kijelölések:** nyitott vagy zárt élláncok. **Beállítások:** Top Z, Bottom Z és Stepdown (fogásmélység) 5 a Heights lapon, az előtolások a Feeds lapon. Passes lapja nincs. **Gyakori elutasítás:** "empty trace region", ha semmi használható nincs kijelölve.

Ha 3D alkatrész nélkül szeretné megjelölni az előgyártmányt, helyezzen rá egy vázlatot, és jelölje ki a profilt, egyes láncokat vagy egy réteget. A Trace és az Engrave követi a nyitott és zárt láncokat, és megtartja a köríveket. A szerszám a különálló vonások között felemelkedik. Az ellenőrzés a jelölést az előgyártmányhoz viszonyítva vizsgálja, és megakadályozhatja a posztprocesszálást, ha a fogás nem biztonságos.

A **Geometry > Boundary > Boundaries** határolási beállításnál lévő **Do not touch** modellfelületeket vagy élláncokat véd. Válassza a **Pick protected** lehetőséget, fejezze be a kijelölést, majd nyomja meg az **Apply** gombot. A Trace a forgácsoló szakaszokat a védett elemek körül felosztja, és a belépéseket, a felemeléseket és a gyorsmeneti átkötéseket a teljes szerszám-összeállítással ellenőrzi. A **Clearance** további biztonsági távolságot ad; a teljesen akadályozott fogást a program a megnevezésével utasítja el. Az elutasítás minden olyan védett elemet megnevez, amellyel a szerszám találkozik, nem csak az elsőt, így mindet egy menetben kijavíthatja. Ne vegye fel ugyanazt az elemet a megmunkálandó és a védett kijelölésbe is.

A Trace műveletnek megadható egy **Start point** és egy **Exit point**, amelyet modell X és Y koordinátákkal lehet beírni (ugyanazok a sorok, mint a 2D Contour műveletnél), vagy az MCP `edit_operation` parancsával lehet beállítani. A kezdőponthoz legközelebbi hurkot járja be először, onnan, ahol a pont hozzá kapcsolódik; a kilépési ponthoz legközelebbi hurkot járja be utoljára, és ott áll meg, ahol a kilépési pont hozzá kapcsolódik. A megadott pont csak a zárt hurkok kezdőpontjait és a hurkok sorrendjét változtatja meg, így a fogás ugyanaz, mint pontok megadása nélkül. A program a pontot elutasítja, és az üzenetben megnevezi, ha az elérhetetlen (egy huroktól 1.5 szerszámátmérőnél messzebb van), ha két helytől azonos távolságra van, ha egyetlen zárt hurok nem fogadhatja egyszerre a kezdőpontot és a kilépési pontot, valamint döntött vagy vázlatról kiválasztott Trace műveletnél.

## Engrave

<!-- catalog:examples:start -->
**Példák**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![A jelölés középvonalát követő gravírozási pálya felülnézete.](../../../operation-paths.svg#Engrave)

**Mire való:** ugyanaz a középvonalon haladó mozgás, mint a Trace műveletnél, de a neve szövegek és jelölések V-maróval való gravírozására utal. Jelöléshez az Engrave, funkcionális horonyhoz a Trace műveletet válassza; a pálya ugyanaz.

**Kiválasztás és beállítások:** mint a Trace műveletnél.

A **Geometry > Boundary > Boundaries** alatti **Do not touch** az Engrave műveletre is vonatkozik. Válassza ki a védendő modellfelületeket vagy élláncokat, és állítsa be a **Clearance** értéket, mint a Trace műveletnél. A pálya hézagot hagy körülöttük, és a forgácshornyokat, a szárat és a szerszámtartót távol tartja tőlük, a belépéseknél, a kiemeléseknél és a gyorsmeneti átkötéseknél is. Azt a fogást, amelyhez nincs biztonságos hely, a program elutasítja. A kiválasztás véglegesítéséhez válassza az **Apply** gombot.

Az Engrave is elfogadja a Trace **Start point** és **Exit point** beállítását, ugyanazzal az 1.5 szerszámátmérőnyi hatótávolsággal és ugyanazokkal az elutasításokkal: a kezdőponthoz legközelebbi hurkot marja először, onnan, ahol a pont hozzá kapcsolódik, a kilépési ponthoz legközelebbi hurkot pedig utoljára. Ha a megadott pont **Do not touch** elemekkel együtt, vázlatvonásokból álló Engrave műveletnél vagy döntött (3+2) Engrave műveletnél szerepel, a program elutasítja és megnevezi, nem pedig csendben elhagyja. Pont megadása nélkül a pálya változatlan.

<a id="typed-text"></a>

### Beírt szöveg

Alkatrészszám vagy felirat gravírozásához írja be azt az Engrave oldalon. A **Source** listában válassza a **New text…** elemet. A Source sor alatt megnyílik egy űrlap a következőkkel: a szöveg, a nagybetű-magasság, a betűköz, az előgyártmányon mért X és Y, valamint a szög. A **Pick on stock** az előgyártmány tetején kijelölt pontból tölti ki az X és Y mezőt. Az **Engrave this text** a szöveget profilként az előgyártmány tetejére helyezi, és e művelet Source elemévé teszi, egyetlen visszavonási lépésben.

Az űrlap ugyanazokat a bemeneteket utasítja el, mint a Stock oldal, és mindegyiket megnevezi: üres szöveg, rajzjel nélküli karakter (a kisbetűk is), határértéken kívüli magasság vagy betűköz, illetve hiányzó előgyártmány. Az elutasított szöveg az űrlapon marad, hogy kijavíthassa.

Ha a Source egy beírt szöveg, az **Update text** egyetlen visszavonási lépésben módosítja azt a profilt. Az új hely a profil áthelyezését jelenti; az új szöveg, magasság vagy betűköz ugyanazon a néven újra létrehozza a profilt. A profil szokásos előgyártmányprofil: a **Stock → Profiles** alatt szerepel, és más művelet is használhatja. A frissítés minden olyan műveletnél megváltoztatja, amely használja, és ezeket újra kell generálni. A **Close text** bezárja az űrlapot; az **Edit text** újra megnyitja. Az űrlap az ebben a munkamenetben készített szöveg értékeit ismeri; a projekt újbóli megnyitása után új szöveg készítéséhez válassza a **New text…** elemet.

## V-Carve

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![A kiválasztott körvonal középvonalát követő V-maró csúcsának felülnézete.](../../../operation-paths.svg#VCarve)

**Mire való:** betűk, logók és más zárt alakzatok kifaragása a V-maró kúpjával. A csúcs minden kiválasztott körvonal középvonalát követi, és olyan mélyre megy, amilyen széles az alakzat azon a helyen, így a kúp egyszerre érinti a két falat. Az Engrave helyett akkor válassza, ha az alakzatnak szélessége van, nem csupán egy vonásból áll.

A középvonal a **mediális tengely**: azoknak a köröknek a középpontjai, amelyek beférnek a körvonalon belülre, és érintik annak falait. A körök helyi sugara és a V-maró teljes csúcsszöge határozza meg a csúcs mélységét a Top Z alatt. Például egy 90 fokos V-marónak egy egyenes, 2 mm széles vonásban körülbelül 1 mm mélység szükséges (a pálya kis ráhagyást hagy a falon); keskenyebb vonásban a szerszám a felület felé emelkedik. A **Heights** lapon lévő **Bottom Z** korlátozza ezt a mélységet. Ha a Bottom Z csak 0.5 mm-rel van a Top Z alatt, ennél a vonásnál kitakarítatlan fenék marad, hacsak a **Passes** lapon a **Flat clearing** nincs bekapcsolva. Válasszon zárt körvonalakat és V-marót; az alábbi, a szerszámra és a hiányzó magasságra vonatkozó elutasítások megnevezik, mit kell javítani.

**Szerszám:** élletörő maró (V-maró). A csúcsszöge határozza meg a kúpot, és a forgácshornyának le kell fednie a legmélyebb fogást.

**Kiválasztás:** zárt körvonalak. A V-maró ezeken belül forgácsol.

Ha a forrás a teljes modell, az élletörő maró (V-maró) a modell Top Z magasságában lévő körvonalán belül vesz fogást. Ehhez olyan modellt használjon, amely csak a betűket tartalmazza, és amelyben a betűk minden belső lyuka (például az O betűé) a modell aljáig nyitott. Azt az alkatrészt, amelybe a betűk bele vannak vésve, vagy amelynek a körvonal mellett alacsonyabb sík lapja van, a program elutasítja: a vésés belevágna a kész felső lapjába. Helyette jelölje ki a gravírozás éleit.

Ha a forrás az előgyártmány, a V-maró az előgyártmány körvonalán belül vesz fogást. Az ilyen alkatrészt tartalmazó előgyártmányt a program szintén elutasítja, ha a vésés elég mélyre megy ahhoz, hogy elérje az alkatrészt. Ugyanez igaz arra az alkatrészre, amelynek a Bottom fölött ferde vagy íves lapja van. Az üzenet megnevezi az alkatrészt. Ha csak az alkatrész fölötti előgyártmányt akarja vésni, állítsa a Bottom értékét az alkatrész fölé.

Az előgyártmányon végzett kijelölés, például a felső lapjáé, ugyanezt a szabályt követi, ha a kijelölt terület lefedi egy ilyen alkatrész felső lapját, az előgyártmány mellett kijelölt alkatrészét is. A program kivési a gravírozás éleit és a kiemelkedő betűk körüli háttérfelületet. A Bottom értékét állítsa a gravírozás fenekére vagy a háttérfelületre: a mélyebb Bottom értéket a program elutasítja. A V-marónak a gravírozás falait is követnie kell. Ha egy fal laposabb a V-maró oldalélénél, vagy ha meredek lap áll a kijelölt mélyedésben, a program a V-Carve műveletet elutasítja, és az üzenet megadja a fogás mélységét. A nagyobb szögű V-maró laposabb falat is tud követni. Ahol két fal az alkatrész gravírozásba nyúló sarkánál találkozik, meredekebbeknek kell lenniük az oldalélnél. A Top értékét állítsa a kijelölt körvonal melletti alkatrész magasságára: ha ott az alkatrész magasabb a Top értékénél, a V-maró oldaléle belevág, és a program a V-Carve műveletet elutasítja.

A modell, illetve az előgyártmányban lévő alkatrész rácshálójának mutatnia kell, melyik oldala van kívül. Azt a testet, amelynek lapjai mindkét körüljárással szerepelnek, vagy amelynek héja nyitott, a program elutasítja, mert a benne lévő gravírozás észrevétlen maradhat. A rácshálóban lévő 0.005 mm-nél szélesebb hézag nyitott héjat eredményez. A Bottom fölött zárt üreges teret tartalmazó modellt a program szintén elutasítja. Javítsa a rácshálót, vagy exportálja újra a modellt, vagy jelölje ki a gravírozás éleit. Ugyanez igaz az előgyártmányon végzett kijelölésre, amely lefedi egy ilyen alkatrész felső lapját.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Top Z | a modell teteje (a kezdőmélység) |
| Magasságok | Bottom Z | 2 a Top Z alatt (a csúcs legnagyobb mélysége) |
| Magasságok | Fogásmélység | 5 |
| Fogások | Flat clearing | ki |
| Fogások | Floor stepover | 0.25 (csak bekapcsolt Flat clearing mellett jelenik meg) |

Ahol az alakzat a legnagyobb mélységben szélesebb a kúpnál, a csúcs a Bottom Z szintjén megáll. A Flat clearing ekkor ezt a feneket a fenék marási szélességével síkra marja; kikapcsolt állapotban a széles helyeken megmarad az az anyag, amelyet a kúp nem ér el.

**A legnagyobb fenék-marási szélesség.** A síkbeli kitakarítás elutasítja azt a fenék-marási szélességet, amely teljes mélységű bordát hagyhat. A határ a kúp által a legnagyobb mélységben vett fogás szélességének fele: egy 90 fokos V-maró 2 mm mélyen legfeljebb 1.990 mm-t enged. A hegyes csúcs minden marási szélességnél kis bordákat hagy; megjegyzés nevezi meg őket, ha magasak.

**Gyakori elutasítások:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (a V-Carve a V-maró kúpjával vesz fogást, ezért élletörő maró kell); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (a kúp forgácshornya rövidebb a legnagyobb mélységnél); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (a fenék-marási szélesség olyan sávokat hagy, amelyeket a szerszám nem ér el); "V-Carve needs Top of Part Z: set the height" (adja meg a Top of Part Z magasságot); "this model has a flat floor ... mm under Top beside that outline" (a modellnek a körvonal mellett a Top alatt sík feneke van); "this model closes a hole of that outline under Top" (a modell a Top alatt lezárja a körvonal egyik lyukát); "the model has a body with facets that are wound both ways" (mindkét körüljárású lapok), "with an open shell" (nyitott héj), "with an edge that more than two facets share" (kettőnél több lap közös éle), "with no volume" (nulla térfogat) vagy "that is wound inside-out" (kifordított körüljárás) (ugyanígy a Bottom of Part Z fölötti zárt üreges tér: állítsa fölé a Bottom értékét); "the picked recess has a steep finished face that the V-bit cannot follow" (a kijelölt mélyedésben olyan meredek kész lap van, amelyet a V-maró nem tud követni); "this part stands over Top of Part Z beside the picked area" (az alkatrész a kijelölt terület mellett a Top of Part Z fölé nyúlik).

<a id="2d-chamfer"></a>

## 2D Chamfer

<!-- catalog:examples:start -->
**Példák**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![A letörés felületére felfekvő élletörő szerszám kúpjának metszeti nézete.](../../../operation-paths.svg#Chamfer2D)

**Mire való:** felső él letörése élletörő maróval, egyetlen fogásban: a szerszám kúpja a letörés felületére fekszik fel. 2D éleken, megadott szélességű letöréshez ezt válassza a Deburr helyett.

**Kiválasztás:** azok az élek vagy felületek, amelyek felső éle letörést kap. Olyan kúpos (letörő) szerszám szükséges, amelynek a kúpja megfelel a szögnek.

A zárt hurkokon végzett, nem döntött, nulla csúcseltolású 2D Chamfer műveletnek megadható egy **Start point** és egy **Exit point**, a művelet oldalán és MCP-n keresztül is. Minden hurkot továbbra is teljes körben, a saját irányában mar meg, a belépés és a kilépés a kiválasztott varratpontban történik. Ha a két megadott pont külön hurokra esik, a kezdőhurkot marja először, a kilépési hurkot utoljára. A program elutasítja és megnevezi a következőket: két külön csatlakozási hely egy hurkon, nyitott vagy vegyes szakaszok, vázlatbemenet, döntött szerszám és csúcseltolás.

Nem döntött, előgyártmánnyal rendelkező felfogásban egy elhelyezett DXF-profil vagy a kiválasztott zárt vázlatláncok alkatrészmodell nélkül is vezérelhetik a műveletet. Az **Auto** minden profilon belül az egymásba ágyazást értelmezi: a külső hurkok dudorélek, a lyukak pedig furatélek. Az **Inside** és az **Outside** a megadott anyagoldalt használja. Minden kiválasztott láncnak zártnak kell lennie, és a 0.000001 mm-es rácson nem üres tartományt kell megtartania. Egy nyitott vagy a rácson összeomló lánc miatt a program a teljes kiválasztást elutasítja a lánc megnevezésével, ahelyett hogy az csendben eltűnne egy másik lánc mellől.

A vázlat nem ad engedélyt a megtartandó alkatrészbe való bemarásra. A kúpra, az elérésre, a csúcseltolásra, a biztonsági távolságra és a posztolásra vonatkozó meglévő ellenőrzések érvényesek. A köríves vázlatláncok tűrésen belüli XY ívillesztést használnak, és G2/G3 mozgásként posztolhatók; az egyenes oldalak lineárisak maradnak. Bármely pálya generálása előtt a program minden kiválasztott párt ellenőriz minden csúcseltolásnál és anyagoldalon. Az egybeeső láncok, az egymásnak ellentmondó mintavételezett határolások és a közös élű, egymást tartalmazó láncok elutasítást kapnak, mindkét név megadásával. Másik oldal választása nem kerüli meg az ellenőrzést.

Az ellenőrzés a mintavételezett, rácsra kerekített körvonalakat használja, nem az eredeti görbék közötti pontos viszonyokat. A program elutasítja azt az összefüggő határolást, amely valahol szigorúan egy másik tartományon kívül van, máshol pedig a páronként megengedett értéknél mélyebben annak belsejében, még akkor is, ha a Boole-tisztítás elveszíti a vékony levágott területét. A metszésmélységre és a befelé hatolásra vonatkozó meglévő ellenőrzések is érvényesek. Az érvénytelen vagy túlcsorduló, ellenőrzött rácsaritmetika megnevezett elutasítást ad.

A páronként megengedett érték összeadja mindkét lánc tényleges húrhibáját, az elhelyezési aritmetika tartalékait és a rácshatások miatti 0.000016 mm-t. A kért húrhiba 0.0001 és 0.0005 mm közötti, de az 1,024 (ezerhuszonnégy) lépéses felső korlát miatt egy nagy ív tényleges hibája nagyobb lehet. 0.01 tűrésnél az azonos R4 körök megengedett értéke körülbelül 0.001012884 mm; az azonos R200 köröké körülbelül 0.001898476 mm. A megengedett értéknél kisebb egyes átmetszéseket a program továbbra is elfogadja; nem talál meg minden átfedést.

Az érintkezést és a szigorú egymásba ágyazást a program nem minden esetben fogadja el. Különösen:

- A 0.0001 mm-rel átfedő R4 köröknek lehetnek különálló mintáik, és posztolhatók.
- Egy másikon belülre rajzolt, azt érintő vagy tőle apró hézaggal elválasztott alakzat elutasítást kaphat, ha bármely támogatott görbetípus egyenes szakaszokká való mintavételezése miatt a körvonalak már a rácsra kerekítés előtt átmetszik egymást. 0.01 mm tűrésnél a `(0,0)` középpontú R4 és a `(1.19994,1.59992)` középpontú R2 között a rajzon 0.0001 mm hézag van, a mintavételezett körvonalaik mégis átmetszik egymást, és elutasítást kapnak. Nincs ígért legnagyobb hézag, és nincs garancia arra, hogy minden nagyobb hézag működik; az 1,024 (ezerhuszonnégy) lépéses felső korlátot elérő nagy görbéknek nagyobb lehet a mintavételezési hibája.
- Az apró, valódi egyenes élű érintkezések egybeeső rácshatárolásokra kerekedhetnek, és elutasítást kaphatnak.
- Egy egyenes oldalú alakzat **a rajzolt formájában** belülről érinthet egy másikat, vagy lehet köztük a rácsnál kisebb pozitív hézag, majd a kerekítés után részben kívülre kerülhet. Ha ugyanez az összefüggő körvonal a megengedett eltérésnél mélyebben nyúlik be a belső oldalra, a program elutasítja. Egy kis rajzolt hézag elveszhet; nincs megadva pontos legnagyobb elvesző hézag, és nincs garancia minden érintkező vagy egymásba ágyazott alakzatra. Ez a rácsra kerekítésre vonatkozik, a görbék mintavételezésétől függetlenül. A csak kívülről történő érintéseket, valamint azt a mintavételezett alakzatot, amely a kerekítés után is belül marad, ez a kerekítési korlát nem utasítja el újonnan.

Az egyenes falú, a belül maradó ferde élű, a különálló és az egymásba ágyazott rácsos ellenőrző esetek generálhatók és posztolhatók. Az íves/ferde falú ellenőrző esetek az alapértelmezett és a 0.00001 mm-es összekapcsolási tűrés mellett is posztolhatók. Egy belső, tengelyt érintő körös ellenőrző eset generálható, de a meglévő "cross in XY at shared depth" (XY-ban keresztezik egymást közös mélységben) észrevétel megakadályozza a posztolását. A rácson kívüli belső ferdeséget és a nem mintavételezett irányban lévő belső körérintést a program elutasítja. Ezek konkrét ellenőrző esetek, nem jelentenek ígéretet minden, ugyanilyen általános leírású rajzra. Tekintse át a megnevezett elutasítást és a generált mozgást; a generálás önmagában nem garantálja, hogy a posztolás engedélyezett.

Nullától eltérő csúcseltolásnál a program a lánc nevével utasítja el azt az eltolt vezetőpályát is, amely átfed egy szomszédos kijelölt vezetőpályát; a meglévő biztonságitávolság-ellenőrzést a mintavételezés megengedett eltérése nem lazítja. A meglévő eltolásisáv-vizsgálatnak rácskorlátja is van: a rácsnál kisebb sávátfedés vagy hézag a kerekítés során eltűnhet. Az X=0 és X=2 helyen lévő falaknál és 1.0000002 mm minimális kúpsugárnál egy elméleti 0.0000004 mm-es sávátfedés a rács felbontása alatt van. Az új kijelölés-ellenőrzés nem változtat ezen a meglévő korláton. A **Boundary** határolási beállításokat hagyja az alapértelmezett értéken: a letörés kúpja a kijelölt falon fekszik, ezért a vezetőpályája nem tolható el és nem vágható le. Ez a meglévő elutasítás a modellből és a vázlatból vett forrásokra egyaránt érvényes; válasszon helyette más láncokat.

MCP-n keresztül adja meg a profilt a(z) `add_operation` forrásaként, vagy a(z) `list_features` és a(z) `set_operation_geometry` segítségével jelölje ki a lánc- vagy rétegazonosítóit. Az oldal és az irány továbbra is a művelet paramétere. Posztolás előtt generáljon és ellenőrizzen. A mentés és az újranyitás megőrzi a kijelölt láncokat és a pályát. Az új, csak a vázlat alapú letörésre vonatkozó bélyegzőtag elavulttá teszi a korábbi PR-buildekkel mentett pályákat, ezért egy régi, átfedő pálya nem posztolható pusztán azért, mert a bemenetei változatlanok. Generálja újra az új kijelölés-ellenőrzésekkel. A vázlat alapú letörés ezenkívül minden felhasznált rajz pontos primitív geometriájáról is ujjlenyomatot készít, rajzonként egyszer. Ha egy rajzot azonos néven lecserél, a régi pálya többé nem maradhat aktuális csak azért, mert a láncazonosítói változatlanok. Ugyanennek a rajznak bármely más részét szerkesztve a művelet szintén elavulttá válhat; generálja újra. A kijelöléshez használt láncazonosítók stabilak maradnak. A modell alapú letörés, a sorjázás és a többi művelet bélyegzői nem változtak.

Ha egy szilárdtestmodell élhurkának csak egy részén szeretne letörést készíteni, jelöljön ki egy vagy több nyitott láncot. Az összekapcsolódó kijelölések egy bejárást alkotnak. A különálló láncok külön bejárást kapnak. A maró minden bejárásba az anyagmentes oldalon lép be, és ott is lép ki belőle. Minden bejárásnak szüksége van modellfalra a letörés mélységében. Ha a(z) **Top of Part Z** a kijelölt él fölött áll, és alatta a letörés mélységében nem található fal, a bejárás helyette a közvetlenül a kijelölt él alatti falat olvassa be, a kúp pedig magának az élnek a magasságából dolgozik. Az a bejárás, amelynek egyik helyen sincs fala, elutasításra kerül: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (a kijelölt nyitott letörési élnek nincs modellfala a programozott letörési mélységben). Nyitott láncoknál hagyja kikapcsolva a területet alakító **Boundary** határolási beállításokat.

A Geometry fülön lévő **Do not touch** megvédi a modellfelületeket vagy élláncokat a 2D Chamfer művelettől. Válassza a **Pick protected** lehetőséget, jelölje ki az elemeket, majd kattintson a(z) **Apply** gombra. A **Clearance** további távtartást ad. A többi határolási beállítás továbbra sem érvényes. A kúp vezetőpályája a kijelölt él, ezért a program nem mozdítja el és nem vágja le egy elem körül. Minden fogást, bemerülést és összekötő mozgást a teljes szerszámmal szemben ellenőriz: a kúppal, a fölötte lévő forgácshornyokkal, a szárral és a szerszámtartóval. A kúpot kúpként veszi figyelembe, nem a köré írt hengerként. Álló felfogásnál a gyorsmeneti összekötések a védett elem fölött emelkednek át. Az a vezetőpálya, amely még így is a biztonsági távolságnál közelebb kerül, név szerint elutasításra kerül (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), és semmi sem posztolódik. Jelöljön ki nyitott láncokat, hogy csak azokon az éleken készítsen letörést, amelyek kellő távolságban maradnak. Magának a letört élnek a felülete nem védhető: a kúp belemar, és az elutasítás megnevezi.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Letörés szélessége | 0.8 |
| Geometry | Letörés szöge | 45° |
| Geometry | Oldal | Auto |
| Geometry | Tűrés | 0.01 |

A fenék nincs külön beállítva: a szélességből és a szögből következik. Nincs Passes füle.

**Gyakori elutasítások:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (a letörési művelet a felületet a szerszám kúpjával munkálja meg, ezért élletörő maró szükséges); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (a letöréshez meghatározott kúpszög kell, a megnevezett szerszámé pedig más); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (a kúp forgácshornyának hossza kisebb, mint az a mélység, amelyben ez a felület van).

Modellforrásból származó zárt fogásnál a 2D Chamfer (letörés) körinterpolációval (G2/G3) írja ki az íveket, ahol az illesztés a tűrésen belül marad.

## Circular

<!-- catalog:examples:start -->
**Példák**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Egy kör alakú zsebet kimunkáló koncentrikus fogások felülnézete.](../../../operation-paths.svg#Circular)

**Mire való:** adott középpontú és sugarú kör alakú zseb gyűrűkben történő kimarására, sík vagy kupolás fenékkel (**Vault - dome floor**). Akkor válassza a Pocket helyett, ha a kör egy méret, nem pedig egy modellfelület.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Középpont X / Középpont Y | 0 / 0 |
| Geometry | Sugár | 25 |
| Geometry | Boltozat - kupolás fenék | ki |
| Fogások | Marási szélesség / Ráhagyás | 3 / 0 |
| Magasságok | Fogásmélység | 5 |
| Ráállás / leállás | Belépés | Bemerülés, csavarvonal sugara: 1 |

A sík fenekű Circular művelet egy szint összes gyűrűjét egyetlen bejárásban, mélységben marja ki, szintenként egy belépéssel, a **Pass starts at** sorrend első gyűrűjén. Az egyik gyűrűtől a következőig az összekötés radiális előtolás a fogás síkjában, amelynek szabad voltát a gyűrűszabály igazolja, így a szerszám nem emelkedik ki és nem lép be újra minden gyűrűnél. Ha egy összekötés szabad volta nem igazolható, a szerszám helyette kiemel, és a pályához fűzött megjegyzés megnevezi az okot. A gyűrűk sugarai és az egyes gyűrűk ívei nem változnak.

A sík fenekű Circular művelethez megadható egy kezdőpont és egy kilépési pont (a Geometry fülön, vagy kattintással a nézetablakban). A program mindegyik pontot a kör közepéből induló félegyenesként értelmezi; csak az X és Y koordinátájuk számít. A **Pass starts at** sorrend első gyűrűje a kezdő félegyenesen indul, és minden következő gyűrű az ellentétes félegyenesen kezdődik. Az utolsó szinten az utolsó gyűrű egy teljes kört mar, majd a fogás irányában továbbhalad a kilépési félegyenesig. A középpontban vagy a körön kívül lévő pontot, illetve a boltozatos vagy a döntött Circular műveleten megadott pontot a program név szerint elutasítja. Ha nincs pont megadva, a pálya nem változik.

**Perpendicular** leállás esetén minden szint utolsó gyűrűje a forgácsoló előtolással, egyenesen a kör közepe felé hagyja el a falat, mielőtt a szerszám kiemel. A leállási mozgáshoz túl kicsi gyűrűben nincs hely az oldalirányú elhagyásra: ott a szerszám egyenesen felfelé, előtolással jön ki a saját fogásából, és ezt a pálya jelzi. Ha nincs leállás beállítva, a pálya nem változik.

A kiemelt összekötés a kiválasztott Ramp vagy Helix szerint jön vissza. Ahol ez nem lehetséges, a szerszám helyette bemerül. Ha ez a bemerülés olyan függőleges térrészbe lép, amelyet egyetlen korábbi fogás sem munkált ki, a pálya `EntryStandIn` figyelmeztetést ad (minden ilyen bemerülést megszámolva), a megjegyzés pedig ezt írja: "plunged into material at the plunge feed" (anyagba merült a bemerülési előtolással). A figyelmeztetés csak tájékoztató jellegű: a posztolást nem tartja vissza. A nem középen forgácsoló szerszám soha nem kap ilyen bemerülést; a kiemelt összekötései csavarvonalon jönnek vissza. Az a középpont, amely a mikron törtrészével tér el a mikronos rácstól, ugyanúgy a síkban köti össze a gyűrűit, mint bármely másik.

A **Vault** fenék megtartja a gyűrűnkénti sorrendet: minden gyűrűnek saját mélységlépcső-sora van, és a Circular függőlegesen felemelkedik a(z) **Heights** fülön beállított **Clearance** biztonsági távolság síkjáig, ott átmegy, majd belép a következő gyűrűbe. Például ha a Top Z értéke 0, a Clearance Z pedig 10 mm, a boltozat gyűrűi közötti átállás a Z 10 magasságban történik, még akkor is, ha a gyűrűk a Z 0 alatt forgácsolnak. A "clearance plane below the first cut level" (a biztonsági sík az első fogásszint alatt van) esetet a program elutasítja; generálás előtt emelje meg a Clearance értéket.

**Gyakori elutasítások:** "circle radius must be positive" (a kör sugarának pozitívnak kell lennie); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (a marási szélesség nem haladhatja meg a maró sugarát, különben az utolsó gyűrű megmunkálatlan magot hagyhat).

## Menet

<!-- catalog:examples:start -->
**Példák**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![A csavarvonalas szerszámmozgás nézete egy belső menet körül.](../../../operation-paths.svg#Thread)

**Mire való:** belső menet marására csavarvonalas menetmaróval. Akkor válassza menetfúró ciklus helyett, ha nagy a menet, kemény az anyag, vagy a gép orsója nem képes merev menetfúrásra. A menetemelkedést a szerszám adja meg.

**Kijelölések:** furatok, amelyeket a(z) **Detect holes** keres meg. Szerszám: menetmaró (a menetemelkedést tartalmazó menetfúró típusú szerszám).

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Bottom Z | minden furat saját feneke (a felülírás nem kötelező) |
| Fogások | Radiális fogásvétel fogásonként | 0.1 |
| Előtolások | Egyenirányú marás | be (jobbos menet) |

**A homloksüllyesztés alatti menetet** a program a homloksüllyesztés fenekétől lefelé marja, az alatta lévő szűkebb furatban. Három esetet név szerint, a furat X Y koordinátáival utasít el: olyan furat, amely nem halad megszakítás nélkül a menet fenekéig ("thread milling cuts only a bore it can see", azaz a menetmarás csak a látható furatban forgácsol); olyan menet, amely benyúlik a lépcsőbe, ahol a szűk furat a menet feneke fölött egy menetemelkedésnél sekélyebb; valamint olyan lépcső, amely a menet legnagyobb átmérőjén belül áll, ahol a maró fogai belemarnának.

**Az átmenő furatba** a menet a kilépésig készül. A maró a **Break-through** értékkel (Heights lap) fut túl a kilépésen. Az alapértelmezés egy osztás, illetve 4-nél több bekezdésű menetnél a menetemelkedés negyede, mert a ráállás íve a menetemelkedés negyedét emelkedi, mielőtt a menet elkezdődik. Ha ennél az emelkedésnél rövidebb túlfutást ad meg, a művelet megjegyzése megadja, hogy a furatból a kilépésnél mennyin nincs menet. A marónak ennyi szabad helyre van szüksége az alkatrész alatt.

**Gyakori elutasítások:** "thread milling needs at least one hole" (a menetmaráshoz legalább egy furat szükséges); "a thread mill needs a positive pitch to time its helix against" (a menetmarónak pozitív menetemelkedés kell, amelyhez a csavarvonalát igazítja); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (a fogásvétel nulla és az ehhez a menetemelkedéshez tartozó menetmélység között kell legyen); "the thread at (...) reaches into the step ..." (a menet belenyúlik a lépcsőbe); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (a menet feletti lépcső a menet külső átmérőjén belülre esik).

## Fúró

<!-- catalog:examples:start -->
**Példák**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Egy tengelyirányú fúrólöket és visszahúzás oldalnézete.](../../../operation-paths.svg#Drill)

**Mire való:** fúrás, központfúrás, menetfúrás és furatesztergálás fix ciklusokkal. A **Detect holes** a modellből tölti fel a furatlistát; az új fúróművelet üresen indul, és amíg nincsenek benne furatok, nem hajlandó generálni.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | R sík (itt kezdődik az előtolás) (MCP-ben `top_z`) | a modell teteje + 2 mm |
| Magasságok | Bottom Z | minden furat saját feneke; egy érték megadásához: **Override the hole floors** |
| Fogások | Ciklus | Auto: a szerszám dönt (a menetfúró menetet fúr, a kiesztergáló rúd furatot esztergál, a fúró az anyagban mért mélység és a saját átmérője aránya alapján választ); vagy Központfúrás, Fúrás, Mélyfúrás, Menetfúrás (merev), Furatesztergálás, Hátoldali furatesztergálás, Menetfúrás (úszó tartóval), Dörzsárazás, Finom furatesztergálás, Mélyfúrás (teljes visszahúzás), Menetfúrás (merev, forgácstörés) |
| Fogások | Mélyfúrási fogásmélység | Auto (a ciklus szerint) |
| Fogások | Várakozási idő a fenéken | 0 s |

Szerszámok: fúró, menetfúró vagy kiesztergáló rúd.

Az MCP-ben (`add_operation`, `edit_operation` és `list_operation_types`) a `top_z` a fúróciklusok R síkja: az a magasság, ahol a gyorsmenet véget ér és az előtolásos mozgás kezdődik, nem pedig a furat szája. Az új fúróművelet a `top_z` alapértékét a modell teteje fölött 2 mm-rel állítja be, így a szerszám a felülettől elemelve közelít, és a menetfúró ráfutási utat kap. Ha az R síkot egy furat tetejére állítja, a CamCraft akkor is generálja és posztprocesszálja a műveletet, és egy megjegyzést (`R plane on hole top:`) fűz hozzá, amely figyelmeztet, hogy nincs megközelítési hézag, illetve a menetfúrónak nincs ráfutási útja.

Az Auto minden furat mélységét a furat szájától méri, nem az R síktól. Az R sík és a furat közötti levegő nem számít bele. A fúró egy átmérőnyi anyagmélységig a Drill ciklust (`G81`) kapja, négy átmérőig a forgácstöréses Peck ciklust (`G73`), azon túl pedig a teljes visszahúzásos mélyfúró ciklust (`G83`). Válassza a **Deep peck (full retract)** lehetőséget, ha bármely furatnál `G83` ciklust szeretne, például ragadós anyagban, amelyben a forgács feltorlódik.

Válassza a **Tap (rigid, chip break)** lehetőséget (MCP-ben `chip_break_tap`) olyan menetfúráshoz, amelynél a menetfúrónak mély furatban vagy szívós, hosszú forgácsot adó anyagban törnie kell a forgácsot. A menetfúró egy **Peck depth** értéknyi fogást vesz, visszahajt a menetből, majd tovább forgácsol. Ez csak olyan vezérlőn biztonságos, amely a menetfúró visszahajtása közben is szinkronban tartja az orsót és az előtolást. Ezért soha nem automatikus, és meg kell adni hozzá a mélyfúrási fogásmélységet: az Auto értéket a program elutasítja, és az üzenet megnevezi. Csak a Fanuc posztprocesszor írja ki, `Q` címként a `G84` mondatban, `M29 S` után, és csak akkor, ha a **Rigid tap M29 before G84** opciója be van kapcsolva. Minden más posztprocesszor elutasítja a műveletet, megnevezi azt, és nem ír fájlt. Azt, hogy az egyes visszahajtások meddig tartanak, a vezérlő dönti el (rövid távolságig vagy az R síkig; Fanuc 5200-as paraméter, 5. bit). A szerszámpálya és a szimuláció minden visszahajtást az R síkig mutat, vagyis a kettő közül a hosszabbat.

A fúrás elutasítja a nem véges átugrási magasságot, fenékértéket, fúrási lépést vagy kiszámított fenékértéket, és megnevezi azt, még a fúrási lépések tervezése előtt. A Cross Drill emellett az előtolásos mozgásba vezető minden gyorsmenetet ellenőriz az előgyártmány sugarához képest, és elutasítja azt a gyorsmenetet, amely keresztezi az orsót, vagy a fúró élét az előgyártmány sugarán belülre viszi.

A keresztfuratok hajtott szerszámos munkát jelentenek: esztergagép vagy revolverfejes eszterga-maró központ kell hozzájuk. Maró-, plazmavágó, vízsugaras, lézer-, huzalszikra- vagy tömbszikra-gépen a **Generate** elutasítja a Cross Drill műveletet, és megnevezi azt ("cross holes are live-tooling work - the mounted machine is a ... with no turret", azaz a keresztfuratok hajtott szerszámos munkát jelentenek, a felszerelt gépen pedig nincs revolverfej). Marógépen a **Detect holes** kihagyja a sugárirányú furatot, és közli, hol van és mi a teendő: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (a sugárirányú furat kimaradt: a gép revolverfej nélküli marógép, ezért a furatot olyan felfogásban fúrja ki, amelyben a fúró szemből éri el).

A keresztfúrás csökkentett pontosságú modellt is használhat, ha a rácsháló hibája még pozitív ellenőrzési tűrést hagy. A CamCraft a hiba figyelembevételéhez megnöveli az előírt távtartást, belépést, elérést és a szerszámtartó biztonsági távolságát. Az alkatrész és a sugárirányú gyorsmenetek ellenőrzését is szigorítja. Ha a hiba a teljes tűrést felemészti, importálja újra a modellt nagyobb lépéskerettel.

A **Bore** ciklusnak (expanded bore: előtolással be, majd gyorsmenettel ki) a visszahúzás előtt orsómegállás kell. A Heidenhain, a TinyG és a Carvera erre nem képes, ezért elutasítják, akár van várakozási idő, akár nincs: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (a furatciklushoz a gyorsmeneti visszahúzás előtt orsómegállás szükséges; ez a posztprocesszor nem támogatja, ezért elutasította, és nem írta ki). A közönséges fúrás ezeken a posztprocesszorokon továbbra is elérhető. Válasszon másik posztprocesszort vagy másik ciklust.

A furatfelismerés a külön lemezekben lévő egytengelyű furatokat külön kezeli. Két olyan furat, amely egy zárt üregen át egy vonalba esik (a fal szélesebb, mint a két oldalán lévő falak, így egyenes szerszám egyik végéről sem éri el), két külön furat, mindkettő az üregnél végződő, nem átmenő furat, és nem egyetlen, a levegőn átvezető lépcsős átmenő furat.

A Fúró, a Furat és a Menet műveletnél minden Start point és Exit point csoportban van egy **Pick** gomb: egy furatra kattintva az adott furat középpontja kerül be. Ha nem furatra kattint, semmi sem kerül be, és ezt az állapotsor jelzi. A menetet fúró fúróművelet (**Tap (rigid)**, **Tap (floating holder)**, vagy Auto menetfúróval) elutasítja azt a furatot, amelyet semmi sem fúrt ki. A CamCraft beolvassa a nyers előgyártmányt a menet magkörén belül, a tetejétől a menetfúró legalsó pontjáig, valamint azt az anyagot, amelyet a felfogás korábbi műveletei hagynak ott, ahol a nyers előgyártmány útban van. A még zárt furatot a program elutasítja, és megnevezi, a helyzetével, az útban álló magassággal és a kifúrandó magátmérővel együtt: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (a menetfúrás elé vegyen fel legalább a magátmérőnek megfelelő, a menetfúrásnál mélyebb fúróműveletet). Ha előtte nem történt fogás, vagy az előtte futó program nem olvasható, a furat nem számít nyitottnak. Az előgyártmány nélküli felfogást a program soha nem tekinti üres térnek (levegőnek), ezért ott csak az előtte futó program nyithatja meg a furatot. Ha a fúróműveletet a menetfúrás mögé helyezi, a menetfúrás elavultnak lesz jelölve.

A Fúró, a Furat és a Menet művelet már nem jelez minden mozgásnál kontúrsértést, ha egy nem átmenő furatnak vékony feneke van egy alatta lévő nyílás fölött, és a szerszám elfér a furatban. A vékony fenék miatt az alatta lévő nyílás már nem jelenik meg a furat falaként. A furatban álló fal, például egy D alakú furat lapja, vagy a megadottnál szűkebb modellfurat továbbra is visszatartja a posztprocesszálást.

**Gyakori elutasítások:** "no holes to drill" (nincs kifúrandó furat); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (a fúró csúcsa a kért mélység előtt acélba ütközik; igazítsa a mélységet és a méretet a modellhez); "tap leaves no thread core" (a menetfúró nem hagy menetmagot); menetfúrás ki nem fúrt furatba.

## Furat

<!-- catalog:examples:start -->
**Példák**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Körinterpoláció nézete egy furat belsejében.](../../../operation-paths.svg#Bore)

**Mire való:** furat kinagyolása és simítása a furatnál kisebb szármaróval. A **Rings** stratégia a széles furatokat koncentrikus gyűrűkben, szintenként forgácsolja: minden szinten a szerszám középen merül le, sugárirányú mozdulatok nyitják meg az egyes gyűrűsávokat, és az utolsó gyűrű simítja a falat. A **Helical** stratégia a süllyesztést vagy a szerszámátmérő legfeljebb kétszereséig terjedő furatot bemerülés nélkül forgácsolja ki (lásd alább). Ha nincs megfelelő méretű kiesztergáló rúd, a fúróművelet kiesztergáló ciklusa helyett a Furat műveletet válassza.

**Kijelölés:** furatok, amelyeket a **Detect holes** keres meg.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Fogásmélység (Helical esetén a csavarvonal menetemelkedése) | 5 |
| Magasságok | Bottom Z | minden furat saját feneke |
| Fogások | Stratégia | Rings (szintenként) |
| Fogások | Rugózó fogás (csak Helical esetén) | ki |
| Fogások | A fogás kezdőhelye (csak Rings esetén) | Auto |
| Fogások | Ráhagyás | 0 |
| Fogások | Tűrés | 0.01 |

A **Pass starts at** a gyűrűk sorrendjét állítja be minden szinten. Az **Auto** középről kifelé forgácsol, és a falon fejezi be. A furatnak nincs belső fala, ezért az **Inside** ugyanezt a sorrendet adja. Az **Outside** először a fal melletti gyűrűt veszi le fogással, majd befelé halad a közép felé. Minden szint továbbra is a középen végzett bemerüléssel kezdődik.

**Gyakori elutasítások:** "boring needs at least one hole" (a furatesztergáláshoz legalább egy furat szükséges); "clearance plane below a hole entry" (a biztonsági távolság síkja egy furat belépése alatt van).

Nem átmenő furatnál a gyűrűk távolsága a maró fenéknél érvényes elérését veszi alapul, így a sarokrádiuszos maró nem hagy belső bordát a fenéken. A kis furatoknál egyetlen gyűrű marad, ha annak fenéksávjai összeérnek. Ha egy terv 4,096 (négyezer-kilencvenhat) gyűrűnél többet igényelne, a program még a generálás előtt elutasítja; ellenőrizze a furat és a szerszám méreteit.

A Furat oldalon van egy **Entry** csoport: bemerülés (ez az alapérték), **Ramp** vagy **Helix**. A megközelítési rámpa- és csavarvonalszög korlátozza minden süllyedést. A rámpás vagy csavarvonalas belépés egészen a szerszámnál 0.025 mm-rel szélesebb furatig működik. Az Arc belépést a program elutasítja, és az üzenet megnevezi.

A Furat művelet **Ramp** belépése cikcakkban halad az első sugárirányú söprés mentén. A be nem állított belépési szög 3 fokot jelent. A külön megadott átkötési szög nem teszi meredekebbé. Ha a söprés túl rövid, a pálya jelzi, hogy helyette bemerülést alkalmaz a bemerülési előtolással; a gyűrűre való visszasüllyedést a belépési megjegyzések szintén megnevezik.

### Helical stratégia

A Passes lapon állítsa a **Strategy** beállítást **Helical** értékre. A szerszám minden furatnál a biztonsági távolság magasságában a furat fölé áll, majd lesüllyed az anyag feletti bemerülési magasságra. Ezután onnan a furat fenekéig egyetlen folytonos csavarvonalban vesz fogást úgy, hogy a maró éle a kész falon halad. A fenéken egy teljes, sík kört tesz meg, hogy eltávolítsa a rámpa után maradt lépcsőt. Ezután a faltól a középpontba áll, és visszahúzást végez. A **Spring pass** egy második kört ad hozzá a fenéken, további mélység nélkül. Átmenő furatnál a csavarvonal az átfutás mértékével a furat feneke alá is folytatódik.

A Heights lapon a fogásmélység neve **Helix pitch**: ez a süllyedés a csavarvonal egy-egy fordulatánál. Az irányt a Feeds lap **Climb milling** beállítása határozza meg (egyenirányú marásnál az óramutató járásával ellentétes, G3). A csavarvonal a Lead-in (ráállás) lap rámpa-előtolását használja, ha megad ilyet, egyébként a forgácsoló előtolást. Ha a Lead-in lap **Engagement** korlátja be van kapcsolva, a csavarvonal előtolása és a fenéken megtett első kör előtolása a korláthoz igazodik, és ezt a pálya megjegyzései jelzik. A kisimító fogás megtartja a forgácsoló előtolást. A Lead-in lap szintek közötti összekötései nem érvényesek, mert a csavarvonalnak nincsenek szintjei.

Egyetlen csavarvonal csak akkor tisztítja ki a feneket, ha a maró belső éle eléri a középpontot. Síkvégű szármaróval a legnagyobb furat a szerszámátmérő kétszerese (plusz a ráhagyás kétszerese): egy Ø6 szármaró legfeljebb Ø12 furatban vesz fogást. A **Detect holes** a szélesebb furatot kihagyja, és megnevezi. Ahhoz a furathoz használja a Rings stratégiát vagy nagyobb szerszámot.

A nem középen forgácsoló marónak a tengelyénél forgácsolatlan magja van (az átmérőjének negyede, ugyanaz a szabály, mint bemerülésnél). A csavarvonal csak akkor vesz fogást a furat tengelyénél, ha a falon futó kör legalább ennyire marad tőle, ezért az ilyen maróhoz tartozó legkisebb furat a maró átmérője plusz az átmérő fele (plusz a ráhagyás kétszerese): Ø6 szármaróval Ø9. A középen forgácsoló szerszámra nincs ilyen korlát.

A **Pass starts at** nem érvényes a Helical stratégiánál, mert a furatonkénti egyetlen csavarvonalnak nincs gyűrűsorrendje. Hagyja **Auto** értéken.

Példa: egy M6-os homloksüllyesztés, Ø11 x 7 mély, Ø6 síkvégű szármaróval és 1 mm menetemelkedésű csavarvonallal. A szerszám a csavarvonalat az anyag felett 2 mm-rel kezdi (ez az alapértelmezett bemerülési magasság), és kilenc fordulatot tesz a fenékig. Ezután egy körben fogást vesz a fenéken.

**A Helical elutasításai:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (a furat túl széles egyetlen csavarvonalhoz: a csavarvonal magot hagy a fenéken); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (a csavarvonal túl meredeken süllyed: csökkentse a fogásmélységet, vagyis a csavarvonal menetemelkedését; az érték lefelé van kerekítve, így a látható formában beírhatja). A 15 foknál meredekebb csavarvonal már közel van a bemerüléshez. Ez olyan furatban fordul elő, amely csak kicsit szélesebb a szerszámnál. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (a furat túl kicsi a nem középen forgácsoló maróval készített csavarvonalhoz); "Pass starts at ... is not available with the Helical strategy" (ez a beállítás nem érhető el a Helical stratégiánál).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
