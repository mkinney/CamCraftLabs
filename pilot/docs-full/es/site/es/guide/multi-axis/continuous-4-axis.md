+++
title = "4 ejes continuos: operaciones de mecanizado con mesa giratoria"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow y Rotary Guided: trabajos de acabado y desbaste en una mesa giratoria."
weight = 3
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

En el trabajo de 4 ejes continuos, la mesa giratoria gira mientras la herramienta está en corte. En CamCraft esto incluye cinco operaciones de mecanizado **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow y Rotary Guided. Las tres primeras mecanizan una forma de revolución, como un árbol o una preforma de leva. Rotary Flow mecaniza la franja entre las cadenas guía seleccionadas; Rotary Guided ejecuta pasadas a lo largo de la pieza, dirigidas por las cadenas guía seleccionadas. Sus ajustes, valores predeterminados y rechazos están en la referencia [Operaciones de mecanizado multieje](@/guide/multi-axis/operations-multiaxis.md); esta página trata lo que la referencia no cubre: cómo se relaciona el eje con la máquina, el avance, los postprocesados y un ejemplo resuelto paso a paso.

## Cómo se determina el eje

En la pestaña Passes, **Rotation axis** declara la dirección del eje de la operación de mecanizado. Sin un eje de operación, CamCraft usa la línea de la mesa giratoria de la máquina montada, que pasa por el decalaje de origen. Si no se declara ninguno de los dos, obtiene el eje por ajuste a partir de la retícula. El modelo debe concordar con el eje resultante. Una discrepancia se rechaza con un mensaje que la nombra.

Coloque el decalaje de origen sobre la línea de centros de la mesa giratoria. En una mesa A alrededor de X, el eje va a lo largo de X. La letra postprocesada procede de la máquina montada: A en la Doosan DNM, microARC 4 o HRT210, y C en `millturn.mch`. La verificación de la máquina durante el postprocesado sigue evaluando el alcance y el recorrido.

## Avance en un movimiento de la mesa giratoria

`tormach.cps` usa el avance de tiempo inverso (`G93`) para los movimientos simultáneos de A alrededor de X. Su tiempo es el mayor de dos: el tiempo que tarda la herramienta en recorrer la trayectoria postprocesada al avance de la operación de mecanizado, y el tiempo que tarda A en girar a la velocidad que declara el archivo de máquina. Un movimiento que solo gira A se queda en `G94` con F en grados por minuto. `G94` se restablece antes de cada movimiento que no sea un avance `G93` y al final de la sección. El archivo de máquina debe declarar la velocidad de A (`max_normal_speed`), o el postprocesado lo rechaza. [Su primer programa de 4 ejes continuos](@/guide/getting-started/first-continuous-4axis-part.md) explica un programa de este tipo línea por línea.

`haas.cps` usa la misma ley de tiempos para un eje A alrededor de X, con tres diferencias que proceden de los manuales de Haas. Un movimiento que solo gira A es también un movimiento `G93`: en `G94` el control numérico convierte F en una velocidad de A mediante Setting 34 (el diámetro de la pieza), que el postprocesado no puede ver. Un movimiento rápido que gira A es un `G93 G1` al avance lineal más rápido declarado de la máquina, no un `G0`: en avance rápido, los ejes Haas llegan en momentos distintos. La palabra F es como máximo 45000, la mayor F en `G93` que permite el manual de Haas NGC. Con la opción **Use rotary brake codes**, M11 va antes del primer movimiento `G93` y M10 después del `G94`.

Los demás postprocesados incluidos escriben una palabra F simple, sin conversión a tiempo inverso ni a grados por minuto, en un movimiento de giro. Cuando el archivo de máquina declara la velocidad de una mesa giratoria, la verificación de la máquina evalúa el movimiento con respecto a ella, y `fanuc-lathe.cps` rechaza un movimiento rápido del eje C cuando la máquina no declara ninguna velocidad de C. Con esos postprocesados, un control numérico que exija avance de tiempo inverso para los movimientos simultáneos no puede usar el programa postprocesado tal como está.

