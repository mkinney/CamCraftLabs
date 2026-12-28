+++
title = "Operaciones de mecanizado de torneado"
description = "Una sección por cada tipo de torneado: para qué sirve, sus ajustes principales y valores predeterminados, la herramienta que usa y los rechazos que es más probable que encuentre."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de los tipos del grupo **Turning** de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md): Refrentado, Desbaste de perfil, Acabado de perfil, Desbaste de garganta, Acabado de garganta, Tronzado, Roscado, Chaflán, Conicidad, Multipasada, Forma y Mandrinado. La cinta los muestra en un documento de torno o de torneado-fresado (herramienta motorizada). Para las pestañas en sí, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

> **Dos significados de "torneado-fresado".**
>
> - **Máquina multifunción de torneado-fresado (herramienta motorizada)**: un torno, o un centro de torneado multitarea, que además fresa con herramientas accionadas en su torreta, normalmente con un eje C y a veces un eje Y. Este es el tipo de máquina que CamCraft llama **Mill-turn**: la máquina integrada `millturn.mch` (Multitasking 5-axis) y el tipo de máquina **Mill-turning**.
> - **Torneado en una fresadora**: una fresadora usada como torno. La pieza gira en el husillo de la fresadora, las herramientas de torno se montan sobre la mesa y cada herramienta tiene su propio decalaje de origen. El modo de amarre está disponible a través de MCP, a raíz de la investigación de #2580. Permite el torneado y un Taladrado centrado, pero rechaza el fresado y el taladrado de agujeros transversales. El flujo de trabajo completo de interfaz y postprocesado todavía no está disponible.
>
> En esta guía, "torneado-fresado" significa siempre el tipo con herramienta motorizada.

Las longitudes están en mm (pulgadas en un documento en pulgadas) y los avances en mm/min (in/min). Los valores predeterminados siguientes son aquellos con los que empieza una operación de mecanizado recién creada: avance 1200, avance de penetración 300, distancia de seguridad 25 por encima de la cara superior de la pieza en bruto, Z superior de la pieza en la parte superior del modelo, la altura inferior (Z inferior de la pieza o Z del plano de tronzado) en la parte inferior del modelo y tolerancia 0.05. El Refrentado es la excepción: empieza en la parte superior de la pieza en bruto y va refrentando hacia abajo hasta la parte superior del modelo. Una operación de mecanizado a la que se le cambia el tipo conserva los números que ya tenía.

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

## Lo que comparten todos los tipos de torneado

**Puntos de inicio y de salida.** Un tipo de torneado trabaja a partir del modelo revolucionado alrededor de su eje: su límite es la propia silueta del perfil torneado, leída entre las dos alturas, y los ajustes de límite no se aplican. Todos los tipos excepto el Roscado admiten un **Start point** y un **Exit point** en la pestaña Geometry, cada uno de ellos un punto en el plano (Z, X) del torno (MCP: `picks`, donde cada selección indica su `z`, y el radio se lee respecto al eje de torneado). La primera pasada empieza en el punto de inicio y la última pasada sale por el punto de salida. Si no se indica ningún punto, la trayectoria de la herramienta es la misma que antes. El Roscado mantiene su propia regla de inicio. Un punto que no se puede usar se rechaza con un mensaje que lo nombra, con la operación de mecanizado y el punto:

- Refrentado, Desbaste de perfil, Acabado de perfil, Chaflán, Conicidad y Multipasada (los tipos con plaquita de punta): el punto debe estar en vacío, el movimiento rápido hacia él y desde él no debe cruzar la barra, y el avance entre el punto y el corte debe mantener la punta separada de la pieza. Un punto imposible se rechaza con un mensaje que lo nombra.
- Desbaste de garganta y Acabado de garganta: la regla de la cuchilla comprueba el ancho de la cuchilla, no un único círculo. Se rechazan todos estos casos: un punto dentro del radio de la barra o situado antes del extremo libre de la barra a una distancia igual a la mitad del ancho de la cuchilla, un movimiento rápido que cruza la barra, un avance cuya banda toca la pieza más las creces (de modo que un lado de la cuchilla atravesaría una pared de la garganta), un avance que no llega siguiendo la longitud de la cuchilla y un punto en una trayectoria de la herramienta de cuchilla que tiene un arco.
- El Tronzado conserva el centro del ancho del corte, los dos flancos de la cuchilla y el trozo seleccionado; la comprobación final del ancho del corte se ejecuta sobre toda la trayectoria de la herramienta. El torneado de forma conserva el perfil de la corona y el corte radial en cada valle, y un cambio en Z se hace con un recorrido en vacío en el radio seleccionado. El Mandrinado admite un radio en la aproximación o retirada radial entre la punta centrada y la pared y, en el radio donde está centrada la punta, una Z a lo largo del recorrido axial. El Mandrinado comprueba la punta, la cabeza y el mango frente a la pieza, la pieza en bruto y los cortes ya realizados, y rechaza un recorrido diagonal que no puede demostrar. La comprobación de la plaquita completa incluye los utillajes fijos y las garras giratorias, y el postprocesado la repite con la colocación actual del utillaje. Una selección puede rechazarse junto a un escalón local porque la envolvente de holgura de los tipos de exterior es conservadora.

**La herramienta.** Cada tipo comprueba su tipo de herramienta: Refrentado, Desbaste de perfil, Acabado de perfil, Chaflán, Conicidad y Multipasada usan una plaquita de torneado; Desbaste de garganta, Acabado de garganta y Tronzado, una cuchilla de ranurado; Roscado, una plaquita de roscado; Forma, una galga de forma; Mandrinado, una barra de mandrinar. Una herramienta equivocada se rechaza con un mensaje que la nombra ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). El radio de punta de la plaquita, el ancho de la cuchilla, el ancho y el ángulo de forma de la plaquita de rosca, y el ancho de banda y el radio de corona de la galga de forma se definen en la herramienta, no en la operación de mecanizado.

**El eje del husillo.** El torno programa cada diámetro respecto al eje Z global mediante el decalaje de origen. Una pieza cuyo eje está inclinado respecto al Z global, o desplazado del origen, en más de lo que el postprocesado puede escribir, se rechaza antes de la generación y de nuevo en el postprocesado: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (el eje de revolución de la pieza no es el husillo del torno: está inclinado respecto al Z global; alinee el eje de la pieza con el Z global y lleve el decalaje de origen sobre él).

**Velocidad de corte y avance por revolución.** Una plaquita de torneado, una cuchilla de ranurado, una galga de forma o una barra de mandrinar pueden indicar datos de torneado en la página de la herramienta: **Surface speed** (m/min, ft/min en un documento en pulgadas), **Feed per rev** (mm/rev) y su propio **Max rpm**. Si se indican, todos los tipos de torneado excepto el Roscado salen del postprocesado con velocidad de corte constante (G96); si no, el postprocesado emite las rpm de la herramienta (G97). El Roscado siempre funciona a rpm constantes: una pasada sincronizada las necesita. La sugerencia de la pestaña Feeds lee el diámetro de volteo de la pieza en bruto; al aplicarla, fija los avances en mm/min que salen del postprocesado como el avance por revolución de la tabla.

**El límite máximo de rpm.** Un amarre puede indicar las rpm máximas nominales de su plato de garras o de su pinza (la fila de sujeción de la pieza en la página Setups). La velocidad de corte constante se limita al menor de estos valores: el de la máquina, el de la herramienta y ese límite. Una sección a rpm constantes que lo supere se rechaza en el postprocesado, nunca se recorta en silencio: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (la operación hace girar la pieza por encima del máximo de la sujeción de la pieza del amarre; reduzca las rpm de la herramienta o indique el valor nominal real del plato de garras).

**El portaherramientas.** El cuerpo de una herramienta sujeta en el torno se comprueba en cada movimiento contra la pieza en bruto tal como está en ese instante; solo la huella de corte puede tocar el material.

