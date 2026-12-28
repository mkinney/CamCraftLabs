+++
title = "Operações de eixos múltiplos"
description = "Uma secção para cada tipo de eixos múltiplos: para que serve, as suas principais definições e valores predefinidos, o que seleciona, as verificações de alcance e de colisão e as recusas que tem mais probabilidade de encontrar."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência dos tipos do grupo **Multi-axis** no friso de [operações](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough e Multi-Axis Deburr. Sobre os separadores em si e o que um clique seleciona, consulte essa página; sobre o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas num documento em polegadas), os avanços em mm/min (in/min) e os ângulos em graus. Os valores predefinidos abaixo são aqueles com que uma operação recém-criada começa: avanço 1200, avanço de afundamento 300, fresagem a puxar ativada, altura da distância de segurança 25 acima do topo da matéria-prima, topo no topo do modelo, fundo no fundo do modelo, profundidade de corte 5, passo lateral 3 e tolerância 0.05. Uma operação que mudou de tipo mantém os números que já tinha; a mudança de tipo a partir de uma operação indexada (3+2) elimina a respetiva inclinação.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## O que todos os tipos de eixos múltiplos têm em comum

**A ferramenta.** Os tipos de acabamento e de desbaste abaixo utilizam uma fresa esférica. O Rotary Parallel, o Rotary Flow e o Rotary Guided, de eixo rotativo, também aceitam uma fresa de topo plana ou uma fresa toroidal, mas um programa com uma destas fresas ainda não pode ser pós-processado (consulte [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) e [Rotary Guided](#rotary-guided)). Já o Multi-Axis Deburr, de eixos múltiplos, utiliza uma fresa de chanfrar. Uma ferramenta errada é recusada, e a mensagem identifica-a pelo nome.

**A pose: antecipação, inclinação lateral e inclinação máxima.** Cada tipo tem os mesmos três ângulos no seu separador Passes. Os valores predefinidos são 0 / 0 / 90, exceto no Multi-Axis Deburr, cuja inclinação máxima começa em 30 graus:

| Definição | O que faz |
|---|---|
| Ângulo de antecipação da ferramenta | com sinal, ao longo do avanço: uma antecipação positiva inclina a ferramenta para a frente, no sentido do avanço, afastando-a da normal da superfície (da radial, nos tipos rotativos). Uma antecipação negativa inclina-a para trás, a arrastar atrás do corte: é aquilo a que os operadores de máquinas chamam atraso |
| Ângulo de inclinação lateral | transversal ao avanço: um valor positivo inclina a extremidade do fuso para a direita da direção de avanço, vista a partir do fuso; um valor negativo inclina-a para a esquerda |
| Inclinação máxima | o cone dentro do qual o fuso se pode afastar da normal; onde a superfície exige mais, a inclinação fica limitada à borda do cone |

O ficheiro de projeto e o MCP mantêm o nome armazenado `lag_deg` para a inclinação lateral, pelo que os projetos e scripts mais antigos conservam os seus valores. O Multi-Axis Deburr é diferente: a sua antecipação e o **Tool lag angle** inclinam ambos ao longo do deslocamento, e o percurso da ferramenta inclina-se pela antecipação menos o atraso ([Multi-Axis Deburr](#multi-axis-deburr)).

O centro da esfera não se move quando a ferramenta se inclina: a pose decide para onde o fuso aponta, não onde o corte acontece. Os tipos com ferramenta esférica verificam os seus cortes contra o modelo como uma esfera varrida, dentro da tolerância do tipo. O Multi-Axis Deburr, em vez disso, verifica o seu cone, o encabadouro e o porta-ferramenta.

**Notas do plano base.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf e Multi-Axis Rough planeiam primeiro os pontos de corte e depois posicionam a ferramenta sobre eles. A trajetória com pose mantém as notas desse plano, em primeiro lugar e por ordem, de modo que uma nota como uma amostra recusada ou um flanco íngreme que ficou por cortar aparece na linha de estado e na operação, e não se perde quando a pose da ferramenta é definida.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour e Multi-Axis Rough; desativado por predefinição). Onde o encabadouro da ferramenta posicionada tocaria na peça, o fuso inclina-se para o ângulo livre mais próximo dentro do cone de inclinação máxima; as posições nunca se movem. Onde nenhum ângulo do cone fica livre, a geração para: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Com a opção desativada, um encabadouro que toque na peça continua a ser detetado pela verificação na barreira do pós-processamento.

**As mudanças de pose acontecem fora do material.** Uma mudança de pose de mais de 30 graus entre movimentos abaixo do plano da distância de segurança é recusada ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); em vez disso, os movimentos de ligação fazem a retirada, rodam e afundam.

**A máquina tem de alcançar a pose.** Um movimento inclinado precisa de uma máquina com eixos rotativos inclináveis. A verificação da máquina recusa cada movimento que a máquina montada não consegue executar, identificando-o: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Uma máquina cujo único eixo rotativo roda em torno de X (uma mesa da máquina de 4.º eixo) é avaliada através desse único eixo: "<machine>'s only rotary, A about X, cannot reach that pose". A máquina integrada **Tilt-head 5-axis** consegue executar as poses; o VMC simples não consegue, por isso pós-processe os trabalhos de eixos múltiplos com uma máquina que declare os seus eixos rotativos.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vista de passes em nível constante com o eixo da ferramenta inclinado.](../../../operation-paths.svg#Contour5D)

**Para:** acabamento de paredes íngremes com anéis de nível constante, com a ferramenta inclinada para longe da parede. Prefira-a ao nível constante do 3D Finish quando o porta-ferramenta ou o encabadouro roçaria uma parede profunda numa pose vertical.

**Seleções:** nenhuma; contorna o modelo inteiro com anéis.

Percorre apenas o exterior do modelo. Onde a sua faixa de Z encontra uma parede interior aberta por cima (uma janela passante, um furo ou um bolsão), deixaria essa parede por cortar, por isso recusa o nível com uma mensagem que o identifica, com o Z e o X Y da abertura: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Mova a faixa (Top Z e Bottom Z) para fora da abertura ou maquine a parede interior com um 2D Contour ou um 2D Pocket. Uma abertura em que a ferramenta não consegue entrar por cima (um bolsão aberto apenas por baixo) não é recusada.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | O topo é o plano do primeiro anel; o fundo, o do último nível |
| Alturas | Salto abaixo da distância de segurança (Z de retirada) | desativado |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Altura de crista | 0.05: os níveis descem 2 x sqrt(raio da ferramenta x altura de crista) |
| Avanços | Avanço / Avanço de afundamento / Fresagem a puxar | 1200 / 300 / ativado |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vista de passes paralelos na superfície com o eixo da ferramenta inclinado.](../../../operation-paths.svg#Parallel5D)

**Para:** acabamento por varrimento de áreas abertas, de inclinação suave a moderada, com a ferramenta inclinada. Prefira-a à estratégia paralela do 3D Finish quando um ângulo de antecipação mantém a esfera fora do seu ponto morto central em áreas quase planas.

**Seleções:** nenhuma; cobre o modelo inteiro.

| Separador | Definição | Predefinição |
|---|---|---|
| Passes | Passo lateral | Auto: a partir da altura de crista e da ferramenta, pela lei da crista, multiplicado pelo cosseno do declive |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Altura de crista | 0.05 |
| Avanços | Avanço / Avanço de afundamento / Fresagem a puxar | 1200 / 300 / ativado |

Um passo lateral declarado é o espaçamento em terreno plano; num declive, acompanha o cosseno do terreno.

O 5-Axis Parallel aceita um ponto inicial e um ponto de saída. O corte começa no canto do raster mais próximo do ponto inicial. O último passe termina no canto mais próximo do ponto de saída. Uma seleção que não tenha nenhum canto próximo é recusada com uma mensagem que a identifica.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vista de passes em superfície curva que acompanham a direção da superfície.](../../../operation-paths.svg#Flow5D)

**Para:** as linhas do 5-Axis Parallel, mas a seguir a direção de menor curvatura da própria superfície em vez de um raster reto. Escolha-a em zonas concordadas e amplas em que as linhas retas cruzam o fluxo; o corte das zonas planas é feito em passes retos. As definições e predefinições são as do 5-Axis Parallel; a direção é lida do modelo, não é definida.

## Contorno de eixos múltiplos

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vista de uma ferramenta inclinada a seguir uma cadeia espacial selecionada.](../../../operation-paths.svg#MultiAxisContour)

**Para:** percorrer com a esfera as arestas selecionadas do modelo, onde quer que estejam, com a ferramenta inclinada: um chanfro ou um traçado ao longo de uma aresta 3D. Prefira-a ao 2D Trace quando a aresta não está num único plano.

**Seleções:** uma ou mais cadeias de arestas no separador Geometry. Uma operação nova não faz nenhum corte até que as cadeias sejam selecionadas: "multi-axis contour needs at least one picked edge chain of two distinct points" (o contorno de eixos múltiplos precisa de pelo menos uma cadeia de arestas selecionada com dois pontos distintos).

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | a janela de maquinagem; uma cadeia fora dela é recusada, nunca aparada |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Tolerância | 0.05 (apenas a margem da verificação; não gera nada) |
| Avanços | Avanço / Avanço de afundamento / Fresagem a puxar | 1200 / 300 / ativado |

**Recusas comuns:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (o contorno de eixos múltiplos precisa de uma ferramenta do tipo fresa esférica); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (alargue o topo/fundo do Z da peça ou selecione novamente); "multi-axis contour found no model to ride" (o contorno de eixos múltiplos não encontrou nenhum modelo para percorrer).

## Swarf

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vista de passes ao longo de um flanco regrado com a ferramenta inclinada.](../../../operation-paths.svg#Swarf)

**Para:** acabamento de flancos regrados (superfícies retas numa direção, como uma parede com ângulo de saída) com passes ao longo da geratriz. Escolha-a em paredes regradas; as zonas de dupla curvatura são trabalho para o 5-Axis Parallel.

**Seleções:** nenhuma; a geratriz é lida do modelo.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | O topo é o plano da primeira linha; o fundo, o da última |
| Passes | Passo lateral | Auto: pela lei da crista, transversalmente à geratriz |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Altura de crista | 0.05 |
| Avanços | Avanço / Avanço de afundamento / Fresagem a puxar | 1200 / 300 / ativado |

![Exemplo inseguro de swarf de cinco eixos no CamCraft com trajetórias de colisão a vermelho ao longo de uma pá cilíndrica](../../../images/guide/op-multiaxis-swarf.png)

**Exemplo inseguro — não pós-processe nem maquine.** Em `examples/guide-multiaxis.camproj`, `Swarf1` tem **1197 avisos de embate do encabadouro** (o encabadouro ou o porta-ferramenta intersecta o material), **19 avisos de embate no varrimento** (o conjunto da ferramenta intersecta o material durante uma mudança de pose), **9 avisos de avanço rápido na matéria-prima** (movimentos em avanço rápido entram no material restante) e **6 avisos de avanço rápido na peça** (a ferramenta atinge a peça num movimento em avanço rápido). As trajetórias a vermelho mostram este estado inseguro; esta não é uma receita de swarf verificada. O pós-processamento recusa o projeto e identifica estas colisões. Essa recusa está correta. Antes de usar esta preparação, remova em desbaste a matéria-prima que interfere e selecione um conjunto de ferramenta com alcance suficiente para não tocar na peça. Corrija o ângulo de antecipação ou a inclinação lateral, ou divida e reoriente os passes onde o conjunto não consegue passar sem tocar no flanco. Defina as alturas de distância de segurança e de retirada para que os movimentos em avanço rápido e as mudanças de pose aconteçam afastados da matéria-prima restante, da peça e dos dispositivos de fixação da peça. Gere novamente a trajetória do utensílio e verifique que a operação corrigida não tem avisos de embate do encabadouro, de avanço rápido na matéria-prima, de embate no varrimento nem de invasão antes de pós-processar ou maquinar. Um programa com pose indicado como "not judged" (não avaliado) pela simulação de matéria-prima não constitui uma aprovação de segurança; consulte [Verificações](@/guide/multi-axis/checks.md).

**Recusas comuns:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (o swarf não encontrou nenhuma geratriz para seguir: esta superfície curva-se quase igualmente em todas as direções; as zonas de dupla curvatura são trabalho para a operação paralela de cinco eixos ou Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (a geratriz deste modelo segue Z, com paredes verticais: os seus flancos cabem aos anéis de nível constante, trabalho para a operação de contorno de cinco eixos); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (a geratriz roda ao longo da região e nenhuma direção única de passe reto a acompanha; divida as faces regradas ou faça o acabamento com a operação paralela de cinco eixos); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (a grelha é demasiado grosseira para que a geratriz seja visível em qualquer ponto: refine-a ou faça o acabamento com a operação paralela de cinco eixos).

Cada subida de saída sob uma ferramenta deitada é comprovada com uma distância exata da ferramenta varrida. Um avanço rápido de retirada que não possa subir na vertical sai primeiro ao longo da normal de contacto.

## Swarf avançado

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vista de passes grossos e finos sucessivos ao longo de um flanco regrado.](../../../operation-paths.svg#AdvancedSwarf)

**Para:** Swarf executado do grosso para o fino. Cada passe de desbaste relaxa em quatro vezes a altura de crista (Cusp height) e duplica o espaçamento; o último passe faz o corte até à altura de crista declarada. Escolha-o em vez do Swarf quando um único passe removeria demasiado material de uma só vez.

As mesmas definições do Swarf, mais **Pass count** no separador Passes: 2 numa operação nova, de 1 a 4 (o painel limita o valor a esse intervalo). As mesmas recusas do Swarf.

## Contorno rotativo

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vista de passes em anel em torno do eixo de rotação ajustado.](../../../operation-paths.svg#RotaryContour)

**Para:** acabamento de uma peça torneada em anéis em torno do seu eixo, com a orientação da ferramenta medida a partir da direção radial. O eixo segue o **Rotation axis** da operação; na falta deste, a máquina montada; na falta desta, um ajuste ao modelo. Escolha-o para uma peça apoiada de pé sobre o seu eixo; uma barra deitada é trabalho para o Paralelo rotativo. Os ícones do Contorno rotativo e do Paralelo rotativo na barra de ferramentas mostram essa diferença: um eixo da peça Z na vertical e um eixo da peça X na horizontal.

**Seleções:** nenhuma.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | mapeadas em estações ao longo do eixo ajustado: Top onde o percurso começa, Bottom onde termina |
| Alturas | Raio da distância de segurança | desativado; enquanto está ativado, o raio define os avanços rápidos e as ligações, e Clearance Z (distância de segurança) mantém uma nota. Mantenha Clearance Z acima da peça: um valor abaixo dela pode alterar o programa. Top Z e Bottom Z permanecem: são estações ao longo do eixo |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90, a partir da direção radial |
| Passes | Altura de crista | 0.05: as estações descem segundo a lei da crista |
| Entrada no contorno / saída do contorno | Entrada/saída do contorno / raio do arco de entrada | Nenhum: um mergulho radial à entrada e uma subida radial à saída (Tangential predefine um raio de 2 mm) |
| Avanços | Avanço / Avanço de afundamento / Fresagem a puxar | 1200 / 300 / ativado |

**Lead in / Lead out.** Com **Lead in/out** definido como **Tangential**, cada passe (cada anel no Rotary Contour) em que se entra por um mergulho radial avança sobre a peça ao longo de meio círculo com o **Lead arc radius**, tangente ao passe no seu início. Cada passe do qual se sai por uma subida radial afasta-se ao longo do meio círculo simétrico. O círculo situa-se no plano definido pelo passe e pela radial, pelo que o mergulho para a uma distância de dois raios da peça. A ferramenta mantém uma única pose durante o movimento de entrada ou de saída, pelo que o eixo rotativo não roda. Cada movimento de entrada e de saída é verificado em relação à peça com a mesma verificação de folga da esfera usada nos passes, e tem de ficar abaixo do raio de retirada. Com um **Stock to leave** no Rotary Parallel, a verificação lê a esfera, o encabadouro e o porta-ferramenta aumentados desse valor, pelo que um movimento de entrada ou de saída também respeita o sobre-metal. Com itens **Do not touch** no Rotary Parallel, cada movimento de entrada e de saída tem também de respeitar a distância de segurança deles. Com uma ferramenta sem corte ao centro, um movimento de entrada que mergulhasse na matéria-prima não é escrito. Um movimento de entrada ou de saída que reprove numa verificação é omitido: esse passe mantém o seu mergulho ou subida, e uma nota indica o nome do passe e o motivo. As notas também contam os movimentos de entrada e de saída escritos. Uma ligação que não seja radial não recebe movimento de entrada nem de saída, por exemplo as ligações axiais de uma peça de pé sem alturas radiais. Um raio que não seja um número superior a 0 é recusado com indicação do nome. No Rotary Parallel, um movimento Tangential também é recusado com indicação do nome com uma fresa de topo plana ou uma fresa toroidal ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), e em conjunto com um **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): desative o movimento de entrada e de saída nos níveis de desbaste ou deixe a profundidade de corte vazia. **None** é o programa sem movimentos de entrada nem de saída, inalterado.

**Resolved rotation axis.** No separador **Passes**, o Contorno rotativo, o Paralelo rotativo, o Deslocamento rotativo, o Fluxo rotativo e o Guiado rotativo mostram **Resolved rotation axis** com a respetiva origem (**Stated by operation**, **Stated by machine** ou **Fitted from model**), o **Axis point (setup frame)** (ponto do eixo no referencial da preparação) e o **Axis direction**. As linhas leem o rascunho atual e usam o mesmo resolvedor da geração. Mostram **Unavailable** quando o resolvedor não consegue fornecer uma reta.

**Recusas comuns:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (as normais do modelo não têm um eixo de rotação em comum - uma peça torneada é trabalho rotativo; faça o acabamento de uma forma livre com os tipos de cinco eixos); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (todos os eixos se ajustam igualmente a este modelo - curva-se do mesmo modo em toda a volta; uma zona abaulada é trabalho para o Contorno ou o Paralelo de cinco eixos); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (o eixo da peça está deitado sobre a mesa da máquina - uma barra deitada recebe acabamento com passes ao longo dela: Paralelo rotativo).

**Uma peça que não é um sólido de revolução.** Numa reta rotativa declarada (o eixo da própria operação ou o da máquina), o Contorno rotativo faz o acabamento com anéis de uma peça oval, lobada ou com faces planas. Em cada estação axial, a esfera dá uma volta à peça, baixada sobre ela na direção radial, e a verificação da esfera varrida comprova cada movimento. Um anel interrompe-se nos pontos em que a esfera radial não consegue fazer o acabamento: uma face no equador da esfera, uma zona mais fina do que a esfera, ou o encabadouro ou o porta-ferramenta declarados a menos de 0.5 mm da peça. Uma nota indica cada tipo de paragem, com as respetivas estações axiais e o material restante aí deixado. A verificação não assinala um passe em falta; por isso, faça o acabamento desse material restante com outra operação. Numa peça assim, o ângulo de antecipação, a inclinação lateral, uma banda radial, as faces selecionadas e os itens Do not touch são recusados, e a mensagem identifica cada um pelo nome. Cada anel fechado roda o eixo A uma volta completa no mesmo sentido; assim, as voltas de A acumulam-se, anel após anel, e a operação seguinte desfá-las. Isto custa tempo de ciclo: com o eixo A a 360 graus por minuto, cada anel demora pelo menos um minuto. A nota do programa indica as voltas.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cilindros de altura dos tipos rotativos

Uma altura que é um raio em torno do eixo de rotação aparece na vista 3D como um cilindro transparente em torno desse eixo. Tem a cor da respetiva altura (distância de segurança, retirada, topo, fundo), um círculo em cada extremidade, linhas ao longo do comprimento, um preenchimento leve e uma etiqueta com o nome. Começa um pouco antes da matéria-prima e termina um pouco depois dela. Sem matéria-prima, estende-se por todo o modelo.

- No Contorno rotativo, no Paralelo rotativo e no Deslocamento rotativo, o cilindro fica onde passa a **ponta da ferramenta**. Uma altura sem raio é um Z e aparece como um plano. Enquanto **Clearance radius** está ativado, os movimentos em avanço rápido usam esse raio, e não o Clearance Z (distância de segurança) que está acima dele na página.
- No Paralelo rotativo com **Stock to leave**, os movimentos em avanço rápido e as ligações ficam mais afastados do que o cilindro, na medida do sobre-metal. Por exemplo, ao deixar 0.5 mm, um cilindro de distância de segurança (Clearance) a 16.2 mm tem os seus movimentos em avanço rápido a 16.7 mm.
- No Fluxo rotativo e no Guiado rotativo, o cilindro fica onde passa o **centro da esfera**. A etiqueta com o nome e a legenda de alturas mostram "(ball center)" (centro da esfera).
- No Contorno rotativo e no Paralelo rotativo, as ligações saltam ao menor dos dois raios. Se aí definir Retract (retirada) acima de Clearance (distância de segurança), o cilindro de Retract aparece no raio de Clearance.
- O cilindro acompanha um valor enquanto o edita. A legenda de alturas apresenta o valor com um "R".
- Um clique atravessa o cilindro até à peça. O cilindro não altera nenhuma trajetória do utensílio.
- Se a vista não mostrar nenhum cilindro, não é possível ler o eixo ou o raio. Por exemplo, "Stock OD" (diâmetro exterior da matéria-prima) precisa de uma matéria-prima.

<a id="rotary-parallel"></a>

## Paralelo rotativo

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vista de passes ao longo de uma barra em posições rotativas sucessivas.](../../../operation-paths.svg#RotaryParallel)

**Para:** acabamento de uma barra torneada com passes ao longo do seu eixo ajustado, distribuídos em torno da volta. Escolha-o para uma barra deitada sobre a mesa da máquina.

As mesmas definições do Contorno rotativo (incluindo a nota sobre o raio da distância de segurança, **Clearance radius**, no separador Heights), mais **Stepover** (Auto: pela lei da altura de crista, à volta da barra; um valor indicado é o espaçamento à volta). As suas alturas são lidas como raios em torno do eixo da barra. A vista 3D mostra um raio definido como um cilindro transparente (consulte [Cilindros de altura](#height-cylinders-of-the-rotary-kinds)).

**A ferramenta.** Uma fresa esférica, uma fresa de topo plana ou uma fresa toroidal. As duas últimas seguem os passes da esfera, com cada ponto deslocado para fora até que a fresa real se apoie na peça.

> Um programa com uma fresa de topo plana ou uma fresa toroidal **ainda não pode ser pós-processado**. A verificação encontra uma invasão da peça pela fresa real, mas não mede o material que a fresa deixa por cortar; por isso, o pós-processamento é recusado. Utilize como ferramenta uma fresa esférica numa peça em que pretenda fazer o corte.

Com estas duas ferramentas, a operação recusa os seguintes casos, indicando cada um pelo nome:

- uma peça que não é redonda;
- um sobremetal a deixar;
- itens **Do not touch**;
- um ângulo de avanço ou de atraso;
- faces selecionadas;
- uma altura radial de topo ou de fundo;
- matéria-prima que se prolonga para além de uma extremidade do modelo;
- uma ferramenta que não faz corte no centro, quando precisaria de uma entrada em rampa.

**Stock to leave** no separador Passes (mm, 0 por predefinição) deixa um sobre-metal radial na peça, tal como no Fluxo rotativo (consulte aí [Sobremetal a deixar](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Profundidade de corte no Paralelo rotativo

**Stepdown (radial)** no separador Passes (mm, vazio por predefinição) desbasta a barra em níveis com os mesmos passes que fazem o seu acabamento, tal como no Fluxo rotativo (consulte [Profundidade de corte no Fluxo rotativo](#stepdown-on-rotary-flow) para os níveis, o corte em vazio omitido, os cilindros de ligação e **Max passes**). O que muda:

- Os passes são planeados uma única vez, com o **Stock to leave** da operação. Cada nível mantém esses passes fora do seu próprio cilindro em torno do eixo de rotação; assim, cada nível é o varrimento de acabamento, levantado onde a peça fica dentro do cilindro.
- Para omitir o corte em vazio, a matéria-prima é lida como o cilindro em torno da matéria-prima da preparação, e não posição a posição. Por isso, sobre uma barra escalonada, percorre-se em avanço de trabalho mais corte em vazio do que no Fluxo rotativo, nunca menos. Com um ângulo de avanço ou de atraso, os movimentos que o nível acima já executou em corte são percorridos novamente em avanço de trabalho.
- Cada nível entra na direção radial em cada troço em que faz corte. Por isso, uma profundidade de corte exige uma fresa esférica com corte ao centro: uma ferramenta que tenha de entrar em rampa é recusada, e a mensagem indica-a pelo nome.
- A sequência de níveis lê o seu topo na matéria-prima da preparação e o seu fundo na peça. Um **Top** ou **Bottom** radial indicado no separador Heights é recusado, e a mensagem indica-o pelo nome; a faixa em Z (Top e Bottom de Part Z) continua a delimitar os passes ao longo da barra. As faces selecionadas mantêm o corte de cada nível sobre as seleções.
- Os itens **Do not touch** são mantidos livres apenas pelo passe único. Uma profundidade de corte com qualquer item é recusada, e a mensagem indica-a pelo nome: remova os itens ou deixe a profundidade de corte vazia. Uma peça que não é um sólido de revolução (os passes envolventes) também não aceita profundidade de corte.
- Cada nível é verificado em relação à peça com a esfera planeada. Junto a uma parede orientada transversalmente ao raio (o flanco de um escatel), um nível que tivesse de sair recuando para dentro da parede é recusado, com a mensagem a indicá-lo pelo nome, e o seu corte nunca é executado.
- Vazio gera o mesmo programa que antes, e o ficheiro de projeto não escreve as chaves. Através do MCP, defina `stepdown` e `max_passes` nos `params` de `add_operation` ou `edit_operation`. Uma profundidade de corte que não seja superior a 0, um Max passes inferior a 1 ou um Max passes sem profundidade de corte é recusado quando o aplica ou abre o ficheiro.

**Recusas comuns:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (a peça está de pé sobre o seu eixo; os passes ao longo de uma barra de pé são os seus anéis: Contorno rotativo); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (o Paralelo rotativo lê essa altura como um raio em torno do eixo da barra, e o valor não ultrapassa o raio da peça: aumente-o); "Rotary Parallel: a stepdown needs the setup's stock ..." (a profundidade de corte precisa da matéria-prima da preparação); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (a profundidade de corte lê o topo no raio da matéria-prima e o fundo na peça); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (a profundidade de corte entra em cada troço ao longo do raio e precisa de uma fresa esférica com corte ao centro); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (são necessários N níveis, mas o máximo de passes é M: aumente o máximo de passes ou a profundidade de corte); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (a profundidade de corte não é verificada em relação aos itens “Do not touch”: remova-os desta operação ou deixe a profundidade de corte vazia); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (a profundidade de corte faz níveis radiais de corte numa peça que roda em torno do seu eixo, e esta peça não é de revolução); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita os níveis da profundidade de corte: defina stepdown ou limpe max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (com uma fresa de topo plana, o movimento de entrada ou de saída do passe, comprovado apenas para uma esfera, ainda não está comprovado: defina-o como none) (o mesmo com "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (o arco de entrada ou de saída tangencial é comprovado em relação à peça e não à matéria-prima deixada pelos níveis: desative-o ou deixe a profundidade de corte vazia).

**Do not touch** em **Geometry > Boundary** protege faces do modelo ou cadeias de arestas, tal como no 3D Finish (consulte [Rotary Guided](#rotary-guided) para ver como os passes param nelas).

## Rotary Offset

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vista de passes de desbaste que se enrolam à volta de uma peça torneada.](../../../operation-paths.svg#RotaryOffset)

**Para:** desbaste de uma barra torneada por enrolamento: cada nível retira da superfície exterior um avanço de penetração radial, com os passes espaçados à volta da barra. Escolha-a para desbastar antes do Contorno rotativo ou do Paralelo rotativo.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | posições ao longo do eixo ajustado; a sequência de níveis só desbasta entre elas |
| Alturas | Raio da distância de segurança | desligado; enquanto está ligado, a linha Clearance Z fica oculta: Rotary Offset não lê Clearance Z, e o respetivo valor regressa quando o raio é desligado. Top Z mantém-se: é uma posição ao longo do eixo |
| Alturas | Profundidade de corte (radial) | 5 |
| Passes | Passo lateral | 3, em comprimento de arco planificado à volta da barra |
| Passes | Sobremetal a deixar | 0 |
| Passes | Estratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Tolerância | 0.05 (o limite de erro da verificação) |
| Entrada no contorno / saída do contorno | Entrada | Mergulho, a descer pela direção radial (também Rampa, Hélice, Arco) |
| Entrada no contorno / saída do contorno | Fim de nível | Retração reta (também Arco) |

**Entrada e fim de nível.** Com **Entry** definido como **Plunge**, cada nível começa com um mergulho pela direção radial para dentro da matéria-prima. **Ramp** e **Helix** descem em cada nível ao longo do corte ou à volta de um furo. O ângulo de rampa e o ângulo da hélice são ângulos reais na ponta da ferramenta, no raio de cada nível, e não na superfície planificada, pelo que nenhum troço de uma entrada é mais íngreme do que o ângulo definido (no centro da esfera, mais afastado, a inclinação é menor). Uma hélice definida pelo passo mantém essa descida por volta. Uma Ramp sem ângulo próprio faz ziguezague com o ângulo de rampa de nível para nível. Com **Entry** definido como **Plunge**, nada é mapeado: uma ligação de nível Keep down que desce em rampa ao longo de um anel mantém o seu ângulo de rampa de nível para nível tal como medido na superfície planificada. Com **Level end** definido como **Arc**, cada nível termina com um quarto de arco que sobe ao longo do seu último corte, em vez de uma retração reta. O respetivo raio é o raio do arco, ou o diâmetro da ferramenta quando não está definido nenhum raio de arco.

Cada entrada e cada saída do contorno têm de caber na área que o nível já libertou, abaixo do raio da distância de segurança, e sem tocar na peça no programa com as inclinações aplicadas. Quando uma delas não cabe, esse nível mantém o mergulho ou a retração reta. A linha de estado identifica o nível pelo raio e indica o motivo, por exemplo "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Se uma entrada ou saída do contorno se aproximar demasiado da peça no programa com as inclinações aplicadas (a esfera, ou a ferramenta acima dela ao longo da sua orientação, inclinada de acordo com qualquer inclinação de avanço (lead) ou lateral: os canelados, o encabadouro e o porta-ferramenta nos respetivos diâmetros, ou o pescoço desenhado e o corpo modelado do porta-ferramenta da ferramenta, quando esta os tem), todos os níveis utilizam o mergulho e a retração reta, e a linha de estado indica o motivo. Esse programa é verificado da mesma forma; se também falhar, a operação é recusada com os dois motivos. **Level end: Arc** está disponível apenas no Rotary Offset. Através do MCP, é o parâmetro de operação `links.approach.level_exit_arc` (`true` para o arco). O ficheiro de projeto só escreve esta chave quando o arco está ligado.

Com **Strategy** definido como **Zigzag**, cada nível faz o acabamento das suas paredes com um anel de fecho. Isto remove as cristas entre as extremidades das linhas em superfícies planas e noutras paredes perpendiculares às linhas. Um anel que dá a volta completa salta as arestas duplicadas da emenda, pelo que não faz o corte da mesma linha de emenda duas vezes. Um limite que não atravessa a emenda fecha-se normalmente. Inspecione a trajetória gerada; isto não altera as recusas de emenda do Adaptive descritas abaixo.

O enrolamento abre a peça ao longo de uma emenda. Quando nenhum ângulo de emenda passa livre dos recursos da peça, por exemplo num tambor escalonado de um ficheiro STEP com um bolsão enrolado na sua superfície exterior, o enrolamento faz o corte da emenda atravessar a direito uma faixa lisa da superfície exterior ou de uma face de extremidade, a meio da faixa mais larga desse tipo, afastada de todos os recursos. A peça só é recusada quando um recurso dá a volta completa, de modo que todos os ângulos o encontram.

**Recusas comuns:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (o enrolamento rotativo precisa de um sólido fechado, mas a grelha está aberta: há arestas que limitam uma única faceta, ou seja, um furo na superfície); "at every angle the seam could take (a feature all the way round), ..." (em todos os ângulos que a emenda poderia assumir, pois um elemento dá a volta completa); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (um elemento não torneado, como uma face plana, um escatel ou um furo transversal, atravessa a emenda do enrolamento rotativo); "the wrapped work has no radial extent to rough" (a peça enrolada não tem extensão radial para desbastar); "the height window leaves no station of the work to rough" (o intervalo de alturas não deixa nenhuma posição da peça para desbastar).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vista de passes de fluxo que fazem a transição entre duas arestas helicoidais selecionadas num rotor torneado.](../../../operation-paths.svg#RotaryFlow)

**Para:** o acabamento de uma faixa helicoidal numa peça torneada, como o flanco de um rotor de parafuso ou uma ranhura em espiral, num eixo rotativo contínuo (4 eixos). Os passes fazem a transição de uma aresta guia selecionada para a seguinte, pelo que cada passe segue a hélice. Escolha-a quando anéis (Rotary Contour) ou passes retos (Rotary Parallel) atravessam a faixa num ângulo desfavorável.

**Seleções:** uma ou mais cadeias de arestas no separador Geometry: as arestas da faixa. Não há Top Z nem Bottom Z: as cadeias selecionadas delimitam a faixa. As cadeias selecionadas são lidas como um único conjunto ordenado:

- Duas cadeias maquinam uma faixa entre elas.
- Três ou mais cadeias maquinam uma faixa por cada par adjacente. Uma cadeia de limite partilhada recebe um único corte, não dois.
- Uma única cadeia helicoidal maquina a revolução completa: a sua segunda aresta é a volta seguinte da mesma cadeia.
- Uma cadeia que corre no sentido contrário ao do seu par é percorrida ao inverso, e as notas indicam-no. Não é necessário inverter uma seleção.

Rotary Flow recusa um conjunto de guias em que quaisquer duas cadeias guia se encontrem ou se cruzem, e não apenas as adjacentes. A mensagem de recusa indica as duas guias e o ponto de cruzamento.

**Rotation axis.** O eixo é declarado, e não apenas ajustado: o eixo próprio da operação ou, na sua falta, o eixo rotativo da máquina que passa pela deslocação do zero peça. Sem nenhum dos dois, o eixo é ajustado ao modelo, como no Rotary Contour.

Um eixo declarado não exige uma forma de revolução. Um cilindro cortado em meia-esquadria (uma extremidade em esquadria, a outra cortada em ângulo), um rotor de parafuso, uma peça oval ou lobulada e uma peça com secção em D (com uma face plana) adotam a linha declarada, quer seja o eixo próprio da operação, quer a linha do eixo rotativo da máquina. O avaliador lê a própria linha declarada e nunca um novo ajuste. Quando um ajuste fiável da peça está na mesma linha, a linha declarada é aceite. Quando um ajuste fiável está numa linha diferente, a operação é recusada com uma mensagem que indica o eixo ajustado da própria peça e lhe pede que alinhe a peça, e a linha declarada nunca é substituída sem aviso. Uma peça sem revolução fiável (uma forma livre) adota a primeira linha declarada. Numa peça que é de revolução com alguns elementos nas extremidades, como o plano inclinado numa ponta, o critério de aceitação tolera a minoria de faces que divergem. A esfera alcança os vales de uma peça lobulada, e a verificação da esfera varrida continua a comprovar cada movimento emitido em relação a cada faceta. Os outros tipos rotativos continuam a recusar uma peça que não tenha forma de revolução.

**Keep the cut off the tool's tip.** Na ponta, uma fresa esférica roda quase sem velocidade de corte à superfície, pelo que roça em vez de cortar. Esta linha no separador Passes afasta o corte do eixo central da ferramenta, por um de dois métodos que fazem o mesmo trabalho. Escolha um na lista pendente; por baixo aparecem apenas as linhas desse método, com uma linha que indica o que faz na máquina:

- **Off** (a predefinição): a ferramenta fica sobre o eixo e faz o corte no seu eixo central.
- **Tilt the tool**: as linhas **Tool lead angle**, **Side tilt angle** e **Max tilt**. A ferramenta inclina-se em relação à radial segundo os ângulos; **Max tilt** é o cone até onde a inclinação pode abrir, e não limita mais nada. Numa máquina com dois eixos rotativos, ambos se movem para manter a inclinação. Numa máquina com um eixo rotativo (uma mesa de 4 eixos), o ângulo de antecipação roda a ferramenta em torno desse eixo rotativo, inclinando-a para o lado para o qual cada passe roda em torno do eixo; um passe que segue ao longo do eixo, ou que roda nos dois sentidos (uma curva guia em S), é recusado na geração com indicação do nome, tal como uma inclinação lateral, que inclina a ferramenta na direção do eixo rotativo. Num torno-fresa cujo único eixo rotativo é o C do fuso, a indicação de C mantém a ferramenta acionada na sua estação radial, pelo que qualquer inclinação é recusada na geração com indicação do nome. A ferramenta assume no ar, acima da peça, a pose inclinada do passe e mergulha com essa pose.
- **Shift the tool**: a linha **Lateral shift**. A ferramenta mantém-se direita, sobre a radial, e a esfera fica a essa distância ao lado do eixo, para que o corte seja feito pela sua lateral e não pela ponta: um valor positivo é a frente (-Y da máquina, num eixo A em torno de +X), um valor negativo é a parte de trás. As alturas continuam a ser a parte radial. Uma deslocação precisa de um eixo declarado (o próprio da operação ou o rotativo da máquina); com um eixo ajustado, é recusada, porque um eixo ajustado não tem frente nem trás. Uma deslocação demasiado grande para que a esfera alcance a peça é recusada com uma mensagem que a identifica pelo nome.

Mudar o método na lista pendente não altera nenhum valor: o método antigo permanece no programa até definir um valor do novo, altura em que é posto de parte. **Off** define ambos os métodos como 0; enquanto a página permanecer na operação, voltar a escolher um método repõe os seus valores. Um projeto que declare uma inclinação e uma deslocação (guardado antes de se excluírem mutuamente, ou definido através de MCP) mostra a escolha como precisando de correção, com as linhas de ambos os métodos abertas, e a geração recusa-o: "Rotary Flow: lead/side tilt and shift both set; pick one". Defina um deles como 0, ou escolha o método a manter.

**A ferramenta.** Uma ferramenta do tipo fresa esférica, uma fresa de topo plana ou uma fresa toroidal. As duas últimas seguem os passes de fluxo da esfera: cada ponto é deslocado para fora ao longo do eixo da ferramenta até a fresa real assentar na peça. Numa face plana, a ferramenta fica perpendicular à zona plana, tal como a pose da esfera, e atravessa-a num só movimento.

> Um programa com uma fresa de topo plana ou uma fresa toroidal **ainda não pode ser pós-processado**. A verificação encontra uma invasão da peça pela fresa real, mas não mede o material que a fresa deixa por cortar; por isso, o pós-processamento é recusado. Utilize como ferramenta uma fresa esférica numa peça em que pretenda fazer o corte.

Com estas duas ferramentas, a operação recusa os seguintes casos, indicando cada um pelo nome:

- um sobremetal a deixar;
- uma profundidade de corte;
- um movimento de entrada ou de saída do passe: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- um ângulo de avanço ou de atraso;
- um deslocamento lateral;
- os estilos de ligação **Spiral** e **Spiral lap** (utilize **Lift**).

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Raio da distância de segurança | 25 acima do topo do material em bruto, lido como um raio do centro da esfera em torno do eixo; é apresentado como um [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Raio de retirada | desligado: as ligações são feitas no raio da distância de segurança |
| Passes | Eixo de rotação | segue a máquina |
| Passes | Manter o corte afastado da ponta da ferramenta | Off: a esfera fica sobre o eixo |
| Passes | Sobremetal a deixar | 0: a esfera percorre a própria peça |
| Passes | Profundidade de corte (radial) | Um passe: toda a profundidade num único nível (consulte [Profundidade de corte no Rotary Flow](#stepdown-on-rotary-flow)) |
| Passes | Máximo de passes | Sem limite; apresentado depois de definida uma profundidade de corte |
| Passes | Passo lateral | Auto: pela lei da crista; um valor indicado é o espaçamento no raio mais exterior da faixa |
| Passes | Estilo de ligação | Lift |
| Passes | Antecipação / inclinação lateral / inclinação máxima (Tilt) | 0 / 0 / 90 |
| Passes | Deslocação lateral (Shift) | 0 |
| Passes | Altura de crista | 0.05: a altura de crista admitida entre passes |
| Entrada no contorno / saída do contorno | Entrada/saída tangencial | desligado: o mergulho radial em cada passe e a saída radial do mesmo; ligado, um raio em mm (2 quando ativado) |
| Avanços | Avanço / Avanço de afundamento / Fresagem a puxar | 1200 / 300 / ativado |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Sobremetal nos tipos rotativos com esfera

**Stock to leave** no separador Passes (mm, 0 por predefinição) deixa material na peça para um passe posterior. É igual no Rotary Flow, no Rotary Guided e no Rotary Parallel. O centro da esfera fica essa distância mais afastado da peça, ao longo da normal à superfície: a operação planeia uma esfera de raio `r + stock to leave` sobre a peça. As paragens na extremidade íngreme, as paragens na extremidade fina e as proteções da esfera varrida são calculadas para essa esfera maior, pelo que cada movimento mantém o sobre-metal. O programa NC continua a indicar a ponta da esfera real.

- Utilize-o para desbastar ou semiacabar com uma esfera grande e depois faça o acabamento com o mesmo tipo e uma esfera mais pequena com 0.
- Verify avalia o programa em relação à peça aumentada pelo sobre-metal. O sobre-metal não é comunicado como material restante. Uma esfera que entre no sobre-metal é uma invasão indevida da peça (gouge). A crista entre passes é medida para a esfera real na superfície aumentada, pelo que a crista é a que a esfera real deixa.
- O limite da largura de corte é o da esfera real. Uma largura de corte demasiado grande para a esfera real com 0 também é recusada com um sobre-metal.
- 0 gera o mesmo programa de antes, e o ficheiro de projeto não grava a chave.
- Um valor negativo é recusado quando o aplica ou quando abre o ficheiro. Um valor tão grande que a esfera aumentada não tenha um tamanho finito é recusado quando gera.
- As Notes indicam o sobre-metal.
- Os raios da distância de segurança e de retirada são raios do centro da esfera, pelo que não mudam. No Rotary Parallel são raios da ponta: os movimentos em avanço rápido e as ligações ficam então mais afastados na medida do sobre-metal.
- No Rotary Parallel, uma faixa radial indicada limita o corte: os passes ficam entre o Top R e o Bottom R indicados, com o sobre-metal. Se um passe não puder ficar na faixa, a operação é recusada e o movimento é identificado pelo nome. No Rotary Guided a faixa é em raios do centro da esfera, pelo que o sobre-metal não a altera.
- A operação seguinte é avaliada em relação ao material em bruto declarado, e não ao material em bruto que o passe com sobre-metal deixou. Isto é seguro, mas a operação seguinte pode comunicar uma ligação ou um porta-ferramenta dentro de material em bruto que já foi removido.

<a id="stepdown-on-rotary-flow"></a>

### Profundidade de corte no Rotary Flow

**Stepdown (radial)** no separador Passes (mm, vazio por predefinição) desbasta a faixa em níveis com o mesmo padrão de fluxo que faz o acabamento da mesma. Cada nível é o padrão de acabamento, mantido fora de um cilindro em torno do eixo de rotação:

- O cilindro do primeiro nível fica uma profundidade de corte para dentro do raio exterior do material em bruto da preparação. Cada nível seguinte mantém-se uma profundidade de corte mais para dentro. O último nível é o próprio padrão de acabamento, com o **Stock to leave** da própria operação (ou sobre a peça quando esse valor é 0).
- Onde a peça fica dentro do cilindro de um nível, esse nível percorre o cilindro. Onde a peça fica fora dele, o nível percorre a peça. Assim, em nenhuma posição um nível faz um corte com mais de uma profundidade de corte abaixo do nível acima, medida radialmente. Isto aplica-se tanto a um canal demasiado estreito para os níveis superiores como ao diâmetro aberto.
- Cada nível é verificado em relação à peça aumentada pelo sobremetal, segundo a mesma regra de Stock to leave. O Verify remove a matéria-prima movimento a movimento, pelo que o encabadouro e o porta-ferramentas de cada nível são verificados em relação à matéria-prima que os níveis anteriores deixaram.
- **O corte em vazio é saltado.** Um movimento em que toda a ferramenta fica fora da matéria-prima não é executado em avanço. Um movimento cujo corte um nível acima já fez também não volta a ser executado em avanço. Com o estilo de ligação **Lift**, o passe é dividido em troços que fazem efetivamente corte. Entre dois troços, a ferramenta faz a retirada até ao cilindro de ligação, indexa e mergulha, tal como entre dois passes. Um nível que não faz nenhum corte é eliminado.
  - A matéria-prima é lida em torno do eixo, posição a posição: uma barra escalonada, ou uma barra na qual um desbaste anterior deixou uma ranhura ou uma face plana, é lida tal como é, e não como o cilindro que a envolve. Cada faceta da grelha da matéria-prima conta no seu canto mais exterior, porque a grelha de uma barra redonda é um polígono de cordas e a barra real está nos cantos. Assim, as faces planas de uma peça em bruto retangular ou hexagonal contam nos seus cantos em toda a sua própria largura.
  - O teste lê toda a ferramenta ao longo do movimento: a esfera, os canelados, o encabadouro e o porta-ferramentas (tal como a biblioteca de ferramentas os indica; nada acima do porta-ferramentas). Com um ângulo de antecipação ou uma inclinação lateral, a ferramenta inclina-se para fora da direção radial, e um movimento sobre um degrau baixo pode ainda levar os canelados ou o encabadouro para dentro de um degrau alto ao lado. Esse movimento é mantido como corte.
  - Sem ângulo de antecipação e sem inclinação lateral, um movimento é o próprio movimento do nível acima quando os dois centros da esfera desse movimento ficam fora do cilindro desse nível. Com um ângulo de antecipação ou uma inclinação lateral, a posição da ferramenta depende do sentido de deslocamento, pelo que um movimento só conta como o do nível acima quando um nível acima fez exatamente o mesmo movimento: as mesmas pontas e as mesmas posições da ferramenta.
  - A grelha da matéria-prima tem de ser fechada. Se não for, a profundidade de corte lê o cilindro que a envolve, e as Notes indicam-no.
  - Onde as operações de fresagem anteriores da mesma preparação já removeram material, também há corte em vazio: um desbaste indexado (3+2), um desbaste rotativo ou um de 3 eixos, com uma fresa de topo integral, uma fresa toroidal ou uma fresa esférica. As Notes indicam quantas operações foram lidas. Só conta o que essas ferramentas removeram de certeza no corte, alguns centésimos de milímetro para dentro das suas trajetórias. Em caso de dúvida, o movimento é mantido como corte.
  - Uma ferramenta é lida pelos seus valores numéricos (diâmetro, raio de canto, comprimento da ranhura), e não por uma forma de fresa desenhada.
  - Os ciclos de furação, o torneamento, as fresas de pastilhas intercambiáveis, as operações suprimidas, os membros de uma pasta de padrão e as trajetórias com correção no comando não são lidos. Uma operação que ainda não foi gerada também não é lida. Uma profundidade de corte numa pasta de padrão não lê nenhuma operação anterior.
  - Nada é lido quando o programa permite que o comando suavize ou concorde a trajetória: **Smoothing** ativado nas opções de pós-processamento da preparação ativa ou da própria preparação da profundidade de corte (seja qual for o tipo da operação anterior); Fanuc com controlo de contorno AI (AI contour control); LinuxCNC com o modo de trajetória G64 P (a sua predefinição); Tormach PathPilot, Mach3, Mach4 e TinyG, cujos cabeçalhos escrevem sempre G64; um ficheiro de script de pós-processador, ou um pós-processador não indicado aqui, ou uma cópia editada de um pós-processador fornecido com o programa. Utilize o LinuxCNC com o modo de trajetória G61, ou um pós-processador que não escreva nenhuma palavra de concordância, para que a profundidade de corte leia os cortes anteriores.
  - Um pós-processador ou opções de pós-processamento escolhidos apenas no momento do pós-processamento (o `cam.post` de um script, ou `--cps` e `--post-option` na linha de comandos) são verificados nesse momento. Se suavizarem a trajetória e a profundidade de corte tiver lido cortes anteriores, o pós-processamento é recusado e a mensagem indica a profundidade de corte. Selecione esse pós-processador e essas opções para a preparação e volte a gerar a profundidade de corte: ela faz então esse corte em vazio.
  - Nada do que foi cortado antes de um apalpador que define uma deslocação do zero peça é lido como corte: o apalpador move o sistema de coordenadas. Um apalpador suprimido não é pós-processado e não move nada.
  - A compensação do comprimento da ferramenta e a de desgaste, bem como a suavização que o comando aplica segundo as suas próprias definições, são consideradas como definidas pelo operador, tal como em qualquer outra operação. Num comando que suaviza por predefinição (por exemplo, um Haas com G187 ativo por predefinição, ou um Fanuc cujo controlo de contorno AI (AI contour control) é definido por um parâmetro), desative essa função ou não utilize uma profundidade de corte depois de operações anteriores.
  - O corte em vazio a uma profundidade maior do que a que os canelados da fresa esférica conseguem alcançar não é saltado.
  - Quando uma operação anterior é alterada, muda de posição no programa ou é suprimida, ou quando o pós-processador, as suas opções ou **Smoothing** mudam, a profundidade de corte fica desatualizada: volte a gerá-la.
  - Se as operações anteriores não deixaram nada para cortar, a profundidade de corte é planeada como se elas não tivessem feito nenhum corte, e as Notes indicam-no.
- Os cilindros de ligação e de distância de segurança são elevados, quando necessário, para que a fresa esférica passe livre da matéria-prima. As Notes indicam quando isso acontece.
- **Max passes** limita o número de níveis. Uma matéria-prima que precise de mais níveis é recusada, nunca é cortada em menos níveis. Só pode ser definido em conjunto com uma profundidade de corte: repor a profundidade de corte num único passe apaga este valor.
- As Notes indicam a profundidade de corte, os níveis e os respetivos cilindros, os movimentos saltados em cada nível e qualquer nível eliminado.
- Se ficar vazio, é gerado o mesmo programa que antes, e o ficheiro de projeto não escreve as chaves. Através de MCP, defina `stepdown` e `max_passes` em `params` de `add_operation` ou `edit_operation`.
- **Com um estilo de ligação em espiral**, cada nível é a espiral completa, mantida fora do cilindro do nível, e a ferramenta não se levanta dentro de um nível. O último nível é a própria espiral de acabamento. Entre dois níveis, a ferramenta sai para o cilindro de distância de segurança, indexa e mergulha com o avanço de mergulho.
  - O corte em vazio só é saltado antes do primeiro corte de um nível e depois do seu último corte. Entre eles, a ferramenta permanece em baixo com o avanço de corte, também onde o nível acima já deu acabamento à zona. As Notes indicam quantos movimentos de cada nível, e quantos milímetros, são percorridos em avanço sem matéria-prima restante.
  - **Lift** salta esse corte em vazio, mas faz uma retirada e um mergulho em cada intervalo. Numa barra redonda numa peça em bruto redonda há pouco ou nada para saltar, e a espiral é o programa mais curto. Numa secção oval ou numa face plana numa peça em bruto redonda, os níveis profundos fazem corte apenas numa parte de cada volta, e a espiral percorre o restante em avanço.
  - Todos os níveis rodam o eixo rotativo no mesmo sentido, pelo que o ângulo do eixo continua a aumentar de nível para nível.
  - Onde a espiral mergulha radialmente ao descer por uma parede, como num canal anelar, cada nível mergulha mais fundo do que o nível acima no mesmo local, e uma esfera mais funda varre um ângulo maior. Aí, a lateral da esfera pode encontrar mais do que uma profundidade de corte de matéria-prima, numa faixa fina ao longo da parede, e o seu núcleo, um pouco mais. Num canal de 3 mm cortado com uma fresa esférica de 2.5 mm a uma profundidade de corte de 1 mm, medimos até 1.06 mm no núcleo e 2.56 mm na lateral com **Spiral**, e 1.13 mm e 2.68 mm com **Spiral lap**. Cada nível que mergulha gera um aviso: a operação mostra **Review**, a respetiva página e a lista Issues indicam o nível, e o pós-processamento não é retido. O aviso lê apenas a trajetória do utensílio, e não a matéria-prima ao lado do mergulho, por isso é cauteloso: pode indicar um nível cuja lateral se mantém dentro de uma profundidade de corte. Utilize **Lift** onde essa carga for importante: os seus passes não mergulham.
- Uma profundidade de corte precisa da matéria-prima da preparação. Uma profundidade de corte que não seja superior a 0, um Max passes inferior a 1 ou um Max passes sem profundidade de corte são recusados quando aplica o valor ou abre o ficheiro.

**Limites da profundidade de corte.**

- Os níveis fazem corte apenas na faixa. A matéria-prima ao lado de uma faixa que não envolve toda a peça permanece à altura total. O encabadouro ou o porta-ferramentas num nível profundo pode atingir essa parede. Nesse caso, o Verify comunica uma colisão do encabadouro ou do porta-ferramentas e bloqueia o pós-processamento. Utilize uma faixa que cubra a matéria-prima, um canelado mais comprido, ou desbaste primeiro o restante.
- A profundidade de corte limita a profundidade radial de cada nível. Numa parede inclinada em relação ao passe, a fresa esférica também faz corte lateralmente, como em qualquer passe de acabamento. A carga de corte não é verificada.
- Um ângulo de antecipação ou uma inclinação lateral que o passe de acabamento não consiga comprovar é recusado em todos os níveis, com uma mensagem que o indica pelo nome.

**Link style.** **Lift**, a predefinição, faz a retirada de cada passe até ao cilindro de ligação e avança o passo lateral. **Spiral** mantém a ferramenta no corte. Numa faixa completa, em que as duas arestas são laços fechados que se encontram dentro do passo lateral, a faixa é uma única espiral contínua: entra na primeira aresta, roda num só sentido, avança um passo lateral a cada rotação e sai na segunda aresta. Não há junta, nem movimento de ligação, nem volta pelo caminho mais longo, pelo que nenhuma tira fina de material fica por cortar numa junta. Num par aberto, **Spiral** faz uma rampa através da superfície da faixa de um passo lateral em cada volta; onde a superfície não permite comprovar que essa travessia é segura, é usado ali o salto **Lift**. **Spiral lap** mantém esse padrão de volta e rampa, também numa faixa completa. Quando a faixa roda num eixo C de curso limitado, os dois estilos em espiral são recusados, com uma mensagem que os refere pelo nome: não têm uma ligação com retirada na qual desenrolar o eixo C. Use **Lift** nesse caso, ou uma máquina cujo eixo C rode sem limite.

**Tangential lead.** O separador Lead in / Lead out tem a mesma entrada e saída que Rotary Guided. Com a entrada e saída ativada, a ferramenta deixa de mergulhar a direito no início de cada passe, ou de se levantar a direito no seu fim, onde essas marcas ficariam na faixa acabada. Entra ao longo de um semicírculo com o raio indicado, que encontra o passe tangencialmente, com a ferramenta já a mover-se ao longo dele, e sai ao longo do semicírculo espelhado. O círculo fica no plano formado pelo passe e pela direção radial a partir do eixo, e a ferramenta mantém a sua orientação ao percorrê-lo: o eixo rotativo não roda durante uma entrada ou saída. Com um ângulo de avanço ou de atraso, ou um desvio lateral, a entrada e saída também mantém essa orientação. A entrada e saída é usada sempre que a ferramenta se levanta: no primeiro passe, entre passes com a ligação **Lift**, entre faixas e na saída do último passe. Uma ligação **Spiral** que permanece no corte não recebe entrada nem saída: a espiral recebe uma única entrada para ela e uma única saída do contorno a partir dela. Onde uma ligação **Spiral** recorre ao salto **Lift**, esse salto recebe a entrada e saída. Cada entrada e saída é verificada antes de ser escrita, como as de Rotary Guided: tem de permanecer abaixo do raio de retirada (ou do raio de distância de segurança), e nenhuma parte da ferramenta - a esfera, o canelado, o encabadouro e o porta-ferramentas, cada um com o seu próprio diâmetro e com a sua própria extremidade plana - pode tocar na peça em nenhum ponto ao longo do mergulho ou levantamento, do semicírculo ou da rotação de uma ferramenta inclinada no ar. As entradas e saídas são verificadas em relação ao modelo, não à matéria-prima. Uma entrada ou saída que falhe é omitida: esse passe mantém o seu mergulho ou levantamento, e as notas indicam o passe (pass 3 of band 1) e o motivo. A última nota conta as entradas e saídas escritas. Um raio que não seja superior a 0 é recusado, com uma mensagem que o refere pelo nome. A entrada e saída ainda não pode ser combinada com um **Stepdown** ou um **Stock to leave** acima de 0: cada um é recusado com uma mensagem que o refere pelo nome ("the tangential lead is not proved on a stepdown level" (a entrada e saída tangencial não está comprovada num nível de profundidade de corte), "... with a stock to leave" (... com sobre-metal a deixar)), porque a entrada e saída de um nível ainda não é verificada em relação à matéria-prima que o nível acima deixa, e uma entrada e saída com sobre-metal ainda não está comprovada de ponta a ponta em toda a operação. Desative a entrada e saída para esses passes.

**Recusas comuns:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (o Rotary Flow precisa de pelo menos uma cadeia guia selecionada: selecione uma aresta helicoidal para uma volta completa ou as duas arestas que limitam a faixa); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (as faixas avançam em sentidos opostos: selecione as cadeias guia pela ordem das faixas ao longo da superfície); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (a altura da distância de segurança é lida como um raio do centro da esfera em torno do ... indicado: aumente-a); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (é necessária uma ferramenta do tipo fresa esférica, fresa de topo plana ou fresa toroidal); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (com uma fresa de topo plana, isto ainda não está comprovado); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (o movimento roda a ferramenta numa trajetória que as letras do comando não seguem, porque B dá a volta: disponha a peça para rodar em torno de X ou utilize uma fresa esférica) (uma fresa de topo plana ou toroidal numa peça que roda em torno de Y, onde uma rotação da ferramenta faria `B` dar a volta ao passar pelos 180 graus); "Rotary Flow: a stepdown needs the setup's stock ..." (uma profundidade de corte exige a matéria-prima da preparação); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (são necessários N níveis, mas o máximo de passes é M: aumente o máximo de passes ou a profundidade de corte); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita os níveis da profundidade de corte: defina stepdown ou limpe max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (um nível de profundidade de corte não consegue manter aqui a espiral fora do seu fundo, porque a curva cruza o eixo de rotação: use o estilo de ligação Lift ou deixe a profundidade de corte vazia).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vista de passes que percorrem o comprimento de uma barra torneada, cada um curvado como a aresta guia selecionada que o conduz.](../../../operation-paths.svg#RotaryGuided)

**Para:** acabamento de uma peça torcida ou com canelados num eixo rotativo contínuo de 4 eixos, como uma peça em bruto de broca helicoidal, uma barra torcida ou um parafuso cujo passo varia, com passes que percorrem o comprimento da peça. Cada passe segue a torção das guias selecionadas, pelo que a ferramenta corta ao longo dos canelados, e não através deles. Escolha esta operação quando os passes retos do Rotary Parallel cruzarem a torção num ângulo desfavorável, ou quando o sentido da torção se inverter ao longo da peça.

**Seleções:** uma ou mais cadeias de arestas no separador Geometry: as guias. Uma guia é uma aresta que percorre a peça, num único sentido ao longo do eixo, na direção em que seguem os passes: uma aresta de canelado, um vinco ou uma junta ao longo da barra. Não selecione um contorno fechado de extremidade nem um rebordo que dê a volta à peça. O Rotary Flow usa esses elementos como os lados da sua faixa, mas nenhum deles pode servir de guia: um contorno ou rebordo desses volta para trás ao longo do eixo, e o Rotary Guided recusa-o, com uma mensagem que o refere pelo nome. A primeira linha do grupo Selection do separador Geometry indica isto, e a sugestão apresentada ao passar o rato sobre ela dá a regra completa.

As cadeias que partilham uma extremidade unem-se numa única guia, e o separador Geometry atribui-lhes os nomes **Guide 1**, **Guide 2** e assim por diante: Ctrl+click (Cmd+click no macOS) adiciona o troço seguinte de uma junta. Uma face ou um ponto é recusado. Uma junta tangente de um modelo STEP (onde um arredondamento encontra uma parede) só pode ser selecionada quando o modelo tem a sua tabela de faces B-rep. Se a junta não ficar realçada, importe novamente o modelo.

**As guias conduzem; não delimitam.** Ao contrário do Rotary Flow, as guias não marcam as arestas da área. Os passes cobrem a peça inteira, a toda a volta e de uma extremidade à outra ao longo do eixo. Entre duas guias, a torção de cada passe faz a transição de uma guia para a seguinte. Para maquinar apenas parte do comprimento, indique uma **Axial window**.

- Cada passe segue num único sentido ao longo do eixo e corta em fresamento concordante (ou em fresamento tangencial discordante) da mesma forma. Entre passes, a ferramenta sobe até ao raio de retirada (ou ao raio de distância de segurança) e regressa ao lado inicial.
- Onde o sentido da torção se inverte, os passes acompanham-no e o eixo A inverte o sentido nesse ponto; as notas indicam em que estação.
- Uma guia que volta para trás ao longo do eixo (um contorno fechado de extremidade, por exemplo) é recusada, com uma mensagem que a refere pelo nome: um passe não consegue segui-la de uma ponta à outra. Uma guia mais curta do que um diâmetro da esfera ao longo do eixo (o rebordo de uma extremidade reta não abrange nenhum comprimento ao longo dele) também é recusada. As duas recusas indicam o que selecionar em alternativa.

**Rotation axis.** Como no Rotary Flow: o eixo indicado na própria operação; caso contrário, o eixo rotativo da máquina que passa pela deslocação do zero peça; caso contrário, o eixo ajustado ao modelo. Um **Lateral shift** exige um eixo indicado.

**Keep the cut off the tool's tip.** A mesma linha que no [Rotary Flow](#rotary-flow), com **Tilt the tool** mantido desativado: este tipo, de eixo rotativo, ainda não tem inclinação da ferramenta, e um ângulo de antecipação ou uma inclinação lateral declarados por um projeto são recusados na geração (a escolha apresenta então Tilt, com as respetivas linhas abertas para que possam ser definidas como 0). **Shift the tool** abre **Lateral shift**.

**Do not touch.** No separador Geometry, em **Boundary**, escolha **Pick protected**, selecione as faces ou cadeias de arestas das quais a ferramenta tem de se manter afastada (uma face acabada, uma face de referência, a extremidade fixada), escolha **Done**, defina **Clearance** e prima **Apply**. Um passe que levasse a esfera, os canelados ou o encabadouro a ficar mais perto de um item protegido do que a distância de segurança para antes dele, sobe até ao raio de retirada e recomeça depois dele. As notas indicam cada item protegido e quantos troços pararam nele. A ligação por cima do item também é verificada: se o raio de retirada for tão baixo que a subida, a deslocação transversal ou o mergulho se aproxime mais do que a distância de segurança, a operação é recusada com "raise the retract" (aumente a retirada); aumente **Retract** (e **Clearance**) ou reduza a distância de segurança. Em seguida, cada movimento é verificado em relação aos itens protegidos com a ferramenta inteira, incluindo o porta-ferramentas; um movimento que ainda esteja demasiado perto é recusado, com uma mensagem que o refere pelo nome, e não pode ser pós-processado. O eixo de rotação e as guias continuam a ler o modelo inteiro. Com um **Stock to leave**, a ferramenta mantém-se afastada de um item protegido na distância de segurança mais o sobre-metal a deixar, como nos outros tipos. O Rotary Parallel funciona da mesma forma.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Raio da distância de segurança | 25 acima do topo do material em bruto, lido como um raio do centro da esfera em torno do eixo; é apresentado como um [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Raio de retirada | desligado: as ligações são feitas no raio da distância de segurança |
| Passes | Eixo de rotação | segue a máquina |
| Passes | Manter o corte afastado da ponta da ferramenta | Off; Shift the tool abre **Lateral shift** (0). Tilt the tool não pode ser escolhido: este tipo ainda não tem inclinação da ferramenta |
| Passes | Sobremetal a deixar | 0: a esfera acompanha a peça (como no [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Passes | Profundidade de corte (radial) | Um passe: toda a profundidade num único nível (consulte [Profundidade de corte no Rotary Guided](#stepdown-on-rotary-guided)) |
| Passes | Máximo de passes | Sem limite; apresentado depois de definida uma profundidade de corte |
| Passes | Passo lateral | Auto: pela lei da altura de crista; um valor indicado é a maior distância entre os centros da esfera de passes vizinhos, em cada estação (os passes têm um espaçamento desigual) |
| Passes | Altura de crista | 0.05: a altura de crista admitida entre passes |
| Passes | Axial window | desativado: a peça inteira ao longo do eixo; de e até em mm ao longo do eixo a partir da origem da deslocação do zero peça |
| Entrada no contorno / saída do contorno | Entrada/saída tangencial | desligado: o mergulho radial em cada passe e a saída radial do mesmo; ligado, um raio em mm (2 quando ativado) |
| Avanços | Avanço / Avanço de afundamento / Fresagem a puxar | 1200 / 300 / ativado |

**A ferramenta.** Uma ferramenta do tipo fresa esférica, uma fresa de topo plana ou uma fresa toroidal. A fresa de topo plana e a fresa toroidal seguem os passes da esfera, com cada ponto deslocado para fora ao longo da respetiva radial até que a fresa real (a sua face plana, a sua aresta periférica ou o seu canto) assente na peça. Cada movimento entre dois desses pontos é verificado com a fresa real e é cortado em troços mais curtos onde for necessário. Onde um passe atravessa uma zona plana com o eixo rotativo parado, os troços que estão numa mesma linha voltam a ser unidos, pelo que o passe continua a ser um único movimento longo. Uma fresa toroidal cujo comprimento da ranhura é menor do que o seu raio de canto é recusada com indicação do nome: a verificação não consegue ler o canto de uma ferramenta assim num passe que roda.

> Um programa com uma fresa de topo plana ou uma fresa toroidal **ainda não pode ser pós-processado**. A verificação encontra uma invasão da peça pela fresa real, mas não mede o material que a fresa deixa por cortar; por isso, o pós-processamento é recusado. Utilize como ferramenta uma fresa esférica numa peça em que pretenda fazer o corte.

Com uma fresa de topo plana ou uma ferramenta toroidal, a operação recusa, indicando o nome do item na mensagem:

- um deslocamento lateral;
- um sobremetal a deixar;
- uma profundidade de corte ou um máximo de passes;
- a entrada/saída tangencial;
- itens **Do not touch**;
- matéria-prima que se prolonga para além de uma extremidade do modelo, a menos que a janela axial pare a pelo menos o diâmetro da ferramenta mais a tolerância antes dessa extremidade;
- um ângulo de antecipação (lead) ou de inclinação lateral (recusado para qualquer ferramenta neste tipo).

A ferramenta fica sobre a radial que parte do eixo. O ângulo de antecipação (lead) e a inclinação lateral ainda não estão disponíveis neste tipo; um projeto que os indique é recusado, com uma mensagem que indica o nome deles, e o separador Passes mostra então os dois ângulos para que possa defini-los como 0.

**Tangential lead.** Com a entrada/saída ativada, a ferramenta deixa de mergulhar a direito sobre o início de cada passe, ou de subir a direito a partir do fim dele, onde essas marcas ficariam na superfície acabada. Entra por um semicírculo com o raio indicado, que encontra o passe de forma tangencial, com a ferramenta já a mover-se ao longo dele, e sai pelo semicírculo espelhado. O círculo está no plano definido pelo passe e pela radial que parte do eixo, pelo que se afasta da peça como o mergulho, e a ferramenta mantém a sua orientação ao longo dele: o eixo rotativo não roda durante a entrada ou a saída. A entrada/saída é utilizada sempre que a ferramenta se levanta: na entrada do primeiro passe, entre os passes, onde um espaço vazio divide um passe e na saída do último passe. Cada entrada e saída é verificada antes de ser escrita: tem de permanecer abaixo do raio de retirada (ou do raio de distância de segurança), e nenhuma parte da ferramenta - a esfera, o canelado, o encabadouro e o porta-ferramenta, cada um com o seu próprio diâmetro e a sua própria extremidade plana, aumentados em todos os lados pelo sobremetal, se existir (a extremidade plana também) - pode tocar na peça em nenhum ponto ao longo do mergulho ou da subida, do semicírculo ou da rotação de uma ferramenta inclinada no ar, fora do material. As entradas e saídas são verificadas em relação ao modelo, não em relação à matéria-prima: uma entrada num vão que ainda tem matéria-prima atravessa-a em avanço, como o mergulho faria. Uma entrada ou saída que falhe é omitida: esse passe mantém o seu mergulho ou a sua subida, e as notas identificam o passe e o motivo. A última nota indica o número de entradas e saídas escritas. Um raio que não seja superior a 0 é recusado, com uma mensagem que indica o nome dele.

<a id="stepdown-on-rotary-guided"></a>

### Profundidade de corte no Rotary Guided

**Stepdown (radial)** no separador Passes (mm, vazio por predefinição) desbasta a peça por níveis com os mesmos passes guiados que fazem o acabamento dela. Os níveis seguem a lei de [Profundidade de corte no Rotary Flow](#stepdown-on-rotary-flow):

- O primeiro nível mantém os passes fora de um cilindro situado uma profundidade de corte para dentro do raio exterior da matéria-prima da preparação; cada nível seguinte mantém-nos fora de um cilindro situado mais uma profundidade de corte para dentro. O último nível é o próprio passe de acabamento, com o **Stock to leave** da própria operação (ou sobre a peça, quando esse valor é 0). Assim, nenhum nível faz um corte superior a uma profundidade de corte abaixo do nível acima dele, medida radialmente.
- **O corte em vazio é omitido.** Um troço de um passe que esteja fora da matéria-prima, ou no qual o nível acima já tenha feito o corte, não é percorrido em avanço. Cada passe é maquinado nos troços em que há corte de material. Entre dois troços, a ferramenta faz a retirada ao longo da radial até ao cilindro de ligação, indexa e mergulha ao longo da radial seguinte, como entre dois passes. Um nível sem nenhum corte é eliminado, e as notas indicam-no. Esta versão considera como matéria-prima o cilindro em torno da matéria-prima da preparação, e não a matéria-prima que operações anteriores removeram.
- Cada nível é verificado em relação à peça acrescida do sobremetal, e o programa inteiro é novamente verificado com a esfera real em relação à peça. O Verify remove a matéria-prima movimento a movimento, pelo que o encabadouro e o porta-ferramenta de cada nível são verificados em relação à matéria-prima que os níveis anteriores deixaram.
- **Do not touch** funciona em todos os níveis como no passe de acabamento: cada nível para antes de um item protegido e continua depois dele, e cada ligação e cada junção entre níveis é verificada em relação aos itens. Um nível no qual os itens protegidos não deixam nenhum corte por fazer é eliminado, e as notas indicam-no.
- Os cilindros de ligação e de distância de segurança são elevados, quando necessário, para que a fresa esférica passe livre da matéria-prima. As Notes indicam quando isso acontece.
- **Max passes** limita o número de níveis. Uma matéria-prima que precise de mais níveis é recusada, nunca é cortada em menos níveis. Só pode ser definido em conjunto com uma profundidade de corte: repor a profundidade de corte num único passe apaga este valor.
- As Notes indicam a profundidade de corte, os níveis e os respetivos cilindros, e qualquer nível eliminado.
- Se ficar vazio, é gerado o mesmo programa que antes, e o ficheiro de projeto não escreve as chaves. Através de MCP, defina `stepdown` e `max_passes` em `params` de `add_operation` ou `edit_operation`.
- A profundidade de corte exige a matéria-prima da preparação e uma fresa esférica com corte ao centro: a entrada em cada troço faz-se por um mergulho ao longo do raio, na matéria-prima que o nível acima deixou. Um **Lateral shift** funciona com profundidade de corte; o ângulo de antecipação e a inclinação lateral continuam a ser recusados neste tipo, com ou sem ela.
- Uma profundidade de corte com o **Tangential lead** ativado é recusada, e a mensagem indica o nome do item. Uma entrada ou saída tangencial é verificada em relação à peça, não em relação à matéria-prima que os níveis acima deixaram, e o seu arco passa para além do início do troço: para além da extremidade da peça, há aí matéria-prima em que nenhum nível fez corte. Desative a entrada/saída tangencial nos níveis de desbaste; o passe de acabamento sem profundidade de corte pode mantê-la. Uma profundidade de corte que não seja superior a 0, um Max passes inferior a 1 ou um Max passes sem profundidade de corte é recusado quando o aplica ou quando abre o ficheiro.

**Recusas comuns:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Numa máquina com curso rotativo limitado, um passe que rode para além do curso é recusado, e o pós-processamento é bloqueado com uma mensagem que indica o nome do passe.

## Desbaste em eixos múltiplos

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vista de níveis de desbaste com eixos da ferramenta que se inclinam perto das paredes.](../../../operation-paths.svg#MultiAxisRough)

**Para:** o desbaste nível a nível do Bolsão 3D, movimento a movimento, com o fuso orientado em inclinação onde uma parede ou um canto o exige, e na vertical onde um fundo não o pede. Escolha esta operação em vez do Bolsão 3D quando o encabadouro ou o porta-ferramenta alcançaria uma parede profunda numa posição vertical.

**Seleções:** nenhuma; o desbaste é feito em torno de todo o modelo. Tal como um [Bolsão 3D](@/guide/operations/operations-3d.md#3d-pocket) do modelo inteiro, a operação remove material até ao contorno da matéria-prima, incluindo a matéria-prima afastada da silhueta, e prolonga-se através das bocas abertas de entalhes sem deixar uma crista com o raio da ferramenta. As outras peças continuam protegidas pelas mesmas verificações.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Profundidade de corte | 5 |
| Passes | Largura de corte / Sobremetal | 3 / 0 |
| Passes | Estratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Tolerância | 0.05 (o limite de erro da verificação) |
| Entrada no contorno / saída do contorno | Entrada | Mergulho |

As suas recusas são as do Bolsão 3D, mais as verificações de posição descritas acima.

<a id="multi-axis-deburr"></a>

## Rebarbação em eixos múltiplos

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Vista em corte de uma ferramenta de chanfro inclinada sobre uma quebra de aresta, com um flanco no plano do chanfro.](../../../operation-paths.svg#MultiAxisDeburr)

**Para:** a quebra de aresta da [Rebarbação](@/guide/operations/operations-3d.md#deburr) com o eixo da ferramenta inclinado sobre cada quebra. Um flanco do cone assenta no plano do chanfro, pelo que as arestas que um cone vertical não consegue alcançar recebem a mesma quebra.

**Seleções:** nenhuma; tal como a Rebarbação, a operação encontra as arestas expostas do modelo, com os mesmos filtros de arestas e o mesmo tamanho de quebra. A matéria-prima tem de ser o próprio modelo de origem. A preparação pode conter outras peças. Cada movimento é verificado em relação a elas na sua própria inclinação, e também enquanto a inclinação muda. A ferramenta não contorna outra peça: uma trajetória que entre numa delas é gerada na mesma, mas a verificação assinala-a e o pós-processador recusa-a. A mesma verificação é executada novamente no pós-processamento, pelo que uma peça que adicione ou mova depois também é detetada.

Um circuito fechado de arestas cujos cantos viram para o lado da ferramenta, como a boca de uma janela ou o rebordo de um bolsão, recebe o corte em toda a volta, de uma só vez. Em cada canto, a ferramenta vira no ponto onde as linhas de ponta das duas arestas se encontram (a meia-esquadria), e não no vértice, para que o canto e as duas extremidades de cada aresta reta recebam a quebra.

**Ferramenta:** uma fresa de chanfrar. Outro tipo de ferramenta é recusado ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (a Rebarbação em eixos múltiplos assenta um flanco do cone na quebra e precisa de uma fresa de chanfrar).

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Largura da quebra | 0.5 |
| Geometria | Ângulo mínimo de aresta | 40 |
| Geometria | Arestas inacessíveis | Skip with note (ou Refuse) |
| Passes | Modo de eixo | Inclinação em 5 eixos (ou rotativo de 4 eixos, A em torno de X) |
| Passes | Ângulo de antecipação / de atraso / inclinação máxima | 0 / 0 / 30 |
| Passes | Proteção do encabadouro e do porta-ferramenta | Sempre ativada |

O limite de inclinação, o ângulo de antecipação e o ângulo de atraso estão limitados, cada um, a 0 a 85 graus, e 0 é permitido. Um valor fora do intervalo é recusado com uma mensagem que indica o nome do campo, o intervalo e o valor, por exemplo "max_tilt_deg must be from 0 to 85 degrees (got 86)". Um desvio angular, a diferença entre os ângulos de antecipação e de atraso, acima do limite de inclinação é recusado com os três valores. O `list_operation_types` do MCP indica o intervalo dos três campos.

**Alcance.** Aqui, a inclinação máxima é medida a partir da pose natural da aresta, e o ângulo de antecipação menos o de atraso tem de ficar dentro dela. Uma aresta sem nenhuma pose livre dentro da inclinação máxima está fora de alcance: **Skip with note** deixa-a por maquinar e quebra as outras, **Refuse** interrompe a operação. O cone, o encabadouro e o porta-ferramenta são verificados em relação à peça em cada pose. Quando há arestas expostas, mas nenhuma pose alcança qualquer uma delas, a operação é recusada com "no pose reaches the picked edges" (ou as arestas expostas dentro da janela programada). A mensagem indica a inclinação máxima, o número de segmentos fora dela e o número de segmentos bloqueados pelo encabadouro, pelo porta-ferramenta ou pelo cone, cada número com o seu primeiro local. Aumente **Max tilt**, use Axis5, utilize uma ferramenta que alcance mais longe a partir do porta-ferramenta ou quebre essas arestas noutra preparação.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
