+++
title = "Corte por plasma"
description = "La operación de mecanizado de perfil por plasma: ancho del corte, sentido de corte, movimientos de aproximación y salida, agujeros pequeños, la mesa de plasma y el postprocesado que necesita, y los rechazos que es más probable que encuentre."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de **Plasma Profile** y **Center Punch** en el grupo **Plasma** de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md). Para las pestañas en sí y lo que selecciona un clic, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (pulgadas en un documento en pulgadas) y los avances en mm/min (in/min).

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

## La máquina, la herramienta y el postprocesado

**Una mesa de plasma.** Plasma Profile necesita un amarre cuya máquina sea una mesa de plasma, como la **Tormach 1300PL** integrada; se rechaza una fresadora, un torno o un centro de torneado (herramienta motorizada) ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). A su vez, una mesa de plasma no admite ningún otro tipo ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Una antorcha.** La herramienta es una antorcha de plasma, y su diámetro es el ancho del corte. Cualquier otra cosa se rechaza ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); una antorcha no declara rpm ("a plasma torch turns no spindle - its rpm must be 0 ...").

**Un postprocesado de plasma.** El postprocesado **Tormach PathPilot Plasma** sirve para las mesas de plasma, y solo para ellas. La comprobación de máquina evalúa el recorrido en X/Y y el avance respecto a la mesa, y rechaza una palabra de husillo, un movimiento inclinado o girado, o más herramientas de las que admite la mesa. Z es el elevador de la antorcha: el control numérico fija la altura de perforación y la de corte, por lo que no se evalúan la profundidad de corte ni el recorrido en Z, y la simulación 3D de la pieza en bruto no se ejecuta para una antorcha. En su lugar, el corte pasante lo evalúan las leyes del plasma en el filtro del postprocesado (más abajo).

## Plasma Profile

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vista superior del recorrido de la antorcha desde un punto de perforación a lo largo del movimiento de aproximación y del perfil exterior de la chapa.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile admite un punto de inicio y un punto de salida. La perforación está en el movimiento de aproximación que llega al punto de inicio. La salida de la herramienta y el apagado de la antorcha están en el punto de salida. Una selección con la que no se puede cumplir una ley del plasma se rechaza con un mensaje que la nombra.

<a id="stored-torch-recipes"></a>

### Recetas de antorcha guardadas

Una antorcha de plasma puede guardar recetas de datos de corte según el material y el espesor exacto de la chapa. Cada receta indica su avance de corte y su ancho del corte. También puede contener las alturas de corte, de perforación y de transferencia, el retardo de perforación, el porcentaje de salto del baño fundido y la pausa, el amperaje, la tensión de arco, la capacidad de perforación y un indicador de inicio desde el borde. Los valores opcionales en blanco significan que se usa la tabla propia del controlador; no se suministran ni se deducen valores de tablas de corte.

Las recetas se introducen mediante un proyecto, una biblioteca de herramientas o una definición de herramienta por MCP. El editor de herramientas las conserva, pero todavía no tiene un editor de recetas. **Las recetas guardadas todavía no fijan parámetros de las operaciones de mecanizado, trayectorias de la herramienta ni la salida postprocesada.** Siga configurando explícitamente la operación de mecanizado o la tabla del controlador.

Una receta incorrecta se rechaza con un mensaje que nombra la herramienta. El espesor, el ancho del corte y el avance deben ser positivos. Las entradas duplicadas de material y espesor se rechazan. Una chapa más gruesa que la capacidad de perforación indicada requiere un inicio desde el borde. El material por sí solo nunca selecciona una receta de espesor, y no se usa el espesor más próximo.

### Ajustes de la operación de mecanizado

**Para:** cortar piezas de chapa plana: un corte pasante por cada contorno, con el ancho del corte desfasado hacia el lado del retal, movimientos de aproximación y de salida en arco, los agujeros antes del contorno exterior cuyo corte libera la pieza, y un corte más lento, con perforación en el centro, para los agujeros pequeños.

