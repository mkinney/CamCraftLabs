+++
title = "A modelltől a gépig"
description = "Hogyan jut el egy alkatrész a 3D modelltől a mozgó gépig: CAD, CAM, posztprocesszor, vezérlő és gép, valamint hol a helye a gépfájlnak (.mch) és a posztprocesszornak (.cps)."
weight = 0
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal azokra a kérdésekre válaszol, amelyeket az új felhasználók először tesznek fel. Mi az a posztprocesszor? Miben különbözik a gépfájltól? Melyik posztprocesszor való az én vezérlőmhöz? Melyik fájlt hozzam át a CAD programomból? Hol a helye a 3D nyomtatásnak? Minden szakasz a részleteket tartalmazó oldalra hivatkozik.

<a id="the-five-steps"></a>

## Az öt lépés

Egy alkatrész öt lépésen halad át. Minden lépés egy dolgot ad tovább a következőnek.

| Lépés | Mit csinál | Példák | Továbbadja |
|---|---|---|---|
| 1. **CAD** | Megrajzolja az alakot. A szerszámokról és a gépekről semmit sem tud. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Beállítja az előgyártmányt, a munkadarab-befogást, a szerszámokat és a műveleteket. Létrehozza a szerszámpályát, majd ellenőrzi, hogy nincs-e túlvágás vagy ütközés. | CamCraft | CL-adatok (a projekten belül), mentve: `.cc` |
| 3. **Post** | A semleges szerszámpályát egy adott vezérlő G-kód-nyelvjárására alakítja: utasításszavak, számformátum, fejléc, szerszámcsere, hűtő-kenő folyadék. | A CamCrafttal szállított `.cps` posztprocesszorok | G-kód (`.nc` és más kiterjesztések) |
| 4. **Vezérlő** | Soronként beolvassa a G-kódot, és hajtja a motorokat. Minden márka a saját nyelvjárását beszéli, és elutasítja, amit nem ismer. | PathPilot, Mach3 és Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | A futó program a gépkezelő által megadott eltolásokkal |
| 5. **Machine** | Tengelyek, orsó vagy huzal, szerszámcserélő, forgótengelyes asztal. A mérete és korlátai döntik el, mi lehetséges. | Tormach, Sienci AltMill, Haas | Forgács (vagy szikrák) |

A CamCraft a 2. és a 3. lépést fedi le. Az 1. lépést egy CAD program fedi le. A 4. és az 5. lépés a műhelyhez tartozik: a vezérlő a géppel együtt érkezik.

A posztprocesszor csupán fordító, semmi több. Ha a szerszámpálya hibás, a posztprocesszor hűen hibás kódot ír. A CamCraft ezért ellenőrzi a programot, mielőtt posztolná. Lásd: [Posztolás](@/guide/check-and-post/posting.md) és [A posztprocesszor és a gép sajátosságai](@/guide/fundamentals/post-and-machine.md).

## Párbeszédes programozás: a rövidebb út a gépnél

A **párbeszédes programozás** kihagyja az 1–3. lépést. A gépkezelő a vezérlőn kitölt egy űrlapot egy egyszerű feladathoz (egy tömb síkmarása, téglalap alakú zseb marása, furatkör fúrása, menet vágása), és a vezérlő maga írja meg a G-kódot. Nincs CAD modell, nincs CAM és nincs posztprocesszor.

- **Mire jó:** gyors egyedi darabokhoz és egyszerű alakokhoz. A gépnél gyors, és nem kell hozzá számítógép.
- **Használjon inkább CAD-et és CAM-et ezekhez:** valódi 3D alakok, sok művelet, ismétlődő alkatrészek, és minden, amit forgácsolás előtt szimulálni és túlvágásra ellenőrizni szeretne.

Párbeszédes vezérlő például a PathPilot párbeszédes módja (Tormach), a Hurco WinMax, a Mazak Mazatrol, a Haas VPS és a Sodick huzalszikra-vezérlő párbeszédes oldala. Sok műhely mindkettőt használja: a párbeszédes módot a gyors munkákhoz, a CAM-et a többihez. A CamCraft nem helyettesíti a párbeszédes vezérlőt.

## A CNC gépek fajtái

