+++
title = "Eletroerosão a fio e por penetração"
description = "As operações Wire Contour (contorno a fio), Sinker Burn e Sinker Side Burn: a máquina de EDM e as condições de que necessitam, as suas definições e valores predefinidos, e as recusas que é mais provável encontrar."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência para os tipos de EDM da faixa de [operações](@/guide/operations/_index.md): **Wire Contour**, o único tipo do grupo **Wire EDM**, e **Sinker Burn** e **Sinker Side Burn** (com a legenda **Side Burn**), os dois tipos do grupo **Sinker EDM**. Para os próprios separadores e o que um clique seleciona, consulte essa página; para o que significa uma recusa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos são em mm (polegadas num documento em polegadas); os avanços são em mm/min. Os tipos a fio vêm primeiro; os tipos por penetração vêm a partir de [Eletroerosão por penetração](#sinker-edm).

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Máquina de eletroerosão a fio: a máquina, o fio e o pós-processador

**Uma máquina de eletroerosão a fio.** A operação Wire Contour (contorno a fio) necessita de uma preparação cujo ficheiro de máquina declare o tipo `wire_edm`. A biblioteca inclui a **Sodick ALC400G**; o deslocamento dos eixos e o limite de conicidade estão indicados. Traz também um conjunto inicial de exemplo: três condições, alturas das guias e enfiamento automático do fio (consulte **Condições** abaixo). Os exemplos permitem que uma primeira operação Wire Contour seja gerada e pós-processada. Não são valores da Sodick: substitua-os antes de cortar. Para outra máquina, forneça um ficheiro com os dados dessa máquina (as chaves estão em [Tipos de máquina](@/guide/check-and-post/machines.md)). O grupo **Wire EDM** da faixa só aparece quando está montada uma máquina desse tipo. Em qualquer outra máquina, a operação é recusada ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" (uma operação Wire Contour é um trabalho de eletroerosão a fio; a máquina da preparação é de outro tipo; monte primeiro uma máquina de eletroerosão a fio)), e uma máquina de eletroerosão a fio, por sua vez, não aceita nenhum outro tipo ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" (uma máquina de eletroerosão a fio só corta operações de eletroerosão a fio (uma Wire Contour))).

**Nenhuma ferramenta da biblioteca.** O fio não é uma ferramenta da biblioteca de ferramentas: o seu diâmetro e a folga de faísca vêm da **condição** de EDM da máquina, a única fonte para ambos. Uma operação que indique uma ferramenta é recusada ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (uma operação de contorno a fio não monta nenhuma ferramenta da biblioteca; o fio é a condição de EDM da máquina; deixe a ferramenta vazia)).

**Condições.** O ficheiro de máquina lista as suas condições em `edm.conditions`, cada uma com um `id` e, para um corte a fio, um `gap` (por lado) e um `wire_diameter`, retirados do manual da sua máquina. O CamCraft lê apenas esses dois números; a potência e a lavagem ficam a cargo do comando, que as escolhe pelo id da condição.

O ficheiro **Sodick ALC400G** traz três condições de exemplo para um fio de 0.25 mm: `C110` (desbaste, folga 0.04 mm), `C120` (repasse, folga 0.02 mm) e `C130` (acabamento, folga 0.01 mm). Cada uma tem a nota "EXAMPLE - not a Sodick figure" (exemplo, não é um valor da Sodick). O ficheiro também indica alturas de guia de exemplo (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) e `edm.awt: true`, pelo que o pós-processador Sodick escreve T91 / T90. Para substituir os exemplos:

1. Copie `sodick-alc400g.mch` e dê à cópia um nome de modelo próprio.
2. Em `edm.conditions`, escreva uma linha para cada condição da tabela do seu comando: o respetivo número C como `id`, a folga de faísca por lado como `gap` e o fio como `wire_diameter`.
3. Elimine as linhas de exemplo que a sua tabela não tem.
4. Defina `edm.lower_guide_z` e `edm.upper_guide_z` com as alturas das suas guias. Defina `edm.awt` como `false` se a sua máquina não tiver enfiamento automático do fio.
5. Monte a cópia na preparação. Uma operação que indique um id de exemplo removido é recusada, com uma mensagem que identifica esse id pelo nome.

**Pós-processamento e verificações.** Os pós-processadores integrados **Generic ISO Wire EDM** e **Sodick Wire EDM (Mark 21)** servem as máquinas de eletroerosão a fio. Um pós-processador `.cps` do utilizador pode declarar `wireEdm = true`; o respetivo manifesto e a sua compatibilidade com a máquina são verificados antes do pós-processamento. Consulte [Pós-processamento](@/guide/check-and-post/posting.md). Os códigos e as condições de EDM da máquina têm de provir do manual do comando real. O programa verifica a largura do corte do fio, o perfil, o ponto de enfiamento, o plano de libertação e os limites indicados da máquina. O Simulate não remove matéria-prima no trabalho a fio: quem o avalia são as verificações do fio.

O pós-processador Sodick suporta apenas cortes verticais de 2 eixos. Recusa conicidade, perfis de 4 eixos, movimentos com palavra de ângulo não suportados e deslocamentos no comando por G41/G42 com registo H, citando o nome da operação. O CamCraft verifica a trajetória do centro do fio que gera, não um deslocamento escolhido separadamente no comando. Não são suportados deslocamentos de repasse na mesma trajetória. Quando a máquina a fio indica o seu **Tank** (submerso ou não submerso) e a **Flushing** (alta ou baixa) no editor de máquina, o pós-processador Sodick escreve T94 / T89 e T84 / T85 após cada enfiamento, antes da palavra de condição; se não forem indicados, não são programados e são definidos no comando. As palavras de enchimento do tanque, drenagem, bomba de lavagem e acionamento do fio nunca são escritas. A saída para Sodick continua sem verificação num comando real.

