+++
title = "Posztprocesszor API"
description = "A .cps manifeszt, a hookok, a rekordok, a segédfüggvények és a hibakeresés menete."
weight = 8
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A CamCraft posztprocesszora egy egyszerű JavaScript-fájl `.cps` kiterjesztéssel. A feldolgozómotor egyszer értékeli ki, majd minden bemeneti rekordhoz meghívja a hookjait. Nincsenek importok, fájlrendszer-hívások és vezérlőkapcsolatok. Ezt a referenciát a **Load post (.cps)** paranccsal betöltött posztprocesszor átvizsgálásához használja.

Ez az oldal a CamCraft saját formátumát írja le. Forrásai: `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` és `crates/post/src/post/`. A jelenlegi viselkedést a kód határozza meg.

## Manifeszt

A manifeszt értékeit a legfelső szinten, a hookok előtt adja meg. A logikai képességjelzők értéke `true` kell legyen. Csak azután állítsa be, hogy a posztprocesszor megvalósította és tesztelte az adott viselkedést. A deklaráció nem valósítja meg a vezérlő támogatását.

| Tulajdonság | Érték és cél |
|---|---|
| `description` | A posztprocesszor ember által olvasható neve, az elutasításokban is ez szerepel. |
| `vendor` | A szerző vagy a szállító szövege. A projekt új posztprocesszorai ezt használják: `"Camcraft"`. |
| `legal` | Jogi vagy eredetre vonatkozó szöveg. |
| `certificationLevel` | Leíró kompatibilitási metaadat; nem tanúsítja a gép biztonságát. |
| `minimumRevision` | Leíró verzió-metaadat; nem választja ki a feldolgozómotor működési szemantikáját. |
| `extension` | A kimeneti fájlnév kiterjesztése, például `"nc"`, az alkalmazás által előállított fájlnevekhez. Az önálló CLI a kifejezetten megadott kimeneti elérési utat használja. |
| `setCodePage` | A meglévő posztprocesszorok által használt kompatibilitási metaadat-hozzárendelés; nem állít be kimeneti kódolót. |
| `capabilities` | Numerikus maszk: 1 a marás, 2 az esztergálás. Az alkalmazás ez alapján dönti el, melyik orsót hajtja a posztprocesszor. |
| `serves` | A géptípust megadó karakterlánc vagy tömb: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. A beépített posztprocesszoroknak nyilvántartási azonosítójuk is van. |
| `programUnits` | A támogatott programmértékegységek, általában `"mm inch"` vagy `"mm"`. A hüvelykes kéréshez `inch` szükséges. |
| `endUnits` | Mértékegység-szavak, például `"G20 G21"` vagy `"G700 G710"`; a `"note"` ehelyett megjegyzést támogat. Az EndUnits opcióhoz kötelező. |
| `coolantModes` | Beolvassa a `Coolant` értékét, és kiírja a gép kiválasztott hűtő-kenő folyadék-kódját. Enélkül a motor az elárasztástól eltérő kéréseket elutasítja. |
| `afterModes` | Megvalósítja az `AfterOperation` hookot, beleértve a kért megállásokat vagy referenciapontra állásokat és a felfogásváltási megállásokat. |
| `liveTooling` | Megvalósítja a radiális hajtott szerszámos megmunkálást az orsó C szögeivel. |
| `partInSpindle` | Marógépen alkatrész az orsóban típusú szakaszt ír ki: az előgyártmány `G43 H` szavát, az asztali állomás nullponteltolását és `M3` vagy `M4` kódot, szerszámcsere nélkül, az X-et pedig sugárként. |
| `axisInversion` | Megvalósítja a feldolgozómotor tükrözött X/Y adatfolyamát, az ívek és a korrekció változásaival együtt. Az MKR-átfordításokhoz is szükséges. |
| `probeAxisInversion` | Megvalósítja az ellenőrzött tapintást tükrözött géptengelyeken. |
| `threadHands` | Beolvassa a `SpindleDirection` értékét, és kiírja a menetirányhoz szükséges orsó-forgásirányt. |
| `workOffsetIndex` | A `WorkOffset` értékét 1-től induló számként kapja meg. Enélkül az 1–6. eltolás `G54`–`G59` formában érkezik. |
| `workOffsetMax` | A legnagyobb támogatott eltolásszám; alapértéke 6. Érvényes deklaráció egy 1 és 1000 közötti egész szám. |
| `failOnWarning` | A `true` érték elutasítja a teljes programot, ha a feldolgozómotor vagy a szkript figyelmeztetést jelez. |
| `continuousThreading` | A forgácstörő bemerüléseket egyetlen szinkronizált láncként valósítja meg. Feltétel, hogy a vezérlő kézikönyve igazolja az egymást követő mondatokon átívelő szinkronizálás támogatását. |
| `taperThreading` | Beolvassa a `TaperThread` értékét és a menet `Taper` értékét (az átmérő változása a menet mentén mért hosszra vetítve), és kúpos menetet ír ki a vezérlő kúpszavaival (`G32 X Z F` fogások, vagy a `G76` `R` szava, a Fanuc eszterga-posztprocesszorban). Enélkül a kúpos menetet elutasítja, soha nem posztolja hengeres menetként. |
| `rotariesBeforeTraverse` | A `true` azt jelzi, hogy a szkript az első X/Y átállás előtt a biztonságos Z magasságon az egyes szakaszok helyzetébe forgatja a forgótengelyeket. Az első átállás ellenőrzése ekkor a munkadarabot a művelet saját helyzetében vizsgálja. Enélkül az ellenőrzés minden olyan helyzetet vizsgál, amelyet az előző program maga után hagyhat. A felhasználó saját szkriptje, amely ezt deklarálja, megjegyzést kap a pályán. |
| `uprightReturn` | A `true` azt jelzi, hogy a szkript minden döntött szakaszt követő szakasz elején, annak első X/Y átállása előtt, visszahúzást végez egy biztonságos magasságra, és a forgótengelyeket a nullapontjukba forgatja. Enélkül a feldolgozómotor elutasít, és meg is nevez minden olyan szakaszt, amely megadott szög nélkül indul egy olyan szakasz után, amely valamelyik forgótengelyt a nullapontjától eltérő helyzetben hagyta. |
| `uprightReturnModel` | Annak a gépmodellnek a neve, amelyre a `uprightReturn` érvényes, olyan szkripthez, amely csak egyetlen gépmodellen ír ki forgótengelyt, például `"FluidNC 4-axis"`. Bármely más gépen a feldolgozómotor úgy olvassa a szkriptet, mintha nem deklarálná a `uprightReturn` jelzőt. Enélkül a deklaráció minden gépen érvényes. |
| `traverseAtAxisTop` | A `true` azt jelzi, hogy a szkript minden szakaszban elvégzi a szerszámtengely visszahúzását a mozgástartománya tetejéig, megáll, hogy a kezelő ellenőrizze a szerszámcsúcs magasságát és az X/Y pályát, ezen a felső magasságon teszi meg az első X/Y átállást, majd a kezdőpont függőleges oszlopában süllyed le a programozott kezdőhelyzetbe. Posztoláskor az első átállás ellenőrzése ekkor a biztonsági távolság magasságát az előgyártmány tetejéhez és csak az ebben az oszlopban lévő befogókészülékekhez viszonyítva vizsgálja. Enélkül az ellenőrzés a biztonsági távolság magasságát a felfogás minden befogókészülékéhez viszonyítva vizsgálja. Ezt a deklarációt csak a mellékelt posztprocesszortól fogadja el: a felhasználó saját szkriptjét úgy olvassa, mintha nem tartalmazná. A Heidenhain Klartext posztprocesszor beállítja. |
| `manualToolChange` | Azoknak a kézi szerszámcsere-módoknak a listája, amelyeknél a szkript megállást ír ki, hogy a kezelő minden szerszámcserét ellenőrizhessen, például `["manual-retract-top"]`. A módok a gép `tooling.tool_change` beállításának módjai: `manual` és `manual-retract-top`. Ha a gép olyan kézi módot ad meg, amelyet a szkript nem sorol fel, a feldolgozómotor még bármely hook futása előtt elutasítja, és megnevezi a posztprocesszort és a gépet. A módot felsoroló szkript is elutasíthat minden olyan gépet, amelyen a megállási sorrendjét nem ellenőrizték, mert a visszahúzás és a megállás a gépi paraméterektől függ. |
| `trunnionInverseKinematics` | A `true` azt jelzi, hogy a szkript szimultán 5 tengelyes szakaszt posztol egy AC asztal-asztal felépítésű, RTCP nélküli gépen (`controller.rtcp: false`). A feldolgozómotor minden mondatot gépi `X Y Z A C` koordinátákra old meg (B értéke 0), és minden előtolásos mondathoz `InverseTimeFeed` formában adja meg az inverz idejű előtolást (min^-1, a G93-hoz; gyorsmenetnél és az első pozicionáló mondatnál null). A `FeedRate` továbbra is mm/min egységű. A feldolgozómotor elutasítja, és meg is nevezi az ívet, a kötött ciklust, a szerszámsugár-korrekciót, a tapintási, menetvágási, pisztoly- vagy sugárvágási rekordot, a hiányos billenőbölcső-geometriát, valamint a megadott lineáris mozgástartományon kívül eső megoldott helyzetet. Enélkül a szkript az adatfolyamot változtatás nélkül kapja meg. |
| `trunnionDatum` | A `true` azt jelzi, hogy a szkript beolvassa a felfogás billenőbölcsős rögzítését (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, mindegyik `X Y Z` mm-ben), és a szakasz minden mondatát az így megadott munkadarab-bázisponttól számítva írja ki. Hiányzó PARAM esetén az alapértelmezés marad: a gépfájl `A.pivot` értéke, nulla alkatrész-eltolás, a bázispont a C asztaltányér közepén. Enélkül a feldolgozómotor elutasítja, és meg is nevezi azt a szakaszt, amely a három érték valamelyikét megadja. Kivétel az a szimultán szakasz, amelyet a `trunnionInverseKinematics` feldolgozási lépés posztol. |
| `lineEnding` | `"lf"` (az alapértelmezés) vagy `"crlf"`: minden programsor vége. A feldolgozómotor az `onClose` után olvassa be, így az `onOpen` beállíthatja egy deklarált opcióból. A többi értéket elutasítja, és meg is nevezi. |
| `linearizeArcs` | A `true` érték minden ívrekordot egyenes húrokként ír ki az `onLinear` hookon keresztül, a G2/G3 nélküli vezérlőkhöz. A húrmagasság értéke `chordTolerance` (mm, ha nincs megadva, 0.01). A feldolgozómotor mindkettőt az `onOpen` után olvassa be; a nem pozitív számot tartalmazó `chordTolerance` értéket elutasítja, és meg is nevezi. |
| `explains` | `"paren"` vagy `"semi"`. A posztprocesszornak a mondataihoz hozzá kell fűznie az `explain(...)` eredményét. |
| `commentMax` | A magyarázó megjegyzés legnagyobb hossza, a határolójelekkel együtt; alapértéke 60. Ha az Explain be van kapcsolva, 8 és 255 közötti egész számnak kell lennie. |
| `explainWords` | Opcionális dialektusjelentések: szöveg, `""` egy jelentés elhagyásához, vagy `{said: "...", takes: "S"}` egy értékszó felvételéhez. |
| `explainTool` | `"station-offset"` az olyan eszterga-szerszámszavakhoz, mint a T0101; egyébként a közös szerszámértelmezést használja. |
| `declaredOptions` | Típusos opciók, amelyeket a gazdaalkalmazás megjelenít, és amelyek CLI-n, MCP-n és szkripteken keresztül is megadhatók. Lásd alább. |
| `wireEdm` | Megvalósítja a huzalos szakaszokat, az EDM-beállításukkal együtt. |
| `floatingTapping` | Megvalósítja a kifejezetten kért, lebegő tartós menetfúrást. A merev menetfúrást nem változtatja lebegő menetfúrássá. |
| `tapChipBreak` | A forgácstöréses menetfúrás (olyan menetfúró ciklus, amelyben `Q` nullánál nagyobb) lépegetését olyan ciklusban írja ki, amely az orsót és az előtolást szinkronban tartja, vagy a menetfúrást megnevező üzenettel elutasítja. Enélkül a forgácstöréses menetfúrást elutasítja. Csak a Fanuc posztprocesszor állítja be: `Q` a `G84` parancson `M29 S` után, bekapcsolt **Rigid tap M29 before G84** beállítás mellett. |
| `fineBoring` | Megvalósítja a finomkiesztergáló ciklust a mért oldalirányú elmozdítással. |
| `millSpindleReverse` | Megvalósítja az M04 parancsot balos forgácsolású, marásra szolgáló szerszámhoz. |
| `leftHandTapping` | Beolvassa a `TapHand left` értéket, és balos menetfúró ciklust ír ki (a Haas posztprocesszorban G74, M04 mellett). Enélkül a balos menetfúrást elutasítja. |
| `wcsRotation` | Megvalósítja a vezérlő oldali MKR-forgatást. A gépnek is meg kell adnia, hogy támogatja a koordinátaforgatást. |
| `toolChangeMacros` | Opcionális `{before: "...", after: "..."}` NC-karakterláncok az első szerszámcsere és minden eltérő szerszámszám körül. Az ismétlődő szerszámszámok is meghívják a hookot. |

