+++
title = "Teclado y ratón"
description = "Todos los atajos de teclado y gestos del puntero, para Windows, Linux y macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página enumera las teclas y los gestos del puntero que CamCraft tiene asignados actualmente. Cada fila se ha comprobado en el código. Las teclas usan la tecla de comando de la plataforma: Ctrl en Windows y Linux, Cmd en macOS. Donde una fila dice **Control**, la tecla es la tecla física Control en todas las plataformas, no Cmd. Todo lo que no está en una tabla se encuentra en [Sin asignar todavía](#not-bound-yet).

## Archivo y Edición

| Acción | Windows/Linux | macOS |
|---|---|---|
| Documento nuevo | Ctrl+N | Cmd+N |
| Abrir un modelo | Ctrl+I | Cmd+I |
| Abrir un proyecto | Ctrl+O | Cmd+O |
| Guardar | Ctrl+S | Cmd+S |
| Guardar como | Ctrl+Shift+S | Cmd+Shift+S |
| Ejecute el postprocesado del programa | Ctrl+P | Cmd+P |
| Salir | Ctrl+Q | Cmd+Q (la opción Quit del menú de la aplicación hace lo mismo) |
| Deshacer | Ctrl+Z | Cmd+Z |
| Rehacer | Ctrl+Y o Ctrl+Shift+Y | Cmd+Y o Cmd+Shift+Y |
| Copiar la operación de mecanizado seleccionada | Ctrl+C | Cmd+C |
| Pegar la operación de mecanizado copiada | Ctrl+V | Cmd+V |
| Eliminar el elemento seleccionado | Delete | Fn+Delete (la tecla de borrado hacia delante; no comprobado en hardware) |
| Confirmar un valor escrito (campos de parámetros y de presupuesto de facetas STEP) | Enter | Enter (Return) |

Nuevo, abrir, guardar, postprocesado, salir, copiar, pegar y eliminar no hacen nada mientras un campo de texto tiene el teclado, por lo que una letra escrita nunca abre un cuadro de diálogo. Deshacer y rehacer funcionan en todas partes.

Las teclas que cambian el documento que está detrás de una ventana (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P e I) tampoco hacen nada mientras hay abierta una ventana de biblioteca, de editor, de ajustes o de solicitud, como la Tool library, y la línea de estado dice qué ventana retiene la tecla; las teclas de File (New, Open, Save, Post, Quit) siguen funcionando.

## Ventanas y cuadros de confirmación

Escape cierra la ventana superior de una pila: **Tips**, **Keyboard shortcuts**, **Panel setups**, el cuadro de entrada **Set API key** y ventanas similares. Una pulsación cierra una ventana, nunca la que está debajo, y Escape espera mientras haya un cuadro de confirmación abierto. Al cerrar el cuadro de entrada **Set API key** no se guarda nada.

Enter nunca responde a un cuadro de confirmación que pide una decisión. En **Unsaved changes**, haga clic en **Save**, **Don't Save** o **Cancel**; en el cuadro de confirmación de sobrescritura, haga clic en **Save As**, **Overwrite** o **Cancel**. Escape y el botón de cierre equivalen a **Cancel**.

## Operaciones de mecanizado

| Acción | Windows/Linux | macOS |
|---|---|---|
| Generar la operación de mecanizado seleccionada | Ctrl+G | Cmd+G |
| Simular | Ctrl+M | Cmd+M |
| Buscar comandos (fuera de un campo de texto) | S | S |

## Vista

| Acción | Windows/Linux | macOS |
|---|---|---|
| Encuadrar toda la escena | F | F |
| Cambiar entre perspectiva y ortográfica | P | P |
| Girar la vista 15 grados | Teclas de flecha: izquierda, derecha, arriba o abajo | Igual |
| Girar la vista 90 grados | Shift con una tecla de flecha | Igual |
| Acercar o alejar el zoom en un factor de 1.25, respecto al centro de la vista | PageUp o PageDown | Igual |
| Medir elementos: activar o cerrar (fuera de un campo de texto) | I | I |
| Aumentar la escala de la interfaz | Ctrl+Plus o Ctrl+Equals | Cmd+Plus o Cmd+Equals |
| Reducir la escala de la interfaz | Ctrl+Minus | Cmd+Minus |
| Restablecer la escala de la interfaz | Ctrl+0 | Cmd+0 |

## Ratón en la ventana gráfica

| Acción | Windows/Linux | macOS |
|---|---|---|
| Orbitar | Arrastrar con el botón izquierdo (tras un recorrido de 4 px), o arrastrar con el botón central | Igual. El arrastre central requiere un botón central |
| Desplazar | Arrastrar con el botón derecho | Igual |
| Zoom | Rueda del ratón por líneas o por páginas, hacia el cursor (consulte los ajustes de la rueda más abajo) | Igual |
| Seleccionar (un modelo, o una cara, arista o vértice en esos modos) | Clic izquierdo sin arrastrar | Clic izquierdo sin arrastrar |
| Ajustar a una vista estándar desde la brújula de vista | Clic izquierdo en la punta de un eje (haga clic en ella otra vez para ver el lado opuesto) | Igual |
| Encuadrar todo desde la brújula de vista | Clic izquierdo en **Home** | Igual |
| Orbitar desde la brújula de vista | Arrastrar sobre la brújula | Igual |

