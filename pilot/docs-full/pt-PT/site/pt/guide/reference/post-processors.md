+++
title = "API de pós-processadores"
description = "O manifesto .cps, os hooks, os registos, as funções auxiliares e o fluxo de depuração."
weight = 8
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Um pós-processador do CamCraft é um ficheiro JavaScript simples com a extensão `.cps`. O motor avalia-o uma vez e depois chama os respetivos hooks para cada registo de entrada. Não há importações, chamadas ao sistema de ficheiros nem ligações ao comando. Utilize esta referência para examinar um pós-processador carregado através de **Load post (.cps)**.

Esta página descreve o formato próprio do CamCraft. As suas fontes são `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` e `crates/post/src/post/`. O código define o comportamento atual.

## Manifesto

Defina os valores do manifesto no nível superior, antes dos hooks. Os indicadores booleanos de capacidade têm de ser `true`. Defina um indicador apenas depois de o pós-processador implementar e testar esse comportamento. Uma declaração não implementa o suporte no comando.

| Propriedade | Valor e finalidade |
|---|---|
| `description` | Nome do pós-processador legível por pessoas, também utilizado nas recusas. |
| `vendor` | Texto do autor ou do fornecedor. Os novos pós-processadores do projeto utilizam `"Camcraft"`. |
| `legal` | Texto legal ou de proveniência. |
| `certificationLevel` | Metadados descritivos de compatibilidade; não certificam a segurança da máquina. |
| `minimumRevision` | Metadados descritivos de revisão; não selecionam a semântica do motor. |
| `extension` | Sufixo de saída, como `"nc"`, para os nomes de ficheiro gerados pela aplicação. A CLI autónoma utiliza o caminho de saída indicado explicitamente. |
| `setCodePage` | Atribuição de metadados de compatibilidade utilizada por pós-processadores existentes; não configura um codificador de saída. |
| `capabilities` | Máscara numérica: 1 para fresagem, 2 para torneamento. A aplicação utiliza-a para avaliar que fuso o pós-processador aciona. |
| `serves` | String ou array com o tipo de máquina: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Os pós-processadores integrados também têm uma identidade no registo. |
| `programUnits` | Unidades de programa suportadas, normalmente `"mm inch"` ou `"mm"`. Um pedido em polegadas exige `inch`. |
| `endUnits` | Palavras de unidade, como `"G20 G21"` ou `"G700 G710"`; `"note"` permite utilizar uma nota em vez delas. Obrigatório para a opção EndUnits. |
| `coolantModes` | Lê `Coolant` e escreve o código de fluido de corte selecionado para a máquina. Sem esta propriedade, os pedidos que não sejam de fluido de corte por inundação são recusados. |
| `afterModes` | Implementa `AfterOperation`, incluindo as paragens ou os movimentos para a posição inicial solicitados e as paragens para mudança de preparação. |
| `liveTooling` | Implementa o trabalho radial com ferramenta acionada utilizando ângulos C do fuso. |
| `partInSpindle` | Escreve numa fresadora uma secção de peça no fuso: o `G43 H` da matéria-prima, o deslocamento de ponto zero da estação na mesa da máquina e `M3` ou `M4`, sem mudança de ferramenta, e X como raio. |
| `axisInversion` | Implementa o fluxo X/Y espelhado do motor, incluindo as alterações de arcos e de correção. Também é obrigatório para inversões do sistema de coordenadas da peça. |
| `probeAxisInversion` | Implementa a apalpação verificada em eixos da máquina espelhados. |
| `threadHands` | Lê `SpindleDirection` e escreve o sentido de rotação do fuso necessário para o sentido da rosca. |
| `workOffsetIndex` | Recebe `WorkOffset` como um número com base 1. Sem esta declaração, os deslocamentos de ponto zero 1–6 chegam como `G54`–`G59`. |
| `workOffsetMax` | Número de deslocamento de ponto zero mais elevado suportado; a predefinição é 6. Uma declaração válida é um número inteiro de 1 a 1000. |
| `failOnWarning` | `true` faz recusar o programa completo se o motor ou o script comunicar um aviso. |
| `continuousThreading` | Implementa os recuos momentâneos para quebra de apara como uma única cadeia sincronizada. O manual do comando tem de confirmar o suporte da sincronização entre blocos consecutivos. |
| `taperThreading` | Lê `TaperThread` e o `Taper` da rosca (variação do diâmetro por comprimento ao longo da rosca) e escreve uma rosca cónica com as palavras de conicidade do comando (passes `G32 X Z F`, ou a palavra `R` de `G76`, no pós-processador de torno Fanuc). Sem esta declaração, uma rosca cónica é recusada, nunca é pós-processada como rosca reta. |
| `rotariesBeforeTraverse` | `true` indica que o script roda os eixos rotativos até à orientação de cada secção, na altura Z segura, antes do primeiro deslocamento em X/Y. A verificação do primeiro deslocamento considera então a peça na orientação da própria operação. Sem esta declaração, a verificação considera todas as orientações que o programa anterior pode deixar. Um script do próprio utilizador que a declare recebe uma nota na trajetória. |
| `uprightReturn` | `true` indica que o script faz a retirada até uma altura segura e roda os eixos rotativos para o ponto zero no início de cada secção que se segue a uma secção inclinada, antes do seu primeiro deslocamento em X/Y. Sem esta declaração, o motor recusa, identificando-a pelo nome, uma secção que começa sem ângulo declarado depois de uma secção que deixou um eixo rotativo fora do ponto zero. |
| `uprightReturnModel` | O nome do modelo de máquina para o qual `uprightReturn` é válido, no caso de um script que escreve um eixo rotativo apenas num modelo de máquina, por exemplo `"FluidNC 4-axis"`. Em qualquer outra máquina, o motor lê o script como um que não declara `uprightReturn`. Sem esta propriedade, a declaração é válida em todas as máquinas. |
| `traverseAtAxisTop` | `true` indica que o script, em cada secção, faz a retirada do eixo da ferramenta até ao topo do seu curso, interrompe a execução para que o operador verifique a altura da ponta e a trajetória X/Y, faz o primeiro deslocamento em X/Y nesse topo e depois desce até ao início programado na coluna do ponto inicial. No momento do pós-processamento, a verificação do primeiro deslocamento compara então a altura da distância de segurança com o topo da matéria-prima e apenas com os dispositivos de fixação da peça que estão nessa coluna. Sem esta declaração, a verificação compara a altura da distância de segurança com cada dispositivo de fixação da peça da preparação. Esta declaração só é aceite num pós-processador fornecido com o produto: um script do próprio utilizador é lido sem ela. O pós-processador Heidenhain Klartext define-a. |
| `manualToolChange` | Uma lista dos modos de mudança manual de ferramenta para os quais o script escreve uma paragem, para que o operador possa verificar cada mudança de ferramenta, por exemplo `["manual-retract-top"]`. Os modos são os do `tooling.tool_change` da máquina: `manual` e `manual-retract-top`. Se a máquina declarar um modo manual que o script não lista, o motor recusa, indicando o nome do pós-processador e o da máquina, antes de qualquer hook ser executado. Um script que lista um modo também pode recusar cada máquina na qual a sua sequência de paragem não foi verificada, porque a retirada e a paragem dependem de parâmetros da máquina. |
| `trunnionInverseKinematics` | `true` indica que o script pós-processa uma secção simultânea de 5 eixos numa máquina AC do tipo mesa-mesa sem RTCP (`controller.rtcp: false`). O motor resolve cada bloco em `X Y Z A C` da máquina (B é 0) e fornece a cada bloco de avanço o respetivo avanço em tempo inverso como `InverseTimeFeed` (min^-1, para G93; nulo num avanço rápido e no primeiro bloco de posicionamento). `FeedRate` mantém mm/min. O motor recusa, com uma mensagem que identifica o item pelo nome, um arco, um ciclo fixo, a correção de raio da ferramenta, um registo de apalpação, de roscagem, de tocha ou de jato, uma geometria de berço (trunnion) incompleta e uma posição resolvida fora do curso linear declarado. Sem esta declaração, o script recebe o fluxo sem alterações. |
| `trunnionDatum` | `true` indica que o script lê a montagem do berço (trunnion) da preparação (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, cada um `X Y Z` em mm) e escreve cada bloco da secção a partir desse ponto zero de trabalho. Um PARAM ausente mantém a sua predefinição: o `A.pivot` do ficheiro da máquina, um deslocamento de peça nulo, o ponto zero no centro do prato C. Sem essa declaração, o motor recusa, identificando-a pelo nome, uma secção que declare um dos três. A exceção é uma secção simultânea que a etapa `trunnionInverseKinematics` pós-processa. |
| `lineEnding` | `"lf"` (a predefinição) ou `"crlf"`: o fim de cada linha do programa. O motor lê-o depois de `onClose`, pelo que `onOpen` o pode definir a partir de uma opção declarada. Os outros valores são recusados com uma mensagem que os identifica pelo nome. |
| `linearizeArcs` | `true` escreve cada registo de arco como cordas retas através de `onLinear`, para um comando sem G2/G3. A flecha da corda é `chordTolerance` (mm, 0.01 quando não declarada). O motor lê ambos depois de `onOpen`; um `chordTolerance` que não seja um número positivo é recusado com uma mensagem que o identifica pelo nome. |
| `explains` | `"paren"` ou `"semi"`. O pós-processador tem de acrescentar `explain(...)` aos seus blocos. |
| `commentMax` | Comprimento máximo do comentário explicativo, incluindo os delimitadores; a predefinição é 60. Tem de ser um número inteiro de 8 a 255 quando Explain está ativado. |
| `explainWords` | Significados opcionais do dialeto: texto, `""` para omitir um significado, ou `{said: "...", takes: "S"}` para incluir uma palavra de valor. |
| `explainTool` | `"station-offset"` para palavras de ferramenta de torno, como T0101; caso contrário, utilize a interpretação de ferramenta partilhada. |
| `declaredOptions` | Opções tipadas apresentadas pela aplicação anfitriã e aceites através de CLI, MCP e scripts. Veja abaixo. |
| `wireEdm` | Implementa secções de corte por fio, incluindo a respetiva condição de EDM. |
| `floatingTapping` | Implementa a roscagem com macho em suporte flutuante pedida explicitamente. Não transforma a roscagem rígida em roscagem flutuante. |
| `tapChipBreak` | Escreve o incremento de uma roscagem com macho com quebra de apara (um ciclo de roscagem com `Q` acima de zero) num ciclo que mantém o fuso e o avanço sincronizados, ou recusa-o com uma mensagem que o identifica pelo nome. Sem essa declaração, uma roscagem com quebra de apara é recusada. Só o pós-processador Fanuc a define: `Q` em `G84` depois de `M29 S`, com a sua opção **Rigid tap M29 before G84** ativada. |
| `fineBoring` | Implementa um ciclo de mandrilagem fina com o respetivo desvio lateral medido. |
| `millSpindleReverse` | Implementa M04 para uma ferramenta de fresagem de corte à esquerda. |
| `leftHandTapping` | Lê `TapHand left` e escreve um ciclo de roscagem à esquerda com macho (G74 sob M04 no pós-processador Haas). Sem essa declaração, um macho à esquerda é recusado. |
| `wcsRotation` | Implementa a rotação do sistema de coordenadas da peça do lado do comando. A máquina também tem de declarar suporte para a rotação de coordenadas. |
| `toolChangeMacros` | Cadeias de texto NC opcionais `{before: "...", after: "..."}` em torno da primeira troca de ferramenta e de cada número de ferramenta diferente. Os números de ferramenta repetidos continuam a chamar o hook. |

