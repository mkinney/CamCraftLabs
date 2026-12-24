+++
title = "Első indítás"
description = "Az ablak, a menüszalag és az első szerszámpálya."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Először kipróbálás böngészőben

Ha ennek a webhelynek a kiadásához tartozik böngészős változat, a [CamCraft a böngészőben](@/app.md) telepítés nélkül megnyitja (WebGL2-t támogató böngésző kell hozzá: aktuális Chrome, Firefox, Edge vagy Safari), így körülnézhet az alább leírt ablakban; ha nem tartozik hozzá, az az oldal ezt jelzi, a kezdőlap pedig megmondja, melyik eset áll fenn. A böngészős változat a modellt vagy a projektet a böngésző fájlválasztójával nyitja meg. A Save és a Save As letölti a projektet. A Post letölti a programot, ha az Output egyetlen egyesített programra van állítva; a műveletenként külön fájlt elutasítja. A felfogási lap, a szerszámlista, a megmunkált előgyártmány STL-fájlja és a szerszámkönyvtár exportja szintén fájlként töltődik le. Azok a fájlparancsok, amelyekhez olyan mappa vagy választóablak kell, amellyel a böngésző még nem rendelkezik (legutóbbi fájlok, témafájlok, befogókészülék-fájlok és a befogókészülék-könyvtár, valamint néhány export, például az Agie ellenőrzőfájl, a profil DXF és a szerszámtartó-fájlok), szürkítve jelennek meg, vagy a program elutasítja őket, és az okot az állapotsorban írja ki. Valódi munkához telepítsen [asztali változatot](@/guide/getting-started/install.md).

## Az ablak

Az ezen az oldalon szereplő billentyűparancsok a Ctrl billentyűvel vannak megadva. macOS rendszeren helyette a Cmd billentyűt nyomja le (Cmd+N, Cmd+O és így tovább): a CamCraft ott a parancsbillentyűhöz köti őket.

