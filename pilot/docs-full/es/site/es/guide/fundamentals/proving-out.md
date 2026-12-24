+++
title = "Validar un programa"
description = "Simulación, verificación y qué significan sus rechazos, la marcha en vacío, la ejecución bloque a bloque y la comprobación de la primera pieza."
weight = 7
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Los principios

Un programa es la afirmación de que una trayectoria de la herramienta es segura y elimina el material correcto. Valídelo por etapas, cada una más barata que una colisión:

1. **Simulate** el corte de la pieza en bruto y compare el resultado con el modelo.
2. **Marcha en vacío** en la máquina, con el husillo parado y la herramienta muy por encima de la pieza (por ejemplo, con el corrector en Z elevado), observando toda la trayectoria de la herramienta por si ocurre algo inesperado.
3. **Ejecute bloque a bloque** los primeros cortes: una línea cada vez, con los potenciómetros de avance y de avance rápido reducidos, una mano en la parada y vigilando la distancia restante.
4. **Primera pieza.** Haga el corte de una pieza, mídala y solo entonces fabrique el lote.

El software comprueba los datos del modelo, de la pieza en bruto, de la herramienta y de la máquina que se le han dado. No puede ver una brida que usted haya olvidado introducir ni una longitud de herramienta incorrecta.

## Qué hace CamCraft

- **Simulate** reproduce el programa sobre la pieza en bruto. **Deviate** colorea las zonas donde queda material o donde el programa hizo un corte en la pieza, y **Frame rest** y **Frame gouge** van al peor punto de cada caso. **Paths** muestra juntas las trayectorias de la herramienta almacenadas en caché.
- **Verify** se ejecuta en **Post**. Escribe el programa solo cuando todas las operaciones de mecanizado están generadas y actualizadas, ninguna tiene una advertencia bloqueante y el programa completo cumple lo siguiente: no hay sobrecorte en la pieza, ningún movimiento golpea un utillaje, ningún avance rápido atraviesa la pieza en bruto y ningún movimiento supera un límite declarado por la máquina montada. Consulte [Postprocesado](@/guide/check-and-post/posting.md).
- **Qué significa un rechazo.** El mensaje nombra la operación de mecanizado y el problema. Un rechazo por sobrecorte significa que la fresa simulada eliminó material del modelo; un rechazo por advertencia nombra los movimientos señalados, que aparecen marcados en la ventana gráfica. La tabla de los mensajes habituales está en [Interpretar un rechazo](@/guide/reference/refusals.md) y [Resolución de problemas](@/guide/reference/troubleshooting.md).
- **Por qué rechazar en lugar de advertir.** Una advertencia en un cuadro de diálogo se acepta sin leerla y el programa se postprocesa de todos modos. Cuando el resultado pudiera llevar la herramienta contra la pieza o contra un utillaje, CamCraft no escribe nada y deja intacto cualquier archivo existente. Las notas informativas se muestran en la operación de mecanizado sin retener el postprocesado. Algunos ejemplos son la calidad de las crestas, la distancia de búsqueda del palpador, el alcance de las ranuras helicoidales, la elección de la entrada y la inmersión de la fresa. Lea estas notas antes de cortar; una nota no sustituye las comprobaciones de colisión.
- **"Not judged" (sin evaluar) no significa "fine" (correcto).** Una búsqueda de material oculto que agota su presupuesto de cálculo se notifica como no evaluada y retiene el postprocesado. Nunca cuenta como material restante nulo. Si la simulación de la pieza en bruto del programa no puede completarse, informa del motivo. El postprocesado solo puede continuar cuando las comprobaciones actuales de las operaciones de mecanizado cubren el programa y las demás comprobaciones obligatorias se superan; en caso contrario, se rechaza. En el modo Envelope, un corte recto con el eje de la herramienta sin inclinar, hecho con una fresa frontal plana o tórica, se comprueba frente al sólido del modelo para detectar invasiones de la pieza; cualquier arco o corte inclinado con esas herramientas se rechaza por seguridad como invasión de la pieza. Para un acabado 3D Finish Waterline con esas fresas, Envelope mide después el material restante de la pieza en bruto: las marcas escalonadas entre niveles se muestran como una nota de crestas, y el material en un rincón más cerrado que la fresa se indica (tipo MCP `rest_unformed`) y retiene el postprocesado. Para cualquier otro corte con fresa plana o tórica, Envelope no mide el material restante. Una vez completada la comprobación geométrica con el eje de la herramienta sin inclinar, notifica `flat or bull-nose rest unmeasured from move <n>` (tipo MCP `rest_unjudged`) y retiene el postprocesado en lugar de considerar nulo el material restante. Un arco o corte inclinado que no puede evaluarse notifica en cambio una invasión de la pieza, sin esta advertencia de material restante. (3D Finish admite una fresa frontal plana o tórica solo en su patrón Waterline; las demás operaciones de mecanizado de fresado en modo Envelope siguen requiriendo herramientas de tipo fresa esférica.)
- **Material que una fresa esférica no puede alcanzar.** En una pasada de fresa esférica con el eje de la herramienta sin inclinar, el material de la pieza en bruto oculto bajo el propio material de la pieza (un mandrinado transversal cerrado, una contra despulla), que ninguna posición de la fresa desde arriba puede tocar sin cortar la pieza que tiene encima, se indica con su profundidad y ubicación (tipo MCP `beyond_reach`) y no retiene el postprocesado: debe cortarlo otro amarre o una fresa para contra despulla. En una pasada inclinada, ese material sigue siendo material restante de la pasada y retiene el postprocesado; en una fresa esférica con cuello rebajado, el alcance termina en el cuello, por lo que el material bajo un techo por debajo del cual el cuello podría pasar también retiene el postprocesado.
- **Las hojas de preparación de la máquina** enumeran para el operario las herramientas de cada amarre en el orden de cambio, con el tiempo estimado.

