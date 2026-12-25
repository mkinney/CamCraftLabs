+++
title = "API de pós-processadores"
description = "O manifesto .cps, os hooks, os registros, as funções auxiliares e o fluxo de depuração."
weight = 8
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Um pós-processador do CamCraft é um arquivo JavaScript simples com a extensão `.cps`. O mecanismo o avalia uma vez e depois chama os seus hooks para cada registro de entrada. Não há importações, chamadas ao sistema de arquivos nem conexões com o comando. Use esta referência para examinar um pós-processador carregado por **Load post (.cps)**.

Esta página descreve o formato próprio do CamCraft. As suas fontes são `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` e `crates/post/src/post/`. O código define o comportamento atual.

## Manifesto

Defina os valores do manifesto no nível superior, antes dos hooks. Os indicadores booleanos de capacidade devem ser `true`. Defina um indicador somente depois que o pós-processador implementar e testar esse comportamento. Uma declaração não implementa o suporte no comando.

| Propriedade | Valor e finalidade |
|---|---|
| `description` | Nome do pós-processador legível por pessoas, também usado nas recusas. |
| `vendor` | Texto do autor ou do fornecedor. Os novos pós-processadores do projeto usam `"Camcraft"`. |
| `legal` | Texto legal ou de procedência. |
| `certificationLevel` | Metadados descritivos de compatibilidade; não certificam a segurança da máquina. |
| `minimumRevision` | Metadados descritivos de revisão; não selecionam a semântica do mecanismo. |
| `extension` | Sufixo de saída, como `"nc"`, para os nomes de arquivo gerados pelo aplicativo. A CLI independente usa o caminho de saída informado explicitamente. |
| `setCodePage` | Atribuição de metadados de compatibilidade usada por pós-processadores existentes; não configura um codificador de saída. |
| `capabilities` | Máscara numérica: 1 para fresagem, 2 para torneamento. O aplicativo a usa para avaliar qual fuso o pós-processador aciona. |
| `serves` | String ou array com o tipo de máquina: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Os pós-processadores integrados também têm uma identidade no registro. |
| `programUnits` | Unidades de programa suportadas, normalmente `"mm inch"` ou `"mm"`. Um pedido em polegadas exige `inch`. |
| `endUnits` | Palavras de unidade, como `"G20 G21"` ou `"G700 G710"`; `"note"` permite usar uma nota no lugar delas. Obrigatório para a opção EndUnits. |
| `coolantModes` | Lê `Coolant` e grava o código de fluido de corte selecionado para a máquina. Sem ela, os pedidos que não sejam de fluido de corte por inundação são recusados. |
| `afterModes` | Implementa `AfterOperation`, incluindo as paradas ou os movimentos para a posição inicial solicitados e as paradas para troca de preparação. |
| `liveTooling` | Implementa o trabalho radial com ferramenta acionada usando ângulos C do fuso. |
| `partInSpindle` | Grava em uma fresadora uma seção de peça no fuso: o `G43 H` da matéria-prima, o deslocamento de ponto zero da estação na mesa da máquina e `M3` ou `M4`, sem troca de ferramenta, e X como raio. |
| `axisInversion` | Implementa o fluxo X/Y espelhado do motor, incluindo as mudanças de arcos e de correção. Também é obrigatório para inversões do sistema de coordenadas da peça. |
| `probeAxisInversion` | Implementa a apalpação verificada em eixos da máquina espelhados. |
| `threadHands` | Lê `SpindleDirection` e grava o sentido de rotação do fuso necessário para o sentido da rosca. |
| `workOffsetIndex` | Recebe `WorkOffset` como um número com base 1. Sem essa declaração, os deslocamentos de ponto zero 1–6 chegam como `G54`–`G59`. |
| `workOffsetMax` | Maior número de deslocamento de ponto zero suportado; o padrão é 6. Uma declaração válida é um número inteiro de 1 a 1000. |
| `failOnWarning` | `true` faz recusar o programa completo se o motor ou o script informar um aviso. |
| `continuousThreading` | Implementa os recuos momentâneos para quebra de cavaco como uma única cadeia sincronizada. O manual do comando deve confirmar o suporte à sincronização entre blocos consecutivos. |
| `taperThreading` | Lê `TaperThread` e o `Taper` da rosca (variação do diâmetro por comprimento ao longo da rosca) e grava uma rosca cônica com as palavras de conicidade do comando (passes `G32 X Z F`, ou a palavra `R` de `G76`, no pós-processador de torno Fanuc). Sem essa declaração, uma rosca cônica é recusada, nunca é gerada como rosca reta. |
| `rotariesBeforeTraverse` | `true` indica que o script gira os eixos rotativos até a orientação de cada seção, na altura Z segura, antes do primeiro deslocamento em X/Y. A verificação do primeiro deslocamento então considera a peça na orientação da própria operação. Sem essa declaração, a verificação considera todas as orientações que o programa anterior pode deixar. Um script do próprio usuário que a declare recebe uma nota na trajetória. |
| `uprightReturn` | `true` indica que o script faz a retirada até uma altura segura e leva os eixos rotativos ao ponto zero no início de cada seção que vem depois de uma seção inclinada, antes do seu primeiro deslocamento em X/Y. Sem essa declaração, o motor recusa, citando-a pelo nome, uma seção que começa sem ângulo declarado depois de uma seção que deixou um eixo rotativo fora do ponto zero. |
| `uprightReturnModel` | O nome do modelo de máquina para o qual `uprightReturn` vale, no caso de um script que grava um eixo rotativo somente em um modelo de máquina, por exemplo `"FluidNC 4-axis"`. Em qualquer outra máquina, o motor lê o script como um que não declara `uprightReturn`. Sem essa propriedade, a declaração vale em todas as máquinas. |
| `traverseAtAxisTop` | `true` indica que o script, em cada seção, faz a retirada do eixo da ferramenta até o topo do seu curso, para a execução para que o operador verifique a altura da ponta e a trajetória X/Y, faz o primeiro deslocamento em X/Y nesse topo e depois desce até o início programado na coluna do ponto inicial. No momento do pós-processamento, a verificação do primeiro deslocamento então compara a altura da distância de segurança com o topo da matéria-prima e somente com os dispositivos de fixação da peça que estão nessa coluna. Sem essa declaração, a verificação compara a altura da distância de segurança com cada dispositivo de fixação da peça da preparação. Essa declaração só é aceita em um pós-processador fornecido com o produto: um script do próprio usuário é lido sem ela. O pós-processador Heidenhain Klartext a define. |
| `manualToolChange` | Uma lista dos modos de troca manual de ferramenta para os quais o script grava uma parada, para que o operador possa verificar cada troca de ferramenta, por exemplo `["manual-retract-top"]`. Os modos são os do `tooling.tool_change` da máquina: `manual` e `manual-retract-top`. Se a máquina declarar um modo manual que o script não lista, o motor recusa, informando o nome do pós-processador e o da máquina, antes de qualquer hook ser executado. Um script que lista um modo também pode recusar cada máquina na qual a sua sequência de parada não foi verificada, porque a retirada e a parada dependem de parâmetros da máquina. |
| `trunnionInverseKinematics` | `true` indica que o script pós-processa uma seção simultânea de 5 eixos em uma máquina AC do tipo mesa-mesa sem RTCP (`controller.rtcp: false`). O motor resolve cada bloco em `X Y Z A C` da máquina (B é 0) e fornece a cada bloco de avanço o seu avanço em tempo inverso como `InverseTimeFeed` (min^-1, para G93; nulo em um avanço rápido e no primeiro bloco de posicionamento). `FeedRate` continua em mm/min. O motor recusa, com uma mensagem que cita o item pelo nome, um arco, um ciclo fixo, a correção de raio da ferramenta, um registro de apalpação, de roscamento, de tocha ou de jato, uma geometria de berço (trunnion) incompleta e uma posição resolvida fora do curso linear declarado. Sem essa declaração, o script recebe o fluxo sem alterações. |
| `trunnionDatum` | `true` indica que o script lê a montagem do berço (trunnion) da preparação (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, cada um `X Y Z` em mm) e grava cada bloco da seção a partir desse ponto zero de trabalho. Um PARAM ausente mantém o seu padrão: o `A.pivot` do arquivo da máquina, um deslocamento de peça nulo, o ponto zero no centro do prato C. Sem essa declaração, o motor recusa, citando-a pelo nome, uma seção que declara um dos três. A exceção é uma seção simultânea que a etapa `trunnionInverseKinematics` pós-processa. |
| `lineEnding` | `"lf"` (o padrão) ou `"crlf"`: o final de cada linha do programa. O motor o lê depois de `onClose`, de modo que `onOpen` pode defini-lo a partir de uma opção declarada. Outros valores são recusados com uma mensagem que os cita pelo nome. |
| `linearizeArcs` | `true` grava cada registro de arco como cordas retas por meio de `onLinear`, para um comando sem G2/G3. A flecha da corda é `chordTolerance` (mm, 0.01 quando não declarada). O motor lê os dois depois de `onOpen`; um `chordTolerance` que não seja um número positivo é recusado com uma mensagem que o cita pelo nome. |
| `explains` | `"paren"` ou `"semi"`. O pós-processador deve acrescentar `explain(...)` aos seus blocos. |
| `commentMax` | Comprimento máximo do comentário explicativo, incluindo os delimitadores; o padrão é 60. Deve ser um número inteiro de 8 a 255 quando Explain está ativado. |
| `explainWords` | Significados opcionais do dialeto: texto, `""` para omitir um significado ou `{said: "...", takes: "S"}` para incluir uma palavra de valor. |
| `explainTool` | `"station-offset"` para palavras de ferramenta de torno, como T0101; caso contrário, use a interpretação de ferramenta compartilhada. |
| `declaredOptions` | Opções tipadas exibidas pelo aplicativo hospedeiro e aceitas por meio de CLI, MCP e scripts. Veja abaixo. |
| `wireEdm` | Implementa seções de corte a fio, incluindo a condição de EDM delas. |
| `floatingTapping` | Implementa o rosqueamento com macho em suporte flutuante solicitado explicitamente. Não transforma o rosqueamento rígido em rosqueamento flutuante. |
| `tapChipBreak` | Grava o incremento de um rosqueamento com macho com quebra de cavaco (um ciclo de rosqueamento com `Q` acima de zero) em um ciclo que mantém o fuso e o avanço sincronizados, ou o recusa com uma mensagem que o cita pelo nome. Sem essa declaração, um rosqueamento com quebra de cavaco é recusado. Somente o pós-processador Fanuc a define: `Q` em `G84` depois de `M29 S`, com a sua opção **Rigid tap M29 before G84** ativada. |
| `fineBoring` | Implementa um ciclo de mandrilamento fino com o seu deslocamento lateral medido. |
| `millSpindleReverse` | Implementa M04 para uma ferramenta de fresagem de corte à esquerda. |
| `leftHandTapping` | Lê `TapHand left` e grava um ciclo de rosqueamento à esquerda com macho (G74 sob M04 no pós-processador Haas). Sem essa declaração, um macho à esquerda é recusado. |
| `wcsRotation` | Implementa a rotação do sistema de coordenadas da peça no lado do comando. A máquina também deve declarar suporte à rotação de coordenadas. |
| `toolChangeMacros` | Strings NC opcionais `{before: "...", after: "..."}` em torno da primeira troca de ferramenta e de cada número de ferramenta diferente. Números de ferramenta repetidos ainda chamam o hook. |

