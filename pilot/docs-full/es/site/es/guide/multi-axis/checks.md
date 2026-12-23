+++
title = "Comprobaciones en el trabajo multieje"
description = "Alcance y recorrido, la tolerancia de inclinación, la colisión de la herramienta y del portaherramientas, el giro de indexado, y qué se rechaza o solo genera una advertencia."
weight = 5
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Todo lo que una comprobación señale como inseguro bloquea el postprocesado. Las comprobaciones siguientes se ejecutan para el trabajo multieje. Cada una indica qué cubre y qué no.

## Comprobación de máquina: alcance y recorrido por eje

Antes del postprocesado de un programa, la comprobación de máquina evalúa los movimientos en caché de cada operación de mecanizado frente al archivo de la máquina montada, con una frase por problema. Para los movimientos inclinados y de ejes giratorios indica:

- el movimiento inclina la herramienta, pero la máquina no declara ningún eje giratorio basculante;
- el movimiento ordena una letra de eje giratorio para la que la máquina no declara ningún eje;
- el ángulo ordenado está fuera del recorrido de ese eje giratorio (muestra el intervalo);
- un único eje giratorio alrededor de X no puede alcanzar la orientación, evaluada mediante el eje de la herramienta;
- un giro C del husillo en una máquina sin eje C, o fuera de su recorrido.

En una máquina que no declara ningún recorrido para un eje, ese recorrido no se comprueba ("the unstated-limit law", la regla del límite no declarado). Compare los números de su archivo de máquina con el manual de la máquina. Si el número de problemas supera el máximo del informe, el resto solo se cuenta.

Un rechazo por recorrido en una máquina AC nombra el movimiento original del programa, para que pueda encontrarlo en la trayectoria de la herramienta.

## Tolerancia de inclinación

Las reglas de alcance consideran vertical una herramienta cuando su inclinación respecto a +Z está dentro de 1e-9 radianes (`UPRIGHT_TILT_RAD`), de modo que un movimiento inclinado solo por el ruido de coma flotante (unos 1e-10 grados, como puede producir un amarre girado) se evalúa como vertical y no provoca una falsa colisión del portaherramientas. Una inclinación real mayor sigue el tratamiento de herramienta inclinada.

## Colisión del mango, del portaherramientas y del utillaje

A lo largo de los movimientos inclinados, el verificador comprueba el mango y el portaherramientas de la herramienta frente a la pieza en bruto sin cortar y la pieza, y las bandas del utillaje frente a la herramienta, en la orientación de cada movimiento. Un impacto se notifica como impacto del mango (una vez por movimiento). En las operaciones de mecanizado de 5 ejes, Shank avoid aparta la orientación de ese impacto dentro del cono Max tilt antes de notificarlo.

Un Rotary Flow en un eje A que está girando ya no recibe un falso rechazo "spindle housing strikes a fixture" (la carcasa del husillo golpea un utillaje) cuando la orientación radial cruza el ecuador de la línea A.

## Reproducción en una mesa giratoria que gira la pieza

En una máquina con una mesa giratoria que gira la pieza (por ejemplo, una mesa A), la reproducción de la simulación dibuja la cinemática real. La pieza, la pieza en bruto y la sujeción de la pieza giran alrededor de la línea declarada del eje de la mesa giratoria. La herramienta permanece vertical. Las versiones anteriores dibujaban la herramienta girada alrededor de su propia punta. Este cambio es solo de visualización: ninguna comprobación lo lee. La pieza en bruto trazada que la reproducción muestra en lugar de la caja simple de la pieza en bruto también gira con la pieza, de modo que la caja, la pieza y la pieza en bruto con el corte trazado quedan en un mismo sistema de referencia, en lugar de que la pieza en bruto se quede donde estaba mientras la pieza gira.

## Reproducción en una máquina con cabezal basculante

En una máquina con cabezal basculante en la que un eje giratorio porta el otro, el postprocesado escribe, y la comprobación de recorrido evalúa, los ángulos de articulación que resuelve la cadena de basculación. La repetición de la simulación lee la misma solución: la banda de los ejes giratorios y los tiempos de los tramos usan los ángulos de articulación, y la lectura de la barra de reproducción indica esos ángulos, no las letras A y B del flujo. Una máquina sin cadena de basculación no cambia. Esto afecta solo a la visualización y a la estimación de tiempo; las palabras postprocesadas no cambian.

<a id="index-swing"></a>

## Giro de indexado

