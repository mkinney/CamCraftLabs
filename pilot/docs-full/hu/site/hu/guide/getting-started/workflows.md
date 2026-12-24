+++
title = "Gyakori munkafolyamatok"
description = "Feladatleírások egy tömb síkmarásától a másik gépre való újraposztolásig."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Rövid útmutatók, feladatonként egy. Ezek nem referencialeírások: mindegyik hivatkozik arra az oldalra, amely a képernyőt részletesen elmagyarázza. Minden útmutató ugyanúgy végződik: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate**, majd {{ <icon name="act-post" /> }} **Post**, amely elutasít, ha valami nem biztonságos, és megnevezi az érintett elemet (lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md)). A sikeres posztolás nem garancia; olvassa el a programot, és végezzen vele próbafutást ([Posztolás](@/guide/check-and-post/posting.md)).

Az útmutatók egyetlen mintaalkatrészt használnak: a tárolóban található `testdata/models/Milling-test.step` fájlt, egy kis STEP modellt. Bármely saját STEP alkatrésze ugyanígy működik.

Minden útmutató ugyanúgy kezdődik: {{ <icon name="folder-open" /> }} **Model** az alkatrész importálásához, {{ <icon name="tree-stock" /> }} **Stock** a tömb megadásához, {{ <icon name="tree-wcs" /> }} **Origin** a nullponteltolás elhelyezéséhez, {{ <icon name="tools" /> }} **Tools** > **New tool…** a marószerszámok létrehozásához ([Első futtatás](@/guide/getting-started/first-run.md)).

## Az előgyártmány tetejének síkmarása

1. A **Stock** oldalon válassza a Box lehetőséget, és használja a **Fit to Models** gombot, hogy a tömb lefedje az alkatrészt. A Fit to Models először alkalmazza az előgyártmánynak az oldalon előzetesen beírt tengelyét, alakját, helyét és elforgatását, ezért előtte nem kell az Apply gombra kattintania. A doboz minden lapjának saját ráhagyása van: a felső lapnak adja meg azt a többletanyagot, amelyet síkmarással le akar választani.
2. Hozzon létre egy ujjmarót vagy síkmarót a **Tools** > **New tool…** alatt, amely nagyobb a kívánt fogásszélességnél.
3. Adja hozzá a **Face** műveletet a **2D** fülön. Ez az előgyártmány tetejétől az alkatrész tetejéig forgácsol, 0.5 mm-es lépésekben. Ennek módosításához használja a **Cut Z** mezőt, valamint a **Heights** oldalon, a **Levels** alatt a **Stepdown** mezőt. A **Passes** oldalon állítsa be a **Stepover (Y spacing)** értékét.
4. Kattintson a **Generate**, majd a **Simulate** gombra: a szerszámnak az előgyártmány teljes felső lapját le kell tisztítania. A **Deviate** megmutatja a megmaradt anyagot.

Bővebben: [Műveletek](@/guide/operations/_index.md).

## Tömb derékszögbe munkálása két felfogásban

1. Készítse el az első oldal felfogását a fentiek szerint: **Face**, majd **Contour** a külső oldalon körben, meghagyva az előgyártmányból annyit, amennyit az utolsó fogásra szán.
2. Setup > **Setups** > **New setup**, bejelölt **Carry stock and WCS over** jelölőnégyzettel. Az új felfogás az első felfogás előgyártmányának és nullponteltolásának másolatából indul.
3. Helyezze át az előgyártmányt és a nullponteltolást úgy, hogy a megfordított tömböt írják le (a felfogás Settings oldalán található az igazítás, beleértve az olyan átfordításokat is, mint a **Flip over X**).
4. Az új felfogás Settings oldalán az előgyártmány forrásaként azt állítsa be, amit az első felfogás maga után hagy, hogy az ellenőrzés a síkmart és kontúrozott tömböt lássa.
5. Adja hozzá a **Face** műveletet a végső vastagságig. **Generate**, **Simulate**.
6. A **Post** megírja a programot minden felfogáshoz. A CamCraft elutasítja az olyan átvitt előgyártmányt, amelyet nem tud ellenőrizni, például különböző gépeken lévő felfogások között.

Bővebben: [Felfogások](@/guide/set-up/setups.md).

## 2D alkatrész zsebmarása és kontúrmarása

