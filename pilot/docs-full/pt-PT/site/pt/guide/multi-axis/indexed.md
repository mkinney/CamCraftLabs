+++
title = "Trabalho indexado: 3+1 e 3+2"
description = "Rode o eixo rotativo até um ângulo fixo e depois faça o corte com operações normais de 3 eixos."
weight = 2
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

O trabalho indexado mantém os eixos rotativos parados enquanto a ferramenta corta. A ferramenta ou a peça é mantida numa única orientação durante toda a operação, pelo que o corte em si é um trabalho normal de 3 eixos. Use-o para várias faces de uma peça numa única preparação, para alcançar uma face inclinada e para usar ferramentas mais curtas em elementos profundos.

O CamCraft tem um único controlo para os dois tipos: o grupo **Tilted plane (3+2)** numa operação plana. Não é um modo de máquina separado.

## Como configurar

1. Monte um ficheiro de máquina com o eixo rotativo de que precisa (consulte a [lista de máquinas fornecidas](@/guide/multi-axis/_index.md)).
2. Adicione uma operação plana. Estas aceitam a inclinação: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer e Circular. Drilling, as operações 3D e de eixos múltiplos, o torneamento, Trochoidal Slot, Probe e Plasma não a têm.
3. Nas respetivas propriedades, assinale **Tilted plane (3+2)**. Defina **Tool axis A** e **Tool axis B** (graus) e a **Plane origin** X, Y e Z (o ponto no qual o plano de corte é ancorado, em mm no sistema global). A está limitado a -90..90 e B a -180..180 na criação do comando; qualquer outro valor é recusado. C fica a cargo da máquina.
4. Todos os movimentos da operação mantêm essa mesma orientação. As seleções, os desvios e os limites da operação são lidos no plano inclinado, com os eixos X e Y do próprio plano.

Cada operação tem a sua própria inclinação, pelo que uma única preparação pode conter várias indexações: defina uma inclinação diferente em cada operação. Alterar a inclinação é uma edição de parâmetro normal, que pode ser anulada.

**3+1** é uma inclinação com A definido e B a zero numa máquina com uma mesa rotativa A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** define A e B numa máquina com dois eixos rotativos (`tilthead.mch`).

## A deslocação do zero peça em cada indexação

