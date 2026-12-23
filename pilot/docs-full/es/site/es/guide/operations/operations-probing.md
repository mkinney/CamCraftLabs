+++
title = "Palpado"
description = "La operación de mecanizado de palpador: qué encuentra, sus ajustes y valores predeterminados, qué escribe en el programa y las protecciones en torno al estilete."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de **Probe**, en el grupo **Drilling** de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md). Para las pestañas en sí y lo que selecciona un clic, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (pulgadas en un documento en pulgadas) y los avances en mm/min (in/min).

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

## Palpador

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vista de un palpador que se acerca a una superficie, mide y retrocede.](../../../operation-paths.svg#Probe)

**Para:** medir la pieza en la máquina con un palpador de contacto en el husillo y, a continuación, fijar un corrector de trabajo a partir de lo que encuentra o comprobar la pieza con respecto al modelo. No corta nada ni quita material de la pieza en bruto.

**La herramienta.** Un palpador de contacto; cualquier otra cosa se rechaza: "a probe operation mounts a touch probe, not a ..." (una operación de mecanizado de palpador monta un palpador de contacto, no otra herramienta). El diámetro de la bola del estilete es el diámetro de la herramienta.

**Selecciones.** Un elemento en la pestaña Geometry inicia la operación de mecanizado; la selección escribe el modo, las direcciones y el contacto esperado, y un solo deshacer lo revierte:

- una cara plana: un toque **Face** contra su normal exterior;
- una arista recta: un toque **Edge** en la cara lateral situada debajo de ella;
- una esquina: un **Outside corner**, un toque en X y un toque en Y;
- una pared o un borde vertical redondo: un **Bore centre** o un **Boss centre**.

Lo que el palpador no puede tocar de forma fiable se rechaza: "the picked face is not planar - a face touch needs a flat face" (la cara seleccionada no es plana; un toque de cara necesita una cara plana); "the picked face looks down - the stylus only descends in Z; probe it from a side" (la cara seleccionada mira hacia abajo; el estilete solo desciende en Z; pálpela desde un lado); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (la cara seleccionada está desviada de X, Y y Z; un palpador toca a lo largo de un eje); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (la pared seleccionada no es vertical, sino un cono, un empalme o una pared inclinada; el centro de un mandrinado o de un saliente se encuentra en una pared vertical redonda).

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Buscar | Cara (Arista, Esquina exterior, Centro de mandrinado, Centro de saliente, Saliente rectangular / nervio, Cajera rectangular / ranura) |
| Geometría | Tocar hacia | -Z (en una esquina: direcciones de toque en X e Y, +Y para Y) |
| Geometría | Radio (mandrinado / saliente) | 10 |
| Geometría | Longitud en X / Anchura en Y (rectángulo) | 0 / 0 (0 omite ese eje) |
| Geometría | Contacto esperado X / Y / Z | 0, 0, 0 (la selección lo define) |
| Alturas | Distancia de seguridad (plano seguro) | 25 por encima de la cara superior de la pieza en bruto |
| Pasadas | Distancia de seguridad de aproximación | 5 |
| Pasadas | Distancia de palpador | 1 |
| Pasadas | Retroceso | 1 |
| Pasadas | Profundidad bajo la arista / Retranqueo de esquina | 3 / 5 |
| Avances | Avance de búsqueda / Avance de medición | 300 / 30 |
| Máquina | Resultado | Fijar G54 (Informar y parar, Fijar de G54 a G59) |
| Máquina | Tolerancia | 0.5 |

Cada toque consta de una búsqueda rápida, un retroceso y un nuevo palpado lento de medición; un centro es la media de los toques en paredes opuestas. Un **saliente rectangular** (o un nervio) se toca desde fuera hacia dentro, con dos toques a lo largo de X y dos a lo largo de Y; en una **cajera rectangular** (o una ranura) se entra por su centro y se toca hacia fuera. Una medida de 0 omite su eje, de modo que un nervio o una ranura se palpan en un solo eje. Un rectángulo también da el error de medida en cada eje palpado: la distancia entre los dos disparos menos la distancia nominal (la bola del estilete se anula). Un valor positivo indica un elemento más grande. El error de medida solo se informa; **Tolerance** se aplica al centro. La **Probe distance** es un límite de búsqueda más allá del contacto esperado, no un destino: el palpador se detiene donde toca y genera una alarma si para entonces nada lo ha disparado.

**Qué escribe.** El postprocesado escribe cada toque como un movimiento de palpado (skip), el retroceso como un movimiento incremental desde dondequiera que se haya disparado el estilete, y los movimientos entre toques como movimientos protegidos que se detienen ante un contacto inesperado. Después, el resultado: con **Set G54..G59**, la posición encontrada se escribe en ese corrector de trabajo; con **Report and stop** no se fija nada. En ambos casos, una posición encontrada que se aleje del modelo más de **Tolerance** detiene el programa con un mensaje, y un toque que no encuentra nada genera una alarma.

**Los valores que informa un programa Tormach (PathPilot).** Todos los valores están en la unidad del programa (pulgadas en un programa G20, mm en un programa G21). Cada valor tiene en la pantalla de estado una línea `DEBUG` que nombra la unidad; el programa no se detiene por ella.

| Parámetro | Buscar | Valor |
|---|---|---|
| `#190`, `#191` | todos los modos | la desviación de cada eje encontrado, en el orden X, Y, Z: la posición encontrada menos la posición prevista. Un mandrinado o un saliente da el error del centro en X (`#190`) y en Y (`#191`) |
| `#192` | Centro de mandrinado, centro de saliente, un rectángulo palpado en X y en Y | el error de diámetro (o de medida) en X: el diámetro medido entre los toques en X menos el doble de **Radius** o, en un rectángulo, la longitud medida menos **Length in X** |
| `#193` | Centro de mandrinado, centro de saliente, un rectángulo palpado en X y en Y | el error de diámetro (o de medida) en Y, lo mismo entre los toques en Y |

Un error de diámetro positivo es un mandrinado o un saliente más grande que su medida nominal. El diámetro es la distancia entre los dos disparos opuestos más el diámetro de la bola del estilete (mandrinado) o menos dicho diámetro (saliente). El diámetro de la bola es el diámetro de la herramienta palpador. El error de diámetro solo se notifica: no se le aplica ninguna tolerancia y nunca cambia un decalaje de origen. El error de medida de un rectángulo es el mismo valor entre sus dos toques opuestos, y su línea `DEBUG` también indica `DIA ERROR`. Un rectángulo palpado en un solo eje (un alma o una ranura) tiene un solo eje encontrado: su desviación es `#190` y su error de medida es `#191`.

Los postprocesados de Fanuc, Haas, Sinumerik, Mazak, Doosan DNM y Tormach escriben el palpado. Los postprocesados de Heidenhain y Carvera rechazan el palpado. Un script de postprocesado que no puede escribir un movimiento de palpado se rechaza con un mensaje que lo nombra ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (palpado: este script de postprocesado no define onProbeMove; no puede escribir un movimiento de palpado (skip), así que la operación de mecanizado de palpado se rechaza)). El postprocesado de Tormach notifica los errores de medida de un mandrinado, un saliente y un rectángulo. Los demás postprocesados solo fijan o comprueban el centro.