Definiálja a `workOffsetName(n)` függvényt, hogy a felhasználói felületen a(z) `n` indexű eltolás vezérlő szerinti neve jelenjen meg. Ez megjelenítési segédfüggvény, nem mozgási hook. Az orsóban lévő alkatrészes felfogás minden szakaszt a saját szerszámához tartozó asztalállomás nullponteltolásán ír ki, nem a felfogás nullponteltolás-helyén. Az elforgatott nullponteltolás elutasítása megnevezi ezt az állomásszót. Az NC-szimuláció ugyanígy jár el aktív, orsóban lévő alkatrészes felfogásnál: az állomásszót megadó programot olyan üzenettel utasítja el, amely megnevezi a szót, az asztali szerszámot és a felfogást (a hívó által megadott origó sem oldja fel az elutasítást), azt a szót pedig, amelyet egyetlen használatban lévő állomás sem ad meg, eltérésként utasítja el, az állomásszavakat megnevezve. A posztprocesszor az ilyen szakaszt az XZ meridiánsíkra fekteti, és tükrözi a `+X` állomást, amit a szimulációs koordináta-rendszer nem tud visszaalakítani. A posztprocesszorral kiírt G-kód nem változik. Az orsóban lévő alkatrészes felfogáson az elforgatott nullponteltolást indoklással utasítja el: az asztalállomás szakasza az alkatrész helyzete az asztalon lévő szerszám felől nézve, és nem hordoz MKR-forgatást. Az NC-szimuláció az elforgatott MKR-t is elutasítja, mert csak derékszögű MKR-t képez le (egy origó és egy tengelyelőjel, forgatás nélkül).

