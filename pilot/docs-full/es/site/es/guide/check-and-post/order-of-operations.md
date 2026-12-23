+++
title = "Orden de las operaciones de mecanizado"
description = "Cómo secuenciar las operaciones de mecanizado de un trabajo y cómo CamCraft le ayuda a comprobar el orden de operaciones."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

El orden de operaciones de un programa es una decisión de mecanizado y una de las principales competencias en CAM. Las mismas operaciones de mecanizado en otro orden pueden cortar más rápido, sujetar mejor, dejar un acabado más fino o romper una herramienta. CamCraft postprocesa las operaciones de mecanizado en el orden en que las muestra el navegador, así que el orden de operaciones que usted elige es el que ejecuta la máquina.

## Principios y sus motivos

- **Primero el refrentado.** El refrentado crea una superficie de referencia plana y una Z conocida. Todas las profundidades posteriores se miden desde una superficie que usted ha cortado, no desde un corte basto de sierra.
- **Desbaste antes del acabado.** El desbaste retira la mayor parte del material y deja un exceso para mecanizar uniforme. La pasada de acabado corta después con una carga ligera y constante, lo que mantiene estables la flexión y el desgaste de la herramienta y homogénea la superficie.
- **Cortes pesados mientras la pieza es rígida.** Retire el grueso del material mientras la pieza en bruto sigue siendo un bloque sólido. Las paredes delgadas, las nervaduras altas y los salientes pequeños van al final, porque una vez que quedan aislados flexionan, vibran y pueden moverse bajo el corte.
- **Primero las herramientas grandes y después las pequeñas para lo que hayan dejado.** Una fresa grande desbasta rápido, pero no puede entrar en las esquinas cerradas. Después, una más pequeña limpia solo lo que queda, por lo que pasa poco tiempo cortando y sufre menos desgaste.
- **Agujeros por etapas.** Primero puntee o centre para que la broca arranque sin descentramiento; después taladre y, a continuación, escarie, mandrine o rosque (con macho de roscar o con fresa de roscar). Que convenga taladrar antes o después de una cajera en el mismo punto depende de la evacuación de viruta y de la salida de la broca: si se taladra primero, la fresa de la cajera dispone de un taladro previo; si se taladra después, la broca encuentra un fondo plano en lugar de uno interrumpido.
- **Chaflanes y desbarbado al final.** Mate una arista solo después de terminar las caras que la forman; de lo contrario, la siguiente pasada deja una rebaba nueva o elimina el chaflán.
- **Cambios de herramienta frente a agrupación por característica.** Hacer juntas todas las operaciones de mecanizado de una herramienta ahorra cambios de herramienta. Hacer juntas todas las operaciones de mecanizado de una característica puede ahorrar reposicionamientos y mantiene próximos en el tiempo el desbaste y el acabado de esa característica. Ninguna opción gana siempre: prefiera menos cambios, salvo que la pieza se mueva o se enfríe entre las pasadas que deben coincidir.
- **Agrupe por amarre.** Haga en el primer amarre todo lo que el segundo necesite para sujetar y posicionar la pieza: una cara de referencia limpia como superficie de referencia, una arista escuadrada, un mandrinado de posicionamiento. Consulte [Amarres](@/guide/set-up/setups.md).
- **Torneado.** Haga el refrentado del extremo, el desbaste exterior, el acabado exterior, las gargantas y la rosca, y después tronce. Haga los trabajos interiores (taladrado y mandrinado) antes de que la pieza quede debilitada por gargantas profundas o un voladizo largo.
- **Multieje.** Agrupe las pasadas que comparten un ángulo de inclinación o de indexación, y ordene las posiciones indexadas de modo que el recorrido del eje rotativo sea el menor posible.

Son costumbres, no leyes. Una pieza delgada y larga puede quedar mejor si se hace su acabado a mitad del programa para mantenerla rígida, y un material blando puede no necesitar ningún acabado aparte. Decida según la pieza que tenga delante.

## Cómo ayuda CamCraft con el orden de operaciones

### Reordenar

Arrastre una operación de mecanizado en el navegador para moverla, o llame a la herramienta MCP `reorder_operation` para moverla antes o después de otra operación de mecanizado del mismo amarre. Ambas vías ejecutan el mismo comando reversible, así que un solo deshacer revierte el movimiento. Mover una operación de mecanizado a otro amarre se rechaza: la operación de mecanizado pertenece a un amarre, así que créela allí.

El orden de operaciones se guarda con el proyecto y es el único orden del programa. El postprocesado lo lee, igual que la simulación y el material restante, así que lo que ve en el navegador es lo que se postprocesa y se simula. Consulte [Postprocesado](@/guide/check-and-post/posting.md).

### Las operaciones de mecanizado posteriores ven las anteriores

Sobre los tipos de operación de mecanizado en sí, consulte [Operaciones de mecanizado](@/guide/operations/_index.md).

CamCraft va cortando la pieza en bruto según el orden de operaciones del programa, así que cada operación de mecanizado ve el material que dejaron las anteriores:

