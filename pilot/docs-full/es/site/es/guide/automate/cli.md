+++
title = "Línea de comandos"
description = "Procese proyectos y scripts sin ventana, o envíe llamadas MCP a una ventana en ejecución."
weight = 1
aliases = ["guide/cli/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/cli.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

`camcraft-cli` normalmente se ejecuta sin interfaz: los mismos comandos y el mismo filtro del postprocesado que la ventana, sin interfaz de usuario. Con `--ui`, en cambio, controla una ventana existente. Compílelo como se indica en [Instalación](@/guide/getting-started/install.md) (la compilación de depuración es `target/debug/camcraft-cli`; la compilación de publicación es `target/release/camcraft-cli`). Los ejemplos de salida sin interfaz que siguen se ejecutaron con la compilación 0.18.0 de este repositorio, desde la raíz del repositorio, y la salida está recortada donde se indica. Las líneas de registro (marcas de tiempo) se han abreviado a su mensaje.

<a id="open-a-file-in-the-window"></a>

## Abrir un archivo en la ventana

Use el ejecutable de escritorio `camcraft-ui` para abrir un archivo desde la línea de comandos. Esto inicia una ventana nueva; es algo distinto de la conexión `--ui` a una ventana existente que se describe más abajo.

```sh
camcraft-ui part.step
camcraft-ui job.cc
camcraft-ui --mcp-port 7915 part.stl
```

La ventana admite `.stl`, `.obj`, `.step`, `.stp`, diseños de Solidcraft nativos `.sc` y `.solidcraft`, y proyectos (`.cc`, o un archivo `.camproj` más antiguo). Un modelo pasa por el comando de importación normal; un proyecto pasa por el comando de apertura normal. El valor de una opción no se trata como una ruta de archivo.

Más de un archivo, una extensión desconocida o una ruta que no es un archivo se rechazan con un mensaje (`open refused: ...`) que nombra lo rechazado. La ventana se inicia igualmente con un proyecto vacío. Esto no envía archivos a una ventana que ya esté en ejecución. En macOS, funciona pasar la ruta al binario; esta vía de argumentos de arranque no admite los eventos de archivo de `open -a`.

`camcraft-ui --read-only job.cc` abre el proyecto en solo lectura. Úselo para un ejemplo incluido, un trabajo ya liberado o una copia de referencia en una carpeta compartida. Puede hacer cambios. Guardar no escribe sobre el archivo abierto: abre Guardar como. Elija una ruta distinta para escribir su propia copia y seguir editándola. Si elige el archivo abierto en Guardar como, se rechaza. La barra de título muestra **(read-only)** hasta que guarde en un archivo distinto. Un archivo de modelo se importa como de costumbre, porque una importación crea un proyecto nuevo. Un agente obtiene el mismo resultado con la herramienta MCP `open_project` y `read_only: true`.

## Controlar una ventana en ejecución

Inicie primero CamCraft. El modo `--ui` envía las mismas [herramientas MCP](@/guide/automate/mcp.md) a esa ventana. Cada llamada se ejecuta sobre el documento y el historial de deshacer de la propia ventana: los cambios aparecen allí y **Ctrl+Z** los deshace. Nunca recurre como alternativa a un documento independiente sin interfaz gráfica.

Use estas formas de los comandos (no son salida capturada):

```text
camcraft-cli --ui windows
camcraft-cli --ui [--window <pid|project>] call <tool> [<json-args>]
camcraft-cli --ui [--window <pid|project>] mcp
camcraft-cli --ui --help
```

`windows` enumera los identificadores de proceso, las versiones y las rutas de los proyectos abiertos a partir de los archivos de detección. Una ventana que se ha bloqueado puede dejar un archivo obsoleto. Si hay varias ventanas, elija una con `--window` y su identificador de proceso o la ruta de su proyecto abierto. `call` recibe el nombre de una herramienta MCP y, opcionalmente, un objeto JSON. Muestra la respuesta de la herramienta. `mcp` conecta la sesión MCP por stdio de un agente con la ventana; no abre otro documento. `script` y `process` no admiten `--ui`.

- Ninguna ventana en ejecución (o solo archivos de enlace obsoletos o no comprobados): código de salida 3, sin ejecutar nada.
- Varias ventanas sin haber seleccionado una, o argumentos no válidos: código de salida 2.
- Una llamada a herramienta rechazada: código de salida 1.
- Una ventana ocupada con otro comando: código de salida 4. El enlace atiende a un solo cliente a la vez. Mientras un comando activo (como un `generate` largo) o una sesión `--ui mcp` abierta ocupa el enlace, una segunda conexión `call` o `mcp` espera hasta 5 segundos a que se establezca la comunicación, muestra `is busy with another call (nothing ran)` con el identificador de proceso y el proyecto de la ventana (o `an unsaved document`) y termina con el código de salida 4. Espere a que la llamada activa haya terminado y vuelva a intentarlo, en lugar de reiniciar la ventana o borrar archivos de enlace.
- Una llamada correcta: código de salida 0.

La detección usa la carpeta local de enlaces del usuario actual. No comparta sus archivos: contienen el token de conexión. `CAMCRAFT_UI_LINK_DIR` sustituye esa carpeta por otra. Una ventana iniciada con `CAMCRAFT_UI_LINK=off` no tiene enlace.

## Ayuda y versión

Use `camcraft-cli help` para ver la lista de comandos, o añada `--help` a un comando para leer sus opciones sin ejecutarlo. `camcraft-cli --ui --help` describe el modo de ventana activa. La captura más antigua sin interfaz gráfica que aparece abajo muestra la pantalla de uso de la versión 0.18.0, no la lista completa de comandos actual.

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

## Generación y postprocesado de un proyecto

`process` carga un proyecto (`.cc`, o un `.camproj` más antiguo), genera sus trayectorias de la herramienta, ejecuta las mismas comprobaciones que Post y, con `-o`, escribe el programa NC. Con `-o`, `--post-option <key=value>` sustituye el valor de una opción del script de postprocesado; repítalo para más opciones.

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

Sin `-o` solo genera y verifica, sin escribir nada (aquí también con código de salida 0).

Elija el postprocesador con `--cps`: un nombre integrado (distingue mayúsculas y minúsculas, tal como aparece en el error de abajo) o la ruta de un archivo `.cps`.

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

## Exportación de un trabajo de simulación

Un trabajo de simulación es lo que una simulación necesita para un amarre: la pieza, la pieza en bruto, la sujeción de la pieza, las herramientas y la trayectoria de la herramienta planificada de cada operación de mecanizado. Es un directorio `camcraft.sim-bundle.v1`.

```text
camcraft-cli sim-job <job.cc> [--setup <name>] -o <directory>
```

`--setup` indica el nombre del amarre y es necesario cuando el proyecto tiene más de uno. El directorio debe ser nuevo o estar vacío. Las trayectorias de la herramienta deben estar generadas y actualizadas: `sim-job` no las genera. Código de salida: 0 escrito, 1 rechazado, 2 uso incorrecto.

| Archivo | Contenido |
|---|---|
| `setup.json` | el manifiesto, el origen de pieza y, para una caja o un cilindro, la pieza en bruto analítica |
| `tools.json` | las herramientas de las operaciones de mecanizado: tipo, cortador, mango y portaherramientas, y el ángulo de punta incluido de una broca (`tip_angle_deg`) |
| `part.stl` | la pieza, girada tal como la sujeta el amarre |
| `stock.stl` | la pieza en bruto, cuando no es una caja alineada con los ejes ni un cilindro vertical |
| `workholding/NN.stl` | los utillajes del amarre y la mesa de la máquina |
| `plan/NN.cl` | la trayectoria de la herramienta, referida al centro de la fresa, de cada operación de mecanizado, en el orden de operaciones del programa |

Todas las longitudes están en milímetros en el sistema de referencia del amarre, incluidas las alturas Z del plan. Una coordenada de programa es una coordenada del amarre menos el origen de pieza.

`sim-job` no escribe nada e indica el motivo cuando el trabajo no puede reflejar la realidad: una trayectoria de la herramienta obsoleta o ausente, falta de pieza en bruto o de pieza, pieza en bruto dejada por un amarre anterior, una herramienta que no sea una fresa plana, esférica o tórica ni una broca con punta (se rechazan una broca de centrar, una broca de fondo plano, un macho de roscar y las demás herramientas para agujeros), una operación de mecanizado de torno, de chapa, de hilo, inclinada o con eje rotativo, un patrón postprocesado, o un decalaje de origen girado o volteado. Un trabajo describe la geometría y las trayectorias de la herramienta. No demuestra que el programa esté libre de colisiones.

<a id="run-a-script"></a>

## Ejecución de un script

`script` ejecuta un trabajo de JavaScript (un archivo `.js` o `.camscript`) mediante los verbos `cam` (con sus tipos en `assets/scripts/cam.d.ts`; un ejemplo ejecutable es `assets/scripts/example-batch.js`). Todo cambio en el modelo de datos pasa por los mismos comandos, que se pueden deshacer, que usa la ventana. `cam.log` escribe en el registro, y la respuesta del último verbo del script se muestra como JSON en stdout.

Importar un modelo y una biblioteca de herramientas (`scratch/import.js`):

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

(`cam.log` muestra cada argumento en su propia línea.) `importTools` admite el modo `"add"`, `"update"` o `"replace"`, `holders` como opción, `format` como opción (`"auto"`, `"camtools"`, `"pathpilot"` o `"hurco"`) y `units` como opción (`"mm"` o `"inch"`). `exportTools` también admite opcionalmente `format` y `units` (o detecta PathPilot `.csv` y Hurco `.TCM` por la extensión de la ruta). Una exportación `.TCM` de Hurco rechaza una herramienta cuyo portaherramientas no declara la longitud de la herramienta medida desde la línea de referencia del husillo (exporte esa herramienta a `.camtools`). Lea [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md) antes de reemplazar una biblioteca. Esa página explica los formatos admitidos, los números de herramienta y los rechazos al importar. Exporte una copia antes de un reemplazo cuando necesite conservar la biblioteca actual.

Generación y postprocesado de un proyecto (`scratch/job.js`):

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

`cam.save()` sin ruta guarda sobre el archivo que abrió `cam.load`. Se niega a guardar, e indica el nombre del archivo, cuando ese archivo en disco ha cambiado después de la carga o del último guardado. Por ejemplo, lo ha escrito una segunda ventana de CamCraft, un `git pull` o un compañero en una carpeta compartida. Guarde en una ruta distinta, o reemplace el archivo con `cam.save(null, { overwrite: true })`.

## Códigos de salida

| Código | Significado | Observado |
|---|---|---|
| 0 | correcto: la ejecución terminó y, en el caso de `process`, la verificación se superó | todas las ejecuciones anteriores |
| 1 | rechazado o fallido: un postprocesado rechazado, un archivo que falta, un nombre de postprocesador desconocido, un error de script | abajo |
| 2 | uso incorrecto: ningún comando o un comando desconocido, un argumento que falta, un archivo de script ilegible, o `--ui` con varias ventanas y sin `--window` | abajo |
| 3 | solo `--ui`: no ha respondido ninguna ventana en ejecución (o los archivos de enlace están obsoletos o no comprobados); no se ha ejecutado nada | modo de ventana activa |
| 4 | solo `--ui`: la ventana está ocupada con otra llamada; no se ha ejecutado nada | modo de ventana activa |

Los rechazos se imprimen en stderr, y un postprocesado rechazado no escribe ningún archivo. Cuando la puerta de control del programa o una advertencia rechaza el postprocesado, stdout recibe además una línea JSON: `reason` (el texto de stderr) y `findings`. Cada hallazgo tiene `op`, `move`, `kind`, `message` y `blocks_post`, tal como los da la herramienta `verify`; un problema de la puerta de control tiene además `gate_kind`. `kind` es `null` para un texto del script de postprocesado. Un rechazo que solo tiene un texto, como los de más abajo, no imprime ningún JSON.

Con `-o`, la respuesta JSON de `process` tiene `post_findings`: las advertencias del postprocesado que se ha escrito, que no bloquean nada. En un script de trabajo, `cam.post` las devuelve como `findings`, y el error de un `cam.post` rechazado también tiene `findings`.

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

La línea anterior sobre el argumento de `script` muestra el texto actual.

En un script de shell, compruebe el código, no el texto: `camcraft-cli process job.cc -o out.nc || exit 1`.

## Instalación de la habilidad para agentes

`camcraft-cli --skill <folder|claude|copilot> install` escribe una habilidad para agentes de IA que enseña esta línea de comandos: los modos, los códigos de salida, ejemplos y el texto de ayuda completo. `folder` escribe `SKILL.md` en la carpeta que indica `--dir`; `claude` escribe `.claude/skills/camcraft-cli/SKILL.md` en la carpeta actual, o en la carpeta personal con `--user`; `copilot` escribe un archivo `.github/instructions/camcraft-cli.instructions.md`. `--force` reemplaza un archivo de habilidad que ya exista.

La instalación rechaza un enlace simbólico en la carpeta que usted indique o en cualquier punto por debajo de ella, incluidos un enlace roto y una unión de Windows, incluso con `--force`. El diagnóstico da la ruta del enlace. Se permite un enlace simbólico por encima de la carpeta indicada, como `/tmp` en macOS. `--force` sigue reemplazando un archivo normal.

## Comprobación de un programa postprocesado con camcraft-sim

`camcraft-sim` es un programa independiente. `camcraft-sim check` vuelve a leer un archivo de código G postprocesado y lo evalúa con la pieza en bruto, las herramientas, el archivo de máquina y los utillajes, sin ventana. Su código de salida es 0 cuando todas las comprobaciones se han ejecutado y superado (esto requiere `--start`), 1 si la entrada es errónea, 2 cuando una comprobación ha fallado (cada hallazgo indica su línea NC) y 3 cuando una comprobación no se ha evaluado.

```sh
camcraft-sim check part.nc --stock -50,-50,-20,50,50,0 --tools T1=6 \
    --dialect linuxcnc --start 0,0,25
```

`--stock` y cada `--fixture` reciben una caja `x0,y0,z0,x1,y1,z1` en mm, en el sistema de referencia del primer decalaje de origen del programa. `--tools` asigna a cada número de herramienta su diámetro en mm, con palabras opcionales: `ball`, `probe`, `flute=<length>`, `shank=<diameter>x<length>` y `holder=<diameter>x<length>`, por ejemplo `T1=6,T2=10:ball,T3=8:flute=20:holder=40x50:shank=8x30,T4=6:probe`. La comprobación del husillo da por fallido cada movimiento de avance, de arco o de ciclo fijo que corta la pieza en bruto mientras el husillo está parado (sin `M3` ni `M4` desde el inicio, tras un `M5` o un cambio de herramienta); con `--dialect haas`, un ciclo fijo de roscado con macho `G84` con una velocidad superior a cero arranca el husillo por sí mismo, de modo que sus movimientos hacen girar el husillo, y el husillo queda parado de nuevo después del ciclo fijo (un `G84` sin palabra `S` o con `S0`, y un `G74`, siguen contando como cortes con el husillo parado); `probe` indica un palpador de contacto, que no arranca material de la pieza en bruto, y exime a esa herramienta. Un movimiento con el husillo parado que pasa a menos de unas dos celdas de la pieza en bruto del material, sin un corte que la malla de la pieza en bruto pueda mostrar, se indica como no evaluado. `--wcs G54=x,y,z` da la posición en máquina de un decalaje de origen, uno por cada decalaje de G54 a G59. Una comprobación que necesita la posición en máquina de un decalaje que ningún `--wcs` proporciona se indica como no evaluada. La posición es el lugar de la nariz del husillo cuando está en el punto cero del decalaje: la comprobación suma la longitud completa de cada herramienta (longitud de corte de los canales, mango y portaherramientas). Una herramienta sin `flute=` o sin `holder=` se indica como no evaluada en el modelo de máquina, y en el límite de recorrido de Z cuando su punta no sobrepasa el límite de recorrido superior. En un archivo de máquina sin modelo URDF, cada línea en la que G28, G30 o G53 declaran una Z se indica como no evaluada: el archivo no da el límite de recorrido del carro Z. `--cell <mm>` establece la celda de la malla de la pieza en bruto; sin él, la celda se obtiene de la herramienta más pequeña. `--passive-m 10,11` (o `M10,M11`) indica códigos M de la máquina que no mueven ningún eje, como los de un mecanismo de sujeción o de una puerta: cada uno se conserva y no mueve nada. Se rechazan los códigos que el lector ya conoce (M0 a M9, M30, M88, M89), así como M98 o M99.

**Profundizaciones rectas.** La comprobación `entry` lee cada movimiento de avance recto hacia abajo dentro de la pieza en bruto. Falla, indicando la línea NC, cuando la herramienta no tiene filo en su centro o cuando el agujero es más profundo que la longitud de los canales. Declare la herramienta con `center-cut` o `no-center-cut` y con `flute=` en `--tools`, por ejemplo `T1=10:flute=20:no-center-cut`; una herramienta `ball` no necesita ninguna palabra. Una profundización de una herramienta que no los declara se indica como no evaluada. Lo mismo ocurre con una profundización en un fondo delgado, un borde o una pared que la malla de la pieza en bruto no puede distinguir del aire, cuando la herramienta no podría realizarla; un `--cell` más pequeño lee con más precisión. Una profundización con un A indexado, o después de un corte en uno, tampoco se evalúa.

Un movimiento de avance hacia abajo que no es recto se lee en un solo caso: tiene una inclinación de más de 30 grados respecto a la horizontal, y su herramienta declara `no-center-cut` o ninguna de las dos palabras. Para una herramienta así, eso no es una rampa, y tampoco es una profundización recta. Donde entra en el material, o pasa demasiado cerca de él para la malla de la pieza en bruto, se indica como no evaluado, con la línea NC. No se leen una rampa de unos pocos grados ni una hélice G2 o G3, y la línea PASS de la comprobación lo dice.

La comprobación debe conocer la posición de la que parte un movimiento de avance a lo largo de Z: X, Y y Z. No conoce ninguna de las tres antes del primer movimiento sin `--start`, ni después de un movimiento G28, G30 o G53 en un decalaje de origen sin `--wcs`. Un eje vuelve a conocerse después de una línea G0 o G1 en G90 que lo declare, y la posición se conoce cuando se conocen los tres. Un movimiento de avance a lo largo de Z anterior a eso se indica como no evaluado, con la línea NC; indique `--wcs` y `--start`, o declare X, Y y Z en movimientos de avance rápido antes de la profundización. Un palpador de contacto (`probe`) que avanza en línea recta hacia el interior del material también se indica como no evaluado, y no necesita ninguna palabra `center-cut` ni `flute=`.

### Comprobar frente a un trabajo de simulación

```sh
camcraft-cli sim-job part.camproj --setup Setup1 -o part-job
camcraft-sim check part.nc --job part-job --dialect linuxcnc --start 0,0,25
```

Con `--job`, la pieza en bruto, las herramientas, los utillajes y el decalaje de origen proceden del trabajo de simulación de un amarre, por lo que `--stock`, `--tools` y `--fixture` se rechazan. `--job` admite también el propio proyecto `.cc` o `.camproj`, con `--setup` cuando el proyecto tiene varios amarres: el `camcraft-cli` que está en la misma carpeta que `camcraft-sim` escribe el trabajo en una carpeta temporal, que se elimina.

La comprobación rechaza un programa que usa un decalaje de origen distinto del del trabajo, o `G10`, `G52` o `G92`. No evalúa lo que el trabajo no declara con exactitud, y lo dice: una pieza en bruto dada como retícula, una herramienta sin un portaherramientas completo, y un trabajo sin utillajes o con una lista de utillajes que no está completa (una mesa de máquina sin modelo de utillaje es una lista así). Un utillaje cuya retícula no está cerrada se evalúa como su caja envolvente.

Una broca realiza el corte con su cono de punta, en cada picoteo de su ciclo fijo. Un movimiento rápido que sube en línea recta lee la broca con ese cono, de modo que la salida de un agujero queda libre. Cualquier otro movimiento en avance rápido lee el diámetro completo de la broca hasta su punta, por lo que puede señalar material que la punta no tocaría, por ejemplo un movimiento rápido que vuelve a bajar a un agujero taladrado. Un husillo parado que solo toca un agujero ya taladrado no se evalúa. Una herramienta sin tipo declarado en `tools.json` se evalúa como una fresa plana, esférica o tórica, y una nota la nombra.

La comprobación `entry` también se ejecuta en un trabajo. Una broca del trabajo tiene corte en el centro. El trabajo no declara esto para una herramienta de otro tipo, así que su profundización recta en el material se indica como no evaluada.

Un resultado correcto **no** indica que el programa coincida con las trayectorias de la herramienta previstas del trabajo, ni que respete la pieza: no se compara ninguna de las dos cosas.

La antigua simulación sin interfaz gráfica de la pieza en bruto a partir de un CLFile es ahora `camcraft-sim cl`. `camcraft-sim cl --help` y `camcraft-sim check --help` muestran las opciones de cada uno.

**Dialectos.** `--dialect` es uno de `rs274`, `linuxcnc`, `fanuc`, `haas`, `tormach`, `grblhal`, `tinyg` o `carvera`, o bien `--post` lo toma de un postprocesador. Se han añadido estas reglas del lector:

- Un `P` en `G84` es la pausa en el fondo del agujero roscado en el dialecto FANUC (en los milisegundos de la unidad P de su ciclo fijo), en el dialecto Tormach y en el dialecto LinuxCNC (en segundos). La pausa se mantiene activa en toda la serie de agujeros, como la pausa de los demás ciclos fijos, y un movimiento del macho de roscar no cambia. Todos los demás dialectos siguen rechazando `P` en `G84` con un mensaje que indica la línea. El nombre `linuxcnc` antes correspondía al lector `rs274` sin más. Por tanto, el dialecto LinuxCNC lee el ciclo fijo de roscado con macho de roscar que escribe `linuxcnc.cps`, y el dialecto Tormach vuelve a leer la salida de roscado con macho de `tormach.cps`.
- `G97` se lee en los dialectos LinuxCNC, Tormach y FANUC, donde `S` sigue en rpm, y en los demás se rechaza con un mensaje que lo nombra. `G92.1` se lee en los dialectos RS-274/NGC, LinuxCNC, Tormach, grblHAL, TinyG y Carvera y se rechaza en los dialectos FANUC y Haas. El lector comprueba `G92.1` frente a las demás palabras del grupo 0 y también un bloque con dos palabras de modo del husillo. `G96`, `G92`, `G92.2` y `G92.3` se rechazan con un mensaje que los nombra. En Carvera, las palabras de eje en un bloque de restablecimiento no provocan ningún movimiento, y un bloque de restablecimiento con un código de movimiento explícito se rechaza. Por tanto, el preámbulo que escribe el postprocesado de LinuxCNC se vuelve a leer entero.

**Un eje A indexado.** `--indexed-a +X` (o `-X` para el sentido invertido) indica que la máquina tiene un eje A alrededor de X que pasa por Y0 Z0 del origen pieza, como hacen las operaciones de mecanizado de 4.º eje de CamCraft. Una palabra A sola en un bloque (G0, G1 o sin código de movimiento) gira la pieza y no mueve ningún punto de la herramienta; G91 suma al ángulo de indexado. Un nuevo ángulo de indexado inicia una sección nueva. `--stock` indica la pieza en bruto en A0. Los movimientos que cortan con un ángulo de indexado A distinto de 0 se evalúan con la pieza en bruto y la regla del portaherramientas en el sistema de la pieza (un resultado dice, por ejemplo, "part frame, A90"), y con el recorrido en X, Y y Z según sus palabras de programa. Los utillajes y el modelo de máquina no se evalúan en ellos, y una sección indexada cuyo origen pieza difiere en Y o Z del de la pieza en bruto se indica como no evaluada en la comprobación de la pieza en bruto. Se rechaza, con un mensaje que indica la línea, un bloque que tenga una palabra A junto a X, Y o Z, una palabra de arco, un cambio de herramienta o una palabra de plano, de unidades o de compensación del radio de la herramienta; un arco o un ciclo fijo con un ángulo de indexado distinto de 0; o cualquier palabra B o C.

**Un modelo de máquina URDF.** `--machine <file.mch>` lee el archivo de máquina. Cuando ese archivo indica `kinematics.default.urdf`, el modelo de máquina se construye a partir del archivo URDF, que se lee desde la carpeta del archivo `.mch`, y sus retículas desde la carpeta del archivo URDF. El cargador admite eslabones de caja, cilindro, esfera y retícula STL u OBJ, convierte metros a mm y radianes a grados, y posiciona el modelo según la letra de eje. Un archivo URDF o una retícula que falte, no se pueda leer o no sea válido provoca un rechazo con código de salida 1 y nunca se recurre en su lugar al modelo generado; un `.mch` sin `urdf` conserva el modelo generado. La comprobación de colisión de las partes de la máquina se ejecuta sobre los cuerpos URDF y evalúa cada movimiento como un barrido, y el resultado indica el primer punto de contacto. El `travel` del archivo de máquina sigue siendo el límite del programa. Un movimiento que rebasa el tope de una articulación URDF falla como límite mecánico, con un mensaje que indica la línea, y ningún valor se recorta. Un límite URDF que no coincide con el archivo de máquina genera una nota.

## Servidor para agentes

`camcraft-cli mcp` inicia un servidor Model Context Protocol por stdio para un agente de IA; `--connect <host:port>` hace de puente con una ventana en ejecución iniciada con `--mcp-port`. Los ejemplos anteriores no lo cubren.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fcli.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fcli.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
