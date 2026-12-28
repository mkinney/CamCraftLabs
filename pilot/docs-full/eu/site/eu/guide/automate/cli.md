+++
title = "Komando-lerroa"
description = "Prozesatu proiektuak eta scriptak leihorik gabe, edo bidali MCP deiak martxan dagoen leiho bati."
weight = 1
aliases = ["guide/cli/"]
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

`camcraft-cli` normalean leihorik gabe exekutatzen da: leihoaren komando berak eta postprozesatzeko ate bera, erabiltzaile-interfazerik gabe. `--ui` aukerarekin, berriz, lehendik dagoen leiho bat kontrolatzen du. Konpilatu [Instalazioa](@/guide/getting-started/install.md) orrian erakusten den bezala (arazketa-konpilazioa `target/debug/camcraft-cli` da; argitalpen-konpilazioa `target/release/camcraft-cli` da). Beheko leihorik gabeko irteera-adibideak biltegi honetako 0.18.0 konpilazioarekin exekutatu ziren, biltegiaren errotik, eta irteera moztuta dago hala adierazten den lekuetan. Erregistro-lerroak (denbora-zigiluak) beren mezura laburtuta daude.

<a id="open-a-file-in-the-window"></a>

## Ireki fitxategi bat leihoan

Erabili `camcraft-ui` mahaigaineko exekutagarria fitxategi bat komando-lerrotik irekitzeko. Honek leiho berri bat abiarazten du; beheraxeago deskribatzen den lehendik dagoen leiho baterako `--ui` konexiotik bereizita dago.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

Leihoak `.stl`, `.obj`, `.step`, `.stp`, `.sc` eta `.solidcraft` Solidcraft diseinu natiboak eta proiektuak (`.cc`, edo `.camproj` fitxategi zaharragoa) onartzen ditu. Modelo bat inportatzeko komando arruntetik pasatzen da; proiektu bat irekitzeko komando arruntetik. Aukera baten balioa ez da fitxategiaren bide-izentzat hartzen.

Fitxategi bat baino gehiago, luzapen ezezagun bat edo fitxategi bat ez den bide-izen bat errefusatu egiten dira, errefusatutakoa izendatzen duen mezu batekin (`open refused: ...`). Leihoa hala ere abiarazten da, proiektu huts batekin. Honek ez dizkio fitxategiak birbidaltzen dagoeneko martxan dagoen leiho bati. macOS-en, bide-izena bitarrari pasatzeak funtzionatzen du; `open -a` fitxategi-gertaerak ez dira onartzen abioko argumentuen bide honetan.

`camcraft-ui --read-only job.cc` komandoak proiektua irakurtzeko soilik irekitzen du. Erabili produktuarekin datorren adibide baterako, argitaratutako lan baterako edo karpeta partekatu bateko erreferentzia-kopia baterako. Aldaketak egin ditzakezu. Save komandoak ez du irekitako fitxategia gainidazten: Save As irekitzen du. Aukeratu beste bide-izen bat zure kopia idazteko eta hura editatzen jarraitzeko. Save As leihoan irekitako fitxategia aukeratzea errefusatu egiten da. Izenburu-barrak **(read-only)** dio beste fitxategi batean gorde arte. Modelo-fitxategi bat beti bezala inportatzen da, inportazio batek proiektu berri bat egiten baitu. Agente batek emaitza bera lortzen du MCPko `open_project` tresnarekin eta `read_only: true` argumentuarekin.

## Kontrolatu martxan dagoen leiho bat

Abiarazi CamCraft lehenik. `--ui` moduak [MCP tresna](@/guide/automate/mcp.md) berberak bidaltzen ditu leiho horretara. Dei bakoitza leihoaren beraren dokumentuan eta desegite-historian exekutatzen da: aldaketak han agertzen dira, eta **Ctrl+Z** sakatuta desegiten dira. Ez du inoiz bereizitako leihorik gabeko dokumentu batera jotzen.

