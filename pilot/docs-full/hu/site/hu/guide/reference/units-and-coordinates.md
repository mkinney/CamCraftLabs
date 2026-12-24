+++
title = "Mértékegységek és koordináták"
description = "Melyik szám milyen mértékegységben értendő, és melyik koordináta melyik koordináta-rendszerben mérendő."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A legtöbb mértékegység- és koordinátahiba abból ered, hogy valaki azt feltételezi: két számnak közös a mértékegysége vagy a nullapontja, pedig nem az. Ez az oldal a CamCraft minden számfajtájához felsorolja, hogy miben és honnan van mérve.

## A dokumentum és a program mértékegysége

A CamCraft belsejében minden hosszúság milliméterben van, mindig. A **dokumentum mértékegysége** (milliméter vagy hüvelyk, amelyet a Setup > Stock oldalon a **Units** beállítással lehet kiválasztani) csak egy nézet: azt változtatja meg, hogyan jelennek meg és hogyan írhatók be a hosszúságok és az előtolások, és hogyan idézik őket az üzenetek. A hüvelykben beírt érték a bevitelkor milliméterre lesz átszámítva, és a tárolt geometria és paraméterek nem változnak, amikor visszaváltja a nézetet.

A **program mértékegysége** az, amelyet a posztprocesszor kiír, és ez a dokumentum mértékegysége: minden posztprocesszor ezt a választást kapja meg, soha nem a gépfájlét.

- A legtöbb posztprocesszor milliméteres vagy hüvelykes programot ír. Állítsa a dokumentumot hüvelykre, és generálja a programot hüvelykben.
- A Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM és Sodick LN2W posztprocesszor csak millimétert ír, a hüvelykes dokumentumot pedig elutasítja, és a hibaüzenetben megnevezi.
- A **Post** oldal befejező mértékegységre vonatkozó választása ("Program's unit", "Inch (G20)", "mm (G21)") csak azt állítja be, hogy az ezt támogató posztprocesszor melyik mértékegység-szót írja a program vége elé, hogy a vezérlő ne maradjon a másik mértékegységben. Az alapértelmezés a program saját mértékegységét hagyja érvényben.

Mielőtt lefuttatja az első programját, ellenőrizze benne a mértékegység-szót és néhány koordinátát.

<a id="imported-models"></a>

## Importált modellek

