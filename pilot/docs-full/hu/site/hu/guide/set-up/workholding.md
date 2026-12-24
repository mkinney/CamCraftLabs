+++
title = "Munkadarab-befogás és befogókészülékek"
description = "Satuk, lemezek, tartozékok, tokmányok és importált befogókészülékek, valamint az, hogy az ellenőrzések mit tesznek velük."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A befogókészülék olyan acél, amelybe a gép nem ütközhet bele. A CamCraft bevonja az ütközésvizsgálatokba: a posztolás előtti ellenőrzés élőben olvassa a befogókészülékeket, így azt a szerszámot vagy szerszámtartót, amely nekiütközne egy satupofának vagy leszorítónak, még bárminek a posztolása előtt elutasítja, és megnevezi. A munkadarab-befogás modellezése teszi az ellenőrző szimulációt megbízhatóvá. A befogókészüléket soha nem munkálja meg a program; az a művelet, amelynek forrása befogókészülék, elutasításra kerül.

Az alábbiak mindegyike a felfogás {{ <icon name="tree-fixture" /> }} **Fixtures** csomópontjánál adható hozzá a böngészőben (minden felfogásnak megvannak a sajátjai), és minden elhelyezés vagy szerkesztés egyetlen visszavonási lépés. Minden művelethez tartozik egy MCP eszköz (tool) is, amelynek neve az egyes fajtáknál szerepel.

## Beépített satuk

Az **Add built-in vise…** párbeszédablakot nyit meg egy méretlistával (pofaszélesség) és egy **5-axis self-centering** listával. A normál satunak egy álló és egy mozgó pofája van; az önközpontosító satu mindkét pofát a közepe felé zárja, így az előgyártmány középen helyezkedik el. A **Place** a satut a gépre helyezi, a felfogás előgyártmányához való illesztéssel: a párbeszédablak az elhelyezés előtt megmutatja, hová kerül a satu és mennyire nyílnak a pofák, vagy jelzi, hogy a felfogásnak még nincs előgyártmánya (ekkor felkínálja az **Open the Stock page** lehetőséget). Ha a **Fit to the stock** be van jelölve, a **Turn about Z (yaw)** negyedfordulatokat fogad el (`0`, `90`, `180` vagy `270` fok), így a pofák Y vagy X irányban szoríthatnak; ha az előgyártmány az aktuális elforgatásnál túl széles, de 90 fokos elforgatással elférne, az elutasító üzenet megnevezi ezt az elforgatást.

A satu sorában a **Jaw opening** a **Set opening** gombbal a nyitást szerkeszti, az **Open to stock** pedig a mozgó pofát az előgyártmányra zárja. MCP: `add_builtin_vise` (opcionális `turn_deg` paraméterrel, ha a `fit_to_stock` értéke true), `set_vise`.

## Tartozékok

Az **Add accessory…** párhuzamos alátéteket, 1-2-3 hasábot, lépcsős alátétet, leszorítóvasat vagy lágy pofát ad hozzá; mindegyik néhány, később is szerkeszthető méretből jön létre. MCP: `add_accessory`, `set_accessory`.

A lágy pofa kilenc szabványos előbeállítás egyikéből is kiindulhat: 4 in-es pofák 4 x 2 x 1 és 4 x 1.5 x 1 méretben, egy 5 in-es pofa 5.2 x 2 x 1 méretben, 6 in-es pofák 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 és 6 x 2.5 x 1 méretben, valamint 8 in-es pofák 8 x 3 x 1 és 8 x 3 x 1.5 méretben (hossz x magasság x vastagság, hüvelykben). A lista a kényelmet szolgálja, nem gyártói katalógus. A pofa a csavarjai tengelytávolságát, a csavart (legfeljebb 40 karakteres egyszerű szöveg) és az anyagát is rögzíti, amely `aluminum` vagy `steel` lehet. A csavarok tengelytávolságának pozitívnak és a pofaszélességnél kisebbnek kell lennie. Az anyagot egyelőre semmi sem olvassa ki. Az MCP `add_accessory` elfogadja a `preset` paramétert; a `add_accessory` és a `set_accessory` elfogadja a `bolt_centres`, `screw` és `material` paramétert. A régebbi projektek változatlanul töltődnek be.

![Beépített hat hüvelykes satu párhuzamos alátéteken fogja az előgyártmányt, a síkmarás és a kontúrmarás szerszámpályái elkerülik a pofákat](../../../images/guide/workholding-vise-toolpath.png)

Ugyanez a párbeszédablak esztergatokmányt is hozzáad: 3-pofás tokmányt, 4-pofás tokmányt vagy patronos tokmányt. Ha a **Fit to the stock** be van jelölve, a tokmány a felfogás kör keresztmetszetű előgyártmányára zár, homloklapja pedig az előgyártmány alsó oldalánál van; a jelölőnégyzet bejelölve nyílik meg, ha az előgyártmány kör keresztmetszetű. A pofás tokmánynak két további beállítása van:

