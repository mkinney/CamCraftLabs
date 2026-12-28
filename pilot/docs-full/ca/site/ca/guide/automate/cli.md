+++
title = "Línia d'ordres"
description = "Processeu projectes i scripts sense finestra, o envieu crides MCP a una finestra en execució."
weight = 1
aliases = ["guide/cli/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

`camcraft-cli` normalment s'executa sense finestra: les mateixes ordres i les mateixes comprovacions del postprocessador que a la finestra, sense interfície gràfica. Amb `--ui`, en canvi, controla una finestra existent. Compileu-lo tal com s'indica a [Instal·lació](@/guide/getting-started/install.md) (la compilació de depuració és `target/debug/camcraft-cli`; la compilació de publicació és `target/release/camcraft-cli`). Els exemples de sortida sense finestra de més avall s'han executat amb la compilació 0.18.0 d'aquest repositori, des de l'arrel del repositori, i la sortida està retallada allà on s'indica. Les línies de registre (marques de temps) s'han abreujat i només en queda el missatge.

<a id="open-a-file-in-the-window"></a>

## Obrir un fitxer a la finestra

Feu servir l'executable d'escriptori `camcraft-ui` per obrir un fitxer des de la línia d'ordres. Això inicia una finestra nova; és independent de la connexió `--ui` a una finestra existent que es descriu més avall.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

La finestra accepta `.stl`, `.obj`, `.step`, `.stp`, dissenys natius de Solidcraft `.sc` i `.solidcraft`, i projectes (`.cc`, o un fitxer `.camproj` més antic). Un model passa per l'ordre d'importació normal; un projecte passa per l'ordre d'obertura normal. El valor d'una opció no es tracta com un camí de fitxer.

Més d'un fitxer, una extensió desconeguda o un camí que no és un fitxer es rebutgen amb un missatge que n'indica el nom (`open refused: ...`). Tot i així, la finestra s'inicia amb un projecte buit. Això no reenvia fitxers a una finestra que ja s'està executant. A macOS, passar el camí al binari funciona; aquesta via d'arguments d'arrencada no admet els esdeveniments de fitxer de `open -a`.

`camcraft-ui --read-only job.cc` obre el projecte només per a lectura. Feu-lo servir per a un exemple inclòs amb l'aplicació, una tasca ja publicada o una còpia de referència en una carpeta compartida. Podeu fer canvis. Save no sobreescriu el fitxer obert: obre Save As. Trieu un camí diferent per escriure la vostra pròpia còpia i continuar editant-la. Triar el fitxer obert a Save As es rebutja. La barra de títol mostra **(read-only)** fins que deseu en un fitxer diferent. Un fitxer de model s'importa com de costum, perquè una importació crea un projecte nou. Un agent obté el mateix resultat amb l'eina MCP `open_project` i `read_only: true`.

## Control d'una finestra en execució

Primer inicieu CamCraft. El mode `--ui` envia les mateixes [eines MCP](@/guide/automate/mcp.md) a aquesta finestra. Cada crida s'executa sobre el document i l'historial de desfer propis de la finestra: els canvis hi apareixen, i **Ctrl+Z** els desfà. Mai no recorre a un document separat sense finestra.

Feu servir aquestes formes d'ordre (no són una sortida capturada):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` llista els identificadors de procés, les versions i els camins dels projectes oberts a partir dels fitxers de detecció. Una finestra que ha fallat pot deixar un fitxer obsolet. Amb diverses finestres, trieu-ne una amb `--window` i el seu identificador de procés o el camí del projecte obert. `call` accepta el nom d'una eina MCP i un objecte JSON opcional. Imprimeix la resposta de l'eina. `mcp` connecta la sessió MCP per stdio d'un agent amb la finestra; no inicia cap altre document. `script` i `process` no admeten `--ui`.

- No hi ha cap finestra en execució (o només hi ha fitxers d'enllaç obsolets o no verificats): sortida 3, sense que s'executi res.
- Diverses finestres sense cap selecció, o arguments no vàlids: sortida 2.
- Una crida a una eina rebutjada: sortida 1.
- Una finestra ocupada amb una altra ordre: sortida 4. L'enllaç atén un sol client alhora. Mentre una ordre activa (com ara un `generate` llarg) o una sessió `--ui mcp` oberta ocupa l'enllaç, una segona connexió `call` o `mcp` espera fins a 5 segons la negociació inicial, imprimeix `is busy with another call (nothing ran)` amb l'identificador de procés i el projecte de la finestra (o `an unsaved document`) i surt amb 4. Espereu que la crida activa s'acabi i torneu-ho a provar, en lloc de reiniciar la finestra o suprimir els fitxers d'enllaç.
- Una crida correcta: sortida 0.

La detecció fa servir la carpeta local d'enllaços de l'usuari actual. No en compartiu els fitxers: contenen el testimoni de connexió. `CAMCRAFT_UI_LINK_DIR` substitueix aquesta carpeta. Una finestra iniciada amb `CAMCRAFT_UI_LINK=off` no té enllaç.

## Ajuda i versió

Feu servir `camcraft-cli help` per obtenir la llista d'ordres, o afegiu `--help` a una ordre per llegir-ne les opcions sense executar-la. `camcraft-cli --ui --help` descriu el mode de finestra activa. La captura antiga sense finestra que hi ha a continuació mostra la pantalla d'ús de la versió 0.18.0, no la llista completa d'ordres actual.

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

## Generar un projecte i passar-lo pel postprocessador

`process` carrega un projecte (`.cc`, o un `.camproj` més antic), en genera les trajectòries de l'eina, fa les mateixes comprovacions que Post i, amb `-o`, escriu el programa NC. Amb `-o`, `--post-option <key=value>` substitueix una opció de l'script del postprocessador; repetiu-lo per a més opcions.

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

Sense `-o` només genera i verifica, sense escriure res (aquí també surt amb 0).

Trieu el postprocessador amb `--cps`: un nom integrat (distingeix entre majúscules i minúscules, tal com apareix a l'error de més avall) o el camí d'un fitxer `.cps`.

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

## Exportar una tasca de simulació

Una tasca de simulació és tot allò que una simulació necessita per a una estacada: la peça, la peça en brut, la subjecció de la peça, les eines i la trajectòria de l'eina planificada de cada operació. És un directori `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` indica l'estacada, i és necessari quan el projecte en té més d'una. El directori ha de ser nou o estar buit. Les trajectòries de l'eina han d'estar generades i actualitzades: `sim-job` no les genera. Sortida: 0 escrit, 1 rebutjat, 2 ús incorrecte.

| Fitxer | Contingut |
|---|---|
| `setup.json` | el manifest, l'origen del decalatge de treball i, per a una caixa o un cilindre, la peça en brut analítica |
| `tools.json` | les eines de les operacions: tipus, part de tall, mànec i portaeines, i l'angle de punta inclòs d'una broca (`tip_angle_deg`) |
| `part.stl` | la peça, orientada tal com la subjecta l'estacada |
| `stock.stl` | la peça en brut, quan no és una caixa alineada amb els eixos ni un cilindre vertical |
| `workholding/NN.stl` | els utillatges de l'estacada i la taula de la màquina |
| `plan/NN.cl` | la trajectòria del centre de l'eina de tall de cada operació, en l'ordre del programa |

Totes les longituds són en mil·límetres en el sistema de coordenades de l'estacada, incloses les altures Z de les trajectòries planificades. Una coordenada del programa és una coordenada de l'estacada menys l'origen del decalatge de treball.

`sim-job` no escriu res i n'indica el motiu quan la tasca no pot reflectir la realitat: una trajectòria de l'eina obsoleta o que falta, l'absència de peça en brut o de peça, material en brut deixat per una estacada anterior, una eina que no sigui una fresa plana, esfèrica o tòrica ni una broca amb punta (es rebutgen la broca de centrar, la broca de fons pla, el mascle de roscar i les altres eines per a forats), una operació de torn, de xapa, de fil, inclinada o d'eix rotatiu, un patró passat pel postprocessador, o un decalatge de treball girat o capgirat. Una tasca descriu la geometria i les trajectòries. No demostra que el programa estigui lliure de col·lisions.

<a id="run-a-script"></a>

## Executar un script

`script` executa una tasca JavaScript (un fitxer `.js` o `.camscript`) mitjançant els verbs de `cam` (tipats a `assets/scripts/cam.d.ts`; un exemple executable és `assets/scripts/example-batch.js`). Tots els canvis al document passen per les mateixes ordres, que es poden desfer, que a la finestra. `cam.log` escriu al registre, i la resposta de l'últim verb de l'script s'imprimeix com a JSON a stdout.

Importar un model i una biblioteca d'eines (`scratch/import.js`):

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

(`cam.log` imprimeix cada argument en una línia pròpia.) `importTools` accepta el mode `"add"`, `"update"` o `"replace"`, `holders` opcional, `format` opcional (`"auto"`, `"camtools"`, `"pathpilot"` o `"hurco"`) i `units` opcional (`"mm"` o `"inch"`). `exportTools` també accepta `format` i `units` opcionals (o detecta els fitxers `.csv` de PathPilot i `.TCM` de Hurco a partir de l'extensió del camí). Una exportació `.TCM` de Hurco rebutja una eina el portaeines de la qual no indica cap longitud de referència (exporteu aquesta eina a `.camtools`). Llegiu [Eines i biblioteques d'eines](@/guide/set-up/tools.md) abans de substituir una biblioteca. Aquesta pàgina explica els formats admesos, els números d'eina i els rebuigs d'importació. Exporteu-ne una còpia abans d'una substitució quan necessiteu conservar la biblioteca actual.

Generar un projecte i passar-lo pel postprocessador (`scratch/job.js`):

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

`cam.save()` sense cap camí desa sobre el fitxer que `cam.load` ha obert. Ho rebutja, i indica el nom del fitxer, quan aquest fitxer al disc ha canviat després de la càrrega o de l'últim desament. Per exemple, l'ha escrit una segona finestra de CamCraft, un `git pull` o un company en una carpeta compartida. Deseu en un camí diferent, o substituïu el fitxer amb `cam.save(null, { overwrite: true })`.

## Codis de sortida

| Codi | Significat | Observat |
|---|---|---|
| 0 | correcte: l'execució ha acabat i, per a `process`, la verificació s'ha superat | totes les execucions anteriors |
| 1 | rebutjat o fallit: una execució del postprocessador rebutjada, un fitxer que falta, un nom de postprocessador desconegut, un error d'script | a continuació |
| 2 | ús incorrecte: cap ordre o una ordre desconeguda, un argument que falta, un fitxer d'script que no es pot llegir, o `--ui` amb diverses finestres i sense `--window` | a continuació |
| 3 | només `--ui`: no ha respost cap finestra en execució (o els fitxers d'enllaç són obsolets o no verificats); no s'ha executat res | mode de finestra activa |
| 4 | només `--ui`: la finestra està ocupada amb una altra crida; no s'ha executat res | mode de finestra activa |

Els rebuigs s'imprimeixen a stderr, i un postprocessament rebutjat no escriu cap fitxer. Quan el filtre del programa o un avís rebutja el postprocessament, stdout també rep una línia JSON: `reason` (el text de stderr) i `findings`. Cada resultat té `op`, `move`, `kind`, `message` i `blocks_post`, tal com els dona l'eina `verify`; un problema del filtre també té `gate_kind`. `kind` és `null` per a un text de l'script del postprocessador. Un rebuig amb només un text, com els de més avall, no imprimeix cap JSON.

Amb `-o`, la resposta JSON de `process` té `post_findings`: els avisos del programa que ha escrit el postprocessador, que no bloquegen res. En un script de tasca, `cam.post` els retorna com a `findings`, i l'error d'un `cam.post` rebutjat també té `findings`.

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

La línia de més amunt sobre l'argument de `script` mostra el text actual.

En un script de shell, comproveu el codi, no el text: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instal·lar l'habilitat per a agents

`camcraft-cli --skill <folder|claude|copilot> install` escriu una habilitat per a agents d'IA que ensenya aquesta línia d'ordres: els modes, els codis de sortida, exemples i el text d'ajuda complet. `folder` escriu `SKILL.md` a la carpeta que indica `--dir`; `claude` escriu `.claude/skills/camcraft-cli/SKILL.md` a la carpeta actual, o a la carpeta personal amb `--user`; `copilot` escriu un fitxer `.github/instructions/camcraft-cli.instructions.md`. `--force` substitueix un fitxer d'habilitat que ja hi sigui.

La instal·lació rebutja un enllaç simbòlic a la carpeta que indiqueu o en qualsevol lloc per sota d'ella, inclosos un enllaç trencat i una unió (junction) de Windows, fins i tot amb `--force`. El diagnòstic indica el camí de l'enllaç. Es permet un enllaç simbòlic per sobre de la carpeta indicada, com ara `/tmp` a macOS. `--force` continua substituint un fitxer normal.

## Comprovar un programa postprocessat amb camcraft-sim

`camcraft-sim` és un programa independent. `camcraft-sim check` torna a llegir un fitxer de codi G generat pel postprocessador i l'avalua respecte de la peça en brut, les eines, el fitxer de descripció de la màquina i els utillatges, sense cap finestra. El codi de sortida és 0 quan totes les comprovacions s'han executat i superat (això requereix `--start`), 1 per a una entrada incorrecta, 2 quan una comprovació ha fallat (cada incidència indica la seva línia NC) i 3 quan una comprovació no s'ha avaluat.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` i cada `--fixture` accepten una caixa `x0,y0,z0,x1,y1,z1` en mm, en el sistema de coordenades del primer decalatge d'origen del programa. `--tools` assigna a cada número d'eina el seu diàmetre en mm, amb paraules opcionals: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` i `holder=<diameter>x<length>`, per exemple `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. La comprovació del capçal dona per fallit cada moviment d'avanç, d'arc o de cicle que talla material en brut mentre el capçal està aturat (no hi ha hagut cap `M3` ni `M4` des de l'inici, o hi ha hagut un `M5` o un canvi d'eina); amb `--dialect haas`, un cicle de roscatge `G84` amb una velocitat superior a zero engega el capçal ell mateix, de manera que els seus moviments es fan amb el capçal girant, i el capçal torna a quedar aturat després del cicle (un `G84` sense cap paraula `S` o amb `S0`, i un `G74`, continuen comptant com a talls amb el capçal aturat); `probe` marca un palpador, que no arrenca material en brut, i eximeix aquesta eina. Un moviment amb el capçal aturat que passa a unes dues cel·les de la peça en brut o menys del material, sense cap tall que la graella de la peça en brut pugui mostrar, s'indica com a no avaluat. `--wcs G54=x,y,z` dona la posició de màquina d'un decalatge d'origen, un per a cada decalatge de G54 a G59. Una comprovació que necessita la posició de màquina d'un decalatge que cap `--wcs` no dona s'indica com a no avaluada. La posició és el lloc del nas del capçal quan és al zero del decalatge: la comprovació hi afegeix tota la longitud de cada eina (llavi, mànec i portaeines). Una eina sense `flute=` o sense `holder=` s'indica com a no avaluada sobre el model de màquina, i també respecte del final de recorregut de Z quan la seva punta no queda més enllà del final de recorregut superior. En un fitxer de màquina sense model URDF, cada línia on G28, G30 o G53 indica una Z s'indica com a no avaluada: el fitxer no dona el final de recorregut del carro Z. `--cell <mm>` defineix la cel·la de la graella de la peça en brut; si no s'especifica, la cel·la es deriva de l'eina més petita. `--passive-m 10,11` (o `M10,M11`) indica els codis M de la màquina que no mouen cap eix, com ara els d'una brida o una porta: cadascun es conserva i no mou res. Es rebutgen els codis que el lector ja coneix (M0 a M9, M30, M88, M89) i també M98 o M99.

**Penetracions rectes.** La comprovació `entry` llegeix cada avanç recte cap avall dins de la peça en brut. Dona fallada, indicant la línia del programa NC, quan l'eina no té tall al centre o quan el forat és més fondo que el llavi. Declareu l'eina amb `center-cut` o `no-center-cut` i amb `flute=` a `--tools`, per exemple `T1=10:flute=20:no-center-cut`; una eina `ball` no necessita cap paraula. Una penetració d'una eina que no els declara s'indica com a no avaluada. També s'indica així una penetració en un fons prim, una vora o una paret que la graella de la peça en brut no pot distingir de l'aire, quan l'eina no la podria fer; un `--cell` més petit llegeix amb més precisió. Una penetració amb A indexat, o després d'un tall amb A indexat, tampoc no s'avalua.

Un avanç cap avall que no és recte només es llegeix en un cas: té una inclinació de més de 30 graus respecte de l'horitzontal i la seva eina declara `no-center-cut` o cap de les dues paraules. Això no és una rampa per a una eina així, i tampoc no és una penetració recta. Quan entra en el material, o s'hi acosta massa per a la graella de la peça en brut, s'indica com a no avaluat, amb la línia del programa NC. Una rampa de pocs graus i una hèlix G2 o G3 no es llegeixen, i la línia PASS de la comprovació ho diu.

La comprovació ha de conèixer la posició des de la qual comença un avanç al llarg de Z: X, Y i Z. No en coneix cap de les tres abans del primer moviment sense `--start`, ni després d'un moviment G28, G30 o G53 en un decalatge d'origen sense `--wcs`. Un eix torna a ser conegut després d'una línia G0 o G1 en G90 que l'indica, i la posició és coneguda quan ho són tots tres. Un avanç al llarg de Z abans d'això s'indica com a no avaluat, amb la línia del programa NC; indiqueu `--wcs` i `--start`, o indiqueu X, Y i Z en moviments d'avanç ràpid abans de la penetració. Un palpador (`probe`) que avança directament contra el material també s'indica com a no avaluat, i no necessita cap paraula `center-cut` ni `flute=`.

### Comprovar respecte d'una tasca de simulació

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Amb `--job`, la peça en brut, les eines, els utillatges i el decalatge d'origen provenen de la tasca de simulació d'una estacada, de manera que `--stock`, `--tools` i `--fixture` es rebutgen. `--job` també accepta directament el projecte `.cc` o `.camproj`, amb `--setup` quan el projecte té diverses estacades: el `camcraft-cli` de la mateixa carpeta que `camcraft-sim` escriu la tasca en una carpeta temporal, que després s'elimina.

La comprovació rebutja un programa que usi un decalatge d'origen diferent del de la tasca, o bé `G10`, `G52` o `G92`. No avalua allò que la tasca no defineix exactament, i ho indica: una peça en brut donada com a malla, una eina sense un portaeines complet, i una tasca sense utillatges o amb una llista d'utillatges que no és completa (una taula de màquina sense cap model d'utillatge és una llista d'aquest tipus). Un utillatge amb una malla que no és tancada s'avalua com la seva capsa contenidora.

El tall d'una broca es calcula amb el con de la punta, en cada penetració del seu cicle fix. Un moviment ràpid que puja en línia recta considera la broca amb aquest con, de manera que la retirada d'un forat no dona cap problema. Qualsevol altre moviment ràpid considera el diàmetre complet de la broca fins a la punta, de manera que pot notificar material que la punta no tocaria, per exemple en un moviment ràpid de tornada cap avall dins d'un forat trepat. Un capçal aturat que només toca un forat trepat no s'avalua. Una eina sense cap tipus indicat a `tools.json` s'avalua com una fresa cilíndrica, esfèrica o tòrica, i una nota l'anomena.

La comprovació `entry` també s'executa sobre una tasca. Una broca de la tasca talla al centre. La tasca no ho declara per a una eina d'un altre tipus, de manera que la seva penetració recta en el material s'indica com a no avaluada.

Un resultat correcte **no** vol dir que el programa coincideixi amb les trajectòries de l'eina planificades de la tasca, ni que respecti la peça: cap de les dues coses no es compara.

L'antiga simulació de la peça en brut sense finestra d'un CLFile ara és `camcraft-sim cl`. `camcraft-sim cl --help` i `camcraft-sim check --help` mostren les opcions de cadascuna.

**Dialectes.** `--dialect` és un d'aquests: `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` o `carvera`; o bé `--post` el pren d'un postprocessador. S'han afegit aquestes regles del lector:

- Un `P` en `G84` és la parada temporitzada al fons del forat roscat en el dialecte FANUC (en els mil·lisegons de la unitat P del seu cicle), el dialecte Tormach i el dialecte LinuxCNC (en segons). La parada temporitzada es manté al llarg de la sèrie de forats, com la dels altres cicles, i el moviment de roscatge amb mascle no canvia. Tots els altres dialectes continuen rebutjant `P` en `G84`, indicant la línia. El nom `linuxcnc` abans corresponia al lector `rs274` simple. Per tant, el dialecte LinuxCNC llegeix el cicle de roscatge amb mascle que escriu `linuxcnc.cps`, i el dialecte Tormach torna a llegir la sortida de roscatge amb mascle de `tormach.cps`.
- `G97` es llegeix en els dialectes LinuxCNC, Tormach i FANUC, on `S` continua en rpm, i en els altres es rebutja indicant-ne el nom. `G92.1` es llegeix en els dialectes RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG i Carvera, i es rebutja en els dialectes FANUC i Haas. El lector comprova `G92.1` respecte de les altres paraules del grup 0, i també un bloc amb dues paraules de mode de capçal. `G96`, `G92`, `G92.2` i `G92.3` es rebutgen indicant-ne el nom. A Carvera, les paraules d'eix en un bloc de restabliment no provoquen cap moviment, i un bloc de restabliment amb un codi de moviment explícit es rebutja. Per tant, el preàmbul que escriu el postprocessador LinuxCNC es torna a llegir sencer.

**Un eix A indexat.** `--indexed-a +X` (o `-X` per al sentit invers) indica que la màquina té un eix A al voltant de X que passa per Y0 Z0 del decalatge d'origen, tal com fan les operacions de 4t eix de CamCraft. Una paraula A sola en un bloc (G0, G1 o cap codi de moviment) gira la peça i no mou cap punt de l'eina; G91 suma a l'angle d'indexació. Un nou angle d'indexació inicia una nova secció. `--stock` defineix la peça en brut a A0. Els moviments tallats amb un angle d'indexació A diferent de 0 s'avaluen respecte de la peça en brut i de la regla del portaeines en el sistema de referència de la peça (una incidència diu, per exemple, "part frame, A90" (sistema de referència de la peça)), i respecte de la cursa en X, Y i Z segons les seves paraules de programa. Els utillatges i el model de màquina no s'avaluen en aquests moviments, i una secció indexada amb un decalatge d'origen que difereix del de la peça en brut en Y o Z s'anomena com a no avaluada en la comprovació de la peça en brut. Es rebutja, indicant la línia, un bloc que tingui una paraula A al costat de X, Y o Z, d'una paraula d'arc, d'un canvi d'eina o d'una paraula de pla, d'unitats o de compensació de la fresa; també un arc o un cicle fix amb un angle d'indexació diferent de 0, i qualsevol paraula B o C.

**Un model de màquina URDF.** `--machine <file.mch>` llegeix el fitxer de màquina. Quan aquest fitxer indica `kinematics.default.urdf`, el model de màquina es construeix a partir del fitxer URDF, que es llegeix de la carpeta del fitxer `.mch`, i les seves malles, de la carpeta del fitxer URDF. El carregador accepta elements (links) de caixa, cilindre, esfera i malla STL o OBJ, converteix els metres a mm i els radians a graus, i posiciona el model segons la lletra d'eix. Un fitxer URDF o una malla que falti, que no es pugui llegir o que no sigui vàlid provoca un rebuig amb el codi de sortida 1, i mai no es recorre al model generat; un `.mch` sense `urdf` conserva el model generat. La comprovació de col·lisió dels components de la màquina s'executa sobre els cossos URDF i avalua cada moviment com un escombrat, i la incidència indica el primer punt de contacte. El `travel` del fitxer de màquina continua sent el límit del programa. Un moviment que sobrepassa el topall d'una unió URDF falla, indicant la línia, com a límit mecànic, i cap valor no es retalla al límit. Un límit URDF que no concorda amb el fitxer de màquina genera una nota.

## Servidor per a agents

`camcraft-cli mcp` inicia un servidor Model Context Protocol a través de stdio per a un agent d'IA; `--connect <host:port>` fa de pont amb una finestra en execució iniciada amb `--mcp-port`. Els exemples anteriors no ho cobreixen.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
