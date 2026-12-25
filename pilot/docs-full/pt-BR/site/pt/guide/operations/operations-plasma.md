+++
title = "Corte a plasma"
description = "A operação Plasma Profile: largura do corte, sentido de corte, entradas e saídas, furos pequenos, a mesa de plasma e o pós-processador necessários e as recusas que você mais provavelmente vai encontrar."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência de **Plasma Profile** e **Center Punch** no grupo **Plasma** da faixa de opções de [operações](@/guide/operations/_index.md). Para as abas em si e o que um clique seleciona, consulte essa página; para saber o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas em um documento em polegadas), os avanços em mm/min (in/min).

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## A máquina, a ferramenta e o pós-processador

**Uma mesa de plasma.** O Plasma Profile precisa de uma preparação cuja máquina seja uma mesa de plasma, como a **Tormach 1300PL** integrada; uma fresadora, um torno ou uma máquina mill-turn (com ferramentas acionadas) é recusada ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first"). Por sua vez, uma mesa de plasma não aceita nenhum outro tipo de operação ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)").

**Uma tocha.** A ferramenta é uma tocha de plasma, e o seu diâmetro é a largura do corte. Qualquer outra coisa é recusada ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width"); uma tocha não declara rpm ("a plasma torch turns no spindle - its rpm must be 0 ..." (uma tocha de plasma não gira nenhum fuso, e o rpm deve ser zero)).

**Um pós-processador de plasma.** O pós-processador **Tormach PathPilot Plasma** atende mesas de plasma, e somente elas. A verificação da máquina avalia o curso X/Y e o avanço em relação à mesa de plasma e recusa uma palavra de fuso, um movimento inclinado ou rotacionado, ou mais ferramentas do que a mesa de plasma comporta. Z é o elevador da tocha: o comando define a altura de perfuração e a altura de corte, portanto a profundidade de corte e o curso em Z não são verificados, e a simulação 3D da matéria-prima não é executada para uma tocha. Em vez disso, o corte passante é verificado pelas regras de plasma na barreira do pós-processador (abaixo).

