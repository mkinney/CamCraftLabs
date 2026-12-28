+++
title = "Primer uso"
description = "La ventana, la cinta de opciones y una primera trayectoria de la herramienta."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Probarlo primero en el navegador

Cuando la versión publicada a la que corresponde este sitio incluye una versión para navegador, [CamCraft en el navegador](@/app.md) la abre sin instalar nada (necesita un navegador con WebGL2: un Chrome, Firefox, Edge o Safari actual), de modo que puede explorar la ventana que se describe más abajo; si no la incluye, esa página lo indica, y la página principal dice cuál de los dos casos es. La versión para navegador abre un modelo o un proyecto con el selector de archivos del navegador. Save y Save As descargan el proyecto. Post descarga el programa cuando Output está configurado para un único programa combinado; la opción de un archivo por cada operación de mecanizado se rechaza. La hoja de preparación, la lista de herramientas, el STL de la pieza en bruto mecanizada y la exportación de la biblioteca de herramientas también se descargan como archivos. Los comandos de archivo que necesitan una carpeta o un selector que el navegador todavía no tiene (archivos recientes, archivos de tema, archivos de utillaje y la biblioteca de utillajes, y algunas exportaciones como el archivo de inspección Agie, el DXF de perfil y los archivos de portaherramientas) aparecen atenuados o se rechazan, con el motivo en la línea de estado. Para el trabajo real, instale una [versión de escritorio](@/guide/getting-started/install.md).

## La ventana

Los atajos de teclado de esta página se escriben con Ctrl. En macOS, pulse Cmd en su lugar (Cmd+N, Cmd+O, etc.): allí CamCraft los asigna a la tecla Command.

- **La barra de aplicación** es la franja oscura de la parte superior. A la izquierda tiene el nombre CamCraft y los menús **File**, **Edit**, **View**, **Operations**, **Window** y **Help**; después, las acciones rápidas **Save**, **Undo** y **Redo**, el botón **Home** (la página de inicio, más abajo) y una pestaña para el documento abierto con un botón de cierre. A la derecha están **Donate**, **Feedback**, **Help** y **Settings**. Cada menú se genera a partir de la misma tabla de comandos que la cinta, por lo que un comando está en un solo menú, y una fila que abre un cuadro de diálogo termina en "…". **File** muestra además los proyectos recientes (**Open recent**) y los modelos recientes (**Import recent**). **Operations** muestra Setup (amarre), Stock (pieza en bruto) y Origin (origen), un submenú para cada sección de operaciones de mecanizado, Generate, y Simulate, Paths (trayectorias de la herramienta) y Deviate. **View** tiene el submenú **Panels** (mostrar u ocultar los paneles del navegador, de propiedades y de AI Chat, plegar la cinta, configuraciones de paneles, restablecer la disposición) y el submenú **Theme** (los temas, **Browse…** y los modos de visión del color). Cuando la ventana es demasiado estrecha, los menús que no caben pasan a un menú **More**.
- **La cinta de opciones** es una tarjeta situada bajo la barra de aplicación: una fila de botones con sus nombres. No tiene pestañas. La máquina del amarre activo decide lo que contiene, por lo que permanece igual mientras selecciona operaciones de mecanizado.
  - **Setup** tiene {{ <icon name="tree-setup" /> }} **Setup** (la página del amarre activo) y {{ <icon name="tools" /> }} **Tools** (la Tool library).
  - **Los grupos de operaciones de mecanizado** vienen a continuación. Una fresadora tiene 2D, Drill (taladrado), 3D y Probe (palpador), y también Multi-axis (multieje) cuando el archivo de máquina tiene un eje giratorio. Un torno tiene Turning (torneado) y Drill. Una máquina de corte por hilo tiene Wire EDM. Un clic en un botón crea la operación de mecanizado. Un documento sin máquina muestra los grupos de una fresadora de 3 ejes.
  - Los tipos que más usa aparecen primero. Una ventana ancha muestra más de ellos. Los demás están en **More** de su propio grupo. Una operación de mecanizado atenuada explica el motivo en su información emergente. Haga clic derecho en una operación de mecanizado para fijarla: entonces aparece la primera en su grupo (hasta cuatro fijadas).
  - **Run** está siempre a la derecha: {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G), {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) y {{ <icon name="act-post" /> }} **Post** (Ctrl+P). La mitad inferior de **Generate** abre un menú con **Regenerate stale** y **Regenerate all**.
  - Haga clic en el nombre de un grupo para abrir un menú con todos sus comandos. Setup tiene entonces además **Stock** y **Origin** (el decalaje de origen), y Run tiene **Deviate**.
  - Un documento con más de un amarre muestra el amarre activo y su tipo de máquina como nombre del grupo Setup, por ejemplo "Setup2 · Wire EDM". El menú de ese grupo activa otro amarre.
  - En una ventana estrecha, los últimos grupos pasan al menú **»** situado al final de la fila; no se suprime ningún comando.
  - **View > Panels > Ribbon** pliega la cinta hasta los nombres de sus grupos, para que la vista gane espacio. Cada nombre sigue abriendo su menú. **Open ribbon** vuelve a mostrar los botones. CamCraft conserva la elección para el siguiente inicio.
  - **Show machine type on the ribbon** (Settings > Appearance) añade un botón a la izquierda de la fila. Nombra el tipo de máquina del amarre activo, y su lista cambia la máquina de ese amarre.
