+++
title = "Su primera pieza de 4 ejes"
description = "Corte de cuatro planos y una ranura transversal en una barra redonda con la Tormach 770MX y la microARC 4, una cara indexada cada vez (3+1)."
weight = 6
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta guía hace una pequeña pieza de principio a fin en una **Tormach 770MX** con una mesa giratoria **microARC 4**: una barra redonda con un plano en cada una de cuatro caras y una ranura transversal en una de ellas. El trabajo es *indexado*, también llamado 3+1: el eje A gira la barra hasta un ángulo y se detiene, y después se ejecuta un corte normal de 3 ejes. El eje A nunca gira durante un corte.

Necesita el archivo de máquina `tormach-770mx-microarc4.mch` y el postprocesador `tormach.cps`. Ambos se incluyen con CamCraft, como la máquina `Tormach 770MX + microARC 4` y el postprocesador `Tormach PathPilot`.

Archivos complementarios en el repositorio:

- `examples/first-4axis-part.camproj`: el proyecto terminado.
- `examples/models/first-4axis-part.obj`: el modelo de la pieza terminada.
- `examples/first-4axis-part.nc`: el programa que se obtiene al postprocesar el proyecto. Cada fragmento de código G de esta página está copiado de este archivo.

Abra el proyecto en la aplicación con **Open**, o postprocéselo desde la [línea de comandos](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

El trabajo continuo de 4 ejes, en el que A gira durante el corte, es un trabajo distinto y no se explica paso a paso aquí. `tormach.cps` lo postprocesa. Cuatro pruebas de movimiento escritas a mano en el simulador de PathPilot confirman el comportamiento del control numérico. El programa continuo postprocesado todavía necesita una ejecución en el simulador y una comprobación en la máquina física. Consulte [Su primer programa de 4 ejes continuos](@/guide/getting-started/first-continuous-4axis-part.md), [4 ejes continuos](@/guide/multi-axis/continuous-4-axis.md) y [Lo que rechaza el postprocesado](#what-the-post-refuses) más abajo.

El recorrido guiado coloca el plato de garras en el lado izquierdo de la mesa. Para una mesa giratoria en el lado derecho, consulte [Una mesa giratoria en el lado derecho de la mesa](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## La pieza y cómo se sujeta

La pieza en bruto es una barra redonda de aluminio 6061 de 3/4 in, de 2.5 in de largo como mínimo. Sujétela en el plato de garras del microARC 4 con 1.5 in fuera de las garras. Cada corte es poco profundo, así que una primera ejecución tiene un riesgo pequeño.

| Operación de mecanizado | Indexado | Herramienta | Corte |
|---|---|---|---|
| Plano A-90 | `G0 A-90` | T1, fresa de vástago plana de 1/4 in | Un plano 0.020 in por debajo de la superficie de la barra |
| Plano A0 | `G0 A0` | T1 | Un plano 0.015 in por debajo de la superficie en la cara superior |
| Plano A90 | `G0 A90` | T1 | Un plano 0.018 in por debajo de la superficie, opuesto a A-90 |
| Plano A180 | `G0 A180` | T1 | Un plano 0.021 in por debajo de la superficie, opuesto a A0 |
| Ranura transversal A0 | `G0 A0` | T2, fresa de vástago plana de 1/8 in | Una ranura de 1/8 in de ancho que atraviesa el plano superior, a 1/2 in del extremo libre y 0.030 in por debajo de la superficie de la barra |

La ranura transversal marca la cara que estaba arriba en A0.

Cada plano tiene los extremos redondeados porque la herramienta de 1/4 in lo mecaniza en una sola pasada a lo largo de la barra. En la línea central de un plano, cada extremo sobresale 0.125 in más allá del tramo que recorre el centro de la herramienta. El modelo `first-4axis-part.obj` incluye estos extremos redondeados.

CamCraft no crea un amarre para cada ángulo. Un solo amarre contiene las cinco operaciones de mecanizado, y cada operación de mecanizado lleva su propio indexado. Consulte [Trabajo indexado](@/guide/multi-axis/indexed.md) para conocer las reglas en las que se basa esta página.

## Máquina, postprocesado y unidad

1. **Monte la máquina.** En el navegador, haga clic en la fila **Machine**. En la lista **Library**, elija `Tormach 770MX + microARC 4`. La máquina se monta de inmediato. El archivo de máquina declara una mesa giratoria llamada A alrededor de X sin límite de recorrido (PathPilot trata A como continuo, sin límite por software). También declara `nose_to_axis` 10.6 (pulgadas, desde la nariz del husillo hasta la línea central del eje A con Z en su posición más alta). La [comprobación del giro de indexado](@/guide/multi-axis/checks.md) usa ese número.
2. **Elija el postprocesado.** En el navegador, haga clic en la fila **Post** y elija `Tormach PathPilot` en la lista.
3. **Establezca la unidad.** En la misma página, en la fila **Program units**, elija **Inches**. La unidad del documento es también la unidad del programa postprocesado, así que este programa empieza con `G20`.

## Modelo, pieza en bruto y decalaje de origen

1. **Importe el modelo.** Elija **File** > **Import model…** y seleccione `examples/models/first-4axis-part.obj`. Un archivo OBJ no tiene unidad y CamCraft lee sus números como milímetros. La página Stock muestra el tamaño del modelo: 1.5 x 0.75 x 0.75 in. El eje de la barra es el eje X. El extremo libre está en X 0 y el eje pasa por Y 0, Z 0.
2. **Ajuste la pieza en bruto.** Abra el menú del grupo **Setup** (haga clic en su nombre, debajo de los botones) y elija {{ <icon name="tree-stock" /> }} **Stock**. Elija **Box** y **Around the model**, y ponga **Add sides**, **Add top** y **Add bottom** en 0. Cada valor se aplica al salir de su campo. La pieza en bruto es ahora la caja en la que cabe la barra redonda: **Length (X)** 1.5, **Width (Y)** 0.75 y **Height (Z)** 0.75, con (en **Position and rotation**) **X center** -0.75, **Y center** 0 y **Z bottom** -0.375. Una pieza en bruto de tipo Cylinder siempre está orientada a lo largo de Z, así que no puede ser una barra a lo largo de X. La caja toca la barra en las cuatro caras que corta el trabajo.
3. **Compruebe el decalaje de origen.** Haga clic en {{ <icon name="tree-wcs" /> }} **Origin**. Deje **X origin**, **Y origin** y **Z origin** en 0. El decalaje de origen G54 queda entonces en el extremo libre de la barra, en la línea central del eje A.

El decalaje de origen debe estar en la línea central del eje A. `tormach.cps` escribe cada corte indexado en el sistema de coordenadas de la pieza girada, y eso solo es correcto cuando G54 Y0 y Z0 están en la línea alrededor de la cual gira la pieza. En la máquina:

- Fije G54 X0 en la cara del extremo libre de la barra.
- Fije G54 Y0 en la línea central: palpe con el reloj comparador los dos lados de la barra y tome el punto medio.
- Fije G54 Z0 en la línea central: toque la parte superior de la barra y reste el radio, 0.375 in. Z0 es el centro de la barra, no su parte superior.
- Marque una línea en la parte superior de la barra en A0. La ranura transversal debe cortar esa línea.

## Herramientas

Haga clic en {{ <icon name="tools" /> }} **Tools**, después en **New...** y en **New tool…**. El editor empieza con una fresa de vástago. Cree dos herramientas:

| Campo | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avance (in/min) | 15 | 8 |

T1 es una fresa de vástago plana de 1/4 in. Su extremo plano mecaniza cada plano poco profundo en una sola pasada. T2 es una fresa de vástago plana de 1/8 in. Su diámetro coincide con el ancho de la ranura transversal. Conserve los nombres guardados `EM 1/4` y `EM 1/8` que figuran en la tabla anterior.

Elija **Add tool** para cada una. En el postprocesado, las herramientas salen como T1 y T2, en el orden de la lista. Si la tabla de herramientas de su máquina usa otros números, ajuste **Tool number** en cada herramienta (0 toma el siguiente número sin usar). Consulte [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md).

## Las cinco operaciones de mecanizado

Cada operación de mecanizado es una {{ <icon name="op-slot" /> }} **Slot** del grupo **2D** de la cinta de opciones: una sola pasada recta entre dos puntos introducidos. Para cada fila de las tablas siguientes:

1. Añada una **Slot**. Ajuste su **Tool** y deje **Source** en Stock.
2. Haga clic en **Rename**, escriba el nombre y elija **Apply name**.
3. En la pestaña **Geometry**, escriba los dos extremos en la sección **Manual** (**A X**, **A Y**, **B X**, **B Y**) y el **Slot width**.
4. En la pestaña **Heights**, ajuste las tres alturas y el **Stepdown**. Para cada altura, ponga **From** en **Top of stock** y escriba el **Offset**.
5. En la pestaña **Heights**, marque **Tilted plane (3+2)** para una cara indexada y escriba **Tool axis A** y **Tool axis B**. Deje **Plane origin X**, **Plane origin Y** y **Plane origin Z** en 0: el origen del plano queda entonces en la línea central del eje A. El plano en A0 y la ranura transversal no necesitan inclinación.
6. En la pestaña **Feeds**, escriba **Feed** y **Plunge feed**.
7. Haga clic en {{ <icon name="act-generate" /> }} **Generate**.

El indexado de cada operación de mecanizado:

| Operación de mecanizado | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Plano A-90 | EM 1/4 | activado | -90 | 0 |
| Plano A0 | EM 1/4 | desactivado | | |
| Plano A90 | EM 1/4 | activado | 90 | 0 |
| Plano A180 | EM 1/4 | activado | 0 | 180 |
| Ranura transversal A0 | EM 1/8 | desactivado | | |

El corte de cada operación de mecanizado (en pulgadas):

| Operación de mecanizado | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Plano A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Plano A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Plano A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Plano A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Ranura transversal A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Deje los demás ajustes en sus valores predeterminados. Una operación de mecanizado nueva tiene **Coolant** en Flood, así que el programa escribe `M8`.

Tres hechos explican estos números:

- **La parte superior de la pieza en bruto es la misma en cada cara.** Una operación de mecanizado inclinada mide sus alturas a lo largo del eje de la herramienta desde el origen del plano. El origen del plano está en la línea central del eje A y la caja de la pieza en bruto está centrada en él, así que la parte superior de la pieza en bruto está a 0.375 in de la línea central en las cuatro caras. Cada plano usa un desfase inferior distinto.
- **Los extremos de la ranura se escriben en el plano inclinado.** Para A-90, A90 y A 0 B 180, la X del plano es la X de la máquina, a lo largo de la barra. Use el tramo en X de esa cara con Y puesta a cero en ambos extremos.
- **La cara opuesta a la superior es A 0, B 180.** La página solo acepta **Tool axis A** de -90 a 90; un ángulo fuera de `-90..90` se rechaza con un mensaje que nombra lo rechazado y remite a A 0, B 180. Escriba A 0 y B 180 para esa cara. La comprobación de máquina y el postprocesado leen esta orientación como A180.

Una operación de mecanizado inclinada admite geometría escrita o un modelo completo. Rechaza una cara o una arista seleccionada: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (un plano inclinado todavía no puede indexar una selección; elija en su lugar un modelo completo). Por eso esta pieza usa ranuras escritas.

<a id="check-it"></a>

## Compruébelo

Haga clic en {{ <icon name="act-show-paths" /> }} **Paths** y observe cada trayectoria de la herramienta: una pasada a lo largo de cada una de las cuatro caras y una pasada a través de la parte superior.

Al ejecutar el postprocesado, CamCraft realiza estas comprobaciones en el programa indexado:

- **La comprobación de máquina.** Cada ángulo de A debe estar dentro del recorrido que declara el archivo de máquina.
- **El giro de indexado.** Antes de cada indexado, el programa sube Z al extremo superior del recorrido. La comprobación se asegura de que la punta de la herramienta quede fuera del radio que barren la pieza en bruto y la pieza cuando gira A, con un margen de 5 mm. Usa el valor `nose_to_axis` del archivo de máquina. No conoce su plato de garras ni sus garras. También necesita saber dónde está G54 respecto a la línea central del eje A. Haga clic en la fila **Machine** del amarre y marque **This setup states its WCS origin from the rotary pivot**. X, Y y Z empiezan en 0: en este trabajo, G54 Y0 Z0 está en la línea central del eje A, así que déjelos. Sin esto, el postprocesado se rechaza (`rotary pivot not stated`).
- **Vástago y portaherramientas.** El vástago y el portaherramientas de la herramienta se comprueban frente a la pieza en bruto y la pieza a lo largo de los movimientos inclinados.

La visualización de la pieza en bruto puede mostrar el arranque de material por la herramienta inclinada. El veredicto de la pieza en bruto no evalúa un programa inclinado. Una imagen de {{ <icon name="act-simulate" /> }} **Simulate** no es una comprobación de sobrecortes. **Deviate** y el resultado del postprocesado informan de que la pieza en bruto no se evaluó. El resultado del postprocesado dice:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Esto es una declaración de que la pieza en bruto no se evaluó. No es un aprobado. El programa se postprocesa de todos modos. La prueba para esta pieza es el simulador de PathPilot y un corte en vacío, más abajo. Consulte [Comprobaciones](@/guide/multi-axis/checks.md).

## Ejecute el postprocesado del programa

Haga clic en {{ <icon name="act-post" /> }} **Post** y guarde `first-4axis-part.nc`. La línea de estado informa de las cinco operaciones de mecanizado y repite la advertencia "did not judge" (no evaluó). Para obtener un comentario en cada bloque, marque primero **Explain G-code (add a comment to each block)** en la página Post.

El programa empieza en pulgadas, cambia a T1 y hace el primer indexado:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Léalo en este orden:

- **El indexado.** `G53 G0 Z0` sube Z al extremo superior del recorrido. Después, `G0 A-90`, que es el único código de su línea, gira la mesa. Ninguna palabra A está en un movimiento de corte.
- **Las dos notas** anteriores al primer indexado indican al operario dónde debe estar G54 y que el programa no escribe ningún código de bloqueo. El microARC 4 no tiene bloqueo.
- **El corte.** Después del giro del cabezal divisor, Z es la distancia desde la línea central. En A-90, el centro de la herramienta va de X-0.9 a X-0.4 en Z0.355. La superficie exterior de la barra, en Z0.375, es la parte superior de la pieza en bruto.
- El husillo sigue en marcha. Los cuatro planos usan T1 a 6000 rpm. Entre ellos, el programa no escribe ningún `M5`, ningún `S6000 M3` nuevo ni ningún `M9`. Solo el giro del cabezal divisor sube Z al extremo superior del recorrido.

Cada giro del cabezal divisor lleva su cara hacia la herramienta. Compare los puntos finales en X y la altura en Z de las dos líneas `G1` de cada plano. Y se mantiene en cero porque cada pasada va por el centro de su cara. En el postprocesado, la orientación A 0, B 180 sale como A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

La ranura transversal cambia a T2. El cambio de herramienta empieza con `G30`, y un `G30` sin palabras de eje mueve cada eje a la posición G30 memorizada, incluido A. Por eso, la operación de mecanizado vuelve a indicar su giro del cabezal divisor después del cambio de herramienta:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

La ranura baja en pasos de 0.010 in hasta Z0.345, y el programa termina con Z en el extremo superior del recorrido. No escribe ningún `G30` ni ningún movimiento de A al final. La última operación de mecanizado está en A0, así que la mesa se queda en A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Compruébelo en el simulador PathPilot

La simulación de la pieza en bruto de CamCraft no evalúa este programa, así que ejecútelo en un simulador PathPilot antes de llevarlo a la máquina. El PathPilot HUB de Tormach tiene un simulador de la 770MX.

1. Inicie un simulador de la 770MX. En los ajustes de PathPilot, seleccione el microARC 4 como 4.º eje. Los documentos de Tormach sobre el microARC 4 indican los pasos.
2. Introduzca T1 y T2 en la tabla de herramientas, con una longitud para cada una.
3. Ajuste G54 de modo que el programa tenga espacio: Z0 es el centro de la barra, y los cortes están aproximadamente en Z0.36.
4. Cargue `first-4axis-part.nc` y ejecútelo.

Compruebe estos puntos:

- El programa se carga sin errores y se ejecuta hasta `M30`.
- Hay cinco líneas de giro del cabezal divisor, en este orden: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` es la línea anterior a cada giro del cabezal divisor, y Z está en el extremo superior del recorrido cuando A gira.
- A gira solo en su propia línea. La posición de A no cambia durante un movimiento `G1`.
- En cada ángulo de A, el plano sigue el tramo en X y la altura en Z de esa cara.

## En la máquina

El simulador no muestra su plato de garras, las longitudes de sus herramientas ni el sentido en el que gira su mesa. Siga estos pasos en orden:

1. **Compruebe el sentido de A.** En MDI, con la herramienta bien alejada, ejecute `G0 A90` desde A0. El lado de la barra que estaba hacia usted (el frontal) debe quedar arriba. Si es la parte trasera la que sube, deténgase: el sentido está invertido para este postprocesado. No ejecute el programa.
2. **Compruebe la tuerca de la pinza respecto al plato de garras.** El plano de A90 es el que más se acerca al plato de garras. El centro de su herramienta llega a X-1 en Z0.357. Compruebe la holgura de la tuerca en esa posición con 1.5 in de barra fuera de las garras.
3. **Compruebe el volteo en la parte superior de Z.** Mueva Z en modo manual hasta arriba (`G53 G0 Z0`) y asegúrese de que la punta de la herramienta y la tuerca no toquen la barra, el plato de garras ni las garras durante una vuelta completa de A. La comprobación de volteo del cabezal divisor solo conoce la pieza en bruto y la pieza.
4. **Conozca su posición G30.** Cada cambio de herramienta va a la posición G30 memorizada, y A puede girar allí. Mantenga la Z de la posición G30 memorizada en el extremo superior del recorrido, y asegúrese de que la herramienta no toque la pieza con la A memorizada.
5. **Primero, un corte en vacío.** Suba 1 in la Z de G54 y ejecute el programa con la corrección del avance y del avance rápido en un valor bajo, bloque a bloque. Observe cada línea `G0 A`.
6. **Corte.** Después, devuelva la Z de G54 a su sitio y haga el corte de la pieza. Mantenga una mano en la parada de avance. En X-0.68 in, mida 0.712 in entre los planos A-90 y A90. En X-0.35 in, mida 0.714 in entre los planos A0 y A180.

<a id="what-the-post-refuses"></a>

## Lo que el postprocesado rechaza

`tormach.cps` gira A como cabezal divisor entre una operación de mecanizado y otra. También genera en el postprocesado una operación de mecanizado que gira A durante el corte (4 ejes en continuo, por ejemplo Rotary Parallel): A sigue contando más allá de 360, y los movimientos que giran A se ejecutan en `G93`. Rechaza los siguientes casos, nombrando cada uno en el mensaje, y no escribe ningún archivo:

| Caso | El mensaje de rechazo contiene |
|---|---|
| A cambia dentro de una misma operación de mecanizado, pero el archivo de máquina no indica ninguna velocidad de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A sigue girando en un mismo sentido más allá del recorrido de A (la cuenta de A sigue aumentando; PathPilot no la reinicia) | `A counts on through 360` |
| Una inclinación que un eje A alrededor de X no puede hacer (una inclinación en B o C) | `the A axis about X cannot reach it` |
| Un ángulo de A fuera del recorrido del archivo de máquina | `is beyond the A axis travel` |
| Un arco en una operación de mecanizado con cabezal divisor | `arc on an indexed A` ... `the indexed frame posts lines only` |

Se admite la salida de 4 ejes en continuo para el microARC 4. Cuatro pruebas de movimiento escritas a mano en el simulador PathPilot confirman el comportamiento del control numérico. El programa continuo generado por el postprocesado todavía necesita una ejecución en el simulador y una comprobación en el hardware. Haga lentamente un corte en vacío de un programa continuo antes de hacer un corte con él.

Otras limitaciones actuales del trabajo con cabezal divisor:

- La operación de taladrado no admite inclinación, así que un agujero en una cara lateral no es un ciclo de taladrado. Consulte [Trabajo con cabezal divisor](@/guide/multi-axis/indexed.md).
- La simulación de la pieza en bruto no evalúa un programa inclinado (véase más arriba).

## Imágenes por añadir

La captura de la interfaz sin pantalla (headless) está disponible. Todavía hay que capturar y comprobar estas imágenes de la guía:

- La barra, la caja de la pieza en bruto y el decalaje de origen en la línea central de A.
- La pestaña Heights con **Tilted plane (3+2)** marcado para Flat A90.
- Las cinco trayectorias de la herramienta con **Paths** activado.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
