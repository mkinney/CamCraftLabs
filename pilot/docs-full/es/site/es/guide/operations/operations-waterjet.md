+++
title = "Corte por chorro de agua"
description = "La operación de mecanizado Waterjet Profile: ancho del corte, sentido de corte, movimientos de entrada y de salida, puentes de sujeción, la máquina de chorro de agua y el postprocesado que necesita, y los rechazos que es más probable que encuentre."
weight = 7
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de **Perfil por chorro de agua**, el único tipo del grupo **Waterjet** de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md). Para las pestañas en sí y lo que selecciona un clic, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo interpretar un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (pulgadas en un documento en pulgadas), los avances en mm/min (in/min) y los tiempos en segundos.

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

## La máquina, la herramienta y el postprocesado

**Una máquina de chorro de agua.** Waterjet Profile necesita un amarre cuya máquina sea de chorro de agua (consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Una boquilla.** La herramienta es una **Waterjet nozzle**, y su diámetro es el ancho del corte. Se rechaza cualquier otro tipo de herramienta ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (un perfil por chorro de agua monta una boquilla de chorro de agua, no ...: su diámetro es el ancho del corte)).

**Un postprocesado de chorro de agua.** El postprocesado ISO genérico para chorro de agua abrasivo (`waterjet-iso.cps`) sirve únicamente para máquinas de chorro de agua. Abre y cierra el chorro en cada contorno, y puede enviar los arcos como líneas rectas para un control numérico sin G2/G3. Cuando un postprocesado sin las funciones de enganche del chorro encuentra una sección de chorro de agua, las advertencias del postprocesado indican el nombre de ese postprocesado ("... does not define onJetOn / onJetOff - use a waterjet post" (... no define onJetOn / onJetOff: use un postprocesado de chorro de agua)).

## Perfil por chorro de agua

{{ <icon name="op-waterjet-profile" /> }} ![Vista superior del recorrido del chorro desde un punto de perforación en el sobrante, a lo largo de un movimiento de aproximación en arco y alrededor del perfil exterior de la chapa.](../../../operation-paths.svg#WaterjetProfile)

**Para:** recortar piezas de chapa plana: un corte pasante por contorno, con un desfase del ancho del corte hacia el lado del sobrante, movimientos de aproximación que empiezan en el sobrante y agujeros cortados antes que el contorno exterior que libera la pieza.

**Selecciones:** los contornos cerrados y los tramos abiertos que se van a cortar, en la pestaña Geometry. Sin selecciones, corta la silueta pasante del modelo.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Ancho del corte | Boquilla: el diámetro de la boquilla |
| Geometría | Compensación del radio | En el ordenador (trayectoria de la herramienta con desfase); o en el control numérico (G41/G42) |
| Geometría | Sentido | Exterior horario, agujeros antihorario; o invertido: exterior antihorario, agujeros horario |
| Geometría | Lado del tramo abierto | Sobre la línea central |
| Geometría | Enviar arcos como líneas | desactivado (tolerancia de línea 0.01 cuando está activado) |
| Alturas | Distancia de seguridad (chorro apagado) / Parte superior de la chapa / Parte inferior de la chapa | del amarre |
| Pasadas | Sujetar con puentes de sujeción | desactivado |
| Movimiento de aproximación / salida de la herramienta | Forma del movimiento de aproximación y salida | Arco |
| Movimiento de aproximación / salida de la herramienta | Longitud del movimiento de aproximación / Longitud de la salida de la herramienta | 3 / 2 |
| Avances | Avance de corte | 100 |
| Avances | Tiempo de perforación / Retardo del abrasivo | 1 / 0 |

**Ancho del corte.** La trayectoria de la herramienta es el centro del chorro: cada movimiento de corte queda separado de la pieza la mitad del ancho del corte, por el lado del sobrante. Se hace un solo corte pasante en la parte superior de la chapa; no hay escalones de profundidad.

**Puentes de sujeción.** **Hold with tabs** deja tramos sin cortar de **Tab width** que sujetan una pieza en la chapa. **Automatic tabs** coloca un número determinado de puentes de sujeción, o un puente de sujeción a cada intervalo, repartidos uniformemente alrededor de cada contorno exterior y lejos de las esquinas vivas. Con un intervalo, ningún corte entre dos puentes de sujeción es más largo que el intervalo: si un puente de sujeción debe apartarse de una esquina, CamCraft añade un puente de sujeción más. Una posición de puente de sujeción sujeta el contorno más cercano a sus X, Y. Una anulación por contorno da al contorno más cercano a su punto sus propios puentes de sujeción automáticos, o ninguno. **Suppress an automatic tab** (pestaña Passes) omite el puente de sujeción automático más cercano a un punto que usted indique, dentro del ancho del puente de sujeción más el radio del ancho del corte; los demás puentes de sujeción conservan su sitio. Un punto que no nombra ningún puente de sujeción automático, o dos puntos que nombran el mismo, se rechazan, y el mensaje los nombra. `edit_operation` de MCP define la lista con `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (pestaña Passes) desplaza el primer puente de sujeción automático de cada contorno esta distancia a lo largo de su corte desde el centro de su arista más larga; los demás lo siguen, el número se mantiene y el desfase da la vuelta al contorno. 0 (el valor predeterminado) coloca los puentes de sujeción donde siempre estaban. `edit_operation` de MCP lo define con `{"tabs": {"start_offset": 10}}`.

**Bucles en las esquinas y sobrecorte.** Como en el [perfil por plasma](@/guide/operations/operations-plasma.md), una esquina exterior que gire el corte un ángulo indicado o más puede recibir un bucle triangular o en arco en el retal, y el **sobrecorte** prolonga el corte de cada contorno cerrado más allá de su inicio. Se definen mediante MCP (`corner_loops` y `overcut`), se rechazan con la compensación del radio **In control** y se comprueban con respecto a la pieza y sus vecinas teniendo en cuenta el ancho del corte. Un bucle sin espacio se acorta, o se rechaza y el mensaje lo nombra.

**Movimientos de entrada y de salida.** La perforación se hace en el sobrante. Un movimiento de entrada o de salida sin espacio junto a la pieza se acorta, y un agujero estrecho se perfora en su centro.

**Avances.** Indique los datos de corte para el material y el espesor de la chapa según la receta de la boquilla. El avance y el tiempo de perforación predeterminados son solo un punto de partida seguro.

**Rechazos habituales:** "waterjet profile: no contour to cut" (perfil por chorro de agua: no hay ningún contorno que cortar); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (perfil por chorro de agua: la parte inferior de la chapa (...) está por encima de su parte superior (...)); "the kerf width must be a positive number (it is ...)" (el ancho del corte debe ser un número positivo (es ...)); "the cut feed must be a positive number (it is ...)" (el avance de corte debe ser un número positivo (es ...)).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
