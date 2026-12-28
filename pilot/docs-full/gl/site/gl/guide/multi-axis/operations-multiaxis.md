+++
title = "Operacións multieixe"
description = "Unha sección por cada tipo multieixe: para que serve, os seus axustes e valores predeterminados principais, o que selecciona, as comprobacións de alcance e de colisión, e os rexeitamentos que é máis probable que atope."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia para os tipos do grupo **Multi-axis** da cinta de [operacións](@/guide/operations/_index.md): 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough e Multi-Axis Deburr. Para as lapelas en si e o que selecciona un clic, véxase esa páxina; para o que significa un rexeitamento en xeral, véxase [Como ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas), os avances en mm/min (in/min) e os ángulos en graos. Os valores predeterminados seguintes son os de partida dunha operación recén creada: avance 1200, avance de penetración 300, fresado en concordancia activado, altura de seguridade 25 por riba da parte superior da peza en bruto, límite superior na parte superior do modelo, límite inferior na parte inferior do modelo, profundidade de pasada 5, distancia lateral entre pasadas 3 e tolerancia 0.05. Unha operación á que se lle cambia o tipo conserva os valores que xa tiña; ao cambiar o tipo dunha operación indexada (3+2), esta perde a súa inclinación.

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

## O que comparten todos os tipos multieixe

