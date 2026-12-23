+++
title = "Corte a laser"
description = "A operação Laser Profile: largura do corte, sentido de corte, entradas e saídas, pontes de fixação, potência, a máquina de corte a laser necessária e as recusas que mais provavelmente vai encontrar."
weight = 8
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Esta página é a referência do **Perfil a laser**, o único tipo do grupo **Laser** no friso de [operações](@/guide/operations/_index.md). Para os separadores em si e o que um clique seleciona, consulte essa página; para saber o que significa uma recusa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas num documento em polegadas), os avanços em mm/min (in/min), os tempos em segundos e a potência em percentagem do máximo da fonte laser.

O azul mostra o deslocamento da operação; o cinzento mostra a peça. O esquema não é uma trajetória NC gerada e não tem escala.

## A máquina, a ferramenta e o pós-processador

**Uma máquina de corte a laser.** O Laser Profile precisa de uma preparação cuja máquina seja uma máquina de corte a laser (tipo de máquina `laser`, consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Uma cabeça laser.** A ferramenta é uma **Laser head**, e o seu diâmetro é a largura do corte. O catálogo inicial tem `LZ-KERF-020` (largura do corte de 0.2 mm). Outro tipo de ferramenta é recusado ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**O pós-processador Grbl 1.1 Laser.** O modelo de máquina fornecido `Grbl laser cutter (template)` (o modo de máquina **Laser cutting**) indica o pós-processador `Grbl 1.1 Laser`, e esse é o único pós-processador que uma máquina de corte a laser recebe. Para cada corte, escreve um avanço rápido até ao ponto de perfuração, uma perfuração com potência constante (`M3` com um tempo de espera `G4` igual ao tempo de perfuração, sem espera quando o tempo de perfuração é 0), depois o corte com potência dinâmica (`M4`) e `M5` antes do avanço rápido seguinte. A palavra S é a potência: a potência total é S1000, a menos que altere a opção `maxPower` do pós-processador. O cabeçalho do programa indica que deve definir `$32=1` (modo laser) e `$30` com esse valor no comando antes da execução.

O pós-processador recusa, indicando o nome, uma secção que não tenha potência de laser (uma trajetória de fresagem, plasma ou jato de água), uma máquina que não seja de corte a laser, uma velocidade de rotação, fluido de corte, a correção **In control** (G41/G42), um corte que altere Z, um ciclo fixo e um corte fora do curso declarado. Um pós-processador diferente numa máquina de corte a laser é recusado com uma mensagem que indica o respetivo nome. A simulação da matéria-prima não avalia a remoção de material pelo laser.

## Perfil a laser

{{ <icon name="op-laser-profile" /> }} ![Vista superior do feixe a cortar primeiro o furo a partir de uma perfuração no interior deste, depois o contorno da chapa grossa a partir de uma perfuração no desperdício.](../../../operation-paths.svg#LaserProfile)

**Para:** cortar peças de chapa plana com um feixe laser: um corte passante por contorno, com a largura do corte compensada para o lado do desperdício, entradas que começam no desperdício e furos cortados antes do contorno exterior que solta a peça. O corte segue as mesmas regras do [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Seleções:** os contornos fechados e os troços abertos a cortar, no separador Geometry. Sem seleções, corta a silhueta passante do modelo. Um perfil DXF inteiro posicionado também funciona como origem: cada cadeia do esboço é lida através do respetivo posicionamento, a largura do corte fica do lado do desperdício (fora do contorno exterior, dentro de um furo) e os furos são cortados primeiro. Um anel que não seja válido é recusado com uma mensagem que indica o respetivo nome. As cadeias selecionadas de um perfil DXF continuam a ser recusadas com uma mensagem que indica o nome delas.

| Separador | Definição | Predefinição |
|---|---|---|
| Geometria | Largura do corte | Laser head: o diâmetro da cabeça laser |
| Geometria | Correção | No computador (trajetória deslocada); ou No comando (G41/G42) |
| Geometria | Sentido | Exterior CW, furos CCW; ou Invertido: exterior CCW, furos CW |
| Geometria | Lado do troço aberto | Na linha de centro |
| Geometria | Enviar arcos como linhas | desativado (tolerância de linha 0.01 quando ativado) |
| Alturas | Distância de segurança (feixe desligado) / Topo da chapa / Fundo da chapa | da preparação |
| Passes | Prender com pontes de fixação | desativado |
| Entrada no contorno / saída do contorno | Forma da entrada/saída | Arco |
| Entrada no contorno / saída do contorno | Comprimento da entrada / Comprimento da saída do contorno | 2 / 1 |
| Avanços | Avanço de corte | 600 |
| Avanços | Potência | 50 % |
| Avanços | Tempo de perfuração | 0.5 |

**Largura do corte.** A trajetória é o centro do feixe: cada movimento de corte fica afastado da peça, do lado do desperdício, metade da largura do corte. É feito um único corte passante no topo da chapa; não há passos de profundidade.

**Pontes de fixação.** **Hold with tabs** deixa vãos sem corte com a **Tab width** que prendem uma peça na chapa. **Automatic tabs** distribui um número de pontes, ou uma ponte a cada espaçamento, uniformemente em torno de cada contorno exterior, longe dos cantos vivos. Com um espaçamento, nenhum corte entre duas pontes é mais comprido do que o espaçamento: se uma ponte tiver de se afastar de um canto, o CamCraft acrescenta mais uma ponte. Uma posição de ponte segura o contorno mais próximo do seu X, Y. Uma substituição por contorno dá ao contorno mais próximo do seu ponto pontes automáticas próprias, ou nenhuma. **Suppress an automatic tab** (separador Passes) omite a ponte automática mais próxima de um ponto que indicar, dentro da largura da ponte mais o raio da largura do corte; as outras pontes mantêm os seus lugares. Um ponto que não identifique nenhuma ponte automática, ou dois pontos que identifiquem a mesma, são recusados com uma mensagem que os identifica pelo nome. O `edit_operation` do MCP define a lista com `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (separador Passes) desloca a primeira ponte automática de cada contorno esta distância ao longo do seu corte, a partir do meio da sua aresta mais comprida; as outras acompanham-na, o número mantém-se e o deslocamento dá a volta ao contorno. 0 (a predefinição) coloca as pontes onde sempre estiveram. O `edit_operation` do MCP define este valor com `{"tabs": {"start_offset": 10}}`.

**Laços de canto e sobrecorte.** Tal como no [Plasma Profile](@/guide/operations/operations-plasma.md), um canto exterior que mude a direção do corte num ângulo indicado ou superior pode receber um laço em triângulo ou em arco no retalho, e o **sobrecorte** prolonga o corte de cada contorno fechado para além do seu início. São definidos através do MCP (`corner_loops` e `overcut`), são recusados com a correção **In control** e são verificados em relação à peça e às peças vizinhas tendo em conta a largura do corte. Um laço sem espaço é encurtado, ou recusado com uma mensagem que o identifica pelo nome.

**Potência.** A potência é uma percentagem do máximo da fonte: mais de 0 e no máximo 100. Se a potência estiver fora desse intervalo, a página assinala-a e o comando recusa-a.

**Avanços.** Indique a potência e o avanço para o material e a espessura da chapa a partir dos dados de corte da fonte. As predefinições são apenas um ponto de partida.

**Recusas comuns:** "laser profile: no contour to cut" (nenhum contorno para cortar); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (a potência tem de ser superior a zero e não pode exceder o máximo da fonte); "laser profile: the kerf width must be a positive number (it is ...)" (a largura do corte tem de ser um número positivo); "laser profile: the sheet's bottom (...) stands above its top (...)" (o fundo da chapa está acima do topo).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=pt&commit=7b82217c0dd57fa55c6a53235b818b4343225218).