- **Az alkalmazássáv** a legfelső sötét csík. A bal oldalán található a CamCraft név és a **File**, **Edit**, **View**, **Operations**, **Window** és **Help** menü; utána a **Save**, **Undo** és **Redo** gyorsművelet, a **Home** gomb (a kezdőoldal, lásd alább) és a megnyitott dokumentum lapja bezárás gombbal. A jobb oldalán a **Donate**, **Feedback**, **Help** és **Settings** található. Minden menü ugyanabból a parancstáblából épül fel, mint a menüszalag, ezért egy parancs csak egy menüben szerepel, a párbeszédablakot megnyitó sor pedig „…” jelre végződik. A **Operations** menü tartalma: Setups, Stock és Origin, minden műveleti szakaszhoz egy-egy almenü, Generate, valamint Simulate, Paths és Deviate. A **View** menüben található a **Panels** almenü (a böngésző, a tulajdonságok, a gépek és az AI Chat panel megjelenítése vagy elrejtése, panelelrendezések, elrendezés visszaállítása) és a **Theme** almenü (a témák, **Browse…** és a színlátási módok). Ha az ablak túl keskeny, a ki nem férő menük egy **More** menü mögé kerülnek.
- **A menüszalag** az alkalmazássáv alatti kártya. A lapjai a munka sorrendjét követik: **Setup**, egy-egy lap minden olyan műveleti szakaszhoz, amelyet a gép futtatni tud, **Simulate** és **Post**. Marásnál a gép lapjai: Setup, 2D, 3D, Drill, Multi-axis, Simulate és Post; az esztergapad lapjai: Setup, Drill, Turn, Simulate és Post. Egy művelet megnyitása kiválasztja a szakaszának lapját. Minden csoport neve a gombjai alatt olvasható (a Setup lapon File, Setup, Edit és View; egy szakasz lapján Create, Toolpath, Inspect és Output; a Simulate lapon Playback, Stock és View; a Post lapon Output és File). Egy csoport nevére kattintva megnyílik a csoport összes parancsát tartalmazó menü. Legalább 800 pont magas ablakban a gombokon felirat van; alacsonyabb ablakban a sor csak ikonokat mutat, és minden gomb buboréksúgója megadja a parancsát. Keskeny ablakban a gombok keskenyebbek lesznek, majd egy csoport egyetlen gombbá csukódik össze, végül a sor végén lévő **»** menübe kerül; egyetlen parancs sem marad el. A Left és a Right billentyűvel lehet a lapok között lépni.
  - **Setup:** a File csoport elemei: {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (modell importálása, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projekt, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) és **Save As** (Ctrl+Shift+S). A Setup csoport elemei: {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (a nullponteltolás) és {{ <icon name="tools" /> }} **Tools**. Az Edit csoport elemei: **Undo** (Ctrl+Z) és **Redo** (Ctrl+Y). A View csoport elemei: **Panels** és **Theme**. A **Panels** gomb megjeleníti vagy elrejti a Browser, Properties, Machines és AI Chat panelt. A **Panel setups...** elmenti a panelek elrendezését; a **Reset layout** visszaállítja az alapértelmezett elrendezést.
  - **A gépüzemmód** (Milling – marás, Turning – esztergálás, Mill-turning – maró-esztergálás) egyetlen gomb a lapsor bal oldalán. Kattintson rá, majd egy sorra a munkaterület átváltásához.
  - **A műveleti lapok** a gépüzemmódtól függenek. Marásnál a lapok: **2D**, **3D**, **Drill** és **Multi-axis**; az esztergapadnál: **Turn**. A Create csoport sorolja fel a műveleteket. Egy műveletre jobb gombbal kattintva rögzítheti azt (legfeljebb négy rögzítés). A Toolpath csoport elemei: {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) és **Delete**. Az Inspect elemei: {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) és {{ <icon name="act-frame-all" /> }} **Frame** (F). Az Output eleme: **Post** (Ctrl+P).
  - Egy szakasz lapja egy sorban mutatja a műveleteit. Ha a lap túl keskeny, az utolsók egy **More** nyíló mögé csukódnak, amely mindegyiket felsorolja. A szürkített művelet a buboréksúgójában megadja, miért szürke.
  - **Simulate:** játssza le a szerszámpályát a **Simulate** gombbal, hasonlítsa össze a megmunkált előgyártmányt a **Deviate** gombbal, jelenítse meg a pályákat a **Paths** gombbal, vagy igazítsa a nézetet a jelenetre a **Frame** gombbal.
  - **Post:** a {{ <icon name="act-post" /> }} **Post** kiírja a programot; a **Save** és a **Save As** elmenti a projektet.
  - **Search commands** a lapsor jobb végén lévő mező. Nyomja meg az **S** billentyűt (amikor egyik szövegmező sem fogadja a billentyűzetet), vagy kattintson a mezőre, írja be egy név, lap, csoport vagy menüútvonal egy részletét, majd nyomja meg az Enter billentyűt, vagy kattintson egy sorra a parancs futtatásához, bármelyik lapon van is. A pillanatnyilag nem futtatható parancs szürkítve jelenik meg a listában.
  - **Fold**: a menüszalagot a lapsorára csukja össze, így a nézet megkapja a parancsok sorának helyét; a **Open** visszahozza. A CamCraft megőrzi a választást, és a következő indításkor is alkalmazza.
- **A böngésző** a dokumentum tartalmát sorolja fel: {{ <icon name="tree-part" /> }} modellek, {{ <icon name="tree-setup" /> }} felfogások a hozzájuk tartozó {{ <icon name="tree-stock" /> }} előgyártmánnyal, {{ <icon name="tree-machine" /> }} géppel, {{ <icon name="act-post" /> }} posztprocesszorral, {{ <icon name="tree-fixture" /> }} befogókészülékekkel és {{ <icon name="tools" /> }} szerszámokkal, valamint a {{ <icon name="tree-op-group" /> }} műveletek.
  - Minden műveletsorhoz tartozik egy állapotszó: **current**, **never** (még nincs generálva), **stale**, **review**, **refused** (a posztprocesszor elutasítja) vagy **blocked**. A csendes vagy figyelmeztetéses sor az állapotszavát a sor végén mutatja; a stale vagy review állapotú, illetve a figyelmeztetéseket tartalmazó sor figyelmeztető jelet is kap. A refused vagy blocked állapotú sor, illetve az, amelynek a generálása meghiúsult, a szó helyett hibajelet és egy "Show ... in Issues" gombot kap (a művelet nevével). A gomb a sorhoz tartozó helyen nyitja meg az Issues kártyát, ahol az ok olvasható. A rámutatáskor megjelenő szöveg az állapotszóval és a művelet fajtájával kezdődik, és tartalmazza a sor figyelmeztetéseit.
  - A sorok a nyilaikkal csukhatók össze, a soron lévő szem ikon pedig elrejti vagy megjeleníti a sort. Egy felfogás sorának választógombja azt teszi az aktív felfogássá. A programsorrend módosításához húzzon el egy műveletet: ha egy sor felső 30 százalékára ejti, az a sor elé kerül, ha a fennmaradó részére, akkor a sor mögé.
  - A billentyűzet a fában is működik: a nyílbillentyűk a sorok között lépkednek, a Left és a Right összecsuk és kinyit, az Enter a kattintáshoz hasonlóan megnyit egy sort, az F2 pedig átnevez egy modellcsoportot.
  - A dokumentum szerszámai a **Tool library** ablakhoz tartoznak – ez a menüszalag Tools cellájából vagy a böngésző View menüjéből érhető el: felsorol minden szerszámot, és benne egy-egy szerszám megnyitható, szerkeszthető és törölhető. Egy felfogás alatt a **Tools in this setup** sorolja fel a felfogás műveletei által használt szerszámokat a szerszámszámukkal együtt.
  - Ha a felfogáshoz nincs gép rendelve, a Machine sorban a **not set** felirat olvasható figyelmeztető jellel; egy kattintás megnyitja a gép oldalát.
  - Amíg a programban nincs művelet, a böngésző alján ez a tipp olvasható: "Setup first: machine, stock and work zero, then the operations in program order." (Először a felfogás: gép, előgyártmány és munkadarab-nullapont, majd a műveletek programsorrendben.)
  - Ugyanaz az állapot, figyelmeztetésszám és posztprocesszor-elutasítási szám jelenik meg a Properties sávjában, a lebegő gombsávokon, a böngésző sorában és az állapotsorban. Az a művelet, amelyet a posztprocesszor elutasít, soha nem mutatja az "OK" vagy az "up to date" feliratot.
- **A tulajdonságpanel** annak az oldalát mutatja, amit kiválasztott. Szerszám esetén az adott szerszám beállításait mutatja; a szerszámkönyvtár böngészése a külön **Tool library** ablakban történik (lásd: [Szerszámok](@/guide/set-up/tools.md)).
- **A nézetablak** a modellt, az előgyártmányt, a szerszámpályákat és a szimulációt jeleníti meg. Ez az a terület, amelyet a böngésző és a tulajdonságok kártyája szabadon hagy, és a nézet a kártyák alá is ki van rajzolva. Nincs lapsora.
- **Az üzenetek** kis értesítésekként jelennek meg a nézetablak jobb alsó sarkában. A közönséges üzenet néhány másodperc múlva eltűnik; az elutasítás vagy a figyelmeztetés addig marad, amíg be nem zárja. Az elutasított posztprocesszálás és a sikertelen importálás az **Issues** kártyán is megmarad.
- **Az állapotcsík** alul, a jobb oldalon három címkét mutat: a **mértékegységet**, a felfogás posztprocesszora által használt **nullponteltolást** (például G54, vagy Heidenhain posztprocesszornál `preset 1`) és a **posztprocesszort**. Vigye az egeret egy címke fölé, hogy elolvassa, mi az. A csík nem mutatja a műveletek számát. A **Regenerate all stale** a háttérben fut egy folyamatjelző kártyával és a **Cancel** gombbal, az ablak pedig használható marad.

### Kártyák, összecsukások és lebegő gombsávok

A böngésző, a tulajdonságpanel és a többi panel lekerekített sarkú kártya, köztük kis hézaggal és lágy árnyékkal. A munkaterület a SolidCraft panelkezelőjén fut: a kártyákat megnyithatja, bezárhatja, összecsukhatja, átméretezheti, egymásra rendezheti és lebegővé teheti, az elrendezést pedig panelelrendezésként mentheti (**View > Panels**). A régebbi verzióval mentett panelelrendezéseket a program betöltéskor átalakítja. Ha egy elrendezés nem alakítható át, a program elutasítja, az üzenetben megnevezi, és az alapértelmezett elrendezés marad; a betöltés soha nem írja felül a mentett fájlt, így egy régebbi verzió továbbra is be tudja olvasni.

Ha összecsuk egy oldalsó kártyát, az a helyén marad fejlécsávként: a fogantyú, a cím az állapotával szövegesen és egy kibontó nyíl, az oszlopa tetején és a nyitott kártya szélességében. Az oszlop többi része a nézeté lesz. A nyílra egyszer kattintva a kártya ugyanazon a helyen és ugyanakkora méretben nyílik meg újra. Az összecsukott sávon végzett kattintás vagy húzás nem jelöl ki semmit, és nem kelti keringésbe a nézetet. Az összecsukás nézetállapot: nem parancs, és semmit nem ad a visszavonási előzményekhez (Undo).

### A nézetablakban

- **A Display kapszula** alul középen a nézetablak eszköztára. Tartalmazza a **Display** gombot és alapértelmezés szerint a nézet vezérlőelemeit: az elöl-, felül-, jobb oldali és izometrikus nézetet, a keringést, a pásztázást, a nagyítást és az összes megjelenítését (fit all). A szerszámpályák és a drótváz kapcsolója nincs rajta az alapértelmezett eszköztáron. A szerszámpályákat a menüszalag Inspect csoportjának **Paths** gombjával jelenítheti meg, a drótvázas megjelenést pedig a Display menüben, a **Display mode** alatt választhatja ki. Mindkét gombot visszateheti az eszköztárra. Gomb hozzáadásához (további nézetek, vetítés, szerszámpályák, drótváz, Generate, Simulate, Post), eltávolításához, balra vagy jobbra mozgatásához, illetve az alapértelmezett gombok visszaállításához kattintson jobb gombbal az eszköztárra, vagy nyissa meg a **Settings > Viewport toolbar** beállítást. Az eszköztáron legfeljebb 12 gomb fér el. A választás az Ön számára őrződik meg, nem a projektben. A többi eszköz (Move, Rotate, pick through, Orbit, Pan, Zoom, world axes, projection) a Display menüben, a tetején lévő **Tools** csoportban található. Keskeny nézetben a kapszula egyetlen Display gombra zsugorodik, és annak menüje sorokként sorolja fel az eszköztár gombjait. A 128 pont széles és 260 pont magas nézetig látható marad; ennél kisebb méretben a nézet nem jelenít meg sem kapszulát, sem nézetiránytűt.
- **Measure features** (a Display menü **Look at** csoportjának egyik sora, az **I** billentyű, vagy a **Measure** a Search commands keresőben) megnyitja a **Measure** panelt. A sor be van jelölve, amíg az eszköz be van kapcsolva; az eszköz bezárásához válassza ki újra a sort, vagy nyomja meg ismét az **I** billentyűt. Kattintson egy alkatrész, egy befogókészülék vagy az előgyártmány egy lapjára, élére vagy pontjára: egy kijelölés kiolvassa az adott elem adatait (lap magassága, területe és normálvektora, furat átmérője és mélysége, él hossza, pont X Y Z koordinátái), a második kijelölés pedig hozzáadja a dX, dY, dZ értékeket, az egyenes vonalú távolságot, valamint két párhuzamos sík lap esetén a köztük lévő hézagot. A leolvasott értékek az aktív felfogás MKR-ében (ez az alapértelmezett) vagy World koordinátákban értendők, és jelzik, mennyire pontos a modell rácshálója. A mérés semmit nem változtat meg, és nem ad hozzá visszavonási lépést. MCP-n keresztül a `measure` ugyanezeket az értékeket adja.
- **A tippsor** a kapszula alatt megnevezi az aktív beviteli módot. Alaphelyzetben az egérműveleteket sorolja fel. Érintőképernyős kézmozdulatnál a koppintást, az egyujjas keringtetést, a kétujjas pásztázást és a csippentéses nagyítást mutatja. Precíziós érintőpados kézmozdulatnál a pásztázást és a csippentéses nagyítást mutatja. Húzás közben a sor a kameramódot is megnevezi.
- **A magasságok jelmagyarázata** bal felül a megnyitott művelet magasságait sorolja fel, mindegyiket a színével és az értékével. A Z magasság a nézetben lapos síkként jelenik meg. Forgótengelyes műveletnél a sugárként megadott magasság a forgástengely körüli átlátszó hengerként jelenik meg, és az értéke "R" betűvel kezdődik.
- **A Move types jelmagyarázat** bal felül a nézetben látható szerszámpályák mozgásfajtáit sorolja fel (előtolás – Feed, bemerülés – Plunge, gyorsmenet – Rapid), mindegyiket a pálya színével. Akkor jelenik meg, amikor a pályák láthatók, valamint a Simulate lapon. Amíg egy művelet Heights csoportja nyitva van, átadja a helyét a magasságok jelmagyarázatának, így a két kártya soha nem látható egyszerre.
- **Az iránynyilak** a pályán kis, kitöltött nyilak egy második színben (a sötét nézetablakban kékeszöld). A méretük minden nagyítási szinten nagyjából azonos marad, és egy hosszú pályán egy hosszú előtolási szakaszra egy nyíl jut.
- **A nézetiránytűnek** a nézet jobb felső sarkában hat tengelyvége van. Kattintson egy végre, hogy az adott tengely mentén nézzen; kattintson rá újra, hogy az ellenkező oldalról nézzen. A **Home** a teljes jelenetet a képbe foglalja, az iránytűn végzett húzás pedig körbeforgatja a nézetet. Az izometrikus nézet az eszköztár **Iso** gombja. Az iránytű alatti felirat megnevezi az aktív nullponteltolást és a nézetet.
- **Az alapértelmezett nézet** a kezelő oldaláról, elölről és felülről néz (+X, -Y, +Z).
- A **WCS page** egy kiszürkített negyedfordulat-gomb súgószövegében (az egérmutatót fölé víve) megadja, miért van a gomb kiszürkítve. A Flip X, Flip Y és Flip Z sorok gombnak látszanak.

### Megjelenés és kontraszt

A kezelőfelület a SolidCraft színpalettáját, az IBM Plex betűtípusokat és a SolidCraft kontrasztszabályát használja: a beépített témákban a törzsszöveg kontrasztja legalább 4.5:1, a másodlagos feliratoké legalább 3:1. A műveleti lapok közül az éppen megnyitott lap és az engedélyezett elsődleges gombok sötétebb kiemelőszín-kitöltést használnak, hogy a felirataik megfeleljenek ennek a szabálynak. A **Donate** kapszula az alkalmazássáv egyszerű vezérlőeleme, a sáv saját árnyalatában, hogy a **Generate** maradjon az egyetlen elsődleges művelet. A figyelmeztetések, a hibák és a sikeres műveletek jelzései megtartják a saját színüket. Az ablakoknak, párbeszédpaneleknek és menüknek hajszálvékony keretük, lekerekítettebb sarkaik és árnyékuk van, az űrlapok vezérlőelemei (jelölőnégyzetek, gombok, legördülő listák, számmezők) pedig a készlet (kit) elemei; az a számmező, amelyből gépelés nélkül lép ki, megtartja a pontos értékét.

Vigye az egérmutatót a menüszalag bármelyik gombja fölé, hogy elolvassa, mit csinál. A kiszürkített művelet a súgóbuborékjában megadja az okát, például "No tool yet - add one (Setup > Tools)" (még nincs szerszám – adjon hozzá egyet) vagy "No stock yet - set up stock first (Setup > Stock)" (még nincs előgyártmány – előbb állítsa be az előgyártmányt).

A Windows, Linux és macOS rendszer összes billentyűparancsa és egérmozdulata a [Billentyűzet és egér](@/guide/getting-started/keyboard-and-mouse.md) oldalon található.

### A kezdőoldal

Ha a CamCraftot fájl megadása nélkül indítja el, és a **Reopen the last project at start** be van kapcsolva (Settings > Appearance), újra megnyitja azt a projektet, amely az utolsó szabályos kilépéskor nyitva volt. Ellenkező esetben a panelek helyén a kezdőoldalt jeleníti meg. Az oldal a legutóbbi projekteket sorolja fel, a legújabbal kezdve. Egy projekt megnyitásához kattintson rá. A már nem elérhető projektfájl ki van szürkítve, és **(missing)** jelölést kap; vigye fölé az egérmutatót, hogy lássa, hol volt. Az oldalon megtalálható még a **Open project…**, a **New project** és a **Back to the project** is.

Az alkalmazássávon lévő **Home** gomb bármikor újra megjeleníti az oldalt. A dokumentumhoz való visszatéréshez nyomja meg újra, vagy válassza a **Back to the project** lehetőséget. Az oldal magától bezárul, amikor a dokumentum megváltozik, például amikor megnyílik egy projekt. Ha nem mentett módosításai vannak, a projekt megnyitása az oldalról először rákérdez, ahogy bármely projektmegnyitás. A menüszalag a verziószámot is megjeleníti, ha van rá hely.

### Példaprojekt megnyitása

A kiadási csomag a program melletti `examples` mappában példaprojekteket tartalmaz. Válassza a **Setup** lap File csoportjában a {{ <icon name="file-import" /> }} **Open** gombot, majd az **Open example** lehetőséget, és válasszon egy projektet. A lista az adott mappában lévő projektfájlokat (`.cc` és `.camproj`) mutatja névsorrendben. Ha a mappában egy sincs, a bejegyzés szövege **No example projects**. A bejegyzés nem jelenik meg, ha a mappa hiányzik, valamint a böngészős változatban. Ha nem mentett módosításai vannak, a példa megnyitása először rákérdez, ahogy bármely projektmegnyitás.

### Fájl megnyitása a parancssorból

Az asztali futtatható fájl egy fájlt fogad el a parancssorban:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

A modellfájlt a program importálja, a projektfájlt megnyitja. Az elérési út mellé opciók is megadhatók. Az olvashatatlan fájl, az ismeretlen kiterjesztés vagy a több fájlelérési út `open refused` állapotüzenetet eredményez, és üres projekt marad. A támogatott kiterjesztéseket és a grafikus felület nélküli (headless) eszköztől való eltérést lásd: [Parancssor](@/guide/automate/cli.md#open-a-file-in-the-window). Ha egy olyan projektet nyit meg grafikus felület nélkül, amelynek csatolt modellfájlja az utolsó mentés óta megváltozott, a projekt akkor is megnyílik: a megváltozott fájlt a program újra importálja, és a megnyitás nem számít sikertelennek.

### Mit lát egy dokumentum megnyitása után

Egy dokumentum megnyitásakor a kamera a megnyitott alkatrészre és előgyártmányra áll be, így a keringtetés az alkatrész körül forgat, nem a régi nézet célpontja körül. Az F billentyűvel bármikor újra beállíthatja a képkivágást. Esztergagépnél a nézetablak a főorsó tengelyét balról jobbra fekteti, a keresztszánnal felfelé (a maró-eszterga gép, vagyis a hajtott szerszámos esztergagép, megtartja a marási nézetet). Ez csak a nézetet változtatja meg, a nullponteltolást és a posztolt programot nem.

### Frissítési értesítések

Az asztali alkalmazás indításkor ellenőrzi a GitHub Releases oldalt, 24 órán belül legfeljebb egyszer. Ha újabb verziót talál, a menüszalagon megjelenik az **Update available: vX.Y.Z** felirat. Válassza ki, hogy a kiadási megjegyzések megnyíljanak a böngészőben. Az indításkori ellenőrzés kikapcsolásához törölje a **Check for updates** jelölését a **Settings** ablakban.

### Névjegy

A **Settings** ablakban van egy **Névjegy** szakasz: mi a CamCraft, a karbantartó és a tárhely hivatkozásai, a build **Version**, **Build time** és **Source commit** adatai, hivatkozások a harmadik felek közleményeire és a CamCraft licencére, valamint a nyilvános GitHub-felhasználónevek **Contributors** listája. A lista a buildben van tárolva, és internetkapcsolat nélkül is megjelenik; az a build, amelyben nincs benne, ezt jelzi. A botok, a karbantartó és a kizárási listán szereplő felhasználónevek nincsenek felsorolva. A CamCraft független az Autodesktől, amely a HSMWorks védjegy tulajdonosa.

### Témák és képernyőolvasók

A szalag, a csoportfeliratai, a művelet lapfülei és a böngészőfa a témából veszik a méretüket és színeiket, így a szöveg és az ikonjelek a Horizon Day és a Teal Night témában is jól olvashatók. A böngésző sorai, a szem alakú kapcsolóik és a helyi menük sorai akadálymentességi címkéket viselnek, így egy képernyőolvasó vagy egy automatizált teszt meg tudja nevezni őket.

A **Settings** ablak **Appearance** oldalán lévő témalistában először a **Dark** és a **Light** áll, majd a SolidCraft megjelenését követő beépített témák, például a Nord, a Gruvbox, a Tokyo Night és a SolidCraft 95. A rövid témalisták (**View > Theme** és a szalag témagombja) a **More themes…** elemmel végződnek, amely ezt az oldalt nyitja meg. A téma az ablakokat, a menüket és a paneleket változtatja meg; a 3D nézet megtartja a Dark vagy a Light hátterét, így a szerszámpályák, a mozgások és a figyelmeztetések minden témában ugyanúgy olvashatók. A **Browse…** egy témafájlt tölt be a CamCraft saját formátumában vagy a SolidCraft témaformátumában. Az aktív színlátási módban nem olvasható témát az alkalmazás már a kiválasztáskor elutasítja, az üzenetben a téma nevét is megadva ("theme not selected: ..."), és semmi sem változik.

### Vonalvastagság és élsimítás

Nyissa meg a **Settings** ablakot az alkalmazássávon, majd válassza a **Graphics** elemet a nézetablak rajzolási módjának beállításához:

- A **Line width** (1, 1.5, 2 vagy 3 pt; az alapértelmezés 1.5) a szerszámpályák, a magassági síkok, a körvonalak és a tengelyek vastagságát állítja be. Ezeknek a vonalaknak mindig sima a szélük.
- Az **Anti-aliasing** (Off, 2x vagy 4x; az alapértelmezés 4x) a modellek és az előgyártmány éleit simítja. A 4x használja a legtöbb grafikus memóriát; lassú integrált grafikus lapkán vegye alacsonyabbra. Az a mintaszám, amelyet a grafikus eszköz nem kínál, megjelenik, de nem választható ki.

Mindkét választás megmarad a következő indításhoz.

A **Settings** ablak bal oldalán oldallista van, valamint egy keresőmező, amely bármelyik oldalon megtalál egy beállítást. A választás azonnal látszik, de csak akkor íródik ki, amikor a **Apply** vagy az **OK** gombra kattint. A **Cancel** gomb vagy az Esc minden módosítást visszaállít. A **Restore page defaults** a megnyitott oldalt állítja vissza az alapértelmezett értékeire. A beállítások nem szerepelnek a visszavonási előzményekben.

## Az Issues kártya

Az **Issues card** a nézet alatti információs és hibaablak. A többihez hasonlóan a panelkezelő egyik kártyája, ezért dokkolhatja, összecsukhatja és lebegővé teheti. Új elrendezésben zárva indul, a zárt kártya pedig pirulaként látszik. A lapfülsorában három lap van: **Issues**, a nyitott problémák számával; **Jobs**, a futó és várakozó generálások számával; valamint **Checks**. A kártya az Issues lapon nyílik meg.

### Issues

Az Issues lapon minden nyitott problémának egy sora van. Minden sor egy jelentéskártya: a címe egy mondatban az ok, az alcíme a szintjét jelölő szó (failed, stale, review vagy note), és egyetlen javítógombja van. A részletekhez nyisson le egy sort; a **Copy details** a teljes okot másolja, és az ok a sor fölé vitt egérmutatónál megjelenő súgószövegben is benne van. A kártya **Report** gombja a hibabejelentő ablakot nyitja meg. A **Delete** gombja semmit sem töröl: a probléma akkor tűnik el, amikor az okát kijavítják, és ezt az állapotsor is kiírja. A sikertelen sorok vannak elöl, a lapfülön lévő szám pedig az összes sort számolja.

| Az ok | A gomb | Mit csinál |
|---|---|---|
| A szerszám nem felel meg a művelethez | **Choose tool** | Megnyitja a művelet oldalát a Tool (szerszám) sornál |
| A posztprocesszor elutasítja a műveletet | **Show warnings** | Megnyitja a művelet oldalát |
| A művelet legutóbbi generálása sikertelen volt (tárolt Failed állapot, lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md)) | **Regenerate** | Újragenerálja a műveletet, ahogyan annak Generate gombja teszi |
| Nyitva van egy **Post refused** ablak | **Show refusal** | Előtérbe hozza azt az ablakot |
| A szerszámpálya elavult | **Regenerate** | Újragenerálja a műveletet, ahogyan annak Generate gombja teszi |
| A műveletnek elolvasandó figyelmeztetései vannak | **Show warnings** | Megnyitja a művelet oldalát |
| A műveletnek csak belépési megjegyzései vannak | **Show warnings** | Megnyitja a művelet oldalát |
| Egy felfogáshoz nincs gép rendelve | **Choose machine** | Megnyitja az adott felfogás Machine (gép) oldalát |

A soha nem generált műveletnek nincs sora; a böngésző **never** jelöléssel mutatja. A sorok ugyanazt a műveletállapotot olvassák, mint a böngésző, a Properties sáv és az állapotsor, így a négy soha nem mond ellent egymásnak. A kártya az egyetlen hely, amely megadja a hiba okát: a sikertelen generálás megnyitja a kártyát a saját soránál, a sáv és a böngésző sora pedig erre mutat. Az elutasítás sora a dokumentum szerkesztése után is megmarad, és ezt a szöveget fűzi hozzá: "The document has changed since." A sor akkor tűnik el, amikor egy posztolás sikeres, amikor bezárja a **Post refused** ablakot, vagy amikor megnyit vagy elkezd egy másik dokumentumot.

### Jobs

A Jobs lapon a futó generálásnak egy sora van: a művelet, az eddigi futási idő, a készültség (százalék, vagy lépés, ha a generátor nem ad végösszeget), egy folyamatjelző sáv és a **Cancel** gomb. Minden várakozó feladatnak is van egy sora **Cancel** gombbal. Egy sor Cancel gombja csak azt a feladatot állítja le, és a várólista folytatódik; a nézet fedvényén lévő **Cancel generation** továbbra is leállítja a futó feladatot, és elveti a várólistát. Ezek alatt a lap felsorolja a sikertelen és az elutasított műveleteket (mindegyiknél ez áll: "see Issues"), az olyan hibát, amelyet egyetlen műveletállapot sem rögzít, a teljes okával, valamint a nemrég generált és megszakított befejezéseket. A lapfül felirata a sikerteleneket és az elutasítottakat külön számolja, például "Jobs 0 · 1 failed". A futó posztolás az első sorban van.

### Checks

A Checks lapon három sor van: **Collision**, **Machine travel** és **Fixture**. Mindegyik ezek egyikét mutatja: passed (megfelelt), failed (nem felelt meg) vagy did not run (nem futott le). Egy ellenőrzés csak akkor felel meg, ha minden műveletnek aktuális szerszámpályája van, és semmit sem talált; egyébként nem futott le, és megadja, hány ilyen van. Gép nélkül a mozgástartomány és a befogókészülék ellenőrzése nem futott le. A Fixture sor megszámolja a testeit. Ha nem talál ütközést, de kihagy egy testet, akkor a **partly checked** feliratot és ezt mutatja: "Not checked: ghost (no geometry to read)." A sikertelen ellenőrzés a lapfül feliratában is látszik ("Checks · 1 failed"). A posztolás előtti kapu továbbra is érvényes.

### Az Issues pirula

Csukja össze vagy zárja be a kártyát, és az **Issues pill** lesz belőle a nézet bal alsó részén. A pirulán az "Issues" felirat, majd egy ikonjel és a darabszámok láthatók szövegként, például "1 failed · 1 note". A nyitva lévő **Post refused** ablak külön, "refused" néven számít, így a "failed" szám megegyezik a böngésző pirulájában lévő sikertelen és elutasított műveletek számával. A pirulára egyet kattintva a kártya újra megnyílik. A pirula bezáró gombja nem törli ("Issues cannot be cleared"): a problémák akkor tűnnek el, amikor az okukat kijavítják.

<a id="a-first-toolpath"></a>

## Az első szerszámpálya

1. **Modell importálása.** Kattintson a {{ <icon name="folder-open" /> }} **Model** gombra, és válasszon egy STL-, OBJ- vagy STEP-fájlt. Ha az importált rácshálón lyukak vannak, a modell oldalán ott a **Repair mesh**, amely egyesíti a csúcspontokat, kitölti a lyukakat, és jelenti, mit módosított. A befelé irányított körüljárású zárt STL- és OBJ-héjakat az importálás kifelé fordítja, így a tömörtest-ellenőrzéseik az alkatrész külsejét használják. Az a zárt STEP-héj, amelynek rácshálózásakor falak hiányoznak, **Incomplete** jelöléssel betölthető megtekintéshez és felfogáshoz. Az oldala megnevezi a lyukat; a posztolás minden rajta lévő műveletet elutasít. Exportáljon újra egy hibátlan modellt, vagy importáljon STL-fájlt; a lapszámkeret növelése nem javítja ki a hiányzó falakat.
2. **Az előgyártmány megadása.** Kattintson a {{ <icon name="tree-stock" /> }} **Stock** gombra. Az előgyártmány lehet hasáb, henger vagy egy modell másolata.
3. **A nullponteltolás elhelyezése.** Kattintson a {{ <icon name="tree-wcs" /> }} **Origin** gombra annak a munkadarab-koordinátarendszernek (MKR) a beállításához, amelyben a program íródik.
4. **Szerszám hozzáadása.** Kattintson a {{ <icon name="tools" /> }} **Tools** gombra, majd a **New tool…** elemre. Adja meg a maró vagy kés típusát és méretét, majd válassza az **Add tool** gombot. A szerszámtartókról, a szerszámszámokról, valamint a `.camtools` könyvtárak importálásáról és exportálásáról lásd: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md).
5. **Művelet hozzáadása.** Válasszon egyet egy műveletcsoportból, például a {{ <icon name="op-face" /> }} **Face** elemet a **2D** lapon. Az oldala lapfülekkel nyílik meg: Geometry, Heights, Passes, Lead in / Lead out (ráállás / leállás), Feeds (előtolások) (néhány típusnál Machine is). Egy adott típus csak azokat a lapfüleket mutatja, amelyekhez vannak beállításai.
6. **Generálás.** Kattintson az oldal alján a {{ <icon name="act-generate" /> }} **Generate** gombra. Az **Apply** generálás nélkül érvényesíti a módosított beállításokat; a **Clear toolpath** eltávolítja a pályát, de a műveletet megtartja.
7. **Ellenőrzés.** A {{ <icon name="act-simulate" /> }} **Simulate** funkcióval lejátszhatja a programot az előgyártmányon, a {{ <icon name="tree-stock" /> }} **Deviate** funkcióval pedig összehasonlíthatja a megmunkált előgyártmányt a modellel.
8. Mentse a projektet (`.cc`) a {{ <icon name="device-floppy" /> }} **Save** gombbal, majd {{ <icon name="act-post" /> }} [posztolja](@/guide/check-and-post/posting.md).

További feladatok: [Gyakori munkafolyamatok](@/guide/getting-started/workflows.md).

Teljes első alkatrészek, mindegyik egy-egy gépen: [Az első felsőmarós alkatrésze](@/guide/getting-started/first-router-part.md) (lemezanyag megmunkálása CNC felsőmarón) és [Az első 4 tengelyes alkatrésze](@/guide/getting-started/first-4axis-part.md) (indexelt 3+1 megmunkálás Tormach 770MX gépen, microARC 4 egységgel). Ugyanezen a gépen [Az első folyamatos 4 tengelyes programja](@/guide/getting-started/first-continuous-4axis-part.md) egy olyan programot posztol és futtat le üresjáratban, amely az előtolásos mozgások közben forgatja az A tengelyt.

## Visszavonás

A dokumentum minden módosítása egy parancs, ezért a Ctrl+Z és a Ctrl+Y (macOS rendszeren Cmd+Z és Cmd+Y) végiglépked az importálásokon, az előgyártmányon, a szerszámokon, a műveletbeállításokon és a felfogásokon. A témaváltások, a nézet mozgatása, az egérmutató elemek fölé vitele és a szimuláció lejátszási pozíciója nem része az előzményeknek.

Mielőtt modellt importál, olvassa el ezt: [Mértékegységek és koordináták](@/guide/reference/units-and-coordinates.md). Az STL- és az OBJ-fájlnak nincs mértékegysége, és a 25.4-szeres hiba könnyen elkerüli a figyelmet.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