Numa máquina com eixo rotativo de mesa, a deslocação do zero peça é colocada no referencial da preparação, e o pós-processador indexado roda a mesa rotativa em torno da linha de centro do eixo rotativo. `tormach.cps` e `haas.cps` escrevem a sua trajetória inclinada no referencial indexado, pelo que Y0 e Z0 da deslocação do zero peça têm de estar na linha de centro de A; cada um indica-o numa nota na primeira indexação. A verificação da rotação de indexação parte do mesmo pressuposto: a origem do sistema de coordenadas da peça (WCS) está na linha do eixo rotativo. Uma preparação cuja origem do sistema de coordenadas da peça está noutro local (um primeiro lado com o ponto zero da peça no topo da matéria-prima) indica a distância da origem ao pivô, e a verificação mede a partir daí ([Rotação de indexação](@/guide/multi-axis/checks.md#index-swing)).

A forma como uma indexação é pós-processada depende do pós-processador:

- `tormach.cps` escreve apenas A, como `G0 A..` após uma retirada até ao Z seguro da máquina, no início de uma secção. Numa face indexada, não escreve nenhuma palavra A num movimento de corte. Recusa uma inclinação em B ou C, um A para além do curso declarado, um arco sob inclinação (uma trajetória inclinada é feita de cordas), um movimento que rode A e não seja um `G0` / `G1` reto, e uma inclinação numa máquina sem eixo A em torno de X. Um A que roda dentro de uma operação é escrito em `G93` (consulte [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` escreve A da mesma forma, como `G53 G0 Z` até ao Z seguro da máquina e depois `G0 A..` sozinho, no início de uma secção, com `M11` antes e `M10` depois quando a opção **Use rotary brake codes** está ativada. Volta a rodar A para 0 no fim do programa. Recusa uma inclinação em B ou C, um A para além do curso declarado, um arco, um ciclo fixo ou um movimento de apalpador quando o A está indexado ou quando qualquer um destes três roda A, um A que roda dentro de uma operação numa máquina que não declara nenhuma velocidade para o eixo rotativo A, e uma inclinação numa máquina sem eixo A em torno de X. Um A que roda dentro de uma operação é escrito em `G93` (consulte [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` e `doosan-dnm.cps` com `machine.rtcp` verdadeiro ativam `G43.4` e escrevem os ângulos (consulte [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` suporta trabalho indexado AC numa mesa da máquina do tipo mesa-mesa com dados de pivô medidos. Recusa movimento rotativo simultâneo. Utilize o berço basculante (trunnion) de exemplo apenas depois de substituir as suas dimensões inventadas por valores medidos.
- Os outros pós-processadores recusam a inclinação.

## Um DXF numa preparação 3+2

Quando uma segunda preparação recebe a matéria-prima do modelo e a roda com um alinhamento de peça (por exemplo, A -90), a antiga face superior da matéria-prima fica de lado. `import_dxf` nessa preparação assenta o perfil no plano superior da própria preparação: a altura é o Z mais alto da matéria-prima rodada no referencial da preparação, que é o topo da matéria-prima mostrado por `get_job`. O plano tem de ser horizontal no referencial da preparação, por isso a rotação é apenas em torno de Z. A origem XY e a rotação em torno de Z são as da matéria-prima antes do alinhamento, por isso o alinhamento não move o perfil. Uma matéria-prima do modelo que esteja inclinada sem um alinhamento que explique a inclinação, e uma matéria-prima sem topo finito, são recusadas, e a mensagem identifica-as pelo nome. `import_svg`, `insert_text` e `insert_outline_text` indicam o mesmo motivo quando a matéria-prima não tem topo plano. Uma matéria-prima em pé e cada preparação simples de 3 eixos mantêm o seu posicionamento.

## O que é verificado

- A verificação da máquina no pós-processamento: uma inclinação numa máquina que não declara nenhum eixo rotativo basculante, um ângulo fora do curso de um eixo rotativo e uma orientação que o único eixo rotativo da máquina não consegue alcançar são, cada um, identificados pelo nome e bloqueiam o pós-processamento.
- A correção de raio da fresa no lado do comando não acompanha um contorno 2D Contour inclinado: escolha **In computer**.
- O encabadouro da ferramenta e o porta-ferramenta contra a peça e os dispositivos de fixação da peça ao longo dos movimentos inclinados.
- A rotação de indexação: consulte [Verificações](@/guide/multi-axis/checks.md).

![Exemplo inseguro de faceamento indexado no CamCraft com avisos de invasão (gouge) sobre uma peça retangular](../../../images/guide/op-indexed-3plus2.png)

**Exemplo inseguro. Não faça o pós-processamento nem maquine.** A captura de ecrã mostra uma trajetória anterior de `Indexed Face1` em `examples/guide-multiaxis.camproj`. Mostra **30 avisos de invasão (gouge)**, onde a fresa invade a superfície acabada protegida, e **1 aviso de primeiro movimento rápido baixo**. Após uma troca de ferramenta, o primeiro movimento rápido pode atravessar qualquer zona da matéria-prima. Na captura de ecrã, o canto mais alto está a 11.114 mm (onze vírgula cento e catorze milímetros) da origem do plano, medidos ao longo do eixo da ferramenta inclinado, e a altura da distância de segurança é de apenas 10 mm ao longo desse eixo.

A operação guardada define agora a altura da distância de segurança como 34 mm e o Top Z como 30 mm, com uma profundidade de corte de 1.5 mm. Na referência de altura da operação, o canto mais alto da matéria-prima está em 31.114 mm (trinta e um vírgula cento e catorze milímetros). O primeiro corte remove no máximo 1.114 mm (um vírgula cento e catorze milímetros) de matéria-prima, e a altura da distância de segurança está acima desse canto. A trajetória regenerada ainda tem **51 avisos de invasão** onde atravessa a superfície de acabamento protegida. O pós-processamento recusa o projeto enquanto esses avisos se mantiverem.

Para uma preparação de maquinagem, defina a altura da distância de segurança acima da matéria-prima e de todos os dispositivos de fixação da peça. Alinhe o plano inclinado e a sua origem com a face pretendida e depois corrija a profundidade de corte e o limite de corte para que a fresa não toque no modelo acabado protegido. Regenere a trajetória do utensílio e confirme que não há avisos de invasão nem de colisão antes de pós-processar ou maquinar. Um programa com poses de ferramenta que a simulação da matéria-prima assinala como "not judged" (não avaliado) não passou numa verificação de segurança. Consulte [Verificações](@/guide/multi-axis/checks.md).

## Receita: um bloco de três lados, 3+1

Numa máquina com uma mesa da máquina rotativa de eixo A (por exemplo, o ficheiro do Tormach microARC 4).

1. Fixe o bloco no eixo rotativo e coloque a deslocação do zero peça na linha de centro deste.
2. Op 1: bolsão 2D ou faceamento no topo, sem inclinação (A0).
3. Op 2: copie-a, assinale **Tilted plane (3+2)**, A = 90, B = 0, e defina a origem do plano no ponto sobre essa face.
4. Op 3: o mesmo com A = -90.
5. Execute cada operação e depois Post.

Numa mesa da máquina com um único eixo A, esta opção de plano inclinado do CamCraft alcança ângulos A de -90 a 90 graus. Para alcançar a face oposta, utilize uma segunda preparação com o alinhamento de peça **Flip over X**. Utilize operações planas sem plano inclinado nessa preparação alinhada; a combinação do alinhamento da preparação com um plano inclinado é recusada.

## Receita: um furo em ângulo, 3+2

A operação Drill (furação) do CamCraft não tem inclinação, por isso um furo fora da vertical é cortado como um círculo: numa máquina com cabeça inclinável, adicione uma operação **Circular** (um bolsão circular em torno de um centro e um raio declarados), assinale **Tilted plane (3+2)**, ajuste A e B para que o eixo da ferramenta siga ao longo do furo, defina a origem do plano no ponto de entrada do furo e defina a profundidade. Um ciclo de furação em ângulo não está implementado.

## Não implementado

- Ciclos de furação inclinados.
- A avaliação de um programa inclinado na simulação da matéria-prima: um programa com poses de ferramenta é assinalado expressamente como "not judged" (não avaliado), em vez de ser avaliado como se a ferramenta estivesse na vertical. As verificações de alcance e do encabadouro acima continuam a ser executadas.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
