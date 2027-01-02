> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Postprocesado de un trabajo Agie Classic Cut 2S

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

CamCraft escribe directamente el contorno nominal, el manifiesto de recursos y el script de pieza. El trabajo se abre con cero pasos de erosión. Solicita acero para trabajo en frío para matrices (material 0001), hilo Berco Cut de 0.25 mm y un acabado objetivo de Ra 0.30 µm. Compruebe la tecnología de trabajo efectiva en el control numérico instalado antes de asignar ningún paso de corte. El control numérico calcula los desfases y los repasos. La vista previa del centro del hilo de CamCraft utiliza una separación de acabado representativa de 0.005 mm.

## Postprocesado desde el espacio de trabajo de corte por hilo

1. Monte **AGIECUT Classic 2S (template)** como máquina del amarre. En el editor de máquinas, abra **EDM** y añada una condición con el identificador **AGIE_QN2**, la función **rough** (desbaste), un diámetro de hilo de **0.25 mm** y una separación de vista previa de **0.005 mm**. Aplique este cambio a la máquina montada. Elija **Agie Wire EDM (AgieVision)** en el selector de postprocesado.
2. Defina una pieza en bruto rectangular, alineada con los ejes, de 350 × 250 mm como máximo en planta. Elija un espesor de la pieza en bruto de 15, 20, 40 u 80 mm. La pieza en bruto y el origen de trabajo deben caber juntos en ese espacio. Verifique el elemento de referencia de trabajo instalado y el recorrido disponible de los ejes en Agie Control. CamCraft rechaza los perfiles con un límite de recorrido declarado en X o Y porque su vista previa no puede comprobar en toda su extensión la trayectoria de la herramienta residente en el control numérico con respecto a ese límite. Coloque el primer origen de trabajo, sin rotación, en la parte superior de la pieza en bruto. Su posición XY determina las coordenadas del trabajo.
3. Utilice una sola pieza de trabajo modelada y cree un solo **Wire Contour**. Para entre dos y nueve punzones en la misma pieza en bruto, siga **Agrupar punzones sujetos** más abajo. Para una abertura de matriz, siga **Seleccionar una abertura de matriz** más abajo. Para dos aberturas en una misma placa, siga **Agrupar dos aberturas de matriz en una placa** más abajo. Para un punzón, seleccione el modelo completo del punzón. Utilice un punzón con lados rectos, paredes verticales y extremos planos en los planos de la pieza en bruto. Se admiten caras en ángulo. Deje al menos 0.4 mm de pieza en bruto alrededor del polígono nominal. Las esquinas agudas pueden necesitar más pieza en bruto: el postprocesado también comprueba en esa esquina la intersección de las líneas de las dos caras desfasadas y el barrido del hilo. CamCraft comprueba cada esquina con el desfase de desbaste medido para el espesor de la pieza en bruto seleccionado. El margen de pieza en bruto incluye el radio del hilo de 0.125 mm. Se admiten algunos contornos entrantes. Una esquina interior estrecha se rechaza si el desfase de desbaste para el espesor de la pieza en bruto seleccionado deja más de 0.002 mm en el vértice nominal. Los segmentos cortos y las caras muy próximas entre sí se rechazan si las trayectorias de la herramienta de desbaste adyacentes pudieran tocarse. El punzón debe tener una cara exterior recta que permita que el movimiento de aproximación quede por completo en el lado del desecho. Se rechazan los cuerpos adicionales, los subperfiles seleccionados, los agujeros y los escalones. Seleccione un hilo de 0.25 mm y la condición **AGIE_QN2**. Ajuste los planos de trabajo a las partes superior e inferior de la pieza en bruto, y especifique cómo se sujeta el punzón. El ajuste de sujeción confirma que el punzón queda apoyado cuando se libera. Mantenga el hilo vertical. No se admiten la conicidad, los cuatro ejes, el vaciado completo por erosión, las pasadas de repaso explícitas, los puentes de sujeción ni los modelos de utillaje.
4. Coloque en la zona de desecho el centro de un agujero de enhebrado de 2 mm pretaladrado. El agujero completo debe estar dentro de la pieza en bruto. Permita una aproximación perpendicular al interior de una cara recta con al menos 3 mm de movimiento de aproximación y al menos 3 mm de cara recta a cada lado de la entrada. Genere la operación de mecanizado.
5. Abra **Post**, elija **One program** y mantenga los ajustes generales de postprocesado en sus valores predeterminados. En **Wire EDM technology**, ajuste **Separation cut length (mm)** a **1.0**. En un contorno cerrado, el valor cero deja la separación sin especificar y bloquea el postprocesado. Para un corte abierto, consulte **Postprocesado de un corte abierto recto**. Esta longitud se aplica al segmento de separación que genera Agie Control. Compruebe su posición, los repasos y la secuencia de liberación en la vista previa del trabajo del control numérico. Introduzca la carpeta superior y un **Job folder name** nuevo, como `PUNCH40`. Utilice hasta ocho letras mayúsculas o dígitos, empezando por una letra. El postprocesado publica el directorio completo después de la validación. Para conservar un trabajo anterior, dé al nuevo un nombre distinto.

