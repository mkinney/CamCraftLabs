+++
title = "Corte a jato d'água"
description = "A operação Waterjet Profile: largura do corte, sentido de corte, entradas e saídas, pontes de fixação, a máquina de jato d'água e o pós-processador de que ela precisa, e as recusas que você mais provavelmente encontrará."
weight = 7
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência de **Perfil a jato d'água**, o único tipo no grupo **Waterjet** da faixa de opções de [operações](@/guide/operations/_index.md). Para as abas em si e o que um clique seleciona, consulte essa página; para o significado geral de uma recusa, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos são em mm (polegadas em um documento em polegadas), os avanços em mm/min (in/min), os tempos em segundos.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinza mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## A máquina, a ferramenta e o pós-processador

**Uma máquina de jato d'água.** Waterjet Profile precisa de uma preparação cuja máquina seja de jato d'água (consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Um bico.** A ferramenta é um **Waterjet nozzle**, e o diâmetro dele é a largura do corte. Outro tipo de ferramenta é recusado ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (um perfil a jato d'água usa um bico de jato d'água, não outra ferramenta: o diâmetro dele é a largura do corte)).

**Um pós-processador para jato d'água.** O pós-processador ISO genérico para jato d'água abrasivo (`waterjet-iso.cps`) atende somente máquinas de jato d'água. Ele abre e fecha o jato em cada contorno e pode enviar arcos como linhas retas para um comando sem G2/G3. Quando um pós-processador sem os ganchos do jato encontra uma seção de jato d'água, os avisos do pós-processador o citam pelo nome ("... does not define onJetOn / onJetOff - use a waterjet post" (não define onJetOn / onJetOff: use um pós-processador para jato d'água)).

## Perfil a jato d'água

{{ <icon name="op-waterjet-profile" /> }} ![Vista superior do deslocamento do jato desde um ponto de perfuração no retalho, por uma entrada em arco e ao redor do perfil externo da chapa.](../../../operation-paths.svg#WaterjetProfile)

**Para:** cortar peças de chapa plana: um corte passante por contorno, com a largura do corte compensada para o lado do retalho, entradas que começam no retalho e furos cortados antes do contorno externo que solta a peça.

**Seleções:** os contornos fechados e os trechos abertos a cortar, na aba Geometry. Sem seleções, o corte segue a silhueta passante do modelo.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Largura do corte | Bico: o diâmetro do bico |
| Geometria | Compensação | No computador (trajetória deslocada); ou No comando (G41/G42) |
| Geometria | Sentido | Externo CW, furos CCW; ou Invertido: externo CCW, furos CW |
| Geometria | Lado do trecho aberto | Na linha de centro |
| Geometria | Enviar arcos como linhas | desativado (tolerância de linha 0.01 quando ativado) |
| Alturas | Distância de segurança (jato desligado) / Topo da chapa / Fundo da chapa | da preparação |
| Passes | Prender com pontes de fixação | desativado |
| Entrada no contorno / saída do contorno | Formato da entrada/saída | Arco |
| Entrada no contorno / saída do contorno | Comprimento da entrada / Comprimento da saída do contorno | 3 / 2 |
| Avanços | Avanço de corte | 100 |
| Avanços | Tempo de perfuração / Atraso do abrasivo | 1 / 0 |

**Largura do corte.** A trajetória é o centro do jato: cada movimento de corte fica afastado da peça, no lado do retalho, em metade da largura do corte. É feito um único corte passante no topo da chapa; não há incrementos de profundidade.

**Pontes de fixação.** **Hold with tabs** deixa vãos sem corte com a **Tab width** que prendem uma peça na chapa. **Automatic tabs** distribui uma quantidade de pontes, ou uma ponte a cada espaçamento, uniformemente em torno de cada contorno externo, longe de cantos vivos. Com um espaçamento, nenhum corte entre duas pontes é mais longo que o espaçamento: se uma ponte precisar sair de um canto, o CamCraft adiciona mais uma ponte. Uma posição de ponte vale para o contorno mais próximo do seu X, Y. Uma substituição por contorno dá ao contorno mais próximo do seu ponto as próprias pontes automáticas, ou nenhuma. **Suppress an automatic tab** (aba Passes) omite a ponte automática mais próxima de um ponto informado por você, dentro da largura da ponte mais o raio da largura do corte; as outras pontes mantêm seus lugares. Um ponto que não indica nenhuma ponte automática, ou dois pontos que indicam a mesma, são recusados com uma mensagem que os cita pelo nome. O `edit_operation` do MCP define a lista com `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (aba Passes) move a primeira ponte automática de cada contorno essa distância ao longo do seu corte, a partir do meio da sua aresta mais longa; as outras acompanham, a quantidade se mantém e o deslocamento dá a volta no contorno. 0 (o padrão) posiciona as pontes onde sempre estiveram. O `edit_operation` do MCP define esse valor com `{"tabs": {"start_offset": 10}}`.

**Laços de canto e sobrecorte.** Como no [Plasma Profile](@/guide/operations/operations-plasma.md), um canto externo que muda a direção do corte em um ângulo declarado ou maior pode receber um laço em triângulo ou em arco no retalho, e o **sobrecorte** continua o corte de cada contorno fechado para além do seu início. Eles são definidos pelo MCP (`corner_loops` e `overcut`), são recusados com a compensação **In control** e são verificados em relação à peça e às peças vizinhas considerando a largura do corte. Um laço sem espaço é encurtado, ou recusado com uma mensagem que cita o nome dele.

**Entradas e saídas.** A perfuração é feita no retalho. Uma entrada ou saída sem espaço ao lado da peça é encurtada, e um furo apertado é perfurado no centro.

**Avanços.** Informe os dados de corte para o material e a espessura da chapa conforme a receita do bico. O avanço e o tempo de perfuração padrão são apenas um ponto de partida seguro.

**Recusas comuns:** "waterjet profile: no contour to cut" (perfil a jato d'água: nenhum contorno a cortar); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (perfil a jato d'água: o fundo da chapa está acima do topo dela); "the kerf width must be a positive number (it is ...)" (a largura do corte deve ser um número positivo); "the cut feed must be a positive number (it is ...)" (o avanço de corte deve ser um número positivo).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
