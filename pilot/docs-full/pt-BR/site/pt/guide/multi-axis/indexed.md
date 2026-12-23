+++
title = "Trabalho indexado: 3+1 e 3+2"
description = "Gire o eixo rotativo até um ângulo fixo e depois faça o corte com operações comuns de 3 eixos."
weight = 2
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/indexed.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

O trabalho indexado mantém os eixos rotativos parados enquanto a ferramenta corta. A ferramenta ou a peça é mantida em uma única orientação durante toda a operação, de modo que o corte em si é um trabalho comum de 3 eixos. Use-o para várias faces de uma peça em uma única preparação, para alcançar uma face angulada e para usar ferramentas mais curtas em recursos profundos.

O CamCraft tem um único controle na interface para os dois tipos: o grupo **Tilted plane (3+2)** em uma operação plana. Não é um modo de máquina separado.

## Como configurar

1. Monte um arquivo de máquina com o eixo rotativo de que você precisa (consulte a [lista de máquinas fornecidas](@/guide/multi-axis/_index.md)).
2. Adicione uma operação plana. Estas aceitam a inclinação: Face, 2D Contour, 2D Pocket, Slot, Trace, 2D Adaptive, Offset 2D, Engrave, 2D Chamfer e Circular. Drilling, as operações 3D e de eixos múltiplos, o torneamento, Trochoidal Slot, Probe e Plasma não têm essa opção.
3. Nas propriedades dela, marque **Tilted plane (3+2)**. Defina **Tool axis A** e **Tool axis B** (graus) e a **Plane origin** X, Y e Z (o ponto no qual o plano de corte é ancorado, em mm no sistema global). A é limitado a -90..90 e B a -180..180 na criação do comando; qualquer outro valor é recusado. C fica a cargo da máquina.
4. Todos os movimentos da operação mantêm essa mesma orientação. As seleções, os deslocamentos e os limites da operação são lidos no plano inclinado, com os eixos X e Y do próprio plano.

Cada operação tem sua própria inclinação, portanto uma única preparação pode conter várias indexações: defina uma inclinação diferente em cada operação. Alterar a inclinação é uma edição de parâmetro comum, que pode ser desfeita.

**3+1** é uma inclinação com A definido e B em zero em uma máquina com uma mesa da máquina no eixo A (`doosan-dnm.mch`, `haas-vf2-hrt210.mch`, `tormach-770mx-microarc4.mch`). **3+2** define A e B em uma máquina com dois eixos rotativos (`tilthead.mch`).

## O deslocamento de ponto zero em cada indexação