Defina `workOffsetName(n)` para mostrar na interface o nome que o comando dá ao deslocamento de ponto zero indexado `n`. É um auxiliar de exibição, não um hook de movimento. Uma preparação com a peça no fuso pós-processa cada seção no deslocamento de ponto zero da estação da ferramenta na mesa da máquina, e não na posição de deslocamento de ponto zero da preparação. A recusa do deslocamento de ponto zero girado cita essa palavra da estação. A simulação NC faz o mesmo para uma preparação ativa com a peça no fuso: um programa que declara uma palavra de estação é recusado, com uma mensagem que cita os nomes (a palavra, a ferramenta na mesa da máquina e a preparação, e uma origem fornecida por quem faz a chamada não suspende a recusa), e uma palavra que nenhuma estação em uso declara é recusada como uma divergência que cita as palavras das estações. O pós-processador dispõe essa seção no meridiano XZ e espelha uma estação `+X`, o que o referencial da simulação não consegue inverter. O código G pós-processado não muda. Um deslocamento de ponto zero girado em uma preparação com a peça no fuso é recusado, com o motivo: a seção da estação na mesa da máquina é a posição da peça vista pela ferramenta na mesa da máquina e não leva nenhuma rotação do sistema de coordenadas da peça. A simulação NC também recusa um sistema de coordenadas da peça girado, porque só mapeia um sistema de coordenadas da peça alinhado aos eixos (uma origem e um sinal de eixo, sem rotação).

