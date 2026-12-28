+++
title = "Operações de fresagem 3D"
description = "Uma secção para cada tipo de fresagem 3D: para que serve, as suas principais definições e valores predefinidos, o que seleciona e as recusas que tem mais probabilidade de encontrar."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência dos tipos do grupo **Milling 3D** do friso de [operações](@/guide/operations/_index.md): 3D Pocket, 3D Finish e Deburr. Para os próprios separadores e o que um clique seleciona, consulte essa página; para o significado de uma recusa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos são em mm (polegadas num documento em polegadas), os avanços em mm/min (in/min). Os valores predefinidos abaixo são aqueles com que começa uma operação recém-criada: avanço 1200, avanço de mergulho 300, fresagem a puxar ativada, altura da distância de segurança 25 acima do topo da matéria-prima, topo no topo do modelo, fundo no fundo do modelo, profundidade de corte 5 e passo lateral 3. Uma operação cujo tipo foi alterado mantém os números que já tinha. Um novo 3D Pocket criado com uma ferramenta dimensiona a sua hélice de entrada em 0.4 x o raio da ferramenta, arredondado a 0.01 mm e limitado ao raio da ferramenta. Sem ferramenta, o raio inicial da hélice é 1.

Os três tipos trabalham a partir do próprio modelo: a área em que atuam é a sombra do modelo vista de cima, e os níveis, superfícies e arestas provêm das facetas do modelo. O Deburr pode restringir o seu conjunto de arestas com cadeias selecionadas, como descrito abaixo. O 3D Pocket e o 3D Finish usam as definições Boundary do separador Geometry (contenção, desvio, limites adicionais) para trabalhar numa área menor; o **3D Pocket** também suporta faces e arestas protegidas com **Do not touch** (mantendo os canelados, o encabadouro e o porta-ferramentas afastados em cada corte, entrada, elevação de casca, passe de sobras e ligação em avanço rápido, à **Clearance** configurada mais **Stock to leave**, com realce na área de visualização enquanto estão selecionadas). O Deburr não tem área a delimitar.

**Alteração incompatível no formato de ficheiro:** a proteção Do not touch usa a versão 73 do formato de projeto. As versões do programa que leem apenas a versão 72 ou anteriores recusam o ficheiro mais recente em vez de eliminarem a proteção. Os projetos mais antigos são carregados com a proteção vazia. Guarde uma cópia mais antiga quando precisar de uma versão mais antiga do programa.

Numa preparação de fresagem alinhada com a peça, **3D Pocket**, **3D Adaptive** e **3D Finish** leem o modelo, as alturas e os controlos de área no referencial dessa preparação. As faces de origem selecionadas e os controlos de limite (Boundary) são aí suportados. Isto não ativa a inclinação do plano de operação nem outros tipos não verificados; esses continuam a receber recusas que os identificam pelo nome. Consulte [Preparações](@/guide/set-up/setups.md).

