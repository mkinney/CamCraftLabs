+++
title = "Corte por láser"
description = "A operación Laser Profile: largura do corte, sentido de corte, entradas e saídas, pontes de suxeición, potencia, a cortadora láser que require e os rexeitamentos que é máis probable atopar."
weight = 8
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia de **Laser Profile (perfil con láser)**, o único tipo do grupo **Laser** da cinta de [operacións](@/guide/operations/_index.md). Para as lapelas en si e o que selecciona un clic, consulte esa páxina; para o que significa un rexeitamento en xeral, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas), os avances en mm/min (in/min), os tempos en segundos e a potencia en porcentaxe do máximo da fonte láser.

O azul mostra o percorrido da operación; o gris mostra a peza. O esquema non é unha traxectoria NC xerada e non ten escala.

## A máquina, a ferramenta e o posprocesador

**Unha cortadora láser.** Laser Profile necesita un amarre cuxa máquina sexa unha cortadora láser (tipo de máquina `laser`, consulte [Máquinas](@/guide/check-and-post/machines.md)).

**Un cabezal láser.** A ferramenta é un **Laser head**, e o seu diámetro é a largura do corte. O catálogo inicial ten `LZ-KERF-020` (largura do corte de 0.2 mm). Calquera outro tipo de ferramenta rexéitase ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width", é dicir, un perfil láser monta un cabezal láser, cuxo diámetro é a largura do corte).

**O posprocesador Grbl 1.1 Laser.** O modelo de máquina incluído `Grbl laser cutter (template)` (o modo de máquina **Laser cutting**) indica o posprocesador `Grbl 1.1 Laser`, e é o único posprocesador que recibe unha cortadora láser. Para cada corte escribe un avance rápido ata o punto de perforación inicial, unha perforación inicial a potencia constante (`M3` cunha pausa `G4` do tempo de perforación, ningunha se o tempo de perforación é 0), despois o corte a potencia dinámica (`M4`) e `M5` antes do seguinte avance rápido. A palabra S é a potencia: a potencia máxima é S1000 salvo que cambie a opción do posprocesador `maxPower`. A cabeceira do programa indícalle que axuste `$32=1` (modo láser) e `$30` a ese valor no control numérico antes da execución.

O posprocesador rexeita, nomeándoo na mensaxe: unha sección sen potencia láser (unha traxectoria de fresado, plasma ou chorro de auga), unha máquina que non sexa unha cortadora láser, unha velocidade de rotación do fuso, refrixerante, compensación **In control** (G41/G42), un corte que cambie Z, un ciclo fixo e un corte fóra do percorrido indicado. Un posprocesador distinto nunha cortadora láser rexéitase cunha mensaxe que o nomea. A simulación do material en bruto non avalía o material que retira o láser.

## Laser Profile (perfil con láser)