Um `serves` não declarado não admite trabalhos de plasma nem de EDM. Em outras máquinas, o aplicativo também verifica se o pós-processador usa um dialeto de fresagem ou de torneamento.

Cada entrada de `declaredOptions` tem um `type` e um `default` correspondente. Os tipos são `boolean`, `integer`, `number`, `string` e `enum`. Os campos opcionais são `title`, `description`, `group`, `min` e `max`. Um enum precisa de `choices` não vazio: strings ou objetos `{id, title}`. Por exemplo: `declaredOptions = { pauses: {type: "boolean", default: false} };`. O pós-processador lê o valor resolvido como `postOptions.pauses`. Os nomes de opções do aplicativo hospedeiro, incluindo `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` e `BetweenSetups`, são reservados.

## Ordem e argumentos dos hooks

A inicialização carrega o script, valida as opções e as transformações de coordenadas suportadas e depois publica `machine`, `program`, `programTools` e `postOptions`. Ela chama `onOpen()` uma vez. Em seguida, os registros são executados na ordem do fluxo. A tabela descreve eventos, e não uma exigência de chamar todas as linhas. `onClose()` é executado uma vez depois do último registro.

| Evento | Hooks e argumentos |
|---|---|
| Início do programa | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Um parâmetro `SpindleSpeed` chama em seguida `onSpindleSpeed()` sem argumentos. |
| `TOOL` | `onToolChange(number, name)`, dentro de quaisquer macros de troca de ferramenta. |
| Limites de seção | `onSection()` e `onSectionEnd()`. O rótulo não é um argumento. |
| Movimento | Primeiro `onCommand(name)`: `Rapid`, `Linear` ou `Circular`; depois `onRapid()`, `onLinear()` ou `onCircular()`. Um mergulho usa `onPlunge()` se estiver definido; caso contrário, `onLinear()`. |
| Ciclo | `onCommand("Drilling")`, depois `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` para um tempo de espera positivo e `onCycleEnd()`. |
| Aviso | `onComment(text)`. Continua sendo um aviso contabilizado, mesmo que o hook não emita nada. |
| Compensação | `onRadiusCompensation(side)`, em que side é `left`, `right` ou `off`. |
| Limites do ciclo de rosca | `onThreadCycle()` e `onThreadCycleEnd()`. Os passes de movimento explícitos ainda vêm em seguida; um pós-processador de ciclo nativo deve filtrar ele mesmo esses passes. |
| Manuseio da peça | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Solicitação de medição | `onProbe()`. Isso é separado do movimento de apalpação. |
| Movimento e resultado de apalpação | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Cabeçalho de plasma e tocha | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marcação | `onMark()`: uma marca no ponto em que terminou o último registro de movimento, sob um cabeçalho `PLASMA` que informa `MARK<ms>`. `properties.MarkDwell` é o tempo em segundos. `properties.MarkHead` é `torch` ou `marker`; para `marker`, `machine.markingHead` fornece `dx`, `dy` (mm), `on` e `off`, ou é `null` quando o arquivo da máquina não declara nenhum cabeçote de marcação. O motor recusa um `MARK` quando o script não tem `onMark`, quando nenhum cabeçalho informa o tempo de espera ou quando a tocha está acesa. |
| Bloqueio do THC do plasma | `onThcOff()` inicia o bloqueio do controle de altura antes do primeiro movimento dele. `onThcOn()` encerra o bloqueio depois do último movimento dele. Os dois hooks não recebem argumentos. |
| Tempo de espera da tocha de plasma | `onTorchDwell(seconds)`: a tocha acesa fica parada durante `seconds` (0.001 a 60) no ponto em que terminou o último registro de movimento: é o tempo de espera da regra de cantos em um canto vivo. O motor recusa um `DWELL` quando o script não tem `onTorchDwell` ou quando nenhuma tocha está acesa. |
| Sinal nomeado do plasma | `onSignalOn()` inicia o sinal antes do primeiro movimento dele. `onSignalOff()` o encerra depois do último movimento dele. Os dois hooks não recebem argumentos; o nome está em `properties.Signal`. |
| Jato do corte a jato d'água | `onJetOn()` e `onJetOff()`: o jato abre antes do próximo registro de movimento e fecha depois do anterior, sob o cabeçalho `WATERJET` da seção. |
| Fim do programa | `onClose()` |

