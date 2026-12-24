+++
title = "Electroerosión por hilo y por penetración"
description = "Las operaciones de mecanizado Wire Contour (contorneado con hilo), Sinker Burn y Sinker Side Burn: la máquina de electroerosión y las condiciones que necesitan, sus ajustes y valores predeterminados, y los rechazos que es más probable que encuentre."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página es la referencia de los tipos de electroerosión de la cinta de [operaciones de mecanizado](@/guide/operations/_index.md): **Wire Contour**, el único tipo del grupo **Wire EDM**, y **Sinker Burn** y **Sinker Side Burn** (con el rótulo **Side Burn**), los dos tipos del grupo **Sinker EDM**. Para las pestañas en sí y lo que selecciona un clic, consulte esa página; para saber qué significa un rechazo en general, consulte [Cómo leer un rechazo](@/guide/reference/refusals.md).

Las longitudes están en mm (en pulgadas en un documento en pulgadas); los avances, en mm/min. Los tipos con hilo van primero; los tipos por penetración siguen a partir de [Electroerosión por penetración](#sinker-edm).

El azul muestra el recorrido de la operación de mecanizado; el naranja discontinuo muestra la aproximación y el movimiento para retirar la herramienta; el gris muestra la pieza de trabajo. Estos esquemas no son trayectorias de la herramienta NC generadas y no tienen escala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Corte por hilo: la máquina, el hilo y el postprocesado

**Una máquina de corte por hilo.** El contorneado con hilo (Wire Contour) necesita un amarre cuyo archivo de máquina declare el tipo `wire_edm`. La biblioteca incluye **Sodick ALC400G**; se indican su recorrido y su límite de conicidad. También incluye un conjunto inicial de ejemplo: tres condiciones, las alturas de las guías y el enhebrado automático (consulte **Condiciones** más abajo). Los ejemplos permiten generar un primer Wire Contour y hacer su postprocesado. No son cifras de Sodick: sustitúyalos antes del corte. Para otra máquina, proporcione un archivo con sus propios datos (las claves están en [Tipos de máquina](@/guide/check-and-post/machines.md)). El grupo **Wire EDM** de la cinta solo aparece cuando hay montada una máquina de este tipo. En cualquier otra máquina la operación de mecanizado se rechaza ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first") (una operación de mecanizado Wire Contour es trabajo de corte por hilo; la máquina del amarre es de otro tipo: monte primero una máquina de corte por hilo), y una máquina de corte por hilo, a su vez, no admite ningún otro tipo ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)") (una máquina de corte por hilo solo ejecuta operaciones de mecanizado de corte por hilo).

**Sin herramienta de biblioteca.** El hilo no es una herramienta de la biblioteca de herramientas: su diámetro y la distancia de chispa proceden de la **condición** de electroerosión de la máquina, la única fuente para ambos. Una operación de mecanizado que indica una herramienta se rechaza ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')") (una operación de mecanizado de contorneado con hilo no monta ninguna herramienta de biblioteca: el hilo es la condición de electroerosión de la máquina; deje la herramienta vacía).

**Condiciones.** El archivo de máquina enumera sus condiciones en `edm.conditions`, cada una con un `id` y, para un corte por hilo, un `gap` (por lado) y un `wire_diameter`, tomados del manual de su máquina. CamCraft solo lee esos dos números; la potencia y el lavado quedan a cargo del control numérico, que los elige según el id de la condición.

El archivo **Sodick ALC400G** incluye tres condiciones de ejemplo para un hilo de 0.25 mm: `C110` (desbaste, gap 0.04 mm), `C120` (repaso, gap 0.02 mm) y `C130` (acabado, gap 0.01 mm). Cada una tiene la nota "EXAMPLE - not a Sodick figure" (EJEMPLO: no es una cifra de Sodick). El archivo también indica alturas de guía de ejemplo (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) y `edm.awt: true`, por lo que el postprocesado Sodick escribe T91 / T90. Para sustituir los ejemplos:

1. Copie `sodick-alc400g.mch` y dé a la copia su propio nombre de modelo.
2. En `edm.conditions`, escriba una fila por cada condición de la tabla de su control numérico: su número C como `id`, su distancia de chispa por lado como `gap` y su hilo como `wire_diameter`.
3. Elimine las filas de ejemplo que su tabla no tenga.
4. Ajuste `edm.lower_guide_z` y `edm.upper_guide_z` a las alturas de sus guías. Ajuste `edm.awt` a `false` si su máquina no tiene enhebrador automático.
5. Monte la copia en el amarre. Una operación de mecanizado que indica un id de ejemplo eliminado se rechaza con un mensaje que lo nombra.

**Postprocesado y comprobaciones.** Los postprocesados integrados **Generic ISO Wire EDM** y **Sodick Wire EDM (Mark 21)** sirven para las máquinas de hilo. Un postprocesado de usuario `.cps` puede declarar `wireEdm = true`; su manifiesto y la compatibilidad con la máquina se comprueban antes del postprocesado. Consulte [Postprocesado](@/guide/check-and-post/posting.md). Los códigos y las condiciones de electroerosión de la máquina deben proceder del manual del control numérico real. El programa comprueba el ancho del corte del hilo, el perfil, el punto de enhebrado, el plan de liberación y los límites declarados de la máquina. Simulate no elimina material de la pieza en bruto en los trabajos con hilo: los juzgan las comprobaciones del hilo.

