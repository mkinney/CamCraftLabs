+++
title = "Solución de problemas"
description = "Busque el mensaje que ve, sepa qué significa y cómo solucionarlo."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Esta página está organizada según lo que usted ve. Busque el mensaje (o su comienzo; las partes entre corchetes angulares se rellenan con su operación de mecanizado, herramienta o números), lea qué significa y siga después la solución. Para conocer las reglas en las que se basan los rechazos, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

## La aplicación no abre ninguna ventana

### `no GPU adapter could render to this window`

**Significado.** CamCraft dibuja con la tarjeta gráfica, y ninguno de los adaptadores que probó pudo presentar la imagen en la ventana. A continuación, el mensaje enumera qué se probó y qué se omitió.

**Causas.** Un controlador gráfico antiguo o ausente; un escritorio remoto o una máquina virtual sin GPU; un controlador que funciona solo con un backend gráfico.

**Solución.**
1. Actualice el controlador gráfico y vuelva a iniciar la aplicación.
2. Elija un backend: inicie CamCraft con `--gpu-backend dx12`, `metal`, `vulkan` o `gl`, o asigne uno de ellos a la variable de entorno `CAMCRAFT_GPU_BACKEND`. La opción de línea de comandos tiene prioridad sobre la variable.
3. Si una de las tarjetas no es la correcta, indique el nombre de la que quiere con `--gpu <part of its name>` (o `CAMCRAFT_GPU`).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Significado.** El backend que ha pedido no es ninguno de los cuatro. CamCraft lo rechaza indicando su nombre, en lugar de elegir otro sin avisar.

**Solución.** Corrija la ortografía en `--gpu-backend` o `CAMCRAFT_GPU_BACKEND`. Una opción sin valor (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) se rechaza del mismo modo: indíquele uno.

## El escritorio se bloquea o se reinicia al abrir CamCraft (Linux, dos GPU)

**Significado.** Tiene más de una tarjeta gráfica y CamCraft dibujó su ventana en una tarjeta dedicada que no tiene ningún monitor conectado, mientras que sus monitores están en la otra tarjeta (a menudo la integrada en el procesador). Algunos escritorios Wayland no consiguen tomar la imagen de una tarjeta que no alimenta ningún monitor. Se observó con KDE Plasma 6.8 y una tarjeta Intel Arc en un equipo de sobremesa: el escritorio registra `Vulkan device lost` y puede fallar, lo que cierra todas las ventanas abiertas. Otros programas en la misma tarjeta provocan lo mismo, por ejemplo `vkcube`, así que la causa es el escritorio y el controlador gráfico, no CamCraft.

El registro (`camcraft.log`) indica qué tarjeta se utilizó. Cuando había una segunda tarjeta disponible, contiene además una línea que empieza por `gpu: drawing on the discrete`.

**Solución.** Elija la tarjeta a la que están conectados sus monitores:
1. Inicie CamCraft con `--gpu <part of its name>`, por ejemplo `--gpu "UHD Graphics 630"`, o asigne ese mismo texto a `CAMCRAFT_GPU`. Los nombres figuran en las líneas `gpu: seen` del registro.
2. O ejecútelo mediante X11 en lugar de Wayland, lo que mantiene la tarjeta dedicada: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## El cálculo en la GPU pasa a la CPU

El registro puede informar de `uncaptured GPU error` o `GPU compute device lost`. El dispositivo de cálculo compartido permanece entonces desactivado durante el resto del proceso. CamCraft conserva el motivo del primer fallo, lo registra una sola vez y utiliza la ruta por CPU para los cálculos posteriores de corte de la pieza en bruto. No vuelve a crear repetidamente el dispositivo de cálculo que ha fallado.

Para iniciar con el cálculo desactivado, establezca `CAMCRAFT_GPU_COMPUTE=off` antes de iniciar CamCraft. Esto no selecciona el adaptador que dibuja la ventana. El paso del cálculo a la CPU no permite recuperarse de todos los fallos del controlador gráfico: si la ventana no puede dibujarse, siga los pasos de solución de problemas de la ventana indicados más arriba. El paso a la CPU no omite la verificación ni garantiza la seguridad de la máquina.

## Postprocesado

Todos estos mensajes aparecen en la ventana **Post refused**; no se escribió nada en el archivo.

### `no operations to post`

**Significado.** El documento no tiene ninguna operación de mecanizado que escribir.

**Solución.** Añada una operación de mecanizado, genérela y vuelva a ejecutar el postprocesado.

### `no operations to post: every operation is suppressed`

**Significado.** Hay operaciones de mecanizado, pero todas están desactivadas, por lo que el programa quedaría vacío.

**Solución.** Reactive las operaciones de mecanizado que deban estar en el programa.

### `<operation>: no toolpath yet - generate it first`

**Significado.** La operación de mecanizado nunca se generó, así que no hay nada para el postprocesado.