Defina `workOffsetName(n)` para mostrar na interface o nome que o comando dá à deslocação indexada `n`. É um auxiliar de apresentação, não um hook de movimento. Uma preparação com a peça no fuso pós-processa cada secção na deslocação do zero peça da estação da ferramenta na mesa da máquina, e não na posição de deslocação do zero peça da preparação. A recusa da deslocação do zero peça rodada indica essa palavra da estação. A simulação NC faz o mesmo para uma preparação ativa com a peça no fuso: um programa que declare uma palavra de estação é recusado, com uma mensagem que indica os nomes (a palavra, a ferramenta na mesa da máquina e a preparação, e uma origem fornecida por quem faz a chamada não levanta a recusa), e uma palavra que nenhuma estação em uso declare é recusada como uma divergência que indica as palavras das estações. O pós-processador dispõe essa secção no meridiano XZ e espelha uma estação `+X`, o que o referencial da simulação não consegue inverter. O código G pós-processado não muda. Uma deslocação do zero peça rodada numa preparação com a peça no fuso é recusada, com o respetivo motivo: a secção da estação na mesa da máquina é a posição da peça vista pela ferramenta na mesa da máquina e não inclui qualquer rotação do sistema de coordenadas da peça. A simulação NC também recusa um sistema de coordenadas da peça rodado, porque só mapeia um sistema de coordenadas da peça alinhado com os eixos (uma origem e um sinal de eixo, sem rotação).