Somente o literal `false` retornado por `onCommand` filtra esse movimento ou ciclo. O motor conta os registros filtrados e os mostra no rastreamento. Um movimento filtrado não move a posição do motor: o próximo registro começa no último ponto que o programa gravou. Um ciclo filtrado ainda inicia a próxima cadeia no furo (X, Y, R). Um programa com um registro filtrado está incompleto. O app o recusa e não grava nenhum arquivo; a recusa informa a contagem e cada `message()` do pós. A ferramenta `post` também o recusa, a menos que você informe `--allow-swallowed`. Os hooks de ciclo de vida, incluindo os eventos de apalpação e de tocha, não passam por `onCommand`. A maioria dos hooks pode estar ausente, mas o motor recusa a falta de hooks para correção, apalpação protegida ou controle da tocha quando esses registros ocorrem. Os bloqueios de THC e os sinais nomeados exigem os dois hooks do seu par e uma tocha acesa. Qualquer outro comportamento sem suporte deve chamar `message()` com uma causa clara.

## Registros de entrada

O fluxo `.cnc` começa com `; HSMW-CNC v1`. Sem esse cabeçalho, o parser aceita o formato legado `.cl`. A geometria usa micrômetros inteiros; os avanços usam mm/min multiplicados por 1000; as palavras de eixo rotativo usam miligraus. Os hooks recebem milímetros, mm/min, graus e segundos. O parser normaliza os marcadores de ciclo legados para a ordem do programa antes de atribuir os índices de registro para o rastreamento.

