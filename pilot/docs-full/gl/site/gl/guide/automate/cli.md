+++
title = "Liña de ordes"
description = "Procese proxectos e scripts sen xanela, ou envíe chamadas MCP a unha xanela en execución."
weight = 1
aliases = ["guide/cli/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

`camcraft-cli` execútase normalmente sen interface gráfica: as mesmas ordes e a mesma comprobación previa ao posprocesado que na xanela, sen interface de usuario. Con `--ui`, controla no seu lugar unha xanela existente. Compíleo como se indica en [Instalación](@/guide/getting-started/install.md) (unha compilación de depuración é `target/debug/camcraft-cli`; unha compilación de publicación é `target/release/camcraft-cli`). Os exemplos de saída sen interface de abaixo executáronse coa compilación 0.18.0 deste repositorio, desde a raíz do repositorio, e a saída está recortada onde se indica. As liñas de rexistro (marcas de tempo) están abreviadas á súa mensaxe.

<a id="open-a-file-in-the-window"></a>

## Abrir un ficheiro na xanela

Use o executable de escritorio `camcraft-ui` para abrir un ficheiro desde a liña de ordes. Isto inicia unha xanela nova; é algo distinto da conexión `--ui` a unha xanela existente que se describe máis abaixo.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

A xanela acepta `.stl`, `.obj`, `.step`, `.stp`, deseños nativos de Solidcraft `.sc` e `.solidcraft`, e proxectos (`.cc`, ou un ficheiro `.camproj` antigo). Un modelo pasa pola orde de importación normal; un proxecto pasa pola orde de apertura normal. O valor dunha opción non se trata como unha ruta de ficheiro.

Máis dun ficheiro, unha extensión descoñecida ou unha ruta que non é un ficheiro rexéitanse cunha mensaxe que os nomea (`open refused: ...`). A xanela iníciase de todos os xeitos cun proxecto baleiro. Isto non reenvía ficheiros a unha xanela que xa estea en execución. En macOS, funciona pasar a ruta ao binario; esta vía de argumentos de arranque non admite os eventos de ficheiro de `open -a`.

`camcraft-ui --read-only job.cc` abre o proxecto en modo de só lectura. Úseo para un exemplo incluído, un traballo liberado ou unha copia de referencia nun cartafol compartido. Pode facer cambios. Save non sobrescribe o ficheiro aberto: abre Save As. Escolla unha ruta diferente para gravar a súa propia copia e seguir editándoa. Se escolle o ficheiro aberto en Save As, rexéitase. A barra de título indica **(read-only)** ata que garde nun ficheiro diferente. Un ficheiro de modelo impórtase como de costume, porque unha importación crea un proxecto novo. Un axente obtén o mesmo resultado coa ferramenta MCP `open_project` e `read_only: true`.

## Controlar unha xanela en execución

Primeiro inicie CamCraft. A vía `--ui` envía as mesmas [ferramentas MCP](@/guide/automate/mcp.md) a esa xanela. Cada chamada execútase sobre o propio documento e o historial de desfacer da xanela: os cambios aparecen alí, e **Ctrl+Z** desfainos. Nunca recorre como alternativa a un documento separado sen xanela.

Use estas formas de comando (non son unha saída capturada):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` lista os ID de proceso, as versións e as rutas dos proxectos abertos a partir dos ficheiros de descubrimento. Unha xanela que fallou pode deixar un ficheiro obsoleto. Se hai varias xanelas, escolla unha con `--window` e o seu ID de proceso ou a ruta do proxecto aberto. `call` recibe o nome dunha ferramenta MCP e un obxecto JSON opcional. Imprime a resposta da ferramenta. `mcp` fai de ponte entre a sesión MCP por stdio dun axente e a xanela; non inicia outro documento. `script` e `process` non admiten `--ui`.

- Non hai ningunha xanela en execución (ou só hai ficheiros de ligazón obsoletos ou non comprobados): código de saída 3, sen executar nada.
- Varias xanelas sen unha selección, ou argumentos non válidos: código de saída 2.
- Unha chamada a unha ferramenta rexeitada: código de saída 1.
- Unha xanela ocupada con outro comando: código de saída 4. A ligazón atende un só cliente á vez. Mentres un comando activo (como un `generate` longo) ou unha sesión `--ui mcp` aberta ocupa a ligazón, unha segunda conexión `call` ou `mcp` agarda ata 5 segundos polo establecemento da comunicación, imprime `is busy with another call (nothing ran)` co ID de proceso e o proxecto da xanela (ou `an unsaved document`) e sae co código 4. Agarde a que remate a chamada activa e volva tentalo, en lugar de reiniciar a xanela ou eliminar os ficheiros de ligazón.
- Unha chamada correcta: código de saída 0.

O descubrimento usa o cartafol local de ligazóns do usuario actual. Non comparta os seus ficheiros: conteñen o token de conexión. `CAMCRAFT_UI_LINK_DIR` substitúe ese cartafol por outro. Unha xanela iniciada con `CAMCRAFT_UI_LINK=off` non ten ligazón.

## Axuda e versión

Use `camcraft-cli help` para obter a lista de comandos, ou engada `--help` a un comando para ler as súas opcións sen executalo. `camcraft-cli --ui --help` describe a vía da xanela activa. A captura máis antiga sen xanela que aparece abaixo mostra a pantalla de uso da versión 0.18.0, non a lista completa de comandos actual.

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

## Xerar e posprocesar un proxecto

`process` carga un proxecto (`.cc`, ou un `.camproj` máis antigo), xera as súas traxectorias de ferramenta, executa as mesmas comprobacións que Post e, con `-o`, escribe o programa NC. Con `-o`, `--post-option <key=value>` substitúe unha opción do script do posprocesador; repítao para cambiar máis opcións.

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

Sen `-o` só xera e verifica, sen escribir nada (aquí tamén co código de saída 0).

Escolla o posprocesador con `--cps`: un nome integrado (distingue maiúsculas e minúsculas, tal como aparece no erro de abaixo) ou a ruta dun ficheiro `.cps`.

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

## Exportar un traballo de simulación

Un traballo de simulación é o que unha simulación necesita para un amarre: a peza, a peza en bruto, a suxeición de pezas, as ferramentas e a traxectoria de ferramenta planificada de cada operación. É un directorio `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` indica o nome do amarre, e é necesario cando o proxecto ten máis dun. O directorio debe ser novo ou estar baleiro. As traxectorias de ferramenta deben estar xeradas e actualizadas: `sim-job` non as xera. Código de saída: 0 escrito, 1 rexeitado, 2 uso incorrecto.

| Ficheiro | Contido |
|---|---|
| `setup.json` | o manifesto, a orixe do cero peza e, para unha caixa ou un cilindro, a peza en bruto analítica |
| `tools.json` | as ferramentas das operacións: tipo, parte cortante, mango e portaferramentas, e o ángulo total da punta dunha broca (`tip_angle_deg`) |
| `part.stl` | a peza, xirada tal como a suxeita o amarre |
| `stock.stl` | a peza en bruto, cando non é unha caixa aliñada cos eixes nin un cilindro vertical |
| `workholding/NN.stl` | os útiles de suxeición do amarre e a mesa da máquina |
| `plan/NN.cl` | a traxectoria do centro da ferramenta de cada operación, na orde do programa |

Todas as lonxitudes están en milímetros no sistema de referencia do amarre, incluídas as alturas Z do plan. Unha coordenada do programa é unha coordenada do amarre menos a orixe do cero peza.

`sim-job` non escribe nada e indica o motivo cando o traballo non pode reflectir a realidade: unha traxectoria de ferramenta obsoleta ou ausente, a falta de peza en bruto ou de peza, o material en bruto deixado por un amarre anterior, unha ferramenta distinta dunha fresa cilíndrica, esférica ou tórica ou dunha broca con punta (rexéitanse unha broca curta de punteado, unha broca de fondo plano, un macho e as demais ferramentas para furados), unha operación de torno, de chapa, de fío, inclinada ou con eixe rotativo, un patrón posprocesado, ou un cero peza rotado ou invertido. Un traballo declara a xeometría e as traxectorias. Non é unha proba de que o programa estea libre de colisións.

<a id="run-a-script"></a>

## Executar un script

`script` executa un traballo en JavaScript (un ficheiro `.js` ou `.camscript`) mediante os verbos `cam` (cos tipos declarados en `assets/scripts/cam.d.ts`; un exemplo executable é `assets/scripts/example-batch.js`). Todo cambio no modelo de datos pasa polos mesmos comandos que se poden desfacer que na xanela. `cam.log` escribe no rexistro, e a resposta do último verbo do script imprímese como JSON en stdout.

Importar un modelo e unha biblioteca de ferramentas (`scratch/import.js`):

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

(`cam.log` imprime cada argumento na súa propia liña.) `importTools` admite o modo `"add"`, `"update"` ou `"replace"`, `holders` opcional, `format` opcional (`"auto"`, `"camtools"`, `"pathpilot"` ou `"hurco"`) e `units` opcional (`"mm"` ou `"inch"`). `exportTools` tamén admite `format` e `units` opcionais (ou detecta os formatos `.csv` de PathPilot e `.TCM` de Hurco a partir da extensión da ruta). Unha exportación `.TCM` de Hurco rexeita unha ferramenta cuxo portaferramentas non indica ningunha lonxitude de referencia (exporte esa ferramenta a `.camtools`). Lea [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md) antes de substituír unha biblioteca. Esa páxina explica os formatos admitidos, os números de ferramenta e os rexeitamentos na importación. Exporte unha copia antes dunha substitución cando necesite conservar a biblioteca actual.

Xerar e posprocesar un proxecto (`scratch/job.js`):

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

`cam.save()` sen unha ruta garda sobre o ficheiro que abriu `cam.load`. Rexeita facelo, e nomea o ficheiro, cando ese ficheiro cambiou no disco despois da carga ou do último gardado. Por exemplo, escribiuno unha segunda xanela de CamCraft, un `git pull` ou un compañeiro nun cartafol compartido. Garde nunha ruta distinta, ou substitúa o ficheiro con `cam.save(null, { overwrite: true })`.

## Códigos de saída

| Código | Significado | Observado |
|---|---|---|
| 0 | correcto: a execución rematou e, para `process`, superouse o paso de verificar | todas as execucións anteriores |
| 1 | rexeitado ou fallado: un posprocesado rexeitado, un ficheiro que falta, un nome de posprocesador descoñecido, un erro de script | abaixo |
| 2 | uso incorrecto: ningún comando ou un comando descoñecido, un argumento que falta, un ficheiro de script ilexible, ou `--ui` con varias xanelas e sen `--window` | abaixo |
| 3 | só con `--ui`: non respondeu ningunha xanela en execución (ou os ficheiros de ligazón están obsoletos ou non comprobados); non se executou nada | vía da xanela activa |
| 4 | só con `--ui`: a xanela está ocupada con outra chamada; non se executou nada | vía da xanela activa |

Os rexeitamentos imprímense en stderr, e un posprocesado rexeitado non escribe ningún ficheiro. Cando o control previo do programa ou un aviso rexeita o posprocesado, stdout recibe ademais unha liña JSON: `reason` (o texto de stderr) e `findings`. Cada resultado ten `op`, `move`, `kind`, `message` e `blocks_post`, tal como os dá a ferramenta `verify`; un problema do control previo ten tamén `gate_kind`. `kind` é `null` para un texto do script do posprocesador. Un rexeitamento que só ten un texto, como os de abaixo, non imprime ningún JSON.

Con `-o`, a resposta JSON de `process` ten `post_findings`: os avisos do posprocesado que se escribiu, que non bloquean nada. Nun script de traballo, `cam.post` devólveos como `findings`, e o erro dun `cam.post` rexeitado tamén ten `findings`.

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

A liña anterior sobre o argumento de `script` mostra o texto actual.

Nun script de shell, comprobe o código, non o texto: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalar a habilidade para o axente

`camcraft-cli --skill <folder|claude|copilot> install` escribe unha habilidade para un axente de IA que ensina esta liña de comandos: as vías, os códigos de saída, exemplos e o texto de axuda completo. `folder` escribe `SKILL.md` no cartafol que indica `--dir`; `claude` escribe `.claude/skills/camcraft-cli/SKILL.md` no cartafol actual, ou no cartafol persoal con `--user`; `copilot` escribe un ficheiro `.github/instructions/camcraft-cli.instructions.md`. `--force` substitúe un ficheiro de habilidade que xa exista.

A instalación rexeita unha ligazón simbólica no cartafol que vostede indique ou en calquera lugar por debaixo del, incluídas unha ligazón rota e unha unión (junction) de Windows, mesmo con `--force`. O diagnóstico dá a ruta da ligazón. Permítese unha ligazón simbólica por riba do cartafol indicado, como `/tmp` en macOS. `--force` segue substituíndo un ficheiro normal.

## Comprobar un programa posprocesado con camcraft-sim

`camcraft-sim` é un programa independente. `camcraft-sim check` volve ler un ficheiro de código G posprocesado e avalíao fronte á peza en bruto, as ferramentas, o ficheiro de datos da máquina e os útiles de suxeición, sen unha xanela. O seu código de saída é 0 cando todas as comprobacións se executaron e se superaron (para isto precísase `--start`), 1 se a entrada é incorrecta, 2 cando fallou unha comprobación (cada problema detectado indica a súa liña NC) e 3 cando unha comprobación non se avaliou.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` e cada `--fixture` reciben unha caixa `x0,y0,z0,x1,y1,z1` en mm, no sistema de referencia do primeiro cero peza do programa. `--tools` asigna a cada número de ferramenta o seu diámetro en mm, con palabras opcionais: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` e `holder=<diameter>x<length>`, por exemplo `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. A comprobación do fuso dá como incorrecto cada movemento en avance, de arco ou de ciclo que fai un corte no material en bruto mentres o fuso está parado (sen ningún `M3` nin `M4` desde o inicio, despois dun `M5` ou despois dun cambio de ferramenta); con `--dialect haas`, un ciclo de roscado con macho `G84` cunha velocidade maior que cero arranca o fuso por si mesmo, polo que os seus movementos fan xirar o fuso, e o fuso queda parado de novo despois do ciclo (un `G84` sen palabra `S` ou con `S0`, e un `G74`, seguen contando como cortes co fuso parado); `probe` marca un palpador, que non retira material en bruto, e exime esa ferramenta. Un movemento co fuso parado que pasa a unha distancia do material de como máximo unhas dúas celas da peza en bruto, sen un corte que a grella da peza en bruto poida mostrar, indícase como non avaliado. `--wcs G54=x,y,z` dá a posición en máquina dun cero peza, un por cada cero peza de G54 a G59. Unha comprobación que necesita a posición en máquina dun cero peza que ningún `--wcs` dá indícase como non avaliada. A posición é o lugar do nariz do fuso cando está no cero dese cero peza: a comprobación suma a lonxitude completa de cada ferramenta (labios, mango e portaferramentas). Unha ferramenta sen `flute=` ou sen `holder=` indícase como non avaliada no modelo da máquina, e no límite de percorrido de Z cando a súa punta non está máis alá do límite superior. Nun ficheiro de máquina sen modelo URDF, cada liña na que G28, G30 ou G53 indica un Z indícase como non avaliada: o ficheiro non dá o límite de percorrido do carro Z. `--cell <mm>` fixa o tamaño da cela da grella da peza en bruto; sen el, o tamaño da cela obtense da ferramenta máis pequena. `--passive-m 10,11` (ou `M10,M11`) indica códigos M da máquina que non moven ningún eixe, como os dun dispositivo de aperte ou dunha porta: cada un consérvase e non move nada. Rexéitanse os códigos que o lector xa coñece (de M0 a M9, M30, M88, M89), así como M98 e M99.

**Penetracións rectas.** A comprobación `entry` le cada avance recto cara abaixo no material en bruto. Dá como incorrecto, indicando a liña NC, cando a ferramenta non ten fío no seu centro ou cando o furado é máis fondo que o longo dos labios. Indique a ferramenta con `center-cut` ou `no-center-cut` e con `flute=` en `--tools`, por exemplo `T1=10:flute=20:no-center-cut`; unha ferramenta `ball` non necesita ningunha palabra. Unha penetración dunha ferramenta que non os indica indícase como non avaliada. Tamén unha penetración nun fondo delgado, un bordo ou unha parede que a grella da peza en bruto non pode distinguir do aire, cando a ferramenta non a podería facer; un `--cell` máis pequeno le con máis detalle. Unha penetración cun A indexado, ou despois dun corte nun, tampouco se avalía.

Un avance cara abaixo que non é recto só se le nun caso: ten unha inclinación de máis de 30 graos respecto á horizontal, e a súa ferramenta indica `no-center-cut` ou ningunha das dúas palabras. Iso non é unha rampla para esa ferramenta, e non é unha penetración recta. Cando entra no material, ou demasiado preto del para a grella da peza en bruto, indícase como non avaliado, coa liña NC. Unha rampla de poucos graos e unha hélice G2 ou G3 non se len, e a liña PASS da comprobación dío.

A comprobación debe coñecer a posición desde a que comeza un avance ao longo de Z: X, Y e Z. Non coñece ningunha das tres antes do primeiro movemento sen `--start`, nin despois dun movemento G28, G30 ou G53 nun cero peza sen `--wcs`. Un eixe volve ser coñecido despois dunha liña G0 ou G1 en G90 que o indique, e a posición coñécese cando os tres o son. Un avance ao longo de Z antes diso indícase como non avaliado, coa liña NC; dea `--wcs` e `--start`, ou indique X, Y e Z en avance rápido antes da penetración. Un palpador (`probe`) que penetra en liña recta no material cun movemento en avance indícase tamén como non avaliado, e non necesita a palabra `center-cut` nin `flute=`.

### Comprobar fronte a un traballo de simulación

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Con `--job`, a peza en bruto, as ferramentas, os útiles de suxeición e o cero peza proveñen do traballo de simulación dun amarre, polo que `--stock`, `--tools` e `--fixture` se rexeitan. `--job` tamén acepta o propio proxecto `.cc` ou `.camproj`, con `--setup` cando o proxecto ten varios amarres: o `camcraft-cli` do mesmo cartafol que `camcraft-sim` escribe o traballo nun cartafol temporal, que se elimina.

A comprobación rexeita un programa que use un cero peza distinto do do traballo, ou `G10`, `G52` ou `G92`. Non avalía o que o traballo non indica con exactitude, e así o di: unha peza en bruto dada como malla, unha ferramenta sen un portaferramentas completo, e un traballo sen útiles de suxeición ou cunha lista de útiles de suxeición que non está completa (unha mesa de máquina sen modelo de útil de suxeición é unha lista deste tipo). Un útil de suxeición cuxa malla non está pechada avalíase como a súa caixa envolvente.

O corte dunha broca faise co cono da súa punta, en cada paso con retroceso do seu ciclo fixo. Un avance rápido que sobe en vertical le a broca con ese cono, polo que a saída dun burato queda libre. Calquera outro avance rápido le o diámetro completo da broca ata a punta, polo que pode notificar material que a punta non tocaría, por exemplo un avance rápido de volta cara abaixo nun burato tradeado. Un fuso parado que só toca un burato tradeado non se avalía. Unha ferramenta sen tipo indicado en `tools.json` avalíase como unha fresa plana, de punta esférica ou tórica, e unha nota noméaa.

A comprobación `entry` execútase tamén nun traballo. Unha broca do traballo corta no seu centro. O traballo non indica isto para unha ferramenta doutro tipo, polo que a súa penetración recta no material indícase como non avaliada.

Superar a comprobación **non** quere dicir que o programa coincida coas traxectorias de ferramenta planificadas do traballo, nin que respecte a peza: non se compara ningunha das dúas cousas.

A antiga simulación da peza en bruto sen interface gráfica a partir dun CLFile é agora `camcraft-sim cl`. `camcraft-sim cl --help` e `camcraft-sim check --help` amosan as opcións de cada un.

**Dialectos.** `--dialect` é un de `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` ou `carvera`, ou ben `--post` tómao dun posprocesador. Engadíronse estas regras de lectura:

- Un `P` en `G84` é a pausa no fondo do burato roscado no dialecto FANUC (nos milisegundos da unidade de P dos seus ciclos), no dialecto Tormach e no dialecto LinuxCNC (en segundos). A pausa mantense en toda a serie de buratos, como a pausa dos outros ciclos, e un movemento de roscado con macho non cambia. Todos os demais dialectos seguen rexeitando `P` en `G84`, indicando a liña. O nome `linuxcnc` asignábase antes ao lector `rs274` simple. Así, o dialecto LinuxCNC le o ciclo de roscado con macho que escribe `linuxcnc.cps`, e o dialecto Tormach volve ler a saída de roscado con macho de `tormach.cps`.
- `G97` lese nos dialectos LinuxCNC, Tormach e FANUC, nos que `S` segue en rpm, e nos demais rexéitase indicando o seu nome. `G92.1` lese nos dialectos RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG e Carvera e rexéitase nos dialectos FANUC e Haas. O lector comproba `G92.1` fronte ás demais palabras do grupo 0 e a un bloque con dúas palabras de modo do fuso. `G96`, `G92`, `G92.2` e `G92.3` rexéitanse indicando o seu nome. En Carvera, as palabras de eixe nun bloque de restablecemento non provocan ningún movemento, e un bloque de restablecemento cun código de movemento explícito rexéitase. Polo tanto, o preámbulo que escribe o posprocesador LinuxCNC volve lerse enteiro.

**Un eixe A indexado.** `--indexed-a +X` (ou `-X` para o sentido invertido) indica que a máquina ten un eixe A arredor de X que pasa por Y0 Z0 do cero peza, como fan as operacións de 4.º eixe de CamCraft. Unha palabra A soa nun bloque (G0, G1 ou sen código de movemento) xira a peza e non move ningún punto da ferramenta; G91 suma ao índice. Un índice novo comeza unha sección nova. `--stock` indica a peza en bruto en A0. Os movementos cortados cun índice A distinto de 0 avalíanse respecto da peza en bruto e da regra do portaferramentas no sistema de coordenadas da peza (un resultado di, por exemplo, "part frame, A90"), e respecto do percorrido en X, Y e Z coas súas palabras do programa. Os útiles de suxeición e o modelo da máquina non se avalían neles, e unha sección indexada cuxo cero peza difire do da peza en bruto en Y ou Z indícase como non avaliada na comprobación da peza en bruto. Un bloque que teña unha palabra A xunto a X, Y ou Z, unha palabra de arco, un cambio de ferramenta, unha palabra de plano, de unidades ou de compensación do raio da ferramenta, un arco ou un ciclo fixo cun índice distinto de 0, ou calquera palabra B ou C, rexéitase indicando a liña.

**Un modelo de máquina URDF.** `--machine <file.mch>` le o ficheiro de datos da máquina. Cando ese ficheiro indica `kinematics.default.urdf`, o modelo da máquina constrúese a partir do ficheiro URDF, que se le do cartafol do ficheiro `.mch`, e as súas mallas do cartafol do ficheiro URDF. O cargador admite elos (links) de caixa, cilindro, esfera e malla STL ou OBJ, converte os metros a mm e os radiáns a graos, e coloca o modelo segundo a letra do eixe. Un ficheiro URDF ou unha malla que falte, que non se poida ler ou que non sexa válido provoca un rexeitamento co código de saída 1 e nunca se recorre ao modelo xerado; un `.mch` sen `urdf` conserva o modelo xerado. A comprobación de colisión das partes da máquina execútase sobre os corpos URDF e avalía cada movemento como un varrido, e o resultado indica o primeiro punto de contacto. O `travel` do ficheiro de datos da máquina segue a ser o límite do programa. Un movemento que pasa o tope dunha articulación URDF falla, indicando a liña, como límite mecánico, e non se recorta nada. Un límite URDF que non concorda co ficheiro de datos da máquina xera unha nota.

## Servidor para axentes

`camcraft-cli mcp` inicia un servidor Model Context Protocol por stdio para un axente de IA; `--connect <host:port>` fai de ponte cunha xanela en execución iniciada con `--mcp-port`. Os exemplos anteriores non o cobren.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
