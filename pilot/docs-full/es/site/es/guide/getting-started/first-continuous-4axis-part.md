+++
title = "Su primer programa de 4 ejes en continuo"
description = "Prepare, pase por el postprocesado y ejecute con un corte en vacío un programa Rotary Parallel en la Tormach 770MX y el microARC 4, con el eje A girando durante los movimientos de avance."
weight = 7
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta guía lleva un trabajo pequeño de principio a fin en una **Tormach 770MX** con una mesa giratoria **microARC 4**: una pasada Rotary Parallel a lo largo de una barra redonda. El trabajo es de 4 ejes *en continuo*: el eje A gira dentro de la operación de mecanizado, y en algunos movimientos de avance gira a la vez que X, Y y Z. Para el trabajo *con cabezal divisor*, en el que A se detiene antes de cada corte, consulte [Su primera pieza de 4 ejes](@/guide/getting-started/first-4axis-part.md).

**Haga un corte en vacío con este programa antes de hacer un corte en una barra con él.** La guía recorre una ejecución en el simulador PathPilot y un corte en vacío sin barra en el plato de garras, y solo después un corte. Esas dos ejecuciones demuestran lo que un programa continuo debe demostrar primero: que el control numérico lee las palabras A, los avances `G93` y el retorno a `G94` tal como los escribió el postprocesado.