El postprocesado Sodick solo admite cortes verticales de 2 ejes. Rechaza la conicidad, los perfiles de 4 ejes, los movimientos con palabras de ángulo no admitidos y los correctores de registro H con G41/G42 en el lado del control numérico, con un mensaje que nombra la operación de mecanizado. CamCraft verifica la trayectoria de la herramienta del centro del hilo que genera, no un corrector elegido por separado en el control numérico. No se admiten los desfases de repaso sobre la misma trayectoria de la herramienta. Cuando la máquina de hilo declara su **Tank** (sumergido o no sumergido) y su **Flushing** (alto o bajo) en el editor de máquinas, el postprocesado Sodick escribe T94 / T89 y T84 / T85 después de cada enhebrado, antes de la palabra de condición; si no se indican, no se programan y se ajustan en el control numérico. Nunca se escriben las palabras de llenado del tanque, vaciado, bomba de lavado ni arrastre del hilo. La salida para Sodick sigue sin verificarse en un control numérico real.

<a id="wire-contour"></a>

## Contorneado por hilo

<!-- catalog:examples:start -->
**Casos de ejemplo**

Todavía no hay ningún caso en el catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vista superior del recorrido del hilo desde un taladro previo alrededor de un perfil de matriz.](../../../operation-paths.svg#WireContour)

**Para:** el corte pasante de un perfil en la pieza de trabajo con un hilo vertical o inclinado con conicidad. Una **matriz** conserva la abertura (el hilo va por dentro del perfil y el retal cae); un **punzón** conserva la pieza (el hilo va por fuera de ella). El corte empieza en un taladro previo, va con un movimiento de aproximación recto hasta la trayectoria de la herramienta, da una vuelta al perfil en sentido antihorario y vuelve a salir por donde entró.

**Selecciones:** el único perfil cerrado que se va a cortar, en la pestaña Geometry. Sin selección, el corte sigue la silueta pasante del modelo, que entonces debe ser un único contorno. Un tronzado abierto usa un tramo abierto que llega al borde de la pieza en bruto por ambos extremos y el lado **Left** o **Right**. **Run-out clearance** indica a qué distancia más allá de la pieza en bruto quedan el punto de enhebrado y el final de salida.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Lado | Die - el hilo va por dentro del perfil; o Punch - el hilo va por fuera del perfil |
| Geometría | Taladro previo indicado | desactivado |
| Geometría | Taladro previo X / Taladro previo Y | 0 / 0 al marcarlo por primera vez |
| Geometría | Esquinas interiores vivas con el radio del hilo | desactivado de forma predeterminada |
| Geometría | Ángulo de conicidad | 0 grados (vertical) |
| Geometría | 4 ejes (perfiles superior e inferior) | desactivado |
| Alturas | Parte superior de la pieza de trabajo | parte superior del modelo |
| Alturas | Parte inferior de la pieza de trabajo | parte inferior del modelo |
| Pasadas | Condición | (ninguna elegida) |

No hay pestaña de movimiento de aproximación / salida de la herramienta ni pestaña de avances: el movimiento de aproximación es la línea recta desde el taladro previo, y el generador del control numérico fija la velocidad de corte a partir de la condición.

**Ancho del corte.** La trayectoria de la herramienta es el centro del hilo: queda separada del perfil el radio del hilo + la distancia de chispa, en el lado que usted indique. El lado nunca se deduce de la geometría. Las notas de la trayectoria de la herramienta generada indican el lado, el desfase y sus dos términos, el ancho del corte (el doble del desfase) y el taladro previo.

**Compensación del radio.** Wire Contour tiene un modo de compensación del radio: por ordenador, por control numérico o por desgaste. Con la compensación del radio por ordenador, el postprocesado escribe la trayectoria de la herramienta del centro del hilo. Con la compensación del radio por control numérico, un postprocesado que la admita (el postprocesado Sodick LN2W) escribe el contorno de la pieza y deja que el control numérico aplique el corrector del hilo con G41 / G42. Las reglas del hilo siguen evaluando en cada modo la trayectoria de la herramienta del centro del hilo. Un postprocesado que no pueda escribir el corrector del control numérico lo rechaza con un mensaje que lo nombra.

**Alcance de las guías.** Una pieza cuyo origen está en la parte inferior de la pieza se postprocesa cuando la guía inferior está en Z0. La comprobación del alcance de las guías no interpreta el error de redondeo de coma flotante como una separación, y sus mensajes nunca muestran "-0.000".

**Taladro previo.** Escriba sus coordenadas X e Y; no se selecciona en la ventana gráfica. En una matriz es un taladro en el retal, dentro del perfil; en un punzón es un taladro o el borde de la pieza en bruto, fuera de él. En ambos casos debe estar separado del perfil más que el desfase de corte.

**Alturas.** Una sola pasada pasante a través de la pieza de trabajo. El perfil se lee en la parte superior y la trayectoria de la herramienta se programa en el plano inferior; la parte inferior debe estar por debajo de la superior.

**Condición.** La lista de condiciones ofrece las condiciones que declara la máquina montada. Una condición que la máquina ya no declara se sigue mostrando como "... (not stated by the machine)" (no declarada por la máquina) hasta que elija otra.

**Pasadas y liberación.** **Add skim** añade una pasada después del corte de desbaste. Elija la condición, la opción de inversión y la posición en la lista de cada pasada de repaso. Use los botones de mover y quitar para cambiar el orden de esas pasadas. Las pasadas de repaso no se pueden combinar con conicidad, 4 ejes, puentes de sujeción ni vaciado por descargas. **Freed piece captured** declara que un recogedor, un imán o una retención de la máquina sujeta la pieza liberada. Como alternativa, **Hold with tabs** necesita que se indiquen explícitamente la cantidad, la anchura, las posiciones en el perfil y **Tab cut-off condition**. **Burn out the pocket (no core)** elimina el interior con anillos desfasados; **Wall clearance** debe ser como mínimo igual al desfase de corte. Un plan de liberación incompleto se rechaza.

**Recubrimiento de cierre** (perfiles cerrados) prolonga el corte más allá de su punto de unión en la longitud indicada antes de la salida de la herramienta, para que no quede ninguna marca en el inicio. Una pasada de repaso usa el mismo recubrimiento. Se rechaza con puentes de sujeción, en un recorrido abierto y con una longitud negativa. En un recorrido abierto, el lado **Centre** corta una hendidura a lo largo de la línea del recorrido: el corte quema ambos lados y no se conserva ningún lado. Las pasadas de repaso también funcionan en recorridos abiertos. Cada pasada de repaso vuelve a entrar desde el vacío (movimiento en vacío) en el extremo inicial del recorrido. Una pasada de repaso invertida en un recorrido abierto se rechaza con un mensaje que la nombra.

**Conicidad.** Un **Taper angle** positivo ensancha el perfil hacia abajo desde el plano superior; uno negativo lo estrecha. La máquina debe declarar una conicidad máxima. Al pulsar Apply, se rechaza fijar una conicidad distinta de cero si falta `edm.max_taper_deg`, si el ángulo lo supera o si una máquina U/V no tiene planos de guía. Las máquinas U/V usan la geometría de sus guías. En cambio, los controles numéricos que usan una palabra de ángulo necesitan que `edm.taper_angle` indique explícitamente el sentido del ángulo positivo y la regla de esquina, además de los códigos de conicidad. CamCraft modela las reglas de esquina `mitre` y `cone`. Un movimiento de aproximación cónico que llega a una esquina se rechaza; mueva el taladro previo. Un control numérico que usa una palabra de ángulo no puede cortar perfiles superior e inferior diferentes.

**Perfiles de 4 ejes.** Seleccione un perfil superior en el plano superior y un perfil inferior en el plano inferior. Elija el emparejamiento por longitud de arco o **By sync points**, y fije **Twist tolerance**. Los pares de sincronización se pueden escribir o recoger con **Pick sync points in the viewport**: haga clic en un vértice del perfil superior y después en un vértice del perfil inferior. **Apply** guarda los pares. Un abanico puede mantener fijo un extremo mientras el otro recorre un tramo. Se rechazan los pares en orden cruzado, las generatrices idénticas y una vuelta completa ambigua en un extremo. Los recorridos abiertos separados no se unen para formar un perfil; seleccione una cara o una sola cadena cerrada de aristas.

Donde los dos perfiles giran uno respecto al otro, un hilo recto no puede quedar contenido en la superficie entre ellos: se separa de ella como máximo la tolerancia de torsión. **Stand off** indica dónde. **Only where the surface twists** (el valor predeterminado) corta a medida todos los tramos rectos y separa el hilo solo en la torsión. **The same all round** separa todos los tramos tanto como lo necesite el peor de ellos. Una torsión que necesite más que la tolerancia se rechaza en el lugar donde se produce.

**Tolerancia de verificación.** La comprobación previa al postprocesado lee las facetas del modelo. Las facetas de un modelo generado por transición (loft) sobresalen de su superficie real hasta la tolerancia de cuerda con la que se facetó el modelo, por lo que un corte de 4 ejes correcto puede interpretarse como un sobrecorte de unas pocas micras. Indique esa tolerancia como **Verify tolerance** del corte: la comprobación permite entonces que el corte entre en las facetas esa cantidad y no más, y el informe indica la lectura más profunda que admitió. 0 (el valor predeterminado) comprueba las facetas tal como están. Un sobrecorte siempre se rechaza indicando la lectura más profunda a cualquier altura, para que pueda ver si la tolerancia del modelo lo explica. El valor debe ser menor que el desfase de corte y como máximo 0.25 mm.

Un corte con un **Taper angle** se evalúa con la tolerancia de cuerda que garantiza el propio importador, 0.005 mm. Un modelo importado con fidelidad reducida nunca amplía esa tolerancia: un modelo basto hace que la comprobación sea más estricta, no más permisiva. Un modelo cuya exactitud CamCraft no conoce (un proyecto guardado antes de que CamCraft registrara la fidelidad de la retícula) se rechaza con un mensaje que nombra el modelo; vuelva a importarlo para que la comprobación disponga de una exactitud conocida.

**Esquinas interiores.** En **Geometry**, **Sharp inside corners at the wire radius** está desactivado de forma predeterminada: una esquina, ranura o cuello que el corte no pueda alcanzar se rechaza. Actívelo solo cuando el radio de esquina propio del hilo sea aceptable. La trayectoria de la herramienta mantiene el radio del hilo + la distancia de chispa en una esquina interior viva, y sus notas indican el mayor resto sin cortar y su ubicación. Por ejemplo, un hilo de 0.25 mm con una distancia de chispa de 0.02 mm deja un radio de esquina de 0.145 mm. Esta concesión admite esquinas vivas de 60 degrees o más; no admite cualquier ranura estrecha ni las esquinas agudas. Un rechazo que diga "even with sharp inside corners stated" (incluso con las esquinas interiores vivas declaradas) significa que el sobrante supera ese radio del hilo + distancia. Abra la esquina al menos a 60 degrees, aplíquele un redondeo en el modelo o elija una condición de hilo más fino.

La nota también nombra las entallas estrechas: una entalla poco profunda o una ranura más estrecha que el doble del radio del hilo + distancia queda sin cortar, y la nota lo indica con esa anchura. Con pasadas de repaso, la nota indica lo que deja la última pasada, porque ninguna pasada queda más cerca del perfil que la última; termina con "(after the last pass, skim N)" (después de la última pasada, repaso N) y sustituye a la nota de la pasada de desbaste.

<a id="agie-wire-edm-agievision"></a>

## Corte por hilo Agie (AgieVision)

Monte la **AGIECUT Classic 2S (template)** y configúrela para la máquina instalada. En los ajustes **EDM** de la máquina, añada la condición de desbaste `AGIE_QN2` para acero para matrices de trabajo en frío (material 0001) e hilo Berco Cut de 0.25 mm. Fije la distancia de vista previa en 0.005 mm. Use una pieza en bruto rectangular dentro del campo XY de 350 × 250 mm, con el primer origen de pieza, sin rotación, en la parte superior de la pieza en bruto. La distancia de vista previa sitúa el hilo en CamCraft. El control numérico usa su propia tecnología para aplicar el desfase al contorno nominal.

Genere un **Wire Contour** vertical y seleccione **Corte por hilo Agie (AgieVision)** en **Post**. Elija **One program** y un directorio de trabajo nuevo. Ajuste **Separation cut length (mm)** a 1.0 para cortes cerrados y a 0 para un tronzado abierto. El trabajo se abre con cero pasos de erosión. Mantenga juntos sus archivos ISO, SBR y SBL. Revise la calidad efectiva y asigne en el control numérico la tecnología TECCUT correspondiente. Compruebe en FORMALCHECK y GRAFICHECK el origen de pieza, el recorrido y los correctores reales antes de cortar. Compruebe la separación y el apoyo de cada pieza liberada en los cortes cerrados.

### Espesor de la pieza en bruto y desfases para QN2

Para un punzón modelado, QN2 admite los espesores medidos de pieza en bruto que se indican a continuación. La matriz, el tronzado recto, el grupo de dos punzones y el punzón de arcos DXF requieren cada uno una pieza en bruto de 20 mm. Las cotas de la tabla están en milímetros.

| Espesor de la pieza en bruto | Desbaste | Repaso 1 | Repaso 2 | Repaso 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft usa el desfase de desbaste medido para el espesor seleccionado para comprobar las esquinas. El margen de cara recta incluye el radio del hilo y se le aplica un redondeo hacia arriba hasta 0.4 mm con estos espesores. Las esquinas exteriores vivas pueden requerir más espacio. El postprocesado rechaza los espesores que no figuran en la tabla.

### Punzón modelado con esquinas interiores

Use un solo sólido cerrado y vertical con extremos planos en los planos de la pieza en bruto. Seleccione el punzón completo y ponga **Side** en **Punch**. Confirme **Freed piece captured**. Sitúe el taladro de enhebrado completo de 2 mm en el desperdicio, dentro de la pieza en bruto. El movimiento de aproximación perpendicular necesita al menos 3 mm desde el taladro y al menos 3 mm de cara recta a cada lado de la entrada.

Una muesca hacia dentro puede admitirse si el desfase de desbaste llega a cada esquina nominal con una tolerancia de 0.002 mm. CamCraft comprueba además que en cada segmento quepan sus uniones de esquina y que el hilo, en su barrido, no toque las caras no adyacentes. Rechaza una muesca demasiado estrecha o un punzón sin un movimiento de aproximación despejado desde una cara exterior.

### Abertura pasante convexa

En **Geometry**, seleccione todo el borde superior de una abertura pasante convexa en una placa vertical de 20 mm y ajuste **Side** a **Die**. Confirme **Freed piece captured** cuando el amarre sujete el retal. CamCraft coteja el borde seleccionado con la abertura de altura completa y rechaza un fondo ciego, un borde incompleto o el borde exterior de la placa.

Sitúe el agujero de enhebrado de 2 mm completo dentro de la abertura. El movimiento de aproximación debe llegar a una pared recta desde el interior de la abertura sin tocar las demás paredes. CamCraft comprueba la placa retenida y el alcance en las esquinas con el desfase de desbaste de 0.245 mm. Una esquina en ángulo recto no supera la comprobación de alcance. El trabajo indica el lado de matriz, por lo que el control numérico aplica el desfase hacia el interior de la abertura.

### Corte de separación recto y abierto

En **Geometry**, seleccione una arista recta, paralela a X o a Y, del sólido retenido de altura completa que llegue a caras opuestas de una pieza en bruto de 20 mm. Elija **Left** o **Right** para situar el ancho del corte en el lado del desperdicio y desmarque **Start hole stated**. Ajuste **Run-out clearance** a un máximo de 3.6 mm.

En **Passes**, confirme **Both pieces clamped through all passes** y **Stock centered in installed XY travel**. El postprocesado prolonga el corte 4 mm en vacío en cada extremo y coloca puntos de entrada y de salida separados, a 3 mm hacia el lado del desperdicio. Comprueba las esquinas de la pieza en bruto y el recorrido con el desfase de desbaste y el radio del hilo. El amarre registra el lado elegido y dos puntos finales en vacío, con separación cero.

### Dos punzones en un trabajo

Use dos operaciones de mecanizado **Wire Contour** en la misma pieza en bruto de 20 mm y el mismo amarre. Seleccione un punzón completo distinto para cada operación de mecanizado. Use el mismo hilo y la misma condición QN2. Indique el agujero de enhebrado y confirme la captura de cada punzón. Las zonas de corte deben tener una separación libre a lo largo de X o de Y. Cada zona incluye el punzón, su agujero y su movimiento de aproximación, la esquina de desbaste más alejada y el radio del hilo. CamCraft rechaza el trabajo entero si las zonas no se pueden separar a lo largo de ninguno de los dos ejes.

Use un nombre de trabajo de hasta siete letras mayúsculas o dígitos que empiece por una letra. El trabajo tiene dos objetos ISO, un SBR y un SBL. En el control numérico, asigne la tecnología a cada mecanizado (work) y compruebe la secuencia de liberación de cada uno.

### Punzón DXF circular u oblongo (racetrack)

Importe un DXF, colóquelo en la cara superior de la pieza en bruto y seleccione en **Geometry** una cadena cerrada para un **Punch** vertical capturado. Use una pieza en bruto de 20 mm y QN2. Un círculo necesita un radio de 6 a 15 mm y un movimiento de aproximación radial horizontal o vertical. Un contorno oblongo necesita dos semicírculos tangentes iguales y dos lados rectos paralelos a X o a Y, cada uno de al menos 6 mm de longitud. Coloque el agujero a un mínimo de 3 mm del perfil y entre en el contorno oblongo por un lado recto con al menos 3 mm de pared recta a cada lado de la entrada.

El postprocesado exige que los centros, los radios y los puntos finales estén en la cuadrícula ISO de cinco decimales. Comprueba que el corte de desbaste no toque el resto del dibujo y que quede dentro de la pieza en bruto. La vista previa usa un polígono alrededor de los arcos. El objeto ISO de AgieVision escribe arcos `G03` nominales en sentido antihorario con centros incrementales `I` y `J`.

### Solicitar CCB035 para un punzón

Para un punzón poligonal cerrado en acero de 20 mm con hilo Berco Cut de 0.25 mm, añada la condición de desbaste `AGIE_BERCO_RA035` con la misma separación de vista previa de 0.005 mm y selecciónela en **Passes**. El trabajo solicita **CCB035** con Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm y la opción de velocidad activada. Se abre con cero pasos de erosión. Con esta condición se rechazan otros espesores, las aberturas de matriz, los cortes abiertos, los grupos de punzones y los punzones de arcos DXF.

Antes de asignar la tecnología, compruebe que TECCUT muestre `TYPE:VS` y preseleccione `estbca25nsn060b035020`. Compruebe los cinco desfases en este orden: 0.234, 0.189, 0.154, 0.139 y 0.129 mm. CamCraft usa el primer desfase para sus comprobaciones de holgura en desbaste. Deténgase si la tecnología o los desfases difieren. Ra 0.35 µm es un acabado de superficie solicitado.

### Solicitar Cobra Cut D 0.25 mm para un punzón de 40 mm

Para un punzón poligonal cerrado en acero de 40 mm con hilo Cobra Cut D de 0.25 mm, añada la condición de desbaste `AGIE_COBRA_RA030` (calidad **CCD030**, Ra 0.30 µm, 4 pasadas) o `AGIE_COBRA_RA070` (calidad **CCD070**, Ra 0.70 µm, 3 pasadas) con la misma separación de vista previa de 0.005 mm. Tanto la pieza como el mecanizado (work) establecen el hilo Cobra. Compruebe los desfases en este orden: 0.250, 0.170, 0.145 y 0.135 mm para CCD030; 0.245, 0.165 y 0.140 mm para CCD070. Con estas condiciones se rechazan otros espesores, las aberturas de matriz, los cortes abiertos, los grupos de punzones y los punzones de arcos DXF.

### Inspección nominal para Classic Cut 2S

Use **Setup → Post → Agie nominal inspection** para crear un amarre de inspección a partir de una abertura DXF cerrada. Use una pieza en bruto de referencia de 10 mm con el punto cero Z de la pieza en su cara superior y una herramienta de hilo de 0.25 mm. Indique el centro de un agujero de enhebrado de 3 mm que quepa por completo dentro de la abertura. Seleccione la operación de mecanizado guardada y use **Export Agie inspection setup**.

La exportación de AgieVision contiene la geometría nominal y cero pasos de trabajo. Úsela para inspeccionar la geometría en el control numérico. Consulte el [procedimiento de exportación de inspección](@/guide/automate/mcp.md#agie-nominal-inspection) para ver los comandos de CLI y MCP y los mensajes de comprobación del control numérico.

## Rechazos del contorneado por hilo

Al pulsar **Apply** o al crear la operación, sobre la condición:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (un contorneado por hilo necesita una máquina de corte por hilo montada en su amarre; las condiciones EDM de la máquina indican el diámetro del hilo y la distancia de chispa);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (el contorneado por hilo no nombra ninguna condición EDM): elija una en la pestaña de pasadas (Passes); "it states none - add edm.conditions to the machine file" significa que el archivo de máquina no enumera ninguna;
- "machine ... states no EDM condition \"...\" (it states ...)": el identificador no está en el archivo de máquina;
- "machine ...: EDM condition \"...\" states no gap" (o "no wire_diameter"): añada a esa condición el número que falta.

Al pulsar **Generate**, sobre la geometría y el taladro previo (cada mensaje empieza por "wire contour:" (contorneado por hilo)):

- "no profile to cut" (no hay ningún perfil para el corte);
- Un perfil abierto con el lado Die o Punch: use Left o Right para un corte abierto admitido. Varios perfiles cerrados necesitan operaciones de mecanizado e inicios independientes.
- "the profile crosses itself - a wire path cannot cross its own kerf" (el perfil se cruza consigo mismo: la trayectoria de la herramienta de hilo no puede cruzar su propio ancho del corte);
- Un perfil sin área, o un cuello, una ranura o una esquina interior más estrechos de lo que permite el ancho del corte: corrija el perfil o use una condición de hilo más fino.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (no se indica ningún taladro previo: el corte de un perfil cerrado parte de un punto de enhebrado; el hilo no se puede enhebrar a través de material sólido): marque **Start hole stated** e indique X e Y;
- Un taladro previo sobre la trayectoria de la herramienta o dentro del desfase de su ancho del corte: aleje el taladro del perfil. En una matriz se enhebra dentro del retal; en un punzón se enhebra fuera de la pieza que se conserva.
- "the workpiece's bottom (...) does not stand below its top (...)" (la cara inferior de la pieza de trabajo no queda por debajo de su cara superior).

Se puede hacer clic en un mensaje que nombra un lugar para encuadrarlo. Para otros mensajes, consulte [Solución de problemas](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## EDM por penetración

Una máquina de electroerosión por penetración (die-sink) erosiona una cavidad haciendo avanzar un electrodo con forma hacia abajo, a lo largo de Z, hacia el interior de la pieza de trabajo; la cara del electrodo se copia en la pieza, mayor en una distancia de chispa. CamCraft incluye dos tipos de penetración: **Sinker Burn**, una profundización hasta la profundidad indicada (con orbitado opcional en el fondo), y **Sinker Side Burn**, la misma profundización seguida de un movimiento lateral que empuja una pared hacia fuera.

**Una máquina de electroerosión por penetración.** Ambos tipos necesitan un amarre cuyo archivo de máquina declare el tipo `sinker_edm`, y ese archivo debe indicar un eje Z ("Z axis: required for a sinker EDM machine"). No se incluye ningún archivo de máquina de penetración. El grupo **Sinker EDM** de la cinta de opciones solo aparece cuando hay montada una máquina de este tipo. En cualquier otra máquina, la operación de mecanizado se rechaza ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), y una máquina de electroerosión por penetración no admite trabajos de fresado, torneado, plasma ni hilo.

**El electrodo es una herramienta de la biblioteca.** A diferencia del hilo, el electrodo es una herramienta del tipo **Sinker electrode** en la biblioteca de herramientas. Su cara puede ser un bloque rectangular de esquinas vivas o un contorno cerrado extruido a lo largo de Z. El comando MCP `electrode_from_faces` deriva un electrodo a partir de las caras de la cavidad, incluidas cajeras redondeadas, formas en L y rectángulos girados. Use `list_features` para identificar el fondo horizontal y todas las paredes verticales planas. Indique esas selecciones, un `undersize` o un identificador `condition` de máquina (no ambos), el `stub` del portaherramientas y el desfase `pickup`. Un radio `orbit` opcional también reduce el contorno del electrodo. La comprobación de la erosión aplica a la cara derivada la distancia de chispa de la condición. En la página de la herramienta:

| Campo de la herramienta | Significado |
|---|---|
| Tamaño X del electrodo | el tamaño a lo largo de X de la cara que erosiona |
| Tamaño Y del electrodo | el tamaño a lo largo de Y de la cara que erosiona |
| Longitud de corte | la longitud del electrodo por debajo del portaherramientas: la máxima profundidad a la que puede erosionar sin enterrar su portaherramientas |
| Longitud del mango | el desfase de la toma de referencia, desde la cara superior del electrodo hasta la toma de referencia desde la que el control numérico lo mide |

En un electrodo definido por un cuerpo, X e Y son las extensiones del contorno. El proyecto y la biblioteca de herramientas conservan ese contorno; se rechaza cambiar una medida sin un contorno que coincida. La vista previa de la herramienta sigue siendo rectangular, por lo que no muestra la sección real del cuerpo.

Un electrodo no hace girar ningún husillo, así que sus rpm son 0 y no tiene radio de la esquina. La herramienta se rechaza cuando indica otra cosa:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (un electrodo de penetración no hace girar ningún husillo; sus rpm deben ser cero);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (un electrodo de penetración indica su medida en Y en su anchura; su diámetro es la medida en X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (la cara de un electrodo de penetración tiene las esquinas vivas; no se modela un radio de la esquina).

Una operación de mecanizado por penetración solo monta un electrodo de penetración, y ningún otro tipo de operación lo monta: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (no hay ningún electrodo de penetración entre las herramientas; una operación Sinker Burn realiza el corte con uno; añádalo a la biblioteca de herramientas), o "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (una operación Sinker Burn realiza el corte con un electrodo de penetración).

**Condiciones.** El archivo de máquina enumera sus condiciones en `edm.conditions`, como en el caso del corte por hilo. Una condición de penetración indica un `gap` (la distancia de chispa por lado, mayor que 0 y como máximo 0.5 mm) y puede indicar un `undersize` (la submedida del electrodo por lado que requiere, como máximo 1 mm y no menor que la distancia de chispa); nunca indica un `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine", es decir, es un campo de hilo y esta es una máquina de EDM por penetración). La erosión solo lee la distancia de chispa: la punta del electrodo se detiene a esa distancia por encima del fondo de erosión.

**Órbitas.** Una operación Sinker Burn puede orbitar en el fondo. El archivo de máquina indica qué patrones ofrece su control numérico, en `edm.orbits` (cada uno con un `kind` - `circular`, `vector` o `planetary` - y el `word` propio del control numérico para él), y el radio de órbita máximo que admite, `edm.max_orbit_radius`. Ninguno de los dos se da por supuesto: una máquina que no enumera órbitas no admite ninguna, y una que no indica un máximo tampoco admite ninguna.

**Postprocesado.** El postprocesado "Sinker EDM (ISO)" sirve para una máquina de EDM por penetración, y es el único que lo hace: cualquier otro postprocesado se detiene con "... does not serve ..., a sinker EDM machine" (no sirve para una máquina de EDM por penetración). Escribe él mismo las palabras de movimiento y toma todos los códigos EDM de `edm.codes` del archivo de máquina: la palabra de unidades (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opcionalmente `{f}`) y `end`. Un código que la máquina no declara detiene el postprocesado con un mensaje que nombra ese código. Escribe una Sinker Burn recta y, para una Sinker Side Burn, avances laterales alineados con los ejes. Un avance lateral debe mantener una Z constante y una velocidad de avance positiva. La máquina debe proporcionar `edm.codes.side` con `{x}`, `{y}`, `{z}` y `{f}`. Un movimiento lateral menor que la resolución del programa se rechaza. Una condición que `edm.conditions` de la máquina no enumera y una órbita se rechazan con un mensaje que las nombra. No se ha probado en un control numérico de EDM real.

**Verificación.** El veredicto del programa realiza el corte de la pieza en bruto con la cara del electrodo, ampliada en la distancia de chispa, en cada movimiento. Un electrodo definido por un cuerpo usa su contorno real; un electrodo rectangular usa su caja. La vista de la pieza en bruto todavía no dibuja el electrodo de penetración y lo indica: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (la vista de la pieza en bruto aún no tiene un átomo para el electrodo de penetración; el veredicto del programa, mediante el átomo de caja del motor de columnas, evalúa la erosión).

## Sinker Burn

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vista lateral de un electrodo que profundiza en una cavidad del molde y se retira.](../../../operation-paths.svg#SinkerBurn)

**Para:** erosionar una cavidad con la forma de la cara del electrodo, recta hacia abajo en Z. El electrodo va en avance rápido al plano de aproximación sobre el punto de erosión, baja con avance hasta la profundidad de erosión (con la punta a una distancia de chispa por encima del fondo de erosión), opcionalmente orbita allí para abrir la cavidad lateralmente y sube en avance rápido. Elíjala para una cavidad ciega, un nervio o un detalle que una herramienta de fresado no puede alcanzar; una operación de mecanizado es una sola profundización en un solo punto.

**Selecciones:** el punto de erosión se escribe como X e Y; es el centro de la cara del electrodo. Una órbita tiene además las filas opcionales **Orbit start stated** y **Orbit exit stated** (inicio y salida de la órbita), con coordenadas X e Y escritas. Una operación Sinker Side Burn tiene las filas **Side move start stated** y **Side move exit stated**. Son puntos escritos, no selecciones en la ventana gráfica. Una profundización recta sin órbita no admite puntos de inicio ni de salida.

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Geometría | Erosión en X / Erosión en Y | 0 / 0 |
| Geometría | Condición EDM | (vacío) - escriba el id de la condición de la máquina |
| Alturas | Plano de aproximación | el plano de distancia de seguridad del borrador |
| Alturas | Cara superior de la pieza | parte superior del modelo |
| Alturas | Superficie de referencia del fondo de la cavidad del molde | parte inferior del modelo |
| Pasadas | Profundidad desde | Cara superior de la pieza (profundidad hacia abajo); o Fondo de la cavidad del molde (separación hacia arriba); o Punta del electrodo (hacia abajo desde la aproximación) |
| Pasadas | Profundidad | 5 mm |
| Pasadas | Orbitar | Ninguna (profundización simple); o Circular, Vectorial, Planetaria |
| Pasadas | Radio de órbita | 0.1 mm cuando se elige un patrón por primera vez |
| Pasadas | Vectores (solo Vectorial) | 4, de 1 a 72 |
| Pasadas | Vueltas (solo Planetaria) | 1, de 1 a 20 |
| Avances | Avance servo | 50 mm/min |

No hay pestaña Lead in / Lead out (movimiento de aproximación / salida de la herramienta): el electrodo entra recto hacia abajo.

**Profundidad.** La profundidad se lee desde la superficie de referencia que elija: hacia abajo desde la cara superior de la pieza, hacia arriba desde la superficie de referencia del fondo de la cavidad del molde (una separación que se deja por encima de ella; con 0 se erosiona exactamente hasta ella) o hacia abajo desde el plano de aproximación. Elija la que elija, el fondo de erosión no puede sobrepasar la superficie de referencia del fondo de la cavidad del molde ni el punto más bajo del modelo, y debe quedar por debajo de la cara superior de la pieza.

**Órbita.** Una órbita circular recorre una vez un círculo con el radio de órbita en el fondo de erosión; una órbita vectorial sale y vuelve a lo largo del número indicado de direcciones separadas uniformemente; una órbita planetaria describe una espiral hacia fuera durante el número indicado de vueltas y después recorre el círculo. Cada una vuelve al centro antes de retirar la herramienta. El patrón debe ser uno que la máquina enumere y el radio no debe superar su máximo.

Las notas de la trayectoria de la herramienta generada indican la profundidad y la superficie de referencia, el fondo de erosión y la Z de la punta, la distancia de chispa y la superficie de referencia del fondo de la cavidad del molde, así como el patrón, el radio y el número de movimientos de la órbita.

**Dimensionado de desbaste y acabado.** **Electrode pass** selecciona Single electrode (electrodo único), Rough (desbaste, con submedida) o Finish (acabado, a medida). Rough y Finish indican además **Finished cavity X/Y**. La submedida de la condición dimensiona el electrodo. La comprobación de medidas incluye el doble de la suma de la distancia de chispa y el radio de órbita XY. Un desbaste debe quedar dentro de la cavidad del molde terminada; un acabado debe alcanzar su medida. La separación de la punta respecto al fondo es la submedida menos el radio de órbita. Una órbita vectorial de acabado necesita un número de direcciones divisible por cuatro para alcanzar las cuatro paredes. Se rechaza una órbita que erosione en exceso o que deje un acabado sin llegar a la medida.

**Capas y desgaste.** **Layer step** puede dividir la profundización en capas. **Measured wear** y **Measured over** indican la longitud perdida a lo largo de la profundidad erosionada. Si se indica uno de estos dos valores, también debe indicarse el otro. El desgaste medido tiene prioridad sobre la tasa de la condición; si no hay ni desgaste medido ni tasa de la condición, la erosión se hace sin compensación. Las notas de la trayectoria de la herramienta indican la tasa, el paso de capa, la punta ordenada más profunda y la longitud restante del electrodo. La compensación sigue respetando las comprobaciones del fondo y de la longitud del electrodo.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Casos de ejemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vista lateral de un electrodo que profundiza, se mueve hacia una pared y regresa.](../../../operation-paths.svg#SinkerSideBurn)

**Para:** desplazar hacia fuera una pared de una cavidad del molde erosionada en una pequeña cantidad, después de la profundización. El electrodo profundiza como en una Sinker Burn, después avanza lateralmente a lo largo de un eje en la cantidad que usted indique, vuelve al centro y sube en avance rápido. Elíjala para dar el acabado o la medida a un lado de una cavidad del molde con un electrodo fabricado con submedida; para una ampliación uniforme en todos los lados, haga orbitar una Sinker Burn.

Las pestañas Geometry, Heights y Feeds (avances), así como **Depth from** y **Depth** en Passes (pasadas), son las de Sinker Burn, con los mismos valores predeterminados. En lugar de la órbita, Passes tiene:

| Pestaña | Ajuste | Valor predeterminado |
|---|---|---|
| Pasadas | Pared que se erosiona | pared +X; o pared -X, pared +Y, pared -Y |
| Pasadas | La pared se desplaza | 0.1 mm |
| Pasadas | Submedida del electrodo | 0.2 mm (por lado) |

**Margen.** El electrodo es menor que la cavidad del molde terminada en su submedida en cada lado; la distancia de chispa ya consume parte de ella. Por eso la pared puede desplazarse como máximo la submedida menos la distancia de chispa de la condición. Un movimiento mayor erosionaría la pieza y se rechaza con un mensaje que lo nombra; nunca se acorta automáticamente. Los valores iniciales son un borrador que debe editar, no valores para su máquina.

Las notas de la trayectoria de la herramienta generada indican el movimiento y su pared, la Z de erosión y la Z de la punta, la submedida, la distancia de chispa y el margen restante.

Side Burn ofrece además **Layer step**, **Measured wear** y **Measured over**. Solo se aplica el desgaste axial medido; la tasa de desgaste de la condición por sí sola no compensa una erosión lateral. El movimiento lateral y el retorno se ejecutan en la última punta compensada. El desgaste lateral no alarga el movimiento lateral.

## Rechazos de penetración

Al pulsar **Apply** o al crear la operación, los valores de una erosión lateral (cada mensaje empieza por "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (la cantidad lateral no desplaza ninguna pared; indique una cantidad positiva y finita);
- "an electrode undersize of ... per side is not a finite, non-negative number" (la submedida del electrodo por lado no es un número finito y no negativo);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (el movimiento lateral erosiona la pieza: supera la submedida del electrodo por lado);
- una vez indicada una condición, también los rechazos relativos a la condición y al margen que se enumeran más abajo en Generate.

Al pulsar **Generate**, sobre la máquina y la condición (los de la erosión lateral dicen "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (una Sinker Burn erosiona en una máquina de EDM por penetración; la máquina del amarre es de otro tipo);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (la Sinker Burn no nombra ninguna condición EDM; indique una de las condiciones de la máquina ..., ya que su gap de chispa sitúa el electrodo): escriba una en la pestaña Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (la máquina ... no declara ninguna sección EDM y, por tanto, ninguna condición ...): añada al archivo de la máquina una sección `edm` con `conditions`;
- "machine ... states no EDM condition \"...\"" (la máquina ... no declara la condición EDM ...): el identificador no está en el archivo de la máquina;
- "machine ...: EDM condition \"...\" states no gap" (máquina ...: la condición EDM ... no declara ningún gap): añada el gap a esa condición.

Sobre la órbita (solo Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (la máquina ... no incluye ninguna órbita ... en edm.orbits; erosione sin órbita o elija un patrón que ofrezca la máquina);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (la máquina ... no declara ningún radio máximo de órbita (edm.max_orbit_radius); no se puede comprobar una órbita ... con respecto a él);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (el radio de órbita ... ... supera el radio máximo de órbita ... de la máquina ...);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (órbita de penetración: una órbita ... de radio ... no mueve nada; indique un radio positivo).

Sobre la profundidad y el electrodo (todos empiezan por "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (una profundidad de ... desde ... no erosiona nada; indique una profundidad positiva);
- "the servo feed ... must be positive" (el avance del servo ... debe ser positivo);
- "the cavity floor datum (...) stands above the work top (...)" (la superficie de referencia del fondo de la cavidad del molde (...) está por encima de la cara superior de la pieza (...));
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (una profundidad de ... desde ... llega a Z ..., más allá de la superficie de referencia del fondo de la cavidad del molde en Z ...): erosione a menor profundidad, o baje la superficie de referencia si la cavidad del molde es realmente más profunda;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (una profundidad de ... desde ... llega a Z ..., más allá del fondo del modelo en Z ...);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (el fondo de erosión Z ... no entra en la pieza (su cara superior es Z ...));
- "the approach plane Z ... must stand above the work top Z ..." (el plano de aproximación Z ... debe estar por encima de la cara superior de la pieza Z ...): suba el plano de aproximación en la pestaña Heights;
- Un gap de chispa tan grande como la profundidad de erosión: erosione a mayor profundidad o seleccione un gap menor para que el electrodo entre en la pieza.
- Una erosión más profunda que la longitud del electrodo: use un electrodo más largo o erosione a menor profundidad para que el portaherramientas quede por encima de la pieza.

Sobre el margen de la erosión lateral (todos empiezan por "sinker side burn:"):

- Un gap mayor que la submedida del electrodo: elija una condición cuyo gap se ajuste a la submedida.
- Un desplazamiento mayor que la submedida menos el gap: desplace menos la pared o use un electrodo con más submedida.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (una Sinker Side Burn se mueve a lo largo de un solo eje; no admite órbita (para orbitar, use una Sinker Burn)).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
