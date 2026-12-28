+++
title = "Particularidades del postprocesado y de la máquina"
description = "El bloque inicial, las unidades, la salida por punto central de la herramienta y la comprobación del primer programa en una máquina nueva."
weight = 8
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Los principios

**Un postprocesado es un dialecto.** La misma trayectoria de la herramienta se escribe de forma distinta para distintos controles numéricos: cómo se llama un cambio de herramienta, cómo se escribe un ciclo fijo, qué palabras admite un control numérico en una misma línea.

**Un bloque inicial seguro.** Un programa no debe depender de lo que haya dejado el anterior. El primer bloque declara los modos de forma explícita: posicionamiento absoluto (G90), compensación del radio desactivada (G40), compensación de longitud de herramienta cancelada (G49), ciclos fijos cancelados (G80), el decalaje de origen (G54 y sus equivalentes) y el plano. Después, el cambio de herramienta y la compensación de longitud.

**Pulgadas o milímetros.** Un control numérico que el último programa dejó en pulgadas lee las cifras en milímetros como pulgadas, un error de 25 veces. La unidad se indica con G20 (pulgadas) o G21 (milímetros), en un bloque propio antes de cualquier movimiento, según RS-274.

**Con punto central de la herramienta (TCP) o sin él.** En una máquina con ejes basculantes, o bien el control numérico puede mantener la punta de la herramienta en el punto programado mientras los ejes se inclinan (TCP, también llamado RTCP o TCPM, con una palabra como G43.4), o bien el programa puede escribirse en función de las posiciones de los ejes. Una máquina de tres ejes no tiene ninguna de las dos cosas.

**El primer programa de una máquina nueva.** Primero haga un corte en vacío. Compruebe las unidades, los números de decalaje de origen y de longitud de herramienta con los que tiene la máquina, el sentido de giro del husillo y cómo gestiona un cambio de herramienta. Después pase a [validar el programa](@/guide/fundamentals/proving-out.md).

## Qué hace CamCraft

- **Los postprocesados integrados** son scripts. Entre otros, hay para Fanuc, Haas, Siemens 840D, Heidenhain, Mazak, Tormach PathPilot, Makera Carvera y Fanuc Lathe. También puede cargar los suyos. El amarre elige su postprocesado y su máquina; consulte [Amarres](@/guide/set-up/setups.md) y [Tipos de máquina](@/guide/check-and-post/machines.md).
- **Bloques iniciales.** En cada operación de mecanizado, el postprocesado de la familia Fanuc escribe el modo absoluto, el decalaje de origen, la compensación del radio desactivada, la compensación de longitud cancelada y los ciclos fijos cancelados, y después el cambio de herramienta y la compensación de longitud. Los postprocesados de Fanuc y de Haas indican ambos el plano XY.
- **Unidades.** El ajuste **Program units** del documento elige milímetros o pulgadas para la visualización y para el programa postprocesado. El archivo de máquina no lo elige. Los postprocesados de Fanuc y de Haas escriben G21 (milímetros) o G20 (pulgadas) en un bloque propio antes de cualquier movimiento. El postprocesado de Carvera rechaza un documento en pulgadas porque su firmware solo admite milímetros. Compruebe que el primer bloque coincida con las unidades que espera su control numérico.
- **Salida inclinada.** El postprocesado de Fanuc activa su modo de punto central de la herramienta (G43.4) cuando la trayectoria de la herramienta inclina la herramienta. El flujo intermedio está especificado de modo que un postprocesado que mantenga la máquina en mecanizado prismático rechace un registro inclinado en lugar de reinterpretarlo ([la especificación del flujo](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Consulte [Tipos de máquina](@/guide/check-and-post/machines.md) y [Operaciones de mecanizado multieje](@/guide/multi-axis/operations-multiaxis.md).
- **Los archivos de máquina** declaran datos (recorrido de los ejes, intervalo de revoluciones del husillo, cambiador de herramientas, roscado rígido, códigos de refrigerante), y el programa se comprueba con los datos declarados. Un archivo de máquina no garantiza que una máquina real sea segura: compruebe sus cifras con el manual. La forma de documentar una máquina nueva se explica en la [guía de incorporación de máquinas](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md).

La salida del postprocesado es siempre un primer borrador. Lea el primer programa línea por línea con el manual de su control numérico antes de ejecutarlo. Consulte [Postprocesado](@/guide/check-and-post/posting.md).

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=es&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