<a id="wire-contour"></a>

## Contorno a fio

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vista de cima do deslocamento do fio a partir de um furo inicial em torno de um perfil de matriz.](../../../operation-paths.svg#WireContour)

**Para:** cortar um perfil através da peça com um fio vertical ou inclinado em conicidade. Uma **matriz** mantém a abertura (o fio corre por dentro do perfil e o miolo cai); um **punção** mantém a peça (o fio corre por fora dele). O corte começa num furo inicial, segue em linha reta até à trajetória, dá uma volta ao perfil no sentido contrário ao dos ponteiros do relógio e sai pelo mesmo caminho por onde veio.

**Seleção:** o único perfil fechado a cortar, no separador Geometry. Sem seleção, a operação corta a silhueta passante do modelo, que tem então de ser um único contorno. Um corte de separação aberto utiliza um único troço aberto que alcança a borda da matéria-prima nas duas extremidades e o lado **Left** ou **Right**. **Run-out clearance** indica a que distância o ponto de enfiamento e a saída do troço ficam para além da matéria-prima.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Lado | Die - o fio corre por dentro do perfil; ou Punch - o fio corre por fora do perfil |
| Geometria | Furo inicial indicado | desativado |
| Geometria | Furo inicial X / Furo inicial Y | 0 / 0 ao assinalar pela primeira vez |
| Geometria | Cantos interiores vivos no raio do fio | desativado por predefinição |
| Geometria | Ângulo de conicidade | 0 graus (vertical) |
| Geometria | 4 eixos (perfis superior e inferior) | desativado |
| Alturas | Topo da peça | topo do modelo |
| Alturas | Fundo da peça | fundo do modelo |
| Passes | Condição | (nenhuma escolhida) |

Não há separador Lead in / Lead out (entrada / saída do contorno) nem separador Feeds: a entrada é a linha reta a partir do furo inicial, e o gerador do comando define o avanço de corte a partir da condição.

**Largura do corte.** A trajetória é o centro do fio: fica afastada do perfil pelo raio do fio + a folga de faísca, do lado que indicar. O lado nunca é deduzido a partir da geometria. As notas da trajetória gerada indicam o lado, o deslocamento e as suas duas parcelas, a largura do corte (o dobro do deslocamento) e o furo inicial.

**Correção.** A operação Wire Contour (contorno a fio) tem um modo de correção: computador, comando ou desgaste. Com a correção por computador, o pós-processador escreve a trajetória do centro do fio. Com a correção no comando, um pós-processador que a suporte (o pós-processador Sodick LN2W) escreve o contorno da peça e deixa o comando aplicar o deslocamento do fio com G41 / G42. As regras do fio continuam a avaliar a trajetória do centro do fio em cada modo. Um pós-processador que não consegue escrever o deslocamento no comando recusa-o, com uma mensagem que o indica pelo nome.

**Alcance das guias.** Uma peça cuja origem está no fundo da peça é pós-processada quando a guia inferior está em Z0. A verificação do alcance das guias não interpreta o arredondamento de vírgula flutuante como uma folga, e as respetivas mensagens nunca mostram "-0.000".

**Furo inicial.** Introduza o X e o Y do furo; este não é selecionado na área de visualização. Para uma matriz, é um furo no miolo, por dentro do perfil; para um punção, é um furo ou a borda da matéria-prima por fora do perfil. Em ambos os casos, tem de ficar afastado do perfil mais do que o deslocamento da largura do corte.

**Heights.** Um passe através da peça. O perfil é lido no topo, e a trajetória é programada no plano inferior; o fundo tem de ficar abaixo do topo.

**Condition.** A lista Condition apresenta as condições indicadas pela máquina montada. Uma condição que a máquina deixou de indicar continua a ser apresentada como "... (not stated by the machine)" (não indicada pela máquina) até escolher outra.

**Passes e libertação.** **Add skim** adiciona um passe após o corte de desbaste. Escolha, para cada repasse, a condição, a opção de inversão e a ordem na lista. Utilize os botões de mover e remover para alterar essa ordem. Os repasses não podem ser combinados com conicidade, 4 eixos, pontes de fixação ou queima total. **Freed piece captured** declara que um coletor, um íman ou uma retenção da máquina apanha a peça solta. Em alternativa, **Hold with tabs** exige quantidade, largura e posições no perfil explícitas, além de **Tab cut-off condition** (condição de separação das pontes). **Burn out the pocket (no core)** remove o interior com anéis deslocados; **Wall clearance** tem de ser, no mínimo, igual ao deslocamento da largura do corte. Um plano de libertação incompleto é recusado.

**Closing overlap** (perfis fechados) prolonga o corte para além da emenda no comprimento indicado, antes da saída do contorno, para que não fique qualquer marca no início. Um passe de repasse utiliza a mesma sobreposição. É recusada com pontes de fixação, num troço aberto e com um comprimento negativo. Num troço aberto, o lado **Centre** corta uma fenda ao longo da linha do troço: a largura do corte queima os dois lados e nenhum lado é preservado. Os passes de repasse também funcionam em troços abertos. Cada repasse volta a entrar vindo de fora do material, na extremidade inicial do troço. Um repasse invertido num troço aberto é recusado com uma mensagem que o indica pelo nome.

**Conicidade.** Um **Taper angle** positivo alarga o perfil para baixo a partir do plano superior; um negativo estreita-o. A máquina tem de declarar uma conicidade máxima. A definição de uma conicidade diferente de zero é recusada em Apply se `edm.max_taper_deg` estiver em falta, se o ângulo ultrapassar esse valor ou se uma máquina U/V não tiver planos das guias. As máquinas U/V utilizam a geometria das suas guias. Já os comandos com palavra de ângulo necessitam de um sentido explícito do ângulo positivo e de uma regra de canto em `edm.taper_angle`, além dos códigos de conicidade. O CamCraft modela as regras de canto `mitre` e `cone`. Uma entrada em cone que encontre um canto é recusada; desloque o furo inicial. Um comando com palavra de ângulo não pode fazer o corte de perfis superior e inferior diferentes.

**Perfis em 4 eixos.** Escolha um perfil superior no plano superior e um perfil inferior no plano inferior. Escolha o emparelhamento por comprimento de arco ou **By sync points** e defina **Twist tolerance**. Os pares de sincronização podem ser introduzidos manualmente ou recolhidos com **Pick sync points in the viewport**: clique num vértice do perfil superior e depois num vértice do perfil inferior. **Apply** guarda os pares. Um leque pode manter uma extremidade parada enquanto a outra percorre um troço. Pares em ordem cruzada, geratrizes idênticas e uma volta completa ambígua numa das extremidades são recusados. Os troços abertos separados não são unidos num perfil; selecione uma face ou uma única cadeia fechada de arestas.

Onde os dois perfis rodam um em relação ao outro, um fio reto não pode assentar sobre a superfície entre eles: fica afastado até ao valor da tolerância de torção. **Stand off** indica onde. **Only where the surface twists** (a predefinição) corta todos os troços retos à medida e afasta o fio apenas na torção. **The same all round** afasta todos os troços tanto quanto o pior deles necessita. Uma torção que necessite de mais do que a tolerância é recusada no local onde ocorre.

**Verify tolerance.** A verificação antes do pós-processamento lê as facetas do modelo. As facetas de um modelo gerado por loft ficam para além da sua superfície real até ao valor da tolerância de corda com que o modelo foi facetado, pelo que um corte correto em 4 eixos pode surgir como uma invasão da peça de alguns micrómetros. Indique essa tolerância no campo **Verify tolerance** do corte: a verificação permite então que a largura do corte entre nas facetas nesse valor e não mais, e o relatório indica a leitura mais profunda que deixou passar. 0 (a predefinição) verifica as facetas tal como estão. Uma invasão da peça é sempre recusada com a leitura mais profunda a qualquer altura, para que possa ver se a tolerância do modelo a explica. O valor tem de ser inferior ao deslocamento da largura do corte e, no máximo, 0.25 mm.

Um corte com um **Taper angle** é avaliado segundo a tolerância de corda garantida pelo próprio importador, 0.005 mm. Um modelo importado com fidelidade reduzida nunca alarga essa tolerância: um modelo grosseiro torna a verificação mais rigorosa, não menos. Um modelo cuja precisão o CamCraft não conhece (um projeto guardado antes de o CamCraft registar a fidelidade da malha) é recusado com uma mensagem que indica o nome do modelo; importe-o novamente para que a verificação tenha uma precisão conhecida.

**Cantos interiores.** Em **Geometry**, **Sharp inside corners at the wire radius** está desativado por predefinição: um canto, uma ranhura ou um estreitamento que a largura do corte não consiga alcançar é recusado. Ative-o apenas quando o raio de canto do próprio fio for aceitável. A trajetória mantém o raio do fio + a folga de faísca num canto interior vivo, e as respetivas notas indicam a maior sobra não cortada e a sua localização. Por exemplo, um fio de 0.25 mm com uma folga de faísca de 0.02 mm deixa um raio de canto de 0.145 mm. Esta permissão aceita cantos vivos de 60 graus ou mais; não aceita ranhuras estreitas arbitrárias nem cantos agudos arbitrários. Uma recusa com a mensagem "even with sharp inside corners stated" (mesmo com cantos interiores vivos declarados) significa que a sobra ultrapassa esse raio do fio + folga. Abra o canto para pelo menos 60 graus, arredonde-o no modelo ou escolha uma condição com um fio mais fino.

A nota também indica os entalhes estreitos: um entalhe pouco profundo ou uma ranhura mais estreitos que o dobro do raio do fio + folga ficam por cortar, e a nota indica-o com essa largura. Com passes de repassagem, a nota indica o que o último passe deixa, porque nenhum passe fica mais próximo do perfil do que o último; termina com "(after the last pass, skim N)" (após o último passe, a repassagem N) e substitui a nota do passe de desbaste.

<a id="agie-wire-edm-agievision"></a>

## Máquina de eletroerosão a fio Agie (AgieVision)

Monte a **AGIECUT Classic 2S (template)** e configure-a para a máquina instalada. Nas definições **EDM** da máquina, adicione a condição de desbaste `AGIE_QN2` para aço para ferramentas de trabalho a frio (material 0001) e fio Berco Cut de 0.25 mm. Defina a folga de pré-visualização como 0.005 mm. Utilize matéria-prima retangular dentro do curso XY de 350 × 250 mm, com a primeira origem de trabalho, sem rotação, no topo da matéria-prima. A folga de pré-visualização posiciona o fio no CamCraft. O comando utiliza a sua própria tecnologia para compensar o contorno nominal.

Gere um **Wire Contour** vertical e selecione **Máquina de eletroerosão a fio Agie (AgieVision)** em **Post**. Escolha **One program** e um novo diretório de trabalho. Defina **Separation cut length (mm)** como 1.0 para cortes fechados e 0 para um corte de separação aberto. O trabalho abre com zero passos de erosão. Mantenha juntos os respetivos ficheiros ISO, SBR e SBL. Reveja a qualidade efetiva e atribua no comando a tecnologia TECCUT correspondente. Verifique o ponto zero real, o curso e as compensações em FORMALCHECK e GRAFICHECK antes de cortar. Nos cortes fechados, verifique a separação e o apoio de cada peça libertada.

### Espessura da matéria-prima e compensações QN2

Para um punção modelado, o QN2 aceita as espessuras medidas de matéria-prima indicadas abaixo. A matriz, o corte de separação reto, o grupo de dois punções e o punção de arcos em DXF exigem, cada um, matéria-prima de 20 mm. As cotas na tabela estão em milímetros.

| Espessura da matéria-prima | Desbaste | Repasse 1 | Repasse 2 | Repasse 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

O CamCraft utiliza a compensação de desbaste medida para a espessura selecionada para verificar os cantos. A margem de face reta inclui o raio do fio e é arredondada para cima, para 0.4 mm, nestas espessuras. Cantos exteriores vivos podem exigir mais espaço. O pós-processador recusa espessuras que não constem da tabela.

### Punção modelado com cantos interiores

Utilize um único sólido fechado e vertical, com extremidades planas nos planos da matéria-prima. Selecione o punção completo e defina **Side** como **Punch**. Confirme **Freed piece captured**. Coloque o furo completo de 2 mm para enfiamento do fio no desperdício, dentro da matéria-prima. A entrada perpendicular precisa de pelo menos 3 mm a partir do furo e de pelo menos 3 mm de face reta de cada lado do ponto de entrada.

Um entalhe voltado para dentro pode ser aceite se a compensação de desbaste alcançar cada canto nominal com uma tolerância de 0.002 mm. O CamCraft também verifica se cada segmento comporta as respetivas junções de canto e se o fio, ao longo do seu movimento, não toca em faces não adjacentes. Recusa um entalhe demasiado apertado ou um punção sem uma entrada desimpedida a partir de uma face exterior.

### Abertura passante convexa

Em **Geometry**, selecione todo o rebordo superior de uma única abertura passante convexa numa chapa grossa vertical de 20 mm e defina **Side** como **Die**. Confirme **Freed piece captured** quando a fixação da peça segurar o miolo. O CamCraft verifica o rebordo selecionado em relação à abertura em toda a altura e recusa um fundo cego, um rebordo incompleto ou a aresta exterior da chapa grossa.

Coloque o furo completo de 2 mm para enfiamento do fio dentro da abertura. A entrada deve alcançar uma parede reta a partir do interior da abertura sem tocar nas outras paredes. O CamCraft verifica a chapa grossa retida e o alcance nos cantos com a compensação de desbaste de 0.245 mm. Um canto a esquadria não passa na verificação de alcance. O trabalho indica o lado da matriz, pelo que o comando compensa para o interior da abertura.

### Corte de separação reto aberto

Em **Geometry**, selecione uma aresta reta, paralela a X ou Y, do sólido retido de altura total, que alcance faces opostas da matéria-prima de 20 mm. Escolha **Left** ou **Right** para colocar a largura do corte no lado do desperdício e desmarque **Start hole stated**. Defina **Run-out clearance** como, no máximo, 3.6 mm.

Em **Passes**, confirme **Both pieces clamped through all passes** e **Stock centered in installed XY travel**. O pós-processador prolonga o corte 4 mm para fora do material em cada extremidade e coloca pontos de entrada e de saída separados, 3 mm na direção do lado do desperdício. Verifica os cantos da matéria-prima e o curso com a compensação de desbaste e o raio do fio. A preparação regista o lado escolhido e os dois pontos finais fora do material, com separação zero.

### Dois punções num trabalho

Utilize duas operações **Wire Contour** na mesma matéria-prima de 20 mm e na mesma preparação. Selecione um punção completo diferente para cada operação. Utilize o mesmo fio e a mesma condição QN2. Indique o furo de enfiamento do fio e confirme a captura de cada punção. As áreas de corte têm de ter um espaço livre entre si ao longo de X ou Y. Cada área inclui o punção, o respetivo furo e a respetiva entrada, o canto de desbaste mais afastado e o raio do fio. O CamCraft recusa o trabalho inteiro se não for possível separar as áreas ao longo de nenhum dos dois eixos.

Utilize um nome de trabalho com até sete letras maiúsculas ou dígitos, começado por uma letra. O trabalho tem dois objetos ISO, um SBR e um SBL. No comando, para cada objeto de maquinação (work) do trabalho, atribua a tecnologia e verifique a sequência de libertação.

### Punção circular ou em forma de pista (racetrack) a partir de DXF

Importe um DXF, posicione-o no topo da matéria-prima e selecione uma cadeia fechada em **Geometry** para um **Punch** vertical com a peça capturada. Utilize matéria-prima de 20 mm e QN2. Um círculo precisa de um raio de 6 a 15 mm e de uma entrada radial horizontal ou vertical. Uma pista precisa de dois semicírculos tangentes iguais e de dois lados retos paralelos a X ou Y, cada um com pelo menos 6 mm de comprimento. Posicione o furo a pelo menos 3 mm do perfil e entre na pista por um lado reto, com pelo menos 3 mm de parede reta de cada lado da entrada.

O pós-processador exige centros, raios e pontos finais na grelha ISO de cinco casas decimais. Verifica se o corte de desbaste passa livre do resto do desenho e permanece dentro da matéria-prima. A pré-visualização utiliza um polígono em torno dos arcos. O objeto ISO AgieVision escreve arcos `G03` nominais no sentido anti-horário, com centros `I` e `J` incrementais.

### Pedir CCB035 para um punção

Para um punção de polígono fechado em aço de 20 mm com fio Berco Cut de 0.25 mm, adicione a condição de desbaste `AGIE_BERCO_RA035` com a mesma folga de pré-visualização de 0.005 mm e selecione-a em **Passes**. O trabalho pede **CCB035** com Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm e a opção de velocidade ativada. Abre com zero passos de erosão. Outras espessuras, aberturas de matriz, cortes de separação abertos, grupos de punções e punções de arcos DXF são recusados com esta condição.

Antes de atribuir a tecnologia, verifique se o TECCUT mostra `TYPE:VS` e pré-seleciona `estbca25nsn060b035020`. Verifique as cinco compensações por esta ordem: 0.234, 0.189, 0.154, 0.139 e 0.129 mm. O CamCraft utiliza a primeira compensação nas suas verificações de folga do desbaste. Pare se a tecnologia ou as compensações forem diferentes. Ra 0.35 µm é um acabamento de superfície pedido.

### Solicitar o Cobra Cut D 0.25 mm para um punção de 40 mm

Para um punção de polígono fechado em aço de 40 mm com fio Cobra Cut D de 0.25 mm, adicione a condição de desbaste `AGIE_COBRA_RA030` (qualidade **CCD030**, Ra 0.30 µm, 4 passes) ou `AGIE_COBRA_RA070` (qualidade **CCD070**, Ra 0.70 µm, 3 passes) com a mesma folga de pré-visualização de 0.005 mm. Tanto o objeto da peça (piece) como o objeto de maquinação (work) definem o fio Cobra. Verifique as compensações por esta ordem: 0.250, 0.170, 0.145 e 0.135 mm para CCD030; 0.245, 0.165 e 0.140 mm para CCD070. Outras espessuras, aberturas de matriz, cortes de separação abertos, grupos de punções e punções de arcos DXF são recusados com estas condições.

### Inspeção nominal na Classic Cut 2S

Utilize **Setup → Post → Agie nominal inspection** para criar uma preparação de inspeção a partir de uma abertura DXF fechada. Utilize uma matéria-prima de referência de 10 mm, com o ponto zero Z da peça no topo, e uma ferramenta de fio de 0.25 mm. Especifique o centro de um furo de enfiamento de 3 mm que caiba inteiramente dentro da abertura. Selecione a operação guardada e utilize **Export Agie inspection setup**.

A exportação AgieVision contém a geometria nominal e zero passos de trabalho. Utilize-a para inspecionar a geometria no comando. Consulte o [procedimento de exportação para inspeção](@/guide/automate/mcp.md#agie-nominal-inspection) para ver os comandos de CLI e MCP e as mensagens de verificação do comando.

## Recusas do Wire Contour

Em **Apply** ou na criação, sobre a condição:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (uma operação de contorno a fio precisa de uma máquina de eletroerosão a fio montada na sua preparação - as condições EDM da máquina indicam o diâmetro do fio e a folga de faiscagem);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (a operação de contorno a fio não indica nenhuma condição EDM - escolha uma das condições da máquina) - escolha uma no separador Passes; "it states none - add edm.conditions to the machine file" significa que o ficheiro da máquina não apresenta nenhuma;
- "machine ... states no EDM condition \"...\" (it states ...)" - o ID não está no ficheiro da máquina;
- "machine ...: EDM condition \"...\" states no gap" (ou "no wire_diameter") - adicione a essa condição o número em falta.

Em **Generate**, sobre a geometria e o furo inicial (cada uma começa por "wire contour:", ou seja, contorno a fio):

- "no profile to cut" (nenhum perfil para corte);
- Um perfil aberto com o lado Die ou Punch: utilize Left ou Right para um corte aberto suportado. Vários perfis fechados precisam de operações e pontos de partida separados.
- "the profile crosses itself - a wire path cannot cross its own kerf" (o perfil cruza-se consigo próprio - a trajetória do fio não pode cruzar a sua própria largura do corte);
- Um perfil sem área, ou um estrangulamento, ranhura ou canto interior mais apertado do que a largura do corte permite: corrija o perfil ou utilize uma condição com um fio mais fino.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (não foi indicado nenhum furo inicial - o corte de um perfil fechado começa num ponto de enfiamento; o fio não pode ser enfiado através de material maciço) - assinale **Start hole stated** e indique X e Y;
- Um furo inicial sobre a trajetória ou dentro do deslocamento da largura do corte: afaste o furo do perfil. Numa matriz, o fio é enfiado dentro do retalho interior; num punção, fora da peça que se mantém.
- "the workpiece's bottom (...) does not stand below its top (...)" (a base da peça não está abaixo do seu topo).

Pode clicar numa mensagem que indica um local para o enquadrar. Para outras mensagens, consulte [Resolução de problemas](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Eletroerosão por penetração

Uma máquina de eletroerosão por penetração (die-sink) erode uma cavidade ao avançar um elétrodo conformado para baixo, em Z, na peça de trabalho; a face do elétrodo é copiada na peça, maior na medida de uma folga de faísca. O CamCraft inclui dois tipos de operação por penetração: **Sinker Burn**, um mergulho até à profundidade (com uma órbita opcional no fundo), e **Sinker Side Burn**, o mesmo mergulho seguido de um movimento lateral que empurra uma parede para fora.

**Uma máquina de eletroerosão por penetração.** Os dois tipos precisam de uma preparação cujo ficheiro de máquina declare o tipo `sinker_edm`, e esse ficheiro tem de indicar um eixo Z ("Z axis: required for a sinker EDM machine"). Não é fornecido nenhum ficheiro de máquina de penetração. O grupo **Sinker EDM** do friso só aparece quando está montada uma máquina deste tipo. Em qualquer outra máquina, a operação é recusada ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), e uma máquina de eletroerosão por penetração não aceita qualquer trabalho de fresagem, torneamento, plasma ou fio.

**O elétrodo é uma ferramenta da biblioteca.** Ao contrário do fio, o elétrodo é uma ferramenta do tipo **Sinker electrode** na biblioteca de ferramentas. A sua face pode ser um bloco retangular de cantos vivos ou um contorno fechado extrudido ao longo de Z. O comando MCP `electrode_from_faces` deriva um elétrodo a partir das faces de uma cavidade, incluindo bolsões arredondados, formas em L e retângulos rodados. Utilize `list_features` para identificar o fundo nivelado e todas as paredes verticais planas. Forneça essas seleções, um `undersize` ou um id de `condition` da máquina (não ambos), o `stub` do suporte e o deslocamento de `pickup`. Um raio de `orbit` opcional também reduz o contorno do elétrodo. A verificação da erosão aplica a folga de faísca da condição à face derivada. Na página da ferramenta:

| Campo da ferramenta | Significado |
|---|---|
| Tamanho X do elétrodo | o tamanho da face de erosão ao longo de X |
| Tamanho Y do elétrodo | o tamanho da face de erosão ao longo de Y |
| Comprimento da ranhura | o comprimento do elétrodo abaixo do suporte: a maior profundidade que pode erodir sem enterrar o suporte |
| Comprimento do encabadouro | o deslocamento de pickup, da face superior do elétrodo até ao pickup a partir do qual o comando o mede |

Num elétrodo de corpo, X e Y são as extensões do contorno. O projeto e a biblioteca de ferramentas conservam esse contorno; a alteração de um tamanho sem um contorno correspondente é recusada. A pré-visualização da ferramenta continua retangular e, por isso, não mostra a secção transversal real do corpo.

Um elétrodo não faz rodar nenhum fuso, por isso o seu rpm é 0 e não tem raio de canto. A ferramenta é recusada quando indica o contrário:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (um elétrodo de penetração não faz rodar nenhum fuso - o seu rpm tem de ser zero);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (um elétrodo de penetração indica o seu tamanho Y na largura; o seu diâmetro é o tamanho X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (a face de um elétrodo de penetração tem cantos vivos - um raio de canto não é modelado).

Uma operação de penetração monta apenas um elétrodo de penetração, e nenhum outro tipo de operação o monta: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (não há nenhum elétrodo de penetração nas ferramentas - uma operação Sinker Burn faz o corte com um; adicione-o à biblioteca de ferramentas), ou "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (uma operação Sinker Burn faz o corte com um elétrodo de penetração).

**Condições.** O ficheiro da máquina lista as suas condições em `edm.conditions`, como no caso de uma máquina de eletroerosão a fio. Uma condição de penetração indica um `gap` (a folga de faísca por lado, acima de 0 e no máximo 0.5 mm) e pode indicar um `undersize` (a submedida do elétrodo por lado que requer, no máximo 1 mm e não inferior à folga); nunca indica um `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). A erosão lê apenas a folga: a ponta do elétrodo para a essa distância acima do fundo da erosão.

**Órbitas.** Uma operação Sinker Burn pode orbitar no fundo. O ficheiro da máquina indica que padrões o seu comando disponibiliza, em `edm.orbits` (cada um com um `kind` - `circular`, `vector` ou `planetary` - e o `word` do próprio comando para esse padrão), e o maior raio de órbita que permite, `edm.max_orbit_radius`. Nenhum dos dois é presumido: uma máquina que não lista órbitas não aceita nenhuma, e uma que não indica um máximo também não aceita nenhuma.

**Pós-processamento.** O pós-processador "Sinker EDM (ISO)" serve uma máquina de eletroerosão por penetração, e é o único que o faz: qualquer outro pós-processador para com "... does not serve ..., a sinker EDM machine". É ele próprio que escreve as palavras de movimento e obtém todos os códigos de EDM de `edm.codes` no ficheiro da máquina - a palavra de unidade (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opcionalmente `{f}`) e `end`. Um código que a máquina não declara faz parar o pós-processador, e a mensagem indica o nome desse código. Escreve uma Sinker Burn reta e, para uma Sinker Side Burn, avanços laterais alinhados com os eixos. Um avanço lateral tem de manter Z constante e uma velocidade de avanço positiva. A máquina tem de fornecer `edm.codes.side` com `{x}`, `{y}`, `{z}` e `{f}`. Um movimento lateral abaixo da resolução do programa é recusado. Uma condição que o `edm.conditions` da máquina não lista e uma órbita são recusadas, e a mensagem indica o nome de cada uma. Não testado num comando de EDM real.

**Verificação.** O veredicto do programa faz o corte da matéria-prima com a face do elétrodo, aumentada da folga de faísca, em cada movimento. Um elétrodo de corpo utiliza o seu contorno real; um elétrodo retangular utiliza a sua caixa. A vista da matéria-prima ainda não desenha um elétrodo de penetração e informa disso: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Casos de exemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vista lateral de um elétrodo a mergulhar numa cavidade e a recuar.](../../../operation-paths.svg#SinkerBurn)

**Para:** erodir uma cavidade com a forma da face do elétrodo, a direito para baixo em Z. O elétrodo desloca-se em rápido até ao plano de aproximação acima do ponto de erosão, desce em avanço até à profundidade de erosão (com a ponta a uma folga de faísca acima do fundo da erosão), opcionalmente orbita aí para abrir a cavidade lateralmente e volta a subir em rápido. Escolha esta operação para uma cavidade cega, uma nervura ou um pormenor que uma ferramenta de fresagem não alcança; uma operação é um mergulho num ponto.

**Seleções:** o ponto de erosão é introduzido como X e Y; é o centro da face do elétrodo. Uma órbita também tem as linhas opcionais **Orbit start stated** e **Orbit exit stated**, com coordenadas X e Y introduzidas. Uma Sinker Side Burn tem as linhas **Side move start stated** e **Side move exit stated**. São pontos introduzidos, não seleções na janela gráfica. Um mergulho a direito sem órbita não aceita pontos de início nem de saída.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Erosão em X / Erosão em Y | 0 / 0 |
| Geometria | Condição de EDM | (vazio) - escreva o id da condição da máquina |
| Alturas | Plano de aproximação | o plano de distância de segurança do rascunho |
| Alturas | Topo da peça | topo do modelo |
| Alturas | Linha de referência do fundo da cavidade | fundo do modelo |
| Passes | Profundidade a partir de | Topo da peça (profundidade para baixo); ou Fundo da cavidade (folga para cima); ou Ponta do elétrodo (para baixo a partir da aproximação) |
| Passes | Profundidade | 5 mm |
| Passes | Orbitar | Nenhuma (mergulho simples); ou Circular, Vetorial, Planetária |
| Passes | Raio da órbita | 0.1 mm quando se escolhe um padrão pela primeira vez |
| Passes | Vetores (apenas Vetorial) | 4, de 1 a 72 |
| Passes | Voltas (apenas Planetária) | 1, de 1 a 20 |
| Avanços | Avanço servo | 50 mm/min |

Não há separador Lead in / Lead out (entrada e saída do contorno): o elétrodo entra a direito para baixo.

**Profundidade.** A profundidade é medida a partir da linha de referência que escolher: para baixo a partir do topo da peça, para cima a partir da linha de referência do fundo da cavidade (uma folga deixada acima dela; 0 erode exatamente até ela), ou para baixo a partir do plano de aproximação. Qualquer que seja a escolha, o fundo da erosão não pode ultrapassar a linha de referência do fundo da cavidade nem o ponto mais baixo do modelo, e tem de ficar abaixo do topo da peça.

**Órbita.** Uma órbita circular percorre uma vez um círculo com o raio da órbita no fundo da erosão; uma órbita vetorial vai e volta ao longo do número indicado de direções igualmente espaçadas; uma órbita planetária abre em espiral ao longo do número indicado de voltas e depois percorre o círculo. Todas regressam ao centro antes da retirada. O padrão tem de ser um dos que a máquina lista, e o raio tem de estar dentro do máximo da máquina.

As notas da trajetória gerada indicam a profundidade e a linha de referência, o fundo da erosão e o Z da ponta, a folga de faísca e a linha de referência do fundo da cavidade, bem como o padrão, o raio e o número de movimentos da órbita.

**Dimensionamento para desbaste e acabamento.** **Electrode pass** seleciona Elétrodo único, Desbaste (com submedida) ou Acabamento (à medida). Desbaste e Acabamento também indicam **Finished cavity X/Y**. A submedida da condição dimensiona o elétrodo. A verificação do tamanho inclui o dobro da soma da folga de faísca e do raio da órbita em XY. Um desbaste tem de permanecer dentro da cavidade acabada; um acabamento tem de atingir a medida desta. A distância da ponta ao fundo é a submedida menos o raio da órbita. Uma órbita vetorial de acabamento precisa de um número de direções divisível por quatro para alcançar as quatro paredes. Uma órbita que erode em excesso ou deixa um acabamento incompleto é recusada.

**Camadas e desgaste.** **Layer step** pode dividir o mergulho em camadas. **Measured wear** e **Measured over** indicam o comprimento perdido em relação à profundidade queimada. Os dois valores são obrigatórios em conjunto. O desgaste medido tem prioridade sobre a taxa da condição; sem nenhum dos dois, a queima fica sem correção. As notas da trajetória indicam a taxa, o passo de camada, a posição mais profunda comandada para a ponta e o comprimento restante do elétrodo. A correção continua a obedecer às verificações do fundo e do comprimento do elétrodo.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Casos de exemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vista lateral de um elétrodo a mergulhar, a deslocar-se em direção a uma parede e a regressar.](../../../operation-paths.svg#SinkerSideBurn)

**Para:** deslocar para fora, numa pequena quantidade, uma parede de uma cavidade já queimada, depois do mergulho. O elétrodo mergulha como numa Sinker Burn, depois avança lateralmente ao longo de um eixo na quantidade que indicar, regressa ao centro e sobe em avanço rápido. Escolha esta operação para dar acabamento ou levar à medida um lado de uma cavidade com um elétrodo fabricado com subdimensão; para uma ampliação uniforme em todos os lados, use antes uma Sinker Burn com órbita.

Os separadores Geometry, Heights e Feeds, bem como **Depth from** e **Depth** em Passes, são os da Sinker Burn, com as mesmas predefinições. No lugar da órbita, Passes tem:

| Separador | Definição | Predefinição |
|---|---|---|
| Passes | Parede a queimar | Parede +X; ou parede -X, parede +Y, parede -Y |
| Passes | Deslocamento da parede | 0.1 mm |
| Passes | Subdimensão do elétrodo | 0.2 mm (por lado) |

**Margem permitida.** O elétrodo é menor do que a cavidade acabada no valor da sua subdimensão em cada lado; a folga de faísca já usa parte desse valor. Por isso, a parede pode deslocar-se, no máximo, o valor da subdimensão menos a folga da condição. Um deslocamento maior queimaria para dentro da peça e é recusado com uma mensagem que o identifica, nunca é encurtado automaticamente. Os valores iniciais são um rascunho para editar, não são valores para a sua máquina.

As notas da trajetória gerada indicam o deslocamento e a respetiva parede, o Z da queima e o Z da ponta, a subdimensão, a folga de faísca e a margem permitida que ainda resta.

A Side Burn também oferece **Layer step**, **Measured wear** e **Measured over**. Só se aplica o desgaste axial medido; a taxa de desgaste da condição, por si só, não compensa uma queima lateral. O movimento lateral e o regresso são executados na última posição compensada da ponta. O desgaste lateral não aumenta o comprimento do movimento lateral.

## Recusas da EDM por penetração

Em **Apply** ou na criação, os valores de uma queima lateral (cada mensagem começa com "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (a quantidade lateral não desloca nenhuma parede; indique uma quantidade positiva e finita);
- "an electrode undersize of ... per side is not a finite, non-negative number" (a subdimensão do elétrodo por lado não é um número finito e não negativo);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (o movimento lateral queima para dentro da peça, pois excede a subdimensão do elétrodo por lado);
- depois de indicada uma condição, também as recusas de condição e de margem permitida listadas abaixo, em Generate.

Em **Generate**, sobre a máquina e a condição (as mensagens da queima lateral dizem "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (uma Sinker Burn é executada numa EDM por penetração; a máquina da preparação é de outro tipo);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (a Sinker Burn não indica nenhuma condição de EDM; indique uma das condições da máquina, pois a respetiva folga de faísca posiciona o elétrodo) - escreva uma no separador Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (a máquina não declara uma secção de EDM, portanto não há essa condição) - adicione uma secção `edm` com `conditions` ao ficheiro da máquina;
- "machine ... states no EDM condition \"...\"" (a máquina não declara essa condição de EDM) - o id não está no ficheiro da máquina;
- "machine ...: EDM condition \"...\" states no gap" (a condição de EDM da máquina não declara a folga) - adicione a folga a essa condição.

Sobre a órbita (apenas Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (a máquina não lista esse tipo de órbita; queime sem órbita ou escolha um padrão que a máquina ofereça);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (a máquina não declara um raio máximo de órbita, portanto a órbita não pode ser verificada em relação a ele);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (o raio da órbita excede o raio máximo de órbita da máquina);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (a órbita com esse raio não produz movimento; indique um raio positivo).

Sobre a profundidade e o elétrodo (cada mensagem começa com "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (a profundidade não queima nada; indique uma profundidade positiva);
- "the servo feed ... must be positive" (o avanço servo tem de ser positivo);
- "the cavity floor datum (...) stands above the work top (...)" (a linha de referência do fundo da cavidade está acima do topo da peça);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (a profundidade ultrapassa a linha de referência do fundo da cavidade) - queime a uma profundidade menor ou baixe a linha de referência se a cavidade for realmente mais funda;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (a profundidade ultrapassa o fundo do modelo);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (o fundo da queima não entra na peça);
- "the approach plane Z ... must stand above the work top Z ..." (o plano de aproximação tem de ficar acima do topo da peça) - suba o plano de aproximação no separador Heights;
- Uma folga de faísca tão grande como a profundidade de queima: queime mais fundo ou selecione uma folga menor para que o elétrodo entre na peça.
- Uma queima mais profunda do que o comprimento do elétrodo: use um elétrodo mais comprido ou queime a uma profundidade menor para que o porta-ferramenta permaneça acima da peça.

Sobre a margem permitida da queima lateral (cada mensagem começa com "sinker side burn:"):

- Uma folga maior do que a subdimensão do elétrodo: escolha uma condição cuja folga se ajuste à subdimensão.
- Um deslocamento maior do que a subdimensão menos a folga: desloque menos a parede ou use um elétrodo com maior subdimensão.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (uma Sinker Side Burn desloca-se ao longo de um único eixo e não aceita órbita; faça a órbita com uma Sinker Burn).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
