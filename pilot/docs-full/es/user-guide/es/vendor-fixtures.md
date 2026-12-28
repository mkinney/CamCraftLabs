> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md>.

# Uso de un STEP de utillaje o de tornillo de banco de un proveedor

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Los proveedores de placas base, subplacas y tornillos de banco modulares publican modelos STEP de sus equipos. Esta página muestra cómo importar uno en CamCraft como utillaje, girarlo a la orientación correcta, colocarlo en la máquina y guardarlo en la biblioteca de utillajes. Las etiquetas que aparecen a continuación son las que muestra la aplicación.

## 1. Abrir el modelo: unidades y escala

1. Elija **File > Model** (Ctrl+O) y seleccione el archivo `.step` (o `.stp`).
2. Un archivo STEP que declara pulgadas se lee en pulgadas y se muestra en milímetros. Compruebe una cota conocida con el dibujo técnico del proveedor (por ejemplo, la longitud total de una placa). Si hay un error de 25.4 veces, la unidad del archivo no es la que indica el dibujo; pida al proveedor un modelo métrico o corregido antes de continuar.
3. La página **Post** del amarre tiene una opción **Program units**, **Millimeters** o **Inches**. Cambia la forma en que se muestran y se escriben los números, y la unidad del programa postprocesado. El modelo en sí se guarda siempre en milímetros.
4. Un ensamble STEP que mueve, gira o repite una pieza mediante sus instancias se rechaza, y el mensaje indica el nombre del cuerpo. CamCraft todavía no aplica las posiciones de ensamble (#6707). Antes de #6707, una pieza así se importaba en un lugar equivocado, o solo una copia. Pida al proveedor el modelo como una sola pieza, o expórtelo desde un programa CAD como una sola pieza sin la estructura de ensamble.

## 2. Orientarlo para que se asiente en la mesa

El modelo debe asentarse con su cara de montaje hacia abajo, sobre la mesa de la máquina.

1. Seleccione el modelo importado en el árbol del navegador para abrir su página **Model**. Los botones **Turn X+ / X- / Y+ / Y- / Z+ / Z-** giran el modelo un cuarto de vuelta alrededor de los ejes globales y se aplican de inmediato.
2. Para cualquier otro ángulo, escriba **Tilt about X (roll)**, **Tilt about Y (pitch)** y **Turn about Z (yaw)** en grados (y **X**, **Y**, **Z** para moverlo) y pulse **Apply**. Cada cambio es un solo paso de deshacer. (Los controles de giro y **Align WCS (3-2-1)** de **Setup > Origin** mueven el sistema de coordenadas de pieza del amarre, no el modelo. No los use para poner de pie un utillaje.)
3. Mire el modelo desde arriba antes de continuar: la pieza debe quedar tal como se asentará en la máquina.

## 3. Marcarlo como utillaje

1. En el árbol del navegador, abra el menú del modelo y elija **Use as fixture** (o **Stop using as fixture** para deshacerlo).
2. En un utillaje se comprueban las colisiones con las trayectorias de la herramienta. No se mecaniza: CamCraft rechaza una operación de mecanizado cuya fuente sea un utillaje.
3. Para añadir un utillaje directamente desde un archivo, abra el nodo **Fixtures** del amarre y elija **Import fixture…**.

## 4. Colocarlo en la máquina

1. Abra **Setup > Setups**, busque el utillaje en la sección **Fixtures** y elija **Locate part…** en su fila.
2. Elija de una a tres relaciones de posición: una cara o un vértice de la pieza y, después, la cara o el vértice del utillaje sobre el que se asienta. Las relaciones de posición típicas son un fondo, una mordaza fija y un tope (tres puntos, 3-2-1).
3. Si es necesario, defina un desfase en milímetros o un giro en grados y, después, elija **Apply locate**. CamCraft rechaza una colocación que sitúe la pieza dentro del utillaje e indica el motivo.
4. La misma colocación se puede iniciar desde la fila **Locate in fixture** de la pieza, en la página del modelo.

## 5. Guardarlo en la biblioteca y reutilizarlo

1. En el nodo **Fixtures** del amarre, elija **Save fixture to library…**. CamCraft pregunta antes de reemplazar una entrada con el mismo nombre.
2. En otro amarre o documento, abra el nodo **Fixtures**, elija **Insert from library…** y, después, seleccione la entrada.

## 6. Limitaciones que conviene conocer

- **La apertura de las mordazas es invariable.** Un modelo de tornillo de banco de un proveedor tiene una sola apertura de mordazas. Modélelo con la apertura que vaya a usar, o use los tornillos de banco paramétricos integrados (incorporados en el PR #802, #788).
- **Cuadrícula de agujeros de la placa base.** Las placas base integradas colocan los utillajes en una cuadrícula de agujeros en un solo paso (incorporado en el PR #823, #819). Use **Locate part…** para colocar un utillaje que no esté en la cuadrícula de una placa.
- **Compruebe las holguras.** El modelo solo es tan preciso como el archivo del proveedor. Compruebe la holgura con el equipo real antes de un primer corte.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20vendor-fixtures.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20vendor-fixtures.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fvendor-fixtures.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
