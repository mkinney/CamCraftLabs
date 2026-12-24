+++
title = "Corte por plasma"
description = "A operação Plasma Profile: largura do corte, sentido de corte, entradas e saídas, furos pequenos, a mesa de plasma e o pós-processador de que necessita e as recusas que é mais provável encontrar."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência de **Plasma Profile** e **Center Punch** no grupo **Plasma** do friso de [operações](@/guide/operations/_index.md). Para os separadores em si e o que um clique seleciona, consulte essa página; para saber o que significa uma recusa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas num documento em polegadas), os avanços em mm/min (in/min).

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## A máquina, a ferramenta e o pós-processador

**Uma mesa de plasma.** O Plasma Profile necessita de uma preparação cuja máquina seja uma mesa de plasma, como a **Tormach 1300PL** incluída; uma fresadora, um torno ou uma máquina de torneamento-fresagem (com ferramentas motorizadas) é recusada ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Por sua vez, uma mesa de plasma não aceita nenhum outro tipo ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Uma tocha.** A ferramenta é uma tocha de plasma, e o seu diâmetro é a largura do corte. Qualquer outra coisa é recusada ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); uma tocha não indica rpm ("a plasma torch turns no spindle - its rpm must be 0 ..." (uma tocha de plasma não roda nenhum fuso, e as rpm têm de ser zero)).

**Um pós-processador de plasma.** O pós-processador **Tormach PathPilot Plasma** serve mesas de plasma, e apenas estas. A verificação da máquina avalia o deslocamento em X/Y e o avanço em relação à mesa de plasma, e recusa uma palavra de fuso, um movimento inclinado ou rodado, ou mais ferramentas do que a mesa de plasma comporta. Z é o elevador da tocha: o comando define a altura de perfuração e a altura de corte, pelo que a profundidade de corte e o deslocamento em Z não são avaliados, e a simulação 3D da matéria-prima não é executada para uma tocha. Em vez disso, o corte passante é avaliado pelas regras de plasma na barreira do pós-processador (abaixo).

