+++
title = "Evacuación de viruta y refrigerante"
description = "Cómo sacar la viruta de los cortes profundos y los ajustes de refrigerante que escribe CamCraft."
weight = 5
+++

> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

## Los principios

**La viruta debe salir del corte.** La viruta que se queda en una cajera o ranura profunda se vuelve a cortar. Eso calienta el filo, marca la superficie y puede atascar la herramienta. El riesgo aumenta con la profundidad, con las ranuras estrechas (donde la viruta no tiene adónde ir) y con los materiales pegajosos.

**Cajeras y ranuras profundas.** Corte en pasos de profundidad limitada en lugar de usar toda la longitud de corte. En una ranura, la viruta solo puede salir por el canal de la herramienta, así que use un corte más ligero, una profundidad de pasada menor o una herramienta con un número de dientes menor.

**Taladrado con picoteo.** En un agujero profundo, entre picoteos se retira la herramienta, parcialmente o por completo, para evacuar la viruta y que el refrigerante pueda llegar a la punta. Un agujero con una profundidad mayor que unos pocos diámetros suele necesitarlo.

**Aire, niebla o inundación.** El refrigerante por inundación enfría y arrastra la viruta, y es adecuado para el acero y los cortes profundos. La niebla es más ligera. Un soplo de aire elimina la viruta y evita el choque térmico que un refrigerante intermitente provoca en el metal duro; es una opción habitual para el aluminio y los plásticos. El refrigerante pasante por la herramienta lleva fluido a la punta en un agujero profundo.

## Qué hace CamCraft

- **Taladrado con picoteo.** El ajuste **Cycle** de la operación de mecanizado de taladrado ofrece **Peck** para romper la viruta y **Deep peck (full retract)** para retirar la herramienta por completo entre picoteos, además de los ciclos fijos de taladrado, roscado y mandrinado. **Peck depth** fija el incremento. **Dwell at bottom** se aplica a los ciclos fijos que lo admiten.
- **Stepdown** limita la profundidad de cada nivel en cajeras y ranuras.
- **Coolant** se elige en cada operación de mecanizado: **Off**, **Flood**, **Mist**, **Air** o **Through tool**. El postprocesado activa el código propio de la máquina para la operación de mecanizado. **Air** es un soplo de aire que elimina la viruta sin ningún líquido. Una opción para la que la máquina no declara ningún código, como el aire en una máquina cuyo archivo no incluye el aire entre sus refrigerantes, o el refrigerante pasante por la herramienta en una máquina que no lo tiene, bloquea el postprocesado con un mensaje que la nombra, en lugar de escribirse por suposición. El archivo de máquina declara los modos de refrigerante; consulte [Tipos de máquinas](@/guide/check-and-post/machines.md). En una máquina cuyo único refrigerante es el aire, las operaciones de mecanizado nuevas empiezan con **Air**.
- **El valor predeterminado viene de la máquina.** Una operación de mecanizado nueva empieza con el refrigerante que su archivo de máquina declara como predeterminado. En los routers Grbl, grblHAL, TinyG y Sienci AltMill, las operaciones de mecanizado nuevas empiezan con **Off**: la mayoría de los routers de aficionado no tienen refrigerante por inundación, y su pin M8 a menudo no está cableado o acciona otra cosa. Flood y Mist siguen disponibles para un router que los tenga. Con un archivo de máquina que no declara ningún valor predeterminado, las operaciones de mecanizado nuevas empiezan con **Flood**, o con su primer refrigerante si no declara inundación. Una operación de mecanizado conserva el refrigerante que tiene guardado, así que el postprocesado de un documento existente se hace como antes.
- **Un documento conserva su propia copia de la máquina.** En un documento guardado antes de que existiera este valor predeterminado, las operaciones de mecanizado nuevas siguen empezando con **Flood**. Vuelva a elegir la máquina en el selector de máquinas para obtener su valor predeterminado.

CamCraft no modela la viruta, así que no puede avisarle de que una ranura se va a atascar. Observe con atención el primer corte.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28es%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28es%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