| Registro | Conteúdo |
|---|---|
| `PARAM name value` | Valor nomeado; as strings podem conter espaços. Os valores reais usam seis casas decimais no gravador. |
| `WARN text` | Aviso de verificação, contado e passado a `onComment`. |
| `TOOL number name` | Número da ferramenta na biblioteca (a partir de 1) e o nome dela. |
| `SECTION label` / `ENDSECTION` | Limites da operação. |
| `Rapid X i Y i Z i` | Ponto final absoluto do avanço rápido. |
| `Feed X i Y i Z i F i` | Ponto final absoluto do movimento em avanço e o avanço. |
| `Plunge X i Y i Z i F i` | Ponto final absoluto do mergulho e o avanço. |
| `Arc CW` ou `Arc CCW`, seguido de XYZ/F e duas palavras de centro | `I J` seleciona XY, `I K` seleciona XZ, `J K` seleciona YZ. Os centros são absolutos, apesar do nome da propriedade `IJKIncrement`. |
| Sufixo de movimento `A i B i C i` | Ângulos comandados da ferramenta. Eles localizam a ponta; não implicam correção de pivô. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ciclo fixo. R é a altura de retirada, ENTRY a altura de entrada, Q o incremento de cada penetração da furação intermitente, P o tempo de espera em milissegundos, AT a âncora da cadeia. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Ativa ou cancela a correção no próximo movimento. Sem WEAR, a trajetória seguinte é o contorno da peça; com WEAR, é a trajetória do centro da fresa. |
| `THREAD …` / `THREAD END` | Descrição do ciclo de roscamento nativo em torno de passes explícitos. As palavras obrigatórias estão listadas abaixo. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manuseio de peças; as estações de transferência são numeradas a partir de 1. |
| `PROBE i` | Solicitação de tolerância de medição. |
| `GUARD x y z F feed` | Posicionamento protegido do apalpador, com parada ao contato. |
| `TOUCH x y z EXPECT x y z F feed M index` | Alvo do apalpador, ponto de disparo esperado, avanço e índice de medição. Use `-` para nenhuma medição. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Recuo incremental após um disparo do apalpador, ponto final esperado e avanço. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Resultado do apalpador: definir o deslocamento n (0–5) ou apenas confirmar. Repita os grupos AXIS para os eixos medidos. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Largura do corte, alturas, retardo, correção e modo de avanço da seção. As alturas e o retardo não informados ficam a cargo da automação do controlador. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcionalmente `PARENTid SMALLfactor` | Inicia um contorno; SMALL é um fator de avanço multiplicado por 1000. |
| `TORCH OFF Cid` | Encerra o mesmo contorno. Nenhum avanço rápido é permitido enquanto a tocha estiver acesa. |
| `MARK` | Uma marca (um puncionamento de centro) no fim do registro de movimento anterior. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Bloqueio de altura da tocha de plasma e sinais nomeados. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Cabeçalho de uma seção de jato d'água, antes da respectiva `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Abre ou fecha o jato para um contorno. |
| `START X i Y i Z i` / `END` | Marcadores de posição legados, consumidos sem hook. |