1. Importálja a STEP modellt, és állítsa be az előgyártmányt a fentiek szerint.
2. Adja hozzá a **Pocket** műveletet a **2D** fülön. A **Geometry** oldalon jelölje ki a nézetablakban a zseb fenéklapját vagy annak hurkát (egy kattintás a teljes lapot kijelöli).
3. A **Heights** oldalon állítsa a **Bottom Z** értékét a zseb fenekére, és állítsa be a **Stepdown** értékét a **Levels** alatt. A **Passes** oldalon állítsa be a **Stepover** és a **Stock to leave** értékét úgy, hogy a nagyolás anyagot hagyjon egy simító fogáshoz.
4. Kattintson a **Generate** gombra. A simító fogáshoz adjon hozzá egy második **Pocket** vagy egy **Contour** műveletet ugyanarra a geometriára, nullára állított **Stock to leave** értékkel, és ugyanígy egy **Contour** műveletet a külső oldalon körben. Egyetlen szerszámmal végzett falsimításhoz második művelet hozzáadása helyett bekapcsolhatja a **Finish in this operation** lehetőséget is a **2D Contour** műveletben (**Passes** -> **Finish allowance**, **Finishing passes** és **Spring passes**); tartson meg külön nagyoló és simító műveletet, ha más szerszámra, más belépési stratégiára vagy külön **Pocket** simító fogásra van szüksége.
5. **Simulate** és **Deviate**; a **Frame gouge** és a **Frame rest** gomb a nézetet a legrosszabb helyekre viszi.

## Furatminta fúrása és menetfúrása

1. Adja hozzá a **Drill** műveletet a **Drill** fülön. Kattintson a **Detect holes** gombra a modell furatainak megkereséséhez, vagy jelölje ki a furatokat saját maga: kattintson a **Pick holes** gombra a Geometry fülön, majd a nézetben kattintson egy furat falára vagy kör alakú élére a hozzáadásához, a listában szereplő furatra kattintva pedig eltávolíthatja azt. Minden kijelölés egy visszavonási lépés. A kattintások az alapértelmezett Models kijelölési módban működnek, és a dupla kattintás második kattintása nem veszi ki újra a furatot. Ha végzett, kattintson a **Stop picking holes** gombra. A Bore és a Thread műveletnek ugyanilyen gombja van; MCP-n keresztül a `add_picked_hole` és a `remove_picked_hole` ugyanezt teszi.
2. Válassza ki a ciklust (**Cycle**): pontfúrás, fúrás, szakaszos (peck) fúrás, mélyfúrás vagy menetfúrás. Szakaszos fúrásnál állítsa be a **Peck depth** értékét.
3. Szerszámonként egy műveletet adjon hozzá: először egy központfúrót, majd a fúrót, majd egy menetfúrót (vagy menetmaráshoz egy **Thread** műveletet a **2D** lapon).
4. Mindegyik műveletnél: **Generate**, ezután az egészre: **Simulate** és **Post**. A merev menetfúráshoz olyan gép kell, amely jelzi, hogy támogatja; az e nélküli gépet a program elutasítja, és megnevezi.

## Élek letörése és sorjázása

1. A kiválasztott élekhez adjon hozzá **Chamfer** műveletet a **2D** lapon, vagy minden él letöréséhez **Deburr** műveletet a **3D** lapon.
2. Használjon letörésmaró szerszámot vagy kis gömbvégű marót; a méretét itt adja meg: **Tools**.
3. **Generate**, majd **Deviate**: így ellenőrizheti az éltörést a modellhez képest.

## Felület 3D nagyolása és simítása

1. Adjon hozzá **Adaptive** műveletet a **2D** lapon, vagy egy 3D nagyolási stratégiát a **3D Pocket** alatt, és a simításhoz állítsa be a **Stock to leave** értéket a **Passes** oldalon.
2. Adjon hozzá **3D Finish** műveletet, és válasszon stratégiát (párhuzamos, barázdacsúcs, szintvonalas, ceruza és egyebek). Használjon gömbvégű marót.
3. Maradékanyag-megmunkáláshoz használja a nagyoló művelet **Rest roughing** beállítását, hogy az a korábbi művelet után megmaradt anyagon dolgozzon.
4. Mindegyik műveletnél: **Generate**, ezután az egészre: **Simulate**, **Deviate**: először a túlvágást keresse, másodszor a maradékanyagot.

