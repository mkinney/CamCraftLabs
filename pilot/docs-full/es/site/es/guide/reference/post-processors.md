+++
title = "API del postprocesado"
description = "El manifiesto .cps, los hooks, los registros, las funciones auxiliares y el flujo de depuración."
weight = 8
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Un postprocesado de CamCraft es un archivo JavaScript simple con la extensión `.cps`. El motor lo evalúa una vez y después llama a sus hooks para cada registro de entrada. No hay importaciones, llamadas al sistema de archivos ni conexiones con el controlador. Use esta referencia para examinar un postprocesado cargado mediante **Load post (.cps)**.

Esta página describe el formato propio de CamCraft. Sus fuentes son `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` y `crates/post/src/post/`. El código define el comportamiento actual.

## Manifiesto

Defina los valores del manifiesto en el nivel superior, antes de los hooks. Los indicadores booleanos de capacidad deben ser `true`. Active un indicador solo después de que el postprocesado implemente y pruebe ese comportamiento. Una declaración no implementa la compatibilidad del controlador.

| Propiedad | Valor y finalidad |
|---|---|
| `description` | Nombre legible del postprocesado, que también se usa en los rechazos. |
| `vendor` | Texto del autor o del proveedor. Los postprocesados nuevos del proyecto usan `"Camcraft"`. |
| `legal` | Texto legal o de procedencia. |
| `certificationLevel` | Metadatos descriptivos de compatibilidad; no certifican la seguridad de la máquina. |
| `minimumRevision` | Metadatos descriptivos de revisión; no seleccionan la semántica del motor. |
| `extension` | Sufijo de salida, como `"nc"`, para los nombres de archivo que genera la aplicación. La CLI independiente usa la ruta de salida que se le indica explícitamente. |
| `setCodePage` | Asignación de metadatos de compatibilidad que usan los postprocesados existentes; no configura ningún codificador de salida. |
| `capabilities` | Máscara numérica: 1 para fresado, 2 para torneado. La aplicación la usa para determinar qué husillo acciona el postprocesado. |
| `serves` | Cadena o matriz con el tipo de máquina: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Los integrados tienen además una identidad de registro. |
| `programUnits` | Unidades de programa admitidas, normalmente `"mm inch"` o `"mm"`. Una solicitud en pulgadas requiere `inch`. |
| `endUnits` | Palabras de unidad, como `"G20 G21"` o `"G700 G710"`; `"note"` permite en su lugar una nota. Obligatorio para la opción EndUnits. |
| `coolantModes` | Lee `Coolant` y escribe el código de refrigerante de la máquina seleccionado. Sin esta propiedad, las solicitudes distintas de la inundación se rechazan. |
| `afterModes` | Implementa `AfterOperation`, incluidas las paradas solicitadas o los movimientos a la posición de origen y las paradas por cambio de amarre. |
| `liveTooling` | Implementa el trabajo radial con herramienta motorizada con ángulos C del husillo. |
| `partInSpindle` | Escribe en una fresadora una sección de pieza en el husillo: el `G43 H` de la pieza en bruto, el decalaje de origen de la estación de la mesa y `M3` o `M4`, sin cambio de herramienta, y X como radio. |
| `axisInversion` | Implementa el flujo X/Y en espejo del motor, incluidos los cambios en los arcos y en la compensación del radio. También es obligatorio para las inversiones del sistema de coordenadas de pieza (WCS). |
| `probeAxisInversion` | Implementa el palpado verificado en ejes de máquina en espejo. |
| `threadHands` | Lee `SpindleDirection` y escribe el sentido de giro del husillo necesario para el sentido de la rosca. |
| `workOffsetIndex` | Recibe `WorkOffset` como un número que empieza en 1. Sin esta propiedad, los decalajes de origen 1–6 llegan como `G54`–`G59`. |
| `workOffsetMax` | Número de decalaje de origen más alto admitido; el valor predeterminado es 6. Una declaración válida es un número entero de 1 a 1000. |
| `failOnWarning` | `true` rechaza el programa completo si el motor o el script emiten una advertencia. |
| `continuousThreading` | Implementa las bajadas con rotura de viruta como una sola cadena sincronizada. El manual del controlador debe admitir la sincronización entre bloques consecutivos. |
| `taperThreading` | Lee `TaperThread` y el valor `Taper` de la rosca (variación de diámetro por unidad de longitud a lo largo de la rosca) y escribe una rosca cónica con las palabras de conicidad del control numérico (pasadas `G32 X Z F`, o la palabra `R` de `G76`, en el postprocesado de torno Fanuc). Sin esta propiedad, una rosca cónica se rechaza; nunca se postprocesa como rosca recta. |
| `rotariesBeforeTraverse` | `true` indica que el script gira los ejes rotativos a la orientación de cada sección a la Z segura antes del primer desplazamiento X/Y. La comprobación del primer desplazamiento lee entonces la pieza en la orientación propia de la operación de mecanizado. Sin esta propiedad, la comprobación lee todas las orientaciones que puede dejar el programa anterior. Un script propio del usuario que la declara recibe una nota en la trayectoria de la herramienta. |
| `uprightReturn` | `true` indica que el script retira la herramienta hasta una altura segura y gira los ejes rotativos a cero grados al inicio de cada sección que sigue a una sección inclinada, antes de su primer desplazamiento X/Y. Sin esta propiedad, el motor rechaza, y nombra en el mensaje, una sección que empieza sin ningún ángulo indicado después de una sección que dejó un eje rotativo en un ángulo distinto de cero. |
| `uprightReturnModel` | El nombre del modelo de máquina para el que se cumple `uprightReturn`, para un script que escribe un eje rotativo solo en un modelo de máquina, por ejemplo `"FluidNC 4-axis"`. En cualquier otra máquina, el motor lee el script como uno que no declara `uprightReturn`. Sin esta propiedad, la declaración se cumple en todas las máquinas. |
| `traverseAtAxisTop` | `true` indica que el script, en cada sección, retira la herramienta según el eje de la herramienta hasta el extremo superior de su recorrido, se detiene para que el operario compruebe la altura de la punta y la trayectoria de la herramienta en X/Y, hace el primer desplazamiento X/Y a esa altura superior y después desciende hasta el inicio programado en la columna del punto de inicio. En el momento del postprocesado, la comprobación del primer desplazamiento lee entonces la altura de la distancia de seguridad respecto a la parte superior de la pieza en bruto y, en cuanto a los utillajes, solo respecto a los que se encuentran en esa columna. Sin esta propiedad, la comprobación lee la altura de la distancia de seguridad respecto a cada utillaje del amarre. Esta declaración solo se acepta en un postprocesado incluido con el producto: un script propio del usuario se lee sin ella. El postprocesado Heidenhain Klartext la define. |
| `manualToolChange` | Una lista de los modos de cambio manual de herramienta para los que el script escribe una parada, de modo que el operario pueda comprobar cada cambio de herramienta, por ejemplo `["manual-retract-top"]`. Los modos son los de `tooling.tool_change` de la máquina: `manual` y `manual-retract-top`. Si la máquina indica un modo manual que el script no incluye en la lista, el motor lo rechaza, y nombra en el mensaje el postprocesado y la máquina, antes de que se ejecute ningún hook. Un script que incluye un modo en la lista también puede rechazar cada máquina en la que no se haya comprobado su secuencia de parada, porque la acción de retirar la herramienta y la parada dependen de parámetros de la máquina. |
| `trunnionInverseKinematics` | `true` indica que el script postprocesa una sección simultánea de 5 ejes en una máquina AC de tipo mesa-mesa sin RTCP (`controller.rtcp: false`). El motor resuelve cada bloque en `X Y Z A C` de máquina (B es 0) y da a cada bloque de avance su avance de tiempo inverso como `InverseTimeFeed` (min^-1, para G93; nulo en un movimiento rápido y en el primer bloque de posicionamiento). `FeedRate` se mantiene en mm/min. El motor rechaza, y nombra en el mensaje, un arco, un ciclo fijo, la compensación del radio de la herramienta, un registro de palpado, de roscado, de antorcha o de chorro, una geometría de muñón incompleta y una posición resuelta fuera del recorrido lineal indicado. Sin esta propiedad, el script recibe el flujo sin cambios. |
| `trunnionDatum` | `true` indica que el script lee el montaje del muñón del amarre (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, cada uno `X Y Z` en mm) y escribe cada bloque de la sección desde ese elemento de referencia de trabajo. Un PARAM ausente conserva su valor predeterminado: el `A.pivot` del archivo de máquina, un desfase de pieza nulo, el elemento de referencia en el centro del plato C. Sin esta propiedad, el motor rechaza, y nombra en el mensaje, una sección que indica alguno de los tres. La excepción es una sección simultánea cuyo postprocesado realiza la pasada `trunnionInverseKinematics`. |
| `lineEnding` | `"lf"` (el valor predeterminado) o `"crlf"`: el final de cada línea del programa. El motor lo lee después de `onClose`, por lo que `onOpen` puede establecerlo a partir de una opción declarada. Los demás valores se rechazan con un mensaje que los nombra. |
| `linearizeArcs` | `true` escribe cada registro de arco como cuerdas rectas mediante `onLinear`, para un control numérico sin G2/G3. La sagita de la cuerda es `chordTolerance` (mm, 0.01 si no se indica). El motor lee ambos después de `onOpen`; un `chordTolerance` que no sea un número positivo se rechaza con un mensaje que lo nombra. |
| `explains` | `"paren"` o `"semi"`. El postprocesado debe añadir `explain(...)` a sus bloques. |
| `commentMax` | Longitud máxima del comentario explicativo, delimitadores incluidos; el valor predeterminado es 60. Debe ser un número entero de 8 a 255 cuando Explain está activado. |
| `explainWords` | Significados opcionales del dialecto: texto, `""` para omitir un significado o `{said: "...", takes: "S"}` para incluir una palabra de valor. |
| `explainTool` | `"station-offset"` para palabras de herramienta de torno como T0101; en los demás casos, use la interpretación compartida de herramienta. |
| `declaredOptions` | Opciones con tipo que muestra la aplicación anfitriona y que se aceptan a través de la CLI, MCP y scripts. Véase más abajo. |
| `wireEdm` | Implementa secciones de electroerosión por hilo, incluida su condición EDM. |
| `floatingTapping` | Implementa el roscado con portamachos flotante solicitado explícitamente. No convierte el roscado rígido en roscado flotante. |
| `tapChipBreak` | Escribe el picoteo de un roscado con macho de roscar con rotura de viruta (un ciclo fijo de roscado con `Q` mayor que cero) en un ciclo fijo que mantiene sincronizados el husillo y el avance, o lo rechaza con un mensaje que lo nombra. Sin esta propiedad, el roscado con macho de roscar con rotura de viruta se rechaza. Solo el postprocesado Fanuc la define: `Q` en `G84` después de `M29 S`, con su opción **Rigid tap M29 before G84** activada. |
| `fineBoring` | Implementa un ciclo fijo de mandrinado fino con su desplazamiento lateral medido. |
| `millSpindleReverse` | Implementa M04 para una herramienta de fresado de corte a izquierdas. |
| `leftHandTapping` | Lee `TapHand left` y escribe un ciclo fijo de roscado a izquierdas (G74 con M04 en el postprocesado Haas). Sin esta propiedad, un macho de roscar a izquierdas se rechaza. |
| `wcsRotation` | Implementa la rotación del sistema de coordenadas de pieza (WCS) en el control numérico. La máquina también debe declarar que admite la rotación de coordenadas. |
| `toolChangeMacros` | Cadenas NC opcionales `{before: "...", after: "..."}` alrededor del primer cambio de herramienta y de cada número de herramienta diferente. Los números de herramienta repetidos siguen llamando al hook. |