**No en el husillo de la pieza.** Un postprocesado de torno hace girar la pieza para los tipos de torneado y para un taladrado en el eje del husillo. Una operación de mecanizado de fresado enviada a un postprocesado de torno se rechaza ("a <kind> operation would be posted on the work spindle
- ..."), salvo que su trayectoria de la herramienta indique un ángulo C: eso es trabajo con herramienta motorizada, con la herramienta girando y la pieza sujeta en C.

## Refrentado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vista lateral de pasadas radiales de refrentado en el extremo de una barra en rotación.](../../../operation-paths.svg#Facing)

**Para:** el refrentado del extremo de la barra, escuadrándolo respecto al eje, avanzando paso a paso desde la parte superior de la pieza hasta el plano de refrentado. Elíjalo para limpiar el extremo antes del perfilado; un tipo de perfil tornea a lo largo de la barra, no a través de su extremo.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z del plano de refrentado | 25 por encima de la parte superior de la pieza en bruto / parte superior de la pieza en bruto / parte superior del modelo |
| Alturas | Profundidad de pasada (avance en profundidad axial por nivel) | 0.5 |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

La profundidad de pasada debe ser menor que el doble del radio de punta de la plaquita; de lo contrario, quedaría la cresta entre niveles.

**Rechazos habituales:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (la profundidad de pasada supera el alcance de la punta; redúzcala); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (el refrentado es un arco, no una línea; ese radio de punta es un punto matemático, y un punto no puede hacer un refrentado); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (no hay nada que refrentar: el plano de refrentado está a la altura de la parte superior de la pieza y de su pieza en bruto, o por encima); "the facing ladder would run ... stations - the stepdown is far too fine ..." (la escalera de refrentado tendría demasiadas estaciones; la profundidad de pasada es demasiado pequeña).

## Desbaste de perfil

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vista lateral de pasadas sucesivas de desbaste por fuera de un perfil torneado.](../../../operation-paths.svg#ProfileRough)

**Para:** el desbaste del perfil exterior bajando por una escalera de niveles radiales, dejando una capa para una pasada de acabado. Elíjalo antes de Acabado de perfil; elija Multipasada para hacer el desbaste y el acabado en una sola operación de mecanizado.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Alturas | Profundidad de pasada (capa radial por nivel) | 0.5 |
| Alturas | Exceso para mecanizar | 0.25 |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

La herramienta penetra en un extremo de la ventana y sale deslizándose por el otro.

Desbaste de perfil acepta una pieza de revolución con un cono y resaltes escuadrados. Una generación que rechazaba un modelo así porque sus normales no compartían ningún eje de rotación ahora vuelve a ajustar el punto común de las normales de las facetas dentro de la tolerancia de distancia habitual, y usa el nuevo ajuste solo cuando todos los contactos originales se mantienen dentro de esa tolerancia. Las comprobaciones de orientación y de rechazo conservan sus límites, y una pieza con una protuberancia grande fuera del eje se sigue rechazando con un mensaje que la nombra.

**Rechazos habituales:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (la profundidad de pasada supera el alcance de la punta: una bola de ese radio solo despeja una capa de cierto espesor; reduzca la profundidad de pasada); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (ese exceso para mecanizar es material que hay que quitar; el perfil en sí corresponde a la pasada de acabado); "nothing to turn - the height window holds no length of the bar" (no hay nada que tornear: la ventana de altura no contiene ningún tramo de la barra); "the roughing ladder holds no rung" (la escalera de desbaste no contiene ningún nivel); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (la escalera de desbaste tendría demasiados niveles radiales; revise la profundidad de pasada).

## Acabado de perfil

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vista lateral de una pasada de acabado a lo largo de un perfil torneado.](../../../operation-paths.svg#ProfileFinish)

**Para:** un recorrido de la punta de la plaquita a lo largo del perfil acabado. Elíjalo después de Desbaste de perfil (o después de una pieza en bruto que ya esté cerca de la medida).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

No hay profundidad de pasada: el patrón es un solo recorrido.

**Rechazos habituales:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (el perfilado es un arco, no una línea; ese radio de punta es un punto matemático, y un punto no puede recorrer un perfil); "nothing to turn - the height window holds no length of the bar" (no hay nada que tornear: la ventana de altura no contiene ningún tramo de la barra); "the turned profile has nothing to ride" (el perfil torneado no tiene nada que recorrer).

## Desbaste de ranura

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vista lateral de penetraciones sucesivas de la cuchilla a lo ancho de una ranura.](../../../operation-paths.svg#GrooveRough)

**Para:** abrir una ranura con una cuchilla de ranurado, penetración a penetración, dejando una capa en las paredes y en el fondo. Elíjalo en lugar de Desbaste de perfil cuando el perfil tiene una contra despulla (una ranura que una plaquita con punta no puede alcanzar); termine con Acabado de ranura.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Alturas | Profundidad de pasada | 0.5 |
| Alturas | Exceso para mecanizar | 0.25 |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance de penetración | 300 |

El ancho de la cuchilla es el ancho del corte: la ranura se corta por centros a lo ancho de la ventana.

**Rechazos habituales:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (la ventana es más estrecha que la cuchilla: una ranura no cabe donde se ha pedido); "a blade of width ... cuts no band ..." (una cuchilla de ese ancho no produce ninguna banda de corte); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (ese exceso para mecanizar es material que hay que quitar; el fondo es el fondo y no existen creces negativas); "grooving needs a positive stepdown" (el ranurado necesita una profundidad de pasada positiva); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (el barrido de centros requeriría demasiadas pasadas; la cuchilla es demasiado estrecha para la ventana).

## Acabado de ranura

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vista lateral de penetraciones de la cuchilla hasta el fondo acabado de la ranura.](../../../operation-paths.svg#GrooveFinish)

**Para:** una penetración por centro hasta el fondo de la ranura, sin dejar creces. Elíjalo después de Desbaste de ranura.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance de penetración | 300 |

**Rechazos habituales:** los rechazos de ventana y de cuchilla de Desbaste de ranura, y "nothing to groove - the height window holds no length of the bar" (no hay nada que ranurar: la ventana de altura no contiene ningún tramo de la barra).

## Tronzado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vista lateral de una trayectoria de la herramienta radial de tronzado hacia el eje del husillo.](../../../operation-paths.svg#Part)

**Para:** cortar de la barra la pieza acabada con una cuchilla de ranurado, en el plano de tronzado. La escalera baja por toda la altura de la barra y el último nivel coloca la punta en el eje. Elíjalo en último lugar.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z del plano de tronzado | 25 por encima de la parte superior de la pieza en bruto / parte inferior del modelo |
| Alturas | Profundidad de pasada (avance en profundidad radial por nivel) | 0.5 |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | La pieza es | Pieza cortada |
| Pasadas | Material sobrante posterior | 0 |
| Avances | Avance de penetración | 300 |
| Alimentador de barras | Cargar barra antes del corte / Avance de barra | desactivado / Tope del alimentador |
| Alimentador de barras | Descargar pieza después del corte / Transferir al subhusillo | desactivado / desactivado |
| Alimentador de barras | Presupuesto del palpador | Desactivado |

**The part is** selecciona cuál es la pieza acabada. **Cut-off piece** conserva la pieza cortada del extremo libre. **Chuck piece** conserva la pieza que está en el plato de garras y corta un trozo sobrante del extremo libre. Todo el ancho del corte queda en el lado del desecho respecto al plano de tronzado.

**Back stock** aleja todo el ancho del corte del plano de tronzado. La pieza conserva esa cantidad de material en la cara de su extremo para una pasada de refrentado posterior. El valor cero coloca el flanco de la cuchilla sobre el plano.

La pestaña del alimentador de barras no da forma a ninguna trayectoria de la herramienta: indica qué señales emite el programa postprocesado en torno al corte. **Transfer to sub-spindle** se rechaza en la validación del programa en una máquina que no declara un segundo husillo. Un **Probe budget** genera en el postprocesado una medición de la pieza acabada, y retiene el postprocesado cuando el material sobresale del modelo más de lo que permite ese presupuesto.

**Rechazos habituales:** "nothing to part - the parting plane stands off the end of the bar" (no hay nada que tronzar: el plano de tronzado está fuera del extremo de la barra); "nothing to part - the parting plane stands in the air past the bar's top" (no hay nada que tronzar: el plano de tronzado está en vacío, más allá de la parte superior de la barra); "parting needs a positive stepdown" (el tronzado necesita una profundidad de pasada positiva).

## Roscado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vista de pasadas helicoidales sincronizadas de roscado en una barra en rotación.](../../../operation-paths.svg#Threading)

**Para:** el roscado de punta única de una rosca modelada (una sección en V de revolución) con una plaquita de roscar, en pasadas de profundidad creciente. Todas las pasadas van hacia el plato de garras.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Paso | 2 |
| Pasadas | Profundidad | 1.08 |
| Pasadas | Avance en profundidad | 0.4 |
| Pasadas | Sentido | A derechas |
| Avances | Avance / Avance de penetración | 1200 / 300 |

El ángulo de la V viene de la herramienta (su ángulo de forma), no de la operación de mecanizado. El postprocesado de una rosca a derechas usa M03; el de una rosca a izquierdas usa M04, con la plaquita montada para rotación inversa. El postprocesado del roscado usa rpm constantes (G97).

**Repeat each depth**, desactivada de forma predeterminada en Passes, repite cada pasada de desbaste con la misma profundidad, flanco y fase de la hélice. No repite las pasadas de acabado ni las pasadas de repaso en la raíz. La salida G32/G33 incluye esas pasadas repetidas; los ciclos fijos G76 de Fanuc y Tormach PathPilot rechazan la opción porque sus ciclos fijos hacen cada profundidad de desbaste con un solo corte.

Con la opción de postprocesado **G76** de Fanuc, el exceso para mecanizar de acabado y el número de pasadas de repaso describen las pasadas verificadas. La rosca métrica predeterminada escribe ahora `R0.4`, en lugar de `R0`, para evitar una pasada adicional a profundidad completa. G32 sigue siendo la salida predeterminada. G76 rechaza el avance en profundidad alternado, una rosca de una sola pasada o un ángulo de flanco duplicado distinto de 0, 29, 30, 55, 60 u 80 grados. También rechaza una secuencia de palabras redondeadas que no pueda coincidir con el número de pasadas verificado. Estas son comprobaciones de software; el comportamiento de G76 en flanco de Fanuc todavía necesita una prueba en el control numérico. Lea el programa y confirme el ciclo fijo del control numérico antes de mecanizar.

El núcleo de roscado rechaza un paso, una profundidad o un avance en profundidad que no sea finito y positivo, y un avance o un avance de penetración que no sea finito, y los nombra en el mensaje. No escribe movimientos para ellos.

**Rechazos habituales:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nada que roscar: en la ventana no hay ningún valle ... por debajo de la superficie de la barra: el roscado corta una rosca MODELADA ...); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (una plaquita de ... de ancho no se ajusta a un paso de ...: la V es más ancha que la garganta que se le pidió cortar ...); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (una rosca de ... de profundidad en una barra con radio de cresta ... sobrepasa el eje ...); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (una rosca de ... de profundidad dentro de su propia tolerancia ... no tiene un valle que se distinga de su cresta: haga la rosca más profunda o reduzca la tolerancia); "the bar's axis stands ... degrees off the spindle ..." (el eje de la barra está desviado ... grados respecto al husillo ...); "the thread would run more than ... turns ..." (la rosca tendría más de ... vueltas ...); "threading needs a positive pitch" (el roscado necesita un paso positivo) (o bien depth o infeed, es decir, profundidad o avance en profundidad).