## Egyszerű alkatrész esztergálása esztergagépen

1. Kattintson a menüszalag lapjai melletti gépmód gombra, és válassza ezt: **Turning**. A menüszalagon ekkor megjelenik a **Turn** lap is.
2. Az előgyártmányt hengerként adja meg, a nullponteltolást pedig a tokmánynál vagy a homlokfelületen.
3. Adja hozzá ebben a sorrendben a következőket, mindegyiket saját szerszámmal: **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** és **Part**.
4. Sorban mindegyik műveletnél: **Generate**, ezután az egészre: **Simulate**, végül **Post** a Fanuc Lathe posztprocesszorral.

## Lemezalkatrész kivágása

CNC felsőmarón: kövesse a teljes végigvezetést itt: [Az első felsőmarós alkatrész](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, `G54` sarok, `Drill`, `2D Pocket` és `2D Contour` tartófülekkel — **Tab count**, **Tab width** és **Tab height** a **Passes** alatt —, valamint megjegyzések a RichAuto DSP A11 műhelyi felsőmaróhoz).

Plazmaasztalon: kattintson a gépmód gombra, válassza ezt: **Plasma cutting**, adjon hozzá egy **Plasma Profile** műveletet, és annak oldalán állítsa be a **Compensation** és a **Direction** értékét. A pisztoly szerszámát a **Kerf width** megadásával hozza létre; a **Pierce height** a művelet oldalán található.

**Simulate** és **Post** a szokásos módon.

## Munka újraposztolása másik gépre

1. Nyissa meg a felfogás **Machine** oldalát, és használja a **Load machine (.mch)** parancsot, vagy válasszon másik gépet, majd a **Post** oldalon válassza ki a posztprocesszorát.
2. Generálja újra az elavult műveleteket (**Regenerate all stale**, vagy mindegyiknél **Generate**).
3. **Post**. Olvassa el, mit utasít el a program: a gépkorlát miatti elutasítás megnevezi a tengelyt vagy a beállítást, valamint a korlátot. A felfogást javítsa, ne a korlátot.

## A szerszámkönyvtár használata

A **Tools** könyvtárat tud exportálni (**Export library…**), az **Import library…** pedig visszaolvas egyet, így a szerszámok több munkában is felhasználhatók.

## Panelelrendezés mentése

A panelek elrendezése után nyissa meg ezt: **View > Panels > Panel setups...**. Adjon meg egy nevet, és válassza ezt: **Save current setup**. Egy mentett elrendezés visszaállításához válassza a mellette lévő **Load** lehetőséget, az eltávolításához pedig ezt: **Delete**. A **Reset layout** visszatér az alapértelmezett elrendezéshez.

A mentett elrendezés megőrzi a nyitott paneleket, a felosztások méreteit, a lapok sorrendjét, az aktív lapokat, az összecsukott paneleket és a lebegő ablakok helyzetét.

Nincs szüksége mentett elrendezésre ahhoz, hogy a panelek ott maradjanak, ahová tette őket. Bezáráskor a CamCraft megőrzi az akkori elrendezést, és a következő indításkor azzal nyílik meg: az a Properties panel, amelyet balra, a Browser alá helyezett át, továbbra is ott lesz. Az **Open with the panels as they were at the last close** alapértelmezés szerint be van kapcsolva. Kapcsolja ki, ha az alapértelmezett elrendezéssel szeretne indulni. Ha bezárás előtt visszaállítást végez (**Reset layout**, vagy ebben az ablakban **Reset to default**), a következő indításkor az alapértelmezett elrendezés jelenik meg. Ha a legutóbbi bezáráskori elrendezés nem olvasható be, a program az utoljára mentett vagy betöltött elrendezést használja, ennek híján az alapértelmezettet, és az állapotsor megadja az okot.

A panelelrendezések alkalmazásbeállítások a `panel-setups.json` fájlban, a projekttől elkülönítve. Egy elrendezés betöltése a nézet állapotát módosítja, és nem kerül be a visszavonási előzményekbe.

## Még nem elérhető

A szerszámkönyvtár importálása más rendszerből, valamint a felsőmaró gépmód (a tartófülek ma a marási kontúrműveletnél működnek) itt nem szerepel, mert még nincsenek benne a `main` ágban.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
