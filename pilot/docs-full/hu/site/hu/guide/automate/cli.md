+++
title = "Parancssor"
description = "Projektek és szkriptek feldolgozása ablak nélkül, vagy MCP-hívások küldése egy futó ablaknak."
weight = 1
aliases = ["guide/cli/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A(z) `camcraft-cli` alapesetben headless módban fut: ugyanazok a parancsok és ugyanaz a posztolási kapu, mint az ablakban, felhasználói felület nélkül. A(z) `--ui` kapcsolóval ehelyett egy meglévő ablakot vezérel. Fordítsa le a [Telepítés](@/guide/getting-started/install.md) oldalon leírtak szerint (a hibakeresési build: `target/debug/camcraft-cli`; a kiadási build: `target/release/camcraft-cli`). Az alábbi headless kimeneti példák az ebből a tárolóból készült 0.18.0 builddel, a tároló gyökérkönyvtárából futottak, és a kimenet a jelzett helyeken le van rövidítve. A naplósorokat (időbélyegek) az üzenetükre rövidítettük.

<a id="open-a-file-in-the-window"></a>

## Fájl megnyitása az ablakban

Egy fájl parancssorból való megnyitásához használja a(z) `camcraft-ui` asztali futtatható fájlt. Ez új ablakot indít; ez nem azonos a meglévő ablakhoz való, alább leírt `--ui` kapcsolattal.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Az ablak a következőket fogadja: `.stl`, `.obj`, `.step`, `.stp`, natív `.sc` és `.solidcraft` Solidcraft-tervek, valamint projektek (`.cc`, illetve régebbi `.camproj` fájl). A modell a szokásos importálási paranccsal, a projekt a szokásos megnyitási paranccsal töltődik be. A program egy parancssori kapcsoló értékét nem kezeli fájl elérési útjaként.

Egynél több fájlt, ismeretlen kiterjesztést vagy nem fájlra mutató elérési utat a program elutasít, és egy üzenetben (`open refused: ...`) megnevezi az elutasított elemet. Az ablak ettől még elindul, üres projekttel. Ez nem továbbít fájlokat egy már futó ablaknak. macOS rendszeren működik, ha az elérési utat a binárisnak adja át; ez az indítási argumentumos útvonal a `open -a` fájleseményeket nem támogatja.

A(z) `camcraft-ui --read-only job.cc` csak olvasásra nyitja meg a projektet. Használja mellékelt példához, kiadott munkához vagy megosztott mappában lévő referenciapéldányhoz. Módosításokat végezhet. A mentés nem írja felül a megnyitott fájlt: a Save As ablakot nyitja meg. Saját másolata kiírásához és szerkesztésének folytatásához válasszon másik elérési utat. Ha a Save As ablakban a megnyitott fájlt választja, a program elutasítja. A címsorban a **(read-only)** felirat látható, amíg másik fájlba nem ment. A modellfájl importálása a szokásos módon történik, mert az importálás új projektet hoz létre. Egy ágens ugyanezt az eredményt a(z) `open_project` MCP-eszközzel és a(z) `read_only: true` argumentummal éri el.

## Futó ablak vezérlése

Először indítsa el a CamCraft programot. Az `--ui` mód ugyanazokat az [MCP-eszközöket](@/guide/automate/mcp.md) küldi el annak az ablaknak. Minden hívás az ablak saját dokumentumán és visszavonási előzményein fut: a változtatások ott jelennek meg, és a **Ctrl+Z** visszavonja őket. Soha nem vált át külön, ablak nélküli (headless) dokumentumra.

A következő parancsformákat használja (ez nem rögzített kimenet):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

A `windows` a felderítési fájlokból kilistázza a folyamatazonosítókat, a verziókat és a megnyitott projektek elérési útját. Egy összeomlott ablak elavult fájlt hagyhat maga után. Ha több ablak van, válasszon egyet a `--window` kapcsolóval és az ablak folyamatazonosítójával vagy a megnyitott projekt elérési útjával. A `call` egy MCP-eszköz nevét és egy elhagyható JSON-objektumot vár. Kiírja az eszköz válaszát. Az `mcp` egy ügynök stdio MCP-munkamenetét kapcsolja össze az ablakkal; nem indít másik dokumentumot. A `script` és a `process` nem fogadja el az `--ui` kapcsolót.

- Nincs futó ablak (vagy csak elavult, illetve nem igazolt kapcsolati fájlok vannak): 3-as kilépési kód, és semmi sem fut le.
- Több ablak kiválasztás nélkül, vagy érvénytelen argumentumok: 2-es kilépési kód.
- Visszautasított eszközhívás: 1-es kilépési kód.
- Az ablak egy másik paranccsal foglalt: 4-es kilépési kód. A kapcsolat egyszerre egy klienst szolgál ki. Amíg egy aktív parancs (például egy hosszú `generate`) vagy egy nyitott `--ui mcp` munkamenet tartja a kapcsolatot, a második `call` vagy `mcp` csatlakozás legfeljebb 5 másodpercet vár a kézfogásra, kiírja a `is busy with another call (nothing ran)` üzenetet az ablak folyamatazonosítójával és projektjével (vagy `an unsaved document` jelzéssel), majd 4-es kóddal kilép. Várja meg, amíg az aktív hívás befejeződik, és próbálja újra, ahelyett hogy újraindítaná az ablakot vagy törölné a kapcsolati fájlokat.
- Sikeres hívás: 0-s kilépési kód.

A felderítés az aktuális felhasználó helyi kapcsolati mappáját használja. Ne ossza meg a benne lévő fájlokat: tartalmazzák a csatlakozási tokent. A `CAMCRAFT_UI_LINK_DIR` felülírja ezt a mappát. A `CAMCRAFT_UI_LINK=off` beállítással indított ablaknak nincs kapcsolata.

## Súgó és verzió

A parancsok listájához használja a `camcraft-cli help` parancsot, vagy adja hozzá egy parancshoz a `--help` kapcsolót, hogy a parancs futtatása nélkül elolvashassa a kapcsolóit. A `camcraft-cli --ui --help` az élő ablakos módot írja le. Az alábbi, régebbi, ablak nélküli futtatás kimenete a 0.18.0 verzió használati képernyőjét mutatja, nem a jelenlegi teljes parancslistát.

```sh
$ camcraft-cli version
camcraft-cli 0.18.0 (boa_engine)
$ echo $?
0

$ camcraft-cli help        # prints the usage screen, exit 0
$ camcraft-cli             # the same screen, but exit 2 (no command given)
camcraft-cli - CamCraft headless batch lane (clean-room)

USAGE:
    camcraft-cli script   <job.js>
    camcraft-cli process  <job.cc> [-o <out.nc>] [--cps <name|file.cps>]
    camcraft-cli mcp      [--connect <host:port>]
    camcraft-cli help
    camcraft-cli version
...
A clean run prints its logs, then the last verb's JSON answer on
stdout; refusals print on stderr. A refused post also prints its
findings as one JSON line on stdout. Exit: 0 stood, 1 refused, 2 usage.
$ echo $?
2
```

## Projekt generálása és posztprocesszálása

A `process` betölt egy projektet (`.cc` vagy régebbi `.camproj`), legenerálja a szerszámpályáit, ugyanazokat az ellenőrzéseket futtatja, mint a Post, és az `-o` kapcsolóval kiírja az NC-programot. Az `-o` kapcsoló mellett a `--post-option <key=value>` felülírja a posztprocesszor-szkript egy beállítását; több beállításhoz ismételje meg.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/first.nc
INFO camcraft_app::project::wire: project opened file=first-part.camproj bytes=157729
INFO camcraft_app::posting: NC program written file=first.nc bytes=5945 ops=3 lines=298 ms=137
{"gate":{"ok":true,"problems":[]},"held_by":[],"ok":true,"operations":[{"key":"Face1","kind":"Face","name":"Face1",...,"status":"ok","warnings":[]}, ...]}
$ echo $?
0
$ head -3 scratch/first.nc
%
O0001 (VMC 3-AXIS)
G21
```

Az `-o` nélkül csak generál és ellenőriz, semmit sem ír ki (a kilépési kód itt is 0).

A posztprocesszort a `--cps` kapcsolóval válassza ki: ez egy beépített név (a kis- és nagybetűk számítanak, a nevek az alábbi hibaüzenetben szerepelnek) vagy egy `.cps` fájl elérési útja.

```sh
$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps Haas
...NC program written file=h.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
$ camcraft-cli process examples/first-part.camproj -o scratch/h2.nc --cps assets/posts/haas.cps
...NC program written file=h2.nc bytes=5690 ops=3 lines=298...
$ echo $?
0
```

<a id="export-a-sim-job"></a>

## Szimulációs feladat exportálása

A szimulációs feladat az, amire egy szimulációnak egy felfogáshoz szüksége van: az alkatrész, az előgyártmány, a munkadarab-befogás, a szerszámok és minden művelet megtervezett szerszámpályája. Ez egy `camcraft.sim-bundle.v1` mappa.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

A `--setup` nevezi meg a felfogást, és akkor szükséges, ha a projektben egynél több van. A mappának újnak vagy üresnek kell lennie. A szerszámpályáknak legeneráltnak és naprakésznek kell lenniük: a `sim-job` nem generál. Kilépési kód: 0 kiírva, 1 visszautasítva, 2 használati hiba.

| Fájl | Tartalom |
|---|---|
| `setup.json` | a leírófájl (manifest), a nullponteltolás origója, valamint téglatest vagy henger esetén az analitikus előgyártmány |
| `tools.json` | a műveletek szerszámai: típus, maró, szár és szerszámtartó, valamint a fúró bezárt csúcsszöge (`tip_angle_deg`) |
| `part.stl` | az alkatrész, úgy elforgatva, ahogyan a felfogás tartja |
| `stock.stl` | az előgyártmány, ha nem a tengelyekkel párhuzamos élű téglatest vagy álló henger |
| `workholding/NN.stl` | a felfogás befogókészülékei és a gépasztal |
| `plan/NN.cl` | minden művelet maróközéppont-pályája, a program sorrendjében |

Minden hosszméret milliméterben értendő a felfogás koordináta-rendszerében, a terv Z magasságait is beleértve. A programkoordináta a felfogás koordinátája mínusz a nullponteltolás origója.

A `sim-job` semmit sem ír ki, és megnevezi az okot, ha a feladat nem tudja a valóságot leírni: elavult vagy hiányzó szerszámpálya, hiányzó előgyártmány vagy alkatrész, egy korábbi felfogás által hagyott előgyártmány, a végmarótól, gömbvégű marótól, sarokrádiuszos marótól vagy hegyes fúrótól eltérő szerszám (a központfúrót, a lapos fenekű fúrót, a menetfúrót és a többi furatszerszámot a program elutasítja), esztergálási, lemez-, huzalos, döntött vagy forgótengelyes művelet, posztprocesszált minta, illetve elforgatott vagy átfordított nullponteltolás. A feladat a geometriát és a pályákat adja meg. Nem bizonyítja, hogy a program ütközésmentes.

<a id="run-a-script"></a>

## Szkript futtatása

A `script` egy JavaScript-feladatot (`.js` vagy `.camscript` fájlt) futtat a `cam` parancsain keresztül (a típusdefiníciók helye: `assets/scripts/cam.d.ts`; futtatható mintaszkript: `assets/scripts/example-batch.js`). A dokumentum minden módosítása ugyanazokon a visszavonható parancsokon keresztül történik, mint az ablakban. A `cam.log` a naplóba ír, a szkript utolsó parancsának válasza pedig JSON formátumban jelenik meg a szabványos kimeneten (stdout).

Modell és szerszámkönyvtár importálása (`scratch/import.js`):

```js
var m = cam.import("testdata/models/box.step", "box");
cam.log("imported", m.model, m.facets, "facets");
var t = cam.importTools("assets/tools/catalog.json", "add");
cam.log(t.summary);
cam.exportTools("scratch/tools-out.json");
```

```sh
$ camcraft-cli script scratch/import.js
imported
box
12
facets
imported 29 tools
{"path":"scratch/tools-out.json","tools":29}
$ echo $?
0
```

(A `cam.log` minden argumentumot külön sorba ír.) Az `importTools` a `"add"`, `"update"` vagy `"replace"` módot fogadja el, elhagyható `holders` értékkel, elhagyható `format` értékkel (`"auto"`, `"camtools"`, `"pathpilot"` vagy `"hurco"`) és elhagyható `units` értékkel (`"mm"` vagy `"inch"`). Az `exportTools` is elfogad elhagyható `format` és `units` értéket (vagy a fájlkiterjesztésből felismeri a PathPilot `.csv` és a Hurco `.TCM` formátumot). A Hurco `.TCM` exportálás elutasítja azt a szerszámot, amelynek a tartója nem ad meg mérőhosszt (az ilyen szerszámot `.camtools` formátumba exportálja). Mielőtt lecserél egy könyvtárat, olvassa el a [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md) oldalt. Az az oldal ismerteti a támogatott formátumokat, a szerszámszámokat és az importálás visszautasításának eseteit. Ha meg kell tartania a jelenlegi könyvtárat, a csere előtt exportáljon róla egy másolatot.

Projekt generálása és posztprocesszálása (`scratch/job.js`):

```js
var job = cam.load("examples/first-part.camproj");
cam.generate();
var out = cam.post({ to: "scratch/job.nc" });
cam.log("posted", out.lines, "lines");
cam.report();
```

```sh
$ camcraft-cli script scratch/job.js
INFO camcraft_app::posting: NC program written file=job.nc bytes=5945 ops=3 lines=298 ms=134
posted
298
lines
{"cut_mm":4515.31...,"document":"examples/first-part.camproj","minutes":5.93...,"operations":[...]}
$ echo $?
0
```

Az elérési út nélküli `cam.save()` a `cam.load` által megnyitott fájlra ment rá. Visszautasítja a mentést, és megnevezi a fájlt, ha a lemezen lévő fájl a betöltés vagy az utolsó mentés óta megváltozott. Például egy második CamCraft-ablak, egy `git pull` vagy egy munkatárs írta felül egy megosztott mappában. Mentsen másik elérési útra, vagy cserélje le a fájlt a `cam.save(null, { overwrite: true })` hívással.

## Kilépési kódok

| Kód | Jelentés | Megfigyelve |
|---|---|---|
| 0 | rendben: a futás befejeződött, és `process` esetén az ellenőrzés is sikeres volt | minden fenti futtatás |
| 1 | visszautasítva vagy sikertelen: visszautasított posztprocesszálás, hiányzó fájl, ismeretlen posztprocesszornév, szkripthiba | lent |
| 2 | használati hiba: hiányzó vagy ismeretlen parancs, hiányzó argumentum, nem olvasható szkriptfájl, vagy `--ui` több ablakkal, `--window` nélkül | lent |
| 3 | csak `--ui` esetén: egyetlen futó ablak sem válaszolt (vagy a kapcsolati fájlok elavultak, illetve nem igazoltak); semmi sem futott le | élő ablakos mód |
| 4 | csak `--ui` esetén: az ablak egy másik hívással foglalt; semmi sem futott le | élő ablakos mód |

Az elutasítások a stderr kimenetre íródnak, és az elutasított posztolás nem ír fájlt. Ha a program ellenőrző kapuja vagy egy figyelmeztetés utasítja el a posztolást, a stdout is kap egy JSON-sort: `reason` (a stderr kimeneten lévő szöveg) és `findings`. Minden észrevételnek van `op`, `move`, `kind`, `message` és `blocks_post` mezője, úgy, ahogyan a `verify` eszköz adja őket; az ellenőrző kapu problémájának `gate_kind` mezője is van. A posztszkript szövege esetén a `kind` értéke `null`. A csak szöveget tartalmazó elutasítás, például az alábbiak, nem ír ki JSON-t.

A `-o` kapcsolóval a `process` JSON-válasza tartalmazza a `post_findings` mezőt: a kiírt posztolás figyelmeztetéseit, amelyek semmit sem tiltanak le. Feladatszkriptben a `cam.post` ezeket `findings` néven adja vissza, és az elutasított `cam.post` hibájának is van `findings` mezője.

```sh
# posting a document with no operations (scratch/refuse.js: import box.step, then cam.post)
$ camcraft-cli script scratch/refuse.js
WARN camcraft_app::posting: NC program not written: no operations to post file=none.nc
camcraft-cli: post: no operations to post
$ echo $?
1
$ ls scratch/none.nc
ls: cannot access 'scratch/none.nc': No such file or directory

$ camcraft-cli process examples/first-part.camproj -o scratch/h.nc --cps haas
camcraft-cli: post: unknown built-in post 'haas' - names: Fanuc, Haas, Siemens 840D, Heidenhain, ...; or give a .cps file path
$ echo $?
1

$ camcraft-cli process missing.cc
camcraft-cli: load: I/O error: No such file or directory (os error 2)
$ echo $?
1

# a JavaScript throw, or a call to a verb that does not exist
$ camcraft-cli script scratch/throw.js
camcraft-cli: Error: x (unknown at :1:7)
$ echo $?
1

$ camcraft-cli bogus
camcraft-cli: unknown command "bogus" (try help)
$ echo $?
2
$ camcraft-cli script scratch/nofile.js
camcraft-cli: cannot read scratch/nofile.js: No such file or directory (os error 2)
$ echo $?
2
$ camcraft-cli script
camcraft-cli: script takes exactly one .js or .camscript file
$ echo $?
2
$ camcraft-cli process examples/first-part.camproj -o
camcraft-cli: -o needs a path
$ echo $?
2
```

A fenti, a `script` argumentumára vonatkozó sor a jelenlegi szöveget mutatja.

Shell-szkriptben a kilépési kódot vizsgálja, ne a szöveget: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Az ügynök skill telepítése

A `camcraft-cli --skill <folder|claude|copilot> install` egy MI-ügynöknek szóló skillt ír ki, amely megtanítja ezt a parancssort: a módokat, a kilépési kódokat, a példákat és a teljes súgószöveget. A `folder` a `SKILL.md` fájlt a `--dir` által megnevezett mappába írja; a `claude` a `.claude/skills/camcraft-cli/SKILL.md` fájlt az aktuális mappába, illetve a `--user` kapcsolóval a saját (home) mappába írja; a `copilot` egy `.github/instructions/camcraft-cli.instructions.md` fájlt ír. A `--force` lecseréli a már meglévő skillfájlt.

A telepítés visszautasítja a szimbolikus linket a megadott mappánál és bárhol alatta, a célpont nélküli linket és a Windows csatlakozási pontot (junction) is beleértve, még a `--force` kapcsolóval is. A hibaüzenet megadja a link elérési útját. A megnevezett mappa fölötti szimbolikus link megengedett, például a `/tmp` macOS alatt. A `--force` a közönséges fájlt továbbra is lecseréli.

## Posztprocesszált program ellenőrzése a camcraft-sim programmal

A `camcraft-sim` önálló program. A `camcraft-sim check` visszaolvas egy posztprocesszált G-kód-fájlt, és ablak nélkül elbírálja az előgyártmány, a szerszámok, a gépfájl és a befogókészülékek alapján. A kilépési kódja 0, ha minden ellenőrzés lefutott és sikeres volt (ehhez `--start` szükséges), 1 hibás bemenet esetén, 2, ha egy ellenőrzés sikertelen volt (minden megállapítás megnevezi a saját NC-sorát), és 3, ha egy ellenőrzés nem került elbírálásra.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

A `--stock` és minden `--fixture` egy `x0,y0,z0,x1,y1,z1` téglatestet vár mm-ben, a program első nullponteltolásának koordináta-rendszerében. A `--tools` minden szerszámszámhoz hozzárendeli a szerszám átmérőjét mm-ben, elhagyható szavakkal: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` és `holder=<diameter>x<length>`, például `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Az orsóellenőrzés hibásnak minősít minden olyan előtolásos, íves vagy ciklusmozgást, amely álló orsó mellett vesz fogást az előgyártmányon (nem volt `M3` vagy `M4` a kezdés, egy `M5` vagy egy szerszámcsere óta); `--dialect haas` esetén a nullánál nagyobb fordulatszámú `G84` menetfúró ciklus maga indítja el az orsót, ezért a mozgásai forgatják az orsót, és a ciklus után az orsó ismét leáll (az `S` szó nélküli vagy `S0` értékű `G84`, valamint a `G74` továbbra is álló orsóval vett fogásnak számít); a `probe` tapintót jelöl, amely nem távolít el előgyártmányt, és mentesíti azt a szerszámot. Az olyan, álló orsóval végzett mozgást, amely az anyagtól körülbelül két előgyártmánycellányi távolságon belül halad, az előgyártmányrácson kimutatható fogás nélkül, nem elbíráltként nevezi meg. A `--wcs G54=x,y,z` egy nullponteltolás gépi pozícióját adja meg, G54-től G59-ig minden eltoláshoz egyet-egyet. Az olyan ellenőrzést, amelyhez egy olyan eltolás gépi pozíciója kellene, amelyet egyetlen `--wcs` sem ad meg, nem elbíráltként nevezi meg. A pozíció az orsóorr helye, amikor az az eltolás nullapontjában áll: az ellenőrzés hozzáadja minden szerszám teljes hosszát (forgácshorony, szár és szerszámtartó). A `flute=` vagy `holder=` nélküli szerszámot a gépmodellen nem elbíráltként nevezi meg, a Z tengely végállásánál pedig akkor, ha a csúcsa nem jut túl a felső végálláson. URDF-modell nélküli gépfájl esetén minden olyan sort, amelyben G28, G30 vagy G53 Z értéket ad meg, nem elbíráltként nevez meg: a fájl nem adja meg a Z szán végállását. A `--cell <mm>` az előgyártmányrács cellaméretét állítja be; enélkül a cellaméret a legkisebb szerszámból adódik. A `--passive-m 10,11` (vagy `M10,M11`) olyan gépi M-kódokat nevez meg, amelyek egyetlen tengelyt sem mozgatnak, ilyen például egy leszorító vagy egy ajtó M-kódja: mindegyik megmarad, és semmit sem mozgat. A programbeolvasó által már ismert kódot (M0-tól M9-ig, M30, M88, M89), valamint az M98-at és az M99-et visszautasítja.

**Egyenes bemerülések.** A `entry` ellenőrzés minden, az előgyártmányba irányuló egyenes lefelé előtolást beolvas. Az NC-sor megadásával hibát jelez, ha a szerszámnak a közepén nincs éle, vagy ha a furat mélyebb, mint a forgácshorony. A szerszámot a `center-cut` vagy `no-center-cut` és a `flute=` szóval adja meg a `--tools` kapcsolóban, például így: `T1=10:flute=20:no-center-cut`; a `ball` típusú szerszámhoz nem kell szó. Az olyan szerszám bemerülését, amelynél ezek nincsenek megadva, nem elbíráltként nevezi meg. Ugyanígy jár el, ha a bemerülés olyan vékony fenéknél, peremnél vagy falnál történik, amelyet az előgyártmányrács nem tud megkülönböztetni a levegőtől, és a szerszám ezt a bemerülést nem tudná elvégezni; kisebb `--cell` pontosabban olvas. Az indexelt A-nál végzett bemerülést, illetve az ilyen helyzetben vett fogás utáni bemerülést sem bírálja el.

A nem egyenes lefelé előtolást csak egy esetben olvassa be: ha a vízszinteshez képest 30 foknál meredekebb, és a szerszáma a `no-center-cut` szót adja meg, vagy egyik szót sem. Az ilyen szerszám számára ez nem rámpa, és nem is egyenes bemerülés. Ha anyagba megy, vagy az előgyártmányrács számára túl közel halad hozzá, az NC-sor megadásával nem elbíráltként nevezi meg. A néhány fokos rámpát és a G2 vagy G3 csavarvonalat nem olvassa be, és az ellenőrzés PASS sora ezt közli.

Az ellenőrzésnek ismernie kell azt a pozíciót, ahonnan a Z menti előtolás indul: X, Y és Z. A `--start` nélkül az első mozgás előtt a három közül egyiket sem ismeri, ahogyan egy `--wcs` nélküli nullponteltolásban végzett G28, G30 vagy G53 mozgás után sem. Egy tengely akkor válik ismét ismertté, ha egy G90 módban lévő G0 vagy G1 sor megadja, a pozíció pedig akkor ismert, ha mindhárom az. Az ezt megelőző Z menti előtolást az NC-sor megadásával nem elbíráltként nevezi meg; adja meg a `--wcs` és a `--start` kapcsolót, vagy a bemerülés előtt gyorsmenetben adja meg az X, Y és Z értéket. Az egyenesen az anyagba előtoló tapintót (`probe`) szintén nem elbíráltként nevezi meg, és ahhoz nem kell `center-cut` vagy `flute=` szó.

### Ellenőrzés szimulációs feladat alapján

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

A `--job` kapcsolóval az előgyártmány, a szerszámok, a befogókészülékek és a nullponteltolás egy felfogás szimulációs feladatából származik, ezért a `--stock`, `--tools` és `--fixture` kapcsolót a program elutasítja. A `--job` magát a `.cc` vagy `.camproj` projektet is elfogadja, több felfogást tartalmazó projekt esetén a `--setup` kapcsolóval: a `camcraft-sim` programmal azonos mappában lévő `camcraft-cli` a feladatot egy ideiglenes mappába írja, amely utána törlődik.

Az ellenőrzés elutasítja azt a programot, amely a feladatétól eltérő nullponteltolást, illetve `G10`, `G52` vagy `G92` kódot használ. Nem bírálja el azt, amit a feladat nem ad meg pontosan, és ezt közli: a rácshálóként megadott előgyártmányt, a teljes szerszámtartó nélküli szerszámot, valamint a befogókészülék nélküli vagy hiányos befogókészülék-listát tartalmazó feladatot (a befogókészülék-modell nélküli gépasztal ilyen lista). A nem zárt rácshálójú befogókészüléket a befoglaló doboza alapján bírálja el.

A fúró a csúcskúpjával együtt vesz fogást, a rögzített ciklusának minden mélyfúrási lépésén át. Az egyenesen felfelé haladó gyorsmenet ezzel a kúppal veszi figyelembe a fúrót, így a furatból való kiemelés akadálytalan. Minden más gyorsmenet a fúró teljes átmérőjét veszi figyelembe egészen a csúcsáig, ezért olyan anyagot is jelezhet, amelyet a csúcs elkerülne, például egy kifúrt furatba ismét lefelé haladó gyorsmenetnél. A kifúrt furatot csupán érintő álló orsót nem bírálja el. A `tools.json` fájlban megadott típus nélküli szerszámot végmaróként, gömbvégű maróként vagy sarokrádiuszos maróként bírálja el, és ezt megjegyzés nevezi meg.

A `entry` ellenőrzés feladaton is lefut. A feladat fúrója a közepén vesz fogást. Más típusú szerszámnál a feladat ezt nem adja meg, ezért annak az anyagba irányuló egyenes bemerülését nem elbíráltként nevezi meg.

A sikeres eredmény **nem** azt jelenti, hogy a program megfelel a feladat megtervezett szerszámpályáinak, vagy hogy megkíméli az alkatrészt: egyiket sem hasonlítja össze.

A CLFile régebbi, ablak nélküli előgyártmány-szimulációja mostantól a `camcraft-sim cl`. A `camcraft-sim cl --help` és a `camcraft-sim check --help` kiírja a megfelelő parancs kapcsolóit.

**Dialektusok.** A `--dialect` értéke a következők egyike: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` vagy `carvera`, illetve a `--post` egy posztprocesszorból veszi át. Az olvasó a következő szabályokkal bővült:

- A `G84` kód `P` címe a menetfúrt furat alján tartott várakozási idő a FANUC dialektusban (a ciklus P egységének megfelelő ezredmásodpercben), a Tormach dialektusban és a LinuxCNC dialektusban (másodpercben). A várakozási idő a furatsorozat egészén érvényben marad, ahogy a többi ciklus várakozási ideje is, a menetfúró mozgás pedig nem változik. Minden más dialektus továbbra is a sor megjelölésével utasítja el a `G84` kód `P` címét. A `linuxcnc` név korábban a sima `rs274` olvasót jelentette. Így a LinuxCNC dialektus beolvassa a `linuxcnc.cps` által írt menetfúró ciklust, a Tormach dialektus pedig visszaolvassa a `tormach.cps` menetfúrási kimenetét.
- A `G97` kódot a LinuxCNC, a Tormach és a FANUC dialektus beolvassa, ezekben az `S` értéke fordulat/percben marad, a többi dialektus pedig a kódot megnevezve utasítja el. A `G92.1` kódot az RS-274/NGC, a LinuxCNC, a Tormach, a grblHAL, a TinyG és a Carvera dialektus beolvassa, a FANUC és a Haas dialektus elutasítja. Az olvasó ellenőrzi a `G92.1` kódot a 0-s csoport többi szavával szemben, valamint a két orsómód-szót tartalmazó mondatot. A `G96`, `G92`, `G92.2` és `G92.3` kódot megnevezve utasítja el. Carvera esetén a visszaállító mondatban lévő tengelyszavak nem okoznak mozgást, a kifejezett mozgáskódot tartalmazó visszaállító mondatot pedig elutasítja. Ezért a LinuxCNC posztprocesszor által írt programfejrész teljes egészében visszaolvasható.

**Indexelt A tengely.** A `--indexed-a +X` (vagy fordított forgásirány esetén a `-X`) azt adja meg, hogy a gépnek van egy X körüli A tengelye, amely a nullponteltolás Y0 Z0 pontján halad át, ahogy azt a CamCraft 4. tengelyes műveletei feltételezik. A mondatban egyedül álló A szó (G0, G1 vagy mozgáskód nélkül) az alkatrészt forgatja, és a szerszámpontot nem mozgatja; G91 esetén az érték hozzáadódik az indexhez. Az új index új szakaszt kezd. A `--stock` az előgyártmányt A0 helyzetben adja meg. A 0-tól eltérő A indexen fogást vevő mozgásokat az alkatrész koordináta-rendszerében az előgyártmány és a szerszámtartóra vonatkozó szabály alapján (a találat például ezt írja: "part frame, A90"), valamint az X, Y és Z mozgástartomány alapján, a programban szereplő szavaik szerint értékeli. Ezeket a mozgásokat a befogókészülékekkel és a gépmodellel szemben nem értékeli, az olyan indexelt szakaszt pedig, amelynek nullponteltolása Y vagy Z irányban eltér az előgyártmányétól, az előgyártmány-ellenőrzés nem értékeltként nevezi meg. A sor megjelölésével elutasítja azt a mondatot, amelyben az A szó mellett X, Y vagy Z, ívszó, szerszámcsere, illetve sík-, mértékegység- vagy szerszámsugár-korrekciós szó áll, a 0-tól eltérő indexen lévő ívet vagy rögzített ciklust, valamint a bármilyen B vagy C szót tartalmazó mondatot.

**URDF gépmodell.** A `--machine <file.mch>` beolvassa a gépfájlt. Ha ez a fájl megadja a `kinematics.default.urdf` beállítást, a gépmodell az URDF fájlból épül fel, amelyet a `.mch` fájl mappájából olvas be, a rácshálóit pedig az URDF fájl mappájából. A betöltő a doboz, henger, gömb, valamint STL vagy OBJ rácsháló típusú tagokat (link) fogadja el, a métert mm-re, a radiánt fokra váltja át, és a modellt a tengelybetűk alapján állítja be. A hiányzó, olvashatatlan vagy érvénytelen URDF fájlt vagy rácshálót 1-es kilépési kóddal elutasítja, és soha nem tér vissza a generált modellre; az `urdf` nélküli `.mch` fájl megtartja a generált modellt. A gépalkatrészek ütközésvizsgálata az URDF testeken fut, és minden mozgást söprésként értékel, a találat pedig megnevezi az első érintkezési pontot. A programra továbbra is a gépfájl `travel` értéke a korlát. Az URDF kötés végállásán túlmutató mozgás mechanikai korlátként, a sor megjelölésével meghiúsul, és semmit sem vág vissza a határértékre. A gépfájllal ellentmondó URDF határérték megjegyzést ad.

## Ügynökszerver

A `camcraft-cli mcp` Model Context Protocol szervert indít stdio-n egy MI-ügynök számára; a `--connect <host:port>` a `--mcp-port` kapcsolóval indított, futó ablakhoz kapcsolódik hídként. Erre a fenti példák nem terjednek ki.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