**Solución.** Seleccione la operación de mecanizado, haga clic en **Generate** y vuelva a ejecutar el postprocesado.

### `<operation>: inputs moved since generation - regenerate before posting`

**Significado.** La trayectoria de la herramienta de la operación de mecanizado está desactualizada. El modelo, la pieza en bruto, la herramienta, el corrector de trabajo o los ajustes propios de la operación de mecanizado cambiaron después de generarla. La página de la operación de mecanizado muestra el mismo estado como `Stale`, con su motivo.

**Solución.** Seleccione la operación de mecanizado y haga clic en **Generate**. Para encontrar todas las operaciones de mecanizado desactualizadas, busque `Stale` en las páginas de las operaciones de mecanizado. Una herramienta con el mismo nombre cargada desde un archivo de biblioteca de herramientas también deja desactualizadas las operaciones de mecanizado que la usan: vuelva a generarlas.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Significado.** La herramienta con la que se creó la operación de mecanizado se eliminó, ya no es una herramienta o no puede realizar el corte de este tipo de operación de mecanizado (el mensaje indica qué necesita la operación de mecanizado). Volver a generar no serviría de nada, así que el postprocesado se bloquea indicando el nombre.

**Solución.** Abra la operación de mecanizado, elija una herramienta adecuada en su pestaña Geometry (o vuelva a añadir la herramienta) y ejecute **Generate** de nuevo.

### `<operation>: tool <n> is not in the library`

**Significado.** El número de herramienta de la operación de mecanizado no está en la biblioteca de herramientas del documento.

**Solución.** Añada la herramienta, o elija otra para la operación de mecanizado, y vuelva a generar.

### `post blocked - <operation>: <n> warning(s): ...`

**Significado.** Las comprobaciones propias de la operación de mecanizado encontraron algo inseguro en su trayectoria de la herramienta. Los movimientos señalados están marcados en la ventana gráfica. Las filas siguientes explican las advertencias habituales.

**Solución.** Lea las advertencias, corrija el ajuste o la geometría que indica cada una y vuelva a generar.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Significado.** La simulación del programa completo detectó material eliminado de la pieza, en cierto número de celdas de la cuadrícula, con la mayor profundidad y su ubicación.

**Causas.** Un exceso para mecanizar demasiado pequeño o negativo; una herramienta demasiado grande para una esquina; la pieza en bruto o el modelo mal colocados entre sí; la trayectoria de la herramienta de una operación de mecanizado anterior que produce un corte en la superficie de acabado.

**Solución.**
1. Ejecute **Simulate** y **Deviate** para ver dónde.
2. Corrija la operación de mecanizado que produce el corte en ese punto (compruebe su exceso para mecanizar, la herramienta y las profundidades) y vuelva a generarla.
3. Vuelva a ejecutar el postprocesado.

### `stock sim did not judge this program: ...`

**Significado.** La simulación de la pieza en bruto no pudo comprobar el programa, por lo que CamCraft no puede afirmar que sea seguro. Cuando además ninguna otra comprobación cubre las operaciones de mecanizado, el postprocesado se rechaza en lugar de darse por bueno sin haberse evaluado.

**Solución.** Lea el motivo que aparece después de los dos puntos. Los motivos típicos son que falta la pieza en bruto (consulte la entrada `no stock yet` más abajo) o que una operación de mecanizado no tiene un resultado actualizado: defina la pieza en bruto, vuelva a generar las operaciones de mecanizado indicadas y vuelva a ejecutar el postprocesado.

### `<operation> carries no generator-time verify verdict`

**Significado.** La trayectoria de la herramienta de la operación de mecanizado se generó sin la comprobación de seguridad que se ejecuta al generar, así que nada la evaluó.

**Solución.** Vuelva a generar la operación de mecanizado.

## Las operaciones de mecanizado quedan desactualizadas tras una actualización

Una compilación nueva puede corregir un defecto de un generador de trayectorias de la herramienta. Cuando una corrección así cambia la trayectoria de la herramienta, cada trayectoria de la herramienta en caché que un proyecto guardó antes de la corrección aparece como desactualizada una vez. Vuelva a generar esas operaciones de mecanizado antes de ejecutar el postprocesado. De este modo, un movimiento erróneo antiguo nunca puede pasar al postprocesado sin avisar.

## Advertencias de verificación (colisiones)

Aparecen en la página de la operación de mecanizado y en la ventana gráfica, y bloquean el postprocesado.

### `shank/holder at move <n> collides with the uncut stock` (o `... the part or an island`)

**Significado.** El mango o el portaherramientas de la herramienta penetra en el material en ese movimiento: la herramienta es demasiado corta para la profundidad, o el portaherramientas es demasiado ancho para el espacio disponible.

