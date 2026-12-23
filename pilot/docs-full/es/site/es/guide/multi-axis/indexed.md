+++
title = "Trabajo indexado: 3+1 y 3+2"
description = "Gire la mesa giratoria a un ángulo fijo y después corte con operaciones de mecanizado ordinarias de 3 ejes."
weight = 2
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

El trabajo indexado mantiene quietos los ejes giratorios mientras la herramienta corta. La herramienta o la pieza se mantiene en una sola orientación durante toda la operación de mecanizado, de modo que el corte en sí es un trabajo ordinario de 3 ejes. Úselo para varias caras de una pieza en un solo amarre, para alcanzar una cara en ángulo y para usar herramientas más cortas en elementos profundos.

CamCraft tiene un único elemento de la interfaz para ambos tipos: el grupo **Tilted plane (3+2)** de una operación de mecanizado plana. No es un modo de máquina aparte.

## Cómo configurarlo

1. Monte un archivo de máquina con la mesa giratoria que necesite (consulte la [lista de archivos incluidos](@/guide/multi-axis/_index.md)).
2. Añada una operación de mecanizado plana. Las siguientes admiten la inclinación: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer y Circular. El taladrado, las operaciones de mecanizado 3D y multieje, el torneado, Trochoidal Slot, Probe y Plasma no la tienen.
3. En sus propiedades, marque **Tilted plane (3+2)**. Defina **Tool axis A** y **Tool axis B** (grados) y el **Plane origin** X, Y y Z (el punto en el que se ancla el plano de corte, en mm del mundo). A está limitado a -90..90 y B a -180..180 al crear el comando; cualquier otro valor se rechaza. C queda a cargo de la máquina.
4. Todos los movimientos de la operación de mecanizado mantienen esa única orientación. Las selecciones, los desfases y los límites de la operación de mecanizado se leen en el plano inclinado, con las X e Y propias del plano.

Cada operación de mecanizado tiene su propia inclinación, por lo que un mismo amarre puede contener varias posiciones del cabezal divisor: defina una inclinación distinta en cada operación de mecanizado. Cambiar la inclinación es una edición de parámetro ordinaria que se puede deshacer.

**3+1** es una inclinación con A definido y B a cero en una máquina con una sola mesa A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** define tanto A como B en una máquina con dos ejes giratorios (`tilthead.mch`).

## El decalaje de origen en cada posición del cabezal divisor