Defina `workOffsetName(n)` para mostrar en la interfaz el nombre que el controlador da al decalaje de origen indexado `n`. Es una función auxiliar de visualización, no un hook de movimiento. Un amarre con la pieza en el husillo genera con el postprocesado cada sección con el decalaje de origen de la estación de la mesa donde está su herramienta, no con la posición de decalaje de origen del amarre. El rechazo de un decalaje de origen girado cita esa palabra de estación. La simulación NC hace lo mismo con un amarre activo de pieza en el husillo: un programa que declara una palabra de estación se rechaza con un mensaje que cita la palabra, la herramienta de la mesa y el amarre (y un origen proporcionado por quien hace la llamada no anula el rechazo), y una palabra que no declara ninguna estación en uso se rechaza como una discrepancia, con un mensaje que cita las palabras de estación. El postprocesado coloca dicha sección en el meridiano XZ y refleja en espejo una estación `+X`, algo que el sistema de referencia de la simulación no puede invertir. El código G generado no cambia. Un decalaje de origen girado en un amarre de pieza en el husillo se rechaza indicando el motivo: la sección de la estación de la mesa es la posición de la pieza vista desde la herramienta de la mesa, y no lleva ninguna rotación del sistema de coordenadas de pieza. La simulación NC también rechaza un sistema de coordenadas de pieza girado, porque solo convierte un sistema de coordenadas de pieza escuadrado (un origen y el signo de un eje, sin rotación).

