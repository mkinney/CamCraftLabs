+++
title = "Unidades y coordenadas"
description = "En qué unidad está cada número y desde qué sistema de referencia se mide cada coordenada."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

La mayoría de los errores de unidades y coordenadas se deben a suponer que dos números comparten una unidad o un punto cero cuando no es así. Esta página indica, para cada tipo de número de CamCraft, en qué se mide y desde dónde.

## Unidad del documento y unidad del programa

Dentro de CamCraft todas las longitudes están en milímetros, siempre. La **unidad del documento** (milímetros o pulgadas, elegida con el ajuste **Units** en la página Setup > Stock) es solo una lente: cambia cómo se muestran y se escriben las longitudes y los avances, y cómo los citan los mensajes. Un valor escrito en pulgadas se convierte a milímetros al introducirlo, y la geometría y los parámetros almacenados no cambian cuando se vuelve a cambiar la lente.

La **unidad del programa** es la que escribe el postprocesado, y es la unidad del documento: a cada postprocesado se le comunica esa elección, nunca la del archivo de máquina.

- La mayoría de los postprocesados escriben programas en milímetros o en pulgadas. Ponga el documento en pulgadas y genere el programa en pulgadas.
- Los postprocesados Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM y Sodick LN2W escriben solo milímetros, y rechazan un documento en pulgadas con un mensaje que lo identifica por su nombre.
- La opción de unidades finales de la página **Post** ("Program's unit" (unidad del programa), "Inch (G20)", "mm (G21)") solo establece qué palabra de unidad escribe antes del final del programa un postprocesado que lo admita, para que el control numérico no se quede en la otra unidad. El valor predeterminado deja en vigor la unidad propia del programa.

Compruebe la palabra de unidad y algunas coordenadas de su primer programa antes de ejecutarlo.

<a id="imported-models"></a>

## Modelos importados

- **STEP** declara su unidad de longitud en el archivo. CamCraft la lee antes de construir cualquier geometría: los milímetros, los metros y otros prefijos del SI, así como las unidades basadas en conversión, como la pulgada, se escalan a milímetros al importar. El resumen de importación de la línea de estado nombra la unidad, por ejemplo `length unit: in (stated by the file)`. Un archivo cuyos contextos no coinciden, o cuya unidad CamCraft no puede convertir, se rechaza con un mensaje que lo nombra, en lugar de adivinar la unidad.
- **Un archivo STEP que no declara ninguna unidad de longitud** nunca se lee con una unidad supuesta. La aplicación de escritorio pregunta en qué unidad se dibujó el modelo: **Millimeters (mm)** o **Inches (in)**. Después importa el archivo en esa unidad, y el resumen dice `stated at import`. **Cancel** no importa nada. La pregunta vuelve a aparecer en la siguiente importación de ese archivo. Un script o un cliente MCP declara la unidad con `units` (`"mm"` o `"in"`); sin ella, la importación se rechaza. Un portaherramientas o un utillaje procedente de un archivo así se rechaza: vuelva a exportar el archivo con su unidad.
- **STL** y **OBJ** no llevan ninguna unidad. Los lectores no aplican ninguna escala, así que sus números se toman tal como están, es decir, como milímetros. Por tanto, un modelo exportado en pulgadas llega 25.4 veces más pequeño de lo debido.
- **Los perfiles DXF y SVG** son dibujos 2D que se sitúan en la cara superior de la pieza en bruto de un amarre (`import_dxf` y `import_svg` a través de MCP, `cam.importDxf` y `cam.importSvg` en scripts). Un DXF declara su unidad en `$INSUNITS`. Un SVG declara su tamaño en los atributos `width` y `height` del elemento `<svg>`: mm, cm, in, pt, pc o px (96 px por pulgada), con `viewBox` para las unidades del dibujo. Un dibujo que no declara ninguna de las dos cosas se rechaza con un mensaje que lo nombra hasta que usted indique la unidad de una unidad de dibujo (mm o in); nunca se adivina. El eje Y de SVG apunta hacia abajo, así que CamCraft lo invierte: el dibujo se ve como en Inkscape o Illustrator. Los arcos circulares siguen siendo arcos; las curvas de Bézier y las demás elipses se convierten en líneas cortas con una desviación máxima de 0.005 mm. La importación aplica las transformaciones de grupo y usa las etiquetas o los ID de los grupos de nivel superior como capas de croquis. El sufijo de unidad de un tamaño como `10MM` se lee sin distinguir entre mayúsculas y minúsculas. Para un SVG sin tamaño físico, pase `units: "mm"` o `units: "in"` en las opciones de importación. Para un SVG con tamaño, omita `units`. La importación omite textos, imágenes, trazados de recorte, máscaras y marcadores, y los cuenta en la respuesta. Convierta los textos en trazados en el editor antes de exportar. El relleno y el trazo no se leen: una forma con trazo se importa como su línea central, no como el contorno del trazo. Para hacer el corte del contorno, convierta el trazo en un trazado en el editor. Una hoja de estilos solo puede contener reglas de pintura y de texto. Un archivo con una regla que oculta, mueve o cambia de tamaño una forma, con un elemento de animación o con una referencia a una entidad DOCTYPE se rechaza con un mensaje que lo nombra: la importación nunca genera el corte de una forma que el editor muestra con un tamaño diferente o que no muestra.
- **Compruebe el tamaño después de cada importación.** La página Stock informa del tamaño y las extensiones de los modelos. Compare una cota que conozca, por ejemplo una placa de 2 in que debería leerse como 50.8 mm (o 2.0000 in con el documento en pulgadas). Un resultado desviado en un factor de 25.4 significa que la unidad del archivo no era la que se había supuesto.
- **El STEP facet budget** es el número máximo de triángulos que una importación STEP puede producir al teselar (campo de la página del modelo; el argumento `facetBudget` de `cam.import` en scripts). Es un límite de calidad, no una unidad, pero un límite demasiado bajo da un modelo basto. Un valor fuera del intervalo permitido se rechaza con un mensaje que lo nombra, y el límite se guarda con el modelo solo cuando difiere del predeterminado.

