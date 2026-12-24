+++
title = "Del modelo a la máquina"
description = "Cómo pasa una pieza de un modelo 3D a una máquina en movimiento: CAD, CAM, postprocesado, control numérico y máquina, y dónde encajan el archivo de máquina (.mch) y el postprocesado (.cps)."
weight = 0
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/model-to-machine.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Esta página responde a las preguntas que los usuarios nuevos hacen primero. ¿Qué es un postprocesado? ¿En qué se diferencia del archivo de máquina? ¿Qué postprocesado corresponde a mi control numérico? ¿Qué archivo traigo de mi programa CAD? ¿Dónde encaja la impresión 3D? Cada sección enlaza con la página que da el detalle.

<a id="the-five-steps"></a>

## Los cinco pasos

Una pieza recorre cinco pasos. Cada paso entrega algo al siguiente.

| Paso | Qué hace | Ejemplos | Entrega |
|---|---|---|---|
| 1. **CAD** | Dibuja la forma. No sabe nada de herramientas ni de máquinas. | SolidCraft, Fusion, SolidWorks, Onshape, FreeCAD | STEP, `.sc`, DXF (2D) |
| 2. **CAM** | Define la pieza en bruto, la sujeción de la pieza, las herramientas y las operaciones de mecanizado. Genera la trayectoria de la herramienta y después comprueba si hay sobrecortes y colisiones. | CamCraft | Datos CL (dentro del proyecto), guardados como `.cc` |
| 3. **Post** | Convierte la trayectoria neutra de la herramienta al dialecto de código G de un control numérico: palabras, formato numérico, cabecera, cambio de herramienta, refrigerante. | Los archivos de postprocesado `.cps` que incluye CamCraft | Código G (`.nc` y otras extensiones) |
| 4. **Control numérico** | Lee el código G línea a línea y acciona los motores. Cada marca habla su propio dialecto y rechaza lo que no conoce. | PathPilot, Mach3 y Mach4, LinuxCNC, grblHAL, Fanuc, Haas, Heidenhain, Siemens, Sodick | El programa en ejecución, con los orígenes pieza y los correctores de herramienta del operario |
| 5. **Machine** | Ejes, husillo o hilo, cambiador de herramientas, mesa giratoria. Su tamaño y sus límites deciden lo que es posible. | Tormach, Sienci AltMill, Haas | Virutas (o chispas) |

CamCraft cubre los pasos 2 y 3. Un programa CAD cubre el paso 1. Los pasos 4 y 5 corresponden al taller: el control numérico viene con la máquina.

El postprocesado es un traductor y nada más. Si la trayectoria de la herramienta es incorrecta, el postprocesado escribe fielmente código incorrecto. Por eso CamCraft comprueba el programa antes de postprocesarlo. Consulte [Postprocesado](@/guide/check-and-post/posting.md) y [Particularidades del postprocesado y de la máquina](@/guide/fundamentals/post-and-machine.md).

## Conversacional: el atajo a pie de máquina

**La programación conversacional** se salta los pasos 1 a 3. En el control numérico, el operario rellena un formulario para un trabajo sencillo (planeado de un bloque, una cajera rectangular, taladrado de un círculo de agujeros, corte de una rosca) y el propio control numérico escribe el código G. No hay modelo CAD, ni CAM, ni postprocesado.

- **Útil para:** trabajos únicos rápidos y formas sencillas. Es rápida a pie de máquina y no se necesita ningún ordenador.
- **Use en cambio CAD y CAM para:** formas 3D reales, muchas operaciones de mecanizado, piezas repetidas y todo lo que quiera simular y revisar en busca de sobrecortes antes del corte.

Ejemplos de controles numéricos conversacionales son PathPilot conversacional (Tormach), Hurco WinMax, Mazak Mazatrol, Haas VPS y la parte conversacional de un control numérico de hilo Sodick. Muchos talleres usan ambos: el conversacional para trabajos rápidos y CAM para el resto. CamCraft no sustituye a un control numérico conversacional.

## Tipos de máquinas CNC

