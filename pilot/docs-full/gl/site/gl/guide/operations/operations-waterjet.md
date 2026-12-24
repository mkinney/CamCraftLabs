+++
title = "Corte por chorro de auga"
description = "A operación de perfil Waterjet Profile: largura do corte, sentido de corte, movementos de entrada e saída, pontes de suxeición, a máquina de chorro de auga e o posprocesador que precisa, e os rexeitamentos que é máis probable que atope."
weight = 7
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia da operación de perfil **Waterjet Profile (perfil por chorro de auga)**, o único tipo do grupo **Waterjet** da cinta de [operacións](@/guide/operations/_index.md). Para as propias lapelas e o que selecciona un clic, consulte esa páxina; para saber o que significa un rexeitamento en xeral, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas), os avances en mm/min (in/min) e os tempos en segundos.

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

## A máquina, a ferramenta e o posprocesador

**Unha máquina de chorro de auga.** A operación de perfil Waterjet Profile precisa un amarre cuxa máquina sexa de chorro de auga (consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Unha boquilla.** A ferramenta é unha **Waterjet nozzle**, e o seu diámetro é a largura do corte. Calquera outro tipo de ferramenta rexéitase ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (un perfil por chorro de auga monta unha boquilla de chorro de auga, non outra ferramenta: o seu diámetro é a largura do corte)).

**Un posprocesador de chorro de auga.** O posprocesador ISO xenérico para chorro de auga abrasivo (`waterjet-iso.cps`) só serve para máquinas de chorro de auga. Abre e pecha o chorro en cada contorno, e pode enviar os arcos como liñas rectas para un control sen G2/G3. Cando un posprocesador sen as funcións de chorro atopa unha sección de chorro de auga, os avisos do posprocesado indícano ("... does not define onJetOn / onJetOff - use a waterjet post" (non define onJetOn / onJetOff: use un posprocesador de chorro de auga)).

## Waterjet Profile (perfil por chorro de auga)

{{ <icon name="op-waterjet-profile" /> }} ![Vista superior do percorrido do chorro desde un punto de perforación no retallo ao longo dunha entrada en arco e arredor do perfil exterior da chapa.](../../../operation-paths.svg#WaterjetProfile)

**Para:** cortar pezas de chapa plana: un corte que atravesa toda a chapa por cada contorno, coa largura do corte desprazada cara ao lado do refugo (cun desprazamento), movementos de entrada que comezan no retallo e furados cortados antes do contorno que solta a peza.

**Seleccións:** os contornos pechados e os tramos abertos que hai que cortar, na lapela Geometry. Sen seleccións, fai o corte da silueta pasante do modelo.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Largura do corte | Boquilla: o diámetro da boquilla |
| Xeometría | Compensación | In computer (traxectoria con desprazamento); ou In control (G41/G42) |
| Xeometría | Sentido | Exterior horario, buratos antihorario; ou Invertido: exterior antihorario, buratos horario |
| Xeometría | Lado dos tramos abertos | Sobre a liña central |
| Xeometría | Enviar os arcos como liñas | desactivado (tolerancia de liña 0.01 cando está activado) |
| Alturas | Altura de seguridade (chorro apagado) / Parte superior da chapa / Parte inferior da chapa | do amarre |
| Pasadas | Suxeitar con pontes | desactivado |
| Lead in / Lead out | Forma da entrada e saída | Arco |
| Lead in / Lead out | Lonxitude de entrada / Lonxitude de saída | 3 / 2 |
| Avances | Avance de corte | 100 |
| Avances | Tempo de perforación / Atraso do abrasivo | 1 / 0 |

**Largura do corte.** A traxectoria é o centro do chorro: cada movemento de corte queda a media largura do corte da peza, no lado do refugo. Faise un só corte que atravesa a chapa, programado na súa cara superior; non hai pasadas en profundidade.

**Pontes de suxeición.** **Hold with tabs** deixa ocos sen cortar de **Tab width** que suxeitan unha peza na chapa. **Automatic tabs** dispón un número de pontes, ou unha ponte cada certo espazamento, repartidas uniformemente arredor de cada contorno exterior, afastadas das esquinas vivas. Cun espazamento, ningún corte entre dúas pontes é máis longo ca o espazamento: se unha ponte ten que apartarse dunha esquina, CamCraft engade unha ponte máis. Unha posición de ponte suxeita o contorno máis próximo ás súas X, Y. Un axuste propio de contorno dá ao contorno máis próximo ao seu punto as súas propias pontes automáticas, ou ningunha. **Suppress an automatic tab** (lapela de pasadas) omite a ponte automática máis próxima a un punto que vostede indique, dentro da largura da ponte máis o raio da largura do corte; as outras pontes conservan os seus sitios. Un punto que non designa ningunha ponte automática, ou dous puntos que designan a mesma, rexéitanse indicando o seu nome. MCP `edit_operation` establece a lista con `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (lapela de pasadas) move a primeira ponte automática de cada contorno esta distancia ao longo do seu corte desde o medio da súa aresta máis longa; as demais séguena, o número mantense e o desprazamento dá a volta ao contorno. 0 (o valor predeterminado) coloca as pontes onde sempre estaban. MCP `edit_operation` establéceo con `{"tabs": {"start_offset": 10}}`.

**Bucles de esquina e sobrecorte.** Como en [Perfil de plasma](@/guide/operations/operations-plasma.md), unha esquina exterior que xira o corte un ángulo indicado ou máis pode recibir un bucle triangular ou en arco no retallo, e o **sobrecorte** prolonga o corte de cada contorno pechado máis alá do seu inicio. Establécense mediante MCP (`corner_loops` e `overcut`), rexéitanse coa compensación **In control** e avalíanse fronte á peza e ás súas veciñas tendo en conta a largura do corte. Un bucle sen sitio acúrtase ou rexéitase indicando o seu nome.

**Entradas e saídas.** A perforación inicial faise no refugo. Un movemento de entrada ou de saída sen sitio ao lado da peza acúrtase, e un burato estreito perfórase no seu centro.

**Avances.** Indique os datos de corte para o material e o grosor da chapa a partir da receita da boquilla. O avance e o tempo de perforación predeterminados son só un punto de partida seguro.

**Rexeitamentos habituais:** "waterjet profile: no contour to cut" (perfil por chorro de auga: non hai contorno que cortar); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (a cara inferior da chapa está por riba da superior); "the kerf width must be a positive number (it is ...)" (a largura do corte debe ser un número positivo); "the cut feed must be a positive number (it is ...)" (o avance de corte debe ser un número positivo).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
