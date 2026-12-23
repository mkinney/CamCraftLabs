+++
title = "Eletroerosão a fio e por penetração"
description = "As operações Wire Contour (contorno a fio), Sinker Burn e Sinker Side Burn: a máquina de EDM e as condições de que precisam, seus ajustes e valores padrão, e as recusas que você tem mais chance de encontrar."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência para os tipos de EDM da faixa de [operações](@/guide/operations/_index.md): **Wire Contour**, o único tipo do grupo **Wire EDM**, e **Sinker Burn** e **Sinker Side Burn** (com a legenda **Side Burn**), os dois tipos do grupo **Sinker EDM**. Para as abas em si e o que um clique seleciona, consulte essa página; para o que significa uma recusa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos são em mm (polegadas em um documento em polegadas); os avanços são em mm/min. Os tipos a fio vêm primeiro; os tipos por penetração vêm a partir de [Eletroerosão por penetração](#sinker-edm).

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Máquina de eletroerosão a fio: a máquina, o fio e o pós-processador

**Uma máquina de eletroerosão a fio.** A operação Wire Contour (contorno a fio) exige uma preparação cujo arquivo de máquina declare o tipo `wire_edm`. A biblioteca inclui a **Sodick ALC400G**; o deslocamento dos eixos e o limite de conicidade dela estão informados. Ela também traz um conjunto inicial de exemplo: três condições, alturas das guias e enfiamento automático do fio (consulte **Condições** abaixo). Os exemplos permitem que uma primeira operação Wire Contour seja gerada e pós-processada. Eles não são valores da Sodick: substitua-os antes de cortar. Para outra máquina, forneça um arquivo com os dados dela (as chaves estão em [Tipos de máquina](@/guide/check-and-post/machines.md)). O grupo **Wire EDM** da faixa só aparece quando uma máquina desse tipo está montada. Em qualquer outra máquina a operação é recusada ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" (uma operação Wire Contour é trabalho de eletroerosão a fio; a máquina da preparação é de outro tipo; monte primeiro uma máquina de eletroerosão a fio)), e uma máquina de eletroerosão a fio, por sua vez, não aceita nenhum outro tipo ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" (uma máquina de eletroerosão a fio só corta operações de eletroerosão a fio (uma Wire Contour))).

**Nenhuma ferramenta da biblioteca.** O fio não é uma ferramenta da biblioteca de ferramentas: o diâmetro dele e a folga de faísca vêm da **condição** de EDM da máquina, a única fonte para ambos. Uma operação que indica uma ferramenta é recusada ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" (uma operação de contorno a fio não monta nenhuma ferramenta da biblioteca; o fio é a condição de EDM da máquina; deixe a ferramenta vazia)).

**Condições.** O arquivo de máquina lista as suas condições em `edm.conditions`, cada uma com um `id` e, para um corte a fio, um `gap` (por lado) e um `wire_diameter`, tirados do manual da sua máquina. O CamCraft lê apenas esses dois números; a potência e a lavagem ficam a cargo do comando, que as escolhe pelo id da condição.

O arquivo **Sodick ALC400G** traz três condições de exemplo para um fio de 0.25 mm: `C110` (desbaste, folga 0.04 mm), `C120` (repasse, folga 0.02 mm) e `C130` (acabamento, folga 0.01 mm). Cada uma tem a nota "EXAMPLE - not a Sodick figure" (exemplo, não é um valor da Sodick). O arquivo também informa alturas de guia de exemplo (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) e `edm.awt: true`, de modo que o pós-processador Sodick grava T91 / T90. Para substituir os exemplos:

1. Copie `sodick-alc400g.mch` e dê à cópia um nome de modelo próprio.
2. Em `edm.conditions`, escreva uma linha para cada condição da tabela do seu comando: o número C dela como `id`, a folga de faísca por lado como `gap` e o fio como `wire_diameter`.
3. Exclua as linhas de exemplo que a sua tabela não tem.
4. Defina `edm.lower_guide_z` e `edm.upper_guide_z` com as alturas das suas guias. Defina `edm.awt` como `false` se a sua máquina não tiver enfiamento automático do fio.
5. Monte a cópia na preparação. Uma operação que indique um id de exemplo removido é recusada, com uma mensagem que cita esse id pelo nome.

**Pós-processamento e verificações.** Os pós-processadores integrados **Generic ISO Wire EDM** e **Sodick Wire EDM (Mark 21)** atendem máquinas de eletroerosão a fio. Um pós-processador `.cps` do usuário pode declarar `wireEdm = true`; o manifesto dele e o suporte à máquina são verificados antes do pós-processamento. Consulte [Pós-processamento](@/guide/check-and-post/posting.md). Os códigos e as condições de EDM da máquina precisam vir do manual do comando real. O programa verifica a largura do corte do fio, o perfil, o ponto de enfiamento, o plano de liberação e os limites informados da máquina. O Simulate não remove material no trabalho a fio: quem o avalia são as verificações do fio.