## Herramientas, bibliotecas de herramientas, máquinas y portaherramientas

- Un archivo de **biblioteca de herramientas** (`format: camcraft-tools`) tiene un campo opcional `units` en el nivel superior. Los lectores solo aceptan `mm` (o que no haya `units`) y rechazan cualquier otra cosa ("lengths are mm" (las longitudes están en mm)). Todos los números del archivo están en milímetros, sea cual sea la unidad del documento.
- Un **archivo de máquina** (`.mch`) indica su propia unidad de longitud en `kinematics.default.units.length`: `mm`, o bien `inch` / `inches`. Cuando indica inch, el lector multiplica por 25.4 al cargar cada distancia y cada distancia por minuto, de modo que los recorridos, el valor seguro para retirar la herramienta y los números similares se indican en la unidad del archivo y se usan en milímetros. La hoja de propiedades de la máquina muestra los números tal como los indica el archivo. `units.angle` está en grados. Una unidad de longitud distinta de mm o inch hace que se rechace el archivo.
- Los **portaherramientas y utillajes** son retículas, por lo que siguen la regla de los modelos: los números de la retícula son milímetros, salvo que un archivo STEP declare otra cosa. Un archivo STEP que no declara ninguna unidad se rechaza en ese caso. Las longitudes que se pasan a los comandos de herramienta y MCP son milímetros, no la unidad del documento.

## Sistemas de referencia y coordenadas

