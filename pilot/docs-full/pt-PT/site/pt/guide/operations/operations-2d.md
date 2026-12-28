+++
title = "Operações de fresagem 2D"
description = "Uma secção para cada tipo de fresagem 2D e de furação: para que serve, as suas principais definições e predefinições, o que seleciona e as recusas que é mais provável encontrar."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência para os tipos dos grupos **Milling 2D** e **Drilling** do friso de [operações](@/guide/operations/_index.md) (consulte [Apalpação](@/guide/operations/operations-probing.md) sobre o tipo Sonda). Sobre os próprios separadores e o que um clique seleciona, consulte essa página; sobre o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas num documento em polegadas), e os avanços em mm/min (in/min). As predefinições abaixo são os valores com que começa uma operação recém-criada: avanço 1200, avanço de mergulho 300, fresagem a puxar ativada, altura da distância de segurança 25 acima do topo da matéria-prima, topo no topo do modelo, fundo no fundo do modelo, profundidade de corte 5, passo lateral 3 e, quando o tipo tiver um, um plano de retirada 10 acima do topo da matéria-prima. Uma operação cujo tipo foi alterado mantém os números que já tinha. Bolsão, Adaptativo 2D e Deslocamento 2D dimensionam a sua hélice de entrada em 0.4 x o raio da ferramenta quando são criados com uma ferramenta.

Todos os tipos verificam a sua ferramenta. Faceamento, Contorno, Bolsão, Adaptativo, Deslocamento, Ranhura, Ranhura trocoidal, Circular e Mandrilagem fazem o corte com uma fresa de topo plano ou toroidal; uma Ranhura com **Floor radius** (uma ranhura de fundo redondo) faz o corte com uma fresa de ponta esférica; Traçado e Gravação aceitam qualquer fresa ou uma ferramenta em cone; V-Carve aceita apenas uma fresa de chanfrar (V-bit); Contradesmolde de ranhura aceita apenas uma fresa para ranhuras em T, para escatéis, em rabo de andorinha ou do tipo chupa-chupa. Uma ferramenta errada é recusada com uma mensagem que a identifica pelo nome ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e um documento sem nenhuma ferramenta adequada recebe a indicação de adicionar uma à biblioteca de ferramentas.

Utilize Ctrl+click para criar uma seleção de elementos a partir de várias arestas. O CamCraft aceita a primeira aresta mesmo quando essa aresta, por si só, não consegue definir uma região; **Generate** verifica a seleção completa. Uma linha Boundary (limite) ativada aceita faces e arestas, independentemente do modo de seleção da barra de ferramentas. O seu limite aberto pode conter cadeias separadas que mantêm a área entre elas. As cadeias que se cruzam, que se tocam ou ambíguas são recusadas; Contorno continua a seguir uma única cadeia de limite aberto. Os limites Include e Exclude têm de permanecer fechados. Um limite Include ou Exclude também pode ser uma cadeia fechada ou uma camada inteira de um esboço DXF posicionado. Uma cadeia aberta nesse caso é recusada com uma mensagem que a identifica pelo nome ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead") (um limite de inclusão / exclusão tem de ser fechado; as seleções formam uma cadeia aberta; utilize-a como limite aberto).

Um limite restringe a trajetória ou é recusado. Numa operação de desbaste como Bolsão 2D, um Include que fique totalmente dentro da área já maquinada "adds no area, so it limits nothing" (não acrescenta área, portanto não limita nada) e é recusado, com uma mensagem que o identifica pelo nome, quando gera: para manter o corte dentro desse laço, defina-o antes como **Boundary**. Um limite visto de canto ao longo do eixo da ferramenta da operação não delimita nenhuma área aí, e é recusado quando o define. Uma trajetória do utensílio guardada antes desta regra aparece uma vez como **Stale** e é gerada novamente.

Em **Geometry > Boundary > Tool**, **Inside boundary offset** move a aresta ou o laço de face selecionado antes da contenção da ferramenta: um valor positivo expande a área para fora e um valor negativo encolhe-a. **Outside boundary offset** move apenas a parte de um limite aberto que fica do lado da matéria-prima; a aresta selecionada permanece no lugar. Por exemplo, Outside boundary offset -2 mm recolhe 2 mm para dentro os passes de corte em vazio, sem mover a aresta do lado da peça. Uma área fechada não tem lado exterior, pelo que essa definição não tem efeito nela. Os limites que se cruzam ou ambíguos continuam a ser recusados; corrija as seleções em vez de adicionar um deslocamento.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

<a id="dxf-profiles"></a>

## Perfis DXF