**A ferramenta.** Os tipos de acabado e desbaste seguintes usan unha ferramenta de punta esférica. Rotary Parallel, Rotary Flow e Rotary Guided tamén admiten unha fresa cilíndrica plana ou unha fresa tórica, pero un programa cunha destas aínda non se pode posprocesar (véxanse [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) e [Rotary Guided](#rotary-guided)). Multi-Axis Deburr usa no seu lugar unha fresa para facer chafráns. Unha ferramenta incorrecta rexéitase e indícase o seu nome.

**A orientación: adianto, inclinación lateral e inclinación máxima.** Cada tipo ten os mesmos tres ángulos na súa lapela Passes (pasadas). Os valores predeterminados son 0 / 0 / 90, agás en Multi-Axis Deburr, cuxa inclinación máxima parte de 30 graos:

| Axuste | Que fai |
|---|---|
| Ángulo de adianto da ferramenta | con signo, ao longo do avance: un adianto positivo inclina a ferramenta cara adiante co avance, apartándoa da normal á superficie (da dirección radial nos tipos rotativos). Un adianto negativo inclínaa cara atrás, arrastrada detrás do corte: isto é o que os mecanizadores chaman atraso |
| Ángulo de inclinación lateral | transversal ao avance: un valor positivo inclina o extremo do fuso á dereita da dirección de avance, visto desde o fuso; un valor negativo inclínao á esquerda |
| Inclinación máxima | o cono no que o fuso pode abrirse desde a normal; onde a superficie pide máis, a inclinación queda pregada sobre o bordo do cono |

O ficheiro de proxecto e MCP conservan o nome almacenado `lag_deg` para a inclinación lateral, de modo que os proxectos e scripts antigos manteñen os seus valores. Multi-Axis Deburr é distinto: o seu adianto e o **Tool lag angle** inclinan ambos ao longo do percorrido, e a pasada inclínase o adianto menos o atraso ([Multi-Axis Deburr](#multi-axis-deburr)).

O centro da bóla non se move cando a ferramenta se inclina: a orientación decide cara a onde apunta o fuso, non onde cae o corte. Os tipos con ferramenta de bóla verifican os seus cortes fronte ao modelo como unha bóla varrida, dentro da tolerancia do tipo. Multi-Axis Deburr, pola contra, comproba o seu cono, o mango e o portaferramentas.

**Notas do plan base.** 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Swarf e Multi-Axis Rough planifican primeiro os puntos de corte e despois orientan a ferramenta neles. A traxectoria orientada conserva as notas dese plan, en primeiro lugar e en orde, de xeito que unha nota como unha mostra rexeitada ou un flanco empinado sen cortar aparece na liña de estado e na operación, e non se perde ao orientar a ferramenta.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour e Multi-Axis Rough; desactivado por defecto). Onde o mango da ferramenta orientada tocaría a peza, o fuso inclínase ata o ángulo libre máis próximo dentro do cono de inclinación máxima; as posicións nunca se moven. Onde ningún ángulo do cono queda libre, a xeración detense: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (o mango da ferramenta toca a peza nun movemento da traxectoria orientada e ningunha pose dentro do cono de inclinación máxima o evita: amplíe o cono, acurte a ferramenta ou desactive a evitación do mango). Co interruptor desactivado, a verificación previa ao posprocesado segue detectando un mango que toca.

**Os cambios de pose fanse no baleiro.** Un cambio de pose de máis de 30 graos entre movementos por debaixo do plano de seguridade rexéitase ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut": un xiro de pose tan grande faise no baleiro, nunca durante un corte); no seu lugar, os movementos de unión entre pasadas retraen a ferramenta, xírana e penetran.

**A máquina debe poder alcanzar a pose.** Un movemento inclinado necesita unha máquina con eixes xiratorios que permitan inclinar. A comprobación da máquina rexeita cada movemento que a máquina montada non pode realizar, e noméao: "move ... tilts the tool; <machine> states no tilting rotary", "move ... commands B ... deg; <machine> states no B axis", "move ... commands A ... deg, the travel is ..." (o movemento inclina a ferramenta ou pide un eixe que a máquina non declara, ou supera o percorrido). Unha máquina cuxo único eixe xiratorio xira arredor de X (unha mesa de 4º eixe) avalíase a través dese único eixe: "<machine>'s only rotary, A about X, cannot reach that pose". A máquina integrada **Tilt-head 5-axis** pode realizar as poses; a VMC simple non pode, así que posprocese o traballo de mecanizado con máis de tres eixes cunha máquina que declare os seus eixes xiratorios.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Vista de pasadas de contornos a Z constante co eixe da ferramenta inclinado.](../../../operation-paths.svg#Contour5D)

**Para:** o acabado de paredes empinadas con aneis a Z constante, coa ferramenta inclinada afastándose da parede. Escóllao en lugar dos contornos a Z constante de 3D Finish cando o portaferramentas ou o mango rozarían unha parede profunda cunha pose vertical.

**Seleccións:** ningunha; rodea con aneis todo o modelo.

Percorre só o exterior do modelo. Onde a súa banda Z atopa unha parede interior aberta por arriba (unha xanela que atravesa toda a peza, un furado ou un caixeado), deixaría esa parede sen cortar, así que rexeita o nivel cunha mensaxe que o nomea e indica a Z e as X Y da abertura: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ...". Mova a banda (Top Z e Bottom Z) fóra da abertura, ou mecanice a parede interior cun 2D Contour ou un 2D Pocket. Unha abertura na que a ferramenta non pode entrar por arriba (un caixeado aberto só por abaixo) non se rexeita.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior / Z inferior | A superior é o plano do primeiro anel; a inferior, o do último nivel |
| Alturas | Salto por debaixo da altura de seguridade (Z de retracción) | desactivado |
| Pasadas | Inclinación cara adiante / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisións do mango | desactivado |
| Pasadas | Altura de crista | 0.05: os niveis baixan 2 x sqrt(raio da ferramenta x altura de crista) |
| Avances | Avance / avance de penetración / fresado en concordancia | 1200 / 300 / activado |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Vista de pasadas paralelas sobre unha superficie co eixe da ferramenta inclinado.](../../../operation-paths.svg#Parallel5D)

**Para:** o acabado con pasadas paralelas de ida e volta de zonas abertas, de pendente suave a moderada, cunha ferramenta inclinada. Escóllao en lugar do paralelo de 3D Finish cando un ángulo de inclinación cara adiante evita que a bóla traballe co seu centro morto en zonas case planas.

**Seleccións:** ningunha; cobre todo o modelo.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Pasadas | Distancia lateral entre pasadas | Automática: a partir da altura de crista e da ferramenta segundo a lei da crista, multiplicada polo coseno da pendente |
| Pasadas | Inclinación cara adiante / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisións do mango | desactivado |
| Pasadas | Altura de crista | 0.05 |
| Avances | Avance / avance de penetración / fresado en concordancia | 1200 / 300 / activado |

Unha distancia lateral indicada é o espazamento en terreo plano; nunha pendente segue o coseno do terreo.

5-Axis Parallel admite un punto de inicio e un punto de saída. O corte comeza na esquina da traxectoria de ida e volta máis próxima ao punto de inicio. A última pasada remata na esquina máis próxima ao punto de saída. Unha selección que non teña ningunha esquina preto rexéitase, e a mensaxe noméaa.

## 5-Axis Flow

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![Vista de pasadas sobre unha superficie curva que seguen a dirección da superficie.](../../../operation-paths.svg#Flow5D)

**Para:** as liñas de 5-Axis Parallel, pero seguindo a dirección de menor curvatura da propia superficie en lugar dunha traxectoria recta de ida e volta. Escóllao en zonas con transicións suaves entre superficies e de curvas amplas onde as liñas rectas cruzan o fluxo; o terreo plano córtase en pasadas rectas. Os axustes e os valores por defecto son os de 5-Axis Parallel; a dirección lese do modelo, non se define.

## Multi-Axis Contour

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Vista dunha ferramenta inclinada que segue unha cadea espacial seleccionada.](../../../operation-paths.svg#MultiAxisContour)

**Para:** percorrer coa bóla as arestas seleccionadas do modelo, estean onde estean, cunha ferramenta inclinada: un chafrán ou un seguimento ao longo dunha aresta 3D. Escóllao en lugar de 2D Trace cando a aresta non está nun só plano.

**Seleccións:** unha ou máis cadeas de arestas na lapela Xeometría. Unha operación nova non fai ningún corte ata que se seleccionan cadeas: "multi-axis contour needs at least one picked edge chain of two distinct points".

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior / Z inferior | a xanela de mecanizado; unha cadea fóra dela rexéitase, nunca se recorta |
| Pasadas | Inclinación cara adiante / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisións do mango | desactivado |
| Pasadas | Tolerancia | 0.05 (só a marxe para verificar; non xera nada) |
| Avances | Avance / avance de penetración / fresado en concordancia | 1200 / 300 / activado |

**Rexeitamentos habituais:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (cómpre unha ferramenta de punta esférica); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (a cadea seleccionada está fóra da xanela: amplíe os límites superior e inferior da Z da peza ou volva seleccionar); "multi-axis contour found no model to ride".

## Swarf

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vista de pasadas ao longo dun flanco regrado cunha ferramenta inclinada.](../../../operation-paths.svg#Swarf)

**Para:** o acabado de flancos regrados (superficies rectas nunha dirección, como unha parede con ángulo de saída) con pasadas ao longo das xeratrices. Escóllao en paredes regradas; as zonas de dobre curvatura son traballo de 5-Axis Parallel.

**Seleccións:** ningunha; as xeratrices lense do modelo.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior / Z inferior | A superior é o plano da primeira liña; a inferior, o da última |
| Pasadas | Distancia lateral entre pasadas | Automática: segundo a lei da crista, transversalmente ás xeratrices |
| Pasadas | Inclinación cara adiante / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Altura de crista | 0.05 |
| Avances | Avance / avance de penetración / fresado en concordancia | 1200 / 300 / activado |

![Exemplo non seguro de swarf en cinco eixes en CamCraft con traxectorias de colisión en vermello ao longo dun álabe cilíndrico](../../../images/guide/op-multiaxis-swarf.png)

**Exemplo non seguro: non o posprocese nin o mecanice.** En `examples/guide-multiaxis.camproj`, `Swarf1` ten **1197 avisos de golpe do mango** (o mango ou o portaferramentas intersecan o material), **19 avisos de golpe no varrido** (o conxunto da ferramenta interseca o material durante un cambio de pose), **9 avisos de movemento rápido no material en bruto** (os movementos rápidos entran no material restante) e **6 avisos de movemento rápido na peza** (a ferramenta toca a peza nun movemento rápido). As traxectorias vermellas mostran este estado non seguro; esta non é unha receita de swarf verificada. O posprocesador rexeita o proxecto e nomea estas colisións. Ese rexeitamento é correcto. Antes de usar este amarre, elimine con desbaste o material en bruto que estorba e escolla un conxunto de ferramenta con lonxitude útil suficiente para librar a peza. Corrixa a inclinación cara adiante ou a inclinación lateral, ou divida e reoriente as pasadas onde o conxunto non poida librar o flanco. Defina as alturas de seguridade e de retracción de modo que os movementos rápidos e os cambios de pose se fagan lonxe do material restante, da peza e dos útiles de suxeición. Volva xerar a traxectoria da ferramenta e comprobe, antes de posprocesar ou mecanizar, que ao verificar a operación corrixida non hai avisos de golpe do mango, de movemento rápido no material en bruto, de golpe no varrido nin de corte non desexado na peza. Un programa orientado que a simulación da peza en bruto indica como "not judged" (non avaliado) non está aprobado en canto á seguridade; consulte [Comprobacións](@/guide/multi-axis/checks.md).

**Rexeitamentos habituais:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (non se atopou ningunha xeratriz que seguir: esta superficie cúrvase case igual en todas as direccións; as zonas de dobre curvatura son traballo para a operación paralela de cinco eixes ou para Scallop); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (as xeratrices deste modelo van segundo Z, é dicir, son paredes verticais: os seus flancos correspóndenlles aos aneis de contornos a altura Z constante, que son traballo para a operación de contorno de cinco eixes); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (as xeratrices xiran ao longo da zona e ningunha dirección recta única de pasada as segue: divida as caras regradas ou faga o acabado coa operación paralela de cinco eixes); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (a malla é demasiado grosa para que se vexan as xeratrices en ningún sitio: refínea ou faga o acabado coa operación paralela de cinco eixes).

Cada subida de saída coa ferramenta deitada compróbase cunha distancia exacta do varrido da ferramenta. Un movemento rápido de retracción que non pode subir en vertical sae primeiro ao longo da normal de contacto.

## Advanced Swarf

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vista de sucesivas pasadas grosas e finas ao longo dun flanco regrado.](../../../operation-paths.svg#AdvancedSwarf)

**Para:** executar Swarf de groso a fino. Cada pasada de desbaste multiplica por catro a altura de crista admitida e duplica o espazamento; a última pasada corta á altura de crista indicada. Escóllao en lugar de Swarf cando unha soa pasada quitaría demasiado dunha vez.

Os mesmos axustes que en Swarf, máis **Pass count** na lapela Pasadas: 2 nunha operación nova, de 1 a 4 (o panel limita o valor a ese intervalo). Os mesmos rexeitamentos que en Swarf.

## Rotary Contour

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Vista de pasadas en anel arredor do eixe de rotación axustado.](../../../operation-paths.svg#RotaryContour)

**Para:** o acabado dunha peza torneada en aneis arredor do seu eixe, coa ferramenta orientada tomando como referencia a dirección radial. O eixe segue o **Rotation axis** da operación; se non, o da máquina montada; se non, un axuste ao modelo. Escóllao para unha peza que está de pé sobre o seu eixe; unha barra deitada é traballo de Rotary Parallel. As iconas de Rotary Contour e Rotary Parallel na barra de ferramentas mostran esta diferenza: un eixe de peza Z vertical e un eixe de peza X horizontal.

**Seleccións:** ningunha.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior / Z inferior | proxectadas sobre posicións ao longo do eixe axustado: a superior onde comeza o tramo, a inferior onde remata |
| Alturas | Raio de seguridade | desactivado; mentres está activado, o raio fixa os movementos rápidos e as unións, e Clearance Z conserva unha nota. Manteña Clearance Z por riba da peza: un valor por debaixo dela pode cambiar o programa. Top Z e Bottom Z mantéñense: son estacións ao longo do eixe |
| Pasadas | Inclinación cara adiante / inclinación lateral / inclinación máxima | 0 / 0 / 90, medidos desde a dirección radial |
| Pasadas | Altura de crista | 0.05: as estacións colócanse segundo a lei das cristas entre pasadas |
| Lead in / Lead out | Lead in/out / Lead arc radius | None: unha penetración radial para entrar e unha retirada radial para saír (Tangential propón inicialmente un raio de 2 mm) |
| Avances | Avance / avance de penetración / fresado en concordancia | 1200 / 300 / activado |

**Lead in / Lead out.** Con **Lead in/out** en **Tangential**, cada pasada (cada anel en Rotary Contour) na que se entra cunha penetración radial accede á peza por un semicírculo co **Lead arc radius**, tanxente á pasada no seu inicio. Cada pasada da que se sae cunha retirada radial abandona a peza polo semicírculo simétrico. O círculo está no plano formado pola pasada e a dirección radial, polo que a penetración se detén a dous raios da peza. A ferramenta mantén a mesma orientación durante toda a entrada ou saída, polo que o eixe xiratorio non xira. Cada entrada ou saída compróbase contra a peza coa mesma comprobación de folgura da bóla que as pasadas, e debe quedar por debaixo do raio de retracción. Cun **Stock to leave** en Rotary Parallel, a comprobación considera a bóla, o mango e o portaferramentas aumentados nese valor, polo que unha entrada ou saída tamén respecta a sobremedida. Con elementos **Do not touch** en Rotary Parallel, cada entrada ou saída tamén debe respectar a distancia de seguridade deses elementos. Cunha ferramenta que non corta no centro, non se escribe unha entrada que penetraría na peza en bruto. Unha entrada ou saída que non supera unha comprobación omítese: esa pasada conserva a súa penetración ou retirada, e unha nota indica a pasada e o motivo. As notas tamén contan as entradas e saídas escritas. Unha unión que non é radial non leva entrada nin saída, por exemplo as unións axiais dunha peza de pé sen alturas radiais. Un raio que non sexa un número maior que 0 rexéitase cunha mensaxe que o nomea. En Rotary Parallel, unha entrada ou saída Tangential tamén se rexeita, cunha mensaxe que a nomea, cunha fresa cilíndrica plana ou unha fresa tórica ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), e xunto cun **Stepdown** ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): desactive a entrada e saída para os niveis de desbaste ou deixe a profundidade de pasada baleira. **None** é o programa sen entradas nin saídas, sen cambios.

**Resolved rotation axis.** Na lapela **Passes**, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow e Rotary Guided mostran **Resolved rotation axis** (o eixe de rotación resolto) coa súa orixe (**Stated by operation**, **Stated by machine** ou **Fitted from model**), o **Axis point (setup frame)** e a **Axis direction**. As filas len o borrador actual e usan o mesmo método de resolución que a xeración. Mostran **Unavailable** cando ese método non pode dar unha recta.

**Rexeitamentos habituais:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (as normais do modelo non comparten ningún eixe de rotación: unha peza torneada é traballo xiratorio; faga o acabado dunha forma libre cos tipos de cinco eixes); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (calquera eixe se axusta igual a este modelo: cúrvase igual en todas as direccións; unha zona abovedada é traballo para Contour ou Parallel de cinco eixes); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (o eixe da peza está deitado sobre a mesa: o acabado dunha barra deitada faise con pasadas ao longo dela: Rotary Parallel).

**Unha peza que non é unha forma de revolución.** Sobre unha recta de rotación indicada (o eixe propio da operación ou o da máquina), Rotary Contour fai o acabado con aneis dunha peza ovalada, lobulada ou con caras planas. En cada estación axial, a bóla dá unha volta arredor da peza, baixada sobre ela ao longo da dirección radial, e a comprobación da bóla varrida verifica cada movemento. Un anel detense onde a bóla radial non pode facer o acabado: unha cara á altura do ecuador da bóla, unha zona máis estreita que a bóla, ou o mango ou o portaferramentas indicados a 0.5 mm ou menos da peza. Unha nota indica cada tipo de parada coas súas estacións axiais e o material que queda alí. A función de verificar non informa dunha pasada que falta, así que faga o acabado dese material con outra operación. Nunha peza así, o ángulo de adianto, a inclinación lateral, unha banda radial, as caras seleccionadas e os elementos Do not touch rexéitanse cunha mensaxe que os nomea. Cada anel pechado fai xirar A unha volta completa no mesmo sentido, de modo que A vai acumulando voltas, anel tras anel, e a seguinte operación desfainas. Isto custa tempo de ciclo: cunha velocidade de A de 360 graos por minuto, cada anel tarda polo menos un minuto. A nota do programa indica as voltas.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### Cilindros de altura dos tipos xiratorios

Unha altura que é un raio arredor do eixe de rotación móstrase na vista 3D como un cilindro translúcido arredor dese eixe. Ten a cor da súa altura (Clearance, Retract, Top, Bottom), un círculo en cada extremo, liñas ao longo da súa lonxitude, un recheo suave e unha etiqueta co nome. Comeza un pouco antes da peza en bruto e remata un pouco despois dela. Sen peza en bruto, abrangue o modelo.

- En Rotary Contour, Rotary Parallel e Rotary Offset, o cilindro está onde vai a **punta da ferramenta**. Unha altura sen raio é unha Z, e móstrase como un plano. Mentres **Clearance radius** está activado, os movementos rápidos usan ese raio e non o valor de Clearance Z que está por riba del na páxina.
- En Rotary Parallel con **Stock to leave**, os movementos rápidos e as unións quedan máis afastados que o cilindro na medida da sobremedida. Por exemplo, cunha sobremedida a deixar de 0.5 mm, un cilindro Clearance a 16.2 mm ten os seus movementos rápidos a 16.7 mm.
- En Rotary Flow e Rotary Guided, o cilindro está onde vai o **centro da bóla**. A etiqueta co nome e a lenda das alturas din "(ball center)" (centro da bóla).
- En Rotary Contour e Rotary Parallel, as unións saltan no menor dos dous raios. Se alí fixa Retract por riba de Clearance, o seu cilindro móstrase no raio Clearance.
- O cilindro segue un valor mentres o edita. A lenda das alturas dá o valor cunha "R".
- Un clic atravesa o cilindro ata a peza. O cilindro non cambia ningunha traxectoria da ferramenta.
- Se a vista non mostra ningún cilindro, non se pode ler o eixe ou o raio. Por exemplo, "Stock OD" necesita unha peza en bruto.

<a id="rotary-parallel"></a>

## Rotary Parallel

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Vista das pasadas ao longo dunha barra en sucesivas posicións xiratorias.](../../../operation-paths.svg#RotaryParallel)

**Para:** o acabado dunha barra torneada con pasadas ao longo do seu eixe axustado, distribuídas arredor da volta. Escolla esta operación para unha barra deitada sobre a mesa.

Os axustes son os de Rotary Contour (incluída a nota sobre **Clearance radius** na lapela Heights), máis **Stepover** (Auto: segundo a lei das cristas entre pasadas, arredor da volta; un valor indicado é a separación arredor da volta). As súas alturas lense como raios arredor do eixe da barra. A vista 3D mostra un raio fixado como un cilindro translúcido (consulte [Cilindros de altura](#height-cylinders-of-the-rotary-kinds)).

**A ferramenta.** Unha ferramenta de punta esférica, unha fresa cilíndrica plana ou unha fresa tórica. As dúas últimas seguen as pasadas da bóla, con cada punto desprazado cara a fóra ata que a ferramenta real se apoia na peza.

> Un programa cunha fresa cilíndrica plana ou unha fresa tórica **aínda non se pode posprocesar**. A comprobación detecta un corte indebido da ferramenta real na peza, pero non mide o material que a ferramenta deixa, polo que se rexeita o posprocesamento. Use unha ferramenta de punta esférica para unha peza que queira cortar.

Con estas dúas ferramentas, a operación rexeita o seguinte, cunha mensaxe que o nomea:

- unha peza que non é redonda;
- unha demasía a deixar;
- elementos **Do not touch**;
- un ángulo de adianto ou de atraso;
- caras seleccionadas;
- unha altura radial superior ou inferior;
- unha peza en bruto que continúa máis alá dun extremo do modelo;
- unha ferramenta que non corta no seu centro, cando necesitaría unha entrada en rampla.

**Stock to leave** na lapela Passes (mm, 0 por defecto) deixa unha sobremedida radial na peza, como en Rotary Flow (consulte alí [Stock to leave](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Profundidade de pasada en Rotary Parallel

**Stepdown (radial)** na lapela Passes (mm, baleiro por defecto) fai o desbaste da barra por niveis coas mesmas pasadas que fan o seu acabado, como en Rotary Flow (consulte [Profundidade de pasada en Rotary Flow](#stepdown-on-rotary-flow) para os niveis, o baleiro omitido, os cilindros de unión e **Max passes**). As diferenzas son:

- As pasadas planifícanse unha soa vez, co **Stock to leave** da operación. Cada nivel mantén esas pasadas fóra do seu propio cilindro arredor do eixe de rotación, de modo que cada nivel é a traxectoria de pasadas paralelas do acabado, levantada onde a peza queda dentro do cilindro.
- Para omitir o baleiro, a peza en bruto tómase como o cilindro que rodea a peza en bruto do amarre, non posición por posición. Por iso, sobre unha barra escalonada percórrese con avance de traballo máis baleiro que en Rotary Flow, nunca menos. Cun ángulo de adianto ou de atraso, os movementos que o nivel anterior xa cortou percórrense de novo con avance de traballo.
- Cada nivel entra ao longo do raio en cada tramo que corta. Por iso, unha profundidade de pasada necesita unha fresa esférica que corte no centro: unha ferramenta que teña que entrar en rampla rexéitase cunha mensaxe que a nomea.
- A escaleira de niveis toma a súa parte superior da peza en bruto do amarre e a inferior da peza. Un **Top** ou **Bottom** radial indicado na lapela Heights rexéitase cunha mensaxe que o nomea; a banda Z (Top e Bottom de Part Z) segue limitando as pasadas ao longo da barra. As caras seleccionadas manteñen o corte de cada nivel sobre a selección.
- Os elementos **Do not touch** só se evitan coa pasada única. Unha profundidade de pasada con calquera destes elementos rexéitase cunha mensaxe que o nomea: borre os elementos ou deixe baleira a profundidade de pasada. Unha peza que non é unha forma de revolución (as pasadas por envoltura) tampouco admite profundidade de pasada.
- Cada nivel compróbase contra a peza coa fresa esférica planificada. Xunto a unha parede orientada a través do raio (o lado dun chaveteiro), un nivel que tivese que retirarse metendo a ferramenta na parede rexéitase cunha mensaxe que o nomea e nunca se corta.
- Se se deixa baleiro, obtense o mesmo programa ca antes, e o ficheiro de proxecto non escribe as claves. A través de MCP, defina `stepdown` e `max_passes` nos `params` de `add_operation` ou `edit_operation`. Unha profundidade de pasada que non sexa maior ca 0, un Max passes menor ca 1, ou un Max passes sen profundidade de pasada rexéitase ao aplicalo ou ao abrir o ficheiro.

**Rexeitamentos habituais:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour"; "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it"; "Rotary Parallel: a stepdown needs the setup's stock ..."; "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..."; "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..."; "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..."; "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..."; "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (o mesmo con "a bull-nose tool"); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty".

**Do not touch** en **Geometry > Boundary** protexe caras do modelo ou cadeas de arestas, como en 3D Finish (consulte [Rotary Guided](#rotary-guided) para saber como se deteñen as pasadas neles).

## Rotary Offset

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Vista de pasadas de desbaste que envolven unha peza torneada.](../../../operation-paths.svg#RotaryOffset)

**Para:** o desbaste dunha barra torneada por envoltura: cada nivel retira da pel unha penetración radial, coas pasadas distribuídas arredor da barra. Escolla esta operación para facer o desbaste antes de Rotary Contour ou Rotary Parallel.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de seguridade / Z superior / Z inferior | posicións ao longo do eixe axustado; a escaleira de niveis só fai o desbaste entre elas |
| Alturas | Raio de seguridade | desactivado; mentres está activado, a fila Clearance Z está oculta: Rotary Offset non le Clearance Z, e o seu valor volve cando se desactiva o raio. Top Z mantense: é unha posición ao longo do eixe |
| Alturas | Profundidade de pasada (radial) | 5 |
| Pasadas | Distancia lateral entre pasadas | 3, en lonxitude de arco desenvolvida arredor da barra |
| Pasadas | Material a deixar | 0 |
| Pasadas | Estratexia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Pasadas | Inclinación cara adiante / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Tolerancia | 0.05 (a marxe para verificar) |
| Lead in / Lead out | Entrada | Plunge, cara abaixo polo radial (tamén Ramp, Helix, Arc) |
| Lead in / Lead out | Final de nivel | Elevación recta (tamén Arc) |

**Entrada e final de nivel.** Con **Entry** en **Plunge**, cada nivel comeza cunha baixada polo radial ata dentro da peza en bruto. **Ramp** e **Helix** baixan a cada nivel ao longo do corte ou arredor dun burato. O ángulo da rampla e o ángulo da hélice son ángulos reais na punta da ferramenta, no raio de cada nivel, non sobre a folla desenvolvida, así que ningunha parte dunha entrada é máis empinada ca o ángulo que se defina (o centro da esfera, máis afastado, ten menos pendente). Unha hélice definida polo seu paso mantén esa baixada por volta. Unha opción Ramp sen ángulo propio fai zigzag co ángulo de rampla de nivel a nivel. Con **Entry** en **Plunge**, non se transforma nada: un movemento de unión de niveis Keep down que baixa en rampla ao longo dun anel conserva o seu ángulo de rampla de nivel a nivel tal como se mide sobre a folla desenvolvida. Con **Level end** en **Arc**, cada nivel remata cun cuarto de arco que sobe ao longo do seu último corte, en lugar dunha elevación recta. O seu raio é o raio do arco ou, se non se define ningún raio de arco, o diámetro da ferramenta.

Cada entrada e cada movemento de saída deben caber na zona que o nivel xa despexou, por debaixo do raio de seguridade, e sen tocar a peza no programa coas poses aplicadas. Onde algún non cabe, ese nivel conserva a penetración ou a elevación recta. A liña de estado identifica o nivel polo seu raio e indica o motivo, por exemplo "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Se unha entrada ou un movemento de saída se achega demasiado á peza no programa coas poses aplicadas (a esfera, ou a ferramenta por riba dela ao longo da súa pose, inclinándose con calquera inclinación de avance ou lateral: os seus labios, o seu mango e o seu portaferramentas cos seus propios diámetros, ou o colo debuxado da ferramenta e o corpo modelado do portaferramentas cando os ten), todos os niveis usan a penetración e a elevación recta, e a liña de estado di por que. Ese programa compróbase do mesmo xeito; se tamén falla, a operación rexéitase indicando ambos os motivos. **Level end: Arc** só está dispoñible en Rotary Offset. A través de MCP é o parámetro de operación `links.approach.level_exit_arc` (`true` para o arco). O ficheiro de proxecto só escribe esta clave cando o arco está activado.

Con **Strategy** en **Zigzag**, cada nivel fai o acabado das súas paredes cun anel de peche. Isto elimina as cristas entre os extremos das filas en zonas planas e noutras paredes perpendiculares ás filas. Un anel que dá a volta completa omite as arestas duplicadas da costura, así que non corta dúas veces a mesma liña de costura. Un límite que non envolve a costura péchase con normalidade. Inspeccione a traxectoria xerada; isto non cambia os rexeitamentos de costura de Adaptive que se indican máis abaixo.

A envoltura abre a peza ao longo dunha costura. Cando ningún ángulo de costura queda libre das características da peza, por exemplo nun tambor escalonado dun ficheiro STEP cun caixeado envolto na súa pel, a envoltura fai que a súa costura corte directamente a través dunha banda lisa da pel exterior ou dunha tapa do extremo, no medio da máis ancha desas bandas, lonxe de todas as características. A peza só se rexeita cando unha característica dá a volta completa, de xeito que todos os ángulos a atopan.

**Rexeitamentos habituais:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)"; "at every angle the seam could take (a feature all the way round), ..."; "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..."; "the wrapped work has no radial extent to rough"; "the height window leaves no station of the work to rough".

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Vista de pasadas de fluxo que fan a transición entre dúas arestas helicoidais seleccionadas nun rotor torneado.](../../../operation-paths.svg#RotaryFlow)

**Para:** o acabado dunha banda helicoidal nunha peza torneada, como o flanco dun rotor de parafuso ou unha rañura en espiral, cun eixe xiratorio continuo de 4 eixes. As pasadas fan a transición dunha aresta guía seleccionada á seguinte, de modo que cada pasada segue a hélice. Escolla esta operación cando os aneis (Rotary Contour) ou as pasadas rectas (Rotary Parallel) cruzan a banda cun ángulo desfavorable.

**Seleccións:** unha ou máis cadeas de arestas na lapela Geometry: as arestas da banda. Non hai Top Z nin Bottom Z: as cadeas seleccionadas delimitan a banda. As cadeas seleccionadas lense como un único conxunto ordenado:

- Dúas cadeas mecanizan unha banda entre elas.
- Tres ou máis cadeas mecanizan unha banda por cada par adxacente. O corte dunha cadea de límite compartida faise unha vez, non dúas.
- Unha soa cadea helicoidal mecaniza a revolución completa: a súa segunda aresta é a seguinte volta da mesma cadea.
- Unha cadea que vai en sentido contrario á súa parella percórrese ao revés, e as notas indícano. Non é necesario inverter unha selección.

Rotary Flow rexeita un conxunto de guías no que dúas cadeas guía calquera se toquen ou se crucen, non só as adxacentes. O rexeitamento nomea as dúas guías e o punto de cruzamento.

**Eixe de rotación.** O eixe indícase, non só se axusta: o eixe propio da operación; se non o ten, o eixe xiratorio da máquina a través do cero peza. Se non hai ningún dos dous, o eixe axústase ao modelo como en Rotary Contour.

Un eixe declarado non necesita unha forma de revolución. Un cilindro cortado a inglete (un extremo perpendicular e o outro cortado en ángulo), un rotor de parafuso, unha peza ovalada ou lobulada e unha peza cun plano en D aceptan a liña declarada, tanto se é o eixe propio da operación como a liña xiratoria da máquina. O avaliador le a propia liña declarada e nunca un reaxuste. Cando un axuste fiable da peza está sobre a mesma liña, a liña declarada acéptase. Cando un axuste fiable está sobre unha liña distinta, a operación rexéitase cun texto que nomea o eixe axustado propio da peza e lle pide que aliñe a peza, e a liña declarada nunca se substitúe sen avisar. Unha peza sen ningunha revolución fiable (de forma libre) toma a primeira liña declarada. Nunha peza que é de revolución con algúns elementos nos extremos, como o plano final en ángulo, o filtro tolera a minoría de caras que non concordan. A bóla chega aos vales dunha peza lobulada, e a comprobación da bóla varrida segue a comprobar cada movemento emitido contra cada faceta. Os demais tipos xiratorios seguen a rexeitar unha peza que non sexa unha forma de revolución.

**Keep the cut off the tool's tip.** Na punta, unha fresa de perfil de media bóla xira case sen velocidade de corte, así que roza en lugar de cortar. Esta fila da lapela Passes afasta o corte da liña central da ferramenta, mediante un de dous métodos que fan o mesmo traballo. Escolla un na súa lista despregable; debaixo só se mostran as filas dese método, cunha liña que di o que fai na máquina:

- **Off** (o valor predeterminado): a ferramenta queda sobre o eixe e o corte faise na súa liña central.
- **Tilt the tool**: as filas **Tool lead angle**, **Side tilt angle** e **Max tilt**. A ferramenta inclínase respecto da dirección radial segundo os ángulos; **Max tilt** é o cono ata o que se pode abrir a inclinación, e non limita nada máis. Nunha máquina con dous eixes xiratorios, ambos se moven para manter a inclinación. Nunha máquina cun só eixe xiratorio (unha mesa de 4 eixes), o ángulo de adianto xira a ferramenta arredor dese eixe xiratorio, inclinándoa cara ao lado ao que cada pasada xira arredor do eixe; unha pasada que vai ao longo do eixe, ou que xira nos dous sentidos (unha guía en forma de S), rexéitase ao xerar cunha mensaxe que a nomea, e o mesmo ocorre cunha inclinación lateral, que inclina a ferramenta cara ao eixe xiratorio. Nunha máquina que fresa e tornea cuxo único eixe xiratorio é o C do fuso, a marca de C mantén a ferramenta motorizada na súa posición radial, así que calquera inclinación se rexeita ao xerar cunha mensaxe que a nomea. A ferramenta adopta a postura inclinada da pasada no baleiro, por riba da peza, e fai a penetración con esa postura.
- **Shift the tool**: a fila **Lateral shift**. A ferramenta permanece dereita, na dirección radial, e a bóla queda a esa distancia ao lado do eixe, de modo que o corte o fai o seu lado e non a súa punta: un valor positivo é a parte dianteira (-Y da máquina, nun eixe A arredor de +X) e un valor negativo, a traseira. As alturas seguen a ser a parte radial. Un desprazamento necesita un eixe declarado (o propio da operación ou o xiratorio da máquina); cun eixe axustado rexéitase, porque un eixe axustado non ten parte dianteira nin traseira. Un desprazamento demasiado grande para que a bóla chegue á peza rexéitase cunha mensaxe que o nomea.

Cambiar o método na lista despregable non cambia ningún valor: o método anterior permanece no programa ata que defina un valor do novo, e entón queda apartado. **Off** pon os dous métodos a 0; mentres a páxina siga na operación, ao escoller de novo un método recupéranse os seus valores. Un proxecto que declara á vez unha inclinación e un desprazamento (gardado antes de que se excluísen entre si, ou definido mediante MCP) mostra que a elección necesita unha corrección, coas filas dos dous métodos abertas, e a xeración rexéitao: "Rotary Flow: lead/side tilt and shift both set; pick one". Poña un deles a 0 ou escolla o método que quere conservar.

**A ferramenta.** Unha ferramenta de punta esférica, unha fresa cilíndrica plana ou unha fresa tórica. As dúas últimas seguen as pasadas de fluxo da esférica: cada punto desprázase cara a fóra ao longo do eixe da ferramenta ata que a fresa real se apoia na peza. Nunha cara plana, a ferramenta queda perpendicular á parte plana, como o fai a pose da esférica, e crúzaa nun só movemento.

> Un programa cunha fresa cilíndrica plana ou unha fresa tórica **aínda non se pode posprocesar**. A comprobación detecta un corte indebido da ferramenta real na peza, pero non mide o material que a ferramenta deixa, polo que se rexeita o posprocesamento. Use unha ferramenta de punta esférica para unha peza que queira cortar.

Con estas dúas ferramentas, a operación rexeita o seguinte, cunha mensaxe que o nomea:

- unha demasía a deixar;
- unha profundidade de pasada;
- un movemento de entrada e saída nas pasadas: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- un ángulo de adianto ou de atraso;
- un desprazamento lateral;
- os estilos de enlace **Spiral** e **Spiral lap** (use **Lift**).

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Raio de seguridade | 25 por riba da parte superior da peza en bruto, lido como raio ao centro da bóla arredor do eixe; móstrase como un [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Raio de retracción | desactivado: as unións fanse no raio de seguridade |
| Pasadas | Eixe de rotación | segue a máquina |
| Pasadas | Manter o corte fóra da punta da ferramenta | Off: a bóla queda sobre o eixe |
| Pasadas | Material a deixar | 0: a bóla percorre a peza |
| Pasadas | Profundidade de pasada (radial) | Unha pasada: toda a profundidade nun só nivel (véxase [Profundidade de pasada en Rotary Flow](#stepdown-on-rotary-flow)) |
| Pasadas | Máximo de pasadas | Sen límite; móstrase cando se define unha profundidade de pasada |
| Pasadas | Distancia lateral entre pasadas | Auto: segundo a lei da crista; un valor declarado é o espazamento no raio máis exterior da banda |
| Pasadas | Estilo de unión | Lift |
| Pasadas | Adianto / inclinación lateral / inclinación máxima (Tilt) | 0 / 0 / 90 |
| Pasadas | Desprazamento lateral (Shift) | 0 |
| Pasadas | Altura de crista | 0.05: a altura de crista admisible entre pasadas |
| Lead in / Lead out | Entrada e saída tanxenciais | desactivado: a penetración radial en cada pasada e a elevación radial ao saír dela; activado, un raio en mm (2 ao activalo) |
| Avances | Avance / avance de penetración / fresado en concordancia | 1200 / 300 / activado |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Material en exceso nos tipos xiratorios de bóla

**Stock to leave** na lapela Passes (mm, 0 por defecto) deixa material na peza para unha pasada posterior. É igual en Rotary Flow, Rotary Guided e Rotary Parallel. O centro da bóla queda esa distancia máis separado da peza, ao longo da normal á superficie: a operación planifica unha bóla de raio `r + stock to leave` sobre a peza. Os topes do extremo empinado, os topes do extremo delgado e as proteccións da bóla varrida calcúlanse para esa bóla máis grande, así que cada movemento conserva a sobremedida. O programa NC segue a indicar a punta da bóla real.

- Úseo para facer o desbaste ou o semiacabado cunha bóla grande, e despois faga o acabado co mesmo tipo e unha bóla máis pequena a 0.
- A función de verificar avalía o programa contra a peza aumentada coa sobremedida. A sobremedida non se indica como material restante. Unha bóla que entra na sobremedida é un corte non desexado na peza. A crista entre pasadas mídese para a bóla real sobre a superficie aumentada, así que a crista é a que deixa a bóla real.
- O límite da distancia lateral entre pasadas é o da bóla real. Unha distancia lateral entre pasadas demasiado grande para a bóla real a 0 tamén se rexeita cunha sobremedida.
- 0 dá o mesmo programa que antes, e o ficheiro do proxecto non escribe a clave.
- Un valor negativo rexéitase cando o aplica ou abre o ficheiro. Un valor tan grande que a bóla aumentada non ten un tamaño finito rexéitase ao xerar.
- As Notes indican a sobremedida.
- Os raios de seguridade e de retracción son raios ao centro da bóla, así que non cambian. En Rotary Parallel son raios á punta: os movementos en avance rápido e as unións quedan entón máis afastados na medida da sobremedida.
- En Rotary Parallel, unha banda radial declarada limita o corte: coa sobremedida aplicada, as pasadas permanecen entre os Top R e Bottom R declarados. Se unha pasada non pode permanecer na banda, a operación rexéitase e a mensaxe nomea o movemento. En Rotary Guided a banda está en raios ao centro da bóla, así que a sobremedida non a cambia.
- A seguinte operación avalíase contra a peza en bruto declarada, non contra o material en bruto que deixou a pasada con sobremedida. Isto é seguro, pero a seguinte operación pode informar dunha unión ou dun portaferramentas dentro de material en bruto que xa foi retirado.

<a id="stepdown-on-rotary-flow"></a>

### Profundidade de pasada en Rotary Flow

**Stepdown (radial)** na lapela Passes (mm, baleiro por defecto) fai o desbaste da banda por niveis co mesmo patrón de fluxo co que se fai o seu acabado. Cada nivel é o patrón de acabado, mantido fóra dun cilindro arredor do eixe de rotación:

- O cilindro do primeiro nivel está unha profundidade de pasada cara a dentro do raio exterior da peza en bruto do amarre. Cada nivel posterior queda unha profundidade de pasada máis cara a dentro. O último nivel é o propio patrón de acabado, co **Stock to leave** propio da operación (ou sobre a peza cando ese valor é 0).
- Onde a peza queda dentro do cilindro dun nivel, ese nivel percorre o cilindro. Onde a peza sobresae del, o nivel percorre a peza. Así, en ningunha posición un nivel corta máis dunha profundidade de pasada por debaixo do nivel superior, medida radialmente. Isto cúmprese tanto nunha rañura demasiado estreita para os niveis superiores como no diámetro aberto.
- Cada nivel compróbase contra a peza aumentada co material en exceso, a mesma lei que en Stock to leave. A función de verificar retira o material en bruto movemento a movemento, así que o mango e o portaferramentas de cada nivel compróbanse contra o material en bruto que deixaron os niveis anteriores.
- **Os percorridos no baleiro omítense.** Un movemento no que toda a ferramenta permanece fóra da peza en bruto non se percorre en avance. Un movemento que un nivel superior xa cortou tampouco se volve percorrer en avance. Co estilo de unión **Lift**, a pasada córtase en tramos que si cortan. Entre dous tramos, a ferramenta retráese ata o cilindro de unión, xira a un ángulo fixo e fai a penetración, como entre dúas pasadas. Un nivel que non corta nada elimínase.
  - A peza en bruto lese arredor do eixe, posición a posición: unha barra escalonada, ou unha barra na que un desbaste anterior deixou unha ranura ou unha cara plana, lese tal como é, non como o cilindro que a rodea. Cada faceta da malla da peza en bruto conta na súa esquina máis exterior, porque a malla dunha barra redonda é un polígono de cordas e a barra real está nas esquinas. Así, as caras planas dunha peza en bruto rectangular ou hexagonal contan nas súas esquinas en todo o seu propio ancho.
  - A proba le a ferramenta enteira ao longo do movemento: a punta esférica, os labios, o mango e o portaferramentas (tal como os indica a biblioteca de ferramentas; nada por riba do portaferramentas). Cun ángulo de adianto ou cunha inclinación lateral, a ferramenta inclínase respecto da dirección radial, e un movemento sobre un chanzo baixo aínda pode meter os labios ou o mango nun chanzo alto que estea ao lado. Un movemento así córtase.
  - Sen ángulo de adianto e sen inclinación lateral, un movemento é o mesmo que o do nivel superior cando os centros das súas dúas esferas quedan fóra do cilindro dese nivel. Cun ángulo de adianto ou cunha inclinación lateral, a postura depende do percorrido, polo que un movemento só conta como o do nivel superior cando un nivel superior fixo exactamente o mesmo movemento: as mesmas puntas e as mesmas posturas da ferramenta.
  - A malla da peza en bruto debe estar pechada. Se non o está, a profundidade de pasada le o cilindro que a rodea, e as Notes indícano.
  - O que retiraron as operacións de fresado anteriores do mesmo amarre tamén é baleiro: un desbaste indexado (3+2), un desbaste rotativo ou un de 3 eixes, cunha fresa cilíndrica sólida, unha fresa tórica ou unha fresa esférica. As Notes indican cantas operacións se leron. Só conta o que esas ferramentas cortan con seguridade, unhas centésimas de milímetro cara a dentro das súas traxectorias. En caso de dúbida, o movemento córtase.
  - Unha ferramenta lese polos seus números (diámetro, raio da esquina, lonxitude de corte), non por unha forma debuxada da fresa.
  - Non se len os ciclos de furado, a torneadura, as fresas con pastillas intercambiables, as operacións suprimidas, os membros dun cartafol de patrón nin as traxectorias con compensación no control numérico. Tampouco se le unha operación que aínda non estea xerada. Unha profundidade de pasada nun cartafol de patrón non le ningunha operación anterior.
  - Non se le nada cando o programa permite que o control numérico suavice ou mesture a traxectoria: **Smoothing** activado nas opcións de posprocesamento do amarre activo ou do propio amarre da profundidade de pasada (sexa cal sexa o tipo da operación anterior); Fanuc con AI contour control; LinuxCNC co control de traxectoria G64 P (o seu valor predeterminado); Tormach PathPilot, Mach3, Mach4 e TinyG, cuxas cabeceiras escriben sempre G64; un ficheiro de script de posprocesador, ou un posprocesador que non se nomea aquí, ou unha copia editada dun posprocesador incluído. Use LinuxCNC co control de traxectoria G61, ou un posprocesador que non escriba ningunha palabra de mestura, para que a profundidade de pasada lea os cortes anteriores.
  - Un posprocesador ou unhas opcións de posprocesamento que se escollen só no momento de posprocesar (o `cam.post` dun script, ou `--cps` e `--post-option` na liña de comandos) compróbanse nese momento. Se mesturan a traxectoria e a profundidade de pasada leu cortes anteriores, o posprocesamento rexéitase e nómease a profundidade de pasada. Seleccione ese posprocesador e esas opcións para o amarre e xere de novo a profundidade de pasada: entón corta ese baleiro.
  - Non se le nada do cortado antes dun palpador que fixa un cero peza: o palpador move o sistema de referencia. Un palpador suprimido non se posprocesa e non move nada.
  - Os correctores de lonxitude e de desgaste da ferramenta, e o suavizado que o control numérico aplica polos seus propios axustes, considéranse axustados polo operario, como en calquera outra operación. Nun control que suaviza de forma predeterminada (por exemplo, un Haas con G187 activado de forma predeterminada, ou un Fanuc cuxo AI contour control se activa mediante un parámetro), desactive iso, ou non use unha profundidade de pasada despois de operacións anteriores.
  - Non se salta o baleiro que estea a máis profundidade da que poden alcanzar os labios da fresa esférica.
  - Cando unha operación anterior cambia, se move no programa ou se suprime, ou cando cambian o posprocesador, as súas opcións ou **Smoothing**, a profundidade de pasada queda desactualizada: xérea de novo.
  - Se as operacións anteriores non deixaron nada que cortar, a profundidade de pasada planifícase como se non cortasen nada, e as Notes indícano.
- Os cilindros de unión e de seguridade sóbense, onde cómpre, para que a punta esférica quede libre da peza en bruto. As Notes indican cando se soben.
- **Max passes** limita o número de niveis. Unha peza en bruto que necesita máis niveis rexéitase, nunca se corta en menos. Só se pode definir cunha profundidade de pasada: ao volver a profundidade de pasada a unha soa pasada, bórrase.
- As Notes indican a profundidade de pasada, os niveis e os seus cilindros, os movementos saltados en cada nivel e calquera nivel descartado.
- Se se deixa baleiro, obtense o mesmo programa que antes, e o ficheiro do proxecto non escribe as claves. Mediante MCP, defina `stepdown` e `max_passes` nos `params` de `add_operation` ou `edit_operation`.
- **Cun estilo de unión en espiral**, cada nivel é a espiral enteira, mantida fóra do cilindro do nivel, e a ferramenta non se levanta dentro dun nivel. O último nivel é a propia espiral de acabado. Entre dous niveis, a ferramenta sae ata o cilindro de seguridade, o eixe rotativo xira ata a seguinte posición angular e a ferramenta penetra co avance de penetración.
  - O baleiro só se salta antes do primeiro corte dun nivel e despois do seu último corte. Entre eles, a ferramenta permanece abaixo co avance de corte, tamén onde o nivel superior xa rematou esa zona. As Notes indican cantos movementos de cada nivel, e cantos milímetros, se fan con avance sen que quede material en bruto.
  - **Lift** salta ese baleiro, pero retrae e penetra en cada oco. Nunha barra redonda nun material en bruto redondo hai pouco ou nada que saltar, e a espiral é o programa máis curto. Nun óvalo ou nunha cara plana nun material en bruto redondo, os niveis profundos cortan só unha parte de cada volta, e a espiral percorre o resto con avance.
  - Todos os niveis xiran o eixe rotativo no mesmo sentido, polo que o ángulo do eixe segue a medrar dun nivel a outro.
  - Onde a espiral baixa radialmente por unha parede, como nunha rañura anular, cada nivel baixa máis fondo que o superior no mesmo lugar, e unha esfera a máis profundidade varre un ángulo máis amplo. Alí o lado da esfera pode atopar máis dunha profundidade de pasada de material en bruto, nunha franxa delgada ao longo da parede, e o seu núcleo un pouco máis. Nunha rañura de 3 mm cortada cunha fresa esférica de 2.5 mm cunha profundidade de pasada de 1 mm medimos ata 1.06 mm no núcleo e 2.56 mm no lado con **Spiral**, e 1.13 mm e 2.68 mm con **Spiral lap**. Cada nivel que baixa así dá un aviso: a operación mostra **Review**, a súa páxina e a lista Issues nomean o nivel, e o posprocesamento non se retén. O aviso só le a traxectoria da ferramenta, non o material en bruto ao lado da baixada, polo que é prudente: pode nomear un nivel cuxo lado se mantén dentro dunha profundidade de pasada. Use **Lift** onde esa carga importe: as súas pasadas non baixan así.
- Unha profundidade de pasada necesita a peza en bruto do amarre. Unha profundidade de pasada que non sexa maior que 0, un Max passes menor que 1 ou un Max passes sen profundidade de pasada rexéitanse ao aplicalos ou ao abrir o ficheiro.

**Limitacións da profundidade de pasada.**

- Os niveis cortan só a banda. O material en bruto ao lado dunha banda que non envolve a peza enteira queda á súa altura completa. O mango ou o portaferramentas nun nivel profundo pode tocar esa parede. Entón Verify informa dun choque do mango ou do portaferramentas e bloquea o posprocesamento. Use unha banda que cubra a peza en bruto, labios máis longos, ou faga antes o desbaste do resto.
- A profundidade de pasada limita a profundidade radial de cada nivel. Nunha parede inclinada a través da pasada, a fresa esférica tamén corta de lado, como en calquera pasada de acabado. A carga de corte non se comproba.
- Un ángulo de adianto ou unha inclinación lateral que a pasada de acabado non poida demostrar rexéitase en todos os niveis, indicando o seu nome.

**Estilo de unión.** **Lift**, o predeterminado, retrae cada pasada ata o cilindro de unión e desprázase lateralmente á seguinte. **Spiral** mantén a ferramenta no corte. Nunha banda completa, onde os dous bordos son bucles pechados que se xuntan dentro da distancia lateral entre pasadas, a banda é unha soa espiral continua: entra polo primeiro bordo, xira nun só sentido, avanza unha distancia lateral entre pasadas en cada revolución e sae polo segundo bordo. Non hai costura, nin movemento de unión, nin volta polo camiño longo, polo que non queda ningunha franxa sen cortar nunha costura. Nun par aberto, **Spiral** fai unha rampla a través da superficie da banda dunha distancia lateral entre pasadas en cada volta; onde a superficie non pode demostrar que ese cruzamento sexa seguro, faise no seu lugar o salto de **Lift**. **Spiral lap** mantén ese padrón de volta e rampla, tamén nunha banda completa. Cando a banda xira nun eixe C cuxo percorrido é limitado, os dous estilos de espiral rexéitanse, indicando o seu nome: non teñen ningún movemento de unión con retracción no que desenrolar o eixe C. Use alí **Lift**, ou unha máquina cuxo C xire sen límite.

**Tangential lead.** A lapela Lead in / Lead out ten o mesmo movemento de entrada e saída que Rotary Guided. Co movemento de entrada e saída activado, a ferramenta xa non penetra en liña recta no inicio de cada pasada, nin se ergue en liña recta no seu final, onde esas marcas quedarían na banda acabada. Entra por un semicírculo do raio indicado que se une á pasada movéndose ao longo dela, e sae polo semicírculo simétrico. O círculo está no plano da pasada e da dirección radial desde o eixe, e a ferramenta mantén a súa orientación ao percorrelo: o eixe xiratorio non xira durante un movemento de entrada ou de saída. Cun ángulo de inclinación cara adiante ou cara atrás, ou cun desprazamento lateral, o movemento de entrada ou de saída mantén tamén esa orientación. Úsase un movemento de entrada ou de saída en todos os puntos onde a ferramenta se ergue: na entrada á primeira pasada, entre pasadas co movemento de unión **Lift**, entre bandas e na saída da última pasada. Un movemento de unión **Spiral** que permanece no corte non leva ningún movemento de entrada nin de saída: a espiral recibe un só movemento de entrada para acceder a ela e un só movemento de saída para abandonala. Onde un movemento de unión **Spiral** recorre ao salto de **Lift**, ese salto leva o movemento de entrada e saída. Cada movemento de entrada ou de saída compróbase antes de escribirse, igual que os de Rotary Guided: debe quedar por debaixo do raio de retracción (ou do raio de seguridade), e ningunha parte da ferramenta - a bóla, as rañuras, o mango e o portaferramentas, cada un co seu propio diámetro e co seu propio extremo plano - pode tocar a peza en ningún punto da penetración ou da elevación, do semicírculo ou do xiro dunha ferramenta inclinada no baleiro. Os movementos de entrada e saída compróbanse contra o modelo, non contra a peza en bruto. Un movemento de entrada ou de saída que non supera a comprobación omítese: esa pasada conserva a súa penetración ou elevación, e as notas indican a pasada (pasada 3 da banda 1) e o motivo. A última nota conta os movementos de entrada e saída escritos. Un raio que non sexa maior que 0 rexéitase cunha mensaxe que o nomea. O movemento de entrada e saída aínda non se pode combinar cun **Stepdown** nin cun **Stock to leave** maior que 0: cada un deles rexéitase cunha mensaxe que o nomea ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), porque o movemento de entrada ou de saída dun nivel aínda non se comproba contra o material en bruto que deixa o nivel superior, e un movemento de entrada ou de saída cunha sobremedida aínda non está verificado de principio a fin en toda a operación. Desactive o movemento de entrada e saída para esas pasadas.

**Rexeitamentos habituais:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band"; "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (escolla as cadeas guía na orde das bandas ao longo da superficie); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it"; "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (cómpre unha ferramenta de punta esférica, unha fresa cilíndrica plana ou unha fresa tórica); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (unha fresa plana ou tórica nunha peza que xira arredor de Y, onde un xiro da ferramenta faría que `B` dese a volta ao pasar por 180 graos); "Rotary Flow: a stepdown needs the setup's stock ..."; "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (aumente o máximo de pasadas ou a profundidade de pasada); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes"; "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (a espiral non se pode manter porque a curva cruza o eixe de rotación).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Casos de exemplo**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Vista de pasadas que percorren a lonxitude dunha barra torneada, cada unha curvada como a aresta guía escollida que a dirixe.](../../../operation-paths.svg#RotaryGuided)

**Para:** o acabado dunha peza retorta ou acanalada nun eixe xiratorio continuo de 4 eixes, como o material en bruto dunha broca helicoidal, unha barra retorta ou un parafuso cuxo paso de rosca cambia, con pasadas que percorren a lonxitude da peza. Cada pasada segue a torsión das guías escollidas, de xeito que a ferramenta corta ao longo das canles, non a través delas. Escóllao cando as pasadas rectas de Rotary Parallel cruzan a torsión cun mal ángulo, ou cando a torsión cambia de sentido ao longo da peza.

**Seleccións:** unha ou máis cadeas de arestas na lapela Geometry: as guías. Unha guía é unha aresta que discorre ao longo da peza, nun só sentido ao longo do eixe, na dirección na que van as pasadas: unha aresta de canle, unha dobra ou unha costura ao longo da barra. Non escolla un bucle de extremo nin un bordo que rodee a peza. Rotary Flow toma eses como os lados da súa banda, pero unha guía non pode ser un deles: dá a volta en sentido contrario ao longo do eixe, e Rotary Guided rexéitaa cunha mensaxe que a nomea. A primeira liña do grupo Selection da lapela Geometry indícao, e o seu texto emerxente ofrece a regra completa.

As cadeas que comparten un extremo únense nunha soa guía, e a lapela Geometry noméaas **Guide 1**, **Guide 2**, e así sucesivamente: Ctrl+clic (Cmd+clic en macOS) engade o seguinte anaco dunha costura. Unha cara ou un punto rexéitanse. Unha costura tanxente dun modelo STEP (onde un arredondamento se une cunha parede) só se pode escoller cando o modelo ten a súa táboa de caras B-rep. Se a costura non se ilumina, importe o modelo de novo.

**As guías dirixen; non delimitan.** A diferenza de Rotary Flow, as guías non marcan os bordos da zona. As pasadas cobren a peza enteira, todo arredor e de extremo a extremo ao longo do eixe. Entre dúas guías, a torsión de cada pasada transita gradualmente dunha guía á seguinte. Para mecanizar só parte da lonxitude, indique unha **Axial window**.

- Todas as pasadas van nun só sentido ao longo do eixe e fan o corte en concordancia (ou en oposición) do mesmo xeito. Entre pasadas, a ferramenta érguese ata o raio de retracción (ou o raio de seguridade) e volve ao lado de inicio.
- Onde a torsión cambia de sentido, as pasadas séguena e o eixe A invértese alí; as notas indican en que posición.
- Unha guía que dá a volta en sentido contrario ao longo do eixe (un bucle de extremo, por exemplo) rexéitase cunha mensaxe que a nomea: unha pasada non pode seguila de extremo a extremo. Tamén se rexeita unha guía máis curta que un diámetro da bóla ao longo do eixe (o bordo dun extremo en escuadra non abrangue nada ao longo del). Os dous rexeitamentos indican que escoller no seu lugar.

**Rotation axis.** Como en Rotary Flow: o eixe indicado na propia operación; se non, o eixe xiratorio da máquina a través do cero peza; se non, o eixe axustado ao modelo. Un **Lateral shift** precisa un eixe indicado.

**Keep the cut off the tool's tip.** A mesma fila que en [Rotary Flow](#rotary-flow), con **Tilt the tool** desactivado: este tipo aínda non ten inclinación da ferramenta, e unha inclinación cara adiante ou lateral indicada por un proxecto rexéitase ao xerar (a opción mostra entón Tilt, coas súas filas abertas para que se poidan poñer a 0). **Shift the tool** abre **Lateral shift**.

**Do not touch.** Na lapela Geometry, en **Boundary**, escolla **Pick protected**, escolla as caras ou cadeas de arestas das que a ferramenta debe manterse afastada (unha cara acabada, unha superficie de referencia, o extremo suxeito), escolla **Done**, axuste **Clearance** e prema **Apply**. Unha pasada que achegaría a bóla, as rañuras ou o mango a un elemento protexido máis do que permite a distancia de seguridade detense antes del, érguese ata o raio de retracción e volve comezar despois del. As notas nomean cada elemento protexido e cantos tramos se detiveron nel. Tamén se comproba o movemento de unión por riba do elemento: se o raio de retracción é tan baixo que a elevación, o desprazamento transversal ou a penetración se achegan máis que a distancia de seguridade, a operación rexéitase con "raise the retract" (suba a retracción); suba **Retract** (e **Clearance**) ou reduza a distancia de seguridade. Despois, cada movemento compróbase contra os elementos protexidos coa ferramenta enteira, portaferramentas incluído; un movemento que aínda quede demasiado preto rexéitase cunha mensaxe que o nomea e non se pode posprocesar. O eixe de rotación e as guías seguen lendo o modelo enteiro. Cun **Stock to leave**, a ferramenta mantense afastada dun elemento protexido a distancia de seguridade máis o material en exceso, como nos outros tipos. Rotary Parallel funciona do mesmo xeito.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Raio de seguridade | 25 por riba da parte superior da peza en bruto, lido como raio ao centro da bóla arredor do eixe; móstrase como un [cilindro](#height-cylinders-of-the-rotary-kinds) |
| Alturas | Raio de retracción | desactivado: as unións fanse no raio de seguridade |
| Pasadas | Eixe de rotación | segue a máquina |
| Pasadas | Manter o corte fóra da punta da ferramenta | Off; Shift the tool abre **Lateral shift** (0). Tilt the tool non se pode escoller: este tipo aínda non ten inclinación da ferramenta |
| Pasadas | Material a deixar | 0: a bóla vai apoiada na peza (como en [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds)) |
| Pasadas | Profundidade de pasada (radial) | Unha pasada: toda a profundidade nun só nivel (véxase [Profundidade de pasada en Rotary Guided](#stepdown-on-rotary-guided)) |
| Pasadas | Máximo de pasadas | Sen límite; móstrase cando se define unha profundidade de pasada |
| Pasadas | Distancia lateral entre pasadas | Auto: segundo a lei da crista; un valor indicado é a maior distancia entre os centros da bóla de pasadas veciñas, en todas as posicións (as pasadas están espazadas de forma desigual) |
| Pasadas | Altura de crista | 0.05: a altura de crista admisible entre pasadas |
| Pasadas | Axial window | off: a peza enteira ao longo do eixe; desde e ata en mm ao longo do eixe desde a orixe do cero peza |
| Lead in / Lead out | Entrada e saída tanxenciais | desactivado: a penetración radial en cada pasada e a elevación radial ao saír dela; activado, un raio en mm (2 ao activalo) |
| Avances | Avance / avance de penetración / fresado en concordancia | 1200 / 300 / activado |

**A ferramenta.** Unha ferramenta de punta esférica, unha fresa cilíndrica de punta plana ou unha fresa tórica. A fresa de punta plana e a fresa tórica seguen as pasadas da bóla, con cada punto desprazado cara a fóra ao longo da súa radial ata que a fresa real (a súa cara plana, o seu bordo ou a súa esquina) apoia na peza. Cada movemento entre dous deses puntos compróbase coa fresa real e córtase en anacos máis curtos onde sexa necesario. Onde unha pasada atravesa unha zona plana co eixe xiratorio parado, os anacos que están nunha mesma liña volven unirse, de modo que a pasada segue sendo un só movemento longo. Unha fresa tórica cuxa lonxitude de corte é menor que o seu raio da esquina rexéitase cunha mensaxe que a nomea: a comprobación non pode ler a esquina dunha ferramenta así nunha pasada que xira.

> Un programa cunha fresa cilíndrica plana ou unha fresa tórica **aínda non se pode posprocesar**. A comprobación detecta un corte indebido da ferramenta real na peza, pero non mide o material que a ferramenta deixa, polo que se rexeita o posprocesamento. Use unha ferramenta de punta esférica para unha peza que queira cortar.

Cunha fresa cilíndrica de fondo plano ou cunha ferramenta tórica, a operación rexeita o seguinte, e a mensaxe nomea o elemento rexeitado:

- un desprazamento lateral;
- unha demasía a deixar;
- unha profundidade de pasada ou un máximo de pasadas;
- a entrada e saída tanxencial;
- elementos **Do not touch**;
- material en bruto que continúa máis alá dun extremo do modelo, a non ser que a xanela axial remate, como mínimo, o diámetro da ferramenta máis a tolerancia antes dese extremo;
- un ángulo de inclinación de ataque ou lateral (rexéitase para calquera ferramenta neste tipo de operación).

A ferramenta sitúase sobre a radial que parte do eixe. A inclinación de ataque e a inclinación lateral aínda non están dispoñibles neste tipo de operación; un proxecto que as indique rexéitase cunha mensaxe que as nomea, e a pestana de pasadas mostra entón os dous ángulos para que poida poñelos a 0.

**Tangential lead.** Coa entrada e saída activadas, a ferramenta xa non penetra directamente cara abaixo no comezo de cada pasada, nin se levanta directamente no seu final, onde esas marcas quedarían na superficie acabada. Entra ao longo dunha semicircunferencia do raio indicado que se une á pasada movéndose na dirección desta, e sae ao longo da semicircunferencia simétrica. A circunferencia está no plano formado pola pasada e a radial que parte do eixe, de modo que se separa da peza cara arriba como o fai a penetración, e a ferramenta mantén a súa orientación durante todo o percorrido: o eixe xiratorio non xira durante unha entrada ou saída. Úsase un movemento de entrada ou de saída sempre que a ferramenta se levanta: ao entrar na primeira pasada, entre pasadas, onde un oco en baleiro divide unha pasada, e ao saír da última pasada. Cada entrada ou saída compróbase antes de escribila: debe quedar por debaixo do raio de retracción (ou do raio de seguridade), e ningunha parte da ferramenta - a bóla, a rañura helicoidal, o mango e o portaferramentas, cada un co seu propio diámetro e co seu propio extremo plano, agrandados por todos os lados co material en exceso que haxa (tamén o seu extremo plano) - pode tocar a peza en ningún punto ao longo da penetración ou do levantamento, da semicircunferencia ou do xiro dunha ferramenta inclinada en baleiro. As entradas e saídas compróbanse contra o modelo, non contra a peza en bruto: unha entrada nun oco que aínda é material en bruto atravésao co avance, como faría a penetración. Unha entrada ou saída que non supera a comprobación omítese: esa pasada conserva a súa penetración ou o seu levantamento, e as notas indican a pasada e o motivo. A última nota conta as entradas e saídas escritas. Un raio que non sexa maior que 0 rexéitase cunha mensaxe que o nomea.

<a id="stepdown-on-rotary-guided"></a>

### Profundidade de pasada en Rotary Guided

**Stepdown (radial)** na pestana de pasadas (mm, baleiro por defecto) fai o desbaste da peza en niveis coas mesmas pasadas guiadas que lle dan o acabado. Os niveis seguen a lei de [Profundidade de pasada en Rotary Flow](#stepdown-on-rotary-flow):

- O primeiro nivel mantén as pasadas fóra dun cilindro situado unha profundidade de pasada cara a dentro do raio exterior da peza en bruto do amarre; cada nivel posterior mantenas unha profundidade de pasada máis cara a dentro. O último nivel é a propia pasada de acabado, co **Stock to leave** da propia operación (ou sobre a peza cando este é 0). Así, ningún nivel fai un corte de máis dunha profundidade de pasada por debaixo do nivel anterior, medido radialmente.
- **Os treitos en baleiro sáltanse.** Un treito dunha pasada que queda fóra da peza en bruto, ou que o nivel anterior xa cortou, non se percorre co avance. Cada pasada córtase nos tramos que fan corte no material en bruto. Entre dous tramos, a ferramenta retráese ao longo da radial ata o cilindro de unión, faise o xiro a un ángulo fixo e penétrase ao longo da seguinte radial, como entre dúas pasadas. Un nivel que non corta nada elimínase, e as notas indícano. Esta versión considera como peza en bruto o cilindro que rodea a peza en bruto do amarre, non o material en bruto que eliminaron as operacións anteriores.
- Cada nivel compróbase contra a peza agrandada co material en exceso, e o programa enteiro compróbase de novo coa bóla real contra a peza. Ao verificar, o material en bruto elimínase movemento a movemento, de modo que o mango e o portaferramentas de cada nivel se comproban contra o material en bruto que deixaron os niveis anteriores.
- **Do not touch** funciona en cada nivel igual que na pasada de acabado: cada nivel detense antes dun elemento protexido e continúa despois del, e cada movemento de unión e cada enlace entre niveis compróbase contra os elementos protexidos. Un nivel no que os elementos protexidos non deixan nada que cortar elimínase, e as notas indícano.
- Os cilindros de unión e de seguridade sóbense, onde cómpre, para que a punta esférica quede libre da peza en bruto. As Notes indican cando se soben.
- **Max passes** limita o número de niveis. Unha peza en bruto que necesita máis niveis rexéitase, nunca se corta en menos. Só se pode definir cunha profundidade de pasada: ao volver a profundidade de pasada a unha soa pasada, bórrase.
- As notas indican a profundidade de pasada, os niveis e os seus cilindros, e os niveis eliminados, se os hai.
- Se se deixa baleiro, obtense o mesmo programa que antes, e o ficheiro do proxecto non escribe as claves. Mediante MCP, defina `stepdown` e `max_passes` nos `params` de `add_operation` ou `edit_operation`.
- Unha profundidade de pasada necesita a peza en bruto do amarre e unha bóla que corte no centro: en cada tramo éntrase cunha penetración ao longo do raio, no material en bruto que deixou o nivel anterior. Un **Lateral shift** funciona cunha profundidade de pasada; a inclinación de ataque e a lateral seguen rexeitándose neste tipo de operación, con ela ou sen ela.
- Unha profundidade de pasada co **Tangential lead** activado rexéitase cunha mensaxe que o nomea. Unha entrada ou saída compróbase contra a peza, non contra o material en bruto que deixaron os niveis anteriores, e o seu arco pasa máis alá do comezo do tramo: máis alá do extremo da peza, iso é material en bruto no que ningún nivel fixo aínda un corte. Desactive a entrada e saída nos niveis de desbaste; a pasada de acabado sen profundidade de pasada pode conservala. Unha profundidade de pasada que non sexa maior que 0, un Max passes menor que 1 ou un Max passes sen profundidade de pasada rexéitase cando a aplica ou abre o ficheiro.

**Rexeitamentos habituais:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..."; "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..."; "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..."; "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..."; "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim"; "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations"; "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball"; "Rotary Guided: a lateral shift needs a stated rotation axis ..."; "Rotary Guided: a stepdown needs the setup's stock ..."; "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..."; "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty"; "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown"; "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes". Nunha máquina cun percorrido limitado do eixe xiratorio, unha pasada que xire máis alá dese percorrido rexéitase, e o posprocesado bloquéase cunha mensaxe que o nomea.

## Multi-Axis Rough (desbaste multieixe)

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Vista dos niveis de desbaste con eixes de ferramenta que se inclinan preto das paredes.](../../../operation-paths.svg#MultiAxisRough)

**Para:** o desbaste nivel a nivel de 3D Pocket, movemento por movemento, co fuso orientado onde unha parede ou unha esquina o necesita e vertical onde un fondo plano non o require. Escóllaa en lugar de 3D Pocket cando o mango ou o portaferramentas chegarían a tocar unha parede profunda cunha orientación vertical.

**Seleccións:** ningunha; fai o desbaste arredor de todo o modelo. Igual que un [3D Pocket](@/guide/operations/operations-3d.md#3d-pocket) de modelo completo, baleira ata o contorno da peza en bruto, incluído o material en bruto afastado da silueta, e esténdese a través das bocas abertas das entalladuras sen deixar unha crista do raio da ferramenta. As outras pezas seguen protexidas polas mesmas comprobacións.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Profundidade de pasada | 5 |
| Pasadas | Distancia lateral entre pasadas / Material en exceso | 3 / 0 |
| Pasadas | Estratexia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Pasadas | Inclinación cara adiante / inclinación lateral / inclinación máxima | 0 / 0 / 90 |
| Pasadas | Evitar colisións do mango | desactivado |
| Pasadas | Tolerancia | 0.05 (a marxe para verificar) |
| Lead in / Lead out | Entrada | Penetración |

Os seus rexeitamentos son os de 3D Pocket, máis as comprobacións de orientación anteriores.

<a id="multi-axis-deburr"></a>

## Multi-Axis Deburr (desbarbado multieixe)

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Sección dunha ferramenta de chafrán inclinada sobre o matado dunha aresta, cun flanco no plano do chafrán.](../../../operation-paths.svg#MultiAxisDeburr)

**Para:** o matado de arestas de [Rebarbar](@/guide/operations/operations-3d.md#deburr) co eixe da ferramenta inclinado sobre cada matado. Un flanco do cono apóiase no plano do chafrán, de modo que as arestas ás que un cono vertical non pode chegar reciben o mesmo matado.

**Seleccións:** ningunha; igual que Rebarbar, atopa as arestas expostas do modelo, cos mesmos filtros de arestas e o mesmo tamaño de matado. A peza en bruto debe ser o propio modelo de orixe. O amarre pode conter outras pezas. Cada movemento compróbase contra elas coa súa propia inclinación, e tamén mentres cambia a inclinación. A ferramenta non esquiva outra peza: unha traxectoria que entra nunha xérase igualmente, pero ao verificar márcase e o posprocesador rexéitaa. A mesma comprobación execútase de novo no posprocesado, de modo que tamén se detecta unha peza que engada ou mova máis tarde.

Un lazo pechado de arestas que xira cara ao lado da ferramenta, como a boca dunha xanela ou o bordo dun caixeado, córtase en todo o seu contorno dunha soa vez. En cada esquina, a ferramenta xira onde se atopan as liñas da punta das dúas arestas (o inglete), non no vértice, de xeito que a esquina e os dous extremos de cada aresta recta reciben o matado.

**Ferramenta:** unha fresa para facer chafráns. Outro tipo de ferramenta rexéitase ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ...") (o rebarbado multieixe apoia un flanco do cono sobre o matado e precisa unha fresa para facer chafráns).

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Anchura do matado | 0.5 |
| Xeometría | Ángulo mínimo de aresta | 40 |
| Xeometría | Arestas inalcanzables | Omitir con nota (ou rexeitar) |
| Pasadas | Modo de eixes | Inclinación en 5 eixes (ou eixe rotativo en 4 eixes, A arredor de X) |
| Pasadas | Adianto / atraso / inclinación máxima | 0 / 0 / 30 |
| Pasadas | Protección do mango e do portaferramentas | Sempre activada |

O límite de inclinación, o adianto e o atraso están limitados cada un de 0 a 85 graos, e permítese 0. Un valor fóra do intervalo rexéitase indicando o nome do campo, o intervalo e o valor, por exemplo "max_tilt_deg must be from 0 to 85 degrees (got 86)" (o campo debe estar entre os dous límites en graos). Un desvío, é dicir, a diferenza entre o adianto e o atraso, superior ao límite de inclinación rexéitase indicando os tres valores. MCP `list_operation_types` indica o intervalo dos tres campos.

**Alcance.** Aquí a inclinación máxima mídese desde a pose natural da aresta, e o adianto menos o atraso debe quedar dentro dela. Unha aresta sen ningunha pose libre dentro da inclinación máxima está fóra de alcance: **Skip with note** déixaa e mata as demais, e **Refuse** detén a operación. O cono, o mango e o portaferramentas compróbanse contra a peza en cada pose. Cando hai arestas expostas pero ningunha pose chega a ningunha delas, a operación rexéitase con "no pose reaches the picked edges" (ningunha pose chega ás arestas seleccionadas) (ou ás arestas expostas dentro da xanela programada). A mensaxe indica a inclinación máxima, o número de segmentos que quedan fóra dela e o número dos bloqueados polo mango, o portaferramentas ou o cono, cada un co seu primeiro lugar. Aumente **Max tilt**, use Axis5, use unha ferramenta que sobresaia máis do seu portaferramentas, ou mate esas arestas noutro amarre.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