Un `serves` no declarado no admite trabajos de plasma ni de electroerosión. En otras máquinas, la aplicación comprueba además si el postprocesado usa un dialecto de fresado o de torneado.

Cada elemento de `declaredOptions` tiene un `type` y un `default` acorde con él. Los tipos son `boolean`, `integer`, `number`, `string` y `enum`. Los campos opcionales son `title`, `description`, `group`, `min` y `max`. Un enum necesita `choices` no vacío: cadenas u objetos `{id, title}`. Por ejemplo: `declaredOptions = { pauses: {type: "boolean", default: false} };`. El postprocesado lee el valor resuelto como `postOptions.pauses`. Los nombres de las opciones de la aplicación anfitriona, incluidos `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` y `BetweenSetups`, están reservados.

## Orden y argumentos de los hooks

La inicialización carga el script, valida las opciones y las transformaciones de coordenadas admitidas, y después publica `machine`, `program`, `programTools` y `postOptions`. Llama a `onOpen()` una vez. A continuación, los registros se procesan en el orden del flujo. La tabla describe eventos; no exige que se llamen todas las filas. `onClose()` se ejecuta una vez después del último registro.

| Evento | Hooks y argumentos |
|---|---|
| Inicio del programa | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Después, un parámetro `SpindleSpeed` llama a `onSpindleSpeed()` sin argumentos. |
| `TOOL` | `onToolChange(number, name)`, dentro de las macros de cambio de herramienta, si las hay. |
| Límites de sección | `onSection()` y `onSectionEnd()`. La etiqueta no es un argumento. |
| Movimiento | Primero `onCommand(name)`: `Rapid`, `Linear` o `Circular`; después `onRapid()`, `onLinear()` o `onCircular()`. Una profundización usa `onPlunge()` si está definido; de lo contrario, `onLinear()`. |
| Ciclo fijo | `onCommand("Drilling")`, después `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` si la pausa es positiva, y `onCycleEnd()`. |
| Advertencia | `onComment(text)`. Sigue contando como advertencia aunque el hook no emita nada. |
| Compensación del radio | `onRadiusCompensation(side)`, donde side es `left`, `right` u `off`. |
| Límites del ciclo fijo de rosca | `onThreadCycle()` y `onThreadCycleEnd()`. Las pasadas de movimiento explícitas siguen llegando; un postprocesado con ciclo nativo debe filtrar él mismo esas pasadas. |
| Manipulación de la pieza | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Petición de medición | `onProbe()`. Es independiente del movimiento de palpado. |
| Movimiento y resultado del palpado | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Cabecera de plasma y antorcha | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marca | `onMark()`: una marca en el punto donde terminó el último registro de movimiento, bajo una cabecera `PLASMA` que declara `MARK<ms>`. `properties.MarkDwell` es el tiempo en segundos. `properties.MarkHead` es `torch` o `marker`; para `marker`, `machine.markingHead` da `dx`, `dy` (mm), `on` y `off`, o es `null` cuando el archivo de máquina no declara ningún cabezal de marcado. El motor rechaza un `MARK` cuando el script no tiene `onMark`, cuando ninguna cabecera declara la pausa o cuando la antorcha está encendida. |
| Bloqueo del THC de plasma | `onThcOff()` inicia el bloqueo del control de altura antes de su primer movimiento. `onThcOn()` termina el bloqueo después de su último movimiento. Ninguno de los dos hooks recibe argumentos. |
| Pausa de la antorcha de plasma | `onTorchDwell(seconds)`: la antorcha encendida permanece inmóvil durante `seconds` (de 0.001 a 60) en el punto donde terminó el último registro de movimiento; es la pausa de la regla de esquinas en una esquina viva. El motor rechaza un `DWELL` cuando el script no tiene `onTorchDwell` o cuando no hay ninguna antorcha encendida. |
| Señal de plasma con nombre | `onSignalOn()` activa la señal antes de su primer movimiento. `onSignalOff()` la desactiva después de su último movimiento. Ninguno de los dos hooks recibe argumentos; el nombre está en `properties.Signal`. |
| Chorro de agua | `onJetOn()` y `onJetOff()`: el chorro se abre antes del siguiente registro de movimiento y se cierra después del anterior, bajo la cabecera `WATERJET` de la sección. |
| Fin del programa | `onClose()` |

