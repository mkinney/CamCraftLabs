+++
title = "Operações de torneamento"
description = "Uma seção para cada tipo de torneamento: para que serve, suas principais configurações e padrões, a ferramenta que usa e as recusas que você mais provavelmente encontrará."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência dos tipos do grupo **Turning** da faixa de opções de [operações](@/guide/operations/_index.md): Faceamento, Desbaste de Perfil, Acabamento de Perfil, Desbaste de Ranhura, Acabamento de Ranhura, Separação da Peça, Rosqueamento, Chanfro, Conicidade, Múltiplos Passes, Forma e Torneamento Interno. A faixa de opções os mostra em um documento de torno ou de mill-turn (ferramentas acionadas). Sobre as abas em si, consulte essa página; sobre o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

> **Dois significados de "torneamento-fresagem".**
>
> - **Mill-turn (ferramentas acionadas)**: um torno, ou um centro de torneamento multitarefa, que também faz fresagem com ferramentas acionadas na torreta, geralmente com um eixo C e às vezes um eixo Y. Este é o tipo de máquina que o CamCraft chama de **Mill-turn**: a máquina integrada `millturn.mch` (Multitasking 5-axis) e a aba **Mill-turning** na faixa de opções.
> - **Torneamento em uma fresadora**: uma fresadora usada como torno. A peça gira no fuso da fresadora, as ferramentas de torno ficam sobre a mesa da máquina e cada ferramenta tem seu próprio deslocamento de ponto zero. O modo de preparação está disponível por meio do MCP, com base na pesquisa em #2580. Ele permite torneamento e uma Furação com broca no centro, mas recusa fresagem e furação de furos transversais. O fluxo de trabalho completo de interface e pós-processamento ainda não está disponível.
>
> Neste guia, "torneamento-fresagem" sempre significa o tipo com ferramentas acionadas.

Os comprimentos estão em mm (polegadas em um documento em polegadas), e os avanços em mm/min (in/min). Os padrões abaixo são os valores com que uma operação recém-criada começa: avanço 1200, avanço de mergulho 300, distância de segurança de 25 acima do topo do material bruto, o Z do topo da peça no topo do modelo, a altura inferior (Z da base da peça ou Z do plano de separação) na base do modelo e tolerância 0.05. O Faceamento é a exceção: ele começa no topo do material bruto e faz o faceamento descendo até o topo do modelo. Uma operação cujo tipo foi alterado mantém os números que já tinha.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## O que todos os tipos de torneamento têm em comum

**Pontos de início e de saída.** Um tipo de torneamento trabalha a partir do modelo revolucionado em torno do seu eixo: seu limite é a própria silhueta do perfil torneado, lida entre as duas alturas, e as configurações de limite não se aplicam. Todos os tipos, exceto o Rosqueamento, aceitam um **Start point** e um **Exit point** na aba Geometry, cada um sendo um ponto no plano (Z, X) do torno (MCP: `picks`, em que cada seleção informa seu `z`, e o raio é lido em torno do eixo de torneamento). O primeiro passe começa no ponto de início e o último passe sai no ponto de saída. Sem nenhum ponto informado, a trajetória é a mesma de antes. O Rosqueamento mantém sua própria regra de início. Um ponto que não pode ser usado é recusado com uma mensagem que cita o nome da operação e o ponto:

- Faceamento, Desbaste de Perfil, Acabamento de Perfil, Chanfro, Conicidade e Múltiplos Passes (os tipos com pastilha de ponta): o ponto deve estar fora do material, o avanço rápido até ele e a partir dele não deve cruzar a barra, e o avanço entre o ponto e o corte deve manter a ponta afastada da peça. Um ponto impossível é recusado com uma mensagem que o identifica.
- Desbaste de Ranhura e Acabamento de Ranhura: a regra da lâmina testa a largura da lâmina, e não um único círculo. São todos recusados: um ponto dentro do raio da barra ou antes da extremidade livre da barra em meia largura da lâmina, um avanço rápido que cruza a barra, um avanço cuja faixa toca a peça mais o sobremetal a deixar (de modo que um lado da lâmina atravessaria uma parede da ranhura), um avanço que não chega ao longo do comprimento da lâmina e um ponto em uma trajetória da lâmina que tem um arco.
- A Separação da Peça mantém o centro da largura do corte, as duas faces laterais da lâmina e o pedaço selecionado; a verificação final da largura do corte é executada em toda a trajetória. O Torneamento de Forma mantém o perfil da crista e o corte radial em cada vale, e uma mudança em Z se desloca fora do material, no raio selecionado. O torneamento interno aceita um raio na aproximação ou no afastamento radial entre a ponta centrada e a parede e, no raio da ponta centrada, um Z ao longo do percurso axial. O torneamento interno verifica a ponta, a cabeça e a haste contra a peça, o material bruto e os cortes já concluídos, e recusa um percurso diagonal que não consiga comprovar. A verificação da pastilha completa inclui os dispositivos de fixação da peça estacionários e as castanhas em rotação, e o pós-processamento a repete com o posicionamento atual do dispositivo de fixação da peça. Uma seleção pode ser recusada ao lado de um degrau local porque o envelope de distância de segurança dos tipos externos é conservador.

**A ferramenta.** Cada tipo verifica o tipo de ferramenta: Faceamento, Desbaste de Perfil, Acabamento de Perfil, Chanfro, Conicidade e Múltiplos Passes usam uma pastilha de torneamento; Desbaste de Ranhura, Acabamento de Ranhura e Separação da Peça, uma lâmina para abertura de ranhuras; Rosqueamento, uma pastilha de rosca; Forma, um calibrador de forma; Torneamento Interno, uma barra de torneamento interno. Uma ferramenta errada é recusada com uma mensagem que cita seu nome ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). O raio da ponta da pastilha, a largura da lâmina, a largura e o ângulo de forma da pastilha de rosca e a largura da faixa e o raio da crista do calibrador de forma são definidos na ferramenta, não na operação.

**O eixo do fuso.** O torno programa todos os diâmetros em torno do Z global por meio do deslocamento de ponto zero. Uma peça cujo eixo está inclinado em relação ao Z global, ou afastado da origem, mais do que o pós-processador consegue escrever é recusada, antes da geração e novamente no pós-processador: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (o eixo de revolução da peça não é o fuso do torno: ele está inclinado em relação ao Z global; alinhe o eixo da peça com o Z global e mova o deslocamento de ponto zero para ele).

**Velocidade de corte e avanço por rotação.** Uma pastilha de torneamento, uma lâmina para abertura de ranhuras, um calibrador de forma ou uma barra de torneamento interno pode informar dados de torneamento na página da ferramenta: **Surface speed** (m/min, ft/min em um documento em polegadas), **Feed per rev** (mm/rev) e sua própria **Max rpm**. Com esses dados informados, todos os tipos de torneamento, exceto o Rosqueamento, geram velocidade de corte constante (G96); sem eles, é gerada a rotação da ferramenta (G97). O Rosqueamento sempre trabalha com rotação constante: um passe sincronizado precisa disso. A sugestão da aba Feeds lê o diâmetro de giro do material bruto; quando aplicada, ela define os avanços em mm/min que são pós-processados como o avanço por rotação da tabela.

**O teto de rotação.** Uma preparação pode informar a rotação máxima nominal da sua placa ou pinça (a linha de fixação da peça na página Setups). A velocidade de corte constante é limitada ao menor valor entre o limite da máquina, o da ferramenta e esse limite. Um trecho com rotação constante acima dele é recusado no pós-processador, nunca limitado silenciosamente: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (a operação gira a peça acima da rotação máxima da fixação da peça da preparação; reduza a rotação da ferramenta ou informe a rotação máxima nominal real da placa).

**O porta-ferramenta.** O corpo de uma ferramenta fixada no torno é verificado em cada movimento contra o material bruto como ele se encontra naquele instante; somente a área de corte pode tocar o material.