### Seleccionar una abertura de matriz

Utilice una placa conservada de 20 mm de espesor con una sola abertura pasante, tapas planas y paredes verticales. Se rechazan otros espesores de placa: el control numérico solo comprobó el ciclo de corte de matriz con 20 mm. En la pestaña **Geometry** de Wire Contour, elija **Edges** y haga doble clic en una arista del borde superior de la abertura para tomar el borde completo, o haga Ctrl+clic o Shift+clic en sus aristas conectadas una por una. Ajuste el lado del hilo a **Die** y active **Freed piece captured** cuando el amarre sujete el taco liberado. CamCraft compara el borde seleccionado con la abertura de la placa en toda su altura. Se rechaza una cajera ciega, una arista exterior o un borde incompleto.

Las esquinas redondeadas de un sólido (un modelo STEP) se escriben como arcos. CamCraft lee cada arco de vuelta de la retícula del modelo, como hace el Wire Contour, y el objeto ISO tiene los mismos bloques `G03` que para un dibujo técnico de la abertura. Entonces se aplican las condiciones de **Abertura de matriz a partir de una cadena DXF de líneas y arcos**. Si los arcos no se pueden escribir, CamCraft usa las facetas como paredes rectas, y un rechazo también dice por qué los arcos no se escribieron.

Una abertura de paredes rectas debe ser convexa. El control numérico desfasa una matriz hacia el interior de la abertura, por lo que cada esquina de la abertura es una esquina interior de la placa. Cada esquina se rechaza si el desfase de desbaste de la fila de 20 mm (0.245 mm) deja más de 0.002 mm en el vértice nominal. Una esquina en ángulo recto se rechaza. Las facetas de una retícula, como las de los extremos facetados del ejemplo, son válidas cuando son lo bastante largas para mantener separadas sus esquinas de desbaste. Deje al menos 0.4 mm de placa y de pieza en bruto entre cada pared y el borde de la pieza en bruto.

Coloque el agujero de enhebrado de 2 mm completo dentro de la abertura. CamCraft entra en la pared recta más cercana que tenga al menos 3 mm de movimiento de aproximación desde el agujero y al menos 3 mm de pared recta a cada lado de la entrada perpendicular. El punto de entrada se mantiene a 0.4 mm como mínimo de cada una de las demás paredes. El objeto ISO enumera la abertura nominal en sentido antihorario desde la entrada, y el script del amarre indica el lado de la matriz (`c_die`).

### Agrupar dos aberturas de matriz en una placa

Utilice una sola placa conservada con exactamente dos aberturas pasantes, un solo amarre, una pieza en bruto de 20 mm y la misma condición de hilo **AGIE_QN2** para las dos operaciones de mecanizado. La placa debe ser el único modelo, sin ningún dibujo colocado. Cree un **Wire Contour** para cada abertura. Seleccione el borde superior de cada abertura, introduzca su propio agujero de enhebrado dentro de esa abertura y confirme la sujeción de su taco. Cada abertura debe cumplir las reglas de **Seleccionar una abertura de matriz** indicadas más arriba. Deje una franja libre de placa a lo largo de X o Y entre las dos zonas de corte. La zona de corte de cada trabajo incluye la abertura, su agujero de enhebrado, el movimiento de aproximación de 3 mm, la esquina de desbaste más alejada y el radio del hilo de 0.125 mm. Genere las dos operaciones de mecanizado y realice el postprocesado en una carpeta de trabajo nueva con un nombre de hasta siete caracteres. CamCraft rechaza un punzón y una matriz en un mismo grupo, la misma abertura seleccionada dos veces, una placa con otro número de aberturas y AGIE_BERCO_RA035.

