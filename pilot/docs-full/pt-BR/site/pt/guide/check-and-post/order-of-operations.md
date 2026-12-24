+++
title = "Ordem das operações"
description = "Como sequenciar as operações de um trabalho e como o CamCraft ajuda você a verificar a ordem."
weight = 1
aliases = ["guide/order-of-operations/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/check-and-post/order-of-operations.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

A ordem de um programa é uma decisão de usinagem e é uma das principais habilidades em CAM. As mesmas operações em uma ordem diferente podem cortar mais rápido, fixar melhor, deixar um acabamento melhor ou quebrar uma ferramenta. O CamCraft faz o pós-processamento das operações na ordem em que o navegador as mostra, portanto a ordem que você escolhe é a ordem que a máquina executa.

## Princípios e seus motivos

- **Primeiro o faceamento.** O faceamento cria uma referência plana e um Z conhecido. Toda profundidade seguinte é medida a partir de uma superfície que você cortou, e não de um corte bruto de serra.
- **Desbaste antes do acabamento.** O desbaste remove a maior parte do material e deixa um sobremetal uniforme. O passe de acabamento então corta com uma carga leve e constante, o que mantém estáveis a deflexão e o desgaste da ferramenta e mantém a superfície uniforme.
- **Cortes pesados enquanto a peça está rígida.** Remova o grosso do material enquanto a matéria-prima ainda é um bloco sólido. Paredes finas, nervuras altas e saliências pequenas ficam por último, porque, quando ficam isoladas, elas flexionam, vibram e podem se mover durante o corte.
- **Primeiro as ferramentas grandes, depois as pequenas para o que as grandes deixaram.** Uma fresa grande remove material rapidamente, mas não consegue entrar em cantos apertados. Uma menor então limpa apenas o que resta, de modo que passa pouco tempo cortando e sofre menos desgaste.
- **Furos em etapas.** Primeiro faça a marcação ou o furo de centro, para que a broca comece no lugar certo; depois fure e então alargue, mandrile, rosqueie com macho ou frese a rosca. Furar antes ou depois de um bolsão no mesmo local depende da remoção de cavacos e da saída da broca: furar primeiro dá à fresa do bolsão um furo de entrada; furar depois significa que a broca encontra um fundo plano em vez de um interrompido.
- **Chanfros e rebarbação por último.** Quebre uma aresta somente depois que as faces que a formam estiverem acabadas; caso contrário, o passe seguinte deixa uma nova rebarba ou remove o chanfro.
- **Trocas de ferramenta ou agrupamento por recurso.** Fazer juntas todas as operações de uma ferramenta economiza trocas de ferramenta. Fazer juntas todas as operações de um recurso pode economizar reposicionamentos e mantém o desbaste e o acabamento desse recurso próximos no tempo. Nenhuma das duas opções vence sempre: prefira menos trocas, a não ser que a peça se mova ou esfrie entre os passes que precisam coincidir.
- **Agrupe por preparação.** Faça na primeira preparação tudo o que a segunda precisa para fixar e localizar a peça: uma face de referência limpa, uma aresta esquadrejada, um furo de localização. Consulte [Preparações](@/guide/set-up/setups.md).
- **Torneamento.** Faça o faceamento da extremidade, desbaste o exterior, faça o acabamento do exterior, abra os canais, corte a rosca e então separe a peça. Faça o trabalho interno (furação e torneamento interno) antes que a peça seja enfraquecida por canais profundos ou por um balanço longo.
- **Eixos múltiplos.** Agrupe os passes que compartilham um ângulo de inclinação ou de indexação e ordene as indexações de modo que o eixo rotativo se desloque o mínimo possível.

Estes são hábitos, não leis. Pode ser melhor fazer o acabamento de uma peça fina e longa no meio do programa, para mantê-la rígida, e um material macio pode nem precisar de um acabamento separado. Escolha de acordo com a peça que está à sua frente.

## Como o CamCraft dá suporte à ordem

### Reordenação

Arraste uma operação no navegador para movê-la, ou chame a ferramenta MCP `reorder_operation` para mover uma operação para antes ou depois de outra da mesma preparação. Os dois modos executam o mesmo comando reversível, portanto um único desfazer reverte a movimentação. Mover uma operação para uma preparação diferente é recusado: a operação pertence a uma só preparação, portanto crie-a lá.

A ordem é salva com o projeto e é a única ordem do programa. O pós-processamento a lê, assim como a simulação e o material remanescente, portanto o que você vê no navegador é o que é pós-processado e simulado. Consulte [Pós-processamento](@/guide/check-and-post/posting.md).

### As operações posteriores enxergam as anteriores

Sobre os tipos de operação em si, consulte [Operações](@/guide/operations/_index.md).

O CamCraft corta a matéria-prima progressivamente na ordem do programa, de modo que uma operação enxerga o material deixado pelas anteriores:

- **3D Pocket** tem uma opção **Rest roughing**: uma série final de níveis escalonados que corta o que os passes em nível deixaram sem remover, com metade do incremento.
- As verificações de alcance e de porta-ferramenta de **Drill** leem a superfície deixada pelas operações anteriores da preparação. Uma furação depois de um bolsão é avaliada em relação ao fundo do bolsão, e não ao topo original da matéria-prima.
- Uma nova preparação pode obter sua matéria-prima daquilo que a preparação anterior deixa, de modo que a verificação, a usinagem de material remanescente e as verificações do dispositivo de fixação da peça dessa preparação enxergam a peça usinada. Consulte [Transferir a matéria-prima para a próxima preparação](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

Por isso, mover uma operação pode mudar o que outra faz. Depois de reordenar, gere novamente as operações posteriores a ela e verifique o resultado.

### Recusas que dependem da ordem

O CamCraft recusa em vez de cortar com um programa ruim (consulte [Como ler uma recusa](@/guide/reference/refusals.md)). Algumas recusas decorrem da ordem, porque avaliam a ferramenta em relação ao material que existe naquele ponto:

- Uma broca cujo canal não alcança o fundo do furo é recusada com uma mensagem como "tool ... flute reaches ... mm - past it the shank feeds into uncut stock (a collision)" (o canal da ferramenta alcança apenas até certa medida; além desse ponto, a haste avança para dentro de matéria-prima não cortada, o que é uma colisão). Como a verificação lê a matéria-prima deixada pelas operações anteriores, mover a furação para depois de um bolsão que rebaixou a superfície pode eliminar a recusa, e movê-la para antes do bolsão pode trazê-la de volta.
- Uma haste ou um porta-ferramenta que fica no espaço livre, porque uma operação anterior da preparação removeu o material ali, não é reprovado. O CamCraft reavalia cada reprovação de haste ou de porta-ferramenta em relação ao que as operações anteriores deixaram de pé, como faz para os avanços rápidos e os mergulhos. A reprovação é mantida para um avanço rápido, um movimento inclinado e o primeiro movimento de um ciclo, e sempre que o material anterior não puder ser lido. Um porta-ferramenta sobre material que ainda está de pé continua sendo recusado.
- Um macho é avaliado pelo núcleo de sua rosca. Um macho cujo passo é grosso demais para deixar um núcleo é recusado com uma mensagem que o identifica pelo nome ("tap leaves no thread core", ou seja, o macho não deixa núcleo de rosca).

A ordem também é avaliada. Um macho ou uma fresa de rosca é verificado em relação à matéria-prima deixada pelo programa que vem antes: um furo que nenhuma operação anterior da preparação abriu com profundidade suficiente é recusado com uma mensagem que identifica esse furo ("the hole at (x, y) is not drilled yet", ou seja, o furo nessa posição ainda não foi feito pela broca). Siga a sequência: marcação, furação e depois fresamento de rosca ou macho, e use a simulação para confirmar.

Um furo passante pode sair para o espaço livre abaixo da peça. Quando a broca atravessou uma orelha até um vão, como o vão entre as duas orelhas de um garfo (clevis) ou o espaço vazio sob um balanço, o macho ou a fresa de rosca pode descer para dentro desse vão. A verificação lê o material que as operações anteriores realmente deixaram sobre o furo, e não apenas a superfície superior. A matéria-prima que nenhuma broca abriu continua sendo recusada.

### A simulação como verificação

Percorra **Simulate** passo a passo na ordem do programa antes do pós-processamento e use **Deviate** para ver onde sobrou material ou onde o programa cortou para dentro da peça. Uma ordem errada muitas vezes aparece primeiro ali: uma ferramenta fazendo corte em vazio, um passe de acabamento encontrando um ressalto espesso, uma broca entrando em matéria-prima não usinada.

## Um exemplo prático

Uma pequena chapa grossa, 80 x 50 x 20 mm, com um bolsão, quatro furos passantes e a aresta externa chanfrada. Um primeiro rascunho, na ordem em que as operações foram criadas:

| # | Operação | Ferramenta |
|---|---|---|
| 1 | Chanfro na aresta externa | Fresa de chanfrar de 90 graus |
| 2 | Bolsão (acabamento, profundidade total) | Fresa de topo de 6 mm |
| 3 | Furação de quatro furos | Broca de 8 mm |
| 4 | Faceamento do topo | fresa de faceamento de 50 mm |
| 5 | Bolsão (desbaste) | fresa de topo de 12 mm |

Depois de reordenar com o navegador (ou `reorder_operation`):

| # | Operação | Ferramenta |
|---|---|---|
| 1 | Faceamento do topo | fresa de faceamento de 50 mm |
| 2 | Bolsão (desbaste) | fresa de topo de 12 mm |
| 3 | Bolsão (acabamento) | Fresa de topo de 6 mm |
| 4 | Furação de quatro furos | Broca de 8 mm |
| 5 | Chanfro na aresta externa | Fresa de chanfrar de 90 graus |

Por que a segunda ordem é melhor:

- O faceamento passa para o início, de modo que toda profundidade posterior é medida a partir do topo já obtido pelo corte.
- O bolsão é dividido em desbaste e depois acabamento. A fresa grande faz o grosso da remoção e a pequena apenas limpa e dá o acabamento, em vez de a fresa pequena fazer tudo.
- Os furos vêm depois do bolsão, de modo que a broca não é interrompida por uma parede de bolsão em desbaste e seu alcance é verificado em relação à superfície que agora existe.
- O chanfro fica por último, depois de concluídas a face superior e as arestas do bolsão que ele quebra, para que nenhum passe posterior deixe rebarba nele.
- As ferramentas grandes trabalham primeiro, e o acabamento delicado é feito por último.

Para passar da primeira lista para a segunda, mova "Face top" (faceamento do topo) e o bolsão em desbaste para o início, depois o bolsão em acabamento e a operação com a broca, e "Chamfer outer edge" (chanfro da aresta externa) para o final. Em seguida, simule e confira o resultado antes de pós-processar.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fcheck-and-post%2Forder-of-operations.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fcheck-and-post%2Forder-of-operations.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
