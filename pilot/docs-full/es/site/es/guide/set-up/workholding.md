+++
title = "Sujeción de la pieza y utillajes"
description = "Tornillos de banco, placas, accesorios, platos de garras y utillajes importados, y qué hacen las comprobaciones con ellos."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Un utillaje es acero contra el que la máquina no debe golpear. CamCraft lo mantiene en las comprobaciones de colisión: el control previo al postprocesado lee los utillajes en tiempo real, de modo que una herramienta o un portaherramientas que fuera a golpear una mordaza del tornillo de banco o una brida se rechaza, indicando su nombre, antes de que se postprocese nada. Modelar la sujeción de la pieza es lo que hace que una simulación merezca confianza. Un utillaje nunca se mecaniza; una operación de mecanizado cuyo origen sea un utillaje se rechaza.

Todo lo que sigue se añade en el nodo {{ <icon name="tree-fixture" /> }} **Fixtures** del amarre en el navegador (cada amarre tiene los suyos), y cada colocación o edición es un solo paso de deshacer. Cada acción tiene además una herramienta MCP, que se indica en cada tipo.

## Tornillos de banco integrados

**Add built-in vise…** abre un cuadro de diálogo con una lista de tamaños (ancho de mordaza) y una lista **5-axis self-centering**. Un tornillo de banco estándar tiene una mordaza fija y una mordaza móvil; un tornillo de banco autocentrante cierra las dos mordazas sobre su centro, de modo que la pieza en bruto queda centrada. **Place** lo coloca en la máquina, con ajuste a la pieza en bruto del amarre: el cuadro de diálogo muestra dónde queda el tornillo de banco y cuánto se abren las mordazas antes de colocarlo, o indica que el amarre aún no tiene pieza en bruto (ofrece **Open the Stock page**). Con **Fit to the stock** marcado, **Turn about Z (yaw)** acepta cuartos de vuelta (`0`, `90`, `180` o `270` grados) para que las mordazas sujeten en la dirección de Y o de X; si la pieza en bruto es demasiado ancha con el giro actual y con un giro de 90 grados cabría, el mensaje de rechazo indica ese giro.

En la fila del tornillo de banco, **Jaw opening** con **Set opening** edita la abertura, y **Open to stock** cierra la mordaza móvil contra la pieza en bruto. MCP: `add_builtin_vise` (con `turn_deg` opcional cuando `fit_to_stock` es verdadero), `set_vise`.

## Accesorios

**Add accessory…** añade paralelas, un bloque 1-2-3, un bloque escalonado, una brida de apriete o una mordaza blanda, cada uno generado a partir de unas pocas cotas que puede editar más tarde. MCP: `add_accessory`, `set_accessory`.

Una mordaza blanda puede partir de uno de nueve preajustes estándar: mordazas de 4 in de 4 x 2 x 1 y 4 x 1.5 x 1, una mordaza de 5 in de 5.2 x 2 x 1, mordazas de 6 in de 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 y 6 x 2.5 x 1, y mordazas de 8 in de 8 x 3 x 1 y 8 x 3 x 1.5 (longitud x altura x espesor, en pulgadas). La lista es una ayuda, no un catálogo de fabricante. Una mordaza registra además los centros de sus tornillos, su tornillo (texto sin formato de 40 caracteres como máximo) y su material, `aluminum` o `steel`. Los centros de los tornillos deben ser positivos y menores que el ancho de la mordaza. Todavía no hay nada que lea el material. MCP `add_accessory` admite `preset`; `add_accessory` y `set_accessory` admiten `bolt_centres`, `screw` y `material`. Los proyectos antiguos se cargan sin cambios.

![Tornillo de banco integrado de seis pulgadas que sujeta la pieza en bruto sobre paralelas, con trayectorias de la herramienta de planeado y contorneado que libran las mordazas](../../../images/guide/workholding-vise-toolpath.png)

