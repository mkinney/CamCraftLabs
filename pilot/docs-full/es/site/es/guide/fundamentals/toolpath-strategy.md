+++
title = "Estrategia de trayectoria de la herramienta"
description = "Desbaste adaptativo y convencional, fresado en concordancia y fresado convencional, estrategias de acabado y mecanizado de restos."
weight = 3
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Los principios

**El desbaste convencional** vacía una cajera con anillos en desfase o con pasadas paralelas en zigzag. En las esquinas y al cerrarse un anillo, la herramienta entra de repente en más material, por lo que la carga se dispara. El avance y la profundidad deben ajustarse para el punto más desfavorable.

**El desbaste adaptativo (de inmersión constante)** da forma a la trayectoria de la herramienta para que la inmersión de la herramienta se mantenga en todas partes cerca de un límite fijado, con arcos en lugar de giros bruscos. Como la carga es estable, permite un corte axial más profundo y un avance mayor, y reparte el desgaste por toda la longitud de corte.

**Fresado en concordancia frente a fresado convencional.** En el fresado en concordancia, la herramienta gira en el mismo sentido que el avance en el punto de contacto: la viruta empieza gruesa y termina fina. Suele dar un mejor acabado y menos rozamiento, y tira de la herramienta hacia el corte, por lo que necesita una máquina sin holgura mecánica. El fresado convencional empieza fino y termina grueso, y empuja la herramienta hacia fuera. El desbaste de una cascarilla superficial dura a veces lo favorece. El fresado en concordancia es la opción habitual por defecto.

**Elegir una estrategia de acabado según la superficie.** A las paredes empinadas les convienen las pasadas que siguen niveles de Z constante (líneas de nivel). A las zonas poco inclinadas y planas les convienen las pasadas que siguen la superficie en zigzag paralelo, porque en una pasada de nivel la separación crece a medida que la superficie se hace más plana. A los fondos les conviene una sola pasada plana. La mayoría de las piezas 3D necesitan ambas: se reparten según la pendiente, para que cada estrategia haga el corte de las superficies que se le dan bien.

**Mecanizado de restos.** Después de una herramienta grande, queda material en las esquinas y en las zonas estrechas. Una operación de mecanizado posterior con una herramienta más pequeña puede limitarse solo a esas zonas en lugar de volver a cortarlo todo.

## Qué hace CamCraft

- **Adaptive** es un tipo de operación de mecanizado (2D). Su **Method** permite elegir **Spiral** o **Trochoidal**, con **Optimal load** y **Stock to leave** en la pestaña Passes. El método Trochoidal ofrece además **Max engagement**, **Loop width** y **Return** (**Auto**, **Microlift** o **Retract**). **Forward step** pertenece a la operación de mecanizado Trochoidal Slot, que es independiente. La cajera 3D también tiene una estrategia adaptativa por nivel.
- **Climb milling** es una casilla de verificación en la pestaña Feeds de los tipos de fresado.
- **3D Finish** ofrece Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph y Flow. **Steep and shallow** divide la superficie según la pendiente, con un ajuste para cada lado.
- **Rest roughing** es una casilla de verificación en la cajera 3D: una escalera final de niveles hace el corte de lo que los niveles dejan sin quitar. Entre amarres, la pieza en bruto puede traspasarse desde el amarre anterior para que las comprobaciones posteriores vean lo que dejó el anterior.
- El acabado Pencil recorre las esquinas cóncavas que una bola de referencia más grande deja sin mecanizar.

La lista completa de tipos y sus ajustes está en la página [Operaciones de mecanizado](@/guide/operations/_index.md); cómo ordenarlas se explica en [Orden de operaciones](@/guide/check-and-post/order-of-operations.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