- **Search commands** es el campo situado a la derecha de la barra de aplicación. Pulse **S** (cuando ningún campo de texto tenga el foco del teclado) o haga clic en él, escriba una parte de un nombre, un grupo o una ruta de menú, y pulse Enter o haga clic en una fila para ejecutar el comando. Un comando que no se puede ejecutar en ese momento aparece atenuado.
- **El navegador** muestra el documento: los modelos {{ <icon name="tree-part" /> }}, los amarres {{ <icon name="tree-setup" /> }} con su pieza en bruto {{ <icon name="tree-stock" /> }}, la máquina {{ <icon name="tree-machine" /> }}, el postprocesado {{ <icon name="act-post" /> }}, los utillajes {{ <icon name="tree-fixture" /> }} y las herramientas {{ <icon name="tools" /> }}, y las operaciones de mecanizado {{ <icon name="tree-op-group" /> }}.
  - Cada fila de operación de mecanizado tiene una palabra de estado: **current**, **never** (todavía no generada), **stale**, **review**, **refused** (el postprocesado la rechaza) o **blocked**. Una fila sin incidencias destacadas o con avisos muestra su palabra al final de la fila; una fila stale o review, o una con avisos, lleva además una marca de aviso. Una fila refused o blocked, o una cuya generación ha fallado, lleva una marca de error y un botón "Show ... in Issues" (con el nombre de la operación de mecanizado) en lugar de la palabra. El botón abre la tarjeta Issues en su fila, donde se indica el motivo. El texto que aparece al pasar el cursor empieza con la palabra de estado y el tipo de la operación de mecanizado, y contiene los avisos de la fila.
  - Las filas se pliegan con sus flechas, y el ojo de una fila la oculta o la muestra. El botón de opción de una fila de amarre lo convierte en el amarre activo. Arrastre una operación de mecanizado para cambiar el orden de operaciones del programa: si la suelta sobre el 30 por ciento superior de una fila, se coloca antes de esa fila, y si la suelta sobre el resto, se coloca después.
  - El teclado funciona en el árbol: las teclas de flecha recorren las filas, Left y Right pliegan y despliegan, Enter abre una fila igual que un clic y F2 cambia el nombre de un grupo de modelos.
  - Las herramientas del documento se gestionan en la ventana **Tool library** (la celda Tools de la cinta o el menú View de este navegador): muestra todas las herramientas y permite abrir, editar y eliminar una. Bajo un amarre, **Tools in this setup** muestra las herramientas que usan las operaciones de mecanizado del amarre, con sus números de herramienta.
  - La fila Machine muestra **not set** con una marca de aviso cuando el amarre no tiene máquina; un clic abre la página de la máquina.
  - Mientras el programa no tiene ninguna operación de mecanizado, una indicación al pie del navegador dice "Setup first: machine, stock and work zero, then the operations in program order." (Primero el amarre: máquina, pieza en bruto y punto cero pieza; después, las operaciones de mecanizado en el orden de operaciones del programa).
  - El mismo estado, el número de avisos y el número de rechazos del postprocesado aparecen en la banda Properties, en las píldoras, en la fila del navegador y en la línea de estado. Una operación de mecanizado que el postprocesado rechaza nunca muestra "OK" ni "up to date".