Ejecute desde la raíz del proyecto el ejemplo original de dos aberturas.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

La carpeta `DUODI20` contiene dos archivos ISO, un SBR y un SBL. El trabajo izquierdo `CUT1` enhebra en X−35.5 Y0. El trabajo derecho `CUT2` enhebra en X24.5 Y0. Los dos trabajos indican el lado de la matriz (`c_die`) y hacen referencia a una misma calidad CCB030. Asigne la fila de TECCUT a cada trabajo.

En la comprobación con el control numérico fuera de línea, cada trabajo mostró **Matrijs** y `CCB030[4]` después de TECCUT, con desfases de 0.245, 0.155, 0.140 y 0.134 mm hacia el interior de su abertura. La comprobación formal no notificó errores. El trazado realizó primero el corte de la pasada principal de las dos aberturas, después las dos separaciones de 1 mm, luego los tres repasos de `CUT1` y los tres repasos de `CUT2`. Ningún movimiento de corte atravesó la placa entre las aberturas. Apoye los dos tacos antes de que el control numérico libere cada sección de separación. Compruebe cada desfase hacia el interior y la liberación de los dos tacos en la vista previa del control numérico antes de ejecutar el trabajo.

<a id="qn2-offsets-by-stock-thickness"></a>

### Desfases de QN2 según el espesor de la pieza en bruto

Agie Control calculó estos desfases del centro del hilo en las caras exteriores rectas de un punzón rectangular sintético. Todas las cotas están en milímetros. El trabajo AgieVision envía la geometría nominal. La tecnología residente aplica cada desfase. La revisión del postprocesado indica los desfases del espesor seleccionado. Compruébelos en el control numérico antes de GRAFICHECK y FORMALCHECK.

| Espesor de la pieza en bruto | Desbaste | Repaso 1 | Repaso 2 | Repaso 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

La comprobación de holgura redondea el desfase de desbaste más el radio del hilo hacia arriba, a la siguiente décima de milímetro. Para estos cuatro espesores, el resultado es 0.4 mm en una cara recta. En una esquina en punta, el postprocesado comprueba por separado el inglete para ese espesor. Se rechazan otros espesores. Necesitan sus propias mediciones en el control numérico.

### Solicitar Ra 0.35 µm para un punzón de 20 mm

Para un punzón de polígono cerrado en acero para matrices de trabajo en frío de 20 mm, puede solicitar la calidad **CCB035** en lugar de CCB030. Añada una condición de máquina montada con el ID **AGIE_BERCO_RA035**, la función **rough**, un diámetro de hilo de **0.25 mm** y una separación de previsualización de **0.005 mm**. Seleccione **AGIE_BERCO_RA035** en el campo de condición del contorneado Wire Contour. El archivo de proyecto conserva la selección. El trabajo solicita **Ra 0.35**, **Te 1.50** y **Tkm 1.00**, con la opción de velocidad (**Snelheid** en el control numérico) activada y las otras dos opciones desactivadas. El trabajo no activa ninguna tecnología: después de la importación, la tarea muestra **CCB035[0]**. Todos los demás archivos del trabajo son iguales que para CCB030.

En el control numérico sin conexión, la cabecera TECCUT de esta solicitud muestra **TYPE:VS**, y TECCUT preselecciona la tecnología Ra 0.35 **`estbca25nsn060b035020`**. Identifique la tecnología por este nombre. El número de la primera columna de TECCUT es una distancia de coincidencia que cambia con la solicitud; no es un número de fila. Con esta tecnología asignada, la tarea tiene **5 pasadas** (el corte principal y cuatro repasos) con estos desfases: **0.234, 0.189, 0.154, 0.139 y 0.129 mm**. El último repaso avanza en el sentido del corte principal y termina en la cara del contorno. Si la cabecera, la tecnología preseleccionada, el número de pasadas o los desfases difieren, deténgase y no corte. Ra es el valor solicitado; solo un corte físico permite medir la superficie.