Um `serves` não declarado não admite trabalhos de plasma nem de EDM. Noutras máquinas, a aplicação também verifica se o pós-processador utiliza um dialeto de fresagem ou de torneamento.

Cada entrada de `declaredOptions` tem um `type` e um `default` correspondente. Os tipos são `boolean`, `integer`, `number`, `string` e `enum`. Os campos opcionais são `title`, `description`, `group`, `min` e `max`. Um enum precisa de `choices` não vazio: cadeias de texto ou objetos `{id, title}`. Por exemplo: `declaredOptions = { pauses: {type: "boolean", default: false} };`. O pós-processador lê o valor resolvido como `postOptions.pauses`. Os nomes das opções da aplicação anfitriã, incluindo `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` e `BetweenSetups`, são reservados.

## Ordem e argumentos dos hooks

A inicialização carrega o script, valida as opções e as transformações de coordenadas suportadas e depois publica `machine`, `program`, `programTools` e `postOptions`. Chama `onOpen()` uma vez. Em seguida, os registos são executados pela ordem do fluxo. A tabela descreve eventos, e não uma obrigação de chamar todas as linhas. `onClose()` é executado uma vez depois do último registo.

| Evento | Hooks e argumentos |
|---|---|
| Início do programa | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Um parâmetro `SpindleSpeed` chama em seguida `onSpindleSpeed()` sem argumentos. |
| `TOOL` | `onToolChange(number, name)`, dentro de quaisquer macros de troca de ferramenta. |
| Limites de secção | `onSection()` e `onSectionEnd()`. A etiqueta não é um argumento. |
| Movimento | Primeiro `onCommand(name)`: `Rapid`, `Linear` ou `Circular`; depois `onRapid()`, `onLinear()` ou `onCircular()`. Um mergulho utiliza `onPlunge()` se estiver definido; caso contrário, `onLinear()`. |
| Ciclo | `onCommand("Drilling")`, depois `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` para um tempo de espera positivo e `onCycleEnd()`. |
| Aviso | `onComment(text)`. Continua a ser um aviso contabilizado, mesmo que o hook não emita nada. |
| Correção | `onRadiusCompensation(side)`, em que side é `left`, `right` ou `off`. |
| Limites do ciclo de rosca | `onThreadCycle()` e `onThreadCycleEnd()`. As passagens de movimento explícitas continuam a seguir-se; um pós-processador de ciclo nativo tem de filtrar ele próprio essas passagens. |
| Manuseamento da peça | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Pedido de medição | `onProbe()`. É distinto do movimento de apalpação. |
| Movimento e resultado de apalpação | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Cabeçalho de plasma e tocha | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marcação | `onMark()`: uma marca no ponto em que terminou o último registo de movimento, sob um cabeçalho `PLASMA` que indica `MARK<ms>`. `properties.MarkDwell` é o tempo em segundos. `properties.MarkHead` é `torch` ou `marker`; para `marker`, `machine.markingHead` fornece `dx`, `dy` (mm), `on` e `off`, ou é `null` quando o ficheiro da máquina não declara nenhuma cabeça de marcação. O motor recusa um `MARK` quando o script não tem `onMark`, quando nenhum cabeçalho indica o tempo de espera ou quando a tocha está acesa. |
| Bloqueio do THC do plasma | `onThcOff()` inicia o bloqueio do controlo de altura antes do primeiro movimento dele. `onThcOn()` termina o bloqueio depois do último movimento dele. Nenhum dos dois hooks recebe argumentos. |
| Tempo de espera da tocha de plasma | `onTorchDwell(seconds)`: a tocha acesa fica parada durante `seconds` (0.001 a 60) no ponto em que terminou o último registo de movimento: é o tempo de espera da regra de cantos num canto vivo. O motor recusa um `DWELL` quando o script não tem `onTorchDwell` ou quando nenhuma tocha está acesa. |
| Sinal com nome do plasma | `onSignalOn()` inicia o sinal antes do primeiro movimento dele. `onSignalOff()` termina-o depois do último movimento dele. Nenhum dos dois hooks recebe argumentos; o nome está em `properties.Signal`. |
| Jato do corte por jato de água | `onJetOn()` e `onJetOff()`: o jato abre antes do registo de movimento seguinte e fecha depois do anterior, sob o cabeçalho `WATERJET` da secção. |
| Fim do programa | `onClose()` |