Cada tipo verifica a sua ferramenta: o 3D Pocket faz o corte com uma fresa de topo reto, fresa esférica ou fresa toroidal; o 3D Finish, com uma fresa esférica (ou, apenas no seu padrão Waterline, uma fresa de topo reto ou toroidal); o Deburr, com uma fresa de chanfrar. Uma ferramenta errada é recusada com uma mensagem que indica o nome dela ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e um documento sem ferramenta adequada recebe a indicação de adicionar uma à biblioteca de ferramentas.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Casos de exemplo**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vista de passes de desbaste em níveis sucessivos em torno de um modelo 3D.](../../../operation-paths.svg#Pocket3D)

**Finalidade:** desbastar uma peça 3D nível a nível, do Top Z até ao Bottom Z. Em cada nível, a ferramenta remove o material em redor daquele que se eleva acima do nível, de modo que os níveis acompanham a forma do modelo em vez de um único fundo plano. Escolha-o em vez do 2D Pocket quando a peça for uma forma 3D, e deixe sobremetal para um 3D Finish remover.

**Seleções:** não é necessária nenhuma; o desbaste é feito em redor de todo o modelo. As operações que o antecedem no programa contam: só faz o corte onde o material delas ainda está de pé.

Uma trajetória de desbaste de todo o modelo remove material até ao contorno da matéria-prima, incluindo a matéria-prima muito para além da silhueta do modelo. Num entalhe aberto de um lado, ultrapassa a aresta aberta para não deixar uma crista com o raio da ferramenta. As outras peças continuam protegidas; uma trajetória que faça um corte numa delas gera um aviso e não pode ser pós-processada. As áreas selecionadas e as controladas por limites mantêm os limites declarados. O **3D Adaptive** usa esta mesma trajetória de desbaste com a sua estratégia adaptativa.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Profundidade de corte | 5 |
| Alturas | Salto abaixo da distância de segurança (Z de retirada) | desativado: cada ligação sobe até à distância de segurança Clearance Z |
| Passes | Passo lateral | 3 |
| Passes | Sobremetal a deixar | 0 |
| Passes | Estratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | O passe começa em | Auto (Inside, Outside: lidos por Waterline, Offset rings e pelos níveis de recurso do Adaptive) |
| Passes | Carga ideal (% de D) | cerca de 14.6 (usado por Adaptive e Offset rings) |
| Passes | Método (apenas Adaptive) | Espiral (trocoidal) |
| Passes | Cascas deslocadas | desativado |
| Passes | Desbaste de sobras | desativado |
| Passes | Otimização do avanço | desativado |
| Entrada no contorno / saída do contorno | Entrada | Hélice, raio dimensionado pela ferramenta (1 sem ferramenta); mergulho, rampa e arco também estão disponíveis |
| Entrada no contorno / saída do contorno | Entre passes / Entre níveis | Manter em baixo / Plano de distância de segurança |

O Adaptive planeia cada nível com carga constante; um nível que o seu planeador recusa é cortado com Offset rings (corte por anéis), e a trajetória indica-o. Esse nível começa os anéis onde **Pass starts at** indica (Inside ou Outside); com Auto, mantém a ordem de Offset rings, e uma nota da trajetória indica o lado. No Adaptive, **Method** permite escolher entre Spiral e Trochoidal. O modo trocoidal (Trochoidal) desbasta cada nível com laços que permanecem dentro da área desse nível. Os laços entram através de um furo próprio aberto em hélice e ligam-se pelo plano de retirada, pelo que as definições de Entry e de ligação não são lidas num nível trocoidal. Um nível que os laços não conseguem cortar é cortado pelo plano Spiral, e a trajetória indica o Z desse nível. Offset shells e Rest roughing mantêm Offset rings. **Offset shells** permite que os anéis sigam a superfície do modelo entre os níveis, de modo que uma parede íngreme é cortada como num waterline, e não como uma escada. **Rest roughing** acrescenta uma sequência final de níveis com metade do passo para o que os níveis deixam de pé. **Feed optimization** reduz o avanço nos cortes mais pesados para abaixo do avanço programado (nunca acima dele).

**O maior passo lateral.** Um passo lateral mais largo do que aquele que a ponta da ferramenta limpa deixa cristas entre as linhas de Zigzag e de Auto, ou um pilar no meio dos anéis de Waterline. Por isso, o limite depende da ponta, e os anéis admitem metade do passo lateral das linhas:

| Ferramenta | Zigzag e Auto | Waterline |
|---|---|---|
| Fresa de topo reto | o diâmetro | metade do diâmetro |
| Toroidal | a parte plana (o diâmetro menos dois raios de canto) ou 0.6 do diâmetro, consoante o que for maior | metade desse valor |
| Fresa esférica | 0.6 do diâmetro | 0.3 do diâmetro |
| Fresa de pastilhas intercambiáveis com um ângulo de posição inferior a 90 graus | a parte plana na ponta: 48.4 mm para a fresa de facejar de 45 graus, embora o diâmetro indicado da mesma seja 60 mm | metade da parte plana na ponta: 24.2 mm |

Uma fresa esférica, ou uma fresa toroidal com um raio de canto grande, deixa no seu limite cristas de, no máximo, um décimo do diâmetro.

Um passo lateral mais largo é recusado, com uma mensagem que o identifica pelo nome ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)"). Rotary Offset, de eixo rotativo, e Multi-Axis Rough, de eixos múltiplos, têm os mesmos limites.

Quando o **3D Adaptive** recorre a Offset rings como alternativa, emite um aviso **Adaptive fell back to Offset rings** que conta um por cada nível (e área) em que houve esse recurso. O estado na página da operação lista, por baixo do aviso, cada nota relativa a esse recurso: as notas identificam cada área e explicam porque é que o planeador adaptativo não a conseguiu cortar. Por exemplo, uma casca deslocada mantém Offset rings porque os retornos elevados do plano adaptativo são comprovados num plano. O aviso de recurso a Offset rings é apenas informativo: **o pós-processamento não é retido**, porque os anéis continuam a passar pela verificação. Um aviso de colisão ou de penetração indevida (gouge) continua a impedir o pós-processamento. Para alterar o plano, inspecione a área indicada, ajuste a respetiva estratégia ou os parâmetros e gere novamente.