**Solución.** Use una herramienta más larga o más voladizo (**Tools**, el portaherramientas y la longitud de la herramienta), un portaherramientas más estrecho o una profundidad de pasada menor, y vuelva a generar.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Significado.** El portaherramientas se acerca a la pieza o a la pieza en bruto sin cortar a una distancia menor que su holgura.

**Solución.** La misma que arriba: más voladizo o un portaherramientas más pequeño.

La simulación NC de un programa externo (un programa que CamCraft no generó) también considera la herramienta tal como está montada: su voladizo, su cuello dibujado y el cuerpo de su portaherramientas, evaluados frente a la pieza, no un simple cilindro. Por tanto, un collarín del portaherramientas que golpea la pieza en un programa así se notifica como un hallazgo de cuerpo de la simulación, y no se da por bueno en silencio.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Significado.** Un movimiento rápido atravesaría la pieza en bruto en lugar de pasar por encima. El movimiento está por debajo del plano de distancia de seguridad, o está en el plano de distancia de seguridad y el propio plano se encuentra dentro de la pieza en bruto. En el segundo caso, la operación de mecanizado lleva además la nota `Clearance in stock: ...` con las alturas.

**Solución.** Suba la altura de distancia de seguridad en la pestaña Heights de la operación de mecanizado hasta la cara superior de la pieza en bruto o más arriba, y vuelva a generar. Rebajar la pieza en bruto con un refrentado en una operación de mecanizado anterior no corrige un plano de distancia de seguridad que está dentro de la pieza en bruto: el primer movimiento de la operación de mecanizado aún tiene que salvar la pieza en bruto tal como estaba al principio (consulte más abajo la entrada sobre el primer movimiento rápido).

La simulación NC de un programa postprocesado o externo realiza el corte de la pieza en bruto siguiendo el orden de operaciones del programa y evalúa cada movimiento rápido respecto a la pieza en bruto que dejan los movimientos anteriores, de modo que allí también se detecta un movimiento rápido que entra en material de la pieza en bruto aún sin cortar. Un movimiento rápido que la comprobación no pudo alcanzar dentro de su presupuesto aparece como "rapid move <n> was not judged (station budget spent)" (movimiento rápido no evaluado: presupuesto de estaciones agotado). Eso no significa que haya superado la comprobación.

### `tool meets the part on rapid move <n>`

**Significado.** La herramienta, su mango o su portaherramientas toca la pieza terminada en un movimiento rápido. El movimiento puede ser una subida o una bajada, no solo un desplazamiento transversal. No es el mensaje sobre la pieza en bruto de más arriba: el plano de distancia de seguridad puede ser correcto. Los diagnósticos muestran los casos de avance rápido contra la pieza en su propio grupo, aparte de los de avance rápido contra la pieza en bruto, cada uno con su número de movimiento. MCP `verify` informa el tipo `rapid_in_part`. Este hallazgo impide el postprocesado.

**Solución.** Seleccione en la ventana gráfica el movimiento indicado en el mensaje. Aleje de la pieza la entrada o el enlace, suba la altura para retirar la herramienta o la altura de distancia de seguridad, o utilice un conjunto de herramienta más corto o más delgado. A continuación, vuelva a generar.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Significado.** Después de un cambio de herramienta, la máquina no sabe en qué posición sobre la mesa se encuentra la herramienta. Primero sube o baja hasta la altura de distancia de seguridad y después se desplaza a esa altura hasta el inicio de la operación de mecanizado. Ese movimiento puede pasar por encima de cualquier parte de la pieza en bruto o de cualquier utillaje. (El postprocesado de Haas, en cambio, sube hasta la altura segura de la máquina cuando el archivo de máquina indica una, y baja en el inicio de la operación de mecanizado. La comprobación es la misma.) Aquí la altura de distancia de seguridad `Z<h>` es menor que la parte superior de la pieza en bruto o de un utillaje (`Z<t>`), por lo que el movimiento podría chocar con ella. La comprobación considera toda la pieza en bruto tal como estaba al principio y todos los utillajes del amarre, estén donde estén, porque no se conoce el lugar del que viene la herramienta. En una operación de mecanizado inclinada (3+2), las alturas se miden a lo largo de la herramienta inclinada, desde el origen del plano inclinado.

**Solución.** En la pestaña Heights de la operación de mecanizado, suba la altura de distancia de seguridad por encima de `Z<t>` y vuelva a generar. Esto también se aplica a una operación de mecanizado dentro de una cajera cuyo corte ya realizó una operación anterior: su altura de distancia de seguridad debe seguir quedando por encima de la parte superior de la pieza en bruto tal como estaba al principio, y de la parte superior de cada utillaje.