Solo el valor literal `false` devuelto por `onCommand` filtra ese movimiento o ciclo fijo. El motor cuenta los registros filtrados y los muestra en la traza. Un movimiento filtrado no desplaza la posición del motor: el siguiente registro empieza en el último punto que escribió el programa. Un ciclo fijo filtrado sigue iniciando la siguiente cadena en el agujero (X, Y, R). Un programa con un registro filtrado está incompleto. La aplicación lo rechaza y no escribe ningún archivo; el rechazo indica el recuento y cada `message()` del postprocesado. La herramienta `post` también lo rechaza, a menos que se indique `--allow-swallowed`. Los hooks del ciclo de vida, incluidos los eventos de palpado y de antorcha, no pasan por `onCommand`. La mayoría de los hooks pueden faltar, pero el motor rechaza la falta de los hooks de compensación del radio, palpado protegido o control de la antorcha cuando aparecen esos registros. Los bloqueos del THC y las señales con nombre requieren los dos hooks de su pareja y una antorcha encendida. Cualquier otro comportamiento no admitido debe llamar a `message()` con una causa clara.

## Registros de entrada

El flujo `.cnc` empieza con `; HSMW-CNC v1`. Sin esta cabecera, el analizador acepta el formato heredado `.cl`. La geometría usa micrómetros enteros; los avances usan mm/min multiplicados por 1000; las palabras de los ejes rotativos usan milésimas de grado. Los hooks reciben milímetros, mm/min, grados y segundos. El analizador normaliza los marcadores de ciclo fijo heredados al orden del programa antes de asignar los índices de registro para la traza.