- **El panel de propiedades** muestra la página de lo que haya seleccionado. Para una herramienta, muestra los ajustes de esa herramienta; la biblioteca de herramientas se consulta en la ventana independiente **Tool library** (vea [Herramientas](@/guide/set-up/tools.md)).
- **La ventana gráfica** muestra el modelo, la pieza en bruto, las trayectorias de la herramienta y la simulación. Es el espacio que dejan libre las tarjetas del navegador y de propiedades, y se dibuja por debajo de ellas. No tiene barra de pestañas.
- **Los mensajes** aparecen como pequeños avisos en la parte inferior derecha de la ventana gráfica. Un mensaje normal desaparece a los pocos segundos; un rechazo o una advertencia permanece hasta que usted lo cierra. Un rechazo del postprocesado y una importación fallida permanecen además en la tarjeta **Issues**.
- **La franja de estado** de la parte inferior muestra tres etiquetas a la derecha: las **unidades**, el **decalaje de origen** que usa el postprocesado del amarre (por ejemplo, G54, o `preset 1` en un postprocesado Heidenhain) y el **postprocesado**. Pase el cursor sobre una etiqueta para leer qué es. La franja no muestra el número de operaciones de mecanizado. **Regenerate all stale** se ejecuta en segundo plano con una tarjeta de progreso y **Cancel**, y la ventana se puede seguir usando.

### Tarjetas, pliegues y píldoras

El navegador, el panel de propiedades y los demás paneles son tarjetas con esquinas redondeadas, una pequeña separación entre ellas y una sombra suave. El espacio de trabajo funciona sobre el gestor de paneles de SolidCraft: puede abrir, cerrar, plegar, redimensionar, apilar y hacer flotar una tarjeta, y guardar la disposición como una configuración de paneles (**View > Panels**). Las configuraciones de paneles guardadas por una compilación anterior se convierten al cargarse. Una configuración que no se puede convertir se rechaza indicando su nombre y se mantiene la disposición predeterminada; la carga nunca reescribe el archivo guardado, por lo que una compilación anterior todavía puede leerlo.

Pliegue una tarjeta lateral y se queda en su sitio como su franja de encabezado: el asidero, el título con su estado en forma de texto y una flecha para desplegar, en la parte superior de su columna y con la anchura de la tarjeta abierta. El resto de la columna pasa a la vista. Un clic en la flecha vuelve a abrir la tarjeta en el mismo sitio y con el mismo tamaño. Un clic o un arrastre sobre una franja plegada no selecciona ni orbita en la vista. El plegado es un estado de la vista: no es un comando y no añade nada a Undo.

### En la ventana gráfica

