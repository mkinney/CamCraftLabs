+++
title = "Operaciones de mecanizado de fresado 2D"
description = "Una sección por cada tipo de fresado 2D y de agujero: para qué sirve, sus ajustes principales y valores predeterminados, qué selecciona y los rechazos que es más probable que encuentre."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de los tipos de operación de mecanizado de los grupos **Milling 2D** y **Drilling** de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md) (para Probe, consulte [Medición con palpador](@/guide/operations/operations-probing.md)). Sobre las pestañas en sí y lo que selecciona un clic, consulte esa página; sobre lo que significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (pulgadas en un documento en pulgadas) y los avances en mm/min (in/min). Los valores predeterminados siguientes son aquellos con los que empieza una operación de mecanizado recién creada: avance 1200, avance de profundización 300, fresado en concordancia activado, distancia de seguridad 25 por encima de la cara superior de la pieza en bruto, parte superior en la parte superior del modelo, parte inferior en la parte inferior del modelo, profundidad de pasada 5, anchura de fresado 3 y, cuando el tipo lo tiene, un plano de referencia para retirar la herramienta 10 por encima de la cara superior de la pieza en bruto. Una operación de mecanizado a la que se cambia el tipo conserva los números que ya tenía. Cajera, Adaptativo 2D y Desfase 2D dimensionan su hélice de entrada a 0.4 x el radio de la herramienta cuando se crean con una herramienta.

Cada tipo de operación de mecanizado comprueba su herramienta. Refrentado, Contorneado, Cajera, Adaptativo, Desfase, Ranura, Ranura trocoidal, Circular y Mandrinado cortan con una fresa frontal plana o tórica; una Ranura con **Floor radius** (una ranura de fondo redondo) corta con una fresa frontal de punta esférica; Trazado y Grabado admiten cualquier fresa o una herramienta con conicidad; V-Carve solo admite una fresa de achaflanar (fresa en V); Ranura de contra despulla solo admite una fresa para ranuras en T, para chaveteros, de cola de milano o de tipo piruleta. Una herramienta incorrecta se rechaza con un mensaje que la nombra ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), y a un documento sin ninguna herramienta adecuada se le indica que añada una a la biblioteca de herramientas.

Use Ctrl+click para crear una selección de elementos a partir de varias aristas. CamCraft acepta la primera arista incluso cuando esa arista por sí sola no puede definir una región; **Generate** comprueba la selección completa. Una fila Boundary (límite) activada acepta caras y aristas con independencia del modo de selección de la barra de herramientas. Su límite abierto puede contener cadenas separadas que conservan el área entre ellas. Las cadenas que se cruzan, se tocan o son ambiguas se rechazan; Contorneado sigue recorriendo una sola cadena de límite abierta. Los límites Include y Exclude deben seguir siendo cerrados. Un límite Include o Exclude también puede ser una cadena cerrada o una capa entera de un croquis DXF colocado. Una cadena abierta en ese caso se rechaza con un mensaje que la nombra ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Un límite restringe la trayectoria de la herramienta o se rechaza. En una operación de mecanizado de vaciado como Cajera 2D, un Include que queda totalmente dentro del área ya mecanizada "adds no area, so it limits nothing" (no añade área, así que no limita nada) y se rechaza con un mensaje que lo nombra al generar: para mantener el corte dentro de ese bucle, defínalo como **Boundary**. Un límite que se ve de canto a lo largo del eje de la herramienta de la operación de mecanizado no delimita ningún área ahí, y se rechaza al definirlo. Una trayectoria de la herramienta guardada antes de esta regla aparece como **Stale** una vez y se genera de nuevo.

En **Geometry > Boundary > Tool**, **Inside boundary offset** desplaza la arista o el bucle de cara seleccionado antes de la contención de la herramienta: un valor positivo amplía el área hacia fuera y un valor negativo la reduce. **Outside boundary offset** desplaza solo el límite de un contorno abierto situado del lado de la pieza en bruto; la arista seleccionada no se mueve. Por ejemplo, Outside boundary offset -2 mm retrae las pasadas en vacío 2 mm hacia dentro sin mover la arista del lado de la pieza. Un área cerrada no tiene lado exterior, así que ese ajuste no tiene efecto en ella. Los límites que se cruzan o son ambiguos se siguen rechazando; corrija las selecciones en lugar de añadir un desfase.

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

<a id="dxf-profiles"></a>

## Perfiles DXF