O pós-processador Sodick suporta apenas cortes verticais de 2 eixos. Ele recusa conicidade, perfis de 4 eixos, movimentos com palavra de ângulo não suportados e deslocamentos no comando por G41/G42 com registrador H, citando o nome da operação. O CamCraft verifica a trajetória do centro do fio que ele gera, não um deslocamento escolhido separadamente no comando. Deslocamentos de repasse na mesma trajetória não são suportados. Quando a máquina a fio informa o seu **Tank** (submerso ou não submerso) e a **Flushing** (alta ou baixa) no editor de máquina, o pós-processador Sodick grava T94 / T89 e T84 / T85 após cada enfiamento, antes da palavra de condição; se não forem informados, eles não são programados e são ajustados no comando. As palavras de enchimento do tanque, dreno, bomba de lavagem e acionamento do fio nunca são gravadas. A saída para Sodick continua sem verificação em um comando real.

<a id="wire-contour"></a>

## Contorno a fio

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vista de cima do deslocamento do fio a partir de um furo inicial em torno de um perfil de matriz.](../../../operation-paths.svg#WireContour)

**Para:** cortar um perfil através da peça com um fio vertical ou inclinado em conicidade. Uma **matriz** mantém a abertura (o fio corre por dentro do perfil e o miolo cai); um **punção** mantém a peça (o fio corre por fora dele). O corte começa em um furo inicial, segue em linha reta até a trajetória, dá uma volta no perfil no sentido anti-horário e sai pelo mesmo caminho por onde veio.

**Seleção:** o único perfil fechado a cortar, na aba Geometry. Sem seleção, a operação corta a silhueta passante do modelo, que então precisa ser um único contorno. Um corte de separação aberto usa um único trecho aberto que alcança a borda da matéria-prima nas duas extremidades e o lado **Left** ou **Right**. **Run-out clearance** informa a que distância o ponto de enfiamento e a saída do trecho ficam além da matéria-prima.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Lado | Die - o fio corre por dentro do perfil; ou Punch - o fio corre por fora do perfil |
| Geometria | Furo inicial informado | desativado |
| Geometria | Furo inicial X / Furo inicial Y | 0 / 0 ao marcar pela primeira vez |
| Geometria | Cantos internos vivos no raio do fio | desativado por padrão |
| Geometria | Ângulo de conicidade | 0 graus (vertical) |
| Geometria | 4 eixos (perfis superior e inferior) | desativado |
| Alturas | Topo da peça | topo do modelo |
| Alturas | Fundo da peça | fundo do modelo |
| Passes | Condição | (nenhuma escolhida) |

Não há aba Lead in / Lead out (entrada / saída do contorno) nem aba Feeds: a entrada é a linha reta a partir do furo inicial, e o gerador do comando define o avanço de corte a partir da condição.

**Largura do corte.** A trajetória é o centro do fio: ela fica afastada do perfil pelo raio do fio + a folga de faísca, do lado que você informar. O lado nunca é deduzido da geometria. As notas da trajetória gerada informam o lado, o deslocamento e suas duas parcelas, a largura do corte (o dobro do deslocamento) e o furo inicial.

**Correção.** A operação Wire Contour (contorno a fio) tem um modo de correção: computador, comando ou desgaste. Com a correção por computador, o pós-processador grava a trajetória do centro do fio. Com a correção no comando, um pós-processador que a suporte (o pós-processador Sodick LN2W) grava o contorno da peça e deixa o comando aplicar o deslocamento do fio com G41 / G42. As regras do fio continuam avaliando a trajetória do centro do fio em cada modo. Um pós-processador que não consegue gravar o deslocamento no comando o recusa, com uma mensagem que cita o nome.

**Alcance das guias.** Uma peça cuja origem está no fundo da peça é pós-processada quando a guia inferior está em Z0. A verificação do alcance das guias não interpreta o arredondamento de ponto flutuante como uma folga, e as mensagens dela nunca mostram "-0.000".

**Furo inicial.** Digite o X e o Y dele; ele não é selecionado na área de visualização. Para uma matriz, é um furo no miolo, por dentro do perfil; para um punção, é um furo ou a borda da matéria-prima por fora dele. Nos dois casos, ele precisa ficar afastado do perfil por mais do que o deslocamento da largura do corte.

**Heights.** Um passe através da peça. O perfil é lido no topo, e a trajetória é programada no plano inferior; o fundo precisa ficar abaixo do topo.

**Condition.** A lista Condition oferece as condições informadas pela máquina montada. Uma condição que a máquina deixou de informar continua sendo mostrada como "... (not stated by the machine)" (não informada pela máquina) até você escolher outra.

**Passes e liberação.** **Add skim** adiciona um passe após o corte de desbaste. Escolha para cada repasse a condição, a opção de inversão e a ordem na lista. Use os botões de mover e remover para mudar essa ordem. Os repasses não podem ser combinados com conicidade, 4 eixos, pontes de fixação ou queima total. **Freed piece captured** declara que um coletor, um ímã ou uma retenção da máquina apanha a peça solta. Como alternativa, **Hold with tabs** exige quantidade, largura e posições no perfil explícitas, além de **Tab cut-off condition** (condição de separação das pontes). **Burn out the pocket (no core)** remove o interior com anéis deslocados; **Wall clearance** precisa ser no mínimo igual ao deslocamento da largura do corte. Um plano de liberação incompleto é recusado.

**Closing overlap** (perfis fechados) prolonga o corte além da emenda pelo comprimento informado, antes da saída do contorno, para que não fique marca no início. Um passe de repasse usa a mesma sobreposição. Ela é recusada com pontes de fixação, em um trecho aberto e com comprimento negativo. Em um trecho aberto, o lado **Centre** corta uma fenda ao longo da linha do trecho: a largura do corte queima os dois lados e nenhum lado é preservado. Os passes de repasse também funcionam em trechos abertos. Cada repasse entra novamente vindo de fora do material, na extremidade inicial do trecho. Um repasse invertido em um trecho aberto é recusado com uma mensagem que o cita pelo nome.

**Conicidade.** Um **Taper angle** positivo alarga o perfil para baixo a partir do plano superior; um negativo o estreita. A máquina deve declarar uma conicidade máxima. Uma conicidade diferente de zero é recusada em Apply se `edm.max_taper_deg` estiver ausente, se o ângulo ultrapassar esse valor ou se uma máquina U/V não tiver planos das guias. As máquinas U/V usam a geometria das suas guias. Já os comandos que usam palavra de ângulo precisam de um sentido explícito do ângulo positivo e de uma regra de canto em `edm.taper_angle`, além dos códigos de conicidade. O CamCraft modela as regras de canto `mitre` e `cone`. Uma entrada em cone que encontra um canto é recusada; mova o furo inicial. Um comando com palavra de ângulo não pode fazer o corte de perfis superior e inferior diferentes.

**Perfis em 4 eixos.** Escolha um perfil superior no plano superior e um perfil inferior no plano inferior. Escolha o pareamento por comprimento de arco ou **By sync points** e defina **Twist tolerance**. Os pares de sincronização podem ser digitados ou coletados com **Pick sync points in the viewport**: clique em um vértice do perfil superior e depois em um vértice do perfil inferior. **Apply** salva os pares. Um leque pode manter um ponto final parado enquanto o outro percorre um trecho. Pares em ordem cruzada, geratrizes idênticas e uma volta completa ambígua em um ponto final são recusados. Trechos abertos separados não são unidos em um perfil; selecione uma face ou uma única cadeia fechada de arestas.

Onde os dois perfis giram um em relação ao outro, um fio reto não pode ficar sobre a superfície entre eles: ele fica afastado em até a tolerância de torção. **Stand off** indica onde. **Only where the surface twists** (o padrão) faz o corte de todos os trechos retos na medida e afasta o fio somente na torção. **The same all round** afasta todos os trechos tanto quanto o pior deles precisa. Uma torção que precise de mais que a tolerância é recusada no local onde ocorre.

**Verify tolerance.** A verificação antes do pós-processamento lê as facetas do modelo. As facetas de um modelo gerado por loft ficam além da sua superfície real em até a tolerância de corda com que o modelo foi facetado, portanto um corte correto em 4 eixos pode aparecer como uma invasão da peça de alguns mícrons. Informe essa tolerância no campo **Verify tolerance** do corte: a verificação então permite que a largura do corte entre nas facetas nesse valor e não mais, e o relatório informa a leitura mais profunda que ela deixou passar. 0 (o padrão) verifica as facetas como estão. Uma invasão da peça é sempre recusada com a leitura mais profunda em qualquer altura, para que você possa ver se a tolerância do modelo a explica. O valor deve ser menor que a compensação da largura do corte e no máximo 0.25 mm.

Um corte com um **Taper angle** é avaliado conforme a própria tolerância de corda garantida pelo importador, 0.005 mm. Um modelo importado com fidelidade reduzida nunca amplia essa tolerância: um modelo grosseiro torna a verificação mais rigorosa, não mais branda. Um modelo cuja precisão o CamCraft não conhece (um projeto salvo antes de o CamCraft registrar a fidelidade da malha) é recusado com uma mensagem que cita o nome do modelo; importe-o novamente para que a verificação tenha uma precisão conhecida.

**Cantos internos.** Em **Geometry**, **Sharp inside corners at the wire radius** vem desativado por padrão: um canto, uma ranhura ou um estreitamento que a largura do corte não consiga alcançar é recusado. Ative-o somente quando o raio de canto do próprio fio for aceitável. A trajetória mantém o raio do fio + a folga de faísca em um canto interno vivo, e as notas dela informam a maior sobra não cortada e a sua localização. Por exemplo, um fio de 0.25 mm com folga de faísca de 0.02 mm deixa um raio de canto de 0.145 mm. Essa permissão aceita cantos vivos de 60 graus ou mais; ela não aceita quaisquer ranhuras estreitas ou cantos agudos. Uma recusa com a mensagem "even with sharp inside corners stated" (mesmo com cantos internos vivos declarados) significa que a sobra ultrapassa esse raio do fio + folga. Abra o canto para pelo menos 60 graus, arredonde-o no modelo ou escolha uma condição com fio mais fino.

A nota também indica os entalhes estreitos: um entalhe raso ou uma ranhura mais estreita que o dobro do raio do fio + folga fica sem cortar, e a nota informa isso com essa largura. Com passes de repasse, a nota informa o que o último passe deixa, porque nenhum passe fica mais próximo do perfil do que o último; ela termina com "(after the last pass, skim N)" (após o último passe, repasse N) e substitui a nota do passe de desbaste.

<a id="agie-wire-edm-agievision"></a>

## Máquina de eletroerosão a fio Agie (AgieVision)

Monte a **AGIECUT Classic 2S (template)** e configure-a para a máquina instalada. Nas configurações **EDM** da máquina, adicione a condição de desbaste `AGIE_QN2` para aço de matriz para trabalho a frio (material 0001) e fio Berco Cut de 0.25 mm. Defina a folga de pré-visualização como 0.005 mm. Use matéria-prima retangular dentro do curso XY de 350 × 250 mm, com a primeira origem de trabalho, sem rotação, no topo da matéria-prima. A folga de pré-visualização posiciona o fio no CamCraft. O comando usa a sua própria tecnologia para compensar o contorno nominal.

Gere um **Wire Contour** vertical e selecione **Máquina de eletroerosão a fio Agie (AgieVision)** em **Post**. Escolha **One program** e um novo diretório de trabalho. Defina **Separation cut length (mm)** como 1.0 para cortes fechados e 0 para um corte de separação aberto. O trabalho é aberto com zero etapas de erosão. Mantenha juntos os arquivos ISO, SBR e SBL dele. Revise a qualidade efetiva e atribua no comando a tecnologia TECCUT correspondente. Verifique o ponto zero real, o curso e as compensações em FORMALCHECK e GRAFICHECK antes de cortar. Nos cortes fechados, verifique a separação e o apoio de cada peça liberada.

### Espessura da matéria-prima e compensações QN2

Para um punção modelado, o QN2 aceita as espessuras medidas de matéria-prima abaixo. A matriz, o corte de separação reto, o grupo de dois punções e o punção de arcos em DXF exigem, cada um, matéria-prima de 20 mm. As cotas na tabela estão em milímetros.

| Espessura da matéria-prima | Desbaste | Repasse 1 | Repasse 2 | Repasse 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

O CamCraft usa a compensação de desbaste medida para a espessura selecionada para verificar os cantos. A margem de face reta inclui o raio do fio e é arredondada para cima, para 0.4 mm, nessas espessuras. Cantos externos vivos podem exigir mais espaço. O pós-processador recusa espessuras fora da tabela.

### Punção modelado com cantos internos

Use um único sólido fechado e vertical, com extremidades planas nos planos da matéria-prima. Selecione o punção completo e defina **Side** como **Punch**. Confirme **Freed piece captured**. Coloque o furo inteiro de 2 mm para passagem do fio no refugo, dentro da matéria-prima. A entrada perpendicular precisa de pelo menos 3 mm a partir do furo e de pelo menos 3 mm de face reta de cada lado do ponto de entrada.

Um entalhe voltado para dentro pode ser aceito se a compensação de desbaste alcançar cada canto nominal dentro de 0.002 mm. O CamCraft também verifica se cada segmento comporta as suas junções de canto e se o fio, ao longo do seu movimento, não toca faces não adjacentes. Ele recusa um entalhe apertado demais ou um punção sem uma entrada livre a partir de uma face externa.

### Abertura passante convexa

Em **Geometry**, selecione toda a borda superior de uma única abertura passante convexa em uma chapa grossa vertical de 20 mm e defina **Side** como **Die**. Confirme **Freed piece captured** quando a fixação da peça segurar o miolo. O CamCraft verifica a borda selecionada em relação à abertura em toda a altura e recusa um fundo cego, uma borda incompleta ou a aresta externa da chapa grossa.

Coloque o furo inteiro de 2 mm para passagem do fio dentro da abertura. A entrada deve alcançar uma parede reta a partir de dentro da abertura sem tocar as outras paredes. O CamCraft verifica a chapa grossa retida e o alcance nos cantos com a compensação de desbaste de 0.245 mm. Um canto a esquadro é reprovado na verificação de alcance. O trabalho informa o lado da matriz, portanto o comando compensa para dentro da abertura.

### Corte de separação reto aberto

Em **Geometry**, selecione uma aresta reta, paralela a X ou Y, do sólido retido de altura total, que alcance faces opostas da matéria-prima de 20 mm. Escolha **Left** ou **Right** para colocar a largura do corte no lado do refugo e desmarque **Start hole stated**. Defina **Run-out clearance** como no máximo 3.6 mm.

Em **Passes**, confirme **Both pieces clamped through all passes** e **Stock centered in installed XY travel**. O pós-processador prolonga o corte 4 mm para fora do material em cada extremidade e coloca pontos de entrada e de saída separados, 3 mm em direção ao lado do refugo. Ele verifica os cantos da matéria-prima e o curso com a compensação de desbaste e o raio do fio. A preparação registra o lado escolhido e os dois pontos finais fora do material, com separação zero.

### Dois punções em um trabalho

Use duas operações **Wire Contour** na mesma matéria-prima de 20 mm e na mesma fixação da peça. Selecione um punção completo diferente para cada operação. Use o mesmo fio e a mesma condição QN2. Informe o furo de passagem do fio e confirme a captura de cada punção. As áreas de corte devem ter um espaço livre entre si ao longo de X ou Y. Cada área inclui o punção, o seu furo e a sua entrada, o canto de desbaste mais distante e o raio do fio. O CamCraft recusa o trabalho inteiro se as áreas não puderem ser separadas ao longo de nenhum dos dois eixos.

Use um nome de trabalho com até sete letras maiúsculas ou dígitos, começando com uma letra. O trabalho tem dois objetos ISO, um SBR e um SBL. Atribua a tecnologia e verifique no comando a sequência de liberação de cada trabalho.

### Punção circular ou em formato de pista (racetrack) a partir de DXF

Importe um DXF, posicione-o no topo da matéria-prima e selecione uma cadeia fechada em **Geometry** para um **Punch** vertical com a peça capturada. Use matéria-prima de 20 mm e QN2. Um círculo precisa de um raio de 6 a 15 mm e de uma entrada radial horizontal ou vertical. Uma pista precisa de dois semicírculos tangentes iguais e de dois lados retos paralelos a X ou Y, cada um com pelo menos 6 mm de comprimento. Posicione o furo a pelo menos 3 mm do perfil e entre na pista por um lado reto, com pelo menos 3 mm de parede reta de cada lado da entrada.

O pós-processador exige centros, raios e pontos finais na grade ISO de cinco casas decimais. Ele verifica se o corte de desbaste passa livre do restante do desenho e permanece dentro da matéria-prima. A pré-visualização usa um polígono em torno dos arcos. O objeto ISO AgieVision grava arcos `G03` nominais no sentido anti-horário, com centros `I` e `J` incrementais.

### Solicitar CCB035 para um punção

Para um punção de polígono fechado em aço de 20 mm com fio Berco Cut de 0.25 mm, adicione a condição de desbaste `AGIE_BERCO_RA035` com o mesmo gap de pré-visualização de 0.005 mm e selecione-a em **Passes**. O trabalho solicita **CCB035** com Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm e a opção de velocidade ativada. Ele é aberto com zero passos de erosão. Outras espessuras, aberturas de matriz, cortes abertos de separação, grupos de punções e punções de arcos DXF são recusados com esta condição.

Antes de atribuir a tecnologia, verifique se o TECCUT mostra `TYPE:VS` e pré-seleciona `estbca25nsn060b035020`. Verifique os cinco offsets na ordem: 0.234, 0.189, 0.154, 0.139 e 0.129 mm. O CamCraft usa o primeiro offset em suas verificações de folga do desbaste. Pare se a tecnologia ou os offsets forem diferentes. Ra 0.35 µm é um acabamento de superfície solicitado.

### Solicitar o Cobra Cut D 0.25 mm para um punção de 40 mm

Para um punção de polígono fechado em aço de 40 mm com fio Cobra Cut D de 0.25 mm, adicione a condição de desbaste `AGIE_COBRA_RA030` (qualidade **CCD030**, Ra 0.30 µm, 4 passes) ou `AGIE_COBRA_RA070` (qualidade **CCD070**, Ra 0.70 µm, 3 passes) com o mesmo gap de pré-visualização de 0.005 mm. Tanto a peça quanto o trabalho definem o fio Cobra. Verifique os offsets na ordem: 0.250, 0.170, 0.145 e 0.135 mm para CCD030; 0.245, 0.165 e 0.140 mm para CCD070. Outras espessuras, aberturas de matriz, cortes abertos de separação, grupos de punções e punções de arcos DXF são recusados com estas condições.

### Inspeção nominal na Classic Cut 2S

Use **Setup → Post → Agie nominal inspection** para criar uma preparação de inspeção a partir de uma abertura DXF fechada. Use uma matéria-prima de referência de 10 mm, com o ponto zero Z da peça no topo dela, e uma ferramenta de fio de 0.25 mm. Especifique o centro de um furo de enfiamento de 3 mm que caiba inteiramente dentro da abertura. Selecione a operação salva e use **Export Agie inspection setup**.

A exportação AgieVision contém a geometria nominal e zero passos de trabalho. Use-a para inspecionar a geometria no comando da máquina. Consulte o [procedimento de exportação para inspeção](@/guide/automate/mcp.md#agie-nominal-inspection) para ver os comandos de CLI e MCP e as mensagens de verificação exibidas pelo comando da máquina.

## Recusas do Wire Contour

Ao usar **Apply** ou na criação, sobre a condição:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (uma operação de contorno a fio precisa de uma máquina de eletroerosão a fio montada em sua preparação - as condições EDM da máquina informam o diâmetro do fio e o gap de centelhamento);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (a operação de contorno a fio não indica nenhuma condição EDM - escolha uma das condições da máquina) - escolha uma na aba Passes; "it states none - add edm.conditions to the machine file" significa que o arquivo da máquina não lista nenhuma;
- "machine ... states no EDM condition \"...\" (it states ...)" - o id não está no arquivo da máquina;
- "machine ...: EDM condition \"...\" states no gap" (ou "no wire_diameter") - adicione a essa condição o número que falta.

Ao usar **Generate**, sobre a geometria e o furo inicial (cada uma começa com "wire contour:", ou seja, contorno a fio):

- "no profile to cut" (nenhum perfil para corte);
- Um perfil aberto com o lado Die ou Punch: use Left ou Right para um corte aberto compatível. Vários perfis fechados precisam de operações e pontos de partida separados.
- "the profile crosses itself - a wire path cannot cross its own kerf" (o perfil cruza a si mesmo - a trajetória do fio não pode cruzar sua própria largura do corte);
- Um perfil sem área, ou um estrangulamento, ranhura ou canto interno mais apertado do que a largura do corte permite: corrija o perfil ou use uma condição com fio mais fino.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (nenhum furo inicial foi informado - o corte de um perfil fechado começa em um ponto de enfiamento; o fio não pode ser enfiado através de material sólido) - marque **Start hole stated** e informe X e Y;
- Um furo inicial sobre a trajetória ou dentro do deslocamento de sua largura do corte: afaste o furo do perfil. Em uma matriz, o fio é enfiado dentro do retalho interno; em um punção, fora da peça que é mantida.
- "the workpiece's bottom (...) does not stand below its top (...)" (a base da peça não está abaixo do seu topo).

É possível clicar em uma mensagem que nomeia um local para enquadrá-lo. Para outras mensagens, consulte [Solução de problemas](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Eletroerosão por penetração

Uma máquina de eletroerosão por penetração (die-sink) erode uma cavidade avançando um eletrodo conformado para baixo, em Z, na peça; a face do eletrodo é copiada na peça, maior na medida de um gap de centelhamento. O CamCraft inclui dois tipos de operação por penetração: **Sinker Burn**, um mergulho até a profundidade (com uma órbita opcional no fundo), e **Sinker Side Burn**, o mesmo mergulho seguido de um movimento lateral que empurra uma parede para fora.

**Uma máquina de eletroerosão por penetração.** Os dois tipos precisam de uma preparação cujo arquivo de máquina declare o tipo `sinker_edm`, e esse arquivo deve informar um eixo Z ("Z axis: required for a sinker EDM machine"). Nenhum arquivo de máquina de penetração é fornecido. O grupo **Sinker EDM** da faixa de opções só aparece quando uma máquina desse tipo está montada. Em qualquer outra máquina, a operação é recusada ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), e uma máquina de eletroerosão por penetração não aceita nenhum trabalho de fresamento, torneamento, plasma ou fio.

**O eletrodo é uma ferramenta da biblioteca.** Diferentemente do fio, o eletrodo é uma ferramenta do tipo **Sinker electrode** na biblioteca de ferramentas. Sua face pode ser um bloco retangular de cantos vivos ou um contorno fechado extrudado ao longo de Z. O comando MCP `electrode_from_faces` deriva um eletrodo a partir das faces de uma cavidade, incluindo bolsões arredondados, formas em L e retângulos rotacionados. Use `list_features` para identificar o fundo nivelado e todas as paredes verticais planas. Forneça essas seleções, um `undersize` ou um id de `condition` da máquina (não ambos), o `stub` do suporte e o deslocamento de `pickup`. Um raio de `orbit` opcional também reduz o contorno do eletrodo. A verificação da erosão aplica o gap de centelhamento da condição à face derivada. Na página da ferramenta:

| Campo da ferramenta | Significado |
|---|---|
| Tamanho X do eletrodo | o tamanho da face de erosão ao longo de X |
| Tamanho Y do eletrodo | o tamanho da face de erosão ao longo de Y |
| Comprimento de corte | o comprimento do eletrodo abaixo do suporte: a maior profundidade que ele pode erodir sem enterrar o suporte |
| Comprimento da haste | o deslocamento de pickup, da face superior do eletrodo até o pickup a partir do qual o comando o mede |

Para um eletrodo de corpo, X e Y são as extensões do contorno. O projeto e a biblioteca de ferramentas mantêm esse contorno; alterar um tamanho sem um contorno correspondente é recusado. A pré-visualização da ferramenta continua retangular e, por isso, não mostra a seção real do corpo.

Um eletrodo não gira nenhum fuso, portanto seu rpm é 0 e ele não tem raio de canto. A ferramenta é recusada quando informa o contrário:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (um eletrodo de penetração não gira nenhum fuso - seu rpm deve ser zero);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (um eletrodo de penetração informa seu tamanho Y na largura; seu diâmetro é o tamanho X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (a face de um eletrodo de penetração tem cantos vivos - um raio de canto não é modelado).

Uma operação de penetração monta somente um eletrodo de penetração, e nenhum outro tipo de operação o monta: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (nenhum eletrodo de penetração nas ferramentas - uma operação Sinker Burn faz o corte com um; adicione-o à biblioteca de ferramentas), ou "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (uma operação Sinker Burn faz o corte com um eletrodo de penetração).

**Condições.** O arquivo da máquina lista suas condições em `edm.conditions`, como no caso de uma máquina de eletroerosão a fio. Uma condição de penetração informa um `gap` (o gap de centelhamento por lado, acima de 0 e no máximo 0.5 mm) e pode informar um `undersize` (a submedida do eletrodo por lado que ela requer, no máximo 1 mm e não menor que o gap); ela nunca informa um `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). A erosão lê apenas o gap: a ponta do eletrodo para a essa distância acima do fundo da erosão.

**Órbitas.** Uma operação Sinker Burn pode orbitar no fundo. O arquivo da máquina informa quais padrões seu comando oferece, em `edm.orbits` (cada um com um `kind` - `circular`, `vector` ou `planetary` - e o `word` do próprio comando para ele), e o maior raio de órbita que ela permite, `edm.max_orbit_radius`. Nenhum dos dois é presumido: uma máquina que não lista órbitas não aceita nenhuma, e uma que não informa um máximo também não aceita nenhuma.

**Pós-processamento.** O pós-processador "Sinker EDM (ISO)" atende uma EDM por penetração, e é o único que faz isso: qualquer outro pós-processador para com "... does not serve ..., a sinker EDM machine". Ele próprio escreve as palavras de movimento e obtém todos os códigos de EDM de `edm.codes` no arquivo da máquina: a palavra de unidade (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opcionalmente `{f}`) e `end`. Um código que a máquina não declara interrompe o pós-processador, e a mensagem cita o nome desse código. Ele escreve uma Sinker Burn reta e, para uma Sinker Side Burn, avanços laterais alinhados aos eixos. Um avanço lateral deve manter Z constante e uma velocidade de avanço positiva. A máquina deve fornecer `edm.codes.side` com `{x}`, `{y}`, `{z}` e `{f}`. Um movimento lateral abaixo da resolução do programa é recusado. Uma condição que `edm.conditions` da máquina não lista e uma órbita são recusadas, e a mensagem cita cada uma pelo nome. Não testado em um comando de EDM real.

**Verificação.** O veredito do programa faz o corte da matéria-prima com a face do eletrodo, aumentada pelo gap de centelhamento, em cada movimento. Um eletrodo de corpo usa o seu contorno real; um eletrodo retangular usa a sua caixa. A vista da matéria-prima ainda não desenha um eletrodo de penetração e informa isso: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn".

## Sinker Burn

<!-- catalog:examples:start -->
**Casos de exemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vista lateral de um eletrodo mergulhando em uma cavidade e recuando.](../../../operation-paths.svg#SinkerBurn)

**Para:** queimar uma cavidade com o formato da face do eletrodo, reto para baixo em Z. O eletrodo desloca-se em rápido até o plano de aproximação acima do ponto de queima, desce em avanço até a profundidade de queima (com a ponta a um gap de centelhamento acima do fundo da queima), opcionalmente orbita ali para abrir a cavidade lateralmente e volta a subir em rápido. Escolha esta operação para uma cavidade cega, uma nervura ou um detalhe que uma ferramenta de fresagem não alcança; uma operação é um mergulho em um ponto.

**Seleções:** o ponto de queima é digitado como X e Y; ele é o centro da face do eletrodo. Uma órbita também tem as linhas opcionais **Orbit start stated** e **Orbit exit stated**, com coordenadas X e Y digitadas. Uma Sinker Side Burn tem as linhas **Side move start stated** e **Side move exit stated**. Esses são pontos digitados, não seleções na janela gráfica. Um mergulho reto sem órbita não aceita pontos de início nem de saída.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Queimar em X / Queimar em Y | 0 / 0 |
| Geometria | Condição de EDM | (vazio) - digite o id da condição da máquina |
| Alturas | Plano de aproximação | o plano de distância de segurança do rascunho |
| Alturas | Topo da peça | topo do modelo |
| Alturas | Linha de referência do fundo da cavidade | fundo do modelo |
| Passes | Profundidade a partir de | Topo da peça (profundidade para baixo); ou Fundo da cavidade (folga para cima); ou Ponta do eletrodo (para baixo a partir da aproximação) |
| Passes | Profundidade | 5 mm |
| Passes | Orbitar | Nenhuma (mergulho simples); ou Circular, Vetorial, Planetária |
| Passes | Raio da órbita | 0.1 mm quando um padrão é escolhido pela primeira vez |
| Passes | Vetores (somente Vetorial) | 4, de 1 a 72 |
| Passes | Voltas (somente Planetária) | 1, de 1 a 20 |
| Avanços | Avanço servo | 50 mm/min |

Não há aba Lead in / Lead out (entrada e saída do contorno): o eletrodo entra reto para baixo.

**Profundidade.** A profundidade é medida a partir da linha de referência que você escolher: para baixo a partir do topo da peça, para cima a partir da linha de referência do fundo da cavidade (uma folga deixada acima dela; 0 queima exatamente até ela), ou para baixo a partir do plano de aproximação. Qualquer que seja a escolha, o fundo da queima não pode ultrapassar a linha de referência do fundo da cavidade nem o ponto mais baixo do modelo, e deve ficar abaixo do topo da peça.

**Órbita.** Uma órbita circular percorre uma vez um círculo com o raio da órbita no fundo da queima; uma órbita vetorial vai e volta ao longo do número informado de direções igualmente espaçadas; uma órbita planetária abre em espiral ao longo do número informado de voltas e depois percorre o círculo. Todas voltam ao centro antes da retirada. O padrão deve ser um dos listados pela máquina, e o raio deve estar dentro do máximo dela.

As notas da trajetória gerada informam a profundidade e a linha de referência, o fundo da queima e o Z da ponta, o gap de centelhamento e a linha de referência do fundo da cavidade, além do padrão, do raio e do número de movimentos da órbita.

**Dimensionamento para desbaste e acabamento.** **Electrode pass** seleciona Eletrodo único, Desbaste (com submedida) ou Acabamento (na medida). Desbaste e Acabamento também informam **Finished cavity X/Y**. A submedida da condição dimensiona o eletrodo. A verificação de tamanho inclui o dobro da soma do gap de centelhamento e do raio da órbita em XY. Um desbaste deve permanecer dentro da cavidade acabada; um acabamento deve atingir a medida dela. A distância da ponta até o fundo é a submedida menos o raio da órbita. Uma órbita vetorial de acabamento precisa de um número de direções divisível por quatro para alcançar todas as quatro paredes. Uma órbita que queima além do limite ou deixa um acabamento incompleto é recusada.

**Camadas e desgaste.** **Layer step** pode dividir o mergulho em camadas. **Measured wear** e **Measured over** informam o comprimento perdido em relação à profundidade queimada. Os dois valores são obrigatórios em conjunto. O desgaste medido tem prioridade sobre a taxa da condição; sem nenhum dos dois, a queima fica sem correção. As notas da trajetória informam a taxa, o passo de camada, a posição mais profunda comandada para a ponta e o comprimento restante do eletrodo. A correção continua obedecendo às verificações do fundo e do comprimento do eletrodo.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Casos de exemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vista lateral de um eletrodo mergulhando, movendo-se em direção a uma parede e retornando.](../../../operation-paths.svg#SinkerSideBurn)

**Para:** deslocar para fora, em uma pequena quantidade, uma parede de uma cavidade já queimada, depois do mergulho. O eletrodo mergulha como em uma Sinker Burn, depois avança lateralmente ao longo de um eixo na quantidade que você informar, volta ao centro e sobe em rápido. Escolha esta operação para dar acabamento ou levar à medida um lado de uma cavidade com um eletrodo fabricado com submedida; para uma ampliação uniforme em todos os lados, use uma Sinker Burn com órbita.

As abas Geometry, Heights e Feeds (avanços), bem como **Depth from** e **Depth** em Passes, são as da Sinker Burn, com os mesmos padrões. No lugar da órbita, Passes tem:

| Aba | Configuração | Padrão |
|---|---|---|
| Passes | Parede a queimar | Parede +X; ou parede -X, parede +Y, parede -Y |
| Passes | Deslocamento da parede | 0.1 mm |
| Passes | Submedida do eletrodo | 0.2 mm (por lado) |

**Margem permitida.** O eletrodo é menor que a cavidade acabada pelo valor da submedida em cada lado; o gap de centelhamento já usa parte disso. Portanto, a parede pode se deslocar no máximo o valor da submedida menos o gap da condição. Um movimento maior queimaria para dentro da peça e é recusado com uma mensagem que o cita, nunca é encurtado automaticamente. Os números iniciais são um rascunho para você editar, não valores para a sua máquina.

As notas da trajetória gerada informam o movimento e a sua parede, o Z da queima e o Z da ponta, a submedida, o gap de centelhamento e a margem permitida que ainda resta.

A Side Burn também oferece **Layer step**, **Measured wear** e **Measured over**. Somente o desgaste axial medido é aplicado; a taxa de desgaste da condição, sozinha, não compensa uma queima lateral. O movimento lateral e o retorno são executados na última posição compensada da ponta. O desgaste lateral não aumenta o comprimento do movimento lateral.

## Recusas da EDM por penetração

Em **Apply** ou na criação, os números de uma queima lateral (cada mensagem começa com "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (a quantidade lateral não desloca nenhuma parede; informe uma quantidade positiva e finita);
- "an electrode undersize of ... per side is not a finite, non-negative number" (a submedida do eletrodo por lado não é um número finito e não negativo);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (o movimento lateral queima para dentro da peça, pois excede a submedida do eletrodo por lado);
- depois que uma condição é informada, também as recusas de condição e de margem permitida listadas abaixo, em Generate.

Em **Generate**, sobre a máquina e a condição (as mensagens da queima lateral dizem "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (uma Sinker Burn é executada em uma EDM por penetração; a máquina da preparação é de outro tipo);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (a Sinker Burn não informa nenhuma condição de EDM; informe uma das condições da máquina, pois o gap de centelhamento dela posiciona o eletrodo) - digite uma na aba Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (a máquina não declara uma seção de EDM, portanto não há essa condição) - adicione uma seção `edm` com `conditions` ao arquivo da máquina;
- "machine ... states no EDM condition \"...\"" (a máquina não declara essa condição de EDM) - o id não está no arquivo da máquina;
- "machine ...: EDM condition \"...\" states no gap" (a condição de EDM da máquina não declara o gap) - adicione o gap a essa condição.

Sobre a órbita (somente Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (a máquina não lista esse tipo de órbita; queime sem órbita ou escolha um padrão que a máquina ofereça);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (a máquina não declara um raio máximo de órbita, portanto a órbita não pode ser verificada em relação a ele);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (o raio da órbita excede o raio máximo de órbita da máquina);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (a órbita com esse raio não produz movimento; informe um raio positivo).

Sobre a profundidade e o eletrodo (cada mensagem começa com "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (a profundidade não queima nada; informe uma profundidade positiva);
- "the servo feed ... must be positive" (o avanço servo deve ser positivo);
- "the cavity floor datum (...) stands above the work top (...)" (a linha de referência do fundo da cavidade está acima do topo da peça);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (a profundidade ultrapassa a linha de referência do fundo da cavidade) - queime a uma profundidade menor ou abaixe a linha de referência se a cavidade realmente for mais funda;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (a profundidade ultrapassa o fundo do modelo);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (o fundo da queima não entra na peça);
- "the approach plane Z ... must stand above the work top Z ..." (o plano de aproximação deve ficar acima do topo da peça) - eleve o plano de aproximação na aba Heights;
- Um gap de centelhamento tão grande quanto a profundidade de queima: queime mais fundo ou selecione um gap menor para que o eletrodo entre na peça.
- Uma queima mais profunda que o comprimento do eletrodo: use um eletrodo mais longo ou queime a uma profundidade menor para que o porta-ferramenta permaneça acima da peça.

Sobre a margem permitida da queima lateral (cada mensagem começa com "sinker side burn:"):

- Uma folga maior que a subdimensão do eletrodo: escolha uma condição cuja folga se ajuste à subdimensão.
- Um movimento maior que a subdimensão menos a folga: mova menos a parede ou use um eletrodo com maior subdimensão.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (um Sinker Side Burn se move ao longo de um único eixo e não aceita órbita; faça a órbita com um Sinker Burn).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