La barra continúa más allá del modelo hasta dentro de las garras del plato de garras. Por eso, Rotary Parallel deja sin mecanizar la cara extrema del modelo del lado del plato de garras: una pasada que bajara por esa cara sería un corte pasante en la barra. Consulte [La cara extrema del lado del plato de garras](#the-chuck-side-end-face).

La salida continua de `tormach.cps` se escribió a partir de cuatro movimientos de prueba en el simulador PathPilot. Todavía no se ha ejecutado ningún programa completo en el simulador ni en una máquina.

Necesita el archivo de máquina `tormach-770mx-microarc4.mch` y el postprocesador `tormach.cps`. Ambos se incluyen con CamCraft, como la máquina `Tormach 770MX + microARC 4` y el postprocesador `Tormach PathPilot`.

Archivos complementarios en el repositorio:

- `examples/first-continuous-4axis-part.camproj`: el proyecto terminado.
- `examples/models/first-continuous-4axis-part.obj`: el modelo.
- `examples/first-continuous-4axis-part.nc`: el programa que el proyecto genera con el postprocesado. Cada fragmento de código G de esta página está copiado de este archivo.

Abra el proyecto en la aplicación con **Open**, o postprocéselo desde la [línea de comandos](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

El recorrido guiado coloca el plato de garras en el lado izquierdo de la mesa. Para una mesa giratoria en el lado derecho, consulte [Una mesa giratoria en el lado derecho de la mesa](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## El trabajo y cómo se sujeta la barra

La pieza en bruto es una barra redonda de 3/4 in en el plato de garras del microARC 4, con 2 in fuera de las garras. El modelo es un cilindro liso, de 0.680 in de diámetro y 1.25 in de largo, en el extremo libre de la barra. Una sola operación de mecanizado, una pasada Rotary Parallel con una fresa de vástago de 1/8 in (fresa esférica), realiza el acabado del modelo.

![Vistas lateral y frontal de la barra en el plato de garras: G54 X0 en la cara del extremo libre, Y0 y Z0 en la línea central de A, y el modelo como un contorno de trazos.](../../../guide-pictures/first-continuous-4axis-setup.svg)

El eje de la barra es el eje X, porque el microARC 4 gira alrededor de X. El decalaje de origen G54 está en el extremo libre de la barra, en la línea central de A.

## Máquina, postprocesado y unidad

1. **Monte la máquina.** En el navegador, haga clic en la fila **Machine**. En la lista **Library**, elija `Tormach 770MX + microARC 4`.
2. **Elija el postprocesado.** En el navegador, haga clic en la fila **Post** y elija `Tormach PathPilot` en la lista.
3. **Ajuste la unidad.** En la misma página, en la fila **Program units**, elija **Inches**. Este programa empieza con `G20`.

El archivo de máquina indica cuatro cosas sobre el eje A. Compare cada una con su máquina antes de fiarse de un programa:

| En el archivo de máquina | Valor | Qué lo usa |
|---|---|---|
| Mesa giratoria A alrededor de X | `axis` 1, 0, 0 | El eje ajustado de la operación de mecanizado debe estar sobre esta línea. La letra que sale en el postprocesado es A. |
| Recorrido de A | No indicado | El archivo incluido permite que la cuenta de A avance de forma continua. No proporciona ningún límite de posición de A para la comprobación de máquina ni para el postprocesado. |
| `nose_to_axis` | 10.6 (pulgadas) | La [comprobación de volteo del cabezal divisor](@/guide/multi-axis/checks.md). Es la distancia de catálogo desde la punta del husillo hasta la línea central de A con Z en el extremo superior. |
| A `max_normal_speed` | 360 (grados por minuto) | El postprocesado limita cada giro de A a esta velocidad. Un archivo de máquina sin velocidad de A se rechaza. |

La velocidad de A de 360 grados por minuto es la velocidad que el simulador PathPilot ejecutó en los movimientos de prueba. No es una cifra de Tormach. El recorrido de A no está indicado ni en el archivo incluido ni en este proyecto de ejemplo. Esto no verifica los ajustes de PathPilot ni los cables y utillajes de la máquina. Si su máquina tiene otros valores, edite una copia del archivo de máquina: consulte [Tipos de máquina](@/guide/check-and-post/machines.md).

## Modelo, pieza en bruto y decalaje de origen

1. **Importe el modelo.** Elija **File** > **Import model…** y seleccione `examples/models/first-continuous-4axis-part.obj`. Un archivo OBJ no tiene unidad y CamCraft lee sus números como milímetros. El eje del modelo es el eje X. Su extremo libre está en X 0 y el eje pasa por Y 0, Z 0.
2. **Defina la pieza en bruto.** Abra el menú del grupo **Setup** (haga clic en su nombre, debajo de los botones) y elija {{ <icon name="tree-stock" /> }} **Stock**. Elija **Box** y **Fixed size**. Escriba **Length (X)** 2, **Width (Y)** 0.75 y **Height (Z)** 0.75, y después, en **Position and rotation**, **X center** -1, **Y center** 0 y **Z bottom** -0.375. Cada valor se aplica al salir de su campo. La caja son las 2 in de barra que sobresalen de las garras. Una pieza en bruto Cylinder siempre está orientada a lo largo de Z, por lo que no puede ser una barra a lo largo de X.
3. **Compruebe el decalaje de origen.** Haga clic en {{ <icon name="tree-wcs" /> }} **Origin**. Deje **X origin**, **Y origin** y **Z origin** en 0.

No se le indica a CamCraft dónde está la mesa giratoria. Una operación de mecanizado de mesa giratoria obtiene del modelo, mediante un ajuste, el eje de revolución, y ese eje debe estar en la línea del eje A de la máquina. El postprocesado gira después cada punto alrededor del decalaje de origen. Por lo tanto, G54 Y0 y Z0 deben estar en la línea alrededor de la cual gira la mesa. En la máquina:

- Fije G54 X0 en la cara del extremo libre de la barra.
- Busque la línea central de A en Y: palpe con el reloj comparador los dos lados de una barra redonda en el plato de garras y tome el punto medio. Fije ahí G54 Y0.
- Busque la línea central de A en Z: toque la parte superior de la barra y reste su radio, 0.375 in. Fije ahí G54 Z0. Z0 es el centro de la barra, no su parte superior.
- Compruébelo: gire A 180 grados y vuelva a palpar la barra con el reloj comparador. Si las dos lecturas son diferentes, la barra tiene descentramiento en el plato de garras, y la mitad de la diferencia es el error de su línea central.
- Ponga A a 0 donde usted quiera. Este trabajo no tiene ningún elemento que necesite un ángulo determinado, pero el primer movimiento de A del programa es absoluto.

## La herramienta

Use una fresa esférica de 1/8 in. Su punta redondeada sigue los puntos de contacto radiales de la pasada. Rotary Parallel también calcula con una fresa frontal plana o con una herramienta tórica, pero un programa así todavía no admite el postprocesado: el material que deja no se mide. Para una pieza que quiera cortar, use la herramienta de punta esférica.

Haga clic en {{ <icon name="tools" /> }} **Tools**, después en **New...** y en **New tool…**. Ponga **Type** en **Ball nose** y escriba estos valores:

| Campo | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avance (in/min) | 8 |

Elija **Add tool**. La velocidad y los avances de este proyecto son los números del ejemplo. No son una recomendación para su máquina, herramienta o material.

La ranura helicoidal es más larga que el radio de la barra, 0.375 in, porque la herramienta baja por la cara del extremo libre hasta la línea central de A. Consulte [Compruébelo](#check-it).

## La operación de mecanizado

Añada una {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** desde el grupo **Multi-axis** de la cinta de opciones. Ponga su **Tool** en `BN 1/8`, la fresa frontal esférica, y su **Source** en el modelo, `first-continuous-4axis-part`. Haga clic en **Rename**, escriba `Journal` y elija **Apply name**. Después, ajuste estos valores:

| Pestaña | Ajuste | Valor |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (desactive **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | activado |

Haga clic en {{ <icon name="act-generate" /> }} **Generate**.

Estos puntos explican los números:

- **La distancia de seguridad es un radio.** Rotary Parallel interpreta **Clearance Z** como una distancia desde el eje de la barra. 0.875 in quedan 1/2 in por fuera de la superficie exterior de la barra. La herramienta sale hasta este radio antes de que A gire entre dos pasadas.
- **Los valores de Top Z y Bottom Z incluyen la barra entera en el corte.** **Bottom Z** es el punto más bajo en el que la herramienta toca la barra tal como está colocada. Con -0.375, las pasadas dan la vuelta completa a la barra. Un Bottom Z por encima del eje limita el corte al arco superior de la barra.
- **La tolerancia y el paso lateral son gruesos.** Mantienen corto el programa (2871 líneas) para una primera ejecución. No dan una buena superficie.

Estos puntos distinguen las demás operaciones de mecanizado continuas:

- **Rotary Contour** hace cortes en anillos alrededor de una barra que está de pie sobre su eje. Rechaza una barra situada a lo largo de X y remite a Rotary Parallel.
- **Rotary Offset** hace el desbaste en anillos alrededor de la barra. Cada nivel con corte requiere dos vueltas de A. El archivo de máquina incluido ahora permite valores continuos de A, por lo que el anterior rechazo por el recorrido -360..360 ya no se aplica. Esta guía usa Rotary Parallel para su pasada de acabado. Aquí no se establece ninguna ejecución de Rotary Offset en máquina.
- Ninguna operación de mecanizado enrolla un dibujo (texto o un patrón de ranuras) alrededor de un cilindro. Consulte [4 ejes continuos](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Compruébelo

Haga clic en {{ <icon name="act-show-paths" /> }} **Paths** y observe la trayectoria de la herramienta. La imagen siguiente muestra cada movimiento del programa postprocesado, con X a lo largo de la barra y el ángulo A hacia la parte superior de la página.

![Cada movimiento del programa, desarrollado: pasadas en avance que recorren la barra con un ángulo A, giran A a través de la cara del extremo libre y vuelven con otro ángulo, con avances rápidos en el extremo del lado del plato de garras.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Los movimientos en avance hacen pasadas a lo largo de la barra. Una pasada recorre la barra con un ángulo A. En el extremo libre sobrepasa el final del modelo, gira A a través de la cara del extremo y vuelve con otro ángulo. En el extremo del lado del plato de garras, la herramienta se detiene en X-1.25, sale hasta el radio de la distancia de seguridad, gira allí A mediante avances rápidos en pasos pequeños y vuelve a entrar.

**La cara del extremo libre.** En el extremo libre, las pasadas sobrepasan el modelo en 1/16 in (el radio de la herramienta), y allí la herramienta baja por la cara del extremo hasta la línea central de A: el programa tiene movimientos en avance en X0.0625 con Z por debajo de 0. Esto es en vacío, porque la pieza en bruto termina en X0.

<a id="the-chuck-side-end-face"></a>

### La cara del extremo del lado del plato de garras

En el extremo del plato de garras, la pieza en bruto continúa 3/4 in más allá del modelo, dentro de las garras. Una pasada que bajara por esa cara del extremo sería una garganta de 1/8 in de ancho desde la superficie exterior de la barra hasta su centro, y la pieza se desprendería de la barra. Rotary Parallel lee la pieza en bruto y deja esa cara del extremo sin mecanizar. El programa no tiene ningún movimiento en avance más allá de X-1.25, y en X-1.25 la herramienta permanece en el radio del modelo. La operación de mecanizado lo indica en una nota, en milímetros:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

La regla es la siguiente. Cuando la pieza en bruto continúa más de un diámetro de herramienta más allá de un extremo del modelo, el centro de la bola no sobrepasa ese extremo del modelo. La mitad de la bola sí lo sobrepasa, y allí el corte no es más profundo que la superficie del modelo. Cuando la pieza en bruto termina con el modelo, o continúa un diámetro de herramienta o menos, la cara del extremo se corta hasta la línea central como en el extremo libre.

La operación de mecanizado tiene una segunda nota. Dice que las pasadas dan la vuelta completa a la barra, por lo que la máquina debe girar la pieza una vuelta completa de A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft solo conoce la pieza en bruto que usted define. Haga la pieza en bruto tan larga como la barra que sobresale de las garras. Si la pieza en bruto termina donde termina el modelo, CamCraft interpreta que allí se trabaja en vacío y el programa hace un corte pasante en la barra.

Al hacer el postprocesado, CamCraft ejecuta además estas comprobaciones:

- **La comprobación de máquina.** Si un archivo de máquina declara el recorrido de A, cada ángulo A debe estar dentro de ese recorrido. El archivo incluido y este ejemplo no declaran ningún recorrido de A, por lo que esta comprobación no aporta ningún límite de posición de A.
- **La comprobación radial.** La fresa se comprueba contra el modelo en busca de sobrecortes cuando se genera la operación de mecanizado.

La visualización de la pieza en bruto puede mostrar el arranque de material mientras la pieza gira. El veredicto de la pieza en bruto no evalúa un programa de mesa giratoria. Una imagen de {{ <icon name="act-simulate" /> }} **Simulate** no es una comprobación de sobrecortes. **Deviate** y el resultado del postprocesado informan de que la pieza en bruto no se ha evaluado. El resultado del postprocesado comienza así:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Esto es una declaración de que la pieza en bruto no se ha evaluado. No es un aprobado. El programa se sigue generando con el postprocesado. Consulte [Comprobaciones](@/guide/multi-axis/checks.md).

## Ejecute el postprocesado del programa

Haga clic en {{ <icon name="act-post" /> }} **Post** y guarde `first-continuous-4axis-part.nc`. El programa comienza como lo hace un programa indexado: Z va al extremo superior del recorrido, y A va a su primer ángulo en su propia línea.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Después del primer movimiento de A, Z es la distancia desde la línea central de A. La primera pasada está en Z0.3399, el radio del modelo. Un movimiento que no gira A es un movimiento `G94` normal: su palabra F son pulgadas por minuto.

### Un movimiento que gira A con X, Y y Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

El postprocesado escribe `G93` en el primer movimiento en avance que gira A junto con X, Y o Z. `G93` es el avance en tiempo inverso: la palabra F no es una velocidad. Es 1 dividido entre el tiempo del movimiento en minutos, y cada línea `G93` tiene su propia palabra F.

- `F7.347` es 1/7.347 de minuto, unos 8.2 segundos, para un movimiento de 1.089 in. Ese es el avance de 8 in/min de la operación de mecanizado.
- Un movimiento corto tiene una palabra F grande. `F812.641` es un movimiento de 0.07 segundos. Una palabra F grande en `G93` no es una velocidad alta.

El postprocesado usa `G93` por lo que hizo el simulador de PathPilot con el otro modo. En `G94`, `G1 X4 A180 F20` tardó 12 segundos: el control numérico aplicó F solo a la distancia en X, Y, Z, y A la acompañó en el mismo tiempo (lectura de Hub 2). Entonces, un movimiento con una distancia X, Y, Z pequeña y un giro grande de A haría girar A tan rápido como lo permita la distancia corta. Con `G93`, el postprocesado indica el tiempo de cada movimiento. El simulador aceptó `G93` y ejecutó `G93 G1 X4 A180 F5` en 12 segundos, que es 1/5 de minuto (lectura de Hub 3).

### El límite de velocidad de A y un movimiento que solo gira A

El postprocesado da a cada movimiento el mayor de dos tiempos: el tiempo que tarda la herramienta en recorrer su trayectoria de la herramienta con el avance de la operación de mecanizado, y el tiempo que tarda A en girar a la velocidad de A del archivo de máquina. El límite de la longitud de la trayectoria de la herramienta incluye la trayectoria curva respecto a la pieza entre las palabras XYZ y A redondeadas. El redondeo hace que un movimiento sea más lento, no más rápido.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Estos movimientos están en la cara extrema libre, donde la trayectoria de la herramienta es corta y el giro de A es grande. La velocidad de A determina el tiempo: de A186.086 a A183.75 hay 2.336 grados, y 2.336 x 154.109 son 360 grados por minuto.
- `G94` va en su propia línea antes de un movimiento que no es un avance `G93`.
- `G1 A182.334 F360` solo gira A. Permanece en `G94`, y su palabra F está en grados por minuto: en el simulador, `G1 A180 F360` tardó 30 segundos (lectura de Hub 4).
- `G93` está en el siguiente movimiento que gira A junto con X, Y o Z.

### A sigue contando

El mismo extracto pasa por 180 grados: A182.334, A180, A178.582. El postprocesado no escribe A-177.666 para el ángulo anterior a 180. En el simulador, desde A350, el movimiento `G1 A10 F360` hizo girar A hacia atrás 340 grados y se detuvo en 10 (lectura de Hub 1): PathPilot lee A como un simple número de grados. No vuelve a cero al llegar a 360 ni toma el camino corto. Por eso, cada palabra A es el ángulo más cercano al anterior, y la cuenta continúa más allá de 180 y de 360.

![La palabra A de cada línea del programa: se mantiene entre -85.741 y 265.687 grados; la escala del gráfico no es un límite de la máquina, y las líneas en G93 están marcadas debajo.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

En este programa, A se mantiene entre -85.741 y 265.687 grados. Se rechaza un programa que gire más allá de un límite de un archivo de máquina personalizado. El archivo suministrado no tiene ese límite de A. El postprocesado no escribe un desenrollado dentro de una operación de mecanizado.

### El final de la operación de mecanizado

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` vuelve antes del último movimiento rápido, de modo que ninguna operación de mecanizado termina en `G93`. El programa termina con Z en el extremo superior del recorrido y A en su último ángulo, 265.686. La siguiente operación de mecanizado de un programa más largo levanta Z e indica su propio primer A entre -180 y 180.

<a id="what-the-post-refuses"></a>

## Lo que el postprocesado rechaza

`tormach.cps` rechaza estos casos, indica en el mensaje de cuál se trata y no escribe ningún archivo:

| Caso | El mensaje de rechazo contiene |
|---|---|
| A cambia dentro de una misma operación de mecanizado, pero el archivo de máquina no indica ninguna velocidad de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A gira más allá del recorrido de A indicado en un archivo de máquina personalizado | `A counts on through 360 (PathPilot does not roll A over)` |
| Un arco, un ciclo fijo o un movimiento de palpador que haría girar A | `the post writes a turning A on straight G0 / G1 moves only` |
| Un movimiento que gira A desde un punto de inicio que el postprocesado no conoce | `its path and time cannot be judged` |
| Un movimiento que gira A y no se puede dividir lo bastante fino para que no se salga de su trayectoria de la herramienta | `still bows` |
| Una inclinación que un eje A alrededor de X no puede hacer (una inclinación en B o C) | `the A axis about X cannot reach it` |

La penúltima fila trata de la trayectoria de la herramienta entre dos puntos. La máquina mueve X, Y y Z en línea recta mientras A gira, por lo que la herramienta no cruza la pieza en línea recta. El postprocesado divide cada movimiento de este tipo en movimientos más cortos hasta que el error es menor que 0.0002 in. Por eso el programa tiene muchas líneas `G93` cortas.

Un rechazo no es un error de su proyecto. Indica que el postprocesado no puede escribir un programa seguro para ese caso. Consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

## Compruébelo en el simulador PathPilot

Ejecute el programa en un simulador de PathPilot antes que en la máquina. PathPilot HUB de Tormach tiene un simulador 770MX.

1. Inicie un simulador 770MX. En los ajustes de PathPilot, active el 4.º eje. Los cuatro movimientos de prueba se ejecutaron con PathPilot v2.14.4 y el tipo de 4.º eje `4" 4th Axis`. Los documentos del microARC 4 de Tormach indican los pasos para la máquina.
2. Introduzca T1 en la tabla de herramientas, con una longitud.
3. Ajuste G54 de modo que el programa tenga espacio: Z0 es la línea de centro de A, y la herramienta baja desde Z0.875 hasta un poco por debajo de Z0.
4. Cargue `first-continuous-4axis-part.nc` y ejecútelo.

Compruebe estos puntos. Para comunicar un resultado, abra una incidencia nueva con las versiones de CamCraft y PathPilot, el programa utilizado y lo que observó:

- El programa se carga sin ningún error en una línea `G93` o `G94`, y se ejecuta hasta `M30`.
- En la línea 2686, la posición de A es 180. En las líneas anteriores, A es 183.75 y 182.334. En las líneas siguientes baja a 178.582 y 176.25. No pasa por 0.
- La posición de A se mantiene entre -85.741 y 265.687.
- La línea 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, tarda unos 8 segundos.
- Después del programa, el control numérico está en `G94`.

## En la máquina: bloque a bloque y después un corte en vacío

El simulador no muestra su plato de garras, la longitud de su herramienta ni el sentido en que gira su mesa. Ajuste el decalaje de origen con la barra en el plato de garras, como se indica arriba. Después retire la barra y realice estos pasos en el orden indicado.

1. **Compruebe el sentido de A.** Ponga una barra o un puntero en el plato de garras solo para este paso. En MDI, con la herramienta bien alejada, ejecute `G0 A90` desde A0. El lado que estaba hacia usted (el frontal) debe quedar arriba. Si es la parte trasera la que sube, deténgase: el sentido está invertido para este postprocesado. No ejecute el programa.
2. **Vacíe el plato de garras.** El programa va a X-1.25, y las garras están en X-2. Asegúrese de que la tuerca de la pinza no choque con el cuerpo del plato de garras ni con las garras en esa X con la herramienta en el radio de la barra.
3. **Conozca su posición G30.** El cambio de herramienta va a la posición G30 guardada, y A puede girar allí. Mantenga la Z de G30 guardada en el extremo superior del recorrido.
4. **Ejecute el inicio bloque a bloque.** Ajuste a un valor bajo los correctores de avance y de avance rápido. Avance paso a paso por las líneas hasta la primera línea `G93` (línea 255). Vigile que `G53 G0 Z0` levante Z antes de `G0 A44.604`, y que cada movimiento rápido entre dos pasadas esté en Z0.875.
5. **Ejecute en vacío todo el programa.** Mantenga el plato de garras vacío y los correctores en un valor bajo, con una mano en el paro de avance. Observe que la posición de A pase por 180 cerca de la línea 2686 sin ningún salto.
6. **Corte solo después de un buen corte en vacío.** Si alguno de los pasos anteriores no fue como se describe, deténgase: no ponga una barra en el plato de garras para este programa.

Si todos los pasos son como se describen, su máquina lee A continuo, `G93` y `G94` tal como los escribe el postprocesado. Anote la versión de PathPilot y el resultado en una incidencia nueva, con la versión de CamCraft y el programa utilizado.

## Antes de cortar la barra

El programa deja sin mecanizar la cara extrema del lado del plato de garras, por lo que no hace un corte pasante en la barra. Todavía no se ha cortado en una máquina ningún programa continuo completo. Estos puntos quedan bajo su responsabilidad:

- La pieza en bruto del proyecto debe ser la barra que está en el plato de garras: 3/4 in de diámetro, 2 in fuera de las garras, con su extremo libre en G54 X0. Con una barra más larga o más gruesa, cambie la pieza en bruto y vuelva a generar.
- La pasada quita 0.035 in del radio de la barra en un solo corte. Una pasada que empieza en X-1.25 comienza profundizando en la piel de la barra.
- La velocidad y los avances son los valores del ejemplo. No son una recomendación.
- Haga el primer corte con los correctores en un valor bajo y una mano en el paro de avance.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
