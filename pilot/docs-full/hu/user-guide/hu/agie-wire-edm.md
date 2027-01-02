> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Agie Classic Cut 2S munka posztolása

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A CamCraft közvetlenül írja ki a névleges kontúrt, az erőforrás-jegyzéket és a munkadarab szkriptjét. A munka nulla erodálási lépéssel nyílik meg. Hidegalakító szerszámacélt (anyag: 0001), Berco Cut 0.25 mm-es huzalt és Ra 0.30 µm célérdességet kér. Mielőtt bármilyen vágási fogást hozzárendelne, ellenőrizze a telepített vezérlőn a ténylegesen érvényes megmunkálási technológiát. Az eltolásokat és az utánvágásokat a vezérlő számítja ki. A CamCraft huzalközépvonal-előnézete 0.005 mm-es jellemző simítási rést használ.

## Posztolás a Wire EDM munkaterületről

1. Szerelje fel az **AGIECUT Classic 2S (template)** gépet a felfogás gépeként. A gépszerkesztőben nyissa meg az **EDM** részt, és adjon hozzá egy feltételt a következőkkel: azonosító **AGIE_QN2**, szerep **rough**, huzalátmérő **0.25 mm** és előnézeti rés **0.005 mm**. Alkalmazza ezt a módosítást a felszerelt gépre. A posztprocesszor-választóban válassza az **Agie Wire EDM (AgieVision)** lehetőséget.
2. Adjon meg egy tengelyekkel párhuzamos, téglatest alakú előgyártmányt, amely felülnézetben legfeljebb 350 × 250 mm. Az előgyártmány vastagságának válasszon 15, 20, 40 vagy 80 mm-t. Az előgyártmánynak és a munkadarab-origónak együtt kell elférnie ebben a tartományban. Ellenőrizze az Agie Control vezérlőn a beállított munkadarab-nullpontot és a rendelkezésre álló tengelyutakat. A CamCraft elutasítja azokat a profilokat, amelyek X vagy Y mozgástartomány-korlátot adnak meg, mert az előnézete nem tudja ezzel a korláttal szemben ellenőrizni a vezérlőben lévő teljes pályát. Az első, el nem forgatott munkadarab-origót az előgyártmány tetejére helyezze. Ennek XY helyzete határozza meg a munka koordinátáit.
3. Használjon egyetlen modellezett munkadarabot, és hozzon létre egy **Wire Contour** kontúrműveletet. Ha ugyanazon az előgyártmányon kettő–kilenc bélyeg van, kövesse az alábbi **Megtartott bélyegek csoportosítása** részt. Matricanyílás esetén kövesse az alábbi **Matricanyílás kijelölése** részt. Ha egy lemezen két nyílás van, kövesse az alábbi **Két matricanyílás csoportosítása egy lemezen** részt. Bélyeg esetén jelölje ki a teljes bélyegmodellt. Olyan bélyeget használjon, amelynek oldalai egyenesek, falai függőlegesek, sík végei pedig az előgyártmány síkjaiban vannak. A ferde oldallapok támogatottak. Hagyjon legalább 0.4 mm előgyártmányt a névleges sokszög körül. A hegyesszögű sarkokhoz több előgyártmány kellhet: a posztprocesszor ellenőrzi a két eltolt oldalvonal metszéspontját és a huzal által az adott saroknál súrolt területet is. A CamCraft minden sarkot a kiválasztott előgyártmány-vastagsághoz mért nagyoló eltolással ellenőriz. Az előgyártmány szegélye tartalmazza a 0.125 mm-es huzalsugarat. Egyes visszaugró kontúrok támogatottak. Egy szűk belső sarok nem felel meg, ha a kiválasztott előgyártmány-vastagsághoz tartozó nagyoló eltolás a névleges csúcspontban 0.002 mm-nél többet hagy. A rövid szakaszok és az egymáshoz közeli oldallapok nem felelnek meg, ha a szomszédos nagyoló pályák találkozhatnak. A bélyegnek rendelkeznie kell egy olyan egyenes külső oldallappal, amelynél a bevezetés teljes egészében a hulladék oldalán maradhat. A további testeket, a kijelölt részprofilokat, a furatokat és a lépcsőket a program elutasítja. Válasszon 0.25 mm-es huzalt és az **AGIE_QN2** feltételt. Állítsa a munkasíkokat az előgyártmány tetejére és aljára, és adja meg, hogyan történik a bélyeg megtartása. A megtartás beállítása megerősíti, hogy a bélyeg a leválásakor meg van támasztva. Tartsa a huzalt függőlegesen. A kúpos vágás, a négytengelyes megmunkálás, a kiégetés, a külön megadott utánvágások, a tartófülek és a befogókészülék-modellek nem támogatottak.
4. Helyezze egy előfúrt, 2 mm-es huzalbefűző furat középpontját a hulladékrészbe. A teljes furatnak az előgyártmányon belül kell lennie. Biztosítson merőleges ráállást egy egyenes oldallap belső szakaszára legalább 3 mm-es bevezetéssel úgy, hogy a belépés mindkét oldalán legalább 3 mm egyenes oldallap legyen. Generálja a műveletet.
5. Nyissa meg a **Post** részt, válassza a **One program** lehetőséget, és hagyja az általános posztolási beállításokat az alapértékükön. A **Wire EDM technology** alatt állítsa a **Separation cut length (mm)** értékét **1.0** értékre. Zárt kontúr esetén a nulla érték meghatározatlanul hagyja a leválasztást, és megakadályozza a posztolást. Nyitott levágáshoz lásd az **Egyenes, nyitott levágás posztolása** részt. Ez a hossz az Agie Control vezérlő által generált leválasztó szakaszra vonatkozik. Ellenőrizze a helyzetét, az utánvágásokat és a kioldási sorrendet a vezérlő munka-előnézetében. Adja meg a szülőmappát és egy új **Job folder name** nevet, például: `PUNCH40`. Legfeljebb nyolc nagybetűt vagy számjegyet használjon, betűvel kezdve. A posztprocesszor az érvényesítés után a teljes könyvtárat teszi közzé. Ha meg akar tartani egy korábbi munkát, adjon az újnak eltérő nevet.