Una validación en verde no es una garantía. En todo programa nuevo, realice los pasos anteriores de prueba en vacío, ejecución bloque a bloque y primera pieza.

## Simulación de la pieza en bruto en CamCraft

Estos puntos describen lo que hace la simulación de la pieza en bruto en esta versión:

- Cuando la fila Stock (pieza en bruto) del amarre activo está oculta en el Browser, la línea situada bajo los controles de reproducción de la simulación dice: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (La pieza en bruto está oculta, por lo que no se muestra el arranque de material. Muestre la fila Stock en el Browser para verlo.)
- Cuando el programa tiene más de un amarre, la simulación muestra la pieza en bruto sin cortar. Esto es solo para visualización. La tarjeta de reproducción dice "Uncut stock shown (display only)" (se muestra la pieza en bruto sin cortar, solo para visualización), y la línea situada encima de la vista indica la pieza en bruto que usan las operaciones de mecanizado, por ejemplo "the operations of Setup2 use what Setup1 leaves behind" (las operaciones del segundo amarre usan lo que deja el primero). La página de ajustes de un amarre así también lo indica.
- El motor de campo ejecuta por tramos los cortes de las pasadas largas y las profundizaciones profundas de una herramienta ancha. Un movimiento corto de una herramienta ancha también corta. Antes, el motor de campo rechazaba movimientos que el motor de columnas sí cortaba.
- Un lado de la pieza en bruto que sea unos pocos incrementos de coma flotante más largo que un número entero de celdas no recibe ninguna columna, rebanada ni celda de veredicto adicional.
- Un fondo de corte situado sobre la rejilla de muestreo genera, mediante tetraedros marchantes (marching tetrahedra), una retícula que forma un sólido cerrado válido, también cuando sus muestras dan valores diminutos de ambos signos.
- La comprobación de retícula cerrada rechaza una arista compartida por cuatro o más facetas, no solo por un número impar. Una retícula así pasa a generarse mediante tetraedros marchantes.
- La exportación de la pieza en bruto escribe la retícula de la pieza en bruto mecanizada como un sólido cerrado, también cuando sus esquinas están más próximas entre sí que la precisión de coma flotante del archivo STL. Antes de escribir, hace la soldadura de las esquinas que se fusionan en el archivo y las comprueba.
- Un movimiento rápido vertical de fresado que atraviesa la pieza terminada se bloquea. Las cachés de acabado antiguas deben generarse de nuevo.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
