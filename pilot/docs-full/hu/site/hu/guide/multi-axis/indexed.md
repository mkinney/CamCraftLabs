+++
title = "Indexelt megmunkálás: 3+1 és 3+2"
description = "Fordítsa a forgótengelyt rögzített szögbe, majd vegye a fogásokat szokásos 3 tengelyes műveletekkel."
weight = 2
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Az indexelt megmunkálásnál a forgótengelyek nem mozognak, amíg a szerszám forgácsol. A szerszám vagy az alkatrész az egész művelet alatt egyetlen tájolásban marad, így maga a fogás szokásos 3 tengelyes munka. Használja egy alkatrész több lapjához egy felfogásban, ferde lap eléréséhez, illetve mély elemeknél rövidebb szerszámok alkalmazásához.

A CamCraftban mindkét fajtához egyetlen vezérlőelem tartozik: a **Tilted plane (3+2)** csoport egy síkbeli műveleten. Ez nem külön gépüzemmód.

## Beállítás

1. Töltsön be egy olyan gépfájlt, amely tartalmazza a szükséges forgótengelyt (lásd a [mellékelt gépek listáját](@/guide/multi-axis/_index.md)).
2. Adjon hozzá egy síkbeli műveletet. A billentést a következők fogadják el: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer és Circular. A Drilling, a 3D és a többtengelyes műveletek, az esztergálás, a Trochoidal Slot, a Probe és a Plasma nem rendelkezik ilyennel.
3. A tulajdonságai között jelölje be a **Tilted plane (3+2)** jelölőnégyzetet. Állítsa be a **Tool axis A** és a **Tool axis B** értéket (fokban), valamint a **Plane origin** X, Y és Z értékét (az a pont, amelyhez a fogás síkja rögzítve van, globális koordinátákban, mm-ben). A parancs létrehozásakor az A a -90..90, a B a -180..180 tartományra korlátozott; minden mást a program elutasít. A C tengelyt a gépre hagyja.
4. A művelet minden mozgása ezt az egyetlen helyzetet tartja. A művelet kijelöléseit, eltolásait és határolásait a billentett síkban, a sík saját X és Y tengelyével kell értelmezni.

Minden művelet saját billentést hordoz, így egy felfogásban több indexhelyzet is lehet: állítson be eltérő billentést az egyes műveleteken. A billentés módosítása szokásos, visszavonható paraméterszerkesztés.