Los ajustes de la rueda están en **Settings > Navigation**, debajo de la asignación del ratón:

- **Reverse zoom direction**: desactivado de forma predeterminada. Invierte el zoom de la rueda, del pellizco y del arrastre. **SolidWorks** lo activa cuando usted elige esa asignación.
- **Zoom to the cursor**: activado de forma predeterminada. Desactivado, el zoom se hace respecto al centro de la vista.
- **Mouse wheel zoom speed**: 1.00x de forma predeterminada, de 0.25x a 4.00x. Cambia la escala de cada muesca de la rueda.
- **Smooth wheel zoom**: activado de forma predeterminada. Desactivado, cada muesca se aplica en un solo fotograma.

Las teclas de flecha y las teclas PageUp y PageDown solo actúan cuando el puntero está sobre la vista, ningún campo ni control tiene el foco del teclado y no hay ningún menú ni ventana emergente abiertos. Una simulación en reproducción se queda con las teclas de flecha. Una simulación abierta se queda con PageUp y PageDown.

Las filas Orbitar y Desplazar corresponden a la asignación del ratón propia de CamCraft, que es la predeterminada. Para cambiar lo que hacen los botones central y derecho, abra **Settings > Navigation** y elija una **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD o HFSS. La lista es la misma que la de SolidCraft, así que los dos programas pueden usar una misma asignación. La línea bajo la lista indica lo que hace el ratón, y la línea de ayuda de la vista sigue la asignación. Un arrastre con el botón izquierdo orbita en todas las asignaciones, salvo que la asignación dé a ese arrastre otra acción con Shift o Alt pulsadas. La elección se guarda para usted, no en el proyecto.

Los botones Orbit, Pan y Zoom dejan activada una herramienta para un **ratón físico**. La herramienta se queda con el arrastre del ratón con cualquier botón del ratón. Los gestos táctiles directos y los del panel táctil de precisión no usan esta herramienta de ratón activada.

Un clic simple en un espacio vacío en el modo de modelo anula la selección. Un clic derecho en la ventana gráfica no abre un menú; inicia el arrastre derecho de la asignación del ratón (un desplazamiento de la vista, de forma predeterminada), por lo que un clic derecho sin movimiento no hace nada.

## Pantalla táctil y panel táctil

En una pantalla táctil, un toque selecciona y un arrastre con un dedo orbita, como hace el botón izquierdo. Dos dedos desplazan la vista, y un pellizco hace zoom respecto al centro del gesto. Un gesto táctil mantiene el control de la vista hasta que se levanta el último dedo, de modo que levantar un dedo nunca inicia por error una órbita ni una selección.

En un panel táctil de precisión de Windows, un movimiento con dos dedos desplaza la vista, y un pellizco hace zoom hacia el puntero. La rueda del ratón sigue haciendo zoom, como antes.

Mientras hay un gesto en curso, la línea de ayuda de la vista muestra los controles táctiles o del panel táctil en lugar de los del ratón ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom") (Táctil: un toque selecciona · un dedo orbita · dos dedos desplazan · pellizcar hace zoom). Estos movimientos solo cambian la vista: no son pasos que se puedan deshacer.

Una herramienta de ratón fijada no cambia estas acciones táctiles ni las del panel táctil. Una rueda de ratón que llega como desplazamiento por líneas o por páginas conserva la acción Zoom del ratón. El toque directo controla la entrada mientras hay dedos sobre la pantalla, de modo que un desplazamiento sintetizado no puede añadir un segundo desplazamiento de la vista ni un segundo zoom.

## Mover y girar en la barra de la ventana gráfica

Con los manipuladores Move o Rotate activos, mantenga pulsada **Shift** mientras arrastra un manipulador para ajustar al paso **Snap** de la barra. El paso de movimiento inicial es de 1 mm; el paso de giro inicial es de 90 grados. Cambie Snap según el trabajo. Las distancias de movimiento siguen las unidades que muestra el documento; los ángulos se expresan en grados.

Para escribir un valor, elija X, Y o Z en la barra de la ventana gráfica, introduzca una distancia o un ángulo con signo y, a continuación, pulse **Enter** o elija **Set**. Si se ven los dos juegos de manipuladores, elija primero **Move value** o **Rotate value**. El valor es un movimiento o un giro relativo, no una coordenada en el sistema absoluto. Una entrada válida usa el mismo comando, que se puede deshacer, que el arrastre de un manipulador. Una entrada no válida o no finita se rechaza sin mover la pieza.

## Modificadores de selección

En los modos de cara, arista y vértice, las selecciones en la ventana gráfica se añaden a la geometría de la operación de mecanizado abierta. Un clic simple sustituye las selecciones.

