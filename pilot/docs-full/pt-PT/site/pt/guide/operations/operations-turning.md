+++
title = "Operações de torneamento"
description = "Uma secção para cada tipo de torneamento: para que serve, as suas principais definições e valores predefinidos, a ferramenta que utiliza e as recusas que mais provavelmente irá encontrar."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência dos tipos do grupo **Turning** do friso de [operações](@/guide/operations/_index.md): Faceamento, Desbaste de Perfil, Acabamento de Perfil, Desbaste de Ranhura, Acabamento de Ranhura, Separação da Peça, Roscagem, Chanfro, Conicidade, Múltiplos Passes, Forma e Torneamento Interior. O friso apresenta-os num documento de torno ou de mill-turn (ferramentas acionadas). Sobre os separadores em si, consulte essa página; sobre o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

> **Dois significados de "torneamento-fresagem".**
>
> - **Mill-turn (ferramentas acionadas)**: um torno, ou um centro de torneamento multitarefa, que também faz fresagem com ferramentas acionadas na torreta, geralmente com um eixo C e por vezes um eixo Y. Este é o tipo de máquina a que o CamCraft chama **Mill-turn**: a máquina integrada `millturn.mch` (Multitasking 5-axis) e o separador **Mill-turning** no friso.
> - **Torneamento numa fresadora**: uma fresadora utilizada como torno. A peça roda no fuso da fresadora, as ferramentas de torno estão sobre a mesa da máquina e cada ferramenta tem a sua própria deslocação do zero peça. O modo de preparação está disponível através do MCP, na sequência da investigação em #2580. Permite torneamento e uma Furação com broca ao centro, mas recusa fresagem e furação de furos transversais. O fluxo de trabalho completo de interface e pós-processamento ainda não está disponível.
>
> Neste guia, "torneamento-fresagem" significa sempre o tipo com ferramentas acionadas.

Os comprimentos estão em mm (polegadas num documento em polegadas), e os avanços em mm/min (in/min). Os valores predefinidos abaixo são aqueles com que uma operação recém-criada começa: avanço 1200, avanço de mergulho 300, altura da distância de segurança 25 acima do topo do material em bruto, o Z do topo da peça no topo do modelo, a altura inferior (Z da base da peça ou Z do plano de separação) na base do modelo e tolerância 0.05. O Faceamento é a exceção: começa no topo do material em bruto e faz o faceamento descendo até ao topo do modelo. Uma operação cujo tipo foi alterado mantém os números que já tinha.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## O que todos os tipos de torneamento têm em comum

**Pontos de início e de saída.** Um tipo de torneamento trabalha a partir do modelo de revolução em torno do seu eixo: o seu limite é a própria silhueta do perfil torneado, lida entre as duas alturas, e as definições de Boundary (a fronteira da área a maquinar) não se aplicam. Todos os tipos, exceto a Roscagem, aceitam um **Start point** e um **Exit point** no separador Geometry, sendo cada um um ponto no plano (Z, X) do torno (MCP: `picks`, em que cada seleção indica o seu `z`, e o raio é lido em torno do eixo de torneamento). O primeiro passe começa no ponto de início e o último passe sai no ponto de saída. Sem nenhum ponto indicado, a trajetória é a mesma que antes. A Roscagem mantém a sua própria regra de início. Um ponto que não possa ser utilizado é recusado com uma mensagem que indica o nome da operação e o ponto:

- Faceamento, Desbaste de Perfil, Acabamento de Perfil, Chanfro, Conicidade e Múltiplos Passes (os tipos com pastilha de ponta): o ponto deve estar no vazio, fora do material, o avanço rápido até ele e a partir dele não deve atravessar a barra, e o avanço entre o ponto e o corte deve manter a ponta afastada da peça. Um ponto impossível é recusado com uma mensagem que o identifica pelo nome.
- Desbaste de Ranhura e Acabamento de Ranhura: a regra da lâmina testa a largura da lâmina, e não um único círculo. São todos recusados: um ponto dentro do raio da barra ou antes da extremidade livre da barra em meia largura da lâmina, um avanço rápido que atravessa a barra, um avanço cuja faixa toca a peça mais o sobremetal a deixar (de modo que um lado da lâmina atravessaria uma parede da ranhura), um avanço que não chega ao longo do comprimento da lâmina e um ponto numa trajetória da lâmina que tem um arco.
- A Separação mantém o centro da largura do corte, os dois flancos da lâmina e o pedaço selecionado; a verificação final da largura do corte é executada em toda a trajetória. O Torneamento de Forma mantém o perfil da crista e o corte radial em cada vale, e uma mudança em Z é feita fora do material, no raio selecionado. O torneamento interior aceita um raio na aproximação ou no afastamento radial entre a ponta centrada e a parede e, no raio da ponta centrada, um Z ao longo do percurso axial. O torneamento interior verifica a ponta, a cabeça e o encabadouro em relação à peça, à matéria-prima em bruto e aos cortes já concluídos, e recusa um percurso diagonal que não consiga comprovar. A verificação da pastilha completa inclui os dispositivos de fixação da peça estacionários e as maxilas em rotação, e o pós-processamento repete-a com o posicionamento atual do dispositivo de fixação da peça. Uma seleção pode ser recusada ao lado de um degrau local porque o envelope de distância de segurança dos tipos exteriores é conservador.

**A ferramenta.** Cada tipo verifica o seu tipo de ferramenta: Faceamento, Desbaste de Perfil, Acabamento de Perfil, Chanfro, Conicidade e Múltiplos Passes usam uma pastilha de torneamento; Desbaste de Ranhura, Acabamento de Ranhura e Separação, uma lâmina de abertura de ranhuras; Roscagem, uma pastilha de rosca; Forma, um calibrador de forma; Torneamento Interior, uma barra de torneamento interior. Uma ferramenta errada é recusada com uma mensagem que a identifica pelo nome ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). O raio da ponta da pastilha, a largura da lâmina, a largura e o ângulo de forma da pastilha de rosca e a largura da faixa e o raio da crista do calibrador de forma são definidos na ferramenta, não na operação.

**O eixo do fuso.** O torno programa todos os diâmetros em torno do Z global através da deslocação do zero peça. Uma peça cujo eixo esteja inclinado em relação ao Z global, ou afastado da origem, mais do que o pós-processador consegue escrever é recusada, antes da geração e novamente no pós-processador: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it" (o eixo de revolução da peça não é o fuso do torno: está inclinado em relação ao Z global; alinhe o eixo da peça com o Z global e mova a deslocação do zero peça para ele).

**Velocidade de corte e avanço por rotação.** Uma pastilha de torneamento, uma lâmina de abertura de ranhuras, um calibrador de forma ou uma barra de torneamento interior pode indicar dados de torneamento na página da ferramenta: **Surface speed** (m/min, ft/min num documento em polegadas), **Feed per rev** (mm/rev) e a sua própria **Max rpm**. Com esses dados indicados, todos os tipos de torneamento, exceto a Roscagem, geram velocidade de corte constante (G96); sem eles, é gerada a rotação da ferramenta (G97). A Roscagem funciona sempre com rotação constante: um passe sincronizado precisa disso. A sugestão do separador Feeds lê o diâmetro de rotação da matéria-prima; quando aplicada, define os avanços em mm/min que são pós-processados como o avanço por rotação da tabela.

**O limite de rotação.** Uma preparação pode indicar a rotação máxima nominal da sua bucha ou pinça (a linha de fixação da peça na página Setups). A velocidade de corte constante é limitada ao menor valor entre o limite da máquina, o da ferramenta e esse limite. Um troço com rotação constante acima dele é recusado no pós-processador, nunca limitado silenciosamente: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating" (a operação roda a peça acima da rotação máxima da fixação da peça da preparação; reduza a rotação da ferramenta ou indique a rotação máxima nominal real da bucha).

**O porta-ferramenta.** O corpo de uma ferramenta fixada no torno é verificado em cada movimento em relação à matéria-prima tal como se encontra nesse instante; apenas a zona de corte pode tocar no material.

