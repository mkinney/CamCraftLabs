+++
title = "Acabamento de superfície e tolerância"
description = "Passo lateral e altura da crista, sobre-metal de acabamento, definições de tolerância e como manter as cotas entre preparações."
weight = 6
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

## Os princípios

**Altura da crista.** Uma ferramenta esférica ou de ponta arredondada que avança lateralmente sobre uma superfície curva deixa uma crista entre os passes. Para uma esfera de raio `R` e um passo lateral `s`, a altura da crista é `h = R - sqrt(R^2 - (s/2)^2)`, aproximadamente `s^2 / (8R)`. Para atingir uma altura pretendida, o passo lateral é de aproximadamente `sqrt(8 R h)`. Reduzir o passo lateral para metade reduz a crista a um quarto, com o dobro do tempo de corte. Num fundo plano maquinado com uma fresa de topo reto, o passo lateral não deixa crista, mas tem de haver sobreposição na mesma.

**Sobre-metal de acabamento.** Deixe uma camada pequena e uniforme para o passe de acabamento e corte-a com uma carga ligeira e constante. Com material a menos, a ferramenta de acabamento roça no desbaste irregular; com material a mais, sofre deflexão.

**Tolerância do modelo e tolerância da trajetória do utensílio.** O modelo tem tolerâncias dimensionais (o que o desenho permite). A trajetória do utensílio tem a sua própria tolerância: o maior erro resultante da aproximação de curvas por movimentos curtos. Mantenha a tolerância da trajetória do utensílio bem dentro da tolerância da peça, por exemplo, uma fração desta. Um valor mais apertado gera programas maiores e movimentos mais lentos na máquina.

**Manter a tolerância entre preparações.** Cada novo aperto acrescenta erro de posição. Os elementos que têm de manter uma relação apertada entre si são, de preferência, cortados na mesma preparação ou posicionados a partir de uma referência comum, como um furo mandrilado ou uma face maquinada.

## O que o CamCraft faz

- **Cusp height** é uma definição das operações de fresagem. Nos tipos de acabamento 3D, é o limite que rege o acabamento: as linhas e os níveis são espaçados a partir dela, pelo que a crista fica próxima da altura de crista definida (um pouco maior quando essa altura é grosseira). Quando o passo lateral está em **Auto**, o CamCraft calcula-o a partir da altura de crista e da ferramenta pela lei da crista; um passo lateral indicado prevalece sobre esse cálculo.
- **Chord tolerance** está disponível nos padrões de acabamento 3D que oferecem linhas e arcos ajustados. Limita o erro de corda quando esses movimentos seguem o modelo. **Auto** utiliza um quarto da altura de crista. Isto controla a aproximação das curvas, independentemente da altura da crista entre os passes.
- **Uma verificação de crista** no acabamento 3D comunica uma crista que fica fora da tolerância. É apresentada e identificada na operação, mas é uma observação de qualidade e nunca bloqueia o pós-processamento (não é um gouge (invasão da peça) nem uma colisão).
- **Stock to leave** é o sobre-metal de acabamento.
- As **Setups** transportam a matéria-prima e a deslocação do zero peça de uma preparação para outra (**Carry stock and WCS over**), e uma preparação posterior pode ver o material deixado por uma anterior. Consulte [Preparações](@/guide/set-up/setups.md).

O CamCraft não lê tolerâncias do modelo e não verifica uma medida programada em relação a um desenho. O programa é uma trajetória em direção à geometria do modelo; se a peça cumpre o desenho, isso decide-se medindo-a. A precisão da preparação entre reapertos depende da sua fixação da peça e da referenciação por toque, e não é algo que o CamCraft possa verificar.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