| Registro | Contenido |
|---|---|
| `PARAM name value` | Valor con nombre; las cadenas pueden contener espacios. Los valores reales usan seis decimales en el escritor. |
| `WARN text` | Advertencia de verificación, que se cuenta y se pasa a `onComment`. |
| `TOOL number name` | Número de herramienta de la biblioteca (en base 1) y su nombre. |
| `SECTION label` / `ENDSECTION` | Límites de la operación de mecanizado. |
| `Rapid X i Y i Z i` | Punto final absoluto del movimiento rápido. |
| `Feed X i Y i Z i F i` | Punto final absoluto del movimiento de avance y el avance. |
| `Plunge X i Y i Z i F i` | Punto final absoluto de la profundización y el avance. |
| `Arc CW` o `Arc CCW`, seguido de XYZ/F y dos palabras de centro | `I J` selecciona XY, `I K` selecciona XZ, `J K` selecciona YZ. Los centros son absolutos, a pesar del nombre de la propiedad `IJKIncrement`. |
| Sufijo de movimiento `A i B i C i` | Ángulos de herramienta ordenados. Sitúan la punta; no implican compensación del pivote. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ciclo fijo. R es la altura para retirar la herramienta, ENTRY la altura de entrada, Q el peck, P la pausa en milisegundos y AT el punto de anclaje de la cadena. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Activa o cancela la compensación del radio en el siguiente movimiento. Sin WEAR, la trayectoria de la herramienta que sigue es el contorno de la pieza; con WEAR, es la trayectoria de la herramienta referida al centro de la fresa. |
| `THREAD …` / `THREAD END` | Descripción del ciclo nativo de roscado en torno a las pasadas explícitas. Las palabras obligatorias se indican más abajo. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manipulación de la pieza; las estaciones de transferencia están en base 1. |
| `PROBE i` | Petición de tolerancia de medición. |
| `GUARD x y z F feed` | Posicionamiento protegido del palpador, con parada al contacto. |
| `TOUCH x y z EXPECT x y z F feed M index` | Objetivo del palpador, punto de disparo previsto, avance e índice de medición. Use `-` si no hay medición. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Retroceso incremental desde un disparo del palpador, punto final previsto y avance. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Resultado del palpador: fijar el decalaje de origen n (0–5) o solo confirmar. Repita los grupos AXIS para los ejes medidos. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Kerf, alturas, retardo, compensación del radio y modo de avance de la sección. Las alturas y el retardo no declarados corresponden a la automatización del controlador. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcionalmente `PARENTid SMALLfactor` | Inicia un contorno; SMALL es un factor de avance multiplicado por 1000. |
| `TORCH OFF Cid` | Termina el mismo contorno. No se permite ningún movimiento rápido mientras la antorcha está encendida. |
| `MARK` | Una marca (un punto de granete) al final del registro de movimiento anterior. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Bloqueo de altura de la antorcha de plasma y señales con nombre. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Cabecera de una sección de chorro de agua, antes de su `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Abre o cierra el chorro para un contorno. |
| `START X i Y i Z i` / `END` | Marcadores de posición heredados, que se consumen sin ningún hook. |

Los tipos de ciclo fijo son `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` y `FINEBORE`. El analizador también acepta palabras con clave unidas o separadas, como `X1000`, `X 1000`, `X:1000` o `X=1000`. Los registros de rosca requieren `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; los indicadores opcionales son `ALT 1`, `REP 1`, `DIP 1` y `AIR 1` (el movimiento de penetración en avance rápido del ciclo fijo se hace en vacío). LEAD es un valor decimal en milímetros; ANGLE se expresa en grados. Las demás palabras de geometría están en micrómetros. HAND es `right` o `left`.

## Propiedades disponibles para los hooks

`properties` (también `W`) contiene los parámetros acumulados y los valores del registro actual. Compruebe los valores opcionales antes de usarlos. Las palabras de los ejes rotativos que faltan están ausentes, no valen cero. Reste `OriginX/Y/Z` de las posiciones absolutas para la salida con decalaje de origen. No reste el origen de los incrementos. El motor aplica las transformaciones declaradas del sistema de coordenadas de pieza y de los ejes de la máquina antes de los hooks.