Em uma máquina com eixo rotativo na mesa da máquina, o deslocamento de ponto zero é posicionado no referencial da preparação, e o pós-processador indexado gira a mesa da máquina em torno da linha de centro do eixo rotativo. `tormach.cps` e `haas.cps` escrevem sua trajetória inclinada no referencial indexado, portanto Y0 e Z0 do deslocamento de ponto zero devem estar na linha de centro de A; cada um informa isso em uma nota na primeira indexação. A verificação do giro de indexação parte da mesma premissa: a origem do sistema de coordenadas da peça (WCS) fica na linha do eixo rotativo. Uma preparação cuja origem do sistema de coordenadas da peça está em outro lugar (um primeiro lado com o ponto zero da peça no topo da matéria-prima) informa a distância da origem ao pivô, e a verificação mede a partir dali ([Giro de indexação](@/guide/multi-axis/checks.md#index-swing)).

A forma como uma indexação é pós-processada depende do pós-processador:

- `tormach.cps` escreve somente A, como `G0 A..`, após uma retirada até o Z seguro da máquina, no início de uma seção. Em uma face indexada, ele não escreve nenhuma palavra A em um movimento de corte. Ele recusa uma inclinação em B ou C, um A além do curso declarado, um arco sob inclinação (uma trajetória inclinada é feita de cordas), um movimento que gire A e não seja um `G0` / `G1` reto, e uma inclinação em uma máquina sem eixo A em torno de X. Um A que gira dentro de uma operação é escrito em `G93` (consulte [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md)).
- `haas.cps` escreve A da mesma forma, como `G53 G0 Z` até o Z seguro da máquina e depois `G0 A..` sozinho, no início de uma seção, com `M11` antes e `M10` depois quando a opção **Use rotary brake codes** está ativada. Ele retorna A para 0 no fim do programa. Ele recusa uma inclinação em B ou C, um A além do curso declarado, um arco, um ciclo fixo ou um movimento de apalpador em um A indexado ou que gire A, um A que gira dentro de uma operação em uma máquina que não declara nenhuma velocidade para o eixo A, e uma inclinação em uma máquina sem eixo A em torno de X. Um A que gira dentro de uma operação é escrito em `G93` (consulte [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md)).
- `fanuc.cps` e `doosan-dnm.cps` com `machine.rtcp` verdadeiro ativam `G43.4` e escrevem os ângulos (consulte [Máquinas, cinemática e TCP](@/guide/multi-axis/machines-and-tcp.md)).
- `mach4.cps` suporta trabalho indexado AC do tipo mesa-mesa (duas rotações na mesa da máquina) com dados de pivô medidos. Ele recusa movimento rotativo simultâneo. Use o berço basculante (trunnion) de exemplo somente depois de substituir suas dimensões inventadas por valores medidos.
- Os outros pós-processadores recusam a inclinação.

## Um DXF em uma preparação 3+2

Quando uma segunda preparação recebe a matéria-prima do modelo e a gira com um alinhamento de peça (por exemplo, A -90), a antiga face superior da matéria-prima fica de lado. `import_dxf` nessa preparação coloca o perfil no plano superior da própria preparação: a altura é o Z mais alto da matéria-prima girada no referencial da preparação, que é o topo da matéria-prima mostrado por `get_job`. O plano deve ser horizontal no referencial da preparação, portanto a rotação é somente em torno de Z. A origem XY e a rotação em torno de Z são as da matéria-prima antes do alinhamento, portanto o alinhamento não move o perfil. Uma matéria-prima do modelo que está inclinada sem um alinhamento que explique a inclinação, e uma matéria-prima sem topo finito, são recusadas, e a mensagem as identifica pelo nome. `import_svg`, `insert_text` e `insert_outline_text` indicam o mesmo motivo quando a matéria-prima não tem topo plano. Uma matéria-prima em pé e cada preparação simples de 3 eixos mantêm seu posicionamento.

## O que é verificado

- A verificação da máquina no pós-processamento: uma inclinação em uma máquina que não declara nenhum eixo rotativo basculante, um ângulo fora do curso de um eixo rotativo e uma orientação que o único eixo rotativo da máquina não consegue alcançar são, cada um, identificados pelo nome e bloqueiam o pós-processamento.
- A correção de raio da fresa no lado do comando não funciona em um 2D Contour inclinado: escolha **In computer**.
- O encabadouro da ferramenta e o porta-ferramenta contra a peça e os dispositivos de fixação da peça ao longo dos movimentos inclinados.
- O giro de indexação: consulte [Verificações](@/guide/multi-axis/checks.md).

![Exemplo inseguro de faceamento indexado no CamCraft com avisos de invasão (gouge) sobre uma peça retangular](../../../images/guide/op-indexed-3plus2.png)

**Exemplo inseguro. Não faça o pós-processamento nem usine.** A captura de tela mostra uma trajetória anterior de `Indexed Face1` em `examples/guide-multiaxis.camproj`. Ela mostra **30 avisos de invasão (gouge)**, onde a fresa invade a superfície acabada protegida, e **1 aviso de primeiro deslocamento rápido baixo**. Após uma troca de ferramenta, o primeiro deslocamento rápido pode cruzar qualquer região da matéria-prima. Na captura de tela, o canto mais alto está a 11.114 mm (onze vírgula cento e quatorze milímetros) da origem do plano, medidos ao longo do eixo da ferramenta inclinado, e a altura da distância de segurança é de apenas 10 mm ao longo desse eixo.

A operação salva agora define a altura da distância de segurança como 34 mm e o Top Z como 30 mm, com uma profundidade de corte de 1.5 mm. Na referência de altura da operação, o canto mais alto da matéria-prima está em 31.114 mm. O primeiro corte remove no máximo 1.114 mm de matéria-prima, e a altura da distância de segurança está acima desse canto. A trajetória regenerada ainda tem **51 avisos de invasão** onde cruza a superfície de acabamento protegida. O pós-processamento recusa o projeto enquanto esses avisos permanecerem.

Para uma preparação de usinagem, defina a altura da distância de segurança acima da matéria-prima e de todos os dispositivos de fixação da peça. Alinhe o plano inclinado e sua origem com a face desejada e depois corrija a profundidade do corte e o limite de corte para que a fresa não toque o modelo acabado protegido. Regenere a trajetória da ferramenta e confirme que não há avisos de invasão nem de colisão antes de pós-processar ou usinar. Um programa com poses de ferramenta que a simulação da matéria-prima informa como "not judged" (não avaliado) não passou por uma verificação de segurança. Consulte [Verificações](@/guide/multi-axis/checks.md).

## Receita: um bloco de três lados, 3+1

Em uma máquina com uma mesa rotativa de eixo A (por exemplo, o arquivo do Tormach microARC 4).

1. Prenda o bloco no eixo rotativo e coloque o deslocamento de ponto zero na linha de centro dele.
2. Op 1: bolsão 2D ou faceamento no topo, sem inclinação (A0).
3. Op 2: copie-a, marque **Tilted plane (3+2)**, A = 90, B = 0, e defina a origem do plano no ponto sobre essa face.
4. Op 3: o mesmo com A = -90.
5. Execute cada operação e depois use Post.

Em uma mesa da máquina com um único eixo A, esta opção de plano inclinado alcança ângulos A de -90 a 90 graus. Para alcançar a face oposta, use uma segunda preparação com o alinhamento de peça **Flip over X**. Use operações planas sem plano inclinado nessa preparação alinhada; a combinação do alinhamento da preparação com um plano inclinado é recusada.

## Receita: um furo em ângulo, 3+2

A operação Drill (furação) do CamCraft não tem inclinação, portanto o corte de um furo fora da vertical é feito como um círculo: em uma máquina com cabeçote inclinável, adicione uma operação **Circular** (um bolsão circular em torno de um centro e um raio declarados), marque **Tilted plane (3+2)**, ajuste A e B para que o eixo da ferramenta siga ao longo do furo, defina a origem do plano no ponto de entrada do furo e defina a profundidade. Um ciclo de furação em ângulo não está implementado.

## Não implementado

- Ciclos de furação inclinados.
- Avaliação de um programa inclinado na simulação da matéria-prima: um programa com poses de ferramenta é informado expressamente como "not judged" (não avaliado), em vez de ser avaliado como se a ferramenta estivesse na vertical. As verificações de alcance e de haste acima continuam sendo executadas.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Findexed.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Findexed.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
