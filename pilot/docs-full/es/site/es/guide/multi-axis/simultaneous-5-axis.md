+++
title = "5 ejes simultáneos"
description = "Swarf, flujo, contorneado y desbaste con el eje de la herramienta en movimiento: adelanto, inclinación lateral y límite de inclinación."
weight = 4
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

En el mecanizado simultáneo de 5 ejes, el **eje de la herramienta se mueve respecto a la pieza** mientras los ejes lineales lo acompañan. La máquina puede girar el cabezal, la pieza o ambos. CamCraft tiene ocho operaciones de mecanizado para ello: Contorneado de 5 ejes, Paralelo de 5 ejes, Flujo de 5 ejes, Swarf, Swarf avanzado, Desbaste multieje, Contorneado multieje y Desbarbado multieje, todas en el grupo **Multi-axis**. Los ajustes, valores predeterminados, adelanto, inclinación lateral, inclinación máxima, evitación del mango y rechazos de cada operación de mecanizado están en la referencia [Operaciones de mecanizado multieje](@/guide/multi-axis/operations-multiaxis.md). Esta página trata lo que esa referencia no incluye: lo que deben ofrecer la máquina y el postprocesado, las comprobaciones y una receta.

## Qué se necesita

- Una máquina que se incline en dos direcciones: `tilthead.mch` es el único archivo incluido con dos ejes giratorios basculantes. La cuna basculante de ejemplo `ac-trunnion-mach4.mch` se inclina con A y gira la pieza con C, pero su postprocesado `mach4.cps` rechaza un movimiento simultáneo. Los archivos Doosan y microARC 4 tienen una sola mesa A, que puede alcanzar orientaciones únicamente si están en el plano transversal a A; la comprobación de máquina rechaza una orientación que no puede alcanzar.
- Un postprocesado que escriba TCP: `fanuc.cps` o `doosan-dnm.cps`. Todos los demás postprocesados incluidos carecen de este modo simultáneo de 5 ejes. Los postprocesados de Tormach y Haas admiten el mecanizado continuo con A alrededor de X, que es un modo distinto. El postprocesado Mach4 solo admite trabajo AC indexado. El postprocesado Haas también escribe una sección simultánea en una cuna basculante A B sin TCP: calcula por sí mismo las posiciones de las articulaciones y las escribe en tiempo inverso G93 (consulte [Postprocesado](@/guide/check-and-post/posting.md)).

## Checks

Consulte [Comprobaciones](@/guide/multi-axis/checks.md). En resumen: la comprobación de máquina evalúa los movimientos orientados frente al recorrido de los ejes giratorios, las reglas de alcance con herramienta inclinada evalúan el mango y el portaherramientas frente a la pieza y los utillajes, y la simulación de la pieza en bruto no evalúa programas con orientación de la herramienta.

## Receta: acabado de una pared reglada con Swarf

1. Monte `tilthead.mch` con `fanuc.cps` o `doosan-dnm.cps`.
2. Importe una pieza con una pared reglada (una pared lateral de álabe o cónica).
3. Añada **Swarf** con una herramienta de tipo fresa esférica. Deje el adelanto y la inclinación lateral en cero, ajuste Max tilt a 90 y deje **Stepover** vacío para que lo determine la altura de cresta (Cusp height).
4. Ejecútelo. Si el modelo tiene doble curvatura, el mensaje de rechazo lo indica; use **5-Axis Parallel** en su lugar.
5. Ejecute el postprocesado y, a continuación, lea la comprobación de máquina y las advertencias antes de cortar.

## No implementado

- Evitación general de singularidades para configuraciones de máquina arbitrarias. El solucionador de articulaciones A/B admitido conserva su estado anterior y rechaza los cambios de rama durante el corte, pero no modela la dinámica de los ejes giratorios de cada control numérico.
- Una simulación completa de colisiones del cuerpo de la máquina. Un cuerpo de husillo declarado participa en las comprobaciones de utillajes; eso no demuestra que haya holgura para cada cabezal, mesa, cable u otro componente de la máquina.
- Evaluación de un programa con orientación de la herramienta en la simulación de la pieza en bruto.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