**Ligações ao lado de material restante.** Onde uma operação anterior deixou material numa parede (por exemplo, um sobremetal, ou uma ferramenta demasiado larga para um canto), uma ligação que desce ao lado dessa parede não o atravessa em avanço rápido. Desce em avanço rápido até logo acima do material restante e prossegue com o avanço de mergulho, na mesma linha. Com uma ferramenta esférica ou toroidal, o canto da ferramenta também conta: um avanço rápido cujo canto arredondado varreria o material restante ao lado da parede é executado em avanço da mesma forma. As notas da trajetória informam disso, e o Verify recusa, identificando-o pelo nome, um avanço rápido através desse material que ainda reste num programa.

**Recusas comuns:** "nothing to cut: the model fills the pocket at every level"; "nothing left to cut - the operations ahead in the program already machined this area"; "helix radius must be positive and at most the tool radius"; "optimal load must be in (0, 50] % of the tool diameter"; "retract plane sits inside the material".

Quando ainda há espaço, mas a fresa não cabe, a recusa indica o diâmetro da ferramenta e o sobremetal a deixar. Use uma ferramenta mais pequena ou reduza o sobre-metal apenas se o trabalho o permitir. Isto é diferente de um modelo que preenche todos os níveis, em que não há nada para desbastar.

Antes de gerar um 3D Pocket na vertical, o CamCraft verifica se um encabadouro ou um porta-ferramentas mais largo alcançaria material em **Bottom of Part Z**. O contacto também é recusado. A mensagem indica o nome da ferramenta e a faixa do encabadouro ou do porta-ferramentas: suba Bottom of Part Z ou use uma ferramenta de maior alcance. Esta verificação de profundidade é conservadora e não tem em conta o espaço lateral nem o material removido anteriormente, pelo que um trabalho profundo pode ser recusado mesmo onde parece haver folga lateral.

O 3D Pocket aceita um ponto inicial e um ponto de saída. Cada nível desce no seu primeiro anel, no ponto mais próximo do ponto inicial. As linhas de Zigzag começam pela extremidade mais próxima dele. A operação termina no seu último anel, no ponto mais próximo do ponto de saída. Uma seleção impossível é recusada com uma mensagem que a identifica pelo nome. O Adaptive e o desbaste de sobras recusam as seleções com uma mensagem que as identifica pelo nome.

Um nível redondo no Adaptive recebe a espiral curta. O ruído de arredondamento do deslocamento no contorno já não dá origem a um plano três vezes mais longo do que deveria.

Uma operação de sobras (3D Pocket, Multi-Axis Rough, 2D Pocket de sobras ou 2D Adaptive) simula as operações anteriores na sua tarefa em segundo plano. A GUI e as chamadas MCP continuam a responder enquanto a operação está a ser preparada.

