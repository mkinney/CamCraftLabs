+++
title = "Felfogások"
description = "Előgyártmány, nullponteltolások, gépek, posztprocesszorok és befogókészülékek felfogásonként."
weight = 1
aliases = ["guide/setups/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Egy felfogás egyetlen befogáshoz tartozó előgyártmányt, nullponteltolást, gépet, posztprocesszort, befogókészülékeket és szerszámokat tartalmaz. A **Create first setup** (Setup > Setups) a dokumentum előgyártmányát és nullponteltolását kifejezett felfogássá alakítja. A **New setup** újabbat ad hozzá. Az az üres felfogás, amely nem örököl gépet, a Machines Library **Set as default** gépét használja. A sikertelen és az elnyomott műveletek is számítanak. Az **Issues** megmagyarázza a kihagyott vagy visszautasított alapértelmezéseket, amíg a felfogás a megnyitott projektben van, és nincs gépe.

## A felfogás a böngészőben

Minden felfogás megjelenik a böngészőben. Kattintson a felfogás saját sorára {{ <icon name="tree-setup" /> }} a **Settings** oldal megnyitásához: itt látható, hogy ez-e az aktív felfogás, honnan származik az előgyártmánya, hogyan van az alkatrész beigazítva, és milyen MKR-címkét ír ki a posztprocesszor. Alatta a felfogás sorai találhatók:

- {{ <icon name="tree-wcs" /> }} **WCS:** a felfogás nullponteltolása.
- {{ <icon name="tree-stock" /> }} **Stock:** a felfogás előgyártmánya.
- {{ <icon name="tree-op-group" /> }} **Operations:** a felfogás műveletei.
- {{ <icon name="tree-machine" /> }} **Machine:** a felfogás gépe. Követheti a dokumentum gépét, vagy lehet saját gépe. A **Load machine (.mch)** gépfájlt tölt be. A böngészőben a betöltött gép- vagy posztprocesszorfájl a munkamenet végéig marad meg, és a listákban **(this session)** jelölést kap. Ha olyan fájlt tölt be, amelynek gépneve már foglalt, de a szövege eltérő, a program visszautasítja, és az eredeti marad elérhető. A 32 MiB-nál nagyobb gép- vagy posztprocesszorfájlt a program még azelőtt visszautasítja, hogy a böngésző beolvasná. Olyan gépen, amely a munkadarabot forgótengelyen forgatja, ez az oldal a felfogás MKR-origójának a forgótengely forgáspontjától mért helyzetét is megadja, amelyre a posztprocesszornak szüksége van: lásd [Index swing](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** a posztprocesszor, amellyel a felfogás a programot kiírja: egy beépített posztprocesszor, vagy saját szkripthez a **Load post (.cps)**.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** satuk, leszorítók és egyéb munkadarab-befogó elemek, importálva vagy a befogókészülék-könyvtárból elhelyezve. Lásd [Munkadarab-befogás és befogókészülékek](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** a felfogás műveletei által használt szerszámok, a cserék sorrendjében.

![A CamCraft felfogás-áttekintése a böngészőfával, az alkatrésszel, az előgyártmány körvonalával, a nullponteltolással és a generált 2D szerszámpályákkal](../../../images/guide/setup-overview.png)

## Csoportok a böngészőben

A modellek a böngészőben tartós **modellcsoportokba** rendezhetők. A csoportnak van egy állandó kulcsa (`ModelGroup1`, `ModelGroup2`, ...), amely soha nem változik, és egy megjelenített címkéje, amelyet átnevezhet. Egy modell legfeljebb egy csoportba tartozhat, és a csoport nem tartalmaz geometriát: soha nem lehet egy művelet forrása, és nem módosítja az előgyártmányt, a szimulációt vagy a posztprocesszált kimenetet.

Kattintson jobb gombbal egy modellre, és a **Group** alatt válassza az **Add to group…** (itt a **New model group…** és a meglévő csoportok választhatók), a **Move to group…** vagy a **Remove from group** parancsot. Kattintson jobb gombbal egy csoport sorára a következőkhöz: **Rename**, **Add models…**, **Hide group** vagy **Show group**, valamint **Delete group (keep models)**. A csoport sora a Model Group oldalt nyitja meg; a csoportot jelöli ki, nem a tagjait. A sorban lévő kibontó kapcsoló megjeleníti vagy elrejti a tagokat. A **Hide group** az egyes modellek saját szem ikonjától függetlenül, azon felül rejti el a tagokat a nézetben, így az Ön által korábban elrejtett modell a csoport újbóli megjelenítésekor is rejtve marad. A csoport törlése megtartja a modelljeit, egy modell törlésének visszavonása pedig a modellt a csoportbeli helyére teszi vissza.

A csoportok a projektfájlban mentődnek, a csoportok nélküli fájl pedig változatlan. A `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` és `remove_model_from_group` MCP-eszközök ugyanazt végzik, mint a böngésző, mindegyik egyetlen visszavonási lépésként. A csoporttranszformációk, a másolatok, a kiosztások és az egymásba ágyazott csoportok nem részei ennek a kiadásnak.

<a id="place-a-dxf-profile"></a>

## DXF-profil elhelyezése

A DXF műszaki rajz egy profil egyetlen felfogás előgyártmányán, nem szilárdtestmodell. Először hozza létre az előgyártmányt. A **Stock** oldalon nyissa meg a **DXF profiles** részt, és válassza a **Add DXF profile…** lehetőséget. Az asztali alkalmazásban egy `.dxf` fájlt az ablakra is húzhat, hogy az aktív felfogás előgyártmányára importálja. Előgyártmány nélkül a ráhúzást a program visszautasítja: "make a stock first (Setup > Stock)" (először hozzon létre előgyártmányt). A böngészőben a ráhúzást a program visszautasítja; ehhez a munkafolyamathoz használja az asztali alkalmazást.

A `import_dxf` (MCP) és a `cam.importDxf(path, { setup, units, join_tol, name })` (szkript) automatizálási parancs az előgyártmány tetején, az előgyártmány origójába helyezi. Hasáb és henger alakú előgyártmánynál ez az origó az XY középpont. Az elmozgatott vagy átméretezett előgyártmány magával viszi a profilját.

Minden profilsorban megtalálható: **Profile X**, **Profile Y** és **Profile angle (deg)**. Az elhelyezés alkalmazásához válassza a **Place profile**, a láthatóság módosításához a **Hide profile** vagy a **Show profile**, az eltávolításhoz a **Delete profile** lehetőséget. Például az X 10 mm, az Y 5 mm és a 90 értékű szög a műszaki rajzot az előgyártmány lapján keresztben 10 mm-rel, hosszában 5 mm-rel eltolva, negyed fordulattal elforgatva helyezi el. Az automatizálási megfelelője a `move_dxf_profile`. A profil azon a lapon marad; nincs független Z irányú mozgatása. Az importálás, az elhelyezés és a törlés visszavonható; az elrejtés csak a nézet állapota.

A mértékegység nélküli műszaki rajz a **DXF units** résznél várakozik, és mindkét értelmezés szerint megjeleníti a szélességét és a magasságát. Válassza a **Millimeters** vagy az **Inches** lehetőséget a műszaki rajz szándékolt mértékegysége szerint. A **Cancel** semmit sem helyez el; a CamCraft soha nem találgatja a mértékegységet. Az automatizálás visszautasítja az importálást, amíg a mértékegység nincs megadva. A kihagyott DXF-elemeket az importálási összegzésben olvashatja el.

A műszaki rajz két hibája miatt már nem vész el a teljes körvonal. Az ismétlődő vonallánc-csúcspontot (nulla hosszúságú szakaszt) a program kihagyja, és az importálás összegzésében "zero-length polyline segment" (nulla hosszúságú vonallánc-szakasz) néven számolja, holott korábban emiatt elutasította a műszaki rajzot. Az olyan egyenest vagy ívet, amelynek a két végpontja az összekapcsolási tűrésen belül van, a program önmagában utasítja el, és az üzenet megnevezi; a szomszédai csak ott kapcsolódnak össze, ahol a saját végpontjaik a tűrésen belül vannak, így a zárt körvonal többi része megtartja a hurkát, a nagyobb hézag pedig nyitva marad.

**Egy profil láncainak szerkesztése.** A Stock (előgyártmány) oldalon minden DXF- vagy SVG-profil sorában két művelet érhető el; ezek ugyanazok a visszavonható parancsok, mint az MCP-eszközöké. Jelölje be a láncokat, írjon be egy célréteget, és válassza a **Move chains to layer** lehetőséget: új rétegnév megadásakor a réteg létrejön. A **Split into parts** a profilt alkatrészenként egy-egy profilra bontja. Az elutasítás ("DXF profile chains not moved: ..." vagy "DXF profile not split: ...") megjelenik az oldalon, és semmit sem módosít: ilyen például az üres rétegnév, ha nincs bejelölt lánc, vagy ha a profil egyetlen alkatrészből áll.

A DXF-importálás kibontja a blokkokat. Minden INSERT elhelyezi a blokkjának egyeneseit, íveit, köreit, spline görbéit és ellipsziseit. Az elhelyezés eltolhatja, elforgathatja, méretezheti és tükrözheti a blokkot, valamint sorokban és oszlopokban megismételheti. Az egymásba ágyazott blokkokat a program 8 szint mélységig olvassa be. A nem egyenletes méretezésű elemekből, valamint az egyes elhelyezett méretekben a spline görbékből és ellipszisekből 1 µm-en belüli pontosságú érintő ívek lesznek. Az önmagát tartalmazó blokkot, a hiányzó blokkot és a túl sok másolatot a program elutasítja, és az üzenet megnevezi. Az olyan sérült fájlt, amely geometria nélküli szakaszban MPOLYGON vagy 3D felület rekordot rejt, a program elutasítja, nem pedig e rekord nélkül olvassa be.

**Támogatott műveletek:** a 2D kontúr, a 2D letörés, a Trace és az Engrave teljes profilból, illetve kiválasztott láncokból vagy rétegekből is generálható. A letöréshez zárt láncok szükségesek. A 2D zseb, a 2D Adaptive és a 2D eltolás művelethez kiválasztott zárt láncok vagy rétegek szükségesek, és ezek nem fogadnak el teljes profilt forrásként. A horony és az örvénymarásos horony művelethez egy kiválasztott lánc szükséges; a Wire Contour művelethez egy kiválasztott zárt lánc. Minden művelettípus megtartja a saját szerszám-, előgyártmány- és geometriai ellenőrzéseit. A többi típus elutasítja a profilból történő generálást, és az üzenet megnevezi a típust. A marás további korlátozásait lásd itt: [DXF-profilok](@/guide/operations/operations-2d.md#dxf-profiles). A 3D művelethez szilárd modell szükséges. A modell teteje és a modell alja magasságnak profil esetén nincs értéke; használjon előgyártmányhoz viszonyított vagy rögzített referenciát.

**Kompatibilitást megszakító fájlváltozás:** a profilokhoz 71-es vagy újabb projektformátum-verzió szükséges. Az a programverzió, amely csak a 70-es vagy régebbi verziót olvassa, elutasítja az újabb fájlt, ahelyett hogy a felfogást a profiljai nélkül nyitná meg. Tartson meg egy régebbi másolatot arra az esetre, ha vissza kell térnie egy régebbi programverzióra.

## Beírt szöveg körvonalalakzatként

A körvonalas szöveg zárt betűalakzatokat hoz létre egy **TrueType** betűtípusból. Ez különbözik a szöveggravírozáshoz használt egyvonalas vonásoktól. A betű belső hurka, például az O betű lyuka, lyuk marad. Az alakzatokat a projekt profilként tárolja a felfogás előgyártmányának tetején; a profil újbóli megnyitásához nincs szükség a betűtípusra.

Az asztali alkalmazásban még nincs körvonalasbetű-párbeszédablak és betűtípus-választó. Először hozza létre az előgyártmányt, majd egy, az alkalmazáshoz csatlakoztatott [MCP-ügynökkel](@/guide/automate/mcp.md) hívja meg a `insert_outline_text` eszközt. Az alábbi eszközargumentumok például az alapvonal bal végét az előgyártmány tetején, annak origójától 10 mm-re keresztirányban és 5 mm-re hosszirányban helyezik el. A betűtípus elérési útját cserélje le egy olyan fájléra, amely a CamCraftot futtató számítógépen található:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

A `height` a betűtípus nagybetű-magassága mm-ben, 0.5 és 1000 között. Az `angle` az alapvonalat felülről nézve az óramutató járásával ellentétesen forgatja el, fokban megadva. A `letter_spacing` mm-ben megadott hézagot ad a betűk közé. Használjon `.ttf` fájlt vagy TrueType-körvonalakat tartalmazó `.otf` fájlt. A CFF-körvonalakat, a betűtípus-gyűjteményeket, a hiányzó karaktereket, az egymást keresztező vagy érintő körvonalakat és az üres szöveget a program elutasítja, és az üzenet megnevezi őket. A felfogásnak rendelkeznie kell előgyártmánnyal.

Az eredmény a többi **DXF profiles** elemmel együtt jelenik meg a Stock (előgyártmány) oldalon. A **Profile X**, **Profile Y**, **Profile angle (deg)** és **Place profile** segítségével a fent leírt módon mozgathatja. A beszúrás egyetlen visszavonási lépés. A projekt mentése megőrzi a zárt alakzatokat. A fenti támogatott profilműveletek és azok korlátozásai a körvonalas szövegre is érvényesek, beleértve a mintavételezett tartományok átfedésére vonatkozó szabályt a 2D letörésnél. A 2D kontúr például követheti egy betű körvonalát, vagy a 2D letörés letörheti annak zárt peremét; egyik művelet sem kezeli a körvonalat szilárd alkatrészként, és nem ad engedélyt arra, hogy fogást vegyen egy megtartandó alkatrészből. A 2D zseb, Adaptive vagy eltolás művelet a betűk kiválasztott zárt láncait munkálja ki. A betű belső hurka (például az "O" betűben) csak akkor sziget, ha azt is kiválasztják.

## Beírt szöveg gravírozáshoz

A szöveget az Engrave művelet oldalán írja be: lásd [Engrave: Beírt szöveg](../../operations/operations-2d/#typed-text). A **Stock** oldalon, a profilok csoportjában az **Add text…** ugyanezt az űrlapot nyitja meg. Az **Insert text** visszavonható profilt hoz létre; ezt válassza egy Engrave művelet **Source** elemeként. A vezérlőelem inaktív, amíg a felfogásnak nincs előgyártmánya, az elutasított szöveg pedig az űrlapon marad, hogy kijavíthassa. Másik projekt megnyitása vagy új projekt indítása törli a szövegpiszkozatot.

## Csatolt modellek

Az asztali alkalmazásban egy modell fájlból történő importálása rögzíti a forrásfájlra mutató csatolást. Ha az a fájl megváltozik, a CamCraft a szokásos importálási paranccsal újra importálja. Ez megőrzi a modell azonosságát, és elavulttá teszi a tőle függő szerszámpályákat. A forrás módosítása után generálja újra és ellenőrizze a munkát. Alapértelmezés szerint semmi sem generálódik, és semmi sem posztolódik automatikusan. Az importálás egyetlen visszavonási lépés. A visszavonás a régi modellt tartja meg, amíg a fájl újra meg nem változik. Hiányzó vagy olvashatatlan fájl esetén a modell megmarad, és a program az állapotsorban jelzi a problémát.

Ha azt szeretné, hogy a szerszámpályák kattintás nélkül kövessék a változást, kapcsolja be a **Regenerate toolpaths when a linked model changes** beállítást a **Settings** **Tools and import** oldalán. Alapértelmezés szerint ki van kapcsolva. Ha be van kapcsolva, a CamCraft megvárja, amíg a fájl körülbelül egy másodpercig nem változik, újra importálja, majd újragenerálja azokat a műveleteket, amelyeket a változás Stale (elavult) állapotba hozott, ugyanúgy, ahogy a **Regenerate all stale** teszi. Az a művelet, amely már a változás előtt is Stale állapotú volt, Önre marad. Az a művelet, amelyet nem lehet újragenerálni, megtartja a régi szerszámpályáját, Stale állapotú marad, és az állapotsor megnevezi. Semmi sem posztolódik és semmi sem mentődik. Az újragenerálás az importálás utáni külön visszavonási lépés. Ha a fájl az újragenerálás futása közben változik meg, a CamCraft hagyja befejeződni, majd importálja a fájlt, és ismét újragenerál.

A SolidCraft `.sc` fájlból származó modell, ahol lehet, megtartja a kijelöléseit egy ilyen újraimportálás során. A lap vagy folt kijelölése az azonos SolidCraft-nevű lapot követi, az éllánc kijelölése pedig azt a láncot, amely mindkét oldalon ugyanazon megnevezett lapok között fut. Egy kijelölés csak akkor követi a változást, ha a nevek nem hagynak kétséget. Az a kijelölés, amely nem tudja követni, változatlan marad, az újraimportálási jelentés megnevezi (egy élt például így: `edge 'F2:bottom | F2:side:a'`), a művelet ellenőrzendőként jelenik meg, és a generálás továbbra is elutasítja az elveszett kijelölést, az üzenet pedig megnevezi.

A **Save As** egy másik mappába mentéskor minden relatív csatolást ugyanazon a fájlon tart. A mentés előtt a CamCraft minden relatív csatolást újraír az új mappához képest (a `parts/x.stl`, ha a `old/` mappából a `new/` mappába ment, `../old/parts/x.stl` lesz), egyetlen visszavonási lépésként, amely csak sikeres mentés esetén kerül be az előzményekbe. Sikertelen mentés esetén a program visszaállítja a csatolásokat. Az abszolút csatolások és az ugyanabba a mappába történő mentés esetén nincs változás, ahogy a még soha nem mentett projekt első mentésekor sincs. Az a csatolás, amelyet nem lehet relatívként felírni (másik meghajtón lévő fájl vagy nem olvasható mappa), abszolút elérési úttá válik. Az ablak, a `cam.save` szkriptparancs és az MCP `save_project` parancsa egyaránt ezt teszi, és az állapotsor kiírja, hány csatolást írt újra.

A frissítések leállításához kattintson a jobb gombbal a modellre a böngészőben, és válassza az **Unlink from** elemet, amelyet a fájl neve követ. A visszavonás helyreállítja a csatolást. Az MCP `set_model_link` parancsa másik elérési útra csatolhat, vagy törölheti a csatolást. Az áthelyezett forrásfájlhoz új csatolás szükséges; az ablakban még nincs Link to file vezérlőelem. Lásd: [fájl megnyitása a parancssorból](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Nullponteltolás

Minden felfogásnak egy saját {{ <icon name="tree-wcs" /> }} munkadarab-koordinátarendszere van. A G54–G59 csak az a címke, amelyet a posztprocesszor ír ki hozzá. A nullponteltolástól mért magasságok a felfogás eltolását olvassák.

Az MKR (WCS) oldalon a **Pick markers in viewport** elfogadja a befoglalótest-jelölőket, az alkatrész sarkait és a kör alakú élek középpontjait. Egymást fedő pontok esetén a befoglalótest-jelölő élvez elsőbbséget. Az alkatrész sarkára kattintva az origó oda kerül; a kör alakú él a középpontját adja.

Marási felfogásban az MKR (WCS) oldal letiltja a **Tilt about X (roll)** és a **Tilt about Y (pitch)** mezőt, valamint a **Turn X+**, **Turn X-**, **Turn Y+** és **Turn Y-** gombokat, mert a marás a gép Z tengelye mentén vesz fogást, és a generálás elutasítja a Z tengelytől elbillentett nullponteltolást. Egy tipp a Setup oldalon lévő **Part alignment** funkcióra mutat, amely helyette az alkatrészt forgatja el. Az **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** és **Level** elemek aktívak maradnak. A beírt érték akkor lép érvénybe, amikor elhagyja a mezőjét, egyetlen visszavonási lépésként. Esztergán a billentés mezői és mind a hat elforgató gomb aktív marad. Ha egy meglévő marási nullponteltolás már el van billentve, az oldal figyelmeztet, hogy a generálás el fogja utasítani: kattintson a **Level** gombra, majd forgassa el az alkatrészt a Part alignment funkcióval.

A felfogás igazítási kezelőelemeivel az alkatrész lapok, tengelyek, három pont vagy egy hengerfal alapján igazítható. Hengernél válassza a **Pick wall** parancsot, jelölje ki az ívelt falát, válassza ki a céltengelyt és igény szerint a szöget vagy az átfordítást, majd válassza a következőt: **Apply cylinder**. A **Place origin** használhat előgyártmány-befoglalót, modellbefoglalót vagy kijelölt csúcspontot, és közben megtartja az MKR elforgatását. Ezek a módosítások visszavonhatók. Az MCP ugyanezeket a henger- és origóparancsokat kínálja.

Ha a nullponteltolás valamelyik tengelye át van fordítva, az MKR oldal megjeleníti a posztprocesszor erre az átfordításra vonatkozó elutasítását, ha a posztprocesszor elutasítja. Az oldal csak akkor írja, hogy a program tükrözött, ha a posztprocesszor engedélyezi az átfordítást. Ha nincs átfordított tengely, az oldal nem jelenít meg átfordítási megjegyzést.

A síkmarás, a kontúr, a zseb és a 2D Adaptive művelet képes kijelölt elemeket generálni igazított marási felfogásban. A **3D Pocket**, a **3D Adaptive** és a **3D Finish** is működik ilyenkor, beleértve a területvezérlőket és a felfogás koordináta-rendszerében kijelölt határolásokat. A 2D műveletfajták további területvezérlői, a kijelölésekkel kombinált billentés és a nem ellenőrzött műveletfajták továbbra is elutasítást kapnak, amely megnevezi őket. Minden kijelölést a hozzá szánt felfogásban tartson; az igazítás módosítása elavulttá teszi az érintett pályákat.

<a id="carrying-stock-to-the-next-setup"></a>

## Az előgyártmány átvitele a következő felfogásba

Ha a **New setup** parancsnál a **Carry stock and WCS over** be van jelölve, az új felfogás az aktív felfogás előgyártmányának és nullponteltolás-elhelyezésének másolatából indul; helyezze át a másolatot úgy, hogy az leírja az alkatrész újrabefogását.

A másolat egyszer készül el. Ha később az első felfogás előgyártmányát megnövelik, és az új felfogás még mindig a saját, nem szerkesztett másolatát használja, a posztolás visszatartásra kerül: az üzenet megnevezi mindkét felfogást, és megadja, mennyivel nyúlik túl a nagyobb előgyártmány a másolaton. Állítsa be újra az új felfogás előgyártmányát, vagy állítsa be, hogy azt vegye át, ami az előző felfogás után marad. A másolat másolatát azzal az első előgyártmánnyal hasonlítja össze, amelyből származik. A saját kezűleg beállított előgyártmányt nem hasonlítja össze.

Az első utáni bármely felfogás Settings oldalán az előgyártmány forrása lehet az is, ami az előző felfogás után marad. Ekkor az adott felfogás ellenőrzése, maradékmegmunkálása és befogókészülék-vizsgálatai a korábbi felfogás után megmaradt anyagot látják, nem a nyers előgyártmányt. Ha a CamCraft nem tudja ellenőrizni az átvitelt, például különböző gépeken lévő felfogások között, elutasítja ezt a választást, és megnevezi azt.

Az oldalra fordító felfogás a korábbi előgyártmányt bármilyen X, Y vagy Z körüli elfordításon át tovább tudja vinni, nem csak negyedfordulaton (90 fok) át: a 30 fokos bölcsőbillentés és a ferde elfordítás is átvihető. Továbbra is elutasításra kerül, megnevezve, az átvitel különböző gépeken lévő felfogások között, az alkatrészt tükröző elfordítás, az átvitel nem marógépen, valamint a billentett elfordítás olyan előgyártmányon, amelyet a szimuláció magasságmezőként tárol. Oldalra fordító átvitelnél az oszlopos szimuláció óvatos burkolót tart meg: megtarthat többletanyagot, de soha nem távolít el anyagot pusztán azért, mert a felfogás elfordult. Olvassa el az átviteli megjegyzést az ellenőrzési jelentésben.

Ha a fogások előzménye túl nagy a pontos beolvasáshoz (az oszlopok és a fogások számának szorzata meghaladja a tízmilliót), például a teljes modell nagyolása után, az oldalra fordított felfogás nem elutasításra kerül, hanem oszlopburkolóként kerül átvitelre. A burkoló soha nem kisebb a testnél, és egy elfordított lapon legfeljebb egy cellával nagyobb, az elfordítás utáni fogások pedig az oszlopokba kerülnek. A következő felfogást a program már nem a nyers hasábhoz viszonyítva ítéli meg, így annak szerszámtartó- és szárvizsgálatai nem jelzik alkatrészként a meg nem munkált előgyártmányt. A pontos beolvasás minden más elutasítása, például a nem véges geometria miatti, továbbra is megnevezéssel történő elutasítás.

A fogások előzményét megőrző hasáb alakú előgyártmány az oldalra fordító elfordítás során, akár negyedfordulat, akár nem, nemcsak az oszlopmagasságokat, hanem a megmunkált falakat és üregeket is megőrzi. Az átvitel megtartja a szerszám által súrolt geometriát, és az új oszlopok mentén külön anyagszakaszokat olvas be, a későbbi fogások, előgyártmány-levágások és további elfordítások pedig megőrzik ezeket. A befogókészülék-vizsgálatok ezeket a szakaszokat használják, így a befogókészülék hamis ütközés nélkül érinthet egy készre munkált falat, vagy ülhet egy üregben. Az alkatrészen áthaladó későbbi fogást a program továbbra is észleli.

Az értékelés megtartja az elfordítás előtt ejtett bemarást akkor is, ha a burkoló az új nézetben elrejti. A bemarások megtartása előtt beszámítja a lezáruló felfogás deklarált letöréseit, sorjázásait és jelöléseit, akkor is, ha a következő felfogás új hasábból indul. A deklarált letörésnél, sorjázásnál vagy jelölésnél mélyebb fogás bemarás marad; egy későbbi felfogás nem törölheti.

## Csak nyers előgyártmány

A modellből készített előgyártmány lehet öntvény vagy olyan nyersdarab, amely már beérkezéskor az alkatrész alatt van. Jelölje be az előgyártmány oldalon a **The source model is raw stock only (not judged as the part)** lehetőséget, ha a forrásmodell ez a nyersdarab, és a kész alkatrész külön modell. Ekkor a posztprocesszor bemarás-ellenőrzése nem ítéli meg alkatrészként a forrásmodellt. A forrásmodellt megmunkáló művelet ismét megítéli. A CamCraft név szerint jelzi, ha egy jelölés már nem egyezik a modelljével.

Bekapcsolt jelölés mellett az az előgyártmány, amely a beérkező magasságain már az alkatrész alatt van, bemarásként továbbra is visszatartja a posztolást. Ha ezt az előgyártmányt el akarja fogadni a munkamenetre, nyugtázza az örökölt anyaghiányokat: a posztprocesszor ekkor ugyanazon a szimulációs rácson összehasonlítja a kapott előgyártmányt azzal, amelyet a program maga után hagy, és megjegyzésben közli a beérkező magasságukon maradó cellák számát, a legnagyobb mélységet és annak helyét. Az új vagy mélyebb anyaghiány továbbra is visszatartja a posztolást. A nyugtázás az MCP-n keresztül érhető el: `set_raw_stock_only` a következővel: `report_inherited_deficits`. Csak a munkamenet idejére érvényes; a projekt megnyitása törli, a jelölést viszont megtartja.

A nyugtázás hatóköre szűk. A változatlan anyaghiányokat csak egyetlen álló felfogás esetén jelenti, az oszlopos előgyártmány-motoron. Az alábbi esetekben nem oldja fel őket:

- az előgyártmány végigkövetése egynél több felfogásra terjed ki;
- egy tervezett művelet alászúráshoz való marót használ;
- a programban pisztoly van: a pisztoly olyan anyagot távolít el, amelyet az oszlopos előgyártmány soha nem lát;
- egy másik felfogásban tapintó fut.

A huzalos program soha nem olvassa be a megjegyzést. Az előgyártmány-szimuláció minden esetben elutasítja a huzalos fogást, és megnevezi a huzaltörvényeket, mert azt a huzaltörvények ellenőrzik.

A csak tapintóméréseket vagy csak pisztolyokat tartalmazó program semmit sem vág, ezért a műveletei nem ítélnek meg előgyártmányt. Az előgyártmány végigkövetése megítéli az ilyen programot, és ha a végigkövetés nem tudja az előgyártmányát a felfogások között átvinni, a posztprocesszor elutasítja, és megnevezi.

Ezen a hatókörön kívül a teljes bemarás-ellenőrzés érvényben marad.

## Irányított beállítás: új felfogás

A **Setups** oldalon (**Setup > Setups**) kattintson a **Guided setup…** gombra a **Irányított beállítás: új felfogás** ablak megnyitásához. Az ablak négy lépésen vezet végig (vagy kettőn, ha a **Set stock and WCS now** ki van kapcsolva), majd egyetlen visszavonási lépésben létrehozza és aktiválja az új felfogást:

1. **Machine**: válassza ki ehhez a felfogáshoz a **Machine** és a **Post processor** értékét a dokumentum gépének vagy bármely más felfogásnak a módosítása nélkül. A **Post processor** lista a kiválasztott gépet kiszolgáló posztprocesszorokat tartalmazza, és a gépfájl saját posztprocesszorával indul (ha az a gépet kiszolgáló beépített posztprocesszor, és eltér a dokumentumétól). Az előgyártmány és a munkadarab-origó oldal kihagyásához törölje a **Set stock and WCS now** jelölését (alapértelmezés szerint be van kapcsolva): ekkor a felfogás az alapértékeket használja, és a korábban beírt hasáb vagy origó nem lép érvénybe.
2. **Stock**: jelölje be a **Replace stock with a block** (első felfogás) vagy a **Define a block** (későbbi felfogás) lehetőséget, hogy tengelyekkel párhuzamos hasábot helyezzen el a következőkkel: **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** és **Bottom Z**.
3. **Work origin**: jelölje be a **Place the origin at XYZ** lehetőséget az **Origin X**, **Origin Y** és **Origin Z** megadásához a meglévő tájolás megtartásával (nézetablakbeli kijelöléshez vagy a tájolás módosításához használja a szokásos szerkesztőt).
4. **Review**: a **Finish** előtt ellenőrzi a felfogás összegzését. Ha úgy hozza létre az első felfogást, hogy vannak hozzá nem rendelt műveletek, a folytatáshoz jelölje be az **I understand these changes affect unassigned operations** lehetőséget.

A varázslóablak törzsének és állapotterületének magassága rögzített, így a **Back**, a **Next**, a **Finish** és a **Cancel** egy sorban marad. Ha valamiért nem folytathatja, az ok egyszerű tippként jelenik meg, nem hibaként, és a **Next** és a **Finish** az elsődleges gombok. Az MCP-eszköz varázslója nem állítja be a posztprocesszort.

<a id="machines"></a>

## Gépek

A Setup csoport munkaterület-gombja beépített gépet tölt be a következőkhöz: marás, esztergálás, maró-esztergálás, plazmavágás, huzalszikra-forgácsolás, tömbszikra-forgácsolás vagy lézervágás, a menüszalag pedig csak azokat a műveleteket mutatja, amelyeket az adott gép futtatni tud. A maró-esztergálás hajtott szerszámos eszterga, nem marógépen végzett esztergálás: lásd [Maró-esztergálás](@/guide/check-and-post/machines.md#mill-turn). A CamCraft több Tormach marógéphez is szállít gépfájlokat. A **Machines** ablakban, amely a Browser panelen egy felfogás Machine csomópontjából nyílik meg, kiválasztható és szerkeszthető a gép. Az ablak **Library** oldalán a `.mch` gépfájlok böngészhetők, érvényesíthetők és szerkeszthetők. Hogy az egyes géptípusok mit engednek meg, azt lásd itt: [Géptípusok](@/guide/check-and-post/machines.md).

A **Machines** ablaknak két oldala van: **This setup** és **Library**. A **This setup** oldallal nyílik meg. A Library oldalon van egy keresőmező és a forrásgombok: **All**, **Shipped**, **My machines**, **In project** és **Favourites**. Az alattuk lévő táblázatban minden géptípushoz egy csoport tartozik: marógép, eszterga, eszterga-marógép, plazmavágó, vízsugárvágó, lézervágó, huzalszikra-forgácsoló és tömbszikra-forgácsoló. A **My machines** az Ön által hozzáadott gépfájlokat sorolja fel. Az Ön által hozzáadott gépfájl (új, másolt, importált) csillagot kap, és ezt leveheti róla. A **Favourites** a csillaggal jelölt gépeket sorolja fel; az oldal ezzel nyílik meg, ha van csillagos gép, különben a **All** nézettel. A felfogás által használt gép mindegyik gomb alatt a listában marad. A keresés vagy egy forrásgomb minden olyan csoportot kinyit, amelyben van találat. A részletkártya a kiválasztott gép tulajdonságait mutatja. A láblécben lévő **New...** felsorolja a típusokat, és az adott típusú új gépfájlt hoz létre. A lábléc látható marad, miközben a táblázatot vagy a kártyát görgeti.

Egyetlen kattintás megtekintésre jelöl ki egy gépet, és nem módosítja a felfogást. Az oldal tetején lévő **Use for** lista az aktív felfogást nevezi meg, a láblécben lévő gomb felirata pedig ezzel a névvel **Use for <setup>**. Kattintson a gombra, vagy kattintson duplán a táblázat egy érvényes, még fel nem szerelt gépet tartalmazó sorára, hogy a kiválasztott gépet egyetlen visszavonási lépésben az aktív felfogáshoz rendelje (a Ctrl+Z vagy a Cmd+Z visszaállítja az előző gépet). Az ablak olyan felfogást is mutathat, amely nem az aktív. Ekkor a Library oldalon a `<setup> is not the active setup` üzenet jelenik meg, a gomb és a dupla kattintás pedig továbbra is az aktív felfogás gépét írja át. Ha a kiválasztott gép már fel van szerelve, a gomb le van tiltva, és ezt a `Cannot assign:` üzenet jelzi. Az érvényesítésen elbukó gép a `Cannot assign - fails validation` üzenetet mutatja; az elutasítás okai az Issues soraiként jelennek meg.

A gépek listájának, a szerszámkönyvtár ablakában lévő szerszámtartó-listának, a forgácsolásiadat-sorok anyaglistáinak, valamint a szerszámvarázsló forrásszerszám- és forrás-szerszámtartó-listáinak a lenyitott lista tetején szövegmezőjük van. A gépelés szűri a bejegyzéseket (a kis- és nagybetűk nem számítanak, a név bármely részére illeszkedik); a nyílbillentyűk léptetnek, az Enter kiválaszt, az Escape pedig bezárja a listát, és megtartja a régi értéket.

A gépfájl olyan adatokat ad meg, mint a tengelyek mozgástartománya, az orsófordulatszám tartománya és a merev menetfúrás támogatása. A CamCraft a posztprocesszálás előtt a programot a felszerelt gép által megadott adatok alapján ellenőrzi. A gépfájl nem garancia arra, hogy egy valódi gépet biztonságos futtatni: ellenőrizze a benne lévő számokat a gép kézikönyve alapján.

## Felfogások különböző gépeken

A felfogások különböző gépekhez vagy posztprocesszorokhoz tartozhatnak. Minden ilyen csoport a saját gépén generálódik, a Post pedig gépenként és posztprocesszoronként egy NC-fájlt ír, és mindegyiket a saját gépe alapján ellenőrzi.

<a id="setup-sheets"></a>

## Felfogási lapok

A Setups oldal felsorolja az egyes felfogások szerszámait a szerszámváltás sorrendjében, a fogási és a gyorsmeneti úthosszakkal, valamint a becsült idővel. A **Export setup sheets…** felfogásonként egy szöveges oldalt ír ki. A posztprocesszálás nem írja ki ezeket.

Minden generált művelet a saját becsült idejét is mutatja: a Browser sorában ("est 2:06"), a Properties oldalának állapotsávján, valamint a Tool list listában a szerszáma alatti saját sorában, külön feltüntetve a fogási és a gyorsmeneti időt (a fogási idő tartalmazza a ciklusok várakozási idejeit). Az elavult, sikertelen, blokkolt vagy még soha nem generált művelet nem mutat időt ("stale" vagy "-" jelenik meg), 0 értéket soha. A Tool list minden szerszámsora a szerszám műveleteinek összege, plusz a szerszám minden betöltésére 20 s, amely külön "tool change" (szerszámcsere) sorban jelenik meg. Amíg egy művelet elavult, a régi pályája továbbra is beleszámít a szerszámsorba, ezért a műveletek sorainak összege nem adja ki a szerszámsort, amíg a műveletet újra nem generálja. MCP-n keresztül a `get_job` minden aktuális művelethez megadja a `est_s`, `est_cut_s` és `est_rapid_s` értéket másodpercben.

Ha egy műveletnél az **Entry positions (pre-drilled)** be van kapcsolva, a lap a művelet sora alatt arra utasítja a gépkezelőt, hogy először fúrja ki a belépő furatokat. Ha az aktuális szerszámpálya fúrt furatokban halad lefelé, a lap minden belépést felsorol: a helyét, az ottani bemerülés legalsó Z értékét, a fúró átmérőjét, valamint a Drill művelet nevét és szerszámát. Ha a pálya egyetlen fúrt furatban sem halad lefelé (például mert a fúró túl vékony), a lap ezt közli, és azt is, hogy a művelet belépése változatlanul érvényes. Ha a szerszámpálya nem aktuális, a lap közli, hogy a belépési helyek nem ismertek: generálja a műveletet. Ezek a helyek azok a pontok, ahol a művelet egyenes, előtolással végzett lefelé mozgása 0.001 mm-en belül egybeesik ugyanazon felfogás egy korábbi Drill műveletének ilyen mozgásával. A kapcsoló nélküli művelet semmit sem ír ki.

Arról, hogy az egyes számok melyik mértékegységet és nullapontot használják, lásd: [Mértékegységek és koordináták](@/guide/reference/units-and-coordinates.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
