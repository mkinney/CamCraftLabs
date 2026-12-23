+++
title = "Apalpação"
description = "A operação Probe (apalpador): o que ela localiza, seus ajustes e valores padrão, o que ela grava no programa e as proteções em torno do estilete."
weight = 3
aliases = ["guide/operations-probing/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-probing.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência de **Probe**, no grupo **Drilling** da faixa de opções de [operações](@/guide/operations/_index.md). Para as guias em si e o que um clique seleciona, consulte essa página; para o significado geral de uma recusa, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas em um documento em polegadas), os avanços em mm/min (in/min).

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## Apalpador (Probe)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-probe" /> }} ![Vista de um apalpador que se aproxima de uma superfície, mede e recua.](../../../operation-paths.svg#Probe)

**Para:** medir a peça na máquina com um apalpador de toque no fuso e então definir um deslocamento de ponto zero a partir do que ele localiza ou verificar a peça em relação ao modelo. Não faz nenhum corte e não remove matéria-prima.

**A ferramenta.** Um apalpador de toque; qualquer outra coisa é recusada: "a probe operation mounts a touch probe, not a ..." (uma operação de apalpação monta um apalpador de toque, não outra ferramenta). O diâmetro da esfera do estilete é o diâmetro da ferramenta.

**Seleções.** Um elemento na guia Geometry serve de ponto de partida para a operação; a seleção grava o modo, as direções e o contato esperado, e um único desfazer reverte tudo:

- uma face plana: um toque **Face** contra a sua normal voltada para fora;
- uma aresta reta: um toque **Edge** na face lateral abaixo dela;
- um canto: um **Outside corner**, com um toque em X e um toque em Y;
- uma parede ou borda vertical redonda: um **Bore centre** ou um **Boss centre**.

O que o apalpador não pode tocar de forma confiável é recusado: "the picked face is not planar - a face touch needs a flat face" (a face selecionada não é plana - um toque de face exige uma face plana); "the picked face looks down - the stylus only descends in Z; probe it from a side" (a face selecionada está voltada para baixo - o estilete só desce em Z; apalpe-a por um lado); "the picked face stands ... off X, Y and Z - a probe touches along an axis" (a face selecionada está inclinada em relação a X, Y e Z - um apalpador toca ao longo de um eixo); "the picked wall is not vertical (a cone, fillet or tilted wall) - a bore or boss centre is found on a vertical round wall" (a parede selecionada não é vertical (um cone, um arredondamento ou uma parede inclinada) - o centro de um furo interno ou de uma saliência é localizado em uma parede redonda vertical).

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Localizar | Face (Aresta, Canto externo, Centro de furo interno, Centro de saliência, Saliência retangular / nervura, Bolsão retangular / ranhura) |
| Geometria | Tocar em direção a | -Z (um canto: direções de toque em X e Y, +Y para Y) |
| Geometria | Raio (furo interno / saliência) | 10 |
| Geometria | Comprimento em X / Largura em Y (retângulo) | 0 / 0 (0 ignora esse eixo) |
| Geometria | Contato esperado em X / Y / Z | 0, 0, 0 (a seleção o define) |
| Alturas | Distância de segurança (plano seguro) | 25 acima do topo da matéria-prima |
| Passes | Distância de segurança de aproximação | 5 |
| Passes | Distância de apalpação | 1 |
| Passes | Recuo | 1 |
| Passes | Profundidade abaixo da aresta / Distância para dentro do canto | 3 / 5 |
| Avanços | Avanço de busca / Avanço de medição | 300 / 30 |
| Máquina | Resultado | Definir G54 (Informar e parar, Definir G54 a G59) |
| Máquina | Tolerância | 0.5 |

Cada toque consiste em uma busca rápida, um recuo e uma nova apalpação de medição lenta; um centro é a média dos toques em paredes opostas. Uma **saliência retangular** (ou uma nervura) é tocada de fora para dentro, com dois toques ao longo de X e dois ao longo de Y; em um **bolsão retangular** (ou uma ranhura), o apalpador entra pelo centro e toca para fora. Um tamanho 0 ignora o respectivo eixo, portanto uma nervura ou uma ranhura é apalpada em um só eixo. Um retângulo também fornece o erro de tamanho em cada eixo apalpado: a distância entre os dois disparos menos a distância nominal (o efeito da esfera do estilete se cancela). Um valor positivo indica um elemento maior. O erro de tamanho é apenas informado; **Tolerance** se aplica ao centro. A **Probe distance** é um limite de busca além do contato esperado, e não um destino: o apalpador para onde toca e gera um alarme se nada o disparar até esse ponto.

**O que é gravado.** O pós-processador grava cada toque como um movimento de apalpação (skip), o recuo como um movimento incremental a partir de onde quer que o estilete tenha disparado e os movimentos entre os toques como movimentos protegidos que param em caso de contato inesperado. Em seguida, vem o resultado: com **Set G54..G59**, a posição encontrada é gravada nesse deslocamento de ponto zero; com **Report and stop**, nada é definido. Em qualquer caso, uma posição encontrada que esteja mais distante do modelo do que **Tolerance** para o programa com uma mensagem, e um toque que não encontra nada gera um alarme.

**Os valores que um programa Tormach (PathPilot) informa.** Todos os valores estão na unidade do programa (polegadas em um programa G20, mm em um programa G21). Cada valor tem uma linha `DEBUG` na tela de status que indica a unidade; o programa não para por causa dela.

| Parâmetro | Localizar | Valor |
|---|---|---|
| `#190`, `#191` | todos os modos | o desvio de cada eixo localizado, na ordem X, Y, Z: a posição encontrada menos a posição esperada. Um furo interno ou uma saliência fornece o erro do centro em X (`#190`) e em Y (`#191`) |
| `#192` | Centro de furo interno, Centro de saliência, um retângulo apalpado em X e Y | o erro de diâmetro (ou de tamanho) em X: o diâmetro medido entre os toques em X menos duas vezes o **Radius** ou, para um retângulo, o comprimento medido menos **Length in X** |
| `#193` | Centro de furo interno, Centro de saliência, um retângulo apalpado em X e Y | o erro de diâmetro (ou de tamanho) em Y, calculado da mesma forma com os toques em Y |

Um erro de diâmetro positivo indica um furo interno ou uma saliência maior que o seu tamanho nominal. O diâmetro é a distância entre os dois disparos opostos mais o diâmetro da esfera do estilete (furo interno) ou menos esse diâmetro (saliência). O diâmetro da esfera é o diâmetro da ferramenta apalpador. O erro de diâmetro é apenas informado: nenhuma tolerância se aplica a ele, e ele nunca altera um deslocamento de ponto zero. O erro de tamanho de um retângulo é o mesmo valor obtido com os seus dois toques opostos, e a sua linha `DEBUG` também mostra `DIA ERROR`. Um retângulo apalpado em um só eixo (uma nervura ou uma ranhura) tem um único eixo localizado: o seu desvio é `#190` e o seu erro de tamanho é `#191`.

Os pós-processadores Fanuc, Haas, Sinumerik, Mazak, Doosan DNM e Tormach gravam a apalpação. Os pós-processadores Heidenhain e Carvera recusam a apalpação. Um script de pós-processador que não consegue gravar um movimento de apalpador é recusado, e a mensagem o identifica pelo nome ("probing: this post script does not define onProbeMove - it cannot write a probing (skip) move, so the probe operation is refused" (apalpação: este script de pós-processador não define onProbeMove - ele não consegue gravar um movimento de apalpação (skip), portanto a operação de apalpação é recusada)). O pós-processador Tormach informa os erros de tamanho de um furo interno, de uma saliência e de um retângulo. Os outros pós-processadores apenas definem ou verificam o centro.

**As proteções.**

- Cada movimento do estilete é avaliado em relação ao modelo: uma esfera que chegue mais perto da peça do que o seu raio, em qualquer ponto antes ou depois do contato esperado, é um estilete forçado através do material; isso é sinalizado como invasão da peça (gouge), e o pós-processamento é retido. Um corpo de apalpador modelado também é avaliado acima do estilete.
- Uma distância de apalpação acima de 2 mm é sinalizada ("probe distance ... mm at move ...: the search may run that far past the expected contact, beyond the 2.000 mm a stylus is trusted to overtravel (the post is not held)" (distância de apalpação no movimento indicado: a busca pode avançar essa distância além do contato esperado, mais do que os dois milímetros de sobrecurso que se consideram seguros para um estilete (o pós-processamento não é retido))).

**Recusas comuns:** "the back-off must not exceed the approach clearance" (o recuo não deve exceder a distância de segurança de aproximação); "probe feeds must be positive and the measuring feed no faster than the seek" (os avanços do apalpador devem ser positivos, e o avanço de medição não pode ser mais rápido que o de busca); "an edge is probed along X or Y, not Z" (uma aresta é apalpada ao longo de X ou Y, não de Z); "a corner takes one X touch and one Y touch" (um canto requer um toque em X e um toque em Y); "a bore of radius ... mm has no room for a ... mm stylus ball and its back-off" (um furo com esse raio não tem espaço para a esfera da ponta do apalpador e seu recuo); "a rectangular boss or pocket needs a size in X or in Y (0 skips an axis)" (uma saliência ou um bolsão retangular precisa de uma dimensão em X ou em Y; zero ignora um eixo); "a pocket ... mm wide in X has no room for a ... mm stylus ball and its back-off" (um bolsão com essa largura em X não tem espaço para a esfera da ponta do apalpador e seu recuo); "the safe plane Z ... does not clear the probed feature (top ...) by the stylus ball and the approach" (o plano de segurança em Z não fica acima do elemento apalpado com folga suficiente para a esfera da ponta e a aproximação); "the probe tolerance must be positive" (a tolerância do apalpador deve ser positiva); "the work offset to set must be one of G54..G59" (o deslocamento de ponto zero a definir deve ser um dos listados).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-probing.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-probing.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