Erabili komando-forma hauek (ez dira jasotako irteerak):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` komandoak prozesuen IDak, bertsioak eta irekitako proiektuen bide-izenak zerrendatzen ditu aurkikuntza-fitxategietatik. Huts egin eta itxi den leiho batek fitxategi zaharkitu bat utz dezake. Hainbat leiho badaude, aukeratu bat `--window` erabiliz, haren prozesu-IDarekin edo irekitako proiektuaren bide-izenarekin. `call` komandoak MCP tresna baten izena eta aukerako JSON objektu bat hartzen ditu. Tresnaren erantzuna inprimatzen du. `mcp` komandoak agente baten stdio MCP saioa leihoarekin lotzen du; ez du beste dokumenturik abiarazten. `script` eta `process` komandoek ez dute `--ui` onartzen.

- Exekutatzen ari den leihorik ez (edo lotura-fitxategi zaharkituak edo frogatu gabeak baino ez): 3 irteera-kodea, ezer exekutatu gabe.
- Hainbat leiho bat aukeratu gabe, edo argumentu baliogabeak: 2 irteera-kodea.
- Baztertutako tresna-dei bat: 1 irteera-kodea.
- Beste komando batekin lanpetuta dagoen leihoa: 4 irteera-kodea. Konexioak bezero bakarra zerbitzatzen du aldi berean. Komando aktibo batek (adibidez, `generate` luze batek) edo irekitako `--ui mcp` saio batek konexioa hartuta duen bitartean, bigarren `call` edo `mcp` konexio batek 5 segundo arte itxaroten du hasierako adostasunerako, `is busy with another call (nothing ran)` inprimatzen du leihoaren prozesu-IDarekin eta proiektuarekin (edo `an unsaved document`), eta 4 kodearekin irteten da. Itxaron dei aktiboa amaitu arte eta saiatu berriro, leihoa berrabiarazi edo lotura-fitxategiak ezabatu beharrean.
- Arrakastaz egindako deia: 0 irteera-kodea.

Aurkikuntzak uneko erabiltzailearen lotura-karpeta lokala erabiltzen du. Ez partekatu haren fitxategiak: konexio-tokena dute. `CAMCRAFT_UI_LINK_DIR` aldagaiak karpeta hori ordezkatzen du. `CAMCRAFT_UI_LINK=off` ezarpenarekin abiarazitako leihoak ez du loturarik.

## Laguntza eta bertsioa

Erabili `camcraft-cli help` komandoen zerrenda ikusteko, edo gehitu `--help` komando bati haren aukerak irakurtzeko, komandoa exekutatu gabe. `camcraft-cli --ui --help` komandoak leiho biziaren modua deskribatzen du. Beheko leihorik gabeko irteera zaharragoak 0.18.0 bertsioaren erabilera-pantaila erakusten du, ez uneko komando-zerrenda osoa.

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

## Sortu eta postprozesatu proiektu bat

`process` komandoak proiektu bat kargatzen du (`.cc`, edo `.camproj` zaharrago bat), haren erremintaren ibilbideak sortzen ditu, Post-ek egiten dituen egiaztapen berberak egiten ditu eta, `-o` emanez gero, NC programa idazten du. `-o` erabilita, `--post-option <key=value>` aukerak postprozesatzailearen scriptaren aukera bat gainidazten du; errepikatu aukera gehiagotarako.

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

`-o` gabe, sortu eta egiaztatu baino ez du egiten, ezer idatzi gabe (0 irteera-kodea hemen ere).

Aukeratu postprozesatzailea `--cps` erabiliz: barneko izen bat (maiuskulak eta minuskulak bereizten dira, beheko errorean zerrendatzen den bezala) edo `.cps` fitxategi baten bide-izena.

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

## Esportatu simulazio-lan bat

Simulazio-lana da simulazio batek lotura baterako behar duena: pieza, pieza gordina, piezaren lotura-sistema, erremintak eta eragiketa bakoitzaren planifikatutako erremintaren ibilbidea. `camcraft.sim-bundle.v1` direktorio bat da.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` aukerak lotura izendatzen du, eta beharrezkoa da proiektuak bat baino gehiago dituenean. Direktorioak berria edo hutsa izan behar du. Erremintaren ibilbideek sortuta eta eguneratuta egon behar dute: `sim-job` komandoak ez ditu sortzen. Irteera-kodea: 0 idatzita, 1 baztertuta, 2 erabilera-errorea.