El postprocesado y **Verify** vuelven a realizar esta comprobación con los utillajes y la pieza en bruto tal como están ahora, sin volver a generar. Un utillaje que añada o suba después de Generate se detecta en el postprocesado, y un utillaje que mueva para dejar libre el primer movimiento ya no retiene el postprocesado. Cuando esa nueva comprobación no puede terminar, o no puede evaluar la mesa de la máquina, se mantienen los veredictos del último Generate, y la línea del postprocesado lo indica. La página de la operación de mecanizado muestra el veredicto del último Generate hasta que la operación se genera de nuevo.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Significado.** La misma comprobación que en la entrada anterior, en una operación de mecanizado inclinada (3+2). Las alturas se miden a lo largo de la herramienta inclinada. `<h>` es la altura de distancia de seguridad tal como la define la operación de mecanizado, y `<t>` es la esquina más alta de la pieza en bruto o de un utillaje, medida de la misma forma. La esquina más alta está en el lado que la inclinación levanta, por lo que puede quedar más alta que la parte superior de la pieza en bruto cuando esta está en posición vertical, sin inclinar.

**Solución.** En la pestaña Heights de la operación de mecanizado, suba la altura de distancia de seguridad al menos `<d>` mm y vuelva a generar.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Significado.** La herramienta, el portaherramientas o un movimiento rápido golpea un tornillo de banco, una brida u otro utillaje del amarre. La comprobación utiliza la herramienta tal como está montada: el voladizo, el cuello dibujado y el cuerpo del portaherramientas. La simulación NC de un programa postprocesado evalúa esa misma forma montada respecto a los utillajes.

**Solución.** Mueva o cambie de tamaño el utillaje en la página Fixtures del amarre, o modifique la operación de mecanizado para que no lo toque (una herramienta más larga, una aproximación distinta), y vuelva a generar.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Significado.** El amarre tiene sujeción de la pieza, y la comprobación de utillajes se ejecutó sin la carcasa del husillo, porque el archivo de máquina no indica ningún tamaño para ella (o no hay ninguna máquina montada: en ese caso la línea dice "no machine is mounted" (no hay ninguna máquina montada)). Se comprobaron la herramienta, el mango y el portaherramientas. CamCraft nunca presupone un tamaño de carcasa. Tanto el informe de verificación como la simulación NC muestran esta línea. Es una línea "not judged" (no evaluado), no una comprobación superada.

**Solución.** Indique el diámetro y la longitud del cuerpo del husillo en el cabezal de la máquina (`body_diameter` y `body_length` en el archivo `.mch`), o monte una máquina que los indique, y verifique de nuevo. Hasta entonces, compruebe en la máquina la distancia de seguridad entre la carcasa del husillo y la sujeción de la pieza.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Significado.** El amarre tiene sujeción de la pieza, y el archivo de máquina indica solo la nariz del husillo (`body_nose_only: true`). La comprobación de utillajes evaluó la herramienta, el mango, el portaherramientas y la nariz, pero no el cabezal del husillo, más ancho, que está por encima de la nariz. Los archivos de Tormach PCNC 770 y PCNC 1100 muestran esta línea: Tormach publica el tamaño de su nariz, pero no la forma completa del cabezal. Es una línea "not judged" (no evaluado), no una comprobación superada.

**Solución.** Compruebe en la máquina la distancia de seguridad entre el cabezal del husillo y los elementos altos de sujeción de la pieza. Si conoce la forma de su cabezal, indique en su propia copia del archivo de máquina un cuerpo que lo contenga y elimine `body_nose_only`.

### `flat or bull-nose rest unmeasured from move <n>`

**Significado.** El verificador Envelope comprobó respecto al sólido del modelo, en busca de sobrecortes, los movimientos de corte rectos, con la herramienta en posición vertical (sin inclinar), de fresas de vástago planas o tóricas (los movimientos en arco o con la herramienta inclinada se rechazan por precaución como sobrecortes), pero no midió el material restante de la pieza en bruto para esas fresas. Sí lo mide para un acabado 3D Finish Waterline con la profundidad de pasada (Stepdown) indicada; aun así, verá allí esta advertencia cuando el modelo tenga más caras de las que la comprobación muestrea, o una cara orientada hacia abajo dentro de los niveles. MCP `verify` informa de esto como tipo `rest_unjudged`.

**Solución.** Como el material restante de la pieza en bruto que no se ha medido nunca se considera cero, esta advertencia retiene el postprocesado. Utilice una fresa esférica para las operaciones de mecanizado de acabado Envelope, o compruebe el modo de la operación y el tipo de herramienta antes del postprocesado.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Significado.** Un acabado 3D Finish Waterline con una fresa de vástago plana o tórica deja material de la pieza en bruto que la fresa no puede alcanzar: colocada para tocar el modelo en ese punto, haría un corte en una cara vecina. La causa habitual es una esquina interior con un radio menor que el de la herramienta. El número es la mayor cantidad de material de la pieza en bruto que queda, medida a partir de los cortes de esta operación de mecanizado. MCP `verify` informa de esto como tipo `rest_unformed`.

