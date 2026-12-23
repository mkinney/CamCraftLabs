+++
title = "Su primera pieza en router"
description = "Programe una pieza de tablero en la Sienci AltMill 4x4 (grblHAL) y prepare la salida para los routers de taller RichAuto DSP A11."
weight = 5
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta guía recorre un trabajo en router CNC con material en tablero, desde la preparación de la pieza en bruto hasta un archivo `.nc` verificado, con el perfil de máquina **Sienci AltMill 4x4** de CamCraft y el postprocesado integrado **grblHAL** (`assets/posts/grblhal.cps`), además de notas de taller para los routers portátiles **RichAuto DSP A11**.

Proyecto complementario del repositorio: `examples/first-router-part.camproj` (placa de soporte de `140 × 100 × 12 mm` centrada en una pieza en bruto en tablero de `200 × 160 × 12 mm`). Puede abrirlo en la aplicación con **Open**, o ejecutarlo sin interfaz gráfica mediante la [guía de la CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Recorrido guiado: de un dibujo 2D a un programa de router

Las secciones siguientes explican en detalle la pieza del proyecto complementario. Los mismos pasos sirven para cualquier pieza de tablero cortada a partir de un dibujo 2D:

1. **Prepare el tablero y la máquina.** Cargue su router (por ejemplo, **Tormach 24R** o **Sienci AltMill 4x4**), defina una pieza en bruto **Box** que coincida con el espesor y las medidas de su tablero en la página **Stock**, e importe su perfil DXF 2D sobre la cara superior de la pieza en bruto.
2. **Corte el contorno exterior con puentes de sujeción.** Añada una operación de mecanizado **2D Contour** (contorneado) en la cadena del perfil exterior, elija una fresa frontal plana (por ejemplo, `EM-0400-2FL`) y, en la pestaña **Passes**, ajuste **Tab count**, **Tab width** y **Tab height** para que la pieza quede sujeta a la lámina en la pasada del fondo. Los puentes de sujeción están activados cuando `Tab count` es mayor que `0`; no hay un interruptor aparte. Haga clic en **Generate** e inspeccione la trayectoria de la herramienta en la ventana gráfica.
3. **Postprocesado y corte en vacío.** Haga clic en **Post** para escribir el archivo de código G para el controlador de su router. Haga siempre una prueba de corte en vacío, en seco, por encima del tablero mártir antes de cortar material.

## Máquina, pieza en bruto en lámina y esquina G54

1. **Seleccione el perfil de router y el postprocesado.** Abra el selector de máquinas y elija **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, husillo `1200–24000 RPM`). Ajuste el postprocesado a **grblHAL** (`grblhal.cps`). Consulte [Máquinas](@/guide/check-and-post/machines.md) para ver cómo CamCraft modela los routers dentro del tipo de máquina `mill`.
2. **Defina la pieza en bruto en lámina (`Setup > Stock`).** Use una pieza en bruto `Box` de `200 × 160 × 12 mm` alrededor del modelo de `140 × 100 × 12 mm`. Esto deja un borde de sujeción de `30 mm` en los cuatro lados para bridas perimetrales, tornillos de latón o cinta de doble cara sobre su tablero mártir de MDF.
3. **Modele las bridas si están cerca de un corte.** CamCraft todavía no tiene un generador específico de tablero mártir, mesa de vacío ni bridas para routers: modele las bridas físicas como utillajes (consulte [Sujeción de la pieza](@/guide/set-up/workholding.md)) o mantenga la altura para retirar la herramienta con margen de seguridad por encima de las cabezas de los elementos de fijación.
4. **Defina un decalaje de origen en una esquina (`G54`).** En **Setup > Origin**, coloque `G54` en la **esquina superior delantera izquierda** de la pieza en bruto en lámina (`X = -100`, `Y = -80`, `Z = 12` en coordenadas del documento). En el código G postprocesado (`G54`), todas las coordenadas X/Y se mantienen positivas dentro de `0..200 mm × 0..160 mm`. Las profundidades de corte son negativas respecto a la cara superior de la lámina: el contorneado llega a `-12 mm` y la broca llega a `-14.803 mm` para atravesar la pieza (`1 mm` más allá del diámetro completo más `1.803 mm` por la punta de broca de `118°` por debajo de la pieza en bruto de `12 mm`). Esto coincide con una placa de palpado Z de esquina o un disco de punto cero apoyado sobre la lámina. Consulte [Unidades y coordenadas](@/guide/reference/units-and-coordinates.md) para más información sobre la orientación del sistema de coordenadas de pieza.