{{ <icon name="op-laser-profile" /> }} ![Vista superior do feixe cortando primeiro o burato desde unha perforación inicial no seu interior, e despois o contorno da placa desde unha perforación inicial no retallo.](../../../operation-paths.svg#LaserProfile)

**Para:** cortar pezas de chapa plana cun feixe láser: un corte pasante por contorno, co desprazamento da largura do corte cara ao lado do refugo, entradas que comezan no retallo e buratos cortados antes do contorno que solta a peza. O corte segue as mesmas regras que o [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Seleccións:** os contornos pechados e os tramos abertos que se van cortar, na lapela Geometry. Sen seleccións, corta a silueta pasante do modelo. Un perfil DXF completo colocado tamén serve como orixe: cada cadea do bosquexo lese a través da súa colocación, a largura do corte queda no lado do refugo (por fóra do contorno, por dentro dun burato) e os buratos córtanse primeiro. Un anel non válido rexéitase cunha mensaxe que o nomea. As cadeas seleccionadas dun perfil DXF aínda se rexeitan cunha mensaxe que as nomea.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Largura do corte | Laser head: o diámetro do cabezal láser |
| Xeometría | Compensación | In computer (traxectoria con desprazamento); ou In control (G41/G42) |
| Xeometría | Sentido | Exterior horario, buratos antihorario; ou Invertido: exterior antihorario, buratos horario |
| Xeometría | Lado dos tramos abertos | Sobre a liña central |
| Xeometría | Enviar os arcos como liñas | desactivado (tolerancia de liña 0.01 cando está activado) |
| Alturas | Altura de seguridade (feixe apagado) / Cara superior da chapa / Cara inferior da chapa | do amarre |
| Pasadas | Suxeitar con pontes | desactivado |
| Lead in / Lead out | Forma da entrada e saída | Arco |
| Lead in / Lead out | Lonxitude de entrada / Lonxitude de saída | 2 / 1 |
| Avances | Avance de corte | 600 |
| Avances | Potencia | 50 % |
| Avances | Tempo de perforación inicial | 0.5 |

**Largura do corte.** A traxectoria é o centro do feixe: cada movemento de corte queda separado da peza por media largura do corte, no lado do refugo. Faise un só corte pasante na cara superior da chapa; non hai pasos de profundidade.

**Pontes de suxeición.** **Hold with tabs** deixa ocos sen cortar de **Tab width** que suxeitan unha peza na chapa. **Automatic tabs** dispón un número de pontes, ou unha ponte cada certo espazamento, repartidas uniformemente arredor de cada contorno exterior, afastadas das esquinas vivas. Cun espazamento, ningún corte entre dúas pontes é máis longo ca o espazamento: se unha ponte ten que apartarse dunha esquina, CamCraft engade unha ponte máis. Unha posición de ponte suxeita o contorno máis próximo ás súas X, Y. Un axuste propio de contorno dá ao contorno máis próximo ao seu punto as súas propias pontes automáticas, ou ningunha. **Suppress an automatic tab** (lapela de pasadas) omite a ponte automática máis próxima a un punto que vostede indique, dentro da largura da ponte máis o raio da largura do corte; as outras pontes conservan os seus sitios. Un punto que non designa ningunha ponte automática, ou dous puntos que designan a mesma, rexéitanse indicando o seu nome. MCP `edit_operation` establece a lista con `{"tabs": {"suppress": [[x, y]]}}`. **Automatic tabs start offset** (lapela de pasadas) move a primeira ponte automática de cada contorno esta distancia ao longo do seu corte desde o medio da súa aresta máis longa; as demais séguena, o número mantense e o desprazamento dá a volta ao contorno. 0 (o valor predeterminado) coloca as pontes onde sempre estaban. MCP `edit_operation` establéceo con `{"tabs": {"start_offset": 10}}`.

**Bucles de esquina e sobrecorte.** Como en [Perfil de plasma](@/guide/operations/operations-plasma.md), unha esquina exterior que xira o corte un ángulo indicado ou máis pode recibir un bucle triangular ou en arco no retallo, e o **sobrecorte** prolonga o corte de cada contorno pechado máis alá do seu inicio. Establécense mediante MCP (`corner_loops` e `overcut`), rexéitanse coa compensación **In control** e avalíanse fronte á peza e ás súas veciñas tendo en conta a largura do corte. Un bucle sen sitio acúrtase ou rexéitase indicando o seu nome.

**Potencia.** A potencia é unha porcentaxe do máximo da fonte: máis de 0 e como máximo 100. A páxina sinala unha potencia fóra dese intervalo e o comando rexéitaa.

**Avances.** Indique a potencia e o avance para o material e o grosor da chapa a partir dos datos de corte da fonte. Os valores predeterminados son só un punto de partida.

**Rexeitamentos habituais:** "laser profile: no contour to cut"; "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)"; "laser profile: the kerf width must be a positive number (it is ...)"; "laser profile: the sheet's bottom (...) stands above its top (...)" (mensaxes do perfil láser sobre o contorno de corte, a potencia, a largura do corte e as cotas da chapa).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