A **3+1** olyan billentés, amelynél egy egyetlen A asztallal rendelkező gépen (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`) az A be van állítva, a B pedig nulla. A **3+2** az A és a B tengelyt is beállítja egy két forgótengellyel rendelkező gépen (`tilthead.mch`).

## A nullponteltolás az egyes indexhelyzetekben

Asztali forgótengellyel rendelkező gépen a nullponteltolás a felfogás koordináta-rendszerében helyezkedik el, és az indexelt posztprocesszor a forgótengely középvonala körül forgatja az asztalt. A `tormach.cps` és a `haas.cps` a billentett pályát az indexelt koordináta-rendszerben írja ki, ezért a nullponteltolás Y0 és Z0 pontjának az A tengely középvonalán kell lennie; mindkettő jelzi ezt egy megjegyzésben az első indexhelyzetnél. Az indexelési lengés ellenőrzése ugyanezt feltételezi: az MKR origója a forgótengely vonalán van. Az a felfogás, amelynek MKR-origója máshol van (például egy első oldal, amelynek munkadarab-nullapontja az előgyártmány tetején van), megadja, milyen messze van az origó a forgásponttól, és az ellenőrzés onnan mér ([Indexelési lengés](@/guide/multi-axis/checks.md#index-swing)).

Az indexelés posztprocesszálásának módja a posztprocesszortól függ:

- A `tormach.cps` az A tengelyt önmagában írja ki, `G0 A..` formában, a gép biztonságos Z magasságára történő visszahúzás után, egy szakasz elején. Indexelt lapon forgácsoló mozgásnál nem ír A szót. Elutasítja a B vagy C döntést, a megadott mozgástartományon túli A értéket, a döntés alatti körívet (a döntött pálya húrokból áll), az A tengelyt forgató minden olyan mozgást, amely nem egyenes `G0` / `G1`, valamint a döntést olyan gépen, amelynek nincs X körüli A tengelye. A művelet közben forgó A tengely `G93` módban kerül kiírásra (lásd: [Folyamatos 4 tengelyes megmunkálás](@/guide/multi-axis/continuous-4-axis.md)).
- A `haas.cps` ugyanígy írja ki az A tengelyt: egy szakasz elején `G53 G0 Z` mozgás a gép biztonságos Z magasságára, majd `G0 A..` önmagában, előtte `M11`, utána pedig `M10`, ha a **Use rotary brake codes** opció be van kapcsolva. A program végén az A forgótengelyt visszaforgatja 0-ra. Elutasítja a B vagy C döntést, a megadott mozgástartományon túli A értéket, az indexelt A tengely mellett végzett vagy az A tengelyt forgató körívet, fix ciklust vagy tapintómozgást, a művelet közben forgó A tengelyt olyan gépen, amely nem ad meg A sebességet, valamint a döntést olyan gépen, amelynek nincs X körüli A tengelye. A művelet közben forgó A tengely `G93` módban kerül kiírásra (lásd: [Folyamatos 4 tengelyes megmunkálás](@/guide/multi-axis/continuous-4-axis.md)).
- A `fanuc.cps` és a `doosan-dnm.cps` igaz értékű `machine.rtcp` esetén bekapcsolja a `G43.4` funkciót, és kiírja a szögeket (lásd: [Gépek, kinematika és TCP](@/guide/multi-axis/machines-and-tcp.md)).
- A `mach4.cps` támogatja az indexelt AC asztal–asztal megmunkálást mért forgáspontadatokkal. A forgótengelyek szimultán mozgását elutasítja. A példaként adott bölcsőasztalt csak azután használja, hogy a kitalált méreteit mért értékekre cserélte.
- A többi posztprocesszor elutasítja a döntést.

## DXF egy 3+2 felfogásban

Ha egy második felfogás a modellből veszi át az előgyártmányt, és alkatrész-igazítással elforgatja (például A -90), az előgyártmány korábbi felső lapja az oldalára kerül. Az `import_dxf` ebbe a felfogásba importálva a profilt a felfogás saját felső síkjára fekteti: a magasság az elforgatott előgyártmány legnagyobb Z értéke a felfogás koordináta-rendszerében, vagyis az előgyártmány teteje, amelyet a `get_job` mutat. A síknak a felfogás koordináta-rendszerében vízszintesnek kell lennie, ezért az elforgatás csak Z körül történik. Az XY origó és a Z körüli elforgatás az előgyártmány igazítás előtti értékeivel egyezik, ezért az igazítás nem mozdítja el a profilt. A program elutasítja az olyan, modellből származó előgyártmányt, amely úgy van megdöntve, hogy a döntést semmilyen igazítás nem indokolja, valamint a véges tetővel nem rendelkező előgyártmányt, és az üzenet megnevezi az elutasítás okát. Az `import_svg`, az `insert_text` és az `insert_outline_text` ugyanezt az okot nevezi meg, ha az előgyártmánynak nincs sík teteje. A nem megdöntött előgyártmány és minden egyszerű 3 tengelyes felfogás megtartja az elhelyezését.

## Mit ellenőriz a program

- A gépellenőrzés posztprocesszáláskor: a döntés olyan gépen, amely nem ad meg billenő forgótengelyt, a forgótengely mozgástartományán kívüli szög, valamint az olyan helyzet, amelyet a gép egyetlen forgótengelye nem tud elérni, mind név szerint megjelenik, és megakadályozza a posztprocesszálást.
- A vezérlőoldali szerszámsugár-korrekció nem működik döntött 2D Contour kontúrműveletnél: válassza az **In computer** lehetőséget.
- A szerszám szára és a szerszámtartó ellenőrzése az alkatrészhez és a befogókészülékekhez képest a döntött mozgások mentén.
- Az indexeléskori átfordulás: lásd [Ellenőrzések](@/guide/multi-axis/checks.md).

![Nem biztonságos CamCraft indexelt síkmarási példa belemarási figyelmeztetésekkel egy téglalap alakú munkadarabon](../../../images/guide/op-indexed-3plus2.png)

**Nem biztonságos példa. Ne posztprocesszálja és ne munkálja meg.** A képernyőkép a `Indexed Face1` művelet egy korábbi pályáját mutatja a `examples/guide-multiaxis.camproj` fájlban. **30 belemarási figyelmeztetés** látható ott, ahol a szerszám behatol a védett simított felületbe, valamint **1 figyelmeztetés a túl alacsony első gyorsjárati átállásra**. Szerszámcsere után az első gyorsjárati átállás az előgyártmány bármely részén áthaladhat. A képernyőképen a legmagasabb sarok a döntött szerszámtengely mentén 11.114 mm-re van a sík origójától, a biztonsági távolság magassága pedig ezen tengely mentén csak 10 mm.

A mentett művelet most a biztonsági távolság magasságát 34 mm-re, a Top Z értékét 30 mm-re állítja, 1.5 mm fogásmélységgel. A művelet magassági referenciájában az előgyártmány legmagasabb sarka 31.114 mm-nél van. Az első fogás legfeljebb 1.114 mm előgyártmány-anyagot választ le, és a biztonsági távolság magassága e sarok fölött van. Az újragenerált pályán továbbra is **51 belemarási figyelmeztetés** van ott, ahol keresztezi a védett simított felületet. A posztprocesszálás elutasítja a projektet, amíg ezek a figyelmeztetések fennállnak.

Megmunkálási felfogásnál a biztonsági távolság magasságát az előgyártmány és minden befogókészülék fölé állítsa. Igazítsa a döntött síkot és annak origóját a kívánt laphoz, majd javítsa a fogás mélységét és a forgácsolási határolást úgy, hogy a szerszám elkerülje a védett kész modellt. Generálja újra a szerszámpályát, és a posztprocesszálás vagy a megmunkálás előtt győződjön meg arról, hogy nincs belemarási vagy ütközési figyelmeztetés. Az a döntött helyzetű program, amelyet az előgyártmány-szimuláció "not judged" (nem értékelt) állapotúnak jelez, nem ment át biztonsági ellenőrzésen. Lásd: [Ellenőrzések](@/guide/multi-axis/checks.md).

## Recept: három oldalon megmunkált hasáb, 3+1

Olyan gépen, amelynek A tengelyes forgóasztala van (például a Tormach microARC 4 gépfájllal).

1. Fogja fel a hasábot a forgótengelyre, és helyezze a nullponteltolást annak középvonalára.
2. Op 1: 2D Pocket (zseb) vagy Face (síkmarás) művelet felül, döntés nélkül (A0).
3. Op 2: másolja le, jelölje be a **Tilted plane (3+2)** jelölőnégyzetet, legyen A = 90, B = 0, és a Plane origin értékét állítsa az adott lapon lévő pontra.
4. Op 3: ugyanez, A = -90 értékkel.
5. Futtasson le minden műveletet, majd posztprocesszáljon (Post).

Egyetlen A tengelyes gépasztalon ez a döntött síkhoz tartozó vezérlőelem -90 és 90 fok közötti A szögeket ér el. A szemközti lap eléréséhez használjon második felfogást **Flip over X** alkatrész-igazítással. Ebben az igazított felfogásban döntött sík nélküli síkbeli műveleteket használjon; a felfogás-igazítás és a döntött sík együttes használatát a program elutasítja.

## Recept: ferde furat, 3+2

A CamCraft Drill (fúró) művelete nem tartalmaz döntést, ezért a függőlegestől eltérő furatot körként kell kimarni: billenőfejes gépen adjon hozzá egy **Circular** műveletet (körzseb megadott középpont és sugár körül), jelölje be a **Tilted plane (3+2)** jelölőnégyzetet, állítsa be az A és B értéket úgy, hogy a szerszámtengely a furat mentén álljon, a Plane origin pontot (a sík origóját) helyezze a furat belépési pontjára, és adja meg a mélységet. Ferde fúróciklus nincs megvalósítva.

## Nincs megvalósítva

- Döntött fúróciklusok.
- Döntött program értékelése az előgyártmány-szimulációban: a döntött helyzetű programot a szimuláció kifejezetten "not judged" (nem értékelt) állapotúnak jelzi, ahelyett hogy úgy értékelné, mintha a szerszám függőlegesen állna. A fenti elérés- és szárellenőrzés ettől függetlenül lefut.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