| Propiedades | Significado |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punto anterior al registro y su punto final, en mm. En un ciclo fijo, XYZ son el centro XY y la Z del fondo. |
| `A`, `B`, `C` | Ángulos ordenados opcionales, en grados. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objeto de centro absoluto `{I,J}`, `{I,K}` o `{J,K}`; plano `XY`, `XZ`, `YZ`; sentido `CW` o `CCW`. |
| `FeedRate` | Avance en mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identidad y geometría de la herramienta. El radio de la esquina solo se incluye cuando es positivo. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; peticiones opcionales de husillo `reverse`; trabajo opcional `radial` con herramienta motorizada. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Índice del decalaje de origen o palabra G heredada, y origen del amarre en mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Límites de la pieza en bruto y radio de barrido en torneado, en mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Letras X/Y invertidas; guiñada del sistema de coordenadas de pieza en grados; modo de rotación `bake` o `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Petición de refrigerante, acción al final de la sección y nombre del siguiente amarre para un cambio de amarre. Si no se declara el refrigerante, significa inundación; si no se declara la acción, significa continuar. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Alturas de la sección en mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identidad y comentarios; la orientación de torno 1–9 define además el punto de control de la punta en las secciones de torneado que correspondan. |
| `command` | Nombre del evento de movimiento o del ciclo de vida. |
| `Advance`; `From`, `To`; `Tolerance` | Avance de carga en mm, estaciones de transferencia y tolerancia de medición en mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Lado, radio en mm y `control` o `wear`. |
| `CycleType`, `TappingMode` | Intención del ciclo fijo; FLOATINGTAP se convierte en `TAP` con `floating`, mientras que TAP usa `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Alturas del ciclo fijo para retirar la herramienta y de entrada, peck en mm, pausa en segundos y avance; el avance de un ciclo fijo heredado puede ser null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avance y Z más baja de la cadena expandida; desplazamiento lateral del mandrinado fino. Pueden ser null cuando no están disponibles. |
| `LinearMovementIncludeOpts` | `{L:[1]}` para las profundizaciones. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Punto final y cotas del ciclo fijo de rosca. Los ángulos están en grados y las longitudes en mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Booleanos del ciclo fijo de rosca. Un PARAM anterior también puede nombrar ChipBreakDips. |
| `SetWorkOffset` | Destino del resultado del palpador: **en base 0**, 0–5 para G54–G59; -1 no fija ninguno. Esto difiere de WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Punto de disparo nominal, en mm, del contacto del palpador, avance de palpado en mm/min e índice de la medición (-1 si no hay ninguno). La protección del palpador también usa Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Separación incremental, en mm, del retroceso del palpador. Su punto EXPECT actualiza la posición del motor. |
| `Axes` | Matriz `{Axis, Expected, Measures}` de resultados del palpador: letra del eje, coordenada esperada en mm e índices de las mediciones. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Ancho del corte en mm; `control`/`computer`; alturas opcionales en mm y retardo en segundos; `auto`/`stated`; sentido invertido. Se borra en ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Identificador del contorno de la antorcha, `outer`/`inner`/`open`, contorno padre y factor de avance opcionales. |
| `EdmCondition`, `WireSide` | Identificador de la condición del hilo y comentario `die`/`punch`. Los movimientos del hilo describen la trayectoria de la herramienta del centro del hilo. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Condición de electroerosión por penetración, pickup en mm, tipo y radio de la órbita. El postprocesado actual para penetración rechaza una órbita. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Conicidad en grados, desfases de la guía superior en mm o descripción del emparejamiento de 4 ejes. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicidad mediante palabra de ángulo: `angle`, `mitre`/`cone`, Z del plano programado, ángulo con signo. Sustituyen a U/V cuando corresponde. |

## Variables globales y funciones auxiliares del preludio

`currentPosition` es la posición `{X,Y,Z}` anterior al registro de movimiento actual. `program` contiene `{number, numbered, comment}`; `programNumber` es el mismo número. El número predeterminado es 1; el comentario predeterminado está vacío. `programTools` es una matriz de `{number, name, diameter, kind}` para los encabezados. `postOptions` contiene las elecciones del programa anfitrión y las opciones declaradas ya resueltas. Use `postOptions.Units` (`mm` de forma predeterminada) para la unidad del programa. Para la salida en pulgadas, divida las longitudes y los avances entre 25.4 y escriba el modo de unidades antes del movimiento. `machine.units` describe las unidades propias del archivo de máquina.

`machine` proporciona el nombre y el modelo, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` y `safeRetractZ`. El tipo de máquina y los datos de electroerosión se incluyen cuando corresponde. Una altura desconocida para retirar la herramienta es null. Nunca suponga que Z0 de la máquina es seguro. La salida RTCP requiere que la geometría de la máquina lo admita.

| Función auxiliar | Comportamiento |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Añade a una línea pendiente. writeWord ignora null, undefined y las cadenas vacías. |
| `writeln(s)` | Añade y vuelca la línea pendiente no vacía. |
| `writeBlock(...parts)` | Vuelca una línea pendiente, une con espacios los elementos no vacíos y emite un bloque. |
| `writeAddress(letter, value, dp)` | Añade una letra y un número con formato; ignora los valores null/undefined. No añade ningún espacio. |
| `writeComment(s)` | Emite paréntesis; sustituye por espacios los paréntesis interiores y los caracteres de control. |
| `writeBlankLine()`; `linesWritten()` | Emite una línea vacía; vuelca y devuelve el número de líneas de salida. |
| `getProperty(k)`; `setProperty(k,v)` | Lee o cambia el objeto de propiedades actual. |
| `message(s)` | Añade un aviso. No emite texto NC e impide que la aplicación escriba. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Decimales fijos sin ceros finales; 3 decimales de forma predeterminada. Los números no válidos se convierten en `"0"`; valídelos primero. Estas funciones no convierten unidades. |
| `formatFeed(v)` | Redondea a un entero un avance positivo y finito; los valores no válidos o no positivos se convierten en `"0"`. |
| `setLanguageVersion(v)` | Se acepta y se ignora. |
| `explain(...words)` | Comentario explicativo, o texto vacío cuando Explain está desactivado. También acepta una matriz. El postprocesado debe añadirlo. |
| `rotaryRate(letter)` | Límite de avance del eje giratorio de la máquina o, en su defecto, el límite de avance rápido, en grados/min; 0 cuando no se indica. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Limita el avance a partir de la longitud lineal en mm y de los pares `[degrees, degrees/min]`. El modo es `composite` o `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Devuelve `{feed,capped}` o `{refuse:text}` para la geometría postprocesada. prev contiene los ángulos anteriores; step y origin describen el redondeo de la salida (paso y origen). |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Vuelve a leer el avance redondeado en mm/min; produce una palabra F limitada y redondeada de forma conservadora, o texto vacío por debajo del mínimo utilizable. |