## Selección de herramientas (fresa frontal plana y broca)

Abra **Setup > Tools** y añada dos herramientas de corte del catálogo:

- **Fresa frontal plana (`EM-0600-4FL`):** diámetro `6 mm`, radio de la esquina `0 mm`, longitud de corte `15 mm`, diámetro del mango `8 mm`, `9500 RPM`, avance `1800 mm/min`. El extremo plano corta el fondo de la cajera y el perfil exterior con la misma herramienta. Compare siempre la longitud de corte útil con el espesor de la lámina antes de cortar el perfil: aquí, los filos de `15 mm` superan con margen la lámina de `12 mm`, mientras que una lámina de `18 mm` empujaría el mango más ancho de `8 mm` contra la pared de la pieza en bruto sin cortar y provocaría un rechazo por alcance.
- **Broca (`DR-0600`):** broca helicoidal de `6 mm` (longitud de corte `18 mm`, `7500 RPM`, avance `620 mm/min`) para los cuatro agujeros de montaje de `Ø6.2 mm` en las esquinas. La broca helicoidal hace los agujeros pasantes antes de que los cortes de fresado aflojen la pieza.

En madera seca, MDF o contrachapado, ajuste **Coolant = Off** en cada operación de mecanizado para que el postprocesado no active el refrigerante por inundación (`M8`). Consulte [Herramientas](@/guide/set-up/tools.md) y [Amarres](@/guide/set-up/setups.md).

## Orden de operaciones de corte y operaciones de mecanizado

Ordene las operaciones de mecanizado de dentro hacia fuera para que la lámina circundante siga sujetando la pieza con rigidez hasta el último corte (consulte [Orden de operaciones de mecanizado](@/guide/check-and-post/order-of-operations.md) y [Operaciones de mecanizado 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Haga clic en **Detect holes** sobre `router-part` para incluir los cuatro agujeros pasantes mientras la lámina está completamente intacta. Deje **Cycle** en `Auto` (`grblhal.cps` postprocesa un taladrado por picoteo con rotura de viruta `G73` cuando se define un picoteo de `4 mm`), **Clearance** en `Top of stock + 15 mm`, **Retract** en `Top of stock + 5 mm` y **Coolant = Off**. Los agujeros pasantes detectados incluyen un sobrepaso de salida de `1 mm` más allá del diámetro completo (más la punta de broca de `118°`, de `1.803 mm`) por debajo de la pieza en bruto de `12 mm`: el fondo de taladrado postprocesado es `-14.803 mm` en `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` para el primer agujero). Compruebe esta profundidad antes de ejecutar el taladrado.
2. **`2D Pocket1` (2D tab > Pocket).** Seleccione la cara del fondo del rebaje central de `50 × 30 × 4 mm` usando `EM-0600-4FL`. Use la estrategia `Waterline`, **Entry = Helix** (radio de la hélice de `1.2 mm`), una separación entre pasadas de `3 mm`, una profundidad de pasada de `2 mm`, un avance de penetración de `400 mm/min` y **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — la última, con puentes de sujeción).** Seleccione las cadenas de aristas inferiores exteriores de `router-part` usando la misma fresa frontal plana `EM-0600-4FL`, de modo que `Drill` -> `Pocket` -> `Contour` requiera un solo cambio manual de herramienta (`T1 M6` -> `T2 M6`):
   - Mantenga **Side = Outside** y la compensación del radio de la fresa **In computer** (`G40`).
   - Ajuste **Top** en `Top of stock (0 mm)`, **Bottom** en `Bottom of stock (0 mm)` y **Stepdown** en `4 mm` (tres pasadas en profundidad: `-4`, `-8`, `-12 mm`).
   - En la pestaña **Passes**, configure los puentes de sujeción: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. En la pasada final a profundidad completa, la fresa salva cuatro puentes de `8 mm` en el perímetro para que el soporte terminado permanezca sujeto a la lámina en lugar de soltarse contra la herramienta.

