+++
title = "Operaciones de mecanizado por fresado 3D"
description = "Un apartado por cada tipo de fresado 3D: para qué sirve, sus ajustes principales y valores predeterminados, qué se selecciona y los rechazos que es más probable que encuentre."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de los tipos del grupo **Milling 3D** de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md): 3D Pocket, 3D Finish y Deburr. Para las pestañas en sí y lo que selecciona un clic, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (pulgadas en un documento en pulgadas) y los avances en mm/min (in/min). Los valores predeterminados siguientes son aquellos con los que empieza una operación de mecanizado recién creada: avance 1200, avance de penetración 300, fresado en concordancia activado, distancia de seguridad 25 por encima de la cara superior de la pieza en bruto, cota superior en la parte superior del modelo, cota inferior en la parte inferior del modelo, profundidad de pasada 5 y anchura de fresado 3. Una operación a la que se le ha cambiado el tipo conserva los números que ya tenía. Un 3D Pocket nuevo creado con una herramienta dimensiona su hélice de entrada a 0.4 x el radio de la herramienta, redondeado a 0.01 mm y limitado al radio de la herramienta. Sin herramienta, el radio inicial de la hélice es 1.

Los tres tipos trabajan a partir del propio modelo: el área en la que trabajan es la sombra del modelo vista desde arriba, y los niveles, las superficies y las aristas proceden de las facetas del modelo. Deburr puede reducir su conjunto de aristas con cadenas seleccionadas, como se describe más abajo. 3D Pocket y 3D Finish usan los ajustes Boundary (límite) de la pestaña Geometry (contención, desfase, límites adicionales) para trabajar un área más pequeña; **3D Pocket** admite además caras y aristas protegidas con **Do not touch** (mantiene los filos, el mango y el portaherramientas apartados de ellas en cada corte, entrada, elevación entre capas desfasadas, pasada de restos y enlace en avance rápido, a la distancia de seguridad configurada en **Clearance** más **Stock to leave**; se resaltan en la ventana gráfica mientras están seleccionadas). Deburr no tiene ningún área que delimitar.

**Cambio de archivo incompatible:** la protección Do not touch usa la versión 73 del formato de proyecto. Las compilaciones que solo leen la versión 72 o anteriores rechazan el archivo más nuevo en lugar de eliminar la protección. Los proyectos antiguos se cargan con la protección vacía. Conserve una copia antigua cuando necesite una compilación antigua.

En un amarre de fresado alineado con la pieza, **3D Pocket**, **3D Adaptive** y **3D Finish** leen el modelo, las alturas y los controles de área en el sistema de referencia de ese amarre. Allí se admiten las caras de origen seleccionadas y los controles Boundary (límite). Esto no habilita la inclinación del plano de la operación de mecanizado ni otros tipos sin verificar; estos siguen recibiendo rechazos que los nombran. Consulte [Amarres](@/guide/set-up/setups.md).

