+++
title = "Operaciones de mecanizado"
description = "Los tipos de operación de mecanizado, sus pestañas de ajustes y la generación de trayectorias de la herramienta."
sort_by = "weight"
weight = 3
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Una operación de mecanizado es un paso de mecanizado: una herramienta, una zona que cortar y la forma de hacer el corte. La cinta muestra los grupos de operaciones de mecanizado que puede ejecutar la máquina montada, por lo que un documento de fresadora no tiene operaciones de torneado y un documento de torno no tiene fresado 3D. Un centro de torneado-fresado (un torno con herramienta motorizada) muestra ambos.

## Tipos de operación de mecanizado

| Grupo | Operaciones de mecanizado |
|---|---|
| Fresado 2D | Planeado, Contorneado, Cajera, Ranura, Ranura trocoidal, Ranura en contra despulla, Trazado, Adaptativo, Desfase, Grabado, Tallado en V, Chaflán, Circular, Rosca |
| Fresado 3D | Cajera 3D, Acabado 3D, Desbarbado |
| Taladrado | Taladrado, Mandrinado, Palpador |
| Multieje | Contorneado de 5 ejes, Paralelo de 5 ejes, Swarf, Swarf avanzado, Contorneado en mesa giratoria, Paralelo en mesa giratoria, Desfase en mesa giratoria, Flujo en mesa giratoria, Guiado en mesa giratoria, Desbaste multieje, Flujo de 5 ejes, Contorneado multieje, Desbarbado multieje |
| Torneado | Refrentado, Desbaste de perfil, Acabado de perfil, Desbaste de garganta, Acabado de garganta, Tronzado, Roscado, Chaflán, Conicidad, Multipasada, Forma, Mandrinado |
| Plasma | Perfil de plasma, Granete |
| Corte por hilo (EDM) | Contorneado por hilo |
| EDM por penetración | Electroerosión por penetración, Electroerosión lateral |
| Corte por chorro de agua | Perfil por chorro de agua |
| Láser | Perfil láser |

Cada tipo de fresado 3D tiene su propia sección, con sus ajustes, valores predeterminados y rechazos habituales, en [Operaciones de mecanizado de fresado 3D](@/guide/operations/operations-3d.md).

Algunos tipos incluyen varias estrategias. Los tipos 3D abarcan desbaste adaptativo por niveles, líneas de nivel, paralelo, festón, radial, espiral, transición, flujo, lápiz y acabado de zonas empinadas y poco inclinadas. Taladrado abarca los ciclos fijos de punteado, taladrado, picoteo, agujero profundo, roscado con macho de roscar y mandrinado, y **Detect holes** encuentra por usted los agujeros del modelo. Las operaciones de mecanizado de fresado también pueden indexarse (3+2) a un plano inclinado en una máquina que pueda inclinarse.