- **Grip**: **Outside** (a pofák a munkadarabra zárnak) vagy **Inside (in a bore)** (a pofák a munkadarab furatában nyílnak szét; a befogási átmérő ez a furat, és a pofák onnan befelé nyúlnak). A belső befogást pozíció megadásával kell elhelyezni, mert az előgyártmány nem adja meg a furatát.
- **Step height** és **Step depth**: lépcsős pofák. A munkadarab a lépcsőn ül, ezért az illesztett tokmány homloklapja a lépcsőmagassággal az előgyártmány alatt áll. Sima pofákhoz hagyja mindkettőt 0 értéken.

## Felfogólapok és moduláris satuk

Az **Add fixture plate…** raszteres (szerszámozási) felfogólapot ad hozzá: méret, furatosztás, az első furat eltolása és menet. A raszter helyeit a táblázatkezelők celláihoz hasonlóan nevezi el a program. A lap sora felkínálja az **Add mod vise pair…** lehetőséget: egy álló pofatömböt és egy állíthatót, amelyek a kiválasztott raszterfuratokhoz vannak csavarozva, a **Place pair** gombbal. Az **Edit jaw block…** ablakban a **Set figures** és a **Re-fit to stock** található. Importált lapnak a rasztere felismertethető. A beépített lapok tömörként vannak megrajzolva (a furatok kitöltve), ami az ellenőrzések szempontjából a biztonság javára szolgál. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Importált befogókészülékek és a könyvtár

Az **Import fixture…** egy rácsháló- vagy STEP-fájlt olvas be befogókészülékként. A gyártói modell lépései (mértékegység-ellenőrzés, tájolás, elhelyezés) a [gyártói befogókészülékekről szóló oldalon](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md) találhatók. A **Save fixture to library…** eltárolja a befogókészüléket (mielőtt egy azonos nevű bejegyzést lecserélne, rákérdez), az **Insert from library…** pedig egy eltárolt befogókészüléket helyez el egy másik felfogásban vagy dokumentumban. MCP: `add_fixture`.

A könyvtárablakok felül a könyvtárfájlt mutatják, a gombjaik pedig rögzített láblécben maradnak. A **Save fixture to library** ablakban a felfogás minden befogókészülékéhez tartozik egy jelölőnégyzet, továbbá egy **Placed by** választó (**Model origin** vagy **Bottom centre**) és egy opcionális **Note**. A **Insert from library** felsorolja a mentett befogókészülékeket a rácshálójuk háromszöglapjainak számával és a megjegyzésükkel, és bekéri azt a bázist (X, Y, Z és három elforgatás), ahová a befogókészülék a felfogásban kerül. A **Replace in the library** és a **Delete from the library** kérdés az ablak fölött nyílik meg: a törlés a könyvtárfájlt módosítja, és nem vonható vissza. Az Enter egyik kérdésre sem válaszol; kattintson a **Replace** vagy a **Delete** gombra, a Cancel vagy az Escape pedig nyitva hagyja az ablakot, és csak a kérdést zárja be.

A befogókészüléket a saját sorában helyezheti el a **Place…** (X, Y, Z és elfordulás) vagy a **Locate part…** paranccsal, amely az alkatrész egy lapját vagy csúcspontját a befogókészülék egy lapjához vagy csúcspontjához illeszti (egy–három illesztés, például egy fenék, egy pofa és egy ütköző). Ha az elhelyezés az alkatrészt vagy az előgyártmányt a befogókészülék belsejébe teszi, figyelmeztetés jelenik meg, amely mindkettőt megnevezi, és megad egy pontot az átfedés közelében. Ez figyelmeztetés, nem elutasítás, mert a satut gyakran a névleges méretű alkatrészre zárva rajzolják meg.

## Munkadarab-befogás esztergáláshoz

A tokmány beépített tartozék (lásd fent), illetve importált vagy könyvtári befogókészülék. Tokmánynál hagyja kikapcsolva a **Fixed (does not turn with the part)** beállítást, mert a tokmány az alkatrésszel együtt forog. Kapcsolja be szegnyeregnél vagy asztalnál, amely állva marad, miközben egy forgótengely forgatja az alkatrészt, és amelyet a program a gépi koordináta-rendszerben ellenőriz.

Az eszterga- vagy maró-eszterga (hajtott szerszámos) felfogásnak a Setups oldalon **Workholding max rpm** mezője is van (**Apply rpm** / **Clear rpm**): ez a tokmány vagy a patronos tokmány névleges maximális fordulatszáma. A program a következőképpen tartatja be:

- Az állandó forgácsolási sebességet (G96) a program a gép, a szerszám és a munkadarab-befogás maximuma közül a legalacsonyabbra korlátozza.
- Az ezt meghaladó, állandó fordulatszámú (G97) műveletet a posztprocesszor elutasítja, és soha nem korlátozza csendben: a fogást ezzel a fordulatszámmal tervezték, ezért a javítás az Ön feladata.
- A munkadarab forgatását a C tengelyen (hajtott szerszámozás) a program a gép C tengelyének sebessége alapján veti össze a határértékkel.