## Plasma Profile

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vista superior do deslocamento da tocha a partir de um ponto de perfuração, ao longo da entrada e do perfil externo da chapa grossa.](../../../operation-paths.svg#PlasmaProfile)

O Plasma Profile recebe um ponto inicial e um ponto de saída. A perfuração fica na entrada que chega ao ponto inicial. A saída do contorno e o desligamento da tocha ficam no ponto de saída. Uma seleção que não possa atender a uma regra de plasma é recusada com uma mensagem que cita o nome dela.

<a id="stored-torch-recipes"></a>

### Receitas de tocha armazenadas

Uma tocha de plasma pode armazenar receitas de dados de corte por material e espessura exata da chapa grossa. Cada receita declara o seu avanço de corte e a sua largura do corte. Ela também pode conter as alturas de corte, de perfuração e de transferência, o retardo de perfuração, a porcentagem e o tempo de espera do puddle jump (salto sobre a poça), a amperagem, a tensão do arco, a capacidade de perfuração e um indicador de início pela borda. Valores opcionais em branco significam a tabela do próprio comando; nenhum valor de tabela de corte é fornecido nem inferido.

As receitas entram por meio de um projeto, de uma biblioteca de ferramentas ou de uma definição de ferramenta MCP. O editor de ferramentas as preserva, mas ainda não tem um editor de receitas. **As receitas armazenadas ainda não definem parâmetros de operação, trajetórias da ferramenta nem a saída pós-processada.** Continue definindo explicitamente a operação ou a tabela do controlador.

Uma receita inválida é recusada, e a mensagem cita o nome da ferramenta. A espessura, a largura do corte e o avanço devem ser positivos. Entradas duplicadas de material e espessura são recusadas. Uma chapa grossa mais espessa que a capacidade de perfuração declarada exige início pela borda. O material sozinho nunca seleciona uma receita por espessura, e nenhuma espessura mais próxima é usada.

### Configurações da operação

**Para:** recortar peças de chapa grossa plana: um corte passante por contorno, com a largura do corte deslocada para o lado do retalho, entradas e saídas em arco, os furos antes do contorno externo que solta a peça e um corte mais lento, com perfuração no centro, para furos pequenos.

**Seleções:** os contornos fechados e os trechos abertos a cortar, na aba Geometry. Sem seleções, ela corta a silhueta passante do modelo. Um contorno fechado é cortado com a largura do corte no lado do retalho; um trecho aberto é cortado sobre a sua linha de centro, sem lado para a largura do corte e sem entradas nem saídas.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Largura do corte | Tocha: o diâmetro da tocha |
| Geometria | Compensação | No computador (trajetória deslocada); ou No comando (G41/G42) |
| Geometria | Sentido | Externo CW, furos CCW; ou Invertido: externo CCW, furos CW |
| Alturas | Distância de segurança (tocha desligada) | 25 acima do topo da matéria-prima |
| Alturas | Topo da chapa grossa / Base da chapa grossa | topo do modelo / fundo do modelo |
| Alturas | Altura de perfuração / Altura de corte | Controlador (em branco) |
| Passes | Furo pequeno abaixo de | 32 |
| Passes | Avanço para furos pequenos | 65 % |
| Passes | Sobrequeima | 0 |
| Passes | Prender com pontes de fixação | desativado |
| Entrada no contorno / saída do contorno | Comprimento da entrada / Comprimento da saída do contorno | 5 / 3 |
| Avanços | Avanço de corte / Atraso de perfuração | AutoFS (em branco: a tabela de materiais do controlador) |

**Largura do corte.** A trajetória é o centro da tocha: todo movimento com o arco aceso fica afastado da peça, no lado do retalho, por metade da largura do corte. **In control** envia no pós-processamento o contorno da peça com G41/G42 e deixa o comando deslocá-lo; isso exige entradas e saídas retas com comprimento de pelo menos o raio da largura do corte.

**Sentido.** O padrão percorre os contornos externos no sentido horário e os furos no sentido anti-horário, de modo que a aresta em esquadro do arco fica na peça e a aresta chanfrada fica no retalho. **Reversed** inverte os dois, e a trajetória informa isso.

**Entradas e saídas.** Arcos no lado do retalho. Uma entrada ou saída sem espaço ao lado da peça é encurtada, e a trajetória a identifica ("lead-in shortened to ... mm - the stated ... mm found no room beside the part" (entrada encurtada: o comprimento declarado não encontrou espaço ao lado da peça)). O espaço é testado ao longo de toda a entrada ou saída, corda por corda, de modo que uma peça vizinha estreita entre dois pontos dela nunca é atravessada: a entrada ou saída é encurtada ou, quando nenhum comprimento cabe, recusada com uma mensagem que a cita pelo nome. O mesmo teste vale para as entradas e saídas de jato de água e de laser, para a entrada de furos pequenos e para a linha de perfuração.

**Furos pequenos.** Um furo com largura menor que **Small hole below**, ou menor que 1.5x a espessura da chapa grossa, tem a entrada a partir de perto do seu centro, não tem saída do contorno (em vez disso, a **Overburn** passa além do início) e é cortado a **Small hole feed** do avanço de corte.

**Pontes de fixação.** **Hold with tabs** deixa vãos sem corte de **Tab width** que seguram a peça na chapa grossa, para que ela não possa bascular contra a tocha. **Automatic tabs** distribui uma quantidade de pontes, ou uma ponte a cada espaçamento, uniformemente em volta de cada contorno externo, longe dos cantos vivos. Com um espaçamento, nenhum corte entre duas pontes é mais longo que o espaçamento: se uma ponte precisar ser afastada de um canto, o CamCraft acrescenta mais uma ponte. Uma posição de ponte segura o contorno mais próximo do seu X, Y. Uma substituição por contorno dá ao contorno mais próximo do seu ponto pontes automáticas próprias, ou nenhuma. Um contorno com pontes é cortado em trechos: a tocha se apaga em cada ponte e é acesa novamente depois dela, com entradas e saídas retas. Uma ponte em um furo pequeno, ou em um contorno com ponto de início ou de saída, é recusada com uma mensagem que a cita pelo nome. Cada trecho usa os comprimentos de entrada e saída do seu contorno, incluída a substituição de entradas e saídas; um estilo de entrada ou saída que passaria por cima da ponte é posicionado em ângulo reto com o corte. Com início pela borda, cada trecho começa por conta própria fora da borda da chapa grossa, e um trecho que nenhuma trajetória reta a partir da borda da chapa grossa alcança é recusado com uma mensagem que o cita pelo nome.

**Suprimir uma ponte automática.** As linhas de pontes da aba Passes mostram **Suppress an automatic tab** enquanto um contorno tem pontes automáticas. Informe um ponto: a ponte automática cujo meio do vão está mais próximo desse ponto, dentro da largura da ponte mais o raio da largura do corte, é omitida, e as outras pontes mantêm seus lugares. **Remove suppressed tab** retira o ponto novamente. Um ponto que não indica nenhuma ponte automática, dois pontos que indicam a mesma ponte, um ponto que não é finito e uma supressão em uma operação sem pontes automáticas são recusados com mensagens que os citam pelo nome. O `edit_operation` do MCP define a lista com `{"tabs": {"suppress": [[x, y]]}}` e a limpa com uma lista vazia.

**Mover as pontes automáticas.** **Automatic tabs start offset** (aba Passes, exibido enquanto um contorno tem pontes automáticas) move a primeira ponte automática de cada contorno essa distância ao longo do seu corte, no sentido anti-horário, a partir do meio da aresta mais longa do contorno. As outras pontes seguem com o mesmo passo, e a quantidade não muda. O deslocamento dá a volta no contorno, e cada ponte continua se afastando de um canto vivo ou de uma ponte manual como antes. 0 (o padrão) posiciona as pontes onde sempre estiveram. Um valor que não é um número, um valor negativo, um valor acima de 100000 mm e um deslocamento sem pontes automáticas são recusados com mensagens que os citam pelo nome. O `edit_operation` do MCP o define com `{"tabs": {"start_offset": 10}}`.

**Laços de canto e sobrecorte.** Cada canto externo que muda a direção do corte em um ângulo declarado ou maior pode receber um laço no retalho, em triângulo ou em arco: o corte segue reto além do canto, faz a volta no retalho e retorna sobre a aresta seguinte, de modo que a tocha não desacelera nem tem tempo de espera sobre a peça no canto. **Sobrecorte** prossegue o corte de cada contorno fechado além do seu início; a saída do contorno parte do fim do sobrecorte. Os dois são definidos por meio do MCP (`corner_loops` com `min_angle`, `size` e `shape`, e `overcut` em mm); a aba Passes não os mostra. Cada laço é testado contra a peça e as peças vizinhas, ampliadas pelo raio da largura do corte. Um laço sem espaço é encurtado (quatro tentativas no total, a primeira com o tamanho declarado), e as notas da trajetória informam isso; se nenhuma tentativa couber, a operação é recusada com uma mensagem que a cita pelo nome. A nota da trajetória informa o maior alcance dos laços criados: confira-o em relação à borda da chapa grossa e aos grampos. Os dois são recusados com a correção **In control**. Um contorno com pontes não recebe laço nem sobrecorte, e um furo pequeno não recebe laço (um furo pequeno mantém a **Overburn**). Um ponto de saída de plasma deve estar no fim do sobrecorte ou além dele.

**Regras de trajetória e pontos de ação.** As linhas nas abas Passes e Lead in / Lead out mostram e editam regras que alteram o avanço ao longo do corte. Cada regra é uma linha com chave liga/desliga; suas linhas só aparecem enquanto ela está ligada, e um fator de avanço é exibido como porcentagem do avanço de corte.

- **Lock THC on small holes** trava o controle de altura da tocha em furos pequenos.
- **Corner rule:** um canto abaixo de **Corner under angle** é cortado a **Corner feed**, desde **Corner before** antes do canto até **Corner after** depois dele, com um **Corner THC lock** opcional. **Corner dwell** (desligado por padrão) para a tocha acesa em cada canto desse tipo durante **Corner dwell time**, de 0.001 a 60 s. O pós-processador de plasma Tormach PathPilot grava `G4 P<seconds>` nesse ponto; um pós-processador que não consegue gravar um tempo de espera o recusa com uma mensagem que o cita pelo nome. O tempo de espera no canto não pode ser combinado com laços de canto.
- **Cut end rule:** o último trecho **Cut end distance** de um corte é executado a **Cut end feed**, com uma trava opcional.
- **Lead-in rule** (aba Lead in / Lead out): a entrada é executada a **Lead-in feed**, com uma trava opcional.
- **Action points:** **Add action point** cria um ponto (X, Y), um comprimento, um fator de avanço, uma trava de THC e um nome de sinal opcional (A-Z, 0-9, `_`). O ponto atua no trecho do corte mais próximo da sua posição, ao longo do seu comprimento. São mantidos no máximo 256 pontos; **Remove action point** exclui um deles.

As regras precisam do deslocamento da largura do corte feito pelo computador, não de G41/G42. Apply as grava como uma única edição que pode ser desfeita.

**Alturas e avanços.** Um único corte passante no topo da chapa grossa; não há passos de profundidade. Alturas, avanço e atraso de perfuração em branco ficam a cargo do controlador (AutoFS); um valor declarado deve ser positivo ("a stated feed must be positive - leave it blank for the controller's" (um avanço declarado deve ser positivo; deixe-o em branco para usar o do controlador)).

**As leis do plasma.** A geração recusa qualquer movimento com o arco aceso cuja largura do corte alcance a peça, e qualquer aresta que a largura do corte nunca possa alcançar. Na barreira do pós-processamento, a ordem de corte e o cruzamento de cortes causam recusa; um cruzamento de larguras do corte e um basculamento de peça geram avisos, identificados na linha:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (contorno C...: o movimento levaria a largura do corte para dentro da peça perto de X... Y... – recusado);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (contorno C...: a tocha nunca chega a uma distância de uma largura do corte da aresta da peça perto de X... Y...; uma ranhura, um entalhe ou um rasgo de chaveta mais estreito que a largura do corte é transposto pelo deslocamento, não cortado; alargue-o para além da largura do corte ou use uma largura do corte menor);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (ordem de corte: o contorno C... é cortado depois do contorno C..., que o envolve; um furo cortado depois do seu contorno externo, ou uma ilha depois do seu furo, corta uma peça já solta);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (cruzamento de cortes: o corte do contorno C... cruza o do contorno C... - a largura do corte atravessa uma peça já cortada);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (cruzamento da largura do corte: o contorno C... chega a menos de uma largura do corte do corte do contorno C... - o controle de altura da tocha pode mergulhar no vão aberto pelo corte).

Os dois avisos não retêm o pós-processamento. O Verify lista cada um como uma ocorrência do tipo `plasma_kerf_crossing` ou `plasma_tip_up`, com `blocks_post: false`. O mesmo texto está nos avisos da operação. Leia-os antes de pós-processar: um resultado de verificação sem erros não significa que não haja avisos de plasma.

**Recusas comuns:** "plasma profile: no contour to cut" (perfil a plasma: nenhum contorno para cortar); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (o contorno selecionado cruza a si mesmo - uma trajetória de corte não pode cruzar a própria largura do corte); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (o contorno selecionado não tem área (um anel de comprimento nulo ou colinear) - não há nada em torno do qual cortar); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (a correção no comando exige uma entrada reta de pelo menos o raio da largura do corte - o comando constrói o deslocamento ao longo dela; é informado o comprimento da entrada); "the clearance plane (...) must stand above the cut plane (...)" (o plano da distância de segurança deve ficar acima do plano de corte); "plasma profile: the plate's bottom (...) stands above its top (...)" (perfil a plasma: a face inferior da chapa grossa está acima da face superior).

## Center Punch

<!-- catalog:examples:start -->
**Casos de exemplo**

Ainda não há caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vista superior do cabeçote no centro de cada círculo pequeno, com uma marca em cada centro e nenhuma marca no círculo grande.](../../../operation-paths.svg#CenterPunch)

O Center Punch marca o centro de cada furo que é pequeno demais para uma perfuração limpa. Depois, uma broca segue a marca. A operação não faz nenhum corte.

- **Geometry.** Selecione os círculos ou use o modelo: cada círculo fechado do contorno do modelo é um candidato. **Minimum diameter** e **Maximum diameter** formam uma faixa. Um círculo com diâmetro dentro da faixa recebe uma marca no centro. Os outros círculos e os outros contornos não recebem marca. Se nenhum círculo estiver na faixa, a operação é recusada, e a mensagem a identifica pelo nome.
- **Dwell.** O tempo de espera de cada marca, de 0.001 s a 60 s.
- **Mark with.** **Torch** dispara a tocha durante o tempo de espera: o pós-processador grava `M200`, `M209 P<dwell>`, `G15`, `G16` e `M205`, sem nenhum movimento de corte. **Marking head** usa o segundo cabeçote da máquina. O arquivo de máquina declara esse cabeçote (consulte [Máquinas](../../check-and-post/machines/)). O pós-processador envia a tocha para a posição da marca menos o deslocamento do cabeçote e grava o código de ligar do cabeçote, `G4 P<dwell>` e o código de desligar. A tocha não dispara.

Coloque o Center Punch antes dos cortes da mesma preparação. O programa é pós-processado na ordem da árvore. Um Center Punch que esteja depois de um perfil a plasma (Plasma Profile) é recusado na etapa de pós-processamento, e a mensagem o identifica pelo nome: o corte já soltou a peça, portanto uma marca posterior não é segura.

A verificação da máquina avalia para onde a tocha vai em cada marca, com o deslocamento do cabeçote aplicado. Uma marca que leve a tocha para fora do curso de X ou de Y é recusada, e a mensagem a identifica pelo nome. Um cabeçote de marcação que o arquivo de máquina não declare também é recusado, e a mensagem o identifica pelo nome.

As preparações de jato de água e de laser ainda não têm esta operação.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=pt&commit=c39e07785e426121553c175251da5c02a643dd0c).