### Matricanyílás kijelölése

Használjon egy 20 mm vastag, megmaradó lemezt egy átmenő nyílással, sík véglapokkal és függőleges falakkal. Más lemezvastagságot a program elutasít: a vezérlő a matricaciklust csak 20 mm-nél ellenőrizte. A Wire Contour kontúrművelet **Geometry** lapján válassza az **Edges** lehetőséget, és a teljes perem kijelöléséhez kattintson duplán a nyílás felső peremének egyik élére, vagy jelölje ki egyenként a kapcsolódó éleit Ctrl+kattintással vagy Shift+kattintással. Állítsa a huzal oldalát **Die** értékre, és kapcsolja be a **Freed piece captured** beállítást, ha a felfogás megtartja a levált kieső darabot. A CamCraft összeveti a kijelölt peremet a lemez teljes magasságú nyílásával. A nem átmenő zsebet, a külső élt és a hiányos peremet a program elutasítja.

A szilárd test (STEP-modell) kerek sarkai ívként íródnak. A CamCraft minden ívet visszaolvas a modell rácshálójából, ahogy a Wire Contour is, és az ISO-objektum ugyanazokat a `G03` mondatokat tartalmazza, mint a nyílás műszaki rajza esetén. Ekkor érvényesek a **Matricanyílás egyenesekből és ívekből álló DXF-láncból** feltételei. Ha az íveket nem lehet kiírni, a CamCraft a fazettákat egyenes falakként használja, és az elutasítás azt is megmondja, miért nem íródtak ki az ívek.

Egyenes falakból álló nyílásnak konvexnek kell lennie. Matricánál a vezérlő az eltolást a nyílás belseje felé végzi, ezért a nyílás minden sarka a lemez belső sarka. Egy sarok nem felel meg, ha a 20 mm-es sor nagyoló eltolása (0.245 mm) a névleges csúcspontban 0.002 mm-nél többet hagy. A derékszögű sarok nem felel meg. A rácsháló fazettái, mint a példa fazettázott végein, megfelelnek, ha elég hosszúak ahhoz, hogy a nagyoló sarkaikat távol tartsák egymástól. Minden fal és az előgyártmány széle között hagyjon legalább 0.4 mm lemezt és előgyártmányt.

Helyezze a teljes, 2 mm-es huzalbefűző furatot a nyílás belsejébe. A CamCraft a legközelebbi olyan egyenes falnál lép be, amelynél a furattól legalább 3 mm a bevezetés, és a merőleges belépés mindkét oldalán legalább 3 mm egyenes fal van. A belépési pont minden más faltól legalább 0.4 mm-re marad. Az ISO objektum a névleges nyílást a belépéstől kezdve az óramutató járásával ellentétes irányban sorolja fel, a felfogás szkriptje pedig megadja a matrica oldalát (`c_die`).

### Két matricanyílás csoportosítása egy lemezen

Használjon egy megmaradó lemezt pontosan két átmenő nyílással, egyetlen felfogást, 20 mm-es előgyártmányt, és mindkét művelethez ugyanazt az **AGIE_QN2** huzalfeltételt. A lemeznek kell az egyetlen modellnek lennie, elhelyezett műszaki rajz nélkül. Hozzon létre egy-egy **Wire Contour** műveletet mindegyik nyíláshoz. Jelölje ki mindegyik nyílás felső peremét, adja meg a saját befűző furatát az adott nyíláson belül, és erősítse meg a kieső darabjának megtartását. Mindegyik nyílásnak meg kell felelnie a fenti **Matricanyílás kijelölése** rész szabályainak. A két vágási terület között hagyjon X vagy Y mentén egy szabad lemezsávot. Az egyes megmunkálások vágási területéhez tartozik a nyílás, annak befűző furata, a 3 mm-es bevezetés, a legtávolabbi nagyoló sarok és a 0.125 mm-es huzalsugár. Generálja mindkét műveletet, és posztoljon egy új munkamappába, amelynek neve legfeljebb hét karakter. A CamCraft elutasítja az egy csoportba tett bélyeget és matricát, a kétszer kijelölt nyílást, az eltérő számú nyílást tartalmazó lemezt és az AGIE_BERCO_RA035 feltételt.