Un perfil DXF pertenece a la pieza en bruto de un amarre; no es un modelo sólido. Consulte [Colocar un perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Una operación de mecanizado 2D puede indicar el perfil como su origen. **Contorneado 2D, Chaflán 2D, Trazado, Grabado, Ranura, Ranura trocoidal, Cajera 2D, Adaptativo 2D y Desfase 2D generan a partir de cadenas o capas seleccionadas.** Los demás tipos 2D, incluido Refrentado, se rechazan con un mensaje que los nombra y no dejan ninguna trayectoria de la herramienta. Contorneado 2D, Chaflán 2D, Trazado y Grabado también generan a partir de un perfil entero. Chaflán requiere cadenas dibujadas cerradas: un dibujo abierto no indica ningún lado del material. Para achaflanar una arista abierta de la pieza, seleccione en su lugar esa arista en el modelo; una arista abierta del modelo toma su lado de la pared que tiene debajo. Contorneado, Trazado y Grabado también admiten cadenas abiertas con sus propias restricciones. Un perfil entero se rechaza como origen de Cajera 2D, Adaptativo y Desfase. Seleccione en su lugar las cadenas cerradas deseadas o una capa. Ranura y Ranura trocoidal requieren un solo contorno de ranura o una sola línea de centros seleccionada, no el perfil entero. Una operación de mecanizado corta una cadena: cree una operación de mecanizado para cada ranura de una capa. Una línea de centros puede ser recta o curva (líneas y arcos tangentes, consulte Ranura más abajo). Una cadena cerrada se interpreta siempre como un contorno de ranura, nunca como una línea de centros. Contorneado por hilo, fuera del grupo de fresado, admite una cadena cerrada seleccionada, sujeta a sus comprobaciones de hilo y de pieza en bruto. Un perfil no tiene parte superior ni inferior de modelo: use referencias de altura fijas o de la pieza en bruto. Las operaciones de mecanizado 3+2 inclinadas sobre perfiles se rechazan.

En [Chaflán 2D](#2d-chamfer), una cadena dibujada no da permiso para achaflanar una pieza que se conserva. La comprobación de recubrimiento de toda la selección usa las regiones muestreadas, con el margen para curvas y cuadrícula descrito más abajo. No es una prueba de intersección exacta de las curvas originales. Las cadenas idénticas y las cadenas anidadas que comparten un límite también se rechazan. Estas comprobaciones se aplican antes de la generación con cualquier desfase de punta y lado del material, incluido Auto. Las regiones muestreadas separadas, estrictamente anidadas, que se tocan por una arista o que se tocan en un punto siguen siendo admisibles, sujetas a las comprobaciones de lado, herramienta y holgura del desfase que figuran más abajo. Las curvas anidadas analíticamente que estén más próximas que su error de muestreo pueden tener límites muestreados que se cruzan y ser rechazadas. Pequeños efectos de aliasing de la cuadrícula también pueden convertir un contacto real en un rechazo por límites coincidentes; esto no garantiza que todo contacto real o toda curva anidada se genere.

## Creces en el fondo

En **Heights**, en **Face**, **Contorneado 2D** o **Cajera 2D**, defina **Creces en el fondo** para ajustar el último nivel de corte. Un valor positivo deja material por encima de **Bottom Z** o **Cut Z**. Un valor negativo corta por debajo de esa altura allí donde las comprobaciones de pieza, pieza en bruto y utillaje lo permiten. Cero mantiene los niveles de corte habituales. **Stock to leave** sigue definiendo las creces radiales en la pared. CamCraft rechaza un último nivel situado en el **Top Z** de la operación de mecanizado o por encima de él. Para unas creces distintas de cero en **Face**, active **Stage down to Cut Z** y defina **Top Z** y **Stepdown**. **Top Z** da a CamCraft un límite explícito para el último corte. Para un **Face** de un solo plano sin **Top Z**, deje **Creces en el fondo** en cero.

Los proyectos antiguos y las recetas de corte sin **Creces en el fondo** guardado se cargan con cero. Una biblioteca que contenga cualquier valor de creces distinto de cero usa la versión 2 de recetas de corte. Un CamCraft anterior rechaza la biblioteca entera mientras alguna de sus recetas tenga creces distintas de cero. Una biblioteca con solo creces de cero usa la versión 1.

## Refrentado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vista superior de pasadas de refrentado paralelas sobre la cara superior de la pieza en bruto.](../../../operation-paths.svg#Face)

**Para qué:** eliminar el material en bruto por encima de la pieza, normalmente la primera operación de mecanizado. Un Refrentado nuevo corta por niveles desde la cara superior de la pieza en bruto hasta la parte superior de la pieza. El inicio y la salida son **Automatic**. En el grupo **Geometry** abierto, **Pick start** o **Pick exit** y un clic en la pieza o en la pieza en bruto escriben el punto; el generador lo ajusta a una esquina de la cara. **Type X Y** parte de la esquina automática. Elíjalo en lugar de una cajera cuando el área que hay que vaciar es toda la cara superior de la pieza en bruto, no una región dentro de la pieza.

**Selecciones:** no se necesita ninguna. De forma predeterminada, realiza el refrentado de todo el contorno de la pieza en bruto; las selecciones lo limitan a un área más pequeña.

Cuando selecciona una cara, la leyenda de alturas de la ventana gráfica muestra una fila **Picked face** bajo **Cut**: la altura de la cara y el material en bruto que tiene encima. La fila no cambia ninguna altura. Si la selección no da ningún plano, la fila indica por qué y qué seleccionar en su lugar. Por ejemplo, un "open body" (cuerpo abierto) tiene un agujero en su retícula: repare la retícula o seleccione una cara de un cuerpo cerrado. En una vista estrecha, la fila usa dos líneas, o muestra solo la altura o la causa.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Cut Z | parte superior del modelo + 0 (cara superior de la pieza en bruto + 0 cuando no hay ninguna pieza cargada) |
| Alturas | Bajar por niveles hasta Cut Z (Top Z, profundidad de pasada) | activado: Top Z vacío (desde la cara superior de la pieza en bruto), profundidad de pasada 0.5 mm |
| Alturas | Creces en el fondo | 0 |
| Pasadas | Anchura de fresado (separación en Y) | 3 |
| Pasadas | Agujeros | Pasar por encima (o Cortar a través del vacío, pasar por encima de las islas; Cortar en línea recta a través de los agujeros) |
| Pasadas | La pasada empieza en | Auto, no se usa: las filas van de borde a borde, así que no hay un orden interior ni exterior |

En **Passes**, active **Arc turns at row ends** para dar un redondeo a los giros entre las filas de refrentado. Con **Arc radius = half the row spacing**, el giro es un semicírculo allí donde cabe. Para definir un **Arc radius** menor, desmarque esa casilla. Donde hay espacio, CamCraft une dos cuartos de arco con un movimiento recto fuera del área de refrentado.

**Do not touch** está en **Geometry > Boundary > Boundaries**. Elija **Pick protected**, seleccione caras del modelo o cadenas de aristas y, a continuación, elija **Done** y **Apply**. **Clearance** añade espacio alrededor del conjunto completo de la herramienta (zona de dientes, mango y portaherramientas). Las filas de refrentado se detienen antes de los elementos protegidos cuando todos los niveles conservan espacio seguro; el material de esa zona queda sin refrentar. Cuando un elemento protegido impide uno o más niveles inferiores de refrentado, de modo que el refrentado se detendría por encima de **Cut Z**, CamCraft rechaza la operación de mecanizado con un mensaje que da los nombres (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), en lugar de detenerse antes solo con una nota. Cuando ningún nivel tiene espacio seguro para refrentar, CamCraft la rechaza con `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Los elementos protegidos permanecen resaltados mientras la operación de mecanizado está seleccionada.

**El mayor paso lateral.** Un refrentado rechaza un paso lateral mayor que el ancho que su herramienta limpia en una fila: quedaría un nervio entre dos filas. Una fresa de vástago limpia su diámetro. Una fresa tórica limpia su parte plana, es decir, el diámetro menos dos radios de esquina: una fresa tórica de 10 mm con un radio de esquina de 1 mm admite como máximo 8 mm. Una fresa de planeado con plaquitas intercambiables limpia su diámetro de corte en la punta (DC) menos dos radios de punta, no el diámetro mayor de la parte superior de su corte: una fresa de 45 grados con DC 50 y una punta de 0.8 mm admite como máximo 48.4 mm. Un refrentado nuevo empieza con 3 mm para cualquier herramienta, así que defina un paso lateral menor para una fresa de vástago de 2 mm. Un refrentado que solo necesita una fila no lee el paso lateral.

**Lo que la parte plana no alcanza.** Una fresa tórica o una fresa con un ángulo de posición deja material por encima de Cut Z donde su parte plana no llega: a lo largo de una pared, a lo largo de los bordes de una cara más ancha que la parte plana que solo necesita una fila, y junto a un agujero que las pasadas cruzan sin elevarse. La operación de mecanizado se muestra entonces como incompleta, y su nota da el tamaño: el ancho de una banda, la altura y el ancho de una cresta de esquina, o el área junto a los agujeros. Una fresa frontal plana no deja ninguna cresta de este tipo.

**Rechazos habituales:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (la anchura de fresado deja bandas que la herramienta no puede alcanzar; se indica el máximo para esta herramienta); "staged facing needs a positive stepdown" (el refrentado por niveles necesita una profundidad de pasada positiva); "Top Z (first cut level) is below Cut Z" (Top Z, el primer nivel de corte, está por debajo de Cut Z); "clearance plane not above the first cut level" (el plano de distancia de seguridad no está por encima del primer nivel de corte); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (no se puede refrentar hasta Cut Z sin invadir los elementos protegidos).

<a id="2d-contour"></a>

## Contorneado 2D

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vista superior de un perfil con desfase recorrido alrededor de una pared.](../../../operation-paths.svg#Contour)

**Para:** una sola pared, interior o exterior, recorrida en una serie de niveles: perfiles, salientes y agujeros de gran diámetro. Elíjalo en lugar de una cajera cuando solo haya que cortar la pared.

**Selecciones:** caras o cadenas de aristas cerradas para la pared; una cadena abierta se puede añadir como límite abierto.

**La página Contorneado.** El contorneado 2D tiene una página de una sola columna, sin pestañas. Una banda de estado en la parte superior muestra una sola palabra de estado: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** o **Blocked**. Debajo, seis grupos plegables contienen los ajustes: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** y **Accuracy and output**. Un grupo plegado muestra un resumen de una línea de sus valores, y un grupo con un problema muestra una marca de advertencia. Cada fila de altura (**Clearance**, **Retract**, **Top**, **Bottom**) muestra debajo su resultado como la Z en el decalaje de origen del amarre; donde no se puede asegurar ninguna Z del decalaje de origen (un sistema de coordenadas de pieza girado, volteado o con la pieza en el husillo), muestra la Z global e indica el motivo. **Generate**, **Apply** y **Close** están al pie de la página; **Rename**, **Clear toolpath**, **Discard edits** y **Delete operation** están en su menú de más opciones.

**Finish in this operation** (grupo Passes) corta una secuencia de acabado después de la pasada de desbaste. Desactivada, la operación de mecanizado no tiene registro de acabado. Activada, parte de un **Finish allowance** (`A`) de 0.25 mm (el material radial situado por encima de **Stock to leave** `S` que arrancan las pasadas de acabado; ese último material no se arranca), **Finishing passes** (`N`) 1 (de 1 a 64) y **Spring passes** 0 (de 0 a 4).

- **Bandas radiales:** la banda de desbaste corta en `S + A`, cada pasada de acabado `i` (`1..=N`) corta en `S + A * ((N - i) / N)`, de modo que la última pasada de acabado termina en `S`, y cada pasada en vacío repite esa trayectoria de la herramienta final en la pared en `S`. El **Stock to leave** (`S`) final permanece en la pared y en el fondo. Por ejemplo, `S = 0` mm, `A = 0.30` mm, `N = 2` y `1` pasada en vacío dan los excesos para mecanizar de las bandas `0.30, 0.15, 0, 0` mm: la banda de desbaste deja `0.30` mm, la pasada de acabado 1 deja `0.15` mm, la pasada de acabado 2 corta hasta `0` mm (`S`) y la pasada en vacío repite esa trayectoria de la herramienta en la pared de `0` mm. Con `S = 0.10` mm y los mismos `A`, `N` y pasada en vacío, cada banda es `0.10` mm mayor (`0.40, 0.25, 0.10, 0.10`) y quedan `0.10` mm de exceso para mecanizar; el exceso para mecanizar de acabado `A` es el material que hay entre la banda de desbaste y `S`, no el sobrante final.
- **Avance de acabado:** **Override finish feed** (grupo Tool), al activarse, copia el **Feed** actual en **Finish feed** y, a partir de ese momento, lo mantiene independiente de las modificaciones posteriores de **Feed**; al desactivarlo, las pasadas de acabado y en vacío vuelven a heredar **Feed**. Este avance de acabado propio se conserva en la operación de mecanizado mientras la secuencia está desactivada.
- **Movimientos de aproximación y de salida, retiradas y rechazos:** cada banda reutiliza los ajustes de los movimientos de aproximación y de salida de la operación de mecanizado y, entre las bandas radiales, se procede a retirar la herramienta hasta el plano de distancia de seguridad. Se aplican las restricciones existentes de la compensación del radio de la fresa (G41/G42), y si una banda posterior no se puede cortar limpiamente, la operación de mecanizado se rechaza con un mensaje que la nombra.
- **Cuándo usar una operación de mecanizado aparte:** use operaciones de mecanizado separadas de desbaste y de acabado cuando el acabado necesite otra herramienta u otra estrategia de entrada, y use una pasada de acabado **Cajera 2D** aparte para el vaciado de cajeras en lugar de repetir una trayectoria de la herramienta de vaciado. Apply envía los valores mediante la misma edición, que se puede deshacer, que MCP, y un valor erróneo se rechaza con un mensaje que lo nombra.

En un perfil DXF colocado, cada cadena de croquis abierta tiene una opción **Centerline**, **Left** o **Right** en **Per-chain overrides**. Left y Right sitúan el centro de la herramienta a un radio de la fresa más **Stock to leave** de la cadena. La primera primitiva, por orden de importación, que pertenece a la cadena define su dirección. Las entidades directas preceden a los INSERT expandidos; los elementos propios de un bloque preceden a los INSERT anidados. La simetría se aplica antes de esta elección. Si las primitivas tienen direcciones mezcladas, no hay una única dirección dibujada, así que compruebe los puntos finales indicados y la vista previa. Left y Right usan esa dirección después de **Reverse**; cambiar el ajuste de fresado en concordancia de la operación de mecanizado cambia la dirección de corte, no el lado físico elegido. Centerline mantiene el recorrido existente sobre la cadena. Una elección explícita Left/Right tiene prioridad sobre el ajuste Side de la operación de mecanizado para esa cadena. Las cadenas de croquis cerradas conservan sus opciones Auto, Inside y Outside.

Volver a seleccionar la geometría o cambiar el origen elimina las elecciones Left/Right heredadas de las cadenas que ya no estén seleccionadas; Undo restaura a la vez el origen y sus elecciones. Las filas antiguas inactivas Inside/Outside o Reverse no tienen ningún efecto. Una fila Left/Right indicada explícitamente debe nombrar una cadena abierta seleccionada; en caso contrario, se rechaza con un mensaje que la nombra, también después de abrir un proyecto. Si no se puede leer el perfil seleccionado, CamCraft conserva sus elecciones e informa del error de lectura en lugar de borrarlas sin avisar.

MCP usa el mismo ajuste en `set_operation_geometry`: una selección `sketch_chain` puede llevar `"side":"left"` o `"side":"right"`, con `"reverse":true` opcional. Omita `side`, o indique `null`, para una línea de centros abierta. Para una cadena de croquis abierta, `list_features` devuelve `drawn_start` y `drawn_end` en coordenadas globales. Elija Left/Right mirando desde `drawn_start` hacia `drawn_end` y, después, aplique Reverse. Ambos campos son nulos en una cadena cerrada. Los campos anteriores `start` y `end` mantienen su orden canónico para los clientes existentes y para el recorrido sin cambios de las líneas de centros sin definir; no identifican la dirección de dibujo. Inside/Outside en una cadena abierta y Left/Right en una cadena cerrada se rechazan con un mensaje que nombra la cadena. Estas elecciones por cadena no cambian los ajustes del lado del material de **Boundaries** ni se aplican al achaflanado 2D.

Una cadena de croquis con lado asignado que se toca a sí misma, vuelve sobre su propio trazado o tiene un desfase plegado se rechaza con un mensaje que nombra la cadena. Su recorrido principal, la acción de profundizar, los movimientos de aproximación y de salida y las prolongaciones de estos movimientos deben mantenerse separados de las paredes cerradas seleccionadas y de las paredes abiertas con lado asignado, a la profundidad de corte, por el radio de la fresa más **Stock to leave**. La tolerancia de roce es el menor de estos valores: 0.01 mm o la mitad de ese desfase; el contacto real sigue provocando el rechazo. Un movimiento de aproximación o de salida que cruce otro tramo de esa pared se rechaza incluso en los trabajos que solo tienen pieza en bruto. Las trayectorias de la herramienta de las cadenas cerradas también se comprueban contra las paredes abiertas con lado asignado, incluida la altura superior de su origen cuando se traslada al corte. Un rechazo nombra la pared y la cadena que se está cortando, o indica que es un grupo cuando se cortan varios contornos cerrados en una pasada. Las líneas de centros abiertas sin definir no son paredes y mantienen el movimiento solicitado, pero sus cortes finales también deben respetar la separación respecto a una pared con lado asignado de la misma operación de mecanizado. Use una operación de mecanizado de línea de centros aparte para un cruce intencionado. Si no hay ninguna cadena abierta con lado asignado, el comportamiento existente no cambia. Las líneas de centros sin definir también conservan sus mensajes de rechazo existentes. Los puentes de sujeción y las selecciones de inicio y salida del origen también se rechazan para ese recorrido. Las comprobaciones existentes de compensación del radio en el control numérico y por desgaste para cadenas abiertas siguen aplicándose; los movimientos de aproximación y de salida, los niveles de profundidad, las entradas y los enlaces mantienen su comportamiento existente. Revise la vista previa y la trayectoria de la herramienta generada antes de posprocesar.

Estas comprobaciones de paredes añadidas usan aproximaciones por cuerdas, no la distancia exacta a la curva. Los arcos CL piden una flecha de cuerda de 0.001 mm; las muestras de cadenas DXF piden 0.0001-0.0005 mm, según la tolerancia de la operación de mecanizado. Cada muestreador limita un arco a 1024 segmentos. Cuando se alcanzan esos errores pedidos, la holgura real puede ser unos 0.0015 mm menor que el resultado muestreado, además del margen admitido por rozamiento. En un arco muy grande, las limitaciones del muestreador pueden hacer que sus cuerdas sean menos precisas. En ese caso, la comprobación exige más holgura, de modo que este límite sigue siendo válido. Un arco de entrada vertical (XZ o YZ) puede rechazarse justo por encima del material, a una distancia de hasta el doble de su propio error de cuerda. Si las cuerdas de una cadena abierta con lado asignado se desvían demasiado para comprobar su propio recorrido, la cadena se rechaza indicando su nombre. Divida esa curva en arcos más cortos. Una cadena cerrada no se rechaza solo por esto, sino únicamente cuando un corte con lado asignado se acerca a ella.

Si cambia en un dibujo de origen la geometría importada, las capas o el orden de dibujo, una operación de mecanizado con una cadena Left/Right queda desactualizada. Esto incluye las cadenas que no seleccionó y los cambios que conservan el identificador de todas las cadenas. Genérela de nuevo.

Con **Do not touch**, la vista previa sigue mostrando el recorrido nominal. Lee los elementos protegidos para coincidir con la decisión de la generación; Generate comprueba la trayectoria de la herramienta de corte que queda después de que las zonas protegidas la recorten. En un amarre con un decalaje de origen inclinado, la vista previa puede mostrar un recorrido que Generate rechaza.

| Grupo | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Lado | Auto (Inside, Outside); Auto puede resolverse como Inside a partir de los anillos seleccionados, y lo indica |
| Alturas | Retirar la herramienta (entre pasadas) | parte superior de la pieza en bruto + 10 |
| Alturas | Profundidad de pasada | 5 |
| Alturas | Creces en el fondo | 0 |
| Pasadas | Exceso para mecanizar | 0 |
| Pasadas | Número / anchura / altura de los puentes de sujeción | 0 / 5 / 1 |
| Movimiento de aproximación / salida de la herramienta | Movimiento de aproximación/salida | Linear, longitud 8 (None, Arc, Tangential, Perpendicular) |
| Movimiento de aproximación / salida de la herramienta | Entrada | Plunge, radio de hélice 1 |
| Precisión y salida | Tolerancia | 0.01 |

Un puente de sujeción no debe ser más alto que el corte. Con los puentes activados, una altura de puente superior a la profundidad de corte (Top Z menos Bottom Z) se rechaza indicando su nombre, por ejemplo "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (la altura del puente es mayor que la profundidad de corte), de modo que un salto sobre un puente nunca puede subir por encima del plano de distancia de seguridad.

**Posiciones de los puentes de sujeción.** De forma predeterminada, los puentes se reparten uniformemente alrededor de cada anillo cerrado. Para colocar cada puente donde el trabajo lo necesita, indique su posición como un punto X/Y del modelo: en MCP, `edit_operation` con `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (el número debe ser igual al número de posiciones); el archivo de proyecto las guarda en `picks.tabs`, y un archivo así se guarda como versión 104 para que un CamCraft más antiguo lo rechace en lugar de repartir los puentes uniformemente. Por ahora, la página Contour muestra solo el número de puentes. Cada posición pertenece al anillo cerrado más cercano a ella (seleccione sobre la pared o junto a ella, a no más de un diámetro y medio de herramienta más el exceso para mecanizar respecto a la trayectoria de la herramienta de corte) y allí se centra un puente. Cada anillo en el que el número de puentes pondría puentes (cada anillo cortado por debajo de la parte superior del puente; en un contorneado de modelo completo, los anillos de cada banda de profundidad) necesita al menos una posición: un anillo sin ninguna podría dejar suelta su pieza con el corte, por lo que el contorneado se rechaza y la ubicación del rechazo marca ese anillo. Solo un anillo en el que no cabe ningún puente queda entero por debajo de la parte superior del puente, igual que ocurre con el número de puentes. Un rechazo nombra un puente por su número en la lista. El puente cumple la misma regla que un puente definido por número: su anchura más el diámetro de la herramienta se deja sin cortar por debajo de la parte superior del puente, con más anchura donde una esquina o un movimiento de aproximación lo necesite para mantener la anchura, y nunca se desplaza. Una posición en la que no se puede cumplir la regla se rechaza indicando su nombre y no se corta nada: fuera de todos los anillos, dos puentes que se solapan o se unen en uno al crecer, un puente más largo que su anillo, un anillo que no se corta por debajo de la parte superior del puente, un puente en el que penetra otro corte. Un punto de inicio junto con posiciones indicadas, un contorneado inclinado (3+2), un origen de croquis DXF, los tramos abiertos y los elementos **Do not touch** rechazan por ahora las posiciones indicadas; la selección de estas en la ventana gráfica y una lista en la página Contour llegarán en la próxima fase.

**Side Auto en un anillo seleccionado** lee la pieza al nivel propio del anillo. Mira justo por debajo de la parte superior y justo por encima de la parte inferior del intervalo de alturas de las selecciones y pregunta qué lado contiene material. Por lo tanto, el borde de un mandrinado ciego se corta desde dentro, aunque el fondo del mandrinado rellene el contorno de la pieza visto desde arriba. Si los dos niveles no coinciden, o hay material en ambos lados, Auto lo rechaza indicando su nombre: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside" (Side Auto no puede determinar qué lado del anillo seleccionado contiene el material; ajuste Side a Inside u Outside). En ese caso, ajuste Side usted mismo. Si ningún nivel muestra material en ningún lado (una pieza de chapa), decide el contorno de la pieza.

Un anillo seleccionado cuyo lado elegido queda dentro de la pieza en todos los niveles también se rechaza, en lugar de cortar en vacío solo el plano de referencia superior. Por ejemplo, Outside en la pared de un agujero: el mensaje nombra el anillo, la parte superior de la pieza y la solución: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment" (el anillo seleccionado no encuentra su pared en ningún nivel por debajo de la parte superior de la pieza: la herramienta de corte, en Outside, queda dentro del material de la pieza; si el anillo delimita un agujero, ajuste Side a Inside; si no, compruebe la contención de la herramienta). El Contour de modelo completo no cambia. Donde un Contour de modelo completo deja pieza en bruto en pie entre los barridos de dos contornos, una nota indica el lugar y la altura ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off" (queda pieza en bruto entre los barridos de dos contornos; el contorneado no la elimina, y una pared delgada en ese lugar puede desprenderse)). La trayectoria de la herramienta de corte es la misma; elimine esa pieza en bruto con una cajera o compruebe que la pared puede mantenerse en pie.

Un tramo abierto seleccionado en una pieza corta por su lado en vacío, con un desfase igual al radio de la herramienta más el exceso para mecanizar. En cambio, para un tramo seleccionado en la pieza en bruto, **Side** elige el desfase: Inside va hacia la pieza en bruto y Outside se aleja de ella. Auto se aleja de la pieza mecánica; necesita una pieza cuyo lado se pueda determinar sin ambigüedad en todos los niveles. Un lado ambiguo se rechaza. Inspeccione la trayectoria de la herramienta generada antes del posprocesado. CamCraft rechaza un tramo abierto cuyo lado en vacío cambia o cuyo desfase corta la pieza que se conserva. Un tramo con origen en la pieza que no tiene material de la pieza a su lado mantiene un recorrido por la línea central, y las notas de la trayectoria de la herramienta lo indican.

En **Passes**, active **Arc turns at corners** para aplicar un redondeo a las esquinas que giran hacia el lado en vacío. Las esquinas que giran hacia la pieza se mantienen vivas, y las notas de la trayectoria de la herramienta las identifican. **Arc radius = tool radius** es el ajuste automático. Desactívelo para introducir un **Arc radius**.

Una entrada **Ramp** interior desciende a lo largo del movimiento de aproximación y del anillo con el ángulo de entrada. Un ángulo de entrada sin definir significa 3 grados, con independencia del ángulo de enlace. Si hay muy poco espacio para esa rampa, la trayectoria de la herramienta informa de la sustitución que hace y usa el avance de penetración. Lea las notas de entrada generadas.

En un contorneado exterior, **Ramp** también desciende a lo largo del movimiento de aproximación y del anillo hasta cada nivel. **Helix** usa la misma rampa, no una órbita en hélice; una nota de la trayectoria de la herramienta explica una vez la sustitución. El valor predeterminado **Plunge** no cambia. Donde hay puentes de sujeción en el nivel, o el movimiento de aproximación y el anillo son demasiado cortos para el ángulo de rampa, la trayectoria de la herramienta usa en su lugar una penetración rasante en el movimiento de aproximación e indica el motivo. Inspeccione estas notas y el descenso generado. Esto no garantiza una rampa entre cada anillo a la misma profundidad.

Una entrada **Arc** en un contorneado exterior baja junto a la pared, en un arco que termina en la dirección del primer corte. El movimiento rápido se detiene a la **Plunge height** por encima de la parte superior de la pieza en bruto (2 mm de forma predeterminada), como en las demás entradas. La herramienta baja entonces hasta el inicio del arco con el avance de penetración. El arco completo se recorre con el avance de corte, incluida su primera parte empinada. Para que el arco sea más lento, ajuste **Entry feeds > Ramp / helix / arc feed**.

Una rampa sobre un movimiento de aproximación curvo o en arco permanece dentro de la zona en vacío del movimiento de aproximación cuando el descenso cabe allí, y recorre el anillo solo cuando el movimiento de aproximación está vacío o es demasiado corto. Los tramos en arco de la rampa se escriben como arcos en hélice con la tolerancia de la operación de mecanizado, no como muchas cuerdas rectas cortas; el ángulo de rampa se mantiene en ambos. Esto sustituye a la rampa anterior, que continuaba hasta la pared.

Con la compensación del radio en el control numérico o por desgaste (**In control (G41/G42)** o **Wear (G41/G42)** en **Accuracy and output > Cutter compensation > Compensation**), las entradas Ramp y Helix (**Entry > Type**) o las transiciones de nivel (**Linking > Level to level**) se rechazan indicando su nombre (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Como la rampa desciende a lo largo del movimiento de aproximación y del anillo antes de que se active G41/G42, el registro de radio de herramienta o de desgaste del control numérico no se aplica a ese descenso y este podría cortar la pared acabada. Use una entrada y una transición **Plunge** o **Arc**, o cambie a la compensación del radio **In computer**; no elimine la comprobación de la compensación del radio para obtener una trayectoria de la herramienta.

**Compensación del radio en el control numérico y por desgaste en un contorneado abierto.** **In control** y **Wear** también funcionan en un contorneado abierto cuyo lado del material se conoce: una cadena de croquis ajustada en Left o Right, un límite abierto con contención Inside u Outside, y un tramo abierto de aristas seleccionado en una pieza que tiene material a su lado. Una línea central abierta no tiene ninguna pared respecto a la cual aplicar un desfase y se sigue rechazando, con un mensaje que la nombra: una cadena de croquis sin ajustar, un límite abierto sobre su línea central (contención On) o un tramo sin material de la pieza a su lado. Elija **In computer** para esos casos. G41/G42 se activa a la entrada y G40 la cancela a la salida, por lo que los movimientos de aproximación y salida necesitan espacio: un movimiento Perpendicular o Linear de una longitud al menos igual al radio de la herramienta o, con un movimiento Arc o Tangential, una extensión **Before lead-in** y **After lead-out** (**Lead in / Lead out > Extensions**) de al menos el radio de la herramienta cada una. Un movimiento de aproximación Linear se prolonga en vacío más allá de los extremos abiertos, de modo que una ranura abierta estrecha aún permite entrar y salir por carriles paralelos. Los puentes de sujeción, las uniones de esquinas, **Overlap past the start**, los enlaces sin retirada, las entradas Ramp y Helix (rampa y hélice) y los amarres inclinados (3+2) siguen rechazados con la compensación del radio en el control numérico o por desgaste, igual que recortar mediante **Do not touch** y una esquina interior o un arco demasiado cerrados para la fresa en el modo de control numérico.

<div class="guide-pair">

![Trayectoria de la herramienta de un contorneado 2D sin movimiento de aproximación, profundizando directamente en la esquina de la pieza de trabajo](../../../images/guide/op-2d-lead-before.png) *Antes: con el movimiento de aproximación (Lead) en None, la herramienta profundiza directamente sobre el contorneado.*

![Trayectoria de la herramienta de un contorneado 2D con un movimiento de aproximación en arco de seis milímetros que se curva tangencialmente hacia la pared](../../../images/guide/op-2d-lead-after.png) *Después: el movimiento de aproximación en arco entra tangencialmente desde una zona libre de la pieza en bruto.*

</div>

**Rechazos habituales:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (el agujero es más estrecho que la herramienta: cambie Side a Outside o elija una herramienta más pequeña); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (no se puede hacer el corte en el hueco: es más estrecho que el diámetro de la herramienta); "a Contour's open boundary must be an open chain" (el límite abierto de un contorneado debe ser una cadena abierta); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (la compensación del radio no actúa en esa entrada o transición de nivel).

El contorneado 2D admite caras y aristas **Do not touch** (grupo Geometry, **Boundaries**). La herramienta completa se mantiene apartada de ellas en los cortes, los movimientos de aproximación y salida, los enlaces y las profundizaciones. Un corte que no pueda mantenerse apartado se rechaza con un mensaje que lo nombra.

**Secuencia de acabado.** Con **Finish in this operation** activado (grupo Passes), el contorneado mecaniza una secuencia de acabado en los anillos cerrados seleccionados, en los tramos abiertos seleccionados y en las fuentes de modelo completo y de pieza en bruto. La banda de desbaste corta dejando las creces más **Finish allowance**. A continuación, las pasadas de acabado bajan en partes iguales hasta las creces, y cada pasada de repaso corta dejando las creces. El fondo conserva las creces en todas las bandas. La banda de desbaste corta con **Feed**; las bandas de acabado y de repaso cortan con **Finish feed**, o con Feed cuando no se ha indicado otro valor, y el avance de los movimientos de aproximación y salida sigue el avance de su banda. Cada banda se planifica de nuevo, con sus propios movimientos de aproximación y salida y sus niveles de profundidad, y la herramienta sube al plano de distancia de seguridad entre bandas. Una banda radial se mecaniza por completo, con todos sus anillos, tramos y niveles de profundidad, antes de que empiece la siguiente. Si una banda no se puede cortar, se rechaza la operación de mecanizado con un mensaje que nombra la banda y su distancia a la pared, por ejemplo `rough band 1 of 2 at 6.0000 mm from the wall`.

Una misma lista de selección puede contener anillos cerrados junto con tramos abiertos. En ese caso, cada banda radial corta primero sus anillos y después sus tramos, y la herramienta sube al plano de distancia de seguridad entre ambos. Los puentes de sujeción, los elementos **Do not touch**, la compensación del radio en el control numérico o por desgaste, una inclinación 3+2 y una fuente de croquis DXF se rechazan cuando se combinan con la secuencia, con un mensaje que los nombra, y no se mecanizan como una sola pasada.

**Punto de inicio en un tramo abierto.** Un punto de inicio que usted selecciona en un tramo abierto de la pieza o de la pieza en bruto se toma en el extremo del tramo donde empieza el corte. El punto es un punto del tramo, no de la trayectoria de la herramienta. Una selección en el otro extremo, a lo largo del tramo o en un inicio que podría corresponder a dos extremos se rechaza con un mensaje que la nombra, y el rechazo indica el extremo que hay que seleccionar.

**Las piezas ilegibles se rechazan.** Un contorneado ya no informa de un corte, ni de "the part is solid below it" (la pieza es sólida por debajo), cuando no se puede leer una sección de la pieza a una profundidad. Las trayectorias de la herramienta de modelo completo, de pieza, de evitación y de elementos seleccionados se rechazan con un mensaje que indica que la sección no se puede leer (por ejemplo, una envolvente de superficies abierta o no múltiple). Un contorno exterior que se reduce a nada al normalizarlo ya no se interpreta como libre. Repare o vuelva a importar el modelo y genere de nuevo.

**Herramientas sin corte al centro.** Una herramienta sin corte al centro profundiza en un movimiento de aproximación, o de un nivel a otro, solo donde todo su disco queda libre de la pieza en bruto declarada en el amarre. CamCraft lo comprueba frente a una envolvente conservadora de la pieza en bruto, ampliada con el error de la retícula de la pieza en bruto (una barra redonda incluye el círculo real entre las cuerdas de la retícula). Sin una pieza en bruto declarada, o donde el disco se superpone a la envolvente, la profundización se rechaza con un mensaje que la nombra, y lo mismo ocurre con una pieza en bruto cuya fidelidad de retícula se desconoce.

**Altura de inicio del avance.** El grupo **Feed start** de la pestaña Lead in / Lead out (movimiento de aproximación y salida de la herramienta), donde una profundización pasa de avance rápido a avance de trabajo, solo lo leen el contorneado 2D y la cajera 2D. Cualquier otro tipo de operación de mecanizado rechaza una altura indicada, con un mensaje que la nombra (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** se sigue aceptando en todos los tipos. Un proyecto guardado con una versión anterior con una altura indicada en otro tipo se abre con la altura leída como Auto y con una nota de carga que nombra la operación de mecanizado.

## Cajera 2D

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vista superior de las pasadas que vacían el interior de una cajera.](../../../operation-paths.svg#Pocket)

**Sirve para:** vaciar el interior de un área cerrada hasta un fondo, dejando las islas en pie. **Detect pockets / slots**, en la página Model, encuentra las cajeras y crea una por fila.

**Selecciones:** una cara de fondo o una cadena cerrada de aristas; una cadena abierta se rechaza como límite de inclusión o de exclusión.

En un perfil DXF, seleccione cadenas cerradas o una capa del perfil. Una cadena situada dentro de otra cadena seleccionada del mismo perfil es una isla. Las cadenas de perfiles distintos nunca forman islas unas dentro de otras. Un bucle seleccionado de un perfil que rodea una isla de otro perfil también vacía esa isla. Las cadenas abiertas y las que se solapan parcialmente se rechazan, con un mensaje que las nombra, cuando las selecciona. Una cajera sobre cadenas DXF no admite inclinación. Elimine la inclinación. Defina las alturas a partir de la pieza en bruto, porque un perfil DXF no tiene alturas de modelo. 2D Adaptive y 2D Offset admiten las mismas selecciones.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Pasadas | Estrategia | Auto (Zigzag, Waterline, Offset rings [anillos de desfase]); Auto usa Waterline para un contorno redondo y Zigzag en los demás casos |
| Pasadas | Paso lateral | 3 |
| Pasadas | Exceso para mecanizar | 0 |
| Pasadas | Carga óptima (% de D) | aproximadamente 14.6 (usado por Offset rings, anillos de desfase) |
| Pasadas | La pasada empieza en | Auto (Inside, Outside); usado por Waterline y Offset rings (anillos de desfase) |
| Alturas | Profundidad de pasada | 5 |
| Alturas | Creces en el fondo | 0 |
| Movimiento de aproximación / salida de la herramienta | Entrada | Helix (hélice), radio 1 (Plunge, Ramp, Arc) |

**Un paso demasiado pequeño para el postprocesado.** La separación entre pasadas (la anchura de fresado, o el paso que da **Optimal load**) debe ser de al menos 0.001 mm, el paso más pequeño que puede mostrar una coordenada postprocesada. Un paso menor generaría en el postprocesado movimientos que se redondean a la misma palabra, por lo que se rechaza, con un mensaje que lo nombra, antes de construir ninguna geometría ("stepover ... mm is below the 0.001 mm posting lattice", o "optimal-load step ...").

**Rampa sin ángulo de rampa.** Una entrada **Ramp** sin ángulo de rampa definido desciende a 3 grados a lo largo del primer corte, nunca con más pendiente. Donde esa rampa no cabe, la sustituye una hélice y la nota de la trayectoria de la herramienta lo indica. Donde tampoco cabe una hélice, la operación de mecanizado se rechaza con un mensaje que lo indica ("entry refused: no ramp at the default ramp angle and no helix fits"); pruebe con un radio de hélice menor u otra entrada. La entrada nunca profundiza en la pieza en bruto sólida en lugar de la rampa.

![Operación de mecanizado de cajera 2D seleccionada, con el panel de parámetros Passes (pasadas) y la trayectoria de la herramienta de cajera de varios niveles en la ventana gráfica](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Trayectoria de la herramienta en zigzag de una cajera 2D con una anchura de fresado amplia de cuatro coma cinco milímetros que deja las pasadas muy separadas](../../../images/guide/op-2d-stepover-before.png) *Antes: una anchura de fresado mayor (4.5 mm) separa más las pasadas.*

![Trayectoria de la herramienta en zigzag de una cajera 2D con una anchura de fresado fina de uno coma ocho milímetros que llena el fondo de pasadas densas](../../../images/guide/op-2d-stepover-after.png) *Después: una anchura de fresado menor (1.8 mm) junta mucho las pasadas en todo el fondo.*

</div>

<div class="guide-pair">

![Trayectoria de la herramienta waterline de una cajera 2D con entrada por profundización vertical directa hasta el fondo de la cajera](../../../images/guide/op-2d-entry-before.png) *Antes: la entrada Plunge profundiza en línea recta a lo largo de Z.*

![Trayectoria de la herramienta waterline de una cajera 2D con una entrada helicoidal en espiral que baja gradualmente en rampa hasta cada profundidad de la cajera](../../../images/guide/op-2d-entry-after.png) *Después: la entrada Helix (hélice) desciende en espiral siguiendo el radio programado.*

</div>

**Pass starts at** (pestaña Passes, de las pasadas) define dónde empieza cada nivel de anillos. Es la misma opción que en 2D Offset:

- **Auto** mecaniza los anillos desde el centro del área hacia fuera. Cuando el área tiene una isla y su borde exterior queda fuera de la pieza en bruto en todo su perímetro, Auto empieza por el borde exterior, como hace **Outside**. Así, un corte pasante no deja suelta la tira de material en bruto situada entre la isla y el borde de la pieza en bruto.
- **Outside** empieza en el borde exterior del área y avanza hacia dentro. Con una contención Outside, el borde exterior es el borde de la pieza en bruto.
- **Inside** empieza en la pared de la isla o de la pieza y avanza hacia fuera.

Solo las estrategias de anillos (Waterline, Offset rings) tienen un orden de anillos. En las pasadas en anillo alrededor de una pieza, un enlace entre anillos que no puede mantenerse en la profundidad sube al plano **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** sube a la altura de la distancia de seguridad, y **Retract plane** o **Keep down** suben al plano de retirada, y la nota agrupada de elevación nombra el plano. Si selecciona **Helix**, **Ramp** o **Plunge** con **Inside** u **Outside** en Waterline u Offset rings, se conserva esa entrada y se genera un único aviso orientativo (`entry_not_recommended`) que recomienda **Arc**. Las filas en Zigzag y el mecanizado de restos conservan su propio orden y sus enlaces anteriores. Si define en ellos Inside u Outside, las notas de la trayectoria de la herramienta indican que la opción no se utiliza.

**Do not touch** también se aplica a la cajera 2D, incluido el mecanizado de restos. En **Geometry > Boundary > Boundaries**, elija **Pick protected** y seleccione caras del modelo o cadenas de aristas. Elija **Done**, defina **Clearance** y elija **Apply**. La zona prohibida protege los filos, el mango y el portaherramientas en los cortes, las entradas, los enlaces sin retirada, los enlaces en movimiento rápido y la elevación final a la distancia de seguridad. La distancia de seguridad añade separación a **Stock to leave**. Un corte sin espacio seguro se rechaza con un mensaje que lo nombra; inspeccione la pieza en bruto restante alrededor de los elementos protegidos. La herramienta MCP `set_operation_do_not_touch` define la misma protección.

Un alivio de esquina planificado al que ninguna pasada puede llegar no es un corte realizado. Las notas de la operación de mecanizado identifican la esquina del límite: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Cada esquina no alcanzada se nombra una sola vez, aunque afecte a varios niveles. El material permanece en esa esquina. Inspeccione la trayectoria de la herramienta y cambie la herramienta, el límite o la opción de alivio según sea necesario; vuelva a generar y verifique antes de posprocesar.

**Entry positions (pre-drilled)** (pestaña Lead in / Lead out): el texto emergente del interruptor indica que la herramienta profundiza en línea recta por un agujero pretaladrado por una operación de mecanizado de taladrado anterior de este amarre cuando el agujero deja paso libre a la herramienta hasta ese nivel; los demás niveles conservan el método de entrada (Entry) que figura encima.

**Aviso de ajuste de la herramienta al editar:** cuando la herramienta de una cajera 2D no tiene ninguna posición dentro de la región exacta que Generate va a cortar (después de restar el radio de la herramienta y **Stock to leave**), CamCraft avisa en el momento de la edición, sin esperar a un rechazo al generar. El mismo consejo aparece en la pestaña **Geometry** de la operación de mecanizado en la aplicación y como campo `warning` de nivel superior en las respuestas MCP de `add_operation`, `edit_operation`, `set_tool` y `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). La edición se realiza igualmente y se puede deshacer. No se genera ningún aviso cuando la herramienta cabe (por ejemplo, con una contención **Outside** en la que el corte empieza desde fuera del material), cuando el mecanizado de restos está activado o cuando la región del generador no se puede construir en el momento de la edición (como un sistema 3+2 inclinado, un sistema de coordenadas de pieza girado o un contorno de croquis), de modo que una cajera válida nunca recibe un aviso por una estimación aproximada.

**Rechazos habituales:** "pocket is narrower than the tool" (la cajera es más estrecha que la herramienta) (en una banda alrededor de una pieza cuyo origen es la pieza en bruto, el rechazo nombra la banda de pieza en bruto, el diámetro de la herramienta, las creces por pared y, en una banda rectangular, la anchura lateral mínima, y sugiere una herramienta más pequeña, un margen de pieza en bruto más ancho o un contorneado 2D); "stepover leaves bands the tool cannot reach" (la anchura de fresado deja bandas que la herramienta no puede alcanzar); una selección que "projects to a line from above and bounds no area" (vista desde arriba se proyecta como una línea y no delimita ningún área).

Las operaciones de cajera, 2D Adaptive y 2D Offset también pueden usar dos aristas abiertas de la pieza como paredes de una banda. El contorno de la pieza en bruto cierra sus extremos. Ambas paredes deben estar niveladas a la misma altura y discurrir una junto a otra sin cruzarse. **Extend past** prolonga los extremos abiertos de la banda a lo largo de las paredes, sin ensancharla. Con una prolongación cero, el centro de la herramienta se detiene a un radio hacia dentro del borde de la pieza en bruto; una prolongación de al menos un radio rebasa ese borde. Se rechazan las selecciones que mezclan abiertas y cerradas, las bandas ambiguas y la contención de herramienta On u Outside.

Una ranura ciega en forma de U puede usar la cara de su fondo o las tres aristas del borde. Las dos paredes laterales y el extremo cerrado definen la ranura; el contorno de la pieza en bruto cierra su boca abierta. **Extend past** abre esa boca más allá del borde de la pieza en bruto. Se rechaza si falta una pared, si las alturas de las paredes son desiguales o si la boca es ambigua.

**Arc turns at corners and links** aplica un redondeo a las esquinas de las operaciones de la familia de cajeras. Su parámetro opcional **Arc radius** toma por defecto el radio de la herramienta si no se indica. Un radio indicado debe ser de al menos 0.01 mm y no mayor que el radio de la herramienta. Las notas de la trayectoria de la herramienta informan del material que el redondeo deja en las esquinas. El método trocoidal (Trochoidal) de Adaptive rechaza esta opción porque sus bucles ya proporcionan el movimiento en arco.

**Rest machining** en **Passes** permite que una herramienta más pequeña corte lo que dejó el desbaste anterior. Actívelo, elija **Rest stock from > Previous operations** y después **Apply**. CamCraft lee la pieza en bruto que han dejado las operaciones de mecanizado anteriores de este amarre en cada profundidad de corte; oculta las cotas introducidas de la herramienta anterior. **Rest allowance** amplía el área de restos para crear un recubrimiento con el corte anterior. Por ejemplo, haga el desbaste de una cajera con una fresa de 12 mm y coloque después una operación de cajera de 6 mm para limpiar las esquinas restantes. Genere el programa siguiendo el orden de operaciones. Si las operaciones anteriores no eliminaron nada a esas profundidades, se corta toda la cajera; si no queda nada, la generación informa "no rest material" (no queda material de restos).

El mecanizado de restos admite Waterline, Offset rings y Zigzag; Auto usa Waterline. La antigua estrategia de cajera Pocket Adaptive se rechaza. Las trayectorias de la herramienta anteriores que faltan o están obsoletas se rechazan con un mensaje que las nombra: "generate the program in order" (genere el programa siguiendo el orden de operaciones) o "regenerate the program in order" (vuelva a generar el programa siguiendo el orden de operaciones). Una operación de mecanizado anterior suprimida que tenga un corte registrado también provoca el rechazo; anule su supresión o elija **Entered tool**, que confía en las cotas que usted introduce en lugar de leer los cortes anteriores. El mecanizado de restos a partir de operaciones anteriores se rechaza en una cajera inclinada; quite la inclinación o use Entered tool. La entrada pretaladrada y el mecanizado de restos no se pueden combinar; desactive uno de los dos.

**Un agujero pasante en el fondo no es una isla.** Un agujero que atraviesa el fondo seleccionado de una cajera se mecaniza por encima, no se deja en pie como una isla: un abocardado sobre un agujero pasante se mecaniza como cajera con una herramienta que se ajuste al abocardado, y en una ranura con agujeros en el fondo no quedan nervios que la crucen. **Detect pockets / slots** (y la herramienta MCP `detect_pockets`) solo cuentan como islas los anillos interiores que tienen material por encima del fondo, y enumeran los demás como `holes`.

**Una cajera abierta se corta más allá de su borde abierto.** Una cajera 2D sobre un fondo seleccionado rebasa cada borde abierto, donde no hay material de la pieza al otro lado: el centro de la herramienta sobrepasa el borde en medio radio de herramienta, de modo que la fresa lo sobrepasa en un radio y medio y no deja ninguna piel a lo largo del borde ni material en las esquinas donde una pared se une a él. **Stock to leave** se aplica solo a las paredes, no al borde abierto. Una cajera cerrada no cambia, y tampoco un área que usted mismo haya dibujado con **Boundaries**. Una entalla abierta que sea un poco más ancha que la herramienta se corta; una entalla más estrecha que la herramienta se rechaza con un mensaje que la nombra (igual que un fondo abierto seleccionado con una esquina interior viva de menos de unos 84 grados). La cajera 3D aplica la misma regla a sus caras seleccionadas.

<a id="pre-drilled-entry"></a>

### Entrada pretaladrada

Con **Entry positions (pre-drilled)** activado, las operaciones de cajera 2D, 2D Adaptive, cajera 3D y ranurado profundizan en línea recta por un agujero que haya hecho antes una operación de mecanizado de taladrado del mismo amarre. Cualquier otro tipo rechaza el interruptor con un mensaje que lo nombra. El agujero solo se utiliza cuando está comprobado:

- el agujero taladrado mide como mínimo el diámetro de la herramienta más 0.1 mm a cada lado;
- la pieza en bruto que deja la parte anterior del programa está abierta bajo el disco de la herramienta, hasta el nivel en el que se entra;
- el cono de la punta de la broca solo cuenta donde es más ancho que el disco.

Un agujero no comprobado nunca se interpreta como espacio vacío. Cuando no hay ningún agujero comprobado (ningún taladrado anterior, una broca demasiado estrecha, un agujero que termina por encima del nivel, una herramienta que no corta al centro, una orientación 3+2), se mantiene el método de entrada (Entry) que usted eligió, y una nota en la trayectoria de la herramienta explica el motivo.

- **Cajera 2D:** se utiliza el agujero comprobado desde el que el corte puede salir para continuar; cada nivel profundiza por él.
- **Ranurado:** el recorrido se divide en su punto más cercano al agujero: la cola se corta hacia delante y después la cabeza se corta en sentido inverso tras una nueva entrada por el agujero. Una ranura con redondeo en el fondo (un **Floor radius** mayor que 0) todavía no lee los agujeros y lo indica con un mensaje que la nombra.
- **2D Adaptive:** el plan en espiral (Spiral) crece desde el agujero, con el disco de la herramienta como su hueco inicial, y cada nivel profundiza por él sin hélice y sin rampa. Para ello se necesita un agujero comprobado como abierto hasta el último nivel de corte, un centro situado al menos 0.05 mm dentro del área del centro de la fresa, una herramienta que corte al centro y **Pass starts at** en Auto. El mecanizado de restos, el método trocoidal (Trochoidal) y los elementos **Do not touch** todavía no leen los agujeros, y cada uno lo indica en una nota.
- **Cajera 3D:** en la secuencia simple de niveles, cada nivel profundiza por un agujero que esté abierto hasta el plano del nivel, cuyo centro se encuentre dentro del área del centro de la fresa de ese nivel y desde el cual una cuerda dentro de esa área llegue al plan sin cruzar una pasada planificada. **Pass starts at** en Inside u Outside, así como los niveles de los que se encarga un plan HSM, conservan su propia entrada.

**Un punto de entrada introducido por teclado (Cajera 2D).** Un agujero que no haya hecho ningún taladrado se puede declarar a mano, mediante MCP `edit_operation` con `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` y `hole_exists`). El punto se acepta únicamente con la elección explícita `hole_exists: true`, que indica que el agujero existe realmente, y únicamente en una Cajera 2D con la entrada pretaladrada activada. Sin esa elección, en otro tipo de operación de mecanizado o con un número que no sea utilizable, se rechaza con un mensaje que lo nombra. Al generar, el punto se rechaza indicando los valores numéricos cuando el diámetro es menor que el diámetro de la herramienta más 0.1 mm a cada lado, cuando su centro queda fuera de la región de corte de la cajera, cuando `bottom_z` está por encima del corte más profundo, cuando la cajera está orientada en 3+2 o cuando su columna de penetración entra en una zona prohibida de **Do not touch**. Un punto que supera las comprobaciones se suma a los agujeros de los taladrados anteriores; la trayectoria de la herramienta lleva una nota que nombra el punto y dice que depende de su elección, porque ninguna operación de mecanizado lo demuestra. Si se edita el punto, la trayectoria de la herramienta queda desactualizada.

## Adaptativo 2D

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vista superior de pasadas de cajera en bucle con un contacto radial pequeño.](../../../operation-paths.svg#Adaptive2D)

**Para:** el desbaste de una cajera con una carga lateral constante sobre la herramienta, de modo que pueda trabajar a mayor profundidad y más rápido de lo que permite una anchura de fresado fija. Elíjalo en lugar de Cajera para materiales duros o desbaste profundo; es el mecanismo de Cajera con la separación determinada por la carga.

**Selecciones:** como en Cajera. En un perfil DXF se aplican las selecciones y los rechazos de Cajera 2D.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Pasadas | Carga óptima (% de D) | aproximadamente 14.6 |
| Pasadas | Exceso para mecanizar | 0 |
| Alturas | Profundidad de pasada | 5 |
| Movimiento de aproximación / salida de la herramienta | Entrada | Hélice, radio 1 |

Adaptive y Offset rings separan sus pasadas según **Optimal load** x el diámetro de la herramienta, no según una anchura de fresado. Una llamada MCP o de script que indique un `stepover` para Adaptativo 2D, o para una Cajera 2D o 3D con Adaptive u Offset rings, se rechaza con un mensaje que lo nombra: defina `optimal_load` (anchura de fresado / diámetro de la herramienta, como máximo 0.5) y omita `stepover`. No se rechaza una anchura de fresado que haya guardado una llamada anterior.

Una entrada en hélice se mantiene lo bastante poco inclinada para que la primera vuelta posterior quede dentro del límite de carga del planificador. Un paso más pronunciado se limita a ese valor, y la trayectoria de la herramienta lo indica ("adaptive: helix pitch held at ... mm"). Cuando el límite exige más vueltas de las que se pueden postprocesar en una hélice, la cajera se rechaza con un mensaje que la nombra; utilice una entrada en rampa o por penetración, o un nivel más profundo.

Las pasadas de limpieza trocoidales de Adaptativo 2D y 3D se comprueban con respecto al límite de contacto. Si una pasada de limpieza toma más que el límite, la pasada baja un escalón por sí sola y la trayectoria de la herramienta muestra un aviso informativo con nombre.

Con **Entry positions (pre-drilled)** activado, el plan en espiral puede comenzar en un agujero taladrado y comprobado de una operación de mecanizado de taladrado anterior del amarre; consulte [Entrada pretaladrada](#pre-drilled-entry).

**Method** permite elegir entre espiral o trocoidal. El método trocoidal sigue los ejes medios de la cajera, incluidas las ramas paralelas alrededor de las islas, y después limpia las esquinas. Con **Method = Trochoidal** aparecen estas opciones adicionales:

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Pasadas | Contacto máximo | 90 grados; el incremento hacia delante se reduce para respetar este límite |
| Pasadas | Anchura del bucle | Todo el espacio disponible; opcionalmente, limite la franja que barren los centros de los bucles |
| Pasadas | Retorno | Auto: una microelevación de 0.3 mm si la distancia de seguridad lo permite; en caso contrario, retirar la herramienta (Retract) |
| Pasadas | Altura de la microelevación | 0.3 mm cuando se selecciona Microlift |
| Avances | Avance de retorno | Avance de corte; opcionalmente, indique otro avance |

El contacto máximo debe ser mayor que 0 y como máximo de 180 grados. Una anchura de bucle indicada debe ser positiva; el canal disponible restringe su anchura real. Se rechaza una microelevación por encima de la distancia de seguridad. Elija retirar la herramienta (Retract) cuando el retorno deba subir más. Estas opciones no se aplican a la espiral.

**Pass starts at** (pestaña de pasadas, Passes) define dónde comienza cada nivel. Es la misma opción que en Desfase 2D:

- **Auto** es el plan de corte que Adaptativo 2D ha aplicado siempre.
- **Outside** comienza en el borde exterior del área y avanza hacia dentro. Donde el área sobrepasa el borde de la pieza en bruto y deja espacio para una entrada en vacío, el plan adaptativo corta la franja desde el vacío hacia dentro y termina en la pared de la pieza. Donde no es así (por ejemplo, una contención Outside que termina donde la herramienta toca la pieza en bruto, o una cajera cerrada), los anillos de desfase realizan el corte del área desde su borde exterior hacia dentro, y las notas de la operación de mecanizado lo indican.
- **Inside** comienza en el centro de una cajera sin islas y crece hacia fuera hasta su pared (el plan adaptativo). Un área que contiene islas o una pieza se mecaniza con un corte por anillos de desfase desde la pared de la isla o de la pieza hacia fuera, y las notas lo indican.

El método trocoidal no tiene un orden de anillos: rechaza Inside y Outside.

**Do not touch** (pestaña Geometry, **Boundaries**): como en Desfase 2D, con ambos métodos. Adaptativo 2D planifica una sola área para todos los niveles, por lo que su zona prohibida abarca cada nivel desde el fondo hasta la altura de la distancia de seguridad. Junto a un elemento protegido que sea más bajo que la parte superior del corte, deja más material en la pieza en bruto que Desfase 2D, que aplica la zona prohibida nivel por nivel.

**Rechazos habituales:** como en Cajera. Con **Method = Trochoidal**, un **Pass starts at** distinto de Auto.

## Desfase 2D

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vista superior de pasadas de desfase concéntricas dentro de una cajera.](../../../operation-paths.svg#Offset2D)

**Para:** el desbaste de una cajera en anillos concéntricos desde el límite hacia dentro con una anchura de fresado fija. Elíjalo en lugar de Adaptativo cuando se prefiera un patrón de desfase uniforme en vez de una carga constante.

**Selecciones:** como en Cajera. **Ajustes:** Anchura de fresado 3, Profundidad de pasada 5, Creces 0, Entrada en Hélice de radio 1.

En un perfil DXF, Desfase 2D admite las mismas selecciones que Cajera 2D.

**Problema conocido en 0.26.0:** **Inside** y **Outside** en Desfase 2D pueden producir cortes lineales en rampa y elevaciones en lugar de los anillos por nivel previstos. Revise estas trayectorias de la herramienta antes del postprocesado; utilice **Auto** si esto afecta al trabajo. Esta nota de versión se aplica hasta que se publique una compilación con las correcciones.

**Pass starts at** (pestaña de pasadas, Passes) define dónde comienza cada nivel:

- **Auto** realiza el corte de los anillos de una cajera cerrada desde el centro del área hacia fuera. Es el orden de corte que Desfase 2D ha seguido siempre. Alrededor de una pieza, **Auto** selecciona Inside u Outside (véase más abajo).
- **Outside** comienza en el borde exterior del área y avanza hacia dentro. Cada anillo queda una anchura de fresado más adentro que el anillo anterior. La pared de la pieza se mecaniza en último lugar. Con una contención Outside, el borde exterior es el borde de la pieza en bruto: cada nivel comienza fuera de la pieza en bruto y termina en la pared de la pieza. Utilícelo para evitar ranuras de anchura completa en la pieza en bruto.
- **Inside** comienza en la pared de la pieza o de la isla y avanza hacia fuera. Cada anillo sigue las paredes, y el borde exterior se mecaniza en último lugar.
- Donde se unen los anillos de desfase de dos lóbulos, los anillos ya no realizan un corte con una pasada de anchura completa en la unión.
- Algunos cortes todavía emplean toda la anchura de la herramienta. En ese caso, la trayectoria de la herramienta muestra un aviso **Pass start** que nombra el caso:
  - **Outside** en una cajera cerrada: el primer anillo recorre la pared de la cajera.
  - **Inside** en una contención Outside: el primer anillo recorre la pared de la pieza.
  - **Inside** alrededor de una isla: el primer anillo recorre la pared de la isla.
  - Un lugar más estrecho que la herramienta más una anchura de fresado, o material de la pieza en bruto al que no llega el borde de inicio.
- El material situado dentro de un agujero (el orificio interior de un saliente hueco, el material de la pieza en bruto dentro de una pieza en forma de anillo) comienza desde su propio borde. Con **Inside** no tiene ningún agujero desde el que comenzar, por lo que el corte se hace desde el centro hacia fuera, como lo hace **Auto**, y una nota lo indica.
- Si los anillos desde el lado de inicio fueran a dejar material sin cortar, en su lugar se realiza el corte de esa área en el orden de anillos **Auto**, y un aviso **Pass start** indica cuánta área habrían dejado los anillos.

Cuando el área rodea una pieza (una contención Outside), Auto, Inside y Outside realizan el corte de los mismos anillos. Los anillos son desfases de la pieza, recortados al área que puede alcanzar el centro de la herramienta. Donde se unen los anillos de dos lados de la pieza, unos anillos de relleno con un incremento menor cortan la franja entre ellos. La elección cambia únicamente el lado de inicio y el orden de los anillos:

- **Inside** realiza primero el corte de la pared de la pieza y avanza hacia fuera.
- **Outside** realiza el corte de los mismos anillos en el orden inverso. El borde exterior es el primero y la pared de la pieza es la última. Ningún anillo se detiene en la pared de la pieza.
- **Auto** selecciona Outside cuando se conoce la pieza en bruto y el borde exterior del área está en vacío en todo su contorno. En todos los demás casos selecciona Inside.

Cada corte con toda la anchura de la herramienta se nombra en la trayectoria de la herramienta. Lea estas notas antes del postprocesado.

**Start** y **Exit** (grupo Entry and exit) definen la entrada y la salida de cada nivel. Haga clic en **Type X Y** y escriba las coordenadas X e Y del modelo, o haga clic en **Pick start** o **Pick exit** y después haga clic en la ventana gráfica.

- El primer anillo de cada nivel comienza en su punto más cercano al punto de inicio. Allí desciende una penetración, una hélice o una rampa. Una entrada Arc desciende en vacío fuera de la pieza en bruto, y su arco se une allí al anillo. **Pass starts at** selecciona qué anillo es el primero.
- El último anillo de cada nivel continúa hasta su punto más cercano al punto de salida, y la herramienta se eleva allí.
- Un punto puede estar a una distancia de su anillo de hasta 1.5 diámetros de herramienta. Un punto más alejado, o una entrada que no cabe allí, se rechaza con un mensaje que lo nombra. El punto no se desplaza.
- Una operación 2D Offset inclinada (3+2) no admite estos puntos.

**Approach distance** (pestaña **Lead in / Lead out**, grupo **Approach**) se aplica cuando **Pass starts at** es **Inside** u **Outside**. Es la distancia, por fuera del borde de la pieza en bruto, a la que la herramienta baja en vacío hasta la profundidad de corte antes de avanzar hacia el primer corte. El valor predeterminado es 2 mm, y se permite el cero. La fila está oculta con Auto. 2D Pocket y 2D Adaptive tienen la misma fila. Una edición es un solo paso de deshacer, y el archivo de proyecto conserva el valor. Los agentes lo definen como `links.approach.approach_distance` con `edit_operation` o `add_operation`. Un valor negativo se rechaza con un mensaje que lo nombra: "the approach distance outside the stock must be zero or a positive length in mm" (la distancia de aproximación fuera de la pieza en bruto debe ser cero o una longitud positiva en mm).

**Enlaces de anillos en el plano y elevaciones con nombre:** en las pasadas de anillos Waterline y Offset alrededor de una pieza (en 2D Offset, 2D Pocket y en los anillos de reserva de 2D Adaptive) con **Pass starts at** en **Inside**, **Outside** o **Auto**, los anillos se mantienen en profundidad y se enlazan en el plano de corte. Con **Inside** y **Outside**, donde el borde de la pieza en bruto queda cerca de una pared curva de la pieza, CamCraft interpreta la pared de la pieza como una sola pared (con una tolerancia de límite de 10 um que cubre las diferencias de aplanado de arcos en ambos lados) en lugar de separar tramos de pared diminutos; esto evita elevarse y cruzar la pieza hasta tramos diminutos y penetrar allí en el material. CamCraft demuestra que es posible una cuerda recta en avance a través del vacío o de material ya cortado, o bien un recorrido a lo largo del borde del área, dentro de **Max stay-down distance**, que no corte con el ancho completo de la herramienta. La herramienta solo se eleva cuando no se puede demostrar ningún enlace en el plano, según **Lead in / Lead out > Linking > Between passes**: se eleva hasta la altura de la distancia de seguridad cuando **Between passes** es **Clearance plane**, o hasta el plano para retirar la herramienta cuando **Between passes** es **Retract plane** o **Keep down**. Las elevaciones se agrupan por motivo y plano. Cada grupo añade una nota que indica el plano (`the tool lifted to the clearance height` o `the tool lifted to the retract plane`), el número de elevaciones, la posición de la primera elevación y el motivo (salir del área libre, chocar con un utillaje Do not touch, cruzar un corte planificado, cortar pieza en bruto sin mecanizar con el ancho completo de la herramienta, superar la distancia máxima sin elevarse o no haber ningún área certificada). Las cajeras cerradas, las filas Zigzag y las espirales de Adaptive conservan sus enlaces anteriores.

**Entrada en arco en vacío:** en las pasadas de anillos alrededor de una pieza con **Pass starts at** en **Inside** u **Outside** (o **Auto** una vez resuelto), al elegir **Entry > Type = Arc** se obtiene una entrada **Arc** que penetra en vacío, fuera de la caja de la pieza en bruto, a una distancia igual al radio de la herramienta más **Approach distance**, baja en avance hasta la profundidad de corte y se desplaza en el plano de corte hasta el primer anillo con un arco G17 tangente. **Arc radius** toma de forma predeterminada el diámetro de la herramienta (`Auto`) y **Arc sweep** toma de forma predeterminada 90 grados (`Auto`, hasta 90 grados); si el radio nominal no cabe, CamCraft prueba hasta cuatro reducciones sucesivas a la mitad y añade una nota cuando usa un radio menor. El radio nominal y estos cuatro radios menores dan como máximo cinco intentos. Cuando ninguna entrada en vacío cabe en **Outside** con **Arc**, la generación se rechaza con un mensaje que lo nombra (`entry refused: no air room for an Outside entry...`) en lugar de recurrir a una hélice o una rampa; en una nueva entrada tras una elevación sobre material, prueba primero un movimiento de aproximación en vacío, después penetrar sobre el fondo ya cortado a esa profundidad, y la rechaza con un mensaje que lo nombra si ninguna de las dos opciones cabe. El espacio en vacío se mide con la silueta completa de la pieza en bruto vista a lo largo de la herramienta, por lo que una pestaña delgada de una pieza en bruto definida por un modelo cuenta: 2D Offset, y una operación 2D Adaptive que recurre a sus anillos, nunca bajan a través de ella. Donde ningún movimiento de aproximación desde el vacío alcanza la pieza más allá de la pestaña, el nivel se rechaza con un mensaje que lo nombra ("no air room for an Outside entry" (no hay espacio en vacío para una entrada Outside)). Una pestaña en un solo lado más ancha que el cuerpo se rechaza con **Outside**, y una operación 2D Offset en **Auto** cerca de una pestaña así también se rechaza, sin recurrir a Inside. Con **Inside** y **Arc**, cuando ninguna entrada en vacío cabe, CamCraft usa en su lugar una entrada sustitutiva Helix o Ramp, que se nombra (advertencia informativa `entry_stand_in`), o la rechaza con un mensaje que lo nombra si ninguna de las dos cabe.

**Advertencia de penetración sustitutiva:** en 2D Pocket y en las demás secuencias de niveles planos, cuando la entrada seleccionada (una hélice, una rampa o un arco) no cabe en un nivel, la sustituye una penetración axial con el avance de penetración. La operación de mecanizado lleva entonces una advertencia informativa (`stand_in_dive` a través de MCP) que cuenta los niveles y nombra el primer movimiento; las notas de la trayectoria de la herramienta indican dónde se produce cada penetración. Antes, solo lo decían las notas. El postprocesado no se retiene, porque el corte se sigue verificando. Use un radio de hélice, un ángulo de rampa o un radio de arco menor, o un área más ancha, para que la entrada seleccionada quepa, y, si mantiene la entrada sustitutiva, una herramienta que pueda cortar al penetrar.

**Cambio automático a Arc en 2D Offset:** al cambiar **Pass starts at** de **Auto** a **Inside** u **Outside** mientras **Entry > Type** sigue en el valor predeterminado **Helix**, **Entry** cambia automáticamente a **Arc** cuando elige **Apply** o **Generate** (un solo paso de Undo restaura tanto **Auto** como **Helix**). El mismo cambio se aplica en `add_operation` y `edit_operation` de MCP cuando se omite `"entry"`. CamCraft conserva la entrada que haya elegido cuando `"entry"` se define explícitamente en la misma llamada MCP, cuando se aplica una receta de corte, cuando ya se había elegido **Plunge** o **Ramp**, cuando vuelve a **Auto** o cuando selecciona de nuevo **Helix** después de pasar a **Inside** u **Outside**.

**Entrada Helix, Ramp o Plunge explícita:** los cuatro tipos de entrada (**Plunge**, **Ramp**, **Helix** y **Arc**) se pueden seguir seleccionando en **Lead in / Lead out > Entry > Type**. Cuando **Pass starts at** es **Inside** u **Outside** y usted mantiene **Helix**, **Ramp** o **Plunge**, CamCraft ejecuta la entrada seleccionada tal como se ha elegido (no hay ninguna rampa de reserva automática en los finales sin salida), muestra la recomendación de Arc justo debajo de **Type** en la página **Lead in / Lead out** de **Desfase 2D** y genera una advertencia informativa no bloqueante al generar (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). El postprocesado no se retiene por esta advertencia informativa una vez verificado el corte.

**Do not touch** (pestaña Geometry, **Boundaries**): seleccione caras o cadenas de aristas para protegerlas de todo corte, penetración, rampa, hélice, enlace sin elevación y enlace en movimiento rápido con el conjunto completo de la herramienta (filos, mango y portaherramientas). **Clearance** establece una separación 3D adicional además de **Stock to leave**. Las caras y aristas protegidas permanecen resaltadas en la ventana gráfica mientras la operación de mecanizado está seleccionada.

**Cambio de archivo incompatible:** las operaciones de mecanizado protegidas requieren la versión 73 del formato de proyecto. Una compilación anterior que solo admite la versión 72 o anteriores rechaza el archivo más nuevo. No puede abrirlo e ignorar la protección. Los proyectos anteriores se cargan sin selecciones protegidas. Conserve una copia anterior si necesita volver a una compilación anterior.

**Rechazos habituales:** los mismos que en Pocket; seleccionar un elemento que ya está en la selección de mecanizado de la operación de mecanizado o en el límite Include; o no dejar espacio de corte seguro alrededor de un elemento protegido.

## Ranurado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vista superior de pasadas rectas entre los puntos finales de la ranura.](../../../operation-paths.svg#Slot)

**Para:** una ranura recta de un ancho dado entre dos puntos. La ranura se introduce con valores o se inicializa a partir de una geometría de ranura adecuada seleccionada; **Detect pockets / slots** puede crear una a lo largo de la línea central de una ranura reconocida.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometría | Ancho de ranura | 4 |
| Geometría | Prolongar más allá de A / Prolongar más allá de B | 0 / 0 |
| Geometría | Radio del fondo | 0 (fondo plano) |
| Pasadas | Anchura de fresado / Creces | 3 / 0 |
| Pasadas | La pasada empieza en | Auto (fijo) |
| Alturas | Profundidad de pasada | 5 |
| Movimiento de aproximación / salida de la herramienta | Entrada | Plunge, radio de hélice 1 |

El ranurado corta una pasada continua en cada profundidad. Sigue la línea central cuando el ancho de corte es igual al diámetro de la herramienta. Un corte más ancho une las filas y queda terminado con una vuelta a lo largo de las paredes.

**Línea de centros curva a partir de un perfil DXF.** Seleccione una cadena abierta de líneas y arcos tangentes. Los extremos de la ranura se toman de los extremos de la cadena, y el ancho introducido se mantiene. El ranurado y el ranurado trocoidal siguen la cadena, y el área de mecanizado es el canal que el ancho barre a lo largo de ella. Los siguientes casos se rechazan con un mensaje que los nombra: una esquina viva en la cadena ("the picked centerline has a sharp corner" (la línea de centros seleccionada tiene una esquina viva)), un arco más cerrado que la mitad del ancho de la ranura ("the picked centerline bends at a radius of ..." (la línea de centros seleccionada se curva con un radio de ...)) y una ranura más estrecha que la herramienta. En una línea de centros curva todavía no están disponibles las prolongaciones en los extremos, un fondo redondo, las selecciones de inicio o de salida, una entrada pretaladrada ni los giros en arco en los extremos de fila. En una curva, el ranurado trocoidal puede rechazar bucles que llenen todo el canal ("the centre line turns too tightly for loops this wide" (la línea central gira demasiado cerrada para bucles de este ancho)): defina un ancho de bucle un poco menor que el del canal.

En **Passes**, active **Arc turns at row ends** para redondear las esquinas donde se unen las filas de la ranura. **Arc radius = tool radius** es el ajuste automático. Desactívelo para introducir un **Arc radius**. Una ranura de una sola fila no tiene ningún giro que redondear. En ranuras más anchas, lea las notas de la trayectoria de la herramienta para saber qué material queda a causa del redondeo.

En el planeado, el contorneado 2D y el ranurado, los giros en arco están desactivados de forma predeterminada. Un radio explícito debe ser como mínimo de 0.01 mm y como máximo igual al radio de la herramienta.

Los campos A y B están en su propia sección **Manual** de la pestaña Geometry; Slot width (anchura de la ranura) y las filas de extensión quedan fuera de ella. Mientras la pestaña Geometry está abierta en la operación de mecanizado, sin nada seleccionado y con Properties visible, la ventana gráfica marca A y B con cruces y dibuja la línea entre ellos. Las marcas siguen cada edición antes de que elija Apply. Son solo de visualización; la edición confirmada es el cambio de parámetro que se puede deshacer.

**Comprobación de anchura y creces al editar:** al cambiar **Slot width**, **Stock to leave** o **Floor radius** (radio del fondo), se comprueba el ajuste de la herramienta cuando confirma la edición (en la aplicación con **Apply** y a través de MCP con `edit_operation`), y el documento queda sin cambios si la herramienta no puede caber. El espacio disponible es `width - 2 * stock_to_leave`; se permite un corte de anchura completa por la línea central cuando el diámetro de la herramienta es igual a ese espacio, y cualquier herramienta más ancha se rechaza con un mensaje que la nombra (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, o `no tool fits - make the stock to leave smaller` cuando `width - 2 * stock_to_leave <= 0`). La edición de campos no relacionados, como los avances o las alturas, en una ranura estrecha existente sigue funcionando, para que las operaciones de mecanizado antiguas sigan siendo editables.

**Rechazos habituales:** "slot is narrower than the tool" (la ranura es más estrecha que la herramienta); "slot width must be positive" (la anchura de la ranura debe ser positiva); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (la herramienta es demasiado ancha para la ranura: elija una herramienta más pequeña).

**Floor radius** crea una ranura de fondo redondo (una garganta con radio), que se corta con una fresa de vástago de punta esférica. Cero es un fondo plano. Bottom Z es el punto más bajo del fondo redondo: la punta esférica lo alcanza en la línea central, y el centro de la esfera está un radio de la esfera por encima. Un radio de fondo igual al radio de la esfera da una pasada por la línea central en cada profundidad. Un radio de fondo mayor da filas separadas como máximo por el valor de **Stepover**. Siempre hay una fila en la línea central, y las filas de ambos lados son simétricas respecto a ella. Cada fila se corta hasta la profundidad en la que la esfera toca el fondo, y la herramienta se eleva a la altura de distancia de seguridad entre filas. Un paso lateral menor deja crestas más bajas en el fondo. **Stock to leave** se mantiene en las paredes y en el fondo redondo, medido en la dirección normal al fondo.

En los dos extremos, cada fila avanza a su profundidad completa hasta la pared redonda del extremo. Por tanto, la sección transversal redonda continúa hasta la pared del extremo: el extremo del fondo no es una forma de revolución (esférica). Use una operación de mecanizado 3D si la pieza necesita un extremo esférico.

Se rechazan con un mensaje que nombra el caso: una fresa de vástago de punta esférica sobre un fondo plano (las esquinas del fondo quedan sin cortar), una fresa de vástago plana o tórica sobre un fondo redondo, un radio de fondo menor que el radio de la esfera, un radio de fondo menor que la mitad de la anchura de la ranura y una ranura demasiado poco profunda para su fondo redondo.

Con **Entry positions (pre-drilled)** activado, una ranura (Slot) profundiza por un agujero que un taladrado (Drill) anterior a ella en el mismo amarre demuestra que está abierto; en caso contrario, se mantiene el método de entrada que usted pidió, y una nota indica el motivo. Consulte [Entrada pretaladrada](#pre-drilled-entry).

**Extend past A** y **Extend past B** prolongan la pasada más allá de cada extremo, a lo largo de la longitud de la ranura. Los valores deben ser finitos y no negativos. Las prolongaciones también se someten a las comprobaciones de la pieza. Una prolongación que entre en material que se debe conservar bloquea el postprocesado.

## Ranura trocoidal

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vista superior de bucles solapados que avanzan a lo largo de una ranura.](../../../operation-paths.svg#TrochoidalSlot)

**Para:** una ranura más ancha que la herramienta, que se vacía con pequeñas pasadas en bucle que mantienen baja la inmersión de la herramienta. Elíjala en lugar de Slot en material duro o cuando un corte de ranurado a anchura completa sobrecargaría la herramienta.

**Geometry:** se introduce como en la ranura (Slot).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | A / B | (-20, 0) / (20, 0) |
| Geometría | Ancho de ranura | 16 |
| Geometría | Anchura del bucle | Todo el espacio (la anchura menos la herramienta) |
| Alturas | Profundidad de pasada | 5 |
| Pasadas | Paso hacia delante | 1 |
| Pasadas | Contacto máximo | 90 deg |
| Pasadas | Retorno | Microlift, altura 0.3 (o retirar la herramienta) |
| Pasadas | Radio de suavizado | 1 |
| Pasadas | La pasada empieza en | Auto (fijo) |
| Avances | Avance de retorno | 2 x el avance de corte |

En cada profundidad, la herramienta abre un agujero de entrada y corta bucles solapados a lo largo de la ranura. El retorno Microlift vuelve a recorrer, a una Z ligeramente más alta, el arco que acaba de cortar. El corte avanza en esta secuencia para que cada bucle empiece desde material vaciado por el corte anterior.

**El mayor paso de avance.** Entre dos bucles queda una pequeña cresta en la pared, y la separación entre el mandrinado de entrada y el primer bucle es aún mayor: en un canal ancho supera un radio de la herramienta. La operación de mecanizado rechaza un paso de avance cuyas crestas sean más altas que el 6.7 % del diámetro de la herramienta (0.67 mm para una herramienta de 10 mm) e indica el paso más largo que cabe. Un paso de un radio de herramienta cabe en un canal estrecho; un canal ancho necesita un paso más corto, y en un canal muy ancho no cabe ningún paso de avance: el rechazo nombra una herramienta más grande, o un Pocket (cajera) o un Adaptive. El límite de inmersión de la fresa predeterminado, de 90 grados, acorta un paso más largo. Una nota indica la cresta cuando merece la pena un contorneado de acabado.

**Rechazos habituales:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (el canal es demasiado estrecho para que la herramienta haga bucles: córtelo como una ranura simple); "a loop width of ... leaves the channel" (la anchura del bucle se sale del canal); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (el paso de avance deja bandas que la herramienta no alcanza; en un canal muy ancho ningún paso de avance sirve: córtelo con una herramienta más grande, un Pocket o un Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (la microelevación haría el retorno en avance por encima del plano de distancia de seguridad: use el retorno de retirar la herramienta para saltar más alto).

<a id="slot-undercut"></a>

## Contra despulla de ranura

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Vista en corte de la herramienta que baja por fuera de la pared, avanza lateralmente bajo el techo y vuelve a salir.](../../../operation-paths.svg#SlotUndercut)

**Para:** la parte de una ranura que es más ancha abajo que en su boca: una ranura en T, un chavetero, una cola de milano, una garganta redonda en contra despulla. La cabeza de la herramienta es más ancha que su cuello, por lo que no puede bajar al interior de la ranura desde arriba. Baja por fuera de la pared, avanza lateralmente hacia la ranura a la profundidad de trabajo, hace allí todas las pasadas de corte, sale en avance por el mismo camino y solo entonces se eleva.

**Herramienta:** una fresa para ranuras en T, para chaveteros, de cola de milano o tipo piruleta. En la biblioteca de herramientas, el diámetro es el de la cabeza, la longitud de corte es la altura de la cabeza, y el diámetro y la longitud del mango son los del cuello. El ángulo de punta de una cola de milano es el ángulo entre su cara inferior y su flanco (60 para una cola de milano de 60 grados). La longitud de corte de una fresa piruleta llega hasta donde el cuello sale de la esfera.

**Geometry:** se introduce con el teclado. A y B son los extremos de la línea central de la ranura. Un abombamiento 0 es una ranura recta; cualquier otro valor convierte la línea central en un arco de A a B (la tangente de un cuarto de su ángulo, positiva en sentido antihorario).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | A / B | (-20, 0) / (20, 0) |
| Geometría | Abombamiento | 0 (recta) |
| Geometría | Anchura de la contra despulla | 20 |
| Geometría | Recorrido de entrada | 15 |
| Geometría | Anchura de la ranura para el cuello | 0 (nada por encima del cuello) |
| Alturas | Bottom Z | el fondo de la contra despulla (la punta de la herramienta) |
| Pasadas | Paso lateral | 3 |

La anchura de la contra despulla se mide en el punto más ancho de la herramienta: el borde de una fresa para ranuras en T o para chaveteros, la esquina de la punta de una cola de milano, el ecuador de una fresa piruleta. La primera pasada va por la línea central. Cada par de pasadas posterior ensancha la contra despulla en el valor del paso lateral.

**El mayor paso lateral.** Slot Undercut rechaza un paso lateral que deje una franja entre dos pasadas. Una fresa para ranuras en T o para chaveteros limpia la parte plana de su fondo: el diámetro de su cabeza menos dos radios de esquina, así que una fresa de 10 mm con un radio de esquina de 1 mm admite como máximo 8 mm. Una fresa de cola de milano limpia el extremo estrecho de su cabeza: una cola de milano de 20 mm y 60 grados con una cabeza de 5 mm de altura admite como máximo 14.226 mm. Una fresa piruleta admite como máximo el diámetro de su bola; la bola deja crestas en el fondo, y una nota las indica cuando son altas. Una ranura demasiado estrecha para dejar una franja admite cualquier paso lateral.

El recorrido de entrada es la distancia desde A, hacia atrás a lo largo de la línea de la ranura, hasta el punto donde la herramienta baja y sube. Sitúe ese punto fuera de la pieza en bruto, o en una cajera que una operación de mecanizado anterior haya cortado.

Corte primero la ranura para el cuello, con una operación de mecanizado Slot (ranura), e indique su anchura como anchura de la ranura para el cuello. Una cola de milano o un chavetero abiertos por arriba no necesitan ranura para el cuello.

**Comprobaciones que detienen el postprocesado:** un movimiento en Z mientras hay material en la cabeza de la herramienta o encima de ella ("moves the undercut cutter in Z with material in or over its head": mueve en Z la herramienta de contra despulla con material en su cabeza o encima de ella); el cuello o el portaherramientas en material situado por encima de la cabeza ("shank/ holder ... collides with the uncut stock": el mango o el portaherramientas colisiona con la pieza en bruto sin cortar), que es lo que provoca una ranura para el cuello ausente o demasiado estrecha; la cabeza o el cuello dentro de la pieza.

**Rechazos habituales:** "entry slot ... mm is too narrow for the ... mm cutter neck" (la ranura de entrada es demasiado estrecha para el cuello de la herramienta); "undercut width ... mm is narrower than the ... mm cutter head" (la anchura de la contra despulla es menor que la cabeza de la herramienta); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (el paso lateral deja bandas que la herramienta no alcanza); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (la contra despulla de ranura corta con una fresa para ranuras en T, para chaveteros, de cola de milano o tipo piruleta).

**Simulación:** la vista de la pieza en bruto elimina la forma real de la cabeza y del cuello, por lo que la contra despulla se ve bajo su techo. La comprobación del programa que se ejecuta antes de un postprocesado lee la pieza en bruto desde arriba y deja la pieza en bruto de una contra despulla tal como estaba; en su lugar, las comprobaciones anteriores evalúan la contra despulla.

## Trace

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vista superior de una trayectoria de la herramienta por la línea central que sigue una cadena seleccionada.](../../../operation-paths.svg#Trace)

**Para:** llevar el centro de la herramienta exactamente por las aristas seleccionadas a una profundidad: gargantas, líneas trazadas, corte a lo largo de una cadena. No se aplica ningún desfase de herramienta, por lo que se puede usar cualquier fresa o una herramienta con conicidad.

**Selecciones:** cadenas de aristas, abiertas o cerradas. **Ajustes:** Top Z, Bottom Z y profundidad de pasada 5 en Heights, avances en Feeds. No tiene pestaña Passes (pasadas). **Rechazo habitual:** "empty trace region" (región de trazado vacía) cuando no se selecciona nada utilizable.

Para marcar la pieza en bruto sin una pieza 3D, coloque un croquis sobre la pieza en bruto y seleccione el perfil, cadenas individuales o una capa. Trace y Engrave (grabado) siguen cadenas abiertas y cerradas y conservan los arcos circulares. La herramienta se eleva entre trazos separados. La verificación comprueba la marca contra la pieza en bruto y puede bloquear el postprocesado si el corte no es seguro.

**Do not touch**, en los límites (**Geometry > Boundary > Boundaries**), protege caras del modelo o cadenas de aristas. Elija **Pick protected**, y, una vez terminada la selección, **Apply**. Trace divide los recorridos de corte alrededor de los elementos protegidos y comprueba las entradas, las elevaciones y los enlaces en avance rápido contra el conjunto completo de la herramienta. **Clearance** añade distancia de seguridad; un corte completamente bloqueado se rechaza con un mensaje que lo nombra. El rechazo nombra todos los elementos protegidos que toca la herramienta, no solo el primero, para que pueda corregirlos todos de una sola pasada. No ponga el mismo elemento en la selección de mecanizado y en la de elementos protegidos.

El Trazado admite un **Start point** y un **Exit point**, introducidos en X e Y del modelo (las mismas filas que en el Contorneado 2D) o definidos mediante `edit_operation` de MCP. El bucle más cercano al punto de inicio se traza primero, desde el lugar donde el punto lo toca; el bucle más cercano al punto de salida se traza el último y termina donde el punto de salida lo toca. Una selección solo mueve los puntos de inicio de los bucles cerrados y el orden de los bucles, por lo que el corte es el mismo que sin selecciones. Una selección se rechaza con un mensaje que la nombra cuando está fuera de alcance (a más de 1.5 diámetros de herramienta de un bucle), cuando está a la misma distancia de dos lugares, cuando un único bucle cerrado no puede contener a la vez el inicio y la salida, y en un Trazado inclinado o seleccionado a partir de un croquis.

## Grabado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vista superior de una trayectoria de la herramienta de grabado que sigue la línea central de marcado.](../../../operation-paths.svg#Engrave)

**Uso:** el mismo recorrido por la línea central que el Trazado, con nombre propio para el grabado de textos y marcas con una fresa en V. Elija Grabado cuando el trabajo sea marcar y Trazado cuando sea una ranura funcional; la trayectoria de la herramienta es la misma.

**Selecciones y ajustes:** como en el Trazado.

**Do not touch** en **Geometry > Boundary > Boundaries** también se aplica al Grabado. Seleccione caras del modelo o cadenas de aristas protegidas y defina **Clearance** como en el Trazado. La trayectoria de la herramienta deja huecos alrededor de ellas y mantiene libres las ranuras helicoidales, el mango y el portaherramientas, también en las entradas, las retiradas y los enlaces en movimiento rápido. Un corte sin espacio seguro se rechaza. Elija **Apply** para confirmar las selecciones.

El Grabado admite el **Start point** y el **Exit point** del Trazado, con el mismo alcance de 1.5 diámetros de herramienta y los mismos rechazos: el bucle más cercano al punto de inicio se corta primero, desde el lugar donde el punto lo toca, y el bucle más cercano al punto de salida se corta el último. Una selección junto con elementos de **Do not touch**, en un Grabado de trazos de croquis o en un Grabado inclinado (3+2) se rechaza con un mensaje que la nombra, no se descarta sin más. Sin una selección, la trayectoria de la herramienta no cambia.

<a id="typed-text"></a>

### Texto escrito

Para hacer el grabado de un número de pieza o de una etiqueta, escríbalo en la página de Grabado. En la lista **Source**, elija **New text…**. Se abre un formulario bajo la fila Source: el texto, la altura de las mayúsculas, el espaciado entre letras, las coordenadas X e Y en la pieza en bruto y el ángulo. **Pick on stock** rellena X e Y a partir de un punto de la cara superior de la pieza en bruto. **Engrave this text** coloca el texto como un perfil en la cara superior de la pieza en bruto y lo convierte en el Source de esta operación de mecanizado, en un solo paso de deshacer.

El formulario rechaza las mismas entradas que la página de la pieza en bruto y nombra cada una: un texto vacío, un carácter sin glifo (también las letras minúsculas), una altura o un espaciado fuera de los límites, o la falta de pieza en bruto. Un texto rechazado permanece en el formulario para que lo corrija.

Con un texto escrito como Source, **Update text** modifica ese perfil en un solo paso de deshacer. Un lugar nuevo es un desplazamiento del perfil; un texto, una altura o un espaciado nuevos vuelven a crear el perfil con el mismo nombre. El perfil es un perfil normal de la pieza en bruto: aparece en **Stock → Profiles** y otra operación de mecanizado también puede usarlo. Una actualización lo cambia para cada operación de mecanizado que lo usa, y es necesario volver a generarlas. **Close text** cierra el formulario; **Edit text** lo vuelve a abrir. El formulario conoce los valores de un texto creado en esta sesión; después de volver a abrir un proyecto, elija **New text…** para crear uno nuevo.

## V-Carve

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vista superior de la punta de la fresa en V que sigue la línea central de un contorno seleccionado.](../../../operation-paths.svg#VCarve)

**Uso:** tallar letras, logotipos y otras formas cerradas con el cono de una fresa en V. La punta sigue la línea central de cada contorno seleccionado y baja tanto más cuanto más ancha es la forma en ese lugar, de modo que el cono toca las dos paredes a la vez. Elíjalo en lugar del Grabado cuando la forma tenga anchura y no sea solo un trazo.

La línea central es el **eje medial**: los centros de los círculos que caben dentro del contorno y tocan sus paredes. El radio local de estos círculos y el ángulo incluido de la fresa en V determinan la profundidad de la punta por debajo de Top Z. Por ejemplo, una fresa en V de 90 grados en un trazo recto de 2 mm de ancho necesita una profundidad de aproximadamente 1 mm (la trayectoria de la herramienta deja unas pequeñas creces en la pared); un trazo más estrecho sube hacia la superficie. **Bottom Z** en **Heights** limita esa profundidad. Si Bottom Z está solo 0.5 mm por debajo de Top Z, este trazo conserva un fondo sin vaciar, a menos que **Flat clearing** en **Passes** esté activado. Seleccione contornos cerrados y una fresa en V; los rechazos por la herramienta y por alturas que faltan, indicados más abajo, nombran lo que se debe corregir.

**Herramienta:** una fresa de achaflanar (fresa en V). El ángulo de su punta define el cono, y su ranura helicoidal debe cubrir el corte más profundo.

**Selecciones:** contornos cerrados. La fresa en V realiza el corte dentro de ellos.

Con un modelo completo como origen, la fresa en V corta dentro del contorno que el modelo tiene en Top Z. Use para ello un modelo solo de las letras, con cada agujero de una letra (como en una O) abierto hasta la parte inferior del modelo. Se rechaza una pieza que tiene las letras grabadas, o que tiene una cara plana más baja junto al contorno: el grabado haría un corte en su cara superior acabada. En su lugar, seleccione las aristas del grabado.

Con la pieza en bruto como origen, la fresa en V corta dentro del contorno de la pieza en bruto. También se rechaza una pieza en bruto que contiene una pieza así, cuando el grabado es lo bastante profundo para alcanzar la pieza. Lo mismo ocurre con una pieza que tiene una cara inclinada o redondeada por encima de Bottom. El mensaje nombra la pieza. Para grabar solo la pieza en bruto por encima de la pieza, establezca Bottom por encima de la pieza.

Una selección sobre la pieza en bruto, por ejemplo su cara superior, sigue la misma regla cuando el área seleccionada cubre la cara superior de una pieza así, también de una pieza seleccionada junto a la pieza en bruto. Se graban las aristas del grabado y la superficie de fondo que rodea las letras en relieve. Establezca Bottom en el fondo del grabado, o en la superficie de fondo: un Bottom más profundo se rechaza. La fresa en V debe seguir además las paredes del grabado. Cuando una pared es más tendida que el flanco de la fresa en V, o cuando hay una cara empinada en el rebaje seleccionado, el V-Carve se rechaza y el mensaje indica la profundidad del corte. Una fresa en V con un ángulo más amplio puede seguir una pared más tendida. Donde dos paredes se unen en una esquina de la pieza que apunta hacia el interior del grabado, deben ser más empinadas que el flanco. Establezca Top a la altura de la pieza junto al contorno seleccionado: cuando la pieza es más alta que Top en ese lugar, el flanco de la fresa en V la corta, y el V-Carve se rechaza.

La retícula del modelo, o de una pieza dentro de la pieza en bruto, debe mostrar cuál de sus lados es el exterior. Se rechaza un cuerpo con facetas orientadas en ambos sentidos, o con una envolvente abierta, porque se puede pasar por alto un grabado en él. Un hueco en la retícula de más de 0.005 mm de ancho produce una envolvente abierta. También se rechaza un modelo con un espacio hueco cerrado por encima de Bottom. Repare la retícula o vuelva a exportar el modelo, o seleccione las aristas del grabado. Lo mismo ocurre con una selección sobre la pieza en bruto que cubre la cara superior de una pieza así.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Top Z | la parte superior del modelo (la profundidad inicial) |
| Alturas | Bottom Z | 2 por debajo de Top Z (la profundidad máxima de la punta) |
| Alturas | Profundidad de pasada | 5 |
| Pasadas | Vaciado plano | desactivado |
| Pasadas | Anchura de fresado del fondo | 0.25 (solo se muestra con el vaciado plano activado) |

Donde la forma es más ancha que el cono a la profundidad máxima, la punta se detiene en Bottom Z. En ese caso, el vaciado plano realiza el corte de ese fondo hasta dejarlo plano, con la anchura de fresado del fondo; si está desactivado, las zonas anchas conservan el material al que el cono no llega.

**El mayor paso lateral en el fondo.** El vaciado de zonas planas rechaza un paso lateral en el fondo que pueda dejar un nervio de la profundidad completa. El límite es la mitad de la anchura que corta el cono a la profundidad máxima: una fresa en V de 90 grados a 2 mm de profundidad admite como máximo 1.990 mm. La punta afilada deja pequeñas crestas en cada paso lateral; una nota las indica cuando son altas.

**Rechazos habituales:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve corta con el cono de una fresa en V: necesita una fresa de avellanar); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (la longitud del canal del cono no alcanza la profundidad máxima); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (el paso lateral en el fondo deja bandas que la herramienta no alcanza); "V-Carve needs Top of Part Z: set the height" (establezca la altura); "this model has a flat floor ... mm under Top beside that outline" (el modelo tiene un fondo plano por debajo de Top junto a ese contorno); "this model closes a hole of that outline under Top" (el modelo cierra un agujero de ese contorno por debajo de Top); "the model has a body with facets that are wound both ways" (un cuerpo con facetas orientadas en ambos sentidos), "with an open shell" (con una envolvente abierta), "with an edge that more than two facets share" (con una arista compartida por más de dos facetas), "with no volume" (sin volumen) o "that is wound inside-out" (orientado al revés) (también un espacio hueco cerrado por encima de Bottom of Part Z: establezca Bottom por encima de él); "the picked recess has a steep finished face that the V-bit cannot follow" (el rebaje seleccionado tiene una cara acabada empinada que la fresa en V no puede seguir); "this part stands over Top of Part Z beside the picked area" (la pieza sobresale por encima de Top of Part Z junto al área seleccionada).

<a id="2d-chamfer"></a>

## Achaflanado 2D

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Vista en corte del cono de la herramienta de achaflanado apoyado a lo largo de la cara del chaflán.](../../../operation-paths.svg#Chamfer2D)

**Uso:** matar una arista superior con una fresa de achaflanar en una pasada: el cono de la herramienta se apoya en la cara del chaflán. Elíjalo en lugar del Desbarbado para un chaflán de una anchura indicada en aristas 2D.

**Selecciones:** las aristas o las caras cuya arista superior recibe el chaflán. Requiere una herramienta con conicidad (de achaflanado) cuyo cono coincida con el ángulo.

Un Achaflanado 2D vertical sobre bucles cerrados con un desfase de la punta igual a cero admite un **Start point** y un **Exit point**, en la página de la operación de mecanizado y mediante MCP. Cada bucle se sigue cortando en una vuelta completa en su propio sentido, con entrada y salida en la unión seleccionada. Cuando las dos selecciones caen en bucles distintos, el bucle de inicio se corta primero y el bucle de salida el último. Dos asientos separados en un mismo bucle, los recorridos abiertos o mixtos, la entrada desde croquis, una herramienta inclinada y un desfase de la punta se rechazan con un mensaje que los nombra.

En un amarre vertical con pieza en bruto, un perfil DXF colocado o las cadenas de croquis cerradas seleccionadas pueden dirigir la operación de mecanizado sin un modelo de pieza. **Auto** interpreta el anidado dentro de cada perfil: los bucles exteriores son aristas de saliente y los agujeros son aristas interiores de agujero. **Inside** y **Outside** usan el lado del material especificado. Cada cadena seleccionada debe estar cerrada y conservar una región no vacía en la rejilla de 0.000001 mm. Una cadena abierta o colapsada por la rejilla hace que se rechace toda la selección con un mensaje que nombra la cadena, en lugar de desaparecer sin aviso junto a otra cadena.

Un croquis no da permiso para realizar un corte en una pieza que se debe conservar. Se aplican las comprobaciones existentes de cono, alcance, desfase de la punta, holgura y postprocesado. Las cadenas de croquis circulares usan un ajuste de arcos en XY limitado por la tolerancia y pueden generar G2/G3 en el postprocesado; los lados rectos siguen siendo lineales. Antes de generar cualquier trayectoria de la herramienta, cada par seleccionado se comprueba con todos los desfases de la punta y lados del material. Las cadenas coincidentes, los límites muestreados en conflicto y las cadenas contenidas que comparten una arista se rechazan con un mensaje que nombra las dos. Elegir otro lado no evita la comprobación.

La comprobación usa los contornos muestreados y redondeados a la rejilla, no las relaciones exactas entre las curvas originales. Un límite conexo que en algún lugar está estrictamente fuera de otra región y en otro lugar se adentra en ella más que el margen admisible del par se rechaza, aunque la limpieza booleana pierda su delgada área recortada. También se aplican las comprobaciones existentes de profundidad de intersección y de penetración hacia dentro. Una aritmética de rejilla comprobada que no sea válida o que se desborde produce un rechazo que indica el nombre.

El margen admisible del par suma los errores de cuerda reales de ambas cadenas, los suplementos de la aritmética de colocación y 0.000016 mm por los efectos de la rejilla. El error de cuerda solicitado es de 0.0001 a 0.0005 mm, pero el tope de 1,024 (mil veinticuatro) pasos puede hacer que el error real de un arco grande sea mayor. Con una tolerancia de 0.01, dos círculos R4 iguales tienen un margen admisible de aproximadamente 0.001012884 mm; dos círculos R200 iguales, de aproximadamente 0.001898476 mm. Algunos cruces por debajo del margen se siguen aceptando; no se detectan todos los recubrimientos.

El contacto y el anidado estricto no se aceptan en todos los casos. En particular:

- Los círculos R4 con un recubrimiento de 0.0001 mm pueden tener muestras separadas y superar el postprocesado.
- Una forma dibujada dentro de otra, que la toca o deja una separación diminuta, puede rechazarse cuando el muestreo de cualquier tipo de curva admitido en segmentos rectos hace que los contornos se crucen antes del redondeo a la rejilla. Con una tolerancia de 0.01 mm, un R4 en `(0,0)` y un R2 en `(1.19994,1.59992)` tienen una separación dibujada de 0.0001 mm, pero sus contornos muestreados se cruzan y se rechazan. No se promete una separación máxima ni se garantiza que toda separación mayor funcione; las curvas grandes que alcanzan el tope de 1,024 (mil veinticuatro) pasos pueden tener errores de muestreo mayores.
- Los contactos reales diminutos entre aristas rectas pueden redondearse a límites de rejilla coincidentes y rechazarse.
- Una forma de lados rectos **tal como está dibujada** puede tocar otra desde dentro, o tener una separación positiva menor que la cuadrícula, y después quedar parcialmente fuera por el redondeo. Si ese mismo contorno conectado llega hacia dentro más allá del margen, se rechaza. Una pequeña separación dibujada puede perderse; no se indica un valor exacto de la mayor separación que se pierde ni se garantiza nada para cada contacto o forma anidada. Esto se refiere al redondeo a la cuadrícula, independientemente del muestreo de las curvas. Este límite de redondeo no provoca nuevos rechazos de los contactos solo por fuera ni de una forma muestreada que permanece dentro después del redondeo.

Los casos de prueba de pared recta, de arista inclinada que permanece dentro, y de formas separadas y anidadas en la cuadrícula se pueden generar y pasar por el postprocesado. Los casos de prueba de arco y pared inclinada también pasan por el postprocesado con la tolerancia de unión predeterminada y con la de 0.00001 mm. Un caso de prueba con círculos que se tocan interiormente sobre un eje se genera, pero el aviso existente "cross in XY at shared depth" (cruce en XY a una profundidad compartida) bloquea su postprocesado. Una inclinada interior fuera de la cuadrícula y un contacto interior entre círculos en una dirección no muestreada se rechazan. Son casos de prueba concretos, no una promesa para todo dibujo que responda a la misma descripción general. Revise el rechazo que se nombra y el movimiento generado; la generación por sí sola no garantiza que se permita el postprocesado.

Con un desfase de punta distinto de cero, un trayecto desfasado que se solape con un trayecto vecino seleccionado también se rechaza, con un mensaje que nombra la cadena; el margen de muestreo no relaja la comprobación de holgura existente. La prueba existente de la banda de desfase también tiene un límite de cuadrícula: un solape o una separación entre bandas menor que la cuadrícula puede desaparecer al redondear (redondeo). Para paredes en X=0 y X=2 y un radio mínimo del cono de 1.0000002 mm, un solape ideal entre bandas de 0.0000004 mm queda por debajo de esa cuadrícula. La nueva comprobación de la selección no cambia este límite existente. Mantenga los ajustes de límite **Boundary** en sus valores predeterminados: el cono de un chaflán se apoya en la pared seleccionada, así que su trayecto no se puede desfasar ni recortar. Este rechazo existente se aplica por igual a los orígenes de modelo y de croquis; en su lugar, seleccione otras cadenas.

A través de MCP, indique el perfil como origen de `add_operation`, o use `list_features` y `set_operation_geometry` para seleccionar los ID de sus cadenas o capas. El lado y el sentido siguen siendo parámetros de la operación de mecanizado. Genere y verifique antes del postprocesado. Al guardar y volver a abrir se conservan las cadenas seleccionadas y la trayectoria de la herramienta. El nuevo término de la marca, exclusivo del achaflanado de croquis, deja obsoletas las trayectorias de la herramienta guardadas por compilaciones anteriores de la PR, de modo que una trayectoria de la herramienta antigua con solapes no puede pasar por el postprocesado solo porque sus entradas no hayan cambiado. Vuelva a generarla con las nuevas comprobaciones de selección. El achaflanado de croquis (Sketch Chamfer) también toma una vez la huella de la geometría primitiva exacta de cada dibujo utilizado. Sustituir un dibujo con el mismo nombre ya no puede dejar como vigente la trayectoria de la herramienta antigua solo porque los ID de sus cadenas no hayan cambiado. Editar cualquier otra parte de ese mismo dibujo también puede dejar obsoleta la operación de mecanizado; vuelva a generarla. Los ID de cadena usados para la selección se mantienen estables. Las marcas del achaflanado de modelo (Model Chamfer), del desbarbado (Deburr) y de otras operaciones de mecanizado no cambian.

Para achaflanar solo una parte del bucle de aristas de un modelo sólido, seleccione una o más cadenas abiertas. Las selecciones conectadas forman una sola pasada continua. Las cadenas separadas dan lugar a pasadas separadas. La herramienta de corte entra y sale de cada pasada por el lado en vacío. Cada pasada necesita una pared del modelo a la profundidad del chaflán. Cuando **Top of Part Z** está por encima de la arista seleccionada y no se encuentra ninguna pared a la profundidad del chaflán medida desde ese plano superior, la pasada lee en su lugar la pared justo por debajo de la arista seleccionada, y el cono trabaja desde la altura de la propia arista. Una pasada sin pared en ninguno de los dos sitios se rechaza: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (la arista abierta seleccionada para el chaflán no tiene pared del modelo a la profundidad de chaflán programada). Deje desactivados, para las cadenas abiertas, los ajustes de límite **Boundary** que dan forma al área.

**Do not touch**, en la pestaña Geometry, protege caras del modelo o cadenas de aristas frente a un 2D Chamfer. Elija **Pick protected**, seleccione los elementos y **Apply**. **Clearance** añade separación. Los demás ajustes de límite (Boundary) siguen sin aplicarse. El trayecto del cono es la arista seleccionada, así que no se desplaza ni se recorta alrededor de un elemento. Cada corte, profundización y enlace se comprueba contra la herramienta completa: el cono, los canales situados por encima de él, el mango y el portaherramientas. El cono se interpreta como un cono, no como el cilindro que lo rodea. Los enlaces en avance rápido pasan por encima de un elemento protegido en un amarre vertical. Un trayecto que aun así se acerque más que la distancia de seguridad se rechaza con un mensaje que nombra el elemento (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) y el postprocesado no genera nada. Seleccione cadenas abiertas para achaflanar solo las aristas que se mantienen libres. Una cara de la propia arista achaflanada no se puede proteger: el cono la corta, y el rechazo la nombra.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Anchura del chaflán | 0.8 |
| Geometría | Ángulo del chaflán | 45° |
| Geometría | Lado | Auto |
| Geometría | Tolerancia | 0.01 |

El fondo no se define: resulta de la anchura y del ángulo. No tiene pestaña de pasadas (Passes).

**Rechazos habituales:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (el achaflanado apoya su cara en un cono: necesita una fresa de achaflanar); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (un chaflán de cuarenta y cinco grados requiere un cono de noventa grados; la herramienta indicada tiene otro ángulo); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (la longitud de canal del cono no alcanza la profundidad a la que está esta cara).

En una pasada cerrada a partir de un origen de modelo, 2D Chamfer escribe arcos con interpolación circular (G2/G3) donde el ajuste se mantiene dentro de la tolerancia.

## Circular

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vista superior de pasadas concéntricas que vacían una cajera circular.](../../../operation-paths.svg#Circular)

**Para:** una cajera redonda con un centro y un radio dados, con el corte en anillos y con un fondo plano o abovedado (**Vault - dome floor**). Elíjala en lugar de Pocket cuando el círculo sea una cota, no una cara del modelo.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Centro X / Centro Y | 0 / 0 |
| Geometría | Radio | 25 |
| Geometría | Vault - fondo abovedado | desactivado |
| Pasadas | Anchura de fresado / Creces | 3 / 0 |
| Alturas | Profundidad de pasada | 5 |
| Movimiento de aproximación / salida de la herramienta | Entrada | Plunge, radio de hélice 1 |

Un Circular de fondo plano hace el corte de todos los anillos de un nivel en un solo recorrido a la profundidad, con una entrada por cada nivel, en el primer anillo según el orden de **Pass starts at**. El enlace de un anillo al siguiente es un avance radial en el plano de corte, cuya ausencia de obstáculos demuestra la regla de los anillos, así que la herramienta no sube para volver a entrar en cada anillo. Un enlace que no se puede demostrar libre se levanta, y una nota en la trayectoria de la herramienta indica el motivo. Los radios de los anillos y los arcos de cada anillo no cambian.

Un Circular plano admite un punto de inicio y un punto de salida (la pestaña Geometry, o un clic en la ventana gráfica). Cada punto se lee como una semirrecta desde el centro del círculo; solo cuentan su X y su Y. El primer anillo del orden **Pass starts at** empieza en la semirrecta de inicio, y cada anillo siguiente empieza en la semirrecta opuesta. En el último nivel, el último anillo corta una vuelta completa y después continúa, en el sentido del corte, hasta la semirrecta de salida. Se rechaza, y el mensaje lo nombra, un punto en el centro, fuera del círculo, o en un Circular abovedado, o en un Circular inclinado. Sin ningún punto definido, la trayectoria de la herramienta no cambia.

Con una salida de la herramienta **Perpendicular**, el último anillo de cada nivel se separa de la pared al avance de corte, en línea recta hacia el centro del círculo, antes de que la herramienta suba. Un anillo demasiado pequeño para la salida no deja espacio para salir de lado: allí la herramienta sale en avance directamente hacia arriba desde su propio corte, y la trayectoria de la herramienta lo indica. Si no se ha definido ninguna salida de la herramienta, la trayectoria de la herramienta no cambia.

Un enlace levantado vuelve a bajar con la rampa (Ramp) o la hélice (Helix) que haya elegido. Donde eso no es posible, la herramienta profundiza en su lugar. Si esa profundización entra en una columna que ningún corte anterior ha despejado, la trayectoria de la herramienta avisa con `EntryStandIn` (contando cada profundización de este tipo), y la nota dice "plunged into material at the plunge feed" (se ha profundizado en el material al avance de profundización). El aviso es informativo: el postprocesado no se retiene. Una herramienta que no corta al centro nunca recibe esa profundización; sus enlaces levantados vuelven a bajar con una hélice. Un centro desviado de la cuadrícula de micras en una fracción de micra enlaza sus anillos en el plano como cualquier otro.

Un fondo **Vault** mantiene el orden anillo por anillo: cada anillo tiene su propia escalera de profundidades, y Circular sube en vertical hasta el plano de distancia de seguridad **Clearance** definido en **Heights**, cruza allí y entra en el siguiente anillo. Por ejemplo, con Top Z 0 y Clearance Z 10 mm, el traslado entre anillos de la bóveda cruza a Z 10 aunque el corte de los anillos quede por debajo de Z 0. Un "clearance plane below the first cut level" (plano de distancia de seguridad por debajo del primer nivel de corte) se rechaza; suba Clearance antes de generar.

**Rechazos habituales:** "circle radius must be positive" (el radio del círculo debe ser positivo); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (la anchura de fresado no debe superar el radio de la herramienta de corte: el último anillo podría dejar un núcleo sin cortar).

## Rosca

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vista del recorrido helicoidal de la herramienta alrededor de una rosca interior.](../../../operation-paths.svg#Thread)

**Para:** el fresado de una rosca interior con una fresa de roscar helicoidal. Elíjalo en lugar de un ciclo fijo con macho de roscar para roscas grandes, materiales duros o una máquina sin husillo para roscado rígido. El paso lo da la herramienta.

**Selección:** agujeros, encontrados con **Detect holes**. Herramienta: una fresa de roscar (una herramienta de tipo macho de roscar que lleva el paso).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Bottom Z | el fondo propio de cada agujero (sustitución opcional) |
| Pasadas | Movimiento de penetración radial por pasada | 0.1 |
| Avances | Fresado en concordancia | activado (una rosca a derechas) |

**En una rosca bajo un abocardado**, el corte se hace desde el fondo del abocardado hacia abajo, en el mandrinado más estrecho situado debajo. Tres casos se rechazan con un mensaje que los nombra, con la X Y del agujero: un mandrinado que no baja sin interrupción hasta el fondo de la rosca ("thread milling cuts only a bore it can see", el fresado de roscas solo corta un mandrinado que puede ver); una rosca que llega hasta el escalón, donde el mandrinado estrecho tiene menos de un paso de profundidad por encima del fondo de la rosca; y un escalón situado dentro del diámetro mayor de la rosca, donde los dientes de la fresa de roscar lo cortarían.

**Un agujero pasante** se rosca hasta su salida. La fresa sobrepasa la salida en la distancia de **Break-through** (pestaña Heights). El valor predeterminado es un paso, o un cuarto del paso helicoidal para una rosca con más de 4 entradas, porque el arco del movimiento de aproximación sube un cuarto del paso helicoidal antes de que empiece la rosca. Si declara un break-through más corto que esa subida, la operación de mecanizado tiene una nota que dice qué parte del agujero en su salida queda sin rosca. La fresa necesita ese espacio libre por debajo de la pieza.

**Rechazos habituales:** "thread milling needs at least one hole" (el fresado de roscas necesita al menos un agujero); "a thread mill needs a positive pitch to time its helix against" (una fresa de roscar necesita un paso positivo con el que sincronizar su hélice); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (el movimiento de penetración debe estar entre cero y la profundidad de rosca que corresponde a este paso); "the thread at (...) reaches into the step ..." (la rosca indicada llega hasta el escalón); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (el escalón sobre la rosca indicada queda dentro del diámetro mayor de la rosca).

## Taladrado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vista lateral de una carrera de taladrado axial y del movimiento para retirar la herramienta.](../../../operation-paths.svg#Drill)

**Para:** taladrado, punteado, roscado con macho y mandrinado con ciclos fijos. **Detect holes** rellena la lista de agujeros a partir del modelo; un taladrado nuevo empieza vacío y se niega a generar hasta que tiene agujeros.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Plano R (el avance empieza aquí) (`top_z` en MCP) | parte superior del modelo + 2 mm |
| Alturas | Bottom Z | el fondo propio de cada agujero; **Override the hole floors** para definir uno |
| Pasadas | Ciclo fijo | Auto: la herramienta decide (un macho de roscar rosca, una barra de mandrinar mandrina y una broca elige según la profundidad en material respecto a su diámetro); o bien Punteado, Taladrado, Picoteo, Roscado con macho de roscar (rígido), Mandrinado, Mandrinado inverso, Roscado con macho de roscar (portaherramientas flotante), Escariado, Mandrinado fino, Picoteo profundo (retirar la herramienta por completo), Roscado con macho de roscar (rígido, rotura de viruta) |
| Pasadas | Profundidad de picoteo | Auto (según el ciclo fijo) |
| Pasadas | Pausa en el fondo | 0 s |

Herramientas: broca, macho de roscar o barra de mandrinar.

En MCP (`add_operation`, `edit_operation` y `list_operation_types`), `top_z` es el plano R de los ciclos de taladrado: la altura a la que termina el movimiento rápido y empieza el movimiento de avance, no la boca del agujero. Una operación de taladrado nueva fija por defecto `top_z` en 2 mm por encima de la parte superior del modelo, para que la herramienta se aproxime sin tocar la cara y el macho de roscar tenga recorrido de entrada. Si sitúa el plano R en la parte superior de un agujero, CamCraft genera igualmente la operación de mecanizado y le aplica el postprocesado, y añade una nota (`R plane on hole top:`) para advertir de que no hay separación de aproximación ni recorrido de entrada para el macho de roscar.

Auto mide la profundidad de cada agujero desde su boca, no desde el plano R. El recorrido en vacío entre el plano R y el agujero no cuenta. Una broca usa el ciclo de taladrado (`G81`) hasta un diámetro de material, el picoteo con rotura de viruta (`G73`) hasta cuatro diámetros y, a partir de ahí, el picoteo en el que se retira la herramienta por completo (`G83`). Elija **Deep peck (full retract)** para obtener `G83` en cualquier agujero, por ejemplo en un material pastoso que apelmaza la viruta.

Elija **Tap (rigid, chip break)** (`chip_break_tap` en MCP) para un macho de roscar que deba romper la viruta en un agujero profundo o en un material que forma viruta larga. El macho de roscar corta una **Peck depth**, retrocede para romper la viruta saliendo de la rosca y sigue con el corte. Esto solo es seguro en un control numérico que mantenga sincronizados el husillo y el avance mientras el macho de roscar retrocede. Por eso nunca es automático y necesita que se introduzca una profundidad de picoteo: Auto se rechaza y el mensaje lo nombra. Solo el postprocesado Fanuc lo escribe, como `Q` en `G84` después de `M29 S`, y solo con su opción **Rigid tap M29 before G84** activada. Todos los demás postprocesados rechazan la operación de mecanizado, la nombran en el mensaje y no escriben ningún archivo. El control numérico decide hasta dónde llega cada retroceso (una distancia corta o el plano R; parámetro 5200 bit 5 de Fanuc). La trayectoria de la herramienta y la simulación muestran cada retroceso hasta el plano R, que es el más largo de los dos.

El taladrado rechaza una altura de salto, un fondo, un picoteo o un fondo calculado que no sean finitos, y nombra el valor en el mensaje, antes de planificar los picoteos. Un Cross Drill también comprueba cada movimiento rápido que entra en el avance respecto al radio de la pieza en bruto, y rechaza un movimiento rápido que cruce el husillo o que sitúe el borde de la broca dentro del radio de la pieza en bruto.

Los agujeros transversales son trabajo de herramienta motorizada: necesitan un torno o un centro de torneado-fresado con torreta. En una fresadora o en una máquina de plasma, chorro de agua, láser, corte por hilo o electroerosión por penetración, **Generate** rechaza un Cross Drill y lo nombra en el mensaje ("cross holes are live-tooling work - the mounted machine is a ... with no turret" (los agujeros transversales son trabajo de herramienta motorizada; la máquina montada no tiene torreta)). **Detect holes** en una fresadora omite un agujero radial e indica dónde está y qué hacer: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (se ha omitido el agujero radial: la máquina es una fresadora sin torreta; haga el taladrado en un amarre orientado hacia el agujero).

Un taladrado transversal puede usar un modelo de fidelidad reducida cuando el error de su retícula deja una tolerancia de verificación positiva. CamCraft aumenta la distancia de separación, la entrada, el alcance y la holgura del portaherramientas requeridos para tener en cuenta ese error. También hace más estrictas las comprobaciones de la pieza y de los movimientos rápidos radiales. Si el error consume toda la tolerancia, vuelva a importar el modelo con un presupuesto de pasos mayor.

El ciclo fijo **Bore** (un mandrinado expandido: entrada en avance y salida en avance rápido) necesita una parada del husillo antes de retirar la herramienta. Heidenhain, TinyG y Carvera no pueden hacerlo, así que lo rechazan, con o sin pausa: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted" (el mandrinado necesita una parada del husillo antes de retirar la herramienta en avance rápido; este postprocesado no admite el mandrinado expandido; se rechaza y no se genera el código). El taladrado normal sigue disponible en esos postprocesados. Elija otro postprocesado u otro ciclo fijo.

La detección de agujeros mantiene separados los agujeros coaxiales que están en placas distintas. Dos orificios alineados a través de una cavidad interior cerrada (una pared más ancha que las paredes situadas a cada lado, de modo que ninguna herramienta recta llega a ella desde ninguno de los dos extremos) son dos agujeros, cada uno ciego en la cavidad, y no un solo agujero pasante escalonado que cruza en vacío.

En Taladrado, Mandrinado y Rosca, cada grupo Punto de inicio y Punto de salida tiene un botón **Pick**: un clic en un agujero escribe el centro de ese agujero. Un clic fuera de cualquier agujero no escribe nada, y la línea de estado lo indica. Una operación de taladrado que rosca con macho (**Tap (rigid)**, **Tap (floating holder)**, o Auto con un macho de roscar) rechaza un agujero que nada ha taladrado. CamCraft lee la pieza en bruto dentro del círculo menor de la rosca desde arriba hasta el punto más bajo del macho de roscar y, donde la pieza en bruto estorba, lee la pieza en bruto que dejan las operaciones de mecanizado anteriores del amarre. Un agujero que sigue cerrado se rechaza, y el mensaje lo nombra, con su posición, la altura que estorba y el diámetro menor que hay que taladrar: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (añada antes del macho de roscar una operación de taladrado con al menos el diámetro menor y más profunda que el roscado). Si no hay ningún corte anterior, o si no se puede leer un programa anterior, el agujero cuenta como no abierto. Un amarre sin pieza en bruto nunca se considera en vacío, así que allí solo el programa anterior puede abrir el agujero. Si se mueve la operación de taladrado detrás del macho de roscar, el macho queda marcado como desactualizado.

Taladrado, Mandrinado y Rosca ya no notifican un sobrecorte en cada movimiento cuando un agujero ciego tiene un fondo delgado situado sobre una abertura inferior y la herramienta cabe en el agujero. El fondo delgado ya no muestra la abertura de debajo como una pared del agujero. Una pared que se interpone dentro del agujero, como la cara plana de un agujero en forma de D, o un agujero del modelo más estrecho que el declarado, sigue reteniendo el postprocesado.

**Rechazos habituales:** "no holes to drill" (no hay agujeros para el taladrado); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (la punta encuentra acero pasada la boca, antes de la profundidad pedida; ajuste la profundidad y el tamaño al modelo); "tap leaves no thread core" (el macho de roscar no deja núcleo en la rosca); un macho de roscar en un agujero sin taladrar.

## Mandrinado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vista de una interpolación circular dentro de un agujero.](../../../operation-paths.svg#Bore)

**Para:** vaciar y dar el acabado a un agujero con una fresa de vástago más pequeña que el agujero. La estrategia **Rings** hace el corte de agujeros anchos en anillos concéntricos, nivel a nivel: en cada nivel la herramienta penetra en el centro, unos barridos radiales abren cada banda anular y el último anillo da el acabado a la pared. La estrategia **Helical** corta un abocardado o un agujero de hasta el doble del diámetro de la herramienta sin penetración axial directa (véase más abajo). Elija Mandrinado en lugar de un ciclo fijo de mandrinado de Taladrado cuando no haya una barra de mandrinar del tamaño adecuado.

**Selecciona:** agujeros, encontrados con **Detect holes**.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Profundidad de pasada (paso de la hélice en Helical) | 5 |
| Alturas | Bottom Z | el fondo propio de cada agujero |
| Pasadas | Estrategia | Rings (nivel a nivel) |
| Pasadas | Pasada de repaso (solo Helical) | desactivado |
| Pasadas | La pasada empieza en (solo Rings) | Auto |
| Pasadas | Exceso para mecanizar | 0 |
| Pasadas | Tolerancia | 0.01 |

**Pass starts at** establece la secuencia de operaciones de los anillos en cada nivel. **Auto** hace el corte desde el centro hacia fuera y termina en la pared. Un agujero no tiene pared interior, así que **Inside** da la misma secuencia de operaciones. **Outside** corta primero el anillo de la pared y después avanza hacia el centro. Cada nivel sigue empezando con la penetración en el centro.

**Rechazos habituales:** "boring needs at least one hole" (el mandrinado necesita al menos un agujero); "clearance plane below a hole entry" (plano de distancia de seguridad por debajo de la entrada de un agujero).

En un agujero ciego, la separación entre anillos usa el alcance de la herramienta de corte en el fondo, de modo que una fresa tórica no deja una cresta interior en el fondo. Los agujeros pequeños conservan un solo anillo cuando sus bandas de fondo se juntan. Un plan que necesite más de 4,096 (cuatro mil noventa y seis) anillos se rechaza antes de la generación; revise los tamaños del agujero y de la herramienta.

La página de Mandrinado tiene un grupo **Entry**: penetración directa (el valor por defecto), **Ramp** o **Helix**. Los ángulos de la rampa de aproximación y de la hélice limitan cada descenso. Una entrada en rampa o en hélice funciona incluso en un agujero solo 0.025 mm más ancho que la herramienta. Una entrada Arc se rechaza y el mensaje la nombra.

Una entrada **Ramp** de Mandrinado avanza en zigzag a lo largo del primer barrido radial. Un ángulo de entrada sin definir equivale a 3 grados. Un ángulo de enlace independiente no la hace más pronunciada. Si el barrido es demasiado corto, la trayectoria de la herramienta indica que lo sustituye por una penetración directa con el avance de penetración; las notas de entrada también mencionan el descenso de retorno a un anillo.

### Estrategia Helical

Ajuste **Strategy** en **Helical** en la pestaña Pasadas. En cada agujero, la herramienta se desplaza sobre el agujero a la altura de la distancia de seguridad y baja hasta la altura de penetración por encima del material. Después hace el corte de una hélice continua con el filo de la herramienta sobre la pared acabada, desde ahí hasta el fondo del agujero. En el fondo recorre un círculo plano completo para eliminar el escalón de la rampa. Después se separa de la pared hacia el centro y retira la herramienta. **Spring pass** añade un segundo círculo en el fondo sin profundidad adicional. La hélice de un agujero pasante continúa más allá del fondo en la medida del sobrepaso de salida.

La pestaña Heights llama **Helix pitch** a la profundidad de pasada: lo que se desciende en cada vuelta de la hélice. **Climb milling**, en la pestaña Feeds, fija el sentido (el fresado en concordancia va en sentido antihorario, G3). La hélice usa el avance de rampa de la pestaña Lead-in (movimiento de aproximación) si usted define uno; si no, el avance de corte. Cuando el límite **Engagement** de la pestaña Lead-in está activado, el avance de la hélice y el avance del primer círculo del fondo se escalan según el límite, y las notas de la trayectoria de la herramienta lo indican. La pasada de repaso mantiene el avance de corte. Los enlaces entre niveles de la pestaña Lead-in no se aplican, porque la hélice no tiene niveles.

Una sola hélice limpia el fondo únicamente cuando el filo interior de la fresa llega al centro. Con una fresa frontal plana, el agujero más grande es el doble del diámetro de la herramienta (más el doble de las creces): una fresa frontal de Ø6 hace cortes de agujeros de hasta Ø12. **Detect holes** omite un agujero más ancho y lo nombra. Use la estrategia Rings o una herramienta más grande para ese agujero.

Una fresa sin corte al centro tiene en su eje un núcleo que no corta (una cuarta parte de su diámetro, la misma regla que para una penetración). La hélice hace el corte en el eje del agujero solo cuando el círculo de la pared se mantiene al menos a esa distancia de él, de modo que el agujero más pequeño para una fresa así es su diámetro más la mitad de su diámetro (más el doble de las creces): Ø9 con una fresa frontal de Ø6. Una herramienta con corte al centro no tiene ese límite.

**Pass starts at** no se aplica a la estrategia Helical, porque con una sola hélice por agujero no hay orden de anillos que elegir para la pasada. Déjelo en **Auto**.

Ejemplo: un abocardado para M6, de Ø11 x 7 de profundidad, con una fresa frontal plana de Ø6 y un paso de hélice de 1 mm. La herramienta empieza la hélice 2 mm por encima del material (la altura de penetración predeterminada) y da nueve vueltas hasta el fondo. Después hace el corte de un círculo en el fondo.

**Helical refusals:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (el agujero es demasiado ancho para una sola hélice con esa fresa: la hélice deja un núcleo en el fondo); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (la hélice desciende con demasiada pendiente: ajuste la profundidad de pasada, es decir, el paso de la hélice, al valor indicado o a uno menor) (el valor se redondea hacia abajo, así que puede escribirlo tal como se muestra). Una hélice con una pendiente de más de 15 grados se parece mucho a una penetración. Esto ocurre en un agujero solo un poco más ancho que la herramienta. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (el agujero es demasiado pequeño para una hélice con una fresa sin corte al centro); "Pass starts at ... is not available with the Helical strategy" (el ajuste de inicio de la pasada no está disponible con la estrategia Helical).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
