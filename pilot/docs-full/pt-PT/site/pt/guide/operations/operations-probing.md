+++
title = "Apalpação"
description = "A operação Probe (apalpador): o que localiza, as suas definições e valores predefinidos, o que escreve no programa e as proteções em torno do estilete."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência de **Probe**, no grupo **Drilling** do friso de [operações](@/guide/operations/_index.md). Para os separadores em si e o que um clique seleciona, consulte essa página; para o significado geral de uma recusa, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas num documento em polegadas), os avanços em mm/min (in/min).

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## Apalpador (Probe)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vista de um apalpador a aproximar-se de uma superfície, a medir e a recuar.](../../../operation-paths.svg#Probe)

**Para:** medir a peça na máquina com um apalpador de toque no fuso e depois definir um deslocamento de ponto zero a partir do que este localiza ou verificar a peça em relação ao modelo. Não faz nenhum corte e não remove matéria-prima.

**A ferramenta.** Um apalpador de toque; qualquer outra coisa é recusada: "a probe operation mounts a touch probe, not a ..." (uma operação de apalpação monta um apalpador de toque, não outra ferramenta). O diâmetro da esfera do estilete é o diâmetro da ferramenta.

**Seleções.** Um elemento no separador Geometry serve de ponto de partida para a operação; a seleção escreve o modo, as direções e o contacto esperado, e um único anular reverte tudo:

- uma face plana: um toque **Face** contra a sua normal voltada para fora;
- uma aresta reta: um toque **Edge** na face lateral por baixo dela;
- um canto: um **Outside corner**, com um toque em X e um toque em Y;
- uma parede ou um rebordo vertical redondo: um **Bore centre** ou um **Boss centre**.

O que o apalpador não pode tocar de forma fiável é recusado: "the picked face is not planar - a face touch needs a flat face" (a face selecionada não é plana - um toque de face exige uma face plana); "the picked face looks down - the stylus only descends in Z; probe it from a side" (a face selecionada está virada para baixo - o estilete só desce em Z; apalpe-a por um lado); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (a face selecionada está inclinada em relação a X, Y e Z - um apalpador toca ao longo de um eixo); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (a parede selecionada não é vertical (um cone, um arredondamento ou uma parede inclinada) - o centro de um furo interno ou de uma saliência é localizado numa parede redonda vertical).

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Localizar | Face (Aresta, Canto exterior, Centro de furo interno, Centro de saliência, Saliência retangular / nervura, Bolsão retangular / ranhura) |
| Geometria | Tocar em direção a | -Z (um canto: direções de toque em X e Y, +Y para Y) |
| Geometria | Raio (furo interno / saliência) | 10 |
| Geometria | Comprimento em X / Largura em Y (retângulo) | 0 / 0 (0 ignora esse eixo) |
| Geometria | Contacto esperado em X / Y / Z | 0, 0, 0 (a seleção define-o) |
| Alturas | Distância de segurança (plano seguro) | 25 acima do topo da matéria-prima |
| Passes | Distância de segurança de aproximação | 5 |
| Passes | Distância de apalpação | 1 |
| Passes | Recuo | 1 |
| Passes | Profundidade abaixo da aresta / Distância para dentro do canto | 3 / 5 |
| Avanços | Avanço de procura / Avanço de medição | 300 / 30 |
| Máquina | Resultado | Definir G54 (Comunicar e parar, Definir G54 a G59) |
| Máquina | Tolerância | 0.5 |

Cada toque consiste numa procura rápida, um recuo e uma nova apalpação de medição lenta; um centro é a média dos toques em paredes opostas. Uma **saliência retangular** (ou uma nervura) é tocada de fora para dentro, com dois toques ao longo de X e dois ao longo de Y; num **bolsão retangular** (ou numa ranhura), o apalpador entra pelo centro e toca para fora. Um tamanho 0 ignora o respetivo eixo, pelo que uma nervura ou uma ranhura é apalpada num só eixo. Um retângulo também fornece o erro de tamanho em cada eixo apalpado: a distância entre os dois disparos menos a distância nominal (o efeito da esfera do estilete anula-se). Um valor positivo indica um elemento maior. O erro de tamanho é apenas comunicado; **Tolerance** aplica-se ao centro. A **Probe distance** é um limite de procura para além do contacto esperado, e não um destino: o apalpador para onde toca e gera um alarme se nada o tiver disparado até esse ponto.