**Não no fuso da peça.** Um pós-processador de torno roda a peça para os tipos de torneamento e para uma Furação com broca no eixo do fuso. Um tipo de fresagem enviado para um pós-processador de torno é recusado ("a <kind> operation would be posted on the work spindle
- ..."), a menos que a sua trajetória indique um ângulo C: isso é trabalho com ferramenta motorizada, com a ferramenta a rodar e a peça presa em C.

## Faceamento

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Vista lateral de passes radiais a fazer o faceamento da extremidade de uma barra em rotação.](../../../operation-paths.svg#Facing)

**Finalidade:** fazer o faceamento da extremidade da barra em esquadria com o eixo, avançando do topo da peça até ao plano de faceamento. Escolha-o para limpar a extremidade antes de cortar o perfil; um tipo de perfil torneia ao longo da barra, não através da sua extremidade.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z do plano de faceamento | 25 acima do topo da matéria-prima / topo da matéria-prima / topo do modelo |
| Alturas | Profundidade de corte (avanço de penetração axial por degrau) | 0.5 |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

A profundidade de corte tem de permanecer abaixo do dobro do raio da ponta da pastilha; caso contrário, ficaria a crista entre os degraus.

**Recusas comuns:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown" (a profundidade de corte ultrapassa o alcance da ponta; reduza a profundidade de corte); "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face" (o faceamento é um arco, não uma linha; esse raio de ponta é um ponto matemático, e um ponto não pode fazer faceamento); "nothing to face - the facing plane stands at or above the top of both the part and its stock" (nada para facear: o plano de faceamento está no topo ou acima do topo tanto da peça como da sua matéria-prima); "the facing ladder would run ... stations - the stepdown is far too fine ..." (a escada de faceamento teria demasiadas estações; a profundidade de corte é demasiado pequena).

## Desbaste de Perfil

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Vista lateral de passes sucessivos de desbaste por fora de um perfil torneado.](../../../operation-paths.svg#ProfileRough)

**Finalidade:** fazer o desbaste do perfil exterior, descendo por uma escada de degraus radiais e deixando uma camada fina para um passe de acabamento. Escolha-o antes do Acabamento de Perfil; escolha Múltiplos Passes para desbaste e acabamento numa única operação.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Alturas | Profundidade de corte (casca radial por degrau) | 0.5 |
| Alturas | Sobremetal a deixar | 0.25 |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

A ferramenta mergulha numa extremidade da janela e sai a deslizar pela outra.

O Desbaste de Perfil aceita uma peça de revolução com um cone e ombros retos. Uma geração que recusava um modelo assim porque as suas normais não partilhavam um eixo de rotação agora reajusta o ponto comum das normais das facetas dentro da tolerância de distância habitual e só usa o reajuste quando todos os contactos originais permanecem dentro dessa tolerância. As verificações de apoio e de recusa mantêm os seus limites, e uma peça com uma grande protuberância fora do eixo continua a ser recusada com uma mensagem que a identifica pelo nome.

**Recusas comuns:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown" (a profundidade de corte ultrapassa o alcance da ponta: uma esfera com esse raio liberta uma casca com uma certa espessura; reduza a profundidade de corte); "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..." (esse sobremetal a deixar é material a remover: o próprio perfil cabe ao passe de acabamento); "nothing to turn - the height window holds no length of the bar" (nada para tornear: a janela de alturas não contém nenhum comprimento da barra); "the roughing ladder holds no rung" (a escada de desbaste não tem nenhum degrau); "the roughing ladder would run ... radial rungs - the stepdown is far too ..." (a escada de desbaste teria demasiados degraus radiais; a profundidade de corte é excessivamente ...).

## Acabamento de Perfil

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Vista lateral de um passe de acabamento ao longo de um perfil torneado.](../../../operation-paths.svg#ProfileFinish)

**Finalidade:** um único percurso da ponta da pastilha ao longo do perfil acabado. Escolha esta operação depois do Desbaste de Perfil (ou depois de uma matéria-prima que já esteja próxima da medida).

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

Não há profundidade de corte: o padrão é um único percurso.

**Recusas comuns:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile" (o perfilamento é um arco, não uma linha: esse raio de ponta é um ponto matemático, e um ponto não pode percorrer um perfil); "nothing to turn - the height window holds no length of the bar" (nada para tornear: a janela de alturas não contém nenhum comprimento da barra); "the turned profile has nothing to ride" (o perfil torneado não tem nada a percorrer).

## Desbaste de Ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![Vista lateral de mergulhos sucessivos da lâmina, lado a lado na largura de uma ranhura.](../../../operation-paths.svg#GrooveRough)

**Finalidade:** abrir uma ranhura com uma lâmina de abertura de ranhuras, mergulho a mergulho, deixando uma camada nas paredes e no fundo. Escolha esta operação em vez do Desbaste de Perfil onde o perfil tem contradesmolde (uma ranhura que uma pastilha de ponta não alcança); faça o acabamento com o Acabamento de Ranhura.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Alturas | Profundidade de corte | 0.5 |
| Alturas | Sobremetal a deixar | 0.25 |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço de mergulho | 300 |

A largura da lâmina é a largura do corte: o corte da ranhura é feito por centros ao longo da janela.

**Recusas comuns:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked" (a janela é mais estreita do que a lâmina: uma ranhura não se ajusta onde foi pedida); "a blade of width ... cuts no band ..." (uma lâmina com essa largura não faz o corte de nenhuma faixa); "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing" (esse sobremetal a deixar é material a remover: o fundo é o fundo; não existe sobremetal negativo); "grooving needs a positive stepdown" (a abertura de ranhuras exige uma profundidade de corte positiva); "the center sweep would run more than ... passes - the blade is far too narrow for the window ..." (o varrimento de centros faria demasiados passes: a lâmina é demasiado estreita para a janela).

## Acabamento de Ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![Vista lateral de mergulhos da lâmina até ao fundo acabado da ranhura.](../../../operation-paths.svg#GrooveFinish)

**Finalidade:** um mergulho por centro até ao fundo da ranhura, sem deixar sobremetal. Escolha esta operação depois do Desbaste de Ranhura.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço de mergulho | 300 |

**Recusas comuns:** as recusas de janela e de lâmina do Desbaste de Ranhura, e "nothing to groove - the height window holds no length of the bar" (nada para abrir ranhura: a janela de alturas não contém nenhum comprimento da barra).

## Separação

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Vista lateral de uma trajetória radial de separação em direção ao eixo do fuso.](../../../operation-paths.svg#Part)

**Finalidade:** separar a peça acabada da barra com uma lâmina de abertura de ranhuras, no plano de separação. A escada desce por toda a altura da barra e o último degrau coloca a ponta sobre o eixo. Escolha esta operação em último lugar.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do plano de separação | 25 acima do topo da matéria-prima / base do modelo |
| Alturas | Profundidade de corte (avanço de penetração radial por degrau) | 0.5 |
| Passes | Tolerância | 0.05 |
| Passes | A peça é | Pedaço cortado |
| Passes | Sobremetal traseiro | 0 |
| Avanços | Avanço de mergulho | 300 |
| Alimentador de barras | Carregar a barra antes do corte / Avanço da barra | desativado / Batente do alimentador |
| Alimentador de barras | Descarregar a peça após o corte / Transferir para o subfuso | desativado / desativado |
| Alimentador de barras | Orçamento do apalpador | Desativado |

**The part is** seleciona qual dos pedaços é a peça acabada. **Cut-off piece** mantém o pedaço cortado da extremidade livre. **Chuck piece** mantém o pedaço que está na bucha e corta um pequeno troço da extremidade livre. Toda a largura do corte fica do lado do desperdício em relação ao plano de separação.

**Back stock** afasta toda a largura do corte do plano de separação. A peça mantém essa quantidade de material na sua face de extremidade, do lado do corte, para um passe de faceamento posterior. O valor zero coloca o flanco lateral da lâmina sobre o plano.

O separador Alimentador de barras não define nenhuma trajetória do utensílio: indica o que o programa pós-processado sinaliza em torno do corte. **Transfer to sub-spindle** é recusado na verificação do programa numa máquina que não declara um segundo fuso. Um **Probe budget** inclui no pós-processamento uma medição da peça acabada e retém o pós-processamento quando há material acima do modelo para além desse valor.

**Recusas comuns:** "nothing to part - the parting plane stands off the end of the bar" (nada para separar - o plano de separação está fora da extremidade da barra); "nothing to part - the parting plane stands in the air past the bar's top" (nada para separar - o plano de separação está no vazio, para além do topo da barra); "parting needs a positive stepdown" (a separação exige uma profundidade de corte positiva).

## Roscagem

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Vista de passes helicoidais sincronizados de roscagem numa barra em rotação.](../../../operation-paths.svg#Threading)

**Para:** a roscagem com ferramenta de ponta única de uma rosca modelada (uma secção em V de revolução) com uma pastilha de roscar, em passes de profundidade crescente. Todos os passes avançam em direção à bucha.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Passo | 2 |
| Passes | Profundidade | 1.08 |
| Passes | Avanço de penetração | 0.4 |
| Passes | Sentido da rosca | Direita |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

O ângulo do V vem da ferramenta (o ângulo de forma desta), não da operação. A rosca direita é pós-processada com M03; a rosca esquerda, com M04, com a pastilha montada para rotação inversa. A roscagem é pós-processada com rpm constantes (G97).

**Repeat each depth**, desativada por predefinição em Passes, repete cada passe de desbaste com a mesma profundidade, o mesmo flanco e a mesma fase da hélice. Não repete os passes de acabamento nem os passes de repasse no fundo da rosca. A saída G32/G33 inclui esses passes repetidos; os ciclos G76 da Fanuc e do Tormach PathPilot recusam a opção, porque esses ciclos fazem o corte de cada profundidade de desbaste uma única vez.

Com a opção de pós-processamento **G76** da Fanuc, o sobre-metal de acabamento e o número de passes de repasse descrevem os passes verificados. A rosca métrica predefinida escreve agora `R0.4`, em vez de `R0`, para evitar um passe adicional à profundidade total. G32 continua a ser a saída predefinida. G76 recusa o avanço de penetração alternado, uma rosca de um só passe ou um dobro do ângulo do flanco diferente de 0, 29, 30, 55, 60 ou 80 graus. Recusa também uma sequência de passes com palavras arredondadas que não possa corresponder ao número de passes verificado. Estas são verificações de software; o comportamento de flanco do G76 da Fanuc ainda precisa de um ensaio no comando. Leia o programa e confirme o ciclo do comando antes de maquinar.

O núcleo de roscas recusa um passo, uma profundidade ou um avanço de penetração que não seja finito e positivo, e um avanço ou avanço de mergulho que não seja finito, indicando pelo nome o valor recusado. Não escreve movimentos para eles.

**Recusas comuns:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nada para roscar - nenhum vale ... abaixo da superfície da barra está na janela: a roscagem faz o corte de uma rosca MODELADA ...); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (uma pastilha com ... de largura não se ajusta a um passo de ... - o V é mais largo do que a ranhura que deveria cortar ...); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (uma rosca com ... de profundidade numa barra com raio de crista de ... ultrapassa o eixo ...); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (uma rosca com ... de profundidade, dentro da própria tolerância ..., não tem um vale que se distinga da crista - aumente a profundidade da rosca ou aperte a tolerância); "the bar's axis stands ... degrees off the spindle ..." (o eixo da barra está ... graus desalinhado do fuso ...); "the thread would run more than ... turns ..." (a rosca teria mais de ... voltas ...); "threading needs a positive pitch" (a roscagem exige um passo positivo) (ou profundidade, ou avanço de penetração).

