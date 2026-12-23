> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/milling-machine-simulator-2.md>.

# Pruebas en Milling Machine Simulator 2

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

El juego Milling Machine Simulator 2 tiene una "Five-axis CNC mill" (fresadora CNC de cinco ejes): una fresadora horizontal con la disposición de una Grob G550. CamCraft tiene un archivo de máquina para ella y hace el postprocesado de sus programas con el postprocesado Fanuc. Esta guía explica cómo hacer el postprocesado de un programa, cómo ejecutarlo en el juego la primera vez y qué comprobar. El trabajo es la incidencia #7522. Cuéntenos allí lo que vea.

CamCraft todavía no se ha probado con el juego. Considere que cada programa no está probado hasta que haya ejecutado el kit de corte en vacío que se describe más abajo.

## La máquina

- **Archivo de máquina:** `Horizontal 5-axis A/B (G550-style, MMS2)` en la biblioteca de máquinas (`assets/machines/horizontal-ab-5axis-g550style.mch`).
- **Ejes:** el husillo es horizontal, a lo largo de Z. X es horizontal, Y apunta hacia arriba. La mesa va sobre un brazo basculante (A, alrededor de X, de -45 a +225 deg). La mesa giratoria (B) va montada sobre el brazo y gira sin fin.
- **En A0 B0 la mesa mira hacia arriba.** Entonces B gira alrededor de la línea vertical (Y). En A90 la cara de la mesa mira hacia el husillo.
- **Recorridos:** X 510, Y 825, Z 1350 mm (las cifras que muestra el juego).
- **Control numérico:** código G de estilo Fanuc con control del punto central de la herramienta en 5 ejes (`G43.4`). El programa indica la posición de la punta de la herramienta en el decalaje de origen, y el control numérico gira A y B y mueve X, Y y Z de modo que la punta se mantenga en la trayectoria de la herramienta. El juego fija el decalaje de origen en A0 B0.

Los valores que no se conocen están marcados como EXAMPLE en el archivo de máquina, o no se indican (vea "Open questions", las preguntas abiertas).

## Preparar el trabajo en CamCraft

1. **Máquina:** seleccione `Horizontal 5-axis A/B (G550-style, MMS2)` para el amarre. Su postprocesado es `Fanuc`.
2. **Opción de postprocesado:** en las opciones del postprocesado Fanuc (grupo "Behavior"), ajuste **Tool offset words** a **Mounted tool**. El juego toma la longitud y el radio de la herramienta montada en el husillo, por lo que el postprocesado escribe entonces `G43`, `G43.4` y `G41`/`G42` sin palabra `H` ni palabra `D`. Con esta opción, el postprocesado rechaza la compensación del radio por desgaste: el juego aplica el radio completo de la herramienta. Desde la línea de comandos: `--option toolOffsetWords=mounted`.
3. **Decalaje de origen (sistema de coordenadas de pieza, WCS):** X, Y y Z del programa deben ser los del juego en A0 B0. Gire el sistema de coordenadas de pieza del amarre de modo que:
   - el eje X del sistema de coordenadas de pieza siga el eje X de la máquina (de izquierda a derecha cuando se mira la mesa de frente);
   - el eje Y del sistema de coordenadas de pieza apunte hacia arriba, saliendo de la cara de la mesa (en una pieza modelada con Z hacia arriba, el eje Y del sistema de coordenadas de pieza es el +Z del modelo);
   - el eje Z del sistema de coordenadas de pieza apunte desde la pieza hacia el husillo (horizontal).

   Compruebe el triedro del sistema de coordenadas de pieza en la ventana gráfica antes del postprocesado. La cara superior de una pieza se alcanza entonces en A90. Una operación de mecanizado de 3 ejes en A0 B0 realiza el corte en la cara de la pieza que mira hacia el husillo.
4. **Origen:** coloque el origen del sistema de coordenadas de pieza sobre el eje B (el centro de la mesa giratoria) cuando pueda, por ejemplo en el centro de la cara superior de la pieza en bruto. La comprobación de posiciones indexadas propia de CamCraft supone que las líneas A y B pasan por el origen. La salida `G43.4` no depende de ello: el juego mantiene la punta respecto al decalaje de origen que usted fije.

## Postprocesado

Haga el postprocesado como de costumbre y guarde el programa como archivo `.nc`. El programa:

- empieza con `%` y un número `O`, y escribe `G21` (mm);
- activa `G43.4` antes del primer movimiento inclinado, y escribe A y B en los bloques `G00`/`G01`; el avance está en mm/min (`G94`);
- escribe los ángulos A y B de la máquina (A positivo gira la cara de la mesa hacia el husillo, vea "Open questions");
- permite que B pase de 360 deg: B toma el camino más corto desde el último ángulo, de modo que una pasada que cruza B 180 continúa hasta 190, no vuelve a -170;
- entre operaciones de mecanizado, sube Z con `G91 G28 Z0` y gira A y B de vuelta a cero. Cuando B está en 270 o 360 en ese momento, gira hacia atrás esa misma cantidad con Z subido.

CamCraft se niega a hacer el postprocesado en los casos siguientes, y nombra el problema:

- un A fuera de -45..225 deg;
- un corte que giraría A o B mucho más de lo que cambia su eje de la herramienta. Esto ocurre cerca de A90, donde B no tiene sentido: si una trayectoria de la herramienta pasa por encima de la línea central de la mesa con la herramienta a lo largo de ella, B debe girar allí media vuelta. Divida la trayectoria de la herramienta o incline la herramienta para apartarla de la vertical;
- un ciclo fijo inclinado (`G81`-`G89` con `G43.4`).

## Cargarlo en el juego

Copie el archivo `.nc` en la carpeta de la que el juego lee sus programas y ábralo en la fresadora de cinco ejes. El juego muestra los bloques en su pantalla.

## La primera prueba segura: el kit de corte en vacío

Use primero los programas de `docs/tester-kits/horizontal-ab-5axis-mms2/`. Mantienen la punta al menos a 10 mm de un cubo de 100 mm y nunca hacen ningún corte. Lea el README de esa carpeta para saber qué hace cada programa.

1. Coloque un cubo de 100 mm sobre la mesa, centrado en el eje B. Use una herramienta de como máximo 10 mm de diámetro y 80 mm de longitud.
2. En A0 B0, sitúe G54 en el centro de la cara superior del cubo. **Para la primera ejecución, ponga el Y de G54 100 mm más arriba que la cara.** Así, todo se ejecuta 100 mm por encima del cubo.
3. Ejecute `indexed_faces.nc` en **single block** (bloque a bloque) con una **corrección baja del avance y del avance rápido**, si el juego las tiene. Observe cada bloque antes de iniciar el siguiente.
4. Cuando la primera ejecución vaya bien, vuelva a poner el Y de G54 en la cara y ejecútelo de nuevo. Después ejecute `tcp_cone.nc` de la misma manera.

## Qué comprobar

- **El programa se carga.** Díganos si el juego rechaza `%`, la línea `O0001`, `G43 Z200.` sin `H` o cualquier otro bloque. Indique la línea.
- **Sentido +A.** En el primer bloque `A90.`, la cara de la mesa debe girar hacia el husillo. Si gira alejándose de él, deténgase: el signo de A del archivo de máquina es incorrecto para el juego.
- **Sentido +B.** En `indexed_faces.nc`, el bloque `B90.` lleva hacia el husillo la cara del cubo que estaba en +X (en A0 B0). Si llega la cara -X, el signo de B es incorrecto.
- **Control del punto central de la herramienta.** En `tcp_cone.nc`, la punta debe permanecer en un punto mientras A y B giran. En `indexed_faces.nc`, los cuatro cuadrados sobre la cara superior (B0, B90, B180, B-90) deben quedar en el mismo lugar del cubo.
- **B continúa.** B sube hasta 270 en los lados y hasta 360 en el cono. No debe volver atrás en 180.
- **Sin colisiones.** CamCraft solo ha comprobado el cuerpo de la herramienta contra el cubo. No conoce la forma del brazo basculante, de la mesa ni de la carcasa del husillo. Obsérvelos cuando A se incline hacia -45 y hacia 90.

## Lo que CamCraft no comprueba aquí

- `camcraft-sim` no puede leer programas con palabras A y B, por lo que la simulación de la pieza en bruto no funciona con ellos. Las pruebas del kit para probadores comprueban el cuerpo de la herramienta contra el cubo con su propio modelo.
- La comprobación de máquina de CamCraft evalúa el recorrido de A, la rama de articulación de cada movimiento, y X, Y y Z tal como los indica el programa (la punta en el decalaje de origen). No evalúa las posiciones de los carros con `G43.4`: el juego convierte la punta en posiciones de los carros, y CamCraft no sabe dónde están los centros de giro de los ejes y de la mesa giratoria. Un programa que supera la comprobación puede aun así llegar al límite de un carro en el juego.

## Preguntas abiertas

Respóndalas en #7522. Cada respuesta cambia el archivo de máquina, y algunas cambian el programa.

1. ¿Dónde está la línea del eje A respecto al punto cero de la máquina, y dónde está el centro de la mesa B? ¿A qué altura está la parte superior de la mesa sobre el centro de B?
2. ¿En qué sentido gira la mesa para +A y para +B?
3. ¿Cuáles son las velocidades de avance rápido y el avance máximo de X, Y, Z (mm/min) y de A y B (deg/min)?
4. ¿Dónde se hace el cambio de herramienta? ¿Dónde está Z0 de máquina: es la posición a la que se retira la herramienta, lejos de la mesa?
5. ¿El juego rechaza o ignora una palabra `H` en `G43`/`G43.4` y una palabra `D` en `G41`/`G42`?
6. ¿La indicación de B vuelve a empezar al llegar a 360 deg, o conserva un valor de varias vueltas (por ejemplo, 720)?
7. ¿Cuál es la velocidad del husillo máxima, y cuántos alojamientos de herramienta hay?
8. ¿El juego acepta `%` y la línea del número `O` al principio del programa?

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20milling-machine-simulator-2.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20milling-machine-simulator-2.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fmilling-machine-simulator-2.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