**Solución.** La advertencia retiene el postprocesado, incluso cuando una operación de mecanizado posterior vaya a mecanizar la esquina. Utilice una herramienta cuyo radio no sea mayor que el de la esquina.

## Límites de la máquina

### `machine <name>: <n> limit problem(s): ...`

**Significado.** El programa pide más de lo que la máquina montada declara que puede hacer. Cada problema se indica por separado. Dos que verá a menudo:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (o `below`): la velocidad del husillo está fuera del rango de la máquina.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: un movimiento sobrepasa el final de un eje.

**Causas.** El programa está realmente fuera del rango de la máquina, o el número del archivo de máquina es erróneo.

**Solución.**
1. Para las rpm, cambie la velocidad del husillo de la operación de mecanizado (o la de la herramienta).
2. Para una carrera, mueva el decalaje de origen o la pieza de modo que el movimiento quede dentro de la carrera, o elija otra máquina.
3. Si el número del archivo de máquina es erróneo, corríjalo en el editor de máquinas según el manual de la máquina.

## Pieza en bruto, amarres y utillajes

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Significado.** La operación de mecanizado necesita una pieza en bruto para sus cálculos y el amarre no tiene ninguna.

**Solución.** Vaya a Setup > Stock y defina la pieza en bruto (consulte [Amarres](@/guide/set-up/setups.md)); después, vuelva a generar. El cuadro de diálogo del tornillo de banco dice lo mismo con otras palabras: un tornillo de banco sujeta la pieza en bruto, no el modelo importado.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Significado.** El tornillo de banco y la pieza en bruto se solapan, por lo que no se puede colocar el tornillo de banco.

**Solución.** Aparte el tornillo de banco de la pieza en bruto (o corrija el tamaño o la posición de la pieza en bruto en la página Stock) y vuelva a colocarlo.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Significado.** Una operación 2D Pocket, 2D Adaptive o 2D Offset que parte de la pieza en bruto, alrededor de material de la pieza que se conserva, no puede colocar la fresa en ningún punto de la franja de pieza en bruto una vez aplicados los controles de área y las creces. En una franja rectangular entre la pieza en bruto y la pieza, el mensaje incluye `(minimum side width <w>)`; en las franjas curvas, cóncavas o con varias islas se omite esa anchura. Todas las longitudes están en las unidades del documento.

**Solución.** Utilice una herramienta más pequeña, aumente el margen de la pieza en bruto en Setup > Stock, reduzca las creces o, en su lugar, haga el corte del exterior de la pieza con un contorneado **2D Contour**.

## Herramientas

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Significado.** Una herramienta de torno no tiene orientación de plaquita, por lo que CamCraft no puede saber con qué esquina se toca para el reglaje.

**Solución.** Abra la herramienta en el editor de herramientas y ajuste su orientación de torno al número del 1 al 9 que corresponda a la plaquita.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Significado.** No se ha aceptado el portaherramientas que ha dibujado, importado o elegido de la biblioteca. A continuación se indica el motivo. Para un portaherramientas de la biblioteca puede ser `a Ø<d> mm shank does not fit - the holder takes <sizes>` o `there is no holder '<name>' in the holder library`; para un cuerpo de herramienta, `the tool body reaches into the flutes`.

**Solución.** Elija un portaherramientas que admita el mango de la herramienta, o corrija el perfil para que empiece en el extremo del mango, y aplíquelo de nuevo. La herramienta conserva el cilindro de su portaherramientas hasta que se acepte un perfil.

## El programa no se escribe

### `cannot write <path>: <reason>`

**Significado.** No se ha podido guardar el programa NC en el lugar que eligió. No se ha realizado ningún postprocesado.

**Causas.** La carpeta no existe o es de solo lectura, el archivo está abierto en otro programa o el disco está lleno.

**Solución.** Cierre el archivo en el otro programa, elija una carpeta en la que pueda escribir y vuelva a ejecutar el postprocesado.

### `<operation>: no post resolved for its setup`

**Significado.** El amarre de la operación de mecanizado no tiene postprocesado.

**Solución.** Abra la página Post del amarre y elija un postprocesado integrado, o cargue un script de postprocesado `.cps` con **Load post (.cps)**.

## Importar un modelo

### `file is empty`

**Significado.** El archivo que ha elegido no tiene contenido.

**Solución.** Vuelva a exportar el modelo desde su programa de CAD e importe el archivo nuevo.

### `corrupt STL: <reason>` (también `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Significado.** No se pudo leer el archivo con el formato que indica su extensión. El motivo que aparece después de los dos puntos indica dónde falló. No se importó nada.

**Causas.** Un archivo cortado por una copia o una descarga fallida; un archivo renombrado con otra extensión; una exportación que escribió algo que no es un modelo.