| Fitxategia | Edukia |
|---|---|
| `setup.json` | manifestua, piezaren zero-puntuaren jatorria eta, kutxa edo zilindro baterako, pieza gordin analitikoa |
| `tools.json` | eragiketen erremintak: mota, ebakitzailea, kirtena eta erreminta-etxea, eta barauts baten puntako angelu osoa (`tip_angle_deg`) |
| `part.stl` | pieza, loturak eusten duen moduan biratuta |
| `stock.stl` | pieza gordina, ez denean ardatzekiko lerrokatutako kutxa bat edo zilindro zut bat |
| `workholding/NN.stl` | loturaren pieza-euskarriak eta makinaren mahaia |
| `plan/NN.cl` | eragiketa bakoitzaren ebakitzaile-zentroaren ibilbidea, programaren ordenan |

Luzera guztiak milimetrotan daude loturaren erreferentzia-sisteman, planaren Z altuerak barne. Programaren koordenatu bat loturaren koordenatua ken piezaren zero-puntuaren jatorria da.

`sim-job` komandoak ez du ezer idazten, eta arrazoia adierazten du, lanak egia adierazi ezin duenean: erremintaren ibilbide zaharkitua edo falta dena, pieza gordinik edo piezarik eza, aurreko lotura batek utzitako materiala, fresa zilindriko, esferiko edo torikoa edo punta-barautsa ez den erreminta bat (zentratzeko barautsa, hondo lauko barautsa, hariztatzeko ardatza eta zuloetarako gainerako erremintak baztertu egiten dira), tornuko, xaflako, hari bidezko, inklinatutako edo ardatz birakariko eragiketa bat, postprozesatutako eredu errepikatu bat, edo biratutako edo iraulitako piezaren zero-puntu bat. Lan batek geometria eta ibilbideak adierazten ditu. Ez du frogatzen programa talkarik gabea denik.

<a id="run-a-script"></a>

## Exekutatu script bat

`script` komandoak JavaScript lan bat (`.js` edo `.camscript` fitxategi bat) exekutatzen du `cam` aginduen bidez (motak hemen definituta: `assets/scripts/cam.d.ts`; exekuta daitekeen adibide bat: `assets/scripts/example-batch.js`). Ereduaren aldaketa oro leihoak erabiltzen dituen komando desegingarri berberen bidez egiten da. `cam.log` aginduak erregistroan idazten du, eta scriptaren azken aginduaren erantzuna JSON gisa inprimatzen da stdout-en.

Inportatu eredu bat eta erreminta-liburutegi bat (`scratch/import.js`):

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

(`cam.log` aginduak argumentu bakoitza bere lerroan inprimatzen du.) `importTools` aginduak hauek hartzen ditu: modua (`"add"`, `"update"` edo `"replace"`), aukerako `holders`, aukerako `format` (`"auto"`, `"camtools"`, `"pathpilot"` edo `"hurco"`) eta aukerako `units` (`"mm"` edo `"inch"`). `exportTools` aginduak ere aukerako `format` eta `units` hartzen ditu (edo PathPilot-en `.csv` eta Hurco-ren `.TCM` detektatzen ditu bide-izenaren luzapenetik). Hurco-ren `.TCM` esportazio batek errefusatu egiten du erreminta-etxeak galga-luzerarik adierazten ez duen erreminta (esportatu halako erreminta `.camtools` formatura). Irakurri [Erremintak eta erreminta-liburutegiak](@/guide/set-up/tools.md) liburutegi bat ordeztu aurretik. Orri horrek onartzen diren formatuak, erreminta-zenbakiak eta inportazioa baztertzeko kasuak azaltzen ditu. Uneko liburutegia gorde behar baduzu, esportatu kopia bat ordeztu aurretik.