## Postprocesados para movimientos continuos de la mesa giratoria

Los postprocesados con salida TCP escriben una mesa giratoria que cambia durante el corte: `fanuc.cps` y `doosan-dnm.cps`. `tormach.cps` escribe un eje A alrededor de X que cambia dentro de una operación de mecanizado sin TCP: transforma él mismo cada punto al sistema de la mesa, sigue contando A más allá de 360 (PathPilot no reinicia la cuenta de A) y escribe los movimientos que giran A en tiempo inverso (`G93`), limitados por el avance y por la velocidad de A declarada de la máquina. `haas.cps` también postprocesa movimientos continuos de A alrededor de X sin TCP, con las reglas de avance anteriores. Los postprocesados que no admiten ese modo lo rechazan. Consulte [Máquinas, cinemática y TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Las operaciones de mecanizado con mesa giratoria ejecutan una verificación de campo radial: la banda de la fresa contra la piel ajustada, la pieza en bruto y la pieza, en busca de sobrecortes. Cuando una retícula se importa más basta de lo prometido, su exceso se descuenta de las creces, y si el exceso es mayor que eso, la operación de mecanizado se rechaza. La pieza en bruto es el sólido de pieza en bruto del amarre.

## Caras de los extremos y el plato de garras

Rotary Parallel hace el acabado de todo el modelo, y eso incluye las caras de sus dos extremos, hasta el eje. Una barra en una mesa giratoria se sujeta por un extremo. Si el modelo termina donde la barra continúa dentro del plato de garras, una pasada en la cara de ese extremo es un corte pasante a través de la barra. Por eso Rotary Parallel lee la pieza en bruto. Cuando la pieza en bruto continúa más allá de un extremo del modelo en más de un diámetro de herramienta, el centro de la punta esférica no pasa de ese extremo: la cara del extremo se deja, y una nota en la operación de mecanizado nombra el extremo. Cuando la pieza en bruto termina con el modelo, o continúa en un diámetro de herramienta o menos, la cara del extremo se corta hasta el eje. Haga la pieza en bruto tan larga como la barra real, para que CamCraft vea el material que hay, y pruebe el programa con un corte en vacío. Ningún ajuste cambia esta regla.

Rotary Offset necesita dos vueltas de la mesa giratoria por cada nivel de corte. El archivo de microARC 4 incluido no declara ningún límite de recorrido de A y permite cuentas continuas de A. El antiguo rechazo por recorrido -360..360 ya no se aplica. Un archivo de máquina personalizado puede declarar el recorrido de A; el postprocesado rechaza una cuenta que supere ese límite. Esto no verifica los ajustes del control numérico, los cables ni los utillajes de una máquina real.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Una mesa giratoria en el lado derecho de la mesa

Los tutoriales ([indexado](@/guide/getting-started/first-4axis-part.md) y [continuo](@/guide/getting-started/first-continuous-4axis-part.md)) colocan el plato de garras en el extremo -X: X0 está en la cara del extremo libre de la barra y la barra se extiende hacia -X. Un microARC 4 también puede ir en el lado derecho de la mesa. Entonces el plato de garras está en el extremo +X y la barra se extiende hacia +X desde X0. Lo que cambia:

1. **Archivo de máquina.** El signo del vector `axis` de la mesa giratoria es el sentido de giro de A (`assets/machines/AGENTS.md`). En el lado derecho, la unidad está montada al revés, con sus extremos intercambiados, por lo que una A positiva gira la pieza en sentido contrario alrededor de +X de la máquina. Monte **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). Es el archivo del lado izquierdo `tormach-770mx-microarc4.mch` con `"axis": [-1.0, 0.0, 0.0]` en el componente `arc4`. El postprocesado de Tormach invierte el signo de sus palabras A para este archivo: una inclinación de 90 grados se postprocesa como `G0 A-90` (fijado por `a_reversed_a_vector_posts_the_angle_negated` en `crates/app/tests/tormach_fourth_axis.rs`). No decida solo por el lado de la mesa: decida mediante la comprobación en MDI que se indica más abajo.
2. **Orientación de la pieza.** Coloque la cara del extremo libre de la barra en G54 X0 y el extremo del lado del plato de garras en +X. Y0 y Z0 se mantienen en la línea central de A, como antes. Coloque el modelo y la pieza en bruto de modo que la barra se extienda hacia +X desde X0, tal como está en la máquina. Rotary Parallel deja sin mecanizar la cara del extremo del modelo del lado del plato de garras, que ahora es el extremo +X, cuando la pieza en bruto continúa más allá de ella en más de un diámetro de herramienta; la nota de la operación de mecanizado indica el extremo. Haga la pieza en bruto tan larga como la barra real.
3. **Compruebe el sentido de A en la máquina.** En MDI, con la herramienta bien alejada, ejecute `G0 A90` desde A0. Si el lado que mira hacia el frente de la máquina (-Y) queda arriba, use `tormach-770mx-microarc4.mch`. Si es la parte trasera (+Y) la que sube, use el archivo del lado derecho. Vuelva a ejecutar el postprocesado después de un cambio. No ejecute el programa antes de superar esta comprobación.