**Solución.** Vuelva a exportar desde el programa de CAD y compruebe que el archivo se abre en él.

### `STEP model not meshed: <reason>`

**Significado.** El archivo STEP se leyó, pero CamCraft no pudo generar una retícula de un cuerpo que se mantenga dentro de la tolerancia de importación. El motivo nombra el cuerpo y lo que impidió generar la retícula. No se importó nada: una retícula que está fuera de su tolerancia nunca se usa para una trayectoria de la herramienta.

**Causas.** La mayoría de las veces se trata de un límite del mallador, no de un defecto del archivo. Por ejemplo, `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` indica que el mallador dejó de refinar la cara 0 cuando sus triángulos todavía se separaban 0.27 mm de la superficie, y la importación necesita 0.005 mm. Otros motivos nombran un cuerpo demasiado grande para la tolerancia, o una retícula que no se cierra.

**Solución.** En el caso de una cara o una arista que quedó `capped`, vuelva a exportar esa superficie o curva en una forma más sencilla (por ejemplo, como una B-spline de grado 3), o importe un STL de la pieza. Para los demás motivos, vuelva a exportar el modelo o importe un STL.

### Subdivisión de curva STEP rechazada

**Significado.** Una arista o una curva de barrido es discontinua, produce puntos no finitos o supera el presupuesto limitado de evaluaciones. El mensaje nombra la arista y la envolvente (shell), o la cara de barrido. CamCraft detiene esa importación en lugar de dedicar un tiempo ilimitado a subdividirla.

**Solución.** Repare o vuelva a exportar la geometría de origen. Un nodo de unión de una B-spline puede ser válido; un salto real no se puede hacer seguro con una tolerancia amplia.

Una envolvente (shell) que incluye la misma cara más de una vez se rechaza al leer la envolvente, antes de mallar ninguna cara. El mensaje nombra la cara, por ejemplo "face #53 is used twice" (la cara se usa dos veces). Corrija el modelo de origen; no amplíe una tolerancia para saltarse el error.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Significado.** Es una nota, no un rechazo. Un modelo de superficies (una lámina, no un sólido cerrado) tiene dos caras cuyas aristas abiertas discurren una junto a otra, pero no están unidas: una grieta dentro de la lámina. La nota nombra cada par de caras una sola vez (los ocho primeros y después "and N more" (y N más)) y la separación más ancha. La lámina se importa como antes. En una lámina muy grande aparece en su lugar "the free edges of the sheet were not checked for gaps between its faces" (no se comprobó si las aristas libres de la lámina dejan separaciones entre sus caras).

**Solución.** Si la grieta afecta a la trayectoria de la herramienta, cosa o una esas caras en el programa de CAD y vuelva a importar el archivo.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Significado.** No se pudo mallar un sólido de forma cerrada, y CamCraft no pudo nombrar las caras que quedan abiertas. Rechaza la importación en lugar de entregar un modelo con un hueco que ningún mensaje señala.

**Solución.** Repare o vuelva a exportar el sólido en el programa de CAD.

### Importación STEP rechazada por un vértice separado de sus aristas

**Significado.** Tras la reparación automática, el sólido todavía tiene una separación entre extremos mayor que el límite de importación. El límite es 0.001 mm cuando el archivo no indica ninguna tolerancia; un archivo que indica una recibe esa tolerancia, dentro del intervalo de 0.001 a 0.01 mm. El mensaje de rechazo indica el límite utilizado y da la separación y las coordenadas, en milímetros, del vértice con la peor separación, por ejemplo `vertex (40.000000, 40.000000, 60.500000) mm`, para que pueda encontrarlo en el programa de CAD.

**Solución.** Repare o vuelva a exportar el modelo en ese vértice.

Algunos archivos se leen con menos problemas que antes. Un sólido ya no se rechaza cuando el núcleo termina una curva generada sobre una cara a un error de redondeo de su arista (una arista elíptica de Fusion sobre un radio de esquina). Un archivo cuyas aristas curvas no quedan sobre sus superficies y que indica una tolerancia se puede mallar una vez más con una tolerancia más amplia que la solicitada, hasta donde lo permitan las separaciones de sus aristas. Ese modelo tiene una fidelidad reducida, y las comprobaciones lo tratan como tal; un archivo que ni siquiera así se puede mallar se rechaza, y el mensaje nombra la tolerancia solicitada. Al cancelar la lectura de un STEP, ahora el proceso también se detiene durante la generación de las curvas de una cara con muchas aristas.

### el modelo '<model>' fue `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Significado.** El modelo se cargó para su inspección, pero a una envolvente (shell) cerrada del STEP le faltan paredes después del mallado. La página del modelo y el estado de la importación nombran el hueco. Todas las operaciones de mecanizado sobre el modelo se rechazan en el postprocesado porque no se puede confiar en ninguna comprobación de sobrecorte contra él.