Cada tipo de fresado 2D y de agujeros tiene su propia sección, con sus ajustes, valores predeterminados y rechazos habituales, en [Operaciones de mecanizado de fresado 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Las pestañas de ajustes

La página de una operación de mecanizado agrupa sus ajustes en pestañas. Un tipo solo muestra las pestañas para las que tiene ajustes. Contorneado 2D es la excepción: su página es una sola columna de grupos plegables con una banda de estado en la parte superior (consulte [Contorneado 2D](@/guide/operations/operations-2d.md#2d-contour)).

Las pestañas son:

- **Geometry:** la herramienta y qué cortar. Seleccione caras, aristas o bucles en la ventana gráfica y, a continuación, ajuste la contención, el desfase, la extensión y los límites adicionales o abiertos cuando el tipo tenga una zona. Con **Source** ajustado en Selection, el botón **Align WCS (3-2-1)** solo se muestra para los tipos que admiten selecciones de elementos de referencia (una cara plana, una cadena recta de aristas y un vértice o agujero). Flujo en mesa giratoria, Guiado en mesa giratoria, Contorneado multieje, Contorneado por hilo, Electroerosión por penetración y Electroerosión lateral por penetración no admiten esas selecciones, por lo que no muestran ningún botón.
- **Heights:** altura de seguridad, altura para retirar la herramienta, alturas superior e inferior, y desde dónde se mide cada una.
- **Passes:** paso lateral, profundidad de pasada, creces y los ajustes de estrategia propios del tipo.
- **Lead in / Lead out:** cómo entra la herramienta (movimiento de aproximación), cómo se desplaza entre niveles y cómo abandona el corte (salida de la herramienta), y los enlaces entre cortes.
- **Feeds:** velocidad del husillo y velocidades de avance.
- **Machine:** solo en los pocos tipos que accionan una función de máquina específica de ese tipo.

Los cambios en una página quedan pendientes hasta que haga clic en **Apply** o en {{ <icon name="act-generate" /> }} **Generate**. **Close** y un cambio a otra página también los aplican; **Discard edits**, en el menú de más opciones de la página, los descarta. Los cambios aplicados se pueden deshacer con Ctrl+Z (Cmd+Z en macOS).

Cada tipo de torneado tiene su propia sección, con sus ajustes, valores predeterminados y rechazos habituales, en [Operaciones de mecanizado de torneado](@/guide/operations/operations-turning.md).

## Qué selecciona un clic

Los botones **Pick** tienen un tinte de selección tenue cuando están inactivos. Un botón activado usa el color de selección pleno y un contorno. Esto marca el destino de selección activo. Pase el puntero sobre una cara, arista o esquina seleccionada en la ventana gráfica para resaltar su fila en la pestaña Geometry.

Todas las páginas que admiten una selección en la ventana gráfica (geometría de la operación de mecanizado, límites, alineación del amarre, relaciones de posición de utillajes, el origen de pieza) siguen la misma regla:

- **Una cara es la cara completa.** Al hacer clic en cualquier punto de una cara plana, o de una pared curva suave, se selecciona entera, nunca uno de los triángulos con los que se dibuja el modelo.
- **Un clic selecciona una cara; un doble clic selecciona las caras tangentes.** Un clic simple selecciona la única cara situada bajo el cursor. Un doble clic añade las caras que la continúan sin arista viva (un empalme y las paredes que une), en el mismo paso de deshacer que el primer clic. La indicación del modo Face lo dice: "Click: one face · Double-click: tangent faces" (clic: una cara; doble clic: caras tangentes). Una selección por recuadro toma un elemento por cada cara plana o curva. **Do not touch** sigue la misma regla: un clic protege una cara y un doble clic protege la banda tangente.
- **Una arista es una arista real del modelo:** donde dos caras se encuentran formando un pliegue, o el borde abierto de un cuerpo de superficie. Las líneas entre los triángulos del interior de una cara, o alrededor de una pared lisa, nunca se pueden seleccionar.
- **Un punto es una esquina** donde se encuentran aristas del modelo, o el extremo de una arista abierta. Un vértice en el interior de una cara o a lo largo de una arista circular no es un punto.
- **Solo lo que usted puede ver.** Un clic toma la superficie que está delante, y una arista o una esquina solo cuando es visible allí. No se selecciona nada que esté detrás de la pieza a través de ella; gire la vista para llegar hasta ello.
- **Solo lo que pide la página.** Cerca de un elemento, una esquina tiene prioridad sobre una arista y una arista sobre una cara, pero solo entre los tipos que admite la página: un plano se selecciona mediante una cara, por lo que nunca se ajusta a una arista.

El modo Edge selecciona la cara situada entre las aristas cuando no hay ninguna arista bajo el cursor; Alt+clic (Option+clic en macOS) selecciona un solo segmento de arista en lugar de toda la cadena. La misma regla se aplica a las selecciones que un agente de IA hace por MCP mediante el identificador de elemento: un identificador que un clic no podría haber seleccionado se rechaza con un mensaje que lo nombra.

## Orden de operaciones

El postprocesado de cada operación de mecanizado sigue el orden en que las lista el navegador. Qué orden elegir, y por qué, se explica en [Orden de operaciones](@/guide/check-and-post/order-of-operations.md).

## Recetas de corte

Una receta de corte conserva los ajustes de una operación de mecanizado que cortó bien, para que pueda volver a usarlos en otra geometría. Contiene el tipo de la operación, su herramienta, todos los parámetros (profundidades, profundidad de pasada, avances, puentes de sujeción, movimientos de aproximación, rampas) y el material de la pieza de trabajo vigente. Las recetas se guardan en su propia biblioteca de recetas, no en el documento.

- **Guardar:** haga clic derecho en una operación de mecanizado en el navegador y elija **Save as Cut Recipe**. Escriba un **Recipe name** y haga clic en **Save**. Si el nombre ya está en la biblioteca, se pide confirmación antes de reemplazar esa receta de corte.
- **Aplicar:** haga clic derecho en la fila **Operations** y elija **Apply Cut Recipe…**. Seleccione una receta de corte y haga clic en **Apply to Current Pick** para añadir la operación de mecanizado sobre el modelo o la geometría que seleccionó antes de abrir la lista, o en **Apply to Stock** para aplicarla a la pieza en bruto. La nueva operación es un solo paso de deshacer y no se genera hasta que usted la genere.

Una receta se rechaza, con un mensaje que la nombra, cuando su herramienta ya no está en el documento, o cuando su material no es el material vigente; también se aplican todas las comprobaciones de una operación de mecanizado nueva. Por MCP, `save_cut_recipe`, `list_cut_recipes` y `apply_cut_recipe` hacen lo mismo. En la ventana abierta, `save_cut_recipe`, `rename_cut_recipe` o `delete_cut_recipe` de un agente espera a que usted permita la escritura del archivo.

Esta receta no es lo mismo que los datos de corte de una herramienta de chorro de agua o láser (por material y espesor) de la página [Machines](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generación

{{ <icon name="act-generate" /> }} **Generate** calcula la trayectoria de la herramienta y la comprueba. Una operación de mecanizado puede estar en uno de tres estados (indicado por su icono en el navegador):

- {{ <icon name="badge-never" /> }} **Never generated:** nunca se ha generado.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** algo de lo que depende (el modelo, la pieza en bruto, la herramienta, el decalaje de origen o sus propios ajustes) ha cambiado desde que se generó. Vuelva a generarla.
- {{ <icon name="badge-ok" /> }} **Up to date:** la trayectoria de la herramienta almacenada en caché coincide con sus datos de entrada.

En la aplicación de escritorio, la trayectoria de la herramienta se genera en segundo plano. Mientras se ejecuta, una tarjeta en la parte superior central del área de visualización muestra **Generación** con el nombre de la operación de mecanizado, "(2 of 5)" cuando hay más operaciones esperando su turno, los segundos transcurridos, una barra de progreso y un botón **Cancel generation**. La tarjeta desaparece cuando la trayectoria de la herramienta está lista, cuando se rechaza la generación (el motivo permanece en la tarjeta **Issues**) o cuando usted cancela. Cancel conserva la trayectoria anterior y descarta las operaciones en espera.

Mientras tanto, la ventana se puede seguir usando: puede girar la vista, seleccionar y editar. Si edita, deshace o elimina la operación de mecanizado mientras se genera, su resultado se descarta y un mensaje le pide que la genere de nuevo, de modo que un resultado antiguo nunca sobrescribe ajustes más recientes. **Regenerate all stale** usa el mismo proceso en segundo plano y la misma tarjeta de progreso. El lote se incorpora como un único paso que se puede deshacer. **Cancel generation** detiene el lote sin reemplazar las trayectorias de la herramienta anteriores. Un Generate individual que inicie mientras tanto espera hasta que termine el lote.

Cuando CamCraft no puede calcular una trayectoria de la herramienta segura para alguna parte de una operación de mecanizado {{ <icon name="badge-warning" /> }}, no le entrega una parcial ni una supuesta: la generación se detiene con un mensaje que nombra el ajuste o la geometría causante. Los movimientos que las comprobaciones marcan como no seguros se señalan en el área de visualización, y se puede hacer clic en un mensaje que nombra un lugar para encuadrarlo.

### Estado Failed, progreso y Cancel

Una generación rechazada da lugar a un cuarto estado, **Failed**: la operación de mecanizado almacena el motivo y el lugar, muestra el motivo allí donde muestra el estado de la operación y nunca pasa al postprocesado. Consulte [Cómo leer un rechazo](@/guide/reference/refusals.md) para saber qué elimina este estado.

Mientras se ejecuta un trabajo, la página de la operación de mecanizado y la tarjeta de progreso muestran cuánto ha avanzado. Una operación 3D muestra un porcentaje, o "step 7" cuando solo se cuentan pasos. Una operación 2D no muestra porcentaje: la tarjeta de la parte superior de la vista muestra la operación, los segundos transcurridos y una barra vacía, y la línea de estado de la página de la operación solo dice "Generating". La barra se llena, y aparece un porcentaje, solo cuando el generador conoce su total. El porcentaje nunca retrocede, y solo marca 100 % cuando la trayectoria de la herramienta está lista.

**Cancel generation** en la superposición detiene el proceso en su siguiente punto de comprobación. Un trabajo cancelado no escribe ninguna trayectoria de la herramienta ni ninguna entrada en el historial, de modo que una operación de mecanizado que nunca se ha generado sigue así, y una trayectoria anterior conserva su propio estado, actual u obsoleta. Cancel también borra los trabajos que esperan en la cola y una ronda de Regenerate All. Un generador 2D solo se detiene en sus dos puntos de comprobación: una cancelación posterior al segundo descarta el resultado, pero el cálculo puede llegar a completarse en segundo plano. Los problemas abiertos de una operación, incluida una fallida, también aparecen en [La tarjeta Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Comprobación

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} cuando están ocultas) muestra a la vez todas las trayectorias de la herramienta almacenadas en caché.
- {{ <icon name="act-simulate" /> }} **Simulate** reproduce el programa sobre la pieza en bruto. La tarjeta de reproducción en la parte inferior de la vista tiene retroceder, reproducir o pausar y avanzar, una línea de tiempo con un segmento con nombre para cada operación de mecanizado, el tiempo, la velocidad y **Stop**, que sale de la simulación. Haga clic o arrastre en la línea de tiempo para mover el cabezal de reproducción; haga clic en el nombre de una operación para ir a su inicio. Mantenga el ratón sobre la parte de la línea de tiempo de una operación para leer su nombre, su tiempo, y su inicio y fin. Los tiempos de todas las operaciones suman el tiempo total. La línea de tiempo no cuenta los cambios de herramienta, las pausas ni los cambios de amarre. Estos son tiempos de simulación: usan las velocidades de la máquina, y el avance rápido hasta una operación cuenta en esa operación. Difieren de las estimaciones de la lista de herramientas, de la página de la operación, de la hoja de preparación de la máquina y de MCP, que cuentan la propia trayectoria de la herramienta de cada operación con un avance rápido de 100 mm/s y suman 20 s por cada cambio de herramienta. En una ventana demasiado baja para la tarjeta, Pause y Stop permanecen en una pequeña franja en la parte inferior derecha de la vista. **Next op** (Page Down) y **Previous op** (Page Up) pausan la reproducción al inicio de una operación, con la pieza en bruto que dejan las operaciones anteriores. El indicador de lectura nombra la operación y la herramienta que corta, con su número T. Una marca fina en la línea de tiempo señala cada cambio de herramienta, y la información emergente de cada segmento da el número T de su operación. Cuando la ventana es demasiado baja para los controles de reproducción, una pequeña franja en la parte inferior derecha de la vista mantiene **Pause** (o **Play**) y **Stop**, de modo que siempre puede detener la reproducción.
- {{ <icon name="tree-stock" /> }} **Deviate** compara la pieza en bruto mecanizada con el modelo y colorea las zonas donde queda material o donde el programa cortó de más y penetró en la pieza. **Frame rest** y **Frame gouge** llevan la vista al peor punto de cada caso.

Los tipos multieje, Probe, Plasma Profile, Waterjet Profile, Laser Profile y los tipos EDM (Wire Contour, Sinker Burn, Sinker Side Burn) tienen cada uno su propia referencia, con ajustes, valores predeterminados y rechazos habituales: [Operaciones de mecanizado multieje](@/guide/multi-axis/operations-multiaxis.md), [Operaciones con palpador](@/guide/operations/operations-probing.md), [Corte por plasma](@/guide/operations/operations-plasma.md), [Corte por chorro de agua](@/guide/operations/operations-waterjet.md), [Corte por láser](@/guide/operations/operations-laser.md) y [Electroerosión por hilo y por penetración](@/guide/operations/operations-edm.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