Um perfil DXF pertence à matéria-prima de uma preparação; não é um modelo sólido. Consulte [Posicionar um perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Uma operação 2D pode indicar o perfil como a sua origem. **Contorno 2D, Chanfro 2D, Trace, Engrave, Ranhura, Ranhura trocoidal, Bolsão 2D, 2D Adaptive e 2D Offset são gerados a partir de cadeias ou camadas selecionadas.** Os outros tipos 2D, incluindo o faceamento, recusam com uma mensagem que os identifica pelo nome e não deixam nenhuma trajetória do utensílio. Contorno 2D, Chanfro 2D, Trace e Engrave também são gerados a partir de um perfil inteiro. O chanfro exige cadeias desenhadas fechadas: um desenho aberto não indica o lado do material. Para chanfrar uma aresta aberta da peça, selecione antes essa aresta no modelo; uma aresta aberta do modelo obtém o seu lado a partir da parede por baixo dela. Contorno, Trace e Engrave também suportam cadeias abertas, com as suas próprias restrições. Um perfil inteiro é recusado como origem de Bolsão 2D, Adaptive e Offset. Em vez disso, selecione as cadeias fechadas pretendidas ou uma camada. Ranhura e Ranhura trocoidal exigem um contorno de ranhura ou uma linha de centro selecionados, não o perfil inteiro. Uma operação faz o corte de uma cadeia: crie uma operação para cada ranhura de uma camada. Uma linha de centro pode ser reta ou curva (linhas e arcos tangentes, consulte Ranhura abaixo). Uma cadeia fechada é sempre lida como um contorno de ranhura, nunca como uma linha de centro. O contorno por fio (Wire Contour), fora do grupo de fresagem, suporta uma cadeia fechada selecionada, sujeita às respetivas verificações de fio e de matéria-prima. Um perfil não tem topo nem fundo de modelo: utilize referências de altura da matéria-prima ou fixas. As operações 3+2 inclinadas em perfis são recusadas.

No [Chanfro 2D](#2d-chamfer), uma cadeia desenhada não dá permissão para chanfrar uma peça a conservar. A verificação de sobreposição de toda a seleção utiliza as regiões amostradas, com a margem de curva e de grelha descrita abaixo. Não é um teste exato de interseção das curvas originais. As cadeias idênticas e as cadeias aninhadas que partilham um limite também são recusadas. Estas verificações são aplicadas antes da geração em todos os deslocamentos da ponta e lados do material, incluindo Auto. Continuam a ser aceites as regiões amostradas separadas, as estritamente aninhadas, as que se tocam numa aresta e as que se tocam num ponto, sujeitas às verificações de lado, de ferramenta e de folga do deslocamento abaixo. As curvas analiticamente aninhadas que estejam mais próximas entre si do que o seu erro de amostragem podem ter limites amostrados que se cruzam e ser recusadas. Pequenos efeitos de aliasing da grelha também podem transformar um toque real numa recusa por limites coincidentes; isto não é uma garantia de que todos os toques verdadeiros ou todas as curvas aninhadas serão gerados.

## Sobre-metal no fundo

Em **Heights**, no **Face**, **Contorno 2D** ou **Bolsão 2D**, defina **Sobre-metal no fundo** para ajustar o último nível de corte. Um valor positivo deixa material acima de **Bottom Z** ou **Cut Z**. Um valor negativo corta abaixo dessa altura onde as verificações da peça, da matéria-prima e do dispositivo de fixação da peça o permitirem. Zero mantém os níveis de corte habituais. **Stock to leave** continua a definir o sobre-metal radial nas paredes. O CamCraft recusa um último nível igual ou superior ao **Top Z** da operação. Para um sobre-metal de **Face** diferente de zero, ative **Stage down to Cut Z** e defina **Top Z** e **Stepdown**. **Top Z** dá ao CamCraft um limite explícito para o último corte. Para um **Face** de plano único sem **Top Z**, deixe **Sobre-metal no fundo** em zero.

Os projetos e as receitas de corte mais antigos sem **Sobre-metal no fundo** guardado são carregados com zero. Uma biblioteca que contenha qualquer sobre-metal diferente de zero utiliza a versão 2 de receita de corte. Um CamCraft mais antigo recusa a biblioteca inteira enquanto alguma receita nela tiver um sobre-metal diferente de zero. Uma biblioteca apenas com sobre-metais iguais a zero utiliza a versão 1.

## Faceamento

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vista de cima de passes de faceamento paralelos sobre o topo da matéria-prima.](../../../operation-paths.svg#Face)

**Para:** remover a matéria-prima acima da peça, normalmente a primeira operação. Um novo Faceamento corta por etapas, do topo da matéria-prima até ao topo da peça. O início e a saída são **Automatic**. No grupo **Geometry** aberto, **Pick start** ou **Pick exit** e um clique na peça ou na matéria-prima registam o ponto; o gerador ajusta-o a um canto da face. **Type X Y** parte do canto automático. Escolha o faceamento em vez de um bolsão quando a área a limpar for todo o topo da matéria-prima, e não uma região dentro da peça.

**Seleções:** não é necessária nenhuma. Por predefinição, é feito o faceamento de todo o contorno exterior da matéria-prima; as seleções limitam-no a uma área mais pequena.

Quando seleciona uma face, a legenda de alturas na janela de visualização mostra uma linha **Picked face** em **Cut**: a altura da face e a matéria-prima acima dela. A linha não altera nenhuma altura. Se a seleção não fornecer um plano, a linha indica o motivo e o que selecionar em alternativa. Por exemplo, um "open body" (corpo aberto) tem um furo na malha: repare a malha ou selecione uma face de um corpo fechado. Numa vista estreita, a linha ocupa duas linhas ou mostra apenas a altura ou a causa.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z de corte | topo do modelo + 0 (topo da matéria-prima + 0 quando não há nenhuma peça carregada) |
| Alturas | Descer por etapas até ao Z de corte (Z superior, profundidade de corte) | ativado: Z superior vazio (a partir do topo da matéria-prima), profundidade de corte 0.5 mm |
| Alturas | Sobre-metal no fundo | 0 |
| Passes | Passo lateral (espaçamento em Y) | 3 |
| Passes | Furos | Passar por cima (ou Atravessar em corte em vazio, passar por cima das ilhas; Continuar o corte a direito) |
| Passes | O passe começa em | Auto, não utilizado: as linhas vão de extremo a extremo, pelo que não há ordem de dentro para fora nem de fora para dentro |

Em **Passes**, ative **Arc turns at row ends** para arredondar as voltas entre as linhas de faceamento. Com **Arc radius = half the row spacing**, a volta é um semicírculo onde couber. Para definir um **Arc radius** mais pequeno, desmarque essa caixa de verificação. Onde houver espaço, o CamCraft une dois arcos de um quarto de círculo com um movimento reto fora da área de faceamento.

**Do not touch** está em **Geometry > Boundary > Boundaries**. Escolha **Pick protected**, selecione faces do modelo ou cadeias de arestas, depois escolha **Done** e **Apply**. **Clearance** acrescenta espaço em torno do conjunto completo da ferramenta (canelados, encabadouro e porta-ferramenta). As linhas de faceamento param antes dos itens protegidos quando todos os níveis mantêm espaço seguro; o material aí fica sem faceamento. Quando um item protegido bloqueia um ou mais níveis inferiores de faceamento, de modo que a face pararia acima de **Cut Z**, o CamCraft recusa a operação com uma mensagem que indica o nome (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`), em vez de parar antes apenas com uma nota. Quando nenhum nível tem espaço seguro para o faceamento, o CamCraft recusa com `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Os itens protegidos permanecem realçados enquanto a operação está selecionada.

**O maior passo lateral.** Um faceamento recusa um passo lateral maior do que a largura que a respetiva ferramenta limpa numa linha: ficaria uma nervura entre duas linhas. Uma fresa de topo limpa o seu diâmetro. Uma fresa toroidal limpa a sua parte plana, ou seja, o diâmetro menos dois raios de canto: uma fresa toroidal de 10 mm com raio de canto de 1 mm aceita no máximo 8 mm. Uma fresa de facejar com pastilhas intercambiáveis limpa o seu diâmetro de corte na ponta (DC) menos dois raios de ponta, e não o diâmetro maior no topo do seu corte: uma fresa de 45 graus com DC 50 e ponta de 0.8 mm aceita no máximo 48.4 mm. Um novo faceamento começa com 3 mm para qualquer ferramenta, por isso defina um passo lateral menor para uma fresa de topo de 2 mm. Um faceamento que precisa de apenas uma linha não lê o passo lateral.

**O que a parte plana não alcança.** Uma fresa toroidal ou uma fresa com ângulo de posição da aresta de corte deixa material acima de Cut Z onde a sua parte plana não chega: ao longo de uma parede, ao longo das arestas de uma face que é mais larga do que a parte plana e que precisa de uma só linha, e ao lado de um furo atravessado sem levantar. A operação fica então indicada como incompleta, e a sua nota apresenta a dimensão: a largura de uma faixa, a altura e a largura de uma crista no canto, ou a área junto aos furos. Uma fresa de topo plana não deixa nenhuma crista deste tipo.

**Recusas comuns:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (o passo lateral deixa faixas que a ferramenta não alcança; há um máximo para essa ferramenta); "staged facing needs a positive stepdown" (o faceamento por etapas precisa de uma profundidade de corte positiva); "Top Z (first cut level) is below Cut Z" (Top Z, o primeiro nível de corte, está abaixo de Cut Z); "clearance plane not above the first cut level" (o plano de distância de segurança não está acima do primeiro nível de corte); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (não é possível fazer o faceamento até Cut Z sem invadir os itens protegidos 'Do not touch').

<a id="2d-contour"></a>

## Contorno 2D

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vista superior de um perfil deslocado seguido em torno de uma parede.](../../../operation-paths.svg#Contour)

**Para:** uma parede, interior ou exterior, seguida num conjunto de níveis: perfis, saliências e furos. Escolha-o em vez de um bolsão quando só for necessário cortar a parede.

**Seleções:** faces ou cadeias de arestas fechadas para a parede; uma cadeia aberta pode ser adicionada como um limite aberto.

**A página Contour.** O Contorno 2D tem uma página de uma coluna, sem separadores. Uma faixa de estado no topo apresenta uma palavra de estado: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** ou **Blocked**. Por baixo, seis grupos recolhíveis contêm as definições: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** e **Accuracy and output**. Um grupo recolhido apresenta um resumo de uma linha com os seus valores, e um grupo com um problema apresenta uma marca de aviso. Cada linha de altura (**Clearance**, **Retract**, **Top**, **Bottom**) apresenta por baixo o seu resultado como o Z na deslocação do zero peça da preparação; quando não é possível afirmar um Z da deslocação do zero peça (um sistema de coordenadas da peça (WCS) rodado, invertido ou com a peça no fuso), apresenta o Z global e indica o motivo. **Generate**, **Apply** e **Close** estão no rodapé da página; **Rename**, **Clear toolpath**, **Discard edits** e **Delete operation** estão no menu de mais opções da página.

**Finish in this operation** (grupo Passes) faz o corte de uma sequência de acabamento após o passe de desbaste. Desativada, a operação não tem registo de acabamento. Ativada, começa com um **Finish allowance** (`A`) de 0.25 mm (a camada radial de material que fica por cima de **Stock to leave** `S` e que os passes de acabamento removem), **Finishing passes** (`N`) 1 (1 a 64) e **Spring passes** 0 (0 a 4).

- **Faixas radiais:** a faixa de desbaste faz o corte em `S + A`, cada passe de acabamento `i` (`1..=N`) corta em `S + A * ((N - i) / N)`, de modo que o último passe de acabamento chega a `S`, e cada passe de repasse repete essa trajetória final da parede em `S`. O **Stock to leave** (`S`) final permanece na parede e no fundo. Por exemplo, `S = 0` mm, `A = 0.30` mm, `N = 2` e `1` passe de repasse resultam nos sobre-metais por faixa `0.30, 0.15, 0, 0` mm: a faixa de desbaste deixa `0.30` mm, o passe de acabamento 1 deixa `0.15` mm, o passe de acabamento 2 corta até `0` mm (`S`) e o passe de repasse repete essa trajetória da parede em `0` mm. Com `S = 0.10` mm e os mesmos `A`, `N` e passe de repasse, cada faixa fica `0.10` mm maior (`0.40, 0.25, 0.10, 0.10`) e restam `0.10` mm de sobremetal a deixar; o sobre-metal de acabamento `A` é o material entre a faixa de desbaste e `S`, não o sobremetal final.
- **Avanço de acabamento:** quando ativado, **Override finish feed** (grupo Tool) copia o **Feed** atual para **Finish feed** e depois mantém-no independente de edições posteriores de **Feed**; ao desmarcá-lo, os passes de acabamento e de repasse voltam a herdar **Feed**. A substituição permanece na operação enquanto a sequência está desativada.
- **Entradas e saídas, retiradas e recusas:** cada faixa reutiliza as definições de entrada e saída da operação e faz a retirada até ao plano de distância de segurança entre as faixas radiais. Aplicam-se as restrições existentes da correção de raio da fresa (G41/G42) e, se não for possível fazer um corte limpo numa faixa posterior, a operação é recusada com indicação do nome dela.
- **Quando usar uma operação separada:** use operações separadas de desbaste e de acabamento quando o acabamento precisar de uma ferramenta ou estratégia de entrada diferente, e use um passe de acabamento separado de **Bolsão 2D** para a limpeza da área do bolsão, em vez de repetir uma trajetória de limpeza de área. Apply envia os valores através da mesma edição anulável que o MCP, e um valor inválido é recusado com indicação do nome.

Num perfil DXF posicionado, cada cadeia de esboço aberta tem a escolha **Centerline**, **Left** ou **Right** em **Per-chain overrides**. Left e Right colocam o centro da ferramenta a uma distância da cadeia igual a um raio da fresa mais **Stock to leave**. A primeira primitiva da cadeia, pela ordem de importação, define a direção da cadeia. As entidades diretas precedem os INSERTs expandidos; os itens do próprio bloco precedem os INSERTs aninhados. O espelhamento é aplicado antes desta escolha. Primitivas com direções misturadas não têm uma única direção desenhada, por isso verifique as extremidades indicadas (início e fim) e a pré-visualização. Left e Right usam essa direção depois de **Reverse**; alterar a definição climb da operação muda a direção de corte, não o lado físico escolhido. Centerline mantém o percurso existente sobre a cadeia. Uma escolha explícita de Left/Right tem precedência sobre a definição Side da operação para essa cadeia. As cadeias de esboço fechadas mantêm as escolhas Auto, Inside e Outside.

Voltar a selecionar a geometria ou mudar a origem remove as escolhas Left/Right herdadas que se aplicam a cadeias que já não estão selecionadas; Undo restaura a origem e as respetivas escolhas em conjunto. Linhas antigas e inativas de Inside/Outside ou Reverse não têm efeito. Uma linha Left/Right indicada explicitamente tem de referir uma cadeia aberta selecionada; caso contrário, é recusada com indicação do nome, inclusive depois de abrir um projeto. Se não for possível ler o perfil selecionado, o CamCraft mantém as escolhas do perfil e comunica o erro de leitura, em vez de as apagar sem avisar.

O MCP usa a mesma definição em `set_operation_geometry`: uma seleção `sketch_chain` pode conter `"side":"left"` ou `"side":"right"`, com `"reverse":true` opcional. Omita `side`, ou indique `null`, para uma linha de centro aberta. Para uma cadeia de esboço aberta, `list_features` devolve `drawn_start` e `drawn_end` em coordenadas globais. Escolha Left/Right olhando de `drawn_start` em direção a `drawn_end` e depois aplique Reverse. Os dois campos são nulos para uma cadeia fechada. Os campos mais antigos `start` e `end` mantêm a ordem canónica para os clientes existentes e para o percurso inalterado de linha de centro sem lado definido; não identificam a direção do desenho. Inside/Outside numa cadeia aberta e Left/Right numa cadeia fechada são recusados com indicação do nome da cadeia. Estas escolhas por cadeia não alteram os controlos de lado do material de **Boundaries** nem se aplicam a 2D Chamfer.

Uma cadeia de esboço com lado definido que toca em si própria, volta sobre o próprio traçado ou tem um offset dobrado sobre si é recusada com indicação do nome da cadeia. À profundidade de corte, o percurso principal, o mergulho, as entradas e saídas e os respetivos prolongamentos têm de ficar afastados das paredes fechadas selecionadas e das paredes abertas com lado definido por uma distância igual ao raio da fresa mais **Stock to leave**. A margem de raspagem é o menor valor entre 0.01 mm e metade desse offset; o contacto real continua a causar recusa. Uma entrada ou saída que cruza outro troço dessa parede é recusada mesmo em trabalhos só com matéria-prima. As trajetórias de cadeias fechadas também são verificadas contra as paredes abertas com lado definido, incluindo a altura do topo de origem destas quando é levada para o corte. A recusa indica a parede e a cadeia que está a ser cortada, ou refere que se trata de um grupo quando vários contornos fechados são cortados num único passe. As linhas de centro abertas sem lado definido não são paredes e mantêm o movimento solicitado, mas os seus cortes finais também têm de ficar afastados de uma parede com lado definido na mesma operação. Use uma operação de linha de centro separada para um cruzamento intencional. Sem nenhuma cadeia aberta com lado definido, o comportamento existente não se altera. As linhas de centro sem lado definido também mantêm as mensagens de recusa existentes. As pontes de fixação e as seleções de início/saída na origem também são recusadas para esse percurso. As verificações existentes de correção no comando/de desgaste em cadeias abertas continuam a aplicar-se; as entradas e saídas, os níveis de profundidade, as entradas no material e as ligações mantêm o comportamento existente. Inspecione a pré-visualização e a trajetória gerada antes de pós-processar.

Estas verificações de parede adicionais utilizam aproximações por cordas, não a distância exata à curva. Os arcos CL pedem uma flecha de corda de 0.001 mm; as amostras de cadeias DXF pedem 0.0001-0.0005 mm, consoante a tolerância da operação. Cada amostrador limita um arco a 1024 segmentos. Quando esses erros pedidos são atingidos, a distância de segurança real pode ser cerca de 0.0015 mm inferior ao resultado amostrado, para além da margem de rasamento. Num arco muito grande, os limites do amostrador podem tornar as suas cordas menos precisas. A verificação exige então uma distância de segurança maior, pelo que este limite continua válido. Um arco de entrada vertical (XZ ou YZ) pode ser recusado logo acima do material, até duas vezes o seu próprio erro de corda. Se as cordas de uma cadeia aberta com lado definido forem demasiado imprecisas para verificar o seu próprio percurso, a cadeia é recusada com indicação do nome. Divida essa curva em arcos mais curtos. Uma cadeia fechada não é recusada só por isso, apenas quando um corte com lado definido se aproxima dela.

Alterar a geometria importada, as camadas ou a ordem de desenho num desenho de origem torna desatualizada uma operação que tenha uma cadeia Left/Right. Isto inclui cadeias que não selecionou e alterações que mantêm todos os ID de cadeia. Gere a operação novamente.

Com **Do not touch**, a pré-visualização continua a mostrar o percurso nominal. A pré-visualização lê os itens protegidos para coincidir com a decisão da geração; Generate verifica a trajetória de corte que resta depois de as áreas protegidas a recortarem. Numa preparação com uma deslocação do zero peça inclinada, a pré-visualização pode mostrar um percurso que Generate recusa.

| Grupo | Definição | Predefinição |
|---|---|---|
| Geometria | Lado | Auto (Inside, Outside); Auto pode resultar em Inside a partir dos anéis selecionados, e indica-o |
| Alturas | Retirada (entre passes) | topo da matéria-prima + 10 |
| Alturas | Profundidade de corte | 5 |
| Alturas | Sobre-metal no fundo | 0 |
| Passes | Sobremetal a deixar | 0 |
| Passes | Quantidade / largura / altura das pontes de fixação | 0 / 5 / 1 |
| Entrada no contorno / saída do contorno | Entrada/saída | Linear, comprimento 8 (None, Arc, Tangential, Perpendicular) |
| Entrada no contorno / saída do contorno | Entrada | Plunge, raio da hélice 1 |
| Precisão e saída | Tolerância | 0.01 |

Uma ponte de fixação não pode ser mais alta do que o corte. Com as pontes de fixação ativadas, uma altura de ponte superior à profundidade de corte (Z superior menos Z inferior) é recusada com indicação do nome, por exemplo "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (a altura da ponte é superior à profundidade de corte), pelo que o salto sobre uma ponte nunca pode subir acima do plano de distância de segurança.

**Posições das pontes de fixação.** Por predefinição, as pontes de fixação são distribuídas uniformemente em redor de cada anel fechado. Para colocar cada ponte onde o trabalho a exige, indique a posição dela como um ponto X/Y do modelo: no MCP, `edit_operation` com `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (a contagem tem de ser igual ao número de posições); o ficheiro de projeto guarda-as em `picks.tabs`, e esse ficheiro é guardado como versão 104, para que um CamCraft mais antigo o recuse em vez de espaçar as pontes uniformemente. Por enquanto, a página Contour mostra apenas a contagem de pontes. Cada posição pertence ao anel fechado mais próximo dela - selecione sobre a parede ou ao lado dela, a uma distância máxima de um diâmetro e meio da ferramenta mais o sobremetal a deixar em relação à trajetória da fresa - e é centrada aí uma ponte. Todos os anéis que a contagem de pontes dotaria de pontes - cada anel cortado abaixo do topo das pontes e, num contorno do modelo inteiro, os anéis de cada faixa de profundidade - precisam de pelo menos uma posição: um anel sem posição poderia soltar a sua peça com o corte, pelo que o contorno é recusado, e a localização da recusa assinala esse anel. Apenas um anel onde nenhuma ponte cabe permanece inteiro abaixo do topo das pontes, tal como acontece com a contagem de pontes. A recusa identifica uma ponte pelo número dela na lista. A ponte segue a mesma regra de uma ponte definida pela contagem: a largura dela mais o diâmetro da ferramenta fica por cortar abaixo do topo da ponte, com um troço mais largo onde um canto ou uma entrada ou saída o exija para manter a largura, e a ponte nunca é deslocada. Uma posição que não permita cumprir a regra é recusada com indicação do nome e nada é cortado: fora de todos os anéis, duas pontes que se sobrepõem ou se unem numa só, uma ponte mais comprida do que o seu anel, um anel não cortado abaixo do topo das pontes, uma ponte na qual outro corte entra. Por enquanto, um ponto inicial juntamente com posições indicadas, um contorno inclinado (3+2), uma origem de esboço DXF, troços abertos e itens **Do not touch** recusam posições indicadas; a seleção das posições na janela de visualização e uma lista na página Contour chegam na próxima fase.

**Side Auto num anel selecionado** analisa a peça ao nível do próprio anel. Analisa logo abaixo do topo e logo acima da base do intervalo de altura das seleções e verifica qual dos lados tem material. Por isso, o corte do rebordo de um furo cego é feito por dentro, mesmo que o fundo do furo preencha o contorno da peça visto de cima. Se os dois níveis divergirem, ou se houver material dos dois lados, o Auto recusa e a mensagem identifica o problema: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Nesse caso, defina Side manualmente. Se nenhum nível mostrar material em nenhum dos lados (uma peça de chapa), é o contorno da peça que decide.

Um anel selecionado cujo lado escolhido fica dentro da peça em todos os níveis também é recusado, em vez de fazer apenas um corte em vazio no plano superior. Por exemplo, Outside na parede de um furo: a mensagem identifica o anel, o topo da peça e a solução: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Um contorno do modelo inteiro (Contour) mantém-se inalterado. Quando um contorno do modelo inteiro deixa matéria-prima de pé entre as varreduras de dois contornos, uma nota indica o local e a altura ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). A trajetória do utensílio é a mesma; remova essa matéria-prima com um bolsão ou verifique se a parede pode permanecer de pé.

Um troço aberto selecionado numa peça é cortado no seu lado livre, deslocado do raio da ferramenta mais o sobremetal a deixar. Já para um troço selecionado na matéria-prima, **Side** escolhe o lado do deslocamento: Inside vai em direção à matéria-prima e Outside afasta-se dela. Auto afasta-se da peça; necessita de uma peça cujo lado seja inequívoco em todos os níveis. Um lado ambíguo é recusado. Inspecione a trajetória gerada antes de pós-processar. O CamCraft recusa um troço aberto cujo lado livre muda ou cujo deslocamento corta a peça a manter. Um troço com origem na peça sem material da peça ao lado mantém um percurso pela linha central, e as notas da trajetória indicam-no.

Em **Passes**, ative **Arc turns at corners** para arredondar os cantos que viram para o lado livre. Os cantos que viram para a peça permanecem vivos, e as notas da trajetória identificam-nos. **Arc radius = tool radius** é a definição automática. Desmarque-a para introduzir um **Arc radius**.

Uma entrada **Ramp** interior desce ao longo da aproximação e do anel segundo o ângulo de entrada. Um ângulo de entrada não definido significa 3 graus, independentemente do ângulo de ligação. Se não houver espaço suficiente para essa rampa, a trajetória indica a substituição feita e utiliza o avanço de afundamento. Leia as notas de entrada geradas.

Num contorno exterior, **Ramp** também desce ao longo da aproximação e do anel até cada nível. **Helix** utiliza a mesma rampa, não uma órbita em hélice; uma nota da trajetória explica a substituição uma única vez. A predefinição **Plunge** não se altera. Quando há pontes de fixação no nível, ou quando a aproximação e o anel são demasiado curtos para o ângulo de rampa, a trajetória utiliza antes um afundamento rasante na aproximação e indica o motivo. Inspecione essas notas e a descida gerada. Isto não garante uma rampa entre todos os anéis à mesma profundidade.

Uma entrada **Arc** num contorno exterior desce ao lado da parede, num arco que termina na direção do primeiro corte. O avanço rápido detém-se na **Plunge height** acima do topo da matéria-prima (2 mm por predefinição), tal como nas outras entradas. Em seguida, a ferramenta desce até ao início do arco com o avanço de afundamento. O arco completo é percorrido com o avanço de corte, incluindo a primeira parte, mais íngreme. Para tornar o arco mais lento, defina **Entry feeds > Ramp / helix / arc feed**.

Uma rampa sobre uma aproximação curva ou em arco mantém-se no espaço livre da aproximação quando a descida aí cabe, e segue pelo anel apenas quando a aproximação está vazia ou é demasiado curta. Os troços em arco da rampa são escritos como arcos helicoidais na tolerância da operação, e não como muitas cordas retas curtas; o ângulo de rampa é respeitado em ambos. Isto substitui a rampa anterior, que continuava até à parede.

Com correção no comando ou correção de desgaste (**In control (G41/G42)** ou **Wear (G41/G42)** em **Accuracy and output > Cutter compensation > Compensation**), as entradas Ramp e Helix (**Entry > Type**) ou as transições de nível (**Linking > Level to level**) são recusadas, com uma mensagem que as identifica pelo nome (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Como a rampa desce ao longo da aproximação e do anel antes de G41/G42 ser ativado, o registo de raio da fresa ou de desgaste do comando não se aplica a essa descida, e esta poderia cortar a parede acabada. Utilize uma entrada e uma transição **Plunge** ou **Arc**, ou mude para a correção **In computer**; não remova a verificação da correção para obter uma trajetória.

**Correção no comando e de desgaste num contorno aberto.** **In control** e **Wear** também funcionam num contorno aberto cujo lado do material é conhecido: uma cadeia de esboço definida como Left ou Right, um limite aberto com contenção Inside ou Outside e um troço de aresta aberto selecionado numa peça com material ao lado. Uma linha central aberta não tem parede em relação à qual deslocar e continua a ser recusada, com uma mensagem que a identifica: uma cadeia de esboço sem lado definido, um limite aberto sobre a sua linha central (contenção On) ou um troço sem material da peça ao lado. Escolha **In computer** para esses casos. A G41/G42 é ativada na aproximação e a G40 cancela-a na saída, pelo que as aproximações e saídas precisam de espaço: uma aproximação ou saída Perpendicular ou Linear com um comprimento de, pelo menos, o raio da ferramenta ou, com uma aproximação ou saída Arc ou Tangential, uma extensão **Before lead-in** e uma **After lead-out** (**Lead in / Lead out > Extensions**) de, pelo menos, o raio da ferramenta cada. Uma aproximação ou saída Linear prolonga-se para além das extremidades abertas, no espaço livre, de modo que uma ranhura aberta estreita ainda pode ter entrada e saída em faixas paralelas. As pontes de fixação, as concordâncias de canto, **Overlap past the start**, as ligações sem recuo (keep-down), as entradas Ramp e Helix (hélice) e as preparações inclinadas (3+2) continuam a ser recusadas com correção no comando ou de desgaste, tal como uma trajetória recortada por **Do not touch** e um canto interior ou arco demasiado apertado para a fresa no modo de comando.

<div class="guide-pair">

![Trajetória do utensílio de contorno 2D sem aproximação, a mergulhar diretamente no canto da peça](../../../images/guide/op-2d-lead-before.png) *Antes: com Lead definido como None, a ferramenta mergulha diretamente no contorno.*

![Trajetória do utensílio de contorno 2D com aproximação em arco de seis milímetros, a curvar tangencialmente até à parede](../../../images/guide/op-2d-lead-after.png) *Depois: a aproximação em arco entra tangencialmente a partir da zona livre de matéria-prima.*

</div>

**Recusas comuns:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (o furo é mais estreito do que a ferramenta; mude Side para Outside ou escolha uma ferramenta mais pequena); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (não é possível fazer o corte no intervalo, por ser mais estreito do que o diâmetro da ferramenta); "a Contour's open boundary must be an open chain" (o limite aberto de um contorno tem de ser uma cadeia aberta); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (a correção não acompanha essa entrada ou transição).

A operação de contorno 2D Contour aceita faces e arestas **Do not touch** (grupo Geometry, **Boundaries**). A ferramenta inteira mantém-se afastada delas nos cortes, nas aproximações e saídas, nas ligações e nos mergulhos. Um corte que não consiga manter-se afastado é recusado, com uma mensagem que o identifica pelo nome.

**Sequência de acabamento.** Com **Finish in this operation** ativado (grupo Passes), o contorno (Contour) executa uma sequência de acabamento em anéis fechados selecionados, em troços abertos selecionados e em origens de modelo inteiro e de matéria-prima. A faixa de desbaste faz o corte na sobre-espessura a deixar mais o **Finish allowance**. Em seguida, os passes de acabamento aproximam-se em partes iguais até à sobre-espessura a deixar, e cada passe de repetição faz o corte na sobre-espessura a deixar. O fundo permanece na sobre-espessura a deixar em todas as faixas. A faixa de desbaste faz o corte com **Feed**; as faixas de acabamento e de repetição usam **Finish feed**, ou Feed quando não há um valor de substituição definido, e os avanços de aproximação e saída seguem o avanço da respetiva faixa. Cada faixa é planeada de novo, com as suas próprias aproximações e saídas e os seus níveis de profundidade, e a ferramenta sobe até ao plano de distância de segurança entre as faixas. Uma faixa radial é cortada por completo, com todos os seus anéis, troços e níveis de profundidade, antes de começar a faixa seguinte. Uma faixa que não possa ser cortada faz com que a operação seja recusada, com uma mensagem que indica a faixa e a sua distância à parede, por exemplo `rough band 1 of 2 at 6.0000 mm from the wall`.

Uma única lista de seleção pode conter anéis fechados juntamente com troços abertos. Cada faixa radial faz então o corte primeiro dos seus anéis e depois dos seus troços, e a ferramenta sobe até ao plano de distância de segurança entre os dois. As pontes de fixação, os itens **Do not touch**, a correção no comando ou de desgaste, uma inclinação 3+2 e uma origem de esboço DXF são recusados com a sequência, com uma mensagem que os identifica pelo nome, e não são cortados como um único passe.

**Ponto inicial num troço aberto.** Um ponto inicial que selecione num troço aberto da peça ou da matéria-prima é considerado na extremidade do troço onde o corte começa. O ponto é um ponto do troço, não da trajetória da ferramenta. Uma seleção na outra extremidade, ao longo do troço ou num início que possa pertencer a duas extremidades é recusada, com uma mensagem que a identifica, e a recusa indica qual a extremidade a selecionar.

**As peças ilegíveis são recusadas.** Um contorno (Contour) já não comunica um corte, nem "the part is solid below it" (a peça é maciça abaixo), quando não é possível ler um corte transversal da peça a uma profundidade. As trajetórias de modelo inteiro, de peça, de geometria a evitar e de geometria selecionada são recusadas, com uma indicação expressa de que o corte transversal não pode ser lido (por exemplo, uma casca aberta ou não manifold). Um contorno exterior que fica vazio após a normalização já não é considerado livre. Repare ou volte a importar o modelo e gere novamente.

**Ferramentas sem corte ao centro.** Uma ferramenta que não corta ao centro só mergulha numa aproximação, ou de um nível para outro, onde todo o seu disco está livre da matéria-prima declarada da preparação. O CamCraft comprova isto em relação a uma cobertura conservadora da matéria-prima, ampliada pelo erro da grelha da matéria-prima (uma barra redonda inclui o arredondado real entre as cordas da grelha). Sem matéria-prima declarada, ou onde o disco se sobrepõe à cobertura, o mergulho é recusado, com uma mensagem que o identifica, e o mesmo acontece com uma matéria-prima cuja fidelidade de grelha seja desconhecida.

**Altura de início do avanço.** O grupo **Feed start** no separador Lead in / Lead out (entrada e saída do contorno), que define onde um mergulho passa de avanço rápido para avanço, só é lido pelo Contorno 2D e pelo Bolsão 2D. Qualquer outro tipo de operação recusa uma altura indicada, com uma mensagem que a identifica (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** continua a ser aceite em todos os tipos. Um projeto guardado por uma versão anterior com uma altura indicada noutro tipo é aberto com a altura lida como Auto e com uma nota de carregamento que indica a operação.

## Bolsão 2D

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vista superior de passes a limpar o interior de um bolsão.](../../../operation-paths.svg#Pocket)

**Para:** limpar o interior de uma zona fechada até um fundo, deixando as ilhas de pé. **Detect pockets / slots** na página Model encontra bolsões e cria um por linha.

**Seleções:** uma face de fundo ou uma cadeia fechada de arestas; uma cadeia aberta é recusada como limite de inclusão ou de exclusão.

Num perfil DXF, selecione cadeias fechadas ou uma camada do perfil. Uma cadeia dentro de outra cadeia selecionada do mesmo perfil é uma ilha. Cadeias de perfis diferentes nunca formam ilhas umas nas outras. Um anel selecionado de um perfil que envolva uma ilha de outro perfil também limpa essa ilha. As cadeias abertas e as cadeias parcialmente sobrepostas são recusadas quando as seleciona, com uma mensagem que as identifica. Um bolsão em cadeias DXF não aceita inclinação. Remova a inclinação. Defina as alturas a partir da matéria-prima, porque um perfil DXF não tem alturas de modelo. O 2D Adaptive e o 2D Offset aceitam as mesmas seleções.

| Separador | Definição | Predefinição |
|---|---|---|
| Passes | Estratégia | Auto (Zigzag, Waterline, Offset rings); Auto usa Waterline para um contorno exterior redondo e Zigzag nos restantes casos |
| Passes | Passo lateral | 3 |
| Passes | Sobremetal a deixar | 0 |
| Passes | Carga ideal (% de D) | cerca de 14.6 (usado por Offset rings) |
| Passes | O passe começa em | Auto (Inside, Outside); usado por Waterline e Offset rings |
| Alturas | Profundidade de corte | 5 |
| Alturas | Sobre-metal no fundo | 0 |
| Entrada no contorno / saída do contorno | Entrada | Hélice, raio 1 (Mergulho, Rampa, Arco) |

**Um passo demasiado pequeno para o programa.** O espaçamento entre passes (o passo lateral, ou o passo que **Optimal load** fornece) tem de ser de, pelo menos, 0.001 mm, o menor passo que uma coordenada pós-processada consegue mostrar. Um passo menor geraria movimentos que se arredondam para a mesma palavra; por isso, é recusado, com uma mensagem que o identifica, antes de ser criada qualquer geometria ("stepover ... mm is below the 0.001 mm posting lattice", ou "optimal-load step ...").

**Rampa sem ângulo de rampa.** Uma entrada **Ramp** sem ângulo de rampa definido desce a 3 graus ao longo do primeiro corte, nunca com maior inclinação. Onde essa rampa não cabe, é substituída por uma hélice, e a nota da trajetória indica-o. Onde também não cabe nenhuma hélice, a operação é recusada, com uma mensagem que indica o motivo ("entry refused: no ramp at the default ramp angle and no helix fits"); experimente um raio de hélice menor ou outra entrada. A entrada nunca mergulha em matéria-prima maciça em vez de fazer a rampa.

![Operação de bolsão 2D selecionada, com o painel de parâmetros Passes e a trajetória do utensílio do bolsão em vários níveis na janela de visualização](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Trajetória do utensílio de um bolsão 2D em ziguezague, com um passo lateral largo de quatro vírgula cinco milímetros a deixar um espaçamento grosseiro entre passes](../../../images/guide/op-2d-stepover-before.png) *Antes: um passo lateral maior (4.5 mm) afasta mais os passes.*

![Trajetória do utensílio de um bolsão 2D em ziguezague, com um passo lateral fino de um vírgula oito milímetros a preencher o fundo com passes densos](../../../images/guide/op-2d-stepover-after.png) *Depois: um passo lateral menor (1.8 mm) aproxima muito os passes em todo o fundo.*

</div>

<div class="guide-pair">

![Trajetória do utensílio de um bolsão 2D waterline, com entrada por mergulho vertical direto até ao fundo do bolsão](../../../images/guide/op-2d-entry-before.png) *Antes: a entrada por mergulho desce a direito ao longo de Z.*

![Trajetória do utensílio de um bolsão 2D waterline, com entrada em hélice que desce gradualmente em espiral para cada profundidade do bolsão](../../../images/guide/op-2d-entry-after.png) *Depois: a entrada em hélice desce em espiral ao longo do raio programado.*

</div>

**Pass starts at** (separador Passes) define onde começa cada nível de anéis. É a mesma opção do 2D Offset:

- **Auto** faz o corte dos anéis do meio da zona para fora. Quando a zona tem uma ilha e a sua aresta exterior fica fora da matéria-prima em toda a volta, Auto começa na aresta exterior, tal como **Outside**. Assim, um corte passante não solta a tira de matéria-prima entre a ilha e a aresta da matéria-prima.
- **Outside** começa na aresta exterior da zona e avança para dentro. Com uma contenção Outside, a aresta exterior é a aresta da matéria-prima.
- **Inside** começa na parede da ilha ou da peça e avança para fora.

Apenas as estratégias de anéis (Waterline, Offset rings) têm uma ordem de anéis. Em passes em anel em torno de uma peça, uma ligação entre anéis que não pode permanecer à profundidade sobe até ao plano **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** sobe até à altura da distância de segurança, e **Retract plane** ou **Keep down** sobe até ao plano de retirada, sendo o plano indicado na nota agrupada de subidas. Selecionar **Helix**, **Ramp** ou **Plunge** com **Inside** ou **Outside** em Waterline ou Offset rings mantém essa entrada e emite um único aviso consultivo (`entry_not_recommended`) a recomendar **Arc**. As linhas Zigzag e a maquinagem de restos mantêm a sua própria ordem e as ligações anteriores. Quando define Inside ou Outside nelas, as notas da trajetória informam que a opção não é utilizada.

**Do not touch** também se aplica ao 2D Pocket, incluindo a maquinagem de restos. Em **Geometry > Boundary > Boundaries**, escolha **Pick protected** e selecione faces do modelo ou cadeias de arestas. Escolha **Done**, defina **Clearance** e depois escolha **Apply**. A zona protegida resguarda os canelados, o encabadouro e o porta-ferramenta nos cortes, nas entradas, nas ligações mantidas em profundidade, nas ligações em avanço rápido e na subida final até à altura da distância de segurança. A distância de segurança acrescenta um afastamento a **Stock to leave**. Um corte sem espaço seguro é recusado, com uma mensagem que o identifica pelo nome; inspecione a matéria-prima restante em torno dos itens protegidos. A ferramenta MCP `set_operation_do_not_touch` define a mesma proteção.

Um alívio de canto planeado que nenhum passe consegue alcançar não é um corte concluído. As notas da operação identificam o canto do limite: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Cada canto não maquinado é indicado uma única vez, mesmo em vários níveis. O material permanece nesse canto. Inspecione a trajetória e altere a ferramenta, o limite ou a opção de alívio conforme necessário; gere novamente e verifique antes de pós-processar.

**Entry positions (pre-drilled)** (separador Lead in / Lead out, de entrada e saída do contorno): o texto apresentado ao passar o rato sobre o interruptor informa que a ferramenta mergulha a direito por um furo pré-furado, feito por uma operação de furação anterior nesta preparação, quando o furo dá passagem livre à ferramenta até esse nível; os restantes níveis mantêm o método Entry acima dele.

**Aviso de ajuste da ferramenta durante a edição:** quando a ferramenta de um 2D Pocket não tem nenhuma posição dentro da região exata que Generate vai cortar (depois de subtrair o raio da ferramenta e **Stock to leave**), o CamCraft avisa durante a edição, em vez de esperar por uma recusa na geração. A mesma indicação aparece no separador **Geometry** da operação na aplicação e como um campo `warning` de nível superior nas respostas MCP de `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). A edição é concluída na mesma e pode ser anulada. Não é emitido nenhum aviso quando a ferramenta cabe (por exemplo, com a contenção **Outside**, que começa a cortar no espaço livre, fora do material), quando a maquinagem de restos está ativada ou quando a região do gerador não pode ser criada durante a edição (como num referencial 3+2 inclinado, num sistema de coordenadas da peça rodado ou num contorno de esboço), pelo que um bolsão válido nunca recebe um aviso com base numa estimativa grosseira.

**Recusas comuns:** "pocket is narrower than the tool" (o bolsão é mais estreito do que a ferramenta) (para uma faixa em torno de uma peça com origem na matéria-prima, a recusa indica a faixa de matéria-prima, o diâmetro da ferramenta, o sobremetal por parede e, numa faixa retangular, a largura lateral mínima, e sugere uma ferramenta menor, uma margem de matéria-prima mais larga ou um 2D Contour, de contorno); "stepover leaves bands the tool cannot reach" (o passo lateral deixa faixas que a ferramenta não alcança); uma seleção que "projects to a line from above and bounds no area" (vista de cima, projeta-se como uma linha e não delimita nenhuma área).

O Pocket, o 2D Adaptive e o 2D Offset também podem utilizar duas arestas abertas da peça como as paredes de uma faixa. O contorno exterior da matéria-prima fecha as extremidades da faixa. As duas paredes têm de estar niveladas à mesma altura e correr uma ao lado da outra sem se cruzarem. **Extend past** prolonga as extremidades abertas da faixa ao longo das paredes, sem a alargar. Com extensão zero, o centro da ferramenta para a um raio de distância para dentro do bordo da matéria-prima; uma extensão de, pelo menos, um raio limpa esse bordo. Seleções abertas e fechadas misturadas, faixas ambíguas e a contenção da ferramenta On ou Outside são recusadas.

Uma ranhura cega em forma de U pode utilizar a sua face de fundo ou as três arestas do rebordo. As duas paredes laterais e a extremidade fechada definem a ranhura; o contorno exterior da matéria-prima fecha a sua boca aberta. **Extend past** abre essa boca para além do bordo da matéria-prima. Uma parede em falta, alturas de parede desiguais ou uma boca ambígua são recusadas.

**Arc turns at corners and links** arredonda os cantos das operações da família de bolsão. O **Arc radius**, opcional, assume o raio da ferramenta quando não é indicado. Um raio indicado tem de ser de, no mínimo, 0.01 mm e não pode ser maior do que o raio da ferramenta. As notas da trajetória informam o material deixado nos cantos pelo arredondamento. O método trocoidal do Adaptive recusa esta opção porque os seus laços já fornecem o movimento em arco.

**Rest machining** em **Passes** permite que uma ferramenta menor corte o que o desbaste anterior deixou. Ative-o, escolha **Rest stock from > Previous operations** e depois **Apply**. O CamCraft lê a matéria-prima deixada pelas operações anteriores desta preparação em cada profundidade de corte; oculta as dimensões introduzidas da ferramenta anterior. **Rest allowance** amplia a área de material remanescente para sobrepor o corte anterior. Por exemplo, faça o desbaste de um bolsão com uma fresa de 12 mm e coloque depois um Pocket de 6 mm para limpar os cantos restantes. Gere o programa por ordem. Se as operações anteriores não removeram nada a essas profundidades, o bolsão é cortado por inteiro; se não sobrar nada, a geração informa "no rest material".

A maquinagem de material remanescente suporta Waterline, Offset rings e Zigzag; Auto utiliza Waterline. A antiga estratégia Pocket Adaptive é recusada. Trajetórias do utensílio anteriores em falta ou desatualizadas são recusadas com uma mensagem que as identifica pelo nome: "generate the program in order" ou "regenerate the program in order". Uma operação anterior suprimida com um corte registado também causa recusa; reative-a ou escolha **Entered tool**, que confia nas dimensões que introduz, em vez de ler os cortes anteriores. O material remanescente de operações anteriores é recusado num bolsão inclinado; remova a inclinação ou utilize Entered tool. A entrada pré-furada e o material remanescente não podem ser combinados; desative um dos dois.

**Um furo que atravessa o fundo não é uma ilha.** Quando um furo se abre através do fundo selecionado de um bolsão, o corte passa por cima dele, e não é deixado de pé como ilha: um furo rebaixado sobre um furo passante é maquinado como bolsão com uma ferramenta que caiba no rebaixamento, e uma ranhura com furos através do fundo não fica com nervuras a atravessá-la. **Detect pockets / slots** (e a ferramenta MCP `detect_pockets`) contam como ilhas apenas os anéis interiores com material acima do fundo e listam os outros como `holes`.

**Um bolsão aberto é cortado para além do seu bordo aberto.** Um 2D Pocket num fundo selecionado ultrapassa cada bordo aberto, onde não há material da peça para além dele: o centro da ferramenta passa do bordo em meio raio da ferramenta, pelo que a fresa o ultrapassa num raio e meio e não deixa película ao longo do bordo nem material nos cantos onde uma parede o encontra. **Stock to leave** aplica-se apenas às paredes, não ao bordo aberto. Um bolsão fechado não se altera, tal como uma área que o próprio utilizador desenhou com **Boundaries**. Um entalhe aberto um pouco mais largo do que a ferramenta é cortado; um entalhe mais estreito do que a ferramenta é recusado com uma mensagem que o identifica pelo nome (o mesmo acontece com um fundo aberto selecionado com um canto interior vivo de menos de cerca de 84 graus). O 3D Pocket aplica a mesma regra nas faces selecionadas.

<a id="pre-drilled-entry"></a>

### Entrada pré-furada

Com **Entry positions (pre-drilled)** ativado, o 2D Pocket, o 2D Adaptive, o 3D Pocket e o Slot mergulham a direito por um furo feito por uma operação Drill anterior a eles na mesma preparação. Qualquer outro tipo recusa o interruptor com uma mensagem que o identifica pelo nome. O furo só é utilizado quando está comprovado:

- o furo feito pela broca tem, pelo menos, o diâmetro da ferramenta mais 0.1 mm de cada lado;
- a matéria-prima deixada pelo programa até esse ponto está aberta sob o disco da ferramenta, até ao nível em que se faz a entrada;
- o cone da ponta da broca só conta onde é mais largo do que o disco.

Um furo não comprovado nunca é considerado espaço vazio. Quando nenhum furo está comprovado (nenhum Drill anterior, uma broca demasiado estreita, um furo que termina acima do nível, uma ferramenta sem corte ao centro, uma pose 3+2), o método Entry que escolheu mantém-se, e uma nota na trajetória explica o motivo.

- **2D Pocket:** é utilizado o furo comprovado a partir do qual o corte consegue sair; cada nível mergulha por ele.
- **Slot:** o percurso é dividido no seu ponto mais próximo do furo: a cauda é cortada para a frente e, em seguida, a cabeça é cortada em sentido inverso, após uma nova entrada pelo furo. Uma ranhura de fundo arredondado (um **Floor radius** acima de 0) ainda não lê os furos e informa-o, identificando o caso pelo nome.
- **2D Adaptive:** o planeamento Spiral cresce a partir do furo, com o disco da ferramenta como seu furo interno, e cada nível mergulha por ele sem hélice e sem rampa. Isto exige um furo comprovadamente aberto até ao último nível de corte, um centro pelo menos 0.05 mm dentro da área do centro da fresa, uma ferramenta com corte ao centro e **Pass starts at** Auto. A maquinagem de material remanescente, o método trocoidal e os itens **Do not touch** ainda não leem furos, e cada um informa-o numa nota.
- **3D Pocket:** na sequência simples de níveis, cada nível mergulha por um furo que está aberto até ao plano do nível, cujo centro fica dentro da área do centro da fresa desse nível e a partir do qual uma corda dentro dessa área chega ao planeamento sem cruzar um passe planeado. **Pass starts at** Inside ou Outside, bem como os níveis servidos por um planeamento HSM, mantêm a sua própria entrada.

**Um ponto de entrada introduzido (2D Pocket).** Um furo que nenhuma operação Drill (broca) fez pode ser indicado manualmente, através do comando MCP `edit_operation` com `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` e `hole_exists`). O ponto só é aceite com a escolha explícita `hole_exists: true`, que declara que o furo existe realmente, e apenas num 2D Pocket com a entrada pré-furada ativada. Sem essa escolha, noutro tipo de operação ou com um número que não possa ser usado, é recusado com uma mensagem que o identifica pelo nome. Na geração, o ponto é recusado, com uma mensagem que mostra os números, quando o diâmetro é inferior ao diâmetro da ferramenta mais 0.1 mm de cada lado, quando o seu centro fica fora da região que o bolsão corta, quando `bottom_z` está acima do corte mais profundo, quando o bolsão está em pose 3+2 ou quando a sua coluna de mergulho entra numa zona de exclusão **Do not touch**. Um ponto aprovado junta-se aos furos das operações Drill anteriores; a trajetória tem uma nota que identifica o ponto pelo nome e informa que este depende da sua escolha, porque nenhuma operação o comprova. Editar o ponto torna a trajetória desatualizada.

## 2D Adaptive

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vista superior de passes em laço num bolsão com pequeno envolvimento radial.](../../../operation-paths.svg#Adaptive2D)

**Para:** desbaste de um bolsão com uma carga lateral constante na ferramenta, para que esta possa trabalhar mais fundo e mais depressa do que um passo lateral fixo permite. Escolha-o em vez de Pocket para materiais duros ou desbaste profundo; é o mecanismo do Pocket com o espaçamento definido pela carga.

**Seleções:** como em Pocket. Num perfil DXF, aplicam-se as seleções e recusas do 2D Pocket.

| Separador | Definição | Predefinição |
|---|---|---|
| Passes | Carga ideal (% de D) | cerca de 14.6 |
| Passes | Sobremetal a deixar | 0 |
| Alturas | Profundidade de corte | 5 |
| Entrada no contorno / saída do contorno | Entrada | Hélice, raio 1 |

Adaptive e Offset rings espaçam os seus passes por **Optimal load** x o diâmetro da ferramenta, e não por um passo lateral. Uma chamada MCP ou de script que indique um `stepover` para o 2D Adaptive, ou para um 2D ou 3D Pocket com Adaptive ou Offset rings, é recusada com uma mensagem que identifica o item pelo nome: defina `optimal_load` (passo lateral / diâmetro da ferramenta, no máximo 0.5) e omita `stepover`. Um passo lateral guardado por uma chamada anterior não é recusado.

Uma entrada em hélice é mantida com uma inclinação suficientemente suave para que a primeira volta depois dela fique dentro do limite de carga do planeador. Um passo mais íngreme é mantido nesse limite, e a trajetória do utensílio informa-o ("adaptive: helix pitch held at ... mm"). Quando o limite exige mais voltas do que uma hélice pode gerar no pós-processamento, o bolsão é recusado com uma mensagem que o identifica pelo nome; use uma entrada em rampa ou por mergulho, ou um nível mais profundo.

Os passes de limpeza trocoidais do 2D Adaptive e do 3D Adaptive são verificados em relação ao limite de envolvimento. Se um passe de limpeza exceder o limite, o passe desce por si só em degraus de profundidade e a trajetória do utensílio mostra um aviso informativo identificado pelo nome.

Com **Entry positions (pre-drilled)** ativado, o planeamento Spiral pode começar num furo comprovado, feito por uma operação Drill (broca) anterior na preparação; consulte [Entrada pré-furada](#pre-drilled-entry).

**Method** escolhe Spiral ou Trochoidal. O método trocoidal segue as faixas mediais do bolsão, incluindo ramificações paralelas em torno de ilhas, e depois limpa os cantos. Com **Method = Trochoidal**, aparecem estes controlos adicionais:

| Separador | Definição | Predefinição |
|---|---|---|
| Passes | Envolvimento máximo | 90 degrees; o passo para a frente diminui para respeitar este limite |
| Passes | Largura do laço | Todo o espaço disponível; opcionalmente, limite a faixa varrida pelos centros dos laços |
| Passes | Retorno | Auto: uma microelevação de 0.3 mm se a altura da distância de segurança o permitir; caso contrário, retirada (Retract) |
| Passes | Altura da microelevação | 0.3 mm quando Microlift está selecionado |
| Avanços | Avanço de retorno | Avanço de corte; opcionalmente, indique outro avanço |

O envolvimento máximo tem de ser superior a 0 e, no máximo, de 180 graus. Uma largura de laço indicada tem de ser positiva; o canal disponível limita a sua largura real. Uma microelevação acima da altura da distância de segurança é recusada. Escolha a retirada (Retract) quando o retorno tiver de subir mais. Estes controlos não se aplicam ao Spiral.

**Pass starts at** (separador Passes) define onde começa cada nível. É a mesma opção do 2D Offset:

- **Auto** é o planeamento que o 2D Adaptive sempre cortou.
- **Outside** começa na aresta exterior da área e avança para dentro. Onde a área ultrapassa a aresta da matéria-prima e há espaço para uma entrada no ar, o plano adaptativo corta a faixa a partir do ar, para dentro, e termina na parede da peça. Onde isso não acontece (por exemplo, uma contenção Outside que para onde a ferramenta toca na matéria-prima, ou um bolsão fechado), Offset rings cortam a área a partir da aresta exterior para dentro, e as notas da operação informam isso.
- **Inside** começa no meio de um bolsão sem ilhas e cresce para fora até à parede deste (o plano adaptativo). Uma área com ilhas ou com uma peça no interior é cortada com Offset rings a partir da parede da ilha ou da peça para fora, e as notas informam isso.

O método trocoidal não tem ordem de anéis: recusa Inside e Outside.

**Do not touch** (separador Geometry, **Boundaries**): como no 2D Offset, com os dois métodos. O 2D Adaptive planeia uma única área para todos os níveis, pelo que a sua zona de exclusão abrange cada nível desde o fundo até à altura da distância de segurança. Ao lado de um item protegido mais baixo do que o topo do corte, deixa mais material do que o 2D Offset, que aplica a exclusão nível a nível.

**Recusas comuns:** como em Pocket. Com **Method = Trochoidal**, um **Pass starts at** diferente de Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vista superior de passes paralelos concêntricos dentro de um bolsão.](../../../operation-paths.svg#Offset2D)

**Para:** desbaste de um bolsão em anéis concêntricos, do limite para dentro, com um passo lateral fixo. Escolha esta operação em vez de Adaptive quando quiser um padrão de anéis paralelos uniforme em vez de uma carga constante.

**Seleções:** como em Pocket. **Definições:** passo lateral 3, profundidade de corte 5, sobre-espessura 0, entrada em hélice com raio 1.

Num perfil DXF, o 2D Offset aceita as mesmas seleções que o 2D Pocket.

**Problema conhecido na versão 0.26.0:** **Inside** e **Outside** no 2D Offset podem produzir cortes lineares em rampa e subidas da ferramenta em vez dos anéis de nível pretendidos. Inspecione estas trajetórias antes de pós-processar; use **Auto** se isto afetar o trabalho. Esta nota de versão aplica-se até ser disponibilizada uma compilação com as correções.

**Pass starts at** (separador Passes) define onde começa cada nível:

- **Auto** corta os anéis de um bolsão fechado do meio da área para fora. Esta é a ordem que o 2D Offset sempre cortou. Em torno de uma peça, **Auto** seleciona Inside ou Outside (ver abaixo).
- **Outside** começa na aresta exterior da área e avança para dentro. Cada anel fica um passo lateral para dentro do anel anterior. A parede da peça vem em último lugar. Com uma contenção Outside, a aresta exterior é a aresta da matéria-prima: cada nível começa fora da matéria-prima e termina na parede da peça. Use esta opção para evitar ranhuras com a largura total da ferramenta na matéria-prima.
- **Inside** começa na parede da peça ou da ilha e avança para fora. Cada anel acompanha as paredes, e a aresta exterior vem em último lugar.
- Onde os anéis paralelos de dois lóbulos se unem, os anéis já não cortam um passe com a largura total na união.
- Alguns cortes continuam a usar a largura total da ferramenta. A trajetória do utensílio mostra então um aviso **Pass start** que identifica o caso:
  - **Outside** num bolsão fechado: o primeiro anel percorre a parede do bolsão.
  - **Inside** numa contenção Outside: o primeiro anel percorre a parede da peça.
  - **Inside** em torno de uma ilha: o primeiro anel percorre a parede da ilha.
  - Um local mais estreito do que a ferramenta mais um passo lateral, ou matéria-prima que a aresta inicial não alcança.
- O material dentro de um furo (o furo interno de uma saliência oca, a matéria-prima dentro de uma peça em forma de anel) começa a partir da sua própria aresta. Com **Inside**, não há um furo de onde começar, pelo que é cortado do meio para fora, como **Auto** o corta, e uma nota informa isso.
- Se os anéis a partir do lado inicial fossem deixar material por remover, essa área é antes cortada pela ordem **Auto**, e um aviso **Pass start** informa a quantidade de área que os anéis teriam deixado.

Onde a área contorna uma peça (uma contenção Outside), Auto, Inside e Outside cortam os mesmos anéis. Os anéis são linhas paralelas à peça, recortadas pela área que o centro da ferramenta pode alcançar. Onde os anéis de dois lados da peça se unem, anéis de preenchimento com um passo menor cortam a faixa entre eles. A escolha altera apenas o lado inicial e a ordem dos anéis:

- **Inside** corta primeiro a parede da peça e avança para fora.
- **Outside** corta os mesmos anéis pela ordem inversa. A aresta exterior é a primeira e a parede da peça é a última. Nenhum anel para na parede da peça.
- **Auto** seleciona Outside quando a matéria-prima é conhecida e a aresta exterior da área está no ar em toda a volta. Em todos os outros casos, seleciona Inside.

Cada corte com a largura total da ferramenta é identificado na trajetória. Leia estas notas antes de pós-processar.

**Start** e **Exit** (grupo Entry and exit) definem onde cada nível tem a entrada e a saída. Clique em **Type X Y** e introduza X e Y do modelo, ou clique em **Pick start** ou **Pick exit** e depois clique na área de visualização.

- O primeiro anel de cada nível começa no seu ponto mais próximo do ponto inicial. Um mergulho, uma hélice ou uma rampa desce aí. Uma entrada Arc desce no ar, fora da matéria-prima, e o seu arco encontra o anel nesse ponto. **Pass starts at** seleciona qual é o primeiro anel.
- O último anel de cada nível prossegue até ao seu ponto mais próximo do ponto de saída, e a ferramenta sobe aí.
- Um ponto pode estar até 1.5 diâmetros de ferramenta do seu anel. Um ponto mais afastado, ou uma entrada que não caiba ali, é recusado, e a mensagem identifica-o pelo nome. O ponto não é movido.
- Um 2D Offset inclinado (3+2) não aceita estes pontos.

**Approach distance** (separador **Lead in / Lead out**, grupo **Approach**) aplica-se quando **Pass starts at** é **Inside** ou **Outside**. É a distância, fora da aresta da matéria-prima, à qual a ferramenta desce até à profundidade de corte, em vazio, antes de avançar para dentro até ao primeiro corte. A predefinição é 2 mm, e é permitido zero. A linha fica oculta com Auto. Bolsão 2D e 2D Adaptive têm a mesma linha. Uma edição é um único passo de anulação, e o ficheiro de projeto guarda o valor. Os agentes definem-no como `links.approach.approach_distance` com `edit_operation` ou `add_operation`. Um valor negativo é recusado, e a mensagem identifica o item pelo nome: "the approach distance outside the stock must be zero or a positive length in mm" (a distância de aproximação fora da matéria-prima deve ser zero ou um comprimento positivo em mm).

**Ligações de anéis no plano e subidas identificadas:** para passes Waterline e Offset rings em torno de uma peça (em 2D Offset, Bolsão 2D e no recurso alternativo por anéis de 2D Adaptive) com **Pass starts at** definido como **Inside**, **Outside** ou **Auto**, os anéis mantêm-se em profundidade e ligam-se no plano de corte. Em **Inside** e **Outside**, quando a aresta da matéria-prima fica perto de uma parede curva da peça, o CamCraft lê a parede da peça como uma única parede (usando uma tolerância de limite de 10 um que abrange as diferenças de linearização de arcos em ambos os lados) em vez de separar pequenos troços de parede; isto evita subir e atravessar a peça até troços minúsculos e mergulhar aí no material. O CamCraft comprova ou uma corda reta em avanço através de espaço vazio ou de material já cortado, ou um percurso ao longo da aresta da área dentro de **Max stay-down distance** que não corte com a largura total da ferramenta. A ferramenta só sobe quando não é possível comprovar nenhuma ligação no plano, seguindo **Lead in / Lead out > Linking > Between passes**: sobe até à altura da distância de segurança quando **Between passes** é **Clearance plane**, ou até ao plano de retirada quando **Between passes** é **Retract plane** ou **Keep down**. As subidas são agrupadas por motivo e plano. Cada grupo acrescenta uma nota que indica o plano (`the tool lifted to the clearance height` ou `the tool lifted to the retract plane`), o número de subidas, a posição da primeira subida e o motivo (sair da área livre, colidir com um dispositivo de fixação da peça marcado como Do not touch, cruzar um corte planeado, cortar matéria-prima ainda não cortada com a largura total da ferramenta, exceder a distância máxima sem subir ou não existir área certificada). Os bolsões fechados, as linhas de Zigzag e as espirais de Adaptive mantêm as ligações anteriores.

**Entrada em arco em vazio:** em passes em anel em torno de uma peça com **Pass starts at** definido como **Inside** ou **Outside** (ou **Auto**, depois de resolvido), escolher **Entry > Type = Arc** dá uma entrada **Arc** que mergulha em vazio, fora da caixa da matéria-prima, a uma distância igual ao raio da ferramenta mais **Approach distance**, desce em avanço até à profundidade de corte e desloca-se no plano de corte até ao primeiro anel com um arco G17 tangente. **Arc radius** tem como predefinição o diâmetro da ferramenta (`Auto`) e **Arc sweep** tem como predefinição 90 graus (`Auto`, até 90 graus); se o raio nominal não couber, o CamCraft tenta até quatro reduções sucessivas para metade e acrescenta uma nota quando usa um raio menor. O raio nominal e estes quatro raios menores dão, no máximo, cinco tentativas. Quando nenhuma entrada pelo vazio cabe em **Outside** com **Arc**, a geração é recusada com uma mensagem específica (`entry refused: no air room for an Outside entry...`) em vez de recorrer a uma hélice ou rampa; quando, após uma subida, a ferramenta tem de reentrar sobre material, tenta primeiro uma entrada pelo vazio, depois um mergulho sobre o fundo já cortado a essa profundidade, e recusa com uma mensagem específica se nenhum dos dois couber. O espaço livre em vazio considera toda a silhueta da matéria-prima vista ao longo da ferramenta, pelo que um rebordo fino de uma matéria-prima de modelo conta: o 2D Offset, e um 2D Adaptive que recorra aos seus anéis, nunca descem através dele. Quando nenhuma entrada vinda do vazio alcança a peça para além do rebordo, o nível é recusado com uma mensagem específica ("no air room for an Outside entry"). Um rebordo de um só lado mais largo do que o corpo é recusado para **Outside**, e um 2D Offset em **Auto** perto de um rebordo assim também recusa, sem recorrer a Inside. Em **Inside** com **Arc**, quando nenhuma entrada pelo vazio cabe, o CamCraft usa um substituto identificado, em hélice ou rampa (aviso informativo `entry_stand_in`), ou recusa com uma mensagem específica se nenhum dos dois couber.

**Aviso de mergulho substituto:** em Bolsão 2D e nas outras sequências de níveis planos, quando a entrada selecionada (uma hélice, rampa ou arco) não cabe num nível, é substituída por um mergulho axial com o avanço de mergulho. A operação passa então a ter um aviso informativo (`stand_in_dive` via MCP) que conta os níveis e identifica o primeiro movimento; as notas da trajetória do utensílio indicam onde desce cada mergulho. Antes, apenas as notas o indicavam. O pós-processamento não é retido, porque o corte continua a ser verificado. Use um raio de hélice, ângulo de rampa ou raio de arco menor, ou uma área mais larga, para que a entrada selecionada caiba, e uma ferramenta que possa cortar em mergulho se mantiver o substituto.

**Mudança automática para Arc em 2D Offset:** alterar **Pass starts at** de **Auto** para **Inside** ou **Outside** enquanto **Entry > Type** ainda é a predefinição **Helix** muda **Entry** para **Arc** automaticamente quando escolhe **Apply** ou **Generate** (um único passo de Undo repõe tanto **Auto** como **Helix**). A mesma mudança aplica-se no MCP em `add_operation` e `edit_operation` quando `"entry"` é omitido. O CamCraft mantém a entrada que escolheu quando `"entry"` é definido explicitamente na mesma chamada MCP, quando é aplicada uma receita de corte, quando **Plunge** ou **Ramp** já estava escolhido, quando volta a **Auto** ou quando seleciona novamente **Helix** depois de mudar para **Inside** ou **Outside**.

**Entrada Helix, Ramp ou Plunge explícita:** os quatro tipos de entrada (**Plunge**, **Ramp**, **Helix** e **Arc**) continuam todos selecionáveis em **Lead in / Lead out > Entry > Type**. Quando **Pass starts at** é **Inside** ou **Outside** e mantém **Helix**, **Ramp** ou **Plunge**, o CamCraft executa a entrada selecionada tal como foi escolhida (não há recurso automático a uma rampa sem saída), mostra a recomendação de Arc diretamente abaixo de **Type** na página **Lead in / Lead out** de **2D Offset** e emite um aviso informativo não bloqueante na geração (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). O pós-processamento não é retido por este aviso informativo depois de o corte ser verificado.

**Do not touch** (separador Geometry, **Boundaries**): selecione faces ou cadeias de arestas a proteger de qualquer corte, mergulho, rampa, hélice, ligação sem retirada e ligação em avanço rápido, considerando todo o conjunto da ferramenta (canelados, encabadouro e porta-ferramentas). **Clearance** define um afastamento 3D adicional, além de **Stock to leave**. As faces e arestas protegidas permanecem realçadas na janela de visualização enquanto a operação está selecionada.

**Alteração de ficheiro incompatível:** as operações protegidas exigem a versão 73 do formato de projeto. Uma versão mais antiga do programa, que suporte apenas a versão 72 ou anterior, recusa o ficheiro mais recente. Não o pode abrir e ignorar a proteção. Os projetos mais antigos são carregados sem seleções protegidas. Guarde uma cópia mais antiga se precisar de voltar a uma versão mais antiga do programa.

**Recusas comuns:** as mesmas de Bolsão; selecionar um item que já está na seleção de maquinagem da operação ou no limite Include; ou não deixar espaço de corte seguro em torno de um item protegido.

## Ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vista superior de passes retos entre as extremidades da ranhura.](../../../operation-paths.svg#Slot)

**Para:** uma ranhura reta com uma largura determinada entre dois pontos. A ranhura é introduzida manualmente ou preenchida a partir de uma geometria de ranhura adequada que tenha sido selecionada; **Detect pockets / slots** pode criar uma ao longo da linha de centro de uma ranhura reconhecida.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometria | Largura da ranhura | 4 |
| Geometria | Prolongar para além de A / Prolongar para além de B | 0 / 0 |
| Geometria | Raio do fundo | 0 (fundo plano) |
| Passes | Largura de corte / Sobremetal | 3 / 0 |
| Passes | O passe começa em | Auto (fixo) |
| Alturas | Profundidade de corte | 5 |
| Entrada no contorno / saída do contorno | Entrada | Plunge, raio da hélice 1 |

A operação Ranhura corta um passe contínuo em cada profundidade. Segue a linha de centro quando a largura de corte é igual ao diâmetro da ferramenta. Um corte mais largo une as filas e termina com uma volta ao longo das paredes.

**Linha de centro curva a partir de um perfil DXF.** Selecione uma cadeia aberta de linhas e arcos tangentes. As extremidades da ranhura são preenchidas a partir das extremidades da cadeia, e a largura introduzida mantém-se. Ranhura e Ranhura trocoidal seguem a cadeia, e a área de maquinagem é o canal que a largura varre ao longo dela. Os casos seguintes são recusados com uma mensagem específica: um canto vivo na cadeia ("the picked centerline has a sharp corner"), um arco mais apertado do que metade da largura da ranhura ("the picked centerline bends at a radius of ...") e uma ranhura mais estreita do que a ferramenta. Numa linha de centro curva, os prolongamentos nas extremidades, o fundo arredondado, as seleções de início ou de saída, a entrada pré-furada e as voltas em arco nas extremidades das filas ainda não estão disponíveis. Numa curva, Ranhura trocoidal pode recusar laços que preenchem todo o canal ("the centre line turns too tightly for loops this wide"): defina uma largura de laço um pouco inferior à do canal.

Em **Passes**, ative **Arc turns at row ends** para arredondar os cantos onde as filas da ranhura se unem. **Arc radius = tool radius** é a definição automática. Desmarque-a para introduzir um **Arc radius**. Uma ranhura de uma só fila não tem nenhuma volta para arredondar. Em ranhuras mais largas, leia as notas da trajetória relativas ao material deixado pelo arredondamento.

Em Faceamento, Contorno 2D e Ranhura, as voltas em arco estão desativadas por predefinição. Um raio explícito deve ser, no mínimo, 0.01 mm e, no máximo, o raio da ferramenta.

Os campos A e B ficam na sua própria secção **Manual** no separador Geometry; a Largura da ranhura e os campos de extensão ficam fora dela. Enquanto o separador Geometry está aberto na operação, sem nada selecionado e com Properties visível, a área de visualização marca A e B com cruzes e desenha a linha entre eles. As marcas acompanham cada edição antes de escolher Apply. Servem apenas para visualização; a edição confirmada é a alteração de parâmetro que pode ser anulada.

**Verificação de largura e sobre-metal no momento da edição:** alterar **Slot width**, **Stock to leave** ou **Floor radius** verifica se a ferramenta cabe quando a edição é confirmada (na aplicação em **Apply** e através do MCP `edit_operation`), deixando o documento inalterado se a ferramenta não couber. O espaço disponível é `width - 2 * stock_to_leave`; é permitido um corte na linha de centro em largura total, em que o diâmetro da ferramenta é igual a esse espaço, e qualquer ferramenta mais larga é recusada com uma mensagem que indica o seu nome (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, ou `no tool fits - make the stock to leave smaller` quando `width - 2 * stock_to_leave <= 0`). A edição de campos não relacionados, como avanços ou alturas, numa ranhura estreita existente continua a funcionar, para que as operações mais antigas continuem editáveis.

**Recusas comuns:** "slot is narrower than the tool" (a ranhura é mais estreita do que a ferramenta); "slot width must be positive" (a largura da ranhura tem de ser positiva); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (a ferramenta é demasiado larga para a ranhura: escolha uma menor).

**Floor radius** cria uma ranhura de fundo arredondado (um canal com raio), cujo corte é feito com uma fresa de topo esférica. Zero corresponde a um fundo plano. Bottom Z é o ponto mais baixo do fundo arredondado: a ponta da esfera alcança-o na linha de centro, e o centro da esfera fica um raio da esfera acima dele. Um raio de fundo igual ao raio da esfera dá um passe ao longo da linha de centro em cada profundidade. Um raio de fundo maior dá fiadas afastadas no máximo o valor de **Stepover**. Há sempre uma fiada na linha de centro, e as fiadas dos dois lados são simétricas em relação a ela. Cada fiada é cortada até à profundidade em que a esfera toca no fundo, e a ferramenta sobe até à altura da distância de segurança entre as fiadas. Um passo lateral menor deixa cristas mais baixas no fundo. **Stock to leave** permanece nas paredes e no fundo arredondado, medido na direção normal ao fundo.

Nas duas extremidades, cada fiada segue na sua profundidade total até à parede arredondada da extremidade. A secção transversal arredondada prolonga-se, portanto, até à parede da extremidade: o fim do fundo não é uma forma de revolução (esférica). Utilize uma operação 3D se a peça precisar de uma extremidade esférica.

São recusados com uma mensagem específica: uma fresa de topo esférica num fundo plano (os cantos do fundo ficam por cortar), uma fresa de topo reta ou toroidal num fundo arredondado, um raio de fundo menor do que o raio da esfera, um raio de fundo menor do que metade da largura da ranhura e uma ranhura demasiado pouco profunda para o seu fundo arredondado.

Com **Entry positions (pre-drilled)** ativado, uma Ranhura mergulha por um furo que uma operação de furação com broca, anterior a ela na mesma preparação, comprova estar aberto; caso contrário, mantém-se o método de entrada que pediu, e uma nota explica porquê. Consulte [Entrada pré-furada](#pre-drilled-entry).

**Extend past A** e **Extend past B** prolongam o passe para além de cada extremidade, ao longo do comprimento da ranhura. Os valores têm de ser finitos e não negativos. Os prolongamentos continuam a passar pelas verificações da peça. Um prolongamento que entre em material a preservar impede o pós-processamento.

## Ranhura trocoidal

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vista superior de laços sobrepostos a avançar ao longo de uma ranhura.](../../../operation-paths.svg#TrochoidalSlot)

**Para:** uma ranhura mais larga do que a ferramenta, desbastada com pequenos passes em laço que mantêm baixo o empenhamento da ferramenta. Prefira-a à Ranhura em material duro ou quando um corte de ranhura em largura total sobrecarregaria a ferramenta.

**Geometria:** introduzida como na Ranhura.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Largura da ranhura | 16 |
| Geometria | Largura do laço | Todo o espaço (a largura menos a ferramenta) |
| Alturas | Profundidade de corte | 5 |
| Passes | Passo em frente | 1 |
| Passes | Envolvimento máximo | 90 graus |
| Passes | Retorno | Microlift, altura 0.3 (ou Retirada) |
| Passes | Raio de suavização | 1 |
| Passes | O passe começa em | Auto (fixo) |
| Avanços | Avanço de retorno | 2 x o avanço de corte |

Em cada profundidade, a ferramenta abre um furo de entrada e corta laços sobrepostos ao longo da ranhura. Um retorno Microlift volta a percorrer o arco que ela acabou de cortar num Z ligeiramente mais alto. O corte avança nesta sequência para que cada laço comece a partir de material removido pelo corte anterior.

**O maior passo em frente.** Entre dois laços fica uma pequena crista na parede, e o intervalo entre o furo de entrada e o primeiro laço é ainda maior: num canal largo, é maior do que um raio da ferramenta. A operação recusa um passo em frente cujas cristas sejam mais altas do que 6.7 % do diâmetro da ferramenta (0.67 mm para uma ferramenta de 10 mm) e indica o passo mais longo que cabe. Um passo de um raio da ferramenta cabe num canal estreito; um canal largo precisa de um passo mais curto, e num canal muito largo nenhum passo em frente cabe - a recusa indica uma ferramenta maior, ou um Bolsão ou um Adaptativo. O limite de empenhamento predefinido de 90 graus encurta um passo mais longo. Uma nota indica a crista quando vale a pena fazer um contorno de acabamento.

**Recusas comuns:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (o canal é demasiado estreito para a ferramenta fazer laços: faça o corte como uma Ranhura simples); "a loop width of ... leaves the channel" (a largura do laço sai do canal); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (o passo em frente deixa faixas que a ferramenta não alcança; num canal muito largo, nenhum passo em frente serve: o corte faz-se com uma ferramenta maior, um Bolsão ou um Adaptativo); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (o microlift faria o retorno em avanço acima do plano da distância de segurança: utilize o retorno por retirada para saltar mais alto).

<a id="slot-undercut"></a>

## Contradesmolde de ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Vista em corte da fresa a descer por fora da parede, a avançar lateralmente sob o teto e a voltar para fora.](../../../operation-paths.svg#SlotUndercut)

**Para:** o troço de uma ranhura que é mais largo em baixo do que na boca: uma ranhura em T, um rasgo de chaveta, um rabo de andorinha, um canal redondo em contradesmolde. A cabeça da fresa é mais larga do que o pescoço, pelo que não pode descer na ranhura por cima. Desce por fora da parede, entra lateralmente na ranhura em avanço, à profundidade, faz aí todos os passes de corte, sai em avanço pelo mesmo caminho e só então sobe.

**Ferramenta:** uma fresa para ranhura em T, para rasgo de chaveta, rabo de andorinha ou chupa-chupa. Na biblioteca de ferramentas, o diâmetro é o da cabeça, o comprimento da ranhura de corte é a altura da cabeça, e o diâmetro e o comprimento do encabadouro são os do pescoço. O ângulo de ponta de uma fresa rabo de andorinha é o ângulo entre a sua superfície inferior e o flanco (60 para um rabo de andorinha de 60 graus). O comprimento da ranhura de corte de uma fresa chupa-chupa vai até onde o pescoço sai da esfera.

**Geometria:** introduzida. A e B são as extremidades da linha de centro da ranhura. Abaulamento 0 é uma ranhura reta; qualquer outro valor transforma a linha de centro num arco de A até B (a tangente de um quarto do ângulo do arco, positiva no sentido anti-horário).

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Abaulamento | 0 (reta) |
| Geometria | Largura do contradesmolde | 20 |
| Geometria | Aproximação de entrada | 15 |
| Geometria | Largura da ranhura do pescoço | 0 (nada acima do pescoço) |
| Alturas | Z inferior | o fundo do contradesmolde (a ponta da fresa) |
| Passes | Passo lateral | 3 |

A largura do contradesmolde é medida no ponto mais largo da fresa: o rebordo de uma fresa para ranhura em T ou para rasgo de chaveta, o canto da ponta de uma fresa rabo de andorinha, o equador de uma fresa chupa-chupa. O primeiro passe percorre a linha de centro. Cada par de passes seguinte alarga o contradesmolde no valor do passo lateral.

**O maior passo lateral.** O Slot Undercut, contradesmolde de ranhura, recusa um passo lateral que deixe uma tira entre dois passes. Uma fresa para ranhura em T ou para rasgo de chaveta limpa a parte plana no seu fundo: o diâmetro da cabeça menos dois raios de canto, pelo que uma fresa de 10 mm com raio de canto de 1 mm aceita no máximo 8 mm. Uma fresa rabo de andorinha limpa a extremidade estreita da sua cabeça: uma fresa rabo de andorinha de 20 mm e 60 graus com uma cabeça de 5 mm de altura aceita no máximo 14.226 mm. Uma fresa chupa-chupa aceita no máximo o diâmetro da sua esfera; a esfera deixa cristas no fundo, e uma nota indica-as quando são altas. Uma ranhura demasiado estreita para deixar uma tira aceita qualquer passo lateral.

A aproximação de entrada é a distância a partir de A, recuando ao longo da linha da ranhura, até ao ponto em que a fresa desce e sobe. Coloque esse ponto fora da matéria-prima ou num bolsão resultante do corte de uma operação anterior.

Faça primeiro o corte da ranhura para o pescoço, com uma operação Ranhura, e indique a largura dela como largura da ranhura do pescoço. Um rabo de andorinha ou um rasgo de chaveta aberto em cima não precisa de ranhura para o pescoço.

**Verificações que retêm o pós-processamento:** um movimento em Z enquanto há material na cabeça da fresa ou sobre ela ("moves the undercut cutter in Z with material in or over its head", ou seja, move a fresa de contradesmolde em Z com material na cabeça ou sobre ela); o pescoço ou o porta-ferramenta em material acima da cabeça ("shank/ holder ... collides with the uncut stock", ou seja, o encabadouro ou o porta-ferramenta colide com a matéria-prima não cortada), que é o resultado de uma ranhura para o pescoço em falta ou demasiado estreita; a cabeça ou o pescoço dentro da peça.

**Recusas comuns:** "entry slot ... mm is too narrow for the ... mm cutter neck" (a ranhura de entrada é demasiado estreita para o pescoço da fresa); "undercut width ... mm is narrower than the ... mm cutter head" (a largura do contradesmolde é menor do que a cabeça da fresa); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (o passo lateral deixa faixas que a ferramenta não consegue alcançar); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (o Contradesmolde de ranhura faz o corte com uma fresa para ranhura em T, para rasgo de chaveta, rabo de andorinha ou chupa-chupa).

**Simulação:** a vista da matéria-prima remove a forma real da cabeça e do pescoço, pelo que o contradesmolde aparece sob o seu teto. A verificação do programa executada antes de um pós-processamento lê a matéria-prima por cima e deixa a matéria-prima de um contradesmolde como estava; em vez disso, são as verificações acima que avaliam o contradesmolde.

## Traçado

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vista superior de uma trajetória pela linha de centro que segue uma cadeia selecionada.](../../../operation-paths.svg#Trace)

**Para:** conduzir o centro da ferramenta exatamente ao longo das arestas selecionadas, a uma profundidade: ranhuras, linhas riscadas, corte ao longo de uma cadeia. Não é aplicado nenhum desvio da ferramenta, pelo que se pode utilizar qualquer fresa ou uma ferramenta com conicidade.

**Seleções:** cadeias de arestas, abertas ou fechadas. **Definições:** Z superior, Z inferior e profundidade de corte 5 em Heights, avanços em Feeds. Não tem o separador Passes. **Recusa comum:** "empty trace region" (região de traçado vazia) quando não é selecionado nada utilizável.

Para marcar a matéria-prima sem uma peça 3D, coloque um esboço sobre a matéria-prima e selecione o perfil, cadeias individuais ou uma camada. O Traçado e a Gravação seguem cadeias abertas e fechadas e mantêm os arcos circulares. A ferramenta sobe entre traços separados. A verificação confere a marca em relação à matéria-prima e pode impedir o pós-processamento se o corte não for seguro.

**Do not touch** em **Geometry > Boundary > Boundaries** protege faces do modelo ou cadeias de arestas. Escolha **Pick protected**, termine a seleção e clique em **Apply**. O Traçado divide os percursos de corte à volta dos itens protegidos e verifica as entradas, as subidas e as ligações em avanço rápido contra o conjunto completo da ferramenta. **Clearance** acrescenta afastamento; um corte totalmente bloqueado é recusado com uma mensagem que indica o nome do item. A recusa nomeia todos os itens protegidos que a ferramenta encontra, não apenas o primeiro, para que os possa corrigir todos de uma só vez. Não coloque o mesmo item nas seleções de maquinagem e de proteção.

O Traçado aceita um **Start point** e um **Exit point**, introduzidos em X e Y do modelo (as mesmas linhas do Contorno 2D) ou definidos através do MCP `edit_operation`. O laço mais próximo do ponto de partida é traçado primeiro, a partir do local em que o ponto o encontra; o laço mais próximo do ponto de saída é traçado em último lugar e termina onde o ponto de saída o encontra. Uma seleção de ponto apenas desloca os pontos iniciais dos laços fechados e altera a ordem dos laços, pelo que o corte é o mesmo que sem seleções. Uma seleção de ponto é recusada, com uma mensagem que indica o seu nome, quando está fora de alcance (a mais de 1.5 diâmetros da ferramenta de um laço), quando está à mesma distância de dois locais, quando um único laço fechado não pode conter tanto o início como a saída, e num Traçado inclinado ou num Traçado selecionado a partir de um esboço.

## Gravação

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vista superior de uma trajetória de gravação que segue a linha central da marcação.](../../../operation-paths.svg#Engrave)

**Para:** o mesmo percurso pela linha central do Traçado, com nome próprio para a gravação de textos e marcações com uma fresa em V. Escolha Gravação quando o trabalho for de marcação, e Traçado quando for um canal funcional; a trajetória é a mesma.

**Seleções e definições:** como no Traçado.

**Do not touch** em **Geometry > Boundary > Boundaries** também se aplica à Gravação. Selecione faces do modelo ou cadeias de arestas a proteger e defina **Clearance** como no Traçado. A trajetória deixa intervalos à volta delas e mantém afastados os canelados, o encabadouro e o porta-ferramentas, inclusive nas entradas, nas subidas e nas ligações em avanço rápido. Um corte sem espaço seguro é recusado. Escolha **Apply** para confirmar as seleções.

A Gravação aceita o **Start point** e o **Exit point** do Traçado, com o mesmo alcance de 1.5 diâmetros da ferramenta e as mesmas recusas: o laço mais próximo do ponto de partida é cortado primeiro, a partir de onde o ponto o encontra, e o laço mais próximo do ponto de saída é cortado em último lugar. Uma seleção de ponto juntamente com itens de **Do not touch**, numa Gravação de traços de esboço ou numa Gravação inclinada (3+2) é recusada com uma mensagem que indica o seu nome, e não é ignorada. Sem uma seleção de ponto, a trajetória não se altera.

<a id="typed-text"></a>

### Texto introduzido

Para gravar um número de peça ou uma etiqueta, escreva-o na página Engrave. Na lista **Source**, escolha **New text…**. Abre-se um formulário por baixo da linha Source: o texto, a altura das maiúsculas, o espaçamento entre letras, o X e o Y na matéria-prima e o ângulo. **Pick on stock** preenche X e Y a partir de um ponto no topo da matéria-prima. **Engrave this text** coloca o texto como um perfil no topo da matéria-prima e torna-o a Source desta operação, num único passo de anulação.

O formulário recusa as mesmas entradas que a página Stock e nomeia cada uma delas: um texto vazio, um carácter sem glifo (as letras minúsculas também), uma altura ou um espaçamento fora dos limites, ou a falta de matéria-prima. Um texto recusado permanece no formulário para que o possa corrigir.

Com um texto introduzido como Source, **Update text** altera esse perfil num único passo de anulação. Um novo local é uma deslocação do perfil; um novo texto, altura ou espaçamento volta a criar o perfil com o mesmo nome. O perfil é um perfil normal da matéria-prima: é apresentado na lista em **Stock → Profiles**, e outra operação também o pode utilizar. Uma atualização altera-o para cada operação que o utiliza, e estas têm de ser geradas novamente. **Close text** fecha o formulário; **Edit text** volta a abri-lo. O formulário conhece os valores de um texto criado nesta sessão; depois de um projeto ser aberto novamente, escolha **New text…** para criar um novo.

## V-Carve

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vista superior da ponta da fresa em V a seguir a linha central de um contorno selecionado.](../../../operation-paths.svg#VCarve)

**Para:** entalhar letras, logótipos e outras formas fechadas com o cone de uma fresa em V. A ponta segue a linha central de cada contorno selecionado e desce tanto quanto a largura da forma nesse local o exige, de modo que o cone toca nas duas paredes em simultâneo. Escolha esta operação em vez de Engrave quando a forma tiver largura, e não apenas um traço.

A linha central é o **eixo medial**: os centros dos círculos que cabem dentro do contorno e tocam nas suas paredes. O raio local desses círculos e o ângulo incluído da fresa em V definem a profundidade da ponta abaixo de Top Z. Por exemplo, uma fresa em V de 90 graus num traço reto de 2 mm de largura precisa de cerca de 1 mm de profundidade (a trajetória mantém um pequeno sobre-metal na parede); um traço mais estreito sobe em direção à superfície. **Bottom Z** em **Heights** limita essa profundidade. Se Bottom Z estiver apenas 0.5 mm abaixo de Top Z, este traço fica com um fundo por limpar, a menos que **Flat clearing** em **Passes** esteja ativado. Selecione contornos fechados e uma fresa em V; as recusas relativas à ferramenta e à altura em falta, abaixo, indicam o que tem de ser corrigido.

**Ferramenta:** uma fresa de chanfrar (fresa em V). O ângulo da sua ponta define o cone, e o seu canelado tem de cobrir o corte mais profundo.

**Seleções:** contornos fechados. A fresa em V faz o corte dentro deles.

Com um modelo inteiro como origem, a fresa em V corta dentro do contorno que o modelo tem em Top Z. Utilize para isto um modelo apenas com as letras, com cada furo de uma letra (como num O) aberto até ao fundo do modelo. Uma peça que tenha as letras nela gravadas, ou que tenha uma face plana mais baixa ao lado do contorno, é recusada: a gravação cortaria a sua face superior acabada. Em vez disso, selecione as arestas da gravação.

Com a matéria-prima como origem, a fresa em V corta dentro do contorno da matéria-prima. Uma matéria-prima que contenha uma peça assim também é recusada, quando a gravação vai suficientemente fundo para atingir a peça. O mesmo se aplica a uma peça com uma face inclinada ou redonda acima de Bottom. A mensagem indica o nome da peça. Para gravar apenas a matéria-prima acima da peça, defina Bottom acima da peça.

Uma seleção na matéria-prima, por exemplo da sua face superior, segue a mesma regra quando a área selecionada cobre a face superior de uma peça assim, incluindo a de uma peça selecionada ao lado da matéria-prima. As arestas da gravação, e o fundo à volta de letras em relevo, são gravados. Defina Bottom no fundo da gravação, ou no fundo à volta das letras: um Bottom mais fundo é recusado. A fresa em V tem também de seguir as paredes da gravação. Quando uma parede é menos íngreme do que o flanco da fresa em V, ou quando há uma face íngreme no rebaixo selecionado, o V-Carve é recusado e a mensagem indica a profundidade do corte. Uma fresa em V com um ângulo maior consegue seguir uma parede menos íngreme. Onde duas paredes se encontram num canto da peça que aponta para dentro da gravação, têm de ser mais íngremes do que o flanco. Defina Top à altura da peça junto ao contorno selecionado: quando a peça aí é mais alta do que Top, o flanco da fresa em V corta-a, e o V-Carve é recusado.

A grelha do modelo, ou de uma peça na matéria-prima, tem de mostrar qual dos seus lados é o exterior. Um corpo com facetas orientadas em ambos os sentidos, ou com uma casca aberta, é recusado, porque uma gravação nele pode escapar à deteção. Uma folga na grelha com largura superior a 0.005 mm cria uma casca aberta. Um modelo com um espaço oco fechado acima de Bottom também é recusado. Repare a grelha ou volte a exportar o modelo, ou selecione as arestas da gravação. O mesmo se aplica a uma seleção na matéria-prima que cubra a face superior de uma peça assim.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Top Z | o topo do modelo (a profundidade inicial) |
| Alturas | Z inferior | 2 abaixo de Top Z (a profundidade máxima da ponta) |
| Alturas | Profundidade de corte | 5 |
| Passes | Limpeza plana | desativado |
| Passes | Passo lateral no fundo | 0.25 (apresentado apenas com a limpeza plana ativada) |

Onde a forma é mais larga do que o cone à profundidade máxima, a ponta para em Bottom Z. A limpeza plana faz então o corte desse fundo, deixando-o plano, com o passo lateral no fundo; com ela desativada, os locais largos mantêm o material que o cone não alcança.

**O maior passo lateral no fundo.** A limpeza das zonas planas recusa um passo lateral no fundo que possa deixar uma nervura com a profundidade total. O limite é metade da largura que o cone corta à profundidade máxima: uma fresa em V de 90 graus com 2 mm de profundidade aceita no máximo 1.990 mm. A ponta aguda deixa pequenas cristas em cada passo lateral; uma nota indica-as quando são altas.

**Recusas comuns:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)"; "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve"; "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)"; "V-Carve needs Top of Part Z: set the height"; "this model has a flat floor ... mm under Top beside that outline"; "this model closes a hole of that outline under Top"; "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" ou "that is wound inside-out" (também um espaço oco fechado acima de Bottom of Part Z: defina Bottom acima dele); "the picked recess has a steep finished face that the V-bit cannot follow"; "this part stands over Top of Part Z beside the picked area".

<a id="2d-chamfer"></a>

## Chanfro 2D

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Vista de secção do cone da ferramenta de chanfro apoiado ao longo da face do chanfro.](../../../operation-paths.svg#Chamfer2D)

**Para:** quebrar uma aresta superior com uma fresa de chanfrar num único passe: o cone da ferramenta fica apoiado na face do chanfro. Escolha esta operação em vez de Deburr para um chanfro de largura definida em arestas 2D.

**Seleções:** as arestas, ou as faces cuja aresta superior recebe o chanfro. Requer uma ferramenta cónica (de chanfro) cujo cone corresponda ao ângulo.

Um Chanfro 2D vertical em laços fechados com um desvio da ponta igual a zero aceita um **Start point** e um **Exit point**, na página da operação e através do MCP. Cada laço continua a ser cortado num circuito completo no seu próprio sentido, com entrada e saída na junção selecionada. Quando as duas seleções calham em laços diferentes, o laço inicial é cortado primeiro e o laço de saída em último lugar. Dois assentos separados num mesmo laço, percursos abertos ou mistos, dados de entrada provenientes de um esboço, uma ferramenta inclinada e um desvio da ponta são recusados com uma mensagem que os nomeia.

Numa preparação vertical com matéria-prima, um perfil DXF posicionado ou cadeias de esboço fechadas selecionadas podem conduzir a operação sem um modelo de peça. **Auto** lê o aninhamento dentro de cada perfil: os laços exteriores são arestas de saliência e os furos são arestas de furo interno. **Inside** e **Outside** utilizam o lado do material especificado. Cada cadeia selecionada tem de ser fechada e manter uma região não vazia na grelha de 0.000001 mm. Uma cadeia aberta ou colapsada pela grelha faz com que toda a seleção seja recusada, com uma mensagem que indica o nome da cadeia, em vez de essa cadeia desaparecer silenciosamente ao lado de outra.

Um esboço não dá permissão para fazer um corte numa peça que deve ser mantida. Aplicam-se as verificações existentes de cone, alcance, desvio da ponta, distância de segurança e pós-processamento. As cadeias de esboço circulares utilizam um ajuste de arcos em XY limitado pela tolerância e podem ser pós-processadas como G2/G3; os lados retos permanecem lineares. Antes de gerar qualquer trajetória, cada par selecionado é verificado em todos os desvios da ponta e lados do material. Cadeias coincidentes, limites amostrados em conflito e cadeias contidas que partilham uma aresta são recusados com uma mensagem que indica os dois nomes. Escolher outro lado não contorna a verificação.

A verificação utiliza os contornos amostrados e arredondados à grelha, e não as relações exatas entre as curvas originais. Um limite conexo que nalgum ponto esteja estritamente fora de outra região e noutro ponto avance para dentro dela mais do que a margem admitida para o par é recusado, mesmo que a limpeza booleana perca a sua fina área recortada. Aplicam-se também as verificações existentes de profundidade de interseção e de penetração para dentro. Uma aritmética de grelha verificada que seja inválida ou que provoque um excesso de capacidade é recusada com uma mensagem que indica o nome.

A margem admitida para o par soma os erros de corda reais das duas cadeias, os acréscimos da aritmética de posicionamento e 0.000016 mm para os efeitos da grelha. O erro de corda pedido é de 0.0001 a 0.0005 mm, mas o limite máximo de 1,024 (mil e vinte e quatro) passos pode tornar maior o erro real de um arco grande. Com uma tolerância de 0.01, círculos R4 iguais têm uma margem de cerca de 0.001012884 mm; círculos R200 iguais, de cerca de 0.001898476 mm. Alguns cruzamentos inferiores a essa margem continuam a ser aceites; nem todas as sobreposições são detetadas.

Os contactos e os aninhamentos estritos não são aceites em todos os casos. Em particular:

- Círculos R4 que se sobreponham em 0.0001 mm podem ter amostras separadas e ser pós-processados.
- Uma forma desenhada dentro de outra, a tocá-la ou com uma folga minúscula, pode ser recusada quando a amostragem em segmentos retos de qualquer tipo de curva suportado faz com que os contornos se cruzem antes do arredondamento para a grelha. Com uma tolerância de 0.01 mm, R4 em `(0,0)` e R2 em `(1.19994,1.59992)` têm uma folga desenhada de 0.0001 mm, mas os seus contornos amostrados cruzam-se e são recusados. Não há uma folga máxima prometida nem garantia de que todas as folgas maiores funcionem; as curvas grandes no limite máximo de 1,024 (mil e vinte e quatro) passos podem ter erros de amostragem maiores.
- Contactos reais minúsculos entre arestas retas podem ser arredondados para limites de grelha coincidentes e ser recusados.
- Uma forma de lados retos **tal como desenhada** pode tocar noutra pelo interior, ou ter uma folga positiva menor do que a grelha, e depois ser arredondada parcialmente para fora. Se esse mesmo contorno conexo avançar para o interior mais do que a margem admitida, é recusado. Uma pequena folga desenhada pode perder-se; não é indicada a maior folga perdida exata nem é dada garantia para todos os contactos ou formas encaixadas. Isto diz respeito ao arredondamento para a grelha, separadamente da amostragem das curvas. Os contactos apenas pelo exterior e uma forma amostrada que permaneça no interior após o arredondamento não passam a ser recusados por esta limitação do arredondamento.

Os casos de controlo na grelha com parede reta, com aresta inclinada que permanece no interior, separados e encaixados podem ser gerados e pós-processados. Os casos de controlo com arco e parede inclinada também são pós-processados com a tolerância de união predefinida e com 0.00001 mm. Um caso de controlo com contacto interno entre círculos na direção de um eixo é gerado, mas a constatação existente "cross in XY at shared depth" (cruzamento em XY a uma profundidade partilhada) impede o respetivo pós-processamento. Uma inclinação interior fora da grelha e um contacto interno de círculos numa direção não amostrada são recusados. Trata-se de casos de controlo específicos, não de uma promessa para todos os desenhos com a mesma descrição geral. Analise a recusa, que indica o nome do item, e o movimento gerado; a geração, por si só, não garante a permissão para pós-processar.

Com um desvio de ponta diferente de zero, um percurso desviado que se sobreponha a um percurso vizinho selecionado também é recusado, com indicação do nome da cadeia; a verificação existente da distância de segurança não é atenuada pela margem de amostragem. O teste existente da faixa de desvio também tem um limite de grelha: uma sobreposição ou folga de faixa menor do que a grelha pode desaparecer no arredondamento. Para paredes em X=0 e X=2 e um raio mínimo do cone de 1.0000002 mm, uma sobreposição ideal de faixas de 0.0000004 mm fica abaixo dessa grelha. A nova verificação da seleção não altera este limite existente. Mantenha as definições de **Boundary** nos valores predefinidos: o cone de um chanfro assenta na parede selecionada, pelo que o seu percurso não pode ser desviado nem aparado. Esta recusa existente aplica-se igualmente a fontes de modelo e de esboço; em vez disso, selecione outras cadeias.

Através do MCP, indique o perfil como fonte em `add_operation`, ou utilize `list_features` e `set_operation_geometry` para selecionar os IDs da respetiva cadeia ou camada. O lado e o sentido continuam a ser parâmetros da operação. Gere e verifique antes de pós-processar. Guardar e reabrir preservam as cadeias selecionadas e a trajetória. O novo termo de carimbo, exclusivo do Chanfro de esboço, torna desatualizadas as trajetórias guardadas por compilações anteriores do PR, pelo que uma antiga trajetória com sobreposição não pode ser pós-processada apenas porque as suas entradas não mudaram. Gere-a novamente com as novas verificações de seleção. O Chanfro de esboço também regista uma vez a impressão digital da geometria primitiva exata de cada desenho utilizado. Substituir um desenho com o mesmo nome já não pode deixar a trajetória antiga como atual só porque os IDs das cadeias não mudaram. Editar qualquer outra parte desse mesmo desenho também pode tornar a operação desatualizada; gere-a novamente. Os IDs de cadeia utilizados para a seleção permanecem estáveis. Os carimbos do Chanfro de modelo, do Deburr e das outras operações não mudaram.

Para chanfrar apenas uma parte do contorno de arestas de um modelo sólido, selecione uma ou mais cadeias abertas. As seleções ligadas formam um único percurso. As cadeias separadas têm percursos separados. A fresa entra e sai de cada percurso pelo lado livre, sem material. Cada percurso precisa de uma parede do modelo à profundidade do chanfro. Quando **Top of Part Z** está acima da aresta selecionada e não é encontrada nenhuma parede à profundidade do chanfro abaixo desse valor, o percurso lê, em vez disso, a parede imediatamente abaixo da aresta selecionada, e o cone trabalha a partir da altura da própria aresta. Um percurso sem parede em nenhum dos dois locais é recusado: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (a aresta aberta selecionada para o chanfro não tem parede do modelo à profundidade de chanfro programada). Para cadeias abertas, mantenha desativadas as definições **Boundary** de limite de área.

**Do not touch**, no separador Geometry, protege faces do modelo ou cadeias de arestas contra um 2D Chamfer. Escolha **Pick protected**, selecione os itens e clique em **Apply**. **Clearance** acrescenta um afastamento. As restantes definições de limite (Boundary) continuam a não se aplicar. O percurso do cone é a própria aresta selecionada, pelo que não é deslocado nem aparado em torno de um item. Cada corte, mergulho e ligação é verificado em relação à ferramenta completa: o cone, os canelados acima deste, o encabadouro e o porta-ferramenta. O cone é tratado como um cone, e não como o cilindro que o envolve. Numa preparação vertical, as ligações em avanço rápido sobem por cima de um item protegido. Um percurso que, mesmo assim, se aproxime mais do que a distância de segurança é recusado com indicação do nome do item (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) e nada é pós-processado. Selecione cadeias abertas para chanfrar apenas as arestas que ficam livres. Uma face da própria aresta chanfrada não pode ser protegida: o cone corta-a, e a recusa indica o nome dela.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Largura do chanfro | 0.8 |
| Geometria | Ângulo do chanfro | 45° |
| Geometria | Lado | Auto |
| Geometria | Tolerância | 0.01 |

O fundo não é definido: resulta da largura e do ângulo. Não tem separador Passes.

**Recusas comuns:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (a operação de chanfro trabalha a face com um cone e precisa de uma fresa de chanfrar); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (um chanfro de quarenta e cinco graus exige um cone de noventa graus; a ferramenta indicada tem ... graus); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (o cone da ferramenta tem ... mm de canelado, menos do que a profundidade de ... mm a que esta face se encontra).

Numa passagem fechada a partir de um modelo, o 2D Chamfer escreve arcos com interpolação circular (G2/G3) quando o ajuste se mantém dentro da tolerância.

## Circular

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vista superior de passagens concêntricas a desbastar um bolsão circular.](../../../operation-paths.svg#Circular)

**Para:** um bolsão redondo com um centro e um raio dados, cortado em anéis, com fundo plano ou abobadado (**Vault - dome floor**). Escolha esta operação em vez de Pocket quando o círculo for uma cota, e não uma face do modelo.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Centro X / Centro Y | 0 / 0 |
| Geometria | Raio | 25 |
| Geometria | Abóbada - fundo abobadado | desativado |
| Passes | Largura de corte / Sobremetal | 3 / 0 |
| Alturas | Profundidade de corte | 5 |
| Entrada no contorno / saída do contorno | Entrada | Plunge, raio da hélice 1 |

Uma operação Circular plana corta todos os anéis de um nível num único percurso em profundidade, com uma entrada por cada nível, no primeiro anel da ordem definida em **Pass starts at**. A ligação de um anel ao seguinte é um avanço radial no plano de corte, comprovadamente livre pela regra dos anéis, pelo que a ferramenta não sobe nem volta a entrar em cada anel. Uma ligação que não possa ser comprovada é feita com levantamento, e uma nota na trajetória indica o motivo. Os raios dos anéis e os arcos de cada anel não mudam.

Uma operação Circular plana aceita um ponto de início e um ponto de saída (no separador Geometry ou com um clique na área de visualização). Cada ponto é lido como uma semirreta a partir do meio do círculo; apenas contam as suas coordenadas X e Y. O primeiro anel da ordem definida em **Pass starts at** começa na semirreta de início, e cada anel seguinte começa na semirreta oposta. No último nível, o último anel corta uma volta completa e depois prossegue, no sentido do corte, até à semirreta de saída. Um ponto no meio, fora do círculo, ou numa operação Circular abobadada, ou numa operação Circular inclinada, é recusado com indicação do respetivo nome. Sem nenhum ponto definido, a trajetória não muda.

Com uma saída do contorno **Perpendicular**, o último anel de cada nível deixa a parede ao avanço de corte, em linha reta em direção ao meio do círculo, antes de a ferramenta subir. Um anel demasiado pequeno para o movimento de saída não tem espaço para sair lateralmente: nesse caso, a ferramenta sobe em avanço, a direito, para fora do seu próprio corte, e a trajetória indica-o. Sem saída do contorno definida, a trajetória não muda.

Uma ligação com levantamento volta a descer pela Ramp ou Helix que escolheu. Quando isso não é possível, a ferramenta mergulha. Se esse mergulho entrar numa coluna que nenhum corte anterior tenha libertado, a trajetória avisa com `EntryStandIn` (contando cada mergulho deste tipo), e a nota diz "plunged into material at the plunge feed" (mergulhou no material ao avanço de mergulho). O aviso é apenas informativo: o pós-processamento não é bloqueado. Uma ferramenta que não corta ao centro nunca recebe esse mergulho; as suas ligações com levantamento voltam a descer por uma hélice. Um centro que esteja fora da grelha de mícrones por uma fração de mícron tem os seus anéis ligados no plano como qualquer outro.

Um fundo **Vault** mantém a ordem anel a anel: cada anel tem a sua própria sequência de profundidades, e a operação Circular sobe verticalmente até ao plano **Clearance** definido em **Heights**, atravessa a essa altura e entra no anel seguinte. Por exemplo, com Top Z 0 e Clearance Z 10 mm, a transferência entre os anéis da abóbada é feita em Z 10, mesmo quando os anéis cortam abaixo de Z 0. Um "clearance plane below the first cut level" (plano de distância de segurança abaixo do primeiro nível de corte) é recusado; aumente Clearance antes de gerar.

**Recusas comuns:** "circle radius must be positive" (o raio do círculo tem de ser positivo); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (o passo lateral tem de ficar dentro do raio da fresa - o último anel poderia deixar um núcleo por cortar).

## Rosca

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vista do deslocamento helicoidal da ferramenta em torno de uma rosca interna.](../../../operation-paths.svg#Thread)

**Para:** fresagem de uma rosca interna com uma fresa de roscar helicoidal. Escolha esta operação em vez de um ciclo de roscagem com macho para roscas grandes, materiais duros ou uma máquina sem fuso para roscagem rígida. O passo é dado pela ferramenta.

**Seleções:** furos, encontrados com **Detect holes**. Ferramenta: uma fresa de roscar (uma ferramenta do tipo macho de roscar que indica o passo).

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Z inferior | o próprio fundo de cada furo (substituição opcional) |
| Passes | Avanço de penetração radial por passagem | 0.1 |
| Avanços | Fresagem a puxar | ativado (uma rosca direita) |

**Uma rosca abaixo de um furo rebaixado** tem o corte feito do fundo do rebaixamento para baixo, no furo mais estreito por baixo dele. Há três casos que são recusados com uma mensagem que os identifica, com as coordenadas X Y do furo: um furo que não desce sem interrupção até ao fundo da rosca ("thread milling cuts only a bore it can see" (a fresagem de rosca só corta um furo que consegue ver)); uma rosca que alcança o degrau, onde o furo estreito tem menos de um passo de profundidade acima do fundo da rosca; e um degrau que fica dentro do diâmetro maior da rosca, onde o dentado da fresa o cortaria.

**Um furo passante** é roscado até à sua saída. A fresa ultrapassa a saída na distância de **Break-through** (separador Heights). A predefinição é um passo, ou um quarto do passo helicoidal para uma rosca com mais de 4 entradas, porque o arco de entrada sobe um quarto do passo helicoidal antes de a rosca começar. Se declarar uma ultrapassagem menor do que essa subida, a operação tem uma nota que indica que parte do furo, na saída, fica sem rosca. A fresa precisa desse espaço livre por baixo da peça.

**Recusas comuns:** "thread milling needs at least one hole" (a fresagem de rosca precisa de pelo menos um furo); "a thread mill needs a positive pitch to time its helix against" (uma fresa de roscar precisa de um passo positivo para sincronizar a sua hélice); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (o avanço de penetração tem de estar entre zero e a profundidade de rosca, em mm, correspondente a este passo); "the thread at (...) reaches into the step ..." (a rosca na posição indicada alcança o degrau); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (o degrau acima da rosca fica dentro do diâmetro maior da rosca).

## Furação com broca

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vista lateral de um curso de furação axial e da retirada.](../../../operation-paths.svg#Drill)

**Para:** furação com broca, furação de centro, roscagem com macho e mandrilamento por ciclo, com ciclos fixos. **Detect holes** preenche a lista de furos a partir do modelo; uma nova operação de furação com broca começa vazia e recusa-se a gerar enquanto não tiver furos.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Plano R (o avanço começa aqui) (`top_z` no MCP) | topo do modelo + 2 mm |
| Alturas | Z inferior | o próprio fundo de cada furo; **Override the hole floors** para definir um |
| Passes | Ciclo | Auto: a ferramenta decide (um macho de roscar faz a rosca, uma barra de brocar faz o mandrilamento, uma broca escolhe em função da profundidade no material em relação ao seu diâmetro); ou Furo de centro, Furação com broca, Furação por penetrações sucessivas (peck), Roscagem com macho (rígido), Mandrilamento, Mandrilamento invertido, Roscagem com macho (porta-macho flutuante), Alargamento, Mandrilamento fino, Furação profunda por penetrações sucessivas (retirada total), Roscagem com macho (rígido, quebra de apara) |
| Passes | Profundidade de cada penetração (peck) | Auto (de acordo com o ciclo) |
| Passes | Tempo de espera no fundo | 0 s |

Ferramentas: broca, macho de roscar ou barra de brocar.

No MCP (`add_operation`, `edit_operation` e `list_operation_types`), `top_z` é o plano R dos ciclos de furação com broca: a altura em que o movimento em avanço rápido para e o movimento em avanço começa, e não a boca do furo. Numa nova operação de furação com broca, o valor predefinido de `top_z` é 2 mm acima do topo do modelo, para que a ferramenta se aproxime sem tocar na face e o macho de roscar tenha um percurso de entrada. Se colocar o plano R no topo de um furo, o CamCraft continua a gerar e a pós-processar a operação, e acrescenta uma nota (`R plane on hole top:`) para avisar que não há folga de aproximação nem percurso de entrada para o macho.

Auto mede a profundidade de cada furo a partir da boca, e não a partir do plano R. O espaço vazio entre o plano R e o furo não conta. Uma broca usa o ciclo de furação simples (`G81`) até um diâmetro de profundidade no material, a furação por penetrações sucessivas (peck) com quebra de apara (`G73`) até quatro diâmetros e a furação por penetrações sucessivas com retirada total (`G83`) para além disso. Escolha **Deep peck (full retract)** para obter `G83` em qualquer furo, por exemplo num material pastoso que compacta as aparas.

Escolha **Tap (rigid, chip break)** (`chip_break_tap` no MCP) para um macho de roscar que tenha de quebrar a apara num furo fundo ou num material que forma aparas longas. O macho faz um corte de uma **Peck depth**, recua para fora da rosca e continua o corte. Isto só é seguro num comando que mantenha o fuso e o avanço sincronizados enquanto o macho recua. Por isso, nunca é automático e exige que seja introduzida a profundidade de cada penetração (peck) do macho: Auto é recusado com uma mensagem que o identifica. Só o pós-processador Fanuc escreve esta função, como `Q` em `G84` depois de `M29 S`, e apenas com a sua opção **Rigid tap M29 before G84** ativada. Todos os outros pós-processadores recusam a operação, identificando-a pelo nome, e não escrevem nenhum ficheiro. O comando decide até onde vai cada recuo (uma distância curta ou o plano R; parâmetro 5200 bit 5 da Fanuc). A trajetória do utensílio e a simulação mostram cada recuo até ao plano R, que é o mais longo dos dois.

A furação com broca recusa, identificando pelo nome, uma altura de salto, um fundo, uma profundidade de penetração (peck) ou um fundo calculado que não seja um número finito, antes de planear as penetrações sucessivas. Uma operação Cross Drill também verifica, em relação ao raio da matéria-prima, cada avanço rápido que passa para o avanço de corte, e recusa um avanço rápido que cruze o fuso ou que coloque a aresta da broca dentro do raio da matéria-prima.

Os furos transversais são trabalho de ferramenta motorizada: exigem um torno ou um centro de torneamento e fresagem com torreta. Numa fresadora, máquina de corte por plasma, por jato de água ou por laser, máquina de eletroerosão a fio ou de eletroerosão por penetração, **Generate** recusa uma operação Cross Drill e identifica-a pelo nome ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). **Detect holes** numa fresadora ignora um furo radial e indica onde está e o que fazer: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (o furo radial foi ignorado: a máquina é uma fresadora sem torreta - abra-o com a broca numa preparação virada para ele).