A nem deklarált `serves` nem engedélyez plazmás vagy szikraforgácsoló munkát. Más gépeken az alkalmazás azt is ellenőrzi, hogy a posztprocesszor marási vagy esztergálási dialektust használ-e.

Minden `declaredOptions` bejegyzésnek van `type` mezője és ahhoz illő `default` mezője. A típusok: `boolean`, `integer`, `number`, `string` és `enum`. Az opcionális mezők: `title`, `description`, `group`, `min` és `max`. Az enum típushoz nem üres `choices` szükséges: karakterláncok vagy `{id, title}` objektumok. Például: `declaredOptions = { pauses: {type: "boolean", default: false} };`. A posztprocesszor a feloldott értéket `postOptions.pauses` néven olvassa. A gazdaalkalmazás beállításnevei, többek között `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` és `BetweenSetups`, foglaltak.

## A hookok sorrendje és argumentumai

Az inicializálás betölti a szkriptet, érvényesíti a beállításokat és a támogatott koordináta-transzformációkat, majd közzéteszi a következőket: `machine`, `program`, `programTools` és `postOptions`. Egyszer meghívja az `onOpen()` hookot. Ezután a rekordok a folyam sorrendjében futnak. A táblázat eseményeket ír le, nem pedig azt követeli meg, hogy minden sor meghívásra kerüljön. Az `onClose()` egyszer fut le, az utolsó rekord után.