Sortu eta postprozesatu proiektu bat (`scratch/job.js`):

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

`cam.save()` aginduak, bide-izenik gabe, `cam.load` aginduak irekitako fitxategiaren gainean gordetzen du. Uko egiten dio, eta fitxategia izendatzen du, diskoko fitxategi hori kargatu edo azkenekoz gorde ondoren aldatu bada. Adibidez, bigarren CamCraft leiho batek, `git pull` batek edo karpeta partekatu bateko lankide batek idatzi du. Gorde beste bide-izen batean, edo ordeztu fitxategia `cam.save(null, { overwrite: true })` erabiliz.

## Irteera-kodeak

| Kodea | Esanahia | Non ikusi den |
|---|---|---|
| 0 | onartua: exekuzioa amaitu da eta, `process` komandoaren kasuan, ondo egiaztatu da | goiko exekuzio guztiak |
| 1 | baztertua edo huts egin du: baztertutako postprozesatzea, falta den fitxategia, postprozesatzaile-izen ezezaguna, script-errorea | behean |
| 2 | erabilera-errorea: komandorik ez edo komando ezezaguna, falta den argumentua, irakurri ezin den script-fitxategia, edo `--ui` hainbat leihorekin eta `--window` gabe | behean |
| 3 | `--ui` erabiltzean soilik: exekutatzen ari den leiho batek ere ez du erantzun (edo lotura-fitxategiak zaharkituta edo frogatu gabe daude); ez da ezer exekutatu | leiho biziaren modua |
| 4 | `--ui` erabiltzean soilik: leihoa beste dei batekin lanpetuta dago; ez da ezer exekutatu | leiho biziaren modua |

Errefusak stderr irteeran inprimatzen dira, eta errefusatutako postprozesatze batek ez du fitxategirik idazten. CNC programaren ateak edo abisu batek postprozesatzea errefusatzen duenean, stdout irteerak JSON lerro bat ere jasotzen du: `reason` (stderr irteerako testua) eta `findings`. Aurkikuntza bakoitzak `op`, `move`, `kind`, `message` eta `blocks_post` ditu, `verify` tresnak ematen dituen bezala; atearen arazo batek `gate_kind` ere badu. `kind` eremua `null` da postprozesatzaile-scriptaren testu baterako. Testu bat soilik duen errefusak, beheko horiek bezalakoak, ez du JSONik inprimatzen.

`-o` aukerarekin, `process` aginduaren JSON erantzunak `post_findings` du: postprozesatzaileak idatzi duen irteeraren abisuak, ezer blokeatzen ez dutenak. Lan-script batean, `cam.post` funtzioak `findings` gisa itzultzen ditu, eta errefusatutako `cam.post` baten erroreak ere `findings` du.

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

Goiko `script` argumentuaren lerroak uneko testua erakusten du.

Shell script batean, egiaztatu kodea, ez testua: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalatu agentearen trebetasuna

`camcraft-cli --skill <folder|claude|copilot> install` komandoak komando-lerro hau irakasten duen AI agentearen trebetasun bat idazten du: moduak, irteera-kodeak, adibideak eta laguntza-testu osoa. `folder` aukerak `SKILL.md` idazten du `--dir` aukerak izendatzen duen karpetan; `claude` aukerak `.claude/skills/camcraft-cli/SKILL.md` idazten du uneko karpetan, edo hasierako karpetan `--user` erabilita; `copilot` aukerak `.github/instructions/camcraft-cli.instructions.md` fitxategi bat idazten du. `--force` aukerak lehendik dagoen trebetasun-fitxategia ordezten du.

