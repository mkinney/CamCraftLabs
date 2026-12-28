+++
title = "Operações de fresamento 2D"
description = "Uma seção para cada tipo de fresamento 2D e de furação: para que serve, suas principais configurações e padrões, o que ele seleciona e as recusas que você tem mais chance de encontrar."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência para os tipos dos grupos **Milling 2D** e **Drilling** da faixa de opções de [operações](@/guide/operations/_index.md) (consulte [Apalpação](@/guide/operations/operations-probing.md) sobre o tipo Sonda). Sobre as próprias abas e o que um clique seleciona, consulte aquela página; sobre o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas em um documento em polegadas), e os avanços em mm/min (in/min). Os padrões abaixo são os valores com que uma operação recém-criada começa: avanço 1200, avanço de mergulho 300, fresamento concordante ativado, distância de segurança 25 acima do topo da matéria-prima, topo no topo do modelo, fundo no fundo do modelo, profundidade de corte 5, passo lateral 3 e, quando o tipo tem um, um plano de recuo 10 acima do topo da matéria-prima. Uma operação cujo tipo foi alterado mantém os números que já tinha. Bolsão, Adaptativo 2D e Deslocamento 2D dimensionam sua hélice de entrada em 0.4 x o raio da ferramenta quando criados com uma ferramenta.

Todo tipo verifica sua ferramenta. Faceamento, Contorno, Bolsão, Adaptativo, Deslocamento, Ranhura, Ranhura trocoidal, Circular e Mandrilamento fazem o corte com uma fresa de topo reto ou toroidal; uma Ranhura com **Floor radius** (uma ranhura de fundo arredondado) faz o corte com uma fresa de ponta esférica; Traçado e Gravação aceitam qualquer fresa ou uma ferramenta em cone; V-Carve aceita somente uma fresa de chanfrar (V-bit); Contradesmolde de ranhura aceita somente uma fresa para ranhura em T, para rasgo de chaveta, rabo de andorinha ou pirulito. Uma ferramenta errada é recusada com uma mensagem que a identifica pelo nome ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e um documento sem nenhuma ferramenta adequada recebe a orientação de adicionar uma à biblioteca de ferramentas.

Use Ctrl+click para montar uma seleção de elementos a partir de várias arestas. O CamCraft aceita a primeira aresta mesmo quando essa aresta sozinha não consegue definir uma região; **Generate** verifica a seleção completa. Uma linha Boundary (limite) ativada aceita faces e arestas, independentemente do modo de seleção da barra de ferramentas. Seu limite aberto pode conter cadeias separadas que mantêm a área entre elas. Cadeias que se cruzam, que se tocam ou ambíguas são recusadas; Contorno continua seguindo uma única cadeia de limite aberto. Os limites Include e Exclude devem permanecer fechados. Um limite Include ou Exclude também pode ser uma cadeia fechada ou uma camada inteira de um esboço DXF posicionado. Uma cadeia aberta ali é recusada com uma mensagem que a identifica pelo nome ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead") (um limite de inclusão / exclusão deve ser fechado; as seleções formam uma cadeia aberta; use-a como limite aberto).

Um limite restringe a trajetória ou é recusado. Em uma operação de desbaste como Bolsão 2D, um Include que fica totalmente dentro da área já usinada "adds no area, so it limits nothing" (não acrescenta área, portanto não limita nada) e é recusado, com uma mensagem que o identifica pelo nome, quando você gera: para manter o corte dentro desse laço, defina-o como **Boundary**. Um limite visto de canto ao longo do eixo da ferramenta da operação não delimita nenhuma área ali, e é recusado quando você o define. Uma trajetória da ferramenta salva antes desta regra aparece uma vez como **Stale** e é gerada novamente.

Em **Geometry > Boundary > Tool**, **Inside boundary offset** move a aresta ou o laço de face selecionado antes da contenção da ferramenta: um valor positivo expande a área para fora e um valor negativo a encolhe. **Outside boundary offset** move somente a parte de um limite aberto que fica do lado da matéria-prima; a aresta selecionada permanece no lugar. Por exemplo, Outside boundary offset -2 mm recolhe 2 mm para dentro os passes de corte em vazio, sem mover a aresta do lado da peça. Uma área fechada não tem lado externo, portanto essa configuração não tem efeito nela. Limites que se cruzam ou ambíguos continuam sendo recusados; corrija as seleções em vez de adicionar um deslocamento.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

<a id="dxf-profiles"></a>

## Perfis DXF

