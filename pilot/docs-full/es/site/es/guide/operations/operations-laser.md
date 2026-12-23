+++
title = "Corte por láser"
description = "La operación de mecanizado de perfil láser: ancho del corte, sentido de corte, movimientos de aproximación y salida, puentes de sujeción, potencia, la cortadora láser que necesita y los rechazos que es más probable que encuentre."
weight = 8
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de **Perfil láser**, el único tipo del grupo **Laser** de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md). Para las pestañas en sí y lo que selecciona un clic, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (pulgadas en un documento en pulgadas), los avances en mm/min (in/min), los tiempos en segundos y la potencia en porcentaje del máximo de la fuente láser.

El azul muestra el recorrido de la operación de mecanizado; el gris muestra la pieza de trabajo. El esquema no es una trayectoria de la herramienta de CN generada y no tiene escala.

## La máquina, la herramienta y el postprocesado

**Una cortadora láser.** La operación de perfil láser necesita un amarre cuya máquina sea una cortadora láser (tipo de máquina `laser`, consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Un cabezal láser.** La herramienta es un **Laser head**, y su diámetro es el ancho del corte. El catálogo inicial incluye `LZ-KERF-020` (ancho del corte de 0.2 mm). Cualquier otro tipo de herramienta se rechaza ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width" (un perfil láser monta un cabezal láser, no ...; su diámetro es el ancho del corte)).

**El postprocesado Grbl 1.1 Laser.** La plantilla de máquina incluida `Grbl laser cutter (template)` (el modo de máquina **Laser cutting**) nombra el postprocesado `Grbl 1.1 Laser`, y es el único postprocesado que recibe una cortadora láser. Para cada corte escribe un movimiento rápido hasta el punto de perforación, una perforación a potencia constante (`M3` con una pausa `G4` igual al tiempo de perforación, sin pausa cuando el tiempo de perforación es 0), después el corte a potencia dinámica (`M4`) y `M5` antes del siguiente movimiento rápido. La palabra S es la potencia: la potencia máxima es S1000 salvo que cambie la opción del postprocesado `maxPower`. La cabecera del programa le indica que ajuste `$32=1` (modo láser) y `$30` a ese valor en el control numérico antes de la ejecución.

El postprocesado rechaza, y los nombra en el mensaje, una sección sin potencia láser (una trayectoria de la herramienta de fresado, plasma o chorro de agua), una máquina que no sea una cortadora láser, una velocidad del husillo, el refrigerante, la compensación del radio **In control** (G41/G42), un corte que cambie Z, un ciclo fijo y un corte fuera del recorrido indicado. Un postprocesado distinto en una cortadora láser se rechaza, y el mensaje lo nombra. La simulación de la pieza en bruto no evalúa el arranque de material por láser.

## Perfil láser

{{ <icon name="op-laser-profile" /> }} ![Vista superior del haz que corta primero el agujero desde una perforación en su interior y después el contorno de la chapa desde una perforación en el retal.](../../../operation-paths.svg#LaserProfile)

**Para:** cortar piezas de chapa plana con un haz láser: un corte pasante por contorno, con el ancho del corte desfasado hacia el lado del retal, movimientos de aproximación y salida que empiezan en el retal, y los agujeros cortados antes que el contorno exterior que libera la pieza. El corte sigue las mismas reglas que el [perfil por chorro de agua](@/guide/operations/operations-waterjet.md).

**Selecciones:** los contornos cerrados y los tramos abiertos que se van a cortar, en la pestaña Geometry. Sin selecciones, corta la silueta pasante del modelo. Un perfil DXF colocado entero también sirve como origen: cada cadena del croquis se lee según su colocación, el ancho del corte queda en el lado del retal (fuera del contorno exterior, dentro de un agujero) y los agujeros se cortan primero. Un anillo que no es válido se rechaza, y el mensaje lo nombra. Las cadenas seleccionadas de un perfil DXF todavía se rechazan, y el mensaje las nombra.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Ancho del corte | Cabezal láser: el diámetro del cabezal láser |
| Geometría | Compensación del radio | En el ordenador (trayectoria de la herramienta con desfase); o en el control numérico (G41/G42) |
| Geometría | Sentido | Exterior horario, agujeros antihorario; o invertido: exterior antihorario, agujeros horario |
| Geometría | Lado del tramo abierto | Sobre la línea central |
| Geometría | Enviar arcos como líneas | desactivado (tolerancia de línea 0.01 cuando está activado) |
| Alturas | Distancia de seguridad (haz apagado) / Cara superior de la chapa / Cara inferior de la chapa | del amarre |
| Pasadas | Sujetar con puentes de sujeción | desactivado |
| Movimiento de aproximación / salida de la herramienta | Forma del movimiento de aproximación y salida | Arco |
| Movimiento de aproximación / salida de la herramienta | Longitud del movimiento de aproximación / Longitud de la salida de la herramienta | 2 / 1 |
| Avances | Avance de corte | 600 |
| Avances | Potencia | 50 % |
| Avances | Tiempo de perforación | 0.5 |

**Ancho del corte.** La trayectoria de la herramienta es el centro del haz: cada movimiento de corte queda separado de la pieza la mitad del ancho del corte, en el lado del retal. Se hace un solo corte pasante en la cara superior de la chapa; no hay pasos en profundidad.

**Puentes de sujeción.** **Hold with tabs** deja tramos sin cortar de **Tab width** que sujetan una pieza en la chapa. **Automatic tabs** coloca un número determinado de puentes de sujeción, o un puente de sujeción a cada intervalo, repartidos uniformemente alrededor de cada contorno exterior y lejos de las esquinas vivas. Con un intervalo, ningún corte entre dos puentes de sujeción es más largo que el intervalo: si un puente de sujeción debe apartarse de una esquina, CamCraft añade un puente de sujeción más. Una posición de puente de sujeción sujeta el contorno más cercano a sus X, Y. Una anulación por contorno da al contorno más cercano a su punto sus propios puentes de sujeción automáticos, o ninguno. **Suppress an automatic tab** (pestaña Passes) omite el puente de sujeción automático más cercano a un punto que usted indique, dentro del ancho del puente de sujeción más el radio del ancho del corte; los demás puentes de sujeción conservan su sitio. Un punto que no nombra ningún puente de sujeción automático, o dos puntos que nombran el mismo, se rechazan, y el mensaje los nombra. `edit_operation` de MCP define la lista con `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (pestaña Passes) desplaza el primer puente de sujeción automático de cada contorno esta distancia a lo largo de su corte desde el centro de su arista más larga; los demás lo siguen, el número se mantiene y el desfase da la vuelta al contorno. 0 (el valor predeterminado) coloca los puentes de sujeción donde siempre estaban. `edit_operation` de MCP lo define con `{"tabs": {"start_offset": 10}}`.

**Bucles en las esquinas y sobrecorte.** Como en el [perfil por plasma](@/guide/operations/operations-plasma.md), una esquina exterior que gire el corte un ángulo indicado o más puede recibir un bucle triangular o en arco en el retal, y el **sobrecorte** prolonga el corte de cada contorno cerrado más allá de su inicio. Se definen mediante MCP (`corner_loops` y `overcut`), se rechazan con la compensación del radio **In control** y se comprueban con respecto a la pieza y sus vecinas teniendo en cuenta el ancho del corte. Un bucle sin espacio se acorta, o se rechaza y el mensaje lo nombra.

**Potencia.** La potencia es un porcentaje del máximo de la fuente: más de 0 y como máximo 100. La página señala una potencia fuera de ese intervalo, y el comando la rechaza.

**Avances.** Indique la potencia y el avance para el material y el espesor de la chapa a partir de los datos de corte de la fuente. Los valores predeterminados son solo un punto de partida.

**Rechazos habituales:** "laser profile: no contour to cut" (perfil láser: no hay ningún contorno que cortar); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (perfil láser: la potencia debe ser mayor que cero y como máximo el cien por ciento del máximo de la fuente (es ...)); "laser profile: the kerf width must be a positive number (it is ...)" (perfil láser: el ancho del corte debe ser un número positivo (es ...)); "laser profile: the sheet's bottom (...) stands above its top (...)" (perfil láser: la cara inferior de la chapa (...) está por encima de su cara superior (...)).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