**Não no fuso da peça.** Um pós-processador de torno gira a peça para os tipos de torneamento e para uma Furação com broca no eixo do fuso. Um tipo de fresagem enviado a um pós-processador de torno é recusado ("a <kind> operation would be posted on the work spindle
- ..."), a menos que sua trajetória informe um ângulo C: isso é trabalho com ferramenta acionada, com a ferramenta girando e a peça presa em C.

## Faceamento

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vista lateral de passes radiais fazendo o faceamento da extremidade de uma barra em rotação.](../../../operation-paths.svg#Facing)

**Finalidade:** fazer o faceamento da extremidade da barra em esquadro com o eixo, avançando em níveis do topo da peça até o plano de faceamento. Escolha-o para limpar a extremidade antes de cortar o perfil; um tipo de perfil torneia ao longo da barra, não através da sua extremidade.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Z do topo da peça / Z do plano de faceamento | 25 acima do topo do material bruto / topo do material bruto / topo do modelo |
| Alturas | Profundidade de corte (avanço de penetração axial por nível) | 0.5 |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

A profundidade de corte deve permanecer abaixo do dobro do raio da ponta da pastilha; caso contrário, restaria a crista entre os níveis.

**Recusas comuns:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (a profundidade de corte ultrapassa o alcance da ponta; reduza a profundidade de corte); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (o faceamento é um arco, não uma linha; esse raio de ponta é um ponto matemático, e um ponto não pode fazer faceamento); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (nada para facear: o plano de faceamento está no topo ou acima do topo tanto da peça quanto do seu material bruto); "the facing ladder would run ... stations - the stepdown is far too fine ..." (a sequência de faceamento teria estações demais; a profundidade de corte é pequena demais).

## Desbaste de Perfil

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vista lateral de passes sucessivos de desbaste por fora de um perfil torneado.](../../../operation-paths.svg#ProfileRough)

**Finalidade:** fazer o desbaste do perfil externo descendo por uma sequência de níveis radiais, deixando uma camada fina para um passe de acabamento. Escolha-o antes do Acabamento de Perfil; escolha Múltiplos Passes para desbaste e acabamento em uma única operação.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Alturas | Profundidade de corte (casca radial por degrau) | 0.5 |
| Alturas | Sobremetal | 0.25 |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

A ferramenta mergulha em uma extremidade da janela e sai deslizando pela outra.

O Desbaste de Perfil aceita uma peça de revolução com um cone e ombros retos. Uma geração que recusava um modelo assim porque suas normais não compartilhavam um eixo de rotação agora reajusta o ponto comum das normais das facetas dentro da tolerância de distância usual e só usa o reajuste quando todos os contatos originais permanecem dentro dessa tolerância. As verificações de apoio e de recusa mantêm seus limites, e uma peça com uma grande protuberância fora do eixo continua sendo recusada com uma mensagem que a identifica pelo nome.

**Recusas comuns:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (uma profundidade de corte de ... ultrapassa o alcance da ponta: uma esfera de raio ... libera uma casca com ... de espessura ... - reduza a profundidade de corte); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (um sobre-metal a deixar de ... é material a remover - o passe de acabamento é responsável pelo próprio perfil ...); "nothing to turn - the height window holds no length of the bar" (nada para tornear - a janela de alturas não contém nenhum comprimento da barra); "the roughing ladder holds no rung" (a escada de desbaste não tem nenhum degrau); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (a escada de desbaste teria ... degraus radiais - a profundidade de corte é excessivamente ...).

## Acabamento de Perfil

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vista lateral de um passe de acabamento ao longo de um perfil torneado.](../../../operation-paths.svg#ProfileFinish)

**Para:** um único percurso da ponta da pastilha ao longo do perfil acabado. Escolha esta operação depois do Desbaste de Perfil (ou depois de uma matéria-prima que já esteja próxima da medida).

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

Não há profundidade de corte: a trajetória consiste em um único percurso.

**Recusas comuns:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (o perfilamento é um arco, não uma linha - um raio de ponta de ... é um ponto matemático, e um ponto não pode percorrer um perfil); "nothing to turn - the height window holds no length of the bar" (nada para tornear - a janela de alturas não contém nenhum comprimento da barra); "the turned profile has nothing to ride" (o perfil torneado não tem nada a percorrer).

## Desbaste de Ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vista lateral de mergulhos sucessivos da lâmina ao longo de uma ranhura.](../../../operation-paths.svg#GrooveRough)

**Para:** abrir uma ranhura com uma lâmina de abertura de ranhuras, mergulho por mergulho, deixando uma camada nas paredes e no fundo. Escolha esta operação em vez do Desbaste de Perfil onde o perfil tem contradesmolde (uma ranhura que uma pastilha de ponta não alcança); faça o acabamento com o Acabamento de Ranhura.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Alturas | Profundidade de corte | 0.5 |
| Alturas | Sobremetal | 0.25 |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço de mergulho | 300 |

A largura da lâmina é a largura do corte: o corte da ranhura é feito por centros ao longo da janela.

**Recusas comuns:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (a janela tem ... de comprimento e a lâmina ... de largura - mais estreita que a lâmina: uma ranhura não se ajusta onde foi pedida); "a blade of width ... cuts no band ..." (uma lâmina de largura ... não faz o corte de nenhuma faixa ...); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (um sobre-metal a deixar de ... é material a remover - o fundo é o fundo; não existe sobre-metal negativo); "grooving needs a positive stepdown" (a abertura de ranhuras exige uma profundidade de corte positiva); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (a varredura de centros faria mais de ... passes - a lâmina é estreita demais para a janela ...).

## Acabamento de Ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vista lateral de mergulhos da lâmina até o fundo acabado da ranhura.](../../../operation-paths.svg#GrooveFinish)

**Para:** um mergulho por centro até o fundo da ranhura, sem deixar sobre-metal. Escolha esta operação depois do Desbaste de Ranhura.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço de mergulho | 300 |

**Recusas comuns:** as recusas de janela e de lâmina do Desbaste de Ranhura, e "nothing to groove - the height window holds no length of the bar" (nada para abrir ranhura - a janela de alturas não contém nenhum comprimento da barra).

## Separação

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vista lateral de uma trajetória radial de separação em direção ao eixo do fuso.](../../../operation-paths.svg#Part)

**Para:** separar a peça acabada da barra com uma lâmina de abertura de ranhuras, no plano de separação. A escada desce por toda a altura da barra e o último degrau coloca a ponta sobre o eixo. Escolha esta operação por último.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Plano de separação Z | 25 acima do topo da matéria-prima / base do modelo |
| Alturas | Profundidade de corte (avanço de penetração radial por degrau) | 0.5 |
| Passes | Tolerância | 0.05 |
| Passes | A peça é | Pedaço cortado |
| Passes | Sobre-metal traseiro | 0 |
| Avanços | Avanço de mergulho | 300 |
| Alimentador de barras | Carregar barra antes do corte / Avanço da barra | desativado / Batente do alimentador |
| Alimentador de barras | Descarregar peça após o corte / Transferir para o subfuso | desativado / desativado |
| Alimentador de barras | Orçamento do apalpador | Desativado |

**The part is** seleciona qual pedaço é a peça acabada. **Cut-off piece** mantém o pedaço cortado da extremidade livre. **Chuck piece** mantém o pedaço que está na placa e corta um toco da extremidade livre. Toda a largura do corte fica no lado do refugo em relação ao plano de separação.

**Back stock** afasta toda a largura do corte do plano de separação. A peça mantém essa quantidade de material na face da extremidade para um passe de faceamento posterior. O valor zero coloca a face lateral da lâmina sobre o plano.

A aba Alimentador de barras não define nenhuma trajetória da ferramenta: ela determina o que o programa pós-processado sinaliza em torno do corte. **Transfer to sub-spindle** é recusado na verificação do programa em uma máquina que não declara um segundo fuso. Um **Probe budget** inclui no pós-processamento uma medição da peça acabada e retém o pós-processamento quando há material acima do modelo além desse valor.

**Recusas comuns:** "nothing to part - the parting plane stands off the end of the bar" (nada para separar - o plano de separação está fora da extremidade da barra); "nothing to part - the parting plane stands in the air past the bar's top" (nada para separar - o plano de separação está no vazio, além do topo da barra); "parting needs a positive stepdown" (a separação exige uma profundidade de corte positiva).

## Roscamento

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vista de passes helicoidais sincronizados de roscamento em uma barra em rotação.](../../../operation-paths.svg#Threading)

**Para:** o roscamento com ferramenta de ponta única de uma rosca modelada (uma seção em V de revolução) com uma pastilha de rosquear, em passes de profundidade crescente. Todo passe segue em direção à placa.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Passo | 2 |
| Passes | Profundidade | 1.08 |
| Passes | Avanço de penetração | 0.4 |
| Passes | Mão da rosca | Mão direita |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

O ângulo do V vem da ferramenta (o ângulo de forma dela), não da operação. A rosca direita é pós-processada com M03; a rosca esquerda, com M04, com a pastilha montada para rotação reversa. O roscamento é pós-processado com rpm constante (G97).

**Repeat each depth**, desativada por padrão em Passes, repete cada passe de desbaste na mesma profundidade, no mesmo flanco e na mesma fase da hélice. Ela não repete os passes de acabamento nem os passes de repasse no fundo da rosca. A saída G32/G33 inclui esses passes repetidos; os ciclos G76 da Fanuc e do Tormach PathPilot recusam a opção porque esses ciclos fazem o corte de cada profundidade de desbaste uma única vez.

Com a opção de pós-processamento **G76** da Fanuc, o sobre-metal de acabamento e o número de repasses descrevem os passes verificados. A rosca métrica padrão agora grava `R0.4`, em vez de `R0`, para evitar um passe extra em profundidade total. G32 continua sendo a saída padrão. G76 recusa o avanço de penetração alternado, uma rosca de um só passe ou um dobro do ângulo de flanco diferente de 0, 29, 30, 55, 60 ou 80 graus. Também recusa uma sequência de passes com palavras arredondadas que não possa corresponder ao número de passes verificado. Essas são verificações de software; o comportamento de flanco do G76 da Fanuc ainda precisa de um teste no comando. Leia o programa e confirme o ciclo do comando antes de usinar.

O núcleo de roscas recusa, identificando pelo nome, um passo, profundidade ou avanço de penetração que não seja finito e positivo, e um avanço ou avanço de mergulho que não seja finito. Ele não grava movimentos para eles.

**Recusas comuns:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nada para roscar - nenhum vale ... abaixo da superfície da barra está na janela: o roscamento faz o corte de uma rosca MODELADA ...); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (uma pastilha com ... de largura não se ajusta a um passo de ... - o V é mais largo que a ranhura que deveria cortar ...); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (uma rosca com ... de profundidade em uma barra com raio de crista de ... ultrapassa o eixo ...); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (uma rosca com ... de profundidade, dentro da própria tolerância ..., não tem um vale que se distinga da crista - aumente a profundidade da rosca ou aperte a tolerância); "the bar's axis stands ... degrees off the spindle ..." (o eixo da barra está ... graus fora do fuso ...); "the thread would run more than ... turns ..." (a rosca teria mais de ... voltas ...); "threading needs a positive pitch" (o roscamento exige um passo positivo) (ou profundidade, ou avanço de penetração).

