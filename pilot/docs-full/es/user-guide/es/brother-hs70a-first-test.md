> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Prueba del postprocesado Brother HS-70A

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

El postprocesado `brother-hs-wire.cps` ("Brother HS Wire EDM") y el archivo de máquina `brother-hs70a.mch` ("Brother HS-70A") se han escrito a partir de manuales de Brother, no a partir de un control numérico en funcionamiento (#7518). Todavía nadie ha ejecutado su salida en una HS-70A. Esta página explica a la primera persona que haga la prueba cómo comprobar el programa con seguridad, paso a paso, y qué comunicar.

Las fuentes y la página de cada dato están en `docs/decisions/7518-brother-hs-wire-post.md`.

## Lo que escribe el postprocesado

Un punzón cuadrado de 20 x 20 mm, con el postprocesado hecho con las opciones predeterminadas, da este programa (el archivo de referencia `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

El desfase de 0.165 mm corresponde a la condición de ejemplo (hilo de 0.25 mm, separación de chispa de 0.04 mm).

- `G92 X Y` significa "el hilo está ahora en este punto". Usted coloca el hilo ahí antes del inicio de ciclo (desplazamiento manual, búsqueda de borde o centrado en agujero, con el hilo vertical), tal como describe el manual de operación de la HS-70A para el punto de inicio del mecanizado.
- El programa se detiene (`M00`) para que usted pueda enhebrar el hilo y cargar la condición, y otra vez para que pueda cortar el hilo y retirar el sobrante.
- No hay ninguna palabra `F`: la condición fija la velocidad de corte.
- No hay `G41` / `G42`: el desfase del hilo (radio del hilo más separación de chispa) ya está incluido en la trayectoria de la herramienta. Ponga a cero el corrector del control numérico, o no llame a ningún registro de corrector.
- Los arcos son `G2` / `G3` con `I J` medidos desde el inicio del arco.

## Antes de la primera prueba

1. Abra el editor de máquinas en "Brother HS-70A". Introduzca los recorridos X, Y, U y V de su máquina. Los manuales no los indican, por lo que el archivo no contiene ninguno.
2. Sustituya las condiciones de ejemplo `1` y `2`: indique el diámetro del hilo y la separación de chispa de la condición que vaya a cargar en el control numérico. El desfase de la trayectoria de la herramienta es la mitad del diámetro del hilo más la separación. Con los números de ejemplo, la medida de la pieza es errónea.
3. Haga el postprocesado de un punzón cuadrado de 20 x 20 mm (Wire Contour, lado Punch, punto de inicio a 10 mm fuera del cuadrado) sobre una placa plana de desecho de unos 10 mm de espesor.

## Paso 1 - compruebe el programa en la pantalla del control numérico (sin movimiento)

1. Cargue el archivo en el control numérico (vea cómo en las preguntas de más abajo). La llave de protección de datos debe estar en OFF para cargar o editar un programa.
2. Lea el programa en la pantalla PROGRAM. Observe si aparecen alarmas cuando el control numérico lo lee. Anote el número y el texto de cada alarma.
3. Active el bloqueo de máquina ([M.LCK]) y ejecute el programa en modo MEM. Los ejes no se mueven. Compruebe en la pantalla gráfica o de posición que:
   - la trayectoria de la herramienta es un cuadrado de 20 x 20, no de 20 x 20 µm ni 1000 veces demasiado grande (cuestión del punto decimal);
   - el punto de inicio está donde dice el comentario del programa;
   - el programa se detiene en cada `M00`;
   - la ejecución termina en `M02` sin ninguna alarma.
4. Desactive el bloqueo de máquina.

## Paso 2 - ensayo en vacío con el hilo sin enhebrar

1. Suba Z de modo que la boquilla superior quede bien separada de la placa.
2. No enhebre el hilo. Mantenga desconectadas la potencia de mecanizado ([ELEC]) y el agua.
3. Coloque las guías en el punto de inicio.
4. Ejecute el programa en modo MEM con un avance lento (modo de ensayo en vacío o la velocidad de mesa más baja). En cada `M00`, pulse [START] de nuevo.
5. Observe cómo las guías siguen el cuadrado. Detenga con [HOLD] si una boquilla se acerca a una brida.

## Paso 3 - corte del cuadrado en material de desecho

1. Utilice una condición suave de su propia tabla de condiciones (baja potencia).
2. Enhebre el hilo en el punto de inicio, con el hilo vertical.
3. Ejecute el programa. En el primer `M00`, cargue la condición y después pulse [START].
4. Después del corte, en el segundo `M00`, corte el hilo y retire el sobrante.
5. Mida el cuadrado. Comunique la medida que haya obtenido y el hilo, la separación de chispa y el desfase que haya utilizado.

## Opciones de postprocesado que probar si el control numérico rechaza una palabra

| Opción | Valor predeterminado | Pruébela cuando |
|---|---|---|
| Formato numérico | Punto decimal (`X12.5`) | El cuadrado sale 1000 veces demasiado pequeño o el control numérico rechaza el punto: elija Integer um (`X12500`) |
| Punto de inicio | `G92 X Y` | El control numérico rechaza `G92`: elija Work offset y fije el punto cero de la pieza en el control numérico |
| Escribir G21 / G20 | activado | El control numérico rechaza `G21` |
| Escribir la línea O | activado | El control numérico rechaza la línea `O` en un archivo |
| Llamada de condición | Parada `M00` y una nota | Usted confirma que `G210 U<n>` llama a una condición almacenada |
| Fin de línea | LF | La transferencia necesita CR LF |

## Preguntas abiertas

Responda a cada una en la incidencia o en la PR, con el texto de la alarma si la hay.

1. ¿Lee la HS-70A un punto decimal (`X12.5`) o µm enteros (`X12500`)?
2. ¿Acepta `G21` y `G20`?
3. ¿Acepta `G92 X Y`? Si no, ¿qué código fija el punto de inicio?
4. ¿Acepta `%` y una línea `O` en un archivo?
5. ¿Qué código llama a una condición almacenada (`G210 U<n>`)? ¿O las condiciones se fijan solo en la pantalla?
6. Con AWT: ¿qué código M enhebra el hilo (M522?) y qué código M lo corta?
7. ¿Qué código activa la conicidad y qué palabra da el ángulo? (El postprocesado rechaza la conicidad hasta que esto se sepa.)
8. ¿Utiliza su taller `G41` / `G42 H<n>` (el corrector de hilo del control numérico)?
9. ¿Acepta el control numérico `M01`? (El postprocesado escribe `M00` en cada parada.)
10. ¿Cómo llegan los programas al control numérico (Ethernet, RS-232C, disquete, USB)? ¿Qué fin de línea, velocidad en baudios y paridad?
11. ¿Cuáles son las carreras de X, Y, U, V y Z, y el ángulo máximo de conicidad?
12. ¿Está activada de forma predeterminada la función de chaflán/redondeo de esquinas?

Cuando haya terminado la prueba, comunique el resultado con el formulario de incidencia "Machine support report".

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