Instalazioak uko egiten die izendatzen duzun karpetan edo haren azpiko edozein lekutan dauden esteka sinbolikoei, helbururik gabeko estekak eta Windows-eko junction-ak barne, baita `--force` erabilita ere. Diagnostiko-mezuak estekaren bide-izena ematen du. Izendatutako karpetaren gainetik dagoen esteka sinbolikoa onartzen da, esaterako `/tmp` macOS-en. `--force` aukerak fitxategi arrunt bat ordezten du oraindik.

## Egiaztatu postprozesatutako programa bat camcraft-sim erabiliz

`camcraft-sim` programa independentea da. `camcraft-sim check` komandoak postprozesatutako G kodeko fitxategi bat berriro irakurtzen du eta pieza gordinaren, erreminten, makinaren fitxategiaren eta pieza-euskarrien arabera epaitzen du, leihorik gabe. Haren irteera-kodea 0 da egiaztapen guztiak exekutatu eta gainditu direnean (horretarako `--start` behar da), 1 sarrera okerra denean, 2 egiaztapen batek huts egin duenean (aurkikuntza bakoitzak bere NC lerroa adierazten du) eta 3 egiaztapen bat epaitu ez denean.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` aukerak eta `--fixture` bakoitzak `x0,y0,z0,x1,y1,z1` kutxa bat hartzen dute mm-tan, CNC programak erabiltzen duen lehen zero-puntuaren (piezaren zero-puntuaren) erreferentzia-sisteman. `--tools` aukerak erreminta-zenbaki bakoitzari bere diametroa esleitzen dio mm-tan, aukerako hitz hauekin: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` eta `holder=<diameter>x<length>`, adibidez `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. Ardatz nagusiaren egiaztapenak huts gisa markatzen du ardatz nagusia geldirik dagoela pieza gordina ebakitzen duen aitzinapen-, arku- edo ziklo-mugimendu oro (hasieratik, `M5` batetik edo erreminta-aldaketa batetik ez da `M3` edo `M4` agindurik egon); `--dialect haas` erabilita, zero baino abiadura handiagoa duen `G84` hariztatze-ziklo batek berak abiarazten du ardatz nagusia, beraz haren mugimenduek ardatz nagusia biratzen dute, eta ardatz nagusia berriro geldirik geratzen da zikloaren ondoren (`S` hitzik gabeko edo `S0` duen `G84` bat, eta `G74` bat, ardatz nagusia geldirik egindako ebaketatzat hartzen dira oraindik); `probe` hitzak ukipen-zunda bat markatzen du, materialik kentzen ez duena, eta erreminta hori salbuesten du. Ardatz nagusia geldirik dagoela materialetik gehienez pieza gordinaren bi gelaxka inguruko distantziara igarotzen den mugimendua, pieza gordinaren saretak erakuts dezakeen ebaketarik egin gabe, epaitu gabe gisa adierazten da. `--wcs G54=x,y,z` aukerak piezaren zero-puntu baten makina-posizioa ematen du, bat G54 kodetik G59 kodera bitarteko zero-puntu bakoitzeko. `--wcs` aukerak ematen ez duen zero-puntu baten makina-posizioa behar duen egiaztapena epaitu gabe gisa adierazten da. Posizio hori ardatz nagusiaren puntaren lekua da zero-puntuaren zeroan dagoenean: egiaztapenak erreminta bakoitzaren luzera osoa gehitzen du (ildaska, kirtena eta erreminta-etxea). `flute=` edo `holder=` ez duen erreminta epaitu gabe gisa adierazten da makina-ereduan, eta Z ardatzaren ibiltartearen mugan, haren punta goiko mugatik harago ez badago. URDF eredurik ez duen makina-fitxategi batean, G28, G30 edo G53 kodeek Z bat adierazten duten lerro bakoitza epaitu gabe gisa adierazten da: fitxategiak ez du Z ardatzaren orgaren ibiltartearen muga ematen. `--cell <mm>` aukerak pieza gordinaren saretaren gelaxka ezartzen du; hura gabe, gelaxka erreminta txikienetik ateratzen da. `--passive-m 10,11` (edo `M10,M11`) aukerak ardatzik mugitzen ez duten makinaren M kodeak izendatzen ditu, hala nola brida bat edo ate bat: bakoitza mantendu egiten da eta ez du ezer mugitzen. Irakurleak dagoeneko ezagutzen duen kode bat (M0 kodetik M9 kodera, M30, M88, M89) eta M98 edo M99 baztertu egiten dira.

**Murgiltze zuzenak.** `entry` egiaztapenak pieza gordinean beherako aitzinapen-mugimendu zuzen bakoitza irakurtzen du. Huts egiten du, NC lerroaren arabera, erremintak erdigunean ebaketa-ahorik ez duenean edo zuloa ildaskak baino sakonagoa denean. Adierazi erreminta `center-cut` edo `no-center-cut` hitzarekin eta `flute=` bidez `--tools` aukeran, adibidez `T1=10:flute=20:no-center-cut`; `ball` motako erreminta batek ez du hitzik behar. Horiek adierazten ez dituen erreminta baten murgiltzea epaitu gabe gisa adierazten da. Gauza bera gertatzen da pieza gordinaren saretak airetik bereizi ezin duen hondo mehe, ertz edo horma batean egindako murgiltzearekin, erremintak murgiltze hori egin ezin duenean; `--cell` txikiago batek xehetasun handiagoz irakurtzen du. A indexatu batean egindako murgiltzea, edo halako batean egindako ebaketa baten ondorengoa, ere ez da epaitzen.

Zuzena ez den beherako aitzinapen-mugimendu bat kasu bakarrean irakurtzen da: horizontaletik 30 gradu baino aldapatsuagoa da, eta haren erremintak `no-center-cut` adierazten du edo bi hitzetako bat ere ez. Halako erreminta batentzat hori ez da arrapala bat, eta ez da murgiltze zuzen bat. Materialean sartzen denean, edo pieza gordinaren saretarako hurbilegi iristen denean, epaitu gabe gisa adierazten da, NC lerroaren arabera. Gradu gutxiko arrapala bat eta G2 edo G3 helize bat ez dira irakurtzen, eta egiaztapenaren PASS lerroak hala dio.

Egiaztapenak jakin behar du Z-ren norabideko aitzinapen-mugimendu bat zein posiziotatik abiatzen den: X, Y eta Z. Hiruretako bat ere ez du ezagutzen `--start` gabeko lehen mugimenduaren aurretik, eta `--wcs` aukerarik ez duen piezaren zero-puntu batean egindako G28, G30 edo G53 mugimendu baten ondoren. Ardatz bat berriro ezagutzen da hura adierazten duen G90 moduko G0 edo G1 lerro baten ondoren, eta posizioa ezaguna da hirurak ezagutzen direnean. Hori baino lehen Z-ren norabidean egindako aitzinapen-mugimendua epaitu gabe gisa adierazten da, NC lerroaren arabera; eman `--wcs` eta `--start`, edo adierazi X, Y eta Z abiadura handiko mugimenduetan murgiltzearen aurretik. Zuzenean materialean aitzinatzen den ukipen-zunda (`probe`) ere epaitu gabe gisa adierazten da, eta ez du `center-cut` edo `flute=` hitzik behar.

### Egiaztatu simulazio-lan baten arabera

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

`--job` erabiliz gero, pieza gordina, erremintak, pieza-euskarriak eta piezaren zero-puntua lotura bakar baten simulazio-lanetik datoz; beraz, `--stock`, `--tools` eta `--fixture` errefusatu egiten dira. `--job` aukerak `.cc` edo `.camproj` proiektua bera ere onartzen du, `--setup` aukerarekin proiektuak hainbat lotura dituenean: `camcraft-sim` dagoen karpeta berean dagoen `camcraft-cli` programak lana aldi baterako karpeta batean idazten du, eta karpeta hori ezabatu egiten da.

Egiaztapenak errefusatu egiten du lanarena ez den beste piezaren zero-puntu bat, edo `G10`, `G52` edo `G92`, erabiltzen duen programa. Ez du ebaluatzen lanak zehazki adierazten ez duena, eta hala jakinarazten du: sare gisa emandako pieza gordina, erreminta-etxe osorik gabeko erreminta, eta pieza-euskarririk ez duen edo pieza-euskarrien zerrenda osatu gabea duen lana (pieza-euskarriaren eredurik gabeko makina-mahaia halako zerrenda bat da). Sarea itxita ez duen pieza-euskarria bere muga-kutxa gisa ebaluatzen da.

Barautsaren ebaketa haren muturreko konoarekin egiten da, ziklo finkoaren etenkako sartze bakoitzean. Zuzenean gora doan abiadura handiko desplazamenduak barautsa kono horrekin hartzen du kontuan; beraz, zulotik atzera ateratzea garbia da. Abiadura handiko gainerako desplazamendu guztiek barautsaren diametro osoa hartzen dute kontuan muturreraino; beraz, muturrak ukituko ez lukeen materiala jakinaraz dezakete, adibidez zulatutako zulo batera abiadura handiz berriro jaistean. Zulatutako zulo bat ukitu besterik egiten ez duen ardatz nagusi geldia ez da ebaluatzen. `tools.json` fitxategian mota adierazita ez duen erreminta mutur lauko, bola-muturreko edo ertz biribileko fresa gisa ebaluatzen da, eta ohar batek haren izena ematen du.

`entry` egiaztapena lan batean ere exekutatzen da. Laneko barauts batek erdigunean egiten du ebaketa. Lanak ez du hori adierazten beste mota bateko erreminta baterako; beraz, materialean egiten duen murgiltze zuzena epaitu gabe gisa adierazten da.

Egiaztapena gainditzeak **ez** du esan nahi programa bat datorrenik lanaren erreminta-ibilbide planifikatuekin, ezta pieza errespetatzen duenik ere: ez bata ez bestea ez dira alderatzen.

CLFile baten pieza gordinaren simulazio zaharragoa, leihorik gabea, `camcraft-sim cl` da orain. `camcraft-sim cl --help` eta `camcraft-sim check --help` komandoek bakoitzaren aukerak bistaratzen dituzte.

**Dialektoak.** `--dialect` aukeraren balioa hauetako bat da: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` edo `carvera`; bestela, `--post` aukerak postprozesatzaile batetik hartzen du. Irakurgailuaren arau hauek gehitu dira:

- `G84` blokeko `P` hariztatutako zuloaren hondoko geldialdia da FANUC dialektoan (bere zikloaren P unitateko milisegundotan), Tormach dialektoan eta LinuxCNC dialektoan (segundotan). Geldialdia zulo-serie osoan mantentzen da, beste zikloetako geldialdia bezala, eta hariztatze-mugimendua ez da aldatzen. Gainerako dialekto guztiek `G84` blokeko `P` errefusatzen dute oraindik, lerroa adierazita. `linuxcnc` izena lehen `rs274` irakurgailu arruntari zegokion. Beraz, LinuxCNC dialektoak `linuxcnc.cps` postprozesatzaileak idazten duen hariztatze-zikloa irakurtzen du, eta Tormach dialektoak `tormach.cps` postprozesatzailearen hariztatze-irteera berriro irakurtzen du.
- `G97` LinuxCNC, Tormach eta FANUC dialektoetan irakurtzen da, non `S` balioa rpm-tan mantentzen den, eta gainerakoetan errefusatu egiten da, mezuan haren izena aipatuta. `G92.1` RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG eta Carvera dialektoetan irakurtzen da, eta FANUC eta Haas dialektoetan errefusatu egiten da. Irakurgailuak `G92.1` egiaztatzen du 0 taldeko gainerako hitzekin alderatuta, eta, horrez gain, ardatz nagusiaren moduko bi hitz dituen blokea ere egiaztatzen du. `G96`, `G92`, `G92.2` eta `G92.3` errefusatu egiten dira, mezuan haien izena aipatuta. Carveran, berrezartze-bloke bateko ardatz-hitzek ez dute mugimendurik eragiten, eta mugimendu-kode esplizitua duen berrezartze-blokea errefusatu egiten da. Beraz, LinuxCNC postprozesatzaileak idazten duen hasierako atala osorik irakurtzen da berriro.