CamCraft rechaza AGIE_BERCO_RA035 para otros espesores de la pieza en bruto, una abertura de matriz, un tronzado abierto, un grupo de punzones y un círculo u oblongo DXF. No se escribe ningún archivo. Use AGIE_QN2 para esos trabajos.

Ejecute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` en un directorio `FINE20` nuevo.

### Solicitar Cobra Cut D 0.25 mm para un punzón de 40 mm

Para un punzón de polígono cerrado en acero para matrices de trabajo en frío de 40 mm, puede usar hilo Cobra Cut D 0.25 mm. Añada una condición de máquina montada con la función **rough**, un diámetro de hilo de **0.25 mm** y una separación de previsualización de **0.005 mm**, y selecciónela en el campo de condición del contorneado Wire Contour. Cada condición solicita su propio nombre de calidad:

| Condición | Calidad | Solicitud | Pasadas | Desfases en mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tres opciones desactivadas | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tres opciones desactivadas | 3 | 0.245, 0.165, 0.140 |

Tanto la pieza como la tarea establecen el hilo **Cobra Cut D 0.25**. El trabajo mantiene la separación de 1 mm. CamCraft usa el primer desfase de la calidad para sus comprobaciones de holgura en desbaste. Los desfases proceden de dos trabajos sintéticos sin conexión. Son valores de movimiento; solo una pieza física permite medir la superficie. Antes de asignar TECCUT, compruebe que el control numérico muestra Cobra Cut D 0.25, la calidad solicitada y el número de pasadas. Si alguno difiere, deténgase y no corte.

CamCraft rechaza AGIE_COBRA_RA030 y AGIE_COBRA_RA070 para otros espesores de la pieza en bruto, una abertura de matriz, un tronzado abierto, un grupo de punzones y un círculo u oblongo DXF. No se escribe ningún archivo.

## Probar el punzón sintético

Desde la raíz del proyecto, ejecute el script suministrado con una compilación local de la CLI de escritorio de CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

El script importa un punzón rectangular original de 40 × 20 × 20 mm, lo coloca en una pieza en bruto de 80 × 60 × 20 mm y establece el punto de enhebrado en X−30 Y0. Su llamada de postprocesado selecciona el corte de separación con `options: {separationLengthMm: 1.0}`. La cara superior de la pieza en bruto es Z0 en el trabajo. El directorio `PUNCH40` contiene el contorno nominal en `PUNCH40.ISO`, su referencia de importación en `PUNCH40.SBR` y la pieza, el punto de inicio y la calidad solicitada en `PUNCH40.SBL`. Se rechazan los destinos que ya existen. Edite el nombre de salida del script para crear otro trabajo.

Para una entrada oblicua, ejecute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` con un destino `POLY20` nuevo. Este punzón pentagonal tiene una cara de entrada con una inclinación de 3:4. Desde su taladro de enhebrado en X−20.5 Y6, se aproxima a X−12.5 Y0 en perpendicular al centro de esa cara.

Ejecute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` para una cara de entrada de 7:10. El trabajo `SLOPE20` mantiene el agujero taladrado en X−20.5 Y6. Su entrada perpendicular queda entre coordenadas ISO de cinco decimales. CamCraft puede desplazar la entrada hasta 0.00001 mm hacia el sobrante y conservar a la vez el movimiento de aproximación, el espacio para la separación y la holgura de la pasada de desbaste. Ambos trabajos se abren con cero pasos de erosión, igual que el trabajo rectangular.

Ejecute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` para una entalla entrante de 20 mm de ancho y 1 mm de profundidad. El trabajo `NOTCH20` entra en X−20 Y0 desde el agujero en X−30 Y0. El vértice nominal de la entalla está en X0 Y9. El trabajo se abre con cero pasos de erosión, igual que los demás trabajos.