## Simular, comprobar las distancias de seguridad y postprocesar a `.nc`

Haga clic en **Simulate**, recorra `Drill1` -> `2D Pocket1` -> `2D Contour1` y revise **Deviate**:

- Verifique que hay `0` sobrecortes y confirme que los cuatro puentes de sujeción del perímetro siguen unidos al sobrante exterior de la lámina.
- Pequeños redondeos de `3 mm` en las esquinas interiores quedan sin cortar dentro de las esquinas vivas de `90°` de la cajera (material sobrante que deja una fresa frontal circular de `6 mm`, no un sobrecorte).
- Compruebe la distancia de seguridad tanto del contorneado (`-12 mm` Z en `G54`) como de la salida de la broca (`-14.803 mm` Z: `1 mm` más allá del diámetro completo más la punta de broca de `1.803 mm` por debajo de la pieza en bruto de `12 mm`). Confirme que el tablero mártir admite esta penetración y que todos los tornillos y demás elementos de fijación quedan fuera de las trayectorias de la herramienta del taladrado y del contorneado en toda su profundidad de corte.

Haga clic en **Post** (con **grblHAL** seleccionado) para escribir `first-router-part.nc`. Un programa válido empieza con la cabecera métrica de `grblhal.cps`, sube mediante `G53 G0 Z0` antes de cada `T<n> M6`, ejecuta `G54`, el picoteo `G73` para `Drill1`, la entrada helicoidal para `2D Pocket1` y las pasadas perimetrales con puentes de sujeción para `2D Contour1`, y termina limpiamente con `G53 G0 Z0` / `M30` (y no emite líneas `G43`, `G49` ni `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Rechazos habituales en routers

Varias barreras de seguridad protegen los trabajos de router antes de que se escriba un archivo `.nc` (consulte [Postprocesado y verificación](@/guide/check-and-post/posting.md) y [Referencia de rechazos](@/guide/reference/refusals.md)):

- **Compensación del radio de la fresa `G41` / `G42`:** `grblhal.cps` rechaza la compensación del radio en el control numérico o por desgaste, y el mensaje la nombra (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Mantenga seleccionado **In computer**.
- **Roscado rígido (`G84`):** `grblhal.cps` rechaza los ciclos fijos de roscado con macho `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Faltan las alturas de distancia de seguridad o para retirar la herramienta / `AfterOperation::Home`:** `grblhal.cps` rechaza una operación de mecanizado sin un plano de distancia de seguridad o un plano para retirar la herramienta indicados, y rechaza una acción `Home` después de una operación de mecanizado.
- **Límites de la velocidad del husillo:** los valores de RPM superiores a `24000` (o los valores negativos o no finitos) se rechazan según el rango del husillo de `Sienci AltMill 4x4`.
- **Palpado en grblHAL:** `grblhal.cps` rechaza las operaciones de mecanizado de palpado.
- **Alcance del mango y colisiones con la mesa o el utillaje:** los recortes profundos que superen la `flute_len` útil con un mango más grande, o las trayectorias de la herramienta que colisionen con utillajes o con el límite del recorrido en Z, no superan la verificación e impiden el postprocesado.

## Routers de taller con RichAuto DSP A11

CamCraft incluye el postprocesado específico `richauto.cps` para **RichAuto DSP A11**. Escribe archivos métricos `.mmg`. Los perfiles de máquina Laguna y Grizzly todavía no se incluyen; configure y compruebe un archivo de máquina para su router. El programa grblHAL anterior no es un programa RichAuto.

El postprocesado RichAuto usa por defecto una herramienta por programa. Un cambio manual dentro de un programa requiere la opción de postprocesado `ReadT`, un mando de mano configurado en Read T y un archivo de máquina que declare cambios de herramienta manuales. Siga estas prácticas de preparación del controlador tomadas de los manuales de operador OEM públicos de RichAuto DSP A11:

- **Formato de la memoria USB (`FAT16` / `FAT32`) y nombres de archivo `8.3`:** formatee la unidad flash USB como **`FAT32`** (o `FAT16`; las unidades de `2–8 GB` suelen ser las más fiables; evite exFAT o NTFS) y nombre todos los archivos con nombres ASCII en mayúsculas, sin espacios y que cumplan estrictamente el formato **`8.3`** (por ejemplo, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Copie los programas de más de unos cientos de kilobytes desde `U-Disk` a la memoria interna del DSP (`512 MB`) antes de pulsar inicio, para que una desconexión del USB no pueda detener el movimiento en mitad del corte.
- **Compruebe `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Ajuste **`AbsCntr = Off`** para que se usen centros de arco incrementales (`I`/`J`, de acuerdo con `G91.1`) en lugar de interpretar `I`/`J` como coordenadas absolutas del centro, lo que deforma los arcos pequeños y los convierte en grandes círculos.
  - Compruebe `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` y `Ign G40` frente al cableado de su router antes de cortar la pieza en bruto.
- **Calibre su disco de palpado Z (`C.A.D Thickness`):** mida con un calibre la altura en milímetros del disco de palpado de aluminio o latón y guarde esa cifra exacta en **`MENU -> Machine Setup -> C.A.D Thickness`**. Desplace X e Y en modo manual hasta la esquina delantera izquierda de su lámina (`G54` `(0, 0)`) y pulse **`XY→0`** para fijar el origen de trabajo X/Y. **`ORIGIN/OK`** vuelve al origen de trabajo existente; no fija el origen. Consulte el [manual OEM de RichAuto A11, apartados 2.3 y 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Coloque el disco plano sobre la superficie de la lámina, debajo de la herramienta (conecte la pinza de masa si es necesario), y pulse **`ON/OFF + MENU`** para poner a punto cero Z automáticamente (o toque usando una hoja de papel como galga y ponga Z a punto cero manualmente).
- **Use un archivo `.mmg` por cada herramienta de corte con los ajustes de postprocesado predeterminados.** Suprima en CamCraft las operaciones de mecanizado de la otra herramienta, seleccione el postprocesado RichAuto DSP A11 y postprocese un archivo de **una sola herramienta** por cada herramienta de corte: `DRILL1.MMG` para `DR-0600` y después `MILL1.MMG` para `EM-0600-4FL`. Compruebe el programa y los ajustes del mando de mano para el origen de trabajo y la distancia de seguridad previstos antes de un **corte en vacío** por encima de la pieza de trabajo. Las condiciones para un cambio manual dentro de un mismo programa se indican arriba.

## Lista de capturas de pantalla pendientes

Está disponible la captura de la interfaz sin pantalla (headless). Todavía hay que capturar y comprobar las siguientes imágenes de la guía:

- Caja de la pieza en bruto (`200 × 160 × 12 mm`), modelo del soporte y origen `G54` delantero izquierdo
- Rampa helicoidal y pasadas concéntricas waterline de `2D Pocket1` dentro del rebaje central
- Trayectoria de la herramienta perimetral de `2D Contour1` que muestra los cuatro puentes de sujeción de `8 mm` en la última pasada
- Vista de arranque de material en `Simulate` + `Deviate` del soporte terminado con puentes de sujeción

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