1. **Sistema de referencia del modelo.** Las coordenadas de la geometría importada (en milímetros, después de aplicar la unidad del STEP).
2. **Sistema de referencia del amarre.** Cada amarre puede sujetar la pieza de forma distinta: su alineación de la pieza es la transformación rígida del sistema de referencia del modelo al amarre, para definir qué cara está sobre la mesa o qué arista va a lo largo de X. La pieza en bruto, el sistema de coordenadas de pieza (WCS) y los utillajes del amarre se colocan en ese sistema de referencia.
3. **WCS (sistema de coordenadas de pieza).** Cada amarre tiene exactamente uno: un origen y unos ejes. Las selecciones que lo definen (las funciones de origen, X, Y, Z asignadas a elementos de la ventana gráfica, o la cuadrícula de puntos de anclaje) ponen en cola el mismo comando, que se puede deshacer. Las alturas "from the work offset" (desde el decalaje de origen) leen este mismo WCS.
4. **Palabra del decalaje de origen.** De `G54` a `G59` es solo la etiqueta que el postprocesado escribe para el sistema de coordenadas de pieza (WCS) del amarre. Cambiarla no mueve nada; no selecciona ningún origen almacenado. Un amarre sin etiqueta escribe `G54`. Un programa en un solo archivo en el que dos amarres escriben en el postprocesado la misma palabra con posiciones distintas se rechaza, porque el control numérico guarda un solo registro por palabra.
5. **Sistema de referencia de la máquina.** Las coordenadas propias del control numérico. El programa está expresado en el sistema de coordenadas de pieza (WCS): el postprocesado resta el origen del WCS a las coordenadas globales, y el control numérico vuelve a sumar su valor `G54` almacenado durante la ejecución. El punto cero de máquina es el que usted fije en el control numérico al hacer la toma de cero.

El postprocesado admite la traslación y, en los postprocesados y las operaciones de mecanizado que lo permiten, un decalaje de origen girado alrededor de Z (incorporado en XY, o mediante el giro propio del control numérico). Un decalaje de origen inclinado se rechaza con un mensaje que lo nombra. Un giro alrededor de Z también se rechaza donde no está verificado, por ejemplo en palpado, EDM, torneado, mecanizado con eje rotativo, multieje y trabajo inclinado en mecanizado 3+2; en esos casos, use la alineación de la pieza del amarre.

**Por qué importa el punto cero en Z.** Toda Z que escribe el postprocesado es relativa al origen del sistema de coordenadas de pieza (WCS). Si el origen está en la cara superior de la pieza en bruto, una profundidad de 5 mm sale del postprocesado como `Z-5`; si está en la mesa, el mismo corte sale como una Z positiva. Haga la toma de cero en el control numérico en el lugar donde situó el origen del WCS; de lo contrario, el programa queda desplazado en la diferencia.

## Pieza en bruto

La pieza en bruto es una caja, un cilindro o un sólido obtenido de un modelo, colocado en el sistema de referencia del amarre, igual que el sistema de coordenadas de pieza (WCS). El origen del WCS es el punto cero a partir del cual se escribe el programa, y la pieza en bruto es solo el material; ninguno de los dos define al otro. En una caja o un cilindro escuadrado respecto al amarre, al girar la pieza se conservan las creces de la pieza en bruto en cada lado, de modo que la parte superior sigue siendo la superior. En cambio, un segundo amarre puede tomar el material que deja el amarre anterior.

## Ejes rotativos y tornos

- Los ángulos se expresan en grados en todas partes: archivos de máquina, recorridos de los ejes rotativos y palabras del programa.
- El vector `axis` de un eje rotativo da su dirección, y el signo del vector es su sentido: `[1, 0, 0]` significa que un A positivo gira la herramienta según la regla de la mano derecha alrededor de +X con respecto a la pieza. Una máquina que gira en sentido contrario indica `[-1, 0, 0]`, y el postprocesado de Tormach invierte el signo de sus palabras A para ella.
- Los postprocesados de torno (Fanuc Lathe, Tormach lathe) usan X en **diámetro**: la palabra X es el doble del radio desde el eje del husillo, en el plano G18 (ZX).

## Errores frecuentes

- Un esquema o un script que indicara a un agente una unidad equivocada para el desfase de un portaherramientas habría colocado el portaherramientas con un error de 25.4 veces: los números de herramienta y MCP son milímetros, muestre lo que muestre el documento.
- Un STL u OBJ en pulgadas importado sin comprobar el tamaño (25.4 veces demasiado pequeño).
- Medir el punto cero en Z desde el lugar equivocado, o etiquetar un amarre como `G55` cuando nunca se hizo la toma de cero del `G55` del control numérico.
- Leer como milímetros los números de un archivo de máquina cuando el archivo indica `inch`.
- Leer una palabra X de torno como un radio.
- Leer en la unidad equivocada un número de un mensaje de rechazo: compruebe la unidad que indica el mensaje.

Consulte también [Amarres](@/guide/set-up/setups.md) y [Postprocesado](@/guide/check-and-post/posting.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