Los cinco pasos son los mismos para todo tipo de máquina. Lo que cambia es cómo la máquina arranca material y, por tanto, qué operaciones de mecanizado, archivo de máquina y postprocesado necesita. [Tipos de máquina](@/guide/check-and-post/machines.md) enumera lo que permite cada tipo.

| Tipo | Arranca material mediante | Máquinas de ejemplo | En CamCraft |
|---|---|---|---|
| Fresadora (3 ejes) | una fresa que gira, con la pieza fija | Tormach 770MX y 1100MX, Haas VF-2, Makera Carvera, fresadoras LinuxCNC | Sí |
| Fresadora con un 4.º o 5.º eje | una fresa más una mesa giratoria o un cabezal basculante | Tormach con un microARC 4 | Sí: 3+1, 4 ejes y 5 ejes (consulte [Multieje](@/guide/multi-axis/_index.md)) |
| Router | un husillo rápido sobre una mesa plana grande | Sienci AltMill, Tormach 24R | Sí |
| Torno | una herramienta fija, con la pieza girando | Tormach 8L, 15L, 15LX | Sí: torneado (consulte [Torneado](@/guide/operations/operations-turning.md)) |
| Plasma | un arco eléctrico que atraviesa chapa metálica | Tormach 1300PL | Sí (consulte [Plasma](@/guide/operations/operations-plasma.md)) |
| Corte por chorro de agua | un chorro de agua y abrasivo a alta presión | Archivos de máquina de chorro de agua que escribe usted | La operación de mecanizado Waterjet Profile (perfil por chorro de agua) y el postprocesado `waterjet-iso.cps`. No se incluye ningún archivo de máquina de chorro de agua. Consulte [Chorro de agua](@/guide/operations/operations-waterjet.md). |
| Corte por hilo (EDM) | chispas de un hilo fino, con la pieza en agua | Sodick ALC400G, Sodick AQ600L (LN2W), Agie Classic Cut 2S | Sí: Wire Contour (contorneado por hilo). Los archivos de postprocesado para hilo se enumeran en [Postprocesado](@/guide/check-and-post/posting.md#post-processors). Consulte [EDM](@/guide/operations/operations-edm.md). |
| EDM por penetración | chispas de un electrodo con forma | Cualquier máquina de penetración con palabras de estilo ISO | Una plantilla genérica `sinker-edm.mch` y el postprocesado `sinker-iso.cps`. Usted introduce sus códigos de EDM. |

## La impresión 3D sigue un camino distinto

Para **imprimir** una pieza en lugar de obtenerla por corte, la cadena es **CAD, después STL (o 3MF), después un laminador y después la impresora**. El laminador corta el modelo en capas y escribe el código G de la impresora. Esto queda **fuera del alcance de CamCraft**. CamCraft crea trayectorias de la herramienta para el corte, no capas para la impresión.

- **Laminadores de código abierto:** PrusaSlicer, OrcaSlicer, UltiMaker Cura, Bambu Studio, SuperSlicer.
- **Laminadores comerciales:** Simplify3D. Para impresoras de resina: Lychee Slicer y Chitubox.

La mayoría de los fabricantes de impresoras le remiten a uno de estos. Use el que tenga un perfil para su impresora.

<a id="design-files-native-and-neutral"></a>

## Archivos de diseño: nativos y neutros

Cada programa CAD guarda su propio archivo **nativo**. Contiene el historial completo de operaciones de modelado (croquis, extrusiones y redondeos que todavía puede editar). Un archivo **neutro**, como STEP, contiene solo la forma final, por lo que cualquier programa puede leerlo.

| Archivo | Procede de | Tipo | ¿Se abre en CamCraft? |
|---|---|---|---|
| `.sc`, `.solidcraft` | SolidCraft | Nativo | Sí, directamente |
| `.step`, `.stp` | Cualquier programa CAD (exportación) | Neutro, solo la forma | Sí, directamente |
| `.f3d` | Fusion | Nativo | No. CamCraft lo rechaza con un mensaje que lo nombra. Exporte STEP o conviértalo con Dutchman. |
| `.sldprt`, `.sldasm` | SolidWorks | Nativo | No. Exporte STEP o conviértalo con Dutchman. |
| `.ipt`, `.iam`, `.CATPart`, `.prt` | Inventor, CATIA, NX, Creo | Nativo | No. Exporte STEP o conviértalo con Dutchman. |
| `.stl`, `.obj` | Impresión 3D, escaneados | Solo triángulos | Sí, pero no hay curvas ni caras verdaderas. Consulte [Primer arranque](@/guide/getting-started/first-run.md). |
| `.dxf` | Dibujos 2D | Perfiles 2D | Sí, como un perfil sobre la pieza en bruto. Consulte [Colocar un perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). |
| `.svg` | Inkscape, Illustrator, logotipos, rótulos | Gráficos vectoriales 2D | Sí, como perfil sobre la pieza en bruto, mediante los comandos `import_svg` de MCP y de script. La ventana de escritorio todavía no tiene un elemento de menú SVG. |

Hay dos vías desde el programa CAD de otra persona:

- **Exportar a STEP.** Conserva solo la forma y funciona en todas partes.
- **Convertir con Dutchman.** Conserva un historial editable en SolidCraft.

**Dutchman** es un conversor independiente de archivos CAD nativos a diseños de SolidCraft. Lee archivos nativos de varios programas CAD y escribe un diseño de SolidCraft (`.sc`). Conserva operaciones editables donde tienen correspondencia, y conserva la forma final donde no la tienen. Después, SolidCraft edita el diseño y CamCraft mecaniza la pieza. Dutchman está en una fase temprana de desarrollo: compruebe en su resultado qué se ha transferido. No forma parte de CamCraft.

- [dutchmancad.xyz](https://dutchmancad.xyz/)
- [github.com/dutchman-cad/dutchman](https://github.com/dutchman-cad/dutchman)

## Quién cubre cada paso

| Conjunto | CAD | CAM | Postprocesado | Control numérico | Máquina | Nota |
|---|---|---|---|---|---|---|
| SolidCraft y CamCraft | Sí | Sí | Sí | | | Dos aplicaciones. CamCraft abre `.sc` y STEP directamente e incluye sus propios postprocesados. |
| Fusion | Sí | Sí | Sí | | | Una sola aplicación para diseño, CAM y postprocesados. |
| SolidWorks y un complemento CAM | Sí | Sí | Sí | | | CAD de SolidWorks. CAM y postprocesados del complemento. |
| Tormach y PathPilot | | | | Sí | Sí | El fabricante de la máquina suministra el control numérico. PathPilot se basa en LinuxCNC. |
| Mach3 o Mach4 | | | | Sí | | Un programa de control numérico para PC, para muchas máquinas de aficionado y máquinas reconvertidas. Necesita una tarjeta de movimiento. |

<a id="machine-file-and-post-what-each-one-answers"></a>

## Archivo de máquina y postprocesado: a qué responde cada uno

Los dos archivos describen el lado de la máquina, pero para lectores distintos. El **archivo de máquina** es para CamCraft. El **postprocesado** es para el control numérico.

**Archivo de máquina (`.mch`): "What can this machine physically do?" (¿Qué puede hacer físicamente esta máquina?)**

- Recorridos y límites del recorrido de los ejes (X, Y, Z, ejes de mesa giratoria A y B, ejes del hilo U y V).
- Cinemática: dónde está situado un eje de mesa giratoria y en qué sentido gira.
- Rango de velocidad del husillo y potencia, y límites de avance.
- Capacidad del cambiador de herramientas.
- Para corte por hilo: sus códigos de EDM y los datos del hilo.
- Qué postprocesado ofrece CamCraft para la máquina, cuando el archivo indica uno.

CamCraft lo usa para planificar y para comprobar. Rechaza una trayectoria de la herramienta que la máquina no puede alcanzar. **Show work envelope** dibuja el recorrido de la máquina como un contorno en la vista. Un ejemplo es `assets/machines/tormach-770mx-microarc4.mch`. Consulte [Tipos de máquina](@/guide/check-and-post/machines.md).

**Postprocesado (`.cps`): "How does this control want it written?" (¿Cómo quiere este control numérico que esté escrito?)**

- Las palabras G, M y T, y cuáles acepta el control numérico.
- Formato numérico (punto decimal, dígitos, pulgadas o mm).
- Cabecera del programa, cambio de herramienta, refrigerante y fin de programa.
- Arcos (I/J o R), ciclos fijos y decalajes de origen.
- Detalles del dialecto, como Heidenhain Klartext frente a DIN/ISO.

Un ejemplo es `assets/posts/tormach.cps`. Consulte [Postprocesado](@/guide/check-and-post/posting.md#post-processors).

Un postprocesado puede servir para muchas máquinas. Varios archivos de máquina comparten el postprocesado de Tormach PathPilot, por ejemplo. Una máquina necesita el postprocesado que habla su control numérico. Un archivo de máquina por sí solo no significa que exista un postprocesado correspondiente.

## Herramientas: lo tercero que necesita el postprocesado

Además de la pieza y la máquina, el CAM necesita sus **herramientas de corte**: diámetro, número de dientes, radio de la esquina, longitud y portaherramientas. El control numérico tiene su propia **tabla de herramientas**: números de posición, y las longitudes y los diámetros que ha medido. El **número** de herramienta relaciona ambas cosas. El postprocesado escribe `T5 M6`, y el control numérico busca la herramienta 5.

| En CamCraft | Importación y exportación |
|---|---|
| Un **catálogo** integrado de herramientas comunes entre las que elegir | `.camtools`: la biblioteca propia de CamCraft, con portaherramientas |
| Su **biblioteca**: guarde herramientas y reutilícelas en distintos proyectos | `.csv`: la tabla de herramientas de Tormach PathPilot |
| **Portaherramientas**: elija de la biblioteca de portaherramientas, o dibuje un perfil de portaherramientas | `.TCM`: la biblioteca de herramientas de Hurco WinMax |
| **Números de herramienta** que usted define para que coincidan con las posiciones de su máquina | |

Al importar una tabla de un controlador se traen también sus números de herramienta, de modo que los programas postprocesados llaman a las herramientas correctas. Consulte [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md) para ver los pasos, los modos de importación y las limitaciones.

## Qué entra y qué sale de CamCraft

| | Importa | Exporta |
|---|---|---|
| **Modelo de pieza** | STEP, `.sc`, STL, OBJ | Permanece en el proyecto |
| **Perfiles** | DXF, SVG | Permanece en el proyecto |
| **Tools** | `.camtools`, `.csv` de PathPilot, `.TCM` de Hurco, modelos del cuerpo de la herramienta | `.camtools`, `.csv` de PathPilot, `.TCM` de Hurco |
| **Machine** | Archivos de máquina `.mch` | Se editan y se guardan en el proyecto |
| **Fixtures** | Modelos de tornillo de banco y de utillaje. Consulte [Sujeción de la pieza](@/guide/set-up/workholding.md). | |
| **Program** | | Código G mediante el postprocesado elegido, y hojas de preparación |
| **Proyecto** | `.cc` (archivos antiguos: `.camproj`) | `.cc` (todo lo anterior en un solo archivo; un archivo `.camproj` todavía se abre) |

## Parejas de máquina y postprocesado

Estos archivos de máquina y postprocesados se incluyen con CamCraft. Un archivo de máquina es un punto de partida: compare el recorrido, las herramientas y la distancia de seguridad que indica con los de su máquina real. [Postprocesado](@/guide/check-and-post/posting.md#post-processors) tiene la lista completa.

| Máquina | Control numérico | Archivo de máquina | Postprocesado | Estado |
|---|---|---|---|---|
| Tormach 770MX con microARC 4 | PathPilot | `tormach-770mx-microarc4.mch` | `tormach.cps` | Incluido |
| Plasma Tormach 1300PL | PathPilot | `tormach-1300pl.mch` | `tormach-plasma.cps` | Incluido |
| Sienci AltMill 2x4, 4x4 y 4x8 | grblHAL | `sienci-altmill-4x4.mch` y los otros dos tamaños | `grblhal.cps` | Incluido |
| Fresadoras Haas | Haas | `haas-vf2.mch` y otros | `haas.cps` | Incluido |
| Fresadora con control numérico Heidenhain | Heidenhain TNC (DIN/ISO) | Ninguno específico | `heidenhain.cps` | Incluido |
| Fehlmann Picomax 55 | iTNC 530 (Klartext) | `fehlmann-picomax55.mch` | `heidenhain-klartext.cps` | Incluido |
| Fresadora LinuxCNC | LinuxCNC | `linuxcnc-3axis.mch` | `linuxcnc.cps` | Incluido |
| Fresadora Mach3 | Mach3 | Plantillas de la época de Mach3: `tormach-pcnc770.mch`, `tormach-pcnc770-s3.mch`, `tormach-pcnc1100-s1.mch`, `tormach-pcnc1100-s2.mch`, `tormach-pcnc1100-s3.mch` | `mach3.cps` | Incluido. Seleccione el postprocesado manualmente y compruebe el control numérico instalado. |
| Fresadora Mach4 | Mach4 | Ninguno específico | `mach4.cps` | Incluido |
| Máquina de corte por hilo Sodick ALC400G | **No confirmado.** El postprocesado está escrito para Mark 21 / EX21. | `sodick-alc400g.mch` | `sodick-wire.cps` | Incluido. Seleccione el postprocesado manualmente. No se ha confirmado que el control numérico ALC400G sea compatible con el postprocesado Mark 21. |
| Máquina de corte por hilo Sodick LN2W (AQ400L, AQ600L) | LN2W | `sodick-aq600l.mch` | `sodick-ln2w.cps` | Incluido. Solo milímetros. Antes del corte, sustituya los valores tecnológicos de ejemplo (condiciones de corte, alturas de las guías) por los valores de su control numérico. |
| Máquina de corte por hilo Brother HS-70A | Brother HS | `brother-hs70a.mch` | `brother-hs-wire.cps` | Borrador, no verificado en un control numérico. Introduzca los recorridos y sustituya las condiciones de ejemplo. Lea `docs/user-guide/brother-hs70a-first-test.md` antes del primer corte. |

## ¿Qué postprocesado elijo?

1. **Identifique su control numérico.** Busque la marca y el modelo en la pantalla de inicio o en la placa de características del control numérico: por ejemplo, Siemens 840D sl, Fanuc 0i-MF, PathPilot, Mach4, grblHAL o Sodick LN2W. La marca de la máquina no basta: un mismo modelo de fresadora router puede suministrarse con controles numéricos distintos.
2. **Use una coincidencia exacta.** Si CamCraft tiene un postprocesado para ese control numérico, úselo. Use el archivo de máquina correspondiente cuando exista.
3. **Si no, elija el dialecto más parecido.** La mayoría de las fresadoras de estilo Fanuc leen el postprocesado Fanuc. LinuxCNC y PathPilot son parientes cercanos. Siemens y Heidenhain tienen sus propios postprocesados.
4. **Primero, un corte en vacío.** La primera vez que pruebe un postprocesado, haga un corte en vacío (husillo parado, Z elevado). Anote cada línea que el control numérico rechace o sobre la que muestre una advertencia.
5. **¿Aún no le sirve ninguno?** Pregunte en el [Discord de CamCraft](https://discord.gg/bBWjkAgX5) o abra una incidencia. Indique el modelo del control numérico y sus mensajes. Describa lo que quiere el control numérico. No envíe programas creados con otro software CAM.

<a id="at-the-machine"></a>

## En la máquina

El programa está escrito. Antes del corte del metal, ocurren tres cosas en el control numérico.

1. **Cargue el programa.** Use una memoria USB, una carpeta compartida en red o DNC. Algunas máquinas admiten una tarjeta SD. PathPilot, Mach4 y LinuxCNC abren el archivo directamente. Los controles numéricos industriales pueden necesitar un número de programa o un nombre de archivo determinado.
2. **Defina el decalaje de origen y las longitudes de herramienta.**
   - El **decalaje de origen** (`G54` y los demás) indica dónde está el punto cero de la pieza. Búsquelo con un buscador de aristas o un palpador.
   - Las **longitudes de herramienta** se miden por contacto, o con un medidor de herramientas, y se guardan en la tabla de herramientas del control numérico bajo cada número de herramienta.
   - La hoja de preparación de CamCraft indica qué punto cero y qué herramientas espera el programa. Consulte [Hojas de preparación](@/guide/set-up/setups.md#setup-sheets).
3. **Pruébelo.** Haga un **corte en vacío** por encima de la pieza (una prueba en seco). Después, ejecute en **bloque a bloque** con el **corrector de avance** reducido durante los primeros movimientos, y mantenga una mano cerca de la parada de avance. Compruebe la primera profundización y cada cambio de herramienta antes de dejar que el programa se ejecute. Consulte [Puesta a prueba](@/guide/fundamentals/proving-out.md).

## Cómo puede ayudar a que CamCraft sea compatible con su máquina

La mayoría de las máquinas y postprocesados nuevos proceden de propietarios que nos cuentan qué hace su control numérico. Las comprobaciones en máquinas reales son la mejor prueba que podemos obtener.

**Comparta, por favor:**

- **Su máquina y su control numérico:** marca, modelo, modelo del control numérico y versión del software, tomados de la pantalla de inicio o de la placa de características.
- **Los manuales del fabricante:** manuales de programación o de uso y listas de códigos G, M y T del fabricante de la máquina o del control numérico, en PDF o como enlace.
- **Lo que acepta su control numérico**, con sus propias palabras. Por ejemplo: "da una alarma con G21", "quiere Z0 antes del roscado", "los arcos necesitan R, no I/J".
- **Los mensajes de alarma exactos**, y la línea que causó cada uno.
- **Los resultados de cortes en vacío y pruebas en seco** de los programas de CamCraft que le enviemos.
- **Las cifras de su máquina:** recorridos, rango del husillo, capacidad del cambiador de herramientas, disposición de la mesa giratoria, alturas de las guías.

**No comparta, por favor:**

- Programas creados con otro software CAM.
- Archivos de postprocesado de otros productos CAM.
- Capturas de pantalla o documentos de otro software CAM.
- Nada que esté sujeto a un NDA, ni archivos que no tenga permiso para transmitir a terceros.

CamCraft se desarrolla en sala limpia (clean-room). Puede aprender de los documentos del fabricante de la máquina y del comportamiento de su máquina. Nunca aprende del código ni de la salida de otro producto CAM.

Envíelo al [Discord de CamCraft](https://discord.gg/bBWjkAgX5), o abra una incidencia en [NeoTech/Camcraft](https://github.com/NeoTech/Camcraft/issues).

## Palabras que oirá

Estos términos también están en el [glosario](@/guide/reference/glossary.md).

| Término | Significado |
|---|---|
| **STEP** (`.step`, `.stp`) | El formato de modelo 3D neutro que leen la mayoría de los programas CAD y CAM. |
| **Archivo nativo** (`.f3d`, `.sldprt`) | El archivo propio de un programa CAD, con su historial de operaciones editable. |
| **Dutchman** | Un conversor de archivos CAD nativos a diseños de SolidCraft. |
| **`.sc`** | Un archivo de diseño de SolidCraft. CamCraft lo abre directamente. |
| **Datos CL** | Posición de la herramienta de corte (cutter location): la lista neutra de posiciones de la herramienta que el CAM genera antes de cualquier postprocesado. |
| **Código G** | El programa de texto que ejecuta el control numérico, con un movimiento o comando por línea. |
| **Dialecto** | La variante del código G propia de un control numérico. Dos controles numéricos pueden discrepar sobre una misma palabra. |
| **Work offset** (`G54` y otros) | Dónde está el punto cero de la pieza sobre la mesa; lo fija el operario en la máquina. |
| **Corrector de herramienta** (`H`, `D`) | La longitud y el radio medidos de una herramienta, guardados en el control numérico bajo su número de herramienta. |
| **Número de alojamiento o número de herramienta** | El número `T` que llama el programa. Debe coincidir con la herramienta cargada en ese lugar en la máquina. |
| **Bloque a bloque** | El control numérico ejecuta una línea y luego espera. Es la forma segura de recorrer paso a paso un programa nuevo. |
| **Ensayo en vacío o corte en vacío** | Ejecutar el programa sin cortar, para encontrar de forma segura las alarmas y los movimientos erróneos. |

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmodel-to-machine.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmodel-to-machine.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