Quando um passe recomeça dentro de um nível após um salto por Retract Z ou Clearance Z (por exemplo, do outro lado de uma ilha), o CamCraft verifica se um movimento de corte reto anterior, a essa profundidade ou abaixo dela, já passou sobre o ponto de reinício, para comprovar que o disco completo da ferramenta está livre (os arcos não comprovam que o disco completo está livre). Se não for comprovado que o disco completo está livre e **Entry** não for **Plunge**, o CamCraft tenta estas descidas, por ordem, sem cruzar um movimento anterior nem mergulhar em material maciço: a própria **Entry** da operação (**Helix**, **Ramp** ou **Arc**) a partir do plano de corte acima; uma rampa em ziguezague ao longo do passe (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); ou um mergulho reto (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Quando **Entry** é **Plunge** com uma ferramenta de corte central, ou quando se comprova que o disco completo está livre, o reinício mergulha sem nota.

Se a ferramenta tiver **Centre cutting** desativado, um reinício de passe dentro de um nível também verifica se movimentos de corte anteriores, a essa profundidade ou abaixo dela, limparam o núcleo da ferramenta (dentro de metade do raio da ferramenta, ou de um quarto do diâmetro da ferramenta, a partir do eixo de reinício). Quando o núcleo ainda está em material maciço, o CamCraft tenta uma **Helix** ou uma rampa em ziguezague ao longo do primeiro corte e recusa a operação, identificando-a pelo nome, se nenhuma das duas couber (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Quando cortes anteriores limparam o núcleo, o CamCraft continua a tentar primeiro uma **Helix** ou **Ramp** limpa; se nenhuma das duas couber, não recusa a operação e mergulha sobre o núcleo já limpo, com a nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**As faces selecionadas limitam a limpeza.** Um 3D Pocket com uma seleção de faces limpa apenas a projeção das faces selecionadas, encontradas como o 3D Finish as encontra e com um corte que a restringe à região de maquinagem. Uma seleção que não possa limitar a limpeza é recusada, com uma mensagem que a identifica pelo nome, e não é interpretada como o modelo inteiro: nenhuma face, uma parede vista de perfil ao longo do eixo da ferramenta, seleções em vários modelos ou uma projeção fora da área de maquinagem. Um 3D Pocket sem seleções, ou sobre a entidade inteira, limpa o modelo inteiro. Num bolsão aberto para o bordo da peça, o corte ultrapassa o bordo aberto, como no 2D Pocket; um entalhe mais estreito do que a ferramenta é recusado, com uma mensagem que o identifica pelo nome.

**Uma ferramenta sem corte central (uma fresa de faceamento).** O CamCraft entra em cada nível por esta ordem: descendo no espaço livre, fora da peça, e depois entrando lateralmente em avanço; caso contrário, por uma rampa; nunca por um mergulho no metal. Um 3D Pocket do modelo inteiro entra em cada nível, com todas as ferramentas deste tipo, por um mergulho no espaço livre fora da matéria-prima, nos planeamentos Adaptive e nos Offset rings e Waterline iniciados em **Outside**. **Stock to leave** alarga essa faixa livre, pelo que a entrada num nível continua a ser feita a partir do espaço livre quando se deixa sobremetal. Dentro de um nível, um reinício de passe após um levantamento desce primeiro na extremidade mais próxima, a não mais de um diâmetro da ferramenta, de um corte reto anterior, onde o disco já está limpo, e entra em avanço a partir daí; onde não se comprove nenhuma extremidade desse tipo, mantém-se a regra de entrada acima. Uma ligação de união ou de reinício nunca cruza um movimento em avanço já feito à profundidade do nível. A ferramenta também pode mergulhar onde as operações anteriores do programa (ou a etapa de sobras da própria operação, no seu passe grosso) já limparam tudo por baixo do disco dela; assim, uma fresa de faceamento que faz o acabamento depois de um desbaste mergulha diretamente onde o desbaste removeu a matéria-prima, em vez de descer em rampa a partir do topo.

Nos níveis Offset rings e Waterline iniciados em **Outside**, a um anel que o espaço livre ao lado da matéria-prima alcance acede-se pela lateral: a ferramenta desce no espaço livre ao lado da matéria-prima e entra em linha reta a partir do bordo mais próximo da matéria-prima, em vez de usar uma rampa ou uma hélice. Este movimento de entrada só é usado onde se comprove que está livre em relação a todo o contorno da matéria-prima e onde não cruze o corte do próprio nível; caso contrário, o anel mantém a entrada descrita acima. Os anéis destes níveis são pós-processados como arcos ajustados, e não como muitas linhas curtas.

Com **Entry positions (pre-drilled)** ativado, cada nível da sequência simples de níveis mergulha a direito por um furo comprovado de uma operação Drill (broca) anterior na mesma preparação; consulte [Entrada pré-furada](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Níveis Waterline de desbaste de bolsão 3D do CamCraft a limpar a matéria-prima acima de uma superfície curva em forma de cúpula](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Casos de exemplo**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vista de passes de acabamento paralelos que seguem uma superfície curva.](../../../operation-paths.svg#Finish3D)

**Para:** acabamento de superfícies 3D com uma fresa esférica, com uma tolerância especificada. Um único tipo de operação reúne todos os padrões de acabamento; escolha o padrão em função do terreno. Use-o depois de um 3D Pocket ter feito o desbaste da peça.

**Seleções:** não é necessária nenhuma; a trajetória abrange o modelo inteiro. Com as definições de limite, a trajetória do modelo inteiro é recortada pela área, e sai e volta a entrar através do plano da distância de segurança.

**Do not touch** em **Geometry > Boundary > Boundaries** também protege faces do modelo ou cadeias de arestas no 3D Finish. Escolha **Pick protected**, selecione os itens, escolha **Done**, defina **Clearance** e depois prima **Apply**. O CamCraft restringe a área de acabamento para que o conjunto completo da ferramenta (canelados, encabadouro e porta-ferramenta) se mantenha afastado desde as profundidades de corte até ao plano de distância de segurança. A distância de segurança soma-se a um **Stock to leave** positivo. A verificação final inclui cortes, entradas, levantamentos e ligações em avanço rápido; uma trajetória insegura é recusada e não pode ser pós-processada. Os itens protegidos permanecem realçados enquanto a operação está selecionada.

| Separador | Definição | Predefinição |
|---|---|---|
| Alturas | Top Z / Bottom Z | topo do modelo / fundo do modelo: o plano do primeiro anel e o do último nível |
| Alturas | Salto abaixo da distância de segurança (Z de retirada) | desativado |
| Passes | Padrão | Parallel |
| Passes | Altura de crista | 0.05 |
| Passes | Tolerância de corda | Auto: um quarto da altura da crista |
| Passes | Passo lateral | Auto: a partir da altura da crista e da ferramenta, pela lei da crista |
| Passes | Passo mínimo | Auto |
| Passes | Rampa entre linhas / Entradas de anel em rampa | desativado / desativado |
| Passes | Ângulo de rampa (ao usar rampa) | 45° |
| Passes | Passo lateral em zonas íngremes (apenas Steep and shallow) | Auto |
| Passes | Esfera de referência (apenas Pencil) | Nenhuma: todos os cantos côncavos |
| Avanços | Passe de limite primeiro (apenas Parallel) | desativado |
| Avanços | Avanço no limite (com o passe de limite) | Auto: o avanço da operação |

**Boundary pass first** faz o corte de um passe ao longo do bordo do varrimento Parallel antes das respetivas linhas, com o avanço definido em **Boundary feed**. Cada linha começa então em material no qual o passe já fez o corte, pelo que retira apenas o seu passo lateral. O passe segue o retângulo em volta das linhas do varrimento. Tem estes limites:

- Funciona apenas com o padrão Parallel. Todos os outros padrões são recusados enquanto a caixa está assinalada.
- Precisa de uma ferramenta de ponta esférica. Uma fresa de topo plano ou uma fresa toroidal é recusada enquanto a caixa está assinalada.
- O retângulo tem de ser o bordo da área em que as linhas fazem o corte. Uma área redonda ou em forma de L, ou uma direção que esteja rodada em relação aos lados da área, é recusada: o passe deixaria uma porção do bordo sem corte. A mensagem indica o ponto que o passe não alcança.
- Os pontos de início e de saída são recusados enquanto a caixa está assinalada.
- As definições de limite, as faces selecionadas e os itens **Do not touch** recortam o passe como qualquer outro movimento. O passe não segue o bordo que estes formam. Se fizerem um corte no varrimento, a operação é recusada enquanto a caixa está assinalada: alivie essas restrições ou desmarque a caixa.

Desmarque a caixa para gerar a operação sem o passe.

**Chord tolerance** limita o erro quando as linhas e os arcos ajustados seguem o modelo. É independente de **Cusp height**, que controla o espaçamento dos passes. A linha desta definição está oculta em Pencil, Corner e Geodesic, que não a utilizam.

Nos padrões que acrescentam anéis nas paredes depois dos passes nas zonas pouco inclinadas, **Passes > Steep flanks** tem como predefinição **Waterlines**. Selecione **Leave uncut** (`waterlines: false`) para omitir os anéis nos flancos com inclinação superior a 45°. A operação avisa que os flancos íngremes permanecem sem corte. Verifique a matéria-prima restante antes da operação seguinte. A geração recusa a operação se não houver nenhum corte em zonas pouco inclinadas. Waterline, Blend e Morph exigem os anéis.

**Fill openings** está em **Off** por predefinição: a trajetória segue o modelo, com furos e tudo. Indique uma largura, e os furos fechados e bolsões em que um disco dessa largura não consegue entrar são cobertos com uma tampa no respetivo bordo, pelo que os passes passam por cima deles e as suas paredes ficam sem corte. A tampa acompanha a superfície circundante através da abertura, para que os passes se mantenham suaves sobre ela. Onde o bordo é demasiado alto, demasiado largo ou tem pontos insuficientes para esse ajuste, a abertura fica com uma tampa plana, e a nota da trajetória indica quantas ficaram assim. A verificação de invasão da peça (gouge) continua a usar o modelo real. Geodesic, Pencil e Corner não conseguem preencher aberturas e são recusados, com uma mensagem que os identifica pelo nome; desmarque **Fill openings** ou escolha outro padrão.

Com **Ramp ring entries** ativado, uma rampa de anel que não possa ser feita leva à recusa da operação; não é substituída por um mergulho reto, porque nada comprova que o mergulho esteja livre da matéria-prima restante. A mensagem de recusa indica a altura da rampa recusada ("ramp entry at z ... refused" (entrada em rampa em z ... recusada)). Utilize uma aproximação comprovadamente livre ou outra estratégia de acabamento.

**Gap link** (`gap_link`) escolhe como o 3D Finish atravessa um vão entre troços de superfície. **Jump**, a predefinição, mantém o salto com retirada. **Straight** tenta uma ligação em avanço às alturas da ponta da ferramenta nos troços e verifica a esfera varrida em relação ao modelo. Onde essa linha faria um corte no modelo, o CamCraft mantém a ligação Jump. Por isso, Straight não garante um avanço contínuo através de todos os vãos. Esta escolha aplica-se aos troços do varrimento; os anéis geodésicos mantêm os saltos. Os projetos mais antigos mantêm Jump.

Com **Hop below clearance (Retract Z)** ativado, uma ligação entre dois anéis no mesmo nível desloca-se à altura de retirada. O CamCraft verifica essa ligação em relação ao modelo com a esfera varrida. Se a ligação fosse tocar no modelo, desloca-se antes à altura da distância de segurança. Apenas a altura dessa ligação muda. Uma ligação que não toca no modelo mantém a altura de retirada. A descida até ao anel seguinte é verificada a partir da altura que a ligação utiliza.

Com uma fresa esférica não há profundidade de corte por passagem (Stepdown): os níveis descem 2 x sqrt(raio da ferramenta x Cusp height), pelo que a crista sob a esfera tem aproximadamente o valor de Cusp height (um pouco mais com um Cusp height grande).

**Fresa de topo plano ou fresa toroidal (apenas Waterline).** Escolha o padrão Waterline e indique um valor de **Stepdown**. Cada nível, de Top a Bottom, é cortado como laços completos em redor da peça com movimentos retos, planeados com a forma da própria fresa, pelo que as zonas pouco inclinadas entre os níveis ficam com marcas de degraus. A ferramenta não se desloca em avanço rápido abaixo de 1 mm acima do topo do modelo e da matéria-prima, e a partir daí desce e sobe em avanço. Os níveis são planeados na grelha importada e verificados em relação a ela, tal como os da fresa esférica: uma grelha STEP predefinida pode ficar até 0.005 mm para dentro da superfície verdadeira, pelo que uma trajetória livre da grelha pode entrar até essa distância no CAD. O Verify verifica nestes cortes se há invasões da peça, com a fresa real, e mede a matéria-prima que deixam. As marcas de degraus entre os níveis aparecem como uma nota de crista e não retêm o pós-processamento, pelo que um Waterline limpo é pós-processado. O material que sobra num canto mais apertado do que a fresa é indicado ("... mm left near move <n> where the flat or bull-nose cannot form the model") e retém o pós-processamento: utilize uma ferramenta cujo raio se ajuste ao canto. Todos os outros padrões recusam estas ferramentas, com uma mensagem que as identifica pelo nome. Para elas, também são recusados, com uma mensagem que os identifica pelo nome, Fill openings, entradas em rampa, ligações retas que atravessam vãos, uma tolerância de corda especificada, controlos de área, faces selecionadas, itens 'Do not touch' e seleções de pontos de início ou de saída.

![Passes de acabamento paralelos 3D do CamCraft a fluir suavemente sobre uma cúpula esférica com uma fresa esférica](../../../images/guide/op-3d-finish-parallel.png)

Os padrões, pela ordem da lista Pattern:

- **Waterline:** anéis de nível apenas nas paredes.
- **Parallel**, **Parallel - multi**, **Scallop:** primeiro linhas sobre o terreno plano (ao longo de um eixo, dos dois eixos ou das diagonais), depois os anéis tratam das paredes. **Ramp** é o Parallel com as entradas inclinadas sempre ativadas.
- **Radial**, **Spiral**, **Morphed spiral:** cordas que passam pelo centro, uma única curva que se enrola para dentro, ou essa curva espaçada conforme a inclinação sob ela.
- **Contour**, **Project:** laços concêntricos do contorno do modelo, ou o contorno levado até à superfície.
- **Steep and shallow:** os anéis ficam fora do terreno pouco inclinado, e as paredes têm o seu próprio espaçamento (Steep stepover).
- **Blend:** as linhas ficam com o terreno plano e os anéis com todos os troços em terreno acima de 30 graus, pelo que a faixa até 45 graus é cortada por ambos e o escalonado da fronteira é eliminado.
- **Flat:** apenas os fundos.
- **Pencil**, **Corner:** ao longo de cada canto côncavo, a limpar o que uma esfera de referência maior (Pencil) ou a esfera da própria operação (Corner) deixa aí.
- **Geodesic:** anéis que partem do bordo aberto do modelo e avançam ao longo da superfície. Um sólido fechado não tem bordo aberto e é recusado.
- **Morph:** os anéis waterline mais uma guia a meio caminho entre cada par de níveis.
- **Flow:** linhas que seguem a direção natural da própria superfície; em terreno sem direção natural, tornam-se o varrimento reto.

**Recusas comuns:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose"; "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown"; "3D finish tolerance ... mm reaches the scallop ceiling"; "no surface reaches within one ball radius of the requested depths"; "... needs ... levels (cap ...): refine the spacing or the tolerance"; "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance"; "geodesic needs an open boundary to march from - this model is a closed shell"; "flat-area finishing found no floor flatter than one tolerance inside the programmed depths"; "pencil reference diameter ... does not exceed the op's ball".

O 3D Finish aceita um ponto inicial e um ponto de saída. Estes escolhem o canto do varrimento Parallel onde o corte começa e onde o seu último passe termina. Uma seleção que o varrimento não consegue respeitar é recusada com uma mensagem que a identifica pelo nome. Um passe de acabamento que termina numa parede pode fazer a retirada: a verificação já não interpreta essa retirada como um avanço rápido dentro da peça.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vista de uma trajetória do utensílio que segue arestas expostas de um modelo 3D.](../../../operation-paths.svg#Deburr)

**Para:** quebrar arestas expostas do modelo com uma fresa de chanfrar: o rebordo de um modelo aberto ou um vinco convexo onde duas faces se encontram. O cone assenta sobre a quebra. Escolha-o em vez do 2D Chamfer para uma quebra ligeira nas próprias arestas do modelo, a qualquer altura; escolha o 2D Chamfer para um chanfro com largura e ângulo especificados em arestas selecionadas.

**Seleções:** as cadeias de arestas selecionam apenas as arestas expostas nessas cadeias. Com um modelo inteiro, ou com seleções que não contêm nenhuma cadeia de arestas, o Deburr encontra as arestas automaticamente. As seleções de faces indicam o modelo; não limitam o percurso a essa face. As definições de limite são recusadas: não há área a delimitar. O dimensionamento e o número de passes estão em Geometry; não existe um separador Passes nem Lead in / Lead out à parte.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Modo de quebra | Constant width (ou Constant depth) |
| Geometria | Largura da quebra | 0.5; apresentado no modo Constant width |
| Geometria | Profundidade da quebra | 0.25; apresentado no modo Constant depth |
| Geometria | Perfil da quebra | Chamfer (Round é recusado com a fresa de chanfrar atual) |
| Geometria | Número de passes | 1 (1 a 100) |
| Geometria | Ângulo mínimo de aresta | 40 graus para uma operação nova |
| Geometria | Ignorar furos redondos | desativado; diâmetros mínimo e máximo de furo opcionais |
| Geometria | Arestas inacessíveis | Skip with note (ou Refuse) |
| Alturas | Window Top Z / Window Bottom Z | topo do modelo / fundo do modelo |
| Avanços | Avanço / Avanço de afundamento | 1200 / 300 |

Em **Geometry**, **Constant width** mantém a **largura de corda** do chanfro através da aresta. **Constant depth** mantém a profundidade perpendicular desde a aresta original até à face do chanfro. Nenhum dos dois é um deslocamento Z direto da ponta da ferramenta: o CamCraft encontra os contactos do cone com as duas faces adjacentes. Um rebordo aberto utiliza uma segunda face virtual ortogonal. Uma face sem um contacto válido do cone é recusada, em vez de receber um corte aproximado.

Por exemplo, uma corda de 0.5 mm numa aresta de 90 graus tem uma profundidade de quebra perpendicular de 0.25 mm. Defina **Number of passes** como 2 para chegar a essa quebra em dois passos de igual dimensão, desde pouco profundo até ao tamanho total. Cada passe faz a retirada até à altura da distância de segurança antes de voltar a entrar. **Constant width** ignora as cunhas mais agudas do que 30 graus; **Constant depth** ignora as cunhas mais abertas do que 150 graus. As notas da trajetória indicam estas arestas ignoradas.

Os planos **Window Top Z / Window Bottom Z** limitam a ponta da ferramenta, não a própria aresta. Uma aresta que sai da janela é aparada ao longo da sua própria linha. Cada passe tem de caber: "a pass leaves the tip window" (um passe sai da janela da ponta) significa que é preciso alargar a janela ou utilizar menos passes. **Round** continua indisponível com uma fresa de chanfrar de cone em ponta viva: "a Round break profile needs a ball-tipped cutter" (um perfil de quebra Round necessita de uma fresa de ponta esférica); escolha **Chamfer**.

**Alteração incompatível no formato de ficheiro:** a versão 76 do formato de projeto guarda o novo dimensionamento da quebra. Ao carregar um Deburr da versão 75 ou anterior, a sua largura antiga é multiplicada por sqrt(2), o que converte o recuo antigo em largura de corda numa aresta de 90 graus, e é selecionado um passe Chamfer em Constant width. Por exemplo, uma largura antiga de 0.5 mm passa a ser de cerca de 0.7071 mm. As compilações mais antigas não conseguem ler o formato de projeto mais recente; guarde uma cópia mais antiga, se necessário, e volte a gerar o Deburr para verificar os seus contactos reais com as faces antes de pós-processar.

Em Geometry, **Exclude the picked edges** adiciona as cadeias de arestas selecionadas à lista de excluídas. As arestas excluídas permanecem vivas, mesmo quando também são selecionadas para corte. Uma cadeia excluída que esteja em falta é recusada com uma mensagem que a identifica pelo nome.

O ângulo mínimo de aresta remove do conjunto automático de arestas os vincos convexos pouco acentuados. O filtro de furos deixa intactos os rebordos de furos redondos reconhecidos dentro do intervalo de diâmetros indicado. Estes dois filtros não removem uma aresta selecionada explicitamente. Cada grupo ignorado gera uma nota da trajetória do utensílio. Os ficheiros mais antigos sem ângulo mínimo mantêm zero graus, pelo que o seu conjunto automático de arestas permanece inalterado. Uma seleção guardada de cadeias de arestas agora corta apenas essas arestas e tem de ser gerada novamente uma vez.

**Unreachable edges** define o tratamento das arestas mais inclinadas do que o cone consegue alcançar. **Skip with note** deixa essas arestas como estão e indica a quantidade ignorada. **Refuse** interrompe a geração, indica a quantidade e não deixa nenhuma trajetória do utensílio. As arestas fora da janela de altura não contam. Leia as notas antes de pós-processar.

**Recusas comuns:** "Deburr rides its cone over the edge - it needs a chamfer mill"; "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute"; "deburr found no exposed edge inside the programmed window"; "deburr clearance plane below the window top - the plunge would start inside the cut".

O Deburr aceita um ponto inicial e um ponto de saída. A cadeia mais próxima do ponto inicial é cortada primeiro, a partir da sua extremidade mais próxima. A cadeia mais próxima do ponto de saída é cortada por último. Uma seleção impossível é recusada com uma mensagem que a identifica pelo nome. Isto inclui um ponto inicial e um ponto de saída numa mesma cadeia enquanto restam outras cadeias.

## Num modelo de fidelidade reduzida

Um modelo STEP importado de forma mais grosseira do que o importador promete é marcado como de fidelidade reduzida. O 3D Pocket (operação de bolsão) e o 3D Finish continuam a ser verificados em relação a ele, com as tolerâncias apertadas na medida em que ele é mais grosseiro: mais rigorosas, nunca mais folgadas. Quando o excesso consome uma tolerância inteira (no 3D Finish, a sua própria Cusp height), o pós-processador recusa a operação: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (o modelo foi importado de forma demasiado grosseira para ser verificado; importe-o novamente com um limite maior de facetas STEP). As verificações do Deburr ainda não leem o excesso, pelo que ele é recusado em qualquer modelo de fidelidade reduzida: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (este tipo de operação não pode ser verificado em relação a ele; importe-o novamente com um limite maior de facetas STEP).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
