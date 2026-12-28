+++
title = "Herramientas y bibliotecas de herramientas"
description = "Cree herramientas, defina portaherramientas y números de herramienta e intercambie bibliotecas de herramientas de CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

<a id="create-and-edit-a-tool"></a>

## Crear y editar una herramienta

Abra {{ <icon name="tools" /> }} **Tools** a la izquierda de la cinta de opciones. Elija **New...** y después **New tool…**, dé a la herramienta un nombre único y seleccione su tipo. Introduzca los valores del cortador, de los canales, del mango, del portaherramientas, de la velocidad y del avance. Elija **Add tool** para guardarla.

**Tools** abre la ventana independiente **Tool library**, no un panel acoplado. Puede mantenerla abierta junto a la vista gráfica mientras Properties muestra otro elemento. La antigua pestaña acoplada Tool library ya no existe. **View > Tool library…** también abre la ventana. En **Cutting tools**, elija **Document** para las herramientas del trabajo o **Catalog** para las herramientas integradas. Los filtros por tipo de herramienta y por nombre se aplican a ambos orígenes. **My library** muestra sus propios componentes de herramienta (consulte [Componentes y conjuntos apilados de herramienta](#tool-components-and-stacks)).

La ventana tiene un encabezado y un pie en cada página. El encabezado contiene el acceso para volver, el nombre de la página y las pestañas **Cutting tools** (herramientas de corte) y **Holders** (portaherramientas). El pie muestra una indicación y los botones de la página: **Close** en una lista, o **Duplicate**, **More**, **Revert** y **Apply** en una herramienta abierta. Una herramienta nueva tiene ahí **Cancel** y **Add tool**.

**Duplicate** está desactivado mientras el editor contiene un borrador que no ha aplicado: los campos de la herramienta, una selección de portaherramientas o un contorno de portaherramientas Custom, un cuerpo importado o recolocado, o un conjunto apilado de componentes distinto del guardado. El texto emergente nombra cada borrador con cambios sin aplicar. **Apply** los aplica todos. Un clic en el botón desactivado no hace nada y conserva el borrador. Después de aplicar el borrador, Duplicate vuelve a funcionar. **Export…** y **Save to My tools**, en **More**, esperan por el mismo motivo: escriben la herramienta guardada, no los valores que ha escrito.

La lista de herramientas tiene una fila de encabezado con un cuadro de búsqueda, **Search tools**. La búsqueda examina el nombre, el tipo, el diámetro, el portaherramientas, el número de herramienta, el número de pieza y el proveedor. El encabezado muestra "N of M tools" (N de M herramientas). La barra lateral izquierda muestra cada categoría de herramienta. La lista tiene una columna **Recipes** y una columna **in document**.

Haga clic en el encabezado de una columna para ordenar la lista: el primer clic ordena de la A a la Z, el siguiente de la Z a la A y el tercero vuelve al orden original. Los encabezados desde **T** hasta **Recipes** permiten ordenar; la columna del dibujo y las columnas de marcas, no. La ordenación solo cambia la vista: no modifica ninguna herramienta ni añade nada a Undo.

En la lista Document, la columna **Holder** indica qué portaherramientas tiene una herramienta:

| Portaherramientas | La herramienta tiene | Longitud de calibre |
|---|---|---|
| Un nombre, por ejemplo "BT40 ER32 x 115" | un portaherramientas de biblioteca | la longitud de calibre más el voladizo |
| **Drawn** | un perfil de portaherramientas dibujado | **Unknown** |
| **Body** y un nombre de archivo | un cuerpo importado | **Unknown**, o un guion en el caso de un cuerpo de torno |
| **Assembly** | un conjunto apilado de componentes | un guion: abra la herramienta para ver su conjunto apilado |
| **No holder** | ningún portaherramientas | un guion |

Un perfil dibujado y un cuerpo importado no declaran ninguna longitud de calibre, y CamCraft no la deduce a partir del contorno. Sitúe el puntero sobre la celda Holder para ver qué usan las comprobaciones de colisión. Para una herramienta de fresado con **No holder**, usan el cilindro portaherramientas obtenido de las cotas de la herramienta, y el texto indica su tamaño.

Para cambiar una herramienta del documento en esta ventana, selecciónela en la lista Document y elija **Edit...**. La herramienta ocupa toda la ventana, con su dibujo junto a los campos; **‹ List** vuelve a la lista. Los campos están en las secciones **Tool**, **Geometry**, **Holder**, **Cutting data** y **Details** (el grupo de material y los datos de catálogo). Cambie los campos y elija **Apply**: los números, el portaherramientas y el nombre son un solo paso de deshacer. Si se rechaza uno de ellos, no se guarda nada y se mantiene cada valor escrito. Cuando sale de la herramienta con **‹ List**, a otra página o con **Close**, sus cambios también se aplican. **Revert** los descarta. La ventana mantiene su propio borrador; escribir ahí no sobrescribe un borrador separado de Properties. Seleccionar una herramienta en la ventana no cambia la herramienta de Properties.

Una herramienta abierta muestra el nombre, el número de herramienta, el número de dientes, el ángulo de hélice, el material de la herramienta y el corte al centro. También muestra el voladizo y la longitud de la herramienta medida desde la línea de referencia del husillo que resulta de él. Una comprobación del rango de sujeción le avisa cuando el mango está fuera del rango de sujeción del portaherramientas. El voladizo sigue la longitud de la herramienta fuera del portaherramientas (canales y mango juntos) hasta que escriba su propia medida. Nunca puede ser mayor que esa longitud: la página lo indica cuando una herramienta más corta lo reduce. La vista predeterminada es un dibujo lateral de la herramienta a escala.

Cuando añade una herramienta en una máquina con alojamientos reservados, la ventana muestra el mismo número de herramienta siguiente que da **Add tool**. Una máquina cuyos alojamientos para palpador están todos ocupados recibe un rechazo que indica qué hacer. Si la velocidad de la herramienta está fuera del rango del husillo de la máquina montada, la ventana y la herramienta MCP `add_tool` avisan de inmediato. La comprobación de la máquina indica la solución: edite la velocidad de la herramienta o aplique datos de corte.

Todavía puede seleccionar una herramienta del documento en el navegador para editar sus ajustes en Properties. **Edit tool shape** abre la ventana de forma existente; si Properties muestra otra herramienta, primero pasa a esta herramienta para editar la forma. Las ediciones y las importaciones entran en el historial de deshacer. Un cambio de geometría puede dejar obsoletas las operaciones de mecanizado que usan la herramienta. Vuelva a generar esas operaciones de mecanizado antes de postprocesar (postprocesado).

El origen **Catalog** de la ventana Tool library ofrece herramientas integradas. Elija **Add** junto a un elemento disponible para copiarlo en el documento. La copia se puede editar después. La sección **Details** del editor guarda el grupo de material, el número de pieza, el proveedor, el recubrimiento y las notas; el ángulo de hélice está en la sección **Geometry**. Acompañan a la herramienta en un proyecto y en una biblioteca. La importación empareja las herramientas por el nombre, no por el número de pieza.

Un macho de roscar guarda su sentido de rosca. El editor de machos de roscar tiene una casilla **Left-hand tap**. La indicación de la fila dice que un postprocesado que no declare `leftHandTapping` rechaza este macho de roscar al postprocesar. Las herramientas anteriores son a derechas. El postprocesado de Haas escribe un roscado rígido a izquierdas como G74 con M04. Los demás postprocesados integrados no escriben ningún ciclo fijo de roscado a izquierdas, por lo que CamCraft rechaza en todos ellos un macho de roscar a izquierdas al postprocesar, antes de que se escriba ningún archivo NC. El mensaje nombra la operación de mecanizado: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. La salida a derechas no cambia. El sentido de rosca acompaña a la herramienta en los proyectos, en las bibliotecas de herramientas y al deshacer.

Un cortador también guarda su sentido de corte. Cada tipo de herramienta que hace girar un husillo tiene una fila **Left-hand cutter (M4)**. Un cortador a izquierdas genera `M4` en el postprocesado. Un postprocesado que no puede invertir el husillo rechaza un cortador a izquierdas e indica su nombre, tanto al crearlo como al postprocesar. Un cambio del sentido de corte deja obsoletas las operaciones de mecanizado que usan la herramienta. Un proyecto con un cortador a izquierdas necesita la versión 83 o posterior del archivo de proyecto.

Elija **Edit tool shape** para abrir `Tool shape: <name>`. Primero aparece la biblioteca de portaherramientas, seguida de las pestañas **Body** (cuerpo) y **Profile** (perfil). Las importaciones de cuerpos y los perfiles dibujados se editan allí; Properties conserva los ajustes de la herramienta. **Close** cierra la ventana de forma y conserva la herramienta.

La vista previa lateral dibuja las bandas del portaherramientas que usa la comprobación de colisión. Para un portaherramientas predeterminado de la máquina que no haya cambiado, incluye el mínimo conservador del cilindro de parámetros que usan las comprobaciones. La vista 3D del cuerpo aparece mientras un botón Pick está activado para seleccionar una punta o un eje.

La vista previa 3D de la ventana Tool library dibuja ranuras helicoidales en cada herramienta con parte cortante: las fresas frontales, de punta esférica y tóricas, la fresa de conicidad (achaflanado), las fresas para chaveteros, para ranuras en T, de cola de milano y tipo lollipop, la fresa de forma, las fresas de roscar, la broca helicoidal y el macho de roscar. El número de dientes y el ángulo de hélice se toman de la herramienta. Las herramientas de torno, el palpador, el electrodo y las herramientas de haz y de hilo conservan un modelo de revolución liso. Las ranuras helicoidales son solo una representación gráfica: las comprobaciones de colisión, de sobrecorte y de verificación, la simulación y las trayectorias de la herramienta conservan la envolvente de revolución completa de la herramienta. Un tema da color al portaherramientas, al mango y a las ranuras helicoidales con las claves `tool_model_holder`, `tool_model_shank` y `tool_model_flute`.

Una **Waterjet nozzle** es un tipo de herramienta para máquinas de corte por chorro de agua (consulte [Tipos de máquina](@/guide/check-and-post/machines.md)).

**Las fresas para ranuras en T, para chaveteros y de cola de milano** cortan una contra despulla, con una operación de mecanizado [Contra despulla en ranura](@/guide/operations/operations-2d.md#slot-undercut). El diámetro es el de la cabeza, la longitud de corte es la altura de la cabeza, y el diámetro y la longitud del mango son los del cuello. Una fresa de cola de milano tiene además un **Flank angle**, el ángulo entre su cara inferior y su flanco, y un **Corner radius**, el radio de la esquina de su punta. La cabeza alcanza su anchura máxima en el ecuador de esa esquina, a un radio de la esquina por encima de la punta; un radio de la esquina de 0 es una esquina viva. La geometría de la contra despulla, las comprobaciones de sobrecorte y la simulación de la pieza en bruto leen el radio de la esquina, y el editor de herramientas lo muestra.

Una **Lollipop cutter** tiene una cabeza esférica sobre un cuello más estrecho. El diámetro es el de la bola. La longitud de corte indica dónde el cuello sale de la bola, no la altura de la bola: la bola continúa hasta un diámetro por encima de la punta. Una bola de 10 mm con un cuello de 4 mm admite una longitud de corte desde 5 mm hasta unos 9.583 mm; una longitud de corte de 10 mm se rechaza. El diámetro y la longitud del mango son los del cuello, y la fresa declarada debe contener la bola entera. Las comprobaciones de sobrecorte y la simulación de la pieza en bruto evalúan la bola entera.

**Centre cutting** indica si la fresa puede profundizar en el material. Ajústelo según las especificaciones de la herramienta real. Las herramientas de torneado tienen además ajustes de orientación o de la esquina referenciada por contacto. Estos describen el punto que se referencia por contacto en la máquina; consulte [Torneado](@/guide/operations/operations-turning.md).

### Herramientas de torno del catálogo

Las cinco herramientas de torno del catálogo integrado (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` y `TD-1732-60`) declaran metal duro como material de la herramienta, por lo que las sugerencias de datos de corte dan respuesta para ellas. `TN-1600-0R8` arranca a 2500 rpm, que está dentro del límite del husillo de la Tormach 15L Slant-PRO, de modo que una primera operación de mecanizado de refrentado en esa máquina pasa el postprocesado.

## Datos de corte para madera y plásticos

En la pestaña **Feeds** de una operación de mecanizado, abra **Cutting data** y seleccione **Workpiece material**. Las opciones incluyen **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** y **HDPE**. La lista incluye también el metal **Copper (C11000)**, con sus propias filas de datos de corte. Indique también el **Tool material** y el **Flutes** de la herramienta. La sugerencia muestra la velocidad de corte, el avance por diente, las rpm del husillo y el avance. **Apply suggestion** escribe el husillo y el avance como un único cambio que se puede deshacer; antes, aplique o revierta cualquier otra modificación de la página de la operación de mecanizado.

Por ejemplo, para una cajera en contrachapado con una fresa frontal de metal duro, seleccione Plywood, Carbide y el número de dientes real de la fresa. Lea las rpm y el avance sugeridos y las notas sobre límites de la máquina antes de aplicar. Las tablas de materiales para router usan el diámetro de la fresa para elegir el avance por diente. Un límite del husillo cambia las rpm sugeridas y recalcula el avance a esas rpm para mantener el avance por diente; la lectura lo indica cuando lo hace. Son sugerencias iniciales: compruébelas con las especificaciones de la fresa y de la máquina.

Si falta un material, el material de la herramienta o el número de dientes, se muestra **No suggestion** con el motivo. Proporcione el dato indicado; CamCraft no lo adivina. El grupo **Cutting data** del editor de herramientas tiene además **Add material row** para guardar sus propias rpm y su propio avance para cada material. **Apply** guarda esas filas. Un material repetido, o unas rpm o un avance que no sean positivos, se rechazan con un mensaje que nombra la herramienta. Las filas y la selección de material acompañan al proyecto.

## Recetas

En la ventana Tool library, la sección **Cutting data** de una herramienta abierta contiene una receta para cada material de pieza. Una receta es la velocidad del husillo y el avance de la herramienta para ese material. La sección lo explica en la parte superior. La fila del material de la pieza en bruto tiene una estrella. Cada fila muestra también la velocidad de corte y el avance por diente que resultan de su velocidad y su avance.

- **Add material…** añade una fila para un material para el que la herramienta no tiene ninguna fila.
- **Suggest feeds and speeds** (sugerir avances y velocidades) rellena una fila a partir de las tablas de datos de corte.
- **Copy recipes from tool…** copia las filas de otra herramienta.

Elija **Apply** para conservar las filas. Compruebe cada valor sugerido con las especificaciones de la fresa y de la máquina.

<a id="holders-and-profiles"></a>

## Portaherramientas y perfiles

Una herramienta de fresado sin cuerpo personalizado usa el cilindro del portaherramientas definido por su diámetro y su longitud. La pestaña **Profile** del editor ofrece **Draw holder** y **Draw cutter**. Un perfil de portaherramientas personalizado es una tabla de posiciones axiales, radios y radios de arco opcionales. Elija **Apply profile** para guardarlo. **Draw cutter** edita el contorno de la fresa, del cuello y del mango; elija **Apply cutter** para guardar ese contorno.

La **Holder library** (biblioteca de portaherramientas), debajo del perfil del portaherramientas, ofrece portaherramientas integrados BT30, BT40, CAT40, Tormach TTS y de mango recto. Seleccione **Library holder**, defina la longitud de calibre y el voladizo, y elija **Apply holder**. La longitud de calibre va desde la línea de calibre del husillo hasta la punta del portaherramientas. El voladizo va desde la punta de la herramienta hasta la punta del portaherramientas. El selector comprueba que el mango de la herramienta se ajuste al amarre seleccionado. La herramienta guarda el portaherramientas aplicado por su nombre en la biblioteca, y Properties muestra el diámetro y la longitud del portaherramientas de esa entrada. La tabla del perfil muestra su contorno. Si edita un punto y elige **Apply profile**, el portaherramientas pasa a ser un perfil personalizado.

El portaherramientas de la biblioteca es una referencia: su nombre de entrada, su longitud de calibre y su voladizo acompañan a la herramienta. Por tanto, una entrada corregida de la biblioteca llega a las herramientas que la nombran. Una entrada desconocida o un ajuste no válido se rechazan con un mensaje que indica su nombre; CamCraft no lo sustituye por otro portaherramientas. Aplicar un contorno sin cambios conserva la referencia. Editar un punto lo convierte en personalizado.

**Cambio incompatible en los archivos:** las referencias a portaherramientas requieren la versión 70 o posterior del formato de proyecto y la versión 4 o posterior de `.camtools`. Las compilaciones anteriores que solo admiten la versión 69 del proyecto o la versión 3 de la biblioteca de herramientas rechazan estos archivos más nuevos. Una copia dibujada antigua se carga como un perfil personalizado con el mismo contorno. Un cilindro de portaherramientas antiguo conserva sus propias cotas; ninguno de los dos se convierte de forma silenciosa en una referencia a la biblioteca.

La biblioteca de portaherramientas tiene ahora más conicidades y portaherramientas:

- Portaherramientas HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 e ISO30 para router, cada uno con portapinzas ER y portaherramientas Weldon de bloqueo lateral. Cada conicidad HSK es además un montaje de husillo que un archivo de máquina puede nombrar.
- Portaherramientas BT50 y CAT50 con puntas ER y Weldon.
- Portaherramientas SK50 (ER16 a ER50, Weldon) y portapinzas ER50 en las conicidades BT40, CAT40, SK40, BT50, CAT50 y SK50.
- Portaherramientas de ajuste térmico DIN 69882-8 en cada conicidad excepto TTS, HSK-A125 y HSK-E25. El selector los agrupa en una sola entrada "<taper> Shrink", por ejemplo "HSK-A100 Shrink".
- Portaherramientas de expansión hidráulica en HSK-A63, con agujeros de sujeción de 6 a 32 mm. El selector muestra una sola fila, "HSK-A63 Hydraulic". El cuerpo se dibuja como un único cilindro recto más ancho que el portaherramientas real, por lo que la comprobación yerra del lado de la seguridad.
- Pinzas ER integradas de ER11 a ER40. Un portapinzas ER integrado, una pinza y una herramienta sólida integrada forman un conjunto de herramienta.

La pestaña **Holders** de la ventana Tool library abre la página **Holders**. Su cuadro de búsqueda, **Search taper, clamp, size or name**, lee la conicidad, el amarre, un tamaño y el nombre. Los portaherramientas de la biblioteca están en una sección plegable para cada conicidad; sus propios portaherramientas están en una lista aparte. Haga clic en un portaherramientas, o pulse Enter o Space en la fila que tiene el foco, para ver sus datos y las herramientas que lo usan. Un portaherramientas integrado no se puede editar. Elija **Copy as user holder** para crear un portaherramientas que pueda editar. Un portaherramientas de usuario se abre en un formulario: conicidad, amarre, rango de amarre, longitud de calibre y diámetros. Un dibujo muestra la punta del husillo y el rango de mangos. **Apply** actualiza en un solo paso de deshacer cada herramienta que usa el portaherramientas. CamCraft rechaza una modificación que rompa el ajuste de una herramienta, y nombra la herramienta.

En el formulario, **Body diameter** es la parte de acero más ancha del cuerpo por debajo de la brida. Solo un portaherramientas de ajuste térmico permite editarlo: un cuerpo ER o Weldon es tan ancho como su punta, así que en ese caso edite **Nose diameter**. **Largest diameter** es de solo lectura y muestra el valor del dibujo: la brida o el cuerpo, lo que sea más ancho. Un portaherramientas de ajuste térmico cuyo cuerpo queda cubierto por la brida no puede volver a leerse con un cuerpo más pequeño que su acero: el formulario y la herramienta MCP `edit_user_holder` lo rechazan con un mensaje que lo nombra, o bien el portaherramientas se abre en el editor de componentes.

**Export…** escribe los portaherramientas de usuario del documento en un archivo de portaherramientas (`.camcomponents`). **Import…** lee un archivo de este tipo y añade sus portaherramientas como portaherramientas de usuario del documento, en un solo paso de deshacer. Las herramientas MCP `export_holders` y `import_holders` hacen lo mismo.

El formulario de un portaherramientas de usuario también permite editar el contorno punto por punto. **Edit outline…** abre la cuadrícula **Outline points**: una fila por cada punto, con su **Height** y **Radius** en mm, y una papelera para eliminarlo. **Add point** añade una fila y **Cancel outline** descarta la edición. Cada celda admite una longitud de 0 a 1000 mm; un valor que no sea una longitud, o que esté fuera de ese intervalo, se rechaza indicando el nombre de la celda (por ejemplo "Point 3 radius must be from 0 to 1000 mm") y no cambia nada. Los dos puntos situados sobre el eje, y cualquier punto cuya eliminación dejaría menos de tres, no tienen papelera. **Apply outline** también toma un valor que todavía esté escribiendo; es un solo paso de deshacer y actualiza cada herramienta que usa el portaherramientas. **Import model (STEP)…** toma el contorno de un archivo `.step` o `.stp`. En un portaherramientas con sujeción (una boquilla ER, un mandrinado Weldon o un mandrinado de ajuste térmico), el contorno debe cubrir el portaherramientas desde la cara frontal hasta la línea de calibre, y en todo ese tramo su radio debe ser mayor que el radio del mango más grande que sujeta el portaherramientas. Un contorno o un cuerpo STEP que quede dentro del mandrinado que sujeta se rechaza: el mensaje lo nombra e indica la altura y el radio, y no se aplica nada. Ambos botones están desactivados mientras los campos tengan cambios sin aplicar.

Compruebe las cotas con el conjunto real. Una entrada de la biblioteca no mide el portaherramientas montado en su máquina.

<a id="imported-and-modular-tool-bodies"></a>

## Cuerpos de herramienta importados y modulares

Añada la herramienta antes de importar un cuerpo. En **Body**, elija **Import body…** y seleccione un modelo STEP, STL u OBJ de un portaherramientas o de un conjunto. Para una herramienta de husillo, defina **Tool axis (model direction, tip to spindle)** y **Tip offset (model origin above the tip)**. **Pick tip** y **Pick axis** permiten fijarlos desde la vista previa. Elija **Apply body** para guardar la colocación. Al orbitar, hacer zoom y seleccionar puntos, los cambios solo afectan a la vista previa hasta que se aplican.

Un portaherramientas de torneado usa las direcciones radial y del husillo y un punto de la punta en el sistema de referencia de torneado. Una barra de mandrinar puede elegir el sistema de referencia de su cuerpo. Compruebe la vista previa y los ajustes de la zona de la plaquita, si los hay, antes de aplicar el cuerpo.

Un cuerpo importado puede contener varias piezas modulares. La sección **Assembly** muestra cada pieza y sus sistemas de coordenadas con nombre. Elija **Attach piece…** para añadir un adaptador o una unidad de sujeción en STEP, STL u OBJ. Si los campos **Target CSYS** y **Piece CSYS** se dejan vacíos, se solicita una relación de posición automática entre un par único `MCS` y `CSW` de ISO 13399. Para resolver una relación de posición ambigua, elija **Target piece** e introduzca los nombres de los dos sistemas de coordenadas. La lista de piezas usa índices que empiezan en cero. **Remove** elimina una pieza como un cambio que se puede deshacer; no puede eliminar la última pieza.

STL y OBJ no contienen sistemas de coordenadas STEP con nombre. Si el ensamble automático no dispone de sistemas de referencia adecuados, use modelos STEP adecuados con nombres o las opciones de colocación explícita disponibles a través de [MCP](@/guide/automate/mcp.md). CamCraft rechaza las relaciones de posición que faltan o son ambiguas en lugar de adivinar. El cuerpo combinado se guarda con el proyecto y la biblioteca de herramientas.

**Clear body** elimina un cuerpo aplicado. Entonces, una herramienta de fresado vuelve a su cilindro de portaherramientas. En una herramienta de torneado sin cuerpo no se evalúa ningún portaherramientas. Lea las advertencias de la operación de mecanizado y los [rechazos](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Componentes y pilas de herramienta

Una herramienta se puede construir a partir de componentes: por ejemplo, un portaherramientas, una boquilla y un cuerpo de fresa, o un portaherramientas de torno y una plaquita. La lista de componentes con la que se construye una herramienta es su pila de componentes. El documento contiene una tabla de componentes compartidos. Una edición de un componente actualiza en un solo paso de deshacer cada herramienta que lo usa, y las operaciones de mecanizado de esas herramientas pasan a Stale. CamCraft rechaza eliminar un componente que usa una herramienta, así como una pila cuyas piezas no ajustan, e indica el nombre.

CamCraft lee los códigos de plaquita ISO 1832 y los códigos de portaherramientas ISO 5608. Comprueba que una plaquita ajuste en el asiento de un portaherramientas y que un mango ajuste en un acoplamiento. Cada incompatibilidad tiene un motivo con nombre.

En la ventana Tool library:

- La pestaña **Tool** muestra la **Component stack** de la herramienta. **Apply stack** la aplica como un solo paso de deshacer. **Detach to standalone tool** conserva la herramienta sin sus vínculos con los componentes.
- La pila muestra la longitud de calibre, el diámetro de corte y el radio de la esquina de toda la pila. **Swap** sustituye una pieza por otra que ajuste en su lugar, en un solo paso de deshacer.
- La fuente **My library** muestra su biblioteca de componentes y la tabla de componentes del documento. **Show compatible parts** muestra solo las piezas que ajustan con la pieza seleccionada.
- El editor de componentes edita el nombre, el código de plaquita y la longitud de calibre del portaherramientas. Su botón **Apply** actualiza, en un solo paso de deshacer, cada herramienta construida a partir de la pieza.

Las fresas de planeado y las fresas frontales de plaquitas intercambiables con varios asientos toman todo su registro de herramienta de los componentes del documento: número de dientes, longitud de corte, corte al centro, material de la herramienta y filas de datos de corte. Una sola edición de la plaquita compartida actualiza cada una de esas herramientas.

Una barra de mandrinar en un casquillo VDI con un mandrinado redondo o Weldon también construye una herramienta de torneado. La pila se sitúa en la estación axial, la orientación se deduce de la mano del asiento y de la plaquita, y la barra apoya en el tope del mandrinado que indica el casquillo, o queda con su voladizo indicado. El voladizo es el valor **Stick-out** de la fila de la barra: la distancia desde la cara frontal del mandrinado hasta el punto de corte. También funciona en un mandrinado pasante sin tope; en ese caso, un tope indicado solo limita hasta qué profundidad puede entrar la barra. Un voladizo indicado prevalece sobre el tope del mandrinado, y un adaptador en un mandrinado también puede indicar uno. Los valores de la pila muestran el voladizo y su relación con el diámetro de la barra. Las bandas de holgura se evalúan en los cuerpos de toda la pila, casquillo y barra juntos, con la barra en su voladizo indicado. Un voladizo que sea 0 o menor, que no deje mango dentro del mandrinado o que empuje el mango más allá del tope del mandrinado se rechaza, y el mensaje lo nombra. Un mandrinado que no siga el eje del casquillo, un bloque VDI y una pila en la que un componente tiene un cuerpo de torno y otro no tiene ninguno se rechazan, y el mensaje los nombra; consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

CamCraft también advierte, sin bloquear nada, cuando una barra o un adaptador en un mandrinado redondo o Weldon sobresale más de 4 x el diámetro de su mango (D), o cuando hay menos de 3 x D de su mango sujeto en el mandrinado. Estos son los límites recomendados que CamCraft indica para una barra de mandrinar de acero. La pila muestra la advertencia (por ejemplo "overhang 4.6 x D exceeds 4 x D", es decir, el voladizo supera el límite), y la respuesta MCP de `get_tool_assembly` da una lista `warnings` en ese asiento. Un mango sin diámetro conocido no recibe ninguna advertencia. Compruebe los límites que indica el fabricante real de su barra.

Se puede construir una herramienta de torneado a partir de un portaherramientas de torno o una barra de mandrinar y una plaquita. La **Component stack** ofrece los portaherramientas de torno y las plaquitas que ajustan en ellos. Muestra el radio de punta, la orientación y el círculo inscrito. La pila proporciona la punta referida al centro del radio, la orientación (1 a 8), el radio de punta y un único cuerpo de holgura para toda la pila. Una edición de la plaquita actualiza cada herramienta que la usa.

El proyecto guarda su tabla de componentes y la pila de componentes de cada herramienta (versión 84 del archivo de proyecto). Sus propios componentes están en la biblioteca de componentes del usuario, `components.camcomponents`, junto a los portaherramientas integrados y las herramientas iniciales. **Save to My library** le añade un componente. Un cambio en la biblioteca solo pasa a un proyecto cuando elige **Sync from library**, que es un solo paso de deshacer. Abrir un proyecto nunca aplica por sí mismo un cambio de la biblioteca.

La biblioteca de componentes también conserva, como entradas opcionales, los datos de fresa de un componente de fresado y los datos de funcionamiento de una plaquita. **Sync from library** copia en el documento los valores que indica la entrada de la biblioteca, mediante la misma edición de componente y en un solo paso de deshacer con las herramientas que dependen de él. Una entrada antigua de la biblioteca que omite un campo conserva el valor del documento. La biblioteca sigue rechazando un cuerpo de torno y un registro de retícula.

**My library** muestra "My library is empty" e indica la ruta donde el primer guardado creará el archivo, hasta que ese archivo exista. **Change location…**, en esa línea, abre un selector de carpetas y traslada **My library** a la carpeta que elija; **Default location** la devuelve a la ubicación predeterminada. La elección se conserva tras reiniciar. CamCraft comprueba primero la nueva carpeta: una ruta relativa, una carpeta que no existe o un archivo de biblioteca en ella que no se puede leer se rechazan con "My library location not changed: ..." y se mantiene el lugar anterior. Una carpeta nueva sin archivo de biblioteca recibe una copia de sus propias entradas; el archivo antiguo no se modifica.

**Body from file…**, en el editor de componentes, define el cuerpo de un componente a partir de un archivo STEP, STL u OBJ, como un único paso de deshacer en el que se vuelve a derivar cada herramienta creada a partir del componente. Elija el evaluador del cuerpo, Spindle o Lathe. Un archivo STEP aporta sus propios sistemas de referencia ISO 13399; para un archivo STL u OBJ, el grupo **Mesh body** admite un nombre, un origen, un eje Z y un eje X para cada sistema de referencia (**Add frame**, **Remove frame**). El grupo muestra el nombre del archivo guardado y los sistemas de referencia como texto de solo lectura. Un rechazo aparece en la línea de error del editor con el prefijo "mesh body not set:" (cuerpo de malla no definido). Una edición manual del cuerpo elimina el registro del archivo. En la versión para navegador, el botón está desactivado, igual que **Attach piece…**.

Los agentes usan los mismos comandos mediante `list_tool_components` y las demás herramientas de [MCP](@/guide/automate/mcp.md).

## Recetas para antorcha de plasma

Una antorcha de plasma puede llevar recetas de datos de corte para un material y un espesor de chapa exacto. Una receta guarda el avance de corte, el ancho del corte y datos opcionales de perforación y de altura. Los proyectos, las bibliotecas de herramientas y las definiciones de herramientas de MCP conservan estas filas. La página de la herramienta las conserva, pero todavía no las muestra como filas de material simples ni ofrece un editor de recetas.

La receta guardada todavía no cambia la operación de mecanizado ni el programa postprocesado. Consulte [Recetas de antorcha guardadas](@/guide/operations/operations-plasma.md#stored-torch-recipes) para ver los campos, la validación y las limitaciones actuales.

## Importación y exportación

**Export library…** escribe todas las herramientas del documento en un archivo `.camtools`, en una tabla de herramientas `.csv` de Tormach PathPilot o en una biblioteca `.TCM` de Hurco WinMax (según el filtro o la extensión que se elija al guardar). Si el nombre de archivo elegido no tiene extensión, CamCraft añade `.camtools`. El formato nativo es JSON con `format: "camcraft-tools"`, un campo `version`, `units: "mm"` y una matriz `tools` de registros `{name, definition}`. El programa de escritura selecciona la versión que exigen los datos de herramientas guardados; una biblioteca con referencias a portaherramientas requiere como mínimo la versión 4. Una biblioteca con una herramienta de corte a izquierdas requiere la versión 7. La versión 8 incluye componentes de herramienta y pilas de herramientas. La importación añade los componentes de herramienta en el mismo paso de deshacer y reutiliza un componente con el mismo contenido. Rechaza un componente distinto con el mismo identificador. Las longitudes en `.camtools` siguen en milímetros incluso cuando la pantalla usa pulgadas. Los números de herramienta del controlador pertenecen al documento y no se guardan en las definiciones `.camtools`.

**Import library…** acepta archivos `.camtools` o `.json` en este formato nativo, tablas de herramientas de fresadora `.csv` de Tormach PathPilot y bibliotecas de herramientas `.TCM` de Hurco WinMax. También acepta una matriz JSON simple de registros `{name, definition}`, como las herramientas que enumera `get_job` de MCP. La extensión `.json` por sí sola no hace compatible la biblioteca de un fabricante. Los formatos de biblioteca de Fusion y HSMWorks no son compatibles.

Elija el modo de importación antes de abrir el archivo:

| Modo | Efecto |
| --- | --- |
| **Add (rename duplicates)** | Conserva las herramientas existentes. Omite una herramienta idéntica. Cambia el nombre de una herramienta distinta con un nombre ya usado a `Name (2)`, y después al siguiente sufijo libre. |
| **Update same-named** | Actualiza en su sitio las herramientas cuyos nombres coinciden. Conserva sus números de controlador y las referencias de las operaciones de mecanizado. Añade los nombres nuevos. |
| **Replace library** | Actualiza los nombres que coinciden y añade los nombres nuevos. Elimina las herramientas del documento que no están en el archivo, salvo que las use una operación de mecanizado. |

**Import tool holders** (en **Settings > Tools and import**; el menú **Import…** tiene un enlace a esta opción) determina si los cuerpos importados acompañan a las herramientas. Está marcada de forma predeterminada y se recuerda como preferencia del usuario. En el modo Add, al desmarcarla se añaden registros de herramientas sin cuerpo. En los modos Update o Replace, al desmarcarla se conserva el portaherramientas existente en el documento; un archivo sin cuerpo también conserva ese portaherramientas. El portaherramientas conservado debe ser compatible en dimensiones con la herramienta entrante. Un cambio de cuerpo importado puede dejar obsoletas las operaciones de mecanizado.

La misma sección de la aplicación de escritorio tiene una fila **cadmpeg program**: la ruta completa del convertidor cadmpeg para archivos CAD nativos. Déjela vacía para buscar en PATH. La ruta debe ser absoluta; si una ruta se rechaza, la línea de estado la indica y no cambia nada. Todavía no se convierte ningún formato nativo con él.

El archivo completo y la importación prevista se comprueban antes de cualquier cambio. Una importación es un único paso de deshacer. El resultado indica qué herramientas se añadieron, cambiaron de nombre, se omitieron, se actualizaron, se sustituyeron o se eliminaron, y qué portaherramientas llegaron. Consulte [CLI](@/guide/automate/cli.md) y [MCP](@/guide/automate/mcp.md) para el intercambio sin interfaz gráfica.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Tablas de herramientas de máquina (Tormach PathPilot y Hurco WinMax)

CamCraft importa y exporta tablas de herramientas de controlador para que los números de herramienta y los diámetros de su trabajo coincidan con los de su máquina o simulador sin volver a teclear cada fila.

### Tormach PathPilot (.csv)

**Llevar herramientas de PathPilot a CamCraft:**

1. En el controlador PathPilot (o en PathPilot Hub), abra la pestaña **Offsets** y elija **Export**.
2. Escriba un nombre de archivo y guarde el archivo `.csv`. En una máquina, copie el archivo a una unidad USB desde la pestaña **File**.
3. En CamCraft, haga coincidir las unidades del documento (**mm** o **Inches**) con las unidades de su máquina PathPilot (o indique `"units"` en las llamadas MCP o de scripts).
4. Abra **Tool library**, elija un modo de importación (use **Replace library** si va a sustituir un juego de herramientas existente que comparte números `T`) y elija **Import library…** para seleccionar el archivo `.csv`.

CamCraft lee de cada fila con datos el número de herramienta (1–1000), el diámetro, la descripción y los identificadores opcionales (`R:` radio de la esquina, `loc:` longitud de los canales, `<n>FL` número de dientes, material y número `[part]` de Tormach). Conserva el campo `Description` de PathPilot como nombre de la herramienta y omite las posiciones de herramienta vacías. Los valores `Z offset` de PathPilot son marcadores de posición de la máquina y no se tratan como voladizo de la herramienta; los valores negativos de `Max RPM` (como `-2.0` en un palpador) son marcas, no velocidades del husillo. Complete en CamCraft los campos que faltan, como el número de dientes, la longitud de los canales, las velocidades y los avances, y la geometría del portaherramientas, antes de generar las trayectorias de la herramienta.

**Enviar herramientas de CamCraft a PathPilot Hub o a la máquina:**

1. Asigne a cada herramienta el número de controlador que quiera usar en el postprocesado (`1`–`1000`). Durante el postprocesado, CamCraft escribe esos números de herramienta del controlador como `T<n>` (y las compensaciones de longitud `H<n>`).
2. En **Tool library**, elija **Export library…** y guarde con la extensión `.csv` (usando las unidades del documento que coincidan con su máquina PathPilot o su perfil de Hub). CamCraft escribe la fila de encabezado obligatoria `Mill Tool Table` y las columnas `Tool number,Description,Z offset,Diameter,...` con los correctores a cero.
3. En PathPilot o PathPilot Hub, abra la pestaña **Offsets**, elija **Import** y seleccione el archivo `.csv` exportado para que el simulador o la máquina tengan los mismos números de herramienta y diámetros que su programa `.nc` postprocesado. Haga el reglaje por contacto o introduzca los correctores Z de las herramientas en el controlador antes de cortar.

### Hurco WinMax (.TCM)

**Import library…** también lee bibliotecas de herramientas XML `.TCM` de Hurco WinMax y conserva los números de herramienta, los nombres, los diámetros, el número de dientes, las longitudes de los canales y de la herramienta, los ángulos, los radios de punta, los pasos de rosca, los nombres de fabricante y `AbsoluteGaugeLength` (como longitud de referencia del portaherramientas). Los códigos `ToolType` de Hurco se asignan estrictamente a los tipos de herramienta de CamCraft; cualquier tipo de herramienta de WinMax para el que CamCraft no tiene un tipo equivalente (como las fresas para chaveteros, de cola de milano, de redondeo de esquinas o de refrentado posterior) se rechaza con un mensaje que lo nombra, en lugar de adivinarlo.

**Export library…** con la extensión `.TCM` escribe XML en UTF-8 con BOM y finales de línea CRLF que contiene solo los campos de geometría de herramienta que gestiona CamCraft. El estado del control numérico (`UsedTime`, `Flags`, `GeometryFlags` y los índices de correctores del palpador) se omite para que la importación en WinMax no restablezca la vida de las herramientas ni los datos del palpador. La aceptación de archivos `.TCM` parciales exportados en un control numérico WinMax 9.01 todavía requiere verificación en la máquina.

Lo que el archivo indica como `AbsoluteGaugeLength` depende del portaherramientas de la herramienta:

| Portaherramientas | `AbsoluteGaugeLength` |
| --- | --- |
| Sin cuerpo de portaherramientas | La longitud del portaherramientas de la herramienta, tal como se introdujo en la herramienta |
| Portaherramientas de biblioteca (elegido, o el predeterminado de la máquina) | La longitud de referencia de la biblioteca |
| Cuerpo de portaherramientas de torno (una barra de mandrinar) | La longitud del portaherramientas de la herramienta, tal como se introdujo en la herramienta |
| Perfil de portaherramientas dibujado, cuerpo de portaherramientas importado, pila de componentes | Ningún archivo: la exportación rechaza la herramienta |

Un portaherramientas dibujado o importado, o un conjunto apilado de componentes, no declara la longitud de la herramienta medida desde la línea de referencia del husillo, y no se sabe qué hace un control numérico WinMax con una herramienta que carece de ese elemento. La exportación rechaza una herramienta así, la nombra en el mensaje y no escribe ningún archivo. Expórtela a `.camtools`, que conserva el portaherramientas completo.

La exportación también rechaza una herramienta cuyo diámetro de portaherramientas no puede recoger el archivo: la importación asigna a una herramienta con longitud de referencia un portaherramientas del doble del diámetro del mango, como mínimo de 20 mm. Un portaherramientas más ancho, como uno de biblioteca, se rechaza con un mensaje que lo nombra; use `.camtools` para conservarlo.

## Numeración de herramientas

**Tool number** establece el número de controlador de la máquina. Cero significa la posición de la herramienta en la lista de herramientas del documento, empezando por uno. Un número explícito debe estar entre 1 y 99999. Una máquina puede indicar un límite de controlador menor (`tooling.max_tool_number`, consulte [Máquinas](@/guide/check-and-post/machines.md)); todos los postprocesados rechazan un número de herramienta superior a él. El número de herramienta proporciona la palabra `T` postprocesada y el número de compensación de longitud cuando ese postprocesado usa uno. Las herramientas importadas de una tabla `.csv` de PathPilot o `.TCM` de Hurco conservan los números de controlador de su archivo (`T<n>`), y la importación es un único paso que se puede deshacer.

Dos herramientas distintas no pueden usar el mismo número explícito. Una comprobación posterior del postprocesado también detecta un conflicto entre un número explícito y un número automático de posición en la lista. La comprobación se aplica a las herramientas usadas en cada máquina, incluidas las usadas por distintos amarres en esa máquina. Antes del postprocesado, asigne números distintos que coincidan con la tabla de herramientas de la máquina real.

## Rechazos frecuentes

| Mensaje o condición | Acción |
| --- | --- |
| `the document has no tools to export` | Añada una herramienta antes de exportar. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versión no compatible o unidades no compatibles | Use un archivo `.camtools`, `.csv` de PathPilot o `.TCM` de Hurco válido. Mantenga intacta la fila 1 de PathPilot. |
| Una herramienta aparece dos veces, no tiene nombre o tiene tamaños no válidos | Corrija el registro que se indica. Las medidas deben ser finitas y válidas para el tipo de herramienta. |
| El tipo de herramienta Hurco no tiene una clase de herramienta en CamCraft | Elimine o convierta el tipo de herramienta Hurco no admitido que se indica (por ejemplo, fresa para chaveteros, cola de milano o refrentado posterior). |
| `tool number T<n> is already '<other>'s` | Use antes el modo **Replace library** o cambie el número de la herramienta del documento que está en conflicto. |
| `nothing to import` | Todas las herramientas importadas ya coinciden con el documento. No se necesita ningún cambio. |
| `replace would remove tool` | Conserve esa herramienta en la biblioteca o asigne otra herramienta a la operación de mecanizado que se indica. |
| Un cuerpo conservado o importado no ajusta | Corrija las cotas o la colocación de la herramienta y del cuerpo. La importación no aplica nada. |
| Falta una relación de posición o es ambigua | Proporcione los sistemas de referencia necesarios y seleccione los sistemas de coordenadas de destino y de pieza que se indican. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Use el postprocesado Haas, que escribe un macho de roscar a izquierdas como G74. En cualquier otro postprocesado, use un macho de roscar a derechas o haga la rosca de otro modo. |
| `would both post as T` | Asigne números de controlador distintos a las dos herramientas que se indican. |

Estas comprobaciones no sustituyen a la medición, a una tabla de herramientas correcta en la máquina ni a la [prueba del programa](@/guide/fundamentals/proving-out.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