En una máquina con mesa giratoria, el decalaje de origen se sitúa en el sistema del amarre, y el postprocesado indexado gira la mesa alrededor de la línea central de la mesa giratoria. `tormach.cps` y `haas.cps` escriben su trayectoria de la herramienta, que es inclinada, en el sistema indexado, por lo que Y0 y Z0 del decalaje de origen deben estar en la línea central de A; cada uno lo indica en una nota en la primera posición del cabezal divisor. La comprobación del giro del cabezal divisor parte de la misma suposición: el origen del sistema de coordenadas de pieza está sobre la línea de la mesa giratoria. Un amarre cuyo origen del sistema de coordenadas de pieza está en otro lugar (un primer lado con su punto cero de pieza en la parte superior de la pieza en bruto) indica la distancia entre ese origen y el pivote, y la comprobación mide desde allí ([Giro del cabezal divisor](@/guide/multi-axis/checks.md#index-swing)).

La forma en que se postprocesa una indexación depende del postprocesado:

- `tormach.cps` escribe A por separado, sin otros ejes en el mismo movimiento, como `G0 A..` después de retirar la herramienta hasta la Z segura de la máquina, al principio de una sección. En una cara indexada no escribe ninguna palabra A en un movimiento de corte. Rechaza una inclinación B o C, una A que supere el recorrido indicado, un arco con inclinación (una trayectoria de la herramienta inclinada se compone de cuerdas), un movimiento que gire A y no sea un `G0` / `G1` recto, y una inclinación en una máquina sin eje A alrededor de X. Un eje A que gira dentro de una operación de mecanizado se escribe en `G93` (consulte [4 ejes continuos](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` escribe A del mismo modo, como `G53 G0 Z` hasta la Z segura de la máquina y después `G0 A..` solo, al principio de una sección, con `M11` antes y `M10` después cuando la opción **Use rotary brake codes** está activada. Devuelve A a 0 al final del programa. Rechaza una inclinación B o C, una A que supere el recorrido indicado, un arco, un ciclo fijo o un movimiento del palpador que se ejecute con una A indexada o que haga girar A, un eje A que gira dentro de una operación de mecanizado en una máquina que no indica ninguna velocidad de A, y una inclinación en una máquina sin eje A alrededor de X. Un eje A que gira dentro de una operación de mecanizado se escribe en `G93` (consulte [4 ejes continuos](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` y `doosan-dnm.cps`, cuando `machine.rtcp` es verdadero, activan `G43.4` y escriben los ángulos (consulte [Máquinas, cinemática y TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` admite el trabajo indexado AC de mesa-mesa con datos de pivote medidos. Rechaza el movimiento simultáneo de la mesa giratoria. Utilice el muñón basculante de ejemplo solo después de sustituir sus cotas inventadas por valores medidos.
- Los demás módulos de postprocesado rechazan la inclinación.

## Un DXF en un amarre 3+2

Cuando un segundo amarre toma la pieza en bruto del modelo y la gira con una alineación de la pieza (por ejemplo, A -90), la antigua cara superior de la pieza en bruto queda de lado. `import_dxf` en ese amarre coloca el perfil sobre el propio plano superior del amarre: la altura es la Z más alta de la pieza en bruto girada en el sistema de coordenadas del amarre, que es la parte superior de la pieza en bruto que muestra `get_job`. El plano debe quedar horizontal en el sistema de coordenadas del amarre, por lo que el giro es solo alrededor de Z. El origen XY y el giro alrededor de Z son los de la pieza en bruto antes de la alineación, por lo que la alineación no desplaza el perfil. Una pieza en bruto del modelo que está inclinada sin una alineación que explique la inclinación, y una pieza en bruto sin una parte superior finita, se rechazan con un mensaje que las nombra. `import_svg`, `insert_text` y `insert_outline_text` indican el mismo motivo cuando la pieza en bruto no tiene una parte superior plana. Una pieza en bruto sin inclinar y cada amarre normal de 3 ejes conservan su colocación.

## Qué se comprueba

- La comprobación de máquina en el postprocesado: una inclinación en una máquina que no indica ningún eje giratorio basculante, un ángulo fuera del recorrido de un eje giratorio y una orientación que el único eje giratorio de la máquina no puede alcanzar se señalan cada uno por su nombre y bloquean el postprocesado.
- La compensación del radio de la fresa en el control numérico no funciona en un contorneado 2D inclinado: elija **In computer**.
- El mango de la herramienta y el portaherramientas frente a la pieza y los utillajes a lo largo de los movimientos inclinados.
- El giro de indexado: consulte [Comprobaciones](@/guide/multi-axis/checks.md).

![Ejemplo no seguro de CamCraft de planeado indexado con avisos de sobrecorte sobre una pieza de trabajo rectangular](../../../images/guide/op-indexed-3plus2.png)

**Ejemplo no seguro. No lo postprocese ni lo mecanice.** La captura de pantalla muestra una trayectoria de la herramienta anterior para `Indexed Face1` en `examples/guide-multiaxis.camproj`. Muestra **30 avisos de sobrecorte** donde la fresa penetra en la superficie de acabado protegida y **1 aviso de primer desplazamiento rápido demasiado bajo**. Después de un cambio de herramienta, el primer desplazamiento rápido puede atravesar cualquier parte de la pieza en bruto. En la captura de pantalla, la esquina más alta está a 11.114 mm del origen del plano a lo largo del eje de la herramienta inclinado y la altura de la distancia de seguridad es de solo 10 mm a lo largo de ese eje.

La operación de mecanizado guardada fija ahora la altura de la distancia de seguridad en 34 mm y Top Z en 30 mm, con una profundidad de pasada de 1.5 mm. En la referencia de alturas de la operación de mecanizado, la esquina más alta de la pieza en bruto está a 31.114 mm. El primer corte elimina como máximo 1.114 mm de la pieza en bruto, y la altura de la distancia de seguridad está por encima de esa esquina. La trayectoria de la herramienta regenerada sigue teniendo **51 avisos de sobrecorte** donde cruza la superficie de acabado protegida. El postprocesado rechaza el proyecto mientras permanezcan estos avisos.

Para un amarre de mecanizado, fije la altura de la distancia de seguridad por encima de la pieza en bruto y de todos los utillajes. Alinee el plano inclinado y su origen con la cara prevista y, a continuación, corrija la profundidad de corte y el límite de corte para que la fresa no toque el modelo acabado protegido. Regenere la trayectoria de la herramienta y verifique que no haya avisos de sobrecorte ni de colisión antes de postprocesar o mecanizar. Un programa con orientación que la simulación de la pieza en bruto notifica como "not judged" (no evaluado) no ha superado una comprobación de seguridad. Consulte [Comprobaciones](@/guide/multi-axis/checks.md).

## Receta: un bloque de tres caras, 3+1

En una máquina con una mesa A (por ejemplo, el archivo Tormach microARC 4).

1. Fije con bridas el bloque sobre la mesa giratoria y coloque el decalaje de origen en su línea central.
2. Op 1: cajera 2D o planeado en la parte superior, sin inclinación (A0).
3. Op 2: cópiela, marque **Tilted plane (3+2)**, A = 90, B = 0, y fije el origen del plano en el punto situado en esa cara.
4. Op 3: lo mismo con A = -90.
5. Ejecute cada operación de mecanizado y después el postprocesado.

En una mesa de un solo eje A, este ajuste de plano inclinado de CamCraft alcanza ángulos A de -90 a 90 grados. Para llegar a la cara opuesta, utilice un segundo amarre con la alineación de la pieza **Flip over X**. En ese amarre alineado, utilice operaciones de mecanizado planas sin plano inclinado; se rechaza la combinación de la alineación del amarre con un plano inclinado.

## Receta: un agujero en ángulo, 3+2

La operación de mecanizado de taladrado de CamCraft no admite inclinación, por lo que un agujero no vertical se corta como un círculo: en una máquina con cabezal basculante, añada una operación de mecanizado **Circular** (una cajera circular alrededor de un centro y un radio indicados), marque **Tilted plane (3+2)**, ajuste A y B de modo que el eje de la herramienta siga la dirección del agujero, fije el origen del plano en el punto de entrada del agujero y ajuste la profundidad. No está implementado un ciclo de taladrado en ángulo.

## No implementado

- Ciclos de taladrado inclinados.
- Evaluar un programa inclinado en la simulación de la pieza en bruto: un programa con orientación se notifica por su nombre como "not judged" (no evaluado), en lugar de evaluarse como si la herramienta estuviera vertical. Las comprobaciones de alcance y de mango anteriores se siguen ejecutando.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