Só o literal `false` devolvido por `onCommand` filtra esse movimento ou ciclo. O motor conta os registos filtrados e mostra-os no rastreio. Um movimento filtrado não move a posição do motor: o registo seguinte começa no último ponto que o programa escreveu. Um ciclo filtrado continua a iniciar a cadeia seguinte no furo (X, Y, R). Um programa com um registo filtrado está incompleto. A aplicação recusa-o e não escreve nenhum ficheiro; a recusa indica a contagem e cada `message()` do pós-processador. A ferramenta `post` também o recusa, a menos que indique `--allow-swallowed`. Os hooks de ciclo de vida, incluindo os eventos de apalpação e de tocha, não passam por `onCommand`. A maioria dos hooks pode estar ausente, mas o motor recusa a falta de hooks para correção, apalpação protegida ou controlo da tocha quando esses registos ocorrem. Os bloqueios de THC e os sinais com nome exigem os dois hooks do respetivo par e uma tocha acesa. Qualquer outro comportamento não suportado tem de chamar `message()` com uma causa clara.

## Registos de entrada

O fluxo `.cnc` começa com `; HSMW-CNC v1`. Sem este cabeçalho, o analisador aceita o formato antigo `.cl`. A geometria utiliza micrómetros inteiros; os avanços utilizam mm/min multiplicados por 1000; as palavras de eixo rotativo utilizam miligraus. Os hooks recebem milímetros, mm/min, graus e segundos. O analisador normaliza os marcadores de ciclo antigos para a ordem do programa antes de atribuir os índices de registo para o rastreio.