**Qué produce el postprocesado.** La pieza del [recorrido guiado con cabezal divisor](@/guide/getting-started/first-4axis-part.md), girada extremo por extremo hasta el lado derecho con el archivo del lado derecho, genera en el postprocesado el programa del lado izquierdo con el signo de cada palabra X, Y, I y J cambiado. Las palabras Z no cambian. Las palabras A del lado izquierdo son `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. En el lado derecho son las mismas, pero para la cara situada bajo la barra el postprocesado genera `G0 A-180`. Es la misma posición que A180, pero desde A90 la mesa giratoria gira 270 grados en sentido contrario, no 90 grados. Z está en `G53 G0 Z0` antes de cada giro del cabezal divisor. La prueba `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) fija este comportamiento.

Esta página todavía no tiene ninguna lectura del simulador para un programa del lado derecho, ni ninguna para un ajuste de PathPilot que también invierta A. Si activa un ajuste así en el control numérico, A se invierte dos veces (una en el postprocesado y otra en el control numérico), así que use solo uno de los dos, y pruébelo con la comprobación en MDI anterior y un corte en vacío.

## Receta: acabado de un árbol en una mesa A

1. Monte la máquina Doosan DNM o microARC 4 y su postprocesado.
2. Importe el árbol con su eje a lo largo de X y coloque el decalaje de origen en la línea central de la mesa giratoria.
3. Añada **Rotary Offset** para el desbaste: defina la **Stepdown** radial y las estaciones superior e inferior.
4. Añada **Rotary Parallel** con la herramienta de punta esférica, altura de cresta 0.05, y el ángulo de avance y la inclinación lateral a cero.
5. Ejecute ambas y lea los rechazos, si los hay. Genere el código con el postprocesado Doosan.