| Esemény | Hookok és argumentumok |
|---|---|
| Program kezdete | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. A `SpindleSpeed` paraméter ezután argumentumok nélkül meghívja az `onSpindleSpeed()` hookot. |
| `TOOL` | `onToolChange(number, name)`, a szerszámcsere-makrókon belül, ha vannak ilyenek. |
| Szakaszhatárolások | `onSection()` és `onSectionEnd()`. A címke nem argumentum. |
| Mozgás | Először `onCommand(name)`: `Rapid`, `Linear` vagy `Circular`; ezután `onRapid()`, `onLinear()` vagy `onCircular()`. A bemerülés az `onPlunge()` hookot használja, ha definiálva van, egyébként az `onLinear()` hookot. |
| Ciklus | `onCommand("Drilling")`, majd `onCycle()`, `onCyclePoint()`, pozitív várakozási idő esetén `onDwell(seconds)`, végül `onCycleEnd()`. |
| Figyelmeztetés | `onComment(text)`. Akkor is beszámított figyelmeztetés marad, ha a hook semmit sem ír ki. |
| Korrekció | `onRadiusCompensation(side)`, ahol az oldal `left`, `right` vagy `off`. |
| Menetciklus határolásai | `onThreadCycle()` és `onThreadCycleEnd()`. Az explicit mozgási fogások ezután is következnek; a natív ciklust használó posztprocesszornak magának kell kiszűrnie ezeket a fogásokat. |
| Alkatrészkezelés | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Mérési kérés | `onProbe()`. Ez a tapintási mozgástól különálló. |
| Tapintási mozgás és eredmény | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Plazmafejléc és pisztoly | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Jelölés | `onMark()`: egy jelölés azon a ponton, ahol az utolsó mozgási rekord véget ért, olyan `PLASMA` fejléc alatt, amely megadja a `MARK<ms>` értéket. A `properties.MarkDwell` az idő másodpercben. A `properties.MarkHead` értéke `torch` vagy `marker`; `marker` esetén a `machine.markingHead` megadja a következőket: `dx`, `dy` (mm), `on` és `off`, vagy az értéke `null`, ha a gépfájl nem ad meg jelölőfejet. A motor elutasítja a `MARK` rekordot, ha a szkriptben nincs `onMark`, ha egyetlen fejléc sem adja meg a várakozási időt, vagy ha a pisztoly ég. |
| Plazma THC-zárolás | Az `onThcOff()` a magasságszabályozás zárolását annak első mozgása előtt indítja el. Az `onThcOn()` a zárolást annak utolsó mozgása után fejezi be. Egyik hook sem kap argumentumot. |
| Plazmapisztoly várakozási ideje | `onTorchDwell(seconds)`: az égő pisztoly `seconds` ideig (0.001 és 60 között) áll azon a ponton, ahol az utolsó mozgási rekord véget ért – ez a sarokszabály szerinti várakozási idő éles sarkon. A motor elutasítja a `DWELL` rekordot, ha a szkriptben nincs `onTorchDwell`, vagy ha egyetlen pisztoly sem ég. |
| Plazma nevesített jel | Az `onSignalOn()` a jelet annak első mozgása előtt indítja el. Az `onSignalOff()` annak utolsó mozgása után fejezi be. Egyik hook sem kap argumentumot; a név itt található: `properties.Signal`. |
| Vízsugár (vízsugaras vágás) | `onJetOn()` és `onJetOff()`: a vízsugár a következő mozgási rekord előtt nyit, és az előző után zár, a szakasz `WATERJET` fejléce alatt. |
| Program vége | `onClose()` |

Az `onCommand` csak a szó szerinti `false` visszatérési értékkel szűri ki az adott mozgást vagy ciklust. A motor megszámolja a kiszűrt rekordokat, és megjeleníti őket a nyomkövetésben. A kiszűrt mozgás nem mozdítja el a motor pozícióját: a következő rekord azon az utolsó ponton kezdődik, amelyet a program kiírt. A kiszűrt ciklus a következő láncot továbbra is a furatnál (X, Y, R) kezdi. A kiszűrt rekordot tartalmazó program hiányos. Az alkalmazás elutasítja, és nem ír fájlt; az elutasítás megadja a darabszámot és a posztprocesszor minden `message()` üzenetét. A `post` eszköz is elutasítja, hacsak nem adja meg a `--allow-swallowed` kapcsolót. Az életciklus-hookok, köztük a tapintási és a pisztolyesemények, megkerülik az `onCommand` hookot. A legtöbb hook hiányozhat, de a motor elutasítja a korrekcióhoz, a védett tapintáshoz vagy a pisztoly vezérléséhez szükséges hiányzó hookokat, amikor ilyen rekordok előfordulnak. A THC-zárolásokhoz és a nevesített jelekhez a párjuk mindkét hookja és égő pisztoly szükséges. Az egyéb nem támogatott viselkedés esetén egyértelmű okkal meg kell hívni a `message()` függvényt.

## Bemeneti rekordok

A `.cnc` folyam a `; HSMW-CNC v1` fejléccel kezdődik. E fejléc nélkül az elemző a régi `.cl` formátumot fogadja el. A geometria egész mikrométereket használ; az előtolások 1000-rel szorzott mm/min értékek; a forgótengely-szavak millifokot használnak. A hookok millimétert, mm/min-t, fokot és másodpercet kapnak. Az elemző a régi ciklusjelölőket programsorrendbe rendezi, mielőtt kiosztja a nyomkövetés rekordindexeit.