## Chanfro

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Vista lateral de um passe de torneamento sobre um chanfro modelado.](../../../operation-paths.svg#Chamfering)

**Para:** percorrer um chanfro que o modelo já tem, com um ângulo declarado, com uma pastilha de torneamento. Escolha esta operação em vez do Acabamento de Perfil para fazer o corte de um único cone modelado, isoladamente, dentro de uma janela estreita.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Ângulo em relação ao cilindro | 45° |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

**Recusas comuns:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (o modelo não é um chanfro de ... graus nesta janela - a superfície dele está ... fora do cone definido na estação ...; modele a face ou restrinja a janela a esta); "a chamfer of ... degrees is a face - facing is its own kind" (um chanfro de ... graus é uma face - o faceamento é um tipo próprio); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (um chanfro de ... graus é um cilindro - este tipo só trabalha com um cone ...).

## Conicidade

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Vista lateral de um passe de torneamento ao longo de uma conicidade modelada.](../../../operation-paths.svg#TaperTurning)

**Para:** percorrer uma conicidade modelada entre dois diâmetros declarados com uma pastilha de torneamento.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Diâmetro inferior / Diâmetro superior | 20 / 16 |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

Os diâmetros são uma promessa que o modelo tem de cumprir dentro da tolerância.

**Recusas comuns:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (o modelo não é o cone definido - a superfície dele está ... fora da linha da conicidade na estação ...; desbaste a barra até perto do cone ou faça o perfil do cone no modelo); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (um diâmetro de ... não é uma medida - as extremidades da conicidade estão sobre o eixo ou ...); "a taper that stands on the axis at both ends is a line, not a part ..." (uma conicidade com as duas extremidades sobre o eixo é uma linha, não uma peça ...).

## Multipasse

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Vista lateral de passes de desbaste e de acabamento ao longo de um perfil torneado.](../../../operation-paths.svg#MultiPassTurning)

**Para:** o desbaste e o acabamento do perfil exterior numa única operação: a escada do Desbaste de Perfil e, depois, percursos de acabamento que repartem entre si o sobre-metal deixado. Escolha esta operação em vez do par Desbaste de Perfil mais Acabamento de Perfil quando uma só ferramenta faz ambos.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Passes | Profundidade de corte | 0.5 |
| Passes | Sobremetal a deixar | 0.25 |
| Passes | Passes de acabamento | 3 |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

**Recusas comuns:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (o torneamento multipasse sem percurso de acabamento deixa o material por remover - o acabamento é responsável pelo perfil); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (... percursos de acabamento são uma sequência de polimento, não um programa de torneamento - este tipo limita as escadas); as recusas de profundidade de corte e de sobre-metal a deixar do Desbaste de Perfil.

## Forma

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Vista lateral de uma ferramenta de forma a mergulhar numa ranhura curva.](../../../operation-paths.svg#FormTurning)

**Para:** mergulhar numa forma modelada (uma ranhura de revolução com fundo curvo) com uma ferramenta de forma cuja coroa retificada lhe corresponde. Prefira esta operação ao Groove Rough quando o fundo for um arco que a própria ferramenta de forma tem.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

Não há profundidade a definir: o modelo indica-a, e a coroa vem da ferramenta.

**Recusas comuns:** "nothing to form - no surface stands ... down from the bar in this window ..." (nada para formar: nenhuma superfície fica abaixo da barra nesta janela); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (uma coroa com esse raio não é arco nenhum: um fundo plano é trabalho para uma lâmina larga); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (uma faixa dessa largura está retificada para além do alcance da própria coroa: retifique mais estreito ou faça uma coroa menos funda); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (a janela contém mais superfícies de forma do que este kernel programa numa operação; divida a janela); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (a coroa que se ajusta ao vale nessa estação fica sobre o eixo ou atravessa-o: isso é um furo, e os furos são trabalho de torneamento interior).

## Bore

<!-- catalog:examples:start -->
**Casos de exemplo**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Vista lateral de uma barra de mandrilar a seguir a parede de um furo existente.](../../../operation-paths.svg#BoringTurning)

**Para:** o torneamento da parede interior de um furo que a peça já tem, com uma barra de mandrilar que percorre a parede com a ponta. Escolha esta operação para um diâmetro interior que o modelo tem; onde o modelo é maciço no eixo, a operação recusa, pois o torneamento interior não fura como uma broca.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z do topo da peça / Z da base da peça | 25 acima do topo da matéria-prima / topo do modelo / base do modelo |
| Passes | Tolerância | 0.05 |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

A medida que o furo mantém vem do raio da ponta da barra, definido na ferramenta.

**Recusas comuns:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nada para mandrilar: nenhum vazio de furo está aberto na janela: nessa estação o eixo é metal maciço, e furar com broca não é o que esta operação promete); "the window's bottom stands within the nose's reach of the hole's floor ..." (o limite inferior da janela está ao alcance da ponta em relação ao fundo do furo); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (o limite superior da janela está ao alcance da ponta em relação a um teto: baixe o Z superior até, no máximo, o valor indicado); "nothing to bore - the window holds no wall off the axis" (nada para mandrilar: a janela não contém nenhuma parede fora do eixo).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