**O que é escrito.** O pós-processador escreve cada toque como um movimento de apalpação (skip), o recuo como um movimento incremental a partir do ponto onde o estilete tiver disparado, e os movimentos entre os toques como movimentos protegidos que param em caso de contacto inesperado. Segue-se o resultado: com **Set G54..G59**, a posição encontrada é escrita nessa deslocação do zero peça; com **Report and stop**, nada é definido. Em qualquer dos casos, uma posição encontrada que esteja mais afastada do modelo do que **Tolerance** para o programa com uma mensagem, e um toque que não encontra nada gera um alarme.

**Os valores que um programa Tormach (PathPilot) comunica.** Todos os valores estão na unidade do programa (polegadas num programa G20, mm num programa G21). Cada valor tem uma linha `DEBUG` no ecrã de estado que indica a unidade; o programa não para por causa dela.

| Parâmetro | Localizar | Valor |
|---|---|---|
| `#190`, `#191` | todos os modos | o desvio de cada eixo localizado, pela ordem X, Y, Z: a posição encontrada menos a posição esperada. Um furo interno ou uma saliência fornece o erro do centro em X (`#190`) e em Y (`#191`) |
| `#192` | Centro de furo interno, Centro de saliência, um retângulo apalpado em X e Y | o erro de diâmetro (ou de tamanho) em X: o diâmetro medido entre os toques em X menos duas vezes o **Radius** ou, para um retângulo, o comprimento medido menos **Length in X** |
| `#193` | Centro de furo interno, Centro de saliência, um retângulo apalpado em X e Y | o erro de diâmetro (ou de tamanho) em Y, calculado da mesma forma com os toques em Y |

Um erro de diâmetro positivo indica um furo interno ou uma saliência maior do que o seu tamanho nominal. O diâmetro é a distância entre os dois disparos opostos mais o diâmetro da esfera do estilete (furo interno) ou menos esse diâmetro (saliência). O diâmetro da esfera é o diâmetro da ferramenta apalpador. O erro de diâmetro é apenas comunicado: não se lhe aplica nenhuma tolerância, e nunca altera uma deslocação do zero peça. O erro de tamanho de um retângulo é o mesmo valor obtido com os seus dois toques opostos, e a sua linha `DEBUG` também apresenta `DIA ERROR`. Um retângulo apalpado num só eixo (uma nervura ou uma ranhura) tem um único eixo localizado: o seu desvio é `#190` e o seu erro de tamanho é `#191`.

Os pós-processadores Fanuc, Haas, Sinumerik, Mazak, Doosan DNM e Tormach escrevem a apalpação. Os pós-processadores Heidenhain e Carvera recusam a apalpação. Um script de pós-processador que não consegue escrever um movimento de apalpador é recusado com uma mensagem que o identifica pelo nome ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (apalpação: este script de pós-processador não define onProbeMove - não consegue escrever um movimento de apalpação (skip), pelo que a operação de apalpação é recusada)). O pós-processador Tormach comunica os erros de tamanho de um furo interno, de uma saliência e de um retângulo. Os outros pós-processadores apenas definem ou verificam o centro.

**As proteções.**

- Cada movimento do estilete é avaliado em relação ao modelo: uma esfera que se aproxime da peça a uma distância inferior ao seu raio, em qualquer ponto antes ou depois do contacto esperado, é um estilete forçado através do material; isto é assinalado como invasão da peça (gouge), e o pós-processamento é retido. Um corpo de apalpador modelado também é avaliado acima do estilete.
- Uma distância de apalpação superior a 2 mm é assinalada ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (distância de apalpação no movimento indicado: a procura pode avançar essa distância para além do contacto esperado, mais do que os dois milímetros de sobrecurso que se consideram seguros para um estilete (o pós-processamento não é retido))).

**Recusas comuns:** "the back-off must not exceed the approach clearance" (o recuo não deve exceder a distância de segurança de aproximação); "probe feeds must be positive and the measuring feed no faster than the seek" (os avanços do apalpador devem ser positivos, e o avanço de medição não pode ser mais rápido do que o de procura); "an edge is probed along X or Y, not Z" (uma aresta é apalpada ao longo de X ou Y, não de Z); "a corner takes one X touch and one Y touch" (um canto requer um toque em X e um toque em Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (um furo interno com esse raio não tem espaço para a esfera do estilete e o respetivo recuo); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (uma saliência ou um bolsão retangular precisa de uma dimensão em X ou em Y; zero ignora um eixo); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (um bolsão com essa largura em X não tem espaço para a esfera do estilete e o respetivo recuo); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (o plano seguro em Z não fica acima do elemento apalpado com folga suficiente para a esfera do estilete e a aproximação); "the probe tolerance must be positive" (a tolerância do apalpador deve ser positiva); "the work offset to set must be one of G54..G59" (a deslocação do zero peça a definir deve ser uma das indicadas).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