- **La píldora Display**, en la parte inferior central, es la barra de herramientas de la ventana gráfica. Contiene **Display** y, de forma predeterminada, los controles de la vista: las vistas frontal, superior, derecha e isométrica, orbitar, encuadre, zoom y ajuste de todo. Las trayectorias de la herramienta y el conmutador de estructura alámbrica no están en la barra predeterminada. Muestre las trayectorias de la herramienta con **Operations > Paths**, y elija el aspecto de estructura alámbrica en el menú Display, en **Display mode**. Puede volver a poner los dos botones en la barra. Haga clic derecho en la barra de herramientas, o abra **Settings > Viewport toolbar**, para añadir un botón (otras vistas, proyección, trayectorias de la herramienta, estructura alámbrica, Generate, Simulate, Post), quitar uno, mover uno a la izquierda o a la derecha, o restaurar los botones predeterminados. La barra admite hasta 12 botones. La elección se guarda para usted, no en el proyecto. Las demás herramientas (Move, Rotate, selección a través, Orbit, Pan, Zoom, ejes globales, proyección) están en el menú Display, en el grupo **Tools** de su parte superior. En una vista estrecha, la píldora se reduce solo al botón Display, y su menú muestra los botones de la barra de herramientas como filas. Permanece visible hasta una vista de 128 puntos de ancho y 260 puntos de alto; por debajo de eso, la vista no muestra la píldora ni la brújula de vista.
- **Measure features** (una fila del grupo **Look at** en el menú Display, la tecla **I**, o **Measure** en Search commands) abre el panel **Measure**. La fila aparece marcada mientras la herramienta está activada; elíjala o pulse **I** otra vez para cerrar la herramienta. Haga clic en una cara, una arista o un punto de una pieza, un utillaje o la pieza en bruto: una selección lee su elemento (la altura, el área y la normal de una cara, el diámetro y la profundidad de un agujero, la longitud de una arista, las coordenadas X Y Z de un punto), y una segunda selección añade dX, dY, dZ, la distancia en línea recta y, para dos caras planas paralelas, la separación entre ellas. Las lecturas se dan en el sistema de coordenadas de pieza del amarre activo (la opción predeterminada) o en World, e indican lo exacta que es la malla del modelo. Medir no cambia nada y no añade ningún paso de deshacer. A través de MCP, `measure` da las mismas lecturas.
- **La línea de ayuda** bajo la píldora indica la entrada activa. En reposo, enumera las acciones del ratón. Con un gesto de pantalla táctil, muestra el toque, orbitar con un dedo, encuadre con dos dedos y zoom con pellizco. Con un gesto de panel táctil de precisión, muestra el encuadre y el zoom con pellizco. La línea también indica el modo de cámara mientras se arrastra.
- **La leyenda de alturas**, en la parte superior izquierda, enumera las alturas de la operación de mecanizado abierta, cada una con su color y su valor. Una altura Z se muestra en la vista como un plano. En una operación de mecanizado rotativa, una altura que es un radio se muestra como un cilindro transparente alrededor del eje de rotación, y su valor empieza por "R".
- **La leyenda de tipos de movimiento**, en la parte superior izquierda, enumera las clases de movimiento de las trayectorias de la herramienta que muestra la vista (Feed, avance; Plunge, profundización; Rapid, avance rápido), cada una con el color de su trayectoria de la herramienta. Aparece cuando se muestran las trayectorias de la herramienta, y mientras se ejecuta una simulación. Cede su sitio a la leyenda de alturas mientras está abierto el grupo Heights de una operación de mecanizado, de modo que las dos tarjetas nunca están juntas.
- **Las flechas de dirección** de una trayectoria de la herramienta son pequeñas flechas rellenas de un segundo color (verde azulado en la ventana gráfica oscura). Su tamaño se mantiene aproximadamente igual en todos los niveles de zoom, y una trayectoria de la herramienta larga tiene una flecha para un tramo largo de avance.
- **La brújula de vista**, en la parte superior derecha de la vista, tiene seis puntas de eje. Haga clic en una punta para mirar a lo largo de ese eje; vuelva a hacer clic en ella para mirar desde el lado opuesto. **Home** encuadra toda la escena, y un arrastre sobre la brújula orbita la vista. La vista isométrica es el botón **Iso** de la barra de herramientas. Un rótulo bajo la brújula indica el decalaje de origen activo y la vista.
- **La vista predeterminada** mira desde el lado del operario, de frente y desde arriba (+X, -Y, +Z).
- La página **WCS page** (sistema de coordenadas de pieza) indica, en el texto emergente de un botón de cuarto de vuelta atenuado, por qué está atenuado. Las filas Flip X, Flip Y y Flip Z tienen aspecto de botones.

### Aspecto y contraste

La interfaz usa la paleta de SolidCraft, las tipografías IBM Plex y su regla de contraste: el texto principal tiene un contraste de al menos 4.5:1 y las etiquetas secundarias de al menos 3:1 en los temas integrados. La pestaña de operación de mecanizado abierta y los botones principales habilitados usan un relleno de acento más oscuro para que sus etiquetas cumplan esa regla. La píldora **Donate** es un control sencillo de la barra de la aplicación, en el tono propio de la barra, de modo que **Generate** sigue siendo la única acción principal. Las advertencias, los errores y los éxitos conservan sus propios colores. Las ventanas, los cuadros de diálogo y los menús tienen un borde muy fino, esquinas más redondeadas y una sombra, y los controles de formulario (casillas, botones, listas desplegables, campos numéricos) son los del kit; un campo numérico del que usted sale sin escribir conserva su valor exacto.

