+++
title = "Operações de fresagem 3D"
description = "Uma seção para cada tipo de fresagem 3D: para que serve, suas principais configurações e valores padrão, o que ele seleciona e as recusas que você tem mais chance de encontrar."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência dos tipos do grupo **Milling 3D** da faixa de opções de [operações](@/guide/operations/_index.md): 3D Pocket, 3D Finish e Deburr. Para as abas em si e o que um clique seleciona, consulte essa página; para o significado de uma recusa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas em um documento em polegadas), os avanços em mm/min (in/min). Os valores padrão abaixo são aqueles com que começa uma operação recém-criada: avanço 1200, avanço de mergulho 300, fresagem concordante ativada, distância de segurança 25 acima do topo da matéria-prima, topo no topo do modelo, fundo no fundo do modelo, profundidade de corte 5 e passo lateral 3. Uma operação cujo tipo foi alterado mantém os números que já tinha. Um novo 3D Pocket criado com uma ferramenta dimensiona sua hélice de entrada em 0.4 x o raio da ferramenta, arredondado para 0.01 mm e limitado ao raio da ferramenta. Sem ferramenta, o raio inicial da hélice é 1.

Os três tipos trabalham a partir do próprio modelo: a área em que atuam é a sombra do modelo vista de cima, e os níveis, superfícies e arestas vêm das facetas do modelo. O Deburr pode restringir seu conjunto de arestas com cadeias selecionadas, como descrito abaixo. O 3D Pocket e o 3D Finish usam as configurações de Boundary da aba Geometry (contenção, deslocamento, limites adicionais) para trabalhar em uma área menor; o **3D Pocket** também aceita faces e arestas protegidas com **Do not touch** (mantendo os canais, a haste e o porta-ferramenta afastados em cada corte, entrada, elevação de casca, passe de sobras e ligação em avanço rápido, à **Clearance** configurada mais **Stock to leave**, com destaque na área de visualização enquanto selecionadas). O Deburr não tem área a delimitar.

**Mudança incompatível no formato de arquivo:** a proteção Do not touch usa a versão 73 do formato de projeto. As compilações que leem somente a versão 72 ou anteriores recusam o arquivo mais novo em vez de descartar a proteção. Projetos mais antigos são carregados com a proteção vazia. Guarde uma cópia mais antiga quando precisar de uma compilação mais antiga.

Em uma preparação de fresagem alinhada à peça, **3D Pocket**, **3D Adaptive** e **3D Finish** leem o modelo, as alturas e os controles de área no sistema de referência dessa preparação. As faces de origem selecionadas e os controles de limite são aceitos ali. Isso não habilita a inclinação do plano de operação nem outros tipos não verificados; esses continuam recebendo recusas que os identificam pelo nome. Consulte [Preparações](@/guide/set-up/setups.md).