Ejecute `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` para una abertura de matriz. El script selecciona el borde superior completo de una placa de 60 × 60 × 20 mm en una pieza en bruto de 70 × 70 × 20 mm. La abertura de 38 lados tiene paredes rectas en X±12.5 y extremos semicirculares facetados. El trabajo `DIE20` entra en la pared en X−12.5 Y0 desde el agujero en X−5.5 Y0. Se abre con cero pasos de erosión. Su script de amarre es el amarre del punzón con el lado de la matriz.

## Agrupar punzones sujetos

Use un amarre con una pieza en bruto de 20 mm y de dos a nueve punzones modelados completos. Cree un **Wire Contour** para cada punzón. Seleccione el modelo del punzón, el lado del hilo **Punch** y la misma herramienta de hilo y la misma condición **AGIE_QN2** para todos ellos. Asigne a cada operación de mecanizado su propio taladro de enhebrado y confirme la captura por separado para cada punzón. Cada modelo debe ser el punzón de una operación de mecanizado. Se rechaza cualquier otro modelo, un dibujo colocado, una abertura de matriz, un tronzado abierto o una décima operación de mecanizado.

Deje una franja libre a lo largo de X o de Y entre las zonas de corte completas de cada par de punzones, también de dos punzones que no sean consecutivos en el programa. La zona de cada punzón incluye el sólido, el taladro de enhebrado, el movimiento de aproximación de 3 mm, la esquina de desbaste más alejada de la fila de 20 mm y el radio del hilo de 0.125 mm. CamCraft rechaza el trabajo cuando dos zonas no están separadas, y el mensaje indica los nombres de las dos tareas. Esta comprobación puede rechazar algunas disposiciones anidadas o diagonales que son seguras.

Elija un nombre de trabajo nuevo de hasta siete letras y dígitos. El postprocesado añade un dígito al nombre para cada objeto ISO, por ejemplo `PAIR201.ISO` y `PAIR202.ISO`. El único SBR enumera todos los objetos ISO, y el único SBL tiene un grupo con las tareas `CUT1`, `CUT2` y así sucesivamente, en el orden de operaciones del programa. Todas las tareas usan el origen de la pieza en bruto y la única calidad solicitada. Cada tarea se abre con cero pasos de erosión. Asigne TECCUT a cada tarea. En la previsualización del control numérico, compruebe la secuencia de perfil y separación y el taladro de enhebrado de cada tarea. El control numérico puede completar las pasadas de perfil de todos los punzones antes de iniciar sus cortes de separación.

Ejecute el ejemplo original desde la raíz del repositorio:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

El punzón rectangular de la izquierda empieza en X-30 Y0. El punzón de cinco lados de la derecha empieza en X1 Y0. Copie juntos los cuatro archivos del directorio `PAIR20`.

El ejemplo de tres punzones escribe un trabajo `TRIO20` de cinco archivos. El ejemplo de cuadrícula coloca nueve punzones rectangulares con un paso de 32 mm en una pieza en bruto de 120 × 100 × 20 mm y escribe once archivos en el directorio `NINE20`. Cada punzón empieza 13 mm a la izquierda de su centro.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Postprocesado de un corte abierto recto

Use acero para matrices de trabajo en frío de 20 mm, Berco Cut 0.25 mm y AGIE_QN2. Modele el sólido que se conserva como un único prisma de altura completa. Seleccione la arista de pared recta, paralela a X o a Y, que llega a caras opuestas de la pieza en bruto rectangular. En **Geometry**, elija **Left** o **Right** de modo que el ancho del corte quede en el lado del sobrante según se recorre la cadena seleccionada. Desmarque **Start hole stated**. El postprocesado de AgieVision prolonga cada extremo del corte nominal 4 mm en vacío. Usa una aproximación perpendicular independiente en cada extremo.

Sujete con bridas las dos piezas resultantes de forma independiente. Mantenga las bridas alejadas de toda la trayectoria de la herramienta de hilo, de las colas de 4 mm y de las dos aproximaciones de 3 mm. La pasada de desbaste separa el retal antes de otros tres repasos. Con solo un recogedor, el retal puede moverse. Centre la pieza en bruto en los puntos medios de las carreras X e Y instaladas. En **Passes**, confirme **Both pieces clamped through all passes** y **Stock centered in installed XY travel**. El postprocesado comprueba las colas en vacío, los puntos de aproximación, el origen de la pieza y la envolvente del hilo respecto al recorrido centrado de 350 × 250 mm. Usa el desfase de desbaste de la fila de 20 mm (0.245 mm) más el radio del hilo de 0.125 mm. Use una holgura de salida de 3.6 mm o menos.

