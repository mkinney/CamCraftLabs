+++
title = "Operações de eixos múltiplos"
description = "Uma seção para cada tipo de eixos múltiplos: para que serve, suas principais configurações e valores padrão, o que ele seleciona, as verificações de alcance e de colisão e as recusas que você tem mais chance de encontrar."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência dos tipos do grupo **Multi-axis** na faixa de opções de [operações](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough e Multi-Axis Deburr. Sobre as abas em si e o que um clique seleciona, consulte essa página; sobre o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas em um documento em polegadas), os avanços em mm/min (in/min) e os ângulos em graus. Os padrões abaixo são aqueles com que uma operação recém-criada começa: avanço 1200, avanço de mergulho 300, fresamento concordante ativado, distância de segurança 25 acima do topo da matéria-prima, topo no topo do modelo, fundo no fundo do modelo, profundidade de corte 5, passo lateral 3 e tolerância 0.05. Uma operação que mudou de tipo mantém os números que já tinha; a mudança de tipo a partir de uma operação indexada (3+2) descarta a inclinação dela.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## O que todos os tipos de eixos múltiplos têm em comum

**A ferramenta.** Os tipos de acabamento e de desbaste abaixo usam uma fresa esférica. O Rotary Parallel, o Rotary Flow e o Rotary Guided também aceitam uma fresa de topo reta ou uma fresa toroidal, mas um programa com uma dessas fresas ainda não pode ser pós-processado (consulte [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) e [Rotary Guided](#rotary-guided)). Já o Multi-Axis Deburr usa uma fresa de chanfrar. Uma ferramenta errada é recusada, e a mensagem a identifica pelo nome.

**A pose: antecipação, inclinação lateral e inclinação máxima.** Cada tipo tem os mesmos três ângulos na sua aba Passes. Os padrões são 0 / 0 / 90, exceto no Multi-Axis Deburr, cuja inclinação máxima começa em 30 graus:

| Configuração | O que faz |
|---|---|
| Ângulo de antecipação da ferramenta | com sinal, ao longo do avanço: uma antecipação positiva inclina a ferramenta para a frente, no sentido do avanço, afastando-a da normal da superfície (da radial, nos tipos rotativos). Uma antecipação negativa a inclina para trás, arrastando-se atrás do corte: é o que os operadores de máquina chamam de atraso |
| Ângulo de inclinação lateral | transversal ao avanço: um valor positivo inclina a extremidade do fuso para a direita da direção de avanço, vista a partir do fuso; um valor negativo a inclina para a esquerda |
| Inclinação máxima | o cone dentro do qual o fuso pode se afastar da normal; onde a superfície exige mais, a inclinação fica limitada à borda do cone |

O arquivo de projeto e o MCP mantêm o nome armazenado `lag_deg` para a inclinação lateral, de modo que projetos e scripts mais antigos conservam seus valores. O Multi-Axis Deburr é diferente: a antecipação e o **Tool lag angle** dele inclinam ambos ao longo do deslocamento, e o percurso da ferramenta se inclina pela antecipação menos o atraso ([Multi-Axis Deburr](#multi-axis-deburr)).

O centro da esfera não se move quando a ferramenta se inclina: a pose decide para onde o fuso aponta, não onde o corte acontece. Os tipos com ferramenta esférica verificam seus cortes contra o modelo como uma esfera varrida, dentro da tolerância do tipo. O Multi-Axis Deburr, em vez disso, verifica o cone, o encabadouro e o porta-ferramenta.

**Notas do plano base.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf e Multi-Axis Rough primeiro planejam os pontos de corte e depois posicionam a ferramenta sobre eles. A trajetória com pose mantém as notas desse plano, primeiro e em ordem, de modo que uma nota como uma amostra recusada ou um flanco íngreme que ficou sem corte aparece na linha de status e na operação, e não se perde quando a pose da ferramenta é definida.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour e Multi-Axis Rough; desativado por padrão). Onde o encabadouro da ferramenta posicionada tocaria a peça, o fuso se inclina para o ângulo livre mais próximo dentro do cone de inclinação máxima; as posições nunca se movem. Onde nenhum ângulo do cone fica livre, a geração para: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off". Com a opção desativada, um encabadouro que toca a peça ainda é detectado pela verificação na barreira do pós-processamento.

**As mudanças de pose acontecem fora do material.** Uma mudança de pose de mais de 30 graus entre movimentos abaixo do plano da distância de segurança é recusada ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut"); em vez disso, as ligações fazem a retirada, giram e mergulham.

**A máquina precisa alcançar a pose.** Um movimento inclinado precisa de uma máquina com eixos rotativos inclináveis. A verificação de máquina recusa cada movimento que a máquina montada não consegue executar, indicando o nome: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ...". Uma máquina cujo único eixo rotativo gira em torno de X (uma mesa de 4º eixo) é avaliada por esse único eixo: "<machine>'s only rotary, A about X, cannot reach that pose". A máquina integrada **Tilt-head 5-axis** consegue executar as poses; o VMC simples não consegue, portanto pós-processe trabalhos de eixos múltiplos com uma máquina que declare seus eixos rotativos.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vista de passes em nível constante com o eixo da ferramenta inclinado.](../../../operation-paths.svg#Contour5D)

**Para:** acabamento de paredes íngremes com anéis de nível constante, com a ferramenta inclinada para longe da parede. Prefira-a ao nível constante do 3D Finish quando o porta-ferramenta ou o encabadouro roçaria uma parede profunda em uma pose vertical.

**Seleções:** nenhuma; ela contorna o modelo inteiro com anéis.

Ela percorre apenas o exterior do modelo. Onde sua faixa de Z encontra uma parede interna aberta por cima (uma janela passante, um furo ou um bolsão), ela deixaria essa parede sem cortar, por isso recusa o nível com uma mensagem que o identifica, com o Z e o X Y da abertura: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Mova a faixa (Top Z e Bottom Z) para fora da abertura ou usine a parede interna com um 2D Contour ou um 2D Pocket. Uma abertura em que a ferramenta não consegue entrar por cima (um bolsão aberto somente por baixo) não é recusada.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | O topo é o plano do primeiro anel; o fundo, o do último nível |
| Alturas | Salto abaixo da distância de segurança (Z de retirada) | desativado |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Altura de crista | 0.05: os níveis descem 2 x sqrt(raio da ferramenta x altura de crista) |
| Avanços | Avanço / Avanço de mergulho / Fresagem concordante | 1200 / 300 / ativado |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vista de passes paralelos na superfície com o eixo da ferramenta inclinado.](../../../operation-paths.svg#Parallel5D)

**Para:** acabamento em raster de áreas abertas, de inclinação suave a moderada, com a ferramenta inclinada. Prefira-a à estratégia paralela do 3D Finish quando um ângulo de antecipação mantém a esfera fora do seu centro morto em áreas quase planas.

**Seleções:** nenhuma; ela cobre o modelo inteiro.

| Aba | Configuração | Padrão |
|---|---|---|
| Passes | Passo lateral | Auto: a partir da altura de crista e da ferramenta, pela lei da crista, multiplicado pelo cosseno do declive |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Altura de crista | 0.05 |
| Avanços | Avanço / Avanço de mergulho / Fresagem concordante | 1200 / 300 / ativado |

Um passo lateral declarado é o espaçamento em terreno plano; em um declive, ele acompanha o cosseno do terreno.

O 5-Axis Parallel aceita um ponto inicial e um ponto de saída. O corte começa no canto do raster mais próximo do ponto inicial. O último passe termina no canto mais próximo do ponto de saída. Uma seleção que não tem nenhum canto próximo é recusada com uma mensagem que a identifica.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vista de passes em superfície curva que acompanham a direção da superfície.](../../../operation-paths.svg#Flow5D)

**Para:** as linhas do 5-Axis Parallel, mas seguindo a direção de menor curvatura da própria superfície em vez de um raster reto. Escolha-a em áreas concordadas e amplas em que linhas retas cruzam o fluxo; áreas planas são cortadas em passes retos. Os ajustes e padrões são os do 5-Axis Parallel; a direção é lida do modelo, não definida.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vista de uma ferramenta inclinada seguindo uma cadeia espacial selecionada.](../../../operation-paths.svg#MultiAxisContour)

**Para:** percorrer com a esfera as arestas selecionadas do modelo, onde quer que estejam, com a ferramenta inclinada: um chanfro ou um traçado ao longo de uma aresta 3D. Prefira-a ao 2D Trace quando a aresta não está em um único plano.

**Seleções:** uma ou mais cadeias de arestas na aba Geometry. Uma operação nova não corta nada até que as cadeias sejam selecionadas: "multi-axis contour needs at least one picked edge chain of two distinct points" (o contorno de eixos múltiplos precisa de ao menos uma cadeia de arestas selecionada com dois pontos distintos).

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | a janela de usinagem; uma cadeia fora dela é recusada, nunca aparada |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Tolerância | 0.05 (apenas a margem da verificação; não gera nada) |
| Avanços | Avanço / Avanço de mergulho / Fresagem concordante | 1200 / 300 / ativado |

**Recusas comuns:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (o contorno de eixos múltiplos precisa de uma ferramenta do tipo fresa esférica); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (amplie o topo/fundo do Z da peça ou selecione novamente); "multi-axis contour found no model to ride" (o contorno de eixos múltiplos não encontrou modelo para percorrer).

## Swarf

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vista de passes ao longo de um flanco regrado com a ferramenta inclinada.](../../../operation-paths.svg#Swarf)

**Para:** acabamento de flancos regrados (superfícies retas em uma direção, como uma parede com ângulo de saída) com passes ao longo da geratriz. Escolha-a em paredes regradas; áreas de dupla curvatura são trabalho para o 5-Axis Parallel.

**Seleções:** nenhuma; a geratriz é lida do modelo.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | O topo é o plano da primeira linha; o fundo, o da última |
| Passes | Passo lateral | Auto: pela lei da crista, transversalmente à geratriz |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Altura de crista | 0.05 |
| Avanços | Avanço / Avanço de mergulho / Fresagem concordante | 1200 / 300 / ativado |

![Exemplo inseguro de swarf de cinco eixos no CamCraft com trajetórias de colisão em vermelho ao longo de uma pá cilíndrica](../../../images/guide/op-multiaxis-swarf.png)

**Exemplo inseguro — não pós-processe nem usine.** Em `examples/guide-multiaxis.camproj`, `Swarf1` tem **1197 avisos de batida do encabadouro** (o encabadouro ou o porta-ferramenta invade o material), **19 avisos de batida na varredura** (o conjunto da ferramenta invade o material durante uma mudança de pose), **9 avisos de avanço rápido na matéria-prima** (movimentos em avanço rápido entram no material restante) e **6 avisos de avanço rápido na peça** (a ferramenta atinge a peça em um movimento em avanço rápido). As trajetórias vermelhas mostram esse estado inseguro; esta não é uma receita de swarf verificada. O pós-processamento recusa o projeto e nomeia essas colisões. Essa recusa está correta. Antes de usar esta preparação, remova em desbaste a matéria-prima que interfere e selecione um conjunto de ferramenta com alcance suficiente para não tocar a peça. Corrija o ângulo de antecipação ou a inclinação lateral, ou divida e reoriente os passes onde o conjunto não consegue passar sem tocar o flanco. Ajuste as alturas da distância de segurança e de retirada para que os movimentos em avanço rápido e as mudanças de pose aconteçam livres da matéria-prima restante, da peça e dos dispositivos de fixação da peça. Gere novamente a trajetória da ferramenta e verifique que a operação corrigida não tem avisos de batida do encabadouro, de avanço rápido na matéria-prima, de batida na varredura nem de invasão antes de pós-processar ou usinar. Um programa com pose relatado como "not judged" (não avaliado) pela simulação de matéria-prima não é uma aprovação de segurança; consulte [Verificações](@/guide/multi-axis/checks.md).

**Recusas comuns:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (o swarf não encontrou geratriz para seguir: esta superfície se curva quase igualmente em todas as direções; áreas de dupla curvatura são trabalho para a operação paralela de cinco eixos ou Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (a geratriz deste modelo segue Z, com paredes verticais: seus flancos cabem aos anéis de nível constante, trabalho para a operação de contorno de cinco eixos); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (a geratriz gira ao longo da região e nenhuma direção única de passe reto a acompanha; divida as faces regradas ou faça o acabamento com a operação paralela de cinco eixos); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (a malha é grosseira demais para que a geratriz seja vista em qualquer lugar: refine-a ou faça o acabamento com a operação paralela de cinco eixos).

Cada subida de saída sob uma ferramenta deitada é comprovada com uma distância exata da ferramenta varrida. Um avanço rápido de retirada que não possa subir verticalmente sai primeiro ao longo da normal de contato.

## Swarf avançado

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vista de passes grossos e finos sucessivos ao longo de um flanco regrado.](../../../operation-paths.svg#AdvancedSwarf)

**Para:** Swarf executado do grosso ao fino. Cada passe de desbaste relaxa em quatro vezes a altura de crista (Cusp height) e dobra o espaçamento; o último passe faz o corte até a altura de crista declarada. Escolha-o em vez do Swarf quando um único passe removeria material demais de uma só vez.

Os mesmos ajustes do Swarf, mais **Pass count** na aba Passes: 2 em uma operação nova, de 1 a 4 (o painel limita o valor a essa faixa). As mesmas recusas do Swarf.

## Contorno rotativo

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vista de passes em anel em torno do eixo de rotação ajustado.](../../../operation-paths.svg#RotaryContour)

**Para:** acabamento de uma peça torneada em anéis em torno do seu eixo, com a orientação da ferramenta medida a partir da direção radial. O eixo segue o **Rotation axis** da operação; na falta dele, a máquina montada; na falta desta, um ajuste ao modelo. Escolha-o para uma peça apoiada em pé sobre o seu eixo; uma barra deitada é trabalho para o Paralelo rotativo. Os ícones do Contorno rotativo e do Paralelo rotativo na barra de ferramentas mostram essa diferença: um eixo da peça Z na vertical e um eixo da peça X na horizontal.

**Seleções:** nenhuma.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | mapeadas em estações ao longo do eixo ajustado: Top onde o percurso começa, Bottom onde ele termina |
| Alturas | Raio da distância de segurança | desativado; enquanto está ativado, o raio define os avanços rápidos e as ligações, e Clearance Z (distância de segurança) mantém uma nota. Mantenha Clearance Z acima da peça: um valor abaixo dela pode alterar o programa. Top Z e Bottom Z permanecem: são estações ao longo do eixo |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90, a partir da direção radial |
| Passes | Altura de crista | 0.05: as estações descem conforme a lei da altura de crista |
| Entrada no contorno / saída do contorno | Lead in/out / Lead arc radius | None: um mergulho radial na entrada e um levantamento radial na saída (Tangential preenche um raio inicial de 2 mm) |
| Avanços | Avanço / Avanço de mergulho / Fresagem concordante | 1200 / 300 / ativado |

**Lead in / Lead out.** Com **Lead in/out** definido como **Tangential**, cada passe (cada anel no Rotary Contour) em que se entra por um mergulho radial avança sobre a peça ao longo de um semicírculo com o **Lead arc radius**, tangente ao passe no início dele. Cada passe do qual se sai por um levantamento radial deixa a peça ao longo do semicírculo espelhado. O círculo fica no plano formado pelo passe e pela direção radial, de modo que o mergulho termina a uma distância de dois raios da peça. A ferramenta mantém uma única orientação durante a entrada ou saída do contorno, portanto o eixo rotativo não gira. Cada entrada ou saída do contorno é verificada contra a peça com a mesma verificação da distância de segurança da esfera usada nos passes, e deve ficar abaixo do raio de retirada. Com um **Stock to leave** no Rotary Parallel, a verificação considera a esfera, a haste e o porta-ferramenta aumentados desse valor, de modo que a entrada ou saída do contorno também preserva o sobremetal. Com itens **Do not touch** no Rotary Parallel, cada entrada ou saída do contorno também deve respeitar a distância de segurança deles. Com uma ferramenta sem corte no centro, uma entrada ou saída do contorno que mergulharia na matéria-prima não é gerada. Uma entrada ou saída do contorno reprovada em uma verificação é omitida: esse passe mantém o seu mergulho ou levantamento, e uma nota informa o passe e o motivo. As notas também informam quantas entradas e saídas do contorno foram geradas. Uma ligação que não é radial não recebe entrada nem saída do contorno, por exemplo, as ligações axiais de uma peça em pé sem alturas radiais. Um raio que não é um número maior que 0 é recusado, e a mensagem o identifica pelo nome. No Rotary Parallel, uma entrada ou saída do contorno Tangential também é recusada, com uma mensagem que a identifica pelo nome, com uma fresa de topo reta ou uma fresa toroidal ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none" (a entrada ou saída do passe ainda não está comprovada para uma fresa de topo reta ou toroidal: defina-a como none)), e em conjunto com um **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (o arco de uma entrada ou saída tangencial é comprovado contra a peça, não contra a matéria-prima deixada pelos níveis da profundidade de corte: desative a entrada ou saída tangencial ou deixe a profundidade de corte vazia)): desative a entrada e saída do contorno nos níveis de desbaste ou deixe a profundidade de corte vazia. **None** é o programa sem entradas e saídas do contorno, inalterado.

**Resolved rotation axis.** Na aba **Passes**, o Contorno rotativo, o Paralelo rotativo, o Deslocamento rotativo, o Fluxo rotativo e o Guiado rotativo mostram **Resolved rotation axis** com a sua origem (**Stated by operation**, **Stated by machine** ou **Fitted from model**), o **Axis point (setup frame)** (ponto do eixo no referencial da preparação) e o **Axis direction**. As linhas leem o rascunho atual e usam o mesmo resolvedor da geração. Elas mostram **Unavailable** quando o resolvedor não consegue fornecer uma reta.

**Recusas comuns:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (as normais do modelo não têm um eixo de rotação em comum - uma peça torneada é trabalho rotativo; faça o acabamento de uma forma livre com os tipos de cinco eixos); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (todos os eixos se ajustam igualmente a este modelo - ele se curva do mesmo modo em toda a volta; uma região abaulada é trabalho para o Contorno ou o Paralelo de cinco eixos); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (o eixo da peça está deitado sobre a mesa da máquina - uma barra deitada recebe acabamento com passes ao longo dela: Paralelo rotativo).

**Uma peça que não é um sólido de revolução.** Em uma reta rotativa declarada (o eixo da própria operação ou o da máquina), o Contorno rotativo faz o acabamento com anéis de uma peça oval, lobada ou com faces planas. Em cada estação axial, a esfera percorre uma volta em torno da peça, baixada sobre ela na direção radial, e a verificação da esfera varrida comprova cada movimento. Um anel para onde a esfera radial não consegue fazer o acabamento: uma face no equador da esfera, uma região mais fina que a esfera, ou o encabadouro ou o porta-ferramenta declarados a menos de 0.5 mm da peça. Uma nota informa cada tipo de parada, com as suas estações axiais e o material restante deixado ali. A verificação não informa um passe ausente; portanto, faça o acabamento desse material restante com outra operação. Em uma peça assim, o ângulo de antecipação, a inclinação lateral, uma faixa radial, as faces selecionadas e os itens Do not touch são recusados, e a mensagem cita cada um pelo nome. Cada anel fechado gira o eixo A uma volta completa no mesmo sentido; assim, as voltas de A se acumulam, anel após anel, e a operação seguinte as desfaz. Isso custa tempo de ciclo: com o eixo A a 360 graus por minuto, cada anel leva pelo menos um minuto. A nota do programa informa as voltas.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cilindros de altura dos tipos rotativos

Uma altura que é um raio em torno do eixo de rotação aparece na vista 3D como um cilindro transparente em torno desse eixo. Ele tem a cor da sua altura (distância de segurança, retirada, topo, fundo), um círculo em cada extremidade, linhas ao longo do comprimento, um preenchimento leve e uma etiqueta com o nome. Ele começa um pouco antes do material bruto e termina um pouco depois dele. Sem material bruto, ele se estende por todo o modelo.

- No Contorno rotativo, no Paralelo rotativo e no Deslocamento rotativo, o cilindro fica onde passa a **ponta da ferramenta**. Uma altura sem raio é um Z e aparece como um plano. Enquanto **Clearance radius** está ativado, os movimentos em avanço rápido usam esse raio, e não o Clearance Z (distância de segurança) que está acima dele na página.
- No Paralelo rotativo com **Stock to leave**, os movimentos em avanço rápido e as ligações ficam mais afastados que o cilindro, na medida do sobremetal. Por exemplo, deixando 0.5 mm, um cilindro de distância de segurança (Clearance) em 16.2 mm tem os seus movimentos em avanço rápido em 16.7 mm.
- No Fluxo rotativo e no Guiado rotativo, o cilindro fica onde passa o **centro da esfera**. A etiqueta com o nome e a legenda de alturas mostram "(ball center)" (centro da esfera).
- No Contorno rotativo e no Paralelo rotativo, as ligações saltam no menor dos dois raios. Se você definir ali Retract (retirada) acima de Clearance (distância de segurança), o cilindro de Retract aparece no raio de Clearance.
- O cilindro acompanha um valor enquanto você o edita. A legenda de alturas apresenta o valor com um "R".
- Um clique atravessa o cilindro até a peça. O cilindro não altera nenhuma trajetória da ferramenta.
- Se a vista não mostra nenhum cilindro, o eixo ou o raio não pode ser lido. Por exemplo, "Stock OD" (diâmetro externo do material bruto) precisa de um material bruto.

<a id="rotary-parallel"></a>

## Paralelo rotativo

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vista de passes ao longo de uma barra em posições rotativas sucessivas.](../../../operation-paths.svg#RotaryParallel)

**Para:** acabamento de uma barra torneada com passes ao longo do seu eixo ajustado, distribuídos em torno da volta. Escolha-o para uma barra deitada sobre a mesa da máquina.

Os mesmos ajustes do Contorno rotativo (incluindo a nota sobre o raio da distância de segurança, **Clearance radius**, na aba Heights), mais **Stepover** (Auto: pela lei da altura de crista, em torno da volta; um valor declarado é o espaçamento em torno da volta). As suas alturas são lidas como raios em torno do eixo da barra. A vista 3D mostra um raio definido como um cilindro transparente (consulte [Cilindros de altura](#height-cylinders-of-the-rotary-kinds)).

**A ferramenta.** Uma fresa esférica, uma fresa de topo reto ou uma fresa toroidal. As duas últimas seguem os passes da esfera, com cada ponto deslocado para fora até que a fresa real se apoie na peça.

> Um programa com uma fresa de topo reto ou uma fresa toroidal **ainda não pode ser pós-processado**. A verificação encontra uma invasão da peça pela fresa real, mas não mede o material restante que a fresa deixa; por isso, o pós-processamento é recusado. Use como ferramenta uma fresa esférica para uma peça em que você queira fazer o corte.

Com essas duas ferramentas, a operação recusa os itens a seguir e cita cada um pelo nome:

- uma peça que não é redonda;
- um sobremetal a deixar;
- itens **Do not touch**;
- um ângulo de antecipação ou de atraso;
- faces selecionadas;
- uma altura radial de topo ou de fundo;
- material bruto que se estende além de uma extremidade do modelo;
- uma ferramenta que não faz corte no centro, quando ela precisaria de uma entrada em rampa.

**Stock to leave** na aba Passes (mm, 0 por padrão) deixa um sobremetal radial na peça, como no Fluxo rotativo (consulte ali [Sobremetal a deixar](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Profundidade de corte no Paralelo rotativo

**Stepdown (radial)** na aba Passes (mm, vazio por padrão) desbasta a barra em níveis com os mesmos passes que fazem o seu acabamento, como no Fluxo rotativo (consulte [Profundidade de corte no Fluxo rotativo](#stepdown-on-rotary-flow) para os níveis, o corte em vazio pulado, os cilindros de ligação e **Max passes**). O que muda:

- Os passes são planejados uma única vez, com o **Stock to leave** da operação. Cada nível mantém esses passes fora do seu próprio cilindro em torno do eixo de rotação; assim, cada nível é a varredura de acabamento, levantada onde a peça fica dentro do cilindro.
- Para pular o corte em vazio, o material bruto é lido como o cilindro em torno do material bruto da preparação, e não posição por posição. Por isso, sobre uma barra escalonada, percorre-se em avanço de trabalho mais corte em vazio que no Fluxo rotativo, nunca menos. Com um ângulo de antecipação ou de atraso, os movimentos de corte que o nível acima já executou são percorridos novamente em avanço de trabalho.
- Cada nível entra na direção radial em cada trecho em que faz corte. Por isso, uma profundidade de corte exige uma fresa esférica com corte no centro: uma ferramenta que precise entrar em rampa é recusada, e a mensagem a cita pelo nome.
- A sequência de níveis lê o seu topo no material bruto da preparação e o seu fundo na peça. Um **Top** ou **Bottom** radial declarado na aba Heights é recusado, e a mensagem o cita pelo nome; a faixa em Z (Top e Bottom de Part Z) continua delimitando os passes ao longo da barra. As faces selecionadas mantêm o corte de cada nível sobre as seleções.
- Os itens **Do not touch** são mantidos livres somente pelo passe único. Uma profundidade de corte com qualquer item é recusada, e a mensagem a cita pelo nome: remova os itens ou deixe a profundidade de corte vazia. Uma peça que não é um sólido de revolução (os passes envolventes) também não aceita profundidade de corte.
- Cada nível é verificado contra a peça com a esfera planejada. Ao lado de uma parede voltada transversalmente ao raio (a lateral de um rasgo de chaveta), um nível que teria de sair recuando para dentro da parede é recusado, com a mensagem citando-o pelo nome, e nunca é cortado.
- Vazio gera o mesmo programa de antes, e o arquivo de projeto não grava as chaves. Pelo MCP, defina `stepdown` e `max_passes` nos `params` de `add_operation` ou `edit_operation`. Uma profundidade de corte que não seja maior que 0, um Max passes menor que 1 ou um Max passes sem profundidade de corte é recusado quando você o aplica ou abre o arquivo.

**Recusas comuns:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (a peça está em pé sobre o seu eixo; os passes ao longo de uma barra em pé são os seus anéis: Rotary Contour); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (Rotary Parallel lê essa altura como um raio em torno do eixo da barra, e o valor não passa do raio da peça: aumente-o); "Rotary Parallel: a stepdown needs the setup's stock ..." (a profundidade de corte precisa da matéria-prima da preparação); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (a profundidade de corte lê o topo no raio da matéria-prima e o fundo na peça); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (a profundidade de corte entra em cada trecho ao longo do raio e precisa de uma fresa esférica com corte no centro); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (são necessários N níveis, mas o máximo de passes é M: aumente o máximo de passes ou a profundidade de corte); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (a profundidade de corte não é verificada contra os itens “Do not touch”: remova-os desta operação ou deixe a profundidade de corte vazia); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (a profundidade de corte faz níveis radiais de corte em uma peça que gira em torno do seu eixo, e esta peça não é de revolução); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita os níveis da profundidade de corte: defina stepdown ou limpe max_passes); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (Rotary Parallel com uma fresa de topo reta: a entrada ou saída do passe, cujos movimentos são adicionados após o assentamento e comprovados para uma fresa esférica, ainda não está comprovada para uma ferramenta de topo reta ou toroidal: defina a entrada ou saída do passe como none) (o mesmo com "a bull-nose tool" (uma ferramenta toroidal)); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (o arco de uma entrada ou saída tangencial é comprovado contra a peça, não contra a matéria-prima deixada pelos níveis da profundidade de corte: desative a entrada ou saída tangencial ou deixe a profundidade de corte vazia).

**Do not touch** em **Geometry > Boundary** protege faces do modelo ou cadeias de arestas, como no 3D Finish (consulte [Rotary Guided](#rotary-guided) para ver como os passes param nelas).

## Rotary Offset

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vista de passes de desbaste que se enrolam ao redor de uma peça torneada.](../../../operation-paths.svg#RotaryOffset)

**Para:** desbaste de uma barra torneada por enrolamento: cada nível retira da superfície externa um avanço de penetração radial, com os passes espaçados ao redor da barra. Escolha-a para desbastar antes de Rotary Contour ou Rotary Parallel.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Z da distância de segurança / Z superior / Z inferior | posições ao longo do eixo ajustado; a sequência de níveis só desbasta entre elas |
| Alturas | Raio da distância de segurança | desligado; enquanto está ligado, a linha Clearance Z fica oculta: Rotary Offset não lê Clearance Z, e o valor dela volta quando o raio é desligado. Top Z permanece: é uma posição ao longo do eixo |
| Alturas | Profundidade de corte (radial) | 5 |
| Passes | Passo lateral | 3, em comprimento de arco planificado ao redor da barra |
| Passes | Sobremetal | 0 |
| Passes | Estratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Tolerância | 0.05 (o limite de erro usado na verificação) |
| Entrada no contorno / saída do contorno | Entrada | Mergulho, descendo pela direção radial (também Rampa, Hélice, Arco) |
| Entrada no contorno / saída do contorno | Fim de nível | Retração reta (também Arco) |

**Entrada e fim de nível.** Com **Entry** definido como **Plunge**, cada nível começa com um mergulho pela direção radial para dentro da matéria-prima. **Ramp** e **Helix** descem em cada nível ao longo do corte ou ao redor de um furo. O ângulo de rampa e o ângulo da hélice são ângulos reais na ponta da ferramenta, no raio de cada nível, e não na superfície planificada, portanto nenhum trecho de uma entrada é mais íngreme que o ângulo definido (no centro da esfera, mais afastado, a inclinação é menor). Uma hélice definida pelo passo mantém essa descida por volta. Uma Ramp sem ângulo próprio faz zigue-zague no ângulo de rampa de nível a nível. Com **Entry** definido como **Plunge**, nada é mapeado: uma ligação de nível Keep down que desce em rampa ao longo de um anel mantém o seu ângulo de rampa de nível a nível conforme medido na superfície planificada. Com **Level end** definido como **Arc**, cada nível termina com um quarto de arco que sobe ao longo do seu último corte, em vez de uma retração reta. O raio dele é o raio do arco, ou o diâmetro da ferramenta quando nenhum raio de arco está definido.

Cada entrada e cada saída do contorno precisam caber na área que o nível já liberou, abaixo do raio da distância de segurança, e sem tocar a peça no programa com as inclinações aplicadas. Onde uma delas não cabe, esse nível mantém o mergulho ou a retração reta. A linha de status identifica o nível pelo raio e informa o motivo, por exemplo "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Se uma entrada ou saída do contorno chegar perto demais da peça no programa com as inclinações aplicadas (a esfera, ou a ferramenta acima dela ao longo da sua orientação, inclinada conforme qualquer inclinação de antecipação (lead) ou lateral: os canais de corte, a haste e o porta-ferramenta em seus próprios diâmetros, ou o pescoço desenhado e o corpo modelado do porta-ferramenta da ferramenta, quando ela os tem), todos os níveis usam o mergulho e a retração reta, e a linha de status informa o motivo. Esse programa é verificado da mesma forma; se ele também falhar, a operação é recusada com os dois motivos. **Level end: Arc** está disponível somente no Rotary Offset. Via MCP, é o parâmetro de operação `links.approach.level_exit_arc` (`true` para o arco). O arquivo de projeto só grava essa chave quando o arco está ligado.

Com **Strategy** definido como **Zigzag**, cada nível faz o acabamento das suas paredes com um anel de fechamento. Isso remove as cristas entre as extremidades das linhas em superfícies planas e em outras paredes perpendiculares às linhas. Um anel que dá a volta completa pula as arestas duplicadas da emenda, portanto não corta a mesma linha de emenda duas vezes. Um limite que não passa pela emenda se fecha normalmente. Inspecione a trajetória gerada; isso não altera as recusas de emenda do Adaptive descritas abaixo.

O enrolamento abre a peça ao longo de uma emenda. Quando nenhum ângulo de emenda passa livre dos recursos da peça, por exemplo em um tambor escalonado de um arquivo STEP com um bolsão enrolado na sua superfície externa, o enrolamento faz o corte da emenda atravessar diretamente uma faixa lisa da superfície externa ou de uma face de extremidade, no meio da faixa mais larga desse tipo, longe de todos os recursos. A peça só é recusada quando um recurso dá a volta completa, de modo que todos os ângulos o encontram.

**Recusas comuns:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (o enrolamento rotativo precisa de um sólido fechado, mas a malha está aberta: há arestas que limitam uma única faceta, ou seja, um furo na superfície); "at every angle the seam could take (a feature all the way round), ..." (em todos os ângulos que a emenda poderia assumir, pois um recurso dá a volta completa); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (um recurso não torneado, como um plano, um rasgo de chaveta ou um furo transversal, cruza a emenda do enrolamento rotativo); "the wrapped work has no radial extent to rough" (a peça enrolada não tem extensão radial para desbastar); "the height window leaves no station of the work to rough" (a faixa de alturas não deixa nenhuma posição da peça para desbastar).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vista de passes de fluxo que fazem a transição entre duas arestas helicoidais selecionadas em um rotor torneado.](../../../operation-paths.svg#RotaryFlow)

**Para:** acabamento de uma faixa helicoidal em uma peça torneada, como o flanco (a face lateral) de um rotor de parafuso ou um canal espiral, em um eixo rotativo contínuo (4 eixos). Os passes fazem a transição de uma aresta guia selecionada para a seguinte, de modo que cada passe segue a hélice. Escolha-a quando anéis (Rotary Contour) ou passes retos (Rotary Parallel) cruzam a faixa em um ângulo ruim.

**Seleções:** uma ou mais cadeias de arestas na aba Geometry: as arestas da faixa. Não há Top Z nem Bottom Z: as cadeias selecionadas delimitam a faixa. As cadeias selecionadas são lidas como um único conjunto ordenado:

- Duas cadeias usinam uma faixa entre elas.
- Três ou mais cadeias usinam uma faixa para cada par adjacente. Uma cadeia de limite compartilhada recebe um único corte, não dois.
- Uma única cadeia helicoidal usina a revolução completa: a sua segunda aresta é a volta seguinte da mesma cadeia.
- Uma cadeia que corre no sentido contrário ao do seu par é percorrida ao inverso, e as notas informam isso. Você não precisa inverter uma seleção.

Rotary Flow recusa um conjunto de guias em que quaisquer duas cadeias guia se encontrem ou se cruzem, não apenas as adjacentes. A mensagem de recusa informa as duas guias e o ponto de cruzamento.

**Rotation axis.** O eixo é declarado, e não apenas ajustado: o eixo próprio da operação ou, na falta dele, o eixo rotativo da máquina que passa pelo deslocamento de ponto zero. Sem nenhum dos dois, o eixo é ajustado ao modelo, como no Rotary Contour.

Um eixo declarado não exige uma forma de revolução. Um cilindro cortado em meia-esquadria (uma extremidade em esquadro, a outra cortada em ângulo), um rotor de parafuso, uma peça oval ou lobulada e uma peça com seção em D (com uma face plana ao longo da lateral) adotam a linha declarada, seja ela o eixo próprio da operação ou a linha do eixo rotativo da máquina. O avaliador lê a própria linha declarada, nunca um novo ajuste. Quando um ajuste confiável da peça está na mesma linha, a linha declarada é aceita. Quando um ajuste confiável está em uma linha diferente, a operação é recusada com uma mensagem que informa o eixo ajustado da própria peça e pede que você alinhe a peça, e a linha declarada nunca é substituída sem aviso. Uma peça sem revolução confiável (uma forma livre) adota a primeira linha declarada. Em uma peça que é de revolução com alguns recursos nas extremidades, como o plano inclinado de um corte na ponta, o critério de aceitação tolera a minoria de faces que divergem. A esfera alcança os vales de uma peça lobulada, e a verificação da esfera varrida continua comprovando cada movimento emitido contra cada faceta. Os outros tipos rotativos continuam recusando uma peça que não tem forma de revolução.

**Keep the cut off the tool's tip.** Na ponta, uma fresa esférica gira com velocidade de corte quase nula, por isso ela esfrega em vez de cortar. Esta linha na aba Passes afasta o corte da linha de centro da ferramenta, por um de dois métodos que cumprem a mesma função. Escolha um na lista suspensa da linha; somente as linhas desse método aparecem abaixo dela, com uma linha de texto que informa o que ele faz na máquina:

- **Off** (o padrão): a ferramenta fica sobre o eixo e corta na linha de centro dela.
- **Tilt the tool**: as linhas **Tool lead angle**, **Side tilt angle** e **Max tilt**. A ferramenta se inclina em relação à direção radial conforme os ângulos; **Max tilt** é o cone até o qual a inclinação pode se abrir, e não limita mais nada. Em uma máquina com dois eixos rotativos, os dois se movem para manter a inclinação. Em uma máquina com um só eixo rotativo (uma mesa de 4 eixos), o ângulo de antecipação gira a ferramenta em torno desse eixo rotativo, inclinando-a para o lado para o qual cada passe gira em torno do eixo; um passe que corre ao longo do eixo, ou que gira nos dois sentidos (uma guia em curva S), é recusado na geração com uma mensagem que o identifica pelo nome, e o mesmo acontece com uma inclinação lateral, que inclina a ferramenta em direção ao eixo rotativo. Em um torno-fresa cujo único eixo rotativo é o C do fuso, a marcação de C mantém a ferramenta acionada na sua posição radial, portanto qualquer inclinação é recusada na geração com uma mensagem que a identifica pelo nome. A ferramenta assume a orientação inclinada do passe no ar, acima da peça, e mergulha já com essa orientação.
- **Shift the tool**: a linha **Lateral shift**. A ferramenta permanece em pé, na direção radial, e a esfera fica a essa distância ao lado do eixo, para que o corte seja feito pela lateral dela, e não pela ponta: um valor positivo é a frente (-Y da máquina, em um eixo A em torno de +X), um valor negativo é a parte de trás. As alturas continuam sendo a parte radial. Um deslocamento precisa de um eixo declarado (o próprio da operação ou o rotativo da máquina); com um eixo ajustado, ele é recusado, porque um eixo ajustado não tem frente nem trás. Um deslocamento grande demais para que a esfera alcance a peça é recusado com uma mensagem que o identifica pelo nome.

Mudar o método na lista suspensa não altera nenhum valor: o método antigo permanece no programa até você definir um valor do novo, e então é posto de lado. **Off** define os dois métodos como 0; enquanto a página permanecer na operação, escolher um método novamente traz de volta os valores dele. Um projeto que define tanto uma inclinação quanto um deslocamento (salvo antes de eles se excluírem mutuamente, ou definido por MCP) mostra a escolha como algo que precisa ser corrigido, com as linhas dos dois métodos abertas, e a geração o recusa: "Rotary Flow: lead/side tilt and shift both set; pick one" (inclinação de avanço/lateral e deslocamento definidos ao mesmo tempo; escolha um). Defina um deles como 0 ou escolha o método que deseja manter.

**A ferramenta.** Uma ferramenta do tipo fresa esférica, uma fresa de topo reto ou uma fresa toroidal. As duas últimas seguem os passes de fluxo da esfera: cada ponto é deslocado para fora ao longo do eixo da ferramenta até que a fresa real se apoie na peça. Em uma face plana, a ferramenta fica perpendicular à parte plana, como a pose da esfera, e a atravessa em um único movimento.

> Um programa com uma fresa de topo reto ou uma fresa toroidal **ainda não pode ser pós-processado**. A verificação encontra uma invasão da peça pela fresa real, mas não mede o material restante que a fresa deixa; por isso, o pós-processamento é recusado. Use como ferramenta uma fresa esférica para uma peça em que você queira fazer o corte.

Com essas duas ferramentas, a operação recusa os itens a seguir e cita cada um pelo nome:

- um sobremetal a deixar;
- uma profundidade de corte;
- uma entrada ou saída de passe: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (a entrada ou saída do passe, cujos movimentos são planejados e comprovados para uma esfera, ainda não está comprovada para uma ferramenta de topo reto ou toroidal: defina a entrada/saída do passe como nenhuma);
- um ângulo de antecipação ou de atraso;
- um deslocamento lateral;
- os estilos de ligação **Spiral** e **Spiral lap** (use **Lift**).

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Raio da distância de segurança | 25 acima do topo do material bruto, lido como um raio do centro da esfera em torno do eixo; aparece como um [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Raio de retirada | desligado: as ligações são feitas no raio da distância de segurança |
| Passes | Eixo de rotação | segue a máquina |
| Passes | Manter o corte fora da ponta da ferramenta | Off: a esfera fica sobre o eixo |
| Passes | Sobremetal | 0: a esfera percorre a própria peça |
| Passes | Profundidade de corte (radial) | Um passe: toda a profundidade em um único nível (consulte [Profundidade de corte no Rotary Flow](#stepdown-on-rotary-flow)) |
| Passes | Máximo de passes | Sem limite; exibido depois que uma profundidade de corte é definida |
| Passes | Passo lateral | Auto: pela lei da crista; um valor informado é o espaçamento no raio mais externo da faixa |
| Passes | Estilo de ligação | Lift |
| Passes | Inclinação de avanço / inclinação lateral / inclinação máx. (Tilt) | 0 / 0 / 90 |
| Passes | Deslocamento lateral (Shift) | 0 |
| Passes | Altura de crista | 0.05: a altura de crista admitida entre passes |
| Entrada no contorno / saída do contorno | Entrada/saída tangencial | desligado: o mergulho radial em cada passe e a saída radial dele; ligado, um raio em mm (2 ao ser ativado) |
| Avanços | Avanço / Avanço de mergulho / Fresagem concordante | 1200 / 300 / ativado |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Sobremetal nos tipos rotativos com esfera

**Stock to leave** na aba Passes (mm, 0 por padrão) deixa material na peça para um passe posterior. É igual no Rotary Flow, no Rotary Guided e no Rotary Parallel. O centro da esfera fica essa distância a mais afastado da peça, ao longo da normal à superfície: a operação planeja uma esfera de raio `r + stock to leave` sobre a peça. As paradas na extremidade íngreme, as paradas na extremidade fina e as proteções da varredura da esfera são calculadas para essa esfera maior, de modo que cada movimento mantém o sobremetal. O programa NC continua informando a ponta da esfera real.

- Use-o para desbastar ou semiacabar com uma esfera grande e depois faça o acabamento com o mesmo tipo e uma esfera menor com 0.
- O Verify avalia o programa em relação à peça aumentada pelo sobremetal. O sobremetal não é informado como material restante. Uma esfera que entra no sobremetal é uma invasão indevida da peça (gouge). A crista entre passes é medida para a esfera real na superfície aumentada, portanto a crista é a que a esfera real deixa.
- O limite do passo lateral é o da esfera real. Um passo lateral grande demais para a esfera real com 0 também é recusado com um sobremetal.
- 0 gera o mesmo programa de antes, e o arquivo de projeto não grava a chave.
- Um valor negativo é recusado quando você o aplica ou abre o arquivo. Um valor tão grande que a esfera aumentada não tenha um tamanho finito é recusado quando você gera.
- As Notes informam o sobremetal.
- Os raios de distância de segurança e de retirada são raios do centro da esfera, portanto não mudam. No Rotary Parallel eles são raios da ponta: os movimentos em avanço rápido e as ligações ficam então mais afastados na medida do sobremetal.
- No Rotary Parallel, uma faixa radial informada limita o corte: os passes ficam entre o Top R e o Bottom R informados, com o sobremetal. Se um passe não puder ficar na faixa, a operação é recusada e o movimento é identificado pelo nome. No Rotary Guided a faixa é em raios do centro da esfera, portanto o sobremetal não a altera.
- A operação seguinte é avaliada em relação ao material bruto declarado, não ao material bruto que o passe com sobremetal deixou. Isso é seguro, mas a operação seguinte pode informar uma ligação ou um porta-ferramenta dentro de material bruto que já foi removido.

<a id="stepdown-on-rotary-flow"></a>

### Profundidade de corte no Rotary Flow

**Stepdown (radial)** na aba Passes (mm, vazio por padrão) desbasta a faixa em níveis com o mesmo padrão de fluxo que faz o acabamento dela. Cada nível é o padrão de acabamento, mantido fora de um cilindro em torno do eixo de rotação:

- O cilindro do primeiro nível fica uma profundidade de corte para dentro do raio externo do material bruto da preparação. Cada nível seguinte se mantém uma profundidade de corte mais para dentro. O último nível é o próprio padrão de acabamento, com o **Stock to leave** da própria operação (ou sobre a peça quando esse valor é 0).
- Onde a peça fica dentro do cilindro de um nível, esse nível percorre o cilindro. Onde a peça fica fora dele, o nível percorre a peça. Assim, em nenhuma posição um nível faz um corte de mais de uma profundidade de corte abaixo do nível acima, medida radialmente. Isso vale tanto em um canal estreito demais para os níveis superiores quanto no diâmetro aberto.
- Cada nível é verificado em relação à peça aumentada pelo sobremetal, pela mesma regra do Stock to leave. O Verify remove o material bruto movimento a movimento, de modo que o encabadouro e o porta-ferramenta de cada nível são verificados em relação ao material bruto que os níveis anteriores deixaram.
- **O corte em vazio é pulado.** Um movimento em que a ferramenta inteira fica fora do material bruto não é executado em avanço. Um movimento cujo corte um nível acima já fez também não é executado em avanço novamente. Com o estilo de ligação **Lift**, o passe é dividido em trechos que de fato fazem corte. Entre dois trechos, a ferramenta faz a retirada até o cilindro de ligação, indexa e mergulha, como entre dois passes. Um nível que não faz nenhum corte é descartado.
  - O material bruto é lido em torno do eixo, posição por posição: uma barra escalonada, ou uma barra na qual um desbaste anterior deixou uma ranhura ou uma face plana, é lida como ela é, não como o cilindro que a envolve. Cada faceta da malha do material bruto conta no seu canto mais externo, porque a malha de uma barra redonda é um polígono de cordas e a barra real fica nos cantos. Assim, as faces planas de uma peça em bruto retangular ou sextavada contam nos seus cantos ao longo da própria largura.
  - O teste lê a ferramenta inteira ao longo do movimento: a esfera, os canais, o encabadouro e o porta-ferramenta (conforme a biblioteca de ferramentas os informa; nada acima do porta-ferramenta). Com um ângulo de antecipação ou uma inclinação lateral, a ferramenta se inclina para fora da direção radial, e um movimento sobre um degrau baixo ainda pode levar os canais ou o encabadouro para dentro de um degrau alto ao lado. Esse movimento é mantido como corte.
  - Sem ângulo de antecipação e sem inclinação lateral, um movimento é o próprio movimento do nível acima quando os dois centros da esfera dele ficam fora do cilindro desse nível. Com um ângulo de antecipação ou uma inclinação lateral, a posição da ferramenta depende do sentido de deslocamento, portanto um movimento só conta como o do nível acima quando um nível acima fez exatamente o mesmo movimento: as mesmas pontas e as mesmas posições da ferramenta.
  - A malha do material bruto deve ser fechada. Se não for, a profundidade de corte lê o cilindro que a envolve, e as Notes informam isso.
  - O que as operações de fresagem anteriores da mesma preparação removeram também conta como espaço vazio, sem material: um desbaste indexado (3+2), um desbaste rotativo ou um de 3 eixos, com uma fresa de topo inteiriça, uma fresa toroidal ou uma fresa esférica. As Notes informam quantas operações foram lidas. Só conta o que essas ferramentas com certeza removeram no corte, alguns centésimos de milímetro para dentro de suas trajetórias. Na dúvida, o movimento é mantido como corte.
  - Uma ferramenta é lida pelos seus valores numéricos (diâmetro, raio de canto, comprimento da ranhura), não por uma forma de fresa desenhada.
  - Ciclos de furação, torneamento, fresas com insertos intercambiáveis, operações suprimidas, membros de uma pasta de padrão e trajetórias com correção no comando não são lidos. Uma operação que ainda não foi gerada também não é lida. Uma profundidade de corte em uma pasta de padrão não lê nenhuma operação anterior.
  - Nada é lido quando o programa permite que o comando suavize ou concorde a trajetória: **Smoothing** ativado nas opções de pós-processamento da preparação ativa ou da própria preparação da profundidade de corte (qualquer que seja o tipo da operação anterior); Fanuc com controle de contorno AI (AI contour control); LinuxCNC com o modo de trajetória G64 P (seu padrão); Tormach PathPilot, Mach3, Mach4 e TinyG, cujos cabeçalhos sempre gravam G64; um arquivo de script de pós-processador, ou um pós-processador não citado aqui, ou uma cópia editada de um pós-processador fornecido com o programa. Use o LinuxCNC com o modo de trajetória G61, ou um pós-processador que não grave nenhuma palavra de concordância, para que a profundidade de corte leia os cortes anteriores.
  - Um pós-processador ou opções de pós-processamento escolhidos apenas no momento do pós-processamento (o `cam.post` de um script, ou `--cps` e `--post-option` na linha de comando) são verificados nesse momento. Se eles suavizarem a trajetória e a profundidade de corte tiver lido cortes anteriores, o pós-processamento é recusado, e a mensagem cita a profundidade de corte. Selecione esse pós-processador e essas opções para a preparação e gere a profundidade de corte novamente: ela então faz esse corte em vazio.
  - Nada que tenha sido cortado antes de um apalpador que define um deslocamento de ponto zero é lido como corte: o apalpador move o sistema de coordenadas. Um apalpador suprimido não é pós-processado e não move nada.
  - A compensação do comprimento da ferramenta e a de desgaste, assim como a suavização que o comando aplica por suas próprias configurações, são consideradas como definidas pelo operador, como em qualquer outra operação. Em um comando que suaviza por padrão (por exemplo, um Haas com G187 ativo por padrão, ou um Fanuc cujo AI contour control é definido por um parâmetro), desative essa função ou não use uma profundidade de corte depois de operações anteriores.
  - O corte em vazio mais fundo do que os canais da ferramenta esférica alcançam não é pulado.
  - Quando uma operação anterior é alterada, muda de posição no programa ou é suprimida, ou quando o pós-processador, suas opções ou **Smoothing** mudam, a profundidade de corte fica desatualizada: gere-a novamente.
  - Se as operações anteriores não deixaram nada para cortar, a profundidade de corte é planejada como se elas não tivessem feito nenhum corte, e as Notes informam isso.
- Os cilindros de ligação e de distância de segurança são elevados, onde necessário, para que a ferramenta esférica passe livre da matéria-prima. As Notes informam quando isso ocorre.
- **Max passes** limita o número de níveis. Uma matéria-prima que precise de mais níveis é recusada, nunca é cortada em menos níveis. Só pode ser definido junto com uma profundidade de corte: voltar a profundidade de corte para um único passe apaga esse valor.
- As Notes informam a profundidade de corte, os níveis e seus cilindros, os movimentos pulados em cada nível e qualquer nível descartado.
- Vazio gera o mesmo programa de antes, e o arquivo de projeto não grava as chaves. Via MCP, defina `stepdown` e `max_passes` em `params` de `add_operation` ou `edit_operation`.
- **Com um estilo de ligação em espiral**, cada nível é a espiral inteira, mantida fora do cilindro do nível, e a ferramenta não se levanta dentro de um nível. O último nível é a própria espiral de acabamento. Entre dois níveis, a ferramenta sai para o cilindro de distância de segurança, indexa e mergulha com o avanço de mergulho.
  - O corte em vazio é pulado apenas antes do primeiro corte de um nível e depois do seu último corte. Entre eles, a ferramenta permanece abaixada no avanço de corte, inclusive onde o nível acima já deu acabamento na área. As Notes informam quantos movimentos de cada nível, e quantos milímetros, são percorridos em avanço sem matéria-prima restante.
  - **Lift** pula esse corte em vazio, mas faz uma retirada e um mergulho em cada intervalo. Em uma barra redonda numa peça em bruto redonda há pouco ou nada a pular, e a espiral é o programa mais curto. Em uma seção oval ou uma face plana numa peça em bruto redonda, os níveis profundos cortam apenas parte de cada volta, e a espiral percorre o restante em avanço.
  - Todos os níveis giram o eixo rotativo no mesmo sentido, portanto o ângulo do eixo continua aumentando de um nível para outro.
  - Onde a espiral mergulha radialmente descendo por uma parede, como em um canal anular, cada nível mergulha mais fundo que o de cima no mesmo lugar, e uma esfera mais funda varre um ângulo maior. Ali, a lateral da esfera pode encontrar mais de uma profundidade de corte de matéria-prima, em uma faixa fina ao longo da parede, e o seu núcleo, um pouco mais. Em um canal de 3 mm cortado com uma ferramenta esférica de 2.5 mm a uma profundidade de corte de 1 mm, medimos até 1.06 mm no núcleo e 2.56 mm na lateral com **Spiral**, e 1.13 mm e 2.68 mm com **Spiral lap**. Cada nível que mergulha gera um aviso: a operação mostra **Review**, a página dela e a lista Issues citam o nível, e o pós-processamento não é retido. O aviso lê apenas a trajetória da ferramenta, não a matéria-prima ao lado do mergulho, por isso é cauteloso: ele pode citar um nível cuja lateral permanece dentro de uma profundidade de corte. Use **Lift** onde essa carga for importante: seus passes não mergulham.
- Uma profundidade de corte precisa da matéria-prima da preparação. Uma profundidade de corte que não seja maior que 0, um Max passes abaixo de 1 ou um Max passes sem profundidade de corte são recusados quando você aplica o valor ou abre o arquivo.

**Limites da profundidade de corte.**

- Os níveis cortam apenas a faixa. A matéria-prima ao lado de uma faixa que não envolve a peça inteira permanece na altura total. A haste ou o porta-ferramenta em um nível profundo pode atingir essa parede. Nesse caso, Verify reporta uma colisão da haste ou do porta-ferramenta e bloqueia o pós-processamento. Use uma faixa que cubra a matéria-prima, um canal de corte mais longo ou desbaste primeiro o restante.
- A profundidade de corte limita a profundidade radial de cada nível. Em uma parede inclinada em relação ao passe, a ferramenta esférica também corta lateralmente, como em qualquer passe de acabamento. A carga de corte não é verificada.
- Um ângulo de antecipação ou uma inclinação lateral que o passe de acabamento não consiga comprovar é recusado em todos os níveis, com uma mensagem que o cita pelo nome.

**Link style.** **Lift**, o padrão, faz a retirada de cada passe até o cilindro de ligação e avança o passo lateral. **Spiral** mantém a ferramenta no corte. Em uma faixa completa, em que as duas bordas são laços fechados que se encontram dentro do passo lateral, a faixa é uma única espiral contínua: ela entra na primeira borda, gira em um só sentido, avança um passo lateral a cada revolução e sai na segunda borda. Não há emenda, nem movimento de ligação, nem volta pelo caminho mais longo, portanto nenhuma lasca fica sem cortar em uma emenda. Em um par aberto, **Spiral** faz uma rampa através da superfície da faixa de um passo lateral a cada volta; onde a superfície não permite comprovar que essa travessia é segura, o salto **Lift** é usado ali. **Spiral lap** mantém esse padrão de volta e rampa, também em uma faixa completa. Quando a faixa gira em um eixo C de curso limitado, os dois estilos em espiral são recusados, com uma mensagem que os cita pelo nome: eles não têm uma ligação com retirada na qual desenrolar o eixo C. Use **Lift** nesse caso, ou uma máquina cujo eixo C gire sem limite.

**Tangential lead.** A aba Lead in / Lead out tem a mesma entrada e saída que Rotary Guided. Com a entrada e saída ativada, a ferramenta deixa de mergulhar em linha reta no início de cada passe, ou de se levantar em linha reta no seu fim, onde essas marcas ficariam na faixa acabada. Ela entra ao longo de um semicírculo do raio informado, que encontra o passe tangencialmente, com a ferramenta já se movendo ao longo dele, e sai ao longo do semicírculo espelhado. O círculo fica no plano formado pelo passe e pela direção radial a partir do eixo, e a ferramenta mantém sua orientação ao percorrê-lo: o eixo rotativo não gira durante uma entrada ou saída. Com um ângulo de antecipação ou de atraso, ou um deslocamento lateral, a entrada e saída também mantém essa orientação. A entrada e saída é usada onde quer que a ferramenta se levante: no primeiro passe, entre passes com a ligação **Lift**, entre faixas e na saída do último passe. Uma ligação **Spiral** que permanece no corte não recebe entrada nem saída: a espiral recebe uma única entrada nela e uma única saída dela. Onde uma ligação **Spiral** recorre ao salto **Lift**, esse salto recebe a entrada e saída. Cada entrada e saída é verificada antes de ser gravada, como as de Rotary Guided: ela deve permanecer abaixo do raio de retirada (ou do raio de distância de segurança), e nenhuma parte da ferramenta - a esfera, o canal de corte, a haste e o porta-ferramenta, cada um com seu próprio diâmetro e com sua própria extremidade plana - pode tocar a peça em nenhum ponto ao longo do mergulho ou levantamento, do semicírculo ou do giro de uma ferramenta inclinada no ar. As entradas e saídas são verificadas contra o modelo, não contra a matéria-prima. Uma entrada ou saída que falha é omitida: esse passe mantém seu mergulho ou levantamento, e as notas citam o passe (pass 3 of band 1) e o motivo. A última nota conta as entradas e saídas gravadas. Um raio que não seja maior que 0 é recusado, com uma mensagem que o cita pelo nome. A entrada e saída ainda não pode ser combinada com **Stepdown** ou **Stock to leave** acima de 0: cada um é recusado com uma mensagem que o cita pelo nome ("the tangential lead is not proved on a stepdown level" (a entrada e saída tangencial não está comprovada em um nível de profundidade de corte), "... with a stock to leave" (... com sobremetal a deixar)), porque a entrada e saída de um nível ainda não é verificada contra a matéria-prima que o nível acima deixa, e uma entrada e saída com sobremetal ainda não está comprovada de ponta a ponta em toda a operação. Desative a entrada e saída para esses passes.

**Recusas comuns:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (o Rotary Flow precisa de pelo menos uma cadeia guia selecionada: selecione uma aresta helicoidal para uma volta completa ou as duas arestas que limitam a faixa); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (as faixas avançam em sentidos opostos: selecione as cadeias guia na ordem das faixas ao longo da superfície); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (a altura da distância de segurança é lida como um raio do centro da esfera em torno do eixo rotativo informado: aumente-a); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (é necessária uma ferramenta do tipo fresa esférica, fresa de topo reto ou fresa toroidal); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (com uma fresa de topo reto: ainda não está comprovado para uma ferramenta de topo reto ou toroidal); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (o movimento N gira a ferramenta por uma trajetória que as letras do comando não seguem, pois B dá a volta: gire a peça em torno de X ou use uma fresa esférica) (uma ferramenta de topo reto ou toroidal em uma peça girada em torno de Y, onde um giro da ferramenta faria `B` dar a volta passando por 180 graus); "Rotary Flow: a stepdown needs the setup's stock ..." (uma profundidade de corte exige o material bruto da preparação); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (são necessários N níveis, mas o máximo de passes é M: aumente o máximo de passes ou a profundidade de corte); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (max_passes limita os níveis da profundidade de corte: defina stepdown ou limpe max_passes); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (um nível de profundidade de corte não consegue manter a espiral fora do seu fundo aqui, porque a curva cruza o eixo de rotação: use o estilo de ligação Lift ou deixe a profundidade de corte vazia).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vista de passes que percorrem o comprimento de uma barra torneada, cada um curvado como a aresta guia selecionada que o conduz.](../../../operation-paths.svg#RotaryGuided)

**Para:** acabamento de uma peça torcida ou com canelados em um eixo rotativo contínuo de 4 eixos, como uma peça em bruto de broca helicoidal, uma barra torcida ou um parafuso cujo passo varia, com passes que percorrem o comprimento da peça. Cada passe segue a torção das guias selecionadas, de modo que a ferramenta corta ao longo dos canelados, e não através deles. Escolha esta operação quando os passes retos do Rotary Parallel cruzarem a torção em um ângulo ruim, ou quando o sentido da torção se inverter ao longo da peça.

**Seleções:** uma ou mais cadeias de arestas na aba Geometry: as guias. Uma guia é uma aresta que percorre a peça, em um único sentido ao longo do eixo, na direção em que os passes seguem: uma aresta de canelado, um vinco ou uma emenda ao longo da barra. Não selecione um contorno fechado de extremidade nem uma borda que dê a volta na peça. O Rotary Flow usa esses elementos como os lados da sua faixa, mas uma guia não pode ser um deles: ela volta para trás ao longo do eixo, e o Rotary Guided a recusa, citando o nome dela na mensagem. A primeira linha do grupo Selection da aba Geometry informa isso, e a dica exibida ao passar o mouse sobre ela apresenta a regra completa.

Cadeias que compartilham uma extremidade se unem em uma única guia, e a aba Geometry as nomeia **Guide 1**, **Guide 2** e assim por diante: Ctrl+click (Cmd+click no macOS) adiciona o próximo trecho de uma emenda. Uma face ou um ponto é recusado. Uma emenda tangente de um modelo STEP (onde um arredondamento encontra uma parede) só pode ser selecionada quando o modelo tem a sua tabela de faces B-rep. Se a emenda não ficar realçada, importe o modelo novamente.

**As guias conduzem; elas não delimitam.** Diferentemente do Rotary Flow, as guias não marcam as bordas da área. Os passes cobrem a peça inteira, em toda a volta e de uma extremidade à outra ao longo do eixo. Entre duas guias, a torção de cada passe faz a transição de uma guia para a seguinte. Para usinar somente parte do comprimento, informe uma **Axial window**.

- Cada passe segue em um único sentido ao longo do eixo e faz o corte em fresamento concordante (ou em fresamento tangencial discordante) da mesma forma. Entre os passes, a ferramenta sobe até o raio de retirada (ou o raio de distância de segurança) e retorna ao lado inicial.
- Onde o sentido da torção se inverte, os passes a acompanham e o eixo A inverte o sentido ali; as notas informam em qual estação.
- Uma guia que volta para trás ao longo do eixo (um contorno fechado de extremidade, por exemplo) é recusada, e a mensagem cita o nome dela: um passe não consegue segui-la de uma ponta à outra. Uma guia mais curta que um diâmetro da esfera ao longo do eixo (a borda de uma extremidade reta não abrange nenhum comprimento ao longo dele) também é recusada. As duas recusas informam o que selecionar em vez disso.

**Rotation axis.** Como no Rotary Flow: o eixo informado na própria operação; se não houver, o eixo rotativo da máquina que passa pelo deslocamento de ponto zero; se não houver, o eixo ajustado ao modelo. Um **Lateral shift** exige um eixo informado.

**Manter o corte fora da ponta da ferramenta.** A mesma linha do [Rotary Flow](#rotary-flow), com **Tilt the tool** mantido desativado: este tipo ainda não tem inclinação da ferramenta, e uma inclinação de avanço ou lateral definida por um projeto é recusada na geração (a escolha então mostra Tilt, com suas linhas abertas para que possam ser definidas como 0). **Shift the tool** abre **Lateral shift**.

**Do not touch.** Na aba Geometry, em **Boundary**, escolha **Pick protected**, selecione as faces ou cadeias de arestas das quais a ferramenta deve ficar afastada (uma face acabada, uma face de referência, a extremidade presa), escolha **Done**, defina **Clearance** e pressione **Apply**. Um passe que levaria a esfera, os canelados ou o encabadouro a ficar mais perto de um item protegido do que a distância de segurança para antes dele, sobe até o raio de retirada e recomeça depois dele. As notas citam cada item protegido e quantos trechos pararam nele. A ligação sobre o item também é verificada: se o raio de retirada for tão baixo que a subida, o deslocamento transversal ou o mergulho chegue mais perto que a distância de segurança, a operação é recusada com "raise the retract" (aumente a retirada); aumente **Retract** (e **Clearance**) ou reduza a distância de segurança. Em seguida, cada movimento é verificado contra os itens protegidos com a ferramenta inteira, incluindo o porta-ferramenta; um movimento que ainda esteja perto demais é recusado, com uma mensagem que o identifica pelo nome, e não pode ser pós-processado. O eixo de rotação e as guias continuam lendo o modelo inteiro. Com um **Stock to leave**, a ferramenta fica afastada de um item protegido na distância de segurança mais o sobremetal, como nos outros tipos. O Rotary Parallel funciona da mesma maneira.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Raio da distância de segurança | 25 acima do topo do material bruto, lido como um raio do centro da esfera em torno do eixo; aparece como um [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Raio de retirada | desligado: as ligações são feitas no raio da distância de segurança |
| Passes | Eixo de rotação | segue a máquina |
| Passes | Manter o corte fora da ponta da ferramenta | Off; Shift the tool abre **Lateral shift** (0). Tilt the tool não pode ser escolhido: ainda não há inclinação da ferramenta neste tipo |
| Passes | Sobremetal | 0: a esfera acompanha a peça (como no [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Passes | Profundidade de corte (radial) | Um passe: toda a profundidade em um único nível (consulte [Profundidade de corte no Rotary Guided](#stepdown-on-rotary-guided)) |
| Passes | Máximo de passes | Sem limite; exibido depois que uma profundidade de corte é definida |
| Passes | Passo lateral | Auto: pela lei da altura de crista; um valor informado é a maior distância entre os centros da esfera de passes vizinhos, em cada estação (os passes são espaçados de forma desigual) |
| Passes | Altura de crista | 0.05: a altura de crista admitida entre passes |
| Passes | Axial window | desativado: a peça inteira ao longo do eixo; de e até em mm ao longo do eixo a partir da origem do deslocamento de ponto zero |
| Entrada no contorno / saída do contorno | Entrada/saída tangencial | desligado: o mergulho radial em cada passe e a saída radial dele; ligado, um raio em mm (2 ao ser ativado) |
| Avanços | Avanço / Avanço de mergulho / Fresagem concordante | 1200 / 300 / ativado |

**A ferramenta.** Uma ferramenta do tipo fresa esférica, uma fresa de topo reto ou uma fresa toroidal. A fresa de topo reto e a fresa toroidal seguem os passes da esfera, com cada ponto deslocado para fora ao longo da sua radial até que a fresa real (sua face plana, sua borda ou seu canto) se apoie na peça. Cada movimento entre dois desses pontos é verificado com a fresa real, e o corte é feito em trechos menores onde for necessário. Onde um passe atravessa uma superfície plana com o eixo rotativo parado, os trechos que estão em uma mesma linha são unidos novamente, de modo que o passe continua sendo um único movimento longo. Uma fresa toroidal cujo comprimento da ranhura é menor do que o seu raio de canto é recusada, com o nome do item citado na mensagem: a verificação não consegue ler o canto de uma ferramenta assim em um passe que gira.

> Um programa com uma fresa de topo reto ou uma fresa toroidal **ainda não pode ser pós-processado**. A verificação encontra uma invasão da peça pela fresa real, mas não mede o material restante que a fresa deixa; por isso, o pós-processamento é recusado. Use como ferramenta uma fresa esférica para uma peça em que você queira fazer o corte.

Com uma ferramenta do tipo fresa de topo reto ou fresa toroidal, a operação recusa, citando o nome do item na mensagem:

- um deslocamento lateral;
- um sobremetal a deixar;
- uma profundidade de corte ou um máximo de passes;
- a entrada/saída tangencial;
- itens **Do not touch**;
- material bruto que se estende além de uma extremidade do modelo, a menos que a janela axial pare a pelo menos o diâmetro da ferramenta mais a tolerância antes dessa extremidade;
- um ângulo de antecipação (lead) ou de inclinação lateral (recusado para qualquer ferramenta neste tipo).

A ferramenta fica sobre a radial que parte do eixo. O ângulo de antecipação (lead) e a inclinação lateral ainda não estão disponíveis neste tipo; um projeto que os informe é recusado, com uma mensagem que os cita pelo nome, e a aba Passes então mostra os dois ângulos para que você possa defini-los como 0.

**Tangential lead.** Com a entrada/saída ativada, a ferramenta não mergulha mais em linha reta sobre o início de cada passe, nem sobe em linha reta a partir do fim dele, onde essas marcas ficariam na superfície acabada. Ela entra por um semicírculo com o raio informado, que encontra o passe de forma tangencial, com a ferramenta já se movendo ao longo dele, e sai pelo semicírculo espelhado. O círculo está no plano definido pelo passe e pela radial que parte do eixo, portanto se afasta da peça como o mergulho, e a ferramenta mantém a sua orientação ao longo dele: o eixo rotativo não gira durante a entrada ou a saída. A entrada/saída é usada sempre que a ferramenta se afasta: na entrada do primeiro passe, entre os passes, onde um vão vazio divide um passe e na saída do último passe. Cada entrada e saída é verificada antes de ser gravada: ela deve permanecer abaixo do raio de retirada (ou do raio de distância de segurança), e nenhuma parte da ferramenta - a esfera, o canelado, o encabadouro e o porta-ferramenta, cada um com o seu próprio diâmetro e a sua própria extremidade plana, aumentados em todos os lados pelo sobremetal, se houver (a extremidade plana também) - pode tocar a peça em nenhum ponto ao longo do mergulho ou da subida, do semicírculo ou do giro de uma ferramenta inclinada no ar, fora do material. As entradas e saídas são verificadas contra o modelo, não contra o material bruto: uma entrada em um vão que ainda tem material bruto o atravessa em avanço, como o mergulho faria. Uma entrada ou saída que falha é omitida: esse passe mantém o seu mergulho ou a sua subida, e as notas identificam o passe e o motivo. A última nota informa a contagem de entradas e saídas gravadas. Um raio que não seja maior que 0 é recusado, com uma mensagem que o cita pelo nome.

<a id="stepdown-on-rotary-guided"></a>

### Profundidade de corte no Rotary Guided

**Stepdown (radial)** na aba Passes (mm, vazio por padrão) desbasta a peça em níveis com os mesmos passes guiados que fazem o acabamento dela. Os níveis seguem a lei de [Profundidade de corte no Rotary Flow](#stepdown-on-rotary-flow):

- O primeiro nível contém os passes que ficam fora de um cilindro situado uma profundidade de corte para dentro do raio externo da matéria-prima da preparação; cada nível seguinte os contém uma profundidade de corte mais para dentro. O último nível é o próprio passe de acabamento, com o **Stock to leave** da própria operação (ou sobre a peça, quando esse valor é 0). Assim, nenhum nível faz um corte de mais de uma profundidade de corte abaixo do nível acima dele, medida radialmente.
- **O corte em vazio é omitido.** Um trecho de um passe que esteja fora da matéria-prima, ou no qual o nível acima já fez o corte, não é percorrido em avanço. Cada passe é usinado nos trechos em que há corte de material. Entre dois trechos, a ferramenta faz a retirada ao longo da radial até o cilindro de ligação, indexa e mergulha ao longo da radial seguinte, como entre dois passes. Um nível sem nenhum corte é descartado, e as notas informam isso. Esta versão considera como matéria-prima o cilindro em torno da matéria-prima da preparação, e não o material que operações anteriores removeram.
- Cada nível é verificado em relação à peça acrescida do sobremetal, e o programa inteiro é verificado novamente com a esfera real em relação à peça. O Verify remove a matéria-prima movimento por movimento, portanto o encabadouro e o porta-ferramenta de cada nível são verificados em relação ao material que os níveis anteriores deixaram.
- **Do not touch** funciona em todos os níveis como no passe de acabamento: cada nível para antes de um item protegido e continua depois dele, e cada ligação e cada junção entre níveis é verificada em relação aos itens. Um nível no qual os itens protegidos não deixam nenhum corte a fazer é descartado, e as notas informam isso.
- Os cilindros de ligação e de distância de segurança são elevados, onde necessário, para que a ferramenta esférica passe livre da matéria-prima. As Notes informam quando isso ocorre.
- **Max passes** limita o número de níveis. Uma matéria-prima que precise de mais níveis é recusada, nunca é cortada em menos níveis. Só pode ser definido junto com uma profundidade de corte: voltar a profundidade de corte para um único passe apaga esse valor.
- As Notes informam a profundidade de corte, os níveis e seus cilindros, e qualquer nível descartado.
- Vazio gera o mesmo programa de antes, e o arquivo de projeto não grava as chaves. Via MCP, defina `stepdown` e `max_passes` em `params` de `add_operation` ou `edit_operation`.
- O uso de profundidade de corte exige a matéria-prima da preparação e uma fresa esférica com corte no centro: a entrada em cada trecho é feita por um mergulho ao longo do raio, no material que o nível acima deixou. Um **Lateral shift** funciona com profundidade de corte; o ângulo de antecipação e a inclinação lateral continuam sendo recusados neste tipo, com ou sem ela.
- Uma profundidade de corte com o **Tangential lead** ativado é recusada, e a mensagem cita o item pelo nome. Uma entrada ou saída tangencial é verificada em relação à peça, não em relação ao material que os níveis acima deixaram, e seu arco passa além do início do trecho: além da extremidade da peça, há ali matéria-prima em que nenhum nível fez corte. Desative a entrada e saída tangencial nos níveis de desbaste; o passe de acabamento sem profundidade de corte pode mantê-la. Uma profundidade de corte que não seja maior que 0, um Max passes menor que 1 ou um Max passes sem profundidade de corte é recusado quando você o aplica ou abre o arquivo.

**Recusas comuns:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Em uma máquina com curso rotativo limitado, um passe que gire além do curso é recusado, e o pós-processamento é bloqueado com uma mensagem que cita o passe pelo nome.

## Desbaste em eixos múltiplos

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vista de níveis de desbaste com eixos da ferramenta que se inclinam perto das paredes.](../../../operation-paths.svg#MultiAxisRough)

**Para:** o desbaste nível por nível do Bolsão 3D, movimento por movimento, com o fuso posicionado em inclinação onde uma parede ou um canto exige, e na vertical onde um fundo não pede isso. Escolha esta operação em vez do Bolsão 3D quando o encabadouro ou o porta-ferramenta alcançaria uma parede profunda em uma pose vertical.

**Seleções:** nenhuma; o desbaste é feito em torno do modelo inteiro. Como um [Bolsão 3D](@/guide/operations/operations-3d.md#3d-pocket) de modelo inteiro, a operação remove material até o contorno da matéria-prima, inclusive o material distante da silhueta, e se estende através das bocas abertas de entalhes sem deixar uma crista com o raio da ferramenta. As outras peças continuam protegidas pelas mesmas verificações.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Profundidade de corte | 5 |
| Passes | Largura de corte / Sobremetal | 3 / 0 |
| Passes | Estratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | Antecipação / inclinação lateral / inclinação máxima | 0 / 0 / 90 |
| Passes | Evitar colisões do encabadouro | desativado |
| Passes | Tolerância | 0.05 (o limite de erro usado na verificação) |
| Entrada no contorno / saída do contorno | Entrada | Mergulho |

Suas recusas são as do Bolsão 3D, mais as verificações de pose descritas acima.

<a id="multi-axis-deburr"></a>

## Rebarbação em eixos múltiplos

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Corte de uma ferramenta de chanfro inclinada sobre uma quebra de aresta, com um flanco no plano do chanfro.](../../../operation-paths.svg#MultiAxisDeburr)

**Para:** a quebra de aresta da [Rebarbação](@/guide/operations/operations-3d.md#deburr) com o eixo da ferramenta inclinado sobre cada quebra. Um flanco do cone fica no plano do chanfro, de modo que arestas que um cone vertical não consegue alcançar recebem a mesma quebra.

**Seleções:** nenhuma; como a Rebarbação, a operação encontra as arestas expostas do modelo, com os mesmos filtros de arestas e o mesmo tamanho de quebra. A matéria-prima deve ser o próprio modelo de origem. A preparação pode conter outras peças. Cada movimento é verificado em relação a elas em sua própria inclinação, e também enquanto a inclinação muda. A ferramenta não desvia de outra peça: uma trajetória que entre em uma delas ainda é gerada, mas a verificação a marca e o pós-processador a recusa. A mesma verificação é executada novamente no pós-processamento, de modo que uma peça que você adicionar ou mover depois também é detectada.

Um contorno fechado de arestas cujos cantos viram para o lado da ferramenta, como a boca de uma janela ou a borda de um bolsão, recebe o corte em toda a volta, de uma só vez. Em cada canto, a ferramenta vira no ponto em que as linhas de ponta das duas arestas se encontram (a meia-esquadria), e não no vértice, de modo que o canto e as duas extremidades de cada aresta reta recebem a quebra.

**Ferramenta:** uma fresa de chanfrar. Outro tipo de ferramenta é recusado ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...").

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Largura da quebra | 0.5 |
| Geometria | Ângulo mínimo de aresta | 40 |
| Geometria | Arestas inacessíveis | Skip with note (ou Refuse) |
| Passes | Modo de eixo | Inclinação em 5 eixos (ou rotativo de 4 eixos, A em torno de X) |
| Passes | Ângulo de antecipação / de atraso / inclinação máxima | 0 / 0 / 30 |
| Passes | Proteção do encabadouro e do porta-ferramenta | Sempre ativada |

O limite de inclinação, o ângulo de antecipação e o ângulo de atraso são limitados, cada um, a 0 a 85 graus, e 0 é permitido. Um valor fora do intervalo é recusado com uma mensagem que informa o nome do campo, o intervalo e o valor, por exemplo "max_tilt_deg must be from 0 to 85 degrees (got 86)". Um desvio angular, a diferença entre os ângulos de antecipação e de atraso, acima do limite de inclinação é recusado com os três valores. O `list_operation_types` do MCP informa o intervalo dos três campos.

**Alcance.** Aqui, a inclinação máxima é medida a partir da pose natural da aresta, e o ângulo de antecipação menos o de atraso deve ficar dentro dela. Uma aresta sem nenhuma pose livre dentro da inclinação máxima está fora de alcance: **Skip with note** a deixa sem usinar e quebra as outras, **Refuse** interrompe a operação. O cone, o encabadouro e o porta-ferramenta são verificados em relação à peça em cada pose. Quando há arestas expostas, mas nenhuma pose alcança qualquer uma delas, a operação é recusada com "no pose reaches the picked edges" (ou as arestas expostas dentro da janela programada). A mensagem informa a inclinação máxima, o número de segmentos fora dela e o número de segmentos bloqueados pelo encabadouro, pelo porta-ferramenta ou pelo cone, cada número com seu primeiro local. Aumente **Max tilt**, use Axis5, use uma ferramenta que alcance mais longe a partir do porta-ferramenta ou quebre essas arestas em outra preparação.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
