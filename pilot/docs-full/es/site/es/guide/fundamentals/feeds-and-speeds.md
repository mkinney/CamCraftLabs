+++
title = "Avances y velocidades"
description = "Velocidad de corte, avance por diente, inmersión de la fresa y adelgazamiento de la viruta, y dónde los guarda y limita CamCraft."
weight = 1
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Los avances y las velocidades son los dos números que deciden si un corte es rápido, limpio y soportable: a qué velocidad gira la herramienta y a qué velocidad avanza.

## Los principios

**Surface speed** es la rapidez con la que el filo se desplaza a través del material en el diámetro exterior de la herramienta. Depende del material de la pieza y del material de la herramienta, no del tamaño de la herramienta. **El avance por diente** (`fz`) es la cantidad de material que arranca cada diente por revolución. Si es demasiado pequeño, el filo roza en lugar de cortar y sufre desgaste; si es demasiado grande, el filo se sobrecarga.

Las dos fórmulas que los convierten en ajustes de la máquina:

- velocidad del husillo: `n = Vc x 1000 / (pi x D)`, con `Vc` en m/min, `D` en mm y `n` en rpm (en unidades imperiales, `n = Vc x 12 / (pi x D)` con `Vc` en pies por minuto y `D` en pulgadas);
- velocidad de avance: `vf = fz x z x n`, donde `z` es el número de dientes.

**Inmersión de la fresa.** La inmersión radial (`ae`, la anchura de fresado) es la parte del diámetro que está lateralmente dentro del corte; la inmersión axial (`ap`, la profundidad de pasada) es la profundidad. Una gran profundidad axial con una inmersión radial pequeña es la forma habitual de aprovechar toda la longitud de corte.

**Adelgazamiento de la viruta.** Cuando la inmersión radial es menor que la mitad del diámetro, cada diente sale del corte antes de haber arrancado una viruta de espesor completo. La viruta real es más fina que `fz`. En un corte con hombro recto (a escuadra), la relación es `2 x sqrt(r - r^2)`, con `r = ae / D`. Para mantener el espesor de viruta previsto con anchuras de fresado pequeñas, aumente el avance programado según la inversa de esa relación. La compensación tiene un límite: con anchuras de fresado muy pequeñas, el factor se dispara, por lo que se mantiene limitado.

**Avances de profundización y de rampa.** Al profundizar, la herramienta recibe carga axial, que es donde una fresa frontal es más débil y la viruta no puede salir, por lo que el avance de profundización es mucho menor que el avance de corte. Una entrada en rampa o en hélice reparte el descenso en una trayectoria de la herramienta más larga.

**Interpretar el corte.** Un sonido constante y uniforme es correcto. Un chillido o un traqueteo indican que la velocidad o la inmersión de la fresa son incorrectas. La viruta debe salir en forma de rizos limpios y de color uniforme. Una viruta azul u oscura en acero, o una viruta fundida y soldada en aluminio, indica demasiado calor para el avance. Son indicios para los primeros cortes, no cifras.

**Una máquina menos rígida** necesita menos inmersión de la fresa y un avance menor antes de necesitar una velocidad menor. Reducir la inmersión radial suele ser el primer cambio.

## Qué hace CamCraft

En la pestaña **Feeds** de una operación de mecanizado:

- **Spindle speed** se muestra y se puede editar en rpm, o como velocidad de corte a partir del diámetro de la herramienta: m/min en un documento en milímetros y pies de superficie por minuto (SFM) en uno en pulgadas. La velocidad se guarda en la herramienta.
- **Feed** y **Plunge feed** son valores independientes de la operación de mecanizado.
- **Climb milling** es una casilla de verificación (consulte [Estrategia de trayectoria de la herramienta](@/guide/fundamentals/toolpath-strategy.md)).
- El grupo **Cutting data** contiene el material de la pieza de trabajo del documento, el material del filo de la herramienta (HSS o metal duro) y el número de canales. Cuando los tres están indicados, **Suggested** muestra unas rpm y un avance iniciales calculados con las fórmulas anteriores. Nada cambia hasta que haga clic en **Apply suggestion**, y la aplicación es un solo paso que se puede deshacer.
- `camcraft-tools speeds` rechaza un diámetro de herramienta que sea cero, negativo, no finito o superior a 1000 mm, y un diámetro tan pequeño que la velocidad del husillo o el avance se desborden. En ese caso no imprime ninguna cifra. El rechazo nombra el material de la herramienta y el diámetro. El comando admite un diámetro superior a 0 y de hasta 1000 mm. La función **Suggest feeds and speeds** de la biblioteca de herramientas también rechaza un diámetro que no sea superior a cero.
- Las cifras de la sugerencia proceden de una pequeña tabla integrada de grupos de materiales de la pieza de trabajo, que incluye metales, plásticos y materiales derivados de la madera para fresado con router, con valores iniciales conservadores. Son un punto de partida, no un límite. La sugerencia respeta el límite del husillo de la máquina del amarre. Si no hay ninguna máquina montada, respeta el límite del archivo de máquina predeterminado, que es aquel con el que el postprocesado comprueba el amarre, por lo que el postprocesado acepta las rpm sugeridas. Las notas lo indican entonces ("no machine is mounted on this setup: the post checks it against the default machine file" (no hay ninguna máquina montada en este amarre: el postprocesado lo comprueba con el archivo de máquina predeterminado)). La tabla no abarca todos los tipos de herramienta: cuando no puede sugerir valores, lo indica nombrando el tipo.
- La compensación del adelgazamiento de la viruta se aplica solo cuando la operación de mecanizado indica una carga de inmersión óptima. El desbaste adaptativo la indica.
- Las herramientas de torno pueden indicar una velocidad de corte constante y un avance por revolución; el postprocesado escribe entonces velocidad de corte constante con un tope de rpm máximas.

**Límites que impone CamCraft.** La sugerencia se limita al intervalo de revoluciones del husillo y al avance máximo declarados de la máquina montada, y cada recorte se indica en la sugerencia. Aparte de esto, el filtro del programa se niega a hacer el postprocesado de una operación de mecanizado cuya herramienta gire por encima o por debajo de las rpm declaradas de la máquina, y de una cuya potencia estimada en el husillo supere la potencia declarada de la máquina (solo cuando se han indicado la máquina, el material, el número de dientes y la inmersión de la fresa; CamCraft no afirma nada a partir de una cifra no declarada).

Un amarre que hace girar la pieza de trabajo puede indicar además un **límite de rpm de la sujeción de la pieza** (el límite nominal del plato de garras o de la pinza). Con velocidad de corte constante, el máximo de rpm pasa a ser el menor entre el de la máquina, el de la herramienta y el de la sujeción de la pieza. Con rpm constantes, una operación de mecanizado que supere ese límite se rechaza con un mensaje que la nombra, en lugar de recortar sus rpm, porque el corte se planificó a esa velocidad. Esto incluye el torneado con la pieza en el husillo en una fresadora, que requiere el límite nominal de la pinza. El fresado normal no hace girar la pieza de trabajo. Consulte [Amarres](@/guide/set-up/setups.md) y [Sujeción de la pieza](@/guide/set-up/workholding.md).

CamCraft no mide el sonido ni el color de la viruta y no modela la rigidez de la máquina. En el primer corte es donde se comprueba si las cifras son adecuadas.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