**Solución.** Vuelva a exportar el modelo o importe un STL en buen estado. Un presupuesto de facetas mayor corrige las superficies toscas, pero no estas paredes que faltan. Las importaciones de cuerpos de herramienta y de utillajes siguen rechazando esas envolventes en lugar de cargarlas incompletas.

### `unsupported file type: <ext>`

**Significado.** CamCraft lee archivos STEP, STL y OBJ; esta extensión no es ninguna de ellas.

**Solución.** Exporte el modelo como STEP (la mejor opción, porque conserva las superficies exactas), STL u OBJ.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Significado.** Los archivos IGES (`.iges`, `.igs`) y los archivos CAD nativos (por ejemplo `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) se rechazan expresamente por su tipo: CamCraft no tiene ningún lector para ellos. La aplicación de escritorio tiene una fila **cadmpeg program** en **Settings > Tools and import** para un programa que convierta archivos nativos a STEP, pero todavía no se convierte ningún formato nativo por medio de él. En la versión para navegador, esos mismos archivos se rechazan antes de que empiece la importación.

**Solución.** Vuelva a exportar el modelo como STEP desde su programa de CAD.

### `model exceeds the import limit`

**Significado.** El modelo tiene más facetas de las que puede contener una importación.

**Solución.** Exporte una retícula más tosca, o un archivo STEP (al importarlo se tesela ajustándose a un presupuesto).

### `imported mesh contains non-finite coordinates`

**Significado.** El archivo contiene una coordenada que no es un número, por lo que no se puede confiar en el modelo.

**Solución.** Repare o vuelva a exportar el modelo en el programa de CAD.

### `the STEP file states no length unit`

**Significado.** El archivo STEP no tiene ninguna unidad de longitud en sus contextos de unidades. CamCraft no lee el modelo en una unidad supuesta, porque una suposición errónea hace la pieza 25.4 veces demasiado grande o demasiado pequeña.

**Solución.** En la aplicación de escritorio, elija la unidad en la pregunta **Length unit** que muestra la importación. Un script o un cliente MCP vuelve a importar el archivo con `units` establecido en `"mm"` o `"in"`. En el caso de un portaherramientas o un utillaje, vuelva a exportar el archivo con su unidad indicada. CamCraft no guarda la respuesta: la siguiente importación del archivo, incluida la que sigue a un cambio en un archivo vinculado, vuelve a preguntar.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Significado.** Un archivo STEP declara más de una unidad de longitud y no coinciden. CamCraft lo rechaza en lugar de suponer la escala de su pieza.

**Solución.** Vuelva a exportar el archivo STEP con una sola unidad de longitud. Un archivo en pulgadas que llega 25.4 veces demasiado pequeño o grande se exportó sin indicar la unidad: compruebe el tamaño en la página del modelo y vuelva a exportarlo en milímetros.

### Se rechaza o se vuelve a intentar una retícula de mecanizado

Una retícula de mecanizado es la superficie que leen las comprobaciones de sobrecorte. Si su desviación medida respecto al modelo supera la tolerancia solicitada, CamCraft vuelve a intentarlo una vez con la mitad de la cuerda, mantiene todas las comprobaciones de aceptación y registra la cuerda más fina en el informe de la retícula. La desviación en las caras spline y de revolución se mide por proyección ortogonal, y la cota cubre la superficie entre los puntos de muestreo, no solo los puntos de muestreo. Una retícula cuya cota sigue superando la tolerancia se rechaza con un mensaje que la nombra. Vuelva a exportar un modelo con caras más sencillas, o acepte una tolerancia más amplia solo si la pieza lo permite.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Significado.** El modelo STEP se teseló de forma más tosca que con el límite habitual para no superar el presupuesto de facetas, y la página del modelo lo indica.

**Solución.** Si necesita comprobaciones más estrictas, aumente el **STEP facet budget** en la página del modelo y vuelva a importar. Cuando una cara ha alcanzado el límite de evaluaciones de refinamiento, o no se ha podido medir una cara curva, un presupuesto mayor no sirve de nada: vuelva a exportar el modelo o importe un STL.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Significado.** Las comprobaciones de seguridad de la operación de mecanizado necesitan un modelo más fino que el importado, por lo que el postprocesado se bloquea en lugar de darse por válido sin haberse evaluado. Una forma relacionada termina en `imported too coarsely to verify; re-import with a larger STEP facet budget`. Otras dos formas nombran su causa: `imported too coarsely to verify because a face hit the refinement evaluation cap` y `imported too coarsely to verify because a curved face could not be measured`. La causa se conserva con el modelo a través de las modificaciones, al deshacer y en el archivo de proyecto.

**Solución.** Haga lo que dice el mensaje. En la forma general, vuelva a importar el modelo con un **STEP facet budget** mayor y después regenere. En el caso del límite de evaluaciones o de una cara curva sin medir, un presupuesto mayor no sirve de nada: vuelva a exportar el modelo desde su programa de CAD, o importe un STL, y después regenere.

## Torneado

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Significado.** A una operación de mecanizado de torneado se le asignó una herramienta que no es una plaquita de torneado. El mismo texto empieza así para Profile Rough (desbaste de perfil), Profile Finish (acabado de perfil), Chamfering (achaflanado), Taper Turning (torneado de conicidad) y Multi-Pass Turning (torneado de varias pasadas).

**Solución.** Elija una plaquita de torneado en la pestaña Geometry de la operación de mecanizado.

### `the part's axis of revolution is not the lathe spindle: ...`

**Significado.** La pieza está inclinada, o queda fuera del eje central del husillo, por lo que, si se torneara tal como sale del postprocesado, el corte produciría una conicidad o una excéntrica. El mensaje indica la inclinación y el desfase.

**Solución.** Alinee el eje de la pieza con el eje Z global y desplace el origen pieza hasta el husillo, como indica el mensaje, y después regenere.

### `a Plasma Profile operation cannot be posted through a lathe post` (también Probe)

**Significado.** Un postprocesado de torno hace girar la pieza a la velocidad de la herramienta; una operación de mecanizado que no sea de torneado se escribiría mal. Un mensaje que empieza por `a <kind> operation would be posted on the work spindle` es el mismo rechazo para una operación de mecanizado de fresado.

**Solución.** Genérela con el postprocesado de su propia máquina, haga el corte como herramienta motorizada con eje C si la máquina dispone de ella, o suprima la operación de mecanizado.

## Plasma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Significado.** La herramienta de la operación de mecanizado no es una antorcha.

**Solución.** Elija una herramienta de tipo antorcha; su diámetro es el ancho del corte.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Significado.** Una operación de mecanizado de plasma no tiene trayectoria de la herramienta, así que las comprobaciones de secuencia de operaciones de corte y de ancho del corte no tenían nada que evaluar.

**Solución.** Seleccione la operación de mecanizado, haga clic en **Generate** y vuelva a ejecutar el postprocesado.

### `the 3D stock sim does not run for plasma`

**Significado.** No es un fallo: el informe dice que una antorcha se evalúa con las reglas de plasma (secuencia de operaciones de corte, cruce del ancho del corte y similares) y no con la simulación 3D de la pieza en bruto.

**Solución.** Ninguna; si las reglas de plasma rechazan el programa, el postprocesado indica el problema.

## Informar de un problema o solicitar una función

Abra **Report an issue** en la barra de estado, junto a **Debug info**. Escriba un título breve y elija **Report a bug** o **Request a feature**. CamCraft abre en el navegador una incidencia de GitHub ya rellenada. El título, la información de diagnóstico y la etiqueta de error o de mejora vienen rellenados. Añada lo que ocurrió y los pasos para reproducirlo, y después envíe la incidencia en GitHub. Abrir el navegador no la envía por usted.

El mismo botón solicita una captura de pantalla de toda la ventana de la aplicación y la copia en el portapapeles. Pegue la imagen en la descripción de la incidencia de GitHub. La línea de estado confirma la copia o informa de que no llegó ninguna captura. Revise primero las incidencias abiertas para evitar un duplicado. Si CamCraft no puede volver a leer la imagen de la ventana, la línea de estado lo indica y no se queda en el estado de copia. El informe de texto completo se conserva.

## Ajustes de conexión de AI Chat

Abra **AI Chat** desde **View > Panels**. Elija un **Provider** y un **Model**. Las versiones de escritorio admiten Anthropic, OpenAI (modelos de ChatGPT), Gemini y Ollama. Todos los ajustes predefinidos locales del panel usan Ollama. El panel no tiene ningún campo para el endpoint. Para otros entornos de ejecución y agentes externos, consulte la [guía de IA](../../automate/ai/). Las claves de los servicios en la nube se toman primero de `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` o `GEMINI_API_KEY`, y después del llavero del sistema operativo. Use **Set API key...** en el panel para guardar una clave en el llavero del sistema operativo; las claves no se guardan en el proyecto ni en las preferencias.

**Offline only** (en **Settings > AI**) se recuerda entre ejecuciones y solo permite endpoints de bucle invertido (loopback) en este ordenador. Desactívelo para usar un proveedor en la nube. Un endpoint HTTP sin cifrar que no sea local se rechaza. Esto es una breve referencia sobre la conexión; consulte la [guía de IA](../../automate/ai/) para ver todos los pasos de configuración.

## Aún sin cubrir

Los rechazos de electroerosión por hilo y por penetración todavía no están en esta página. Si encuentra un mensaje que no aparece aquí, [infórmenos](https://github.com/NeoTech/Camcraft/issues) con el texto y, si puede, el archivo del proyecto.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