**Las protecciones.**

- Cada movimiento del estilete se evalúa frente al modelo: una bola que, en cualquier punto antes o después del contacto previsto, se acerque a la pieza a una distancia menor que su radio es un estilete forzado a atravesar el material; se señala como una penetración indebida en la pieza (gouge) y el postprocesado queda retenido. Si el cuerpo del palpador está modelado, también se evalúa por encima del estilete.
- Una distancia de palpado superior a 2 mm se señala ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (distancia de palpado en un movimiento: la búsqueda puede avanzar esa distancia más allá del contacto previsto, más de lo que se considera seguro como sobrerrecorrido de un estilete (el postprocesado no queda retenido))).

**Rechazos habituales:** "the back-off must not exceed the approach clearance" (el retroceso no debe superar la distancia de seguridad de aproximación); "probe feeds must be positive and the measuring feed no faster than the seek" (los avances de palpado deben ser positivos y el avance de medición no debe ser más rápido que el de búsqueda); "an edge is probed along X or Y, not Z" (una arista se palpa a lo largo de X o de Y, no de Z); "a corner takes one X touch and one Y touch" (una esquina requiere un toque en X y un toque en Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (en un mandrinado de ese radio no caben la bola del estilete y su retroceso); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (un saliente o una cajera rectangular necesita una medida en X o en Y (cero omite un eje)); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (en una cajera de ese ancho en X no caben la bola del estilete y su retroceso); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (el plano de seguridad en Z no libra el elemento palpado con un margen igual a la bola del estilete más la aproximación); "the probe tolerance must be positive" (la tolerancia de palpado debe ser positiva); "the work offset to set must be one of G54..G59" (el decalaje de origen que se va a fijar debe ser uno de los admitidos).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