## Chaflán

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vista lateral de una pasada de torneado a lo largo de un chaflán modelado.](../../../operation-paths.svg#Chamfering)

**Para:** recorrer un chaflán que el modelo ya tiene, con un ángulo indicado, con una plaquita de torneado. Elíjalo en lugar de Profile Finish para cortar por sí solo un cono modelado, dentro de una ventana estrecha.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Ángulo desde el cilindro | 45° |
| Avances | Avance / Avance de penetración | 1200 / 300 |

**Rechazos habituales:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (el modelo no es un chaflán de ... grados en esta ventana: su superficie se aparta ... del cono definido en la posición ... ; modele la cara o estreche la ventana hasta ella); "a chamfer of ... degrees is a face - facing is its own kind" (un chaflán de ... grados es una cara: el refrentado es un tipo aparte); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (un chaflán de ... grados es un cilindro: este tipo solo admite un cono ...).

## Conicidad

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vista lateral de una pasada de torneado a lo largo de una conicidad modelada.](../../../operation-paths.svg#TaperTurning)

**Para:** recorrer una conicidad modelada entre dos diámetros indicados con una plaquita de torneado.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Diámetro inferior / Diámetro superior | 20 / 16 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

Los diámetros son una promesa que el modelo debe cumplir dentro de la tolerancia.

**Rechazos habituales:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (el modelo no es el cono definido: su superficie se aparta ... de la línea de la conicidad en la posición ... ; desbaste la barra cerca de él o incorpore el perfil del cono al modelo); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (un diámetro de ... no es una medida: los extremos de la conicidad están sobre el eje o ...); "a taper that stands on the axis at both ends is a line, not a part ..." (una conicidad que está sobre el eje en ambos extremos es una línea, no una pieza ...).

## Multipasada

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vista lateral de pasadas de desbaste y de acabado a lo largo de un perfil torneado.](../../../operation-paths.svg#MultiPassTurning)

**Para:** el desbaste y el acabado del perfil exterior en una sola operación de mecanizado: la escalera de Profile Rough y, después, pasadas de acabado que se reparten las creces. Elíjala en lugar de la pareja formada por Profile Rough y Profile Finish cuando una sola herramienta hace ambas cosas.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Pasadas | Profundidad de pasada | 0.5 |
| Pasadas | Exceso para mecanizar | 0.25 |
| Pasadas | Pasadas de acabado | 3 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

**Rechazos habituales:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (un torneado multipasada sin ninguna pasada de acabado deja sin cortar el material de la pieza en bruto: el perfil corresponde al acabado); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (... pasadas de acabado son una secuencia de pulido, no un programa de torneado: este tipo limita las escaleras a sesenta y cuatro); los rechazos de Profile Rough relativos a la profundidad de pasada y a las creces.

## Forma

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vista lateral de una herramienta de forma que penetra en una garganta curva.](../../../operation-paths.svg#FormTurning)

**Para:** hundir una forma modelada (una garganta de revolución con el fondo curvo) con una herramienta de forma cuya corona rectificada coincide con ella. Elíjala en lugar de Groove Rough cuando el fondo es un arco que la herramienta de forma tiene.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

No hay ninguna profundidad que ajustar: la indica el modelo, y la corona viene de la herramienta.

**Rechazos habituales:** "nothing to form - no surface stands ... down from the bar in this window ..." (nada que conformar: en esta ventana no hay ninguna superficie ... por debajo de la barra ...); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (una corona de radio ... no es un arco: un fondo plano corresponde a una cuchilla ancha ...); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (una banda de ... de ancho está rectificada más allá del alcance de su propia corona de ... rectifique más estrecho o haga la corona menos profunda); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (la ventana contiene ... superficies de forma, más de las que este núcleo programa en una sola operación de mecanizado; divida la ventana); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (la corona que se ajusta al valle en la posición ... queda sobre el eje o lo atraviesa de forma pasante: eso es un agujero, y los agujeros son trabajo de mandrinado).

## Mandrinado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vista lateral de una barra de mandrinar que sigue la pared de un agujero existente.](../../../operation-paths.svg#BoringTurning)

**Para:** el torneado de la pared interior de un agujero que la pieza ya tiene, con una barra de mandrinar que recorre la pared con su punta. Elíjalo para un diámetro interior que el modelo tiene; donde el modelo es sólido en el eje, lo rechaza, ya que el mandrinado no sirve para taladrar.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Z de distancia de seguridad / Z superior de la pieza / Z inferior de la pieza | 25 por encima de la parte superior de la pieza en bruto / parte superior del modelo / parte inferior del modelo |
| Pasadas | Tolerancia | 0.05 |
| Avances | Avance / Avance de penetración | 1200 / 300 |

La medida que mantiene el mandrinado viene del radio de punta de la barra, definido en la herramienta.

**Rechazos habituales:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nada que mandrinar: en la ventana no hay ningún hueco de agujero abierto: en la posición ... el eje es metal sólido, y taladrar no es cometido de esta operación); "the window's bottom stands within the nose's reach of the hole's floor ..." (la parte inferior de la ventana está al alcance de la punta desde el fondo del agujero ...); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (la parte superior de la ventana está al alcance de la punta desde un techo ... baje la Z superior a un valor igual o inferior a ...); "nothing to bore - the window holds no wall off the axis" (nada que mandrinar: la ventana no contiene ninguna pared separada del eje).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