**Selecciones:** los contornos cerrados y los tramos abiertos que se van a cortar, en la pestaña Geometry. Sin selecciones, corta la silueta pasante del modelo. Un contorno cerrado se corta con el ancho del corte en el lado del retal; un tramo abierto se corta sobre su línea central, sin lado para el ancho del corte y sin movimientos de aproximación ni de salida.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Ancho del corte | Antorcha: el diámetro de la antorcha |
| Geometría | Compensación del radio | En el ordenador (trayectoria de la herramienta con desfase); o en el control numérico (G41/G42) |
| Geometría | Sentido | Exterior horario, agujeros antihorario; o invertido: exterior antihorario, agujeros horario |
| Alturas | Distancia de seguridad (antorcha apagada) | 25 por encima de la cara superior de la pieza en bruto |
| Alturas | Cara superior de la chapa / Cara inferior de la chapa | parte superior del modelo / parte inferior del modelo |
| Alturas | Altura de perforación / Altura de corte | Controlador (en blanco) |
| Pasadas | Agujero pequeño por debajo de | 32 |
| Pasadas | Avance para agujeros pequeños | 65 % |
| Pasadas | Sobrequemado | 0 |
| Pasadas | Sujetar con puentes de sujeción | desactivado |
| Movimiento de aproximación / salida de la herramienta | Longitud del movimiento de aproximación / Longitud de la salida de la herramienta | 5 / 3 |
| Avances | Avance de corte / Retardo de perforación | AutoFS (en blanco: la tabla de materiales del controlador) |

**Ancho del corte.** La trayectoria de la herramienta es el centro de la antorcha: cada movimiento con la antorcha encendida queda separado de la pieza una distancia igual a la mitad del ancho del corte, en el lado del retal. **In control** envía en el postprocesado el contorno exterior de la pieza con G41/G42 y deja que el control numérico lo desfase; necesita movimientos de aproximación y de salida rectos, de una longitud al menos igual al radio del ancho del corte.

**Sentido.** De forma predeterminada, los contornos exteriores se recorren en sentido horario y los agujeros en sentido antihorario, de modo que el borde escuadrado del arco queda en la pieza y el borde biselado en el retal. **Reversed** invierte ambos, y la trayectoria de la herramienta lo indica.

**Movimientos de aproximación y de salida.** Arcos en el lado del retal. Un movimiento de aproximación o de salida que no tiene sitio junto a la pieza se acorta, y la trayectoria de la herramienta lo indica ("lead-in shortened to ... mm - the stated ... mm found no room beside the part"). El sitio se comprueba a lo largo de todo el movimiento, cuerda a cuerda, de modo que nunca se cruza una pieza vecina delgada situada entre dos puntos del movimiento: este se acorta, o se rechaza con un mensaje que lo nombra cuando ninguna longitud se ajusta. La misma comprobación vale para los movimientos de aproximación y de salida de chorro de agua y de láser, para el movimiento de aproximación de agujeros pequeños y para la línea de perforación.

**Agujeros pequeños.** En un agujero de diámetro menor que **Small hole below**, o menor que 1.5x el espesor de la chapa, el movimiento de aproximación parte de cerca de su centro, no hay salida de la herramienta (en su lugar, el **Overburn** continúa más allá del inicio) y se corta al **Small hole feed** del avance de corte.

**Puentes de sujeción.** **Hold with tabs** deja huecos sin cortar de **Tab width** que sujetan una pieza en la chapa, para que no pueda volcarse contra la antorcha. **Automatic tabs** coloca un número determinado de puentes de sujeción, o un puente cada cierta separación, repartidos uniformemente alrededor de cada contorno exterior y lejos de las esquinas vivas. Con una separación, ningún corte entre dos puentes es más largo que la separación: si un puente debe apartarse de una esquina, CamCraft añade un puente más. Una posición de puente sujeta el contorno más cercano a sus X, Y. Una excepción de contorno da al contorno más cercano a su punto sus propios puentes automáticos, o ninguno. Un contorno con puentes se corta por tramos: la antorcha se apaga en cada puente y se vuelve a encender después de él, con movimientos de aproximación y de salida rectos. Un puente en un agujero pequeño, o en un contorno con un punto de inicio o de salida, se rechaza con un mensaje que lo nombra. Cada tramo toma las longitudes de los movimientos de aproximación y de salida de su contorno, incluida la excepción de esos movimientos; un estilo de movimiento de aproximación o de salida que pasaría por encima del puente se coloca escuadrado respecto al corte. Con un inicio desde el borde, cada tramo empieza por separado desde fuera del borde de la chapa, y un tramo al que no llega ninguna trayectoria de la herramienta recta desde el borde de la chapa se rechaza con un mensaje que lo nombra.

**Supresión de un puente automático.** Las filas de puentes de la pestaña Passes muestran **Suppress an automatic tab** mientras un contorno tiene puentes automáticos. Indique un punto: se omite el puente automático cuyo centro del hueco está más cerca de ese punto, a una distancia máxima igual al ancho del puente más el radio del ancho del corte, y los demás puentes conservan su sitio. **Remove suppressed tab** vuelve a quitar el punto. Se rechazan, con un mensaje que los nombra, un punto que no designa ningún puente automático, dos puntos que designan el mismo puente, un punto que no es finito y una supresión en una operación de mecanizado sin puentes automáticos. `edit_operation` de MCP define la lista con `{"tabs": {"suppress": [[x, y]]}}` y la borra con una lista vacía.