Futtassa az eredeti, kétnyílásos példát a projekt gyökérmappájából.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

A `DUODI20` mappa két ISO fájlt, egy SBR és egy SBL fájlt tartalmaz. A bal oldali `CUT1` megmunkálás az X−35.5 Y0 pontban fűzi be a huzalt. A jobb oldali `CUT2` megmunkálás az X24.5 Y0 pontban fűzi be a huzalt. Mindkét megmunkálás megadja a matrica oldalát (`c_die`), és egyetlen, CCB030 jelű minőségre hivatkozik. Rendelje hozzá a TECCUT sort mindegyik megmunkáláshoz.

A vezérlő offline ellenőrzése során a TECCUT után mindegyik megmunkálásnál a **Matrijs** és a `CCB030[4]` jelent meg, a nyílásán belüli 0.245, 0.155, 0.140 és 0.134 mm-es eltolásokkal. A formai ellenőrzés nem jelzett hibát. A grafikus lefuttatás először mindkét nyílás fő fogását vágta ki, majd a két 1 mm-es leválasztást, ezután a `CUT1` három utánvágását és a `CUT2` három utánvágását. Egyetlen vágómozgás sem keresztezte a lemezt a nyílások között. Támassza meg mindkét kieső darabot, mielőtt a vezérlő bármelyik leválasztó szakaszt elvégzi. A munka futtatása előtt ellenőrizze a vezérlő előnézetében minden befelé irányuló eltolást és mindkét kieső darab kioldását.

<a id="qn2-offsets-by-stock-thickness"></a>

### QN2 eltolások az előgyártmány vastagsága szerint

Az Agie Control vezérlő ezeket a huzalközép-eltolásokat egy téglalap alakú tesztbélyeg egyenes külső oldallapjain számította ki. Minden méret milliméterben értendő. Az AgieVision munka névleges geometriát küld. Az egyes eltolásokat a vezérlőben tárolt technológia alkalmazza. A posztolás áttekintése megnevezi a kiválasztott vastagsághoz tartozó eltolásokat. Ellenőrizze őket a vezérlőn a GRAFICHECK és a FORMALCHECK előtt.

| Előgyártmány vastagsága | Nagyolás | Utánvágás 1 | Utánvágás 2 | Utánvágás 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

A szabad hely ellenőrzése a nagyoló eltolás és a huzalsugár összegét felfelé kerekíti a következő tized milliméterre. Ennél a négy vastagságnál ez egyenes oldallapon 0.4 mm-t ad. Hegyes saroknál a posztprocesszor külön ellenőrzi az adott vastagsághoz tartozó gérpontot. Más vastagságokat a program elutasít. Ezekhez saját, a vezérlőn végzett mérések szükségesek.

### Ra 0.35 µm kérése egy 20 mm-es bélyeghez

Egyetlen zárt sokszög alakú, 20 mm-es hidegalakító szerszámacélból készülő bélyeghez a CCB030 helyett kérheti a **CCB035** jelű minőséget is. Vegyen fel egy felszerelt gépállapotot **AGIE_BERCO_RA035** azonosítóval, **rough** szereppel, **0.25 mm** huzalátmérővel és **0.005 mm** előnézeti réssel. A Wire Contour kontúrművelet állapotmezőjében válassza az **AGIE_BERCO_RA035** elemet. A projektfájl megőrzi a kiválasztást. A feladat **Ra 0.35**, **Te 1.50** és **Tkm 1.00** értéket kér, bekapcsolt sebesség opcióval (a vezérlőn **Snelheid**) és a másik két opció letiltásával. A feladat nem élesít technológiát: importálás után a munkánál **CCB035[0]** látható. A feladat összes többi fájlja ugyanaz, mint CCB030 esetén.

Az offline vezérlőn ennél a kérésnél a TECCUT fejlécében **TYPE:VS** látható, és a TECCUT előre kiválasztja az Ra 0.35 technológiát: **`estbca25nsn060b035020`**. A technológiát ez alapján a név alapján azonosítsa. A TECCUT első oszlopában álló szám egy egyezési távolság, amely a kéréssel együtt változik; nem sorszám. Ha ezt a technológiát rendeli hozzá, a munka **5 fogás** (a fő fogás és négy simító fogás) a következő eltolásokkal: **0.234, 0.189, 0.154, 0.139 és 0.129 mm**. Az utolsó simító fogás a fő fogás irányában halad, és a kontúr oldallapján végződik. Ha a fejléc, az előre kiválasztott technológia, a fogások száma vagy az eltolások eltérnek, álljon le, és ne vágjon. Az Ra a kért érték; a felületet csak egy ténylegesen elvégzett fogás után lehet megmérni.