El mismo cuadro de diálogo añade un plato para torno: un plato de 3 garras, un plato de 4 garras o un plato de pinza. Con **Fit to the stock** marcado, el plato se cierra sobre la pieza en bruto redonda del amarre, con su cara en la parte inferior de la pieza en bruto; la casilla se abre marcada cuando la pieza en bruto es redonda. Un plato de garras (no el de pinza) tiene dos opciones más:

- **Grip**: **Outside** (las garras se cierran sobre la pieza) o **Inside (in a bore)** (las garras se abren dentro del mandrinado de la pieza; el diámetro de agarre es ese mandrinado y las garras se extienden hacia dentro a partir de él). Un agarre interior se coloca por posición, porque la pieza en bruto no indica su mandrinado.
- **Step height** y **Step depth**: garras escalonadas. La pieza se apoya en el escalón, de modo que la cara de un plato de garras ajustado queda por debajo de la pieza en bruto a una distancia igual a la altura del escalón. Deje ambos en 0 para garras lisas.

## Placas base y tornillos de banco modulares

**Add fixture plate…** añade una placa base de rejilla (de utillaje): tamaño, paso de los agujeros, desfase del primer agujero y rosca. Las posiciones de la rejilla se nombran como las celdas de una hoja de cálculo. La fila de una placa ofrece **Add mod vise pair…**: un bloque de mordaza fija y uno ajustable, atornillados en los agujeros de la rejilla elegidos, con **Place pair**. **Edit jaw block…** tiene **Set figures** y **Re-fit to stock**. En una placa importada se puede detectar su rejilla. Las placas integradas se dibujan como sólidos (con los agujeros rellenos), que es la opción segura para las comprobaciones. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Utillajes importados y la biblioteca