El motor es el propietario del búfer de salida `OUT`, de la línea pendiente `LINE` y de la matriz de avisos `MESSAGES`. Use las funciones auxiliares en lugar de modificar directamente esos búferes. La función `onComment` predeterminada repite el texto. Los hooks de pieza predeterminados escriben comentarios; la función `onProbe` predeterminada escribe la tolerancia como comentario. Estos comportamientos predeterminados no implementan un alimentador, una transferencia de estación ni un protocolo de medición.

No dependa de la hora ni de la aleatoriedad. Una misma entrada debe producir una misma salida. Los hooks tienen presupuestos limitados de bucles, recursión, pila y salida. Superar un límite es un error, no un permiso para publicar un programa parcial.

## Rechazos: causa y corrección

La aplicación comprueba el documento antes de ejecutar un postprocesado. También rechaza cualquier aviso del motor. En caso de rechazo, deja sin cambios el archivo de salida existente. La herramienta independiente trata los avisos de otra manera, como se describe más abajo. Los mensajes pueden incluir el nombre de la operación de mecanizado, del amarre, de la máquina o del postprocesado antes del texto de esta tabla. Lea esos nombres para localizar el ajuste afectado.

| Texto del mensaje o palabras distintivas | Causa y corrección |
|---|---|
| `no operations to post` / `every operation is suppressed` | Cree una operación de mecanizado o incluya una en el programa. |
| `fix the tool before posting` | Herramienta ausente o inadecuada. Seleccione una herramienta válida antes de la generación. |
| `no toolpath yet - generate it first` | Genere la operación de mecanizado indicada. |
| `inputs moved since generation - regenerate before posting` | Ha cambiado un dato de entrada. Vuelva a generar y verifique la operación de mecanizado. |
| `post blocked -` seguido de problemas de verificación | Corrija el problema indicado de sobrecorte, colisión, límite, sujeción de la pieza, revisión o amarre. Consulte [Interpretar un rechazo](@/guide/reference/refusals.md). |
| El tipo de máquina y el postprocesado no coinciden; `serves` | Seleccione un postprocesado para el tipo real de máquina. Un postprocesado personalizado debe declarar los tipos que implementa. |
| Unidad del programa / `programUnits` | Seleccione una unidad de programa admitida o un postprocesado probado para esa unidad. |
| `EndUnits` / `endUnits` | Quite el cambio de unidad final solicitado o use un postprocesado que lo implemente. |
| `Explain G-code is on` | Desactive Explain o implemente una forma de comentario admitida. Corrija un commentMax o una tabla de explicaciones no válidos. |
| `does not declare coolantModes` | Use Flood o un postprocesado que lea el refrigerante solicitado. También hay que corregir un código de refrigerante que falte en la máquina. |
| `does not declare afterModes` | Use Continue, seleccione un modo Between setups (entre amarres) adecuado o use un postprocesado que escriba la parada o la ida a la posición de origen requeridas. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` o `millSpindleReverse` | El postprocesado no puede expresar el comportamiento de husillo o de rosca solicitado. Seleccione un postprocesado probado que lo admita; no se limite a añadir un indicador. |
| `floatingTapping is not declared` / desplazamiento o capacidad de mandrinado fino | Use un postprocesado que implemente ese ciclo fijo. Para el mandrinado fino, verifique el desplazamiento lateral generado. El postprocesado Fanuc escribe `G76` con `Q` solo cuando el archivo de máquina declara `spindle.orientation: true` y `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` o `-Y`, según lo establezca el parámetro No. 5101 del control numérico) y el desplazamiento de la operación de mecanizado sigue esa dirección. |
| `does not declare tapChipBreak` | Use el postprocesado Fanuc con su opción **Rigid tap M29 before G84** activada, o elija el ciclo fijo simple con macho de roscar. No se limite a añadir el indicador: el control numérico debe mantener sincronizados el husillo y el avance mientras el macho de roscar sale. |
| `work offset … is not a work offset number` | Defina un número entero de decalaje de origen de pieza de 1 a 1000, respetando el límite del postprocesado. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Seleccione un decalaje de origen de pieza que admitan el control numérico y el postprocesado, o use un postprocesado que lo admita. |
| `axisInversion` / `probeAxisInversion` / rechazo por eje invertido | Use un postprocesado probado para la configuración real de ejes. Corrija una definición de eje de la máquina que no se admita. |
| `WcsRotation Control` / `wcsRotation` | Use Bake into XY o un controlador y un postprocesado que admitan la rotación. La rotación por control numérico no se puede combinar con ejes invertidos. |
| `on a rotated work offset is not supported` | Use un amarre sin rotación para el comportamiento indicado de palpado, electroerosión, roscado, herramienta motorizada, ejes giratorios o arco fuera del plano XY. |
| `does not define onRadiusCompensation` | Use la compensación del radio por ordenador o implemente los hooks de compensación del radio del control numérico y movimientos de aproximación y salida seguros. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` o `onProbeResult` | Use un postprocesado con el protocolo de palpado protegido que se requiere. Un avance simple no es un sustituto seguro. |
| `wireEdm` / `does not serve a sinker EDM` | Seleccione el postprocesado de electroerosión correcto y proporcione los datos de condiciones y códigos de su máquina. |
| Aviso de antorcha/encabezado/contorno | Corrija el flujo de datos: un solo encabezado, identificadores ON/OFF emparejados, ningún avance rápido con la antorcha encendida y ninguna antorcha encendida al final de una sección o del programa. Implemente los dos hooks de la antorcha. |
| `post blocked - … warning(s)` | Revise todos los avisos, incluidos los WARN del flujo de datos y las llamadas a message del script. Corrija la causa y repita el postprocesado. |
| `post engine:` / error de script / error de análisis | Corrija la línea de código fuente, el registro de entrada, la opción o el dato de máquina indicados. |
| `post output line limit exceeded` / límite de bucles o de recursión | Elimine la expansión o la recursión descontroladas. No use una salida parcial. |