Pase el puntero por cualquier botón de la cinta para leer lo que hace. Una operación de mecanizado que todavía no tiene herramienta no aparece en gris: su información emergente dice lo que necesita, por ejemplo "Chamfer needs a chamfer mill or spot drill; add one in Tools" (el achaflanado necesita una fresa de avellanar o una broca de centrar; añada una en Tools), y un clic abre la biblioteca de herramientas. Una operación de mecanizado atenuada explica el motivo, por ejemplo "No stock yet - set up stock first (Setup > Stock)" (todavía no hay pieza en bruto: defínala primero).

Todos los atajos de teclado y gestos de ratón, para Windows, Linux y macOS, están en la página [Teclado y ratón](@/guide/getting-started/keyboard-and-mouse.md).

### La página de inicio

Cuando usted inicia CamCraft sin indicar ningún archivo, vuelve a abrir el proyecto que estaba abierto en el último cierre correcto si **Reopen the last project at start** está activado (Settings > Appearance). En caso contrario, muestra la página de inicio en lugar de los paneles. La página enumera sus proyectos recientes, los más nuevos primero. Haga clic en un proyecto para abrirlo. Un archivo de proyecto que ya no está en su sitio aparece atenuado y marcado como **(missing)**; pase el cursor sobre él para ver dónde estaba. La página también tiene **Open project…**, **New project** y **Back to the project**.

El botón **Home** de la barra de la aplicación vuelve a mostrar la página en cualquier momento. Púlselo otra vez, o elija **Back to the project**, para volver a su documento. La página se cierra sola cuando cambia el documento, por ejemplo cuando se abre un proyecto. Si tiene cambios sin guardar, al abrir un proyecto desde la página se le pide antes confirmación, como al abrir cualquier proyecto. **Help > About CamCraft** muestra el número de versión.

### Abrir un proyecto de ejemplo

Un paquete de la versión publicada incluye proyectos de ejemplo en una carpeta `examples` junto al programa. Elija **File > Open example** y escoja un proyecto. La lista muestra los archivos de proyecto (`.cc` y `.camproj`) de esa carpeta ordenados por nombre. Si la carpeta no contiene ninguno, el elemento dice **No example projects**. El elemento no aparece cuando falta la carpeta ni en la versión para navegador. Si tiene cambios sin guardar, al abrir un ejemplo se le pide antes confirmación, como al abrir cualquier proyecto.

### Abrir un archivo desde la línea de comandos

