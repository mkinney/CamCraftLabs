+++
title = "Amarres"
description = "Pieza en bruto, decalajes de origen, máquinas, postprocesados y utillajes, por amarre."
weight = 1
aliases = ["guide/setups/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/setups.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Un amarre contiene la pieza en bruto, el decalaje de origen, la máquina, el postprocesado, los utillajes y las herramientas de una sola sujeción. **Create first setup** (Setup > Setups) convierte la pieza en bruto y el decalaje de origen del documento en un amarre explícito. **New setup** añade otro. Un amarre vacío sin máquina heredada usa la máquina marcada con **Set as default** en la Machines Library. Las operaciones de mecanizado fallidas y las suprimidas cuentan. **Issues** explica los valores predeterminados omitidos o rechazados mientras el amarre está en el proyecto abierto y no tiene máquina.

## El amarre en el navegador

Cada amarre aparece en el navegador. Haga clic en la fila propia del amarre {{ <icon name="tree-setup" /> }} para abrir su página **Settings**: si es el amarre activo, de dónde procede su pieza en bruto, cómo está alineada la pieza y la etiqueta del sistema de coordenadas de pieza (WCS) que escribe el postprocesado. Debajo están las filas del amarre:

- {{ <icon name="tree-wcs" /> }} **WCS:** el decalaje de origen del amarre (sistema de coordenadas de pieza).
- {{ <icon name="tree-stock" /> }} **Stock:** la pieza en bruto del amarre.
- {{ <icon name="tree-op-group" /> }} **Operations:** las operaciones de mecanizado del amarre.
- {{ <icon name="tree-machine" /> }} **Machine:** la máquina del amarre. Puede seguir la máquina del documento o tener la suya propia. **Load machine (.mch)** carga un archivo de máquina. En el navegador, un archivo de máquina o de postprocesado que usted cargue dura lo que dura la sesión y aparece marcado como **(this session)** en las listas. Se rechaza la carga de un archivo cuyo nombre de máquina ya esté en uso con un texto diferente, y el original sigue disponible. Un solo archivo de máquina o de postprocesado de más de 32 MiB se rechaza antes de que el navegador lo lea. En una máquina que gira la pieza sobre una mesa giratoria, esta página también indica el origen del sistema de coordenadas de pieza (WCS) del amarre respecto al pivote de la mesa giratoria, que el postprocesado necesita: consulte [Giro de indexado](@/guide/multi-axis/checks.md#index-swing).
- {{ <icon name="act-post" /> }} **Post:** el postprocesado con el que escribe el amarre: un postprocesado integrado, o **Load post (.cps)** para un script propio.
- {{ <icon name="tree-fixture" /> }} **Fixtures:** tornillos de banco, bridas y otros elementos de sujeción de la pieza, importados o colocados desde la biblioteca de utillajes. Consulte [Sujeción de la pieza y utillajes](@/guide/set-up/workholding.md).
- {{ <icon name="tools" /> }} **Tool list:** las herramientas que usan las operaciones de mecanizado de este amarre, en el orden en que se cambian.

![Vista general de un amarre en CamCraft con el árbol del navegador, la pieza, el contorno de la pieza en bruto, el decalaje de origen y las trayectorias de la herramienta 2D generadas](../../../images/guide/setup-overview.png)

## Grupos del navegador

Los modelos se pueden organizar en **grupos de modelos** persistentes en el navegador. Un grupo tiene una clave estable (`ModelGroup1`, `ModelGroup2`, ...) que nunca cambia y una etiqueta visible que se puede renombrar. Un modelo pertenece como máximo a un grupo, y un grupo no contiene geometría: nunca es el origen de una operación de mecanizado y no cambia la pieza en bruto, la simulación ni la salida postprocesada.

Haga clic con el botón derecho en un modelo y, en **Group**, elija **Add to group…** (ofrece **New model group…** y los grupos existentes), **Move to group…** o **Remove from group**. Haga clic con el botón derecho en la fila de un grupo para **Rename**, **Add models…**, **Hide group** o **Show group**, y **Delete group (keep models)**. La fila de un grupo abre la página Model Group; selecciona el grupo y no sus miembros. Un control de expansión en la fila muestra u oculta los miembros. **Hide group** oculta los miembros en la vista, además de lo que indique el ojo propio de cada modelo, de modo que un modelo que usted hubiera ocultado sigue oculto cuando se vuelve a mostrar el grupo. Al eliminar un grupo se conservan sus modelos, y al deshacer la eliminación de un modelo, este vuelve a su sitio en su grupo.

Los grupos se guardan en el archivo de proyecto, y un archivo sin grupos no cambia. Las herramientas MCP `create_model_group`, `rename_model_group`, `set_model_group_members`, `delete_model_group`, `move_model_to_group` y `remove_model_from_group` hacen lo mismo que el navegador, cada una como un único paso de deshacer. Las transformaciones, copias y matrices de grupos y los grupos anidados no forman parte de esta versión.

<a id="place-a-dxf-profile"></a>

## Colocar un perfil DXF

Un dibujo DXF es un perfil sobre la pieza en bruto de un amarre, no un modelo sólido. Cree primero la pieza en bruto. En la página **Stock**, abra **DXF profiles** y elija **Add DXF profile…**. En la aplicación de escritorio también puede soltar un archivo `.dxf` sobre la ventana para importarlo sobre la pieza en bruto del amarre activo. Soltar un archivo sin que haya pieza en bruto se rechaza: "make a stock first (Setup > Stock)" (cree primero una pieza en bruto). En el navegador se rechaza soltar archivos; use la aplicación de escritorio para este flujo de trabajo.

Los comandos de automatización `import_dxf` (MCP) y `cam.importDxf(path, { setup, units, join_tol, name })` (script) lo colocan en la cara superior de la pieza en bruto, en el origen de la pieza en bruto. En una pieza en bruto prismática o cilíndrica, ese origen es el centro en XY. Una pieza en bruto movida o redimensionada lleva consigo su perfil.

Cada fila de perfil tiene **Profile X**, **Profile Y** y **Profile angle (deg)**. Elija **Place profile** para aplicar la colocación, **Hide profile** o **Show profile** para cambiar la visibilidad, o **Delete profile** para quitarlo. Por ejemplo, X 10 mm, Y 5 mm y un ángulo de 90 colocan el dibujo 10 mm a lo ancho y 5 mm a lo largo de la cara de la pieza en bruto, girado un cuarto de vuelta. El equivalente en automatización es `move_dxf_profile`. El perfil permanece en esa cara; no tiene movimiento independiente en Z. La importación, la colocación y la eliminación se pueden deshacer; la ocultación es un estado de la vista.

Un dibujo sin unidades queda a la espera en **DXF units**, donde se muestran su anchura y su altura según ambas interpretaciones. Elija **Millimeters** o **Inches** según las unidades previstas en el dibujo. **Cancel** no coloca nada; CamCraft nunca adivina las unidades. La automatización rechaza la importación hasta que se indiquen las unidades. Lea el resumen de importación para ver los elementos DXF omitidos.

Dos defectos del dibujo ya no hacen perder todo el contorno. Un vértice repetido de una polilínea (un segmento de longitud cero) se omite y se cuenta en el resumen de importación como "zero-length polyline segment" (segmento de polilínea de longitud cero), cuando antes hacía que se rechazara el dibujo. Una línea o un arco cuyos extremos están dentro de la tolerancia de unión se rechaza por sí solo, con un mensaje que lo nombra, y sus vecinos solo se unen donde sus propios extremos estén dentro de la tolerancia, de modo que el resto de un contorno cerrado conserva su lazo y un hueco mayor permanece abierto.

**Editar las cadenas de un perfil.** Cada fila de perfil DXF o SVG en la página Stock (pieza en bruto) tiene dos acciones, los mismos comandos que se pueden deshacer de las herramientas MCP. Marque cadenas, escriba una capa de destino y elija **Move chains to layer**: un nombre de capa nuevo crea la capa. **Split into parts** convierte el perfil en un perfil por cada pieza. Un rechazo ("DXF profile chains not moved: ..." (cadenas del perfil DXF no movidas) o "DXF profile not split: ..." (perfil DXF no dividido)) se muestra en la página y no cambia nada: por ejemplo, un nombre de capa en blanco, ninguna cadena marcada o un perfil de una sola pieza.

La importación DXF expande los bloques. Cada INSERT coloca las líneas, arcos, círculos, splines y elipses de su bloque. La colocación puede mover, girar, cambiar de escala y reflejar el bloque, y puede repetirlo en filas y columnas. Los bloques anidados se leen hasta 8 niveles. Las escalas desiguales, así como las splines y elipses en cada tamaño colocado, se convierten en arcos tangentes con una desviación máxima de 1 µm. Un bloque que se contiene a sí mismo, un bloque que falta y un exceso de copias se rechazan con un mensaje que los nombra. Un archivo dañado que oculte un registro MPOLYGON o de superficie 3D en una sección sin geometría se rechaza; no se lee omitiendo ese registro.

**Operaciones de mecanizado admitidas:** Contorneado 2D, Achaflanado 2D, Trazado y Grabado pueden generarse a partir de un perfil completo o de cadenas o capas seleccionadas. El achaflanado requiere cadenas cerradas. Cajera 2D, Adaptativo 2D y Desfase 2D requieren cadenas cerradas o capas elegidas y rechazan un perfil completo como origen. Ranura y Ranura trocoidal requieren una cadena elegida; Contorneado con hilo requiere una cadena cerrada elegida. Cada tipo mantiene sus propias comprobaciones de herramienta, pieza en bruto y geometría. Los demás tipos rechazan la generación a partir de un perfil con un mensaje que los nombra. Consulte [Perfiles DXF](@/guide/operations/operations-2d.md#dxf-profiles) para las demás limitaciones de fresado. Una operación de mecanizado 3D necesita un modelo sólido. Las alturas de parte superior del modelo y parte inferior del modelo no tienen valor para un perfil; use referencias de la pieza en bruto o fijas.

**Cambio de archivo incompatible:** los perfiles requieren la versión 71 o posterior del formato de proyecto. Una compilación que solo lea la versión 70 o anteriores rechaza un archivo más reciente en lugar de abrir el amarre sin sus perfiles. Conserve una copia antigua cuando necesite volver a una compilación anterior.

## Texto escrito como formas de contorno

El texto de contorno crea formas de letras cerradas en una fuente **TrueType**. Es distinto de los trazos de una sola línea que se usan para el grabado de texto. El lazo interior de una letra, como el hueco de la O, sigue siendo un hueco. Las formas se guardan en el proyecto como un perfil en la cara superior de la pieza en bruto del amarre; no se necesita la fuente para volver a abrir ese perfil.

Todavía no hay en la aplicación de escritorio ningún cuadro de diálogo de fuentes de contorno ni selector de fuentes. Cree primero la pieza en bruto y después utilice un [agente MCP](@/guide/automate/mcp.md) conectado a la aplicación para llamar a `insert_outline_text`. Por ejemplo, los siguientes argumentos de la herramienta colocan el extremo izquierdo de la línea base a 10 mm a lo ancho y a 5 mm a lo largo de la cara superior de la pieza en bruto, medidos desde su origen. Sustituya la ruta de la fuente por un archivo del ordenador en el que se ejecuta CamCraft:

```json
{
  "font": "/path/to/font.ttf",
  "text": "PART 01",
  "height": 7,
  "position": [10, 5],
  "angle": 0,
  "letter_spacing": 0,
  "name": "Part label"
}
```

`height` es la altura de las mayúsculas de la fuente en mm, de 0.5 a 1000. `angle` gira la línea base en sentido antihorario, en grados, vista desde arriba. `letter_spacing` añade una separación en mm entre las letras. Utilice un archivo `.ttf` o un archivo `.otf` con contornos TrueType. Los contornos CFF, las colecciones de fuentes, los caracteres que faltan, los contornos que se cruzan o se tocan y el texto vacío se rechazan con un mensaje que nombra el problema. El amarre debe tener una pieza en bruto.

El resultado aparece con los demás **DXF profiles** en la página Stock (de la pieza en bruto). Utilice **Profile X**, **Profile Y**, **Profile angle (deg)** y **Place profile** para moverlo como se ha descrito más arriba. La inserción es un solo paso de deshacer. Al guardar el proyecto se conservan las formas cerradas. Las operaciones de mecanizado de perfil admitidas y sus limitaciones indicadas más arriba se aplican también al texto de contorno, incluida la regla de solapamiento de regiones muestreadas de 2D Chamfer (chaflán). Por ejemplo, la operación de contorneado 2D Contour puede seguir el contorno de una letra, o 2D Chamfer puede hacer un chaflán en su borde cerrado; ninguna de las dos operaciones de mecanizado trata el contorno como una pieza sólida ni da permiso para hacer un corte en una pieza que se conserva. Una operación 2D Pocket (cajera), Adaptive u Offset (desfase) vacía las cadenas cerradas seleccionadas de las letras. El bucle interior de una letra (por ejemplo, en "O") solo es una isla cuando también está seleccionado.

## Texto escrito para grabado

Escriba el texto en la página de la operación de mecanizado Engrave (grabado): consulte [Engrave: texto escrito](../../operations/operations-2d/#typed-text). En la página **Stock** (de la pieza en bruto), en el grupo de perfiles, **Add text…** abre el mismo formulario. **Insert text** crea un perfil que se puede deshacer; selecciónelo como **Source** de una operación de mecanizado Engrave. La opción está desactivada mientras el amarre no tiene pieza en bruto, y un texto rechazado permanece en el formulario para que lo corrija. Al abrir o iniciar otro proyecto se borra el borrador del texto.

## Modelos vinculados

Al importar un modelo desde un archivo en la aplicación de escritorio se registra un vínculo con ese archivo de origen. Cuando ese archivo cambia, CamCraft lo vuelve a importar mediante el comando de importación normal. De este modo se conserva la identidad del modelo y las trayectorias de la herramienta dependientes quedan obsoletas. Regenere y verifique el trabajo después de un cambio en el origen. De forma predeterminada, no se genera ninguna trayectoria de la herramienta ni se ejecuta el postprocesado automáticamente. La importación es un solo paso de deshacer. Al deshacer se mantiene el modelo antiguo hasta que el archivo vuelva a cambiar. Si el archivo falta o no se puede leer, se conserva el modelo y se informa del problema en la línea de estado.

Para que las trayectorias de la herramienta se actualicen sin necesidad de hacer clic, active **Regenerate toolpaths when a linked model changes** en la página **Tools and import** de **Settings**. Está desactivada de forma predeterminada. Cuando está activada, CamCraft espera hasta que el archivo no haya cambiado durante aproximadamente un segundo, lo vuelve a importar y después regenera las operaciones de mecanizado que el cambio dejó en estado Stale, como hace **Regenerate all stale**. Una operación de mecanizado que ya estaba en estado Stale antes del cambio queda para que se ocupe usted. Una operación de mecanizado que no se puede regenerar conserva su trayectoria de la herramienta antigua, permanece en estado Stale y se nombra en la línea de estado. No se ejecuta el postprocesado ni se guarda nada. La regeneración es un paso de deshacer propio, posterior a la importación. Si el archivo cambia mientras se está ejecutando una regeneración, CamCraft deja que termine y después importa el archivo y vuelve a regenerar.

Un modelo procedente de un archivo `.sc` de SolidCraft conserva sus selecciones tras una reimportación de este tipo cuando es posible. La selección de una cara o de un parche sigue a la cara que tiene el mismo nombre de SolidCraft, y la selección de una cadena de aristas sigue a la cadena que discurre entre las caras con los mismos nombres a cada lado. Una selección solo se traslada cuando los nombres no dejan lugar a dudas. Una selección que no se puede trasladar se queda como estaba, el informe de reimportación la nombra (una arista, por ejemplo, como `edge 'F2:bottom | F2:side:a'`), la operación de mecanizado aparece como pendiente de revisión y la generación sigue rechazando la selección perdida con un mensaje que la nombra.

**Save As** en otra carpeta mantiene cada vínculo relativo apuntando al mismo archivo. Antes de guardar, CamCraft vuelve a escribir cada vínculo relativo con respecto a la nueva carpeta (`parts/x.stl` guardado desde `old/` en `new/` pasa a ser `../old/parts/x.stl`), como un solo paso de deshacer que entra en el historial únicamente si el guardado se realiza correctamente. Si el guardado falla, se restauran los vínculos. Los vínculos absolutos no se modifican; tampoco se modifica ningún vínculo al guardar en la misma carpeta ni en el primer guardado de un proyecto que nunca se ha guardado. Un vínculo que no se puede escribir como relativo (un archivo en otra unidad, o una carpeta que no se puede leer) pasa a ser la ruta absoluta. La ventana, el script `cam.save` y `save_project` de MCP hacen todo esto, y la línea de estado indica cuántos vínculos se han vuelto a escribir.

Para detener las actualizaciones, haga clic con el botón derecho en el modelo en el navegador y elija **Unlink from** seguido del nombre del archivo. Al deshacer se restaura el vínculo. `set_model_link` de MCP puede vincular a otra ruta o eliminar el vínculo. Un archivo de origen que se ha movido necesita un vínculo nuevo; en la ventana todavía no hay ninguna opción Link to file. Consulte [cómo abrir un archivo desde la línea de comandos](@/guide/automate/cli.md#open-a-file-in-the-window).

<a id="work-offset"></a>

## Decalaje de origen

Cada amarre tiene un {{ <icon name="tree-wcs" /> }} sistema de coordenadas de pieza propio. De G54 a G59 es solo la etiqueta que el postprocesado escribe para él. Las alturas que se miden desde el decalaje de origen leen el decalaje de origen del amarre.

En la página WCS (sistema de coordenadas de pieza), **Pick markers in viewport** admite los marcadores de la caja, las esquinas de la pieza y los centros de las aristas circulares. Cuando hay puntos superpuestos, el marcador de la caja tiene prioridad. Al hacer clic en una esquina de la pieza, el origen se coloca allí; una arista circular aporta su centro.

En un amarre de fresado, la página WCS (sistema de coordenadas de pieza) desactiva **Tilt about X (roll)**, **Tilt about Y (pitch)** y los botones **Turn X+**, **Turn X-**, **Turn Y+** y **Turn Y-**, porque en el fresado el corte se realiza a lo largo del eje Z de la máquina y la generación rechaza un decalaje de origen inclinado respecto a Z. Una indicación remite a **Part alignment**, en la página Setup (del amarre), que en su lugar gira la pieza. **X origin**, **Y origin**, **Z origin**, **Turn about Z (yaw)**, **Turn Z+**, **Turn Z-** y **Level** siguen activos. Un valor escrito se aplica al salir de su campo, como un solo paso de deshacer. En un torno, los campos de inclinación y los seis botones de giro siguen activos. Si un decalaje de origen de fresado existente ya está inclinado, la página advierte de que la generación lo rechazará: haga clic en **Level** y después gire la pieza con Part alignment.

Las opciones de alineación del amarre permiten alinear una pieza a partir de caras, ejes, tres puntos o la pared de un cilindro. Para un cilindro, elija **Pick wall**, seleccione su pared curva, elija el eje de destino y, opcionalmente, un ángulo o una inversión, y después elija **Apply cylinder**. **Place origin** puede utilizar la caja de la pieza en bruto, la caja del modelo o un vértice seleccionado, conservando la rotación del WCS (sistema de coordenadas de pieza). Estos cambios se pueden deshacer. MCP ofrece los mismos comandos de cilindro y de origen.

Cuando un eje del decalaje de origen está invertido, la página WCS (sistema de coordenadas de pieza) muestra el rechazo del postprocesado para esa inversión si el postprocesado la rechaza. La página solo indica que el programa está en espejo cuando el postprocesado permite la inversión. Si no hay ningún eje invertido, la página no muestra ninguna nota de inversión.

Las operaciones de mecanizado Face (planeado), Contour (contorneado), Pocket (cajera) y 2D Adaptive pueden generar elementos seleccionados en un amarre de fresado alineado. **3D Pocket**, **3D Adaptive** y **3D Finish** también funcionan en él, incluidas las opciones de área y los límites seleccionados en el sistema de referencia del amarre. Las opciones de área adicionales en los tipos 2D, la inclinación combinada con selecciones y los tipos de operación de mecanizado no verificados siguen rechazándose con un mensaje que nombra el caso. Mantenga cada selección con el amarre al que corresponde; al cambiar la alineación, las trayectorias de la herramienta afectadas quedan obsoletas.

<a id="carrying-stock-to-the-next-setup"></a>

## Traspaso de la pieza en bruto al siguiente amarre

**New setup** con **Carry stock and WCS over** marcado inicia el nuevo amarre a partir de una copia de la pieza en bruto y de la colocación del decalaje de origen del amarre activo; vuelva a colocar la copia para describir cómo se vuelve a sujetar la pieza.

La copia se hace una sola vez. Si más tarde se agranda la pieza en bruto del primer amarre y el nuevo amarre sigue utilizando su propia copia sin editar, el postprocesado queda retenido: el mensaje nombra los dos amarres e indica cuánto sobresale la pieza en bruto más grande respecto a la copia. Vuelva a definir la pieza en bruto del nuevo amarre, o deje que tome lo que deja el amarre anterior. La copia de una copia se compara con la primera pieza en bruto de la que procede. Una pieza en bruto que define usted mismo no se compara.

En la página Settings de cualquier amarre posterior al primero, el origen de la pieza en bruto puede ser, en cambio, lo que deja el amarre anterior. La verificación, el mecanizado de restos y las comprobaciones del utillaje de ese amarre ven entonces el material que dejó el amarre anterior, no la pieza en bruto inicial. CamCraft rechaza esa elección, con un mensaje que la nombra, cuando no puede verificar el traspaso, por ejemplo entre amarres en máquinas diferentes.

Un amarre de lado puede transferir la pieza en bruto anterior a través de cualquier giro alrededor de X, Y o Z, no solo de un cuarto de vuelta (90 grados): una inclinación de 30 grados de una cuna y un giro oblicuo también la transfieren. Lo que sigue rechazándose, con un mensaje que lo nombra, es una transferencia entre amarres en máquinas distintas, un giro que refleja la pieza, una transferencia en una máquina que no es una fresadora y un giro inclinado de una pieza en bruto que guarda el motor de simulación por campo de alturas. Para una transferencia de lado, la simulación por columnas mantiene una envolvente conservadora: puede retener material de más, pero nunca elimina material solo porque se haya girado el amarre. Lea la nota de transferencia en el informe de verificación.

Cuando el historial de cortes es demasiado grande para leerlo de forma exacta (las columnas multiplicadas por los cortes superan los diez millones), como ocurre tras un desbaste del modelo completo, un amarre de lado se transfiere como envolvente de columnas y no se rechaza. La envolvente nunca es menor que el cuerpo y, en una cara girada, es como máximo una celda mayor, y los cortes posteriores al giro se aplican a las columnas. El siguiente amarre ya no se juzga respecto al bloque en bruto, por lo que sus comprobaciones del portaherramientas y del mango no señalan como pieza la pieza en bruto sin cortar. Cualquier otro rechazo de la lectura exacta, como una geometría no finita, sigue siendo un rechazo, con un mensaje que nombra la causa.

Una pieza en bruto de tipo caja que conserva su historial de cortes conserva también, tras un giro de lado, sea o no un cuarto de vuelta, las paredes y cavidades mecanizadas, y no solo las alturas de las columnas. La transferencia conserva la geometría barrida por la herramienta y lee intervalos de material separados a lo largo de las nuevas columnas, y los cortes posteriores, los recortes de la pieza en bruto y los giros siguientes los conservan. Las comprobaciones del utillaje usan esos intervalos, de modo que un utillaje puede tocar una pared acabada o alojarse en una cavidad sin una falsa colisión. Un corte posterior que atraviese la pieza se sigue detectando.

El dictamen conserva un sobrecorte producido antes del giro, incluso si esa envolvente lo oculta en la nueva vista. Antes de conservar los sobrecortes, descuenta los chaflanes, desbarbados y marcados declarados en el amarre que se abandona, incluso cuando el siguiente amarre parte de un bloque nuevo. Un corte más profundo que el acabado declarado sigue siendo un sobrecorte; un amarre posterior no puede borrarlo.

## Solo pieza en bruto

Una pieza en bruto creada a partir de un modelo puede ser una pieza fundida o una preforma que, tal como llega, ya queda por debajo de la pieza. Marque **The source model is raw stock only (not judged as the part)** en la página Stock cuando el modelo de origen sea esa preforma y la pieza terminada tenga su propio modelo. En ese caso, la comprobación de sobrecortes del postprocesado no juzga el modelo de origen como la pieza. Una operación de mecanizado que mecanice el modelo de origen hace que se vuelva a juzgar. CamCraft avisa, indicando el nombre, cuando una marca ya no coincide con su modelo.

Con la marca activada, una pieza en bruto que ya está por debajo de la pieza en sus alturas de llegada sigue reteniendo el postprocesado, como un sobrecorte. Para aceptar esa pieza en bruto durante la sesión, confirme que acepta los déficits heredados: el postprocesado compara entonces la pieza en bruto que recibe con la que deja el programa, en la misma malla de simulación, e informa en una nota del número de celdas que permanecen en sus alturas de llegada, de la peor profundidad y de su ubicación. Un déficit nuevo o más profundo sigue reteniendo el postprocesado. La confirmación está disponible mediante MCP: `set_raw_stock_only` con `report_inherited_deficits`. Solo dura mientras dura la sesión; al abrir el proyecto se borra y la marca se conserva.

La confirmación tiene un alcance limitado. Informa de los déficits sin cambios solo para un único amarre vertical en el motor de pieza en bruto por columnas. No los da por resueltos en estos casos:

- el recorrido de la pieza en bruto abarca más de un amarre;
- una operación de mecanizado planificada usa una fresa para contra despulla;
- el programa tiene un soplete: el soplete elimina material que la pieza en bruto de columnas nunca ve;
- un palpador de contacto se ejecuta en otro amarre.

Un programa de hilo nunca lee la nota. La simulación de la pieza en bruto rechaza en todos los casos un corte por hilo y nombra las leyes del hilo, porque son las leyes del hilo las que lo verifican.

Un programa formado únicamente por palpadores de contacto o sopletes no corta nada, por lo que sus operaciones de mecanizado no juzgan ninguna pieza en bruto. El recorrido de la pieza en bruto juzga ese programa, y el postprocesado lo rechaza, nombrándolo, cuando el recorrido no puede transferir su pieza en bruto entre amarres.

Fuera de ese alcance, la comprobación completa de sobrecortes sigue en vigor.

## Amarre guiado: nuevo amarre

En la página **Setups** (**Setup > Setups**), haga clic en **Guided setup…** para abrir la ventana **Amarre guiado: nuevo amarre**. Esta recorre cuatro pasos (o dos cuando **Set stock and WCS now** está desactivado) y crea y activa el nuevo amarre en un solo paso de deshacer:

1. **Machine**: elija la **Machine** y el **Post processor** para este amarre sin cambiar la máquina del documento ni ningún otro amarre. La lista **Post processor** contiene los postprocesados que sirven para la máquina elegida y comienza con el postprocesado propio del archivo de máquina (cuando es un postprocesado integrado que sirve para la máquina y difiere del postprocesado del documento). Desactive **Set stock and WCS now** (activado de forma predeterminada) para omitir las páginas Stock y Work origin: el amarre usa entonces los valores predeterminados, y no se aplica ningún bloque u origen introducido antes.
2. **Stock**: marque **Replace stock with a block** (primer amarre) o **Define a block** (amarre posterior) para colocar un bloque alineado con los ejes mediante **X size**, **Y size**, **Z size**, **Centre X**, **Centre Y** y **Bottom Z**.
3. **Work origin**: marque **Place the origin at XYZ** para definir **Origin X**, **Origin Y** y **Origin Z** conservando la orientación existente (use el editor normal para seleccionar en la vista gráfica o cambiar la orientación).
4. **Review**: comprueba el resumen del amarre antes de **Finish**. Al crear el primer amarre cuando hay operaciones de mecanizado sin asignar, marque **I understand these changes affect unassigned operations** para continuar.

La ventana de la guía mantiene una altura fija del cuerpo y de la zona de estado para que **Back**, **Next**, **Finish** y **Cancel** permanezcan en una sola fila. Cualquier motivo que impida continuar aparece como una simple indicación, no como un error, y **Next** y **Finish** son los botones principales. La guía de la herramienta MCP deja el postprocesado sin definir.

<a id="machines"></a>

## Máquinas

El botón de espacio de trabajo del grupo Setup monta una máquina integrada para fresado, torneado, fresado-torneado, corte por plasma, corte por hilo, electroerosión por penetración o corte por láser, y la cinta de opciones muestra solo las operaciones de mecanizado que esa máquina puede ejecutar. El fresado-torneado es un torno con herramienta motorizada, no torneado en una fresadora: consulte [Fresado-torneado](@/guide/check-and-post/machines.md#mill-turn). CamCraft también incluye archivos de máquina para varias fresadoras Tormach. La ventana **Machines**, que se abre desde el nodo Machine de un amarre en el Browser, selecciona y edita la máquina. Su página **Library** permite explorar, validar y editar archivos de máquina `.mch`. Consulte [Tipos de máquina](@/guide/check-and-post/machines.md) para saber qué permite cada tipo.

La ventana **Machines** tiene dos páginas: **This setup** y **Library**. Se abre en **This setup**. La página Library tiene un cuadro de búsqueda y los botones de procedencia **All**, **Shipped**, **My machines**, **In project** y **Favourites**. La tabla situada debajo tiene un grupo para cada tipo de máquina: fresadora, torno, fresado-torneado, plasma, chorro de agua, láser, corte por hilo y electroerosión por penetración. **My machines** enumera los archivos de máquina que usted ha añadido. Un archivo de máquina que usted añade (nuevo, copia, importación) recibe una estrella, y puede quitársela. **Favourites** enumera las máquinas con estrella; la página se abre en él cuando alguna máquina tiene estrella; en caso contrario, en **All**. La máquina que usa el amarre permanece en la lista con cualquiera de los botones. Una búsqueda o un botón de procedencia abre cada grupo que tenga una coincidencia. La ficha de detalle muestra las propiedades de la máquina seleccionada. **New...**, en el pie de la ventana, enumera los tipos y crea un nuevo archivo de máquina del tipo elegido. El pie permanece visible mientras se desplaza por la tabla o la ficha.

Un solo clic selecciona una máquina para examinarla y no cambia el amarre. La lista **Use for** de la parte superior de la página indica el amarre activo, y el botón del pie muestra **Use for <setup>** con ese nombre. Haga clic en el botón, o doble clic en una fila válida y no montada de la tabla, para asignar la máquina seleccionada al amarre activo en un solo paso de deshacer (Ctrl+Z o Cmd+Z restaura la máquina anterior). La ventana puede mostrar un amarre que no sea el activo. En ese caso, la página Library indica `<setup> is not the active setup`, y el botón y el doble clic siguen escribiendo la máquina del amarre activo. Si la máquina seleccionada ya está montada, el botón está desactivado y `Cannot assign:` lo indica. Una máquina que no supera la validación muestra `Cannot assign - fails validation`; sus motivos de rechazo aparecen como filas de Issues.

La lista de máquinas, la lista de portaherramientas de la ventana de la biblioteca de herramientas, las listas de materiales de las filas de corte y las listas de herramientas de origen y portaherramientas de la guía de herramientas tienen un campo de texto en la parte superior de la lista abierta. Al escribir se filtran los elementos (sin distinguir mayúsculas de minúsculas, con cualquier parte del nombre); las teclas de flecha desplazan la selección, Enter elige y Escape cierra la lista y conserva el valor anterior.

Un archivo de máquina declara datos como el recorrido de los ejes, el intervalo de velocidad del husillo y la compatibilidad con el roscado rígido. CamCraft comprueba un programa respecto a los datos que declara la máquina montada antes de ejecutar el postprocesado. Un archivo de máquina no garantiza que sea seguro hacer funcionar una máquina real: compruebe sus cifras con el manual de su máquina.

## Amarres en máquinas diferentes

Los amarres pueden estar en máquinas o postprocesados diferentes. Cada uno de esos grupos se genera en su propia máquina, y Post escribe un archivo NC por cada máquina y postprocesado, cada uno comprobado respecto a su propia máquina.

<a id="setup-sheets"></a>

## Hojas de amarre

La página Setups enumera las herramientas de cada amarre en orden de cambio, con las longitudes de corte y de avance rápido y el tiempo estimado. **Export setup sheets…** escribe una página de texto por amarre. El postprocesado no las escribe.

Cada operación de mecanizado generada muestra además su propio tiempo estimado: en su fila de Browser ("est 2:06"), en la banda de estado de su página Properties y en su línea bajo su herramienta en Tool list, con los tiempos de corte y de avance rápido por separado (el tiempo de corte incluye las pausas de los ciclos fijos). Una operación de mecanizado obsoleta, fallida, bloqueada o nunca generada no muestra ningún tiempo ("stale" o "-"), nunca 0. Cada fila de herramienta de Tool list es la suma de sus operaciones de mecanizado más 20 s por cada carga de la herramienta, que aparecen en su propia línea "tool change" (cambio de herramienta). Mientras una operación de mecanizado está obsoleta, su antigua trayectoria de la herramienta sigue contando en la fila de la herramienta, por lo que las líneas de las operaciones de mecanizado no suman el total de la fila hasta que vuelva a generarla. A través de MCP, `get_job` da para cada operación de mecanizado actualizada `est_s`, `est_cut_s` y `est_rapid_s` en segundos.

Debajo de la fila de una operación de mecanizado con **Entry positions (pre-drilled)** activado, la hoja indica al operario que realice primero el taladrado de los agujeros de entrada. Con una trayectoria de la herramienta actualizada que baja por agujeros taladrados, la hoja enumera cada entrada: su posición, la Z más baja de la penetración en ese punto, el diámetro de la broca y el nombre y la herramienta de la operación de mecanizado Drill. Si la trayectoria de la herramienta no baja por ningún agujero taladrado (por ejemplo, la broca es demasiado estrecha), la hoja lo dice e indica que se mantiene la entrada de la operación de mecanizado. Si la trayectoria de la herramienta no está actualizada, la hoja dice que las posiciones de entrada no se conocen: genere la operación de mecanizado. Las posiciones son los lugares donde un descenso recto en avance de la operación de mecanizado coincide con uno de una operación de mecanizado Drill anterior del mismo amarre, con una tolerancia de 0.001 mm. Una operación de mecanizado sin el interruptor no imprime nada.

Para saber qué unidad y qué punto cero usa cada número, consulte [Unidades y coordenadas](@/guide/reference/units-and-coordinates.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fsetups.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fsetups.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
