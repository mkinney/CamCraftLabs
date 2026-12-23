+++
title = "Máquinas, cinemática y TCP"
description = "Máquinas mesa-mesa, cabezal-cabezal y de cabezal basculante, qué límites del recorrido de los ejes se aplican y qué hace cada postprocesado con los movimientos inclinados."
weight = 1
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Qué indica a CamCraft un archivo de máquina

El árbol `parts` del archivo de máquina indica cada eje en el orden en que se mueve. Un elemento giratorio tiene una dirección `axis` (la recta alrededor de la cual gira), un `travel` en grados y los elementos situados por debajo de él. De ello se derivan tres cosas:

- **¿Inclina la máquina la herramienta?** CamCraft responde a esto de forma geométrica. Una máquina puede inclinar si algún eje giratorio indica una dirección que no es la columna Z. Una mesa C (eje a lo largo de Z) no inclina nada. Se considera que un eje giratorio sin dirección indicada no inclina nada: la capacidad se declara, nunca se presupone.
- **¿El eje giratorio gira la pieza o la herramienta?** Un eje giratorio que tiene el cabezal por debajo en el árbol gira la herramienta; uno que no lo tiene gira la pieza. La [comprobación del giro de indexado](@/guide/multi-axis/checks.md) se aplica solo a los ejes giratorios que giran la pieza.
- **¿Qué límites del recorrido se aplican?** El recorrido de cada eje giratorio se evalúa en cada movimiento, y los ejes lineales se evalúan según sus propias carreras.

## Máquinas de mesa, de cabezal y de cabezal basculante

- **Mesa-mesa o solo mesa (un muñón basculante o una mesa de 4.º eje).** La mesa giratoria gira la pieza. Los archivos incluidos `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` y `haas-vf2-hrt210.mch` tienen cada uno una mesa A alrededor de X. El muñón basculante de ejemplo `ac-trunnion-mach4.mch` tiene un eje A alrededor de X que lleva un plato C; sus valores numéricos son inventados. La pieza va sobre la mesa giratoria, por lo que el decalaje de origen debe estar en la línea central de la mesa giratoria (consulte [Trabajo indexado](@/guide/multi-axis/indexed.md)).
- **Cabezal-cabezal o cabezal basculante.** Los ejes giratorios llevan el husillo, por lo que la pieza permanece inmóvil. `tilthead.mch` es así: A alrededor de X, después B alrededor de Y y después el cabezal, cada uno limitado a -120..120 grados.
- **Torneado-fresado (herramienta motorizada).** `millturn.mch` tiene un eje C alrededor de Z. Es un eje giratorio del husillo para trabajo con herramienta motorizada y trabajo giratorio, no una inclinación.

Por qué es importante:

- **Alcance.** La comprobación de máquina evalúa los ángulos resueltos de los ejes giratorios frente a sus recorridos y los movimientos lineales frente a sus carreras.
- **Qué límites del recorrido se aplican.** Una máquina cuyo único eje giratorio gira alrededor de X se evalúa a partir del eje de la herramienta: una orientación indicada como A0 B180 se interpreta como su A180. Para una cadena admitida de A alrededor de X y B alrededor de Y, CamCraft resuelve los ángulos de las articulaciones en el orden que indica el archivo de máquina. El postprocesado, la comprobación del recorrido y la reproducción utilizan esa misma solución.
- **Singularidades y cambios de rama.** El solucionador A/B admitido conserva el estado anterior de las articulaciones y rechaza un movimiento de corte que requiera un cambio de rama. Esto no es un modelo de la dinámica de los ejes giratorios de cada control numérico. Pruebe el programa en la simulación del control numérico y compruebe los límites del recorrido reales de la máquina.

## TCP, RTCP y sin TCP

TCP (también llamado RTCP o TCPM) es el modo del control numérico en el que el punto programado es la punta de la herramienta, y el control numérico mueve los ejes lineales para mantener la punta en la trayectoria de la herramienta mientras giran los ejes giratorios. Sin él, el programa tiene que contener los movimientos lineales de compensación. `tormach.cps` y `haas.cps` los calculan para una mesa A alrededor de X. `mach4.cps` admite el trabajo indexado AC con muñón basculante; rechaza el movimiento giratorio simultáneo.

El postprocesado lee `machine.rtcp` del archivo de máquina (es verdadero cuando un eje giratorio declara una dirección distinta de Z) y hace lo siguiente:

| Postprocesado | Movimientos inclinados |
|---|---|
| `fanuc.cps` | Con `machine.rtcp` verdadero, activa `G43.4 H<tool>` una vez por herramienta y escribe las palabras de los ejes giratorios, de forma modal. Rechaza (advertencia contabilizada, postprocesado bloqueado) una inclinación en una máquina sin eje giratorio basculante, una letra para la que la máquina no declara ningún eje giratorio, una inclinación dentro de un grupo de ciclo fijo y un único eje giratorio declarado según -X. |
| `doosan-dnm.cps` | La misma ruta `G43.4` cuando `machine.rtcp` es verdadero. Cuando es falso, una ruta sin TCP solo mueve una mesa A como cabezal divisor: necesita que la máquina o las opciones del postprocesado declaren códigos de bloqueo y desbloqueo de la mesa giratoria, y rechaza palabras B o C. |
| `tormach.cps` | Sin TCP. Una mesa A alrededor de X se posiciona como cabezal divisor entre operaciones de mecanizado; un eje A que gira dentro de una operación de mecanizado se escribe en `G93` con los movimientos X Y Z que calcula el postprocesado. Consulte [Trabajo con cabezal divisor](@/guide/multi-axis/indexed.md) y [4 ejes continuo](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Sin TCP. Una mesa A alrededor de X se posiciona como cabezal divisor entre operaciones de mecanizado; un eje A que gira dentro de una operación de mecanizado se escribe en `G93` con los movimientos X Y Z que calcula el postprocesado; cualquier otra inclinación se rechaza. Consulte [Trabajo con cabezal divisor](@/guide/multi-axis/indexed.md) y [4 ejes continuo](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Sin TCP. Posiciona de forma indexada una cuna AC mesa-mesa con datos de pivote medidos. Rechaza el movimiento simultáneo de los ejes giratorios. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Rechazan todos los movimientos inclinados: estos postprocesados no tienen salida RTCP. |
| `carvera.cps` | Rechaza todos los movimientos inclinados: el postprocesado es de 3 ejes. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocesados de torno; `fanuc-lathe.cps` gestiona los tramos de herramienta motorizada con eje C y rechaza las palabras A/B. |

Una inclinación rechazada es una advertencia contabilizada que bloquea el postprocesado, de modo que no puede colarse en un archivo sin que se note.

### Cuando su control numérico no tiene TCP

Use un postprocesado que admita la configuración real de la máquina. Sin TCP, `tormach.cps` y `haas.cps` admiten trabajo continuo con A alrededor de X, mientras que `mach4.cps` solo admite trabajo AC indexado. No extienda esos modos a otra disposición de ejes giratorios.

En la ruta sin TCP de `doosan-dnm.cps`, el primer posicionamiento del cabezal divisor es explícito incluso cuando es A0, también después de un cambio de herramienta. El postprocesado necesita que estén declarados los códigos de bloqueo y desbloqueo de la mesa giratoria. Compruebe los requisitos del postprocesado seleccionado antes de usar su salida.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