Os tipos de ciclo são `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` e `FINEBORE`. O parser também aceita palavras com chave, juntas ou separadas, como `X1000`, `X 1000`, `X:1000` ou `X=1000`. Os registros de rosca exigem `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; os indicadores opcionais são `ALT 1`, `REP 1`, `DIP 1` e `AIR 1` (o avanço de penetração do ciclo em avanço rápido é feito no vazio, livre do material). LEAD é um valor decimal em milímetros; ANGLE é em graus. As outras palavras de geometria são em micrômetros. HAND é `right` ou `left`.

## Propriedades disponíveis para os hooks

`properties` (também `W`) contém os parâmetros acumulados e os valores do registro atual. Teste os valores opcionais antes de usar. As palavras de eixo rotativo que faltam ficam ausentes, em vez de valer zero. Subtraia `OriginX/Y/Z` das posições absolutas para a saída relativa ao deslocamento de ponto zero. Não subtraia a origem dos incrementos. O motor aplica as transformações declaradas do sistema de coordenadas da peça e dos eixos da máquina antes dos hooks.

| Propriedades | Significado |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Ponto antes do registro e o ponto final dele, em mm. Em um ciclo, XYZ são o centro em XY e o Z do fundo. |
| `A`, `B`, `C` | Ângulos comandados opcionais, em graus. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objeto de centro absoluto `{I,J}`, `{I,K}` ou `{J,K}`; plano `XY`, `XZ`, `YZ`; sentido `CW` ou `CCW`. |
| `FeedRate` | Avanço em mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identificação e geometria da ferramenta. O raio de canto só é incluído quando é positivo. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; solicitações opcionais de fuso `reverse`; trabalho opcional `radial` com ferramenta acionada. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Índice do deslocamento ou palavra G legada, e origem da preparação em mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Limites do material bruto e raio de varredura no torneamento, em mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Letras X/Y invertidas; guinada do sistema de coordenadas da peça em graus; modo de rotação `bake` ou `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Solicitação de fluido de corte, ação de fim de seção e nome da próxima preparação em uma troca de preparação. Fluido de corte não informado significa inundação; ação não informada significa continuar. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Alturas da seção em mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identificação e comentários; a orientação de torno 1–9 também define o ponto de controle da ponta para as seções de torneamento aplicáveis. |
| `command` | Nome do evento de movimento ou de ciclo de vida. |
| `Advance`; `From`, `To`; `Tolerance` | Avanço de carga em mm, estações de transferência, tolerância de medição em mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Lado, raio em mm e `control` ou `wear`. |
| `CycleType`, `TappingMode` | Intenção do ciclo; FLOATINGTAP se torna `TAP` com `floating`, enquanto TAP usa `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Alturas de retirada/entrada do ciclo, incremento de cada penetração da furação intermitente em mm, tempo de espera em segundos, avanço; o avanço de um ciclo legado pode ser null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avanço e Z mais baixo da cadeia expandida; deslocamento lateral do mandrilamento fino. Eles podem ser null quando não estão disponíveis. |
| `LinearMovementIncludeOpts` | `{L:[1]}` para mergulhos. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Ponto final e dimensões do ciclo de rosca. Os ângulos são em graus, os comprimentos em mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Booleanos do ciclo de rosca. Um PARAM anterior também pode nomear ChipBreakDips. |
| `SetWorkOffset` | Destino do resultado do apalpador: **com base 0**, 0–5 para G54–G59; -1 não define nenhum. Isto difere de WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Ponto de disparo nominal do toque do apalpador em mm, avanço de apalpação em mm/min e índice de medição (-1 para nenhum). O posicionamento protegido do apalpador também usa Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Recuo incremental da retração do apalpador em mm. O ponto EXPECT dele atualiza a posição do motor. |
| `Axes` | Array de resultados do apalpador com `{Axis, Expected, Measures}`: letra do eixo, coordenada esperada em mm e índices de medição. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Largura do corte em mm; `control`/`computer`; alturas opcionais em mm e retardo em segundos; `auto`/`stated`; sentido invertido. Apagados em ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id do contorno da tocha, `outer`/`inner`/`open`, contorno pai opcional e fator de avanço. |
| `EdmCondition`, `WireSide` | Id da condição do fio e comentário `die`/`punch`. Os movimentos do fio descrevem a trajetória do centro do fio. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Condição da eletroerosão por penetração, pickup em mm, tipo e raio da órbita. O pós atual de eletroerosão por penetração recusa uma órbita. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Graus de conicidade, deslocamentos da guia superior em mm ou descrição do pareamento de 4 eixos. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicidade por palavra de ângulo: `angle`, `mitre`/`cone`, Z do plano programado, ângulo com sinal. Eles substituem U/V quando aplicável. |

## Globais e auxiliares do prelúdio

`currentPosition` é a posição `{X,Y,Z}` antes do registro de movimento atual. `program` contém `{number, numbered, comment}`; `programNumber` é o mesmo número. O número padrão é 1; o comentário padrão é vazio. `programTools` é um array de `{number, name, diameter, kind}` para os cabeçalhos. `postOptions` contém as escolhas do host e as opções declaradas já resolvidas. Use `postOptions.Units` (`mm` por padrão) para a unidade do programa. Para saída em polegadas, divida os comprimentos e os avanços por 25.4 e grave o modo de unidade antes do movimento. `machine.units` descreve as unidades do próprio arquivo da máquina.

`machine` fornece nome/modelo, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` e `safeRetractZ`. O tipo de máquina e os dados de EDM são incluídos quando aplicável. Uma altura de retirada desconhecida é null. Nunca presuma que o Z0 da máquina é seguro. A saída RTCP exige o suporte geométrico da máquina.