## Chanfro

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vista lateral de um passe de torneamento sobre um chanfro modelado.](../../../operation-paths.svg#Chamfering)

**Para:** percorrer um chanfro que o modelo já tem, em um ângulo declarado, com uma pastilha de torneamento. Escolha esta operação em vez do Acabamento de Perfil para fazer o corte de um único cone modelado, isoladamente, dentro de uma janela estreita.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Ângulo em relação ao cilindro | 45° |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

**Recusas comuns:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (o modelo não é um chanfro de ... graus nesta janela - a superfície dele está ... fora do cone definido na estação ...; modele a face ou restrinja a janela a ela); "a chamfer of ... degrees is a face - facing is its own kind" (um chanfro de ... graus é uma face - o faceamento é um tipo próprio); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (um chanfro de ... graus é um cilindro - este tipo só trabalha com um cone ...).

## Conicidade

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vista lateral de um passe de torneamento ao longo de uma conicidade modelada.](../../../operation-paths.svg#TaperTurning)

**Para:** percorrer uma conicidade modelada entre dois diâmetros declarados com uma pastilha de torneamento.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Diâmetro inferior / Diâmetro superior | 20 / 16 |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

Os diâmetros são uma promessa que o modelo deve cumprir dentro da tolerância.

**Recusas comuns:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (o modelo não é o cone definido - a superfície dele está ... fora da linha da conicidade na estação ...; desbaste a barra até perto dele ou faça o perfil do cone no modelo); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (um diâmetro de ... não é uma medida - as extremidades da conicidade estão sobre o eixo ou ...); "a taper that stands on the axis at both ends is a line, not a part ..." (uma conicidade com as duas extremidades sobre o eixo é uma linha, não uma peça ...).

## Multipasse

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vista lateral de passes de desbaste e de acabamento ao longo de um perfil torneado.](../../../operation-paths.svg#MultiPassTurning)

**Para:** o desbaste e o acabamento do perfil externo em uma única operação: a escada do Desbaste de Perfil e, depois, percursos de acabamento que dividem entre si o sobre-metal. Escolha esta operação em vez do par Desbaste de Perfil mais Acabamento de Perfil quando uma só ferramenta faz os dois.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Profundidade de corte | 0.5 |
| Passes | Sobremetal | 0.25 |
| Passes | Passes de acabamento | 3 |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

**Recusas comuns:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (o torneamento multipasse sem percurso de acabamento deixa o material sem remover - o acabamento é responsável pelo perfil); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (... percursos de acabamento são uma sequência de polimento, não um programa de torneamento - este tipo limita as escadas); as recusas de profundidade de corte e de sobre-metal a deixar do Desbaste de Perfil.

## Forma

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vista lateral de uma ferramenta de forma mergulhando em uma ranhura curva.](../../../operation-paths.svg#FormTurning)

**Para:** mergulhar uma forma modelada (um canal de revolução com fundo curvo) com uma ferramenta de forma cuja coroa retificada corresponde a ela. Prefira-a ao Groove Rough quando o fundo for um arco que a própria ferramenta de forma traz.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

Não há profundidade a definir: o modelo a informa, e a coroa vem da ferramenta.

**Recusas comuns:** "nothing to form - no surface stands ... down from the bar in this window ..." (nada a formar: nenhuma superfície fica abaixo da barra nesta janela); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (uma coroa com esse raio não é arco nenhum: um fundo plano é trabalho para uma lâmina larga); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (uma faixa dessa largura está retificada além do alcance da própria coroa: retifique mais estreito ou faça uma coroa mais rasa); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (a janela contém mais superfícies de forma do que este kernel programa em uma operação; divida a janela); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (a coroa que se ajusta ao vale nessa estação fica sobre o eixo ou o atravessa: isso é um furo, e furos são trabalho de torneamento interno).

## Bore

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vista lateral de uma barra de mandrilar seguindo a parede de um furo existente.](../../../operation-paths.svg#BoringTurning)

**Para:** o torneamento da parede interna de um furo que a peça já tem, com uma barra de mandrilar percorrendo a parede com a ponta. Escolha esta operação para um diâmetro interno que o modelo tem; onde o modelo é maciço no eixo, ela recusa, pois o torneamento interno não fura como uma broca.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Distância de segurança Z / Topo da peça Z / Base da peça Z | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

A medida que o furo mantém vem do raio da ponta da barra, definido na ferramenta.

**Recusas comuns:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nada a mandrilar: nenhum vazio de furo está aberto na janela: nessa estação o eixo é metal maciço, e furar com broca não é o que esta operação promete); "the window's bottom stands within the nose's reach of the hole's floor ..." (o limite inferior da janela está ao alcance da ponta em relação ao fundo do furo); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (o limite superior da janela está ao alcance da ponta em relação a um teto: abaixe o Z superior até no máximo o valor indicado); "nothing to bore - the window holds no wall off the axis" (nada a mandrilar: a janela não contém nenhuma parede fora do eixo).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