- A **STEP** a fájlban megadja a hosszúság mértékegységét. A CamCraft ezt még a geometria felépítése előtt kiolvassa: a milliméter, a méter és más SI-előtagos egységek, valamint az átváltáson alapuló egységek, például a hüvelyk, importáláskor milliméterre lesznek átszámítva. Az állapotsoron megjelenő importálási összegzés megnevezi a mértékegységet, például `length unit: in (stated by the file)`. Azt a fájlt, amelynek kontextusai ellentmondanak egymásnak, vagy amelynek mértékegységét a CamCraft nem tudja átváltani, a program nem találgat, hanem elutasítja, és a hibaüzenetben megnevezi.
- **A hosszúság mértékegységét meg nem adó STEP-fájlt** a program soha nem olvassa be találgatott mértékegységgel. Az asztali alkalmazás megkérdezi, milyen mértékegységben rajzolták a modellt: **Millimeters (mm)** vagy **Inches (in)**. Ezután abban a mértékegységben importálja a fájlt, és az összegzés ezt írja: `stated at import`. A **Cancel** semmit sem importál. A kérdés a fájl következő importálásakor ismét megjelenik. A szkript vagy az MCP-kliens a `units` paraméterrel adja meg a mértékegységet (`"mm"` vagy `"in"`); enélkül az importálást a program elutasítja. Az ilyen fájlból származó szerszámtartót vagy befogókészüléket a program elutasítja: exportálja újra a fájlt a mértékegységével együtt.
- Az **STL** és az **OBJ** nem hordoz mértékegységet. A beolvasók nem alkalmaznak léptékezést, ezért a számaikat változtatás nélkül, azaz milliméterként veszik át. A hüvelykben exportált modell emiatt 25.4-szer kisebb méretben érkezik meg.
- A **DXF- és SVG-profilok** 2D műszaki rajzok, amelyek egy felfogás előgyártmányának felső lapján fekszenek (MCP-n keresztül `import_dxf` és `import_svg`, szkriptekben `cam.importDxf` és `cam.importSvg`). A DXF a mértékegységét itt adja meg: `$INSUNITS`. Az SVG a méretét a `<svg>` elem `width` és `height` attribútumában adja meg: mm, cm, in, pt, pc vagy px (96 px egy inch), a műszaki rajz egységeit pedig a `viewBox` adja. Ha egy műszaki rajz egyiket sem adja meg, a program elutasítja, és megnevezi, amíg meg nem adja egy rajzegység mértékegységét (mm vagy in); a program ezt soha nem találgatja. Az SVG Y tengelye lefelé mutat, ezért a CamCraft tükrözi: a műszaki rajz úgy néz ki, mint az Inkscape-ben vagy az Illustratorban. A körívek ívek maradnak; a Bézier-görbék és az egyéb ellipszisek 0.005 mm-en belüli rövid egyenes szakaszokká alakulnak. Az importálás alkalmazza a csoportok transzformációit, és a legfelső szintű csoportok címkéit vagy azonosítóit vázlatrétegként használja. A méretek mértékegység-utótagját, például itt: `10MM`, a program a kis- és nagybetűktől függetlenül olvassa be. Fizikai méret nélküli SVG esetén adja meg az importálási beállításokban a `units: "mm"` vagy a `units: "in"` értéket. Mérettel rendelkező SVG esetén hagyja el a következőt: `units`. Az importálás kihagyja a szöveget, a képeket, a vágóútvonalakat, a maszkokat és a jelölőket, és a válaszban megszámolja őket. Exportálás előtt a szerkesztőben alakítsa a szöveget görbékké. A kitöltést és a körvonalstílust a program nem olvassa be: a körvonalstílussal rendelkező alakzat a középvonalaként importálódik, nem a vastag vonal kontúrjaként. Ha a kontúrt akarja megmunkálni, a szerkesztőben alakítsa a vonalat görbévé. A stíluslap csak festési és szövegszabályokat tartalmazhat. Azt a fájlt, amelyben alakzatot elrejtő, áthelyező vagy átméretező szabály, animációs elem vagy DOCTYPE-entitásra való hivatkozás van, a program elutasítja, és megnevezi: az importálás soha nem vág ki olyan alakzatot, amelyet a szerkesztő más méretben jelenít meg, vagy egyáltalán nem jelenít meg.
- **Minden importálás után ellenőrizze a méretet.** Az Előgyártmány (Stock) oldal megadja a modellek méretét és kiterjedését. Hasonlítson össze egy ismert méretet, például egy 2 in-es lemezt, amelynek 50.8 mm-nek kell mutatkoznia (vagy 2.0000 in-nek, ha a dokumentum inchben van). A 25.4-szeres eltérés azt jelenti, hogy a fájl mértékegysége nem az volt, amit feltételeztek.
- **A STEP háromszögkerete** a háromszögek legnagyobb száma, amelyet egyetlen STEP-importálás a tesszelláció során létrehozhat (mező a modell oldalán; szkriptekben a `cam.import` `facetBudget` argumentuma). Ez minőségi korlát, nem mértékegység, de a túl alacsonyra állított keret durva modellt eredményez. A megengedett tartományon kívüli értéket a program elutasítja, és megnevezi, a keretet pedig csak akkor rögzíti a modellel együtt, ha az eltér az alapértelmezettől.

## Szerszámok, szerszámkönyvtárak, gépek és szerszámtartók

- A **szerszámkönyvtár** fájljának (`format: camcraft-tools`) lehet egy nem kötelező, legfelső szintű `units` mezője. A beolvasók csak a `mm` értéket fogadják el (vagy ha nincs `units`), minden mást elutasítanak ("lengths are mm" (a hosszak mm-ben vannak)). A fájlban minden szám milliméter, bármi is a dokumentum mértékegysége.
- A **gépfájl** (`.mch`) a saját hosszegységét itt adja meg: `kinematics.default.units.length`; értéke `mm`, illetve `inch` / `inches`. Ha inchet ad meg, a beolvasó betöltéskor minden távolságot és percenkénti távolságot megszoroz 25.4-del, így a mozgástartományok, a biztonságos visszahúzás és a hasonló számok a fájl mértékegységében vannak megadva, és milliméterben kerülnek felhasználásra. A gép tulajdonságlapja úgy mutatja a számokat, ahogy a fájl megadja őket. A `units.angle` fokban értendő. A mm-től és inchtől eltérő hosszegység esetén a program elutasítja a fájlt.
- A **szerszámtartók és a befogókészülékek** rácshálók, ezért a modellekre vonatkozó szabályt követik: a rácsháló számai milliméterek, hacsak egy STEP-fájl mást nem deklarál. A mértékegységet nem deklaráló STEP-fájlt a program ott elutasítja. A szoftveres eszközök parancsainak és az MCP-parancsoknak megadott hosszak milliméterben vannak, nem a dokumentum mértékegységében.

## Koordináta-rendszerek és koordináták