MCP: `set_workholding_max_rpm`.

Az esztergaszerszám-tartó testét a program a felfogás munkadarab-befogásával is összeveti: a tokmánypofákkal, amelyek az alkatrésszel együtt forognak, és az álló acélelemekkel, például a szegnyereggel vagy a bábbal. Amikor a munkadarabot az X körül forgató 4. tengely osztást végez, a posztprocesszor ellenőrzi, hogy a forgó munkadarab nem ér-e hozzá ahhoz a felülethez, amelyre a forgótengely fel van csavarozva, illetve az e mentén lévő rögzített befogókészülékekhez. Ütközés esetén a posztprocesszor elutasítja a feldolgozást, és az üzenet megnevezi az ütközést; azt az álló acélelemet, amelyet az átfordulási ellenőrzés nem tud beolvasni, a program meg nem ítéltként nevezi meg.

## Router és plazma

A CamCraftban nincs vákuumasztal- vagy lécasztalmodell. Routeren megmunkált sík lemezhez a [Sheet job](@/guide/check-and-post/machines.md) adja meg a lemezt, a Z nullapont helyét (a lemez teteje vagy az áldozati lap), azt, hogy az átvágás mennyire mehet bele az áldozati lapba, valamint a leszorítóktól tartandó biztonsági távolságot. A befogókészülékek elkerülendő acélnak számítanak, ezért a csavar vagy a leszorító importált vagy tartozék befogókészülékként modellezhető, és a lemezt semmi sem rögzíti Ön helyett.

## Második felfogások

A **New setup** bekapcsolt **Carry stock and WCS over** beállítással átmásolja az előgyártmányt és a nullponteltolást; az átfogás leírásához helyezze át a másolatot. Az a felfogás, amelynek előgyártmányforrása az, amit a korábbi felfogás meghagyott, a befogókészülékeit ehhez az átvitt testhez viszonyítva értékeli. A program elutasítja azt a satupofát vagy leszorítót, amely a korábbi felfogás által állva hagyott anyagon belül van: a felfogás befogókészüléke "stands inside the stock carried from" (az innen átvitt előgyártmányon belül áll) a korábbi felfogás, ezért helyezze át a befogókészüléket, vagy ellenőrizze újra a befogást. A 2. művelethez szükséges puha pofák a második felfogásban tartozékként szerepelnek. Lásd: [Felfogások](@/guide/set-up/setups.md).

## Gyakori elutasítások

| Ezt tette | Ezt látja | Megoldás |
|---|---|---|
| Egy szerszám vagy szerszámtartó eléri a befogókészüléket | az ellenőrző kapu `<operation>: <hit>` hibasora, amely megnevezi a mozgást és az eltalált acélelemet | helyezze át a befogókészüléket, vagy módosítsa a szerszámpályát vagy a szerszámot |
| A befogókészülék nem ítélhető meg (nyitott rácsháló) | a program a befogókészüléket a befoglaló doboza alapján ítéli meg, amely tévedés esetén inkább ütközést jelez | javítsa ki a rácshálót, vagy fogadja el a befoglaló dobozt |
| Az alkatrészen vagy az előgyártmányon belülre helyezett egy befogókészüléket | figyelmeztetés: az alkatrész "would sit inside the fixture" (a befogókészüléken belülre kerülne), vagy az előgyártmány "would sink into the fixture" (belesüllyedne a befogókészülékbe) | helyezze át, vagy illessze újra |
| Tokmánypofa egy átvitt felfogás előgyártmányán belül | a befogókészülék "stands inside the stock carried from" (az innen átvitt előgyártmányon belül áll) a korábbi felfogás | helyezze át a befogókészüléket |
| G97 a tokmány névleges értéke fölött | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (a fordulatszám meghaladja a felfogás munkadarab-befogásának maximumát) | csökkentse a szerszám fordulatszámát, vagy adja meg a tokmány valós névleges értékét |
| A C tengely forgása a névleges érték fölött van, vagy nincs megadva a C tengely sebessége | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (a C tengelyen való forgatás meghaladja a felfogás munkadarab-befogásának maximumát), vagy "the machine states no C rate" (a gépnél nincs megadva a C tengely sebessége) | adja meg a tokmány valós névleges értékét vagy a gép C tengelyének sebességét |
| Módosította egy importált befogókészülék nyílását | "is not a built-in vise (an imported fixture has a fixed shape)" (nem beépített satu; az importált befogókészülék alakja rögzített) | modellezze azt a nyílást, amelyet használni fog, vagy használjon beépített satut |
| 1 rpm alatti vagy a felső korlátot meghaladó határérték | "a workholding maximum must be at least 1 rpm" | írjon be valós névleges értéket |

## Kimarad

A puha pofák kimunkálásának és a szegnyeregcsúcsoknak nincs saját modelljük a CamCraftban. A satu mélységénél rövidebb kinyúlás csak abból derül ki, hogy a szerszámtartó vagy a szerszám a pofának ütközik, nem pedig külön üzenetből.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