| Registo | Conteúdo |
|---|---|
| `PARAM name value` | Valor com nome; as cadeias de texto podem conter espaços. Os valores reais utilizam seis casas decimais no módulo de escrita. |
| `WARN text` | Aviso de verificação, contabilizado e passado a `onComment`. |
| `TOOL number name` | Número da ferramenta na biblioteca (a partir de 1) e o respetivo nome. |
| `SECTION label` / `ENDSECTION` | Limites da operação. |
| `Rapid X i Y i Z i` | Ponto final absoluto do avanço rápido. |
| `Feed X i Y i Z i F i` | Ponto final absoluto do movimento em avanço e o avanço. |
| `Plunge X i Y i Z i F i` | Ponto final absoluto do mergulho e o avanço. |
| `Arc CW` ou `Arc CCW`, seguido de XYZ/F e duas palavras de centro | `I J` seleciona XY, `I K` seleciona XZ, `J K` seleciona YZ. Os centros são absolutos, apesar do nome da propriedade `IJKIncrement`. |
| Sufixo de movimento `A i B i C i` | Ângulos comandados da ferramenta. Localizam a ponta; não implicam correção de pivô. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Ciclo fixo. R é a altura de retirada, ENTRY a altura de entrada, Q o incremento de penetração (peck), P o tempo de espera em milissegundos, AT a âncora da cadeia. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Ativa ou cancela a correção no movimento seguinte. Sem WEAR, a trajetória que se segue é o contorno da peça; com WEAR (desgaste), é a trajetória do centro da fresa. |
| `THREAD …` / `THREAD END` | Descrição do ciclo de roscagem nativo em torno de passagens explícitas. As palavras obrigatórias estão indicadas abaixo. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manuseamento de peças; as estações de transferência são numeradas a partir de 1. |
| `PROBE i` | Pedido de tolerância de medição. |
| `GUARD x y z F feed` | Posicionamento protegido do apalpador, com paragem ao contacto. |
| `TOUCH x y z EXPECT x y z F feed M index` | Alvo do apalpador, ponto de disparo esperado, avanço e índice de medição. Utilize `-` para nenhuma medição. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Recuo incremental após um disparo do apalpador, ponto final esperado e avanço. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Resultado do apalpador: definir o deslocamento n (0–5) ou apenas confirmar. Repita os grupos AXIS para os eixos medidos. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Largura do corte, alturas, atraso, correção e modo de avanço da secção. As alturas e o atraso não indicados ficam a cargo da automação do comando. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcionalmente `PARENTid SMALLfactor` | Inicia um contorno; SMALL é um fator de avanço multiplicado por 1000. |
| `TORCH OFF Cid` | Termina o mesmo contorno. Não é permitido nenhum avanço rápido enquanto a tocha estiver acesa. |
| `MARK` | Uma marca (um puncionamento de centro) no fim do registo de movimento anterior. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Bloqueio da altura da tocha de plasma e sinais com nome. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | Cabeçalho de uma secção de jato de água, antes da respetiva `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Abre ou fecha o jato para um contorno. |
| `START X i Y i Z i` / `END` | Marcadores de posição antigos, consumidos sem hook. |

Os tipos de ciclo são `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` e `FINEBORE`. O analisador também aceita palavras com chave, juntas ou separadas, como `X1000`, `X 1000`, `X:1000` ou `X=1000`. Os registos de rosca exigem `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; os indicadores opcionais são `ALT 1`, `REP 1`, `DIP 1` e `AIR 1` (o avanço de penetração do ciclo em avanço rápido é feito no ar, livre do material). LEAD é um valor decimal em milímetros; ANGLE é em graus. As outras palavras de geometria são em micrómetros. HAND é `right` ou `left`.

## Propriedades disponíveis para os hooks

`properties` (também `W`) contém os parâmetros acumulados e os valores do registo atual. Teste os valores opcionais antes de os utilizar. As palavras de eixo rotativo em falta ficam ausentes, em vez de valerem zero. Subtraia `OriginX/Y/Z` das posições absolutas para a saída relativa à deslocação do zero peça. Não subtraia a origem dos incrementos. O motor aplica as transformações declaradas do sistema de coordenadas da peça e dos eixos da máquina antes dos hooks.