A CamCraft elutasítja az AGIE_BERCO_RA035 elemet más előgyártmány-vastagságokhoz, matricanyíláshoz, nyitott levágáshoz, bélyegcsoporthoz, valamint DXF körhöz vagy versenypálya alakhoz. Nem ír ki fájlt. Ezekhez a feladatokhoz az AGIE_QN2 elemet használja.

Futtassa a `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` parancsot egy új `FINE20` könyvtárba.

### Cobra Cut D 0.25 mm kérése egyetlen 40 mm-es bélyeghez

Egyetlen zárt sokszög alakú, 40 mm-es hidegalakító szerszámacélból készülő bélyeghez használhat Cobra Cut D 0.25 mm huzalt. Vegyen fel egy felszerelt gépállapotot **rough** szereppel, **0.25 mm** huzalátmérővel és **0.005 mm** előnézeti réssel, majd válassza ki a Wire Contour (kontúr) állapotmezőjében. Minden állapot a saját minőségnevét kéri:

| Állapot | Minőség | Kérés | Fogások | Eltolások mm-ben |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, három opció letiltva | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, három opció letiltva | 3 | 0.245, 0.165, 0.140 |

A darab és a munka egyaránt a **Cobra Cut D 0.25** huzalt állítja be. A feladat megtartja az 1 mm-es leválasztást. A CamCraft a nagyoló biztonságitávolság-ellenőrzésekhez a minőség első eltolását használja. Az eltolások két szintetikus offline feladatból származnak. Ezek mozgásértékek; a felületet csak egy valódi alkatrészen lehet megmérni. A TECCUT hozzárendelése előtt ellenőrizze, hogy a vezérlő a Cobra Cut D 0.25 huzalt, a kért minőséget és a fogások számát mutatja-e. Ha valamelyik eltér, álljon le, és ne vágjon.

A CamCraft elutasítja az AGIE_COBRA_RA030 és az AGIE_COBRA_RA070 elemet más előgyártmány-vastagságokhoz, matricanyíláshoz, nyitott levágáshoz, bélyegcsoporthoz, valamint DXF körhöz vagy versenypálya alakhoz. Nem ír ki fájlt.

## Próbálja ki a szintetikus bélyeget

A projekt gyökérkönyvtárából futtassa a mellékelt szkriptet a CamCraft asztali CLI helyi buildjével.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

A szkript importál egy eredeti, 40 × 20 × 20 mm-es téglalap alakú bélyeget, elhelyezi egy 80 × 60 × 20 mm-es előgyártmányban, és a befűzési pontot az X−30 Y0 helyre állítja. A posztprocesszor-hívása a leválasztó fogást a következővel választja ki: `options: {separationLengthMm: 1.0}`. A feladatban az előgyártmány teteje Z0. A `PUNCH40` könyvtár tartalmazza a névleges kontúrt a `PUNCH40.ISO` fájlban, annak importhivatkozását a `PUNCH40.SBR` fájlban, valamint a darabot, a kezdőpontot és a kért minőséget a `PUNCH40.SBL` fájlban. A már létező célhelyeket a program elutasítja. Másik feladat készítéséhez módosítsa a szkript kimeneti nevét.

Ferde belépéshez futtassa a `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` parancsot egy új `POLY20` célhellyel. Ennek az ötszög alakú bélyegnek 3:4 lejtésű belépő oldallapja van. Az X−20.5 Y6 helyen lévő befűzőfuratból a huzal ennek az oldallapnak a közepére merőlegesen közelíti meg az X−12.5 Y0 pontot.

7:10 lejtésű belépő oldallaphoz futtassa a `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` parancsot. A `SLOPE20` feladat a fúrt furatot az X−20.5 Y6 helyen tartja. A merőleges belépése öt tizedesjegyű ISO-koordináták közé esik. A CamCraft a belépést legfeljebb 0.00001 mm-rel elmozdíthatja a hulladék felé úgy, hogy közben megmarad a rávezetés, a leválasztáshoz szükséges hely és a nagyoló fogás biztonsági távolsága. Mindkét feladat nulla szikraforgácsolási lépéssel nyílik meg, ugyanúgy, mint a téglalap alakú feladat.

20 mm széles, 1 mm mély, visszaugró horonyhoz futtassa a `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` parancsot. A `NOTCH20` feladat az X−30 Y0 helyen lévő furatból az X−20 Y0 pontban lép be. A horony névleges csúcsa az X0 Y9 helyen van. A feladat nulla szikraforgácsolási lépéssel nyílik meg, ugyanúgy, mint a többi feladat.

