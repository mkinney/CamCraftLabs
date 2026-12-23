+++
title = "Rigidez, vibración y flexión"
description = "Por qué las herramientas largas, las paredes delgadas y los amarres poco rígidos cortan mal, y qué cambiar."
weight = 4
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Los principios

**Relación entre longitud y diámetro de la herramienta.** Una herramienta se flexiona como una viga en voladizo: la flexión crece con el cubo de su voladizo y disminuye con la cuarta potencia de su diámetro. Con un voladizo superior a unas cuatro veces su diámetro, una herramienta necesita cortes más ligeros, y a partir de unas seis veces necesita cortes mucho más ligeros. Una herramienta flexionada corta una pared cónica y deja la pieza más ancha abajo que arriba.

**Paredes y fondos delgados.** Una pared delgada se flexiona alejándose de la herramienta, recupera su posición y entonces se vuelve a cortar, lo que produce vibración, medidas deficientes y un acabado basto. Un fondo delgado hace lo mismo bajo carga axial.

**Conserve material de la pieza en bruto para dar rigidez, y haga su acabado al final.** Haga el desbaste mientras la pieza aún es un bloque grueso y rígido. Deje creces de acabado y corte a medida los elementos delgados en una pasada final ligera, idealmente en varias pasadas poco profundas, para que la pared quede apoyada en el material sin cortar que hay por debajo de la herramienta.

**Movimiento de la pieza.** El corte libera tensiones en el material, y el apriete puede deformar una pieza delgada. Hacer el desbaste de ambos lados antes del acabado de cualquiera de ellos, y aflojar y volver a apretar suavemente antes de una pasada de acabado, son formas habituales de dejar que se asiente.

**Cuando vibra.** El chatter es una vibración autoexcitada: un tono regular y una superficie ondulada. Cambie una cosa cada vez: reduzca la inmersión radial de la fresa, acorte el voladizo, compruebe la sujeción de la pieza y después suba o baje un poco la velocidad del husillo (la velocidad que evita una resonancia se encuentra probando). Reducir el avance con la misma velocidad suele empeorarlo, porque la viruta queda demasiado delgada.

## Qué hace CamCraft

- **Stock to leave** en la pestaña Passes (pasadas) son las creces de acabado: el desbaste se detiene a esa distancia antes del modelo, y una operación de mecanizado posterior hace el acabado. Coloque el acabado al final de la secuencia; consulte [Orden de operaciones](@/guide/check-and-post/order-of-operations.md).
- **Los puentes de sujeción de contorneado** (número, anchura y altura de los puentes) mantienen una pieza perfilada unida a la pieza en bruto mientras se corta su contorno.
- **La anchura de fresado, la profundidad de pasada y la inmersión de la fresa** se definen en cada operación de mecanizado, por lo que una pasada de acabado ligera en una pared delgada es una operación de mecanizado aparte con sus propios ajustes.
- **Los portaherramientas y el voladizo** se guardan con la herramienta, y las colisiones con ellos se comprueban ([Selección de herramientas](@/guide/fundamentals/tool-selection.md)).
- **Workholding** (la sujeción de la pieza) y los utillajes pertenecen al amarre, y las colisiones con los utillajes se comprueban; consulte [Sujeción de la pieza](@/guide/set-up/workholding.md).

CamCraft no modela la flexión de la herramienta, la deformación elástica de la pieza ni la vibración. No puede advertirle de que una pared es demasiado delgada o una herramienta demasiado larga para un corte. Esa valoración, y la comprobación del primer corte, le corresponden a usted.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
