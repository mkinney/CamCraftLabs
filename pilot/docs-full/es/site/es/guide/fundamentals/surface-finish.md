+++
title = "Acabado de la superficie y tolerancia"
description = "Anchura de fresado y altura de cresta, creces de acabado, ajustes de tolerancia y mantenimiento de las medidas entre amarres."
weight = 6
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Los principios

**Altura de cresta.** Una fresa esférica o una herramienta de punta redonda que avanza lateralmente sobre una superficie curva deja una cresta entre pasadas. Para una bola de radio `R` y una anchura de fresado `s`, la altura de la cresta es `h = R - sqrt(R^2 - (s/2)^2)`, aproximadamente `s^2 / (8R)`. Para conseguir una altura objetivo, la anchura de fresado es aproximadamente `sqrt(8 R h)`. Reducir a la mitad la anchura de fresado reduce la cresta a la cuarta parte, con el doble de tiempo de corte. En un fondo plano con una fresa frontal plana, la anchura de fresado no deja cresta, pero debe seguir habiendo recubrimiento.

**Creces de acabado.** Deje una capa pequeña y uniforme para la pasada de acabado y córtela con una carga ligera y constante. Si es demasiado poca, la herramienta de acabado roza sobre un desbaste irregular; si es demasiada, se flexiona.

**Tolerancia del modelo frente a la de la trayectoria de la herramienta.** El modelo tiene tolerancias dimensionales (lo que permite el plano de taller). La trayectoria de la herramienta tiene su propia tolerancia: el error máximo al aproximar curvas con movimientos cortos. Mantenga la tolerancia de la trayectoria de la herramienta holgadamente dentro de la tolerancia de la pieza, por ejemplo una fracción de ella. Un valor más estricto produce programas más grandes y movimientos más lentos en la máquina.

**Mantener la tolerancia entre amarres.** Cada nuevo apriete añade error de posición. Los elementos que deben mantener una relación estrecha conviene cortarlos en el mismo amarre, o posicionarlos a partir de un elemento de referencia común, como un agujero mandrinado o una cara mecanizada.

## Qué hace CamCraft

- **Cusp height** (altura de cresta) es un ajuste de las operaciones de mecanizado de fresado. En los tipos de acabado 3D es el límite admisible del acabado: las líneas y los niveles se espacian a partir de él, de modo que la cresta es aproximadamente la altura de cresta indicada (algo mayor con una altura de cresta grande). Cuando la anchura de fresado está en **Auto**, CamCraft la calcula a partir de la altura de cresta y de la herramienta mediante la ley de las crestas; una anchura de fresado indicada expresamente la sustituye.
- **Chord tolerance** (tolerancia de cuerda) está disponible en los patrones de acabado 3D que ofrecen líneas y arcos ajustados. Limita el error de cuerda cuando esos movimientos siguen el modelo. **Auto** usa la cuarta parte de la altura de cresta. Esto regula la aproximación de las curvas, independientemente de la altura de la cresta entre pasadas.
- **Una comprobación de crestas** en el acabado 3D avisa de una cresta que queda fuera de la tolerancia. Se muestra y se indica en la operación de mecanizado, pero es una observación de calidad y nunca impide el postprocesado (no es ni un sobrecorte ni una colisión).
- **Stock to leave** es el exceso para mecanizar en el acabado.
- **Setups** traspasan la pieza en bruto y el decalaje de origen de un amarre a otro (**Carry stock and WCS over**), y un amarre posterior puede ver el material que dejó uno anterior. Consulte [Amarres](@/guide/set-up/setups.md).

CamCraft no lee las tolerancias del modelo ni comprueba una medida programada con un plano de taller. El programa es una trayectoria de la herramienta hacia la geometría del modelo; si la pieza cumple el plano de taller se decide midiéndola. La precisión del amarre al volver a sujetar depende de su sujeción de la pieza y de la toma de origen por contacto, no es algo que CamCraft pueda verificar.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