Matricanyíláshoz futtassa a `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` parancsot. A szkript egy 70 × 70 × 20 mm-es előgyártmányban lévő, 60 × 60 × 20 mm-es lemez teljes felső peremét választja ki. A 38 oldalú nyílásnak egyenes falai vannak az X±12.5 helyen, és sokszöggel közelített félkör alakú végei. A `DIE20` feladat az X−5.5 Y0 helyen lévő furatból az X−12.5 Y0 pontban lép be a falba. Nulla szikraforgácsolási lépéssel nyílik meg. A felfogás szkriptje a bélyeg felfogása a matricaoldallal.

## Megtartott bélyegek csoportosítása

Használjon egyetlen felfogást 20 mm-es előgyártmánnyal és kettő–kilenc teljes, modellezett bélyeggel. Minden bélyeghez hozzon létre egy **Wire Contour** műveletet. Válassza ki a bélyeg modelljét, a **Punch** huzaloldalt, valamint mindegyikhez ugyanazt a huzalszerszámot és az **AGIE_QN2** állapotot. Minden műveletnek adjon saját befűzőfuratot, és a rögzítést minden bélyegnél külön hagyja jóvá. Minden modell pontosan egy művelet bélyege legyen. A program elutasít minden további modellt, elhelyezett műszaki rajzot, matricanyílást, nyitott levágást vagy tizedik műveletet.

Bármely két bélyeg teljes vágási területe között X vagy Y mentén hagyjon szabad sávot, azon két bélyeg között is, amelyek a programban nem szomszédosak. Minden bélyeg területe magában foglalja a testet, a befűzőfuratot, a 3 mm-es rávezetést, a 20 mm-es sor legtávolabbi nagyoló sarkát és a 0.125 mm-es huzalsugarat. A CamCraft elutasítja a feladatot, ha két terület nem különül el, és az üzenet megnevezi a két munkát. Ez az ellenőrzés elutasíthat néhány biztonságos, egymásba ágyazott vagy átlós elrendezést is.

Válasszon új, legfeljebb hét betűből és számjegyből álló feladatnevet. A posztprocesszor minden ISO-objektumhoz egy számjegyet fűz a névhez, például `PAIR201.ISO` és `PAIR202.ISO`. Az egyetlen SBR felsorolja az összes ISO-objektumot, az egyetlen SBL pedig egy csoportot tartalmaz a `CUT1`, `CUT2` és további munkákkal, a program sorrendjében. Minden munka az előgyártmány origóját és az egyetlen kért minőséget használja. Minden munka nulla szikraforgácsolási lépéssel nyílik meg. Minden munkához rendeljen TECCUT bejegyzést. A vezérlő előnézetében ellenőrizze a profil- és leválasztási sorrendet, valamint minden munka befűzőfuratát. A vezérlő az összes bélyeg profilfogásait befejezheti, mielőtt elkezdi a leválasztó fogásaikat.

Futtassa az eredeti példát a tároló gyökérkönyvtárából:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

A bal oldali téglalap alakú bélyeg az X-30 Y0 pontban indul. A jobb oldali ötoldalú bélyeg az X1 Y0 pontban indul. A `PAIR20` könyvtár mind a négy fájlját együtt másolja.

A hárombélyeges példa egy öt fájlból álló `TRIO20` feladatot ír ki. A rácsos példa kilenc téglalap alakú bélyeget helyez el 32 mm-es osztással egy 120 × 100 × 20 mm-es előgyártmányon, és tizenegy fájlt ír a `NINE20` könyvtárba. Minden bélyeg a középpontjától 13 mm-re balra indul.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Egyenes, nyitott levágás posztolása

Használjon 20 mm-es hidegalakító szerszámacélt, Berco Cut 0.25 mm huzalt és AGIE_QN2 állapotot. A megmaradó testet egyetlen, teljes magasságú hasábként modellezze. Válassza ki azt az X vagy Y tengellyel párhuzamos egyenes falélt, amely a téglalap alakú előgyártmány szemközti oldallapjaiig ér. A **Geometry** részben válassza a **Left** vagy a **Right** lehetőséget úgy, hogy a vágási rés a kiválasztott lánc bejárási irányában a hulladék oldalon legyen. Törölje a **Start hole stated** jelölést. Az AgieVision posztprocesszor a névleges fogás mindkét végét 4 mm-rel meghosszabbítja az anyagon kívülre. Mindkét végen külön merőleges megközelítést használ.

A keletkező mindkét darabot egymástól függetlenül rögzítse. A leszorítók ne érjenek a teljes huzalpályába, a 4 mm-es végszakaszokba és a két 3 mm-es megközelítésbe. A nagyoló fogás a három további simító fogás előtt leválasztja a levágott darabot. Ha csak elkapó van, a levágott darab el tud mozdulni. Az előgyártmányt a beépített X és Y löket felezőpontjaira központosítsa. A **Passes** részben hagyja jóvá a **Both pieces clamped through all passes** és a **Stock centered in installed XY travel** pontot. A posztprocesszor az anyagon kívüli végszakaszokat, a megközelítési pontokat, a munkadarab origóját és a huzal befoglaló tartományát a központosított 350 × 250 mm-es mozgástartományhoz képest ellenőrzi. A 20 mm-es sor nagyoló eltolását (0.245 mm) és a 0.125 mm-es huzalsugarat használja. Legfeljebb 3.6 mm-es kifutási biztonsági távolságot használjon.

