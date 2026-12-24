+++
title = "Ordem das operações"
description = "Como sequenciar as operações de um trabalho e como o CamCraft ajuda a verificar a ordem."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

A ordem de um programa é uma decisão de maquinagem e é uma das principais competências em CAM. As mesmas operações numa ordem diferente podem cortar mais depressa, fixar melhor, deixar um melhor acabamento ou partir uma ferramenta. O CamCraft faz o pós-processamento das operações pela ordem em que o navegador as mostra, pelo que a ordem que escolher é a ordem que a máquina executa.

## Princípios e respetivos motivos

- **Primeiro o faceamento.** O faceamento cria uma superfície de referência plana e um Z conhecido. Todas as profundidades seguintes são medidas a partir de uma superfície que cortou, e não de um corte em bruto de serra.
- **Desbaste antes do acabamento.** O desbaste remove a maior parte do material e deixa um sobre-metal uniforme. O passe de acabamento faz então um corte com uma carga leve e constante, o que mantém estáveis a deflexão e o desgaste da ferramenta e a superfície uniforme.
- **Cortes pesados enquanto a peça está rígida.** Remova o grosso do material enquanto a matéria-prima ainda é um bloco sólido. As paredes finas, as nervuras altas e as saliências pequenas ficam para o fim, porque, quando ficam isoladas, fletem, vibram e podem mover-se durante o corte.
- **Primeiro as ferramentas grandes, depois as pequenas para o que as grandes deixaram.** Uma fresa grande remove material rapidamente, mas não consegue entrar em cantos apertados. Uma mais pequena limpa então apenas o que resta, pelo que passa pouco tempo a cortar e sofre menos desgaste.
- **Furos por etapas.** Faça primeiro a marcação ou o furo de centro, para que a broca comece no sítio certo; depois fure e, em seguida, alargue com alargador, mandrile, rosque com macho ou frese a rosca. Furar antes ou depois de um bolsão no mesmo local depende da remoção das aparas e da saída da broca: furar primeiro dá à fresa do bolsão um furo de entrada; furar depois significa que a broca encontra um fundo plano em vez de um interrompido.
- **Chanfros e rebarbagem no fim.** Quebre uma aresta só depois de as faces que a formam estarem acabadas; caso contrário, o passe seguinte deixa uma nova rebarba ou remove o chanfro.
- **Trocas de ferramenta ou agrupamento por elemento.** Fazer juntas todas as operações de uma ferramenta poupa trocas de ferramenta. Fazer juntas todas as operações de um elemento pode poupar reposicionamentos e mantém o desbaste e o acabamento desse elemento próximos no tempo. Nenhuma das opções ganha sempre: prefira menos trocas, a não ser que a peça se mova ou arrefeça entre os passes que têm de coincidir.
- **Agrupe por preparação.** Faça na primeira preparação tudo o que a segunda precisa para fixar e localizar a peça: uma face de referência limpa, uma aresta esquadrada, um furo de localização. Consulte [Preparações](@/guide/set-up/setups.md).
- **Torneamento.** Faça o faceamento do topo, o desbaste do exterior, o acabamento do exterior, abra os canais, corte a rosca e depois separe a peça. Faça os trabalhos interiores (furação e torneamento interior) antes de a peça ficar enfraquecida por canais profundos ou por um grande balanço.
- **Eixos múltiplos.** Agrupe os passes que partilham um ângulo de inclinação ou de indexação e ordene as indexações de modo que o eixo rotativo se desloque o mínimo possível.

Isto são hábitos, não leis. Numa peça fina e comprida pode ser preferível fazer o acabamento a meio do programa, para a manter rígida, e um material macio pode nem precisar de um acabamento separado. Escolha em função da peça que tem à sua frente.

## Como o CamCraft apoia a ordem

### Reordenação

Arraste uma operação no navegador para a mover, ou chame a ferramenta MCP `reorder_operation` para mover uma operação para antes ou depois de outra da mesma preparação. As duas formas executam o mesmo comando anulável, pelo que basta anular uma vez para reverter a movimentação. Mover uma operação para uma preparação diferente é recusado: a operação pertence a uma só preparação, por isso crie-a lá.

A ordem é guardada com o projeto e é a única ordem do programa. O pós-processamento lê-a, tal como a simulação e o material remanescente, pelo que o que vê no navegador é o que é pós-processado e simulado. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).

### As operações posteriores veem as anteriores

Sobre os tipos de operação propriamente ditos, consulte [Operações](@/guide/operations/_index.md).

O CamCraft faz o corte da matéria-prima progressivamente pela ordem do programa, de modo que uma operação vê o material deixado pelas anteriores:

- **3D Pocket** tem uma opção **Rest roughing**: uma série final de níveis escalonados que faz o corte do que os passes por níveis deixaram por remover, com metade do incremento.
- As verificações de alcance e de porta-ferramenta de **Drill** leem a superfície deixada pelas operações anteriores da preparação. Uma furação depois de um bolsão é avaliada em relação ao fundo do bolsão, e não ao topo original da matéria-prima.
- Uma nova preparação pode obter a sua matéria-prima daquilo que a preparação anterior deixa, pelo que a verificação, a maquinagem de material remanescente e as verificações do dispositivo de fixação da peça dessa preparação veem a peça maquinada. Consulte [Transferir a matéria-prima para a preparação seguinte](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Por isso, mover uma operação pode alterar o que outra faz. Depois de reordenar, volte a gerar as operações posteriores a ela e verifique o resultado.

### Recusas que dependem da ordem

O CamCraft prefere recusar a fazer o corte com um mau programa (consulte [Como ler uma recusa](@/guide/reference/refusals.md)). Algumas recusas decorrem da ordem, porque avaliam a ferramenta em relação ao material que existe nesse ponto:

- Uma broca cujo canelado não alcança o fundo do furo é recusada com uma mensagem como "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (o canelado da ferramenta alcança apenas até certa medida; para além desse ponto, o encabadouro entra em avanço em matéria-prima não cortada, o que é uma colisão). Como a verificação lê a matéria-prima deixada pelas operações anteriores, mover a furação para depois de um bolsão que rebaixou a superfície pode eliminar a recusa, e movê-la para antes do bolsão pode fazê-la regressar.
- Um encabadouro ou um porta-ferramenta que está no espaço livre, porque uma operação anterior da preparação removeu o material ali, não é reprovado. O CamCraft reavalia cada reprovação de encabadouro ou de porta-ferramenta em relação ao que as operações anteriores deixaram de pé, tal como faz para os avanços rápidos e os mergulhos. A reprovação mantém-se para um avanço rápido, um movimento inclinado e o primeiro movimento de um ciclo, e sempre que não seja possível ler o material anterior. Um porta-ferramenta sobre material que ainda está de pé continua a ser recusado.
- Um macho de roscar é avaliado pelo núcleo da sua rosca. Um macho cujo passo é demasiado grande para deixar um núcleo é recusado com uma mensagem que o identifica pelo nome ("tap leaves no thread core", ou seja, o macho não deixa núcleo de rosca).

A ordem também é avaliada. Um macho de roscar ou uma fresa de roscar é verificado em relação à matéria-prima deixada pelo programa que o precede: um furo que nenhuma operação anterior da preparação abriu com profundidade suficiente é recusado com uma mensagem que identifica esse furo ("the hole at (x, y) is not drilled yet", ou seja, o furo nessa posição ainda não foi aberto pela broca). Siga a sequência marcação, furação e depois fresagem de rosca ou roscagem com macho, e utilize a simulação para confirmar.

Um furo passante pode sair para o espaço livre por baixo da peça. Quando a broca atravessou uma orelha até um vão, como o vão entre as duas orelhas de uma forquilha (clevis) ou o espaço vazio sob uma parte em balanço, o macho de roscar ou a fresa de roscar pode descer para dentro desse vão. A verificação lê o material que as operações anteriores realmente deixaram sobre o furo, e não apenas a superfície superior. A matéria-prima que nenhuma broca abriu continua a ser recusada.

### A simulação como verificação

Percorra **Simulate** passo a passo pela ordem do programa antes do pós-processamento e utilize **Deviate** para ver onde ficou material por remover ou onde o programa fez um corte para dentro da peça. Uma ordem errada revela-se muitas vezes primeiro aí: uma ferramenta a fazer corte em vazio, um passe de acabamento a encontrar um ressalto espesso, uma broca a entrar em matéria-prima não cortada.

## Um exemplo prático

Uma pequena chapa grossa, 80 x 50 x 20 mm, com um bolsão, quatro furos passantes e a aresta exterior chanfrada. Um primeiro esboço, pela ordem em que as operações foram criadas:

| # | Operação | Ferramenta |
|---|---|---|
| 1 | Chanfro na aresta exterior | Fresa de chanfrar de 90 graus |
| 2 | Bolsão (acabamento, profundidade total) | Fresa de topo de 6 mm |
| 3 | Abrir quatro furos à broca | Broca de 8 mm |
| 4 | Faceamento do topo | fresa de faceamento de 50 mm |
| 5 | Bolsão (desbaste) | fresa de topo de 12 mm |

Depois de reordenar com o navegador de operações (ou `reorder_operation`):

| # | Operação | Ferramenta |
|---|---|---|
| 1 | Faceamento do topo | fresa de faceamento de 50 mm |
| 2 | Bolsão (desbaste) | fresa de topo de 12 mm |
| 3 | Bolsão (acabamento) | Fresa de topo de 6 mm |
| 4 | Abrir quatro furos à broca | Broca de 8 mm |
| 5 | Chanfro na aresta exterior | Fresa de chanfrar de 90 graus |

Porque é que a segunda ordem é melhor:

- O faceamento passa para o início, pelo que todas as profundidades posteriores são medidas a partir do topo já obtido pelo corte.
- O bolsão é dividido em desbaste e depois acabamento. A fresa grande faz o grosso da remoção e a pequena apenas limpa e dá o acabamento, em vez de ser a fresa pequena a fazer tudo.
- Os furos vêm depois do bolsão, pelo que a broca não é interrompida por uma parede de bolsão em desbaste e o seu alcance é verificado em relação à superfície que agora existe.
- O chanfro fica para o fim, depois de concluídas a face superior e as arestas do bolsão que ele quebra, para que nenhum passe posterior deixe rebarba nele.
- As ferramentas grandes trabalham primeiro, e o acabamento delicado é feito no fim.

Para passar da primeira lista para a segunda, mova "Face top" (faceamento do topo) e o bolsão em desbaste para o início, depois o bolsão em acabamento e a operação com a broca, e "Chamfer outer edge" (chanfro da aresta exterior) para o fim. Em seguida, simule e verifique o resultado antes de pós-processar.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
