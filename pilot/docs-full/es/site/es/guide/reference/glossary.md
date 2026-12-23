+++
title = "Glosario"
description = "Qué significan los términos de CamCraft, con las palabras que usa la aplicación, y la página de la guía que trata cada uno."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Cada entrada explica cómo usa CamCraft el término y enlaza a la página de la guía que lo trata en profundidad. Los términos se enumeran por orden alfabético.

**Adaptive.** Un tipo de operación de mecanizado de fresado 2D que desbasta un área con pasadas adaptativas, y también una de las estrategias de cajera 3D. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md).

**Capacidades.** La máscara que un postprocesado `.cps` declara en su manifiesto: 1 para fresado y 2 para torneado. Un postprocesado que no declara ninguna máscara se interpreta como que no hace torneado, de modo que CamCraft nunca adivina lo que admite un dialecto. Consulte [Postprocesado](@/guide/check-and-post/posting.md#post-processors).

**Pieza en bruto heredada.** El material que deja un amarre. Un amarre posterior puede tomarlo como origen de su pieza en bruto en lugar de la pieza en bruto original, de modo que la verificación y el mecanizado de restos ven el material ya eliminado. Los amarres nuevos también pueden heredar la pieza en bruto y el corrector de trabajo del amarre activo. Consulte [Amarres](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Colisión.** Un movimiento que golpea un utillaje. El postprocesado comprueba si hay colisiones en todo el programa y se niega a escribirlo cuando un movimiento provoca una. Consulte [Postprocesado](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**Datos CL.** Datos de posición de la herramienta de corte (cutter location): la lista neutra de posiciones de la herramienta que el CAM produce antes de que cualquier postprocesado la convierta en G-code. Consulte [Del modelo a la máquina](@/guide/model-to-machine.md#the-five-steps).

**Dialecto.** La variante de G-code propia del controlador, que escribe un script de postprocesado. La página Post ofrece los dialectos por su nombre. Consulte [Postprocesado](@/guide/check-and-post/posting.md#post-processors).

**Prueba en vacío.** Ejecutar un programa sin cortar (un corte en vacío), para detectar de forma segura alarmas y movimientos erróneos. Consulte [Del modelo a la máquina](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Un conversor independiente de archivos CAD nativos a diseños de SolidCraft (`.sc`). No forma parte de CamCraft. Consulte [Del modelo a la máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generar.** Calcula la trayectoria de la herramienta de una operación de mecanizado y la comprueba. Una generación que no puede crear una trayectoria de la herramienta segura se detiene con un mensaje que nombra el ajuste o la geometría que causa el fallo, y nunca deja una trayectoria de la herramienta parcial. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md#generating).

**Sobrecorte.** Material eliminado de la pieza allí donde un corte del programa penetra en el modelo. El postprocesado rechaza un programa con un sobrecorte, y Deviate muestra dónde está. Consulte [Interpretar un rechazo](@/guide/reference/refusals.md#common-post-refusals).

**Portaherramientas.** El portaherramientas que sujeta la herramienta de corte. El perfil de un portaherramientas se dibuja en el editor de herramientas o se toma de la biblioteca de portaherramientas, y un portaherramientas que golpea la pieza se señala como advertencia en la operación de mecanizado. La guía ofrece los detalles en [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md#holders-and-profiles).

**Cuerpo del portaherramientas.** El cuerpo del portaherramientas, la sección situada por encima de su punta que dibuja la pestaña Body del editor de herramientas. Se comprueba contra la pieza igual que el resto del portaherramientas. Consulte [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Herramienta motorizada.** Una herramienta accionada en la torreta de un torno o de una máquina mill-turn. Cuando una trayectoria de la herramienta indica ángulos C del husillo, se trata de trabajo con herramienta motorizada: la palabra S acciona la herramienta motorizada y la pieza gira solo en C. Consulte [Amarres](@/guide/set-up/setups.md#machines).

**MCP.** El Model Context Protocol. `camcraft-cli mcp` ofrece CamCraft como servidor MCP, de modo que un agente de IA puede manejarlo sin interfaz gráfica mediante los mismos comandos reversibles que usa la ventana. Consulte [Postprocesado](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** En CamCraft, un torno (un centro de torneado multitarea) que además realiza fresado con herramienta motorizada, normalmente en un eje C, de modo que hace fresado y torneado en un solo amarre. Mill-turning en el grupo Setup muestra tanto los grupos de operaciones de mecanizado de fresado como los de torneado. La máquina integrada es `millturn.mch` (Multitasking 5-axis). El mismo término se usa a veces para el torneado en una fresadora, que es un amarre distinto: consulte esa entrada. Consulte [Amarres](@/guide/set-up/setups.md#machines).

**Modelo.** Una retícula 3D importada, un archivo STEP o un diseño de SolidCraft (STL, OBJ, STEP, `.sc` o `.solidcraft`) que describe la pieza. Impórtelo con **Model** en el grupo File. Consulte [Primera ejecución](@/guide/getting-started/first-run.md#a-first-toolpath).

**Archivo nativo.** El archivo propio de un programa CAD (`.f3d`, `.sldprt`), con su historial de operaciones de modelado editable. CamCraft no lo abre: exporte a STEP o conviértalo con Dutchman. Consulte [Del modelo a la máquina](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operación de mecanizado.** Un paso de mecanizado: una herramienta, una zona de corte y la forma de cortarla, que se definen en sus pestañas Geometry, Heights, Passes, Lead in / Lead out, Feeds y (en algunos tipos) Machine. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md).

**Pieza.** La pieza física que se mecaniza. Los modelos la describen, los cortes para obtenerla se hacen en la pieza en bruto y Deviate compara la pieza en bruto mecanizada con ella. Consulte [Primera ejecución](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocesado.** Un postprocesado: un script `.cps` que convierte las operaciones de mecanizado en el programa NC de un controlador concreto. Un amarre elige su postprocesado en la página Post, o carga el suyo propio con **Load post (.cps)**. Consulte [Postprocesado](@/guide/check-and-post/posting.md#post-processors).

**Fidelidad reducida.** Un modelo STEP importado con una retícula más gruesa de lo que promete el importador. La página del modelo lo señala, y el filtro del programa no permite un postprocesado que se apoye en veredictos que el filtro no puede garantizar, hasta que el modelo se importe de nuevo con un límite de pasos mayor. Consulte [Primera ejecución](@/guide/getting-started/first-run.md#a-first-toolpath).

**Rechazo.** CamCraft se niega a realizar una acción que no puede hacer segura. Un postprocesado, un cambio o una generación rechazados no escriben nada e indican el motivo; no se trata de un fallo del programa. Consulte [Interpretar un rechazo](@/guide/reference/refusals.md).

**Material restante.** El material aún sin cortar tras las operaciones de mecanizado anteriores, a partir del cual trabajan las operaciones de mecanizado posteriores y el mecanizado de restos. **Frame rest** lleva la vista al peor punto sin cortar. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md#checking).

**Amarre.** Una forma de sujetar la pieza en una máquina: su pieza en bruto, corrector de trabajo, máquina, postprocesado, utillajes, herramientas y operaciones de mecanizado. Consulte [Amarres](@/guide/set-up/setups.md).

**Hoja de amarre.** Una página de texto para un amarre que enumera sus herramientas en orden de cambio, con las longitudes de corte y de avance rápido y el tiempo estimado. **Export setup sheets…** las escribe; el postprocesado no. Consulte [Amarres](@/guide/set-up/setups.md#setup-sheets).

**Bloque a bloque.** Un modo del control numérico que ejecuta una línea y luego espera. Es la forma segura de recorrer paso a paso un programa nuevo. Consulte [Puesta a punto](@/guide/fundamentals/proving-out.md).

**Obsoleta.** Una operación de mecanizado cuya trayectoria de la herramienta ya no coincide con sus datos de entrada: el modelo, la pieza en bruto, la herramienta, el corrector de trabajo o sus propios ajustes cambiaron después de generarla. Una operación de mecanizado obsoleta impide el postprocesado hasta que se genere de nuevo. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md#generating).

**Profundidad de pasada.** La profundidad de corte por pasada a lo largo del eje de la herramienta, un ajuste de la pestaña Passes. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md#the-settings-tabs).

**Paso lateral.** La distancia lateral entre pasadas adyacentes, un ajuste de la pestaña Passes. Auto aplica la ley de la cresta cuando el tipo de operación de mecanizado la ofrece. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md#the-settings-tabs).

**Voladizo.** La longitud desde la punta de la herramienta hasta la cara de la punta del portaherramientas: la ranura helicoidal más el mango, que se muestra en el perfil del portaherramientas de la herramienta. Consulte [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md#holders-and-profiles).

**Pieza en bruto.** El bloque sin mecanizar del que se corta la pieza: una caja, un cilindro o una copia de un modelo, que se define con **Stock** en el grupo Setup. La verificación y la simulación realizan el corte en ella. Consulte [Amarres](@/guide/set-up/setups.md).

**Creces.** Material que se deja en la pieza para que lo elimine una operación de mecanizado posterior, y que se define como **Stock to leave** en la pestaña Passes. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md#the-settings-tabs).

**Número de herramienta.** El número `T` al que llama un programa (también llamado número de posición). Debe coincidir con la herramienta cargada en ese lugar de la máquina y con la fila de la herramienta en la tabla de herramientas del control numérico. Consulte [Herramientas y bibliotecas de herramientas](@/guide/set-up/tools.md).

**Corrector de herramienta.** La longitud (`H`) y el radio (`D`) medidos de una herramienta, almacenados en el control numérico con su número de herramienta. Consulte [Del modelo a la máquina](@/guide/model-to-machine.md#at-the-machine).

**Husillo de la herramienta.** El husillo que hace girar la herramienta de corte, a diferencia del husillo de trabajo que sostiene el plato de garras. La S de un postprocesado de fresado lo acciona. Consulte [Amarres](@/guide/set-up/setups.md#machines).

**Trayectoria de la herramienta.** Los movimientos de la herramienta de corte que una operación de mecanizado genera y guarda en caché en la propia operación de mecanizado. **Paths** muestra a la vez todas las trayectorias guardadas en caché. Consulte [Operaciones de mecanizado](@/guide/operations/_index.md#generating).

**Torneado en una fresadora.** Una fresadora usada como torno: la pieza gira en el husillo de la fresadora, las herramientas de torneado se colocan sobre la mesa y cada herramienta tiene su propio corrector de trabajo. Algunos talleres también llaman a esto "mill-turn", pero no es el tipo Mill-turn de CamCraft (herramienta motorizada en un torno). CamCraft tiene para ello un modo de pieza en el husillo en un amarre de fresadora, que solo se configura mediante MCP. Todavía no se comprueban las colisiones de la punta de la pinza ni de las herramientas vecinas de la mesa: compruebe usted mismo esas holguras.

**Verificar.** La comprobación de todo el programa antes de escribirlo: la pieza en bruto simulada no tiene ningún sobrecorte, ningún movimiento golpea un utillaje y ningún movimiento supera un límite que declare la máquina montada. Consulte [Postprocesado](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** El sistema de coordenadas de pieza en el que está escrito el programa. Cada amarre tiene el suyo, y el postprocesado lo denomina de G54 a G59. Consulte [Amarres](@/guide/set-up/setups.md#work-offset).

**Corrector de trabajo.** La ubicación del sistema de coordenadas de pieza en la pieza en bruto, que se define con **Origin** en el grupo Setup. Las alturas medidas desde el corrector de trabajo leen el corrector del amarre. Consulte [Amarres](@/guide/set-up/setups.md#work-offset).

**Husillo de trabajo.** El husillo que sostiene el plato de garras en un torno o en una máquina mill-turn. Una sección de torneado se abre en él, y una velocidad de rpm constantes (G97) superior al valor admisible del plato de garras del amarre se rechaza en lugar de limitarse. Consulte [Amarres](@/guide/set-up/setups.md#machines).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