Válassza az **Agie Wire EDM (AgieVision)** elemet, állítsa a **Separation cut length (mm)** értékét nullára, és válasszon új kimeneti könyvtárat. A vezérlő az egymást követő fogásokban váltakozó irányban halad végig az alkatrészen. A TECCUT után a 20 mm-es sor négy fogása 0.245, 0.155, 0.140 és 0.134 mm-rel van eltolva a hulladék felé. Megmunkálás előtt vizsgálja át a formai ellenőrzést és a kirajzolt négy forgácsoló fogást.

Futtassa a két eredeti példa bármelyikét a tároló gyökérkönyvtárából:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

A példák egy szintetikus, 80 × 60 × 20 mm-es előgyártmány szemközti oldalait választják ki. Mindegyik egy AgieVision feladatot ír ki `LOWER20` vagy `UPPER20` néven. Mindegyik feladat nulla szikraforgácsolási lépéssel és leválasztó fogás nélkül nyílik meg. A bal oldali feladat oldala `c_left`, a jobb oldalié `c_right`. A `stp1` belépési pont és a `stp2` kilépési pont 4 mm-rel az előgyártmány szemközti oldallapjain túl, a vonaltól pedig 3 mm-re a hulladék oldalon van. A formai ellenőrzés előtt a vezérlőn rendelje hozzá a megfelelő TECCUT sort.

## Bélyeg DXF körből vagy versenypálya alakból

Hozzon létre 20 mm vastag hasáb alakú előgyártmányt, importáljon egy DXF-profilt, és helyezze az előgyártmány tetejére. Hozzon létre egy függőleges, leeső darabot megfogó (captured) **Wire Contour** bélyegműveletet. A **Geometry** lapon jelölje ki a bélyeg körvonalának zárt láncát. A lánc egyetlen DXF `CIRCLE` elem, vagy két egyenesből és két érintő, azonos sugarú, félkör alakú `ARC` elemből álló stadion alakzat legyen. Az egyenes oldalak legalább 6 mm hosszúak legyenek. A műszaki rajz többi geometriájának a fogástól távol kell maradnia.

A generátor és a huzaltörvények olyan sokszöget használnak, amely minden valódi ívet 0.000025 mm-en belül körülzár. Az AgieVision ISO objektum a névleges íveket tartalmazza: `G03` mondatokat, amelyekben az ívek pontos középpontja inkrementális `I` és `J` értékként szerepel. A vezérlő a saját huzaleltolását alkalmazza. A felfogás szkriptje azonos a modellezett bélyegével.

Az AgieVision feladatra a következő korlátozások érvényesek:

- A stadion alakzat egyenes oldalai az X vagy az Y tengellyel párhuzamosak. A befűzőfuratot egy egyenes oldalon kívül, attól legalább 3 mm-re helyezze el úgy, hogy a merőleges belépés mindkét oldalán legalább 3 mm maradjon abból az oldalból.
- A kör sugara 6 és 15 mm között van. A befűzőfuratot vízszintes vagy függőleges sugáron, a körön kívül, attól legalább 3 mm-re helyezze el. Az ISO objektum a körnek ebben a pontjában kezdődik, és két félkörből áll. A vezérlő az 1 mm-es leválasztást a kör mentén alkalmazza.
- A középpontoknak, a sugárnak és az ívek végpontjainak az öt tizedesjegyű ISO rácson kell lenniük.
- Az előgyártmánynak minden ív szélső pontján túl legalább 0.4 mm-rel tovább kell érnie, és a teljes furatnak az előgyártmányon belül kell lennie. A műszaki rajz többi részének ezen a területen kívül kell maradnia.

Az íveket tartalmazó matricanyílásokat, az egyéb előgyártmány-magasságokat és a csoportokat a program elutasítja. Futtassa az eredeti példákat a tároló gyökérkönyvtárából, mindegyiket új célhellyel:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

A `RACE20` feladatban egy R10 sugarú, eltolt és 90 fokkal elforgatott stadion alakzat van, amelynek végíveinek középpontjai az X−6 Y1 és az X10 Y1 pontban vannak. A `CIRCLE20` feladatban egy R10 sugarú kör van, a furat az X−17 Y0 pontban. A `NORTH15` feladatban egy R15 sugarú kör van, a furat az X0 Y22 pontban.

## Bélyeg érintő egyenesekből és ívekből álló konvex DXF-hurokból

A `LINE` és `ARC` elemekből álló zárt DXF-lánc, amely nem kör és nem stadion alakzat, szintén lehet bélyeg. A láncot ugyanúgy jelölje ki, mint a stadion alakzatnál. A következő feltételek érvényesek:

