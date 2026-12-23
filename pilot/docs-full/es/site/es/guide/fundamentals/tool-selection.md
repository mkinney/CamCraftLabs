+++
title = "Selección de herramienta y alcance"
description = "Elegir la herramienta más corta que llegue, y cómo comprueba CamCraft el alcance y los portaherramientas."
weight = 2
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Los principios

**La herramienta más corta que llegue.** La rigidez de una herramienta disminuye con el cubo de su longitud sin apoyo. Use la herramienta más corta y el menor voladizo (la longitud desde la cara del portaherramientas hasta la punta) que llegue al elemento más profundo con holgura para el portaherramientas. Consulte [Rigidez](@/guide/fundamentals/rigidity.md).

**Diámetro en relación con la pieza.** Una herramienta no puede hacer el corte de una esquina interior más viva que su propio radio, por lo que el menor radio de esquina interior limita la herramienta más grande que sirve para el acabado de esa esquina. En el desbaste se puede usar una herramienta mayor; después, una más pequeña limpia lo que queda (mecanizado de restos, consulte [Estrategia de trayectoria de la herramienta](@/guide/fundamentals/toolpath-strategy.md)). En una cajera estrecha, la herramienta también debe caber en la anchura más estrecha con espacio para moverse.

**Número de dientes y material.** Un número de dientes menor deja más espacio para la viruta, lo que conviene para materiales blandos y pastosos y para ranuras profundas. Un número de dientes mayor permite un avance más alto con el mismo avance por diente y da un acabado más fino en materiales más duros. El metal duro trabaja más rápido y es más rígido que el HSS, pero se astilla con más facilidad ante los golpes.

**Holgura del portaherramientas.** El portaherramientas es más ancho que la herramienta de corte. Al bajar junto a una pared o dentro de una cajera, el portaherramientas o el mango pueden golpear la pieza o una brida antes de que lo haga la punta.

## Qué hace CamCraft

Cada herramienta guarda su diámetro, la longitud de corte, el diámetro y la longitud del mango, el diámetro y la longitud del portaherramientas, el número de canales, el material del filo y si tiene corte en el centro. Un portaherramientas también puede ser un cuerpo modelado, una malla o un perfil dibujado, y en ese caso las comprobaciones leen el cuerpo en lugar de un simple cilindro.

- **El alcance se comprueba al generar el taladrado.** Una broca no puede penetrar en el material más allá de la longitud útil de sus canales, y su portaherramientas no debe tocar la pieza en bruto en ningún movimiento. Las dos comprobaciones lo rechazan e indican por su nombre el elemento afectado, antes de que la trayectoria de la herramienta pueda llegar al postprocesado.
- **Las notas de alcance en fresado** identifican una cajera, Adaptive, Offset o contorneado 2D cuyo corte es más profundo que la longitud de corte de la herramienta. La nota no detiene por sí sola el postprocesado; eso lo deciden las comprobaciones de colisión del mango y del portaherramientas.
- **Las colisiones se comprueban en el programa simulado.** La simulación marca los movimientos en los que el mango o el portaherramientas atraviesan material, en los que un movimiento hace pasar la herramienta a través de un utillaje y en los que un movimiento rápido atraviesa la pieza en bruto. Los movimientos marcados se señalan en la vista, y un programa con marcas no se postprocesa. Cada movimiento se evalúa a la altura de cada uno de sus puntos, incluidos arcos y hélices: un movimiento helicoidal para retirar la herramienta, o una fresa de roscar que sube desde el fondo de un agujero, se indica allí donde su mango o portaherramientas pasa junto a una pared por debajo de la parte superior de esta, y un arco que baja al otro lado de una pared solo después de haberla salvado no se indica.
- **Los límites de herramienta de la máquina** (longitud y diámetro de herramienta que admite el almacén) se comprueban con la máquina montada cuando esta los declara.

Lo que CamCraft no tiene es un informe aparte del «menor radio interior de esta pieza frente a su herramienta». Una herramienta demasiado grande para una esquina simplemente deja material allí; **Deviate** muestra el material restante, y el mecanizado de restos con una herramienta más pequeña puede quitarlo.

Consulte [Operaciones de mecanizado](@/guide/operations/_index.md) y el [glosario](@/guide/reference/glossary.md) para los términos sobre portaherramientas y voladizo.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
