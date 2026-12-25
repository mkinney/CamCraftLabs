+++
title = "Corte por plasma"
description = "A operación Perfil de plasma: largura do corte, sentido de corte, movementos de entrada e saída, furados pequenos, a mesa de plasma e o posprocesador que necesita, e os rexeitamentos que é máis probable que atope."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia de **Plasma Profile** e **Center Punch** no grupo **Plasma** da cinta de [operacións](@/guide/operations/_index.md). Para as propias lapelas e o que selecciona un clic, vexa esa páxina; para o que significa un rexeitamento en xeral, vexa [Ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas), os avances en mm/min (in/min).

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

## A máquina, a ferramenta e o posprocesador

**Unha mesa de plasma.** Perfil de plasma necesita un amarre cuxa máquina sexa unha mesa de plasma, como a **Tormach 1300PL** incorporada; unha fresadora, un torno ou unha máquina que fresa e tornea (ferramentas rotativas con motor no torno) rexéitase ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first": unha operación Perfil de plasma é traballo de corte por plasma; monte primeiro unha mesa de plasma). Á súa vez, unha mesa de plasma non admite ningún outro tipo ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)": a mesa de plasma só corta operacións de plasma).

**Un soprete.** A ferramenta é un soprete de plasma, e o seu diámetro é a largura do corte. Calquera outra cousa rexéitase ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width": un perfil de plasma monta un soprete de plasma); un soprete non indica rpm ("a plasma torch turns no spindle - its rpm must be 0 ...": un soprete de plasma non xira ningún fuso).

**Un posprocesador de plasma.** O posprocesador **Tormach PathPilot Plasma** serve para mesas de plasma, e só para elas. A comprobación da máquina avalía o percorrido e o avance en X/Y fronte á mesa, e rexeita unha palabra de fuso, un movemento inclinado ou xirado, ou máis ferramentas das que admite a mesa. Z é o elevador do soprete: o control numérico establece a altura de perforación e de corte, polo que non se avalían a profundidade de corte nin o percorrido en Z, e a simulación 3D da peza en bruto non se executa para un soprete. En cambio, o corte que atravesa toda a peza avalíano as leis de plasma no filtro do posprocesador (máis abaixo).