- Minden csatlakozásnak érintőlegesnek, a huroknak pedig konvexnek kell lennie: minden ív az óramutató járásával ellentétesen fordul a bélyeg körül, legfeljebb 180 fokkal. Az ívek sugara eltérő lehet, 0.5 és 20 mm között.
- A huroknak legalább egy egyenes oldala van, és legfeljebb 128 szakaszból áll.
- Legalább egy egyenes oldal párhuzamos az X vagy az Y tengellyel. A befűzőfuratot ezen az oldalon kívül, attól legalább 3 mm-re helyezze el úgy, hogy a merőleges belépés mindkét oldalán legalább 3 mm maradjon abból az oldalból. A többi oldal lehet ferde.
- Minden csatlakozásnak és ívközéppontnak az öt tizedesjegyű ISO rácson kell lennie. A posztprocesszor rácsegységekben ellenőrzi a sugár pontos négyzetét minden ív mindkét végén, valamint az érintő irányát minden csatlakozásnál.
- Az előgyártmánynak a hurok minden szélső pontján túl legalább 0.4 mm-rel tovább kell érnie, és a teljes furatnak az előgyártmányon belül kell lennie. A műszaki rajz többi részének ezen a területen kívül kell maradnia.

A generátor és a huzaltörvények legfeljebb 2,048 (kétezer-negyvennyolc) csúcsú sokszöget használnak, amely minden valódi ívet 0.000025 mm-en belül körülzár. Az AgieVision ISO objektum megtart minden névleges végpontot és ívközéppontot. A vezérlő a saját huzaleltolását alkalmazza minden ívre és minden egyenesre.

Futtassa az eredeti példákat a tároló gyökérkönyvtárából, mindegyiket új célhellyel:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

A `ROUND20` feladatban négy sarokív van, váltakozva 6 és 4 mm sugárral, a furat pedig az X0 Y−21 pontban. A `THREEARC` feladatban három R5 sugarú ív van, amelyek körülbelül 143.13, 126.87 és 90 fokot fognak át, továbbá egy ferde egyenes oldal, a furat pedig az X12 Y−12 pontban.

## Matricanyílás egyenesekből és ívekből álló DXF-láncból

A `LINE` és `ARC` elemekből álló zárt DXF-lánc egy 20 mm-es lemez egyetlen matricanyílása lehet. A nyílás lehet visszaugró alakú: a lemez egyes részei benyúlhatnak a nyílásba. A huzal oldalát állítsa **Die** értékre, a láncot ugyanúgy jelölje ki, mint a bélyegnél, a befűzőfuratot helyezze a nyíláson belülre, és kapcsolja be a **Freed piece captured** beállítást. A következő feltételek érvényesek:

- Minden ív érintőlegesen csatlakozik a szomszédaihoz. Éles sarokban csak két egyenes fal találkozhat.
- Az olyan éles sarok, ahol a lemez benyúlik a nyílásba, megengedett: a vezérlő körbefordítja körülötte a huzalt. A lemez éles belső sarka nem megfelelő, ha a nagyoló eltolás (0.245 mm) a csúcspontban 0.002 mm-nél többet hagy vissza. Ott alkalmazzon lekerekítést.
- Az óramutató járásával ellentétes bejárású nyílásban az óramutató járásával ellentétesen forduló ív (a lemez belső lekerekítése) sugarának nagyobbnak kell lennie a nagyoló eltolásnál, 0.245 mm-nél. A vezérlő nem utasítja el a kisebb ívet: minden olyan fogásból kihagyja azt az ívet, amelynek az eltolása nagyobb, és éles sarkot vág. A CamCraft elutasítja az ilyen ívet. Minden ív sugara 0.5 és 20 mm között van.
- A nem szomszédos falak közötti távolság nagyobb, mint két nagyoló eltolás és a leghosszabb nagyolási sarok együtt, ez körülbelül 1–1.2 mm.
- Legalább egy egyenes fal párhuzamos az X vagy az Y tengellyel. A furatot a nyíláson belül, ettől a faltól legalább 3 mm-re helyezze el úgy, hogy a merőleges belépés mindkét oldalán legalább 3 mm maradjon a falból. A teljes 2 mm-es furat minden faltól több mint 1 mm-re van, az egyenes rávezetés pedig minden más faltól több mint 0.4 mm-re marad. A CamCraft a legközelebbi ilyen falnál lép be.
- Minden csatlakozásnak és ívközéppontnak az öt tizedesjegyű ISO rácson kell lennie, és minden ív két végén a sugarak négyzetének egyenlőnek kell lennie. A vezérlő elmozdítja annak az ívnek a középpontját, amelynek sugarai kissé eltérnek, és nem rajzol pályát, ha jobban eltérnek.
- Hagyjon legalább 0.4 mm lemezanyagot a nyílás minden fala és ívének szélső pontja, valamint az előgyártmány széle között. A műszaki rajz egyéb geometriája nem érintheti a nyílást, és nem nyúlhat bele.