| Propriedades | Significado |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Ponto antes do registo e o respetivo ponto final, em mm. Num ciclo, XYZ são o centro em XY e o Z do fundo. |
| `A`, `B`, `C` | Ângulos comandados opcionais, em graus. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objeto de centro absoluto `{I,J}`, `{I,K}` ou `{J,K}`; plano `XY`, `XZ`, `YZ`; sentido `CW` ou `CCW`. |
| `FeedRate` | Avanço em mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identificação e geometria da ferramenta. O raio de canto só é incluído quando é positivo. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; pedidos opcionais de fuso `reverse`; trabalho opcional `radial` com ferramenta motorizada. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Índice da deslocação do zero peça ou palavra G antiga, e origem da preparação em mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Limites da matéria-prima e raio de varrimento no torneamento, em mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Letras X/Y invertidas; guinada do sistema de coordenadas da peça em graus; modo de rotação `bake` ou `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Pedido de fluido de corte, ação de fim de secção e nome da preparação seguinte numa mudança de preparação. Fluido de corte não indicado significa inundação; ação não indicada significa continuar. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Alturas da secção em mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identificação e comentários; a orientação de torno 1–9 também define o ponto de controlo da ponta para as secções de torneamento aplicáveis. |
| `command` | Nome do evento de movimento ou de ciclo de vida. |
| `Advance`; `From`, `To`; `Tolerance` | Avanço de carga em mm, estações de transferência, tolerância de medição em mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Lado, raio em mm e `control` ou `wear`. |
| `CycleType`, `TappingMode` | Intenção do ciclo; FLOATINGTAP passa a `TAP` com `floating`, enquanto TAP utiliza `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Alturas de retirada/entrada do ciclo, incremento de cada penetração (peck) em mm, tempo de espera em segundos, avanço; o avanço de um ciclo antigo pode ser null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avanço e Z mais baixo da cadeia expandida; deslocamento lateral do mandrilamento fino. Podem ser null quando não estão disponíveis. |
| `LinearMovementIncludeOpts` | `{L:[1]}` para mergulhos. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Ponto final e dimensões do ciclo de rosca. Os ângulos são em graus, os comprimentos em mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Booleanos do ciclo de rosca. Um PARAM anterior também pode indicar ChipBreakDips. |
| `SetWorkOffset` | Destino do resultado do apalpador: **com base 0**, 0–5 para G54–G59; -1 não define nenhum. É diferente de WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Ponto de disparo nominal do toque do apalpador em mm, avanço de apalpação em mm/min e índice de medição (-1 para nenhum). O posicionamento protegido do apalpador também utiliza Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Recuo incremental da retração do apalpador em mm. O respetivo ponto EXPECT atualiza a posição do motor. |
| `Axes` | Array de resultados do apalpador com `{Axis, Expected, Measures}`: letra do eixo, coordenada esperada em mm e índices de medição. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Largura do corte em mm; `control`/`computer`; alturas opcionais em mm e atraso em segundos; `auto`/`stated`; sentido invertido. Apagados em ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Id do contorno da tocha, `outer`/`inner`/`open`, contorno pai opcional e fator de avanço. |
| `EdmCondition`, `WireSide` | Id da condição do fio e comentário `die`/`punch`. Os movimentos do fio descrevem a trajetória do centro do fio. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Condição da eletroerosão por penetração, pickup em mm, tipo e raio da órbita. O pós-processador atual de eletroerosão por penetração recusa uma órbita. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Graus de conicidade, desvios da guia superior em mm ou descrição do emparelhamento de 4 eixos. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicidade por palavra de ângulo: `angle`, `mitre`/`cone`, Z do plano programado, ângulo com sinal. Substituem U/V quando aplicável. |

## Variáveis globais e funções auxiliares do prelúdio

`currentPosition` é a posição `{X,Y,Z}` antes do registo de movimento atual. `program` contém `{number, numbered, comment}`; `programNumber` é o mesmo número. O número predefinido é 1; o comentário predefinido está vazio. `programTools` é um array de `{number, name, diameter, kind}` para os cabeçalhos. `postOptions` contém as escolhas do anfitrião e as opções declaradas já resolvidas. Utilize `postOptions.Units` (`mm` por predefinição) para a unidade do programa. Para saída em polegadas, divida os comprimentos e os avanços por 25.4 e escreva o modo de unidade antes do movimento. `machine.units` descreve as unidades do próprio ficheiro da máquina.

`machine` fornece o nome/modelo, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` e `safeRetractZ`. O tipo de máquina e os dados de EDM são incluídos quando aplicável. Uma altura de retirada desconhecida é null. Nunca presuma que o Z0 da máquina é seguro. A saída RTCP exige o suporte geométrico da máquina.

| Função auxiliar | Comportamento |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Acrescenta a uma linha pendente. writeWord ignora null, undefined e cadeias vazias. |
| `writeln(s)` | Acrescenta e descarrega a linha pendente não vazia. |
| `writeBlock(...parts)` | Descarrega uma linha pendente, une as partes não vazias com espaços e emite um bloco. |
| `writeAddress(letter, value, dp)` | Acrescenta uma letra e um número formatado; ignora valores null/undefined. Não adiciona um espaço. |
| `writeComment(s)` | Emite parênteses; substitui por espaços os parênteses interiores e os caracteres de controlo. |
| `writeBlankLine()`; `linesWritten()` | Emite uma linha vazia; descarrega e devolve a contagem de linhas de saída. |
| `getProperty(k)`; `setProperty(k,v)` | Lê ou altera o objeto de propriedades atual. |
| `message(s)` | Adiciona um aviso. Não emite nenhum texto NC e impede a escrita pela aplicação. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Casas decimais fixas com os zeros à direita removidos; a predefinição são 3 casas decimais. Os números inválidos passam a `"0"`; valide primeiro. Estas funções não convertem unidades. |
| `formatFeed(v)` | Arredonda um avanço finito positivo para um inteiro; os valores inválidos ou não positivos passam a `"0"`. |
| `setLanguageVersion(v)` | Aceite e ignorado. |
| `explain(...words)` | Comentário explicativo, ou texto vazio quando Explain está desativado. Também aceita um array. O pós-processador tem de o acrescentar. |
| `rotaryRate(letter)` | Limite de avanço rotativo da máquina ou, na sua falta, o limite de avanço rápido, em graus/min; 0 quando não indicado. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Limita o avanço com base no comprimento linear em mm e em pares `[degrees, degrees/min]`. O modo é `composite` ou `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Devolve `{feed,capped}` ou `{refuse:text}` para a geometria pós-processada. prev contém os ângulos anteriores; o incremento e a origem descrevem o arredondamento da saída. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Volta a ler o avanço arredondado em mm/min; produz uma palavra F limitada e arredondada de forma conservadora, ou texto vazio abaixo do mínimo utilizável. |