**Desplazamiento de los puentes automáticos.** **Automatic tabs start offset** (pestaña Passes, visible mientras un contorno tiene puentes automáticos) desplaza el primer puente automático de cada contorno esta distancia a lo largo de su corte, en sentido antihorario, desde el centro del borde más largo del contorno. Los demás puentes siguen con el mismo paso, y el número de puentes no cambia. El desfase da la vuelta al contorno, y cada puente sigue apartándose de una esquina viva o de un puente manual como antes. 0 (el valor predeterminado) coloca los puentes donde siempre estaban. Se rechazan, con un mensaje que los nombra, un valor que no es un número, un valor negativo, un valor superior a 100000 mm y un desfase sin puentes automáticos. `edit_operation` de MCP lo define con `{"tabs": {"start_offset": 10}}`.

**Bucles de esquina y sobrecorte.** Cada esquina exterior en la que el corte gira un ángulo indicado o más puede llevar un bucle en el retal, en forma de triángulo o de arco: el corte sigue recto más allá de la esquina, gira en el retal y vuelve a la arista siguiente, para que la antorcha no frene ni haga una pausa sobre la pieza en la esquina. El **sobrecorte** prolonga el corte de cada contorno cerrado más allá de su inicio; la salida de la herramienta parte del final del sobrecorte. Ambos se configuran mediante MCP (`corner_loops` con `min_angle`, `size` y `shape`, y `overcut` en mm); la pestaña Passes no los muestra. Cada bucle se comprueba contra la pieza y sus vecinas, agrandadas en el radio del ancho del corte. Un bucle sin sitio se acorta (cuatro intentos en total, primero con el tamaño indicado), y las notas de la trayectoria de la herramienta lo indican; si ningún intento se ajusta, la operación de mecanizado se rechaza con un mensaje que la nombra. La nota de la trayectoria de la herramienta da el mayor alcance de los bucles colocados: compruébelo respecto al borde de la chapa y a las bridas. Ambos se rechazan con la compensación del radio **In control**. Un contorno con puentes no admite bucle ni sobrecorte, y un agujero pequeño no admite bucle (un agujero pequeño conserva el **Overburn**). Un punto de salida de plasma debe estar en el final del sobrecorte o más allá.

**Reglas de la trayectoria de la herramienta y puntos de acción.** Las filas de la pestaña Passes y de la pestaña Lead in / Lead out muestran y permiten editar reglas que cambian el avance a lo largo del corte. Cada regla es una fila con interruptor; sus filas solo se muestran mientras está activada, y un factor de avance se muestra como porcentaje del avance de corte.

- **Lock THC on small holes** bloquea el control de altura de la antorcha en los agujeros pequeños.
- **Corner rule:** una esquina por debajo de **Corner under angle** se corta a **Corner feed**, desde **Corner before** antes de la esquina hasta **Corner after** después de ella, con un **Corner THC lock** opcional. **Corner dwell** (desactivado de forma predeterminada) detiene la antorcha encendida en cada una de esas esquinas durante **Corner dwell time**, de 0.001 a 60 s. El postprocesado de plasma Tormach PathPilot escribe ahí `G4 P<seconds>`; un postprocesado que no puede escribir una pausa la rechaza con un mensaje que la nombra. Una pausa en esquina no se combina con los bucles de esquina.
- **Cut end rule:** la última **Cut end distance** de un corte se ejecuta a **Cut end feed** (avance de final de corte), con un bloqueo opcional.
- **Lead-in rule** (pestaña Lead in / Lead out): el movimiento de aproximación se ejecuta a **Lead-in feed**, con un bloqueo opcional.
- **Action points:** **Add action point** proporciona un punto (X, Y), una longitud, un factor de avance, un bloqueo de THC y un nombre de señal opcional (A-Z, 0-9, `_`). El punto actúa sobre el tramo del corte más cercano a su posición, durante la longitud indicada para el punto. Se conservan como máximo 256 puntos; **Remove action point** elimina uno.

Las reglas necesitan el desfase del ancho del corte calculado por el ordenador, no G41/G42. Apply las confirma como una sola edición que se puede deshacer.

**Alturas y avances.** Un solo corte pasante en la cara superior de la chapa; no hay pasos de profundidad. Las alturas, el avance y el retardo de perforación que se dejan en blanco quedan a cargo del controlador (AutoFS); un valor indicado debe ser positivo ("a stated feed must be positive - leave it blank for the controller's") (un avance indicado debe ser positivo; déjelo en blanco para usar el del controlador).