Az ISO objektum a névleges nyílást a belépéstől az óramutató járásával ellentétesen sorolja fel `G01`, `G02` és `G03` mondatokkal és inkrementális `I`/`J` középpontokkal. A felfogás szkriptje a matrica felfogásáé (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

A `REENT20` feladatban R2 sugarú sarkok, a jobb oldali falon egy két éles csúcsú fog, a felső falon egy R4 sugarú lekerekített végű nyelv és az X0 Y−7 pontban lévő furat szerepel. A vezérlőszoftver egy offline példányán a feladat nulla lépéssel importálódott, megkapta a 20 mm-hez tartozó TECCUT sort, és átment a FORMALCHECK ellenőrzésen. Az ábrán a nyíláson belüli nagyoló fogás, minden lekerekítésnél egy koncentrikus ív, minden fogcsúcsnál egy íves fordulás és a belépés előtti 1 mm-es leválasztás látszott.

## A feladat megnyitása az Agie vezérlőben

A feladat könyvtárának összes fájlját tartsa együtt. A bélyegcsoportban minden munkához egy ISO objektum tartozik: mindegyiket importálja. A vezérlő fájlkezelőjében nyissa meg az **Imp/exp** elemet, és importálja az ISO objektumot az **ISO Sys** helyre. Ezután importálja az SBL fájlt az **SBL Sys** helyre úgy, hogy a hozzá tartozó SBR az SBL mellett maradjon. A munkadarablistában válassza a **New workpiece → Script Files** menüpontot, jelölje ki az importált SBL fájlt, és erősítse meg az **OK** gombbal.

Jelölje ki az újonnan létrehozott darabot. Ismételt importálás után egy korábbi darab megtarthatja a megmunkálási lépéseit. Vesse össze az új munka ISO geometriáját és befűzőfuratát a felfogással. Ellenőrizze, hogy az új munkánál **[0]** látható-e. Ezen a ponton a **FORMALCHECK** meghatározatlan technológiát kell, hogy jelezzen.

1. Az új munkán nyissa meg a **Work Details** elemet. Ellenőrizze a **0001** acélt, a **Berco Cut 0.25** huzalt, az Ön által választott előgyártmány-magasságot (bélyegnél **15**, **20**, **40** vagy **80 mm**, matricánál **20 mm**) és a ténylegesen érvényes megmunkálási minőséget. A **CCB030** kért értékei: **Ra 0.30**, **Te 1.50** és **Tkm 1.00**, három opció kikapcsolva. A **CCB035** esetén a kért Ra **0.35**, és a sebességopció be van kapcsolva. Ellenőrizze a vezérlő által megjelenített két opciót. A vezérlőben tárolt, azonos nevű minőség eltérő értékeket tartalmazhat.
2. Ha bármelyik látható érték eltér, ezen a munkán a **Quality → Define** paranccsal válassza ki a kért értékeket. A folytatás előtt ellenőrizze és hagyja jóvá a ténylegesen érvényes beállításokat.
3. Nyissa meg a **Technology** elemet, válassza a **TECCUT** elemet, és a megfelelő sornál válassza az **Assign** parancsot. Vizsgálja meg a létrehozott lépéseket. A nagyoló és az utánvágási eltolásoknak ebben a sorrendben meg kell egyezniük a [QN2-eltolások az előgyártmány vastagsága szerint](#qn2-offsets-by-stock-thickness) táblázatban a kiválasztott előgyártmány-vastagsághoz tartozó sorral. A posztprocesszor ellenőrző jelentése ugyanezt a négy eltolást nevezi meg. A **CCB035** esetén ehelyett a technológia nevét és az öt eltolást a **Ra 0.35 µm kérése egy 20 mm-es bélyeghez** rész alapján ellenőrizze. A vágólap és a nyitott darabolóvágás mindig 20 mm vastag, ezért ezek a 20 mm-es sort használják. A 20 mm-es előgyártmánynál az eltolások: **0.245, 0.155, 0.140 és 0.134 mm**.
4. Futtassa a **FORMALCHECK** ellenőrzést. Vizsgálja át a hibákat és a figyelmeztetéseket. Mentse a darabot, és futtassa a **GRAFICHECK** ellenőrzést. Ellenőrizze a gépen beállított XY bázist és mozgástartományt, a furatból induló ráállást és a korrekciót: bélyegnél kívül, matricanyílásnál belül. Ellenőrizze az 1 mm-es leválasztó szakaszt, a simítási sorrendet és az alátámasztást a bélyeg vagy a hulladékdarab leválásához. A CamCraft nem ír elő kézi megállást a darabot leválasztó fogás előtt.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=hu&commit=485ba2026fa8702e87091060be95f53cab10e857) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=hu&commit=485ba2026fa8702e87091060be95f53cab10e857).