Um perfil DXF pertence à matéria-prima de uma preparação; ele não é um modelo sólido. Consulte [Posicionar um perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Uma operação 2D pode indicar o perfil como sua origem. **Contorno 2D, Chanfro 2D, Trace, Engrave, Ranhura, Ranhura trocoidal, Bolsão 2D, 2D Adaptive e 2D Offset são gerados a partir de cadeias ou camadas selecionadas.** Os outros tipos 2D, inclusive o faceamento, recusam com uma mensagem que os nomeia e não deixam nenhuma trajetória da ferramenta. Contorno 2D, Chanfro 2D, Trace e Engrave também são gerados a partir de um perfil inteiro. O chanfro exige cadeias desenhadas fechadas: um desenho aberto não indica o lado do material. Para chanfrar uma aresta aberta da peça, selecione essa aresta no modelo; uma aresta aberta do modelo obtém seu lado a partir da parede abaixo dela. Contorno, Trace e Engrave também aceitam cadeias abertas, com suas próprias restrições. Um perfil inteiro é recusado como origem de Bolsão 2D, Adaptive e Offset. Em vez disso, selecione as cadeias fechadas desejadas ou uma camada. Ranhura e Ranhura trocoidal exigem um contorno de ranhura ou uma linha de centro selecionados, não o perfil inteiro. Uma operação faz o corte de uma cadeia: crie uma operação para cada ranhura de uma camada. Uma linha de centro pode ser reta ou curva (linhas e arcos tangentes, veja Ranhura abaixo). Uma cadeia fechada é sempre lida como um contorno de ranhura, nunca como uma linha de centro. O contorno a fio (Wire Contour), fora do grupo de fresagem, aceita uma cadeia fechada selecionada, sujeita às suas verificações de fio e de matéria-prima. Um perfil não tem topo nem fundo de modelo: use referências de altura da matéria-prima ou fixas. Operações 3+2 inclinadas em perfis são recusadas.

No [Chanfro 2D](#2d-chamfer), uma cadeia desenhada não dá permissão para chanfrar uma peça mantida. A verificação de sobreposição de toda a seleção usa as regiões amostradas, com a margem de curva e de grade descrita abaixo. Não é um teste exato de interseção das curvas originais. Cadeias idênticas e cadeias aninhadas que compartilham um limite também são recusadas. Essas verificações são aplicadas antes da geração em todos os deslocamentos da ponta e lados do material, inclusive Auto. Continuam sendo aceitas as regiões amostradas separadas, as estritamente aninhadas, as que se tocam em uma aresta e as que se tocam em um ponto, sujeitas às verificações de lado, de ferramenta e de folga do deslocamento abaixo. Curvas analiticamente aninhadas, mais próximas entre si do que o seu erro de amostragem, podem ter limites amostrados que se cruzam e ser recusadas. Pequenos efeitos de aliasing da grade também podem transformar um toque real em uma recusa por limites coincidentes; isso não é uma garantia de que todo toque verdadeiro ou toda curva aninhada será gerado.

## Sobremetal no fundo

Em **Heights**, no **Face**, **Contorno 2D** ou **Bolsão 2D**, defina **Sobremetal no fundo** para ajustar o último nível de corte. Um valor positivo deixa material acima de **Bottom Z** ou **Cut Z**. Um valor negativo corta abaixo dessa altura onde as verificações da peça, da matéria-prima e do dispositivo de fixação da peça permitirem. Zero mantém os níveis de corte usuais. **Stock to leave** continua definindo o sobremetal radial nas paredes. O CamCraft recusa um último nível igual ou superior ao **Top Z** da operação. Para um sobremetal de **Face** diferente de zero, ative **Stage down to Cut Z** e defina **Top Z** e **Stepdown**. **Top Z** dá ao CamCraft um limite explícito para o último corte. Para um **Face** de plano único sem **Top Z**, deixe **Sobremetal no fundo** em zero.

Projetos e receitas de corte mais antigos sem **Sobremetal no fundo** salvo são carregados com zero. Uma biblioteca que contém qualquer sobremetal diferente de zero usa a versão 2 de receita de corte. Um CamCraft mais antigo recusa a biblioteca inteira enquanto alguma receita dela tiver um sobremetal diferente de zero. Uma biblioteca apenas com sobremetais iguais a zero usa a versão 1.

## Faceamento

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vista superior de passes de faceamento paralelos sobre o topo da matéria-prima.](../../../operation-paths.svg#Face)

**Para:** remover a matéria-prima acima da peça, normalmente a primeira operação. Um novo faceamento faz o corte em etapas, do topo da matéria-prima até o topo da peça. O início e a saída são **Automatic**. No grupo **Geometry** aberto, **Pick start** ou **Pick exit** e um clique na peça ou na matéria-prima gravam o ponto; o gerador o ajusta a um canto da face. **Type X Y** começa no canto automático. Escolha o faceamento em vez de um bolsão quando a área a limpar for todo o topo da matéria-prima, e não uma região dentro da peça.

**Seleções:** nenhuma é necessária. Por padrão, é feito o faceamento de todo o contorno externo da matéria-prima; as seleções o limitam a uma área menor.

Quando você seleciona uma face, a legenda de alturas na viewport mostra uma linha **Picked face** em **Cut**: a altura da face e a matéria-prima acima dela. A linha não altera nenhuma altura. Se a seleção não fornecer um plano, a linha informa o motivo e o que selecionar em vez disso. Por exemplo, um "open body" (corpo aberto) tem um furo na malha: repare a malha ou selecione uma face de um corpo fechado. Em uma vista estreita, a linha usa duas linhas ou mostra apenas a altura ou a causa.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Z de corte | topo do modelo + 0 (topo da matéria-prima + 0 quando nenhuma peça está carregada) |
| Alturas | Descer em etapas até o Z de corte (Z superior, profundidade de corte) | ativado: Z superior vazio (a partir do topo da matéria-prima), profundidade de corte 0.5 mm |
| Alturas | Sobremetal no fundo | 0 |
| Passes | Passo lateral (espaçamento em Y) | 3 |
| Passes | Furos | Passar por cima (ou Cruzar em corte em vazio, passar por cima das ilhas; Continuar o corte direto) |
| Passes | O passe começa em | Auto, não usado: as linhas vão de borda a borda, portanto não há ordem de dentro para fora nem de fora para dentro |

Em **Passes**, ative **Arc turns at row ends** para arredondar as voltas entre as linhas de faceamento. Com **Arc radius = half the row spacing**, a volta é um semicírculo onde couber. Para definir um **Arc radius** menor, desmarque essa caixa de seleção. Onde houver espaço, o CamCraft une dois arcos de um quarto de círculo com um movimento reto fora da área de faceamento.

**Do not touch** está em **Geometry > Boundary > Boundaries**. Escolha **Pick protected**, selecione faces do modelo ou cadeias de arestas, depois escolha **Done** e **Apply**. **Clearance** acrescenta uma distância de segurança em torno do conjunto completo da ferramenta (canais, haste e porta-ferramenta). As linhas de faceamento param antes dos itens protegidos quando todos os níveis mantêm espaço seguro; o material ali fica sem faceamento. Quando um item protegido bloqueia um ou mais níveis inferiores de faceamento, de modo que a face pararia acima de **Cut Z**, o CamCraft recusa a operação com uma mensagem que a nomeia (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) em vez de parar antes apenas com uma nota. Quando nenhum nível tem espaço seguro para o faceamento, o CamCraft recusa com `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Os itens protegidos permanecem destacados enquanto a operação está selecionada.

**O maior passo lateral.** Um faceamento recusa um passo lateral maior do que a largura que sua ferramenta limpa em uma linha: ficaria uma nervura entre duas linhas. Uma fresa de topo limpa o seu diâmetro. Uma fresa toroidal limpa a sua parte plana, ou seja, o diâmetro menos dois raios de canto: uma fresa toroidal de 10 mm com raio de canto de 1 mm aceita no máximo 8 mm. Uma fresa de facear com pastilhas intercambiáveis limpa o seu diâmetro de corte na ponta (DC) menos dois raios de ponta, e não o diâmetro maior no topo do seu corte: uma fresa de 45 graus com DC 50 e ponta de 0.8 mm aceita no máximo 48.4 mm. Um novo faceamento começa com 3 mm para qualquer ferramenta, portanto defina um passo lateral menor para uma fresa de topo de 2 mm. Um faceamento que precisa de apenas uma linha não lê o passo lateral.

**O que a parte plana não alcança.** Uma fresa toroidal ou uma fresa com ângulo de posição deixa material acima de Cut Z onde sua parte plana não alcança: ao longo de uma parede, ao longo das bordas de uma face mais larga do que a parte plana e que precisa de apenas uma linha, e ao lado de um furo sobre o qual o passe passa direto. A operação então aparece como incompleta, e a sua nota informa o tamanho: a largura de uma faixa, a altura e a largura de uma crista de canto ou a área ao lado dos furos. Uma fresa de topo reto não deixa essa crista.

**Recusas comuns:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (o passo lateral deixa faixas que a ferramenta não alcança; há um máximo para essa ferramenta); "staged facing needs a positive stepdown" (o faceamento em etapas precisa de uma profundidade de corte positiva); "Top Z (first cut level) is below Cut Z" (Top Z, o primeiro nível de corte, está abaixo de Cut Z); "clearance plane not above the first cut level" (o plano de distância de segurança não está acima do primeiro nível de corte); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (não é possível fazer o faceamento até Cut Z sem invadir os itens protegidos 'Do not touch').

<a id="2d-contour"></a>

## Contorno 2D

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vista superior de um perfil deslocado seguido em torno de uma parede.](../../../operation-paths.svg#Contour)

**Para:** uma parede, interna ou externa, seguida em um conjunto de níveis: perfis, saliências e furos. Escolha-o em vez de um bolsão quando somente a parede precisar ser cortada.

**Seleções:** faces ou cadeias de arestas fechadas para a parede; uma cadeia aberta pode ser adicionada como um limite aberto.

**A página Contour.** O Contorno 2D tem uma página de uma coluna, sem abas. Uma faixa de status no topo mostra uma palavra de estado: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** ou **Blocked**. Abaixo dela, seis grupos recolhíveis contêm as configurações: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** e **Accuracy and output**. Um grupo recolhido mostra um resumo de uma linha com seus valores, e um grupo com um problema mostra uma marca de aviso. Cada linha de altura (**Clearance**, **Retract**, **Top**, **Bottom**) mostra abaixo dela o seu resultado como o Z no deslocamento de ponto zero da preparação; onde não é possível afirmar um Z do deslocamento de ponto zero (um sistema de coordenadas da peça (WCS) girado, invertido ou com a peça no fuso), ela mostra o Z global e informa o motivo. **Generate**, **Apply** e **Close** ficam no rodapé da página; **Rename**, **Clear toolpath**, **Discard edits** e **Delete operation** ficam no menu de mais opções da página.

**Finish in this operation** (grupo Passes) corta uma sequência de acabamento após o passe de desbaste. Desativada, a operação não tem registro de acabamento. Ativada, ela começa com um **Finish allowance** (`A`) de 0.25 mm (a camada radial de material que fica por cima de **Stock to leave** `S` e que os passes de acabamento removem), **Finishing passes** (`N`) 1 (1 a 64) e **Spring passes** 0 (0 a 4).

- **Faixas radiais:** a faixa de desbaste corta em `S + A`, cada passe de acabamento `i` (`1..=N`) corta em `S + A * ((N - i) / N)`, de modo que o último passe de acabamento chega a `S`, e cada passe de repasse repete essa trajetória final da parede em `S`. O **Stock to leave** (`S`) final permanece na parede e no fundo. Por exemplo, `S = 0` mm, `A = 0.30` mm, `N = 2` e `1` passe de repasse resultam nos sobre-metais por faixa `0.30, 0.15, 0, 0` mm: a faixa de desbaste deixa `0.30` mm, o passe de acabamento 1 deixa `0.15` mm, o passe de acabamento 2 corta até `0` mm (`S`) e o passe de repasse repete essa trajetória da parede em `0` mm. Com `S = 0.10` mm e os mesmos `A`, `N` e passe de repasse, cada faixa fica `0.10` mm maior (`0.40, 0.25, 0.10, 0.10`) e restam `0.10` mm de sobremetal a deixar; o sobremetal de acabamento `A` é o material entre a faixa de desbaste e `S`, não o sobremetal final.
- **Avanço de acabamento:** quando ativado, **Override finish feed** (grupo Tool) copia o **Feed** atual para **Finish feed** e depois o mantém independente de edições posteriores de **Feed**; ao desmarcá-lo, os passes de acabamento e de repasse voltam a herdar **Feed**. A substituição permanece na operação enquanto a sequência está desativada.
- **Entradas e saídas, retiradas e recusas:** cada faixa reutiliza as configurações de entrada e saída da operação e faz a retirada até o plano de distância de segurança entre as faixas radiais. As restrições existentes da correção de raio da fresa (G41/G42) se aplicam e, se uma faixa posterior não puder ser cortada corretamente, a operação é recusada com indicação do nome dela.
- **Quando usar uma operação separada:** use operações separadas de desbaste e de acabamento quando o acabamento precisar de uma ferramenta ou estratégia de entrada diferente, e use um passe de acabamento separado de **Bolsão 2D** para a limpeza da área do bolsão, em vez de repetir uma trajetória de limpeza de área. Apply envia os valores pela mesma edição do MCP, que pode ser desfeita, e um valor inválido é recusado com indicação do nome.

Em um perfil DXF posicionado, cada cadeia de esboço aberta tem a escolha **Centerline**, **Left** ou **Right** em **Per-chain overrides**. Left e Right colocam o centro da ferramenta a uma distância da cadeia igual a um raio da fresa mais **Stock to leave**. A primeira primitiva da cadeia, na ordem de importação, define a direção dela. As entidades diretas precedem os INSERTs expandidos; os itens do próprio bloco precedem os INSERTs aninhados. O espelhamento é aplicado antes dessa escolha. Primitivas com direções misturadas não têm uma única direção desenhada, portanto verifique os pontos finais informados e a pré-visualização. Left e Right usam essa direção depois de **Reverse**; mudar a configuração climb da operação muda a direção de corte, não o lado físico escolhido. Centerline mantém o percurso existente sobre a cadeia. Uma escolha explícita de Left/Right tem precedência sobre a configuração Side da operação para essa cadeia. As cadeias de esboço fechadas mantêm as escolhas Auto, Inside e Outside.

Selecionar novamente a geometria ou mudar a origem remove as escolhas Left/Right herdadas das cadeias que não estão mais selecionadas; Undo restaura a origem e suas escolhas juntas. Linhas antigas e inativas de Inside/Outside ou Reverse não têm efeito. Uma linha Left/Right informada explicitamente deve citar uma cadeia aberta selecionada; caso contrário, ela é recusada com indicação do nome, inclusive depois de abrir um projeto. Se o perfil selecionado não puder ser lido, o CamCraft mantém as escolhas dele e informa o erro de leitura, em vez de apagá-las sem avisar.

O MCP usa a mesma configuração em `set_operation_geometry`: uma seleção `sketch_chain` pode conter `"side":"left"` ou `"side":"right"`, com `"reverse":true` opcional. Omita `side`, ou informe `null`, para uma linha de centro aberta. Para uma cadeia de esboço aberta, `list_features` retorna `drawn_start` e `drawn_end` em coordenadas globais. Escolha Left/Right olhando de `drawn_start` em direção a `drawn_end` e depois aplique Reverse. Os dois campos são nulos para uma cadeia fechada. Os campos mais antigos `start` e `end` mantêm a ordem canônica para os clientes existentes e para o percurso inalterado de linha de centro sem lado definido; eles não identificam a direção do desenho. Inside/Outside em uma cadeia aberta e Left/Right em uma cadeia fechada são recusados com indicação do nome da cadeia. Essas escolhas por cadeia não mudam os controles de lado do material de **Boundaries** nem se aplicam a 2D Chamfer.

Uma cadeia de esboço com lado definido que toca a si mesma, volta sobre o próprio traçado ou tem um offset dobrado sobre si é recusada com indicação do nome da cadeia. Na profundidade de corte, o percurso principal, o mergulho, as entradas e saídas e as extensões delas devem ficar afastados das paredes fechadas selecionadas e das paredes abertas com lado definido por uma distância igual ao raio da fresa mais **Stock to leave**. A margem de raspagem é o menor valor entre 0.01 mm e a metade desse offset; o contato real continua causando recusa. Uma entrada ou saída que cruza outro trecho dessa parede é recusada mesmo em trabalhos somente com matéria-prima. As trajetórias de cadeias fechadas também são verificadas contra as paredes abertas com lado definido, incluindo a altura do topo de origem delas quando levada para o corte. A recusa cita a parede e a cadeia que está sendo cortada, ou informa que se trata de um grupo quando vários contornos fechados são cortados em um único passe. Linhas de centro abertas sem lado definido não são paredes e mantêm o movimento solicitado, mas seus cortes finais também devem ficar afastados de uma parede com lado definido na mesma operação. Use uma operação de linha de centro separada para um cruzamento intencional. Sem nenhuma cadeia aberta com lado definido, o comportamento existente não muda. As linhas de centro sem lado definido também mantêm as mensagens de recusa existentes. Pontes de fixação e seleções de início/saída na origem também são recusadas para esse percurso. As verificações existentes de correção no comando/de desgaste em cadeias abertas continuam valendo; entradas e saídas, níveis de profundidade, entradas no material e ligações mantêm o comportamento existente. Inspecione a pré-visualização e a trajetória gerada antes de pós-processar.

Essas verificações de parede adicionais usam aproximações por cordas, não a distância exata até a curva. Os arcos CL solicitam uma flecha de corda de 0.001 mm; as amostras de cadeias DXF solicitam 0.0001-0.0005 mm, conforme a tolerância da operação. Cada amostrador limita um arco a 1024 segmentos. Quando esses erros solicitados são atingidos, a distância de segurança real pode ser cerca de 0.0015 mm menor que o resultado amostrado, além da margem de raspagem. Em um arco muito grande, os limites do amostrador podem tornar as cordas menos precisas. A verificação então exige uma distância de segurança maior, de modo que esse limite continua válido. Um arco de entrada vertical (XZ ou YZ) pode ser recusado logo acima do material, dentro de duas vezes o próprio erro de corda. Se as cordas de uma cadeia aberta com lado definido estiverem imprecisas demais para verificar o próprio percurso, a cadeia é recusada com indicação do nome. Divida essa curva em arcos mais curtos. Uma cadeia fechada não é recusada só por isso, apenas quando um corte com lado definido chega perto dela.

Mudar a geometria importada, as camadas ou a ordem de desenho em um desenho de origem torna desatualizada uma operação que tenha uma cadeia Left/Right. Isso inclui cadeias que você não selecionou e mudanças que mantêm todos os IDs de cadeia. Gere a operação novamente.

Com **Do not touch**, a pré-visualização ainda mostra o percurso nominal. Ela lê os itens protegidos para coincidir com a decisão da geração; Generate verifica a trajetória de corte que resta depois que as áreas protegidas a recortam. Em uma preparação com um deslocamento de ponto zero inclinado, a pré-visualização pode mostrar um percurso que Generate recusa.

| Grupo | Configuração | Padrão |
|---|---|---|
| Geometria | Lado | Auto (Inside, Outside); Auto pode resultar em Inside a partir dos anéis selecionados, e informa isso |
| Alturas | Retirada (entre passes) | topo da matéria-prima + 10 |
| Alturas | Profundidade de corte | 5 |
| Alturas | Sobremetal no fundo | 0 |
| Passes | Sobremetal | 0 |
| Passes | Quantidade / largura / altura das pontes de fixação | 0 / 5 / 1 |
| Entrada no contorno / saída do contorno | Entrada/saída | Linear, comprimento 8 (None, Arc, Tangential, Perpendicular) |
| Entrada no contorno / saída do contorno | Entrada | Plunge, raio da hélice 1 |
| Precisão e saída | Tolerância | 0.01 |

Uma ponte de fixação não deve ser mais alta que o corte. Com as pontes de fixação ativadas, uma altura de ponte maior que a profundidade de corte (Z superior menos Z inferior) é recusada com indicação do nome, por exemplo "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (a altura da ponte é maior que a profundidade de corte), de modo que o salto sobre uma ponte nunca pode subir além do plano de distância de segurança.

**Posições das pontes de fixação.** Por padrão, as pontes de fixação são distribuídas uniformemente ao redor de cada anel fechado. Para colocar cada ponte onde o trabalho exige, informe a posição dela como um ponto X/Y do modelo: no MCP, `edit_operation` com `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (a contagem deve ser igual ao número de posições); o arquivo de projeto as guarda em `picks.tabs`, e esse arquivo é salvo como versão 104, para que um CamCraft mais antigo o recuse em vez de espaçar as pontes uniformemente. Por enquanto, a página Contour mostra apenas a contagem de pontes. Cada posição pertence ao anel fechado mais próximo dela - selecione sobre a parede ou ao lado dela, a no máximo um diâmetro e meio da ferramenta mais o sobremetal a deixar da trajetória da fresa - e uma ponte é centrada ali. Todo anel que a contagem de pontes dotaria de pontes - cada anel cortado abaixo do topo das pontes e, em um contorno do modelo inteiro, os anéis de cada faixa de profundidade - precisa de pelo menos uma posição: um anel sem posição poderia soltar sua peça com o corte, por isso o contorno é recusado, e a localização da recusa marca esse anel. Somente um anel onde nenhuma ponte cabe permanece inteiro abaixo do topo das pontes, como acontece com a contagem de pontes. A recusa identifica uma ponte pelo número dela na lista. A ponte segue a mesma regra de uma ponte definida pela contagem: a largura dela mais o diâmetro da ferramenta fica sem cortar abaixo do topo da ponte, com um trecho mais largo onde um canto ou uma entrada ou saída exigir isso para manter a largura, e a ponte nunca é deslocada. Uma posição que não possa cumprir a regra é recusada com indicação do nome e nada é cortado: fora de todos os anéis, duas pontes que se sobrepõem ou se unem em uma só, uma ponte mais longa que o seu anel, um anel não cortado abaixo do topo das pontes, uma ponte invadida por outro corte. Por enquanto, um ponto inicial junto com posições informadas, um contorno inclinado (3+2), uma origem de esboço DXF, trechos abertos e itens **Do not touch** recusam posições informadas; a seleção delas na janela de visualização e uma lista na página Contour virão na próxima etapa.

**Side Auto em um anel selecionado** analisa a peça no nível do próprio anel. Ele examina logo abaixo do topo e logo acima da base do intervalo de altura das seleções e verifica qual lado tem material. Por isso, o corte da borda de um furo cego é feito por dentro, mesmo que o fundo do furo preencha o contorno da peça visto de cima. Se os dois níveis divergirem, ou se houver material dos dois lados, o Auto recusa e a mensagem identifica o problema: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Nesse caso, defina Side você mesmo. Se nenhum nível mostrar material em nenhum dos lados (uma peça de chapa), o contorno da peça decide.

Um anel selecionado cujo lado escolhido fica dentro da peça em todos os níveis também é recusado, em vez de fazer apenas um corte em vazio no plano superior. Por exemplo, Outside na parede de um furo: a mensagem identifica o anel, o topo da peça e a solução: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Um contorno do modelo inteiro (Contour) permanece inalterado. Quando um contorno do modelo inteiro deixa matéria-prima de pé entre as varreduras de dois contornos, uma nota informa o local e a altura ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). A trajetória da ferramenta é a mesma; remova essa matéria-prima com um bolsão ou verifique se a parede pode permanecer de pé.

Um trecho aberto selecionado em uma peça tem o corte feito no seu lado livre, deslocado pelo raio da ferramenta mais o sobremetal a deixar. Já para um trecho selecionado na matéria-prima, **Side** escolhe o lado do deslocamento: Inside vai em direção à matéria-prima e Outside se afasta dela. Auto se afasta da peça; ele precisa de uma peça cujo lado esteja claro em todos os níveis. Um lado ambíguo é recusado. Inspecione a trajetória gerada antes de pós-processar. O CamCraft recusa um trecho aberto cujo lado livre muda ou cujo deslocamento corta a peça que deve ser mantida. Um trecho de origem na peça sem material da peça ao lado continua percorrendo a linha de centro, e as notas da trajetória informam isso.

Em **Passes**, ative **Arc turns at corners** para arredondar os cantos que viram para o lado livre. Os cantos que viram para a peça permanecem vivos, e as notas da trajetória os identificam. **Arc radius = tool radius** é a configuração automática. Desmarque-a para informar um **Arc radius**.

Uma entrada **Ramp** interna desce ao longo da aproximação e do anel no ângulo de entrada. Um ângulo de entrada não definido significa 3 degrees, independentemente do ângulo de ligação. Se houver pouco espaço para essa rampa, a trajetória informa a substituição feita e usa o avanço de mergulho. Leia as notas de entrada geradas.

Em um contorno externo, **Ramp** também desce ao longo da aproximação e do anel até cada nível. **Helix** usa a mesma rampa, não uma órbita em hélice; uma nota da trajetória explica a substituição uma vez. O padrão **Plunge** não muda. Quando há pontes de fixação no nível, ou quando a aproximação e o anel são curtos demais para o ângulo de rampa, a trajetória usa em vez disso um mergulho rasante na aproximação e informa o motivo. Inspecione essas notas e a descida gerada. Isso não garante uma rampa entre todos os anéis na mesma profundidade.

Uma entrada **Arc** em um contorno externo desce ao lado da parede, em um arco que termina na direção do primeiro corte. O avanço rápido para na **Plunge height** acima do topo da matéria-prima (2 mm por padrão), como nas outras entradas. Em seguida, a ferramenta desce até o início do arco com o avanço de mergulho. O arco completo é percorrido com o avanço de corte, inclusive o primeiro trecho íngreme. Para tornar o arco mais lento, defina **Entry feeds > Ramp / helix / arc feed**.

Uma rampa sobre uma aproximação curva ou em arco permanece no espaço livre da aproximação quando a descida cabe ali, e segue pelo anel somente quando a aproximação está vazia ou é curta demais. Os trechos em arco da rampa são gravados como arcos helicoidais na tolerância da operação, e não como muitas cordas retas curtas; o ângulo de rampa é respeitado em ambos. Isso substitui a rampa anterior, que continuava até a parede.

Com correção no comando ou correção de desgaste (**In control (G41/G42)** ou **Wear (G41/G42)** em **Accuracy and output > Cutter compensation > Compensation**), as entradas Ramp e Helix (**Entry > Type**) ou as transições de nível (**Linking > Level to level**) são recusadas, com uma mensagem que as identifica pelo nome (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Como a rampa desce ao longo da aproximação e do anel antes de G41/G42 ser ativado, o registro de raio da fresa ou de desgaste do comando não se aplica a essa descida, e ela poderia cortar a parede acabada. Use uma entrada e uma transição **Plunge** ou **Arc**, ou mude para a correção **In computer**; não remova a verificação da correção para obter uma trajetória.

**Correção no comando e de desgaste em um contorno aberto.** **In control** e **Wear** também funcionam em um contorno aberto cujo lado do material é conhecido: uma cadeia de esboço definida como Left ou Right, um limite aberto com contenção Inside ou Outside e um trecho de aresta aberto selecionado em uma peça com material ao lado. Uma linha de centro aberta não tem parede em relação à qual deslocar e continua sendo recusada, com uma mensagem que a identifica: uma cadeia de esboço não definida, um limite aberto sobre sua linha de centro (contenção On) ou um trecho sem material da peça ao lado. Escolha **In computer** para esses casos. G41/G42 é ativado na aproximação e G40 cancela na saída, portanto as aproximações e saídas precisam de espaço: uma aproximação ou saída Perpendicular ou Linear com comprimento de pelo menos o raio da ferramenta ou, com uma aproximação ou saída Arc ou Tangential, uma extensão **Before lead-in** e uma **After lead-out** (**Lead in / Lead out > Extensions**) de pelo menos o raio da ferramenta cada. Uma aproximação ou saída Linear se estende além das extremidades abertas, no espaço livre, de modo que uma ranhura aberta estreita ainda pode ter entrada e saída em faixas paralelas. Pontes de fixação, concordâncias de canto, **Overlap past the start**, ligações sem recuo (keep-down), entradas Ramp e Helix e preparações inclinadas (3+2) continuam recusadas com correção no comando ou de desgaste, assim como uma apara por **Do not touch** e um canto interno ou arco apertado demais para a fresa no modo de comando.

<div class="guide-pair">

![Trajetória da ferramenta de contorno 2D sem aproximação, mergulhando diretamente no canto da peça](../../../images/guide/op-2d-lead-before.png) *Antes: com Lead definido como None, a ferramenta mergulha diretamente no contorno.*

![Trajetória da ferramenta de contorno 2D com aproximação em arco de seis milímetros, curvando tangencialmente até a parede](../../../images/guide/op-2d-lead-after.png) *Depois: a aproximação em arco entra tangencialmente a partir da área livre de matéria-prima.*

</div>

**Recusas comuns:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (o furo é mais estreito que a ferramenta); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (não é possível fazer o corte no vão); "a Contour's open boundary must be an open chain" (o limite aberto de um contorno deve ser uma cadeia aberta); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>" (a correção não acompanha essa entrada ou transição).

A operação de contorno 2D Contour aceita faces e arestas **Do not touch** (grupo Geometry, **Boundaries**). A ferramenta inteira fica afastada delas nos cortes, nas aproximações e saídas, nas ligações e nos mergulhos. Um corte que não consegue ficar afastado é recusado, com uma mensagem que o identifica pelo nome.

**Sequência de acabamento.** Com **Finish in this operation** ativado (grupo Passes), o contorno (Contour) faz uma sequência de acabamento em anéis fechados selecionados, em trechos abertos selecionados e em origens de modelo inteiro e de matéria-prima. A faixa de desbaste faz o corte no sobremetal a deixar mais o **Finish allowance**. Em seguida, os passes de acabamento avançam em partes iguais até o sobremetal a deixar, e cada passe de repasse faz o corte no sobremetal a deixar. O fundo permanece no sobremetal a deixar em todas as faixas. A faixa de desbaste usa **Feed** no corte; as faixas de acabamento e de repasse usam **Finish feed**, ou Feed quando não há valor substituto definido, e os avanços de aproximação e saída seguem o avanço da respectiva faixa. Cada faixa é planejada de novo, com suas próprias aproximações e saídas e seus níveis de profundidade, e a ferramenta sobe até o plano de distância de segurança entre as faixas. Uma faixa radial é cortada por completo, com todos os seus anéis, trechos e níveis de profundidade, antes de começar a faixa seguinte. Uma faixa que não pode ser cortada faz a operação ser recusada, com uma mensagem que informa a faixa e sua distância da parede, por exemplo `rough band 1 of 2 at 6.0000 mm from the wall`.

Uma única lista de seleção pode conter anéis fechados junto com trechos abertos. Cada faixa radial faz então o corte primeiro dos seus anéis e depois dos seus trechos, e a ferramenta sobe até o plano de distância de segurança entre os dois. Pontes de fixação, itens **Do not touch**, correção no comando ou de desgaste, uma inclinação 3+2 e uma origem de esboço DXF são recusados com a sequência, com uma mensagem que os identifica pelo nome, e não são cortados como um único passe.

**Ponto inicial em um trecho aberto.** Um ponto inicial que você seleciona em um trecho aberto da peça ou da matéria-prima é considerado na extremidade do trecho onde o corte começa. O ponto é um ponto do trecho, não da trajetória da ferramenta. Uma seleção na outra extremidade, ao longo do trecho ou em um início que poderia pertencer a duas extremidades é recusada, com uma mensagem que a identifica, e a recusa informa qual extremidade selecionar.

**Peças ilegíveis são recusadas.** Um Contorno não informa mais um corte, nem "the part is solid below it" (a peça é sólida abaixo), quando uma seção transversal da peça em uma profundidade não pode ser lida. As trajetórias de modelo inteiro, de peça, de desvio e selecionadas recusam e informam expressamente que a seção não pode ser lida (por exemplo, uma casca aberta ou não manifold). Um contorno externo que fica vazio após a normalização não é mais considerado livre. Repare ou reimporte o modelo e gere novamente.

**Ferramentas sem corte no centro.** Uma ferramenta que não corta no centro só mergulha em uma entrada do contorno, ou de um nível para outro, onde todo o seu disco está livre da matéria-prima declarada da preparação. O CamCraft comprova isso em relação a uma cobertura conservadora da matéria-prima, ampliada pelo erro da malha da matéria-prima (uma barra redonda inclui o arredondado real entre as cordas da malha). Sem matéria-prima declarada, ou onde o disco se sobrepõe à cobertura, o mergulho é recusado, e a mensagem o cita expressamente; o mesmo vale para uma matéria-prima cuja fidelidade de malha é desconhecida.

**Altura de início do avanço.** O grupo **Feed start** na aba Lead in / Lead out (entrada e saída do contorno), que define onde um mergulho passa de avanço rápido para avanço, é lido apenas pelo Contorno 2D e pelo Bolsão 2D. Qualquer outro tipo de operação recusa uma altura informada, e a mensagem a cita expressamente (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** continua aceito em todos os tipos. Um projeto salvo por uma versão anterior com uma altura informada em outro tipo é aberto com a altura lida como Auto e com uma nota de carregamento que cita a operação.

## Bolsão 2D

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vista superior de passes limpando o interior de um bolsão.](../../../operation-paths.svg#Pocket)

**Para:** limpar o interior de uma área fechada até um fundo, deixando as ilhas em pé. **Detect pockets / slots** na página Model encontra bolsões e cria um por linha.

**Seleções:** uma face de fundo ou uma cadeia fechada de arestas; uma cadeia aberta é recusada como limite de inclusão ou de exclusão.

Em um perfil DXF, selecione cadeias fechadas ou uma camada do perfil. Uma cadeia dentro de outra cadeia selecionada do mesmo perfil é uma ilha. Cadeias de perfis diferentes nunca formam ilhas umas nas outras. Um laço selecionado de um perfil que envolve uma ilha de outro perfil também limpa essa ilha. Cadeias abertas e cadeias parcialmente sobrepostas são recusadas quando você as seleciona, e a mensagem as cita expressamente. Um bolsão em cadeias DXF não aceita inclinação. Remova a inclinação. Defina as alturas a partir da matéria-prima, porque um perfil DXF não tem alturas de modelo. O 2D Adaptive e o 2D Offset aceitam as mesmas seleções.

| Aba | Configuração | Padrão |
|---|---|---|
| Passes | Estratégia | Auto (Zigzag, Waterline, Offset rings); Auto usa Waterline para um contorno externo redondo e Zigzag nos demais casos |
| Passes | Passo lateral | 3 |
| Passes | Sobremetal | 0 |
| Passes | Carga ideal (% de D) | cerca de 14.6 (usado por Offset rings) |
| Passes | O passe começa em | Auto (Inside, Outside); usado por Waterline e Offset rings |
| Alturas | Profundidade de corte | 5 |
| Alturas | Sobremetal no fundo | 0 |
| Entrada no contorno / saída do contorno | Entrada | Hélice, raio 1 (Mergulho, Rampa, Arco) |

**Um passo pequeno demais para o programa.** O espaçamento entre passes (o passo lateral, ou o passo que **Optimal load** fornece) deve ser de pelo menos 0.001 mm, o menor passo que uma coordenada pós-processada consegue mostrar. Um passo menor geraria movimentos que se arredondam para a mesma palavra; por isso, ele é recusado, com uma mensagem que o cita expressamente, antes que qualquer geometria seja criada ("stepover ... mm is below the 0.001 mm posting lattice", ou "optimal-load step ...").

**Rampa sem ângulo de rampa.** Uma entrada **Ramp** sem ângulo de rampa definido desce a 3 graus ao longo do primeiro corte, nunca mais inclinada. Onde essa rampa não cabe, uma hélice a substitui, e a nota da trajetória informa isso. Onde também não cabe nenhuma hélice, a operação é recusada, e a mensagem informa o motivo ("entry refused: no ramp at the default ramp angle and no helix fits"); tente um raio de hélice menor ou outra entrada. A entrada nunca mergulha em matéria-prima maciça no lugar da rampa.

![Operação de bolsão 2D selecionada, com o painel de parâmetros Passes e a trajetória da ferramenta do bolsão em vários níveis na área de visualização](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Trajetória da ferramenta de um bolsão 2D em zigue-zague, com passo lateral largo de quatro vírgula cinco milímetros deixando um espaçamento grosso entre passes](../../../images/guide/op-2d-stepover-before.png) *Antes: um passo lateral maior (4.5 mm) afasta mais os passes.*

![Trajetória da ferramenta de um bolsão 2D em zigue-zague, com passo lateral fino de um vírgula oito milímetro preenchendo o fundo com passes densos](../../../images/guide/op-2d-stepover-after.png) *Depois: um passo lateral menor (1.8 mm) concentra os passes bem próximos em todo o fundo.*

</div>

<div class="guide-pair">

![Trajetória da ferramenta de um bolsão 2D waterline, usando entrada por mergulho vertical direto até o fundo do bolsão](../../../images/guide/op-2d-entry-before.png) *Antes: a entrada por mergulho desce direto ao longo de Z.*

![Trajetória da ferramenta de um bolsão 2D waterline, usando entrada helicoidal em espiral que desce gradualmente a cada profundidade do bolsão](../../../images/guide/op-2d-entry-after.png) *Depois: a entrada em hélice desce em espiral ao longo do raio programado.*

</div>

**Pass starts at** (aba Passes) define onde começa cada nível de anéis. É a mesma opção do 2D Offset:

- **Auto** corta os anéis do meio da área para fora. Quando a área tem uma ilha e sua borda externa fica fora da matéria-prima em toda a volta, Auto começa na borda externa, como **Outside** faz. Assim, um corte passante não solta a faixa de matéria-prima entre a ilha e a borda da matéria-prima.
- **Outside** começa na borda externa da área e avança para dentro. Com uma contenção Outside, a borda externa é a borda da matéria-prima.
- **Inside** começa na parede da ilha ou da peça e avança para fora.

Somente as estratégias de anéis (Waterline, Offset rings) têm uma ordem de anéis. Em passes em anel ao redor de uma peça, uma ligação entre anéis que não pode permanecer na profundidade sobe até o plano **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** sobe até a altura da distância de segurança, e **Retract plane** ou **Keep down** sobe até o plano de retirada, com o plano citado na nota agrupada de subidas. Selecionar **Helix**, **Ramp** ou **Plunge** com **Inside** ou **Outside** em Waterline ou Offset rings mantém essa entrada e emite um único aviso consultivo (`entry_not_recommended`) que recomenda **Arc**. As linhas Zigzag e a usinagem de restos mantêm a própria ordem e as ligações anteriores. Quando você define Inside ou Outside nelas, as notas da trajetória informam que a opção não é usada.

**Do not touch** também se aplica ao Bolsão 2D, inclusive à usinagem de restos. Em **Geometry > Boundary > Boundaries**, escolha **Pick protected** e selecione faces do modelo ou cadeias de arestas. Escolha **Done**, defina **Clearance** e depois escolha **Apply**. A zona protegida resguarda os canais, a haste e o porta-ferramenta nos cortes, nas entradas, nas ligações mantidas em profundidade, nas ligações em avanço rápido e na subida final até a distância de segurança. A distância de segurança acrescenta um afastamento a **Stock to leave**. Um corte sem espaço seguro é recusado, e a mensagem o cita expressamente; inspecione a matéria-prima restante em torno dos itens protegidos. A ferramenta MCP `set_operation_do_not_touch` define a mesma proteção.

Um alívio de canto planejado que nenhum passe consegue alcançar não é um corte concluído. As notas da operação identificam o canto do limite: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Cada canto não usinado é citado uma única vez, mesmo em vários níveis. O material permanece nesse canto. Inspecione a trajetória e altere a ferramenta, o limite ou a opção de alívio conforme necessário; gere novamente e verifique antes de pós-processar.

**Entry positions (pre-drilled)** (aba Lead in / Lead out, de entrada e saída do contorno): o texto exibido ao passar o mouse sobre a chave informa que a ferramenta mergulha direto por um furo pré-furado, feito por uma operação de furação anterior nesta preparação, quando o furo dá passagem livre à ferramenta até aquele nível; os demais níveis mantêm o método Entry acima dela.

**Aviso de ajuste da ferramenta durante a edição:** quando a ferramenta de um Bolsão 2D não tem nenhuma posição dentro da região exata que Generate vai cortar (depois de subtrair o raio da ferramenta e **Stock to leave**), o CamCraft avisa durante a edição, em vez de esperar uma recusa na geração. A mesma orientação aparece na aba **Geometry** da operação no aplicativo e como um campo `warning` de nível superior nas respostas MCP de `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). A edição ainda é concluída e pode ser desfeita. Nenhum aviso é emitido quando a ferramenta cabe (por exemplo, com a contenção **Outside**, que começa o corte no espaço livre, fora do material), quando a usinagem de restos está ativada ou quando a região do gerador não pode ser criada durante a edição (como em um referencial 3+2 inclinado, um sistema de coordenadas da peça rotacionado ou um contorno de esboço), de modo que um bolsão válido nunca recebe aviso com base em uma estimativa grosseira.

**Recusas comuns:** "pocket is narrower than the tool" (o bolsão é mais estreito que a ferramenta) (para uma faixa em torno de uma peça com origem na matéria-prima, a recusa informa a faixa de matéria-prima, o diâmetro da ferramenta, o sobremetal por parede e, em uma faixa retangular, a largura lateral mínima, e sugere uma ferramenta menor, uma margem de matéria-prima mais larga ou um Contorno 2D); "stepover leaves bands the tool cannot reach" (o passo lateral deixa faixas que a ferramenta não alcança); uma seleção que "projects to a line from above and bounds no area" (vista de cima, se projeta como uma linha e não delimita nenhuma área).

O Bolsão, o 2D Adaptive e o 2D Offset também podem usar duas arestas abertas da peça como as paredes de uma faixa. O contorno externo da matéria-prima fecha as extremidades dela. As duas paredes devem ser niveladas na mesma altura e correr uma ao lado da outra sem se cruzar. **Extend past** prolonga as extremidades abertas da faixa ao longo das paredes, sem alargá-la. Com extensão zero, o centro da ferramenta para a um raio de distância para dentro da borda da matéria-prima; uma extensão de pelo menos um raio ultrapassa essa borda por completo. Seleções abertas e fechadas misturadas, faixas ambíguas e a contenção da ferramenta On ou Outside são recusadas.

Uma ranhura cega em forma de U pode usar sua face de fundo ou todas as três arestas da borda. As duas paredes laterais e a extremidade fechada definem a ranhura; o contorno externo da matéria-prima fecha sua boca aberta. **Extend past** abre essa boca para além da borda da matéria-prima. Uma parede ausente, alturas de parede desiguais ou uma boca ambígua são recusadas.

**Arc turns at corners and links** arredonda os cantos das operações da família de bolsão. O **Arc radius**, opcional, assume o raio da ferramenta quando não é informado. Um raio informado deve ser de no mínimo 0.01 mm e não pode ser maior que o raio da ferramenta. As notas da trajetória informam o material deixado nos cantos pelo arredondamento. O método trocoidal do Adaptive recusa essa opção porque seus laços já fornecem o movimento em arco.

**Rest machining** em **Passes** permite que uma ferramenta menor corte o que o desbaste anterior deixou. Ative-o, escolha **Rest stock from > Previous operations** e depois **Apply**. O CamCraft lê o material deixado pelas operações anteriores desta preparação em cada profundidade de corte; ele oculta as dimensões informadas da ferramenta anterior. **Rest allowance** amplia a área de material remanescente para sobrepor o corte anterior. Por exemplo, faça o desbaste de um bolsão com uma fresa de 12 mm e coloque depois dele um Pocket de 6 mm para limpar os cantos restantes. Gere o programa em ordem. Se as operações anteriores não removeram nada nessas profundidades, o bolsão inteiro é cortado; se não sobrar nada, a geração informa "no rest material".

A usinagem de material remanescente aceita Waterline, Offset rings e Zigzag; Auto usa Waterline. A antiga estratégia Pocket Adaptive é recusada. Trajetórias anteriores ausentes ou desatualizadas são recusadas com uma mensagem que as identifica pelo nome: "generate the program in order" ou "regenerate the program in order". Uma operação anterior suprimida com um corte registrado também causa recusa; reative-a ou escolha **Entered tool**, que confia nas dimensões que você digita, em vez de ler os cortes anteriores. O material remanescente de operações anteriores é recusado em um bolsão inclinado; remova a inclinação ou use Entered tool. A entrada pré-furada e o material remanescente não podem ser combinados; desative um dos dois.

**Um furo que atravessa o fundo não é uma ilha.** Quando um furo se abre através do fundo selecionado de um bolsão, o corte passa por cima dele, e ele não é deixado em pé como ilha: um furo rebaixado sobre um furo passante é usinado como bolsão com uma ferramenta que caiba no rebaixamento, e uma ranhura com furos através do fundo não fica com nervuras atravessadas. **Detect pockets / slots** (e a ferramenta MCP `detect_pockets`) contam como ilhas somente os anéis internos com material acima do fundo e listam os outros como `holes`.

**Um bolsão aberto é cortado além da sua borda aberta.** Um 2D Pocket em um fundo selecionado ultrapassa cada borda aberta, onde não há material da peça além dela: o centro da ferramenta passa da borda em meio raio da ferramenta, de modo que a fresa a ultrapassa em um raio e meio e não deixa película ao longo da borda nem material nos cantos onde uma parede a encontra. **Stock to leave** se aplica somente às paredes, não à borda aberta. Um bolsão fechado não muda, assim como uma área que você mesmo desenhou com **Boundaries**. Um entalhe aberto um pouco mais largo que a ferramenta é cortado; um entalhe mais estreito que a ferramenta é recusado com uma mensagem que o identifica pelo nome (o mesmo ocorre com um fundo aberto selecionado com um canto interno vivo de menos de cerca de 84 graus). O 3D Pocket aplica a mesma regra nas faces selecionadas.

<a id="pre-drilled-entry"></a>

### Entrada pré-furada

Com **Entry positions (pre-drilled)** ativado, o 2D Pocket, o 2D Adaptive, o 3D Pocket e o Slot mergulham em linha reta por um furo feito por uma operação Drill anterior a eles na mesma preparação. Qualquer outro tipo recusa a opção com uma mensagem que o identifica pelo nome. O furo só é usado quando é comprovado:

- o furo feito pela broca tem pelo menos o diâmetro da ferramenta mais 0.1 mm de cada lado;
- o material deixado pelo programa até esse ponto está aberto sob o disco da ferramenta, até o nível em que se faz a entrada;
- o cone da ponta da broca só conta onde é mais largo que o disco.

Um furo não comprovado nunca é considerado espaço vazio. Quando nenhum furo é comprovado (nenhum Drill anterior, uma broca estreita demais, um furo que termina acima do nível, uma ferramenta sem corte no centro, uma pose 3+2), o método Entry que você escolheu é mantido, e uma nota na trajetória explica o motivo.

- **2D Pocket:** é usado o furo comprovado a partir do qual o corte consegue sair; cada nível mergulha por ele.
- **Slot:** o percurso é dividido no seu ponto mais próximo do furo: a cauda é cortada para a frente e depois a cabeça é cortada no sentido inverso, após uma nova entrada pelo furo. Uma ranhura de fundo arredondado (um **Floor radius** acima de 0) ainda não lê os furos e informa isso, identificando o caso pelo nome.
- **2D Adaptive:** o planejamento Spiral cresce a partir do furo, com o disco da ferramenta como seu furo interno, e cada nível mergulha por ele sem hélice e sem rampa. Isso exige um furo comprovadamente aberto até o último nível de corte, um centro pelo menos 0.05 mm dentro da área do centro da fresa, uma ferramenta com corte no centro e **Pass starts at** Auto. A usinagem de material remanescente, o método trocoidal e os itens **Do not touch** ainda não leem furos, e cada um informa isso em uma nota.
- **3D Pocket:** na sequência simples de níveis, cada nível mergulha por um furo que está aberto até o plano do nível, cujo centro fica dentro da área do centro da fresa desse nível e a partir do qual uma corda dentro dessa área chega ao planejamento sem cruzar um passe planejado. **Pass starts at** Inside ou Outside, assim como os níveis atendidos por um planejamento HSM, mantêm sua própria entrada.

**Um ponto de entrada digitado (2D Pocket).** Um furo que nenhum Drill fez pode ser informado manualmente, por meio do comando MCP `edit_operation` com `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` e `hole_exists`). O ponto só é aceito com a escolha explícita `hole_exists: true`, que declara que o furo realmente existe, e somente em um 2D Pocket com a entrada pré-furada ativada. Sem essa escolha, em outro tipo de operação ou com um número que não possa ser usado, ele é recusado com uma mensagem que o identifica pelo nome. Na geração, o ponto é recusado, com uma mensagem que mostra os números, quando o diâmetro é menor que o diâmetro da ferramenta mais 0.1 mm de cada lado, quando seu centro fica fora da região que o bolsão corta, quando `bottom_z` está acima do corte mais profundo, quando o bolsão está em pose 3+2 ou quando sua coluna de mergulho entra em uma zona proibida **Do not touch**. Um ponto aprovado se junta aos furos dos Drills anteriores; a trajetória tem uma nota que identifica o ponto pelo nome e informa que ele depende da sua escolha, porque nenhuma operação o comprova. Editar o ponto torna a trajetória desatualizada.

## 2D Adaptive

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vista superior de passes em laço em um bolsão com pequeno engajamento radial.](../../../operation-paths.svg#Adaptive2D)

**Para:** desbaste de um bolsão com carga lateral constante na ferramenta, para que ela possa trabalhar mais fundo e mais rápido do que uma largura de corte fixa permite. Escolha-o em vez de Pocket para materiais duros ou desbaste profundo; é o mecanismo do Pocket com o espaçamento definido pela carga.

**Seleções:** como em Pocket. Em um perfil DXF, aplicam-se as seleções e recusas do 2D Pocket.

| Aba | Configuração | Padrão |
|---|---|---|
| Passes | Carga ideal (% de D) | cerca de 14.6 |
| Passes | Sobremetal | 0 |
| Alturas | Profundidade de corte | 5 |
| Entrada no contorno / saída do contorno | Entrada | Hélice, raio 1 |

Adaptive e Offset rings espaçam seus passes por **Optimal load** x o diâmetro da ferramenta, e não por uma largura de corte. Uma chamada MCP ou de script que informe um `stepover` para o 2D Adaptive, ou para um 2D ou 3D Pocket com Adaptive ou Offset rings, é recusada com uma mensagem que identifica o item pelo nome: defina `optimal_load` (largura de corte / diâmetro da ferramenta, no máximo 0.5) e omita `stepover`. Uma largura de corte armazenada por uma chamada anterior não é recusada.

Uma entrada em hélice é mantida com inclinação suave o bastante para que a primeira volta depois dela fique dentro do limite de carga do planejador. Um passo mais íngreme é mantido nesse limite, e a trajetória informa isso ("adaptive: helix pitch held at ... mm"). Quando o limite exige mais voltas do que uma hélice pode gerar no pós-processamento, o bolsão é recusado com uma mensagem que o identifica pelo nome; use uma entrada em rampa ou por mergulho, ou um nível mais profundo.

Os passes de limpeza trocoidais do 2D Adaptive e do 3D Adaptive são verificados em relação ao limite de engajamento. Se um passe de limpeza tiver mais engajamento que o limite, o passe se reduz sozinho e a trajetória mostra um aviso informativo identificado pelo nome.

Com **Entry positions (pre-drilled)** ativado, o planejamento Spiral pode começar em um furo comprovado, feito por uma operação Drill anterior na preparação; consulte [Entrada pré-furada](#pre-drilled-entry).

**Method** escolhe Spiral ou Trochoidal. O método trocoidal segue as faixas mediais do bolsão, incluindo ramificações paralelas em torno de ilhas, e depois limpa os cantos. Com **Method = Trochoidal**, aparecem estes controles adicionais:

| Aba | Configuração | Padrão |
|---|---|---|
| Passes | Engajamento máximo | 90 degrees; o passo para a frente diminui para manter esse limite |
| Passes | Largura do laço | Todo o espaço disponível; opcionalmente, limite a faixa varrida pelos centros dos laços |
| Passes | Retorno | Auto: um microlevantamento de 0.3 mm se a distância de segurança permitir; caso contrário, retirada (Retract) |
| Passes | Altura do microlevantamento | 0.3 mm quando Microlift está selecionado |
| Avanços | Avanço de retorno | Avanço de corte; opcionalmente, informe outro avanço |

O engajamento máximo deve ser maior que 0 e no máximo 180 graus. Uma largura de laço informada deve ser positiva; o canal disponível limita sua largura real. Um microlevantamento acima da distância de segurança é recusado. Escolha a retirada (Retract) quando o retorno precisar subir mais. Esses controles não se aplicam ao Spiral.

**Pass starts at** (aba Passes) define onde cada nível começa. É a mesma opção do 2D Offset:

- **Auto** é o planejamento que o 2D Adaptive sempre cortou.
- **Outside** começa na borda externa da área e avança para dentro. Onde a área ultrapassa a borda da matéria-prima e há espaço para uma entrada no ar, o plano adaptativo corta a faixa a partir do ar, para dentro, e termina na parede da peça. Onde isso não ocorre (por exemplo, uma contenção Outside que para onde a ferramenta toca a matéria-prima, ou um bolsão fechado), Offset rings cortam a área a partir da borda externa para dentro, e as notas da operação informam isso.
- **Inside** começa no meio de um bolsão sem ilhas e cresce para fora até a parede dele (o plano adaptativo). Uma área com ilhas ou com uma peça dentro é cortada com Offset rings a partir da parede da ilha ou da peça para fora, e as notas informam isso.

O método trocoidal não tem ordem de anéis: ele recusa Inside e Outside.

**Do not touch** (aba Geometry, **Boundaries**): como em 2D Offset, com os dois métodos. 2D Adaptive planeja uma única área para todos os níveis, por isso sua zona de exclusão cobre cada nível desde o fundo até a altura da distância de segurança. Ao lado de um item protegido que é mais baixo que o topo do corte, ele deixa mais material que 2D Offset, que aplica a exclusão nível a nível.

**Recusas comuns:** como em Pocket. Com **Method = Trochoidal**, um **Pass starts at** diferente de Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vista superior de passes de offset concêntricos dentro de um bolsão.](../../../operation-paths.svg#Offset2D)

**Para:** desbaste de um bolsão em anéis concêntricos, do limite para dentro, com um passo lateral fixo. Escolha esta operação em vez de Adaptive quando quiser um padrão de offset uniforme em vez de uma carga constante.

**Seleções:** como em Pocket. **Configurações:** passo lateral 3, profundidade de corte 5, sobremetal 0, entrada em hélice com raio 1.

Em um perfil DXF, 2D Offset aceita as mesmas seleções que 2D Pocket.

**Problema conhecido na versão 0.26.0:** **Inside** e **Outside** em 2D Offset podem produzir cortes lineares em rampa e subidas da ferramenta em vez dos anéis em nível pretendidos. Inspecione essas trajetórias antes de pós-processar; use **Auto** se isso afetar o trabalho. Esta nota de versão vale até que seja lançada uma compilação com as correções.

**Pass starts at** (aba Passes) define onde cada nível começa:

- **Auto** corta os anéis de um bolsão fechado do meio da área para fora. Esta é a ordem que 2D Offset sempre usou nos cortes. Em torno de uma peça, **Auto** seleciona Inside ou Outside (veja abaixo).
- **Outside** começa na borda externa da área e avança para dentro. Cada anel fica um passo lateral para dentro do anel anterior. A parede da peça vem por último. Com uma contenção Outside, a borda externa é a borda da matéria-prima: cada nível começa fora da matéria-prima e termina na parede da peça. Use essa opção para evitar ranhuras de largura total na matéria-prima.
- **Inside** começa na parede da peça ou da ilha e avança para fora. Cada anel acompanha as paredes, e a borda externa vem por último.
- Onde os anéis de offset de dois lóbulos se unem, os anéis já não fazem um passe de corte com largura total na união.
- Alguns cortes ainda usam a largura total da ferramenta. A trajetória da ferramenta mostra então um aviso **Pass start** que identifica o caso:
  - **Outside** em um bolsão fechado: o primeiro anel percorre a parede do bolsão.
  - **Inside** em uma contenção Outside: o primeiro anel percorre a parede da peça.
  - **Inside** em torno de uma ilha: o primeiro anel percorre a parede da ilha.
  - Um local mais estreito que a ferramenta mais um passo lateral, ou matéria-prima que a borda inicial não alcança.
- O material dentro de um furo (o furo interno de uma saliência oca, a matéria-prima dentro de uma peça em forma de anel) começa a partir da sua própria borda. Com **Inside**, não há um furo de onde começar, por isso ele é cortado do meio para fora, como **Auto** o corta, e uma nota informa isso.
- Se os anéis a partir do lado inicial fossem deixar material sem remover, essa área é cortada na ordem **Auto**, e um aviso **Pass start** informa quanta área os anéis teriam deixado.

Onde a área contorna uma peça (uma contenção Outside), Auto, Inside e Outside cortam os mesmos anéis. Os anéis são offsets da peça, recortados na área que o centro da ferramenta pode alcançar. Onde os anéis de dois lados da peça se unem, anéis de preenchimento com um passo menor cortam a faixa entre eles. A escolha muda apenas o lado inicial e a ordem dos anéis:

- **Inside** corta primeiro a parede da peça e avança para fora.
- **Outside** corta os mesmos anéis na ordem inversa. A borda externa é a primeira e a parede da peça é a última. Nenhum anel para na parede da peça.
- **Auto** seleciona Outside quando a matéria-prima é conhecida e a borda externa da área está no ar em toda a volta. Em todos os outros casos, seleciona Inside.

Cada corte com a largura total da ferramenta é identificado na trajetória. Leia essas notas antes de pós-processar.

**Start** e **Exit** (grupo Entry and exit) definem onde a ferramenta entra e sai em cada nível. Clique em **Type X Y** e digite X e Y do modelo, ou clique em **Pick start** ou **Pick exit** e depois clique na viewport.

- O primeiro anel de cada nível começa no seu ponto mais próximo do ponto inicial. Um mergulho, uma hélice ou uma rampa desce ali. Uma entrada Arc desce no ar, fora da matéria-prima, e seu arco encontra o anel ali. **Pass starts at** seleciona qual anel é o primeiro.
- O último anel de cada nível continua até o seu ponto mais próximo do ponto de saída, e a ferramenta sobe ali.
- Um ponto pode estar a até 1.5 diâmetros de ferramenta do seu anel. Um ponto mais distante, ou uma entrada que não cabe ali, é recusado, e a mensagem o identifica pelo nome. O ponto não é movido.
- Um 2D Offset inclinado (3+2) não aceita esses pontos.

**Approach distance** (aba **Lead in / Lead out**, grupo **Approach**) aplica-se quando **Pass starts at** é **Inside** ou **Outside**. É a distância, fora da borda da matéria-prima, em que a ferramenta desce até a profundidade de corte, no ar, antes de avançar para dentro até o primeiro corte. O padrão é 2 mm, e zero é permitido. A linha fica oculta com Auto. 2D Pocket e 2D Adaptive têm a mesma linha. Uma edição é um único passo de desfazer, e o arquivo de projeto mantém o valor. Os agentes o definem como `links.approach.approach_distance` com `edit_operation` ou `add_operation`. Um valor negativo é recusado, e a mensagem cita o item pelo nome: "the approach distance outside the stock must be zero or a positive length in mm" (a distância de aproximação fora da matéria-prima deve ser zero ou um comprimento positivo em mm).

**Ligações de anéis no plano e subidas identificadas:** para passes de Waterline e Offset rings em torno de uma peça (em 2D Offset, 2D Pocket e no recurso alternativo por anéis de 2D Adaptive) com **Pass starts at** definido como **Inside**, **Outside** ou **Auto**, os anéis permanecem na profundidade e se ligam no plano de corte. Em **Inside** e **Outside**, onde a borda da matéria-prima fica perto de uma parede curva da peça, o CamCraft lê a parede da peça como uma única parede (usando uma tolerância de limite de 10 um que cobre as diferenças de linearização de arcos nos dois lados) em vez de separar pequenos trechos de parede; isso evita subir e atravessar a peça até trechos minúsculos e mergulhar no material ali. O CamCraft comprova ou uma corda reta em avanço através do ar ou de material já cortado, ou um percurso ao longo da borda da área dentro de **Max stay-down distance** que não corta com a largura total da ferramenta. A ferramenta só sobe quando não é possível comprovar nenhuma ligação no plano, seguindo **Lead in / Lead out > Linking > Between passes**: ela sobe até a altura da distância de segurança quando **Between passes** é **Clearance plane**, ou até o plano de retirada quando **Between passes** é **Retract plane** ou **Keep down**. As subidas são agrupadas por motivo e plano. Cada grupo acrescenta uma nota que informa o plano (`the tool lifted to the clearance height` ou `the tool lifted to the retract plane`), o número de subidas, a posição da primeira subida e o motivo (sair da área livre, colidir com um dispositivo de fixação da peça marcado como Do not touch, cruzar um corte planejado, cortar matéria-prima ainda não cortada com a largura total da ferramenta, exceder a distância máxima sem subir ou não haver área certificada). Bolsões fechados, linhas de Zigzag e espirais de Adaptive mantêm as ligações anteriores.

**Entrada em arco no ar:** em passes em anel ao redor de uma peça com **Pass starts at** definido como **Inside** ou **Outside** (ou **Auto**, depois de resolvido), escolher **Entry > Type = Arc** dá uma entrada **Arc** que mergulha no ar, fora da caixa do material bruto, a uma distância igual ao raio da ferramenta mais **Approach distance**, desce em avanço até a profundidade de corte e se move no plano de corte até o primeiro anel com um arco G17 tangente. **Arc radius** tem como padrão o diâmetro da ferramenta (`Auto`) e **Arc sweep** tem como padrão 90 graus (`Auto`, até 90 graus); se o raio nominal não couber, o CamCraft tenta até quatro reduções sucessivas pela metade e adiciona uma nota quando usa um raio menor. O raio nominal e esses quatro raios menores dão no máximo cinco tentativas. Quando nenhuma entrada pelo ar cabe em **Outside** com **Arc**, a geração é recusada com uma mensagem específica (`entry refused: no air room for an Outside entry...`) em vez de recorrer a uma hélice ou rampa; em uma reentrada após uma subida sobre o material, ele tenta primeiro uma entrada pelo ar, depois um mergulho sobre o fundo já cortado nessa profundidade, e recusa com uma mensagem específica se nenhum dos dois couber. O espaço no ar considera toda a silhueta do material bruto vista ao longo da ferramenta, portanto um flange fino de um material bruto de modelo conta: 2D Offset, e um 2D Adaptive que recorre aos seus anéis, nunca descem através dele. Onde nenhuma entrada vinda do ar alcança a peça além do flange, o nível é recusado com uma mensagem específica ("no air room for an Outside entry"). Um flange de um só lado mais largo que o corpo é recusado para **Outside**, e um 2D Offset em **Auto** perto de um flange assim também recusa, sem recorrer a Inside. Em **Inside** com **Arc**, quando nenhuma entrada pelo ar cabe, o CamCraft usa um substituto nomeado, em hélice ou rampa (aviso informativo `entry_stand_in`), ou recusa com uma mensagem específica se nenhum dos dois couber.

**Aviso de mergulho substituto:** em Bolsão 2D e nas outras sequências de níveis planos, onde a entrada selecionada (uma hélice, rampa ou arco) não cabe em um nível, um mergulho axial no avanço de mergulho a substitui. A operação passa então a ter um aviso informativo (`stand_in_dive` via MCP) que conta os níveis e nomeia o primeiro movimento; as notas da trajetória da ferramenta indicam onde cada mergulho desce. Antes, apenas as notas informavam isso. O pós-processamento não é retido, porque o corte continua sendo verificado. Use um raio de hélice, ângulo de rampa ou raio de arco menor, ou uma área mais larga, para que a entrada selecionada caiba, e uma ferramenta que possa fazer corte de mergulho se você mantiver o substituto.

**Troca automática para Arc em 2D Offset:** alterar **Pass starts at** de **Auto** para **Inside** ou **Outside** enquanto **Entry > Type** ainda é o padrão **Helix** troca **Entry** para **Arc** automaticamente quando você escolhe **Apply** ou **Generate** (um único passo de Undo restaura tanto **Auto** quanto **Helix**). A mesma troca se aplica no MCP em `add_operation` e `edit_operation` quando `"entry"` é omitido. O CamCraft mantém a entrada escolhida por você quando `"entry"` é definido explicitamente na mesma chamada MCP, quando uma receita de corte é aplicada, quando **Plunge** ou **Ramp** já estava escolhido, quando você volta para **Auto** ou quando você seleciona **Helix** novamente depois de mudar para **Inside** ou **Outside**.

**Entrada Helix, Ramp ou Plunge explícita:** todos os quatro tipos de entrada (**Plunge**, **Ramp**, **Helix** e **Arc**) continuam selecionáveis em **Lead in / Lead out > Entry > Type**. Quando **Pass starts at** é **Inside** ou **Outside** e você mantém **Helix**, **Ramp** ou **Plunge**, o CamCraft executa a entrada selecionada conforme escolhida (não há recurso automático a uma rampa sem saída), mostra a recomendação de Arc diretamente abaixo de **Type** na página **Lead in / Lead out** de **2D Offset** e emite um aviso informativo não bloqueante na geração (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). O pós-processamento não é retido por esse aviso informativo depois que o corte é verificado.

**Do not touch** (aba Geometry, **Boundaries**): selecione faces ou cadeias de arestas para proteger de todo corte, mergulho, rampa, hélice, ligação sem retração e ligação em avanço rápido, considerando todo o conjunto da ferramenta (canais, haste e porta-ferramenta). **Clearance** define um afastamento 3D extra, além de **Stock to leave**. As faces e arestas protegidas continuam destacadas na janela de visualização enquanto a operação está selecionada.

**Mudança de arquivo incompatível:** operações protegidas exigem a versão 73 do formato de projeto. Uma versão mais antiga do programa que suporta apenas a versão 72 ou anterior recusa o arquivo mais novo. Ela não pode abri-lo e ignorar a proteção. Projetos mais antigos são carregados sem seleções protegidas. Guarde uma cópia mais antiga se precisar voltar a uma versão mais antiga do programa.

**Recusas comuns:** as mesmas de Bolsão; selecionar um item que já está na seleção de usinagem da operação ou no limite Include; ou não deixar espaço seguro para o corte em torno de um item protegido.

## Ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vista superior de passes retos entre as extremidades da ranhura.](../../../operation-paths.svg#Slot)

**Para:** uma ranhura reta de largura determinada entre dois pontos. A ranhura é digitada ou preenchida a partir de uma geometria de ranhura adequada que foi selecionada; **Detect pockets / slots** pode criar uma ao longo da linha de centro de uma ranhura reconhecida.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometria | Largura da ranhura | 4 |
| Geometria | Estender além de A / Estender além de B | 0 / 0 |
| Geometria | Raio do fundo | 0 (fundo plano) |
| Passes | Largura de corte / Sobremetal | 3 / 0 |
| Passes | O passe começa em | Auto (fixo) |
| Alturas | Profundidade de corte | 5 |
| Entrada no contorno / saída do contorno | Entrada | Plunge, raio da hélice 1 |

A operação Ranhura corta um passe contínuo em cada profundidade. Ela segue a linha de centro quando a largura de corte é igual ao diâmetro da ferramenta. Um corte mais largo une as fileiras e termina com uma volta ao longo das paredes.

**Linha de centro curva a partir de um perfil DXF.** Selecione uma cadeia aberta de linhas e arcos tangentes. As extremidades da ranhura são preenchidas a partir das extremidades da cadeia, e a largura digitada é mantida. Ranhura e Ranhura trocoidal seguem a cadeia, e a área de usinagem é o canal que a largura varre ao longo dela. Os casos a seguir são recusados com uma mensagem específica: um canto vivo na cadeia ("the picked centerline has a sharp corner"), um arco mais fechado que metade da largura da ranhura ("the picked centerline bends at a radius of ...") e uma ranhura mais estreita que a ferramenta. Em uma linha de centro curva, extensões nas extremidades, fundo arredondado, seleções de início ou de saída, entrada pré-furada e giros em arco nas extremidades das fileiras ainda não estão disponíveis. Em uma curva, Ranhura trocoidal pode recusar laços que preenchem o canal inteiro ("the centre line turns too tightly for loops this wide"): defina uma largura de laço um pouco menor que o canal.

Em **Passes**, ative **Arc turns at row ends** para arredondar os cantos onde as fileiras da ranhura se unem. **Arc radius = tool radius** é o ajuste automático. Desmarque-o para informar um **Arc radius**. Uma ranhura de uma só fileira não tem giro para arredondar. Em ranhuras mais largas, leia as notas da trajetória sobre o material deixado pelo arredondamento.

Em Faceamento, Contorno 2D e Ranhura, os giros em arco vêm desativados por padrão. Um raio explícito deve ser de no mínimo 0.01 mm e no máximo o raio da ferramenta.

Os campos A e B ficam em sua própria seção **Manual** na aba Geometry; a Largura da ranhura e os campos de extensão ficam fora dela. Enquanto a aba Geometry está aberta na operação, sem nada selecionado e com Properties visível, a janela de visualização marca A e B com cruzes e desenha a linha entre eles. As marcas acompanham cada edição antes de você escolher Apply. Elas servem apenas para exibição; a edição confirmada é a alteração de parâmetro que pode ser desfeita.

**Verificação de largura e sobremetal no momento da edição:** alterar **Slot width**, **Stock to leave** ou **Floor radius** verifica se a ferramenta cabe quando você confirma a edição (no aplicativo em **Apply** e por meio do MCP `edit_operation`), deixando o documento inalterado se a ferramenta não couber. O espaço disponível é `width - 2 * stock_to_leave`; um corte na linha de centro em largura total, em que o diâmetro da ferramenta é igual a esse espaço, é permitido, e qualquer ferramenta mais larga é recusada com uma mensagem que a nomeia (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, ou `no tool fits - make the stock to leave smaller` quando `width - 2 * stock_to_leave <= 0`). Editar campos não relacionados, como avanços ou alturas, em uma ranhura estreita existente ainda funciona, para que operações mais antigas continuem editáveis.

**Recusas comuns:** "slot is narrower than the tool" (a ranhura é mais estreita que a ferramenta); "slot width must be positive" (a largura da ranhura deve ser positiva); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (a ferramenta é larga demais para a ranhura: escolha uma menor).

**Floor radius** cria uma ranhura de fundo arredondado (um canal com raio), cortada com uma fresa de topo esférica. Zero é um fundo plano. Bottom Z é o ponto mais baixo do fundo arredondado: a ponta da esfera o alcança na linha de centro, e o centro da esfera fica um raio da esfera acima dele. Um raio de fundo igual ao raio da esfera dá um passe ao longo da linha de centro em cada profundidade. Um raio de fundo maior dá fileiras separadas por no máximo o **Stepover**. Uma fileira fica sempre na linha de centro, e as fileiras dos dois lados a espelham. Cada fileira é cortada até a profundidade em que a esfera toca o fundo, e a ferramenta sobe até a altura da distância de segurança entre as fileiras. Um passo lateral menor deixa cristas mais baixas no fundo. **Stock to leave** permanece nas paredes e no fundo arredondado, medido na direção normal ao fundo.

Nas duas extremidades, cada fileira segue em sua profundidade total até a parede arredondada da extremidade. A seção transversal arredondada, portanto, continua até a parede da extremidade: o fim do fundo não é uma forma de revolução (esférica). Use uma operação 3D se a peça precisar de uma extremidade esférica.

São recusados com uma mensagem específica: uma fresa de topo esférica em um fundo plano (os cantos do fundo ficam sem cortar), uma fresa de topo reta ou toroidal em um fundo arredondado, um raio de fundo menor que o raio da esfera, um raio de fundo menor que metade da largura da ranhura e uma ranhura rasa demais para seu fundo arredondado.

Com **Entry positions (pre-drilled)** ativado, uma Ranhura mergulha por um furo que uma operação de Furação anterior a ela na mesma preparação comprova estar aberto; caso contrário, o método de entrada que você pediu é mantido, e uma nota explica o motivo. Consulte [Entrada pré-furada](#pre-drilled-entry).

**Extend past A** e **Extend past B** prolongam o passe além de cada extremidade, ao longo do comprimento da ranhura. Os valores devem ser finitos e não negativos. Os prolongamentos ainda passam pelas verificações da peça. Um prolongamento que entre em material a preservar impede o pós-processamento.

## Ranhura trocoidal

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vista superior de laços sobrepostos avançando ao longo de uma ranhura.](../../../operation-paths.svg#TrochoidalSlot)

**Para:** uma ranhura mais larga que a ferramenta, desbastada com pequenos passes em laço que mantêm baixo o engajamento da ferramenta. Prefira-a à Ranhura em material duro ou quando um corte de ranhura em largura total sobrecarregaria a ferramenta.

**Geometria:** digitada como na Ranhura.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Largura da ranhura | 16 |
| Geometria | Largura do laço | Todo o espaço (a largura menos a ferramenta) |
| Alturas | Profundidade de corte | 5 |
| Passes | Passo à frente | 1 |
| Passes | Engajamento máximo | 90 graus |
| Passes | Retorno | Microlift, altura 0.3 (ou Retirada) |
| Passes | Raio de suavização | 1 |
| Passes | O passe começa em | Auto (fixo) |
| Avanços | Avanço de retorno | 2 x o avanço de corte |

Em cada profundidade, a ferramenta abre um furo de entrada e corta laços sobrepostos ao longo da ranhura. Um retorno Microlift refaz o arco que ela acabou de cortar em um Z ligeiramente mais alto. O corte avança nessa sequência para que cada laço comece a partir de material removido pelo corte anterior.

**O maior passo à frente.** Entre dois laços fica uma pequena crista na parede, e o intervalo entre o furo de entrada e o primeiro laço é ainda maior: em um canal largo, ele é maior do que um raio da ferramenta. A operação recusa um passo à frente cujas cristas sejam mais altas do que 6.7 % do diâmetro da ferramenta (0.67 mm para uma ferramenta de 10 mm) e informa o maior passo que serve. Um passo de um raio da ferramenta serve para um canal estreito; um canal largo precisa de um passo mais curto, e em um canal muito largo nenhum passo à frente serve: a mensagem de recusa indica uma ferramenta maior, ou um Pocket ou um Adaptive. O limite de engajamento padrão de 90 graus encurta um passo mais longo. Uma nota informa a crista quando vale a pena fazer um contorno de acabamento.

**Recusas comuns:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (o canal é estreito demais para a ferramenta fazer laços nele; corte-o como uma Ranhura simples); "a loop width of ... leaves the channel" (a largura de laço sai do canal); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (o passo à frente deixa faixas que a ferramenta não consegue alcançar: a regra das cristas é atendida com passos até o máximo informado para esta ferramenta e este canal; em um canal muito largo, nenhum passo à frente atende, e uma ferramenta maior, ou um Pocket ou um Adaptive, faz o corte); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (o microlevantamento faria o retorno em avanço acima do plano de distância de segurança; use o retorno com retirada para subir mais).

<a id="slot-undercut"></a>

## Contradesmolde de ranhura

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Vista de seção da fresa descendo por fora da parede, avançando lateralmente sob o teto e voltando para fora.](../../../operation-paths.svg#SlotUndercut)

**Para:** o trecho de uma ranhura que é mais largo embaixo do que na boca: uma ranhura em T, um rasgo de chaveta, um rabo de andorinha, um canal redondo em contradesmolde. A cabeça da fresa é mais larga que o pescoço, por isso ela não pode descer na ranhura por cima. Ela desce por fora da parede, avança lateralmente para dentro da ranhura na profundidade, corta ali todos os passes, volta em avanço pelo mesmo caminho e só então sobe.

**Ferramenta:** uma fresa para ranhura em T, para rasgo de chaveta, rabo de andorinha ou pirulito. Na biblioteca de ferramentas, o diâmetro é o da cabeça, o comprimento das ranhuras de corte da fresa é a altura da cabeça, e o diâmetro e o comprimento do encabadouro são os do pescoço. O ângulo de ponta de uma fresa rabo de andorinha é o ângulo entre a face inferior e o flanco (60 para um rabo de andorinha de 60 graus). O comprimento das ranhuras de corte de uma fresa pirulito vai até onde o pescoço sai da esfera.

**Geometria:** digitada. A e B são as extremidades da linha de centro da ranhura. Abaulamento 0 é uma ranhura reta; qualquer outro valor transforma a linha de centro em um arco de A até B (a tangente de um quarto do ângulo do arco, positiva no sentido anti-horário).

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | A / B | (-20, 0) / (20, 0) |
| Geometria | Abaulamento | 0 (reta) |
| Geometria | Largura do contradesmolde | 20 |
| Geometria | Aproximação de entrada | 15 |
| Geometria | Largura da ranhura do pescoço | 0 (nada acima do pescoço) |
| Alturas | Z inferior | o fundo do contradesmolde (a ponta da fresa) |
| Passes | Passo lateral | 3 |

A largura do contradesmolde é medida no ponto mais largo da fresa: a borda de uma fresa para ranhura em T ou para rasgo de chaveta, o canto da ponta de uma fresa rabo de andorinha, o equador de uma fresa pirulito. O primeiro passe percorre a linha de centro. Cada par de passes depois dele alarga o contradesmolde no valor do passo lateral.

**O maior passo lateral.** O Contradesmolde de ranhura recusa um passo lateral que deixe uma faixa entre dois passes. Uma fresa para ranhura em T ou para rasgo de chaveta limpa a parte plana no seu fundo: o diâmetro da cabeça menos dois raios de canto, de modo que uma fresa de 10 mm com raio de canto de 1 mm aceita no máximo 8 mm. Uma fresa rabo de andorinha limpa a extremidade estreita da sua cabeça: uma rabo de andorinha de 20 mm e 60 graus, com uma cabeça de 5 mm de altura, aceita no máximo 14.226 mm. Uma fresa pirulito aceita no máximo o diâmetro da sua esfera; a esfera deixa cristas no fundo, e uma nota as cita quando são altas. Uma ranhura estreita demais para que sobre uma faixa aceita qualquer passo lateral.

A aproximação de entrada é a distância a partir de A, recuando ao longo da linha da ranhura, até o ponto em que a fresa desce e sobe. Coloque esse ponto fora da matéria-prima ou em um bolsão que uma operação anterior tenha cortado.

Corte primeiro a ranhura para o pescoço, com uma operação Ranhura, e informe a largura dela como a largura da ranhura do pescoço. Um rabo de andorinha ou um rasgo de chaveta aberto em cima não precisa de ranhura para o pescoço.

**Verificações que retêm o pós-processamento:** um movimento em Z enquanto há material na cabeça da fresa ou sobre ela ("moves the undercut cutter in Z with material in or over its head"); o pescoço ou o porta-ferramenta em material acima da cabeça ("shank/ holder ... collides with the uncut stock", ou seja, o encabadouro ou o porta-ferramenta colide com a matéria-prima não cortada), que é o resultado de uma ranhura para o pescoço ausente ou estreita demais; a cabeça ou o pescoço dentro da peça.

**Recusas comuns:** "entry slot ... mm is too narrow for the ... mm cutter neck" (a ranhura de entrada é estreita demais para o pescoço da fresa); "undercut width ... mm is narrower than the ... mm cutter head" (a largura do contradesmolde é menor que a cabeça da fresa); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (o passo lateral deixa faixas que a ferramenta não alcança; há um valor máximo para esta ferramenta); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (o Contradesmolde de ranhura faz o corte com uma fresa para ranhura em T, para rasgo de chaveta, rabo de andorinha ou pirulito).

**Simulação:** a vista da matéria-prima remove a forma real da cabeça e do pescoço, de modo que o contradesmolde aparece sob o seu teto. A verificação do programa executada antes de um pós-processamento lê a matéria-prima por cima e deixa a matéria-prima de um contradesmolde como estava; em vez disso, são as verificações acima que avaliam o contradesmolde.

## Traçado

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vista superior de uma trajetória pela linha de centro seguindo uma cadeia selecionada.](../../../operation-paths.svg#Trace)

**Para:** conduzir o centro da ferramenta exatamente ao longo das arestas selecionadas, em uma profundidade: canais, linhas riscadas, corte ao longo de uma cadeia. Nenhum deslocamento da ferramenta é aplicado, portanto pode-se usar qualquer fresa ou uma ferramenta com conicidade.

**Seleções:** cadeias de arestas, abertas ou fechadas. **Configurações:** Z superior, Z inferior e profundidade de corte 5 em Heights, avanços em Feeds. Não tem a aba Passes. **Recusa comum:** "empty trace region" quando nada utilizável é selecionado.

Para marcar a matéria-prima sem uma peça 3D, coloque um esboço sobre a matéria-prima e selecione o perfil, cadeias individuais ou uma camada. Traçado e Gravação seguem cadeias abertas e fechadas e mantêm os arcos circulares. A ferramenta sobe entre traços separados. A verificação confere a marca em relação à matéria-prima e pode impedir o pós-processamento se o corte não for seguro.

**Do not touch** em **Geometry > Boundary > Boundaries** protege faces do modelo ou cadeias de arestas. Escolha **Pick protected**, termine a seleção e clique em **Apply**. O Traçado divide os trechos de corte em torno dos itens protegidos e verifica as entradas, as subidas e as ligações em avanço rápido contra o conjunto completo da ferramenta. **Clearance** acrescenta afastamento; um corte totalmente bloqueado é recusado com uma mensagem que cita o nome do item. A recusa nomeia todos os itens protegidos que a ferramenta encontra, não apenas o primeiro, para que você possa corrigir todos de uma só vez. Não coloque o mesmo item nas seleções de usinagem e de proteção.

O Traçado aceita um **Start point** e um **Exit point**, digitados em X e Y do modelo (as mesmas linhas do Contorno 2D) ou definidos pelo MCP `edit_operation`. O laço mais próximo do ponto de partida é traçado primeiro, a partir do lugar em que o ponto o encontra; o laço mais próximo do ponto de saída é traçado por último e termina onde o ponto de saída o encontra. Uma seleção de ponto apenas desloca os pontos iniciais dos laços fechados e altera a ordem dos laços, de modo que o corte é o mesmo que sem seleções. Uma seleção de ponto é recusada, com uma mensagem que a cita pelo nome, quando está fora de alcance (a mais de 1.5 diâmetros de ferramenta de um laço), quando está à mesma distância de dois lugares, quando um único laço fechado não pode conter tanto o início quanto a saída, e em um Traçado inclinado ou em um selecionado a partir de um esboço.

## Gravação

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vista superior de uma trajetória de gravação seguindo a linha de centro da marcação.](../../../operation-paths.svg#Engrave)

**Para:** o mesmo percurso pela linha de centro do Traçado, com nome próprio para a gravação de textos e marcações com uma fresa em V. Escolha Gravação quando o trabalho for marcação, e Traçado quando for um canal funcional; a trajetória é a mesma.

**Seleções e configurações:** como no Traçado.

**Do not touch** em **Geometry > Boundary > Boundaries** também se aplica à Gravação. Selecione faces do modelo ou cadeias de arestas a proteger e defina **Clearance** como no Traçado. A trajetória deixa intervalos em torno delas e mantém afastados as ranhuras de corte, o encabadouro e o porta-ferramenta, inclusive nas entradas, nas subidas e nas ligações em avanço rápido. Um corte sem espaço seguro é recusado. Escolha **Apply** para confirmar as seleções.

A Gravação aceita o **Start point** e o **Exit point** do Traçado, com o mesmo alcance de 1.5 diâmetros de ferramenta e as mesmas recusas: o laço mais próximo do ponto de partida é cortado primeiro, a partir de onde o ponto o encontra, e o laço mais próximo do ponto de saída é cortado por último. Uma seleção de ponto junto com itens de **Do not touch**, em uma Gravação de traços de esboço ou em uma Gravação inclinada (3+2) é recusada com uma mensagem que a cita pelo nome, e não descartada. Sem uma seleção de ponto, a trajetória não muda.

<a id="typed-text"></a>

### Texto digitado

Para gravar um número de peça ou uma etiqueta, digite-o na página Engrave. Na lista **Source**, escolha **New text…**. Um formulário se abre abaixo da linha Source: o texto, a altura das maiúsculas, o espaçamento entre letras, o X e o Y na matéria-prima e o ângulo. **Pick on stock** preenche X e Y a partir de um ponto no topo da matéria-prima. **Engrave this text** coloca o texto como um perfil no topo da matéria-prima e o torna a Source desta operação, em um único passo de desfazer.

O formulário recusa as mesmas entradas que a página Stock e nomeia cada uma delas: um texto vazio, um caractere sem glifo (letras minúsculas também), uma altura ou um espaçamento fora dos limites, ou a falta de matéria-prima. Um texto recusado permanece no formulário para que você o corrija.

Com um texto digitado como Source, **Update text** altera esse perfil em um único passo de desfazer. Um novo local é um deslocamento do perfil; um novo texto, altura ou espaçamento cria o perfil novamente com o mesmo nome. O perfil é um perfil normal da matéria-prima: ele é listado em **Stock → Profiles**, e outra operação também pode usá-lo. Uma atualização o altera para cada operação que o usa, e elas precisam ser geradas novamente. **Close text** fecha o formulário; **Edit text** o abre novamente. O formulário conhece os valores de um texto criado nesta sessão; depois que um projeto for aberto novamente, escolha **New text…** para criar um novo.

## V-Carve

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vista superior da ponta da fresa em V seguindo a linha central de um contorno selecionado.](../../../operation-paths.svg#VCarve)

**Para:** entalhar letras, logotipos e outras formas fechadas com o cone de uma fresa em V. A ponta segue a linha central de cada contorno selecionado e desce tanto quanto a largura da forma naquele ponto exige, de modo que o cone toca as duas paredes ao mesmo tempo. Escolha esta operação em vez de Engrave quando a forma tiver largura, e não apenas um traço.

A linha central é o **eixo medial**: os centros dos círculos que cabem dentro do contorno e tocam as suas paredes. O raio local deles e o ângulo incluído da fresa em V definem a profundidade da ponta abaixo de Top Z. Por exemplo, uma fresa em V de 90 graus em um traço reto de 2 mm de largura precisa de cerca de 1 mm de profundidade (a trajetória mantém um pequeno sobremetal na parede); um traço mais estreito sobe em direção à superfície. **Bottom Z** em **Heights** limita essa profundidade. Se Bottom Z estiver apenas 0.5 mm abaixo de Top Z, esse traço fica com um fundo não desbastado, a menos que **Flat clearing** em **Passes** esteja ativado. Selecione contornos fechados e uma fresa em V; as recusas por ferramenta e por altura ausente, abaixo, indicam o que precisa ser corrigido.

**Ferramenta:** uma fresa de chanfrar (fresa em V). O ângulo da sua ponta define o cone, e o seu canelado deve cobrir o corte mais profundo.

**Seleções:** contornos fechados. A fresa em V faz o corte dentro deles.

Com um modelo inteiro como origem, a fresa em V faz o corte dentro do contorno que o modelo tem em Top Z. Para isso, use um modelo somente das letras, com cada furo de uma letra (como em um O) aberto até a base do modelo. Uma peça que tem as letras gravadas nela, ou que tem uma face plana mais baixa ao lado do contorno, é recusada: a gravação cortaria a face superior já acabada. Em vez disso, selecione as arestas da gravação.

Com a matéria-prima como origem, a fresa em V faz o corte dentro do contorno da matéria-prima. Uma matéria-prima que contém uma peça desse tipo também é recusada, quando a gravação é profunda o bastante para alcançar a peça. O mesmo vale para uma peça com uma face inclinada ou arredondada acima de Bottom. A mensagem cita a peça pelo nome. Para gravar somente a matéria-prima acima da peça, defina Bottom acima da peça.

Uma seleção na matéria-prima, por exemplo a face superior dela, segue a mesma regra quando a área selecionada cobre a face superior de uma peça desse tipo, o que vale também para uma peça selecionada ao lado da matéria-prima. As arestas da gravação e a superfície de base ao redor de letras em relevo são gravadas. Defina Bottom no fundo da gravação ou na superfície de base: um Bottom mais profundo é recusado. A fresa em V também deve seguir as paredes da gravação. Quando uma parede é menos íngreme que o flanco da fresa em V, ou quando há uma face íngreme no rebaixo selecionado, o V-Carve é recusado e a mensagem informa a profundidade do corte. Uma fresa em V com um ângulo maior pode seguir uma parede menos íngreme. Onde duas paredes se encontram em um canto da peça que aponta para dentro da gravação, elas devem ser mais íngremes que o flanco. Defina Top na altura da peça ao lado do contorno selecionado: quando a peça é mais alta que Top nesse local, o flanco da fresa em V a corta, e o V-Carve é recusado.

A malha do modelo, ou de uma peça dentro da matéria-prima, deve mostrar qual dos seus lados é o de fora. Um corpo com facetas orientadas nos dois sentidos, ou com uma casca aberta, é recusado, porque uma gravação nele pode passar despercebida. Um vão na malha com mais de 0.005 mm de largura forma uma casca aberta. Um modelo com um espaço oco fechado acima de Bottom também é recusado. Repare a malha ou exporte o modelo novamente, ou selecione as arestas da gravação. O mesmo vale para uma seleção na matéria-prima que cubra a face superior de uma peça desse tipo.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Top Z | o topo do modelo (a profundidade inicial) |
| Alturas | Z inferior | 2 abaixo de Top Z (a profundidade máxima da ponta) |
| Alturas | Profundidade de corte | 5 |
| Passes | Limpeza plana | desativado |
| Passes | Passo lateral no fundo | 0.25 (exibido apenas com a limpeza plana ativada) |

Onde a forma é mais larga que o cone na profundidade máxima, a ponta para em Bottom Z. A limpeza plana então faz o corte desse fundo, deixando-o plano, com o passo lateral no fundo; com ela desativada, os locais largos mantêm o material que o cone não alcança.

**O maior passo lateral no fundo.** A limpeza do fundo recusa um passo lateral no fundo que possa deixar uma nervura com a profundidade total. O limite é a metade da largura que o cone corta na profundidade máxima: uma fresa em V de 90 graus a 2 mm de profundidade aceita no máximo 1.990 mm. A ponta viva deixa pequenas cristas a cada passo lateral; uma nota as cita quando são altas.

**Recusas comuns:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (o V-Carve faz o corte com o cone de uma fresa em V e precisa de uma fresa de chanfrar); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (o canelado do cone é mais curto que a profundidade máxima deste V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (o passo lateral no fundo deixa faixas que a ferramenta não alcança; a mensagem informa o máximo para esta gravação); "V-Carve needs Top of Part Z: set the height" (o V-Carve precisa do Z do topo da peça: defina a altura); "this model has a flat floor ... mm under Top beside that outline" (este modelo tem um fundo plano abaixo de Top ao lado desse contorno); "this model closes a hole of that outline under Top" (este modelo fecha um furo desse contorno abaixo de Top); "the model has a body with facets that are wound both ways" (o modelo tem um corpo com facetas orientadas nos dois sentidos), "with an open shell" (com uma casca aberta), "with an edge that more than two facets share" (com uma aresta compartilhada por mais de duas facetas), "with no volume" (sem volume) ou "that is wound inside-out" (orientado de dentro para fora; também um espaço oco fechado acima de Bottom of Part Z: defina Bottom acima dele); "the picked recess has a steep finished face that the V-bit cannot follow" (o rebaixo selecionado tem uma face acabada íngreme que a fresa em V não consegue seguir); "this part stands over Top of Part Z beside the picked area" (esta peça fica acima de Top of Part Z ao lado da área selecionada).

<a id="2d-chamfer"></a>

## Chanfro 2D

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Vista de seção do cone da ferramenta de chanfro apoiado ao longo da face do chanfro.](../../../operation-paths.svg#Chamfer2D)

**Para:** quebrar uma aresta superior com uma fresa de chanfrar em um único passe: o cone da ferramenta fica apoiado na face do chanfro. Escolha esta operação em vez de Deburr para um chanfro de largura definida em arestas 2D.

**Seleções:** as arestas, ou as faces cuja aresta superior recebe o chanfro. Requer uma ferramenta com cone (de chanfro) cujo cone corresponda ao ângulo.

Um Chanfro 2D vertical em laços fechados com deslocamento de ponta igual a zero aceita um **Start point** e um **Exit point**, na página da operação e via MCP. Cada laço ainda é cortado em um circuito completo no seu próprio sentido, com entrada e saída na emenda selecionada. Quando as duas seleções caem em laços diferentes, o laço inicial é cortado primeiro e o laço de saída por último. Dois assentos separados em um mesmo laço, percursos abertos ou mistos, entrada por esboço, uma ferramenta inclinada e um deslocamento de ponta são recusados com uma mensagem que os nomeia.

Em uma preparação vertical com matéria-prima, um perfil DXF posicionado ou cadeias de esboço fechadas selecionadas podem conduzir a operação sem um modelo de peça. **Auto** lê o aninhamento dentro de cada perfil: os laços externos são arestas de saliência e os furos são arestas de furo interno. **Inside** e **Outside** usam o lado do material especificado. Cada cadeia selecionada deve ser fechada e manter uma região não vazia na grade de 0.000001 mm. Uma cadeia aberta ou colapsada pela grade faz com que a seleção inteira seja recusada, com uma mensagem que cita o nome da cadeia, em vez de ela desaparecer silenciosamente ao lado de outra cadeia.

Um esboço não dá permissão para cortar uma peça que deve ser mantida. As verificações existentes de cone, alcance, deslocamento da ponta, distância de segurança e pós-processamento se aplicam. Cadeias de esboço circulares usam um ajuste de arcos em XY limitado pela tolerância e podem ser pós-processadas como G2/G3; os lados retos permanecem lineares. Antes de gerar qualquer trajetória, cada par selecionado é verificado em todos os deslocamentos de ponta e lados do material. Cadeias coincidentes, limites amostrados conflitantes e cadeias contidas que compartilham uma aresta são recusados com uma mensagem que cita os dois nomes. Escolher outro lado não contorna a verificação.

A verificação usa os contornos amostrados e arredondados para a grade, não as relações exatas entre as curvas originais. Um limite conexo que em algum ponto esteja estritamente fora de outra região e em outro ponto avance para dentro dela mais do que a margem admitida para o par é recusado, mesmo que a limpeza booleana perca a sua fina área recortada. As verificações existentes de profundidade de interseção e de penetração para dentro também se aplicam. Uma aritmética de grade verificada que seja inválida ou que cause estouro é recusada com uma mensagem que cita o nome.

A margem admitida para o par soma os erros de corda reais das duas cadeias, os acréscimos da aritmética de posicionamento e 0.000016 mm para os efeitos da grade. O erro de corda solicitado é de 0.0001 a 0.0005 mm, mas o teto de 1,024 (mil e vinte e quatro) passos pode tornar maior o erro real de um arco grande. Com tolerância de 0.01, círculos R4 iguais têm uma margem de cerca de 0.001012884 mm; círculos R200 iguais, de cerca de 0.001898476 mm. Alguns cruzamentos menores que essa margem continuam sendo aceitos; nem toda sobreposição é encontrada.

Contatos e aninhamentos estritos não são aceitos em todos os casos. Em particular:

- Círculos R4 que se sobrepõem em 0.0001 mm podem ter amostras separadas e ser pós-processados.
- Uma forma desenhada dentro de outra, tocando-a ou com uma folga minúscula, pode ser recusada quando a amostragem em segmentos retos de qualquer tipo de curva suportado faz os contornos se cruzarem antes do arredondamento para a grade. Com tolerância de 0.01 mm, R4 em `(0,0)` e R2 em `(1.19994,1.59992)` têm uma folga desenhada de 0.0001 mm, mas os seus contornos amostrados se cruzam e são recusados. Não há uma folga máxima prometida nem garantia de que toda folga maior funcione; curvas grandes no teto de 1,024 (mil e vinte e quatro) passos podem ter erros de amostragem maiores.
- Contatos reais minúsculos entre arestas retas podem ser arredondados para limites de grade coincidentes e ser recusados.
- Uma forma de lados retos **como desenhada** pode tocar outra por dentro, ou ter uma folga positiva menor que a grade, e então ser arredondada parcialmente para fora. Se esse mesmo contorno conexo avançar para dentro mais do que a margem admitida, ele é recusado. Uma pequena folga desenhada pode ser perdida; não se informa a maior folga perdida exata nem se dá garantia para todo contato ou forma aninhada. Isto diz respeito ao arredondamento para a grade, separadamente da amostragem das curvas. Contatos somente por fora e uma forma amostrada que permanece dentro após o arredondamento não passam a ser recusados por essa limitação do arredondamento.

Os casos de controle na grade com parede reta, com aresta inclinada que permanece dentro, separados e aninhados podem ser gerados e pós-processados. Os casos de controle com arco e parede inclinada também são pós-processados com a tolerância de união padrão e com 0.00001 mm. Um caso de controle com contato interno entre círculos na direção de um eixo é gerado, mas a constatação existente "cross in XY at shared depth" (cruzamento em XY em profundidade compartilhada) impede o seu pós-processamento. Uma inclinação interna fora da grade e um contato interno de círculos em uma direção não amostrada são recusados. Estes são casos de controle específicos, não uma promessa para todo desenho com a mesma descrição geral. Analise tanto o movimento gerado quanto a mensagem de recusa, que cita o nome do item; a geração, por si só, não garante a permissão para pós-processar.

Com um deslocamento de ponta diferente de zero, um percurso deslocado que se sobreponha a um percurso vizinho selecionado também é recusado, com uma mensagem que cita o nome da cadeia; a verificação existente da distância de segurança não é afrouxada pela margem de amostragem. O teste existente da faixa de deslocamento também tem um limite de grade: uma sobreposição ou folga de faixa menor que a grade pode desaparecer no arredondamento. Para paredes em X=0 e X=2 e raio mínimo do cone de 1.0000002 mm, uma sobreposição ideal de faixas de 0.0000004 mm fica abaixo dessa grade. A nova verificação da seleção não altera esse limite existente. Mantenha as configurações de **Boundary** nos valores padrão: o cone de um chanfro fica apoiado na parede selecionada, por isso o seu percurso não pode ser deslocado nem aparado. Essa recusa existente se aplica igualmente a fontes de modelo e de esboço; em vez disso, selecione outras cadeias.

Via MCP, indique o perfil como fonte em `add_operation`, ou use `list_features` e `set_operation_geometry` para selecionar os IDs da sua cadeia ou camada. O lado e o sentido continuam sendo parâmetros da operação. Gere e verifique antes de pós-processar. Salvar e reabrir preserva as cadeias selecionadas e a trajetória. O novo termo de carimbo, exclusivo do Chanfro de esboço, torna desatualizadas as trajetórias salvas por builds anteriores do PR, de modo que uma antiga trajetória com sobreposição não pode ser pós-processada apenas porque as suas entradas não mudaram. Gere-a novamente sob as novas verificações de seleção. O Chanfro de esboço também registra uma vez a impressão digital da geometria primitiva exata de cada desenho usado. Substituir um desenho com o mesmo nome já não pode deixar a trajetória antiga como atual só porque os IDs das cadeias não mudaram. Editar qualquer outra parte desse mesmo desenho também pode tornar a operação desatualizada; gere-a novamente. Os IDs de cadeia usados para a seleção permanecem estáveis. Os carimbos do Chanfro de modelo, do Deburr e das demais operações não mudaram.

Para fazer o chanfro em apenas uma parte do contorno de arestas de um modelo sólido, selecione uma ou mais cadeias abertas. Seleções conectadas formam um único percurso. Cadeias separadas recebem percursos separados. A fresa entra e sai de cada percurso pelo lado livre, sem material. Cada percurso precisa de uma parede do modelo na profundidade do chanfro. Quando **Top of Part Z** está acima da aresta selecionada e não se encontra nenhuma parede na profundidade do chanfro medida para baixo a partir desse topo, o percurso lê, em vez disso, a parede logo abaixo da aresta selecionada, e o cone trabalha a partir da altura da própria aresta. Um percurso sem parede em nenhum dos dois lugares é recusado: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (a aresta aberta selecionada para o chanfro não tem parede do modelo na profundidade de chanfro programada). Para cadeias abertas, mantenha desativadas as configurações de limite de área **Boundary**.

**Do not touch**, na aba Geometry, protege faces do modelo ou cadeias de arestas contra um chanfro 2D. Escolha **Pick protected**, selecione os itens e clique em **Apply**. **Clearance** acrescenta um afastamento. As outras configurações de limite (Boundary) continuam não se aplicando. O cone percorre a própria aresta selecionada, por isso o percurso não é deslocado nem aparado em torno de um item. Cada corte, mergulho e ligação é verificado contra a ferramenta inteira: o cone, os canais acima dele, a haste e o porta-ferramenta. O cone é tratado como um cone, e não como o cilindro que o envolve. Em uma preparação sem inclinação (com o eixo Z para cima), as ligações em avanço rápido sobem por cima de um item protegido. Um percurso que ainda assim chegue mais perto do que a distância de segurança é recusado com uma mensagem que nomeia o item (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`), e nada é pós-processado. Selecione cadeias abertas para fazer o chanfro somente nas arestas que ficam livres. Uma face da própria aresta chanfrada não pode ser protegida: o cone a corta, e a mensagem de recusa a nomeia.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Largura do chanfro | 0.8 |
| Geometria | Ângulo do chanfro | 45° |
| Geometria | Lado | Auto |
| Geometria | Tolerância | 0.01 |

O fundo não é definido: ele resulta da largura e do ângulo. Não há aba Passes.

**Recusas comuns:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (o chanfro trabalha a face com um cone e precisa de uma fresa de chanfro); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (um chanfro de quarenta e cinco graus exige um cone de noventa graus; a ferramenta indicada tem ... graus); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (o cone da ferramenta tem ... mm de canal, menos que a profundidade de ... mm em que esta face está).

Em um passe fechado a partir de um modelo, o chanfro 2D grava arcos com interpolação circular (G2/G3) onde o ajuste se mantém dentro da tolerância.

## Circular

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vista superior de passes concêntricos desbastando um bolsão circular.](../../../operation-paths.svg#Circular)

**Para:** um bolsão redondo com centro e raio dados, cortado em anéis, com fundo plano ou abobadado (**Vault - dome floor**). Escolha esta operação em vez de Pocket quando o círculo for uma cota, e não uma face do modelo.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Centro X / Centro Y | 0 / 0 |
| Geometria | Raio | 25 |
| Geometria | Abóbada - fundo abobadado | desativado |
| Passes | Largura de corte / Sobremetal | 3 / 0 |
| Alturas | Profundidade de corte | 5 |
| Entrada no contorno / saída do contorno | Entrada | Plunge, raio da hélice 1 |

Uma operação Circular plana corta todos os anéis de um nível em um único percurso na profundidade, com uma entrada para cada nível, no primeiro anel da ordem definida em **Pass starts at**. A ligação de um anel ao seguinte é um avanço radial no plano de corte, comprovadamente livre pela regra dos anéis; por isso, a ferramenta não sobe nem entra novamente a cada anel. Uma ligação cuja liberdade não possa ser comprovada é feita com levantamento, e uma nota na trajetória informa o motivo. Os raios dos anéis e os arcos de cada anel não mudam.

Uma operação Circular plana usa um ponto inicial e um ponto de saída (a aba Geometry ou um clique na janela de visualização). Cada ponto é lido como um raio que parte do centro do círculo; apenas o seu X e o seu Y contam. O primeiro anel da ordem de **Pass starts at** começa no raio inicial, e cada anel seguinte começa no raio oposto. No último nível, o último anel corta uma volta completa e depois continua, no sentido de corte, até o raio de saída. Um ponto no centro, fora do círculo, em uma Circular de abóbada ou em uma Circular inclinada é recusado com uma mensagem que o cita pelo nome. Sem nenhum ponto definido, a trajetória não muda.

Com uma saída do contorno **Perpendicular**, o último anel de cada nível deixa a parede no avanço de corte, em linha reta em direção ao meio do círculo, antes que a ferramenta suba. Um anel pequeno demais para o movimento de saída não tem espaço para sair lateralmente: nesse caso, a ferramenta sobe em avanço, reto para cima, saindo do próprio corte, e a trajetória informa isso. Sem saída do contorno definida, a trajetória não muda.

Uma ligação com levantamento volta a descer pela rampa ou hélice que você escolheu. Onde isso não é possível, a ferramenta mergulha. Se esse mergulho entrar em uma coluna que nenhum corte anterior tenha liberado, a trajetória avisa com `EntryStandIn` (contando cada mergulho desse tipo), e a nota diz "plunged into material at the plunge feed" (mergulhou no material com o avanço de mergulho). O aviso é apenas informativo: o pós-processamento não é bloqueado. Uma ferramenta que não corta pelo centro nunca recebe esse mergulho; suas ligações com levantamento voltam a descer por uma hélice. Um centro que esteja fora da grade de mícrons por uma fração de mícron tem seus anéis ligados no plano como qualquer outro.

Um fundo **Vault** mantém a ordem anel por anel: cada anel tem sua própria sequência de profundidades, e a operação Circular sobe verticalmente até o plano **Clearance** definido em **Heights**, atravessa nessa altura e entra no anel seguinte. Por exemplo, com Top Z 0 e Clearance Z 10 mm, a transferência entre os anéis da abóbada é feita em Z 10, mesmo quando os anéis cortam abaixo de Z 0. Um "clearance plane below the first cut level" (plano de distância de segurança abaixo do primeiro nível de corte) é recusado; aumente Clearance antes de gerar.

**Recusas comuns:** "circle radius must be positive" (o raio do círculo deve ser positivo); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (o passo lateral deve ficar dentro do raio da fresa - o último anel poderia deixar um núcleo sem cortar).

## Rosca

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vista do deslocamento helicoidal da ferramenta em torno de uma rosca interna.](../../../operation-paths.svg#Thread)

**Para:** fresagem de uma rosca interna com uma fresa de roscar helicoidal. Escolha esta operação em vez de um ciclo de rosqueamento com macho para roscas grandes, materiais duros ou uma máquina sem fuso para rosqueamento rígido. O passo vem da ferramenta.

**Seleções:** furos, encontrados com **Detect holes**. Ferramenta: uma fresa de roscar (uma ferramenta do tipo macho que informa o passo).

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Z inferior | o próprio fundo de cada furo (substituição opcional) |
| Passes | Avanço de penetração radial por passe | 0.1 |
| Avanços | Fresagem concordante | ativado (uma rosca direita) |

**Uma rosca abaixo de um furo rebaixado** é cortada do fundo do rebaixamento para baixo, no furo mais estreito abaixo dele. Três casos são recusados com uma mensagem que os identifica, com as coordenadas X Y do furo: um furo que não desce sem interrupção até o fundo da rosca ("thread milling cuts only a bore it can see" (o fresamento de rosca corta somente um furo que consegue ver)); uma rosca que alcança o degrau, onde o furo estreito tem menos de um passo de profundidade acima do fundo da rosca; e um degrau que fica dentro do diâmetro maior da rosca, onde o dentado da fresa o cortaria.

**Um furo passante** é rosqueado até a sua saída. A fresa ultrapassa a saída pelo valor de **Break-through** (aba Heights). O padrão é um passo, ou um quarto do passo helicoidal para uma rosca com mais de 4 entradas, porque o arco de entrada sobe um quarto do passo helicoidal antes de a rosca começar. Se você informar um Break-through menor que essa subida, a operação terá uma nota que informa quanto do furo, na saída, fica sem rosca. A fresa precisa desse espaço livre abaixo da peça.

**Recusas comuns:** "thread milling needs at least one hole" (a fresagem de rosca precisa de pelo menos um furo); "a thread mill needs a positive pitch to time its helix against" (uma fresa de roscar precisa de um passo positivo para sincronizar sua hélice); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (o avanço de penetração deve ficar entre zero e a profundidade de rosca, em mm, correspondente a este passo); "the thread at (...) reaches into the step ..." (a rosca na posição indicada alcança o degrau); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (o degrau acima da rosca fica dentro do diâmetro maior da rosca).

## Furação com broca

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vista lateral de um curso de furação axial e da retirada.](../../../operation-paths.svg#Drill)

**Para:** furação com broca, furação de centro, rosqueamento com macho e mandrilamento por ciclo, usando ciclos fixos. **Detect holes** preenche a lista de furos a partir do modelo; uma nova operação de furação com broca começa vazia e se recusa a gerar enquanto não tiver furos.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Plano R (o avanço começa aqui) (`top_z` no MCP) | topo do modelo + 2 mm |
| Alturas | Z inferior | o próprio fundo de cada furo; **Override the hole floors** para definir um |
| Passes | Ciclo | Auto: a ferramenta decide (um macho rosqueia, uma barra de mandrilar mandrila, uma broca escolhe pela profundidade no material em relação ao seu diâmetro); ou Furo de centro, Furação com broca, Pica-pau, Rosqueamento com macho (rígido), Mandrilamento, Mandrilamento reverso, Rosqueamento com macho (porta-macho flutuante), Alargamento, Mandrilamento fino, Pica-pau profundo (retirada total), Rosqueamento com macho (rígido, quebra de cavaco) |
| Passes | Profundidade do pica-pau | Auto (conforme o ciclo) |
| Passes | Tempo de espera no fundo | 0 s |

Ferramentas: broca, macho ou barra de mandrilar.

No MCP (`add_operation`, `edit_operation` e `list_operation_types`), `top_z` é o plano R dos ciclos de furação com broca: a altura em que o movimento em avanço rápido para e o movimento em avanço começa, e não a boca do furo. Em uma nova operação de furação com broca, o padrão de `top_z` é 2 mm acima do topo do modelo, para que a ferramenta se aproxime sem tocar a face e o macho tenha um percurso de entrada. Se você colocar o plano R no topo de um furo, o CamCraft ainda gera e pós-processa a operação, e acrescenta uma nota (`R plane on hole top:`) para avisar que não há folga de aproximação nem percurso de entrada para o macho.

Auto mede a profundidade de cada furo a partir da boca, e não a partir do plano R. O espaço vazio entre o plano R e o furo não conta. Uma broca usa o ciclo de furação simples (`G81`) até um diâmetro de profundidade no material, o pica-pau com quebra de cavaco (`G73`) até quatro diâmetros e o pica-pau com retirada total (`G83`) além disso. Escolha **Deep peck (full retract)** para obter `G83` em qualquer furo, por exemplo em um material pastoso que compacta os cavacos.

Escolha **Tap (rigid, chip break)** (`chip_break_tap` no MCP) para um macho que precisa quebrar o cavaco em um furo profundo ou em um material que forma cavacos longos. O macho corta uma **Peck depth**, recua para fora da rosca e continua cortando. Isso só é seguro em um comando que mantém o fuso e o avanço sincronizados enquanto o macho recua. Por isso, nunca é automático e exige que a profundidade do pica-pau seja informada: Auto é recusado com uma mensagem que o nomeia. Somente o pós-processador Fanuc grava essa função, como `Q` em `G84` após `M29 S`, e somente com a sua opção **Rigid tap M29 before G84** ativada. Todos os outros pós-processadores recusam a operação, citando-a pelo nome, e não gravam nenhum arquivo. O comando decide até onde vai cada recuo (uma distância curta ou o plano R; parâmetro 5200 bit 5 da Fanuc). A trajetória da ferramenta e a simulação mostram cada recuo até o plano R, que é o mais longo dos dois.

A furação com broca recusa, identificando pelo nome, uma altura de salto, um fundo, um pica-pau ou um fundo calculado que não seja um número finito, antes de planejar os pica-paus. Uma operação Cross Drill também verifica, em relação ao raio da matéria-prima, cada avanço rápido que passa para o avanço de corte, e recusa um avanço rápido que cruze o fuso ou que coloque a aresta da broca dentro do raio da matéria-prima.

Furos transversais são trabalho de ferramenta acionada: exigem um torno ou um centro de torneamento e fresamento com torreta. Em uma fresadora, máquina de corte a plasma, de jato de água, a laser, máquina de eletroerosão a fio ou de eletroerosão por penetração, **Generate** recusa uma operação Cross Drill e a cita pelo nome ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). **Detect holes** em uma fresadora ignora um furo radial e informa onde ele está e o que fazer: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it".

Uma operação Cross Drill pode usar um modelo de fidelidade reduzida quando o erro da sua malha deixa uma tolerância de verificação positiva. O CamCraft aumenta o afastamento, a entrada, o alcance e a distância de segurança do porta-ferramenta exigidos para compensar esse erro. Ele também torna mais rigorosas as verificações da peça e dos avanços rápidos radiais. Se o erro consumir toda a tolerância, importe o modelo novamente com um limite de passos maior.

O ciclo **Bore** (um mandrilamento expandido: entrada em avanço, depois saída em avanço rápido) exige uma parada do fuso antes da retirada. Heidenhain, TinyG e Carvera não conseguem fazer isso, por isso o recusam, com ou sem tempo de espera: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". A furação comum continua disponível nesses pós-processadores. Escolha outro pós-processador ou outro ciclo.

A detecção de furos mantém separados os furos coaxiais em chapas grossas distintas. Dois furos que se alinham através de uma cavidade fechada (uma parede mais larga que as paredes de cada lado dela, de modo que nenhuma ferramenta reta a alcança por qualquer das extremidades) são dois furos, cada um cego na cavidade, e não um único furo passante escalonado que atravessa o vazio.

Em Drill, Bore e Thread, cada grupo Start point e Exit point tem um botão **Pick**: um clique em um furo grava o centro desse furo. Um clique fora de qualquer furo não grava nada, e a linha de status informa isso. Uma operação Drill que rosqueia com macho (**Tap (rigid)**, **Tap (floating holder)**, ou Auto com um macho) recusa um furo que nada tenha aberto antes. O CamCraft lê o material bruto dentro do círculo do diâmetro interno da rosca, desde o topo até o ponto mais baixo do macho, e, onde o material bruto está no caminho, o material que as operações anteriores da preparação deixam. Um furo que ainda está fechado é recusado, e a mensagem o cita pelo nome, com sua posição, a altura que está no caminho e o diâmetro interno a furar: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap". Se nada for cortado antes, ou se um programa anterior não puder ser lido, o furo conta como não aberto. Uma preparação sem material bruto nunca é considerada vazia, portanto somente o programa anterior pode abrir o furo ali. Mover a operação Drill para depois da operação de macho marca a operação de macho como desatualizada.

Drill, Bore e Thread não acusam mais uma invasão da peça (gouge) em cada movimento quando um furo cego tem um fundo fino sobre uma abertura inferior e a ferramenta cabe no furo. O fundo fino não faz mais a abertura abaixo aparecer como uma parede do furo. Uma parede que esteja dentro do furo, como o plano de um furo em D, ou um furo no modelo mais estreito que o declarado, ainda impede o pós-processamento.

**Recusas comuns:** "no holes to drill" (nenhum furo a furar); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model"; "tap leaves no thread core" (o macho não deixa núcleo da rosca); um macho em um furo que ainda não foi aberto.

## Bore

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vista de uma interpolação circular dentro de um furo.](../../../operation-paths.svg#Bore)

**Para:** desbastar e dar acabamento a um furo com uma fresa de topo menor que o furo. A estratégia **Rings** corta furos largos em anéis concêntricos, nível por nível: em cada nível a ferramenta mergulha no centro, varreduras radiais abrem cada faixa anelar e o último anel faz o acabamento da parede. A estratégia **Helical** corta um rebaixamento ou um furo de até duas vezes o diâmetro da ferramenta sem mergulho vertical (veja abaixo). Escolha Bore em vez de um ciclo de mandrilamento de Drill quando não houver uma barra de mandrilar do tamanho certo.

**Seleciona:** furos, encontrados com **Detect holes**.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Profundidade de corte (passo da hélice em Helical) | 5 |
| Alturas | Z inferior | o fundo de cada furo |
| Passes | Estratégia | Rings (nível por nível) |
| Passes | Passe de repasse (somente Helical) | desativado |
| Passes | O passe começa em (somente Rings) | Auto |
| Passes | Sobremetal | 0 |
| Passes | Tolerância | 0.01 |

**Pass starts at** define a ordem dos anéis em cada nível. **Auto** corta do centro para fora e termina na parede. Um furo não tem parede interna, portanto **Inside** é a mesma ordem. **Outside** corta primeiro o anel da parede e depois avança para dentro até o centro. Cada nível ainda começa com o mergulho no centro.

**Recusas comuns:** "boring needs at least one hole" (o mandrilamento precisa de pelo menos um furo); "clearance plane below a hole entry" (plano da distância de segurança abaixo da entrada de um furo).

Em um furo cego, o espaçamento dos anéis usa o alcance da fresa no fundo, de modo que uma fresa toroidal não deixa uma crista no interior do fundo. Furos pequenos mantêm um único anel quando suas faixas de fundo se encontram. Um plano que precise de mais de 4,096 (quatro mil e noventa e seis) anéis é recusado antes da geração; revise os tamanhos do furo e da ferramenta.

A página Bore tem um grupo **Entry**: mergulho (o padrão), **Ramp** ou **Helix**. Os ângulos da rampa de aproximação e da hélice limitam cada descida. Uma entrada em rampa ou em hélice funciona mesmo em um furo apenas 0.025 mm mais largo que a ferramenta. Uma entrada Arc é recusada, e a mensagem a cita pelo nome.

Uma entrada **Ramp** de Bore faz um zigue-zague ao longo da primeira varredura radial. Um ângulo de entrada não definido significa 3 graus. Um ângulo de ligação separado não a torna mais íngreme. Se a varredura for curta demais, a trajetória informa que substitui a entrada em rampa por um mergulho no avanço de mergulho; a descida de retorno a um anel também é citada nas notas de entrada.

### Estratégia Helical

Defina **Strategy** como **Helical** na aba Passes. Para cada furo, a ferramenta se move sobre o furo na altura da distância de segurança e desce até a altura de mergulho acima do material. Em seguida, ela corta uma hélice contínua com a aresta da fresa na parede acabada, dali até o fundo do furo. No fundo, ela executa um círculo plano completo para remover o degrau da rampa. Depois, afasta-se da parede até o centro e faz a retirada. **Spring pass** acrescenta um segundo círculo no fundo, sem profundidade adicional. Em um furo passante, a hélice continua além do fundo na medida da ultrapassagem (break-through).

A aba Heights chama a profundidade de corte de **Helix pitch**: a descida a cada volta da hélice. **Climb milling** na aba Feeds define o sentido (concordante é anti-horário, G3). A hélice usa o avanço de rampa da aba Lead-in quando você define um, ou então o avanço de corte. Quando o limite **Engagement** da aba Lead-in está ativado, o avanço da hélice e o avanço do primeiro círculo no fundo são reduzidos ou ajustados proporcionalmente ao limite, e as notas da trajetória informam isso. O passe de repasse mantém o avanço de corte. As ligações entre níveis da aba Lead-in não se aplicam, porque a hélice não tem níveis.

Uma única hélice limpa todo o fundo somente quando a aresta interna da fresa alcança o centro. Com uma fresa de topo reto, o maior furo é duas vezes o diâmetro da ferramenta (mais duas vezes o sobremetal a deixar): uma fresa de topo Ø6 corta furos de até Ø12. **Detect holes** ignora um furo mais largo e informa seu nome. Use a estratégia Rings ou uma ferramenta maior para esse furo.

Uma fresa sem corte pelo centro tem um núcleo sem corte no seu eixo (um quarto do seu diâmetro, a mesma regra do mergulho). A hélice só corta o eixo do furo quando o círculo da parede fica pelo menos a essa distância dele, portanto o menor furo para uma fresa assim é o diâmetro dela mais metade do diâmetro (mais duas vezes o sobremetal a deixar): Ø9 com uma fresa de topo Ø6. Uma ferramenta com corte pelo centro não tem esse limite.

**Pass starts at** não se aplica à estratégia Helical, porque uma única hélice por furo não tem ordem de anéis. Mantenha em **Auto**.

Exemplo: um rebaixamento M6, Ø11 x 7 de profundidade, com uma fresa de topo reto Ø6 e um passo da hélice de 1 mm. A ferramenta começa a hélice 2 mm acima do material (a altura de mergulho padrão) e faz nove voltas até o fundo. Em seguida, corta um círculo no fundo.

**Recusas da estratégia Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (o furo é largo demais para uma única hélice com essa fresa: a hélice deixa um núcleo no fundo); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (a hélice desce de forma íngreme demais: ajuste a profundidade de corte (o passo da hélice) para o valor indicado ou menos) (o valor é arredondado para baixo, para que você possa digitá-lo como mostrado). Uma hélice mais íngreme que 15 graus se aproxima de um mergulho. Isso ocorre em um furo apenas um pouco mais largo que a ferramenta. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting"; "Pass starts at ... is not available with the Helical strategy".

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