**A ardatz indexatua.** `--indexed-a +X` aukerak (edo `-X` aukerak alderantzizko noranzkorako) adierazten du makinak A ardatz bat duela X inguruan, piezaren zero-puntuaren Y0 Z0 puntutik igarotzen dena, CamCraft-en 4. ardatzeko eragiketek egiten duten bezala. Bloke batean bakarrik dagoen A hitzak (G0, G1 edo mugimendu-koderik gabe) pieza biratzen du eta ez du erremintaren punturik mugitzen; G91 moduan, balioa indizeari gehitzen zaio. Indize berri batek atal berri bat hasten du. `--stock` aukerak pieza gordina A0 posizioan adierazten du. 0 ez den A indize batean ebakitzen duten mugimenduak pieza gordinaren eta erreminta-etxearen arauaren arabera ebaluatzen dira piezaren koordenatu-sisteman (aurkikuntza batek, adibidez, "part frame, A90" dio), eta X, Y eta Z ibiltarteen arabera, programako hitzen balioekin. Pieza-euskarriak eta makina-eredua ez dira mugimendu horietan ebaluatzen, eta piezaren zero-puntua Y edo Z ardatzean pieza gordinarenaren desberdina duen atal indexatua pieza gordinaren egiaztapenean ebaluatu gabe gisa izendatzen da. Errefusatu egiten dira, lerroa adierazita: A hitza X, Y edo Z hitzekin, arku-hitz batekin, erreminta-aldaketa batekin edo plano-, unitate- edo erremintaren konpentsazio-hitz batekin batera duen blokea; 0 ez den indize batean dagoen arku edo ziklo finko bat; eta edozein B edo C hitz.