- **3D Pocket** tiene una opción **Rest roughing**: una escalera de cierre que corta lo que las pasadas por niveles dejaron sin cortar, con la mitad del paso.
- Las comprobaciones de alcance y de portaherramientas de **Drill** leen la superficie que dejan las operaciones de mecanizado anteriores del amarre. Un taladrado posterior a una cajera se evalúa contra el fondo de la cajera, no contra la cara superior original de la pieza en bruto.
- Un amarre nuevo puede tomar su pieza en bruto de lo que deja el amarre anterior, de modo que la verificación, el mecanizado de restos y las comprobaciones del utillaje de ese amarre ven la pieza mecanizada. Consulte [Traspasar la pieza en bruto al amarre siguiente](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Por eso, mover una operación de mecanizado puede cambiar lo que hace otra. Después de reordenar, regenere las operaciones de mecanizado posteriores a ella y compruebe el resultado.

### Rechazos que dependen del orden de operaciones

CamCraft prefiere rechazar antes que cortar con un programa erróneo (consulte [Interpretar un rechazo](@/guide/reference/refusals.md)). Algunos rechazos se derivan del orden de operaciones, porque evalúan la herramienta contra el material que existe en ese momento:

- Una broca cuya ranura helicoidal no llega al fondo del agujero se rechaza con un mensaje como "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (la herramienta ... la ranura helicoidal llega hasta ... mm; más allá, el mango entra con el avance en la pieza en bruto sin cortar (una colisión)). Como la comprobación lee la pieza en bruto de las operaciones de mecanizado anteriores, mover el taladrado detrás de una cajera que ha bajado la superficie puede eliminar el rechazo, y moverlo delante de la cajera puede hacerlo reaparecer.
- Un mango o un portaherramientas que queda en vacío, porque una operación de mecanizado anterior del amarre ha retirado el material de esa zona, no se rechaza. CamCraft vuelve a contrastar cada rechazo de mango o de portaherramientas con lo que dejaron en pie las operaciones de mecanizado anteriores, como hace con los movimientos de avance rápido y las profundizaciones. El rechazo se mantiene para un movimiento rápido, un movimiento inclinado y el primer movimiento de un ciclo fijo, y también en todos los casos en que no se puede leer el material anterior. Un portaherramientas sobre material que sigue en pie se sigue rechazando.
- Un macho de roscar se evalúa en el núcleo de su rosca. Un macho de roscar cuyo paso es demasiado grande para dejar núcleo se rechaza con un mensaje que lo nombra ("tap leaves no thread core" (el macho de roscar no deja núcleo de rosca)).

El orden de operaciones también se evalúa. Un macho de roscar o una fresa de roscar se contrasta con la pieza en bruto que deja la parte del programa que lo precede: un agujero que ninguna operación de mecanizado anterior del amarre haya abierto a suficiente profundidad se rechaza con un mensaje que lo nombra ("the hole at (x, y) is not drilled yet" (el agujero en (x, y) aún no está taladrado)). Secuencie el punteado, el taladrado y después la rosca con fresa o con macho, y use la simulación para confirmarlo.

Un agujero pasante puede salir al vacío por debajo de la pieza. Cuando la broca ha atravesado una orejeta hasta un hueco, como el hueco entre las dos orejetas de una horquilla o el espacio en vacío bajo un voladizo, el macho de roscar o la fresa de roscar puede bajar hasta ese hueco. La comprobación lee el material que las operaciones de mecanizado anteriores han dejado realmente sobre el agujero, no solo la superficie superior. La pieza en bruto que ninguna broca ha abierto se sigue rechazando.

### La simulación como comprobación

Antes de postprocesar, recorra paso a paso **Simulate** en el orden de operaciones del programa, y use **Deviate** para ver dónde queda material o dónde el programa ha cortado en la pieza. Un orden erróneo suele manifestarse primero ahí: una herramienta que corta en vacío, una pasada de acabado que encuentra un resalte grueso, una broca que entra en la pieza en bruto sin cortar.

## Un ejemplo práctico

Una placa pequeña, de 80 x 50 x 20 mm, con una cajera, cuatro agujeros pasantes y una arista exterior achaflanada. Un primer borrador, en el orden en que se crearon las operaciones de mecanizado:

| # | Operación de mecanizado | Herramienta |
|---|---|---|
| 1 | Chaflán de la arista exterior | Fresa de chaflanar de 90 grados |
| 2 | Cajera (acabado, profundidad total) | Fresa frontal de 6 mm |
| 3 | Taladrado de cuatro agujeros | Broca de 8 mm |
| 4 | Refrentado de la cara superior | Fresa de planeado de 50 mm |
| 5 | Cajera (desbaste) | Fresa frontal de 12 mm |

Después de cambiar el orden con el navegador (o con `reorder_operation`):

| # | Operación de mecanizado | Herramienta |
|---|---|---|
| 1 | Refrentado de la cara superior | Fresa de planeado de 50 mm |
| 2 | Cajera (desbaste) | Fresa frontal de 12 mm |
| 3 | Cajera (acabado) | Fresa frontal de 6 mm |
| 4 | Taladrado de cuatro agujeros | Broca de 8 mm |
| 5 | Chaflán de la arista exterior | Fresa de chaflanar de 90 grados |

Por qué el segundo orden de operaciones es mejor:

- El refrentado pasa al principio, de modo que todas las profundidades posteriores se miden desde la parte superior obtenida con el corte.
- La cajera se divide en desbaste y después acabado. La fresa grande retira la mayor parte del material y la pequeña solo limpia y hace el acabado, en lugar de que la fresa pequeña lo haga todo.
- Los agujeros van después de la cajera, de modo que la broca no se ve interrumpida por una pared de cajera en desbaste y su alcance se comprueba respecto a la superficie que existe en ese momento.
- El chaflán va al final, una vez terminado el acabado de la cara superior y de las aristas de la cajera que achaflana, para que ninguna pasada posterior deje rebaba en él.
- Las herramientas grandes trabajan primero y el acabado delicado se hace al final.

Para pasar de la primera lista a la segunda, mueva "Planeado de la cara superior" y la cajera de desbaste al principio, después la cajera de acabado y el taladrado, y "Chaflán del borde exterior" al final. A continuación, simule y compruebe el resultado antes de postprocesar.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