Cada tipo comprueba su herramienta: 3D Pocket corta con una fresa frontal plana, una fresa esférica o una fresa tórica; 3D Finish, con una fresa esférica (o, solo en su patrón Waterline, una fresa frontal plana o una fresa tórica); Deburr, con una fresa de achaflanar. Una herramienta incorrecta se rechaza con un mensaje que la nombra ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."; es decir, el mensaje dice de qué tipo es la herramienta y con cuál hace el corte esa operación de mecanizado), y a un documento sin ninguna herramienta adecuada se le indica que añada una a la biblioteca de herramientas.

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vista de pasadas de desbaste en niveles sucesivos alrededor de un modelo 3D.](../../../operation-paths.svg#Pocket3D)

**Para:** el desbaste de una pieza 3D nivel por nivel, desde Top Z hasta Bottom Z. En cada nivel, la herramienta vacía alrededor del material que sobresale por encima de él, de modo que los niveles siguen la forma del modelo en lugar de un único fondo plano. Elíjalo en lugar de 2D Pocket cuando la pieza sea una forma 3D, y deje creces para que las retire un acabado con 3D Finish.

**Selecciones:** no se necesita ninguna; hace el desbaste alrededor de todo el modelo. Las operaciones de mecanizado que lo preceden en el programa cuentan: solo da un corte donde el material de esas operaciones sigue en pie.

Una trayectoria de la herramienta de desbaste sobre el modelo completo vacía hasta el contorno de la pieza en bruto, incluido el material en bruto situado muy fuera de la silueta del modelo. En una entalla abierta por un lado, sobrepasa el borde abierto para no dejar una cresta del radio de la herramienta. Las demás piezas siguen protegidas; una trayectoria de la herramienta que dé un corte en una de ellas genera un aviso y no se puede postprocesar. Las áreas seleccionadas y las controladas por Boundary (límite) conservan los límites indicados. **3D Adaptive** usa esta misma trayectoria de la herramienta de desbaste con su estrategia adaptativa.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Profundidad de pasada | 5 |
| Alturas | Salto por debajo de la distancia de seguridad (Z para retirar la herramienta) | desactivado: cada enlace sube a la distancia de seguridad Clearance Z |
| Pasadas | Paso lateral | 3 |
| Pasadas | Exceso para mecanizar | 0 |
| Pasadas | Estrategia | Auto (Zigzag, Waterline, Adaptive, anillos de desfase) |
| Pasadas | La pasada empieza en | Auto (Inside, Outside: lo leen Waterline, los anillos desfasados (Offset rings) y los niveles de reserva de Adaptive) |
| Pasadas | Carga óptima (% de D) | aproximadamente 14.6 (lo usan Adaptive y los anillos desfasados (Offset rings)) |
| Pasadas | Método (solo Adaptive) | Espiral (trocoidal) |
| Pasadas | Capas desfasadas | desactivado |
| Pasadas | Desbaste de restos | desactivado |
| Pasadas | Optimización del avance | desactivado |
| Movimiento de aproximación / salida de la herramienta | Entrada | Hélice, radio según la herramienta (1 sin herramienta); también están disponibles Plunge, Ramp y Arc |
| Movimiento de aproximación / salida de la herramienta | Entre pasadas / Entre niveles | Mantener abajo / Plano a la distancia de seguridad |

Adaptive planifica cada nivel con una carga constante; un nivel que su planificador rechaza se corta con los anillos desfasados (Offset rings), y la trayectoria de la herramienta lo indica. El corte de ese nivel empieza sus anillos donde diga **Pass starts at** (Inside u Outside); con Auto mantiene el orden de los anillos desfasados, y una nota de la trayectoria de la herramienta nombra el lado. En Adaptive, **Method** permite elegir Spiral (espiral) o Trochoidal (trocoidal). Trochoidal vacía cada nivel con bucles que permanecen dentro del área de ese nivel. Los bucles entran mediante su propia hélice de mandrinado y se enlazan por el plano para retirar la herramienta, por lo que los ajustes de entrada (Entry) y de enlace no se leen en un nivel trocoidal. Un nivel que los bucles no pueden cortar se corta con el plan Spiral (en espiral), y la trayectoria de la herramienta nombra su Z. Las capas desfasadas (Offset shells) y el desbaste de restos (Rest roughing) mantienen los anillos desfasados. **Offset shells** permite que los anillos sigan la superficie del modelo entre niveles, de modo que una pared empinada se corta como con una estrategia Waterline en lugar de quedar escalonada. **Rest roughing** añade una serie final de pasadas a la mitad del escalón para lo que los niveles dejan en pie. **Feed optimization** reduce el avance en las mordidas más pesadas por debajo del avance programado (nunca por encima).

**El mayor paso lateral.** Un paso lateral mayor que el ancho que limpia la punta de la herramienta deja crestas entre las filas de Zigzag y Auto, o un resalte de material en el centro de los anillos de Waterline. Por eso el límite depende de la punta, y los anillos admiten la mitad del paso lateral de las filas:

| Herramienta | Zigzag y Auto | Waterline |
|---|---|---|
| Fresa frontal plana | el diámetro | la mitad del diámetro |
| Fresa tórica | la parte plana (el diámetro menos dos radios de esquina) o 0.6 del diámetro, el mayor de los dos | la mitad de eso |
| Fresa esférica | 0.6 del diámetro | 0.3 del diámetro |
| Fresa de plaquitas intercambiables con un ángulo de posición inferior a 90 grados | la parte plana en la punta: 48.4 mm para la fresa de planeado de 45 grados, aunque su diámetro declarado es de 60 mm | la mitad de la parte plana en la punta: 24.2 mm |

Una fresa esférica, o una fresa tórica con un radio de esquina grande, deja en su límite crestas de como máximo una décima parte de su diámetro.

Un paso lateral mayor se rechaza, y el mensaje lo nombra ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"; el paso lateral deja bandas que la herramienta no alcanza). Rotary Offset y Multi-Axis Rough tienen los mismos límites.

Cuando **3D Adaptive** recurre como reserva a los anillos desfasados (Offset rings), genera un aviso **Adaptive fell back to Offset rings** que cuenta uno por cada nivel (y área) de reserva. El estado de la página de la operación de mecanizado enumera cada nota de reserva debajo del aviso: las notas nombran cada área y por qué el planificador adaptativo no pudo cortarla. Por ejemplo, una capa desfasada mantiene los anillos desfasados porque los retornos elevados del plan adaptativo se comprueban sobre un plano. El aviso de reserva es informativo: **el postprocesado no se retiene**, porque los anillos aún se someten a verificación. Un aviso de colisión o de sobrecorte sí impide el postprocesado. Para cambiar el plan, examine el área nombrada, ajuste su estrategia o sus parámetros y vuelva a generar.

**Enlaces junto a sobrantes de la pieza en bruto.** Cuando una operación de mecanizado anterior ha dejado material de la pieza en bruto en una pared (por ejemplo, unas creces, o porque la herramienta era demasiado ancha para una esquina), un enlace que baja junto a esa pared no lo atraviesa en avance rápido. Baja en avance rápido hasta justo por encima del sobrante de la pieza en bruto y continúa con el avance de profundización, sobre la misma línea. Con una herramienta esférica o tórica, también cuenta la esquina de la herramienta: un avance rápido cuya esquina redondeada barrería el sobrante de la pieza en bruto junto a la pared se ejecuta de la misma manera, con avance de trabajo. Las notas de la trayectoria de la herramienta lo indican, y Verify rechaza, nombrándolo, un avance rápido a través de ese material que todavía quede en un programa.

**Rechazos habituales:** "nothing to cut: the model fills the pocket at every level" (no hay nada para el corte: el modelo llena la cajera en todos los niveles); "nothing left to cut - the operations ahead in the program already machined this area" (no queda nada para el corte: las operaciones de mecanizado anteriores del programa ya mecanizaron esta zona); "helix radius must be positive and at most the tool radius" (el radio de la hélice debe ser positivo y como máximo igual al radio de la herramienta); "optimal load must be in (0, 50] % of the tool diameter" (la carga óptima debe estar dentro del intervalo permitido, en porcentaje del diámetro de la herramienta); "retract plane sits inside the material" (el plano para retirar la herramienta está dentro del material).

Cuando queda espacio pero la fresa no cabe, el mensaje de rechazo indica el diámetro de la herramienta y las creces. Use una herramienta más pequeña o reduzca las creces solo si el trabajo lo permite. Esto es distinto de un modelo que llena todos los niveles, donde no hay nada que vaciar.

Antes de generar una Cajera 3D vertical, CamCraft comprueba si un mango más ancho o el portaherramientas llegarían a tocar material en **Bottom of Part Z**. El contacto también se rechaza. El mensaje nombra la herramienta y la banda de su mango o portaherramientas: suba Bottom of Part Z o use una herramienta de mayor alcance. Esta comprobación de profundidad es conservadora y no tiene en cuenta el espacio lateral ni el material eliminado anteriormente, por lo que un trabajo profundo puede ser rechazado incluso cuando parece haber holgura lateral.

Cajera 3D admite un punto de inicio y un punto de salida. Cada nivel desciende sobre su primer anillo en el punto más cercano al punto de inicio. Las filas en zigzag empiezan por su extremo más cercano. La operación de mecanizado termina sobre su último anillo en el punto más cercano al punto de salida. Una selección imposible se rechaza con un mensaje que la nombra. Adaptive y el desbaste de restos rechazan estas selecciones y las nombran en el mensaje.

Un nivel redondo en Adaptive usa la espiral corta. El ruido de redondeo del desfase en el contorno ya no produce un plan tres veces demasiado largo.

Una operación de mecanizado de restos (Cajera 3D, Desbaste multieje, o Cajera 2D o Adaptive 2D de restos) simula las operaciones anteriores en su tarea en segundo plano. La interfaz gráfica y las llamadas MCP siguen respondiendo mientras se prepara la operación.

Cuando una pasada se reanuda dentro de un nivel después de un salto por Retract Z o Clearance Z (por ejemplo, al otro lado de una isla), CamCraft comprueba si un movimiento de corte recto anterior, a esa profundidad o por debajo, ya pasó por el punto de reinicio y demuestra así que todo el disco de la herramienta está libre (los arcos no demuestran que el disco completo esté libre). Si no se demuestra que el disco completo está libre y **Entry** no es **Plunge**, CamCraft prueba estos descensos en este orden, sin cruzar un movimiento anterior ni profundizar en material sólido: el **Entry** propio de la operación de mecanizado (**Helix**, **Ramp** o **Arc**) desde el plano de corte superior; una rampa en zigzag a lo largo de la pasada (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); o una profundización recta (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Cuando **Entry** es **Plunge** con una herramienta de corte central, o cuando se demuestra que el disco completo está libre, el reinicio profundiza sin ninguna nota.

Si la herramienta tiene desactivada la opción **Centre cutting**, un reinicio de pasada dentro de un nivel comprueba además si los movimientos de corte anteriores, a esa profundidad o por debajo, despejaron el núcleo de la herramienta (a menos de la mitad del radio de la herramienta, o de un cuarto de su diámetro, del eje de reinicio). Cuando el núcleo todavía está en material sólido, CamCraft prueba una **Helix** o una rampa en zigzag a lo largo del primer corte y, si ninguna de las dos cabe, rechaza la operación de mecanizado y la nombra en el mensaje (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Cuando los cortes anteriores despejaron el núcleo, CamCraft sigue probando primero una **Helix** o una **Ramp** limpia; si ninguna cabe, no rechaza la operación y profundiza sobre el núcleo despejado con la nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Las caras seleccionadas limitan el vaciado.** Una Cajera 3D con una selección de caras vacía solo la huella de las caras seleccionadas, que se determina como lo hace Acabado 3D y se recorta a la región de mecanizado. Una selección que no puede limitar el vaciado se rechaza con un mensaje que la nombra, no se interpreta como el modelo completo: ninguna cara, una pared vista de canto a lo largo del eje de la herramienta, selecciones en varios modelos o una huella fuera del área de mecanizado. Una Cajera 3D sin selecciones, o aplicada a la entidad completa, vacía todo el modelo. En una cajera abierta al borde de la pieza, el corte sobrepasa su borde abierto, como en Cajera 2D; una entalla más estrecha que la herramienta se rechaza y se nombra en el mensaje.

**Una herramienta que no es de corte central (una fresa de planeado).** CamCraft entra en cada nivel, en este orden: desde el vacío, fuera de la pieza, y después con un avance lateral hacia dentro; si no, con una rampa; nunca con una profundización en metal. Una Cajera 3D del modelo completo entra en cada nivel mediante una profundización en vacío fuera de la pieza en bruto con todas las herramientas de este tipo, en los planes Adaptive, y en Offset rings y Waterline iniciados con **Outside**. **Stock to leave** ensancha esa banda en vacío, de modo que la entrada en un nivel sigue siendo en vacío cuando se dejan creces en la pieza en bruto. Dentro de un nivel, un reinicio de pasada después de una elevación baja primero en el extremo más cercano, a no más de un diámetro de herramienta, de un corte recto anterior, donde el disco ya está despejado, y avanza desde allí; cuando no se demuestra que exista tal extremo, se aplica la regla de entrada anterior. Un enlace de unión o de reinicio nunca cruza un avance ya realizado a la profundidad del nivel. La herramienta también puede profundizar donde las operaciones anteriores del programa (o la fase de restos de la propia operación de mecanizado, en su pasada basta) han despejado todo lo que queda bajo su disco, de modo que una fresa de planeado que hace el acabado después de un desbaste baja directamente donde el desbaste eliminó la pieza en bruto, en lugar de entrar en rampa desde arriba.

En los niveles de Offset rings y Waterline iniciados con **Outside**, en un anillo al que se llega desde el espacio en vacío junto a la pieza en bruto se entra por el lado: la herramienta baja en vacío junto a la pieza en bruto y entra en línea recta, con un movimiento de aproximación desde el borde más cercano de la pieza en bruto, en lugar de una rampa o una hélice. El movimiento de aproximación solo se usa cuando se demuestra que está libre respecto a todo el contorno de la pieza en bruto y no cruza el propio corte del nivel; si no, el anillo conserva la entrada descrita anteriormente. Los anillos de estos niveles se postprocesan como arcos ajustados, no como muchas líneas cortas.

Con **Entry positions (pre-drilled)** activado, cada nivel de la escalera simple profundiza en línea recta por un agujero comprobado de un Taladrado anterior en el mismo amarre; consulte [Entrada pretaladrada](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Niveles Waterline del desbaste de cajera 3D de CamCraft que eliminan la pieza en bruto por encima de una superficie curva en forma de cúpula](../../../images/guide/op-3d-pocket-roughing.png)

## Acabado 3D

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vista de pasadas de acabado paralelas que siguen una superficie curva.](../../../operation-paths.svg#Finish3D)

**Para:** el acabado de superficies 3D con una fresa esférica, con una tolerancia indicada. Un solo tipo reúne todos los patrones de acabado; elija el patrón según el terreno. Úselo después de que una Cajera 3D haya desbastado la pieza.

**Selecciones:** no se necesita ninguna; la trayectoria de la herramienta cubre todo el modelo. Con los ajustes de límite, la trayectoria de la herramienta del modelo completo se recorta a la zona, y sale de ella y vuelve a entrar a través del plano de distancia de seguridad.

**Do not touch** en **Geometry > Boundary > Boundaries** también protege caras del modelo o cadenas de aristas en Acabado 3D. Elija **Pick protected**, seleccione los elementos, elija **Done**, defina **Clearance** y después **Apply**. CamCraft restringe el área de acabado para que el conjunto completo de la herramienta (filos, mango y portaherramientas) se mantenga apartado desde las profundidades de corte hasta el plano de distancia de seguridad. La distancia de seguridad se suma a un valor positivo de **Stock to leave**. La comprobación final incluye cortes, entradas, elevaciones y enlaces en avance rápido; una trayectoria de la herramienta insegura se rechaza y no se puede enviar al postprocesado. Los elementos protegidos permanecen resaltados mientras la operación de mecanizado está seleccionada.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Alturas | Top Z / Bottom Z | parte superior del modelo / parte inferior del modelo: el plano del primer anillo y el del último nivel |
| Alturas | Salto por debajo de la distancia de seguridad (Z para retirar la herramienta) | desactivado |
| Pasadas | Patrón | Parallel |
| Pasadas | Altura de cresta | 0.05 |
| Pasadas | Tolerancia de cuerda | Auto: un cuarto de la altura de cresta |
| Pasadas | Paso lateral | Auto: a partir de la altura de cresta y la herramienta, según la ley de crestas |
| Pasadas | Paso mínimo | Auto |
| Pasadas | Rampa entre líneas / Entradas de anillo en rampa | desactivado / desactivado |
| Pasadas | Ángulo de rampa (al usar rampa) | 45° |
| Pasadas | Paso lateral en zonas empinadas (solo Steep and shallow) | Auto |
| Pasadas | Bola de referencia (solo Pencil) | Ninguna: todas las esquinas cóncavas |
| Avances | Primero la pasada de límite (solo Parallel) | desactivado |
| Avances | Avance de límite (con la pasada de límite) | Auto: el avance de la operación de mecanizado |

**Boundary pass first** realiza una pasada a lo largo del borde de la trama Parallel antes de sus líneas, con el valor de **Boundary feed**. Así, cada línea empieza en material que la pasada ya ha cortado, por lo que solo toma su paso lateral. La pasada sigue el rectángulo que rodea las líneas de la trama. Tiene estas limitaciones:

- Solo funciona con el patrón Parallel. Todos los demás patrones se rechazan mientras la casilla está activada.
- Necesita una herramienta de punta esférica. Una fresa frontal plana o una fresa tórica se rechaza mientras la casilla está activada.
- El rectángulo debe ser el borde de la zona de corte de las líneas. Una zona redonda o en forma de L, o una dirección girada respecto a los lados de la zona, se rechaza: la pasada dejaría una parte del borde sin cortar. El mensaje indica el punto al que no llega la pasada.
- Los puntos de inicio y de salida se rechazan mientras la casilla está activada.
- Los ajustes de límite, las caras seleccionadas y los elementos **Do not touch** recortan la pasada como cualquier otro movimiento. La pasada no sigue el borde que crean. Si recortan el raster, la operación de mecanizado se rechaza mientras la casilla esté activada: relájelos o desactive la casilla.

Desactive la casilla para generar la operación de mecanizado sin la pasada.

**Chord tolerance** limita el error cuando las líneas y los arcos ajustados siguen el modelo. Es independiente de **Cusp height**, que controla la separación de las pasadas. La fila está oculta para Pencil, Corner y Geodesic, que no usan este ajuste.

En los patrones que añaden anillos de pared después de las pasadas de poca pendiente, **Passes > Steep flanks** tiene como valor predeterminado **Waterlines**. Seleccione **Leave uncut** (`waterlines: false`) para omitir los anillos en los flancos con una pendiente de más de 45°. La operación de mecanizado avisa de que los flancos empinados quedan sin mecanizar. Compruebe la pieza en bruto restante antes de la siguiente operación de mecanizado. La generación rechaza la operación de mecanizado si no hay ningún corte de poca pendiente. Waterline, Blend y Morph requieren los anillos.

**Fill openings** está en **Off** de forma predeterminada: la trayectoria de la herramienta sigue el modelo, con sus agujeros incluidos. Si le asigna una anchura, los agujeros cerrados y las cajeras en los que no puede entrar un disco de esa anchura se cubren con una tapa a la altura de su borde, de modo que las pasadas pasan por encima y sus paredes quedan sin mecanizar. La tapa sigue la superficie circundante a través de la abertura, por lo que las pasadas se mantienen suaves sobre ella. Cuando el borde es demasiado alto, demasiado ancho o tiene muy pocos puntos para ese ajuste, la abertura conserva una tapa plana, y la nota de la trayectoria de la herramienta indica cuántas quedaron así. La detección de sobrecortes sigue usando el modelo real. Geodesic, Pencil y Corner no pueden rellenar aberturas y se rechazan con un mensaje que los nombra; desactive **Fill openings** o elija otro patrón.

Con **Ramp ring entries** activado, una rampa de anillo que no se puede crear hace que se rechace la operación de mecanizado; no se sustituye por una penetración recta, porque nada demuestra que esa penetración evite la pieza en bruto restante. El mensaje de rechazo indica la altura de la rampa rechazada ("ramp entry at z ... refused" (entrada en rampa en z rechazada)). Use una aproximación libre comprobada u otra estrategia de acabado.

**Gap link** (`gap_link`) elige cómo 3D Finish cruza un hueco entre tramos de superficie. **Jump**, el valor predeterminado, mantiene el salto con retirada de la herramienta. **Straight** intenta un enlace en avance a las alturas de la punta de los tramos y comprueba la bola barrida contra el modelo. Cuando esa línea produciría un corte en el modelo, CamCraft mantiene el enlace Jump. Por tanto, Straight no garantiza un avance continuo en todos los huecos. Esta opción se aplica a los tramos del raster; los anillos geodésicos mantienen sus saltos. Los proyectos antiguos conservan Jump.

Con **Hop below clearance (Retract Z)** activado, un enlace entre dos anillos del mismo nivel hace su recorrido a la altura de retirada de la herramienta. CamCraft comprueba ese enlace contra el modelo con la bola barrida. Si el enlace fuera a tocar el modelo, hace el recorrido a la altura de la distancia de seguridad. Solo cambia la altura de ese enlace. Un enlace que no toca el modelo mantiene la altura de retirada de la herramienta. El descenso al siguiente anillo se comprueba desde la altura que usa el enlace.

Con una fresa esférica no hay profundidad de pasada: los niveles bajan 2 x sqrt(radio de la herramienta x Cusp height), de modo que la cresta bajo la bola es aproximadamente igual a Cusp height (algo mayor con un Cusp height grueso).

**Fresa frontal plana o fresa tórica (solo Waterline).** Elija el patrón Waterline e indique un valor de **Stepdown**. Cada nivel desde Top hasta Bottom se mecaniza en bucles completos alrededor de la pieza con movimientos rectos, planificados con la forma propia de la fresa, por lo que las zonas de poca pendiente entre niveles conservan marcas de escalón. La herramienta no se desplaza en avance rápido por debajo de 1 mm sobre la parte superior del modelo y de la pieza en bruto, y desde ahí baja y sube en avance. Los niveles se planifican sobre la retícula importada y se comprueban contra ella, igual que los de la fresa esférica: una retícula STEP predeterminada puede quedar hasta 0.005 mm por dentro de la superficie real, así que una trayectoria de la herramienta que no toca la retícula puede penetrar hasta esa distancia en el CAD. Verify comprueba si estos cortes producen sobrecortes con la fresa real y mide el material que dejan. Las marcas de escalón entre niveles aparecen como una nota de cresta y no bloquean el postprocesado, de modo que un Waterline limpio pasa al postprocesado. El material que queda en un rincón más cerrado que la fresa se indica ("... mm left near move <n> where the flat or bull-nose cannot form the model" (queda material cerca de un movimiento donde la fresa plana o tórica no puede formar el modelo)) y bloquea el postprocesado: use una herramienta cuyo radio se ajuste al rincón. Todos los demás patrones rechazan estas herramientas con un mensaje que las nombra. Fill openings, las entradas en rampa, los enlaces rectos de huecos, una tolerancia de cuerda indicada, los controles de área, las caras seleccionadas, los elementos 'Do not touch' y las selecciones de inicio o de salida también se rechazan para ellas con un mensaje que los nombra.

![Pasadas paralelas de acabado 3D de CamCraft que fluyen suavemente sobre una cúpula esférica con una fresa esférica](../../../images/guide/op-3d-finish-parallel.png)

Los patrones, en el orden en que aparecen en la lista Pattern:

- **Waterline:** anillos a nivel solo en las paredes.
- **Parallel**, **Parallel - multi**, **Scallop:** primero líneas sobre las zonas planas (a lo largo de un eje, de ambos ejes o de las diagonales) y después los anillos mecanizan las paredes. **Ramp** es Parallel con las entradas inclinadas siempre activadas.
- **Radial**, **Spiral**, **Morphed spiral:** cuerdas que pasan por el centro, una sola curva en espiral hacia dentro, o esa curva espaciada según la pendiente que hay debajo.
- **Contour**, **Project:** bucles concéntricos del contorno del modelo, o ese contorno proyectado hacia arriba sobre la superficie.
- **Steep and shallow:** los anillos no entran en las zonas de poca pendiente, y las paredes tienen su propia separación (Steep stepover).
- **Blend:** las líneas se quedan con las zonas planas y los anillos con todos los tramos en zonas de más de 30 grados, de modo que la franja de hasta 45 grados recibe el corte de ambos y se elimina el escalonado del borde.
- **Flat:** solo los fondos.
- **Pencil**, **Corner:** a lo largo de cada rincón cóncavo, limpiando lo que deja allí una bola de referencia más gruesa (Pencil) o la propia bola de la operación de mecanizado (Corner).
- **Geodesic:** anillos que avanzan desde el borde abierto del modelo a lo largo de la superficie. Un sólido cerrado no tiene borde abierto y se rechaza.
- **Morph:** los anillos de Waterline más una guía a media altura entre cada par de niveles.
- **Flow:** líneas a lo largo de la veta propia de la superficie; en zonas sin veta se convierten en el raster recto.

**Rechazos habituales:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (la operación de acabado necesita una herramienta que sea una fresa esférica); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (la herramienta es una fresa frontal plana y el patrón Parallel realiza el corte con una fresa esférica: elija el patrón Waterline e indique su profundidad de pasada, o use una fresa esférica); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (con una fresa frontal plana, Waterline baja una cantidad indicada: defina la profundidad de pasada); "3D finish tolerance ... mm reaches the scallop ceiling" (la tolerancia de acabado alcanza el máximo de cresta); "no surface reaches within one ball radius of the requested depths" (ninguna superficie llega a menos de un radio de bola de las profundidades solicitadas); "... needs ... levels (cap ...): refine the spacing or the tolerance" (se necesitan demasiados niveles: ajuste la separación o la tolerancia); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (el raster necesita demasiadas líneas: aumente la separación lateral o la tolerancia); "geodesic needs an open boundary to march from - this model is a closed shell" (Geodesic necesita un límite abierto desde el que avanzar; este modelo es una envolvente cerrada); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (el acabado de zonas planas no encontró ningún fondo plano dentro de una tolerancia en las profundidades programadas); "pencil reference diameter ... does not exceed the op's ball" (el diámetro de referencia de Pencil no supera la bola de la operación de mecanizado).

3D Finish admite un punto de inicio y un punto de salida. Estos eligen la esquina del raster Parallel donde comienza el corte y donde termina su última pasada. Una selección que el raster no puede respetar se rechaza con un mensaje que la nombra. Una pasada de acabado que termina en una pared puede retirar la herramienta: la comprobación ya no interpreta esa retirada de la herramienta como un movimiento rápido dentro de la pieza.

<a id="deburr"></a>

## Desbarbado

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vista de una trayectoria de la herramienta que sigue las aristas expuestas de un modelo 3D.](../../../operation-paths.svg#Deburr)

**Para:** matar las aristas expuestas del modelo con una fresa para achaflanar: el borde de un modelo abierto o una arista convexa donde se unen dos caras. El cono se apoya sobre la arista matada. Elíjalo en lugar de 2D Chamfer para matar ligeramente las aristas propias del modelo a cualquier altura; elija 2D Chamfer para un chaflán de anchura y ángulo indicados en las aristas seleccionadas.

**Selecciones:** las cadenas de aristas seleccionan solo las aristas expuestas de esas cadenas. Con un modelo completo, o con selecciones que no contienen ninguna cadena de aristas, Desbarbado encuentra las aristas automáticamente. Las selecciones de caras designan el modelo; no limitan el recorrido a esa cara. Los ajustes de límite se rechazan: no hay ningún área que delimitar. El dimensionado y el número de pasadas están en Geometry; no hay una pestaña Passes ni Lead in / Lead out independiente.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Modo de matado | Anchura constante (o Profundidad constante) |
| Geometría | Anchura del matado | 0.5; se muestra en el modo Anchura constante |
| Geometría | Profundidad de matado | 0.25; se muestra en el modo Profundidad constante |
| Geometría | Perfil de matado | Chaflán (Redondeo se rechaza con la fresa para achaflanar actual) |
| Geometría | Número de pasadas | 1 (1 a 100) |
| Geometría | Ángulo mínimo de arista | 40 grados para una operación de mecanizado nueva |
| Geometría | Omitir agujeros redondos | desactivado; diámetro mínimo y máximo de agujero opcionales |
| Geometría | Aristas inalcanzables | Skip with note (o Refuse) |
| Alturas | Z superior de ventana / Z inferior de ventana | parte superior del modelo / parte inferior del modelo |
| Avances | Avance / Avance de penetración | 1200 / 300 |

En **Geometry**, **Constant width** mantiene el **ancho de cuerda** del chaflán a través de la arista. **Constant depth** mantiene la profundidad perpendicular desde la arista original hasta la cara del chaflán. Ninguno de los dos es un desfase directo en Z de la punta de la herramienta: CamCraft halla los contactos del cono con las dos caras adyacentes. Un borde abierto usa una segunda cara virtual ortogonal. Una cara sin un contacto válido con el cono se rechaza en lugar de asignarle un corte aproximado.

Por ejemplo, una cuerda de 0.5 mm en una arista de 90 grados tiene una profundidad de matado perpendicular de 0.25 mm. Ajuste **Number of passes** a 2 para llegar a ese matado en dos escalones del mismo tamaño, desde poco profundo hasta el tamaño completo. En cada pasada se retira la herramienta hasta la distancia de seguridad antes de volver a entrar. **Constant width** omite las cuñas más agudas que 30 grados; **Constant depth** omite las cuñas más planas que 150 grados. Las notas de la trayectoria de la herramienta informan de estas aristas omitidas.

Los planos **Window Top Z / Window Bottom Z** limitan la punta de la herramienta, no la propia arista. Una arista que sale de la ventana se recorta a lo largo de su propia línea. Todas las pasadas deben caber: "a pass leaves the tip window" (una pasada se sale de la ventana de la punta) significa que hay que ampliar la ventana o usar menos pasadas. **Round** sigue sin estar disponible con una fresa de chaflanar de cono en punta viva: "a Round break profile needs a ball-tipped cutter" (un perfil de rotura de redondeo necesita una fresa de punta esférica); elija **Chamfer**.

**Cambio de archivo incompatible:** la versión 76 del formato de proyecto guarda el nuevo dimensionado del matado. Al cargar un desbarbado (Deburr) de la versión 75 o anterior, su anchura antigua se multiplica por sqrt(2), lo que convierte el antiguo retranqueo en anchura de cuerda en una arista de 90 grados, y se selecciona una sola pasada de chaflán (Chamfer) de anchura constante (Constant width). Por ejemplo, una anchura antigua de 0.5 mm pasa a ser de unos 0.7071 mm. Las compilaciones anteriores no pueden leer el formato de proyecto más reciente; conserve una copia antigua si la necesita y vuelva a generar el desbarbado para comprobar sus contactos reales con las caras antes del postprocesado.

En Geometry, **Exclude the picked edges** añade las cadenas de aristas seleccionadas a la lista de exclusión. Las aristas excluidas se quedan vivas, incluso cuando también están seleccionadas para el corte. Si falta una cadena excluida, se produce un rechazo cuyo mensaje la nombra.

El ángulo mínimo de arista quita del conjunto automático de aristas los pliegues convexos poco pronunciados. El filtro de agujeros deja sin cortar los bordes de los agujeros redondos reconocidos que estén dentro del intervalo de diámetros indicado. Estos dos filtros no quitan una arista seleccionada explícitamente. Cada grupo omitido genera una nota de la trayectoria de la herramienta. Los archivos antiguos sin ángulo mínimo mantienen cero grados, por lo que su conjunto automático de aristas no cambia. Una selección de cadenas de aristas guardada ahora limita el corte a esas aristas y debe regenerarse una vez.

**Unreachable edges** determina qué se hace con las aristas más empinadas de lo que el cono puede alcanzar. **Skip with note** las deja e informa del número de aristas omitidas. **Refuse** detiene la generación, indica el número y no deja ninguna trayectoria de la herramienta. Las aristas fuera de la ventana de altura no cuentan. Lea las notas antes del postprocesado.

**Rechazos habituales:** "Deburr rides its cone over the edge - it needs a chamfer mill" (el desbarbado apoya su cono sobre la arista: necesita una fresa de chaflanar); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (el matado llega ... mm flanco arriba del cono; la herramienta tiene ... mm de ranura helicoidal); "deburr found no exposed edge inside the programmed window" (el desbarbado no encontró ninguna arista expuesta dentro de la ventana programada); "deburr clearance plane below the window top - the plunge would start inside the cut" (el plano de la distancia de seguridad del desbarbado está por debajo de la parte superior de la ventana: la penetración empezaría dentro del corte).

El desbarbado (Deburr) admite un punto de inicio y un punto de salida. El corte empieza por la cadena más cercana al punto de inicio, desde su extremo más próximo. El corte de la cadena más cercana al punto de salida se hace en último lugar. Una selección imposible se rechaza con un mensaje que la nombra. Esto incluye un punto de inicio y un punto de salida en la misma cadena cuando quedan otras cadenas.

## En un modelo de fidelidad reducida

Un modelo STEP importado con menos finura de la que promete el importador se marca como de fidelidad reducida. Las operaciones de cajera 3D Pocket y de acabado 3D Finish se siguen comprobando contra él, con sus tolerancias ajustadas en la medida en que es más basto: de forma más estricta, nunca más laxa. Cuando el exceso consume por completo una tolerancia (en 3D Finish, su propia altura de cresta, Cusp height), el postprocesado rechaza la operación de mecanizado: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (el modelo se importó con demasiada poca finura para verificarlo; vuelva a importarlo con un mayor presupuesto de facetas STEP). Las comprobaciones del desbarbado (Deburr) todavía no tienen en cuenta el exceso, por lo que se rechaza en cualquier modelo de fidelidad reducida: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (este tipo de operación de mecanizado no se puede verificar contra él; vuelva a importarlo con un mayor presupuesto de facetas STEP).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