**URDF makina-eredu bat.** `--machine <file.mch>` aukerak makina-fitxategia irakurtzen du. Fitxategi horrek `kinematics.default.urdf` adierazten duenean, makina-eredua URDF fitxategitik eraikitzen da; fitxategi hori `.mch` fitxategiaren karpetatik irakurtzen da, eta haren sareak URDF fitxategiaren karpetatik. Kargatzaileak kutxa, zilindro, esfera eta STL edo OBJ sare motako gorputzak (link) onartzen ditu, metroak mm bihurtzen ditu eta radianak gradu, eta eredua ardatz-letraren arabera kokatzen du. URDF fitxategi edo sare bat falta bada, irakurri ezin bada edo baliogabea bada, 1 irteera-kodearekin errefusatzen da, eta ez da inoiz sortutako eredura itzultzen; `urdf` gabeko `.mch` fitxategi batek sortutako eredua mantentzen du. Makinaren atalen talken egiaztapena URDF gorputzekin egiten da eta mugimendu bakoitza ekortze gisa ebaluatzen du, eta aurkikuntza batek lehen kontaktu-puntua adierazten du. Makina-fitxategiko `travel` balioa da oraindik programaren muga. URDF juntura baten gelditze-muga gainditzen duen mugimenduak huts egiten du, lerroa adierazita, muga mekaniko gisa, eta ez da ezer mugara doitzen. Makina-fitxategiarekin bat ez datorren URDF muga batek ohar bat sortzen du.

## Agente-zerbitzaria

`camcraft-cli mcp` komandoak Model Context Protocol zerbitzari bat abiarazten du stdio bidez AA agente batentzat; `--connect <host:port>` aukerak `--mcp-port` aukerarekin abiarazitako eta martxan dagoen leiho batera konektatzen du. Goiko adibideek ez dute hori jasotzen.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=eu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