Antes de que una mesa giratoria que gira la pieza (una mesa A o B) haga un giro de indexado, el postprocesado retira la herramienta hasta la Z segura de la máquina. La verificación del postprocesado comprueba entonces que la punta de la herramienta a esa altura libra, con un margen de 5 mm, el radio que barren alrededor de la línea de la mesa giratoria la pieza en bruto, las piezas y la sujeción de la pieza que giran con ella. Si la holgura es insuficiente, se rechaza el postprocesado y el mensaje nombra la causa.

- Necesita el valor `nose_to_axis` de la mesa giratoria (la distancia desde la punta del husillo hasta la línea central en la Z segura) en el archivo de máquina. Un valor no declarado o no válido produce un rechazo, porque la verificación no puede demostrar que el giro se hace sin chocar.
- Mide el barrido desde el pivote del amarre: un punto de la línea de la mesa giratoria (para dos mesas giratorias que giran la pieza, el punto donde se cruzan sus líneas). Un amarre declara dónde está el origen de su sistema de coordenadas de pieza respecto a ese pivote: el origen del sistema de coordenadas de pieza menos el pivote, en mm a lo largo de los ejes del documento. `[0, 0, 0]` declara que el origen está en el pivote.
  - **En la página del amarre.** Haga clic en la fila **Machine** del amarre. Debajo de las filas de la línea de centros de la mesa giratoria, **WCS origin from the rotary pivot** muestra `not stated` hasta que el amarre declare el valor. Marque **This setup states its WCS origin from the rotary pivot**: el valor empieza en X 0, Y 0, Z 0 (el origen sobre el pivote), y la página lo indica. Escriba otra X, Y o Z en los campos, en la unidad del documento. Cada cambio es un paso de deshacer, y al desmarcar la casilla se borra el valor. Un campo rechaza un texto que no sea un número finito, y un valor superior a 100000 mm, e indica el motivo; el valor se queda como estaba.
  - **Por MCP.** `set_setup_wcs_from_pivot` admite `[x, y, z]`, y `null` borra el valor. Se rechazan una coordenada que no sea finita o que supere 100000 mm, y una llamada que no cambie nada. `get_rotary_stack` devuelve el valor como `stated_wcs_from_pivot`.

  La verificación del barrido de la pieza contra la cara de montaje y los utillajes fijos (más abajo) usa el mismo pivote. El postprocesado rechaza un amarre que no declara nada (`rotary pivot not stated`): una medida tomada respecto al origen del sistema de coordenadas de pieza puede resultar demasiado alta o demasiado baja cuando el punto cero de la pieza está en la parte superior de la pieza en bruto o sobre una placa.
- Evalúa una línea de mesa giratoria horizontal (A alrededor de X, B alrededor de Y). Una vertical (C) conserva todas las alturas. Una línea inclinada se rechaza con un mensaje que la nombra.
- No se aplica a un eje giratorio que lleva el cabezal (un cabezal basculante).

La verificación también comprueba el barrido de la pieza contra la cara de montaje de la mesa giratoria y los utillajes fijos. El parámetro `axis_to_table` de la máquina declara la distancia desde la línea de centros de la mesa giratoria hasta su cara de montaje. Una colisión hace que se rechace el postprocesado. Una altura de la cara de montaje no declarada, o elementos fijos de acero que la comprobación del radio no puede evaluar, dan un resultado "not judged" (no evaluado) que los nombra. Compruebe usted esas holguras; "not judged" no significa que la seguridad esté aprobada.

## Rechazado o solo advertido

| Condición | Resultado |
|---|---|
| Inclinación en una máquina sin ningún eje giratorio basculante | Rechazado por la verificación de la máquina y el postprocesado |
| Ángulo de la mesa giratoria fuera del recorrido de la máquina | Rechazado |
| Inclinación fuera de los modos indexados o simultáneos que admite el postprocesado seleccionado | Rechazado por el postprocesado; una advertencia contabilizada bloquea el postprocesado |
| Holgura demasiado pequeña en el giro de indexado, o `nose_to_axis` sin declarar | Rechazado con un mensaje que lo nombra |
| Mango o portaherramientas dentro de la pieza o de la pieza en bruto | Advertencia que bloquea el postprocesado |
| Simulación de la pieza en bruto de un programa con orientaciones | "Not judged" (no evaluado), con un mensaje que lo nombra: el motor de columnas no puede evaluar una herramienta inclinada, por lo que no se afirma que haya superado la comprobación |
| Barrido de la pieza contra una cara de montaje declarada o un utillaje fijo que la verificación puede evaluar | Una colisión hace que se rechace el postprocesado; una geometría desconocida da "not judged" (no evaluado) |
| Cuerpo del husillo declarado frente a la geometría del utillaje | Una colisión detectada bloquea el postprocesado |
| Husillo o cuerpo completo de la máquina frente a la pieza y la pieza en bruto | No lo comprueba la verificación entre husillo y utillaje |

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