Uma operação Cross Drill pode usar um modelo de fidelidade reduzida quando o erro da sua grelha deixa uma tolerância de verificação positiva. O CamCraft aumenta o afastamento, a entrada, o alcance e a distância de segurança do porta-ferramenta exigidos, para compensar esse erro. Também torna mais rigorosas as verificações da peça e dos avanços rápidos radiais. Se o erro consumir toda a tolerância, importe novamente o modelo com um limite de facetas STEP mais elevado.

O ciclo **Bore** (um mandrilamento expandido: entrada em avanço, depois saída em avanço rápido) precisa de uma paragem do fuso antes da retirada. Heidenhain, TinyG e Carvera não conseguem fazer isso, pelo que o recusam, com ou sem tempo de espera: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". A furação comum continua disponível nesses pós-processadores. Escolha outro pós-processador ou outro ciclo.

A deteção de furos mantém separados os furos coaxiais em chapas grossas distintas. Dois furos que se alinham através de uma cavidade fechada (uma parede mais larga do que as paredes de cada lado dela, de modo que nenhuma ferramenta reta a alcança por qualquer das extremidades) são dois furos, cada um cego na cavidade, e não um único furo passante escalonado que atravessa o vazio.

Em Drill, Bore e Thread, cada grupo Start point e Exit point tem um botão **Pick**: um clique num furo escreve o centro desse furo. Um clique fora de qualquer furo não escreve nada, e a linha de estado indica-o. Uma operação Drill que rosca com macho (**Tap (rigid)**, **Tap (floating holder)**, ou Auto com um macho de roscar) recusa um furo que nada tenha aberto antes. O CamCraft lê a matéria-prima em bruto dentro do círculo do diâmetro interno da rosca, desde o topo até ao ponto mais baixo do macho, e, onde a matéria-prima em bruto está no caminho, a matéria-prima que as operações anteriores da preparação deixam. Um furo que ainda está fechado é recusado com uma mensagem que o identifica, com a sua posição, a altura que está no caminho e o diâmetro interno a furar: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (acrescente, antes do macho, uma operação de furação com broca com, pelo menos, o diâmetro interno e mais profunda do que o macho). Se não houver nenhum corte anterior, ou se não for possível ler um programa anterior, o furo conta como não aberto. Uma preparação sem matéria-prima nunca é considerada vazia, pelo que só o programa anterior pode abrir o furo nesse caso. Mover a operação Drill para depois da operação de macho marca a operação de macho como desatualizada.

