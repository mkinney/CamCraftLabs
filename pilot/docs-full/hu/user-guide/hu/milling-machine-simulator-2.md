> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Tesztelés a Milling Machine Simulator 2 marásszimulátorban

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A Milling Machine Simulator 2 marásszimulátor játékban van egy "Five-axis CNC mill" (öttengelyes CNC marógép): egy vízszintes marógép a Grob G550 elrendezésében. A CamCraft tartalmaz hozzá gépfájlt, és a programjait a Fanuc posztprocesszorral készíti el. Ez az útmutató leírja, hogyan posztprocesszáljon egy programot, hogyan futtassa először a játékban, és mit ellenőrizzen. A munkát a #7522 számú issue követi. Ott írja meg, mit tapasztal.

A CamCraftot még nem futtatták a játékkal. Minden programot teszteletlennek tekintsen, amíg le nem futtatta az alábbi üresjárati tesztkészletet.

## A gép

- **Gépfájl:** `Horizontal 5-axis A/B (G550-style, MMS2)` a gépkönyvtárban (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Tengelyek:** az orsó vízszintes, Z irányú. X vízszintes, Y felfelé mutat. A gépasztal egy billenőkaron ül (A, X körül, -45-től +225 deg-ig). A forgótengelyes asztal (B) a karon helyezkedik el, és vég nélkül körbeforog.
- **A0 B0 helyzetben a gépasztal felfelé néz.** B ekkor a függőleges egyenes (Y) körül forog. A90-nél a gépasztal lapja az orsó felé néz.
- **Mozgástartományok:** X 510, Y 825, Z 1350 mm (a játék által mutatott számok).
- **Vezérlő:** Fanuc stílusú G-kód 5 tengelyes szerszámközéppont-vezérléssel (`G43.4`). A program a szerszámcsúcsot a nullponteltolásban adja meg, a vezérlő pedig úgy forgatja az A és B tengelyt, és úgy mozgatja az X, Y és Z tengelyt, hogy a csúcs a pályán maradjon. A játék a nullponteltolást A0 B0 helyzetben állítja be.

A nem ismert értékek a gépfájlban EXAMPLE jelölést kaptak, vagy nincsenek megadva (lásd „Nyitott kérdések”).

## A munka beállítása a CamCraftban

1. **Gép:** a felfogáshoz válassza ezt: `Horizontal 5-axis A/B (G550-style, MMS2)`. A posztprocesszora `Fanuc`.
2. **Posztopció:** a Fanuc posztprocesszor opcióinál ("Behavior" csoport) állítsa a **Tool offset words** beállítást **Mounted tool** értékre. A játék az orsóban lévő szerszám hosszát és sugarát veszi figyelembe, ezért a posztprocesszor ekkor a `G43`, `G43.4` és `G41`/`G42` kódot `H` szó és `D` szó nélkül írja ki. Ezzel az opcióval a posztprocesszor elutasítja a kopáskorrekciót: a játék a teljes szerszámsugarat alkalmazza. Parancssorból: `--option toolOffsetWords=mounted`.
3. **Nullponteltolás (MKR):** a program X, Y és Z tengelyének meg kell egyeznie a játék A0 B0 helyzetbeli X, Y és Z tengelyével. Forgassa el a felfogás MKR-jét úgy, hogy:
   - az MKR X tengelye a gép X tengelye mentén fusson (balról jobbra, ha a gépasztallal szemben áll);
   - az MKR Y tengelye felfelé, a gépasztal lapjából kifelé mutasson (felfelé mutató Z tengellyel modellezett alkatrésznél az MKR Y a modell +Z iránya);
   - az MKR Z tengelye az alkatrésztől az orsó felé mutasson (vízszintesen).

   Posztolás előtt ellenőrizze az MKR tengelyhármasát a nézetablakban. Az alkatrész felső lapja ekkor A90-nél érhető el. Egy A0 B0 helyzetű 3 tengelyes művelet az alkatrésznek az orsó felé néző lapján vesz fogást.
4. **Origó:** ahol lehet, az MKR origóját a B tengelyre (a forgótengelyes asztal középpontjára) tegye, például az előgyártmány felső lapjának közepére. A CamCraft saját indexelés-ellenőrzése azt feltételezi, hogy az A és a B egyenes átmegy az origón. A `G43.4` kimenet nem függ ettől: a játék a csúcsot az Ön által beállított nullponteltoláshoz képest tartja.

## Poszt

Posztoljon a szokásos módon, és mentse a programot `.nc` fájlként. A program:

- `%` jellel és egy `O` számmal kezdődik, és kiírja a `G21` kódot (mm);
- az első döntött mozgás előtt bekapcsolja a `G43.4` funkciót, és az A és B értéket a `G00`/`G01` mondatokban írja ki; az előtolás mm/min egységben értendő (`G94`);
- a gép A és B szögeit írja ki (a pozitív A a gépasztal lapját az orsó felé fordítja, lásd „Nyitott kérdések”);
- engedi, hogy B 360 deg fölé menjen: B a legutóbbi szögtől a legrövidebb úton halad, így a B 180-on áthaladó menet 190-re megy tovább, nem vissza -170-re;
- a műveletek között a `G91 G28 Z0` kóddal felemeli a Z tengelyt, és visszaforgatja az A és B tengelyt a nullapontra. Ha B ekkor 270-en vagy 360-on áll, a felemelt Z helyzetben ennyit fordul vissza.

A CamCraft a következőket nem posztolja, és az üzenetben megnevezi őket:

- a -45..225 deg tartományon kívüli A érték;
- olyan fogás, amely az A vagy a B tengelyt jóval nagyobb mértékben forgatná el, mint amennyit a szerszámtengelye változik. Ez A90 közelében történik, ahol B-nek nincs jelentése: ha egy pálya úgy halad át a gépasztal középvonala fölött, hogy a szerszám annak mentén áll, B-nek ott fél fordulatot kell tennie. Ossza fel a pályát, vagy döntse el a szerszámot a függőlegestől;
- döntött helyzetű fix ciklus (`G81`-`G89` a `G43.4` alatt).

## Betöltés a játékban

Másolja a `.nc` fájlt abba a mappába, ahonnan a játék a programjait beolvassa, és nyissa meg az öttengelyes marógépen. A játék a képernyőjén megjeleníti a mondatokat.

## Az első biztonságos teszt: az üresjárati tesztkészlet

Először a `docs/tester-kits/horizontal-ab-5axis-mms2/` mappában lévő programokat használja. Ezek a csúcsot legalább 10 mm távolságra tartják egy 100 mm élhosszúságú kockától, és soha nem vesznek fogást. Az egyes programok működését a mappa README fájljában olvashatja el.

1. Tegyen egy 100 mm élhosszúságú kockát a gépasztalra, a B tengelyre központosítva. Legfeljebb 10 mm átmérőjű és 80 mm hosszú szerszámot használjon.
2. A0 B0 helyzetben állítsa a G54-et a kocka felső lapjának közepére. **Az első futtatáshoz a G54 Y értékét a lapnál 100 mm-rel magasabbra állítsa.** Ekkor minden 100 mm-rel a kocka fölött fut.
3. Futtassa a `indexed_faces.nc` programot **mondatonkénti üzemmódban**, **lecsökkentett előtolás- és gyorsmenet-override** mellett, ha a játékban vannak ilyenek. Minden mondatot figyeljen meg, mielőtt a következőt elindítja.
4. Ha az első futtatás rendben van, állítsa vissza a G54 Y értékét a lapra, és futtassa újra. Ezután futtassa ugyanígy a `tcp_cone.nc` programot.

## Mit kell ellenőrizni

- **A program betöltődik.** Jelezze nekünk, ha a játék elutasítja a `%` jelet, az `O0001` sort, a `G43 Z200.` utasítást `H` nélkül, vagy bármely más mondatot. Adja meg a sort.
- **+A irány.** Az első `A90.` mondatnál a gépasztal lapjának az orsó felé kell fordulnia. Ha elfordul tőle, álljon meg: a gépfájlban az A előjele a játékhoz nem megfelelő.
- **+B irány.** A `indexed_faces.nc` programban a `B90.` mondat a kockának azt a lapját hozza az orsóhoz, amely (A0 B0 helyzetben) a +X oldalon volt. Ha a -X oldali lap jön, a B előjele hibás.
- **Szerszámközéppont-vezérlés.** A `tcp_cone.nc` programban a csúcsnak egy pontban kell maradnia, miközben A és B forog. A `indexed_faces.nc` programban a felső lap fölött leírt négy négyzetnek (B0, B90, B180, B-90) a kocka ugyanazon helyére kell esnie.
- **B továbbhalad.** B az oldallapoknál 270-ig, a kúpnál 360-ig emelkedik. 180-nál nem fordulhat vissza.
- **Nincs ütközés.** A CamCraft a szerszámtestet csak a kockával szemben ellenőrizte. Nem ismeri a billenőkar, a gépasztal és az orsóház alakját. Figyelje őket, amikor A -45 felé és 90 felé billen.

## Amit a CamCraft itt nem ellenőriz

- A `camcraft-sim` nem tudja beolvasni az A és B szavakat tartalmazó programokat, ezért az előgyártmány-szimuláció nem fut le rajtuk. A tesztkészlet tesztjei a saját modelljükkel ellenőrzik a szerszámtestet a kockával szemben.
- A CamCraft gépellenőrzése az A tengely mozgástartományát, az egyes mozgások csuklóágát (a forgótengelyek szögeinek megoldási ágát), valamint az X, Y és Z értéket a program megadása szerint vizsgálja (a csúcsot a nullponteltolásban). A szánok `G43.4` alatti helyzetét nem vizsgálja: a játék számítja át a csúcsot szánhelyzetekre, és a CamCraft nem tudja, hol vannak a forgótengelyek középpontjai. Az ellenőrzésen átment program a játékban még elérheti egy szán végállását.

## Nyitott kérdések

Ezekre itt válaszoljon: #7522. Minden válasz módosítja a gépfájlt, és némelyik a programot is.

1. Hol van az A tengely egyenese a gépi nullaponthoz képest, és hol van a B asztal középpontja? Milyen magasan van a gépasztal teteje a B középpont fölött?
2. Merre fordul a gépasztal +A és +B esetén?
3. Mekkorák az X, Y, Z (mm/min), valamint az A és B (deg/min) gyorsmenet-sebességei és legnagyobb előtolásai?
4. Hol történik a szerszámcsere? Hol van a gépi Z0: a gépasztaltól távoli visszahúzási helyzet az?
5. Elutasítja vagy figyelmen kívül hagyja-e a játék a `H` szót a `G43`/`G43.4` mellett, és a `D` szót a `G41`/`G42` mellett?
6. A B kijelzése 360 deg-nál átfordul, vagy többfordulatos értéket tart meg (például 720)?
7. Mekkora a legnagyobb orsófordulatszám, és hány szerszámhely van?
8. Elfogadja-e a játék a program elején a `%` jelet és az `O` számot tartalmazó sort?

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28hu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28hu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