**Import fixture…** lee un archivo de malla o STEP como utillaje. Los pasos para un modelo de fabricante (comprobación de unidades, orientación, colocación) están en la [página de utillajes de fabricantes](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** guarda un utillaje (pregunta antes de reemplazar una entrada con el mismo nombre) e **Insert from library…** coloca un utillaje guardado en otro amarre o documento. MCP: `add_fixture`.

Las ventanas de la biblioteca muestran el archivo de la biblioteca en la parte superior y mantienen sus botones en un pie fijo. **Save fixture to library** tiene una casilla de verificación para cada utillaje del amarre, una opción **Placed by** (**Model origin** o **Bottom centre**) y una **Note** opcional. **Insert from library** enumera los utillajes guardados con su número de facetas y su nota, y pide el elemento de referencia (X, Y, Z y tres giros) donde va el utillaje en el amarre. Las preguntas **Replace in the library** y **Delete from the library** se abren sobre la ventana: una eliminación modifica el archivo de la biblioteca y no se puede deshacer. Enter no responde a ninguna de las dos preguntas; haga clic en **Replace** o en **Delete**, y Cancel o Escape mantiene la ventana y descarta solo la pregunta.

Coloque un utillaje en su fila con **Place…** (X, Y, Z y guiñada) o con **Locate part…**, que empareja una cara o un vértice de la pieza con una cara o un vértice del utillaje (de una a tres relaciones de posición, como un fondo, una mordaza y un tope). Una colocación que deje la pieza, o la pieza en bruto, dentro del utillaje da una advertencia que nombra ambos y un punto cercano al solapamiento. Es una advertencia, no un rechazo, porque a menudo un tornillo de banco se dibuja cerrado sobre una pieza de medidas nominales.

## Sujeción de la pieza en torneado

Un plato de garras es un accesorio integrado (véase arriba) o un utillaje importado o de la biblioteca. Deje **Fixed (does not turn with the part)** sin marcar para un plato de garras, que gira con la pieza. Márquelo para un contrapunto o una mesa, que permanece inmóvil mientras una mesa giratoria hace girar la pieza y que se comprueba en el sistema de referencia de la máquina.

Un amarre de torno o de torneado-fresado (herramienta motorizada) tiene además **Workholding max rpm** en la página Setups (**Apply rpm** / **Clear rpm**), el máximo nominal del plato de garras o de la pinza. Se respeta de este modo:

- La velocidad de corte constante (G96) se limita al menor de los máximos de la máquina, de la herramienta y de la sujeción de la pieza.
- Una operación de mecanizado a rpm constantes (G97) que supere ese máximo se rechaza en el postprocesado, nunca se limita sin avisar: el corte se planificó a esas rpm, así que la corrección le corresponde a usted.
- El giro de la pieza en el eje C (herramienta motorizada) se evalúa comparando la velocidad del eje C de la máquina con el límite.

MCP: `set_workholding_max_rpm`.

El cuerpo de un portaherramientas de torno también se evalúa frente a la sujeción de la pieza del amarre: las garras del plato de garras, que giran con la pieza, y el acero que permanece inmóvil, como un contrapunto o una luneta fija. Cuando un 4.º eje que gira la pieza alrededor de X realiza un giro de indexado, el postprocesado comprueba que la pieza que gira no toque la cara a la que está atornillada la mesa giratoria ni los utillajes fijos situados a lo largo de ella. Un golpe hace que se rechace el postprocesado, indicando el nombre, y el acero inmóvil que la comprobación de giro no puede leer se nombra como no evaluado.

## Router y plasma

CamCraft no tiene ningún modelo de mesa de vacío ni de mesa de lamas. Para una chapa plana en un router, [Trabajo con chapa](@/guide/check-and-post/machines.md) indica la chapa, dónde está el punto cero de Z (la cara superior de la chapa o el tablero de sacrificio), cuánto penetra el corte pasante en el tablero de sacrificio y la distancia de seguridad respecto a las bridas. Los utillajes son acero que hay que evitar, así que un tornillo o una brida se pueden modelar como un utillaje importado o de accesorio, y nada sujeta la chapa por usted.

## Cuando cambia la pieza en bruto

Un utillaje se ajusta a la pieza en bruto una sola vez. No se mueve cuando después cambia el tamaño o la posición de la pieza en bruto. Si un tornillo de banco, unas paralelas, una placa, un bloque o un plato de garras quedan entonces separados de la pieza en bruto o metidos en ella, la tarjeta Issues indica cuál y en cuánto, y el postprocesado queda retenido. Pulse **Seat on the stock**, o **Part hangs here** si nada soporta la pieza y las mordazas la sujetan. Cuando la pieza en bruto se ha salido por completo del único tornillo de banco o del único bloque, la fila da la distancia: ajuste de nuevo el utillaje a la pieza en bruto, o muévalo allí. Un plato de garras que no puede cerrarse sobre la nueva pieza en bruto, como sobre un bloque rectangular, también retiene el postprocesado: use un plato o una pieza en bruto que se ajusten, o represente las mordazas reales con un utillaje importado. El asiento de un utillaje importado o dibujado no se comprueba aquí: compruébelo usted.

## Utillajes que se apoyan unos sobre otros

En la máquina, un bloque o un tornillo de banco se apoya sobre lo que tiene debajo. Cuando el modelo muestra un hueco entre un utillaje situado bajo la pieza y el utillaje que está debajo de él, el inferior está más alto en la máquina que en el modelo, y un corte podría alcanzarlo. El postprocesado queda entonces retenido: "is modelled 2.000 mm over fixture ... and stands on nothing" (está modelado por encima del utillaje y no se apoya en nada). **Issues** muestra la misma línea. Corrija las alturas con **Place…**. Si el hueco existe también en la máquina, pulse **Gap is right**. Esa respuesta vale solo para esta distancia: con otro hueco se vuelve a preguntar. Cuando una retícula tiene demasiadas caras para leerla, el mensaje nombra cada utillaje que no se ha evaluado: compare esas alturas con la máquina antes de confirmar. El utillaje más bajo se apoya en la mesa y no necesita respuesta. Un pasador, un perno o una tuerca que solo cuelga dentro de la placa no soporta nada: el mensaje dice entonces que el utillaje "rests only on" (se apoya solo en) él, "which is not shown to stand" (del que no se muestra que esté apoyado). Solo cuenta un contacto plano y horizontal. Una barra redonda, un bloque en V o una cuña "touches ... on a line or a slope only" (toca solo en una línea o en una pendiente) o muestra una distancia, también cuando su altura es correcta: compárelo con la máquina y pulse **Gap is right**. Una brida con aire debajo no se evalúa. MCP: `confirm_fixture_gap`.

## Segundos amarres

**New setup** con **Carry stock and WCS over** marcado copia la pieza en bruto y el decalaje de origen; vuelva a colocar la copia para describir la nueva sujeción. Un amarre cuyo origen de la pieza en bruto es lo que dejó el amarre anterior lee sus utillajes frente a ese cuerpo transferido. Una mordaza de tornillo de banco o una brida situada dentro del material que el amarre anterior dejó sin mecanizar se rechaza: el utillaje del amarre "stands inside the stock carried from" (está dentro de la pieza en bruto transferida desde) el amarre anterior, así que mueva el utillaje o revise la sujeción.

**Fit to the stock**, **Open to stock** y los ajustes de paralelas, plato de garras y tornillo de banco modular usan también ese cuerpo transferido. Cuando el primer amarre refrentó la parte superior y el segundo da la vuelta a la pieza, el tornillo de banco queda bajo el lado refrentado y las mordazas se cierran sobre lo que hay entre ellas. Si una operación de mecanizado del amarre anterior está desactualizada, el ajuste se rechaza, y el mensaje la nombra: genérela primero, o coloque el tornillo de banco por posición.

Un tornillo de banco integrado en un amarre así debe estar colocado en esa pieza en bruto. La pieza debe apoyarse en el fondo del tornillo de banco, o en paralelas apoyadas en el fondo, y ambas mordazas deben tocarla. Si no, la tarjeta Issues dice qué está mal y en cuánto, la comprobación Fixture no se supera y el postprocesado queda retenido. Hay dos respuestas:

- **Seat on the stock** mueve el tornillo de banco con sus paralelas y cierra las mordazas, en un solo paso de deshacer. Nada se mueve antes de que lo pulse.
- **Part hangs here** indica que nada soporta la pieza y que las mordazas la sujetan a esta altura, por ejemplo porque usted ha retirado las paralelas. Solo abarca la altura. Cuando cambian la pieza en bruto, las mordazas, las paralelas o el tornillo de banco, CamCraft vuelve a preguntar.

Una pieza que se apoya en una placa, un bloque o unas paralelas sin tornillo de banco debe tocar alguno de ellos. Una brida o un tope sobre la placa no cambia eso. El fondo del alojamiento de una mordaza blanda también cuenta. CamCraft todavía no comprueba sobre qué se apoyan los utillajes: cuando un tornillo de banco o un bloque está sobre una placa con un hueco, el postprocesado le indica que compruebe esas alturas.

Cuando el amarre anterior separó la pieza de su marco mediante el corte, solo se sujeta el trozo que contiene la pieza. El marco sigue estando en la pieza en bruto del amarre: dé al amarre su propia pieza en bruto para poner una brida donde estaba el marco. El asiento de un tornillo de banco importado no se comprueba, y el postprocesado lo indica. Compare el modelo con la máquina y pulse **I checked the seat**: la línea desaparece hasta que cambie la pieza en bruto, una pieza o un utillaje. Una barra redonda que está tumbada y se mecanizó en un amarre anterior tiene la misma respuesta, porque sus lados redondos solo se conocen con una precisión de aproximadamente medio milímetro. Si la separación es mayor, el postprocesado queda retenido y el mensaje da la distancia. MCP: `seat_fixture`.

Las mordazas blandas para la op 2 son un accesorio del segundo amarre. Véase [Amarres](@/guide/set-up/setups.md).

## Rechazos frecuentes

| Lo que hizo | Lo que ve | Solución |
|---|---|---|
| Una herramienta o un portaherramientas llega hasta un utillaje | la línea de problema de la verificación `<operation>: <hit>`, que nombra el movimiento y el acero golpeado | mover el utillaje, o cambiar la trayectoria de la herramienta o la herramienta |
| No se puede evaluar un utillaje (una malla abierta) | el utillaje se evalúa por su caja envolvente, que, en caso de error, tiende a indicar un choque | reparar la malla, o aceptar la caja |
| Ha colocado un utillaje dentro de la pieza o de la pieza en bruto | advertencia: la pieza "would sit inside the fixture" (quedaría dentro del utillaje), o la pieza en bruto "would sink into the fixture" (se hundiría en el utillaje) | volver a colocarlo o rehacer su relación de posición |
| Postprocesado con un utillaje dibujado dentro de la pieza o de la pieza en bruto sin mecanizar | el utillaje "is drawn inside" (está dibujado dentro de) la pieza o la pieza en bruto, con un punto | coloque el utillaje donde está en la máquina, o corrija su tamaño, el modelo o la pieza en bruto |
| Utillaje de un amarre posterior dibujado en material de la pieza en bruto que un amarre anterior puede haber eliminado mediante corte | "not checked for steel inside the work" (no comprobado si hay acero dentro de la pieza de trabajo), con el utillaje y la pieza en bruto | asegúrese de que el utillaje esté donde la pieza en bruto se ha eliminado mediante corte |
| Garra del plato de garras dentro de la pieza en bruto de un amarre con material trasladado | el utillaje "stands inside the stock carried from" (está dentro de la pieza en bruto trasladada desde) el amarre anterior | mover el utillaje |
| Hay un utillaje modelado sobre un hueco | el utillaje "is modelled N mm over fixture ... and stands on nothing" (está modelado N mm por encima del utillaje y no se apoya en nada) | corrija las alturas, o pulse **Gap is right** en Issues |
| Tornillo de banco ajustado antes de que el amarre anterior refrentara su lado de asiento | "the stock that 'NAME' leaves starts N mm over its floor" (la pieza en bruto que deja 'NAME' empieza N mm por encima de su fondo) | **Seat on the stock** en su fila de Issues |
| Ha cambiado la pieza en bruto después de ajustar el tornillo de banco | "the stock starts N mm over the parallels" (la pieza en bruto empieza N mm por encima de las paralelas), o "a jaw stands N mm off the stock" (una mordaza está separada N mm de la pieza en bruto) | **Seat on the stock** en su fila de Issues |
| Ajuste en un amarre cuyas operaciones de mecanizado anteriores están desactualizadas | la pieza en bruto que deja el amarre anterior "is not known" (no se conoce) | genere esa operación de mecanizado y ajuste de nuevo |
| G97 por encima del máximo nominal del plato de garras | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (gira la pieza a N rpm, por encima del máximo de M rpm de la sujeción de la pieza del amarre 'NAME') | reducir las rpm de la herramienta, o indicar el máximo nominal real del plato de garras |
| Giro en el eje C por encima del máximo nominal, o velocidad de C no indicada | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (gira la pieza en el eje C ... por encima del máximo de la sujeción de la pieza del amarre 'NAME'), o "the machine states no C rate" (la máquina no indica ninguna velocidad de C) | indicar el máximo nominal real del plato de garras o la velocidad de C de la máquina |
| Ha editado la apertura de un utillaje importado | "is not a built-in vise (an imported fixture has a fixed shape)" (no es un tornillo de banco integrado; un utillaje importado tiene una forma fija) | modelar la apertura que vaya a utilizar, o utilizar un tornillo de banco integrado |
| Un límite inferior a 1 rpm o superior al tope | "a workholding maximum must be at least 1 rpm" (un máximo de sujeción de la pieza debe ser de una rpm como mínimo) | escribir un máximo nominal real |

## Se omite

El mecanizado de mordazas blandas y los puntos de contrapunto no tienen un modelo propio en CamCraft. Un voladizo más corto que la profundidad de un tornillo de banco solo se manifiesta como un choque del portaherramientas o de la herramienta contra la mordaza, no como un mensaje propio.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
