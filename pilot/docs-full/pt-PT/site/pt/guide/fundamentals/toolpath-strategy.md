+++
title = "Estratégia da trajetória do utensílio"
description = "Desbaste adaptativo e convencional, fresagem a puxar e fresamento tangencial discordante, estratégias de acabamento e maquinagem de sobras."
weight = 3
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Os princípios

**O desbaste convencional** limpa um bolsão em anéis paralelos (offset) ou em varrimento. Nos cantos e quando um anel se fecha, a ferramenta passa de repente a apanhar mais material, pelo que a carga tem um pico. O avanço e a profundidade têm de ser definidos para o pior ponto.

**O desbaste adaptativo (de envolvimento constante)** molda a trajetória para que o envolvimento da ferramenta se mantenha próximo de um limite definido em todos os pontos, com arcos em vez de curvas bruscas. Como a carga é constante, permite um corte axial mais fundo e um avanço maior, e distribui o desgaste por todo o comprimento da ranhura da ferramenta.

**Fresagem a puxar versus fresamento tangencial discordante.** Na fresagem a puxar, a ferramenta roda no mesmo sentido do avanço no ponto de contacto: a apara começa espessa e termina fina. Normalmente dá um melhor acabamento e menos atrito, e puxa a ferramenta para dentro do corte, pelo que exige uma máquina sem folga (backlash). O fresamento tangencial discordante começa fino e termina espesso, e empurra a ferramenta para fora. O desbaste de uma carepa dura à superfície favorece por vezes este método. A fresagem a puxar é a predefinição habitual.

**Escolha da estratégia de acabamento em função da superfície.** As paredes íngremes pedem passes que seguem níveis de Z constantes (waterline). As zonas pouco inclinadas e planas pedem passes que seguem a superfície em varrimento, porque num passe waterline o espaçamento aumenta à medida que a superfície fica mais plana. Os fundos pedem um único passe plano. A maioria das peças 3D precisa de ambos: divida por inclinação, para que cada estratégia corte as superfícies em que é boa.

**Maquinagem de sobras.** Depois de uma ferramenta grande, fica material nos cantos e nas zonas estreitas. Uma operação posterior com uma ferramenta menor pode ser limitada apenas a essas zonas, em vez de voltar a cortar tudo.

## O que o CamCraft faz

- **Adaptive** é um tipo de operação (2D). O seu **Method** escolhe **Spiral** ou **Trochoidal**, com **Optimal load** e **Stock to leave** no separador Passes. O método trocoidal também oferece **Max engagement**, **Loop width** e **Return** (**Auto**, **Microlift** ou **Retract**). **Forward step** pertence à operação separada Trochoidal Slot. O bolsão 3D também tem uma estratégia adaptativa por nível.
- **Climb milling** é uma caixa de verificação no separador Feeds (avanços) dos tipos de fresagem.
- **3D Finish** oferece Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph e Flow. **Steep and shallow** divide a superfície por inclinação, com uma definição para cada lado.
- **Rest roughing** é uma caixa de verificação no bolsão 3D: uma sequência final de níveis corta o que os níveis deixam por cortar. Entre preparações, a matéria-prima pode ser trazida da preparação anterior, para que as verificações posteriores vejam o que a anterior deixou.
- O acabamento Pencil percorre os cantos côncavos que uma fresa esférica de referência maior deixa por maquinar.

A lista completa dos tipos e das respetivas definições está na página [Operações](@/guide/operations/_index.md); a sua ordenação é tratada em [Ordem das operações](@/guide/check-and-post/order-of-operations.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