**Las leyes del plasma.** La generación rechaza cualquier movimiento con la antorcha encendida cuyo ancho del corte alcance la pieza, y cualquier borde que el ancho del corte no pueda alcanzar nunca. En el filtro del postprocesado, el orden de operaciones de corte y el cruce de cortes provocan un rechazo; un cruce de anchos de corte y un tip-up generan un aviso, que se nombran en la línea:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused"; (rechazado)
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf"; (contorno: la antorcha nunca llega a menos de un ancho del corte del borde de la pieza; una ranura, muesca o chavetero más estrecho que el ancho del corte queda puenteado por el desfase y no se corta; ensánchelo más que el ancho del corte o use un ancho del corte menor);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed"; (orden de operaciones de corte: un contorno se corta después del contorno que lo encierra; un agujero cortado después de su contorno exterior, o una isla después de su agujero, corta en una pieza ya liberada);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut"; (cruce de cortes: el corte de un contorno cruza el de otro; el ancho del corte atraviesa de forma pasante una pieza ya cortada);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf". (cruce de anchos de corte: un contorno llega a menos de un ancho del corte del corte de otro contorno; el control de altura de la antorcha puede hundirse en el ancho del corte abierto).

Los dos avisos no retienen el postprocesado. Verify incluye cada uno como un hallazgo del tipo `plasma_kerf_crossing` o `plasma_tip_up`, con `blocks_post: false`. El mismo texto figura en los avisos de la operación de mecanizado. Léalos antes de postprocesar: un resultado limpio de Verify no significa que no haya avisos de plasma.

**Rechazos habituales:** "plasma profile: no contour to cut" (perfil de plasma: no hay contorno que cortar); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (el contorno seleccionado se cruza consigo mismo; una trayectoria de la herramienta de corte no puede cruzar su propio ancho del corte); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (el contorno seleccionado no tiene área, es un anillo de longitud nula o colineal; no hay nada que rodear con el corte); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (la compensación del radio en el control numérico necesita un movimiento de aproximación recto de al menos el radio del ancho del corte; el control numérico construye el desfase sobre él; se indica la longitud del movimiento de aproximación); "the clearance plane (...) must stand above the cut plane (...)" (el plano de distancia de seguridad debe estar por encima del plano de corte); "plasma profile: the plate's bottom (...) stands above its top (...)" (perfil de plasma: la cara inferior de la chapa está por encima de su cara superior).

## Center Punch

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vista superior del cabezal en el centro de cada círculo pequeño, con una marca en cada centro y ninguna marca en el círculo grande.](../../../operation-paths.svg#CenterPunch)

Center Punch marca el centro de cada agujero que es demasiado pequeño para una perforación limpia. Después, una broca sigue la marca. La operación de mecanizado no corta nada.

- **Geometry.** Seleccione los círculos o use el modelo: cada círculo cerrado del contorno del modelo es un candidato. **Minimum diameter** y **Maximum diameter** definen una banda. Un círculo con un diámetro dentro de la banda recibe una marca en su centro. Los demás círculos y los demás contornos no reciben marca. Si ningún círculo está dentro de la banda, la operación de mecanizado se rechaza con un mensaje que la nombra.
- **Dwell.** El tiempo de espera de cada marca, de 0.001 s a 60 s.
- **Mark with.** **Torch** dispara la antorcha durante la pausa: el postprocesado escribe `M200`, `M209 P<dwell>`, `G15`, `G16` y `M205`, sin ningún movimiento de corte. **Marking head** usa el segundo cabezal de la máquina. El archivo de máquina define ese cabezal (consulte [Máquinas](../../check-and-post/machines/)). El postprocesado envía la antorcha a la posición de la marca menos el desfase del cabezal, y escribe el código de encendido del cabezal, `G4 P<dwell>` y su código de apagado. La antorcha no se dispara.

Coloque Center Punch antes de los cortes de su amarre. El programa se postprocesa en el orden de operaciones del árbol. Un Center Punch que está después de un contorneado Plasma Profile se rechaza en el filtro del postprocesado con un mensaje que lo nombra: el corte ha liberado la pieza, por lo que una marca posterior no es segura.

La comprobación de la máquina evalúa adónde va la antorcha en cada marca, con el desfase del cabezal aplicado. Una marca que lleva la antorcha fuera del recorrido de X o de Y se rechaza con un mensaje que la nombra. Un cabezal de marcado que el archivo de máquina no define también se rechaza con un mensaje que lo nombra.

Los amarres de chorro de agua y de láser todavía no tienen esta operación de mecanizado.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
