+++
title = "Billentyűzet és egér"
description = "Minden billentyűparancs és mutatóeszköz-mozdulat Windows, Linux és macOS rendszeren."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a CamCraft által jelenleg kiosztott billentyűket és mutatóeszköz-mozdulatokat sorolja fel. Minden sort összevetettünk a kóddal. A billentyűk a platform parancsbillentyűjét használják: Windows és Linux alatt a Ctrl, macOS alatt a Cmd billentyűt. Ahol egy sorban **Control** áll, ott minden platformon a fizikai Control billentyűről van szó, nem a Cmd billentyűről. Ami nem szerepel táblázatban, az a [Még nincs kiosztva](#not-bound-yet) részben található.

## Fájl és szerkesztés

| Tevékenység | Windows/Linux | macOS |
|---|---|---|
| Új dokumentum | Ctrl+N | Cmd+N |
| Modell megnyitása | Ctrl+I | Cmd+I |
| Projekt megnyitása | Ctrl+O | Cmd+O |
| Mentés | Ctrl+S | Cmd+S |
| Mentés másként | Ctrl+Shift+S | Cmd+Shift+S |
| A program posztprocesszálása | Ctrl+P | Cmd+P |
| Kilépés | Ctrl+Q | Cmd+Q (az alkalmazásmenü Quit parancsa ugyanezt teszi) |
| Visszavonás | Ctrl+Z | Cmd+Z |
| Mégis | Ctrl+Y vagy Ctrl+Shift+Y | Cmd+Y vagy Cmd+Shift+Y |
| A kijelölt művelet másolása | Ctrl+C | Cmd+C |
| A másolt művelet beillesztése | Ctrl+V | Cmd+V |
| A kijelölt elem törlése | Delete | Fn+Delete (az előre törlő billentyű; hardveren nem ellenőriztük) |
| Beírt érték érvényesítése (paramétermezők és a STEP-felületkeret mezői) | Enter | Enter (Return) |

Az új dokumentum, a megnyitás, a mentés, a posztolás, a kilépés, a másolás, a beillesztés és a törlés nem csinál semmit, amíg a billentyűzet egy szövegmezőben aktív, így a begépelt betű soha nem nyit meg párbeszédablakot. A visszavonás és a mégis mindenhol működik.

Az ablak mögötti dokumentumot módosító billentyűk (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P és I) szintén nem csinálnak semmit, amíg egy könyvtár, szerkesztő, beállítási vagy kérdező ablak van nyitva, például a szerszámkönyvtár, és az állapotsor jelzi, melyik ablak fogja a billentyűt; a File billentyűk (New, Open, Save, Post, Quit) továbbra is működnek.

## Ablakok és rákérdezések

Az Escape az egymásra nyílt ablakok közül a legfelsőt zárja be: **Tips**, **Keyboard shortcuts**, **Panel setups**, a **Set API key** beviteli ablak és hasonló ablakok. Egy lenyomás egy ablakot zár be, az alatta lévőt soha, és amíg egy rákérdezés nyitva van, az Escape várakozik. A **Set API key** beviteli ablak bezárása semmit sem tárol el.

Az Enter soha nem válaszol meg döntést kérő rákérdezést. A **Unsaved changes** ablakban kattintson a **Save**, **Don't Save** vagy **Cancel** gombra; a felülírásra rákérdező ablakban kattintson a **Save As**, **Overwrite** vagy **Cancel** gombra. Az Escape és a bezárás gomb a **Cancel** gombnak felel meg.

## Műveletek

| Tevékenység | Windows/Linux | macOS |
|---|---|---|
| A kijelölt művelet generálása | Ctrl+G | Cmd+G |
| Szimuláció | Ctrl+M | Cmd+M |
| Parancsok keresése (szövegmezőn kívül) | S | S |

## Nézet

| Tevékenység | Windows/Linux | macOS |
|---|---|---|
| A teljes jelenet keretbe foglalása | F | F |
| Váltás a perspektivikus és az ortografikus vetítés között | P | P |
| A nézet elforgatása 15 fokkal | Nyílbillentyűk: Balra, Jobbra, Fel vagy Le | Ugyanaz |
| A nézet elforgatása 90 fokkal | Shift és egy nyílbillentyű | Ugyanaz |
| Nagyítás vagy kicsinyítés 1.25-szörös léptékben a nézet közepe körül | PageUp vagy PageDown | Ugyanaz |
| Elemek mérése: bekapcsolás vagy bezárás (szövegmezőn kívül) | I | I |
| A kezelőfelület léptékének növelése | Ctrl+Plus vagy Ctrl+Equals | Cmd+Plus vagy Cmd+Equals |
| A kezelőfelület léptékének csökkentése | Ctrl+Minus | Cmd+Minus |
| A kezelőfelület léptékének visszaállítása | Ctrl+0 | Cmd+0 |

## Egér a nézetablakban

| Tevékenység | Windows/Linux | macOS |
|---|---|---|
| Keringés | Húzás a bal gombbal (4 px elmozdulás után), vagy húzás a középső gombbal | Ugyanaz. A középső gombos húzáshoz középső gomb szükséges |
| Eltolás | Húzás a jobb gombbal | Ugyanaz |
| Nagyítás | Soronként vagy oldalanként görgető egérgörgő, a kurzor felé (lásd alább a görgő beállításait) | Ugyanaz |
| Kiválasztás (modell kijelölése, illetve lap, él vagy csúcspont kijelölése az adott módokban) | Bal kattintás húzás nélkül | Bal kattintás húzás nélkül |
| Ugrás szabványos nézetre a nézet-iránytűvel | Bal kattintás egy tengely végére (az ellenkező oldalhoz kattintson rá újra) | Ugyanaz |
| Minden keretbe foglalása a nézet-iránytűvel | Bal kattintás a **Home** gombra | Ugyanaz |
| Keringés a nézet-iránytűvel | Húzás az iránytűn | Ugyanaz |

A görgő beállításai a **Settings > Navigation** helyen, az egérkiosztás alatt találhatók:

- **Reverse zoom direction**: alapértelmezés szerint kikapcsolva. Megfordítja a görgővel, csippentéssel és húzással végzett nagyítás irányát. A **SolidWorks** kiosztás kiválasztásakor bekapcsol.
- **Zoom to the cursor**: alapértelmezés szerint bekapcsolva. Kikapcsolva a nagyítás a nézet közepe körül történik.
- **Mouse wheel zoom speed**: alapértelmezés szerint 1.00x, 0.25x és 4.00x között. A görgő minden egyes kattanásának mértékét skálázza.
- **Smooth wheel zoom**: alapértelmezés szerint bekapcsolva. Kikapcsolva minden kattanás egyetlen képkockában érvényesül.

A nyílbillentyűk, valamint a PageUp és a PageDown billentyű csak akkor működnek, ha a mutató a nézet fölött van, egyetlen mezőn vagy vezérlőelemen sincs a billentyűzetfókusz, és nincs nyitva menü vagy felugró ablak. A futó szimuláció magának tartja a nyílbillentyűket. A megnyitott szimuláció magának tartja a PageUp és a PageDown billentyűt.

A Keringés és az Eltolás sor a CamCraft saját egérkiosztását mutatja, ez az alapértelmezett. A középső és a jobb gomb működésének módosításához nyissa meg a **Settings > Navigation** helyet, és válasszon egy **Mouse mapping** beállítást: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD vagy HFSS. A lista megegyezik a SolidCraft listájával, így mindkét program használhatja ugyanazt a kiosztást. A lista alatti sor leírja, mit csinál az egér, és a nézetben lévő súgósor is a kiosztást követi. A bal gombos húzás minden kiosztásban keringést végez, kivéve, ha a kiosztás a Shift vagy az Alt lenyomva tartása mellett más műveletet rendel ehhez a húzáshoz. A választás az Ön számára őrződik meg, nem a projektben.

Az Orbit, a Pan és a Zoom gomb egy eszközt rögzít **fizikai egérhez**. Az eszköz bármelyik egérgombbal végzett húzást átveszi. A közvetlen érintés és a precíziós érintőpad mozdulatai nem használják ezt a rögzített egéreszközt.

Modell módban az üres területre való egyszerű kattintás megszünteti a kijelölést. A nézetablakban a jobb kattintás nem nyit menüt; az egérkiosztás jobb gombos húzását indítja el (alapértelmezés szerint eltolást), ezért a mozgatás nélküli jobb kattintás nem csinál semmit.

## Érintőképernyő és érintőpad

Érintőképernyőn a koppintás kiválaszt, az egyujjas húzás pedig keringést végez, ugyanúgy, mint a bal gomb. Két ujjal eltolható a nézet, a csippentés pedig a mozdulat középpontja körül nagyít. Az érintéses mozdulat az utolsó ujj felemeléséig megtartja a nézetet, így egy ujj felemelése soha nem indít véletlenül keringést vagy kiválasztást.

Windows precíziós érintőpadon a kétujjas mozgatás eltolja a nézetet, a csippentés pedig a mutató felé nagyít. Az egérgörgő továbbra is nagyít, mint eddig.

Amíg egy mozdulat folyamatban van, a nézetben lévő súgósor az egér kezelési módjai helyett az érintéses vagy érintőpados kezelési módokat mutatja ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom") (érintés: koppintás – kiválasztás, egy ujj – keringés, két ujj – eltolás, csippentés – nagyítás). Ezek a mozdulatok csak a nézetet változtatják meg: nem kerülnek be a visszavonási lépések közé.

A rögzített egéreszköz nem változtatja meg ezeket az érintéses és érintőpados műveleteket. Az a görgetés az egérgörgőről, amely sor- vagy lapgörgetésként érkezik, megtartja az egér Zoom műveletét. Amíg az ujjak a képernyőn vannak, a bevitelt a közvetlen érintés kezeli, ezért egy szintetizált görgetés nem adhat hozzá második eltolást vagy nagyítást.

## Mozgatás és forgatás a nézetablak sávjában

Ha a Move vagy a Rotate fogantyúk aktívak, tartsa lenyomva a **Shift** billentyűt egy fogantyú húzása közben, hogy a sáv **Snap** lépésközéhez igazodjon. A mozgatás kezdeti lépésköze 1 mm; a forgatás kezdeti lépésköze 90 fok. A Snap értékét módosítsa a feladatnak megfelelően. A mozgatási távolságok a dokumentumban megjelenített mértékegységet követik; a szögek fokban értendők.

Érték beírásához válassza ki az X, Y vagy Z tengelyt a nézetablak sávjában, adjon meg egy előjeles távolságot vagy szöget, majd nyomja meg az **Enter** billentyűt, vagy válassza a **Set** gombot. Ha mindkét fogantyúkészlet látható, először válassza a **Move value** vagy a **Rotate value** lehetőséget. Az érték relatív elmozdítás vagy elforgatás, nem abszolút koordináta. Az érvényes bevitel ugyanazt a visszavonható parancsot használja, mint a fogantyú húzása. Az érvénytelen vagy nem véges bevitelt a program elutasítja, és az alkatrész nem mozdul el.

## Kijelölést módosító billentyűk

A nézetablakban végzett kijelölések Face, Edge és Vertex módban hozzáadódnak a nyitott művelet geometriájához. Egy sima kattintás lecseréli a kijelöléseket.

| Tevékenység | Windows/Linux | macOS |
|---|---|---|
| A kijelölések lecserélése erre az egyre | Kattintás | Kattintás |
| Lap, csúcspont vagy él hozzáadása a kijelölésekhez | Ctrl+kattintás vagy Shift+kattintás | Cmd+kattintás vagy Shift+kattintás |
| Egy él hozzáadása, vagy eltávolítása, ha már ki van jelölve (Edge mód) | Ctrl+kattintás vagy Shift+kattintás | Cmd+kattintás vagy Shift+kattintás |
| A teljes laphurok kijelölése, amelyen az él fekszik (Edge mód) | Dupla kattintás az élre | Dupla kattintás az élre |
| Egyetlen rácsháló-szakasz kijelölése a teljes lánc helyett (Edge mód, határolások) | Alt+kattintás | Option+kattintás |
| Egy él eltávolítása a kijelölésekből | Ctrl+kattintás vagy Shift+kattintás a kijelölt élen | Cmd+kattintás vagy Shift+kattintás a kijelölt élen |

Ezek a SolidCraft kijelölési kézmozdulatai.

Határolásnál a Ctrl vagy a Shift (macOS rendszeren a Cmd vagy a Shift) be- vagy kikapcsol egy kijelölést, az élen végzett dupla kattintás a kijelöléseket a hozzájuk tartozó laphurok mentén zárja, az Alt pedig egyetlen szakaszt jelöl ki; ezek ugyanazok a billentyűk, mint fent. A lapon végzett dupla kattintás az érintőleges lapokat jelöli ki. A már kijelölt lapra vagy csúcspontra Ctrl-, Cmd- vagy Shift-kattintással kattintva az kikerül a kijelölésből, ugyanúgy, mint az él.

macOS rendszeren a kijelölést módosító billentyű a Cmd (a platform parancsbillentyűje), így a Control billentyű megmarad a másodlagos kattintás funkciójára.

## Lapok vagy élek kijelölése kerettel

Nyisson meg egy műveletet, és válassza a Face vagy az Edge kijelölési módot. Tartsa lenyomva a Ctrl vagy a Shift billentyűt (macOS rendszeren a Cmd vagy a Shift billentyűt), és húzzon a bal gombbal, hogy elemeket adjon a művelet geometriájához. A SolidCrafttal közös egérkiosztásokban (mindegyikben, kivéve a CamCraft sajátját és az OpenSCAD kiosztást) az üres területen végzett sima bal gombos húzás is keretet rajzol, és a bal gomb nem mozgat kamerát, ugyanúgy, mint a SolidCraftban. A CamCraft saját kiosztásában a sima bal gombos húzás a nézetet forgatja a modell körül. Ez a kézmozdulat nem érhető el, amíg egy másik geometriakijelölő aktív: amíg egy Start/Exit pont kijelölése vagy bármely más kijelölő gyűjt, a húzás nem rajzol keretet, és soha nem cseréli le a művelet megmunkálási geometriáját.

Húzzon jobbra a teljesen a kereten belül lévő elemek kijelöléséhez. Húzzon balra a kereten belül lévő vagy azt érintő elemek kijelöléséhez. A rejtett elemek kimaradnak, hacsak a **Pick through** nincs bekapcsolva. A kijelölés egy visszavonási lépést ad hozzá.

## Jobb kattintásos menük

| Tevékenység | Windows/Linux | macOS |
|---|---|---|
| Művelet a böngészőben: a menüje (parancsok és a típusváltó lista) | Jobb kattintás a sorra | Control-kattintás vagy kétujjas kattintás |
| Modell a böngészőben: befogókészülékként való használat be- vagy kikapcsolása | Jobb kattintás a sorra | Ugyanaz |
| Egy felfogás Operations sora: Paste | Jobb kattintás a sorra | Ugyanaz |
| Egy műveletgomb a menüszalagon: kitűzése vagy a kitűzés megszüntetése | Jobb kattintás a gombra | Ugyanaz |
| Hibaüzenet sora egy oldalon vagy párbeszédablakban: Copy message | Jobb kattintás a sorra | Ugyanaz |

## Képernyőolvasók és a mezők sorrendje

A műveleti oldalak minden beviteli mezőjének van a képernyőolvasók számára elérhető neve: a sorának címkéje. Egy műveleti oldal mezői a Tab és Enter billentyűkkel bejárható mezősorrendet követik. Ide tartozik a huzalszikra-művelet kúpszöge és tartófüleinek száma, a tömbszikra keringési vektorai és fordulatai, az EDM megmunkálási feltétel, a sorjázás fogásszáma és az optimális terhelés.

Keskeny Properties panelen, például 1280 x 720 felbontásnál, a STEP lapelemkeretének **Set** gombja és a felfogás szerszámlistájának **Edit** gombja elérhető marad.

<a id="not-bound-yet"></a>

## Még nincs hozzárendelve

Az alábbiakhoz jelenleg nincs billentyűzet- vagy egér-hozzárendelés az alkalmazásban:

- Ctrl a nyílbillentyűkkel a nézet eltolásához.
- Billentyűparancs a Paths és Deviate funkcióhoz, illetve a Setup csoport parancsaihoz (Setup, Stock, Origin, Tools).
- Az összes kijelölése (Cmd+A vagy Ctrl+A) szövegmezőn kívül.
- Az alapértelmezett egérkiosztásban: eltolás Ctrl-, Shift- vagy Alt-húzással, illetve egyedül a középső gombbal. Más kiosztásokban ezek megvannak.
- Escape vagy Enter a gépszerkesztőben és a szerszámalak-szerkesztőben. Mindkettő a beírt piszkozatot tartja meg, ezért egyetlen billentyű sem alkalmazza és nem is veti el: használja az **Apply** vagy a **Revert to mounted** gombot, illetve a bezárás gombot.
- Középső kattintás húzás nélkül (nem csinál semmit).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
