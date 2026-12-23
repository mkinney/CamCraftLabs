> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Dónde está el origen de pieza y cómo cambiarlo

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Cada amarre tiene un solo origen de pieza, el del sistema de coordenadas de pieza (WCS). Es el punto que el programa llama X0 Y0 Z0 y el punto que usted palpa en la máquina para fijar el cero. Si el punto cero de la máquina y el origen de CamCraft no son el mismo punto, el programa corta en el lugar equivocado, por ejemplo en vacío por encima de la pieza. Compruébelo antes del primer corte.

## Dónde indica CamCraft que está el origen

- **La página del sistema de coordenadas de pieza** (haga clic en la fila **WCS** del amarre en el navegador). La línea situada bajo el encabezado dice con palabras dónde está el origen, por ejemplo `G54 origin: top of stock, front-left corner - the program's zero point`.
- **La hoja de preparación** tiene las mismas palabras en su línea `origin:`, bajo los números del sistema de coordenadas de pieza.
- **La vista gráfica** dibuja el origen como la terna de ejes del sistema de coordenadas de pieza.

El texto describe el origen con respecto a la caja de la pieza en bruto, o con respecto a los límites del modelo cuando no hay pieza en bruto. Izquierda y derecha van a lo largo de X, delante y detrás a lo largo de Y (usted se sitúa delante, en -Y), y abajo y arriba a lo largo de Z. Un origen que no está en una esquina, en el centro de una arista ni en el centro de la caja se indica, en cambio, como distancias desde el lado izquierdo, el frente y la parte superior de la caja.

El texto siempre nombra la pieza en bruto tal como está colocada en la mesa de la máquina, vista desde el frente de la máquina. Esto se cumple en un amarre cuya pieza está alineada o se ha vuelto a amarrar (volteada o girada), y con un origen girado: la caja de la pieza en bruto se coloca sobre la mesa, y girar el origen cambia los ejes del programa, no la esquina en la que está el punto cero.

El origen de un amarre nuevo está en el origen global hasta que usted lo coloca.

## Cómo cambiarlo

En la página del sistema de coordenadas de pieza, haga una de estas dos cosas:

- haga clic en uno de los nueve puntos **Anchor on** (después de elegir su nivel Z), lo que coloca el origen de inmediato; o bien
- escriba el **X / Y / Z origin** y los ángulos, y después haga clic en **Set origin** al pie de la página, junto a **Close**. El botón aparece atenuado mientras no haya nada escrito pendiente de aplicar.

Mientras los valores escritos aún no se han aplicado, el pie de la página muestra **Origin not applied**. Cerrar la página no los aplica. Los giros de un cuarto de vuelta y **Level** se aplican de inmediato.

La lista desplegable del decalaje de origen (G54-G59), bajo la página, solo elige la palabra que escribe el postprocesado. No mueve el origen.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