| Acción | Windows/Linux | macOS |
|---|---|---|
| Sustituir las selecciones por esta | Clic | Clic |
| Añadir una cara, un vértice o una arista a las selecciones | Ctrl+clic o Shift+clic | Cmd+clic o Shift+clic |
| Añadir una arista, o quitarla si ya está seleccionada (modo de arista) | Ctrl+clic o Shift+clic | Cmd+clic o Shift+clic |
| Seleccionar todo el bucle de la cara en el que está la arista (modo de arista) | Doble clic en la arista | Doble clic en la arista |
| Seleccionar un solo segmento de la malla en lugar de toda la cadena (modo de arista, límites) | Alt+clic | Option+clic |
| Quitar una arista de las selecciones | Ctrl+clic o Shift+clic en la arista seleccionada | Cmd+clic o Shift+clic en la arista seleccionada |

Estos son los gestos de selección de SolidCraft.

En un límite, Ctrl o Shift (Cmd o Shift en macOS) activa o desactiva una selección, un doble clic en una arista cierra las selecciones alrededor del bucle de su cara y Alt toma un solo segmento, con las mismas teclas que arriba. Un doble clic en una cara toma las caras tangentes. Hacer clic con Ctrl, Cmd o Shift en una cara o un vértice ya seleccionado lo quita de nuevo, igual que con una arista.

En macOS, el modificador de selección es Cmd (la tecla de comando de la plataforma), de modo que Control queda libre para su función de clic secundario.

## Seleccionar caras o aristas con un recuadro

Abra una operación de mecanizado y elija el modo de selección de cara o de arista. Mantenga pulsada Ctrl o Shift (Cmd o Shift en macOS) y arrastre con el botón izquierdo para añadir elementos a su geometría. En una asignación del ratón compartida con SolidCraft (todas salvo la propia de CamCraft y la de OpenSCAD), un arrastre izquierdo simple sobre un espacio vacío también dibuja el recuadro, y el botón izquierdo no mueve la cámara, como en SolidCraft. En la asignación propia de CamCraft, un arrastre izquierdo simple orbita. Este gesto no está disponible mientras otro selector de geometría está activo: mientras la selección de un punto Start/Exit o cualquier otro selector está recogiendo datos, un arrastre no dibuja un recuadro y nunca sustituye la geometría de mecanizado de la operación de mecanizado.

Arrastre hacia la derecha para seleccionar los elementos que están completamente dentro del recuadro. Arrastre hacia la izquierda para seleccionar los elementos que están dentro del recuadro o que lo tocan. Los elementos ocultos se excluyen a menos que **Pick through** esté activado. La selección añade un paso de deshacer.

## Menús del clic derecho

| Acción | Windows/Linux | macOS |
|---|---|---|
| Operación de mecanizado en el navegador: su menú (acciones y la lista para cambiar de tipo) | Clic derecho en la fila | Control-clic o clic con dos dedos |
| Modelo en el navegador: usarlo o dejar de usarlo como utillaje | Clic derecho en la fila | Igual |
| La fila de operaciones de mecanizado de un amarre: Paste | Clic derecho en la fila | Igual |
| Un botón de operación de mecanizado de la cinta de opciones: anclarlo o desanclarlo | Clic derecho en el botón | Igual |
| Una línea de mensaje de error en una página o un cuadro de diálogo: Copy message | Clic derecho en la línea | Igual |

## Lectores de pantalla y orden de los campos

Cada campo de entrada de las páginas de operación de mecanizado tiene un nombre accesible para los lectores de pantalla: la etiqueta de su fila. Los campos de una página de operación de mecanizado siguen el orden de campos de Tab y Enter. Esto incluye el número de puentes de sujeción y el ángulo de conicidad en el corte por hilo, los vectores y las vueltas de orbitado de la electroerosión por penetración, la condición de electroerosión, el número de pasadas de desbarbado y la carga óptima.

En un panel Properties estrecho, por ejemplo a 1280 x 720, el botón **Set** del presupuesto de facetas STEP y el botón **Edit** de la lista de herramientas del amarre siguen estando accesibles.

<a id="not-bound-yet"></a>

## Aún sin asignar

Lo siguiente no tiene hoy ninguna asignación de teclado ni de ratón en la aplicación:

- Ctrl con las teclas de flecha para desplazar la vista.
- Un atajo para Paths (trayectorias de la herramienta) y Deviate, o para los comandos del grupo Setup (amarre): Setup, Stock (pieza en bruto), Origin (origen), Tools (herramientas).
- Seleccionar todo (Cmd+A o Ctrl+A) fuera de un campo de texto.
- En la asignación del ratón predeterminada: desplazar la vista arrastrando con Ctrl, Shift o Alt, o solo con el botón central. Otras asignaciones sí lo tienen.
- Escape o Enter en el editor de máquinas y en el editor de forma de herramienta. Ambos contienen un borrador que usted escribe, así que ninguna tecla lo aplica ni lo descarta: use **Apply**, **Revert to mounted** o el botón de cerrar.
- Un clic central sin arrastre (no hace nada).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