| Auxiliar | Comportamento |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Acrescenta a uma linha pendente. writeWord ignora null, undefined e strings vazias. |
| `writeln(s)` | Acrescenta e descarrega a linha pendente não vazia. |
| `writeBlock(...parts)` | Descarrega uma linha pendente, une as partes não vazias com espaços e emite um bloco. |
| `writeAddress(letter, value, dp)` | Acrescenta uma letra e um número formatado; ignora valores null/undefined. Não adiciona um espaço. |
| `writeComment(s)` | Emite parênteses; substitui por espaços os parênteses internos e os caracteres de controle. |
| `writeBlankLine()`; `linesWritten()` | Emite uma linha vazia; descarrega e retorna a contagem de linhas de saída. |
| `getProperty(k)`; `setProperty(k,v)` | Lê ou altera o objeto de propriedades atual. |
| `message(s)` | Adiciona um aviso. Não emite nenhum texto NC e impede a gravação pelo app. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Decimais fixas com os zeros à direita removidos; o padrão são 3 decimais. Números inválidos se tornam `"0"`; valide primeiro. Eles não convertem unidades. |
| `formatFeed(v)` | Arredonda um avanço finito positivo para um inteiro; valores inválidos ou não positivos se tornam `"0"`. |
| `setLanguageVersion(v)` | Aceito e ignorado. |
| `explain(...words)` | Comentário explicativo, ou texto vazio quando Explain está desativado. Também aceita um array. O pós deve acrescentá-lo. |
| `rotaryRate(letter)` | Limite de avanço rotativo da máquina ou, na falta dele, o limite de avanço rápido, em graus/min; 0 quando não informado. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Limita o avanço com base no comprimento linear em mm e em pares `[degrees, degrees/min]`. O modo é `composite` ou `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Retorna `{feed,capped}` ou `{refuse:text}` para a geometria pós-processada. prev guarda os ângulos anteriores; o incremento e a origem descrevem o arredondamento da saída. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Relê o avanço arredondado em mm/min; produz uma palavra F limitada e arredondada de forma conservadora, ou texto vazio abaixo do mínimo utilizável. |

O mecanismo é dono do buffer de saída `OUT`, da linha pendente `LINE` e do array de avisos `MESSAGES`. Use as funções auxiliares em vez de alterar esses buffers diretamente. O `onComment` padrão reproduz o texto. Os hooks de peça padrão gravam comentários; o `onProbe` padrão grava a tolerância como comentário. Esses padrões não implementam um alimentador, uma transferência de estação nem um protocolo de medição.

Não dependa da hora nem de aleatoriedade. Entradas iguais devem produzir saídas iguais. Os hooks têm limites definidos para laços, recursão, pilha e saída. Ultrapassar um limite é um erro, não uma permissão para publicar um programa parcial.

## Recusas: causa e correção

O aplicativo verifica o documento antes de executar um pós-processador. Ele também rejeita qualquer aviso do mecanismo. Em caso de recusa, um arquivo de saída existente permanece inalterado. A ferramenta independente trata os avisos de outra forma, descrita abaixo. As mensagens podem incluir o nome da operação, da preparação, da máquina ou do pós-processador antes do texto desta tabela. Leia esses nomes para localizar a configuração afetada.

| Texto da mensagem ou palavras que a identificam | Causa e correção |
|---|---|
| `no operations to post` / `every operation is suppressed` | Crie uma operação ou inclua uma no programa. |
| `fix the tool before posting` | Ferramenta ausente ou inadequada. Selecione uma ferramenta válida antes da geração. |
| `no toolpath yet - generate it first` | Gere a operação indicada. |
| `inputs moved since generation - regenerate before posting` | Uma entrada mudou. Gere novamente e verifique a operação. |
| `post blocked -` seguido de problemas de verificação | Corrija o problema indicado de invasão da peça (gouge), colisão, limite, fixação da peça, revisão ou preparação. Consulte [Como ler uma recusa](@/guide/reference/refusals.md). |
| Tipo de máquina e pós-processador incompatíveis; `serves` | Selecione um pós-processador para o tipo real da máquina. Um pós-processador personalizado deve declarar os tipos que implementa. |
| Unidade do programa / `programUnits` | Selecione uma unidade de programa compatível ou um pós-processador testado para essa unidade. |
| `EndUnits` / `endUnits` | Remova a mudança de unidade final solicitada ou use um pós-processador que a implemente. |
| `Explain G-code is on` | Desative o Explain ou implemente uma forma de comentário compatível. Corrija um commentMax ou uma tabela de explicações inválidos. |
| `does not declare coolantModes` | Use Flood ou um pós-processador que leia o fluido de corte solicitado. Um código de fluido de corte ausente na máquina também precisa ser corrigido. |
| `does not declare afterModes` | Use Continue, selecione um modo Between setups (entre preparações) adequado ou use um pós-processador que grave a parada ou o retorno à posição inicial exigidos. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` ou `millSpindleReverse` | O pós-processador não consegue expressar o comportamento solicitado do fuso ou da rosca. Selecione um pós-processador testado que o suporte; não adicione apenas um indicador. |
| `floatingTapping is not declared` / deslocamento ou capacidade de mandrilamento fino | Use um pós-processador que implemente esse ciclo. No mandrilamento fino, verifique o deslocamento lateral gerado. O pós-processador Fanuc grava `G76` com `Q` somente quando o arquivo da máquina declara `spindle.orientation: true` e `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` ou `-Y`, conforme definido pelo parâmetro No. 5101 do comando) e o deslocamento da operação está nessa direção. |
| `does not declare tapChipBreak` | Use o pós-processador Fanuc com a opção **Rigid tap M29 before G84** ativada ou escolha o ciclo de rosqueamento simples. Não adicione apenas o indicador: o comando deve manter o fuso e o avanço sincronizados enquanto o macho recua. |
| `work offset … is not a work offset number` | Defina um número inteiro de deslocamento de ponto zero de 1 a 1000, respeitando o limite do pós-processador. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Selecione um deslocamento de ponto zero compatível com o comando e o pós-processador ou use um pós-processador que o suporte. |
| `axisInversion` / `probeAxisInversion` / recusa por eixo invertido | Use um pós-processador testado para a configuração real dos eixos. Corrija uma definição de eixo da máquina que não seja suportada. |
| `WcsRotation Control` / `wcsRotation` | Use Bake into XY ou um comando e um pós-processador compatíveis. A rotação pelo comando não pode ser combinada com eixos invertidos. |
| `on a rotated work offset is not supported` | Use uma preparação sem rotação para o comportamento indicado de apalpação, EDM, rosqueamento, ferramenta acionada, eixo rotativo ou arco fora do plano XY. |
| `does not define onRadiusCompensation` | Use a compensação pelo computador ou implemente os hooks de compensação do comando e entradas e saídas seguras. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` ou `onProbeResult` | Use um pós-processador com o protocolo de apalpação protegida exigido. Um avanço simples não é um substituto seguro. |
| `wireEdm` / `does not serve a sinker EDM` | Selecione o pós-processador EDM correto e forneça os dados de condições e códigos da máquina. |
| Aviso de tocha/cabeçalho/contorno | Corrija o fluxo: um único cabeçalho, ids ON/OFF correspondentes, nenhum avanço rápido com a tocha acesa e nenhuma tocha acesa no fim de uma seção ou do programa. Implemente os dois hooks da tocha. |
| `post blocked - … warning(s)` | Examine todos os avisos, inclusive os WARN do fluxo e as chamadas de mensagem do script. Corrija a causa e execute o pós-processador novamente. |
| `post engine:` / erro de script / erro de análise sintática | Corrija a linha do código-fonte, o registro de entrada, a opção ou o dado da máquina indicado. |
| `post output line limit exceeded` / limite de laços ou de recursão | Elimine a expansão ou a recursão descontrolada. Não use uma saída parcial. |

Os pós-processadores também podem recusar limites específicos do comando: velocidade de rotação, retirada segura, distância de segurança, avanço de ciclo fixo, suporte a rosqueamento com macho ou condição de EDM. Use o dado indicado para corrigir a máquina ou a operação. Mantenha a recusa enquanto o comportamento do comando não for confirmado.

## Executar um pós-processador separadamente

A partir de um checkout do código-fonte, compile apenas a ferramenta independente:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Nas versões instaladas, é possível chamar `post` diretamente (`post.exe` no Windows). Adicione `--machine path/to/machine.mch` para fornecer os dados da máquina. Adicione `--option key=value`, que pode ser repetido, para as opções declaradas; a ferramenta valida a chave, o tipo e o intervalo. `--units` aceita somente `mm` ou `inch`. `--program <n>` define o número do programa da palavra O (1 a 99999), e `--comment <text>` define o comentário do programa na linha da palavra O. Por exemplo, `--option airTest=true` produz um programa de teste de corte em vazio para Haas. Os três caminhos posicionais são sempre o script, o fluxo de entrada e o programa de saída.

Leia `example.nc`, a lista de avisos e `trace.txt`. Um bloco do rastreamento indica o registro de entrada e as linhas que ele produziu. Um registro filtrado mostra `(no output)`; os blocos de cabeçalho e de fim não têm índice de registro. Os diagnósticos de JavaScript identificam `user.cps` com posições no código-fonte contadas a partir de 1.

**Esta ferramenta não executa a verificação do documento.** Ela grava a saída e retorna sucesso mesmo quando o mecanismo emite avisos. Há uma exceção: quando `onCommand` filtrou um registro, a ferramenta não grava nenhum programa e retorna falha. `--allow-swallowed` grava o programa incompleto; um movimento descartado ainda permanece no último ponto gravado, e um ciclo descartado ainda começa no furo. Os avisos vão para stderr, ou para `--log` quando fornecido, também nessa falha, e o rastreamento também é gravado. Um log só é gravado quando há avisos, portanto um log antigo pode estar desatualizado; use caminhos novos em cada execução. Erros de análise sintática, de script, de opção e de arquivo retornam falha. A ferramenta grava o programa, o log e o rastreamento em um arquivo temporário ao lado do destino e depois o renomeia sobre o destino. Se uma gravação falhar, o erro indica o arquivo, e um programa que já estava nesse caminho permanece como estava: nenhum programa gravado pela metade fica com o nome dele. Não envie esta saída de depuração a uma máquina como se fosse um programa verificado.

## Pequeno exemplo completo

Este pós-processador produz um rastreamento em texto, não um código G executável. Ele recusa deliberadamente os outros tipos de movimento, para que um registro não suportado permaneça visível. Salve-o como `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Salve isto como `example.cnc` e execute o comando acima:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

A saída são exatamente estas quatro linhas, cada uma terminada por uma quebra de linha:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