| Rekord | Tartalom |
|---|---|
| `PARAM name value` | Nevesített érték; a karakterláncok tartalmazhatnak szóközt. A valós értékeket az író hat tizedesjeggyel írja ki. |
| `WARN text` | Ellenőrzési figyelmeztetés, amelyet beszámít, és átad az `onComment` hooknak. |
| `TOOL number name` | 1-től számozott könyvtári szerszámszám és a szerszám neve. |
| `SECTION label` / `ENDSECTION` | Művelethatárolások. |
| `Rapid X i Y i Z i` | Abszolút gyorsmeneti végpont. |
| `Feed X i Y i Z i F i` | Abszolút előtolási végpont és előtolás. |
| `Plunge X i Y i Z i F i` | Abszolút bemerülési végpont és előtolás. |
| `Arc CW` vagy `Arc CCW`, utána XYZ/F és két középpontszó | `I J` az XY, `I K` az XZ, `J K` az YZ síkot választja ki. A középpontok abszolútak, a `IJKIncrement` tulajdonságnév ellenére. |
| Mozgási utótag: `A i B i C i` | Előírt szerszámszögek. Ezek a szerszámcsúcs helyét határozzák meg; nem jelentenek forgásponti korrekciót. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Rögzített ciklus. R a visszahúzási magasság, ENTRY a belépési magasság, Q a lépésmélység, P a várakozási idő milliszekundumban, AT a lánc rögzítőpontja. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | A korrekció bekapcsolása vagy törlése a következő mozgásnál. WEAR (kopás) nélkül az ezt követő pálya az alkatrész kontúrja; WEAR esetén a maró középpontjának pályája. |
| `THREAD …` / `THREAD END` | A natív menetvágó ciklus leírása az explicit fogások körül. A kötelező szavak lent szerepelnek. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Alkatrészkezelés; az átadási állomások számozása 1-től indul. |
| `PROBE i` | Mérési tűrés kérése. |
| `GUARD x y z F feed` | Érintkezéskor megálló, védett tapintópozicionálás. |
| `TOUCH x y z EXPECT x y z F feed M index` | Tapintási célpont, várt kapcsolási pont, előtolás és mérési index. Ha nincs mérés, használja a `-` jelet. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Inkrementális visszaállás a tapintó kapcsolási pontjától, várt végpont és előtolás. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Tapintási eredmény: az n eltolás beállítása (0–5) vagy csak megerősítés. A mért tengelyekhez ismételje az AXIS csoportokat. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | A szakasz vágórése, magasságai, késleltetése, korrekciója és előtolási módja. A meg nem adott magasságok és késleltetés a vezérlő automatikájára tartoznak. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcionálisan `PARENTid SMALLfactor` | Kontúr indítása; a SMALL egy 1000-rel szorzott előtolási tényező. |
| `TORCH OFF Cid` | Ugyanazon kontúr befejezése. Égő pisztoly mellett gyorsmenet nem megengedett. |
| `MARK` | Egy jelölés (pontozás) az előző mozgási rekord végén. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | A plazmapisztoly magasságzárolása és a nevesített jelek. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | A vízsugaras szakasz fejléce, a hozzá tartozó `SECTION` előtt. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | A vízsugár nyitása vagy zárása egy kontúrhoz. |
| `START X i Y i Z i` / `END` | Régi pozíciójelölők, amelyeket hook nélkül dolgoz fel. |

A ciklustípusok: `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` és `FINEBORE`. Az elemző az egybeírt vagy elválasztott kulcsos szavakat is elfogadja, például: `X1000`, `X 1000`, `X:1000` vagy `X=1000`. A menetrekordokhoz szükséges: `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; az opcionális jelzők: `ALT 1`, `REP 1`, `DIP 1` és `AIR 1` (a ciklus gyorsmeneti fogásvétele anyagon kívül, üresjáratban történik). A LEAD (emelkedés) decimális milliméterérték; az ANGLE fokban értendő. A többi geometriai szó mikrométerben értendő. A HAND értéke `right` vagy `left`.

## A hookok számára elérhető tulajdonságok

A `properties` (más néven `W`) a felhalmozott paramétereket és az aktuális rekord értékeit tartalmazza. Az opcionális értékeket használat előtt ellenőrizze. A hiányzó forgótengely-szavak nincsenek jelen, nem pedig nulla értékűek. A nullponteltolásos kimenethez vonja ki az `OriginX/Y/Z` értékeket az abszolút pozíciókból. Az origót ne vonja ki az inkrementális értékekből. A motor a deklarált MKR- és gépi tengely-transzformációkat a hookok előtt alkalmazza.

| Tulajdonságok | Jelentés |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | A rekord előtti pont és a rekord végpontja mm-ben. Ciklusnál az XYZ a középpont XY koordinátája és az alsó Z. |
| `A`, `B`, `C` | Opcionális előírt szögek fokban. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Abszolút középpont-objektum: `{I,J}`, `{I,K}` vagy `{J,K}`; sík: `XY`, `XZ`, `YZ`; irány: `CW` vagy `CCW`. |
| `FeedRate` | Előtolás mm/min-ben. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | A szerszám azonosító adatai és geometriája. A sarokrádiusz csak akkor szerepel, ha pozitív. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | Fordulatszám (RPM); opcionális `reverse` orsókérések; opcionális `radial` hajtott szerszámos megmunkálás. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Eltolás indexe vagy régi G-szó, valamint a felfogás origója mm-ben. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Az előgyártmány határai és az esztergálás söprési sugara mm-ben. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Megfordított X/Y betűk; MKR elfordulási szöge (yaw) fokban; forgatási mód: `bake` vagy `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Hűtő-kenő folyadék kérése, szakaszvégi teendő, valamint felfogásváltáskor a következő felfogás neve. A meg nem adott hűtő-kenő folyadék elárasztást jelent; a meg nem adott teendő folytatást jelent. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | A szakasz magasságai mm-ben. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Azonosító adatok és megjegyzések; az 1–9 eszterga-orientáció a csúcs vezérlőpontját is meghatározza az érintett esztergálási szakaszoknál. |
| `command` | A mozgás vagy életciklus-esemény neve. |
| `Advance`; `From`, `To`; `Tolerance` | Betöltési előretolás mm-ben, átadási állomások, mérési tűrés mm-ben. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Oldal, sugár mm-ben, valamint `control` vagy `wear`. |
| `CycleType`, `TappingMode` | A ciklus szándéka; a FLOATINGTAP `TAP` lesz `floating` értékkel, míg a TAP `rigid` értéket használ. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | A ciklus visszahúzási/belépési magassága, fogásonkénti fúrásmélység mm-ben, várakozási idő másodpercben, előtolás; a régi formátumú ciklus előtolása null is lehet. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | A kibontott lánc előtolása és legalacsonyabb Z értéke; finomkiesztergálás oldalirányú eltolása. Ezek értéke null lehet, ha nem állnak rendelkezésre. |
| `LinearMovementIncludeOpts` | `{L:[1]}` a bemerülésekhez. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | A menetvágó ciklus végpontja és méretei. A szögek fokban, a hosszak mm-ben értendők. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | A menetvágó ciklus logikai értékei. Egy megelőző PARAM is megnevezheti a ChipBreakDips értéket. |
| `SetWorkOffset` | A tapintási eredmény célhelye: **0-tól számozott**, 0–5 a G54–G59 számára; a -1 egyiket sem állítja be. Ez eltér a WorkOffset értékétől. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | A tapintó érintésének névleges kapcsolási pontja mm-ben, a tapintási előtolás mm/min-ben és a mérés indexe (-1, ha nincs). A tapintó védett mozgása is a Feed értéket használja. |
| `DeltaX`, `DeltaY`, `DeltaZ` | A tapintó visszalépésének inkrementális elhúzása mm-ben. Az EXPECT pontja frissíti a posztmotor által nyilvántartott pozíciót. |
| `Axes` | A tapintási eredmény `{Axis, Expected, Measures}` elemekből álló tömbje: tengelybetű, várt koordináta mm-ben és mérési indexek. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Vágórés mm-ben; `control`/`computer`; opcionális magasságok mm-ben és késleltetés másodpercben; `auto`/`stated`; fordított irány. Az ENDSECTION törli őket. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | A pisztoly kontúrjának azonosítója, `outer`/`inner`/`open`, opcionális szülő és előtolási tényező. |
| `EdmCondition`, `WireSide` | A huzal technológiai feltételének azonosítója és `die`/`punch` megjegyzés. A huzalmozgások a huzal középpontjának pályáját írják le. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Süllyesztő szikraforgácsolási feltétel, elektródafelvételi érték mm-ben, a keringés fajtája és sugara. A jelenlegi süllyesztő szikraforgácsoló poszt elutasítja a keringést. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Kúpszög fokban, a felső huzalvezető eltolásai mm-ben, vagy a 4 tengelyes párosítás leírása. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Szögszóval megadott kúp: `angle`, `mitre`/`cone`, programozott sík Z értéke, előjeles szög. Ahol alkalmazható, ezek helyettesítik az U/V értékeket. |

