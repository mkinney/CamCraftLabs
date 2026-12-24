+++
title = "Estratexia de traxectoria"
description = "Desbaste adaptativo e convencional, fresado en concordancia e en oposición, estratexias de acabado e mecanizado do material restante."
weight = 3
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

## Os principios

**O desbaste convencional** baleira un caixeado en aneis por desprazamento ou en pasadas paralelas de ida e volta. Nas esquinas e cando se pecha un anel, a ferramenta entra de súpeto en contacto con máis material, así que a carga dá un pico. O avance e a profundidade deben axustarse para o punto máis desfavorable.

**O desbaste adaptativo (de contacto constante)** dá forma á traxectoria para que o contacto da ferramenta co material se manteña preto dun límite fixado en todas partes, con arcos en lugar de xiros bruscos. Como a carga é estable, permite un corte axial máis fondo e un avance maior, e reparte o desgaste por toda a lonxitude de corte.

**Fresado en concordancia fronte a fresado en oposición.** No fresado en concordancia, a ferramenta xira no mesmo sentido que o avance no punto de contacto: a labra comeza grosa e remata fina. Adoita dar un mellor acabado e menos rozamento, e tira da ferramenta cara ao corte, así que precisa unha máquina sen folgos. O fresado en oposición comeza fino e remata groso, e empurra a ferramenta cara a fóra. Ao desbastar unha superficie con casca dura, ás veces é preferible este último. O fresado en concordancia é a opción habitual por defecto.

**Escoller unha estratexia de acabado segundo a superficie.** Para as paredes empinadas convéñen as pasadas que seguen niveis de Z constante (waterline). Para as zonas pouco inclinadas e planas convéñen as pasadas paralelas de ida e volta que seguen a superficie, porque nunha pasada a Z constante a separación medra a medida que a superficie se aplana. Para os fondos planos abonda unha soa pasada plana. A maioría das pezas 3D precisan as dúas cousas: dividir segundo a pendente, para que cada estratexia corte as superficies nas que funciona ben.

**Mecanizado do material restante.** Despois dunha ferramenta grande, queda material nas esquinas e nas zonas estreitas. Unha operación posterior cunha ferramenta máis pequena pode limitarse só a esas zonas en lugar de volver cortar todo.

## Que fai CamCraft

- **Adaptive** é un tipo de operación (2D). O seu **Method** escolle **Spiral** (espiral) ou **Trochoidal** (trocoidal), con **Optimal load** e **Stock to leave** na lapela Passes (pasadas). O método Trochoidal ofrece tamén **Max engagement**, **Loop width** e **Return** (**Auto**, **Microlift** ou **Retract**). **Forward step** pertence á operación de ranura independente Trochoidal Slot. O caixeado 3D tamén ten unha estratexia adaptativa por nivel.
- **Climb milling** é unha caixa de verificación na lapela Feeds (avances) dos tipos de fresado.
- **3D Finish** ofrece Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral (espiral), Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph e Flow. **Steep and shallow** divide a superficie segundo a pendente, cun axuste para cada lado.
- **Rest roughing** é unha caixa de verificación no caixeado 3D: unha escaleira de peche fai o corte do que os niveis deixan sen cortar. Entre amarres, a peza en bruto pódese traspasar desde o amarre anterior, de modo que as comprobacións posteriores vexan o que deixou o anterior.
- O acabado Pencil percorre as esquinas cóncavas que unha bóla de referencia máis grande deixa sen cortar.

A lista completa de tipos e dos seus axustes está na páxina [Operacións](@/guide/operations/_index.md); a súa ordenación trátase en [Orde das operacións](@/guide/check-and-post/order-of-operations.md).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