Elija **Agie Wire EDM (AgieVision)**, ponga **Separation cut length (mm)** en cero y elija un directorio de salida nuevo. El controlador alterna el sentido del recorrido a lo largo de la pieza en pasadas sucesivas. Después de TECCUT, las cuatro pasadas de la fila de 20 mm tienen desfases de 0.245, 0.155, 0.140 y 0.134 mm hacia el sobrante. Revise la comprobación formal y las cuatro pasadas de corte representadas antes de mecanizar.

Ejecute cualquiera de los dos ejemplos originales desde la raíz del repositorio:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Los ejemplos seleccionan lados opuestos de una pieza en bruto sintética de 80 × 60 × 20 mm. Cada uno escribe un trabajo de AgieVision, llamado `LOWER20` o `UPPER20`. Cada trabajo se abre con cero pasos de erosión y sin corte de separación. El trabajo izquierdo tiene el lado `c_left` y el trabajo derecho tiene `c_right`. El punto de entrada `stp1` y el punto de salida `stp2` están 4 mm más allá de caras opuestas de la pieza en bruto y 3 mm hacia el lado del sobrante respecto a la línea. Asigne la fila TECCUT correspondiente en el control numérico antes de la comprobación formal.

## Punzón a partir de un círculo u oblongo DXF

Cree una pieza en bruto prismática de 20 mm de espesor, importe un perfil DXF y colóquelo en la cara superior de la pieza en bruto. Cree un punzón **Wire Contour** vertical y retenido. En **Geometry**, seleccione la cadena cerrada del contorno del punzón. La cadena debe ser un único `CIRCLE` de DXF, o un contorno oblongo formado por dos líneas rectas y dos entidades `ARC` semicirculares tangentes con el mismo radio. Los lados rectos deben medir al menos 6 mm de largo. El resto de la geometría del dibujo debe quedar fuera del alcance del corte.

El generador y las leyes del hilo usan un polígono que envuelve cada arco real con una desviación máxima de 0.000025 mm. El objeto ISO de AgieVision tiene los arcos nominales: bloques `G03` con los centros de arco exactos como valores incrementales `I` y `J`. El control numérico aplica su propio desfase del hilo. El script de preparación de la máquina es el del punzón modelado.

El trabajo de AgieVision tiene estas limitaciones:

- El contorno oblongo tiene los lados rectos paralelos a X o a Y. Coloque el agujero de enhebrado al menos 3 mm por fuera de un lado recto, con al menos 3 mm de ese lado a cada lado de la entrada perpendicular.
- El círculo tiene un radio de 6 a 15 mm. Coloque el agujero de enhebrado sobre un radio horizontal o vertical, al menos 3 mm más allá del círculo. El objeto ISO empieza en ese punto del círculo y tiene dos semicírculos. El control numérico aplica la separación de 1 mm a lo largo del círculo.
- Los centros, el radio y los extremos de los arcos deben estar en la rejilla ISO de cinco decimales.
- La pieza en bruto debe tener al menos 0.4 mm más allá de cada punto extremo de arco, y el agujero completo debe estar dentro de la pieza en bruto. El resto del dibujo debe quedar fuera de esa misma zona.

Se rechazan las aberturas de matriz con arcos, otras alturas de pieza en bruto y los grupos. Ejecute los ejemplos originales desde la raíz del repositorio, cada uno con un destino nuevo:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

El trabajo `RACE20` tiene un contorno oblongo R10, desplazado y girado 90 grados, con los centros de sus extremos semicirculares en X−6 Y1 y X10 Y1. El trabajo `CIRCLE20` tiene un círculo R10 con el agujero en X−17 Y0. El trabajo `NORTH15` tiene un círculo R15 con el agujero en X0 Y22.

## Punzón a partir de un contorno cerrado DXF convexo de líneas y arcos tangentes

Una cadena DXF cerrada de entidades `LINE` y `ARC` que no sea un círculo ni un contorno oblongo también puede ser un punzón. Seleccione la cadena como en el caso de un contorno oblongo. Se aplican estas condiciones:

