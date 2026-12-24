+++
title = "Corte a laser"
description = "A operação Laser Profile: largura do corte, sentido de corte, entradas e saídas, pontes de fixação, potência, a máquina de corte a laser necessária e as recusas que você mais provavelmente vai encontrar."
weight = 8
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Esta página é a referência do **Perfil a laser**, o único tipo do grupo **Laser** na faixa de opções de [operações](@/guide/operations/_index.md). Para as abas em si e o que um clique seleciona, consulte essa página; para saber o que uma recusa significa em geral, consulte [Como ler uma recusa](@/guide/reference/refusals.md).

Os comprimentos estão em mm (polegadas em um documento em polegadas), os avanços em mm/min (in/min), os tempos em segundos e a potência em porcentagem do máximo da fonte laser.

O azul mostra o deslocamento da operação; o cinza mostra a peça. O esquema não é uma trajetória NC gerada e não tem escala.

## A máquina, a ferramenta e o pós-processador

**Uma máquina de corte a laser.** O Laser Profile precisa de uma preparação cuja máquina seja uma máquina de corte a laser (tipo de máquina `laser`, consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Um cabeçote laser.** A ferramenta é um **Laser head**, e o seu diâmetro é a largura do corte. O catálogo inicial tem `LZ-KERF-020` (largura do corte de 0.2 mm). Outro tipo de ferramenta é recusado ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**O pós-processador Grbl 1.1 Laser.** O modelo de máquina fornecido `Grbl laser cutter (template)` (o modo de máquina **Laser cutting**) indica o pós-processador `Grbl 1.1 Laser`, e esse é o único pós-processador que uma máquina de corte a laser recebe. Para cada corte, ele grava um avanço rápido até o ponto de perfuração, uma perfuração com potência constante (`M3` com um tempo de espera `G4` igual ao tempo de perfuração, sem espera quando o tempo de perfuração é 0), depois o corte com potência dinâmica (`M4`) e `M5` antes do próximo avanço rápido. A palavra S é a potência: a potência total é S1000, a menos que você altere a opção `maxPower` do pós-processador. O cabeçalho do programa instrui você a definir `$32=1` (modo laser) e `$30` com esse valor no comando antes da execução.

O pós-processador recusa, indicando o nome, uma seção que não tenha potência de laser (uma trajetória de fresagem, plasma ou jato de água), uma máquina que não seja de corte a laser, uma velocidade de rotação, fluido de corte, a compensação **In control** (G41/G42), um corte que mude Z, um ciclo fixo e um corte fora do curso declarado. Um pós-processador diferente em uma máquina de corte a laser é recusado com uma mensagem que cita o nome dele. A simulação da matéria-prima não avalia a remoção pelo laser.

## Perfil a laser

{{ <icon name="op-laser-profile" /> }} ![Vista superior do feixe cortando primeiro o furo a partir de uma perfuração dentro dele, depois o contorno externo da chapa grossa a partir de uma perfuração no retalho.](../../../operation-paths.svg#LaserProfile)

**Para:** cortar peças de chapa plana com um feixe de laser: um corte passante por contorno, com a largura do corte compensada para o lado do descarte, entradas que começam no retalho e furos cortados antes do contorno externo que solta a peça. O corte segue as mesmas regras do [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Seleções:** os contornos fechados e os trechos abertos a cortar, na aba Geometry. Sem seleções, ele corta a silhueta passante do modelo. Um perfil DXF inteiro posicionado também funciona como origem: cada cadeia do esboço é lida através do seu posicionamento, a largura do corte fica do lado do descarte (fora do contorno externo, dentro de um furo) e os furos são cortados primeiro. Um anel que não seja válido é recusado com uma mensagem que cita o nome dele. Cadeias selecionadas de um perfil DXF ainda são recusadas com uma mensagem que cita o nome delas.

| Aba | Configuração | Padrão |
|---|---|---|
| Geometria | Largura do corte | Cabeçote laser: o diâmetro do cabeçote laser |
| Geometria | Compensação | No computador (trajetória deslocada); ou No comando (G41/G42) |
| Geometria | Sentido | Externo CW, furos CCW; ou Invertido: externo CCW, furos CW |
| Geometria | Lado do trecho aberto | Na linha de centro |
| Geometria | Enviar arcos como linhas | desativado (tolerância de linha 0.01 quando ativado) |
| Alturas | Distância de segurança (feixe desligado) / Topo da chapa / Fundo da chapa | da preparação |
| Passes | Prender com pontes de fixação | desativado |
| Entrada no contorno / saída do contorno | Formato da entrada/saída | Arco |
| Entrada no contorno / saída do contorno | Comprimento da entrada / Comprimento da saída do contorno | 2 / 1 |
| Avanços | Avanço de corte | 600 |
| Avanços | Potência | 50 % |
| Avanços | Tempo de perfuração | 0.5 |

**Largura do corte.** A trajetória é o centro do feixe: cada movimento de corte fica afastado da peça, do lado do descarte, em metade da largura do corte. É feito um único corte passante no topo da chapa; não há passos de profundidade.

**Pontes de fixação.** **Hold with tabs** deixa vãos sem corte com a **Tab width** que prendem uma peça na chapa. **Automatic tabs** distribui uma quantidade de pontes, ou uma ponte a cada espaçamento, uniformemente em torno de cada contorno externo, longe de cantos vivos. Com um espaçamento, nenhum corte entre duas pontes é mais longo que o espaçamento: se uma ponte precisar sair de um canto, o CamCraft adiciona mais uma ponte. Uma posição de ponte vale para o contorno mais próximo do seu X, Y. Uma substituição por contorno dá ao contorno mais próximo do seu ponto as próprias pontes automáticas, ou nenhuma. **Suppress an automatic tab** (aba Passes) omite a ponte automática mais próxima de um ponto informado por você, dentro da largura da ponte mais o raio da largura do corte; as outras pontes mantêm seus lugares. Um ponto que não indica nenhuma ponte automática, ou dois pontos que indicam a mesma, são recusados com uma mensagem que os cita pelo nome. O `edit_operation` do MCP define a lista com `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (aba Passes) move a primeira ponte automática de cada contorno essa distância ao longo do seu corte, a partir do meio da sua aresta mais longa; as outras acompanham, a quantidade se mantém e o deslocamento dá a volta no contorno. 0 (o padrão) posiciona as pontes onde sempre estiveram. O `edit_operation` do MCP define esse valor com `{"tabs": {"start_offset": 10}}`.

**Laços de canto e sobrecorte.** Como no [Plasma Profile](@/guide/operations/operations-plasma.md), um canto externo que muda a direção do corte em um ângulo declarado ou maior pode receber um laço em triângulo ou em arco no retalho, e o **sobrecorte** continua o corte de cada contorno fechado para além do seu início. Eles são definidos pelo MCP (`corner_loops` e `overcut`), são recusados com a compensação **In control** e são verificados em relação à peça e às peças vizinhas considerando a largura do corte. Um laço sem espaço é encurtado, ou recusado com uma mensagem que cita o nome dele.

**Potência.** A potência é uma porcentagem do máximo da fonte: maior que 0 e no máximo 100. A página indica quando uma potência está fora dessa faixa, e a função do CamCraft que cria ou edita a operação a recusa.

**Avanços.** Informe a potência e o avanço para o material e a espessura da chapa a partir dos dados de corte da fonte. Os valores padrão são apenas um ponto de partida.

**Recusas comuns:** "laser profile: no contour to cut" (nenhum contorno para cortar); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)" (a potência deve ser maior que zero e não passar do máximo da fonte); "laser profile: the kerf width must be a positive number (it is ...)" (a largura do corte deve ser um número positivo); "laser profile: the sheet's bottom (...) stands above its top (...)" (o fundo da chapa está acima do topo).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=pt&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