Los postprocesados también pueden producir un rechazo por límites propios del controlador: velocidad del husillo, altura segura para retirar la herramienta, distancia de seguridad, avance del ciclo fijo, compatibilidad con el roscado con macho o condición de electroerosión. Use el dato indicado para corregir la máquina o la operación de mecanizado. Mantenga el rechazo mientras el comportamiento del controlador siga sin confirmarse.

## Ejecutar un postprocesado por separado

Desde una copia del código fuente, compile solo la herramienta independiente:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Las versiones instaladas pueden invocar `post` directamente (`post.exe` en Windows). Añada `--machine path/to/machine.mch` para proporcionar los datos de la máquina. Añada `--option key=value`, que se puede repetir, para las opciones declaradas; la herramienta valida la clave, el tipo y el intervalo. `--units` solo acepta `mm` o `inch`. `--program <n>` define el número de programa de la palabra O (de 1 a 99999) y `--comment <text>` el comentario del programa en la línea de la palabra O. Por ejemplo, `--option airTest=true` produce un programa de prueba en vacío para Haas. Las tres rutas posicionales son siempre el script, el flujo de entrada y el programa de salida.

Lea `example.nc`, la lista de avisos y `trace.txt`. Un bloque de traza indica el registro de entrada y las líneas que ha producido. Un registro filtrado indica `(no output)`; los bloques de encabezado y de final no tienen índice de registro. Los diagnósticos de JavaScript identifican `user.cps` con posiciones en el código fuente que empiezan en 1.

**Esta herramienta no ejecuta el filtro de verificación del documento.** Escribe la salida y devuelve éxito incluso cuando el motor emite avisos. Hay una excepción: cuando `onCommand` ha filtrado un registro, la herramienta no escribe ningún programa y devuelve un fallo. `--allow-swallowed` escribe el programa incompleto; un movimiento suprimido sigue quedándose en el último punto escrito, y un ciclo fijo suprimido sigue empezando en el agujero. Los avisos van a stderr, o a `--log` cuando se indica, también en ese fallo, y la traza también se escribe. El archivo de registro solo se escribe cuando hay avisos, por lo que uno antiguo puede estar desactualizado; use rutas nuevas en cada ejecución. Los errores de análisis, de script, de opciones y de archivo devuelven un fallo. La herramienta escribe el programa, el archivo de registro y la traza en un archivo temporal junto al destino y después le cambia el nombre para sustituir al destino. Si falla una escritura, el error indica el nombre del archivo, y el programa que ya estuviera en esa ruta queda como estaba: no queda ningún programa a medio escribir con su nombre. No envíe a una máquina esta salida de depuración como si fuera un programa verificado.

## Ejemplo completo breve

Este postprocesado produce una traza de texto, no código G ejecutable. Rechaza a propósito los demás tipos de movimiento para que un registro no admitido siga siendo visible. Guárdelo como `example.cps`:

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

Guarde esto como `example.cnc` y ejecute el comando anterior:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

La salida es exactamente estas cuatro líneas, cada una terminada con un salto de línea:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
