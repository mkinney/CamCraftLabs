+++
title = "Estratégia de trajetória da ferramenta"
description = "Desbaste adaptativo e convencional, fresamento concordante e fresamento tangencial discordante, estratégias de acabamento e usinagem de sobras."
weight = 3
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Os princípios

**O desbaste convencional** limpa um bolsão em anéis paralelos (offset) ou em varredura. Nos cantos e quando um anel se fecha, a ferramenta de repente passa a cortar mais material, e por isso a carga dá um pico. O avanço e a profundidade precisam ser definidos para o pior ponto.

**O desbaste adaptativo (de engajamento constante)** molda a trajetória para que o engajamento da ferramenta fique próximo de um limite definido em todos os pontos, com arcos em vez de curvas bruscas. Como a carga é constante, ele permite um corte axial mais profundo e um avanço maior, e distribui o desgaste por todo o comprimento do canal.

**Fresamento concordante versus fresamento tangencial discordante.** No fresamento concordante, a ferramenta gira no mesmo sentido do avanço no ponto de contato: o cavaco começa grosso e termina fino. Ele geralmente dá um acabamento melhor e menos atrito, e puxa a ferramenta para dentro do corte, por isso exige uma máquina sem folga (backlash). O fresamento tangencial discordante começa fino e termina grosso, e empurra a ferramenta para longe. O desbaste de uma carepa dura na superfície às vezes favorece esse método. O concordante é o padrão habitual.

**Escolha da estratégia de acabamento conforme a superfície.** Paredes íngremes pedem passes que seguem níveis de Z constantes (waterline). Áreas pouco inclinadas e planas pedem passes que seguem a superfície em varredura, porque em um passe waterline o espaçamento aumenta à medida que a superfície fica mais plana. Fundos pedem um único passe plano. A maioria das peças 3D precisa dos dois: divida por inclinação, para que cada estratégia corte as superfícies em que é boa.

**Usinagem de sobras.** Depois de uma ferramenta grande, sobra material nos cantos e nas áreas estreitas. Uma operação posterior com uma ferramenta menor pode ser limitada apenas a essas áreas, em vez de cortar tudo novamente.

## O que o CamCraft faz

- **Adaptive** é um tipo de operação (2D). Seu **Method** escolhe **Spiral** ou **Trochoidal**, com **Optimal load** e **Stock to leave** na aba Passes. O método Trochoidal também oferece **Max engagement**, **Loop width** e **Return** (**Auto**, **Microlift** ou **Retract**). **Forward step** pertence à operação separada Trochoidal Slot. O bolsão 3D também tem uma estratégia adaptativa por nível.
- **Climb milling** é uma caixa de seleção na aba Feeds dos tipos de fresamento.
- **3D Finish** oferece Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph e Flow. **Steep and shallow** divide a superfície por inclinação, com um ajuste para cada lado.
- **Rest roughing** é uma caixa de seleção no bolsão 3D: uma sequência final de níveis corta o que os níveis deixam sem cortar. Entre preparações, a matéria-prima pode ser trazida da preparação anterior, para que as verificações posteriores vejam o que a anterior deixou.
- O acabamento Pencil percorre os cantos côncavos que uma fresa esférica de referência maior deixa sem usinar.

A lista completa dos tipos e de seus ajustes está na página [Operações](@/guide/operations/_index.md); a ordenação deles é tratada em [Ordem das operações](@/guide/check-and-post/order-of-operations.md).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