## Globális változók és az előtétkód segédfüggvényei

A `currentPosition` az aktuális mozgásrekord előtti `{X,Y,Z}` pozíció. A `program` tartalma `{number, numbered, comment}`; a `programNumber` ugyanez a szám. Az alapértelmezett szám 1; az alapértelmezett megjegyzés üres. A `programTools` a fejlécekhez használható `{number, name, diameter, kind}` elemekből álló tömb. A `postOptions` tartalmazza a gazdaprogram beállításait és a feloldott deklarált opciókat. A program mértékegységéhez használja a `postOptions.Units` értékét (alapértelmezés: `mm`). Hüvelykes kimenethez ossza el a hosszakat és az előtolásokat 25.4-gyel, és a mozgás előtt írja ki a mértékegység módját. A `machine.units` a gépfájl saját mértékegységeit írja le.

A `machine` adja meg a nevet/modellt, valamint ezeket: `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` és `safeRetractZ`. A gép fajtája és a szikraforgácsolási adatok akkor szerepelnek, ha alkalmazhatók. Az ismeretlen visszahúzási magasság értéke null. Soha ne feltételezze, hogy a gépi Z0 biztonságos. Az RTCP kimenethez a gép geometriai támogatása szükséges.

| Segédfüggvény | Viselkedés |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Hozzáfűz egy függőben lévő sorhoz. A writeWord figyelmen kívül hagyja a null és az undefined értéket, valamint az üres karakterláncot. |
| `writeln(s)` | Hozzáfűz, majd kiírja a függőben lévő, nem üres sort. |
| `writeBlock(...parts)` | Kiírja a függőben lévő sort, a nem üres elemeket szóközökkel összefűzi, és kiad egy mondatot. |
| `writeAddress(letter, value, dp)` | Hozzáfűz egy betűt és egy formázott számot; a null és az undefined értéket figyelmen kívül hagyja. Szóközt nem ad hozzá. |
| `writeComment(s)` | Zárójeles szöveget ad ki; a benne lévő zárójeleket és vezérlőkaraktereket szóközre cseréli. |
| `writeBlankLine()`; `linesWritten()` | Üres sort ad ki; kiírja a függőben lévő sort, és visszaadja a kimeneti sorok számát. |
| `getProperty(k)`; `setProperty(k,v)` | Beolvassa vagy módosítja az aktuális properties objektumot. |
| `message(s)` | Figyelmeztetést ad hozzá. Nem ad ki NC-szöveget, és megakadályozza, hogy az alkalmazás kiírja a fájlt. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Rögzített tizedesjegyek, a záró nullák elhagyásával; alapértelmezés: 3 tizedesjegy. Az érvénytelen számokból `"0"` lesz; előbb ellenőrizze őket. Ezek a függvények nem váltanak át mértékegységet. |
| `formatFeed(v)` | Egy pozitív, véges előtolást egész számra kerekít; az érvénytelen vagy nem pozitív értékekből `"0"` lesz. |
| `setLanguageVersion(v)` | Elfogadja és figyelmen kívül hagyja. |
| `explain(...words)` | Magyarázó megjegyzés, vagy üres szöveg, ha az Explain ki van kapcsolva. Egy tömböt is elfogad. A posztnak kell hozzáfűznie. |
| `rotaryRate(letter)` | A gép forgótengelyének előtoláskorlátja, ennek hiányában a gyorsmenet korlátja, fok/min egységben; 0, ha nincs megadva. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Korlátozza az előtolást a lineáris hossz (mm) és a `[degrees, degrees/min]` párok alapján. A mód `composite` vagy `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | A posztolt geometriára `{feed,capped}` vagy `{refuse:text}` értéket ad vissza. A prev a korábbi szögeket tárolja; a step és az origin a kimenet kerekítését írja le. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Visszaolvassa a kerekített előtolást mm/min-ben; óvatosan kerekített, korlátozott F szót állít elő, illetve a használható minimum alatt üres szöveget. |

A motoré az `OUT` kimeneti puffer, a függőben lévő `LINE` és a `MESSAGES` figyelmeztetéstömb. Ezeket a puffereket ne módosítsa közvetlenül, hanem használja a segédfüggvényeket. Az alapértelmezett `onComment` visszaírja a szöveget. Az alapértelmezett alkatrész-hookok megjegyzéseket írnak; az alapértelmezett `onProbe` megjegyzésként írja ki a tűrést. Ezek az alapértelmezések nem valósítanak meg rúdadagolót, állomások közötti átadást vagy mérési protokollt.

Ne támaszkodjon az időre vagy a véletlenszerűségre. Azonos bemenetnek azonos kimenetet kell adnia. A hookok ciklusszáma, rekurziója, verme és kimenete korlátozott. A korlát túllépése hiba, nem pedig engedély egy részleges program közzétételére.

## Elutasítások: ok és javítás

Az alkalmazás a poszt futtatása előtt ellenőrzi a dokumentumot. A posztmotor bármely figyelmeztetése esetén is elutasítást ad. Elutasításkor a meglévő kimeneti fájlt változatlanul hagyja. Az önálló segédprogram másképp kezeli a figyelmeztetéseket, ezt lentebb ismertetjük. Az üzenetekben a táblázatban szereplő szöveg előtt a művelet, a felfogás, a gép vagy a poszt neve is állhat. Olvassa el ezeket a neveket, hogy megtalálja az érintett beállítást.

| Az üzenet szövege vagy megkülönböztető szavai | Ok és javítás |
|---|---|
| `no operations to post` / `every operation is suppressed` | Hozzon létre egy műveletet, vagy vegyen fel egyet a programba. |
| `fix the tool before posting` | Hiányzó vagy nem megfelelő szerszám. A generálás előtt válasszon érvényes szerszámot. |
| `no toolpath yet - generate it first` | Generálja a megnevezett műveletet. |
| `inputs moved since generation - regenerate before posting` | Egy bemenet megváltozott. Generálja újra és ellenőrizze a műveletet. |
| `post blocked -`, utána ellenőrzési problémák | Javítsa a megnevezett túlvágási, ütközési, korlát-, munkadarab-befogási, felülvizsgálati vagy felfogási problémát. Lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md). |
| A gép fajtája és a poszt nem egyezik; `serves` | Válasszon a tényleges gépfajtához való posztot. Az egyedi posztnak meg kell adnia, mely gépfajtákat valósítja meg. |
| A program mértékegysége / `programUnits` | Válasszon támogatott program-mértékegységet, vagy az adott mértékegységhez tesztelt posztot. |
| `EndUnits` / `endUnits` | Vegye ki a kért program végi mértékegység-váltást, vagy használjon olyan posztot, amely megvalósítja. |
| `Explain G-code is on` | Kapcsolja ki az Explain funkciót, vagy valósítson meg egy támogatott megjegyzésformát. Javítsa az érvénytelen commentMax értéket vagy magyarázattáblát. |
| `does not declare coolantModes` | Használja a Flood beállítást, vagy olyan posztot, amely beolvassa a kért hűtő-kenő folyadékot. A gép hiányzó hűtő-kenő folyadék kódját is javítani kell. |
| `does not declare afterModes` | Használja a Continue beállítást, válasszon megfelelő, felfogások közötti (Between setups) módot, vagy használjon olyan posztot, amely kiírja a szükséges megállást/referenciapontra állást. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` vagy `millSpindleReverse` | A poszt nem tudja kifejezni a kért orsó-/menetműködést. Válasszon tesztelt, ezt támogató posztot; ne csupán egy jelzőt adjon hozzá. |
| `floatingTapping is not declared` / a finomkiesztergálás eltolása vagy képessége | Használjon olyan posztot, amely megvalósítja ezt a ciklust. Finomkiesztergálásnál ellenőrizze a generált oldalirányú eltolást. A Fanuc poszt csak akkor ír `G76` kódot `Q` értékkel, ha a gépfájl megadja ezeket: `spindle.orientation: true` és `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` vagy `-Y`, ahogyan a vezérlő No. 5101 paramétere beállítja), és a művelet eltolása ebbe az irányba esik. |
| `does not declare tapChipBreak` | Használja a Fanuc posztot bekapcsolt **Rigid tap M29 before G84** beállítással, vagy válassza az egyszerű menetfúró ciklust. Ne csupán a jelzőt adja hozzá: a vezérlőnek szinkronban kell tartania az orsót és az előtolást, miközben a menetfúró kihátrál. |
| `work offset … is not a work offset number` | Adjon meg egész számú eltolást 1 és 1000 között, a poszt korlátjának figyelembevételével. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Válasszon a vezérlő/poszt által támogatott eltolást, vagy használjon ezt támogató posztot. |
| `axisInversion` / `probeAxisInversion` / invertált tengely miatti elutasítás | Használjon a tényleges tengelyelrendezéshez tesztelt posztot. Javítsa a nem támogatott gépi tengelydefiníciót. |
| `WcsRotation Control` / `wcsRotation` | Használja a Bake into XY beállítást, vagy támogatott vezérlőt és posztot. A vezérlőben végzett forgatás nem kombinálható invertált tengelyekkel. |
| `on a rotated work offset is not supported` | A megnevezett tapintási, szikraforgácsolási, menetvágási, hajtott szerszámos, forgótengelyes vagy nem XY síkú íves működéshez használjon elforgatás nélküli felfogást. |
| `does not define onRadiusCompensation` | Használjon számítógépes korrekciót, vagy valósítsa meg a vezérlő korrekciós hookjait és a biztonságos rá- és lefutásokat. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` vagy `onProbeResult` | Használjon olyan posztot, amely rendelkezik a szükséges védett tapintási protokollal. Egy egyszerű előtolásos mozgás nem biztonságos helyettesítő. |
| `wireEdm` / `does not serve a sinker EDM` | Válassza ki a megfelelő szikraforgácsoló posztot, és adja meg a gép feltétel-/kódadatait. |
| Pisztoly-/fejléc-/kontúr-figyelmeztetés | Javítsa az adatfolyamot: egy fejléc, összetartozó ON/OFF azonosítók, égő pisztoly mellett nincs gyorsmenet, és a szakasz vagy a program végén nem maradhat égő pisztoly. Valósítsa meg mindkét pisztolyhookot. |
| `post blocked - … warning(s)` | Vizsgáljon meg minden figyelmeztetést, az adatfolyam WARN bejegyzéseit és a szkript message hívásait is. Javítsa ki az okot, és posztoljon újra. |
| `post engine:` / szkripthiba / elemzési hiba | Javítsa a megnevezett forrássort, bemeneti rekordot, opciót vagy gépadatot. |
| `post output line limit exceeded` / ciklusszám- vagy rekurziós korlát | Szüntesse meg az elszabadult kibontást vagy rekurziót. Ne használjon részleges kimenetet. |

A posztok vezérlőspecifikus korlátok miatt is elutasíthatnak: orsófordulatszám, biztonságos visszahúzás, biztonsági távolság, rögzített ciklus előtolása, menetfúrás támogatása vagy szikraforgácsolási feltétel. A megnevezett adat alapján javítsa a gépet vagy a műveletet. Tartsa meg az elutasítást, amíg a vezérlő viselkedése nincs megerősítve.

## Poszt önálló futtatása

A forráskód munkapéldányából csak az önálló segédprogramot fordítsa le:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

A telepített változatokban a `post` közvetlenül is meghívható (Windows alatt `post.exe`). A gépadatok megadásához adja hozzá ezt: `--machine path/to/machine.mch`. A deklarált opciókhoz adja hozzá a többször is megadható `--option key=value` kapcsolót; a segédprogram ellenőrzi a kulcsot, a típust és a tartományt. A `--units` csak `mm` vagy `inch` értéket fogad el. A `--program <n>` az O-szó programszámát adja meg (1 és 99999 között), a `--comment <text>` pedig az O-szó sorában lévő programmegjegyzést. Például a `--option airTest=true` Haas üresjárati tesztprogramot ad. A három pozicionális útvonal mindig ez: szkript, bemeneti adatfolyam, kimeneti program.

Olvassa el az `example.nc` fájlt, a figyelmeztetések listáját és a `trace.txt` fájlt. A nyomkövetés egy blokkja megnevezi a bemeneti rekordot és az abból keletkezett sorokat. A kiszűrt rekordnál `(no output)` áll; a fejléc- és a záróblokkoknak nincs rekordindexük. A JavaScript-diagnosztika a `user.cps` fájlt jelöli meg, 1-től számozott forráspozíciókkal.

**Ez az eszköz nem futtatja a dokumentum ellenőrző kapuját.** Akkor is kiírja a kimenetet és sikert jelez, ha a motor figyelmeztetéseket ad. Egy kivétel van: ha a `onCommand` kiszűrt egy rekordot, az eszköz nem ír programot, és hibát jelez. A `--allow-swallowed` a hiányos programot is kiírja; az elnyelt mozgás ekkor is az utoljára kiírt pontnál marad, és az elnyelt ciklus ekkor is a furatnál kezdődik. A figyelmeztetések a stderr kimenetre, illetve a `--log` megadása esetén oda kerülnek, ennél a hibánál is, és a nyomkövetési fájl is elkészül. Napló csak akkor készül, ha vannak figyelmeztetések, ezért egy régi napló elavult lehet; minden futtatáshoz használjon új elérési utakat. Az elemzési, szkript-, opció- és fájlhibák hibát adnak vissza. Az eszköz a programot, a naplót és a nyomkövetést a célfájl melletti ideiglenes fájlba írja, majd átnevezéssel a célfájl helyére teszi. Ha egy írás sikertelen, a hibaüzenet megnevezi a fájlt, és az adott útvonalon már meglévő program változatlan marad: a neve alatt nem marad félig megírt program. Ezt a hibakeresési kimenetet ne küldje gépre ellenőrzött programként.

## Rövid, teljes példa

Ez a posztprocesszor szöveges nyomkövetést állít elő, nem futtatható G-kódot. Szándékosan elutasítja a többi mozgásfajtát, hogy a nem támogatott rekord látható maradjon. Mentse el `example.cps` néven:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Mentse el ezt `example.cnc` néven, és futtassa a fenti parancsot:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

A kimenet pontosan ez a négy sor, mindegyik soremeléssel zárul:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
