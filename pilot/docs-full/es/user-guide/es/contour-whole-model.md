> **Trabajo en curso.** Esta es una vista previa de la traducción, no la documentación oficial. Para consultar la documentación real, vaya a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour en un modelo completo

> Esta página es una traducción automática. Ningún hablante nativo la ha revisado todavía. Si difiere de la página en inglés, la página en inglés es la correcta.

Un **2D Contour** sin caras ni aristas seleccionadas hace el corte alrededor de toda la pieza. Cuando la pieza crece hacia fuera por debajo de Top Z (un hombro, un escalón, un chaflán), el contorneado sigue cada contorno inferior y más ancho hasta Bottom Z.

## Un contorno nuevo se mecaniza por niveles desde Top Z

El contorneado no conoce el contorno de la pieza en bruto. Considera que el material que está fuera de la pieza llega hasta Top Z, o hasta la parte superior de la pieza en bruto cuando esta sobresale por encima de Top Z. Un contorno que llega más allá de todas las pasadas de corte anteriores se corta desde Top Z hacia abajo, con una profundidad de pasada cada vez. La primera pasada del contorno nuevo nunca queda enterrada en el nivel donde aparece ese contorno.

## La tira fina de un chaflán que se ensancha muy poco a poco

Un contorno que llega menos de 0.05 mm más allá de las pasadas de corte anteriores no se mecaniza por niveles desde Top Z. Se corta solo en su propio nivel. Esa pasada corta también la tira fina que queda fuera de las pasadas anteriores, en toda la altura desde Top Z hasta la pasada, en un solo corte.

Esto ocurre con un chaflán que se ensancha muy poco a poco o con una ligera conicidad: cada banda de profundidad crece entonces menos de 0.05 mm. Un caso medido: un chaflán circular que crece 0.02 mm por cada mm de profundidad, con una profundidad de pasada de 2 mm, deja tiras de 0.04 mm de ancho. La última banda hace el corte de su tira de 20 mm de altura, desde Top Z hasta Bottom Z.

La inmersión radial de la fresa en un corte así es inferior a 0.05 mm, como en una pasada de acabado ligera, pero se da en toda la longitud de filo que está dentro del corte. Si su herramienta o su material no lo soportan, utilice una profundidad de pasada menor, o corte el chaflán con su propia operación de mecanizado.

## Notas que da el contorneado

- "the outline changes between Z a and Z b but has no floor level there" (el contorno cambia entre Z a y Z b, pero ahí no tiene nivel de fondo): una pared entre dos bandas de profundidad no tiene ningún nivel donde la herramienta pueda situarse sin tocar la pieza. No se hace el corte de esa pared. Utilice una profundidad de pasada menor.
- "the ring at (x, y) has no floor level between Z a and Z b" (el anillo en (x, y) no tiene nivel de fondo entre Z a y Z b): lo mismo para un contorno de una banda que hace el corte de otros contornos.
- "stock stays near (x, y) between the sweeps of two outlines" (queda material de la pieza en bruto cerca de (x, y) entre los barridos de dos contornos): el contorneado no elimina el material de la pieza en bruto entre las pasadas alrededor de dos contornos.
- "levels below skipped" (niveles inferiores omitidos): un contorno termina sobre material sólido de la pieza, y ninguna banda posterior hace el corte de los niveles que hay por debajo. Cuando no se puede seccionar la pieza, el contorneado, en cambio, se detiene ahí con un mensaje que lo nombra. Un agujero que se estrecha más abajo no genera ninguna nota de este tipo: el agujero más estrecho se corta en la banda siguiente.

---

**Sugerir un cambio:** [corregir la traducción](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28es%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) o [corregir el texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28es%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=es&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