Para hacer el desbaste con las mismas pasadas que dan el acabado a la pieza, defina una **Stepdown (radial)** en la pestaña Passes de una Rotary Parallel en lugar de Rotary Offset, con un **Stock to leave** para el acabado. Entonces corta sus pasadas por niveles, desde el radio exterior de la pieza en bruto hasta las creces, y omite los movimientos que solo cortarían en vacío. Termine con el acabado mediante una segunda Rotary Parallel sin profundidad de pasada. Consulte [Profundidad de pasada en Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Elija **Rotary Flow** en el grupo **Multi-axis** de la aplicación de escritorio, o cree una operación de mecanizado `rotary_flow` mediante MCP. Utilice como herramienta una fresa esférica y seleccione cadenas guía en el modelo. Dos cadenas delimitan una banda; tres o más mecanizan bandas sucesivas. Una sola cadena helicoidal puede definir una revolución completa. La operación de mecanizado comprueba la bola barrida contra la pieza. Sus parámetros del eje, sus ajustes y sus rechazos se describen en la [referencia de Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Para hacer el desbaste de una pieza que no es redonda (un óvalo, una pieza con lóbulos, un álabe) a partir de una barra en bruto, defina una **Stepdown (radial)** en la pestaña Passes. La operación de mecanizado corta entonces el mismo patrón por niveles, cada uno mantenido una profundidad de pasada por dentro del nivel superior, desde el radio exterior de la pieza en bruto hasta las creces, y omite los movimientos que solo cortarían en vacío. Una banda que no cubre toda la pieza en bruto deja a su lado una pared, contra la que puede chocar el mango en un nivel profundo: la verificación bloquea entonces el postprocesado. Después, haga el acabado con una segunda Rotary Flow sin profundidad de pasada. Consulte [Profundidad de pasada en Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Elija **Rotary Guided** en el grupo **Multi-axis** de la aplicación de escritorio, junto a Rotary Flow, o cree una operación de mecanizado `rotary_guided` mediante MCP. Utilice como herramienta una fresa esférica y seleccione una o varias cadenas guía en el modelo, como una arista de un canal de una barra torsionada. Cada pasada recorre la longitud de la pieza en un solo sentido, curvada como las guías: las guías dirigen las pasadas y no delimitan el área. Las pasadas cubren la pieza en toda la vuelta; una **Axial window** en la pestaña Passes las restringe a lo largo del eje.

Una receta desarrollada para una barra cuya torsión cambia de sentido:

1. Monte la barra en el eje A como para Rotary Parallel, con una pieza en bruto redonda que la envuelva.
2. Añada **Rotary Guided** con una herramienta de punta esférica (por ejemplo, de bola de 6 mm).
3. En la pestaña Geometry, seleccione las cadenas de aristas de un canal: las aristas que recorren la barra en la dirección de las pasadas, no los bucles de los extremos (esos los admite Rotary Flow). Ctrl+clic añade cada tramo de la arista del canal, y las etiquetas muestran **Guide 1**. Seleccione una segunda cadena para **Guide 2** donde la primera no llegue a lo largo del eje; las guías que se solapan a lo largo del eje deben torsionarse igual, o la operación de mecanizado las rechaza y las nombra en el mensaje.
4. Defina **Cusp height** (o un **Stepover** indicado) y, para mecanizar solo un tramo de la longitud, la **Axial window**.
5. Genere la trayectoria. Las notas indican dónde cambia de sentido la torsión; el eje A invierte allí su giro. Genere el código con el postprocesado Tormach PathPilot: es el postprocesado que fijan el programa de referencia de este tipo y el caso del catálogo.

Para hacer el desbaste de la barra con las mismas pasadas antes del acabado, defina una **Stepdown (radial)** en la pestaña Passes de una primera Rotary Guided, con un **Stock to leave** para el acabado. Corta las pasadas por niveles, cada uno mantenido una profundidad de pasada por dentro del nivel superior, desde el radio exterior de la pieza en bruto hacia dentro, y omite los recorridos en vacío. Necesita la pieza en bruto del amarre y una fresa esférica de corte al centro. Después, haga el acabado con una segunda Rotary Guided sin profundidad de pasada. Consulte [Profundidad de pasada en Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Un bucle de extremo u otra guía que retrocede a lo largo del eje, dos guías que no concuerdan en una misma estación, una herramienta plana y un ángulo de avance o una inclinación lateral indicados se rechazan con un mensaje que los nombra. Los ajustes y la lista completa están en la [referencia de Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## No implementado

- Envolver un dibujo 2D (texto de grabado o un patrón) alrededor de un cilindro. Engrave y Trace cortan en planos; ninguna operación de mecanizado desenrolla un dibujo sobre una mesa giratoria.
- Avance en tiempo inverso para configuraciones de mesa giratoria arbitrarias. Los modos continuos de Tormach y Haas cubren una mesa A alrededor de X.
- Un ajuste para un límite axial de Rotary Parallel. Solo la pieza en bruto decide qué cara del extremo se deja sin mecanizar.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
