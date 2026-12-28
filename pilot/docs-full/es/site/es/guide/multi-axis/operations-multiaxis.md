+++
title = "Operaciones de mecanizado multieje"
description = "Una sección por cada tipo multieje: para qué sirve, sus ajustes principales y valores por defecto, qué selecciona, las comprobaciones de alcance y de colisión, y los rechazos que es más probable que encuentre."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de los tipos del grupo **Multi-axis** de la cinta [operaciones de mecanizado](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough y Multi-Axis Deburr. Para las pestañas en sí y lo que selecciona un clic, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (pulgadas en un documento en pulgadas), los avances en mm/min (in/min) y los ángulos en grados. Los valores por defecto siguientes son aquellos con los que empieza una operación de mecanizado recién creada: avance 1200, avance de penetración 300, fresado en concordancia activado, distancia de seguridad 25 por encima de la cara superior de la pieza en bruto, parte superior en la parte superior del modelo, parte inferior en la parte inferior del modelo, profundidad de pasada 5, paso lateral 3 y tolerancia 0.05. Una operación de mecanizado cuyo tipo se ha cambiado conserva los números que ya tenía; al cambiar el tipo desde una operación de mecanizado indexada (3+2), se descarta su inclinación.

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

## Lo que comparten todos los tipos multieje

**La herramienta.** Los tipos de acabado y desbaste siguientes usan como herramienta una fresa esférica. Rotary Parallel, Rotary Flow y Rotary Guided admiten también una fresa frontal plana o una herramienta tórica, pero un programa con una de estas todavía no puede pasar por el postprocesado (consulte [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) y [Rotary Guided](#rotary-guided)). Multi-Axis Deburr usa en su lugar una fresa de avellanar (para chaflanes). Una herramienta incorrecta se rechaza con un mensaje que la nombra.

**La orientación: ángulo de adelanto, inclinación lateral e inclinación máxima.** Cada tipo tiene los mismos tres ángulos en su pestaña Pasadas. Los valores por defecto son 0 / 0 / 90, excepto en Multi-Axis Deburr, cuya inclinación máxima empieza en 30 grados:

| Ajuste | Qué hace |
|---|---|
| Ángulo de adelanto de la herramienta | con signo, a lo largo del avance: un ángulo de adelanto positivo inclina la herramienta hacia delante, en el sentido del avance, respecto a la normal de la superficie (respecto a la dirección radial en los tipos de mesa giratoria). Un ángulo de adelanto negativo la inclina hacia atrás, quedando rezagada respecto al corte: es lo que los mecanizadores llaman ángulo de retraso |
| Ángulo de inclinación lateral | transversal al avance: un valor positivo inclina el extremo del husillo hacia la derecha de la dirección de avance, visto desde el husillo; un valor negativo lo inclina hacia la izquierda |
| Inclinación máxima | el cono en el que el husillo puede abrirse respecto a la normal; donde la superficie exige más, la inclinación se pliega sobre el borde del cono |

El archivo de proyecto y MCP conservan el nombre almacenado `lag_deg` para la inclinación lateral, de modo que los proyectos y scripts antiguos mantienen sus valores. Multi-Axis Deburr es diferente: su ángulo de adelanto y su **Tool lag angle** inclinan ambos a lo largo del recorrido, y la herramienta se inclina al avanzar según el ángulo de adelanto menos el de retraso ([Multi-Axis Deburr](#multi-axis-deburr)).

El centro de la esfera no se mueve cuando la herramienta se inclina: la orientación decide hacia dónde apunta el husillo, no dónde cae el corte. Los tipos con herramienta esférica verifican sus cortes contra el modelo como una esfera barrida, dentro de la tolerancia del tipo. Multi-Axis Deburr comprueba en cambio su cono, su mango y su portaherramientas.

**Notas del plan base.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf y Multi-Axis Rough planifican primero los puntos de corte y después orientan la herramienta sobre ellos. La trayectoria de la herramienta ya orientada conserva las notas de ese plan, primero y en orden, de modo que una nota como una muestra rechazada o un flanco empinado sin cortar aparece en la línea de estado y en la operación de mecanizado, y no se pierde al orientar la herramienta.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour y Multi-Axis Rough; desactivado por defecto). Donde el mango de la herramienta orientada tocaría la pieza, el husillo se inclina hasta el ángulo libre más cercano dentro del cono de inclinación máxima; las posiciones no se mueven nunca. Donde ningún ángulo del cono queda libre, la generación se detiene: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Con la opción desactivada, un mango que toca la pieza se sigue detectando mediante la verificación en el control de paso al postprocesado.

**Los giros de orientación se hacen en vacío.** Un cambio de orientación de más de 30 grados entre movimientos por debajo del plano de la distancia de seguridad se rechaza ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); en su lugar, los enlaces retiran la herramienta, giran y vuelven a penetrar.

**La máquina debe alcanzar la orientación.** Un movimiento inclinado necesita una máquina con ejes giratorios basculantes. La comprobación de máquina rechaza, con un mensaje que lo nombra, cada movimiento que la máquina montada no puede realizar: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Una máquina cuyo único eje giratorio gira alrededor de X (una mesa de 4.º eje) se evalúa a través de ese único eje: "<machine>'s only rotary, A about X, cannot reach that pose". La máquina integrada **Tilt-head 5-axis** puede realizar las orientaciones; el VMC simple no puede, así que haga el postprocesado del trabajo multieje con una máquina que declare sus ejes giratorios.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vista de pasadas a nivel constante con el eje de la herramienta inclinado.](../../../operation-paths.svg#Contour5D)

**Para:** el acabado de paredes empinadas con anillos a nivel constante, con la herramienta inclinada apartándose de la pared. Elíjalo en lugar del nivel constante de 3D Finish cuando el portaherramientas o el mango rozarían una pared profunda con una orientación vertical.

**Selecciones:** ninguna; rodea con anillos todo el modelo.

Solo recorre el exterior del modelo. Donde su banda Z encuentra una pared interior abierta por arriba (una ventana pasante, un agujero o una cajera), dejaría esa pared sin cortar, así que rechaza el nivel con un mensaje que lo nombra e indica la Z y las X Y de la abertura: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Saque la banda (Top Z y Bottom Z) de la abertura, o mecanice la pared interior con un 2D Contour o un 2D Pocket. Una abertura en la que la herramienta no puede entrar por arriba (una cajera abierta solo por abajo) no se rechaza.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Distancia de seguridad Z / Z superior / Z inferior | La superior es el plano del primer anillo; la inferior, el del último nivel |
| Alturas | Salto por debajo de la distancia de seguridad (Z para retirar la herramienta) | desactivado |
| Pasadas | Ángulo de adelanto / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisiones del mango | desactivado |
| Pasadas | Altura de cresta | 0.05: los niveles descienden 2 x sqrt(radio de la herramienta x altura de cresta) |
| Avances | Avance / Avance de penetración / Fresado en concordancia | 1200 / 300 / activado |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vista de pasadas paralelas sobre una superficie con el eje de la herramienta inclinado.](../../../operation-paths.svg#Parallel5D)

**Para:** el acabado en barrido de zonas abiertas, de poca a moderada pendiente, con una herramienta inclinada. Elíjalo en lugar del paralelo de 3D Finish cuando un ángulo de adelanto mantiene la esfera fuera de su centro muerto en zonas casi planas.

**Selecciones:** ninguna; cubre todo el modelo.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Pasadas | Paso lateral | Auto: a partir de la altura de cresta y la herramienta según la ley de la cresta, multiplicado por el coseno de la pendiente |
| Pasadas | Ángulo de adelanto / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisiones del mango | desactivado |
| Pasadas | Altura de cresta | 0.05 |
| Avances | Avance / Avance de penetración / Fresado en concordancia | 1200 / 300 / activado |

Un paso lateral indicado es la separación en terreno plano; en una pendiente sigue el coseno del terreno.

El Paralelo de 5 ejes admite un punto de inicio y un punto de salida. El corte empieza en la esquina de la trama más cercana al punto de inicio. La última pasada termina en la esquina más cercana al punto de salida. Si se selecciona un punto que no tiene ninguna esquina cerca, se rechaza y el mensaje lo nombra.

## Flujo de 5 ejes

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vista de pasadas sobre una superficie curva que siguen la dirección de la superficie.](../../../operation-paths.svg#Flow5D)

**Para:** las líneas del Paralelo de 5 ejes, pero siguiendo la dirección de menor curvatura de la propia superficie en lugar de una trama recta. Elíjalo en zonas de transiciones suaves y curvas amplias donde las líneas rectas cruzan el flujo; las zonas planas se cortan con pasadas rectas. Los ajustes y los valores predeterminados son los del Paralelo de 5 ejes; la dirección se lee del modelo, no se define.

## Contorneado multieje

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vista de una herramienta inclinada que sigue una cadena espacial seleccionada.](../../../operation-paths.svg#MultiAxisContour)

**Para:** recorrer con la bola las aristas seleccionadas del modelo, estén donde estén, con una herramienta inclinada: un chaflán o un trazado a lo largo de una arista 3D. Elíjalo en lugar del Trazado 2D cuando la arista no esté en un solo plano.

**Selecciones:** una o más cadenas de aristas en la pestaña Geometry. Una operación nueva no produce ningún corte hasta que se seleccionan cadenas: "multi-axis contour needs at least one picked edge chain of two distinct points" (el contorneado multieje necesita al menos una cadena de aristas seleccionada con dos puntos distintos).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Distancia de seguridad Z / Z superior / Z inferior | la ventana de mecanizado; una cadena que quede fuera de ella se rechaza, nunca se recorta |
| Pasadas | Ángulo de adelanto / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisiones del mango | desactivado |
| Pasadas | Tolerancia | 0.05 (solo el margen de la verificación; no genera nada) |
| Avances | Avance / Avance de penetración / Fresado en concordancia | 1200 / 300 / activado |

**Rechazos frecuentes:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (el contorneado multieje necesita una fresa esférica como herramienta, y la indicada es de otro tipo); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (la cadena seleccionada está fuera de la ventana: amplíe el límite superior o inferior en Z de la pieza o vuelva a seleccionar); "multi-axis contour found no model to ride" (el contorneado multieje no encontró ningún modelo que recorrer).

## Swarf

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vista de pasadas a lo largo de un flanco reglado con una herramienta inclinada.](../../../operation-paths.svg#Swarf)

**Para:** el acabado de flancos reglados (superficies rectas en una dirección, como una pared con conicidad) con pasadas a lo largo de las generatrices. Elíjalo en paredes regladas; las zonas de doble curvatura son trabajo para el Paralelo de 5 ejes.

**Selecciones:** ninguna; las generatrices se leen del modelo.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Distancia de seguridad Z / Z superior / Z inferior | Top es el plano de la primera línea, Bottom el de la última |
| Pasadas | Paso lateral | Auto: según la ley de crestas, en sentido transversal a las generatrices |
| Pasadas | Ángulo de adelanto / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Altura de cresta | 0.05 |
| Avances | Avance / Avance de penetración / Fresado en concordancia | 1200 / 300 / activado |

![Ejemplo no seguro de swarf de cinco ejes en CamCraft con trayectorias de la herramienta en colisión, marcadas en rojo, a lo largo de un álabe cilíndrico](../../../images/guide/op-multiaxis-swarf.png)

**Ejemplo no seguro: no haga el postprocesado ni lo mecanice.** En `examples/guide-multiaxis.camproj`, `Swarf1` tiene **1197 advertencias de golpe del mango** (el mango o el portaherramientas invade el material), **19 advertencias de golpe en el barrido** (el conjunto de herramienta invade el material durante un cambio de orientación), **9 advertencias de avance rápido en el bruto** (los movimientos rápidos entran en el material restante) y **6 advertencias de avance rápido en la pieza** (la herramienta toca la pieza en un movimiento rápido). Las trayectorias de la herramienta en rojo muestran este estado no seguro; esta no es una receta de swarf verificada. El postprocesado rechaza el proyecto y nombra estas colisiones. Ese rechazo es correcto. Antes de usar este amarre, elimine en desbaste el material en bruto que interfiere y seleccione un conjunto de herramienta con alcance suficiente para librar la pieza. Corrija el ángulo de avance o la inclinación lateral, o divida y reoriente las pasadas donde el conjunto no pueda librar el flanco. Ajuste las alturas de distancia de seguridad y las alturas para retirar la herramienta de modo que los movimientos rápidos y los cambios de orientación se produzcan sin tocar el material en bruto restante, la pieza ni los utillajes. Vuelva a generar la trayectoria de la herramienta y verifique que la operación de mecanizado corregida no tenga advertencias de golpe del mango, de avance rápido en el bruto, de golpe en el barrido ni de penetración excesiva antes del postprocesado o del mecanizado. Un programa con orientación de herramienta que la simulación del material en bruto indica como "not judged" (no evaluado) no ha superado una comprobación de seguridad; consulte [Comprobaciones](@/guide/multi-axis/checks.md).

**Rechazos frecuentes:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (swarf no encontró generatrices que seguir: esta superficie se curva aproximadamente igual en todas las direcciones; las zonas de doble curvatura son trabajo para el paralelo de cinco ejes o para Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (las generatrices de este modelo van a lo largo de Z, con paredes verticales: sus flancos corresponden a los anillos a nivel constante, que son trabajo para el contorneado de cinco ejes); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (las generatrices giran a lo largo de la zona y ninguna dirección única de pasada recta las sigue; divida las caras regladas o haga el acabado con el paralelo de cinco ejes); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (la retícula es demasiado gruesa y no se detectan las generatrices en ninguna parte: afínela o haga el acabado con el paralelo de cinco ejes).

Cada subida de salida bajo una herramienta tumbada se comprueba con una distancia exacta del barrido de la herramienta. Un movimiento rápido para retirar la herramienta que no puede subir en vertical sale primero siguiendo la normal de contacto.

## Swarf avanzado

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vista de pasadas sucesivas, de gruesas a finas, a lo largo de un flanco reglado.](../../../operation-paths.svg#AdvancedSwarf)

**Para:** ejecutar Swarf de grueso a fino. Cada pasada de desbaste multiplica por cuatro la altura de cresta admitida y duplica la separación; la última pasada corta hasta la altura de cresta indicada. Elíjalo en lugar de Swarf cuando una sola pasada arrancaría demasiado de una vez.

Los mismos ajustes que Swarf, más **Pass count** en la pestaña Passes: 2 en una operación de mecanizado nueva, de 1 a 4 (el panel limita el valor a ese intervalo). Los mismos rechazos que Swarf.

## Contorneado con mesa giratoria

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vista de pasadas en anillo alrededor del eje de rotación ajustado.](../../../operation-paths.svg#RotaryContour)

**Para:** el acabado de una pieza de trabajo torneada en anillos alrededor de su eje, con la herramienta orientada respecto a la dirección radial. El eje sigue el **Rotation axis** de la operación de mecanizado; si no, la máquina montada; si no, un ajuste al modelo. Elíjalo para una pieza apoyada de pie sobre su eje; una barra tumbada es trabajo para el Paralelo con mesa giratoria. Los iconos de la barra de herramientas de Contorneado con mesa giratoria y de Paralelo con mesa giratoria muestran esta diferencia: un eje de pieza Z vertical y un eje de pieza X horizontal.

**Selecciones:** ninguna.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Distancia de seguridad Z / Z superior / Z inferior | se asigna a estaciones a lo largo del eje ajustado: Top donde empieza el recorrido, Bottom donde termina |
| Alturas | Radio de distancia de seguridad | desactivado; mientras está activado, el radio determina los movimientos de avance rápido y los enlaces, y Clearance Z (la distancia de seguridad en Z) conserva una nota. Mantenga Clearance Z por encima de la pieza: un valor inferior puede cambiar el programa. Top Z y Bottom Z se mantienen: son estaciones a lo largo del eje |
| Pasadas | Ángulo de adelanto / inclinación lateral / inclinación máxima | 0 / 0 / 90, respecto a la dirección radial |
| Pasadas | Altura de cresta | 0.05: las estaciones descienden según la ley de crestas |
| Movimiento de aproximación / salida de la herramienta | Lead in/out / Lead arc radius (radio del arco del movimiento de aproximación y de salida) | Ninguno: una profundización radial de entrada y una elevación radial de salida (Tangential parte de un radio de 2 mm) |
| Avances | Avance / Avance de penetración / Fresado en concordancia | 1200 / 300 / activado |

**Lead in / Lead out (movimiento de aproximación y salida de la herramienta).** Con **Lead in/out** en **Tangential**, cada pasada (cada anillo en Rotary Contour) en la que se entra con una profundización radial llega a la pieza siguiendo un semicírculo del **Lead arc radius**, tangente a la pasada en su inicio. Cada pasada que se abandona con una elevación radial sale siguiendo el semicírculo simétrico. El círculo está en el plano de la pasada y de la radial, de modo que la profundización se detiene a dos radios de la pieza. La herramienta mantiene una sola orientación durante el movimiento de aproximación o de salida, así que el eje giratorio no gira. Cada movimiento de aproximación o de salida se comprueba contra la pieza con la misma comprobación de holgura de la bola que las pasadas, y debe quedar por debajo del radio de retirar la herramienta. Con un **Stock to leave** en Rotary Parallel, la comprobación lee la bola, el mango y el portaherramientas aumentados en ese valor, de modo que el movimiento de aproximación o de salida respeta también el exceso para mecanizar. Con elementos **Do not touch** en Rotary Parallel, cada movimiento de aproximación o de salida debe respetar además la distancia de seguridad de estos. Con una herramienta sin corte en el centro, no se escribe un movimiento de aproximación que profundizaría en la pieza en bruto. Un movimiento de aproximación o de salida que no supera una comprobación se omite: esa pasada conserva su profundización o su elevación, y una nota indica la pasada y el motivo. Las notas cuentan también los movimientos de aproximación y de salida escritos. Un enlace que no es radial no recibe ninguno, por ejemplo los enlaces axiales de una pieza en vertical sin alturas radiales. Un radio que no sea un número mayor que 0 se rechaza, y el mensaje lo nombra. En Rotary Parallel, un movimiento de aproximación Tangential también se rechaza, y el mensaje lo nombra, con una fresa frontal plana o una herramienta tórica ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"; todavía no está verificado para una herramienta plana o tórica), y junto con un **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"; el arco está verificado contra la pieza, no contra la pieza en bruto que dejan los niveles): desactive el movimiento de aproximación para los niveles de desbaste o deje vacía la profundidad de pasada. **None** es el programa sin movimientos de aproximación ni de salida, sin cambios.

**Eje de rotación resuelto.** En la pestaña **Passes**, Contorneado con mesa giratoria, Paralelo con mesa giratoria, Desfase con mesa giratoria, Flujo con mesa giratoria y Guiado con mesa giratoria muestran **Resolved rotation axis** con su origen (**Stated by operation**, **Stated by machine** o **Fitted from model**), el **Axis point (setup frame)** y la **Axis direction**. Las filas leen el borrador actual y usan el mismo mecanismo de resolución que la generación. Indican **Unavailable** cuando ese mecanismo no puede dar una línea.

**Rechazos frecuentes:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (las normales del modelo no comparten ningún eje de rotación; una pieza de trabajo torneada es trabajo para mesa giratoria; haga el acabado de una forma libre con las operaciones de cinco ejes); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (cualquier eje se ajusta igual de bien a este modelo, porque se curva igual en todas direcciones; las zonas abombadas son trabajo para el contorneado o el paralelo de cinco ejes); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (el eje de la pieza está tumbado sobre la mesa; el acabado de una barra tumbada se hace con pasadas a lo largo de ella: paralelo con mesa giratoria).

**Una pieza que no es un cuerpo de revolución.** Sobre una línea de giro indicada (el eje propio de la operación de mecanizado o el de la máquina), Contorneado con mesa giratoria hace el acabado con anillos de una pieza ovalada, lobulada o con planos. En cada estación axial, la bola da una vuelta a la pieza, bajada sobre ella según la dirección radial, y la comprobación del barrido de la bola valida cada movimiento. Un anillo se detiene donde la bola en posición radial no puede hacer el acabado: una cara en el ecuador de la bola, una zona más estrecha que la bola, o el mango o el portaherramientas indicados a menos de 0.5 mm de la pieza. Una nota nombra cada tipo de parada con sus estaciones axiales y el material en bruto que queda allí. La verificación no informa de una pasada que falta, así que haga el acabado de ese material en bruto con otra operación de mecanizado. En una pieza de este tipo, el ángulo de avance, la inclinación lateral, una banda radial, las caras seleccionadas y los elementos Do not touch se rechazan y el mensaje los nombra. Cada anillo cerrado gira A una vuelta completa en el mismo sentido, de modo que A va acumulando vueltas, anillo tras anillo, y la siguiente operación de mecanizado las deshace. Esto cuesta tiempo de ciclo: con una velocidad de A de 360 grados por minuto, cada anillo tarda al menos un minuto. La nota del programa indica las vueltas.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cilindros de altura de las operaciones con mesa giratoria

Una altura que es un radio en torno al eje de rotación se muestra en la vista 3D como un cilindro transparente alrededor de ese eje. Tiene el color de su altura (distancia de seguridad, altura para retirar la herramienta, superior, inferior), un círculo en cada extremo, líneas a lo largo de su longitud, un relleno tenue y una etiqueta con el nombre. Empieza un poco antes de la pieza en bruto y termina un poco después. Sin pieza en bruto, abarca el modelo.

- En Contorneado con mesa giratoria, Paralelo con mesa giratoria y Desfase con mesa giratoria, el cilindro está donde va la **punta de la herramienta**. Una altura sin radio es una Z y se muestra como un plano. Mientras **Clearance radius** está activado, los movimientos rápidos usan ese radio y no el valor Clearance Z (distancia de seguridad en Z) que aparece encima en la página.
- En Paralelo con mesa giratoria con **Stock to leave**, los movimientos rápidos y los enlaces quedan más afuera que el cilindro en la medida de las creces. Por ejemplo, con 0.5 mm por dejar, un cilindro de distancia de seguridad a 16.2 mm tiene sus movimientos rápidos a 16.7 mm.
- En Flujo con mesa giratoria y Guiado con mesa giratoria, el cilindro está donde va el **centro de la bola**. La etiqueta con el nombre y la leyenda de alturas dicen "(ball center)".
- En Contorneado con mesa giratoria y Paralelo con mesa giratoria, los enlaces saltan al menor de los dos radios. Si allí define la altura para retirar la herramienta por encima de la distancia de seguridad, su cilindro se muestra con el radio de la distancia de seguridad.
- El cilindro sigue un valor mientras lo edita. La leyenda de alturas da el valor con una "R".
- Un clic atraviesa el cilindro y llega a la pieza. El cilindro no cambia ninguna trayectoria de la herramienta.
- Si la vista no muestra ningún cilindro, no se puede leer el eje o el radio. Por ejemplo, "Stock OD" necesita una pieza en bruto.

<a id="rotary-parallel"></a>

## Paralelo con mesa giratoria

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vista de pasadas a lo largo de una barra en posiciones sucesivas de la mesa giratoria.](../../../operation-paths.svg#RotaryParallel)

**Para:** el acabado de una barra torneada con pasadas a lo largo de su eje ajustado, repartidas alrededor de la vuelta. Elíjalo para una barra tumbada sobre la mesa.

Ajustes como en Rotary Contour (incluida la nota sobre **Clearance radius** (radio de distancia de seguridad) de la pestaña Heights), más **Stepover** (Auto: según la ley de la cresta, alrededor de la vuelta; un valor indicado es la separación alrededor de la vuelta). Sus alturas se leen como radios respecto al eje de la barra. La vista 3D muestra un radio definido como un cilindro transparente (consulte [Cilindros de altura](#height-cylinders-of-the-rotary-kinds)).

**La herramienta.** Una fresa esférica, una fresa frontal plana o una fresa tórica. Las dos últimas siguen las pasadas de la bola, con cada punto desplazado hacia fuera hasta que el cortador real se apoya en la pieza.

> Un programa con una fresa frontal plana o una herramienta tórica **todavía no admite el postprocesado**. La comprobación detecta un sobrecorte del cortador real, pero no mide el material de la pieza en bruto que deja el cortador, por lo que el postprocesado se rechaza. Utilice una fresa esférica para una pieza en la que quiera realizar el corte.

Con estas dos herramientas, la operación de mecanizado rechaza lo siguiente, y el mensaje nombra lo rechazado:

- una pieza que no es redonda;
- un exceso para mecanizar;
- elementos **Do not touch**;
- un ángulo de avance (lead) o de retraso (lag);
- caras seleccionadas;
- una altura radial superior o inferior;
- una pieza en bruto que sobresale más allá de un extremo del modelo;
- una herramienta sin corte en el centro, allí donde necesitaría una entrada en rampa.

**Stock to leave**, en la pestaña Passes (pasadas) (mm, 0 por defecto), deja unas creces radiales en la pieza, como en Rotary Flow (consulte allí [Exceso para mecanizar](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Profundidad de pasada en Rotary Parallel

**Stepdown (radial)**, en la pestaña Passes (pasadas) (mm, vacío por defecto), realiza el desbaste de la barra por niveles con las mismas pasadas que le dan el acabado, como en Rotary Flow (consulte [Profundidad de pasada en Rotary Flow](#stepdown-on-rotary-flow) para los niveles, los recorridos en vacío omitidos, los cilindros de enlace y **Max passes**). Las diferencias son:

- Las pasadas se planifican una sola vez, con el valor de **Stock to leave** de la operación de mecanizado. Cada nivel mantiene esas pasadas fuera de su propio cilindro alrededor del eje de rotación, de modo que cada nivel es el barrido de acabado, levantado allí donde la pieza queda dentro del cilindro.
- Para omitir los recorridos en vacío, la pieza en bruto se lee como el cilindro que rodea la pieza en bruto del amarre, no posición por posición. Por eso, sobre una barra escalonada se recorre con avance de trabajo más en vacío que en Rotary Flow, nunca menos. Con un ángulo de avance (lead) o de retraso (lag), los movimientos cuyo corte ya hizo el nivel superior se vuelven a recorrer con avance de trabajo.
- Cada nivel entra a lo largo del radio en cada tramo de corte. Por eso, una profundidad de pasada necesita una bola con corte en el centro: una herramienta que tenga que entrar en rampa se rechaza, y el mensaje la nombra.
- La escalera de niveles lee su parte superior en la pieza en bruto del amarre y su parte inferior en la pieza. Un **Top** o **Bottom** radial indicado en la pestaña Heights se rechaza, y el mensaje lo nombra; la banda Z (Top y Bottom de Part Z) sigue delimitando las pasadas a lo largo de la barra. Las caras seleccionadas mantienen el corte de cada nivel sobre las selecciones.
- Los elementos **Do not touch** solo los respeta la pasada única. Una profundidad de pasada con cualquier elemento se rechaza, y el mensaje lo nombra: borre los elementos o deje vacía la profundidad de pasada. Una pieza que no es una forma de revolución (las pasadas envolventes) tampoco admite profundidad de pasada.
- Cada nivel se comprueba contra la pieza con la bola planificada. Junto a una pared orientada transversalmente al radio (el lateral de un chavetero), un nivel que tuviera que retroceder hacia el interior de la pared se rechaza, y el mensaje lo nombra; nunca se realiza su corte.
- Si se deja vacío, se obtiene el mismo programa que antes, y el archivo de proyecto no escribe las claves. A través de MCP, defina `stepdown` y `max_passes` en los `params` de `add_operation` o `edit_operation`. Una profundidad de pasada que no sea mayor que 0, un Max passes menor que 1 o un Max passes sin profundidad de pasada se rechazan al aplicarlos o al abrir el archivo.

**Rechazos habituales:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (la pieza de trabajo está de pie sobre su eje; las pasadas a lo largo de una barra en vertical son sus anillos: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel lee su altura como un radio respecto al eje de la barra y el valor no libra el radio de la pieza de trabajo: auméntelo); "Rotary Parallel: a stepdown needs the setup's stock ..." (una profundidad de pasada necesita la pieza en bruto del amarre); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (una profundidad de pasada lee su parte superior en el radio de la pieza en bruto y su parte inferior en la pieza); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (una profundidad de pasada entra en cada tramo a lo largo del radio y necesita una bola con corte en el centro); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (se necesitan N niveles, pero el máximo de pasadas es M: aumente el máximo de pasadas o la profundidad de pasada); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (una profundidad de pasada no tiene en cuenta los elementos Do not touch: bórrelos en esta operación de mecanizado o deje vacía la profundidad de pasada); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (una profundidad de pasada hace el corte de niveles radiales de una pieza que gira sobre su eje, y esta pieza no es de revolución); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita los niveles de la profundidad de pasada: defina stepdown o borre max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (los movimientos de aproximación de la pasada solo están verificados para una bola: ponga el movimiento de aproximación de la pasada en none) (lo mismo con "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (desactive el movimiento de aproximación tangencial o deje vacía la profundidad de pasada).

**Do not touch**, en **Geometry > Boundary** (límite), protege caras del modelo o cadenas de aristas, como en 3D Finish (consulte [Rotary Guided](#rotary-guided) para ver cómo se detienen las pasadas ante ellas).

## Rotary Offset

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vista de pasadas de desbaste que envuelven una pieza de trabajo torneada.](../../../operation-paths.svg#RotaryOffset)

**Uso:** el desbaste de una barra torneada por envolvimiento: cada nivel arranca de la superficie un avance en profundidad radial, con las pasadas repartidas alrededor de la barra. Elíjala para hacer el desbaste antes de Rotary Contour o Rotary Parallel.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Distancia de seguridad Z / Z superior / Z inferior | estaciones a lo largo del eje ajustado; la escalera de niveles hace el desbaste solo entre ellas |
| Alturas | Radio de distancia de seguridad | desactivado; mientras está activado, la fila Clearance Z (distancia de seguridad) está oculta: Rotary Offset no lee Clearance Z, y su valor vuelve cuando se desactiva el radio. Top Z permanece: es una estación a lo largo del eje |
| Alturas | Profundidad de pasada (radial) | 5 |
| Pasadas | Paso lateral | 3, en longitud de arco desarrollada alrededor de la barra |
| Pasadas | Exceso para mecanizar | 0 |
| Pasadas | Estrategia | Auto (Zigzag, Waterline, Adaptive, anillos de desfase) |
| Pasadas | Ángulo de adelanto / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Tolerancia | 0.05 (el margen de verificación) |
| Movimiento de aproximación / salida de la herramienta | Entrada | Profundización, bajando por la radial (también rampa, hélice, arco) |
| Movimiento de aproximación / salida de la herramienta | Fin de nivel | Elevación recta (también arco) |

**Entrada y fin de nivel.** Con **Entry** ajustado en **Plunge**, cada nivel empieza con una bajada por la radial que penetra en la pieza en bruto. **Ramp** y **Helix** bajan a cada nivel a lo largo del corte o alrededor de un agujero. El ángulo de rampa y el ángulo de la hélice son ángulos reales en la punta de la herramienta, en el radio de cada nivel, no sobre la lámina desarrollada, así que ninguna parte de una entrada es más empinada que el ángulo que usted define (el centro de la bola, más alejado, tiene menos pendiente). Una hélice definida por su paso conserva ese descenso por vuelta. Una rampa sin ángulo propio avanza en zigzag con el ángulo de rampa de nivel a nivel. Con **Entry** ajustado en **Plunge**, no se transforma nada: un enlace de nivel Keep down que desciende en rampa a lo largo de un anillo conserva su ángulo de rampa de nivel a nivel tal como se mide sobre la lámina desarrollada. Con **Level end** ajustado en **Arc**, cada nivel termina con un cuarto de arco que sube a lo largo de su último corte, en lugar de una elevación recta. Su radio es el radio de arco, o el diámetro de la herramienta cuando no se ha definido ningún radio de arco.

Cada entrada y cada salida de la herramienta deben caber en la zona que el nivel ha despejado, por debajo del radio de distancia de seguridad, y sin tocar la pieza en el programa posicionado. Cuando una no cabe, ese nivel conserva la profundización o la elevación recta. La línea de estado nombra el nivel por su radio e indica el motivo, por ejemplo "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead" (salida de la herramienta: el espacio de salida del arco está bloqueado; en su lugar, una elevación recta). Si una entrada o una salida de la herramienta se acerca demasiado a la pieza en el programa posicionado (la bola, o la herramienta por encima de ella según su orientación, inclinada con cualquier ángulo de avance (lead) o inclinación lateral: sus filos, su mango y su portaherramientas con sus propios diámetros, o el cuello dibujado de la herramienta y el cuerpo modelado del portaherramientas cuando los tiene), todos los niveles utilizan la profundización y la elevación recta, y la línea de estado indica por qué. Ese programa se comprueba del mismo modo; si también falla, la operación de mecanizado se rechaza con ambos motivos. **Level end: Arc** solo está disponible en Rotary Offset. A través de MCP es el parámetro de la operación de mecanizado `links.approach.level_exit_arc` (`true` para el arco). El archivo de proyecto escribe esta clave solo cuando el arco está activado.

Con **Strategy** ajustado en **Zigzag**, cada nivel hace el acabado de sus paredes con un anillo de cierre. Esto elimina las crestas entre los extremos de las filas en las zonas planas y en otras paredes perpendiculares a las filas. Un anillo que da la vuelta completa omite las aristas duplicadas de la costura, así que no hace el corte de la misma línea de costura dos veces. Un límite que no atraviesa la costura se cierra con normalidad. Inspeccione la trayectoria de la herramienta generada; esto no cambia los rechazos de Adaptive en la costura que se indican más abajo.

El envolvimiento abre la pieza por una costura. Cuando ningún ángulo de costura queda libre de las características de la pieza, por ejemplo en un tambor escalonado de un archivo STEP con una cajera envuelta en su superficie, el envolvimiento hace el corte de su costura directamente a través de una banda lisa de la superficie exterior o de una tapa de extremo, en el centro de la banda de ese tipo más ancha, lejos de todas las características. La pieza solo se rechaza cuando una característica da toda la vuelta, de modo que todos los ángulos la encuentran.

**Rechazos habituales:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (el enrollado de mesa giratoria necesita un sólido cerrado, pero la retícula está abierta: hay aristas que limitan una sola faceta, es decir, un agujero en la piel); "at every angle the seam could take (a feature all the way round), ..." (en todos los ángulos que podría tomar la costura, porque un detalle geométrico de la pieza da toda la vuelta); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (un detalle geométrico de la pieza que no es torneado, como un plano, un chavetero o un agujero transversal, cruza la costura del enrollado de mesa giratoria); "the wrapped work has no radial extent to rough" (la pieza enrollada no tiene extensión radial para el desbaste); "the height window leaves no station of the work to rough" (la ventana de alturas no deja ninguna posición de la pieza para el desbaste).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vista de pasadas de flujo que hacen una transición entre dos aristas helicoidales seleccionadas en un rotor torneado.](../../../operation-paths.svg#RotaryFlow)

**Para:** el acabado de una banda helicoidal en una pieza torneada, como el flanco de un rotor de tornillo o una ranura en espiral, en una mesa giratoria continua de 4 ejes. Las pasadas hacen una transición desde una arista guía seleccionada hasta la siguiente, de modo que cada pasada sigue la hélice. Elíjala cuando los anillos (Rotary Contour) o las pasadas rectas (Rotary Parallel) crucen la banda con un ángulo desfavorable.

**Selecciones:** una o varias cadenas de aristas en la pestaña Geometry: las aristas de la banda. No hay Top Z ni Bottom Z: las cadenas seleccionadas delimitan la banda. Las cadenas seleccionadas se interpretan como un único conjunto ordenado:

- Dos cadenas mecanizan una banda entre ellas.
- Tres o más cadenas mecanizan una banda por cada par adyacente. Una cadena límite compartida recibe un solo corte, no dos.
- Una sola cadena helicoidal mecaniza la revolución completa: su segunda arista es la siguiente vuelta de la misma cadena.
- Una cadena que va en sentido contrario al de su pareja se recorre hacia atrás, y las notas lo indican. No es necesario invertir una selección.

Rotary Flow rechaza un conjunto de guías en el que dos cadenas guía cualesquiera se toquen o se crucen, no solo las adyacentes. El rechazo nombra las dos guías y el punto de cruce.

**Rotation axis.** El eje se declara, no solo se ajusta: el eje propio de la operación de mecanizado y, si no lo hay, el eje de la mesa giratoria de la máquina situado según el decalaje de origen. Si no hay ninguno de los dos, el eje se ajusta al modelo como en Rotary Contour.

Un eje declarado no necesita una forma de revolución. Un cilindro cortado a inglete (un extremo escuadrado y el otro cortado en ángulo), un rotor de tornillo, una pieza ovalada o lobulada y un D-flat admiten la línea declarada, tanto si es el eje propio de la operación de mecanizado como la línea de la mesa giratoria de la máquina. El evaluador lee la propia línea declarada y nunca un reajuste. Cuando un ajuste fiable de la pieza está en la misma línea, se acepta la línea declarada. Cuando un ajuste fiable está en una línea distinta, la operación de mecanizado se rechaza con un texto que nombra el eje ajustado de la propia pieza y le pide alinear la pieza, y la línea declarada nunca se sustituye sin avisar. Una pieza sin una revolución fiable (una forma libre) toma la primera línea declarada. En una pieza que es de revolución con unos pocos detalles en los extremos, como la cara plana inclinada del extremo, el filtro tolera la minoría de caras que no concuerdan. La bola alcanza los valles de una pieza lobulada, y la comprobación de bola barrida sigue verificando cada movimiento emitido contra cada faceta. Los demás tipos de operación de mesa giratoria siguen rechazando una pieza que no sea una forma de revolución.

**Mantenga el corte alejado de la punta de la herramienta.** En su punta, una fresa esférica gira casi sin velocidad de corte, por lo que roza en lugar de cortar. Esta fila de la pestaña Passes aleja el corte de la línea central de la herramienta mediante uno de dos métodos que cumplen la misma función. Elija uno en su lista desplegable; debajo solo aparecen las filas de ese método, con una línea que dice lo que hace en la máquina:

- **Off** (el predeterminado): la herramienta se sitúa sobre el eje y corta en su línea central.
- **Tilt the tool** (inclinar la herramienta): las filas **Tool lead angle**, **Side tilt angle** y **Max tilt**. La herramienta se inclina respecto a la radial según los ángulos; **Max tilt** es el cono hasta el que puede abrirse la inclinación, y no limita nada más. En una máquina con dos ejes giratorios, ambos se mueven para mantener la inclinación. En una máquina con un solo eje giratorio (una mesa de 4 ejes), el ángulo de inclinación en el sentido del avance gira la herramienta alrededor de ese eje, inclinándola hacia el lado al que cada pasada gira alrededor del eje; una pasada que discurre a lo largo del eje, o que gira en ambos sentidos (una guía en S), se rechaza al generar, y el mensaje la nombra, y lo mismo ocurre con una inclinación lateral, que inclina la herramienta hacia el eje giratorio. En una máquina multifunción cuyo único eje giratorio es el C del husillo, el valor de C que indica el programa mantiene la herramienta motorizada en su posición radial, por lo que cualquier inclinación se rechaza al generar, y el mensaje la nombra. La herramienta adopta la orientación inclinada de la pasada en vacío, por encima de la pieza, y desde ahí profundiza hasta la pieza con esa misma orientación.
- **Shift the tool** (desplazar la herramienta): la fila **Lateral shift**. La herramienta se mantiene vertical, sobre la radial, y la bola se sitúa a esa distancia al lado del eje, de modo que corta con el costado y no con la punta: un valor positivo es hacia delante (-Y de la máquina, en un eje A alrededor de +X) y un valor negativo hacia atrás. Las alturas siguen siendo la componente radial. Un desplazamiento necesita un eje declarado (el propio de la operación de mecanizado o el eje giratorio de la máquina); con un eje ajustado se rechaza, porque un eje ajustado no tiene parte delantera ni trasera. Un desplazamiento demasiado grande para que la bola alcance la pieza se rechaza con un mensaje que lo nombra.

Cambiar de método en la lista desplegable no cambia ningún valor: el método anterior permanece en el programa hasta que establezca un valor del nuevo, y entonces se deja a un lado. **Off** pone ambos métodos en 0; mientras la página permanece en la operación de mecanizado, al volver a elegir un método se recuperan sus valores. Un proyecto que declara a la vez una inclinación y un desplazamiento (guardado antes de que se excluyeran mutuamente, o definido mediante MCP) muestra que la elección necesita una corrección, con las filas de ambos métodos abiertas, y al generar se rechaza: "Rotary Flow: lead/side tilt and shift both set; pick one" (están definidos la inclinación y el desplazamiento; elija uno). Ponga uno de ellos en 0, o elija el método que quiera conservar.

**La herramienta.** Una fresa esférica, una fresa frontal plana o una herramienta tórica. Las dos últimas siguen las pasadas de flujo de la bola: cada punto se desplaza hacia fuera a lo largo del eje de la herramienta hasta que el cortador real se apoya en la pieza. En una cara plana, la herramienta se sitúa perpendicular a la zona plana, igual que la orientación de la bola, y la cruza en un solo movimiento.

> Un programa con una fresa frontal plana o una herramienta tórica **todavía no admite el postprocesado**. La comprobación detecta un sobrecorte del cortador real, pero no mide el material de la pieza en bruto que deja el cortador, por lo que el postprocesado se rechaza. Utilice una fresa esférica para una pieza en la que quiera realizar el corte.

Con estas dos herramientas, la operación de mecanizado rechaza lo siguiente, y el mensaje nombra lo rechazado:

- un exceso para mecanizar;
- una profundidad de pasada;
- un movimiento de aproximación de pasada: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (todavía no está verificado para una herramienta plana o tórica: ponga el movimiento de aproximación de la pasada en none);
- un ángulo de avance (lead) o de retraso (lag);
- un desplazamiento lateral;
- los estilos de enlace **Spiral** (espiral) y **Spiral lap** (use **Lift**).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Radio de distancia de seguridad | 25 por encima de la parte superior de la pieza en bruto, interpretado como radio al centro de la bola respecto al eje; se muestra como un [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Radio para retirar la herramienta | desactivado: enlaces en el radio de distancia de seguridad |
| Pasadas | Eje de rotación | sigue a la máquina |
| Pasadas | Mantener el corte alejado de la punta de la herramienta | Off: la bola se sitúa sobre el eje |
| Pasadas | Exceso para mecanizar | 0: la bola se desliza sobre la pieza |
| Pasadas | Profundidad de pasada (radial) | Una pasada: toda la profundidad en un solo nivel (consulte [Profundidad de pasada en Rotary Flow](#stepdown-on-rotary-flow)) |
| Pasadas | Máximo de pasadas | Sin límite; se muestra una vez definida una profundidad de pasada |
| Pasadas | Paso lateral | Auto: según la ley de la cresta; un valor declarado es la separación en el radio más exterior de la banda |
| Pasadas | Estilo de enlace | Lift |
| Pasadas | Lead / side tilt / max tilt (inclinación en el sentido del avance, inclinación lateral, inclinación máxima) (Tilt) | 0 / 0 / 90 |
| Pasadas | Lateral shift (desplazamiento lateral) (Shift) | 0 |
| Pasadas | Altura de cresta | 0.05: el margen de cresta entre pasadas |
| Movimiento de aproximación / salida de la herramienta | Entrada y salida tangenciales | desactivado: la profundización radial sobre cada pasada y la elevación radial al salir de ella; activado, un radio en mm (2 al activarlo) |
| Avances | Avance / Avance de penetración / Fresado en concordancia | 1200 / 300 / activado |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Exceso para mecanizar en las operaciones de bola de mesa giratoria

**Stock to leave**, en la pestaña Passes (mm, 0 de forma predeterminada), deja material en la pieza para una pasada posterior. Funciona igual en Rotary Flow, Rotary Guided y Rotary Parallel. El centro de la bola se sitúa esa distancia más lejos de la pieza, a lo largo de la normal a la superficie: la operación de mecanizado planifica una bola de radio `r + stock to leave` sobre la pieza. Los puntos de parada en los extremos empinados, los puntos de parada en los extremos delgados y las protecciones de bola barrida se calculan para esa bola más grande, de modo que cada movimiento respeta el exceso para mecanizar. El programa NC sigue indicando la punta de la bola real.

- Úselo para hacer el desbaste o el semiacabado con una bola grande, y después haga el acabado con el mismo tipo de operación y una bola más pequeña a 0.
- Verify evalúa el programa contra la pieza ampliada con el exceso para mecanizar. El exceso para mecanizar no se notifica como material restante. Una bola que entra en el exceso para mecanizar produce un corte indebido. La cresta entre pasadas se mide para la bola real sobre la superficie ampliada, por lo que la cresta es la que deja la bola real.
- El límite del paso lateral es el de la bola real. Un paso lateral demasiado grande para la bola real con 0 también se rechaza cuando hay un exceso para mecanizar.
- 0 da el mismo programa que antes, y el archivo de proyecto no escribe la clave.
- Un valor negativo se rechaza al aplicarlo o al abrir el archivo. Un valor tan grande que la bola ampliada no tiene un tamaño finito se rechaza al generar.
- Las Notes indican el exceso para mecanizar.
- Los radios de distancia de seguridad y para retirar la herramienta son radios al centro de la bola, por lo que no cambian. En Rotary Parallel son radios a la punta: los movimientos rápidos y los enlaces quedan entonces más hacia fuera en la medida del exceso para mecanizar.
- En Rotary Parallel, una banda radial declarada contiene el corte: también con el exceso para mecanizar, las pasadas permanecen entre los valores Top R y Bottom R declarados. Si una pasada no puede permanecer en la banda, la operación de mecanizado se rechaza y se nombra el movimiento. En Rotary Guided la banda está en radios al centro de la bola, por lo que el exceso para mecanizar no la cambia.
- La siguiente operación de mecanizado se evalúa contra la pieza en bruto declarada, no contra la pieza en bruto que dejó la pasada con exceso para mecanizar. Esto es seguro, pero la siguiente operación de mecanizado puede notificar un enlace o un portaherramientas dentro de material de la pieza en bruto que ya se ha eliminado.

<a id="stepdown-on-rotary-flow"></a>

### Profundidad de pasada en Rotary Flow

**Stepdown (radial)**, en la pestaña Passes (mm, vacío de forma predeterminada), hace el desbaste de la banda por niveles con el mismo patrón de flujo que le da el acabado. Cada nivel es el patrón de acabado, mantenido fuera de un cilindro alrededor del eje de rotación:

- El cilindro del primer nivel está una profundidad de pasada por dentro del radio exterior de la pieza en bruto del amarre. Cada nivel posterior se mantiene una profundidad de pasada más adentro. El último nivel es el propio patrón de acabado, con el valor de **Stock to leave** propio de la operación de mecanizado (o sobre la pieza cuando es 0).
- Donde la pieza queda dentro del cilindro de un nivel, ese nivel sigue el cilindro. Donde la pieza sobresale de él, el nivel sigue la pieza. Así, en cada posición, ningún nivel corta más de una profundidad de pasada por debajo del nivel superior, medida radialmente. Esto se cumple tanto en una garganta demasiado estrecha para los niveles superiores como en el diámetro abierto.
- Cada nivel se comprueba contra la pieza aumentada en las creces, con la misma ley que las creces (Stock to leave). Verify retira material de la pieza en bruto movimiento a movimiento, de modo que el mango y el portaherramientas de cada nivel se comprueban contra la pieza en bruto que dejaron los niveles anteriores.
- **Los movimientos en vacío se omiten.** Un movimiento en el que toda la herramienta queda fuera de la pieza en bruto no se ejecuta con avance. Un movimiento que un nivel superior ya cortó tampoco se vuelve a ejecutar con avance. Con el estilo de enlace **Lift**, la pasada se divide en tramos que sí cortan. Entre dos tramos, la herramienta se retira hasta el cilindro de enlace, indexa y profundiza, como entre dos pasadas. Un nivel que no corta nada se descarta.
  - La pieza en bruto se lee alrededor del eje, posición por posición: una barra escalonada, o una barra en la que un desbaste anterior dejó una ranura o un plano, se lee tal como es, no como el cilindro que la envuelve. Cada faceta de la retícula de la pieza en bruto cuenta en su vértice más exterior, porque la retícula de una barra redonda es un polígono de cuerdas y la barra real llega hasta los vértices. Por eso las caras planas de una preforma rectangular o hexagonal cuentan a la altura de sus vértices en todo su ancho.
  - La comprobación considera toda la herramienta a lo largo del movimiento: la bola, los canales, el mango y el portaherramientas (tal como los define la biblioteca de herramientas; nada por encima del portaherramientas). Con una inclinación de adelanto o lateral, la herramienta se aparta de la dirección radial, y un movimiento sobre un escalón bajo aún puede meter los canales o el mango en un escalón alto contiguo. Ese movimiento se ejecuta como corte.
  - Sin inclinación de adelanto ni lateral, un movimiento se considera ya hecho por el nivel superior cuando sus dos centros de bola quedan fuera del cilindro de ese nivel superior. Con una inclinación de adelanto o lateral, la postura depende del recorrido, así que un movimiento solo se considera ya hecho por el nivel superior cuando un nivel superior hizo exactamente el mismo movimiento: las mismas puntas y las mismas posturas de la herramienta.
  - La retícula de la pieza en bruto debe ser cerrada. Si no lo es, la profundidad de pasada considera el cilindro que la envuelve, y las Notes lo indican.
  - Lo que retiraron las operaciones de mecanizado de fresado anteriores del mismo amarre también cuenta como movimiento en vacío: un desbaste indexado (3+2), un desbaste con mesa giratoria o uno de 3 ejes, con una fresa frontal enteriza, una fresa tórica o una fresa esférica. Las Notes indican cuántas operaciones de mecanizado se leyeron. Solo cuenta lo que esas herramientas cortaron con seguridad, unas centésimas de milímetro por dentro de sus trayectorias de la herramienta. En caso de duda, el movimiento se ejecuta como corte.
  - Una herramienta se lee por sus valores numéricos (diámetro, radio de la esquina, longitud de corte), no por una forma de fresa dibujada.
  - No se leen los ciclos fijos de agujeros, el torneado, las fresas de plaquitas intercambiables, las operaciones de mecanizado suprimidas, los miembros de una carpeta de patrón ni las trayectorias de la herramienta con compensación del radio en el control numérico. Tampoco se lee una operación de mecanizado que aún no se ha generado. Una profundidad de pasada en una carpeta de patrón no lee ninguna operación de mecanizado anterior.
  - No se lee nada cuando el programa permite que el control numérico suavice o empalme la trayectoria de la herramienta: **Smoothing** activado en las opciones de postprocesado del amarre activo o del amarre propio de la profundidad de pasada (sea cual sea el tipo de la operación de mecanizado anterior); Fanuc con control de contorneado AI; LinuxCNC con el control de trayectoria de la herramienta G64 P (su valor predeterminado); Tormach PathPilot, Mach3, Mach4 y TinyG, cuyas cabeceras siempre escriben G64; un archivo de script de postprocesado, un postprocesado no nombrado aquí o una copia modificada de un postprocesado incluido. Use LinuxCNC con el control de trayectoria G61, o un postprocesado que no escriba ninguna palabra de empalme, para que la profundidad de pasada lea los cortes anteriores.
  - Un postprocesado o unas opciones de postprocesado que se eligen solo al postprocesar (el `cam.post` de un script, o `--cps` y `--post-option` en la línea de comandos) se comprueban en ese momento. Si empalman la trayectoria de la herramienta y la profundidad de pasada leyó cortes anteriores, el postprocesado se rechaza y el mensaje nombra la profundidad de pasada. Seleccione ese postprocesado y esas opciones para el amarre y genere de nuevo la profundidad de pasada: entonces corta ese recorrido en vacío.
  - No se lee nada que se haya cortado antes de un palpador que fija un decalaje de origen: el palpador desplaza el sistema de referencia. Un palpador suprimido no se postprocesa y no desplaza nada.
  - Los correctores de longitud y de desgaste de la herramienta, y el suavizado que el control numérico aplica por sus propios ajustes, se consideran tal como los ha definido el operario, igual que en cualquier otra operación de mecanizado. En un control numérico que suaviza de forma predeterminada (por ejemplo, un Haas con G187 activado de forma predeterminada, o un Fanuc cuyo control de contorneado AI se activa mediante un parámetro), desactive esa función o no use una profundidad de pasada después de operaciones de mecanizado anteriores.
  - Los recorridos en vacío a más profundidad de la que pueden alcanzar los canales de la fresa esférica no se omiten.
  - Cuando una operación de mecanizado anterior cambia, se mueve en el programa o se suprime, o cuando cambian el postprocesado, sus opciones o **Smoothing**, la profundidad de pasada queda obsoleta: genérela de nuevo.
  - Si las operaciones de mecanizado anteriores no dejaron nada que cortar, la profundidad de pasada se planifica como si no hubieran cortado nada, y las Notes lo indican.
- Los cilindros de enlace y de distancia de seguridad se elevan, cuando es necesario, para que la bola libre la pieza en bruto. Las Notes indican cuándo se elevan.
- **Max passes** limita el número de niveles. Una pieza en bruto que necesita más niveles se rechaza; nunca se corta en menos niveles. Solo se puede definir con una profundidad de pasada: al volver la profundidad de pasada a una sola pasada, se borra.
- Las Notes indican la profundidad de pasada, los niveles y sus cilindros, los movimientos omitidos en cada nivel y los niveles descartados, si los hay.
- Si se deja vacío, se obtiene el mismo programa que antes, y el archivo de proyecto no escribe las claves. A través de MCP, defina `stepdown` y `max_passes` en los `params` de `add_operation` o `edit_operation`.
- **Con un estilo de enlace en espiral**, cada nivel es la espiral completa, mantenida fuera del cilindro del nivel, y la herramienta no se levanta dentro de un nivel. El último nivel es la propia espiral de acabado. Entre dos niveles, la herramienta sale hasta el cilindro de distancia de seguridad, indexa y profundiza con el avance de profundización.
  - Los movimientos en vacío solo se omiten antes del primer corte de un nivel y después de su último corte. Entre ambos, la herramienta permanece abajo con el avance de corte, también donde el nivel superior ya terminó esa zona. Las Notes indican cuántos movimientos de cada nivel, y cuántos milímetros, se ejecutan con avance sin que quede material de la pieza en bruto.
  - **Lift** omite esos recorridos en vacío, pero retira la herramienta y profundiza en cada hueco. En una barra redonda dentro de una preforma redonda hay poco o nada que omitir, y la espiral es el programa más corto. En un óvalo o un plano dentro de una preforma redonda, los niveles profundos solo cortan una parte de cada vuelta, y la espiral recorre el resto con avance.
  - Todos los niveles giran el eje de la mesa giratoria en el mismo sentido, por lo que el ángulo del eje sigue aumentando de un nivel a otro.
  - Donde la espiral desciende radialmente a lo largo de una pared, como al entrar en una garganta anular, cada nivel desciende más que el superior en el mismo lugar, y una bola a más profundidad barre un ángulo mayor. Allí el lateral de la bola puede encontrar más de una profundidad de pasada de material de la pieza en bruto, en una franja delgada junto a la pared, y su núcleo algo más. En una garganta de 3 mm cortada con una fresa esférica de 2.5 mm con una profundidad de pasada de 1 mm, medimos hasta 1.06 mm en el núcleo y 2.56 mm en el lateral con **Spiral**, y 1.13 mm y 2.68 mm con **Spiral lap**. Cada nivel que desciende genera un aviso: la operación de mecanizado muestra **Review**, su página y la lista Issues nombran el nivel, y el postprocesado no se retiene. El aviso solo lee la trayectoria de la herramienta, no la pieza en bruto junto al descenso, por lo que es prudente: puede nombrar un nivel cuyo lateral no supera una profundidad de pasada. Use **Lift** donde esa carga sea importante: sus pasadas no descienden en picado.
- Una profundidad de pasada necesita la pieza en bruto del amarre. Una profundidad de pasada que no sea mayor que 0, un número máximo de pasadas (Max passes) inferior a 1, o un número máximo de pasadas sin profundidad de pasada se rechaza al aplicarlo o al abrir el archivo.

**Límites de la profundidad de pasada.**

- Los niveles solo cortan la banda. La pieza en bruto situada junto a una banda que no rodea toda la pieza conserva toda su altura. El mango o el portaherramientas de un nivel profundo puede tocar esa pared. En ese caso, Verify notifica un choque del mango o del portaherramientas y bloquea el postprocesado. Use una banda que cubra la pieza en bruto o un canal más largo, o haga antes un desbaste del resto.
- La profundidad de pasada limita la profundidad radial de cada nivel. En una pared inclinada en sentido transversal a la pasada, la bola también corta lateralmente, como en cualquier pasada de acabado. La carga de corte no se comprueba.
- Una inclinación de adelanto o lateral que la pasada de acabado no puede demostrar como segura se rechaza en todos los niveles, y el mensaje la nombra.

**Link style.** **Lift**, el valor predeterminado, retira la herramienta en cada pasada hasta el cilindro de enlace y avanza lateralmente. **Spiral** mantiene la herramienta en el corte. En una banda completa, en la que ambos bordes son bucles cerrados que quedan a una distancia no mayor que la anchura de fresado, la banda es una sola espiral continua: entra por el primer borde, gira en un único sentido, avanza una anchura de fresado en cada revolución y sale por el segundo borde. No hay costura, ni movimiento de enlace, ni vuelta por el camino largo, así que no queda ninguna franja fina sin cortar en una costura. En un par abierto, **Spiral** cruza en rampa la superficie de la banda una anchura de fresado en cada vuelta; donde la superficie no permite demostrar que ese cruce es seguro, se mantiene allí el salto de **Lift**. **Spiral lap** conserva ese patrón de vuelta y rampa, también en una banda completa. Cuando la banda gira sobre un eje C de recorrido limitado, ambos estilos en espiral se rechazan con un mensaje que los nombra: no tienen ningún enlace con retirada de la herramienta en el que desenrollar el eje C. Use allí **Lift**, o una máquina cuyo eje C gire sin límite.

**Tangential lead.** La pestaña Lead in / Lead out tiene el mismo movimiento de aproximación que Rotary Guided. Con el movimiento de aproximación activado, la herramienta ya no profundiza en línea recta sobre el inicio de cada pasada ni se levanta en línea recta en su final, donde esas marcas quedarían en la banda acabada. Entra siguiendo un semicírculo del radio indicado que se une a la pasada moviéndose a lo largo de ella, y sale siguiendo el semicírculo simétrico. El círculo está en el plano definido por la pasada y la dirección radial desde el eje, y la herramienta mantiene su orientación durante todo él: la mesa giratoria no gira durante un movimiento de aproximación. Con un ángulo de adelanto o de retraso, o con un desplazamiento lateral, el movimiento de aproximación mantiene también esa orientación. Se usa un movimiento de aproximación siempre que la herramienta se levanta: al entrar en la primera pasada, entre pasadas con el enlace **Lift**, entre bandas y al salir de la última pasada. Un enlace **Spiral** que se mantiene en el corte no lleva ningún movimiento de aproximación: la espiral recibe un movimiento de aproximación para entrar en ella y una salida de la herramienta para abandonarla. Donde un enlace **Spiral** recurre al salto de **Lift**, ese salto lleva el movimiento de aproximación. Cada movimiento de aproximación se comprueba antes de escribirlo, igual que los de Rotary Guided: debe mantenerse por debajo del radio de retirada de la herramienta (o del radio de distancia de seguridad), y ninguna parte de la herramienta (la bola, la ranura helicoidal, el mango y el portaherramientas, cada uno con su propio diámetro y con su propio extremo plano) puede tocar la pieza en ningún punto de la penetración o la elevación, del semicírculo, ni del giro en vacío de una herramienta inclinada. Los movimientos de aproximación se comprueban contra el modelo, no contra la pieza en bruto. Un movimiento de aproximación que no supera la comprobación se omite: esa pasada conserva su penetración o elevación, y las notas indican la pasada (pasada 3 de la banda 1) y el motivo. La última nota cuenta los movimientos de aproximación escritos. Un radio que no sea mayor que 0 se rechaza con un mensaje que lo nombra. El movimiento de aproximación todavía no se puede combinar con una **Stepdown** ni con unas **Stock to leave** por encima de 0: cada una se rechaza con un mensaje que la nombra ("the tangential lead is not proved on a stepdown level" (el movimiento de aproximación tangencial no está verificado en un nivel de profundidad de pasada), "... with a stock to leave" (... con creces)), porque el movimiento de aproximación de un nivel todavía no se comprueba contra la pieza en bruto que deja el nivel superior, y un movimiento de aproximación con creces todavía no está verificado de extremo a extremo en toda la operación de mecanizado. Desactive el movimiento de aproximación para esas pasadas.

**Rechazos habituales:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (Rotary Flow necesita al menos una cadena guía seleccionada; no se ha recibido ninguna: seleccione una arista helicoidal para una revolución completa, o las dos aristas que delimitan la banda); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (las bandas entre cadenas avanzan en sentidos opuestos: seleccione las cadenas guía en el orden en que se suceden las bandas a lo largo de la superficie); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (Rotary Flow interpreta su altura de distancia de seguridad como un radio del centro de la bola respecto a lo indicado: auméntela); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (Rotary Flow necesita una fresa esférica, una fresa frontal plana o una herramienta tórica); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (todavía no está verificado para una herramienta plana o tórica); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (el movimiento gira la herramienta por una trayectoria de la herramienta que las letras del controlador no siguen: haga que la pieza gire alrededor de X o use una fresa esférica) (una herramienta plana o tórica en una pieza que gira alrededor de Y, donde un giro de la herramienta haría que `B` diera la vuelta al pasar por los 180 grados); "Rotary Flow: a stepdown needs the setup's stock ..." (una profundidad de pasada necesita la pieza en bruto del amarre); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (se necesitan N niveles, pero el máximo de pasadas es M: aumente el máximo de pasadas o la profundidad de pasada); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita los niveles de la profundidad de pasada: defina stepdown o borre max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (aquí un nivel de profundidad de pasada no puede mantener la espiral fuera de su fondo: la curva cruza el eje de rotación; use el estilo de enlace Lift o deje vacía la profundidad de pasada).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vista de pasadas que recorren la longitud de una barra torneada, cada una curvada como la arista guía seleccionada que la dirige.](../../../operation-paths.svg#RotaryGuided)

**Para:** el acabado de una pieza torsionada o acanalada en una mesa giratoria continua de 4 ejes, como una preforma de broca helicoidal, una barra torsionada o un tornillo cuyo paso helicoidal cambia, con pasadas que recorren la longitud de la pieza. Cada pasada sigue la torsión de las guías seleccionadas, de modo que la herramienta corta a lo largo de las ranuras, no a través de ellas. Elíjalo cuando las pasadas rectas de Rotary Parallel crucen la torsión con un mal ángulo, o cuando la torsión cambie de sentido a lo largo de la pieza.

**Selecciones:** una o más cadenas de aristas en la pestaña Geometry: las guías. Una guía es una arista que discurre a lo largo de la pieza, en un solo sentido a lo largo del eje, en la dirección que siguen las pasadas: una arista de un canal, un pliegue o una costura a lo largo de la barra. No seleccione un bucle de extremo ni un borde que rodee la pieza. Rotary Flow los toma como los lados de su banda, pero una guía no puede ser uno de ellos: se vuelve hacia atrás a lo largo del eje, y Rotary Guided la rechaza con un mensaje que la nombra. La primera línea del grupo Selection de la pestaña Geometry lo indica, y su texto emergente da la regla completa.

Las cadenas que comparten un extremo se unen en una sola guía, y la pestaña Geometry las denomina **Guide 1**, **Guide 2**, etc.: Ctrl+click (Cmd+click en macOS) añade el siguiente tramo de una costura. Una cara o un punto se rechazan. Una costura tangente de un modelo STEP (donde un empalme se une a una pared) solo se puede seleccionar cuando el modelo tiene su tabla de caras B-rep. Si la costura no se ilumina, vuelva a importar el modelo.

**Las guías dirigen; no delimitan.** A diferencia de Rotary Flow, las guías no marcan los bordes del área. Las pasadas cubren toda la pieza en toda su circunferencia y de un extremo a otro a lo largo del eje. Entre dos guías, la torsión de cada pasada pasa gradualmente de una guía a la siguiente. Para mecanizar solo una parte de la longitud, indique una **Axial window**.

- Cada pasada avanza en un solo sentido a lo largo del eje y corta del mismo modo, en fresado en concordancia (o en fresado convencional). Entre pasadas, la herramienta se levanta hasta el radio de retirada de la herramienta (o el radio de distancia de seguridad) y vuelve al lado de inicio.
- Donde la torsión cambia de sentido, las pasadas la siguen y el eje A invierte allí su giro; las notas indican en qué estación.
- Una guía que se vuelve hacia atrás a lo largo del eje (un bucle de extremo, por ejemplo) se rechaza con un mensaje que la nombra: una pasada no puede seguirla de un extremo a otro. También se rechaza una guía más corta que un diámetro de bola a lo largo del eje (un borde de extremo en ángulo recto no abarca ninguna longitud a lo largo de él). Ambos rechazos indican qué seleccionar en su lugar.

**Rotation axis.** Igual que en Rotary Flow: el eje indicado en la propia operación de mecanizado; si no, el eje de la mesa giratoria de la máquina que pasa por el origen pieza; si no, el eje ajustado al modelo. Un **Lateral shift** necesita un eje indicado.

**Mantenga el corte alejado de la punta de la herramienta.** La misma fila que en [Rotary Flow](#rotary-flow), con **Tilt the tool** deshabilitado: este tipo todavía no tiene inclinación de herramienta, y una inclinación en el sentido del avance o lateral declarada por un proyecto se rechaza al generar (la elección muestra entonces Tilt, con sus filas abiertas para que puedan ponerse en 0). **Shift the tool** abre **Lateral shift**.

**Do not touch.** En la pestaña Geometry, en **Boundary**, elija **Pick protected**, seleccione las caras o cadenas de aristas de las que la herramienta debe mantenerse alejada (una cara acabada, una cara de referencia, el extremo sujeto), elija **Done**, defina **Clearance** y elija **Apply**. Una pasada que fuera a acercar la bola, las ranuras helicoidales o el mango a un elemento protegido a menos de la distancia de seguridad se detiene antes de él, se levanta hasta el radio de retirada de la herramienta y se reanuda después de él. Las notas indican cada elemento protegido y cuántos tramos se detuvieron ante él. El enlace por encima del elemento también se comprueba: si el radio de retirada de la herramienta es tan bajo que la elevación, el desplazamiento transversal o la penetración se acercan a menos de la distancia de seguridad, la operación de mecanizado se rechaza con "raise the retract" (aumente la retirada de la herramienta); aumente **Retract** (y **Clearance**) o reduzca la distancia de seguridad. Después, cada movimiento se comprueba contra los elementos protegidos con la herramienta completa, incluido el portaherramientas; un movimiento que siga estando demasiado cerca se rechaza con un mensaje que lo nombra y no puede pasar al postprocesado. El eje de rotación y las guías siguen leyendo el modelo completo. Con unas **Stock to leave**, la herramienta se mantiene alejada de un elemento protegido la distancia de seguridad más las creces, como en los demás tipos. Rotary Parallel funciona del mismo modo.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Radio de distancia de seguridad | 25 por encima de la parte superior de la pieza en bruto, interpretado como radio al centro de la bola respecto al eje; se muestra como un [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Radio para retirar la herramienta | desactivado: enlaces en el radio de distancia de seguridad |
| Pasadas | Eje de rotación | sigue a la máquina |
| Pasadas | Mantener el corte alejado de la punta de la herramienta | Off; Shift the tool abre **Lateral shift** (0). Tilt the tool no se puede elegir: este tipo todavía no tiene inclinación de herramienta |
| Pasadas | Exceso para mecanizar | 0: la bola se apoya sobre la pieza (como en [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Pasadas | Profundidad de pasada (radial) | Una pasada: toda la profundidad en un solo nivel (consulte [Profundidad de pasada en Rotary Guided](#stepdown-on-rotary-guided)) |
| Pasadas | Máximo de pasadas | Sin límite; se muestra una vez definida una profundidad de pasada |
| Pasadas | Paso lateral | Auto: según la ley de la cresta; un valor indicado es la distancia máxima entre los centros de la bola de pasadas contiguas, en cada estación (las pasadas quedan espaciadas de forma desigual) |
| Pasadas | Altura de cresta | 0.05: el margen de cresta entre pasadas |
| Pasadas | Axial window | desactivado: toda la pieza a lo largo del eje; desde y hasta en mm a lo largo del eje a partir del origen de pieza |
| Movimiento de aproximación / salida de la herramienta | Entrada y salida tangenciales | desactivado: la profundización radial sobre cada pasada y la elevación radial al salir de ella; activado, un radio en mm (2 al activarlo) |
| Avances | Avance / Avance de penetración / Fresado en concordancia | 1200 / 300 / activado |

**La herramienta.** Una fresa esférica, una fresa frontal plana o una herramienta tórica. La fresa frontal plana y la fresa tórica siguen las pasadas de la bola, con cada punto desplazado hacia fuera a lo largo de su radial hasta que el cortador real (su cara plana, su borde o su esquina) se apoya en la pieza. Cada movimiento entre dos de estos puntos se comprueba con el cortador real y se divide en tramos de corte más cortos donde es necesario. Donde una pasada cruza una zona plana con el eje giratorio detenido, los tramos que están en una misma línea se vuelven a unir, de modo que la pasada sigue siendo un único movimiento largo. Una herramienta tórica cuya longitud de corte es menor que su radio de esquina se rechaza, y el mensaje la nombra: la comprobación no puede leer la esquina de una herramienta así en una pasada que gira.

> Un programa con una fresa frontal plana o una herramienta tórica **todavía no admite el postprocesado**. La comprobación detecta un sobrecorte del cortador real, pero no mide el material de la pieza en bruto que deja el cortador, por lo que el postprocesado se rechaza. Utilice una fresa esférica para una pieza en la que quiera realizar el corte.

Con una fresa frontal plana o una herramienta tórica, la operación de mecanizado rechaza lo siguiente, y el mensaje lo nombra:

- un desplazamiento lateral;
- un exceso para mecanizar;
- una profundidad de pasada o un máximo de pasadas;
- el movimiento de aproximación tangencial;
- elementos **Do not touch**;
- pieza en bruto que continúa más allá de un extremo del modelo, salvo que la ventana axial termine antes de ese extremo, a una distancia de al menos el diámetro de la herramienta más la tolerancia;
- un ángulo de adelanto o de inclinación lateral (se rechaza con cualquier herramienta en este tipo).

La herramienta se sitúa sobre la radial que parte del eje. El adelanto y la inclinación lateral todavía no están disponibles en este tipo; un proyecto que los define se rechaza con un mensaje que los nombra, y la pestaña Passes muestra entonces los dos ángulos para que pueda ponerlos a 0.

**Movimiento de aproximación tangencial.** Con el movimiento de aproximación activado, la herramienta ya no profundiza en línea recta sobre el inicio de cada pasada, ni se levanta en línea recta desde su final, donde esas marcas quedarían en la superficie acabada. Entra a lo largo de un semicírculo del radio indicado que se une a la pasada moviéndose en su misma dirección, y sale a lo largo del semicírculo simétrico. El círculo está en el plano definido por la pasada y la radial que parte del eje, de modo que se separa de la pieza igual que el movimiento de profundizar, y la herramienta mantiene su orientación durante todo el recorrido: la mesa giratoria no gira durante un movimiento de aproximación. Se usa un movimiento de aproximación siempre que la herramienta se levanta: al entrar en la primera pasada, entre pasadas, donde un hueco en vacío divide una pasada y al salir de la última pasada. Cada movimiento de aproximación se comprueba antes de escribirlo: debe quedar por debajo del radio para retirar la herramienta (o del radio de la distancia de seguridad), y ninguna parte de la herramienta (la bola, el canal, el mango y el portaherramientas, cada uno con su propio diámetro y con su propio extremo plano, aumentados por todos los lados en las creces que haya, también en su extremo plano) puede tocar la pieza en ningún punto del movimiento de profundizar o de levantar, del semicírculo o del giro en vacío de una herramienta inclinada. Los movimientos de aproximación se comprueban contra el modelo, no contra la pieza en bruto: un movimiento de aproximación hacia un hueco que todavía es pieza en bruto lo atraviesa en avance, igual que lo haría el movimiento de profundizar. Un movimiento de aproximación que no supera la comprobación se omite: esa pasada conserva su movimiento de profundizar o de levantar, y las notas nombran la pasada y el motivo. La última nota cuenta los movimientos de aproximación escritos. Un radio que no sea mayor que 0 se rechaza con un mensaje que lo nombra.

<a id="stepdown-on-rotary-guided"></a>

### Profundidad de pasada en Rotary Guided

**Stepdown (radial)**, en la pestaña Passes (mm, vacío de forma predeterminada), desbasta la pieza por niveles con las mismas pasadas guiadas que le dan el acabado. Los niveles siguen la regla de [Profundidad de pasada en Rotary Flow](#stepdown-on-rotary-flow):

- El primer nivel mantiene las pasadas fuera de un cilindro situado una profundidad de pasada por dentro del radio exterior de la pieza en bruto del amarre; cada nivel posterior las mantiene una profundidad de pasada más adentro. El último nivel es la propia pasada de acabado, con el valor de **Stock to leave** de la propia operación de mecanizado (o sobre la pieza cuando es 0). Así, ningún nivel corta más de una profundidad de pasada por debajo del nivel superior, medida radialmente.
- **Los recorridos en vacío se omiten.** Un tramo de una pasada que está fuera de la pieza en bruto, o que el nivel superior ya ha cortado, no se recorre en avance. Cada pasada se corta en los intervalos que cortan pieza en bruto. Entre dos intervalos, se procede a retirar la herramienta a lo largo de la radial hasta el cilindro de enlace, se indexa y se profundiza a lo largo de la siguiente radial, como entre dos pasadas. Un nivel que no corta nada se descarta, y las notas lo indican. Esta versión considera como pieza en bruto el cilindro que rodea la pieza en bruto del amarre, no el material que queda después de lo que eliminaron las operaciones de mecanizado anteriores.
- Cada nivel se comprueba contra la pieza aumentada en las creces, y el programa completo se comprueba de nuevo con la bola real contra la pieza. Verify elimina el material de la pieza en bruto movimiento a movimiento, de modo que el mango y el portaherramientas de cada nivel se comprueban contra la pieza en bruto que dejaron los niveles anteriores.
- **Do not touch** actúa en cada nivel igual que en la pasada de acabado: cada nivel se detiene antes de un elemento protegido y continúa después de él, y cada enlace y cada unión entre niveles se comprueban contra los elementos. Un nivel al que los elementos protegidos no le dejan nada que cortar se descarta, y las notas lo indican.
- Los cilindros de enlace y de distancia de seguridad se elevan, cuando es necesario, para que la bola libre la pieza en bruto. Las Notes indican cuándo se elevan.
- **Max passes** limita el número de niveles. Una pieza en bruto que necesita más niveles se rechaza; nunca se corta en menos niveles. Solo se puede definir con una profundidad de pasada: al volver la profundidad de pasada a una sola pasada, se borra.
- Las Notes indican la profundidad de pasada, los niveles y sus cilindros, y los niveles descartados.
- Si se deja vacío, se obtiene el mismo programa que antes, y el archivo de proyecto no escribe las claves. A través de MCP, defina `stepdown` y `max_passes` en los `params` de `add_operation` o `edit_operation`.
- Una profundidad de pasada necesita la pieza en bruto del amarre y una bola con corte al centro: en cada intervalo se entra profundizando a lo largo del radio, en el material de la pieza en bruto que dejó el nivel superior. Un **Lateral shift** funciona con una profundidad de pasada; el adelanto y la inclinación lateral siguen rechazándose en este tipo, con ella o sin ella.
- Una profundidad de pasada con **Tangential lead** activado se rechaza con un mensaje que lo nombra. Un movimiento de aproximación se comprueba contra la pieza, no contra la pieza en bruto que dejaron los niveles superiores, y su arco sobrepasa el inicio del intervalo: más allá del extremo de la pieza, allí hay pieza en bruto que ningún nivel ha cortado. Desactive el movimiento de aproximación para los niveles de desbaste; la pasada de acabado sin profundidad de pasada puede conservarlo. Una profundidad de pasada que no sea mayor que 0, un Max passes menor que 1 o un Max passes sin profundidad de pasada se rechazan al aplicarlos o al abrir el archivo.

**Rechazos habituales:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (Rotary Guided mecaniza las cadenas de aristas elegidas: elíjalas en la sección Geometry); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (se necesita una fresa esférica, una fresa frontal plana o una herramienta tórica); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (la longitud de corte es menor que el radio de esquina: use una fresa tórica cuyo canal cubra toda la esquina); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (con una fresa frontal plana, las creces todavía no están verificadas para una herramienta plana o tórica); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (la cadena guía retrocede a lo largo del eje y una pasada no puede seguirla de extremo a extremo; elija una arista que recorra la pieza en la dirección de la pasada, no un contorno cerrado ni un borde del extremo); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (la cadena guía abarca menos de un diámetro de bola a lo largo del eje; elija una guía más larga); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (las cadenas guía no coinciden en una posición axial; elija guías que sigan una misma ranura helicoidal, o guías en posiciones distintas); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (la bola cruzaría el eje de rotación en una posición axial; use una bola más pequeña); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (un desplazamiento lateral necesita un eje de rotación definido); "Rotary Guided: a stepdown needs the setup's stock ..." (una profundidad de pasada necesita la pieza en bruto del amarre); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (se entra en cada intervalo profundizando a lo largo del radio, y esta bola no corta al centro); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (cada nivel se verifica contra la pieza en bruto que dejaron los niveles superiores solo a lo largo de la radial del movimiento de profundizar; desactive el movimiento de aproximación tangencial o deje vacía la profundidad de pasada); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (se necesitan más niveles que el máximo de pasadas; aumente max passes o la profundidad de pasada); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (max_passes limita los niveles de la profundidad de pasada; defina la profundidad de pasada o borre max_passes). En una máquina con un recorrido limitado de la mesa giratoria, se rechaza una pasada que gira más allá del recorrido, y el postprocesado se bloquea con un mensaje que la nombra.

## Desbaste multieje

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vista de niveles de desbaste con ejes de herramienta que se inclinan cerca de las paredes.](../../../operation-paths.svg#MultiAxisRough)

**Para:** el desbaste nivel a nivel de Cajera 3D, movimiento por movimiento, con el husillo orientado donde una pared o una esquina lo necesita y vertical donde un fondo no lo requiere. Elíjalo en lugar de Cajera 3D cuando el mango o el portaherramientas fueran a alcanzar una pared profunda con una orientación vertical.

**Picks:** ninguno; desbasta alrededor de todo el modelo. Como una [Cajera 3D](@/guide/operations/operations-3d.md#3d-pocket) de modelo completo, vacía hasta el contorno de la pieza en bruto, incluido el material alejado de la silueta, y se extiende a través de las bocas abiertas de las muescas sin dejar una cresta del radio de la herramienta. Las demás piezas siguen protegidas por las mismas comprobaciones.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Profundidad de pasada | 5 |
| Pasadas | Anchura de fresado / Creces | 3 / 0 |
| Pasadas | Estrategia | Auto (Zigzag, Waterline, Adaptive, anillos de desfase) |
| Pasadas | Ángulo de adelanto / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisiones del mango | desactivado |
| Pasadas | Tolerancia | 0.05 (el margen de verificación) |
| Movimiento de aproximación / salida de la herramienta | Entrada | Profundizar |

Sus rechazos son los de Cajera 3D, más las comprobaciones de orientación anteriores.

<a id="multi-axis-deburr"></a>

## Desbarbado multieje

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Corte de una herramienta de chaflán inclinada sobre el matado de una arista, con un flanco sobre el plano del chaflán.](../../../operation-paths.svg#MultiAxisDeburr)

**Para:** el matado de aristas de [Desbarbado](@/guide/operations/operations-3d.md#deburr) con el eje de la herramienta inclinado sobre cada arista matada. Un flanco del cono se apoya en el plano del chaflán, de modo que las aristas que un cono vertical no puede alcanzar reciben el mismo matado.

**Selecciones:** ninguna; igual que el Desbarbado, busca las aristas expuestas del modelo, con los mismos filtros de aristas y el mismo tamaño de matado. La pieza en bruto debe ser el propio modelo de origen. El amarre puede contener otras piezas. Cada movimiento se comprueba contra ellas con su propia inclinación, y también mientras la inclinación cambia. La herramienta no rodea otra pieza: una trayectoria de la herramienta que entra en una se genera igualmente, pero la verificación la marca y el postprocesado la rechaza. La misma comprobación se ejecuta de nuevo en el postprocesado, por lo que también se detecta una pieza que añada o mueva más tarde.

Un bucle cerrado de aristas orientado hacia la herramienta, como la boca de una ventana o el borde de una cajera, se mecaniza con un corte que recorre toda la vuelta de una sola vez. En cada esquina, la herramienta gira donde se encuentran las líneas de punta de las dos aristas (el inglete), no en el vértice, de modo que la esquina y los dos extremos de cada arista recta reciben el matado.

**Herramienta:** una fresa de achaflanar. Cualquier otro tipo de herramienta se rechaza ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." (el desbarbado multieje apoya un flanco del cono sobre el matado y necesita una fresa de achaflanar)).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Anchura del matado | 0.5 |
| Geometría | Ángulo mínimo de arista | 40 |
| Geometría | Aristas inalcanzables | Skip with note (o Refuse) |
| Pasadas | Modo de eje | Inclinación en 5 ejes (o mesa giratoria de 4 ejes, A alrededor de X) |
| Pasadas | Adelanto / retraso / inclinación máxima | 0 / 0 / 30 |
| Pasadas | Protección del mango y del portaherramientas | Siempre activa |

El límite de inclinación, el adelanto y el retraso están limitados cada uno de 0 a 85 grados, y se permite 0. Un valor fuera del intervalo se rechaza indicando el nombre del campo, el intervalo y el valor, por ejemplo "max_tilt_deg must be from 0 to 85 degrees (got 86)" (max_tilt_deg debe estar dentro del intervalo). Una diferencia entre adelanto y retraso (lean) superior al límite de inclinación se rechaza indicando los tres valores. MCP `list_operation_types` indica el intervalo de los tres campos.

**Alcance.** Aquí la inclinación máxima se mide desde la orientación natural de la arista, y el adelanto menos el retraso debe quedar dentro de ella. Una arista sin ninguna orientación libre dentro de la inclinación máxima está fuera de alcance: **Skip with note** la deja y mata las demás, **Refuse** detiene la operación de mecanizado. El cono, el mango y el portaherramientas se comprueban contra la pieza en cada orientación. Cuando hay aristas expuestas pero ninguna orientación alcanza ninguna de ellas, la operación de mecanizado se rechaza con "no pose reaches the picked edges" (ninguna orientación alcanza las aristas seleccionadas) (o las aristas expuestas dentro de la ventana programada). El mensaje indica la inclinación máxima, el número de segmentos fuera de ella y el número de los bloqueados por el mango, el portaherramientas o el cono, cada uno con su primer lugar. Aumente **Max tilt**, use Axis5, use una herramienta que sobresalga más de su portaherramientas o mate esas aristas en otro amarre.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