1. **Modell koordináta-rendszere.** Az importált geometria koordinátái (milliméterben, a STEP mértékegységének alkalmazása után).
2. **A felfogás koordináta-rendszere.** Minden felfogás másként tarthatja az alkatrészt: az alkatrész beállítása az a merevtest-transzformáció a modell koordináta-rendszeréből a felfogásba, amely meghatározza, melyik lap van a gépasztalon, vagy melyik él fut az X mentén. A felfogás előgyártmánya, MKR-je és befogókészülékei ebben a koordináta-rendszerben helyezkednek el.
3. **MKR (munkadarab-koordináta-rendszer).** Minden felfogáshoz pontosan egy tartozik: egy origó és a tengelyek. Az azt beállító kijelölések (az origó, X, Y, Z szerepek a nézet elemeiből, vagy a horgonyrács) mind ugyanazt a visszavonható parancsot állítják sorba. A "from the work offset" (a nullponteltolástól mért) magasságok ugyanezt az MKR-t olvassák.
4. **A nullponteltolás szava.** A `G54` és `G59` közötti szó csak az a címke, amelyet a posztprocesszor a felfogás MKR-jéhez kiír. Megváltoztatása semmit sem mozdít el; nem választ ki tárolt origót. A címke nélküli felfogás ezt írja ki: `G54`. Azt az egyfájlos programot, amelyben két felfogás ugyanazt a szót adja ki eltérő elhelyezéssel, a program elutasítja, mert a vezérlő szavanként egyetlen regisztert tárol.
5. **Gépi koordináta-rendszer.** A vezérlő saját koordinátái. A program MKR-ben van megadva: a posztprocesszor a világkoordinátákból kivonja az MKR origóját, a vezérlő pedig futás közben hozzáadja a tárolt `G54` értékét. A gépi nullapont az, amit a vezérlőben érintéses beméréssel beállít.

A posztprocesszor átviszi az eltolást, valamint a Z körül elforgatott nullponteltolást is azoknál a posztprocesszoroknál és műveleteknél, amelyek ezt támogatják (az XY értékekbe beszámítva, vagy a vezérlő saját forgatásával). A megdöntött nullponteltolást a program elutasítja, és megnevezi. A Z körüli forgatást a program ott is elutasítja, ahol az nincs ellenőrizve, például tapintásnál, EDM-nél, esztergálásnál, forgótengelyes, többtengelyes és 3+2 döntött megmunkálásnál; ott használja a felfogás alkatrész-beállítását.

**Miért számít a Z nullapont.** Minden kiadott Z az MKR origójához képest értendő. Ha az origó az előgyártmány tetején van, az 5 mm-es mélység így jelenik meg: `Z-5`; ha a gépasztalon van, ugyanaz a fogás pozitív Z-ként jelenik meg. A vezérlőn az érintéses bemérést ott végezze el, ahová az MKR origóját helyezte, különben a program a különbséggel eltolódik.

## Előgyártmány

Az előgyártmány egy hasáb, henger vagy a modellből képzett test, amely az MKR-hez hasonlóan a felfogás koordináta-rendszerében helyezkedik el. Az MKR origója az a nullapont, amelyből a program íródik, az előgyártmány pedig csak az anyag; egyik sem határozza meg a másikat. A felfogáshoz képest derékszögben álló hasáb vagy henger esetén az alkatrész elforgatásakor az előgyártmány ráhagyása minden oldalon megmarad, így a felső oldal felül marad. Egy második felfogás ehelyett átveheti azt az anyagot, amelyet az előző felfogás meghagy.

## Forgótengelyek és esztergák

- A szögek mindenhol fokban értendők: a gépfájlokban, a forgótengelyek mozgástartományaiban és a program szavaiban.
- A forgótengely `axis` vektora adja meg az irányát, a vektor előjele pedig a forgásértelmét: a `[1, 0, 0]` azt jelenti, hogy a pozitív A a szerszámot az alkatrészhez képest a +X körül a jobbkéz-szabály szerinti értelemben forgatja. A másik irányba forgató gép ezt adja meg: `[-1, 0, 0]`, és a Tormach posztprocesszor ehhez negálja az A szavait.
- Az esztergaposztprocesszorok (Fanuc Lathe, Tormach lathe) **átmérő** szerinti X-et használnak: az X szó az orsótengelytől mért sugár kétszerese, a G18 (ZX) síkban.

## Gyakori hibák

- Ha egy séma vagy szkript rossz mértékegységet közölt volna egy ágenssel a szerszámtartó eltolására, a szerszámtartó 25.4-szeres hibával került volna a helyére: a szoftveres eszközöknek és az MCP-nek megadott számok milliméterek, bármit mutasson is a dokumentum.
- Méretellenőrzés nélkül importált, inchben készült STL vagy OBJ (25.4-szer túl kicsi).
- A Z nullapont rossz helyről való mérése, vagy egy felfogás `G55` címkével való ellátása, miközben a vezérlő `G55` értékét soha nem mérték be érintéssel.
- A gépfájl számainak milliméterként való olvasása, amikor a fájl ezt adja meg: `inch`.
- Az eszterga X szavának sugárként való olvasása.
- Egy elutasító üzenetben szereplő szám rossz mértékegységben való olvasása: ellenőrizze, milyen mértékegységet ad meg az üzenet.

Lásd még: [Felfogások](@/guide/set-up/setups.md) és [Posztprocesszálás](@/guide/check-and-post/posting.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