Az öt lépés minden gépfajtánál ugyanaz. Az változik, hogy a gép hogyan választja le az anyagot, és emiatt az is, hogy mely műveletekre, gépfájlra és posztprocesszorra van szükség. A [Géptípusok](@/guide/check-and-post/machines.md) oldal felsorolja, mit enged meg az egyes fajta.

| Típus | Az anyagleválasztás módja | Példagépek | A CamCraftban |
|---|---|---|---|
| Marógép (3 tengelyes) | forgó maró, rögzített alkatrész | Tormach 770MX és 1100MX, Haas VF-2, Makera Carvera, LinuxCNC marógépek | Igen |
| Marógép 4. vagy 5. tengellyel | maró, valamint forgótengelyes asztal vagy billenthető fej | Tormach microARC 4 egységgel | Igen: 3+1, 4 tengelyes és 5 tengelyes (lásd: [Többtengelyes megmunkálás](@/guide/multi-axis/_index.md)) |
| Router | gyors orsó egy nagy, sík asztal felett | Sienci AltMill, Tormach 24R | Igen |
| Eszterga | álló szerszám, forgó alkatrész | Tormach 8L, 15L, 15LX | Igen: esztergálás (lásd: [Esztergálás](@/guide/operations/operations-turning.md)) |
| Plazma | elektromos ív a fémlemezen át | Tormach 1300PL | Igen (lásd: [Plazma](@/guide/operations/operations-plasma.md)) |
| Vízsugaras vágógép | nagynyomású, abrazív anyagot tartalmazó vízsugár | Az Ön által írt vízsugaras gépfájlok | A Waterjet Profile művelet és a `waterjet-iso.cps` posztprocesszor. Vízsugaras gépfájlt nem szállítunk. Lásd: [Vízsugaras vágás](@/guide/operations/operations-waterjet.md). |
| Huzalszikra-forgácsoló | vékony huzal szikrái, az alkatrész vízben | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Igen: Wire Contour (huzalos kontúr). A huzalos posztprocesszorok itt vannak felsorolva: [Posztolás](@/guide/check-and-post/posting.md#post-processors). Lásd: [EDM](@/guide/operations/operations-edm.md). |
| Tömbszikra-forgácsoló | alakos elektróda szikrái | Bármely tömbszikra-forgácsoló ISO-stílusú utasításszavakkal | Egy általános `sinker-edm.mch` sablon és a `sinker-iso.cps` posztprocesszor. Az EDM-kódjait Ön tölti ki. |

## A 3D nyomtatás más út

Ha egy alkatrészt forgácsolás helyett **kinyomtatni** szeretne, a folyamat lánca: **CAD, majd STL (vagy 3MF), majd szeletelőprogram, majd nyomtató**. A szeletelőprogram rétegekre vágja a modellt, és megírja a nyomtató G-kódját. Ez **nem tartozik a CamCraft feladatkörébe**. A CamCraft forgácsoláshoz készít szerszámpályákat, nem nyomtatáshoz rétegeket.

- **Nyílt forráskódú szeletelőprogramok:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Kereskedelmi szeletelőprogramok:** Simplify3D. Gyantanyomtatókhoz: Lychee Slicer és Chitubox.

A legtöbb nyomtatógyártó ezek egyikét ajánlja. Azt használja, amelyikben van profil az Ön nyomtatójához.

<a id="design-files-native-and-neutral"></a>

## Tervfájlok: natív és semleges

Minden CAD program a saját **natív** fájlját menti. Ez tartalmazza a teljes elemtörténetet (vázlatok, kihúzások és lekerekítések, amelyek továbbra is szerkeszthetők). A **semleges** fájl, például a STEP, csak a végső alakot tartalmazza, ezért bármely program be tudja olvasni.

| Fájl | Forrás | Típus | Megnyílik a CamCraftban? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Natív | Igen, közvetlenül |
| `.step`, `.stp` | Bármely CAD program (exportálás) | Semleges, csak az alak | Igen, közvetlenül |
| `.f3d` | Fusion | Natív | Nem. A CamCraft elutasítja, és az üzenetben megnevezi. Exportáljon STEP fájlt, vagy alakítsa át a Dutchmannel. |
| `.sldprt`, `.sldasm` | SolidWorks | Natív | Nem. Exportáljon STEP fájlt, vagy alakítsa át a Dutchmannel. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Natív | Nem. Exportáljon STEP fájlt, vagy alakítsa át a Dutchmannel. |
| `.stl`, `.obj` | 3D nyomtatás, szkennelések | Csak háromszögek | Igen, de nincsenek valódi görbék és lapok. Lásd: [Első indítás](@/guide/getting-started/first-run.md). |
| `.dxf` | 2D műszaki rajzok | 2D profilok | Igen, profilként az előgyártmányon. Lásd: [DXF-profil elhelyezése](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logók, feliratok | 2D vektorgrafika | Igen, profilként az előgyártmányon, az MCP és a szkript `import_svg` parancsain keresztül. Az asztali ablakban még nincs SVG menüpont. |

Két út vezet egy másik felhasználó CAD-programjából:

- **STEP exportálása.** Csak az alakot őrzi meg, és mindenhol működik.
- **Átalakítás a Dutchman programmal.** A szerkeszthető előzményeket megőrzi a SolidCraftban.

A **Dutchman** külön átalakítóprogram, amely natív CAD-fájlokból SolidCraft-terveket készít. Több CAD-program natív fájljait olvassa be, és SolidCraft-tervet (`.sc`) ír. A szerkeszthető elemeket megtartja, ahol megfeleltethetők, ahol pedig nem, ott a végső alakot tartja meg. Ezután a SolidCraft szerkeszti a tervet, a CamCraft pedig elkészíti az alkatrész megmunkálását. A Dutchman fejlesztése még korai szakaszban jár: ellenőrizze az eredményben, hogy mi került át. Nem része a CamCraftnak.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Melyik mely lépéseket fedi le

| Programcsomag | CAD | CAM | Poszt | Vezérlő | Gép | Megjegyzés |
|---|---|---|---|---|---|---|
| SolidCraft és CamCraft | Igen | Igen | Igen | | | Két alkalmazás. A CamCraft közvetlenül megnyitja a `.sc` és a STEP fájlokat, és saját posztprocesszorokat ad. |
| Fusion | Igen | Igen | Igen | | | Egyetlen alkalmazás a tervezéshez, a CAM-hez és a posztprocesszorokhoz. |
| SolidWorks és egy CAM-bővítmény | Igen | Igen | Igen | | | A CAD a SolidWorksből, a CAM és a posztprocesszorok a bővítményből származnak. |
| Tormach és PathPilot | | | | Igen | Igen | A vezérlőt a gépgyártó szállítja. A PathPilot LinuxCNC alapú. |
| Mach3 vagy Mach4 | | | | Igen | | PC-s vezérlőprogram sok hobbigéphez és utólag átalakított géphez. Mozgásvezérlő kártya szükséges hozzá. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Gépfájl és posztprocesszor: mire ad választ az egyik és a másik

Mindkét fájl a gépoldalt írja le, de más-más olvasónak. A **gépfájl** a CamCraftnak szól. A **posztprocesszor** a vezérlőnek szól.

**Gépfájl (`.mch`): „Mire képes fizikailag ez a gép?”**

- A tengelyek mozgástartománya és korlátai (X, Y, Z, A és B forgótengely, U és V huzaltengely).
- Kinematika: hol helyezkedik el egy forgótengely, és melyik irányba forog.
- Az orsófordulatszám tartománya és az orsó teljesítménye, valamint az előtolás korlátai.
- A szerszámcserélő mérete.
- Huzalszikra-forgácsolásnál: az EDM-kódok és a huzaladatok.
- Melyik posztprocesszort kínálja hozzá a CamCraft, ha a fájl megad ilyet.

A CamCraft ezt a tervezéshez és az ellenőrzéshez használja. Elutasítja azt a pályát, amelyet a gép nem tud elérni. A **Show work envelope** körvonalként rajzolja ki a gép mozgástartományát a nézetben. Példa: `assets/machines/tormach-770mx-microarc4.mch`. Lásd: [Géptípusok](@/guide/check-and-post/machines.md).

**Posztprocesszor (`.cps`): „Hogyan kéri ez a vezérlő a programot megírva?”**

- G, M és T szavak, és hogy ezek közül melyeket fogadja el a vezérlő.
- Számformátum (tizedespont, számjegyek, hüvelyk vagy mm).
- Programfej, szerszámcsere, hűtő-kenő folyadék és programvég.
- Körívek (I/J vagy R), rögzített ciklusok és nullponteltolások.
- A nyelvjárás részletei, például a Heidenhain Klartext a DIN/ISO nyelvvel szemben.

Példa: `assets/posts/tormach.cps`. Lásd: [Posztprocesszálás](@/guide/check-and-post/posting.md#post-processors).

Egy posztprocesszor több gépet is kiszolgálhat. Például több gépfájl is a Tormach PathPilot posztprocesszort használja közösen. Egy géphez az a posztprocesszor kell, amelynek a nyelvét a vezérlője beszéli. A gépfájl megléte önmagában nem jelenti azt, hogy létezik hozzá illő posztprocesszor.

## Szerszámok: a harmadik dolog, amelyre a posztprocesszornak szüksége van

Az alkatrészen és a gépen kívül a CAM-nek szüksége van a **forgácsolószerszámaira**: átmérő, élek száma, sarokrádiusz, hossz és szerszámtartó. A vezérlőnek saját **szerszámtáblázata** van: zsebszámok, valamint az általa mért hosszak és átmérők. A szerszám **száma** köti össze a kettőt. A posztprocesszor ezt írja ki: `T5 M6`, a vezérlő pedig kikeresi az 5-ös szerszámot.

| A CamCraftban | Importálás és exportálás |
|---|---|
| Beépített **katalógus** gyakori szerszámokkal, amelyekből választhat | `.camtools`: a CamCraft saját könyvtára, szerszámtartókkal |
| Saját **könyvtár**: a szerszámok elmenthetők és több projektben újra felhasználhatók | `.csv`: a Tormach PathPilot szerszámtáblázata |
| **Szerszámtartók**: válasszon a tartókönyvtárból, vagy rajzoljon tartóprofilt | `.TCM`: a Hurco WinMax szerszámkönyvtára |
| **Szerszámszámok**, amelyeket a gépe zsebeinek megfelelően állít be | |

A vezérlő táblázatának importálásakor a szerszámszámok is átkerülnek, így a posztprocesszált programok a megfelelő szerszámokat hívják meg. A lépéseket, az importálási módokat és a korlátokat lásd itt: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md).

## Mi kerül be a CamCraftba, és mi jön ki belőle

| | Importálás | Exportálás |
|---|---|---|
| **Alkatrészmodell** | STEP, `.sc`, STL, OBJ | A projektben marad |
| **Profilok** | DXF, SVG | A projektben marad |
| **Tools** | `.camtools`, PathPilot `.csv`, Hurco `.TCM`, szerszámtestmodellek | `.camtools`, PathPilot `.csv`, Hurco `.TCM` |
| **Machine** | `.mch` gépfájlok | A projektben szerkeszthető és menthető |
| **Fixtures** | Satu- és befogókészülék-modellek. Lásd: [Munkadarab-befogás](@/guide/set-up/workholding.md). | |
| **Program** | | G-kód a kiválasztott posztprocesszoron keresztül, valamint beállítási lapok |
| **Projekt** | `.cc` (régebbi fájlok: `.camproj`) | `.cc` (minden fentebbi egyetlen fájlban; a `.camproj` fájl továbbra is megnyitható) |

## Gép–posztprocesszor párok

Ezek a gépfájlok és posztprocesszorok a CamCraft részei. A gépfájl csak kiindulópont: ellenőrizze a benne szereplő mozgástartományt, szerszámokat és biztonsági távolságot a saját gépével összevetve. A teljes lista itt található: [Posztprocesszálás](@/guide/check-and-post/posting.md#post-processors).

| Gép | Vezérlő | Gépfájl | Poszt | Állapot |
|---|---|---|---|---|
| Tormach 770MX microARC 4 egységgel | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Mellékelve |
| Tormach 1300PL plazmavágó | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Mellékelve |
| Sienci AltMill 2x4, 4x4 és 4x8 | grblHAL | `sienci-altmill-4x4.mch` és a másik két méret | `grblhal.cps` | Mellékelve |
| Haas marógépek | Haas | `haas-vf2.mch` és mások | `haas.cps` | Mellékelve |
| Marógép Heidenhain vezérlővel | Heidenhain TNC (DIN/ISO) | Nincs külön gépfájl | `heidenhain.cps` | Mellékelve |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Mellékelve |
| LinuxCNC marógép | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Mellékelve |
| Mach3 marógép | Mach3 | Mach3-korabeli sablonok: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Mellékelve. A posztprocesszort kézzel válassza ki, és ellenőrizze a telepített vezérlőt. |
| Mach4 marógép | Mach4 | Nincs külön gépfájl | `mach4.cps` | Mellékelve |
| Sodick ALC400G huzalszikra-forgácsoló | **Nincs megerősítve.** A posztprocesszor a Mark 21 / EX21 vezérlőhöz készült. | `sodick-alc400g.mch` | `sodick-wire.cps` | Mellékelve. A posztprocesszort kézzel válassza ki. Nincs megerősítve, hogy az ALC400G vezérlője megfelel a Mark 21 posztprocesszornak. |
| Sodick LN2W huzalszikra-forgácsoló (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Mellékelve. Csak milliméterben. Mielőtt fogást venne, cserélje le a példaként megadott technológiai értékeket (megmunkálási feltételek, vezetőfej-magasságok) a saját vezérlőjének értékeire. |
| Brother HS-70A huzalszikra-forgácsoló | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Vázlatos változat, vezérlőn nincs ellenőrizve. Adja meg a mozgástartományokat, és cserélje le a példaként megadott megmunkálási feltételeket. Az első fogás előtt olvassa el ezt: `docs/user-guide/brother-hs70a-first-test.md`. |

## Melyik posztprocesszort válasszam?

1. **Azonosítsa a vezérlőjét.** A gyártmányt és a típust a vezérlő kezdőképernyőjén vagy adattábláján találja: például Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL vagy Sodick LN2W. A gép márkája nem elég: ugyanaz a felsőmaró-géptípus többféle vezérlővel is kapható.
2. **Használjon pontos egyezést.** Ha a CamCraftban van posztprocesszor ahhoz a vezérlőhöz, használja azt. Ha van hozzá illő gépfájl, használja azt is.
3. **Ha nincs ilyen, válassza a legközelebbi nyelvjárást.** A legtöbb Fanuc-jellegű marógép beolvassa a Fanuc posztprocesszor kimenetét. A LinuxCNC és a PathPilot közeli rokonok. A Siemens és a Heidenhain saját posztprocesszorral rendelkezik.
4. **Először fogás nélküli üresjárat.** Amikor először próbál ki egy posztprocesszort, futtassa a programot üresjáratban, fogás nélkül (orsó kikapcsolva, Z felemelve). Jegyezzen fel minden sort, amelyet a vezérlő elutasít, vagy amelyre figyelmeztetést ad.
5. **Még mindig egyik sem megfelelő?** Kérdezzen a [CamCraft Discord](https://discord.gg/bBWjkAgX5) szerveren, vagy nyisson egy hibajegyet. Adja meg a vezérlő típusát és az üzeneteit. Írja le, mit vár a vezérlő. Ne küldjön más CAM-szoftverrel készült programokat.

<a id="at-the-machine"></a>

## A gépnél

A program elkészült. Mielőtt az első fogást venné a fémben, három dolog történik a vezérlőnél.

1. **Töltse be a programot.** Használjon USB-meghajtót, hálózati megosztást vagy DNC-t. Egyes gépek SD-kártyát fogadnak. A PathPilot, a Mach4 és a LinuxCNC közvetlenül megnyitja a fájlt. Az ipari vezérlők programszámot vagy meghatározott fájlnevet igényelhetnek.
2. **Állítsa be a nullponteltolást és a szerszámhosszokat.**
   - A **nullponteltolás** (`G54` és a többi) adja meg, hol van az alkatrész nullapontja. Keresse meg élkeresővel vagy tapintóval.
   - A **szerszámhosszokat** érintéssel vagy szerszámbemérővel kell meghatározni, majd a vezérlő szerszámtáblázatában az egyes szerszámszámok alatt tárolni.
   - A CamCraft beállítási lapja megadja, melyik nullapontot és mely szerszámokat várja a program. Lásd: [Beállítási lapok](@/guide/set-up/setups.md#setup-sheets).
3. **Próbálja ki.** Futtasson **fogás nélküli üresjáratot** az alkatrész felett (szárazfutás). Ezután futtassa **mondatonkénti üzemben**, az első mozgásoknál lecsökkentett **előtolás-felülbírálással**, és tartsa a kezét az előtolás-stop közelében. Mielőtt hagyná folyamatosan futni a programot, ellenőrizze az első bemerülést és minden szerszámcserét. Lásd: [Próbafuttatás](@/guide/fundamentals/proving-out.md).

## Hogyan segítheti, hogy a CamCraft támogassa a gépét

A legtöbb új gép és posztprocesszor olyan tulajdonosoktól származik, akik elmondják nekünk, mit csinál a vezérlőjük. A valódi gépen végzett ellenőrzés a legjobb bizonyíték, amit kaphatunk.

**Kérjük, ossza meg velünk:**

- **A gépe és a vezérlője adatai:** gyártmány, típus, a vezérlő típusa és szoftververziója a kezdőképernyőről vagy az adattábláról.
- **A gyártó kézikönyvei:** programozási vagy kezelési kézikönyvek, valamint a gép vagy a vezérlő gyártójának G, M és T kódlistái, PDF-ben vagy hivatkozásként.
- **Mit fogad el a vezérlője**, saját szavaival. Például: „G21 esetén riaszt”, „menetvágás előtt Z0-t kér”, „a körívekhez R kell, nem I/J”.
- **A pontos riasztási üzenetek**, és mindegyiknél az a sor, amely kiváltotta.
- **Az általunk küldött CamCraft programok üresjárati és szárazfutási eredményei.**
- **A gépe számadatai:** mozgástartományok, az orsó fordulatszám-tartománya, a szerszámcserélő mérete, a forgótengelyek elrendezése, a vezetőfej-magasságok.

**Kérjük, ne ossza meg:**

- Más CAM-szoftverrel készült programokat.
- Más CAM-termékek posztprocesszor-fájljait.
- Más CAM-szoftverek képernyőképeit vagy dokumentumait.
- Bármit, ami titoktartási megállapodás (NDA) alá esik, vagy olyan fájlokat, amelyeket nem adhat tovább.

A CamCraft tisztaszobás (clean-room) elven készül. Tanulhat a gépgyártó dokumentumaiból és abból, ahogyan az Ön gépe viselkedik. Soha nem tanul másik CAM-termék kódjából vagy kimenetéből.

Küldje el a [CamCraft Discord](https://discord.gg/bBWjkAgX5) szerverre, vagy nyisson hibajegyet itt: [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Szavak, amelyeket hallani fog

Ezek a szakkifejezések a [szójegyzékben](@/guide/reference/glossary.md) is megtalálhatók.

| Kifejezés | Jelentés |
|---|---|
| **STEP** (`.step`, `.stp`) | Semleges 3D modellformátum, amelyet a legtöbb CAD- és CAM-program beolvas. |
| **Natív fájl** (`.f3d`, `.sldprt`) | Egy CAD-program saját fájlja, a szerkeszthető elemelőzményekkel. |
| **Dutchman** | Átalakítóprogram, amely natív CAD-fájlokból SolidCraft-terveket készít. |
| **`.sc`** | SolidCraft tervfájl. A CamCraft közvetlenül megnyitja. |
| **CL-adatok** | Cutter location (szerszámhelyzet): a szerszámpozíciók semleges listája, amelyet a CAM a posztprocesszálás előtt állít elő. |
| **G-kód** | A szöveges program, amelyet a vezérlő futtat, soronként egy mozgással vagy paranccsal. |
| **Nyelvjárás** | Egy adott vezérlő G-kód-változata. Két vezérlő eltérően értelmezheti ugyanazt a szót. |
| **Work offset** (`G54` és mások) | Az alkatrész nullapontjának helye a gépasztalon; a gépkezelő állítja be a gépen. |
| **Szerszámeltolás** (`H`, `D`) | A szerszám bemért hossza és sugara, amelyet a vezérlő a szerszámszám alatt tárol. |
| **Tárhely vagy szerszámszám** | A program által meghívott `T` szám. Egyeznie kell azzal a szerszámmal, amely a gépen azon a helyen be van töltve. |
| **Mondatonkénti végrehajtás** | A vezérlő végrehajt egy sort, majd várakozik. Így lehet biztonságosan végiglépkedni egy új programon. |
| **Száraz futtatás vagy üresjárati fogás** | A program futtatása forgácsolás nélkül, hogy a riasztásokat és a hibás mozgásokat biztonságosan meg lehessen találni. |

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
