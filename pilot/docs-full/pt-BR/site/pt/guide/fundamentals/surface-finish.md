+++
title = "Acabamento de superfície e tolerância"
description = "Passo lateral e altura da crista, sobremetal de acabamento, configurações de tolerância e como manter a medida entre preparações."
weight = 6
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

## Os princípios

**Altura da crista.** Uma ferramenta esférica ou de ponta arredondada que avança lateralmente sobre uma superfície curva deixa uma crista entre os passes. Para uma esfera de raio `R` e um passo lateral `s`, a altura da crista é `h = R - sqrt(R^2 - (s/2)^2)`, aproximadamente `s^2 / (8R)`. Para atingir uma altura desejada, o passo lateral é de aproximadamente `sqrt(8 R h)`. Reduzir o passo lateral à metade reduz a crista a um quarto, com o dobro do tempo de corte. Em um fundo plano usinado com uma fresa de topo reto, o passo lateral não deixa crista, mas ainda assim precisa haver sobreposição.

**Sobremetal de acabamento.** Deixe uma camada pequena e uniforme para o passe de acabamento e faça o corte dela com uma carga leve e constante. Com pouco material, a ferramenta de acabamento esfrega sobre o desbaste irregular; com material demais, ela sofre deflexão.

**Tolerância do modelo e tolerância da trajetória da ferramenta.** O modelo tem tolerâncias dimensionais (o que o desenho permite). A trajetória da ferramenta tem sua própria tolerância: o maior erro decorrente da aproximação de curvas por movimentos curtos. Mantenha a tolerância da trajetória da ferramenta bem dentro da tolerância da peça, por exemplo, uma fração dela. Um valor mais apertado gera programas maiores e movimentos mais lentos na máquina.

**Manter a tolerância entre preparações.** Cada nova fixação acrescenta erro de posição. Para os elementos que precisam manter uma relação apertada entre si, o melhor é fazer o corte deles na mesma preparação ou posicioná-los a partir de uma referência comum, como um furo mandrilado ou uma face usinada.

## O que o CamCraft faz

- **Cusp height** é uma configuração das operações de fresagem. Nos tipos de acabamento 3D, ela é o limite que rege o acabamento: as linhas e os níveis são espaçados a partir dela, de modo que a crista fica em torno da altura de crista definida (um pouco maior quando essa altura é grosseira). Quando o passo lateral está em **Auto**, o CamCraft o calcula a partir da altura de crista e da ferramenta pela lei da crista; um passo lateral informado prevalece sobre esse cálculo.
- **Chord tolerance** está disponível nos padrões de acabamento 3D que oferecem linhas e arcos ajustados. Ela limita o erro de corda quando esses movimentos seguem o modelo. **Auto** usa um quarto da altura de crista. Isso controla a aproximação das curvas, separadamente da altura da crista entre os passes.
- **Uma verificação de crista** no acabamento 3D informa uma crista que fica fora da tolerância. Ela é mostrada e identificada na operação, mas é uma observação de qualidade e nunca bloqueia o pós-processamento (não é um gouge (corte indevido no modelo) nem uma colisão).
- **Stock to leave** é o sobremetal de acabamento.
- As **Setups** levam a matéria-prima e o deslocamento de ponto zero de uma preparação para outra (**Carry stock and WCS over**), e uma preparação posterior pode ver o material deixado por uma anterior. Consulte [Preparações](@/guide/set-up/setups.md).

O CamCraft não lê tolerâncias do modelo e não confere uma medida programada com um desenho. O programa é uma trajetória em direção à geometria do modelo; se a peça atende ao desenho, isso se decide medindo-a. A precisão da preparação entre as novas fixações depende da sua fixação da peça e do zeramento por toque, e não é algo que o CamCraft possa verificar.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