O motor é dono do buffer de saída `OUT`, da linha pendente `LINE` e do array de avisos `MESSAGES`. Utilize as funções auxiliares em vez de alterar esses buffers diretamente. O `onComment` predefinido reproduz o texto. Os hooks de peça predefinidos escrevem comentários; o `onProbe` predefinido escreve a tolerância como comentário. Estas predefinições não implementam um alimentador, uma transferência de estação nem um protocolo de medição.

Não dependa da hora nem da aleatoriedade. Entradas iguais têm de produzir saídas iguais. Os hooks têm limites definidos para ciclos, recursão, pilha e saída. Ultrapassar um limite é um erro, não uma permissão para publicar um programa parcial.

## Recusas: causa e correção

A aplicação verifica o documento antes de executar um pós-processador. Também rejeita qualquer aviso do motor. Em caso de recusa, um ficheiro de saída existente permanece inalterado. A ferramenta autónoma trata os avisos de forma diferente, descrita abaixo. As mensagens podem incluir o nome da operação, da preparação, da máquina ou do pós-processador antes do texto desta tabela. Leia esses nomes para localizar a definição afetada.

| Texto da mensagem ou palavras que a identificam | Causa e correção |
|---|---|
| `no operations to post` / `every operation is suppressed` | Crie uma operação ou inclua uma no programa. |
| `fix the tool before posting` | Ferramenta em falta ou inadequada. Selecione uma ferramenta válida antes da geração. |
| `no toolpath yet - generate it first` | Gere a operação indicada. |
| `inputs moved since generation - regenerate before posting` | Uma entrada mudou. Volte a gerar e verifique a operação. |
| `post blocked -` seguido de problemas de verificação | Corrija o problema indicado de invasão da peça (gouge), colisão, limite, fixação da peça, revisão ou preparação. Consulte [Como ler uma recusa](@/guide/reference/refusals.md). |
| Tipo de máquina e pós-processador incompatíveis; `serves` | Selecione um pós-processador para o tipo real de máquina. Um pós-processador personalizado tem de declarar os tipos que implementa. |
| Unidade do programa / `programUnits` | Selecione uma unidade de programa suportada ou um pós-processador testado para essa unidade. |
| `EndUnits` / `endUnits` | Remova a mudança de unidade final pedida ou utilize um pós-processador que a implemente. |
| `Explain G-code is on` | Desative o Explain ou implemente uma forma de comentário suportada. Corrija um commentMax ou uma tabela de explicações inválidos. |
| `does not declare coolantModes` | Utilize Flood ou um pós-processador que leia o fluido de corte pedido. A falta de um código de fluido de corte na máquina também tem de ser corrigida. |
| `does not declare afterModes` | Utilize Continue, selecione um modo Between setups (entre preparações) adequado ou utilize um pós-processador que escreva a paragem ou o regresso à posição inicial exigidos. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` ou `millSpindleReverse` | O pós-processador não consegue expressar o comportamento pedido do fuso ou da rosca. Selecione um pós-processador testado que o suporte; não adicione apenas um indicador. |
| `floatingTapping is not declared` / deslocamento ou capacidade de mandrilamento fino | Utilize um pós-processador que implemente esse ciclo. No mandrilamento fino, verifique o deslocamento lateral gerado. O pós-processador Fanuc escreve `G76` com `Q` apenas quando o ficheiro da máquina declara `spindle.orientation: true` e `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` ou `-Y`, conforme definido pelo parâmetro No. 5101 do comando) e o deslocamento da operação está nessa direção. |
| `does not declare tapChipBreak` | Utilize o pós-processador Fanuc com a opção **Rigid tap M29 before G84** ativada ou escolha o ciclo simples de roscagem com macho, sem quebra de cavacos. Não adicione apenas o indicador: o comando tem de manter o fuso e o avanço sincronizados enquanto o macho de roscar recua. |
| `work offset … is not a work offset number` | Defina um número inteiro de deslocação do zero peça de 1 a 1000, respeitando o limite do pós-processador. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Selecione uma deslocação do zero peça suportada pelo comando e pelo pós-processador ou utilize um pós-processador que a suporte. |
| `axisInversion` / `probeAxisInversion` / recusa por eixo invertido | Utilize um pós-processador testado para a configuração real dos eixos. Corrija uma definição de eixo da máquina que não seja suportada. |
| `WcsRotation Control` / `wcsRotation` | Utilize Bake into XY ou um comando e um pós-processador suportados. A rotação pelo comando não pode ser combinada com eixos invertidos. |
| `on a rotated work offset is not supported` | Utilize uma preparação sem rotação para o comportamento indicado de apalpação, EDM, roscagem, ferramenta motorizada, eixo rotativo ou arco fora do plano XY. |
| `does not define onRadiusCompensation` | Utilize a correção pelo computador ou implemente os hooks de correção do comando e entradas e saídas seguras. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` ou `onProbeResult` | Utilize um pós-processador com o protocolo de apalpação protegida exigido. Um avanço simples não é um substituto seguro. |
| `wireEdm` / `does not serve a sinker EDM` | Selecione o pós-processador EDM correto e forneça os dados de condições e códigos da máquina. |
| Aviso de tocha/cabeçalho/contorno | Corrija o fluxo: um único cabeçalho, ids ON/OFF correspondentes, nenhum avanço rápido com a tocha acesa e nenhuma tocha acesa no fim de uma secção ou do programa. Implemente os dois hooks da tocha. |
| `post blocked - … warning(s)` | Examine todos os avisos, incluindo os WARN do fluxo e as chamadas de mensagem do script. Corrija a causa e volte a executar o pós-processador. |
| `post engine:` / erro de script / erro de análise sintática | Corrija a linha do código-fonte, o registo de entrada, a opção ou o dado da máquina indicados. |
| `post output line limit exceeded` / limite de ciclos ou de recursão | Elimine a expansão ou a recursão descontrolada. Não utilize uma saída parcial. |