## Plasma Profile

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vista superior do deslocamento da tocha a partir de um ponto de perfuração, ao longo da entrada e do perfil exterior da chapa grossa.](../../../operation-paths.svg#PlasmaProfile)

O Plasma Profile recebe um ponto inicial e um ponto de saída. A perfuração fica na entrada que chega ao ponto inicial. A saída do contorno e o desligar da tocha ficam no ponto de saída. Uma seleção que não consiga cumprir uma regra de plasma é recusada com uma mensagem que a identifica pelo nome.

<a id="stored-torch-recipes"></a>

### Receitas de tocha armazenadas

Uma tocha de plasma pode armazenar receitas de dados de corte por material e espessura exata da chapa grossa. Cada receita indica o seu avanço de corte e a sua largura do corte. Também pode conter as alturas de corte, de perfuração e de transferência, o atraso de perfuração, a percentagem e o tempo de espera do puddle jump (salto sobre a poça), a amperagem, a tensão do arco, a capacidade de perfuração e um indicador de início pelo bordo. Os valores opcionais em branco significam a tabela do próprio comando; não são fornecidos nem inferidos valores de tabelas de corte.

As receitas entram através de um projeto, de uma biblioteca de ferramentas ou de uma definição de ferramenta MCP. O editor de ferramentas preserva-as, mas ainda não tem um editor de receitas. **As receitas armazenadas ainda não definem parâmetros de operação, trajetórias do utensílio nem a saída pós-processada.** Continue a definir explicitamente a operação ou a tabela do comando.

Uma receita inválida é recusada com uma mensagem que indica o nome da ferramenta. A espessura, a largura do corte e o avanço têm de ser positivos. As entradas duplicadas de material e espessura são recusadas. Uma chapa grossa mais espessa do que a capacidade de perfuração indicada exige início pelo bordo. O material, por si só, nunca seleciona uma receita por espessura, e não é usada nenhuma espessura mais próxima.

### Definições da operação

**Para:** recortar peças de chapa grossa plana: um corte passante por contorno, com a largura do corte deslocada para o lado do retalho, entradas e saídas em arco, os furos antes do contorno exterior que solta a peça e um corte mais lento, com perfuração no centro, para furos pequenos.

**Seleções:** os contornos fechados e os troços abertos a cortar, no separador Geometry. Sem seleções, corta a silhueta passante do modelo. Um contorno fechado é cortado com a largura do corte no lado do retalho; um troço aberto é cortado sobre a sua linha central, sem lado para a largura do corte e sem entradas nem saídas.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Largura do corte | Tocha: o diâmetro da tocha |
| Geometria | Correção | No computador (trajetória deslocada); ou No comando (G41/G42) |
| Geometria | Sentido | Exterior CW, furos CCW; ou Invertido: exterior CCW, furos CW |
| Alturas | Distância de segurança (tocha desligada) | 25 acima do topo da matéria-prima |
| Alturas | Topo da chapa grossa / Base da chapa grossa | topo do modelo / fundo do modelo |
| Alturas | Altura de perfuração / Altura de corte | Comando (em branco) |
| Passes | Furo pequeno abaixo de | 32 |
| Passes | Avanço para furos pequenos | 65 % |
| Passes | Sobrequeima | 0 |
| Passes | Prender com pontes de fixação | desativado |
| Entrada no contorno / saída do contorno | Comprimento da entrada / Comprimento da saída do contorno | 5 / 3 |
| Avanços | Avanço de corte / Atraso de perfuração | AutoFS (em branco: a tabela de materiais do comando) |

**Largura do corte.** A trajetória é o centro da tocha: cada movimento com o arco aceso fica afastado da peça, no lado do retalho, metade da largura do corte. **In control** faz o pós-processamento do contorno da peça com G41/G42 e deixa o comando deslocá-lo; isto exige entradas e saídas retas com um comprimento de, pelo menos, o raio da largura do corte.

**Sentido.** A predefinição percorre os contornos exteriores no sentido horário e os furos no sentido anti-horário, de modo que a aresta em esquadria do arco fica na peça e a aresta chanfrada fica no retalho. **Reversed** troca ambos, e a trajetória indica-o.

**Entradas e saídas.** Arcos no lado do retalho. Uma entrada ou saída sem espaço ao lado da peça é encurtada, e a trajetória identifica-a ("lead-in shortened to ... mm - the stated ... mm found no room beside the part" (entrada encurtada: o comprimento indicado não encontrou espaço ao lado da peça)). O espaço é testado ao longo de toda a entrada ou saída, corda a corda, pelo que uma peça vizinha estreita entre dois pontos da mesma nunca é atravessada: a entrada ou saída é encurtada ou, quando nenhum comprimento cabe, recusada com uma mensagem que a identifica pelo nome. O mesmo teste aplica-se às entradas e saídas de jato de água e de laser, à entrada dos furos pequenos e à linha de perfuração.

**Furos pequenos.** Um furo com uma largura inferior a **Small hole below**, ou inferior a 1.5x a espessura da chapa grossa, tem a entrada a partir de perto do seu centro, não tem saída do contorno (em vez disso, a **Overburn** passa para além do início) e é cortado a **Small hole feed** do avanço de corte.

**Pontes de fixação.** **Hold with tabs** deixa vãos sem corte com a **Tab width** que seguram a peça na chapa grossa, para que não se possa levantar contra a tocha. **Automatic tabs** distribui um número de pontes, ou uma ponte a cada espaçamento, uniformemente em torno de cada contorno exterior, longe dos cantos vivos. Com um espaçamento, nenhum corte entre duas pontes é mais comprido do que o espaçamento: se uma ponte tiver de se afastar de um canto, o CamCraft acrescenta mais uma ponte. Uma posição de ponte segura o contorno mais próximo do seu X, Y. Uma substituição por contorno dá ao contorno mais próximo do seu ponto pontes automáticas próprias, ou nenhuma. Um contorno com pontes é cortado em troços: a tocha apaga-se em cada ponte e é novamente acesa depois dela, com entradas e saídas retas. Uma ponte num furo pequeno, ou num contorno com ponto inicial ou ponto de saída, é recusada com uma mensagem que a identifica pelo nome. Cada troço usa os comprimentos de entrada e saída do seu contorno, incluindo a substituição das entradas e saídas; um estilo de entrada ou saída que passasse por cima da ponte é colocado perpendicularmente ao corte. Com início pelo bordo, cada troço começa individualmente fora do bordo da chapa grossa, e um troço que nenhuma trajetória reta a partir do bordo da chapa grossa alcance é recusado com uma mensagem que o identifica pelo nome.

**Suprimir uma ponte de fixação automática.** As linhas de pontes do separador Passes mostram **Suppress an automatic tab** enquanto um contorno tem pontes automáticas. Indique um ponto: a ponte automática cujo meio do vão está mais próximo desse ponto, dentro da largura da ponte mais o raio da largura do corte, é omitida, e as outras pontes mantêm os seus lugares. **Remove suppressed tab** volta a retirar o ponto. Um ponto que não designa nenhuma ponte automática, dois pontos que designam a mesma ponte, um ponto que não é finito e uma supressão numa operação sem pontes automáticas são recusados com mensagens que os identificam pelo nome. O `edit_operation` do MCP define a lista com `{"tabs": {"suppress": [[x, y]]}}` e limpa-a com uma lista vazia.

**Mover as pontes automáticas.** **Automatic tabs start offset** (separador Passes, apresentado enquanto um contorno tem pontes automáticas) desloca a primeira ponte automática de cada contorno esta distância ao longo do seu corte, no sentido anti-horário, a partir do meio da aresta mais comprida do contorno. As outras pontes seguem com o mesmo passo, e a quantidade não se altera. O deslocamento dá a volta ao contorno, e cada ponte continua a afastar-se de um canto vivo ou de uma ponte manual como antes. 0 (a predefinição) coloca as pontes onde sempre estiveram. Um valor que não é um número, um valor negativo, um valor acima de 100000 mm e um deslocamento sem pontes automáticas são recusados com mensagens que os identificam pelo nome. O `edit_operation` do MCP define-o com `{"tabs": {"start_offset": 10}}`.

**Laços de canto e sobrecorte.** Cada canto exterior que muda a direção do corte num ângulo indicado ou superior pode receber um laço no retalho, em triângulo ou em arco: o corte segue a direito para além do canto, dá a volta no retalho e regressa sobre a aresta seguinte, de modo que a tocha não abranda nem tem tempo de espera sobre a peça no canto. **Sobrecorte** prolonga o corte de cada contorno fechado para além do seu início; a saída do contorno parte do fim do sobrecorte. Ambos são definidos através do MCP (`corner_loops` com `min_angle`, `size` e `shape`, e `overcut` em mm); o separador Passes não os mostra. Cada laço é testado contra a peça e as peças vizinhas, aumentadas do raio da largura do corte. Um laço sem espaço é encurtado (quatro tentativas no total, a primeira com o tamanho indicado), e as notas da trajetória informam disso; se nenhuma tentativa couber, a operação é recusada com uma mensagem que a identifica pelo nome. A nota da trajetória indica o maior alcance dos laços criados: verifique-o em relação à aresta da chapa grossa e aos grampos. Ambos são recusados com a correção **In control**. Um contorno com pontes de fixação não recebe laço nem sobrecorte, e um furo pequeno não recebe laço (um furo pequeno mantém a **Overburn**). Um ponto de saída de plasma tem de estar no fim do sobrecorte ou para além dele.

**Regras de trajetória e pontos de ação.** As linhas nos separadores Passes e Lead in / Lead out mostram e editam regras que alteram o avanço ao longo do corte. Cada regra é uma linha com um interruptor; as suas linhas só aparecem enquanto está ligada, e um fator de avanço é apresentado como percentagem do avanço de corte.

- **Lock THC on small holes** bloqueia o controlo de altura da tocha em furos pequenos.
- **Corner rule:** um canto abaixo de **Corner under angle** é cortado a **Corner feed**, desde **Corner before** antes do canto até **Corner after** depois dele, com um **Corner THC lock** opcional. **Corner dwell** (desligado por predefinição) para a tocha acesa em cada canto deste tipo durante **Corner dwell time**, de 0.001 a 60 s. O pós-processador de plasma Tormach PathPilot escreve `G4 P<seconds>` nesse ponto; um pós-processador que não consiga escrever um tempo de espera recusa-o com uma mensagem que o identifica pelo nome. O tempo de espera no canto não pode ser combinado com laços de canto.
- **Cut end rule:** o último troço **Cut end distance** de um corte é executado a **Cut end feed**, com um bloqueio opcional.
- **Lead-in rule** (separador Lead in / Lead out): a entrada é executada a **Lead-in feed**, com um bloqueio opcional.
- **Action points:** **Add action point** cria um ponto (X, Y), um comprimento, um fator de avanço, um bloqueio de THC e um nome de sinal opcional (A-Z, 0-9, `_`). O ponto atua no troço do corte mais próximo da sua posição, ao longo do seu comprimento. São mantidos no máximo 256 pontos; **Remove action point** elimina um deles.

As regras precisam do deslocamento da largura do corte feito pelo computador, não de G41/G42. Apply grava-as como uma única edição que pode ser anulada.

**Alturas e avanços.** Um único corte passante no topo da chapa grossa; não há passos de profundidade. As alturas, o avanço e o atraso de perfuração deixados em branco ficam a cargo do controlador (AutoFS); um valor indicado tem de ser positivo ("a stated feed must be positive - leave it blank for the controller's" (um avanço indicado tem de ser positivo; deixe-o em branco para usar o do controlador)).

**As leis do plasma.** A geração recusa qualquer movimento com o arco aceso cuja largura do corte alcance a peça, e qualquer aresta que a largura do corte nunca possa alcançar. Na barreira do pós-processamento, a ordem de corte e o cruzamento de cortes provocam recusa; um cruzamento de larguras do corte e um basculamento de peça dão origem a avisos, identificados na linha:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (contorno C...: o movimento levaria a largura do corte para dentro da peça perto de X... Y... – recusado);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (contorno C...: a tocha nunca chega a menos de uma largura do corte da aresta da peça perto de X... Y...; uma ranhura, um entalhe ou um escatel mais estreito do que a largura do corte é transposto pelo deslocamento, não é cortado; alargue-o para além da largura do corte ou use uma largura do corte menor);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (ordem de corte: o contorno C... é cortado depois do contorno C..., que o envolve; um furo cortado depois do seu contorno exterior (ou uma ilha depois do seu furo) corta uma peça já solta);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (cruzamento de cortes: o corte do contorno C... cruza o do contorno C... - a largura do corte atravessa uma peça já cortada);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (cruzamento da largura do corte: o contorno C... chega a menos de uma largura do corte do corte do contorno C... - o controlo de altura da tocha pode mergulhar no vão aberto pelo corte).

Os dois avisos não retêm o pós-processamento. O Verify apresenta cada um como uma ocorrência do tipo `plasma_kerf_crossing` ou `plasma_tip_up`, com `blocks_post: false`. O mesmo texto está nos avisos da operação. Leia-os antes de pós-processar: um resultado de verificação sem erros não significa que não haja avisos de plasma.

**Recusas comuns:** "plasma profile: no contour to cut" (perfil a plasma: nenhum contorno para cortar); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (o contorno selecionado cruza-se a si próprio - uma trajetória de corte não pode cruzar a sua própria largura do corte); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (o contorno selecionado não tem área (um anel de comprimento nulo ou colinear) - não há nada em torno do qual cortar); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (a correção no comando exige uma entrada reta com, pelo menos, o raio da largura do corte - o comando constrói o deslocamento ao longo dela; é indicado o comprimento da entrada); "the clearance plane (...) must stand above the cut plane (...)" (o plano da distância de segurança tem de ficar acima do plano de corte); "plasma profile: the plate's bottom (...) stands above its top (...)" (perfil a plasma: a face inferior da chapa grossa está acima da face superior).

## Center Punch

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há nenhum caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vista superior da cabeça no centro de cada círculo pequeno, com uma marca em cada centro e nenhuma marca no círculo grande.](../../../operation-paths.svg#CenterPunch)

O Center Punch marca o centro de cada furo que é demasiado pequeno para uma perfuração limpa. Depois, uma broca segue a marca. A operação não faz nenhum corte.

- **Geometry.** Selecione os círculos ou use o modelo: cada círculo fechado do contorno do modelo é um candidato. **Minimum diameter** e **Maximum diameter** formam um intervalo. Um círculo com um diâmetro dentro do intervalo recebe uma marca no centro. Os outros círculos e os outros contornos não recebem marca. Se nenhum círculo estiver no intervalo, a operação é recusada com uma mensagem que a identifica pelo nome.
- **Dwell.** O tempo de espera de cada marca, de 0.001 s a 60 s.
- **Mark with.** **Torch** dispara a tocha durante o tempo de espera: o pós-processador escreve `M200`, `M209 P<dwell>`, `G15`, `G16` e `M205`, sem nenhum movimento de corte. **Marking head** usa a segunda cabeça da máquina. O ficheiro de máquina declara essa cabeça (consulte [Máquinas](../../check-and-post/machines/)). O pós-processador envia a tocha para a posição da marca menos o deslocamento da cabeça e escreve o código de ligar da cabeça, `G4 P<dwell>` e o código de desligar. A tocha não dispara.

Coloque o Center Punch antes dos cortes da mesma preparação. O programa é pós-processado pela ordem da árvore. Um Center Punch que esteja depois de um perfil a plasma (Plasma Profile) é recusado na barreira do pós-processamento com uma mensagem que o identifica pelo nome: o corte já soltou a peça, pelo que uma marca posterior não é segura.

A verificação da máquina avalia para onde vai a tocha em cada marca, com o deslocamento da cabeça aplicado. Uma marca que coloque a tocha fora do curso de X ou de Y é recusada com uma mensagem que a identifica pelo nome. Uma cabeça de marcação que o ficheiro de máquina não declare também é recusada com uma mensagem que a identifica pelo nome.

As preparações de jato de água e de laser ainda não têm esta operação.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