- Cada unión debe ser tangente y el contorno cerrado debe ser convexo: cada arco gira en sentido antihorario alrededor del punzón, 180 grados como máximo. Los arcos pueden tener radios distintos, de 0.5 a 20 mm.
- El contorno cerrado tiene al menos un lado recto y como máximo 128 segmentos.
- Al menos un lado recto es paralelo a X o a Y. Coloque el agujero de enhebrado al menos 3 mm por fuera de ese lado, con al menos 3 mm de ese lado a cada lado de la entrada perpendicular. Los demás lados pueden ser oblicuos.
- Todas las uniones y los centros de arco deben estar en la rejilla ISO de cinco decimales. El postprocesado comprueba, en unidades de la rejilla, el radio al cuadrado exacto en ambos extremos de cada arco y la dirección tangente en cada unión.
- La pieza en bruto debe tener al menos 0.4 mm más allá de cada punto extremo del contorno cerrado, y el agujero completo debe estar dentro de la pieza en bruto. El resto del dibujo debe quedar fuera de esa misma zona.

El generador y las leyes del hilo usan un polígono de hasta 2,048 (dos mil cuarenta y ocho) vértices que envuelve cada arco real con una desviación máxima de 0.000025 mm. El objeto ISO de AgieVision conserva cada punto final y cada centro de arco nominales. El control numérico aplica su propio desfase del hilo a cada arco y a cada recta.

Ejecute los ejemplos originales desde la raíz del repositorio, cada uno con un destino nuevo:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

El trabajo `ROUND20` tiene cuatro arcos de esquina con radios alternos de 6 y 4 mm, y el agujero en X0 Y−21. El trabajo `THREEARC` tiene tres arcos de R5 que barren aproximadamente 143.13, 126.87 y 90 grados, un lado recto oblicuo y el agujero en X12 Y−12.

## Abertura de matriz a partir de una cadena DXF de líneas y arcos

Una cadena DXF cerrada de entidades `LINE` y `ARC` puede ser una abertura de matriz en una placa de 20 mm. La abertura puede ser entrante: pueden sobresalir partes de la placa hacia su interior. Defina el lado del hilo como **Die**, seleccione la cadena como para un punzón, coloque el agujero de enhebrado dentro de la abertura y active **Freed piece captured**. Se aplican estas condiciones:

- Cada arco se une de forma tangente a sus elementos contiguos. Solo dos paredes rectas pueden encontrarse en una esquina viva.
- Se acepta una esquina viva en la que la placa sobresale hacia el interior de la abertura: el control numérico hace girar el hilo alrededor de ella. Una esquina viva interior de la placa no es válida si el desfase de desbaste (0.245 mm) deja más de 0.002 mm en el vértice. Use allí un empalme.
- Un arco que gira en sentido antihorario en la abertura recorrida en sentido antihorario (un empalme interior de la placa) debe tener un radio mayor que el desfase de desbaste, 0.245 mm. El control numérico no rechaza un arco más pequeño: omite ese arco en cada pasada cuyo desfase sea mayor, y corta una esquina viva. CamCraft sí lo rechaza. Todos los arcos tienen radios de 0.5 a 20 mm.
- Las paredes que no son contiguas se mantienen separadas más de dos desfases de desbaste más la esquina de desbaste más larga, aproximadamente de 1 a 1.2 mm.
- Al menos una pared recta es paralela a X o a Y. Coloque el agujero dentro de la abertura, a 3 mm como mínimo de esa pared, con al menos 3 mm de la pared a cada lado de la entrada perpendicular. El agujero completo de 2 mm queda a más de 1 mm de todas las paredes, y el movimiento de aproximación recto se mantiene a más de 0.4 mm de todas las demás paredes. CamCraft entra por la pared más cercana que cumpla estas condiciones.
- Todas las uniones y los centros de arco deben estar en la rejilla ISO de cinco decimales, con radios al cuadrado iguales en ambos extremos de cada arco. El control numérico desplaza el centro de un arco cuyos radios difieren ligeramente, y no dibuja ninguna trayectoria de la herramienta cuando difieren más.
- Deje al menos 0.4 mm de placa entre cada pared y punto extremo de arco de la abertura y el borde de la pieza en bruto. El resto de la geometría del dibujo no debe tocar la abertura ni entrar en ella.