Os pós-processadores também podem recusar limites específicos do comando: velocidade de rotação, retirada segura, distância de segurança, avanço de ciclo fixo, suporte para roscagem com macho ou condição de EDM. Utilize o dado indicado para corrigir a máquina ou a operação. Mantenha a recusa enquanto o comportamento do comando não for confirmado.

## Executar um pós-processador em separado

A partir de um checkout do código-fonte, compile apenas a ferramenta autónoma:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Nas versões instaladas, é possível invocar `post` diretamente (`post.exe` no Windows). Acrescente `--machine path/to/machine.mch` para fornecer os dados da máquina. Acrescente `--option key=value`, que pode ser repetido, para as opções declaradas; a ferramenta valida a chave, o tipo e o intervalo. `--units` aceita apenas `mm` ou `inch`. `--program <n>` define o número do programa da palavra O (1 a 99999), e `--comment <text>` o comentário do programa na linha da palavra O. Por exemplo, `--option airTest=true` produz um programa de teste de corte em vazio para Haas. Os três caminhos posicionais são sempre o script, o fluxo de entrada e o programa de saída.

Leia `example.nc`, a lista de avisos e `trace.txt`. Um bloco do rastreio indica o registo de entrada e as linhas que este produziu. Um registo filtrado apresenta `(no output)`; os blocos de cabeçalho e de fim não têm índice de registo. Os diagnósticos de JavaScript identificam `user.cps` com posições no código-fonte contadas a partir de 1.

**Esta ferramenta não executa a verificação do documento.** Escreve a saída e devolve sucesso mesmo quando o motor comunica avisos. Há uma exceção: quando `onCommand` filtrou um registo, a ferramenta não escreve nenhum programa e devolve falha. `--allow-swallowed` escreve o programa incompleto; um movimento descartado continua a ficar no último ponto escrito, e um ciclo descartado continua a começar no furo. Os avisos vão para stderr, ou para `--log` quando fornecido, também nessa falha, e o rastreio também é escrito. Um log só é escrito quando existem avisos, pelo que um log antigo pode estar desatualizado; use caminhos novos em cada execução. Os erros de análise sintática, de script, de opção e de ficheiro devolvem falha. A ferramenta escreve o programa, o log e o rastreio num ficheiro temporário ao lado do destino e depois muda-lhe o nome, substituindo o destino. Se uma escrita falhar, o erro indica o ficheiro, e um programa que já estivesse nesse caminho permanece como estava: nenhum programa escrito pela metade fica com o nome dele. Não envie esta saída de depuração para uma máquina como se fosse um programa verificado.

## Pequeno exemplo completo

Este pós-processador produz um rastreio em texto, não um código G executável. Recusa deliberadamente os outros tipos de movimento, para que um registo não suportado permaneça visível. Guarde-o como `example.cps`:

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

Guarde isto como `example.cnc` e execute o comando acima:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

A saída é exatamente estas quatro linhas, cada uma terminada por uma mudança de linha:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
