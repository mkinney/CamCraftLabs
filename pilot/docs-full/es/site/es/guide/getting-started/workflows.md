+++
title = "Flujos de trabajo habituales"
description = "Recetas de tareas, desde el planeado de un bloque hasta un nuevo postprocesado para otra máquina."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Recetas prácticas y breves, una por tarea. No son una referencia: cada una enlaza la página que explica la pantalla en detalle. Todas las recetas terminan igual: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** y después {{ <icon name="act-post" /> }} **Post**, que, si algo no es seguro, se niega e indica por su nombre de qué se trata (consulte [Cómo leer un rechazo](@/guide/reference/refusals.md)). Que el postprocesado termine sin rechazo no es una garantía; lea el programa y haga una pasada en vacío ([Postprocesado](@/guide/check-and-post/posting.md)).

Las recetas usan una pieza de ejemplo: `testdata/models/Milling-test.step` en el repositorio, un modelo STEP pequeño. Cualquier pieza STEP propia sirve igual.

Todas las recetas empiezan igual: {{ <icon name="folder-open" /> }} **Model** para importar la pieza, {{ <icon name="tree-stock" /> }} **Stock** para describir el bloque, {{ <icon name="tree-wcs" /> }} **Origin** para situar el decalaje de origen, {{ <icon name="tools" /> }} **Tools** > **New tool…** para crear las herramientas de corte ([Primera ejecución](@/guide/getting-started/first-run.md)).

## Planeado de la parte superior de la pieza en bruto

1. En la página **Stock**, elija Box y use **Fit to Models** para que el bloque cubra la pieza. Fit to Models aplica primero el eje, la forma, la posición y el giro de la pieza en bruto que haya dejado como borrador en la página, por lo que no necesita hacer clic en Apply antes. Cada cara de la caja tiene sus propias creces: dé a la cara superior el material adicional que quiera eliminar por planeado.
2. Cree una fresa plana o de planeado en **Tools** > **New tool…**, más grande que el ancho de pasada que desee.
3. Añada **Face** en la pestaña **2D**. Realiza el corte desde la parte superior de la pieza en bruto hasta la parte superior de la pieza, en pasos de 0.5 mm. Para cambiarlo, use **Cut Z** y, en **Levels**, **Stepdown** en **Heights**. En **Passes**, defina **Stepover (Y spacing)**.
4. Haga clic en **Generate** y después en **Simulate**: la herramienta de corte debe limpiar toda la parte superior de la pieza en bruto. **Deviate** muestra el material que quede.

Más información: [Operaciones de mecanizado](@/guide/operations/_index.md).

## Escuadrar un bloque en dos amarres

1. Prepare el primer lado como se indica arriba: **Face** y después **Contour** alrededor del exterior, dejando el material que quiera conservar para la pasada final.
2. Setup > **Setups** > **New setup**, con **Carry stock and WCS over** marcado. El nuevo amarre parte de una copia de la pieza en bruto y del decalaje de origen del primero.
3. Vuelva a colocar la pieza en bruto y el decalaje de origen para describir el bloque volteado (la página Settings del amarre tiene la alineación, incluidos volteos como **Flip over X**).
4. En la página Settings del nuevo amarre, defina como origen de la pieza en bruto lo que deja el primer amarre, para que la verificación vea el bloque ya planeado y perfilado.
5. Añada **Face** hasta el espesor final. **Generate**, **Simulate**.
6. **Post** escribe el programa de cada amarre. CamCraft rechaza una pieza en bruto transferida que no puede verificar, por ejemplo entre amarres en máquinas distintas.

Más información: [Amarres](@/guide/set-up/setups.md).

## Cajera y contorneado de una pieza 2D

1. Importe el modelo STEP y defina la pieza en bruto como se indica arriba.
2. Añada **Pocket** en la pestaña **2D**. En **Geometry**, seleccione en la ventana gráfica la cara del fondo de la cajera o su bucle (un clic selecciona toda la cara).
3. En **Heights**, defina **Bottom Z** en el fondo de la cajera y defina **Stepdown** en **Levels**. En **Passes**, defina **Stepover** y **Stock to leave** para que el desbaste deje material para una pasada de acabado.
4. Haga clic en **Generate**. Añada un segundo **Pocket** o un **Contour** sobre la misma geometría con **Stock to leave** a cero para la pasada de acabado, y **Contour** alrededor del exterior del mismo modo. Para el acabado de una pared con una sola herramienta de corte, también puede activar **Finish in this operation** en **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** y **Spring passes**) en lugar de añadir una segunda operación de mecanizado; mantenga separadas las operaciones de mecanizado de desbaste y de acabado siempre que necesite una herramienta de corte distinta, una estrategia de entrada distinta o una pasada de acabado **Pocket** aparte.
5. **Simulate** y **Deviate**; los botones **Frame gouge** y **Frame rest** llevan la vista a los peores puntos.

## Taladrado y roscado con macho de roscar de un patrón de agujeros