Cada tipo verifica sua ferramenta: o 3D Pocket corta com uma fresa de topo reto, fresa esférica ou fresa toroidal; o 3D Finish, com uma fresa esférica (ou, somente no seu padrão Waterline, uma fresa de topo reto ou toroidal); o Deburr, com uma fresa de chanfrar. Uma ferramenta errada é recusada com uma mensagem que cita o nome dela ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e um documento sem ferramenta adequada recebe a instrução de adicionar uma à biblioteca de ferramentas.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Casos de exemplo**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vista de passes de desbaste em níveis sucessivos ao redor de um modelo 3D.](../../../operation-paths.svg#Pocket3D)

**Finalidade:** desbastar uma peça 3D nível por nível, do Top Z até o Bottom Z. Em cada nível, a ferramenta remove o material ao redor daquele que se eleva acima do nível, de modo que os níveis acompanham a forma do modelo em vez de um único fundo plano. Escolha-o em vez do 2D Pocket quando a peça for uma forma 3D, e deixe sobremetal para um 3D Finish remover.

**Seleções:** nenhuma é necessária; o desbaste é feito ao redor do modelo inteiro. As operações anteriores a ele no programa contam: ele só corta onde o material delas ainda está de pé.

Uma trajetória de desbaste do modelo inteiro remove material até o contorno da matéria-prima, inclusive a matéria-prima muito além da silhueta do modelo. Em um entalhe aberto de um lado, ela ultrapassa a borda aberta para não deixar uma crista do raio da ferramenta. As outras peças continuam protegidas; uma trajetória que corte uma delas gera um aviso e não pode ser pós-processada. As áreas selecionadas e as controladas por limites mantêm seus limites declarados. O **3D Adaptive** usa essa mesma trajetória de desbaste com sua estratégia adaptativa.

| Aba | Configuração | Padrão |
|---|---|---|
| Alturas | Profundidade de corte | 5 |
| Alturas | Salto abaixo da distância de segurança (Z de retirada) | desativado: cada ligação sobe até Clearance Z |
| Passes | Passo lateral | 3 |
| Passes | Sobremetal | 0 |
| Passes | Estratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passes | O passe começa em | Auto (Inside, Outside: lidos por Waterline, Offset rings e pelos níveis de fallback do Adaptive) |
| Passes | Carga ideal (% de D) | cerca de 14.6 (usado por Adaptive e Offset rings) |
| Passes | Método (somente Adaptive) | Espiral (trocoidal) |
| Passes | Cascas deslocadas | desativado |
| Passes | Desbaste de sobras | desativado |
| Passes | Otimização de avanço | desativado |
| Entrada no contorno / saída do contorno | Entrada | Hélice, raio dimensionado pela ferramenta (1 sem ferramenta); mergulho, rampa e arco também estão disponíveis |
| Entrada no contorno / saída do contorno | Entre passes / Entre níveis | Manter abaixado / Plano de distância de segurança |

O Adaptive planeja cada nível com carga constante; um nível que seu planejador recusa é cortado com Offset rings, e a trajetória informa isso. Esse nível inicia seus anéis onde **Pass starts at** indica (Inside ou Outside); com Auto, ele mantém a ordem de Offset rings, e uma nota da trajetória informa o lado. No Adaptive, **Method** escolhe entre Spiral e Trochoidal. O modo Trochoidal desbasta cada nível com laços que permanecem dentro da área desse nível. Os laços entram por um furo próprio aberto em hélice e se ligam pelo plano de retração, portanto as configurações de Entry e de ligação não são lidas em um nível trocoidal. Um nível que os laços não conseguem cortar é cortado pelo plano Spiral, e a trajetória informa o Z desse nível. Offset shells e Rest roughing mantêm Offset rings. **Offset shells** permite que os anéis sigam a superfície do modelo entre os níveis, de modo que uma parede íngreme é cortada como em um waterline, e não como uma escada. **Rest roughing** acrescenta uma sequência final de níveis com metade do passo para o que os níveis deixam de pé. **Feed optimization** reduz o avanço nos cortes mais pesados para abaixo do avanço programado (nunca acima dele).

**O maior passo lateral.** Um passo lateral maior do que a largura que a ponta da ferramenta limpa deixa cristas entre as fileiras de Zigzag e Auto, ou uma coluna de material no meio dos anéis de Waterline. Assim, o limite depende da ponta, e os anéis aceitam metade do passo lateral das fileiras:

| Ferramenta | Zigzag e Auto | Waterline |
|---|---|---|
| Fresa de topo reto | o diâmetro | metade do diâmetro |
| Fresa toroidal | a parte plana (o diâmetro menos dois raios de canto) ou 0.6 do diâmetro, o que for maior | metade disso |
| Fresa esférica | 0.6 do diâmetro | 0.3 do diâmetro |
| Fresa de pastilhas intercambiáveis com ângulo de posição menor que 90 graus | a parte plana na ponta: 48.4 mm para a fresa de faceamento de 45 graus, embora o diâmetro declarado seja 60 mm | metade da parte plana na ponta: 24.2 mm |

Uma fresa esférica, ou uma fresa toroidal com um raio de canto grande, deixa no seu limite cristas de no máximo um décimo do seu diâmetro.

Um passo lateral maior é recusado com uma mensagem que o cita pelo nome ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (o passo lateral deixa faixas que a ferramenta não alcança; há um valor máximo para a estratégia)). Rotary Offset e Multi-Axis Rough têm os mesmos limites.