El objeto ISO enumera la abertura nominal en sentido antihorario desde la entrada, con bloques `G01`, `G02` y `G03` y centros incrementales `I`/`J`. El script de preparación de la máquina es el de la preparación de la máquina para matriz (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

El trabajo `REENT20` tiene esquinas R2, un diente con dos puntas vivas en la pared derecha, una lengüeta con una punta redonda R4 en la pared superior y el agujero en X0 Y−7. En una copia sin conexión del software del control numérico, el trabajo se importó con cero pasos, tomó la fila TECCUT para 20 mm y superó FORMALCHECK. El gráfico mostró la pasada de desbaste dentro de la abertura, un arco concéntrico para cada empalme, un giro redondo en cada punta del diente y la separación de 1 mm antes de la entrada.

## Abrir el trabajo en el control numérico Agie Control

Mantenga juntos todos los archivos del directorio del trabajo. Un grupo de punzones tiene un objeto ISO para cada trabajo: importe cada uno de ellos. En el gestor de archivos del control numérico, abra **Imp/exp** e importe el objeto ISO en **ISO Sys**. Después importe el SBL en **SBL Sys**, manteniendo el SBR correspondiente junto al SBL. En la lista de piezas de trabajo elija **New workpiece → Script Files**, seleccione el SBL importado y confirme con **OK**.

Seleccione la pieza recién creada. Tras una nueva importación, una pieza anterior puede conservar sus pasos de mecanizado. Haga coincidir la geometría ISO y el agujero de enhebrado del nuevo trabajo con la preparación de la máquina. Compruebe que el nuevo trabajo muestre **[0]**. En este punto, **FORMALCHECK** debería indicar tecnología no definida.

1. Abra **Work Details** en el nuevo trabajo. Compruebe el acero **0001**, el hilo **Berco Cut 0.25**, la altura de la pieza en bruto que seleccionó (**15**, **20**, **40** u **80 mm** para un punzón, **20 mm** para una matriz) y la calidad de trabajo efectiva. Los valores solicitados para **CCB030** son **Ra 0.30**, **Te 1.50** y **Tkm 1.00**, con tres opciones desactivadas. Para **CCB035**, el Ra solicitado es **0.35** y la opción de velocidad está activada. Compruebe las dos opciones que muestra el control numérico. Una calidad residente con el mismo nombre puede contener valores distintos.
2. Si algún valor visible es distinto, use **Quality → Define** en este trabajo para seleccionar los valores solicitados. Confirme los ajustes efectivos antes de continuar.
3. Abra **Technology**, seleccione **TECCUT** y elija **Assign** en la fila correspondiente. Inspeccione los pasos generados. Los desfases de desbaste y de repaso deben coincidir con los de la fila del espesor de pieza en bruto seleccionado en [Desfases QN2 según el espesor de la pieza en bruto](#qn2-offsets-by-stock-thickness), en ese orden. La revisión del postprocesado indica los mismos cuatro desfases. Para **CCB035**, compruebe en su lugar el nombre de la tecnología y los cinco desfases en **Solicitar Ra 0.35 µm para un punzón de 20 mm**. Una placa de matriz y un corte de separación abierto tienen siempre 20 mm de espesor, por lo que usan la fila de 20 mm. Para una pieza en bruto de 20 mm, los desfases son **0.245, 0.155, 0.140 y 0.134 mm**.
4. Ejecute **FORMALCHECK**. Revise los errores y las advertencias. Guarde la pieza y ejecute **GRAFICHECK**. Compruebe el elemento de referencia XY instalado y el recorrido, la aproximación desde el agujero y la compensación del radio: por fuera en un punzón, por dentro en una abertura de matriz. Verifique la sección de separación de 1 mm, la secuencia de repasos y el apoyo para cuando se suelte el punzón o el sobrante. CamCraft no ordena una pausa manual antes del corte de la sección de separación.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=es&commit=485ba2026fa8702e87091060be95f53cab10e857) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=es&commit=485ba2026fa8702e87091060be95f53cab10e857).
