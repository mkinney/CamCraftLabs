+++
title = "Szerszámok és szerszámkönyvtárak"
description = "Szerszámok létrehozása, szerszámtartók és szerszámszámok beállítása, valamint CamCraft szerszámkönyvtárak importálása és exportálása."
weight = 3
aliases = ["guide/tools/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

<a id="create-and-edit-a-tool"></a>

## Szerszám létrehozása és szerkesztése

Nyissa meg a {{ <icon name="tools" /> }} **Tools** elemet a menüszalag bal oldalán. Válassza a **New...**, majd a **New tool…** lehetőséget, adjon a szerszámnak egyedi nevet, és válassza ki a típusát. Adja meg a forgácsolórész, a horony, a szár, a szerszámtartó, a fordulatszám és az előtolás értékeit. A mentéshez válassza a **Add tool** lehetőséget.

A **Tools** a különálló **Tool library** ablakot nyitja meg, nem egy dokkolt panelt. Nyitva tarthatja a nézetablak mellett, miközben a Properties más elemet mutat. A régi Tool library dokkfül megszűnt. A **View > Tool library…** is megnyitja az ablakot. A **Cutting tools** fülön válassza a **Document** forrást a munka szerszámaihoz, vagy a **Catalog** forrást a beépített szerszámokhoz. A szerszámtípus- és névszűrők mindkét forrásra érvényesek. A **My library** a saját szerszámalkatrészeit mutatja (lásd: [Szerszámalkatrészek és összeépítések](#tool-components-and-stacks)).

Az ablak minden oldalán egy fejléc és egy lábléc van. A fejlécben található a visszalépés, az oldal neve, valamint a **Cutting tools** és a **Holders** fül. A lábléc egy tippet és az oldal gombjait mutatja: listán a **Close** gombot, megnyitott szerszámnál pedig a **Duplicate**, a **More**, a **Revert** és a **Apply** gombot. Új szerszámnál a **Cancel** és az **Add tool** gomb van ott.

A **Duplicate** le van tiltva, amíg a szerkesztő olyan piszkozatot tartalmaz, amelyet még nem alkalmazott: a szerszám mezői, egy szerszámtartó-választás vagy egy Custom szerszámtartó-körvonal, egy importált vagy újra elhelyezett test, illetve a tárolttól eltérő alkatrész-összeépítés. Az egérrel fölé állva megjelenő szöveg megnevezi az összes nem alkalmazott módosítást tartalmazó piszkozatot. A **Apply** mindet érvényesíti. A letiltott gombra kattintás nem csinál semmit, és a piszkozat megmarad. Miután alkalmazta a piszkozatot, a Duplicate újra működik. A **More** alatti **Export…** és **Save to My tools** ugyanezért vár: a tárolt szerszámot írják ki, nem az Ön által beírt értékeket.

A szerszámlistának egy fejlécsora van egyetlen keresőmezővel: **Search tools**. A keresés a nevet, a típust, az átmérőt, a szerszámtartót, a szerszámszámot, a cikkszámot és a gyártót olvassa. A fejléc az "N of M tools" (N / M szerszám) feliratot mutatja. A bal oldali sáv mutatja az egyes szerszámkategóriákat. A listában van egy **Recipes** oszlop és egy **in document** oszlop.

A lista rendezéséhez kattintson egy oszlopfejre: az első kattintás A-tól Z-ig, a következő Z-től A-ig rendez, a harmadik pedig visszaáll a felsorolás eredeti sorrendjére. Az oszlopfejek a **T** oszloptól a **Recipes** oszlopig (mindkettőt beleértve) rendeznek; a műszaki rajz és a jelölések oszlopai nem. A rendezés csak a nézetet változtatja meg: egyetlen szerszámot sem módosít, és semmit sem ad a visszavonási előzményekhez (Undo).

A Document listában a **Holder** oszlop mutatja, hogy egy szerszámnak milyen szerszámtartója van:

| Szerszámtartó | A szerszámhoz tartozik | Bázishossz |
|---|---|---|
| Egy név, például "BT40 ER32 x 115" | egy könyvtári szerszámtartó | a bázishossz és a kinyúlás összege |
| **Drawn** | egy rajzolt szerszámtartó-profil | **Unknown** |
| **Body** és egy fájlnév | egy importált test | **Unknown**, vagy esztergaszerszám teste esetén gondolatjel |
| **Assembly** | egy alkatrész-összeépítés | gondolatjel: az összeépítés megtekintéséhez nyissa meg a szerszámot |
| **No holder** | nincs szerszámtartó | gondolatjel |

A rajzolt profil és az importált test nem ad meg bázishosszt, és a CamCraft nem is becsüli meg a körvonalból. Mutasson a Holder cellára, hogy lássa, mit használnak az ütközés-ellenőrzések. A **No holder** értékű, marásra szolgáló szerszámnál a szerszám méreteiből adódó szerszámtartó-hengert használják, a szöveg pedig megadja annak méretét.

Ha ebben az ablakban módosítani akar egy dokumentumbeli szerszámot, jelölje ki a Document listában, és válassza az **Edit...** parancsot. A szerszám az egész ablakot elfoglalja, a mezők mellett a műszaki rajzával; a **‹ List** visszavisz a listához. A mezők a következő szakaszokban vannak: **Tool**, **Geometry**, **Holder**, **Cutting data** és **Details** (az anyagcsoport és a katalógusadatok). Módosítsa a mezőket, és válassza az **Apply** gombot: a számok, a szerszámtartó és a név egyetlen visszavonási lépés. Ha valamelyiket a program elutasítja, semmi sem tárolódik, és minden beírt érték megmarad. Ha a **‹ List** gombbal, egy másik oldalra váltva vagy a **Close** gombbal hagyja el a szerszámot, a módosításai szintén érvénybe lépnek. A **Revert** elveti őket. Az ablak saját piszkozatot vezet; az itteni gépelés nem írja felül a Properties külön piszkozatát. A szerszám kijelölése az ablakban nem állítja át a Properties panel célját.

A megnyitott szerszám mutatja a nevet, a szerszámszámot, a hornyokat, a csavarvonalszöget, a szerszám anyagát és a középen forgácsolás képességét. Mutatja a kinyúlást és az abból adódó mérőhosszt is. A befogási tartomány ellenőrzése jelzi, ha a szár kívül esik a szerszámtartó befogási tartományán. A kinyúlás a szerszám tartón kívüli hosszát (a forgácshornyok és a szár együtt) követi, amíg be nem írja a saját méretét. Soha nem lehet hosszabb ennél a hossznál: az oldal jelzi, ha egy rövidebb szerszám miatt csökkenti. Az alapértelmezett nézet a szerszám méretarányos oldalnézeti műszaki rajza.

Ha olyan gépen ad hozzá szerszámot, amelyen vannak fenntartott szerszámtárhelyek, az ablak ugyanazt a következő szerszámszámot mutatja, amelyet az **Add tool** ad. Az a gép, amelynek a tapintó számára fenntartott tárhelyei mind foglaltak, elutasítást kap, amely megmondja, mi a teendő. Ha a szerszám fordulatszáma kívül esik a felszerelt gép orsófordulatszám-tartományán, az ablak és az MCP `add_tool` eszköze azonnal figyelmeztet. A gépellenőrzés megnevezi a javítás módját: módosítsa a szerszám fordulatszámát, vagy alkalmazzon forgácsolási adatokat.

A dokumentum szerszámát továbbra is kiválaszthatja a böngészőben, hogy a beállításait a Properties panelen szerkessze. A **Edit tool shape** a meglévő alakszerkesztő ablakot nyitja meg; ha a Properties panel másik szerszámot mutat, először erre a szerszámra vált az alak szerkesztéséhez. A szerkesztések és az importálások bekerülnek a visszavonási előzményekbe. A geometria módosítása elavulttá teheti a szerszámot használó műveleteket. Posztolás előtt generálja újra ezeket a műveleteket.

A Tool library ablak **Catalog** forrása beépített szerszámokat kínál. Egy elérhető tétel melletti **Add** gombbal a tételt a dokumentumba másolhatja. A másolat ezután szerkeszthető. A szerkesztő **Details** szakasza tárolja az anyagcsoportot, az alkatrészszámot, a forgalmazót, a bevonatot és a megjegyzéseket; a csavarvonalszög a **Geometry** szakaszban van. A szerszámmal együtt megmaradnak a projektben és a könyvtárban. Az importálás a szerszámokat név szerint párosítja, nem alkatrészszám szerint.

A menetfúró tárolja a menetirányát. A menetfúró szerkesztőjében van egy **Left-hand tap** jelölőnégyzet. A sor súgószövege szerint az a posztprocesszor, amely nem deklarálja a `leftHandTapping` értéket, posztoláskor elutasítja ezt a menetfúrót. A régebbi szerszámok jobbmenetesek. A Haas posztprocesszor a balmenetes merev menetfúrást G74 kóddal, M04 alatt írja ki. A többi beépített posztprocesszor egyike sem ír balmenetes menetfúró ciklust, ezért a CamCraft az ilyen posztprocesszoron a balmenetes menetfúrót posztoláskor elutasítja, még bármely NC-fájl kiírása előtt. Az üzenet megnevezi a műveletet: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. A jobbmenetes kimenet nem változik. A menetirány a szerszámmal együtt megmarad a projektekben, a szerszámkönyvtárakban és a visszavonáskor.

A forgácsolószerszám is tárolja a forgásirányát. Minden orsót forgató szerszámtípusnál van egy **Left-hand cutter (M4)** sor. A balos forgácsolószerszám `M4` kódot ír ki posztoláskor. Az a posztprocesszor, amely nem tudja megfordítani az orsó forgásirányát, a balos szerszámot a létrehozáskor és posztoláskor is elutasítja, és az üzenet megnevezi a szerszámot. A forgásirány módosítása elavulttá teszi a szerszámot használó műveleteket. A balos szerszámot tartalmazó projekthez 83-as vagy újabb projektfájl-verzió szükséges.

Válassza a **Edit tool shape** lehetőséget a `Tool shape: <name>` ablak megnyitásához. Elöl a szerszámtartó-könyvtár áll, utána a **Body** és a **Profile** lap következik. Az importált testek és a rajzolt profilok ott szerkeszthetők; a szerszám beállításai a Properties panelen maradnak. A **Close** bezárja az alakszerkesztő ablakot, és megtartja a szerszámot.

Az oldalnézeti előnézet az ütközés-ellenőrzés által használt szerszámtartó-sávokat rajzolja ki. Olyan gépi alapértelmezett szerszámtartónál, amelyet nem módosított, tartalmazza az ellenőrzések által használt, a paraméterekből képzett henger óvatos alsó korlátját is. A 3D testnézet akkor jelenik meg, amikor egy Pick gomb csúcs vagy tengely kijelölésére van élesítve.

A Tool library ablak 3D előnézete csavarvonalas forgácshornyokat rajzol minden forgácsoló résszel rendelkező szerszámra: a szármaróra, a gömbvégű és a tórikus maróra, a kúpos maróra (letörés-maróra), a reteszhorony-, a T-horony-, a fecskefarok- és a lollipop maróra, az alakmaróra, a menetmarókra, a csigafúróra és a menetfúróra. Az élek száma és a csavarvonalszög a szerszámtól származik. Az esztergaszerszámok, a tapintó, az elektróda, valamint a sugaras és huzalos szerszámok egyszerű forgástest-modellt kapnak. A hornyok csak a megjelenítést szolgálják: az ütközés-, a belemarás- és a verifikációs ellenőrzés, a szimuláció és a szerszámpályák a szerszám teljes forgási burkolóját használják. A téma a szerszámtartót, a szárat és a hornyokat a `tool_model_holder`, `tool_model_shank` és `tool_model_flute` kulcsokkal színezi.

A **Waterjet nozzle** a vízsugaras vágógépek egyik szerszámtípusa (lásd: [Géptípusok](@/guide/check-and-post/machines.md)).

**A T-horony-, a reteszhorony- és a fecskefarokmarók** alászúrást munkálnak meg, [Horony-alászúrás](@/guide/operations/operations-2d.md#slot-undercut) művelettel. Az átmérő a fej átmérője, az élhossz a fej magassága, a szár átmérője és hossza pedig a nyaké. A fecskefarokmarónak van **Flank angle** értéke is, ez az alsó lapja és az oldallapja közötti szög, valamint **Corner radius** értéke, ez a csúcssarok rádiusza. A fej ennek a saroknak az egyenlítőjénél a legszélesebb, egy sarokrádiusznyival a csúcs felett; a 0 sarokrádiusz éles sarkot jelent. Az alászúrás geometriája, a belemarás-ellenőrzés és az előgyártmány-szimuláció figyelembe veszi a sarokrádiuszt, a szerszámszerkesztő pedig megjeleníti.

A **Lollipop cutter** gömbfeje egy keskenyebb nyakon ül. Az átmérő a gömb átmérője. Az élhossz azt adja meg, hogy a nyak hol válik el a gömbtől, nem a gömb magasságát: a gömb a csúcs felett egy átmérőnyi magasságig folytatódik. A 4 mm-es nyakú, 10 mm-es gömb 5 mm és kb. 9.583 mm közötti élhosszt fogad el; a 10 mm-es élhosszt a program elutasítja. A szár átmérője és hossza a nyaké, és a megadott szerszámnak a teljes gömböt tartalmaznia kell. A belemarás-ellenőrzés és az előgyártmány-szimuláció a teljes gömböt veszi figyelembe.

A **Centre cutting** azt adja meg, hogy a szerszám végezhet-e bemerülést az anyagba. A valódi szerszám specifikációja alapján állítsa be. Az esztergálás szerszámainak tájolási vagy bemért sarok beállításaik is vannak. Ezek a gépen bemért pontot írják le; lásd: [Esztergálás](@/guide/operations/operations-turning.md).

### Katalógusbeli esztergaszerszámok

A beépített katalógus öt esztergaszerszáma (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` és `TD-1732-60`) keményfémet ad meg szerszámanyagként, ezért a forgácsolási adatokra vonatkozó javaslatok működnek rájuk. A `TN-1600-0R8` 2500 rpm fordulatszámmal indul, ami a Tormach 15L Slant-PRO orsójának határértékén belül van, így az első oldalazás művelet ezen a gépen posztolható.

## Forgácsolási adatok fához és műanyagokhoz

A művelet **Feeds** lapján nyissa meg a **Cutting data** részt, és válassza ki a **Workpiece material** értékét. A választék része a **Softwood**, a **Hardwood**, az **MDF**, a **Plywood**, az **Acrylic (PMMA)** és a **HDPE**. A listában szerepel a **Copper (C11000)** fém is, saját forgácsolási adatsorokkal. Adja meg a szerszám **Tool material** és **Flutes** értékét is. A javaslat a forgácsolási sebességet, a fogankénti előtolást, az orsó fordulatszámát (rpm) és az előtolást mutatja. A **Apply suggestion** egyetlen visszavonható módosításként írja be az orsó és az előtolás értékét; előbb alkalmazza vagy vesse el a művelet oldalán végzett egyéb szerkesztéseket.

Például rétegelt lemezben keményfém szármaróval készített zsebhez válassza a Plywood és a Carbide értéket, valamint a szerszám tényleges élszámát. Alkalmazás előtt olvassa el a javasolt rpm és előtolás értékét, valamint a gép korlátaira vonatkozó megjegyzéseket. A felsőmaró anyagtáblázatai a szerszámátmérő alapján választják ki a fogankénti előtolást. Az orsó korlátja módosítja a javasolt rpm értéket, és a fogankénti előtolás megtartásához ezen a fordulatszámon újraszámítja az előtolást; a kijelzés jelzi, ha ez történik. Ezek kiinduló javaslatok: ellenőrizze őket a szerszám és a gép specifikációi alapján.

Hiányzó anyag, szerszámanyag vagy élszám esetén a **No suggestion** jelenik meg az okkal együtt. Adja meg a megnevezett adatot; a CamCraft nem találgatja ki. A szerszámszerkesztő **Cutting data** csoportjában **Add material row** is van, amellyel minden anyaghoz saját rpm és előtolás értéket tárolhat. Az **Apply** menti ezeket a sorokat. Ismétlődő anyag, illetve nem pozitív rpm vagy előtolás esetén a program elutasítja a mentést, és megnevezi a szerszámot. A sorok és az anyagválasztás a projekttel együtt megmaradnak.

## Receptek

A Tool library ablakban a megnyitott szerszám **Cutting data** szakasza minden munkadarabanyaghoz egy receptet tárol. A recept a szerszám orsófordulatszáma és előtolása az adott anyaghoz. A szakasz tetején ez a magyarázat olvasható. Az előgyártmány anyagának sorát csillag jelöli. Minden sor mutatja a fordulatszámból és az előtolásból adódó forgácsolási sebességet és fogankénti előtolást is.

- Az **Add material…** olyan anyaghoz ad hozzá sort, amelyhez a szerszámnak még nincs sora.
- A **Suggest feeds and speeds** a forgácsolási adatok táblázataiból tölt ki egy sort.
- A **Copy recipes from tool…** egy másik szerszám sorait másolja át.

A sorok megtartásához válassza az **Apply** gombot. Minden javasolt értéket ellenőrizzen a szerszám és a gép specifikációi alapján.

<a id="holders-and-profiles"></a>

## Szerszámtartók és profilok

Az egyedi test nélküli, marásra szolgáló szerszám az átmérőjével és hosszával megadott szerszámtartó-hengert használja. A szerkesztő **Profile** lapja a **Draw holder** és a **Draw cutter** lehetőséget kínálja. Az egyedi szerszámtartó-profil axiális pozíciókból, sugarakból és választható ívsugarakból álló táblázat. A tárolásához válassza a **Apply profile** gombot. A **Draw cutter** a forgácsolórész, a nyak és a szár körvonalát szerkeszti; a körvonal tárolásához válassza az **Apply cutter** gombot.

A szerszámtartó profilja alatti **Holder library** beépített BT30, BT40, CAT40, Tormach TTS és hengeres szárú szerszámtartókat kínál. Válassza a **Library holder** lehetőséget, állítsa be a mérőhosszt és a kinyúlást, majd kattintson a **Apply holder** gombra. A mérőhossz az orsó mérővonalától a szerszámtartó homlokáig tart. A kinyúlás a szerszám csúcsától a szerszámtartó homlokáig tart. A választó ellenőrzi, hogy a szerszám szárának illesztése megfelel-e a kiválasztott befogónak. A szerszám az alkalmazott szerszámtartót a könyvtárbeli nevével tárolja, a Properties panel pedig az adott tétel szerszámtartó-átmérőjét és -hosszát mutatja. A profiltáblázat a körvonalát mutatja. Ha módosít egy pontot, és a **Apply profile** gombot választja, a szerszámtartó egyedi profillá válik.

A könyvtári szerszámtartó hivatkozás: a tétel neve, a mérőhossz és a kinyúlás a szerszámmal együtt megmarad. Ezért a könyvtári tétel javítása eljut azokhoz a szerszámokhoz, amelyek a nevével hivatkoznak rá. Az ismeretlen tételt vagy az érvénytelen illesztést a program elutasítja, és az üzenet megnevezi; a CamCraft nem helyettesíti másik szerszámtartóval. A változatlan körvonal alkalmazása megtartja a hivatkozást. Egy pont szerkesztése egyedivé teszi.

**Visszafelé nem kompatibilis fájlváltozás:** a szerszámtartó-hivatkozásokhoz 70-es vagy újabb projektformátum-verzió és 4-es vagy újabb `.camtools` verzió szükséges. Azok a régebbi programverziók, amelyek csak a 69-es projektverziót vagy a 3-as szerszámkönyvtár-verziót támogatják, elutasítják ezeket az újabb fájlokat. A régebbi rajzolt másolat ugyanolyan körvonalú egyedi profilként töltődik be. A régebbi szerszámtartó-henger megtartja a saját méreteit; a program egyiket sem alakítja át csendben könyvtári hivatkozássá.

A szerszámtartó-könyvtár most több kúpot és szerszámtartót tartalmaz:

- HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 és felsőmaróhoz való ISO30 szerszámtartók, mindegyik ER patronos tokmányokkal és oldalszorításos Weldon tartókkal. Minden HSK kúp egyben orsócsatlakozás is, amelyet a gépfájl megnevezhet.
- BT50 és CAT50 szerszámtartók ER és Weldon homlokkialakítással.
- SK50 tartók (ER16-tól ER50-ig, Weldon), valamint ER50 patronos tokmányok a BT40, CAT40, SK40, BT50, CAT50 és SK50 kúpokon.
- DIN 69882-8 szerinti zsugorbefogó tokmányok minden kúpon, a TTS, a HSK-A125 és a HSK-E25 kivételével. A választó egyetlen "<taper> Shrink" bejegyzésbe csoportosítja őket, például "HSK-A100 Shrink".
- Hidraulikus expanziós tokmányok HSK-A63 kúpon, 6 és 32 mm közötti furatokhoz. A választó egyetlen sort mutat: "HSK-A63 Hydraulic". A testet a valódi tokmánynál szélesebb, egyetlen egyenes hengerként rajzolja meg a program, így az ellenőrzés a biztonság javára téved.
- Beépített ER patronok ER11-től ER40-ig. Egy beépített ER tokmány, egy patron és egy beépített tömör szerszám szerszámösszeállítást alkot.

A Szerszámkönyvtár ablak **Holders** füle a **Holders** oldalt nyitja meg. Az oldal keresőmezője, a **Search taper, clamp, size or name**, a kúpot, a befogást, egy méretet és a nevet olvassa. A könyvtári tartók kúponként egy-egy összecsukható szakaszban állnak; a saját tartói külön listában vannak. Kattintson egy tartóra, vagy nyomja meg az Enter vagy a Space billentyűt a fókuszban lévő soron, hogy lássa az adatait és az azt használó szerszámokat. A beépített tartó nem szerkeszthető. Válassza a **Copy as user holder** parancsot, ha szerkeszthető tartót szeretne készíteni. A felhasználói tartó űrlapon nyílik meg: kúp, befogás, befogási tartomány, bázishossz és átmérők. Egy műszaki rajz mutatja az orsóorrot és a szártartományt. A **Apply** egyetlen visszavonási lépésben frissít minden szerszámot, amely a tartót használja. A CamCraft elutasítja azt a módosítást, amely elrontja egy szerszám illesztését, és megnevezi a szerszámot.

Az űrlapon a **Body diameter** a test legszélesebb acélrésze a karima alatt. Ezt csak zsugorbefogó tartónál lehet szerkeszteni: az ER vagy Weldon test olyan széles, mint az orra, ezért ott a **Nose diameter** értékét szerkessze. A **Largest diameter** csak olvasható, és a műszaki rajz értékét mutatja: a karimáét vagy a testét, amelyik szélesebb. Az a zsugorbefogó tartó, amelynek a testét a karima eltakarja, nem olvasható vissza az acéljánál kisebb testtel: az űrlap és a `edit_user_holder` MCP-eszköz elutasítja, és megnevezi, vagy a tartó az alkatrész-szerkesztőben nyílik meg.

Az **Export…** a dokumentum felhasználói tartóit egy tartófájlba (`.camcomponents`) írja. Az **Import…** beolvas egy ilyen fájlt, és a benne lévő tartókat egyetlen visszavonási lépésben a dokumentum felhasználói tartóiként adja hozzá. A `export_holders` és a `import_holders` MCP-eszköz ugyanezt végzi el.

A felhasználói tartó űrlapján a körvonal pontonként is szerkeszthető. Az **Edit outline…** megnyitja az **Outline points** rácsot: pontonként egy sor, a pont **Height** és **Radius** értékével mm-ben, valamint egy kukával az eltávolításához. A **Add point** új sort ad hozzá, a **Cancel outline** pedig elveti a szerkesztést. Minden cella 0 és 1000 mm közötti hosszt fogad el; ha az érték nem hossz, vagy kívül esik ezen a tartományon, a program a cella nevével utasítja el (például "Point 3 radius must be from 0 to 1000 mm"), és semmit sem módosít. A tengelyen lévő két pontnak, valamint minden olyan pontnak, amelynek eltávolítása után háromnál kevesebb maradna, nincs kukája. Az **Apply outline** a még gépelés alatt álló értéket is átveszi; ez egyetlen visszavonási lépés, és frissít minden szerszámot, amely a tartót használja. Az **Import model (STEP)…** egy `.step` vagy `.stp` fájlból veszi a körvonalat. Befogó tartó (ER patron, Weldon furat vagy zsugorbefogó furat) esetén a körvonalnak a homlokfelülettől a bázisvonalig le kell fednie a tartót, és ezen a szakaszon a sugarának nagyobbnak kell lennie a tartó által befogható legnagyobb szár sugaránál. Azt a körvonalat vagy STEP testet, amely a befogó furaton belülre esik, a program elutasítja, megnevezi a magasságot és a sugarat, és semmit sem alkalmaz. Mindkét gomb le van tiltva, amíg a mezőkben nem alkalmazott módosítások vannak.

Ellenőrizze a méreteket a valódi összeállításon. A könyvtári bejegyzés nem méri meg a gépére szerelt tartót.

<a id="imported-and-modular-tool-bodies"></a>

## Importált és moduláris szerszámtestek

Test importálása előtt adja hozzá a szerszámot. A **Body** lapon válassza a **Import body…** parancsot, és jelöljön ki egy STEP, STL vagy OBJ formátumú tartó- vagy összeállítás-modellt. Orsóba fogott szerszámnál állítsa be a **Tool axis (model direction, tip to spindle)** és a **Tip offset (model origin above the tip)** értékét. A **Pick tip** és a **Pick axis** segítségével ezeket az előnézetből is megadhatja. Az elhelyezés mentéséhez válassza a **Apply body** parancsot. A nézet forgatása, nagyítása és a kijelölések az alkalmazásig csak az előnézetet módosítják.

Az esztergálás tartója a radiális irányt és az orsóirányt, valamint az esztergálási koordináta-rendszerben megadott csúcspontot használja. A kiesztergáló rúdnál kiválasztható a test koordináta-rendszere. A test alkalmazása előtt ellenőrizze az előnézetet és a váltólapka-zóna beállításait, ha vannak.

Az importált test több moduláris darabot is tartalmazhat. Az **Assembly** szakasz felsorolja az egyes darabokat és azok elnevezett koordináta-rendszereit. Válassza a **Attach piece…** parancsot STEP, STL vagy OBJ formátumú adapter vagy befogóegység hozzáadásához. Az üresen hagyott **Target CSYS** és **Piece CSYS** mezők automatikus összeillesztést kérnek egy egyértelmű ISO 13399 `MCS` és `CSW` pár között. Nem egyértelmű összeillesztés feloldásához válassza ki a **Target piece** mezőt, és adja meg a két koordináta-rendszer nevét. A darablista nullától kezdődő indexeket használ. A **Remove** egy darabot távolít el, visszavonható módosításként; az utolsó darabot nem tudja eltávolítani.

Az STL és az OBJ nem tartalmaz elnevezett STEP koordináta-rendszereket. Ha az automatikus összeállításhoz nincsenek megfelelő koordináta-rendszerek, használjon megfelelő, elnevezett STEP modelleket, vagy az [MCP](@/guide/automate/mcp.md) felületen elérhető explicit elhelyezési lehetőségeket. A CamCraft a hiányzó vagy nem egyértelmű összeillesztéseket elutasítja, és nem próbálja kitalálni őket. Az egyesített test a projekttel és a szerszámkönyvtárral együtt mentődik.

A **Clear body** eltávolítja az alkalmazott testet. A marásra szolgáló szerszám ezután visszatér a tartóhengeréhez. A test nélküli, esztergálásra szolgáló szerszámnak nincs ellenőrzött tartója. Olvassa el a művelet figyelmeztetéseit és [elutasításait](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Szerszám-alkatrészek és összeállítások

A szerszám alkatrészekből is felépíthető: például tartóból, patronból és marótestből, vagy esztergaszerszám-tartóból és váltólapkából. A szerszámot felépítő alkatrészek listája a szerszám alkatrész-összeállítása. A dokumentum tartalmazza a közös alkatrészek táblázatát. Egy alkatrész módosítása egyetlen visszavonási lépésben frissít minden szerszámot, amely használja, és ezeknek a szerszámoknak a műveletei Stale állapotba kerülnek. A CamCraft elutasítja a szerszám által használt alkatrész törlését, valamint azt az összeállítást, amelyben az alkatrészek illesztése nem megfelelő, és az elutasításban megnevezi az érintett elemet.

A CamCraft beolvassa az ISO 1832 váltólapkakódokat és az ISO 5608 tartókódokat. Ellenőrzi a váltólapka illesztését a tartó fészkébe, valamint a szár illesztését a csatlakozásba. Minden eltérésnek megnevezett oka van.

A Szerszámkönyvtár ablakban:

- A **Tool** fül a szerszám **Component stack** összeállítását mutatja. Az **Apply stack** egyetlen visszavonási lépésben alkalmazza. A **Detach to standalone tool** megtartja a szerszámot az alkatrészekhez fűződő kapcsolatai nélkül.
- Az összeállítás mutatja a teljes összeállítás bázishosszát, forgácsolási átmérőjét és sarokrádiuszát. A **Swap** egyetlen visszavonási lépésben egy alkatrész helyére egy olyan alkatrészt tesz, amelynek az illesztése megfelelő.
- A **My library** forrás az Ön alkatrészkönyvtárát és a dokumentum alkatrésztáblázatát mutatja. A **Show compatible parts** csak azokat az alkatrészeket mutatja, amelyeknek az illesztése megfelel a kijelölt alkatrészhez.
- Az alkatrész-szerkesztőben a név, a váltólapkakód és a tartó bázishossza szerkeszthető. A szerkesztő **Apply** gombja egyetlen visszavonási lépésben frissít minden szerszámot, amely az adott alkatrészből épül fel.

A többfészkes, váltólapkás síkmarók és szármarók a teljes szerszámadatlapjukat a dokumentum alkatrészeiből veszik: élszám, élhossz, középen forgácsolás, szerszámanyag és forgácsolási adatsorok. A közös váltólapka egyetlen módosítása minden ilyen szerszámot frissít.

A kerek vagy Weldon furatú VDI hüvelybe fogott kiesztergáló rúd is esztergálásra szolgáló szerszámot alkot. Az összeállítás az axiális állomáson ül, a tájolás a fészek és a váltólapka jobbos vagy balos kiviteléből adódik, a rúd pedig a hüvelynél megadott furatütközőn fekszik fel, vagy a megadott kinyúlásán áll. A kinyúlás a rúd sorának **Stick-out** értéke: a furat homlokfelületétől a forgácsolópontig mért távolság. Ez ütköző nélküli átmenő furatban is működik; ha van megadott ütköző, az a kinyúlás megadásakor csak azt korlátozza, milyen mélyre mehet be a rúd. A megadott kinyúlás elsőbbséget élvez a furatütközővel szemben, és a furatban lévő adapter is megadhat kinyúlást. Az összeállítás értékei mutatják a kinyúlást és annak a rúd átmérőjéhez viszonyított arányát. A biztonsági távolság sávjait a program a teljes összeállítás, vagyis a hüvely és a rúd együttes testein olvassa le, a megadott kinyúlásra állított rúddal. A CamCraft elutasítja és megnevezi azt a kinyúlást, amely 0 vagy kisebb, amelynél nem marad szár a furatban, vagy amely a szárat a furatütközőn túlra tolja. A hüvely tengelyével nem egy irányban futó furatot, a VDI-tartóblokkot, valamint azt az összeállítást, amelyben az egyik alkatrésznek van esztergaszerszám-teste, egy másiknak pedig nincs, a program szintén elutasítja és megnevezi; lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

A CamCraft figyelmeztet is, de semmit sem tilt le, ha egy kör keresztmetszetű vagy Weldon furatban lévő rúd vagy adapter a szárátmérő (D) 4 x-esénél jobban kinyúlik, vagy ha a szárából kevesebb mint 3 x D van befogva a furatban. Ezek a CamCraft által acél kiesztergáló rúdra megadott ajánlott határértékek. Az összeállítás megjeleníti a figyelmeztetést (például "overhang 4.6 x D exceeds 4 x D"), az MCP `get_tool_assembly` válasza pedig egy `warnings` listát ad az adott üléken. Az ismeretlen átmérőjű szár nem kap figyelmeztetést. Ellenőrizze a ténylegesen használt rúd gyártójának határértékeit.

Esztergálási szerszám építhető esztergaszerszám-tartóból vagy kiesztergáló rúdból és egy váltólapkából. A **Component stack** felkínálja az esztergaszerszám-tartókat és a hozzájuk illeszkedő váltólapkákat. Megjeleníti a csúcssugarat, a tájolást és a beírt kört. Az alkatrész-összeállítás megadja a csúcssugár-középponthoz tartozó szerszámcsúcsot, a tájolást (1-től 8-ig), a csúcssugarat, valamint a teljes összeállításhoz egyetlen, a biztonsági távolság vizsgálatára szolgáló testet. A váltólapka szerkesztése minden olyan szerszámot frissít, amely azt használja.

A projekt menti az alkatrésztáblázatát és minden szerszám alkatrész-összeállítását (84-es projektfájl-verzió). A saját alkatrészei a felhasználói alkatrészkönyvtárban, a `components.camcomponents` fájlban vannak, a beépített szerszámtartók és kezdő szerszámok mellett. A **Save to My library** hozzáad egy alkatrészt. A könyvtár módosítása csak akkor kerül be egy projektbe, ha a **Sync from library** parancsot választja, amely egyetlen visszavonási lépés. Egy projekt megnyitása soha nem alkalmaz magától könyvtári módosítást.

Az alkatrészkönyvtár opcionális bejegyzésként egy alkatrész marási szerszámadatait és egy váltólapka üzemi adatait is megőrzi. A **Sync from library** a könyvtári bejegyzésben megadott értékeket átmásolja a dokumentumba, ugyanazon az alkatrész-szerkesztésen keresztül, és a tőle függő szerszámokkal együtt egyetlen visszavonási lépésben. Ha egy régebbi könyvtári bejegyzésből hiányzik egy mező, a dokumentum értéke megmarad. A könyvtár továbbra is elutasítja az esztergatestet és a rácsháló-bejegyzést.

Amíg a fájl nem létezik, a **My library** a "My library is empty" szöveget jeleníti meg, és megnevezi azt az elérési utat, ahol az első mentés létrehozza a fájlt. Az ebben a sorban lévő **Change location…** mappaválasztót nyit meg, és a **My library** helyét az Ön által választott mappába helyezi át; a **Default location** visszaállítja az eredeti helyet. A választás újraindítás után is megmarad. A CamCraft először ellenőrzi az új mappát: a relatív elérési utat, a hiányzó mappát vagy az ott lévő, nem olvasható könyvtárfájlt a "My library location not changed: ..." üzenettel utasítja el, és a régi hely marad érvényben. Ha az új mappában nincs könyvtárfájl, oda az Ön saját bejegyzéseinek másolata kerül; a régi fájl érintetlen marad.

Az alkatrészszerkesztő **Body from file…** parancsa STEP-, STL- vagy OBJ-fájlból állítja be egy alkatrész testét, egyetlen visszavonási lépésben, amelyben az alkatrészből épített minden szerszám újra származtatódik. Válassza ki, mi alapján történjen a test megítélése: Spindle (orsó) vagy Lathe (eszterga). A STEP-fájl magával hozza a saját ISO 13399 koordináta-rendszereit; STL- vagy OBJ-fájl esetén a **Mesh body** (rácsháló-test) csoport minden koordináta-rendszerhez nevet, origót, Z tengelyt és X tengelyt kér (**Add frame**, **Remove frame**). A csoport a tárolt fájlnevet és a koordináta-rendszereket csak olvasható szövegként jeleníti meg. Az elutasítás a szerkesztő hibasorában, a "mesh body not set:" előtaggal jelenik meg. A test kézi szerkesztése törli a fájlra vonatkozó bejegyzést. A böngészős változatban a gomb le van tiltva, ahogyan a **Attach piece…** is.

Az ágensek ugyanezeket a parancsokat a `list_tool_components` és az [MCP](@/guide/automate/mcp.md) többi eszközén keresztül használják.

## Plazmapisztoly-receptek

Egy plazmapisztolyhoz vágási adatokat tartalmazó receptek tartozhatnak egy adott anyagra és pontos lemezvastagságra. A recept a vágási előtolást, a vágórést, valamint opcionálisan a lyukasztás és a magasság adatait tárolja. A projektek, a szerszámkönyvtárak és az MCP szerszámdefiníciói megőrzik ezeket a sorokat. A szerszámoldal megőrzi őket, de még nem jeleníti meg egyszerű anyagsorként, és receptszerkesztőt sem kínál.

A tárolt recept még nem módosítja a műveletet és a posztolt programot. A mezőket, az ellenőrzést és a jelenlegi korlátozásokat lásd: [Tárolt plazmapisztoly-receptek](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Importálás és exportálás

Az **Export library…** a dokumentum összes szerszámát egy `.camtools` fájlba, egy Tormach PathPilot `.csv` szerszámtáblázatba vagy egy Hurco WinMax `.TCM` könyvtárba írja (a mentési szűrő vagy a kiterjesztés alapján). Ha a választott fájlnévnek nincs kiterjesztése, a CamCraft hozzáfűzi a `.camtools` kiterjesztést. A natív formátum JSON, amely a `format: "camcraft-tools"` jelölést, egy `version` mezőt, a `units: "mm"` beállítást és `{name, definition}` rekordok `tools` tömbjét tartalmazza. Az író a tárolt szerszámadatok által megkövetelt verziót választja; a szerszámtartó-hivatkozásokat tartalmazó könyvtárhoz legalább 4-es verzió szükséges. A balos forgácsolószerszámot tartalmazó könyvtárhoz 7-es verzió szükséges. A 8-as verzió szerszámalkatrészeket és szerszám-összeállításokat tartalmaz. Az importálás ugyanabban a visszavonási lépésben adja hozzá a szerszámalkatrészeket, és az azonos tartalmú alkatrészt újra felhasználja. Az azonos azonosítójú, de eltérő alkatrészt elutasítja. A `.camtools` fájlban a hosszak akkor is milliméterben maradnak, ha a kijelzés hüvelyket használ. A vezérlő szerszámszámai a dokumentumhoz tartoznak, és a `.camtools` definíciók nem tárolják őket.

Az **Import library…** elfogadja az ebben a natív formátumban lévő `.camtools` vagy `.json` fájlokat, a Tormach PathPilot `.csv` marógép-szerszámtáblázatait és a Hurco WinMax `.TCM` szerszámkönyvtárait. Elfogadja `{name, definition}` rekordok csupasz JSON-tömbjét is, például az MCP `get_job` által felsorolt szerszámokat. Önmagában a `.json` kiterjesztés nem tesz kompatibilissé egy gyártói könyvtárat. A Fusion és a HSMWorks könyvtárformátumai nem támogatottak.

A fájl megnyitása előtt válassza ki az importálási módot:

| Mód | Hatás |
| --- | --- |
| **Add (rename duplicates)** | Megtartja a meglévő szerszámokat. Az azonos szerszámot kihagyja. A már használt nevű, eltérő szerszámot `Name (2)` névre nevezi át, majd a következő szabad utótagot használja. |
| **Update same-named** | Helyben frissíti az egyező nevű szerszámokat. Megtartja a vezérlőbeli számukat és a műveleti hivatkozásokat. Az új neveket hozzáadja. |
| **Replace library** | Frissíti az egyező neveket, és hozzáadja az újakat. Eltávolítja a dokumentum azon szerszámait, amelyek nem szerepelnek a fájlban, kivéve, ha egy művelet használja őket. |

Az **Import tool holders** (a **Settings > Tools and import** alatt; az **Import…** menüben hivatkozás vezet hozzá) határozza meg, hogy az importált testek a szerszámokkal együtt átkerüljenek-e. Alapértelmezés szerint be van jelölve, és felhasználói beállításként megőrződik. Add módban a jelölés törlése csupasz szerszámrekordokat ad hozzá. Update vagy Replace módban a jelölés törlése megtartja a dokumentum meglévő szerszámtartóját; a test nélküli fájl szintén megtartja ezt a tartót. A megtartott szerszámtartónak illesztés szempontjából meg kell felelnie a beérkező szerszámnak. Az importált test megváltozása elavulttá teheti a műveleteket.

Az asztali alkalmazás ugyanezen szakaszában található egy **cadmpeg program** sor: a natív CAD-fájlokhoz való cadmpeg konverter teljes elérési útja. Hagyja üresen, ha a PATH-ban kell keresni. Az elérési útnak abszolútnak kell lennie; az elutasított elérési utat az állapotsor megnevezi, és semmi sem változik. Még egyetlen natív formátum konvertálása sem történik rajta keresztül.

Minden módosítás előtt megtörténik a teljes fájl és a tervezett importálás ellenőrzése. Egy importálás egyetlen visszavonási lépés. Az eredmény megadja, mely szerszámok lettek hozzáadva, átnevezve, kihagyva, frissítve, lecserélve vagy eltávolítva, és mely szerszámtartók érkeztek meg. A felület nélküli adatcseréhez lásd: [CLI](@/guide/automate/cli.md) és [MCP](@/guide/automate/mcp.md).

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Gépi szerszámtáblázatok (Tormach PathPilot és Hurco WinMax)

A CamCraft importálja és exportálja a vezérlő szerszámtáblázatait, így a munkában szereplő szerszámszámok és átmérők minden sor újbóli begépelése nélkül egyeznek a gépével vagy szimulátorával.

### Tormach PathPilot (.csv)

**Szerszámok átvitele a PathPilotból a CamCraftba:**

1. A PathPilot vezérlőn (vagy a PathPilot Hubon) nyissa meg az **Offsets** lapot, és válassza az **Export** lehetőséget.
2. Írjon be egy fájlnevet, és mentse a `.csv` fájlt. Gépen a **File** lapról másolja a fájlt USB-meghajtóra.
3. A CamCraftban állítsa a dokumentum mértékegységét (**mm** vagy **Inches**) a PathPilot gép mértékegységére (vagy MCP-/szkripthívásokban adja át a `"units"` paramétert).
4. Nyissa meg a **Tool library** ablakot, válasszon importálási módot (használja a **Replace library** módot, ha egy azonos `T` számokat használó meglévő szerszámkészletet cserél le), majd a `.csv` fájl kiválasztásához válassza az **Import library…** parancsot.

A CamCraft minden kitöltött sorból beolvassa a szerszámszámot (1–1000), az átmérőt, a leírást és az opcionális jelöléseket (`R:` sarokrádiusz, `loc:` élhossz, `<n>FL` élek száma, anyag és a Tormach `[part]` száma). A PathPilot `Description` mezőjét megtartja szerszámnévként, az üres szerszámhelyeket pedig kihagyja. A PathPilot `Z offset` értékei gépi helykitöltők, és nem számítanak a szerszám kinyúlásának; a negatív `Max RPM` értékek (például `-2.0` egy tapintónál) jelölők, nem orsófordulatszámok. A szerszámpályák generálása előtt pótolja a CamCraftban a hiányzó mezőket, például az élek számát, az élhosszt, a fordulatszámot és az előtolást, valamint a szerszámtartó geometriáját.

**CamCraft-szerszámok küldése a PathPilot Hubra vagy a gépre:**

1. Rendelje hozzá minden szerszámhoz azt a vezérlőbeli szerszámszámot (`1`–`1000`), amelyet posztolni szeretne. Posztoláskor a CamCraft ezeket a vezérlőbeli szerszámszámokat `T<n>` formában írja ki (a szerszám hosszkorrekciókat pedig `H<n>` formában).
2. A **Tool library** ablakban válassza az **Export library…** parancsot, és mentse `.csv` kiterjesztéssel (a PathPilot gépének vagy Hub-profiljának megfelelő dokumentum-mértékegységekkel). A CamCraft kiírja a kötelező `Mill Tool Table` fejlécsort és a `Tool number,Description,Z offset,Diameter,...` oszlopokat, nullázott eltolásokkal.
3. A PathPilotban vagy a PathPilot Hubon nyissa meg az **Offsets** lapot, válassza az **Import** lehetőséget, és jelölje ki az exportált `.csv` fájlt, hogy a szimulátorban vagy a gépen ugyanazok a szerszámszámok és átmérők legyenek, mint a posztolt `.nc` programban. Forgácsolás előtt a vezérlőn mérje be érintéssel vagy írja be a szerszámok Z irányú szerszám hosszkorrekcióit.

### Hurco WinMax (.TCM)

Az **Import library…** a Hurco WinMax `.TCM` XML szerszámkönyvtárakat is beolvassa, és megőrzi a szerszámszámokat, neveket, átmérőket, élszámokat, vágóél- és szerszámhosszakat, szögeket, csúcssugarakat, menetemelkedéseket, gyártóneveket és az `AbsoluteGaugeLength` értéket (a szerszámtartó mérőhosszaként). A Hurco `ToolType` kódjait a program szigorúan a CamCraft szerszámfajtáihoz rendeli; ha egy WinMax szerszámtípusnak nincs megfelelő fajtája a CamCraftben (például reteszhorony-maró, fecskefarkú maró, sarokkerekítő maró vagy hátoldali süllyesztő), azt a program nem találgatással sorolja be, hanem elutasítja, és megnevezi.

Az **Export library…** `.TCM` kiterjesztéssel BOM-mal és CRLF sorvégekkel ellátott UTF-8 XML fájlt ír, amely csak a CamCraft által kezelt szerszámgeometria-mezőket tartalmazza. A vezérlő állapotadatai (`UsedTime`, `Flags`, `GeometryFlags` és a tapintó eltolási indexei) kimaradnak, így a WinMaxba való importálás nem nullázza le a szerszáméltartam- és a tapintóadatokat. Azt, hogy a WinMax 9.01 vezérlő elfogadja-e az exportált részleges `.TCM` fájlokat, még a gépen ellenőrizni kell.

Az, hogy a fájl mit ad meg `AbsoluteGaugeLength` értékként, a szerszám szerszámtartójától függ:

| Szerszámtartó | `AbsoluteGaugeLength` |
| --- | --- |
| Nincs szerszámtartó-test | A szerszám szerszámtartó-hossza, ahogyan a szerszámnál meg van adva |
| Könyvtári szerszámtartó (kiválasztott vagy a gép alapértelmezettje) | A könyvtárban szereplő mérőhossz |
| Esztergaszerszám-tartó test (kiesztergáló rúd) | A szerszám szerszámtartó-hossza, ahogyan a szerszámnál meg van adva |
| Rajzolt szerszámtartó-profil, importált szerszámtartó-test, alkatrészekből felépített összeállítás | Nincs fájl: az exportálás elutasítja a szerszámot |

A rajzolt vagy importált szerszámtartó, illetve az alkatrész-összeépítés nem ad meg mérőhosszt, és nem ismert, mit tesz a WinMax vezérlő olyan szerszámmal, amelynél ez az elem hiányzik. Az exportálás az ilyen szerszámot megnevezve elutasítja, és nem ír fájlt. Exportálja `.camtools` formátumba, amely a teljes szerszámtartót megtartja.

Az exportálás azt a szerszámot is elutasítja, amelynek szerszámtartó-átmérőjét a fájl nem tudja tárolni: az importálás a mérőhosszal rendelkező szerszámhoz olyan szerszámtartót ad, amelynek átmérője a szárátmérő kétszerese, de legalább 20 mm. Az ennél szélesebb szerszámtartót, például egy könyvtári szerszámtartót, az exportálás elutasítja, és megnevezi; a megtartásához használjon `.camtools` fájlt.

## Szerszámszámozás

A **Tool number** a gép vezérlőbeli számát állítja be. A nulla a szerszámnak a dokumentum szerszámlistájában elfoglalt helyét jelenti, egytől kezdve a számozást. A kifejezetten megadott számnak 1 és 99999 között kell lennie. Egy gép ennél kisebb vezérlőbeli korlátot is megadhat (`tooling.max_tool_number`, lásd: [Gépek](@/guide/check-and-post/machines.md)); minden posztprocesszor elutasítja az e feletti szerszámszámot. A szerszámszám adja a posztolt `T` szót, valamint a hosszkorrekció számát ott, ahol a posztprocesszor használ ilyet. A PathPilot `.csv` vagy Hurco `.TCM` táblázatból importált szerszámok megtartják a fájljukban szereplő vezérlőbeli számokat (`T<n>`), és az importálás egyetlen visszavonható lépés.

Két különböző szerszám nem használhatja ugyanazt a kifejezetten megadott számot. Egy későbbi, posztoláskori ellenőrzés azt is észleli, ha egy kifejezetten megadott szám egybeesik egy, a listabeli helyből automatikusan adódó számmal. Az ellenőrzés az egyes gépeken használt szerszámokra vonatkozik, beleértve az adott gép különböző felfogásaiban használt szerszámokat is. Posztolás előtt adjon eltérő számokat, amelyek megegyeznek a valódi gép szerszámtáblázatával.

## Gyakori elutasítások

| Üzenet vagy feltétel | Tevékenység |
| --- | --- |
| `the document has no tools to export` | Exportálás előtt adjon hozzá egy szerszámot. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, nem támogatott verzió vagy nem támogatott mértékegység | Használjon érvényes `.camtools`, PathPilot `.csv` vagy Hurco `.TCM` fájlt. A PathPilot 1. sorát hagyja változatlanul. |
| Egy szerszám kétszer szerepel, nincs neve, vagy érvénytelenek a méretei | Javítsa a megnevezett rekordot. A méreteknek végesnek és a szerszámtípushoz érvényesnek kell lenniük. |
| A Hurco szerszámtípushoz nincs CamCraft szerszámfajta | Távolítsa el vagy alakítsa át a megnevezett, nem támogatott Hurco szerszámtípust (például reteszhorony-maró, fecskefarkú maró vagy hátoldali süllyesztő). |
| `tool number T<n> is already '<other>'s` | Használja a **Replace library** módot, vagy előbb számozza át a dokumentumban az ütköző számú szerszámot. |
| `nothing to import` | Minden importált szerszám már megegyezik a dokumentumban lévővel. Nincs szükség módosításra. |
| `replace would remove tool` | Tartsa meg azt a szerszámot a könyvtárban, vagy rendeljen másik szerszámot a megnevezett művelethez. |
| Egy megtartott vagy importált test illesztése nem lehetséges | Javítsa a szerszám és a test méreteit vagy elhelyezését. Az importálás semmit sem alkalmaz. |
| Egy illesztési kényszer hiányzik vagy nem egyértelmű | Adja meg a szükséges koordinátakereteket, és válassza ki a megnevezett cél- és darab-koordinátarendszert. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Használja a Haas posztprocesszort, amely a balmenetes menetfúrást G74 kóddal írja ki. Minden más posztprocesszornál használjon jobbmenetes menetfúrót, vagy készítse el a menetet más módon. |
| `would both post as T` | Adjon a két megnevezett szerszámnak eltérő vezérlőbeli számot. |

Ezek az ellenőrzések nem helyettesítik a mérést, a helyes gépi szerszámtáblázatot és [a program bejáratását](@/guide/fundamentals/proving-out.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