1. Añada **Drill** en la pestaña **Drill**. Haga clic en **Detect holes** para buscar los agujeros del modelo, o selecciónelos usted: haga clic en **Pick holes** en la pestaña Geometry, después haga clic en la pared o en la arista circular de un agujero en la vista para añadirlo, y haga clic en un agujero de la lista para quitarlo. Cada selección es un paso de deshacer. Los clics funcionan en el modo de selección Models predeterminado, y el segundo clic de un doble clic no vuelve a quitar el agujero. Haga clic en **Stop picking holes** cuando haya terminado. Las operaciones de mandrinado y de rosca tienen el mismo botón; mediante MCP, `add_picked_hole` y `remove_picked_hole` hacen lo mismo.
2. Elija el ciclo fijo (**Cycle**): punteado, taladrado, picoteo (peck), taladrado profundo o roscado con macho de roscar. Para el picoteo, defina **Peck depth**.
3. Añada una operación de mecanizado por herramienta: primero una broca de centrar, después la broca y después un macho de roscar (o una operación de mecanizado **Thread** en la pestaña **2D** para fresar la rosca).
4. **Generate** en cada una, **Simulate** y **Post**. El roscado rígido necesita una máquina que declare que lo admite; una máquina que no lo admite se rechaza con un mensaje que la nombra.

## Achaflanado y desbarbado de aristas

1. Añada **Chamfer** en la pestaña **2D** para las aristas que seleccione, o **Deburr** en la pestaña **3D** para matar todas las aristas.
2. Use una herramienta de chaflán o una fresa de punta esférica pequeña; defina su tamaño en **Tools**.
3. **Generate** y después **Deviate** para comprobar el matado de las aristas respecto al modelo.

## Desbaste y acabado 3D de una superficie

1. Añada **Adaptive** en la pestaña **2D** o una estrategia de desbaste 3D en **3D Pocket**, con **Stock to leave** en **Passes** para el acabado.
2. Añada **3D Finish** y elija una estrategia (paralela, por crestas, por niveles, de lápiz y otras). Use una fresa de punta esférica.
3. Para mecanizar el material restante, use el ajuste **Rest roughing** en la operación de desbaste para que trabaje sobre lo que dejó la operación de mecanizado anterior.
4. **Generate** en cada una, **Simulate**, **Deviate**: busque primero sobrecortes en la pieza y después material restante.

## Tornear una pieza sencilla en un torno

1. Haga clic en el botón de modo de máquina situado junto a las pestañas de la cinta de opciones y elija **Turning**. La cinta de opciones incluye ahora la pestaña **Turn**.
2. Defina la pieza en bruto como un cilindro y el origen pieza en el plato de garras o en la cara.
3. Añada **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** y **Part**, en ese orden de operaciones, cada una con su propia herramienta.
4. **Generate** en cada una según el orden de operaciones, **Simulate** y después **Post** con el postprocesado Fanuc Lathe.

## Corte de una pieza de chapa

En una fresadora tipo router: siga el recorrido completo de [Su primera pieza en router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, esquina `G54`, `Drill`, `2D Pocket` y `2D Contour` con puentes de sujeción — **Tab count**, **Tab width** y **Tab height** en **Passes** — además de notas para routers de taller con RichAuto DSP A11).

En una mesa de plasma: haga clic en el botón de modo de máquina y elija **Plasma cutting**, añada **Plasma Profile** y defina **Compensation** y **Direction** en su página. Cree la herramienta de antorcha con **Kerf width**; **Pierce height** está en la página de la operación de mecanizado.

**Simulate** y **Post** como de costumbre.

## Volver a postprocesar un trabajo para otra máquina

1. Abra la página **Machine** del amarre y **Load machine (.mch)**, o elija otra máquina, y después elija su postprocesado en la página **Post**.
2. Vuelva a generar las operaciones de mecanizado obsoletas (**Regenerate all stale**, o **Generate** en cada una).
3. **Post**. Lea lo que se rechaza: un rechazo por límite de la máquina nombra el eje o el ajuste y el límite. Corrija el amarre, no el límite.

## Usar la biblioteca de herramientas

**Tools** puede exportar una biblioteca (**Export library…**) y **Import library…** vuelve a leerla, de modo que las herramientas se reutilizan entre trabajos.

## Guardar una disposición de paneles

Abra **View > Panels > Panel setups...** después de disponer los paneles. Escriba un nombre y elija **Save current setup**. Elija **Load** junto a una disposición guardada para restaurarla, o **Delete** para eliminarla. **Reset layout** vuelve a la disposición predeterminada.

La disposición guardada conserva los paneles abiertos, los tamaños de las divisiones, el orden de las pestañas, las pestañas activas, los paneles contraídos y las posiciones de las ventanas flotantes.

No necesita una configuración guardada para mantener los paneles donde los puso. Cuando CamCraft se cierra, conserva la disposición de ese momento, y el siguiente inicio se abre con ella: un panel Properties que movió a la izquierda, debajo del Browser, sigue allí. **Open with the panels as they were at the last close** está activado de forma predeterminada. Desactívelo para empezar con el diseño predeterminado. Un restablecimiento (**Reset layout**, o **Reset to default** en esta ventana) antes de cerrar da el diseño predeterminado en el siguiente inicio. Si no se puede leer la disposición del último cierre, se usa la última configuración que guardó o cargó, o si no el diseño predeterminado, y la línea de estado indica por qué.

Las configuraciones de paneles son ajustes de la aplicación guardados en `panel-setups.json`, separados del proyecto. Cargar una disposición cambia el estado de la vista y no entra en el historial de deshacer.

## Todavía no

La importación de una biblioteca de herramientas desde otro sistema y un modo de máquina router (los puentes de sujeción funcionan hoy en un contorneado de fresadora) no se describen aquí porque todavía no están en `main`.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