## Plasma Profile (perfil de plasma)

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vista superior do percorrido do soprete desde un punto de perforación ao longo do movemento de entrada e do perfil exterior da placa.](../../../operation-paths.svg#PlasmaProfile)

Perfil de plasma admite un punto onde comeza a traxectoria e un punto de saída. A perforación inicial está no movemento de entrada ao corte que chega ao punto de comezo. O movemento de saída e o apagado do soprete están no punto de saída. Unha selección que unha lei de plasma non poida cumprir rexéitase indicando o seu nome.

<a id="stored-torch-recipes"></a>

### Receitas de soprete gardadas

Un soprete de plasma pode gardar receitas de datos de corte por material e grosor exacto de placa. Cada receita indica o seu avance de corte e a súa largura do corte. Tamén pode conter as alturas de corte, de perforación e de transferencia, o retardo de perforación, a porcentaxe e a pausa do salto do baño de fusión, a intensidade da corrente, a tensión do arco, a capacidade de perforación e un indicador de inicio polo bordo. Os valores opcionais en branco significan a táboa propia do control numérico; non se fornece nin se deduce ningún valor de táboas de corte.

As receitas entran a través dun proxecto, dunha lista gardada de ferramentas cos seus datos ou dunha definición de ferramenta por MCP. O editor de ferramentas consérvaas, pero aínda non ten un editor de receitas. **As receitas gardadas aínda non establecen os parámetros da operación, as traxectorias da ferramenta nin a saída do posprocesador.** Siga establecendo explicitamente os parámetros da operación ou a táboa do control numérico.

Unha receita incorrecta rexéitase indicando o nome da ferramenta. O grosor, a largura do corte e o avance deben ser positivos. Rexéitanse as entradas duplicadas de material e grosor. Unha placa máis grosa ca a capacidade de perforación indicada require un inicio polo bordo. O material por si só nunca selecciona unha receita de grosor, e non se usa o grosor máis próximo.

### Axustes da operación

**Para:** cortar pezas de placa plana: un corte que atravesa toda a placa por cada contorno, co desprazamento da largura do corte cara ao lado do refugo, movementos de entrada e saída en arco, os furados antes do contorno que libera a peza, e un corte máis lento con perforación no centro para os furados pequenos.

**Seleccións:** os contornos pechados e os tramos abertos que se van cortar, na lapela de xeometría. Sen seleccións, corta a silueta pasante do modelo. Un contorno pechado córtase coa largura do corte no lado do retallo; un tramo aberto córtase sobre a súa liña central, sen lado para a largura do corte e sen movementos de entrada nin de saída.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Largura do corte | Soprete: o diámetro do soprete |
| Xeometría | Compensación | In computer (traxectoria con desprazamento); ou In control (G41/G42) |
| Xeometría | Sentido | Exterior horario, buratos antihorario; ou Invertido: exterior antihorario, buratos horario |
| Alturas | Altura de seguridade (soprete apagado) | 25 por riba da parte superior da peza en bruto |
| Alturas | Parte superior da placa / Parte inferior da placa | parte superior do modelo / parte inferior do modelo |
| Alturas | Altura de perforación / Altura de corte | Control numérico (en branco) |
| Pasadas | Furado pequeno por debaixo de | 32 |
| Pasadas | Avance en furados pequenos | 65 % |
| Pasadas | Sobrequeimado | 0 |
| Pasadas | Suxeitar con pontes | desactivado |
| Lead in / Lead out | Lonxitude de entrada / Lonxitude de saída | 5 / 3 |
| Avances | Avance de corte / Retardo de perforación | AutoFS (en branco: a táboa de materiais do control numérico) |

**Largura do corte.** A traxectoria é o centro do soprete: cada movemento co soprete aceso queda separado da peza unha distancia igual á metade da largura do corte, no lado do refugo. **In control** envía á saída o contorno da peza con G41/G42 e deixa que o control numérico aplique o desprazamento; require movementos de entrada e saída rectos de polo menos a lonxitude do raio da largura do corte.

**Sentido.** O valor predeterminado percorre os contornos exteriores en sentido horario e os furados en sentido antihorario, de modo que a aresta perpendicular do arco queda na peza e a aresta biselada no retallo. **Reversed** intercambia os dous, e a traxectoria indícao.

**Movementos de entrada e saída.** Arcos no lado do retallo. Un movemento de entrada ou de saída sen sitio á beira da peza acúrtase, e a traxectoria indícao ("lead-in shortened to ... mm - the stated ... mm found no room beside the part": movemento de entrada acurtado por falta de sitio á beira da peza). O sitio compróbase ao longo de todo o movemento, corda a corda, de modo que nunca se cruza unha peza veciña delgada situada entre dous puntos do movemento: este acúrtase, ou rexéitase indicando o seu nome cando non cabe ningunha lonxitude. A mesma comprobación vale para os movementos de entrada e saída de chorro de auga e de láser, o movemento de entrada de furados pequenos e a liña de perforación.

**Furados pequenos.** Un furado de menos de **Small hole below** de ancho, ou de menos de 1.5x o grosor da placa, ten a entrada desde preto do seu centro, non leva movemento de saída (no seu lugar, o **Overburn** continúa máis alá do inicio) e córtase ao **Small hole feed** do avance de corte.

**Pontes de suxeición.** **Hold with tabs** deixa ocos sen cortar de **Tab width** que suxeitan unha peza na placa, para que non poida levantarse contra o soprete. **Automatic tabs** dispón un número de pontes, ou unha ponte cada certo espazamento, repartidas uniformemente arredor de cada contorno exterior, afastadas das esquinas vivas. Cun espazamento, ningún corte entre dúas pontes é máis longo ca o espazamento: se unha ponte ten que apartarse dunha esquina, CamCraft engade unha ponte máis. Unha posición de ponte suxeita o contorno máis próximo ás súas X, Y. Un axuste propio de contorno dá ao contorno máis próximo ao seu punto as súas propias pontes automáticas, ou ningunha. Un contorno con pontes córtase por tramos: o soprete apágase en cada ponte e volve acenderse despois dela, con movementos de entrada e saída rectos. Unha ponte nun furado pequeno, ou nun contorno cun punto de comezo ou de saída, rexéitase indicando o seu nome. Cada tramo toma as lonxitudes de entrada e saída do seu contorno, incluído o axuste propio destes movementos; un estilo de entrada ou saída que pasaría por riba da ponte disponse perpendicular ao corte. Cun inicio polo bordo, cada tramo comeza fóra do bordo da placa pola súa conta, e un tramo ao que non chega ningunha traxectoria recta desde o bordo da placa rexéitase indicando o seu nome.

**Suprimir unha ponte de suxeición automática.** As filas de pontes da lapela Passes mostran **Suppress an automatic tab** mentres un contorno ten pontes de suxeición automáticas. Indique un punto: omítese a ponte automática cuxo centro do oco estea máis preto dese punto, dentro da largura da ponte máis o raio da largura do corte, e as demais pontes conservan as súas posicións. **Remove suppressed tab** quita de novo o punto. Un punto que non designa ningunha ponte automática, dous puntos que designan a mesma ponte, un punto que non é finito e unha supresión nunha operación sen pontes automáticas rexéitanse cunha mensaxe que os nomea. En MCP, `edit_operation` define a lista con `{"tabs": {"suppress": [[x, y]]}}` e bórraa cunha lista baleira.

**Mover as pontes de suxeición automáticas.** **Automatic tabs start offset** (lapela Passes, móstrase mentres un contorno ten pontes automáticas) move a primeira ponte automática de cada contorno esta distancia ao longo do seu corte, en sentido antihorario, desde o centro do bordo máis longo do contorno. As demais pontes séguena co mesmo paso, e o número de pontes non cambia. O desprazamento dá a volta ao contorno, e cada ponte segue a apartarse dunha esquina viva ou dunha ponte manual como antes. 0 (o valor predeterminado) coloca as pontes onde sempre estiveron. Un valor que non é un número, un valor negativo, un valor superior a 100000 mm e un desprazamento sen pontes automáticas rexéitanse cunha mensaxe que os nomea. En MCP, `edit_operation` defíneo con `{"tabs": {"start_offset": 10}}`.

**Bucles de esquina e sobrecorte.** Cada esquina exterior na que o corte vira o ángulo indicado ou máis pode levar un bucle no retallo, en forma de triángulo ou de arco: o corte segue recto máis alá da esquina, dá a volta no retallo e regresa ao seguinte bordo, de modo que o soprete non reduce a velocidade nin se demora sobre a peza na esquina. **Overcut** prolonga o corte de cada contorno pechado máis alá do seu inicio; a saída do corte parte do final do sobrecorte. Ambos se definen a través de MCP (`corner_loops` con `min_angle`, `size` e `shape`, e `overcut` en mm); a lapela Passes non os mostra. Cada bucle compróbase fronte á peza e ás pezas veciñas ampliadas no raio da largura do corte. Un bucle sen sitio acúrtase (catro intentos en total, primeiro co tamaño indicado), e as notas da traxectoria indícano; se ningún intento cabe, a operación rexéitase cunha mensaxe que a nomea. A nota da traxectoria dá o maior alcance dos bucles trazados: compróbeo fronte ao bordo da placa e ás bridas. Ambos se rexeitan coa compensación **In control**. Un contorno con pontes de suxeición non admite bucle nin sobrecorte, e un burato pequeno non admite bucle (un burato pequeno conserva **Overburn**). Un punto de saída de plasma debe estar no final do sobrecorte ou máis alá del.

**Regras de traxectoria e puntos de acción.** As filas das lapelas Passes e Lead in / Lead out mostran e editan regras que cambian o avance ao longo do corte. Cada regra é unha fila con interruptor; as súas filas só se mostran mentres está activada, e un factor de avance móstrase como porcentaxe do avance de corte.

- **Lock THC on small holes** bloquea o control de altura do soprete nos buratos pequenos.
- **Corner rule:** o corte dunha esquina por debaixo de **Corner under angle** faise co avance **Corner feed**, desde **Corner before** antes da esquina ata **Corner after** despois dela, cun **Corner THC lock** opcional. **Corner dwell** (desactivado de forma predeterminada) detén o soprete acendido en cada unha desas esquinas durante **Corner dwell time**, de 0.001 a 60 s. O posprocesador de plasma Tormach PathPilot escribe alí `G4 P<seconds>`; un posprocesador que non pode escribir unha pausa rexéitaa cunha mensaxe que a nomea. A pausa en esquina non se combina cos bucles de esquina.
- **Cut end rule:** o último treito dun corte, de lonxitude **Cut end distance**, execútase co avance **Cut end feed**, cun bloqueo opcional.
- **Lead-in rule** (lapela Lead in / Lead out): a entrada ao corte execútase a **Lead-in feed**, cun bloqueo opcional.
- **Action points:** **Add action point** proporciona un punto (X, Y), unha lonxitude, un factor de avance, un bloqueo THC e un nome de sinal opcional (A-Z, 0-9, `_`). O punto actúa sobre o treito do corte máis próximo á súa posición, na lonxitude indicada. Consérvanse como máximo 256 puntos; **Remove action point** elimina un.

As regras requiren o desprazamento da largura do corte calculado polo computador, non G41/G42. Apply aplícaas como unha única edición que se pode desfacer.

**Alturas e avances.** Un só corte que atravesa a peza, na cara superior da placa; non hai pasos de profundidade. As alturas, o avance e o atraso de perforación deixados en branco quedan a cargo do control numérico (AutoFS); un valor indicado debe ser positivo ("a stated feed must be positive - leave it blank for the controller's" (o avance indicado debe ser positivo; déixeo en branco para usar o do control numérico)).

**As leis do plasma.** A xeración rexeita calquera movemento co soprete acendido cuxa largura do corte alcance a peza, e calquera bordo que o corte nunca poida alcanzar. No control previo ao posprocesado, a orde de corte e o cruzamento de cortes provocan rexeitamento; un cruzamento de larguras de corte e un envorcamento da peza provocan un aviso, indicados na liña:

- "contour C...: move ... would carry the kerf into the part near X... Y... (contorno C...: o movemento ... levaría o corte dentro da peza preto de X... Y...)
  - refused" (rexeitado);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (contorno C...: o soprete nunca se achega a menos dunha largura de corte do bordo da peza preto de X... Y...; unha rañura, entalla ou chaveteiro máis estreito que a largura do corte queda salvado polo desprazamento, sen cortar; ensáncheo máis que a largura do corte ou use un corte máis estreito);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (orde de corte: o contorno C... córtase despois do contorno C..., que o encerra; un burato despois do seu contorno exterior (ou unha illa despois do seu burato) corta nunha peza xa solta);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (cruzamento de cortes: o corte do contorno C... cruza o do contorno C...; o corte atravesa unha peza xa cortada);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (cruzamento de larguras de corte: o contorno C... achégase a menos dunha largura de corte do corte do contorno C...; o control de altura do soprete pode afundirse no corte aberto).

Os dous avisos non reteñen o posprocesado. Verificar enumera cada un como un achado do tipo `plasma_kerf_crossing` ou `plasma_tip_up`, con `blocks_post: false`. O mesmo texto está nos avisos da operación. Léaos antes de posprocesar: un resultado limpo ao verificar non significa que non haxa avisos de plasma.

**Rexeitamentos habituais:** "plasma profile: no contour to cut" (perfil de plasma: non hai contorno que cortar); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (o contorno seleccionado crúzase consigo mesmo; unha traxectoria de corte non pode cruzar o seu propio corte); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (o contorno seleccionado non ten área (un anel de lonxitude nula ou colineal); non hai nada arredor do que cortar); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (a compensación no control numérico require unha entrada ao corte recta de polo menos o raio da largura do corte; o control constrúe o desprazamento sobre ela; a entrada ao corte mide ... mm); "the clearance plane (...) must stand above the cut plane (...)" (o plano de seguridade debe estar por riba do plano de corte); "plasma profile: the plate's bottom (...) stands above its top (...)" (perfil de plasma: a cara inferior da placa está por riba da súa cara superior).

## Center Punch

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vista superior do cabezal no centro de cada círculo pequeno, cunha marca en cada centro e ningunha marca no círculo grande.](../../../operation-paths.svg#CenterPunch)

Center Punch marca o centro de cada burato que é demasiado pequeno para unha perforación inicial limpa. Máis tarde, unha broca segue a marca. A operación non realiza ningún corte.

- **Xeometría.** Seleccione os círculos, ou use o modelo: cada círculo pechado do contorno do modelo é un candidato. **Minimum diameter** e **Maximum diameter** forman un intervalo. Un círculo cun diámetro dentro do intervalo recibe unha marca no seu centro. Os demais círculos e os demais contornos non reciben marca. Se ningún círculo está no intervalo, a operación rexéitase cunha mensaxe que a nomea.
- **Pausa.** O tempo de cada marca, de 0.001 s a 60 s.
- **Marcar con.** **Torch** acende o soprete durante a pausa: o posprocesador escribe `M200`, `M209 P<dwell>`, `G15`, `G16` e `M205`, sen ningún movemento de corte. **Marking head** usa o segundo cabezal da máquina. O ficheiro de datos da máquina declara ese cabezal (véxase [Máquinas](../../check-and-post/machines/)). O posprocesador envía o soprete á marca menos o desprazamento do cabezal, e escribe o código de activación do cabezal, `G4 P<dwell>` e o seu código de desactivación. O soprete non se acende.

Coloque Center Punch antes dos cortes do seu amarre. O programa posprocésase na orde da árbore. Un Center Punch situado despois dun Plasma Profile rexéitase cunha mensaxe que o nomea no control previo ao posprocesado: o corte xa soltou a peza, polo que unha marca posterior non é segura.

A comprobación da máquina avalía a onde vai o soprete para cada marca, co desprazamento do cabezal aplicado. Unha marca que leve o soprete fóra do percorrido de X ou Y rexéitase cunha mensaxe que a nomea. Un cabezal de marcado que o ficheiro de datos da máquina non declara tamén se rexeita cunha mensaxe que o nomea.

Os amarres de corte por chorro de auga e por láser aínda non teñen esta operación.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