Quando o **3D Adaptive** recorre a Offset rings como fallback, ele emite um aviso **Adaptive fell back to Offset rings** que conta um para cada nível (e área) com fallback. O status da página da operação lista cada nota de fallback abaixo do aviso: as notas identificam cada área e explicam por que o planejador adaptativo não conseguiu cortá-la. Por exemplo, uma casca deslocada mantém Offset rings porque os retornos elevados do plano adaptativo são comprovados em um plano. O aviso de fallback é apenas informativo: **o pós-processamento não é retido**, porque os anéis ainda passam pela verificação. Um aviso de colisão ou de invasão (gouge) continua impedindo o pós-processamento. Para alterar o plano, inspecione a área indicada, ajuste sua estratégia ou seus parâmetros e gere novamente.

**Ligações ao lado de material restante.** Onde uma operação anterior deixou material em uma parede (por exemplo, um sobremetal, ou uma ferramenta larga demais para um canto), uma ligação que desce ao lado dessa parede não o atravessa em avanço rápido. Ela desce em avanço rápido até logo acima do material restante e prossegue com o avanço de mergulho, na mesma linha. Com uma ferramenta esférica ou toroidal, o canto da ferramenta também conta: um avanço rápido cujo canto arredondado varreria o material restante ao lado da parede é executado em avanço da mesma maneira. As notas da trajetória informam isso, e o Verify recusa, citando-o pelo nome, um avanço rápido através desse material que ainda reste em um programa.

**Recusas comuns:** "nothing to cut: the model fills the pocket at every level"; "nothing left to cut - the operations ahead in the program already machined this area"; "helix radius must be positive and at most the tool radius"; "optimal load must be in (0, 50] % of the tool diameter"; "retract plane sits inside the material".

Quando ainda há espaço, mas a fresa não cabe, a recusa informa o diâmetro da ferramenta e o sobremetal a deixar. Use uma ferramenta menor ou reduza o sobremetal somente se o trabalho permitir. Isso é diferente de um modelo que preenche todos os níveis, em que não há nada a desbastar.

Antes de gerar um 3D Pocket vertical, o CamCraft verifica se uma haste ou um porta-ferramenta mais largo alcançaria material em **Bottom of Part Z**. O contato também é recusado. A mensagem informa o nome da ferramenta e a faixa da haste ou do porta-ferramenta: eleve Bottom of Part Z ou use uma ferramenta de maior alcance. Essa verificação de profundidade é conservadora e não leva em conta o espaço lateral nem o material removido anteriormente, portanto um trabalho profundo pode ser recusado mesmo onde parece haver folga lateral.

O 3D Pocket aceita um ponto inicial e um ponto de saída. Cada nível desce no seu primeiro anel, no ponto mais próximo do ponto inicial. As linhas de Zigzag começam pela extremidade mais próxima dele. A operação termina no seu último anel, no ponto mais próximo do ponto de saída. Uma seleção impossível é recusada com uma mensagem que a identifica pelo nome. O Adaptive e o desbaste de sobras recusam as seleções, identificando-as pelo nome.

Um nível redondo no Adaptive recebe a espiral curta. O ruído de arredondamento do deslocamento no contorno não gera mais um plano três vezes mais longo do que deveria.

Uma operação de sobras (3D Pocket, Multi-Axis Rough, 2D Pocket de sobras ou 2D Adaptive) simula as operações anteriores em sua tarefa em segundo plano. A GUI e as chamadas MCP continuam respondendo enquanto a operação está sendo preparada.