Drill, Bore e Thread deixaram de assinalar uma invasão da peça (gouge) em cada movimento quando um furo cego tem um fundo fino sobre uma abertura inferior e a ferramenta cabe no furo. O fundo fino já não faz com que a abertura por baixo apareça como uma parede do furo. Uma parede que esteja dentro do furo, como a face plana de um furo em D, ou um furo no modelo mais estreito do que o declarado, continua a impedir o pós-processamento.

**Recusas comuns:** "no holes to drill" (não há furos para abrir com broca); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model"; "tap leaves no thread core" (o macho não deixa núcleo da rosca); um macho de roscar num furo que não foi aberto com broca.

## Bore

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vista de uma interpolação circular dentro de um furo.](../../../operation-paths.svg#Bore)

**Para:** desbastar e fazer o acabamento de um furo com uma fresa de topo menor do que o furo. A estratégia **Rings** faz o corte de furos largos em anéis concêntricos, nível a nível: em cada nível, a ferramenta mergulha no centro, varrimentos radiais abrem cada faixa anelar e o último anel faz o acabamento da parede. A estratégia **Helical** faz o corte de um rebaixamento ou de um furo até duas vezes o diâmetro da ferramenta sem mergulho vertical (ver abaixo). Escolha Bore em vez de um ciclo de mandrilamento de Drill quando não houver uma barra de brocar do tamanho certo.

**Seleciona:** furos, encontrados com **Detect holes**.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Profundidade de corte (passo da hélice em Helical) | 5 |
| Alturas | Z inferior | o próprio fundo de cada furo |
| Passes | Estratégia | Rings (nível a nível) |
| Passes | Passe de repetição (apenas Helical) | desativado |
| Passes | O passe começa em (apenas Rings) | Auto |
| Passes | Sobremetal a deixar | 0 |
| Passes | Tolerância | 0.01 |

**Pass starts at** define a ordem dos anéis em cada nível. **Auto** faz o corte do centro para fora e termina na parede. Um furo não tem parede interior, por isso **Inside** corresponde à mesma ordem. **Outside** faz primeiro o corte do anel da parede e depois avança para dentro até ao centro. Cada nível continua a começar com o mergulho no centro.

**Recusas comuns:** "boring needs at least one hole" (o mandrilamento precisa de pelo menos um furo); "clearance plane below a hole entry" (plano da distância de segurança abaixo da entrada de um furo).

Num furo cego, o espaçamento dos anéis usa o alcance da fresa no fundo, de modo que uma fresa toroidal não deixa uma crista no interior do fundo. Os furos pequenos mantêm um único anel quando as suas faixas de fundo se encontram. Um plano que precise de mais de 4,096 (quatro mil e noventa e seis) anéis é recusado antes da geração; reveja os tamanhos do furo e da ferramenta.

A página Bore tem um grupo **Entry**: mergulho (a predefinição), **Ramp** ou **Helix**. Os ângulos da rampa de aproximação e da hélice limitam cada descida. Uma entrada em rampa ou em hélice funciona até num furo apenas 0.025 mm mais largo do que a ferramenta. Uma entrada Arc é recusada, e a mensagem identifica-a pelo nome.

Uma entrada **Ramp** de Bore avança em ziguezague ao longo do primeiro varrimento radial. Um ângulo de entrada não definido significa 3 graus. Um ângulo de ligação separado não a torna mais inclinada. Se o varrimento for demasiado curto, a trajetória indica que substitui a entrada em rampa por um mergulho com o avanço de mergulho; a descida de regresso a um anel também é indicada nas notas de entrada.

### Estratégia Helical

Defina **Strategy** como **Helical** no separador Passes. Para cada furo, a ferramenta desloca-se para cima do furo à altura da distância de segurança e desce até à altura de mergulho acima do material. Em seguida, faz o corte de uma hélice contínua com a aresta da fresa na parede acabada, dali até ao fundo do furo. No fundo, executa um círculo plano completo para remover o degrau da rampa. Depois, afasta-se da parede até ao centro e faz a retirada. **Spring pass** acrescenta um segundo círculo no fundo, sem profundidade adicional. Num furo passante, a hélice continua para além do fundo no valor da ultrapassagem (break-through).

O separador Heights chama à profundidade de corte **Helix pitch**: a descida em cada volta da hélice. **Climb milling** no separador Feeds define o sentido (a fresagem a puxar é no sentido anti-horário, G3). A hélice usa o avanço de rampa do separador Lead-in quando este está definido; caso contrário, usa o avanço de corte. Quando o limite **Engagement** do separador Lead-in está ativado, o avanço da hélice e o avanço do primeiro círculo no fundo são ajustados proporcionalmente ao limite, e as notas da trajetória indicam-no. O passe de repasse mantém o avanço de corte. As ligações entre níveis do separador Lead-in não se aplicam, porque a hélice não tem níveis.

Uma única hélice limpa todo o fundo apenas quando a aresta interior da fresa alcança o centro. Com uma fresa de topo reto, o maior furo é o dobro do diâmetro da ferramenta (mais o dobro do sobremetal a deixar): uma fresa de topo Ø6 faz o corte de furos até Ø12. **Detect holes** ignora um furo mais largo e indica o seu nome. Use a estratégia Rings ou uma ferramenta maior para esse furo.

Uma fresa sem corte ao centro tem um núcleo sem corte no seu eixo (um quarto do seu diâmetro, a mesma regra do mergulho). A hélice só faz o corte no eixo do furo quando o círculo da parede fica pelo menos a essa distância dele, pelo que o menor furo para uma fresa deste tipo é o diâmetro dela mais metade do diâmetro (mais o dobro do sobremetal a deixar): Ø9 com uma fresa de topo Ø6. Uma ferramenta com corte ao centro não tem esse limite.

**Pass starts at** não se aplica à estratégia Helical, porque uma única hélice por furo não tem ordem de anéis. Mantenha em **Auto**.

Exemplo: um rebaixamento M6, Ø11 x 7 de profundidade, com uma fresa de topo reto Ø6 e um passo da hélice de 1 mm. A ferramenta começa a hélice 2 mm acima do material (a altura de mergulho predefinida) e dá nove voltas até ao fundo. Em seguida, faz o corte de um círculo no fundo.

**Recusas da estratégia Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (o furo é demasiado largo para uma única hélice com essa fresa: a hélice deixa um núcleo no fundo); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (a hélice desce com uma inclinação excessiva: defina a profundidade de corte (o passo da hélice) com o valor indicado ou inferior) (o valor é arredondado por defeito, para que o possa escrever tal como é mostrado). Uma hélice com uma inclinação superior a 15 graus aproxima-se de um mergulho. Isto acontece num furo apenas um pouco mais largo do que a ferramenta. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting"; "Pass starts at ... is not available with the Helical strategy".

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
