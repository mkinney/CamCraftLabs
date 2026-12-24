+++
title = "Corte por jato de água"
description = "A operação Waterjet Profile: largura do corte, sentido de corte, entradas e saídas, pontes de fixação, a máquina de jato de água e o pós-processador de que necessita, e as recusas que é mais provável encontrar."
weight = 7
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência de **Perfil a jato de água**, o único tipo no grupo **Waterjet** do friso de [operações](@/guide/operations/_index.md). Para os separadores em si e o que um clique seleciona, consulte essa página; para o significado geral de uma recusa, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos são em mm (polegadas num documento em polegadas), os avanços em mm/min (in/min), os tempos em segundos.

O azul mostra o deslocamento da operação; o laranja tracejado mostra a aproximação e a retirada; o cinzento mostra a peça. Estes esquemas não são trajetórias NC geradas e não têm escala.

## A máquina, a ferramenta e o pós-processador

**Uma máquina de jato de água.** Waterjet Profile necessita de uma preparação cuja máquina seja de jato de água (consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Um bico.** A ferramenta é um **Waterjet nozzle**, e o diâmetro deste é a largura do corte. Outro tipo de ferramenta é recusado ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (um perfil por jato de água monta um bico de jato de água, não outra ferramenta: o diâmetro do bico é a largura do corte)).

**Um pós-processador para jato de água.** O pós-processador ISO genérico para jato de água abrasivo (`waterjet-iso.cps`) serve apenas máquinas de jato de água. Abre e fecha o jato em cada contorno e pode enviar arcos como linhas retas para um comando sem G2/G3. Quando um pós-processador sem os ganchos do jato encontra uma secção de jato de água, os avisos do pós-processador indicam-no pelo nome ("... does not define onJetOn / onJetOff - use a waterjet post" (não define onJetOn / onJetOff: utilize um pós-processador para jato de água)).

## Perfil a jato de água

{{ <icon name="op-waterjet-profile" /> }} ![Vista superior do deslocamento do jato desde um ponto de perfuração no desperdício, por uma entrada em arco e em redor do perfil exterior da chapa.](../../../operation-paths.svg#WaterjetProfile)

**Para:** cortar peças de chapa plana: um corte passante por contorno, com a largura do corte compensada para o lado do desperdício, entradas que começam no desperdício e furos cortados antes do contorno exterior que solta a peça.

**Seleções:** os contornos fechados e os troços abertos a cortar, no separador Geometry. Sem seleções, o corte segue a silhueta passante do modelo.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Largura do corte | Bico: o diâmetro do bico |
| Geometria | Correção | No computador (trajetória deslocada); ou No comando (G41/G42) |
| Geometria | Sentido | Exterior CW, furos CCW; ou Invertido: exterior CCW, furos CW |
| Geometria | Lado do troço aberto | Na linha de centro |
| Geometria | Enviar arcos como linhas | desativado (tolerância de linha 0.01 quando ativado) |
| Alturas | Distância de segurança (jato desligado) / Topo da chapa / Fundo da chapa | da preparação |
| Passes | Prender com pontes de fixação | desativado |
| Entrada no contorno / saída do contorno | Forma da entrada/saída | Arco |
| Entrada no contorno / saída do contorno | Comprimento da entrada / Comprimento da saída do contorno | 3 / 2 |
| Avanços | Avanço de corte | 100 |
| Avanços | Tempo de perfuração / Atraso do abrasivo | 1 / 0 |

**Largura do corte.** A trajetória é o centro do jato: cada movimento de corte fica afastado da peça metade da largura do corte, no lado do desperdício. É feito um único corte passante no topo da chapa; não há incrementos de profundidade.

**Pontes de fixação.** **Hold with tabs** deixa vãos sem corte com a **Tab width** que prendem uma peça na chapa. **Automatic tabs** distribui um número de pontes, ou uma ponte a cada espaçamento, uniformemente em torno de cada contorno exterior, longe dos cantos vivos. Com um espaçamento, nenhum corte entre duas pontes é mais comprido do que o espaçamento: se uma ponte tiver de se afastar de um canto, o CamCraft acrescenta mais uma ponte. Uma posição de ponte segura o contorno mais próximo do seu X, Y. Uma substituição por contorno dá ao contorno mais próximo do seu ponto pontes automáticas próprias, ou nenhuma. **Suppress an automatic tab** (separador Passes) omite a ponte automática mais próxima de um ponto que indicar, dentro da largura da ponte mais o raio da largura do corte; as outras pontes mantêm os seus lugares. Um ponto que não identifique nenhuma ponte automática, ou dois pontos que identifiquem a mesma, são recusados com uma mensagem que os identifica pelo nome. O `edit_operation` do MCP define a lista com `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (separador Passes) desloca a primeira ponte automática de cada contorno esta distância ao longo do seu corte, a partir do meio da sua aresta mais comprida; as outras acompanham-na, o número mantém-se e o deslocamento dá a volta ao contorno. 0 (a predefinição) coloca as pontes onde sempre estiveram. O `edit_operation` do MCP define este valor com `{"tabs": {"start_offset": 10}}`.

**Laços de canto e sobrecorte.** Tal como no [Plasma Profile](@/guide/operations/operations-plasma.md), um canto exterior que mude a direção do corte num ângulo indicado ou superior pode receber um laço em triângulo ou em arco no retalho, e o **sobrecorte** prolonga o corte de cada contorno fechado para além do seu início. São definidos através do MCP (`corner_loops` e `overcut`), são recusados com a correção **In control** e são verificados em relação à peça e às peças vizinhas tendo em conta a largura do corte. Um laço sem espaço é encurtado, ou recusado com uma mensagem que o identifica pelo nome.

**Entradas e saídas.** A perfuração é feita no desperdício. Uma entrada ou saída sem espaço ao lado da peça é encurtada, e num furo apertado a perfuração é feita no centro.

**Avanços.** Indique os dados de corte para o material e a espessura da chapa a partir da receita do bico. O avanço e o tempo de perfuração predefinidos são apenas um ponto de partida seguro.

**Recusas comuns:** "waterjet profile: no contour to cut" (perfil por jato de água: nenhum contorno para cortar); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (perfil por jato de água: o fundo da chapa está acima do topo dela); "the kerf width must be a positive number (it is ...)" (a largura do corte tem de ser um número positivo); "the cut feed must be a positive number (it is ...)" (o avanço de corte tem de ser um número positivo).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