Quando um passe recomeça dentro de um nível após um salto por Retract Z ou Clearance Z (por exemplo, do outro lado de uma ilha), o CamCraft verifica se um movimento de corte reto anterior, nessa profundidade ou abaixo dela, já passou sobre o ponto de reinício, para comprovar que o disco completo da ferramenta está livre (arcos não comprovam que o disco completo está livre). Se não for comprovado que o disco completo está livre e **Entry** não for **Plunge**, o CamCraft tenta estas descidas, em ordem, sem cruzar um movimento anterior nem mergulhar em material sólido: a própria **Entry** da operação (**Helix**, **Ramp** ou **Arc**) a partir do plano de corte acima; uma rampa em zigue-zague ao longo do passe (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); ou um mergulho reto (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Quando **Entry** é **Plunge** com uma ferramenta de corte central, ou quando se comprova que o disco completo está livre, o reinício mergulha sem nota.

Se a ferramenta estiver com **Centre cutting (may plunge into solid)** desativado, um reinício de passe dentro de um nível também verifica se movimentos de corte anteriores, nessa profundidade ou abaixo dela, limparam o núcleo da ferramenta (dentro de metade do raio da ferramenta, ou de um quarto do diâmetro da ferramenta, a partir do eixo de reinício). Quando o núcleo ainda está em sólido, o CamCraft tenta uma **Helix** (hélice) ou uma rampa em zigue-zague ao longo do primeiro corte e recusa a operação, identificando-a pelo nome, se nenhuma das duas couber (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Quando cortes anteriores limparam o núcleo, o CamCraft ainda tenta primeiro uma **Helix** ou **Ramp** limpa; se nenhuma das duas couber, ele não recusa a operação e mergulha sobre o núcleo já limpo, com a nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**As faces selecionadas limitam a limpeza.** Um 3D Pocket com uma seleção de faces limpa somente a projeção das faces selecionadas, encontradas como o 3D Finish as encontra e com um corte que a restringe à região de usinagem. Uma seleção que não pode limitar a limpeza é recusada, com uma mensagem que a identifica pelo nome, e não é interpretada como o modelo inteiro: nenhuma face, uma parede vista de perfil ao longo do eixo da ferramenta, seleções em vários modelos ou uma projeção fora da área de usinagem. Um 3D Pocket sem seleções, ou sobre a entidade inteira, limpa o modelo inteiro. Em um bolsão aberto para a borda da peça, o corte ultrapassa a borda aberta, como no 2D Pocket; um entalhe mais estreito que a ferramenta é recusado, com uma mensagem que o identifica pelo nome.

**Uma ferramenta sem corte central (uma fresa de faceamento).** O CamCraft entra em cada nível, nesta ordem: descendo no espaço livre, fora da peça, e depois entrando lateralmente em avanço; caso contrário, por uma rampa; nunca por um mergulho no metal. Um 3D Pocket do modelo inteiro entra em cada nível, com toda ferramenta desse tipo, por um mergulho no espaço livre fora da matéria-prima, nos planejamentos Adaptive e nos Offset rings e Waterline iniciados em **Outside**. **Stock to leave** alarga essa faixa livre, de modo que a entrada em um nível continua sendo feita pelo espaço livre quando se deixa sobremetal. Dentro de um nível, um reinício de passe depois de um levantamento primeiro desce na extremidade mais próxima, a até um diâmetro da ferramenta, de um corte reto anterior, onde o disco já está limpo, e entra em avanço a partir dali; onde nenhuma extremidade desse tipo é comprovada, vale a regra de entrada acima. Uma ligação de união ou de reinício nunca cruza um avanço já feito na profundidade do nível. A ferramenta também pode mergulhar onde as operações anteriores do mesmo programa (ou a etapa de sobra da própria operação, no seu passe grosso) já limparam tudo sob o disco dela; assim, uma fresa de faceamento que faz o acabamento depois de um desbaste mergulha direto onde o desbaste removeu a matéria-prima, em vez de descer em rampa desde o topo.

Nos níveis Offset rings e Waterline iniciados em **Outside**, um anel alcançado pelo espaço livre ao lado da matéria-prima é acessado pela lateral: a ferramenta desce no espaço livre ao lado da matéria-prima e entra em linha reta a partir da borda mais próxima da matéria-prima, em vez de usar uma rampa ou uma hélice. Esse movimento de entrada só é usado onde se comprova que está livre em relação a todo o contorno da matéria-prima e onde não cruza o corte do próprio nível; caso contrário, o anel mantém a entrada descrita acima. Os anéis desses níveis são pós-processados como arcos ajustados, e não como muitas linhas curtas.

Com **Entry positions (pre-drilled)** ativado, cada nível da sequência simples de níveis mergulha direto por um furo comprovado de uma operação de furação (Drill) anterior na mesma preparação; consulte [Entrada pré-furada](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Níveis Waterline de desbaste de bolsão 3D do CamCraft limpando a matéria-prima acima de uma superfície curva em forma de cúpula](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Casos de exemplo**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vista de passes de acabamento paralelos seguindo uma superfície curva.](../../../operation-paths.svg#Finish3D)

**Para:** acabamento de superfícies 3D com uma fresa esférica, com uma tolerância especificada. Um único tipo de operação reúne todos os padrões de acabamento; escolha o padrão conforme o terreno. Use-o depois que um 3D Pocket tiver feito o desbaste da peça.

**Seleções:** nenhuma é necessária; a trajetória cobre o modelo inteiro. Com as configurações de limite, a trajetória do modelo inteiro é recortada na área, e ela sai e torna a entrar pelo plano de distância de segurança.

**Do not touch** em **Geometry > Boundary > Boundaries** também protege faces do modelo ou cadeias de arestas no 3D Finish. Escolha **Pick protected**, selecione os itens, escolha **Done**, defina **Clearance** e depois pressione **Apply**. O CamCraft restringe a área de acabamento para que o conjunto completo da ferramenta (canais de corte, encabadouro e porta-ferramenta) fique afastado desde as profundidades de corte até o plano de distância de segurança. A distância de segurança se soma a um **Stock to leave** positivo. A verificação final inclui cortes, entradas, levantamentos e ligações em avanço rápido; uma trajetória insegura é recusada e não pode ser pós-processada. Os itens protegidos permanecem destacados enquanto a operação está selecionada.

| Aba | Configuração | Padrão |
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
| Passes | Passo lateral em regiões íngremes (somente Steep and shallow) | Auto |
| Passes | Esfera de referência (somente Pencil) | Nenhuma: todos os cantos côncavos |
| Avanços | Passe de limite primeiro (somente Parallel) | desativado |
| Avanços | Avanço no limite (com o passe de limite) | Auto: o avanço da operação |

**Boundary pass first** faz o corte de um passe ao longo da borda da varredura Parallel antes das linhas dela, com o avanço definido em **Boundary feed**. Cada linha começa então em material no qual o passe já fez o corte, de modo que ela retira apenas o seu passo lateral. O passe segue o retângulo em volta das linhas da varredura. Ele tem estes limites:

- Ele funciona somente com o padrão Parallel. Todos os outros padrões são recusados enquanto a caixa está marcada.
- Ele precisa de uma ferramenta de ponta esférica. Uma fresa de topo reto ou uma fresa toroidal é recusada enquanto a caixa está marcada.
- O retângulo precisa ser a borda da área em que as linhas fazem o corte. Uma área redonda ou em forma de L, ou uma direção que esteja girada em relação aos lados da área, é recusada: o passe deixaria uma parte da borda sem corte. A mensagem indica o ponto que o passe não alcança.
- Pontos de início e de saída são recusados enquanto a caixa está marcada.
- As configurações de limite, as faces selecionadas e os itens **Do not touch** recortam o passe como qualquer outro movimento. O passe não segue a borda que eles formam. Se eles fizerem um recorte na varredura, a operação é recusada enquanto a caixa está marcada: afrouxe essas restrições ou desmarque a caixa.

Desmarque a caixa para gerar a operação sem o passe.

**Chord tolerance** limita o erro quando as linhas e os arcos ajustados seguem o modelo. Ela é separada de **Cusp height**, que controla o espaçamento dos passes. A linha dessa configuração fica oculta em Pencil, Corner e Geodesic, que não a utilizam.

Nos padrões que acrescentam anéis nas paredes depois dos passes nas regiões rasas, **Passes > Steep flanks** tem como padrão **Waterlines**. Selecione **Leave uncut** (`waterlines: false`) para pular os anéis nos flancos com inclinação maior que 45°. A operação avisa que os flancos íngremes permanecem sem corte. Verifique o material restante antes da próxima operação. A geração recusa a operação se não houver nenhum corte em região rasa. Waterline, Blend e Morph exigem os anéis.

**Fill openings** fica em **Off** por padrão: a trajetória segue o modelo, com furos e tudo. Informe uma largura, e os furos fechados e bolsões em que um disco dessa largura não consegue entrar são cobertos com uma tampa na borda, de modo que os passes passam por cima deles e as paredes deles ficam sem corte. A tampa acompanha a superfície ao redor através da abertura, para que os passes continuem suaves sobre ela. Onde a borda é alta demais, larga demais ou tem pontos de menos para esse ajuste, a abertura fica com uma tampa plana, e a nota da trajetória informa quantas ficaram assim. A verificação de invasão da peça (gouge) continua usando o modelo real. Geodesic, Pencil e Corner não podem preencher aberturas e são recusados, com uma mensagem que os identifica pelo nome; desmarque **Fill openings** ou escolha outro padrão.

Com **Ramp ring entries** ativado, uma rampa de anel que não pode ser feita faz a operação ser recusada; ela não é substituída por um mergulho reto, porque nada comprova que o mergulho esteja livre do material restante. A mensagem de recusa informa a altura da rampa recusada ("ramp entry at z ... refused" (entrada em rampa em z ... recusada)). Use uma aproximação comprovadamente livre ou outra estratégia de acabamento.

**Gap link** (`gap_link`) escolhe como o 3D Finish atravessa um vão entre trechos de superfície. **Jump**, o padrão, mantém o salto com retirada. **Straight** tenta uma ligação em avanço nas alturas das pontas dos trechos e verifica a esfera varrida contra o modelo. Onde essa linha faria um corte no modelo, o CamCraft mantém a ligação Jump. Portanto, Straight não garante um avanço contínuo através de todos os vãos. Essa escolha se aplica aos trechos da varredura; os anéis geodésicos mantêm os saltos. Projetos mais antigos mantêm Jump.

Com **Hop below clearance (Retract Z)** ativado, uma ligação entre dois anéis no mesmo nível se desloca na altura de retirada. O CamCraft verifica essa ligação contra o modelo com a esfera varrida. Se a ligação fosse tocar o modelo, ela se desloca na altura da distância de segurança. Somente a altura dessa ligação muda. Uma ligação que não toca o modelo mantém a altura de retirada. A descida até o próximo anel é verificada a partir da altura que a ligação usa.

Com uma fresa esférica não há profundidade de corte fixa: os níveis descem 2 x sqrt(raio da ferramenta x Cusp height), de modo que a crista sob a esfera tem aproximadamente o valor de Cusp height (um pouco mais com um Cusp height grande).

**Fresa de topo reto ou fresa toroidal (somente Waterline).** Escolha o padrão Waterline e informe um valor de **Stepdown**. Cada nível, do Top ao Bottom, é cortado como laços completos ao redor da peça com movimentos retos, planejados com a forma da própria fresa, de modo que as áreas pouco inclinadas entre os níveis ficam com marcas de degraus. A ferramenta não se desloca em avanço rápido abaixo de 1 mm acima do topo do modelo e da matéria-prima, e a partir daí desce e sobe em avanço. Os níveis são planejados na malha importada e verificados contra ela, como os da fresa esférica: uma malha STEP padrão pode ficar até 0.005 mm para dentro da superfície verdadeira, de modo que uma trajetória livre da malha pode entrar até essa distância no CAD. O Verify verifica nesses cortes se há invasões na peça, usando a fresa real, e mede o material que eles deixam. As marcas de degraus entre os níveis aparecem como uma nota de crista e não retêm o pós-processamento, portanto um Waterline limpo é pós-processado. O material que sobra em um canto mais fechado que a fresa é indicado ("... mm left near move <n> where the flat or bull-nose cannot form the model") e retém o pós-processamento: use uma ferramenta cujo raio se ajuste ao canto. Todos os outros padrões recusam essas ferramentas, com uma mensagem que as identifica pelo nome. Para elas, também são recusados, com uma mensagem que os identifica pelo nome, Fill openings, entradas em rampa, ligações retas que atravessam vãos, uma tolerância de corda especificada, controles de área, faces selecionadas, itens 'Do not touch' e seleções de pontos de início ou de saída.

![Passes de acabamento paralelos 3D do CamCraft fluindo suavemente sobre uma cúpula esférica com uma fresa esférica](../../../images/guide/op-3d-finish-parallel.png)

Os padrões, na ordem da lista Pattern:

- **Waterline:** anéis em nível somente nas paredes.
- **Parallel**, **Parallel - multi**, **Scallop:** primeiro linhas sobre o terreno plano (ao longo de um eixo, dos dois eixos ou das diagonais), depois os anéis cuidam das paredes. **Ramp** é o Parallel com as entradas inclinadas sempre ativadas.
- **Radial**, **Spiral**, **Morphed spiral:** cordas que passam pelo centro, uma única curva que se enrola para dentro, ou essa curva espaçada conforme a inclinação sob ela.
- **Contour**, **Project:** laços concêntricos do contorno do modelo, ou o contorno levado até a superfície.
- **Steep and shallow:** os anéis ficam fora do terreno raso, e as paredes recebem seu próprio espaçamento (Steep stepover).
- **Blend:** as linhas ficam com o terreno plano e os anéis, com todos os trechos em terreno acima de 30 graus, de modo que a faixa até 45 graus é cortada por ambos e os degraus da fronteira são eliminados.
- **Flat:** somente os fundos.
- **Pencil**, **Corner:** ao longo de cada canto côncavo, limpando o que uma esfera de referência maior (Pencil) ou a esfera da própria operação (Corner) deixa ali.
- **Geodesic:** anéis que partem da borda aberta do modelo e avançam ao longo da superfície. Um sólido fechado não tem borda aberta e é recusado.
- **Morph:** os anéis waterline mais uma guia a meio caminho entre cada par de níveis.
- **Flow:** linhas que seguem a direção natural da própria superfície; em terreno sem direção natural, elas se tornam a varredura reta.

**Recusas comuns:** "3D Finish needs a ball-nose tool, '<tool>' is a ..."; "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose"; "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown"; "3D finish tolerance ... mm reaches the scallop ceiling"; "no surface reaches within one ball radius of the requested depths"; "... needs ... levels (cap ...): refine the spacing or the tolerance"; "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance"; "geodesic needs an open boundary to march from - this model is a closed shell"; "flat-area finishing found no floor flatter than one tolerance inside the programmed depths"; "pencil reference diameter ... does not exceed the op's ball".

O 3D Finish aceita um ponto inicial e um ponto de saída. Eles escolhem o canto da varredura Parallel onde o corte começa e onde o último passe dela termina. Uma seleção que a varredura não pode respeitar é recusada com uma mensagem que a identifica pelo nome. Um passe de acabamento que termina em uma parede pode fazer a retirada: a verificação não interpreta mais essa retirada como um avanço rápido dentro da peça.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vista de uma trajetória da ferramenta seguindo arestas expostas de um modelo 3D.](../../../operation-paths.svg#Deburr)

**Para:** quebrar arestas expostas do modelo com uma fresa de chanfrar: a borda de um modelo aberto ou um vinco convexo onde duas faces se encontram. O cone se apoia sobre a quebra. Escolha-o em vez do 2D Chamfer para uma quebra leve nas próprias arestas do modelo, em qualquer altura; escolha o 2D Chamfer para um chanfro com largura e ângulo especificados em arestas selecionadas.

**Seleções:** cadeias de arestas selecionam somente as arestas expostas nessas cadeias. Com um modelo inteiro, ou com seleções que não contêm nenhuma cadeia de arestas, o Deburr encontra as arestas automaticamente. Seleções de faces indicam o modelo; elas não limitam o percurso a essa face. As configurações de limite são recusadas: não há área a delimitar. O dimensionamento e o número de passes ficam em Geometry; não há uma aba Passes nem Lead in / Lead out separada.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Modo de quebra | Constant width (ou Constant depth) |
| Geometria | Largura da quebra | 0.5; exibido no modo Constant width |
| Geometria | Profundidade da quebra | 0.25; exibido no modo Constant depth |
| Geometria | Perfil da quebra | Chamfer (Round é recusado com a fresa de chanfrar atual) |
| Geometria | Número de passes | 1 (1 a 100) |
| Geometria | Ângulo mínimo de aresta | 40 graus para uma operação nova |
| Geometria | Pular furos redondos | desativado; diâmetros mínimo e máximo de furo opcionais |
| Geometria | Arestas inacessíveis | Skip with note (ou Refuse) |
| Alturas | Window Top Z / Window Bottom Z | topo do modelo / fundo do modelo |
| Avanços | Avanço / Avanço de mergulho | 1200 / 300 |

Em **Geometry**, **Constant width** mantém a **largura de corda** do chanfro através da aresta. **Constant depth** mantém a profundidade perpendicular da aresta original até a face do chanfro. Nenhum dos dois é um deslocamento Z direto da ponta da ferramenta: o CamCraft encontra os contatos do cone com as duas faces adjacentes. Uma borda aberta usa uma segunda face virtual ortogonal. Uma face sem um contato válido do cone é recusada, em vez de receber um corte aproximado.

Por exemplo, uma corda de 0.5 mm em uma aresta de 90 graus tem uma profundidade de quebra perpendicular de 0.25 mm. Defina **Number of passes** como 2 para chegar a essa quebra em duas etapas de mesmo tamanho, do raso até o tamanho total. Cada passe faz a retirada até o plano de segurança antes de entrar novamente. **Constant width** pula as cunhas mais agudas que 30 graus; **Constant depth** pula as cunhas mais abertas que 150 graus. As notas da trajetória informam essas arestas puladas.

Os planos **Window Top Z / Window Bottom Z** limitam a ponta da ferramenta, não a aresta em si. Uma aresta que sai da janela é aparada ao longo da própria linha. Cada passe precisa caber: "a pass leaves the tip window" (um passe sai da janela da ponta) significa que é preciso alargar a janela ou usar menos passes. **Round** continua indisponível com uma fresa de chanfrar de cone em ponta viva: "a Round break profile needs a ball-tipped cutter" (um perfil de quebra Round precisa de uma fresa de ponta esférica); escolha **Chamfer**.

**Mudança incompatível no formato de arquivo:** a versão 76 do formato de projeto armazena o novo dimensionamento da quebra. Ao carregar um Deburr da versão 75 ou anterior, a largura antiga dele é multiplicada por sqrt(2), o que converte o recuo antigo em largura de corda em uma aresta de 90 graus, e é selecionado um passe Chamfer em Constant width. Por exemplo, uma largura antiga de 0.5 mm passa a ser de cerca de 0.7071 mm. Compilações mais antigas não conseguem ler o formato de projeto mais novo; guarde uma cópia mais antiga, se necessário, e gere novamente o Deburr para verificar os contatos reais dele com as faces antes de pós-processar.

Em Geometry, **Exclude the picked edges** adiciona as cadeias de arestas selecionadas à lista de excluídas. As arestas excluídas permanecem vivas, inclusive quando também são selecionadas para corte. Uma cadeia excluída que esteja ausente é recusada com uma mensagem que a identifica pelo nome.

O ângulo mínimo de aresta remove do conjunto automático de arestas os vincos convexos rasos. O filtro de furos deixa intactas as bordas de furos redondos reconhecidos dentro da faixa de diâmetros informada. Esses dois filtros não removem uma aresta selecionada explicitamente. Cada grupo pulado gera uma nota da trajetória da ferramenta. Arquivos mais antigos sem ângulo mínimo mantêm zero graus, de modo que o conjunto automático de arestas deles permanece inalterado. Uma seleção armazenada de cadeias de arestas agora corta somente essas arestas e precisa ser gerada novamente uma vez.

**Unreachable edges** define o tratamento das arestas mais íngremes do que o cone consegue alcançar. **Skip with note** deixa essas arestas como estão e informa a quantidade pulada. **Refuse** interrompe a geração, informa a quantidade e não deixa nenhuma trajetória da ferramenta. Arestas fora da janela de altura não contam. Leia as notas antes de pós-processar.

**Recusas comuns:** "Deburr rides its cone over the edge - it needs a chamfer mill"; "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute"; "deburr found no exposed edge inside the programmed window"; "deburr clearance plane below the window top - the plunge would start inside the cut".

O Deburr aceita um ponto inicial e um ponto de saída. A cadeia mais próxima do ponto inicial é cortada primeiro, a partir da extremidade mais próxima dela. A cadeia mais próxima do ponto de saída é cortada por último. Uma seleção impossível é recusada com uma mensagem que a identifica pelo nome. Isso inclui um ponto inicial e um ponto de saída em uma mesma cadeia enquanto restam outras cadeias.

## Em um modelo de fidelidade reduzida

Um modelo STEP importado de forma mais grosseira do que o importador promete é marcado como de fidelidade reduzida. O 3D Pocket (operação de bolsão) e o 3D Finish ainda são verificados contra ele, com as tolerâncias apertadas na medida em que ele é mais grosseiro: mais rigorosas, nunca mais folgadas. Quando o excesso consome uma tolerância inteira (no 3D Finish, a sua própria Cusp height), o pós-processador recusa a operação: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (o modelo foi importado de forma grosseira demais para ser verificado; importe-o novamente com um limite maior de facetas STEP). As verificações do Deburr ainda não leem o excesso, por isso ele é recusado em qualquer modelo de fidelidade reduzida: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (este tipo de operação não pode ser verificado contra ele; importe-o novamente com um limite maior de facetas STEP).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