El ejecutable de escritorio admite un archivo en la línea de comandos:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Un archivo de modelo se importa; un archivo de proyecto se abre. La ruta puede ir acompañada de opciones. Un archivo ilegible, una extensión desconocida o varias rutas de archivo producen un mensaje de estado `open refused` y dejan un proyecto vacío. Consulte [Línea de comandos](@/guide/automate/cli.md#open-a-file-in-the-window) para ver las extensiones admitidas y la diferencia con la herramienta sin interfaz gráfica. La apertura sin interfaz gráfica de un proyecto cuyo archivo de modelo vinculado ha cambiado desde el último guardado abre igualmente el proyecto: el archivo cambiado se vuelve a importar, y la apertura no se considera fallida.

### Qué se ve después de abrir un documento

Al abrir un documento, la cámara encuadra la pieza y la pieza en bruto abiertas, de modo que al orbitar se gira alrededor de la pieza y no alrededor del punto de mira de la vista anterior. Pulse F para volver a encuadrar en cualquier momento. En un torno, la ventana gráfica coloca el eje del husillo de izquierda a derecha, con el carro transversal hacia arriba (un centro de torneado y fresado, que es un torno con herramienta motorizada, mantiene la vista de fresado). Esto cambia solo la vista, no el decalaje de origen ni el programa postprocesado.

### Avisos de actualización

La aplicación de escritorio consulta GitHub Releases al arrancar, como máximo una vez cada 24 horas. Cuando encuentra una versión más reciente, aparece **Update available: vX.Y.Z** sobre la vista. Selecciónelo para abrir las notas de la versión en su navegador. Para desactivar las comprobaciones al arrancar, desmarque **Check for updates** en **Settings**.

### Acerca de

**Settings** tiene una sección **Acerca de**: qué es CamCraft, los enlaces del responsable del mantenimiento y del repositorio, la **Version**, el **Build time** y el **Source commit** de la compilación, enlaces a los avisos de terceros y a la licencia de CamCraft, y una lista **Contributors** de nombres de usuario públicos de GitHub. La lista se guarda en la compilación y se muestra sin conexión; una compilación que no la tiene lo indica. No se incluyen los bots, el responsable del mantenimiento ni los nombres de usuario de la lista de exclusión. CamCraft es independiente de Autodesk, propietaria de la marca registrada HSMWorks.

### Temas y lectores de pantalla

La cinta, los rótulos de sus grupos y el árbol del navegador toman sus tamaños y colores del tema, de modo que el texto y los glifos se leen con claridad tanto en Horizon Day como en Teal Night. Las filas del navegador, sus conmutadores de ojo y las filas del menú contextual llevan etiquetas de accesibilidad, para que un lector de pantalla o una prueba automatizada puedan nombrarlos.

La lista de temas de la página **Appearance** de **Settings** muestra primero **Dark** y **Light**, y después los temas integrados del aspecto de SolidCraft, como Nord, Gruvbox, Tokyo Night y SolidCraft 95. La lista corta de temas (**View > Theme**) termina en **More themes…**, que abre esa página. Un tema cambia las ventanas, los menús y los paneles; la vista 3D conserva el fondo de Dark o de Light, de modo que las trayectorias de la herramienta, los movimientos y las advertencias se leen igual en todos los temas. **Browse…** carga un archivo de tema en el formato propio de CamCraft o en el formato de temas de SolidCraft. Un tema que el modo de visión del color activo no puede leer se rechaza al elegirlo, con un mensaje que lo nombra ("theme not selected: ..."), y no cambia nada.

### Grosor de línea y suavizado de bordes

Abra **Settings** en la barra de la aplicación y seleccione **Graphics** para configurar cómo dibuja la ventana gráfica:

- **Line width** (1, 1.5, 2 o 3 pt; 1.5 es el valor predeterminado) define el grosor de las trayectorias de la herramienta, los planos de altura, los contornos y los ejes. Estas líneas siempre tienen los bordes suavizados.
- **Anti-aliasing** (Off, 2x o 4x; 4x es el valor predeterminado) suaviza los bordes de los modelos y de la pieza en bruto. 4x es la opción que más memoria gráfica usa; redúzcalo en un chip gráfico integrado lento. Un valor que el dispositivo gráfico no ofrece se muestra, pero no se puede elegir.

Ambas opciones se conservan para el siguiente arranque.

La ventana **Settings** tiene una lista de páginas a la izquierda y un campo de búsqueda que encuentra un ajuste en cualquier página. Una elección se muestra al instante, pero solo se guarda cuando hace clic en **Apply** u **OK**. **Cancel**, o Esc, deshace todos los cambios. **Restore page defaults** devuelve la página abierta a sus valores predeterminados. Los ajustes no están en el historial de deshacer.

## La tarjeta Issues

La **Issues card** es la ventana de información y errores situada debajo de la vista. Es una tarjeta del contenedor de paneles como las demás, así que puede acoplarla, plegarla y dejarla flotante. Una disposición nueva empieza con ella cerrada, y una tarjeta cerrada se muestra como una píldora. Su fila de pestañas tiene tres pestañas: **Issues**, con el número de problemas abiertos; **Jobs**, con el número de generaciones en curso y en espera; y **Checks**. La tarjeta se abre en Issues.

### Issues

La pestaña Issues tiene una fila por cada problema abierto. Cada fila es una ficha de informe: su título es la causa en una frase, su subtítulo es la palabra que indica su nivel (failed, stale, review o note), y tiene un solo botón de corrección. Despliegue una fila para ver sus detalles; **Copy details** copia la causa completa, y la causa también está en el texto que aparece al pasar el cursor sobre la fila. El botón **Report** de la tarjeta abre la ventana para informar de un problema. Su botón **Delete** no elimina nada: un problema desaparece cuando se corrige su causa, y la línea de estado así lo indica. Las filas con fallo aparecen primero, y el número de la pestaña cuenta todas las filas.

| La causa | El botón | Qué hace |
|---|---|---|
| La herramienta no es adecuada para la operación de mecanizado | **Choose tool** | Abre la página de la operación de mecanizado en su fila de herramienta (Tool) |
| El postprocesado rechaza la operación de mecanizado | **Show warnings** | Abre la página de la operación de mecanizado |
| La última generación de la operación de mecanizado falló (un estado Failed almacenado; consulte [Cómo leer un rechazo](@/guide/reference/refusals.md)) | **Regenerate** | Genera de nuevo la operación de mecanizado, como lo hace su botón Generate |
| Hay una ventana **Post refused** abierta | **Show refusal** | Trae esa ventana al frente |
| La trayectoria de la herramienta está obsoleta | **Regenerate** | Genera de nuevo la operación de mecanizado, como lo hace su botón Generate |
| La operación de mecanizado tiene advertencias que leer | **Show warnings** | Abre la página de la operación de mecanizado |
| La operación de mecanizado solo tiene notas sobre la entrada | **Show warnings** | Abre la página de la operación de mecanizado |
| Un amarre no tiene máquina | **Choose machine** | Abre la página de máquina (Machine) de ese amarre |

Una operación de mecanizado que nunca se ha generado no tiene fila; el navegador la muestra como **never**. Las filas leen el mismo estado de la operación de mecanizado que el navegador, la banda Properties y la línea de estado, de modo que los cuatro nunca se contradicen. La tarjeta es el único lugar que indica el motivo de un fallo: una generación fallida abre la tarjeta en su fila, y la banda y la fila del navegador remiten a ella. Una fila de rechazo permanece después de que edite el documento, y añade "The document has changed since." La fila desaparece cuando un postprocesado se completa con éxito, cuando cierra la ventana **Post refused** o cuando abre o inicia otro documento.

### Jobs

La pestaña Jobs tiene una fila para la generación en curso: la operación de mecanizado, el tiempo que lleva en ejecución, cuánto ha avanzado (un porcentaje, o un paso cuando el generador no da un total), una barra y **Cancel**. Cada trabajo en espera también tiene una fila con **Cancel**. El botón Cancel de una fila detiene solo ese trabajo, y la cola continúa; **Cancel generation**, en la superposición de la vista, sigue deteniendo el trabajo en curso y descartando la cola. Debajo, la pestaña enumera las operaciones de mecanizado fallidas y rechazadas (cada una dice "see Issues"), los fallos que ningún estado de operación de mecanizado registra, con su causa completa, y los últimos finales de generación, tanto completados como cancelados. El rótulo de la pestaña cuenta por separado los fallidos y los rechazados, por ejemplo "Jobs 0 · 1 failed". Un postprocesado en ejecución ocupa la primera fila.

### Checks

La pestaña Checks tiene tres filas: **Collision**, **Machine travel** y **Fixture**. Cada una indica si la comprobación se superó, falló o no se ejecutó. Una comprobación se supera solo cuando todas las operaciones de mecanizado tienen una trayectoria de la herramienta actualizada y no se ha encontrado nada; en caso contrario no se ejecutó, e indica cuántas. Sin máquina, las comprobaciones de recorrido y de utillaje no se ejecutan. La fila Fixture cuenta sus cuerpos. Si no encuentra ninguna colisión y omite un cuerpo, muestra **partly checked** y "Not checked: ghost (no geometry to read)." Una comprobación fallida se muestra en el rótulo de la pestaña ("Checks · 1 failed"). El bloqueo del postprocesado sigue aplicándose.

### La píldora Issues

Pliegue o cierre la tarjeta y se convierte en la **Issues pill**, en la parte inferior izquierda de la vista. La píldora muestra "Issues" y después un glifo y los recuentos en forma de texto, por ejemplo "1 failed · 1 note". Una ventana **Post refused** abierta se cuenta aparte como "refused", de modo que el recuento "failed" es igual al de las operaciones de mecanizado fallidas y rechazadas en la píldora del navegador. Un clic en la píldora vuelve a abrir la tarjeta. El botón de cierre de la píldora no la borra ("Issues cannot be cleared"): los problemas desaparecen cuando se corrigen sus causas.

<a id="a-first-toolpath"></a>

## Una primera trayectoria de la herramienta

1. **Importe un modelo.** Elija **File > Import model…** y seleccione un archivo STL, OBJ o STEP. Si una retícula importada tiene agujeros, la página del modelo tiene **Repair mesh**, que fusiona vértices, rellena agujeros e informa de lo que ha cambiado. Las envolventes cerradas STL y OBJ con las caras orientadas hacia dentro se vuelven hacia fuera al importarlas, para que sus comprobaciones de sólido usen el exterior de la pieza. Una envolvente cerrada STEP cuya retícula se genera con paredes ausentes puede cargarse como **Incomplete** para visualizarla y para configurar el amarre. Su página identifica el agujero; el postprocesado rechaza todas las operaciones de mecanizado sobre ella. Vuelva a exportar un modelo correcto o importe un STL; aumentar el límite de facetas no repara las paredes ausentes.
2. **Defina la pieza en bruto.** Haga clic en {{ <icon name="tree-stock" /> }} **Stock**. La pieza en bruto es una caja, un cilindro o una copia de un modelo.
3. **Coloque el origen pieza.** Haga clic en {{ <icon name="tree-wcs" /> }} **Origin** para definir el sistema de coordenadas de pieza (WCS) en el que se escribe el programa.
4. **Añada una herramienta.** Haga clic en {{ <icon name="tools" /> }} **Tools**, después en **New...** y en **New tool…**. Introduzca el tipo y el tamaño de la herramienta de corte y elija **Add tool**. Consulte [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md) para ver los portaherramientas, los números de herramienta y la importación y exportación de bibliotecas `.camtools`.
5. **Añada una operación de mecanizado.** Elija una de un grupo de operaciones de mecanizado, por ejemplo {{ <icon name="op-face" /> }} **Face** en el grupo 2D. Su página se abre con pestañas: Geometría (Geometry), Alturas (Heights), Pasadas (Passes), Movimiento de aproximación / Salida de la herramienta (Lead in / Lead out), Avances (Feeds) (y Máquina (Machine) en algunos tipos). Cada tipo muestra solo las pestañas para las que tiene ajustes.
6. **Genere.** Haga clic en {{ <icon name="act-generate" /> }} **Generate** en la parte inferior de la página. **Apply** confirma los ajustes editados sin generar; **Clear toolpath** quita la trayectoria de la herramienta, pero conserva la operación de mecanizado.
7. **Compruébelo.** Use {{ <icon name="act-simulate" /> }} **Simulate** para reproducir el programa sobre la pieza en bruto, y {{ <icon name="tree-stock" /> }} **Deviate** para comparar la pieza en bruto mecanizada con el modelo.
8. Use {{ <icon name="device-floppy" /> }} **Save** para guardar el proyecto (`.cc`) y {{ <icon name="act-post" /> }} [haga su postprocesado](@/guide/check-and-post/posting.md).

Más tareas: [Flujos de trabajo habituales](@/guide/getting-started/workflows.md).

Primeras piezas completas, cada una en una máquina: [Su primera pieza en router](@/guide/getting-started/first-router-part.md) (un trabajo en router con material en hoja) y [Su primera pieza de 4 ejes](@/guide/getting-started/first-4axis-part.md) (trabajo 3+1 indexado en una Tormach 770MX con un microARC 4). En la misma máquina, [Su primer programa continuo de 4 ejes](@/guide/getting-started/first-continuous-4axis-part.md) realiza el postprocesado de un programa que gira A durante los movimientos de avance y lo ejecuta en vacío.

## Deshacer

Cada cambio en el documento es un comando, así que Ctrl+Z y Ctrl+Y (Cmd+Z y Cmd+Y en macOS) recorren paso a paso las importaciones, la pieza en bruto, las herramientas, los ajustes de las operaciones de mecanizado y los amarres. Los cambios de tema, el movimiento de la vista, el paso del cursor y la posición de reproducción de la simulación no forman parte del historial.

Antes de importar un modelo, lea [Unidades y coordenadas](@/guide/reference/units-and-coordinates.md): un archivo STL u OBJ no tiene unidades, y es fácil pasar por alto un error de 25.4 veces.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
