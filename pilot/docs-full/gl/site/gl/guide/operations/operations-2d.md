+++
title = "Operacións de fresado 2D"
description = "Unha sección por cada tipo de fresado 2D e de furado: para que serve, os seus axustes principais e valores predeterminados, que selecciona e os rexeitamentos que é máis probable que atope."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia dos tipos dos grupos **Milling 2D** e **Drilling** da cinta de [operacións](@/guide/operations/_index.md) (consulte [Palpado](@/guide/operations/operations-probing.md) para Probe). Para as propias lapelas e o que selecciona un clic, consulte esa páxina; para o que significa un rexeitamento en xeral, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas) e os avances en mm/min (in/min). Os valores predeterminados seguintes son os que ten ao comezo unha operación acabada de crear: avance 1200, avance de penetración 300, fresado en concordancia activado, altura de seguridade 25 por riba da parte superior da peza en bruto, parte superior na parte superior do modelo, fondo no fondo do modelo, profundidade de pasada 5, distancia lateral entre pasadas 3 e, cando o tipo o ten, un plano de retracción 10 por riba da parte superior da peza en bruto. Unha operación á que se lle cambia o tipo conserva os números que xa tiña. Pocket, 2D Adaptive e 2D Offset axustan a súa hélice de entrada a 0.4 x o raio da ferramenta cando se crean cunha ferramenta.

Cada tipo comproba a súa ferramenta. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular e Bore cortan cunha fresa cilíndrica plana ou tórica; un Slot con **Floor radius** (unha rañura de fondo redondo) corta cunha fresa de punta esférica; Trace e Engrave admiten calquera fresa ou unha ferramenta cónica; V-Carve só admite unha fresa para chafráns (fresa en V); Slot Undercut só admite unha fresa para rañuras en T, para chaveteiros, de cola de milano ou de tipo lollipop. Unha ferramenta incorrecta rexéitase cunha mensaxe que a nomea ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e nun documento sen ningunha ferramenta axeitada indícase que se engada unha á biblioteca de ferramentas.

Use Ctrl+clic para crear unha selección de elementos a partir de varias arestas. CamCraft acepta a primeira aresta aínda que esa aresta soa non poida definir unha rexión; **Generate** comproba a selección completa. Unha fila Boundary activada acepta caras e arestas independentemente do modo de selección da barra de ferramentas. O seu límite aberto pode conter cadeas separadas que conservan a área entre elas. As cadeas que se cruzan, se tocan ou son ambiguas rexéitanse; o Contorneado segue percorrendo unha soa cadea de límite aberta. Os límites Include e Exclude deben permanecer pechados. Un límite Include ou Exclude tamén pode ser unha cadea pechada ou unha capa enteira dun bosquexo DXF colocado. Unha cadea aberta nese caso rexéitase cunha mensaxe que a nomea ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead").

Un límite limita a traxectoria ou é rexeitado. Nunha operación de desbaste como 2D Pocket, un Include que queda completamente dentro da área xa mecanizada "adds no area, so it limits nothing" (non engade área, así que non limita nada) e rexéitase ao xerar cunha mensaxe que o nomea: para manter o corte dentro dese bucle, defínao como **Boundary**. Un límite que se ve de canto ao longo do eixe da ferramenta da operación non delimita ningunha área alí, e rexéitase ao definilo. Unha traxectoria gardada antes desta regra aparece como **Stale** unha vez e xérase de novo.

En **Geometry > Boundary > Tool**, **Inside boundary offset** move a aresta ou o bucle de cara seleccionado antes da contención da ferramenta: un valor positivo agranda a área cara a fóra e un valor negativo redúcea. **Outside boundary offset** move só o límite do lado da peza en bruto dun límite aberto; a aresta seleccionada queda no seu sitio. Por exemplo, un Outside boundary offset de -2 mm mete 2 mm cara a dentro as pasadas no baleiro sen mover a aresta do lado da peza. Unha área pechada non ten lado exterior, así que ese axuste non ten efecto nela. Os límites que se cruzan ou son ambiguos seguen rexeitándose; corrixa as seleccións en lugar de engadir un desprazamento.

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

<a id="dxf-profiles"></a>

## Perfís DXF

Un perfil DXF pertence á peza en bruto dun amarre; non é un modelo sólido. Consulte [Colocar un perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Unha operación 2D pode indicar o perfil como a súa orixe. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive e 2D Offset xéranse a partir das cadeas ou capas seleccionadas.** Os demais tipos 2D, incluído Face, rexéitano cunha mensaxe que os nomea e non deixan ningunha traxectoria. 2D Contour, 2D Chamfer, Trace e Engrave tamén se xeran a partir dun perfil completo. Chamfer require cadeas debuxadas pechadas: un debuxo aberto non indica de que lado está o material. Para achaflanar unha aresta aberta da peza, seleccione esa aresta no modelo; unha aresta aberta do modelo toma o seu lado da parede que ten debaixo. Contour, Trace e Engrave tamén admiten cadeas abertas coas súas propias restricións. Un perfil completo rexéitase como orixe de 2D Pocket, Adaptive e Offset. Seleccione no seu lugar as cadeas pechadas desexadas ou unha capa. Slot e Trochoidal slot requiren un contorno de rañura ou unha liña central seleccionados, non o perfil completo. Unha operación corta unha cadea: faga unha operación por cada rañura dunha capa. Unha liña central pode ser recta ou curva (liñas e arcos tanxentes, véxase Slot máis abaixo). Unha cadea pechada lese sempre como un contorno de rañura, nunca como unha liña central. Wire Contour, fóra do grupo de fresado, admite unha cadea pechada seleccionada, suxeita ás súas comprobacións de fío e de peza en bruto. Un perfil non ten parte superior nin fondo de modelo: use referencias de altura da peza en bruto ou fixas. As operacións 3+2 inclinadas sobre perfís rexéitanse.

En [2D Chamfer](#2d-chamfer), unha cadea debuxada non dá permiso para biselar unha peza que se conserva. A comprobación de solapamento de toda a selección usa as rexións mostreadas, coa marxe de curva e de grella que se describe máis abaixo. Non é unha proba de intersección exacta das curvas orixinais. As cadeas idénticas e as cadeas aniñadas que comparten un límite tamén se rexeitan. Estas comprobacións aplícanse antes da xeración con calquera desprazamento da punta e lado do material, incluído Auto. As rexións mostreadas separadas, estritamente aniñadas, que se tocan nunha aresta ou que se tocan nun punto seguen sendo admisibles, suxeitas ás comprobacións de lado, ferramenta e folga do desprazamento que se indican máis abaixo. As curvas analiticamente aniñadas que están máis preto ca o seu erro de mostraxe poden ter límites mostreados que se cruzan e ser rexeitadas. Pequenos efectos de aliasing da grella tamén poden converter un contacto real nun rexeitamento por límites coincidentes; isto non garante que todo contacto verdadeiro ou toda curva aniñada se xere.

## Material no fondo

En **Heights** de **Face**, **2D Contour** ou **2D Pocket**, defina **Material no fondo** para axustar o último nivel de corte. Un valor positivo deixa material por riba de **Bottom Z** ou **Cut Z**. Un valor negativo corta por debaixo desa altura onde as comprobacións da peza, da peza en bruto e do útil de suxeición o permiten. Cero mantén os niveis de corte habituais. **Stock to leave** segue a definir a sobremedida radial na parede. CamCraft rexeita un último nivel que estea no **Top Z** da operación ou por riba del. Para unha sobremedida distinta de cero en **Face**, active **Stage down to Cut Z** e defina **Top Z** e **Stepdown**. **Top Z** dálle a CamCraft un límite explícito para o último corte. Para un **Face** dun só plano sen **Top Z**, deixe **Material no fondo** en cero.

Os proxectos antigos e as receitas de corte sen **Material no fondo** gardado cárganse con cero. Unha biblioteca que contén algunha sobremedida distinta de cero usa a versión 2 das receitas de corte. Un CamCraft anterior rexeita a biblioteca enteira mentres algunha receita dela teña unha sobremedida distinta de cero. Unha biblioteca con só sobremedidas cero usa a versión 1.

## Face (planeado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vista superior de pasadas paralelas de planeado sobre a parte superior da peza en bruto.](../../../operation-paths.svg#Face)

**Para que serve:** eliminar o material en bruto que queda por riba da peza, normalmente a primeira operación. Un Face novo corta desde a parte superior da peza en bruto ata a parte superior da peza, por niveis. O inicio e a saída son **Automatic**. No grupo **Geometry** aberto, **Pick start** ou **Pick exit** e un clic na peza ou na peza en bruto escriben o punto; o xerador axústao a un canto da cara. **Type X Y** parte do canto automático. Escóllao en lugar dun caixeado cando a área que hai que baleirar é toda a parte superior da peza en bruto, non unha rexión dentro da peza.

**Seleccións:** non fai falta ningunha. Por defecto, fai o planeado de todo o contorno da peza en bruto; as seleccións limítano a unha área máis pequena.

Cando selecciona unha cara, a lenda de alturas da ventá gráfica mostra unha fila **Picked face** baixo **Cut**: a altura da cara e o material en bruto que hai por riba dela. A fila non cambia ningunha altura. Se a selección non dá ningún plano, a fila indica por que e que seleccionar no seu lugar. Por exemplo, un "open body" (corpo aberto) ten un buraco na súa malla: repare a malla, ou seleccione unha cara dun corpo pechado. Nunha vista estreita, a fila usa dúas liñas, ou mostra só a altura ou a causa.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z de corte | parte superior do modelo + 0 (parte superior da peza en bruto + 0 cando non hai ningunha peza cargada) |
| Alturas | Baixar por niveis ata o Z de corte (Z superior, profundidade de pasada) | activado: Z superior baleiro (desde a parte superior da peza en bruto), profundidade de pasada 0.5 mm |
| Alturas | Material no fondo | 0 |
| Pasadas | Distancia lateral entre pasadas (separación en Y) | 3 |
| Pasadas | Furados | Pasar por riba (ou Corte a través do baleiro, pasar por riba das illas; Corte seguido sen levantar) |
| Pasadas | A pasada comeza en | Auto, non se usa: as filas van de bordo a bordo, así que non hai orde de dentro nin de fóra |

En **Passes**, active **Arc turns at row ends** para redondear os xiros entre as filas de planeado. Con **Arc radius = half the row spacing**, o xiro é un semicírculo onde cabe. Para definir un **Arc radius** menor, desmarque esa caixa. Onde hai sitio, CamCraft une dous cuartos de arco cun movemento recto fóra da área de planeado.

**Do not touch** está en **Geometry > Boundary > Boundaries**. Escolla **Pick protected**, seleccione caras do modelo ou cadeas de arestas, despois escolla **Done** e prema **Apply**. **Clearance** engade espazo arredor do conxunto completo da ferramenta (labios, mango e portaferramentas). As filas de planeado detéñense antes dos elementos protexidos cando todos os niveis conservan espazo seguro; o material desa zona queda sen planear. Cando un elemento protexido bloquea un ou máis niveis inferiores de planeado de xeito que a cara se detería por riba de **Cut Z**, CamCraft rexeita a operación cunha mensaxe que a nomea (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) en lugar de quedar antes de tempo só cunha nota. Cando ningún nivel ten espazo seguro para planear, CamCraft rexeita a operación con `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Os elementos protexidos permanecen resaltados mentres a operación está seleccionada.

**A distancia lateral máxima entre pasadas.** Un planeado rexeita unha distancia lateral entre pasadas maior que o ancho que a súa ferramenta limpa nunha fila: quedaría un nervio entre dúas filas. Unha fresa cilíndrica con mango limpa o seu diámetro. Unha fresa tórica limpa a súa parte plana, é dicir, o diámetro menos dous raios da esquina: unha fresa tórica de 10 mm cun raio da esquina de 1 mm admite como máximo 8 mm. Unha fresa de planear de plaquiñas limpa o seu diámetro de corte na punta (DC) menos dous raios de punta, non o diámetro máis ancho na parte superior do seu corte: unha fresa de 45 graos con DC 50 e unha punta de 0.8 mm admite como máximo 48.4 mm. Un planeado novo comeza en 3 mm para cada ferramenta, polo que ten que definir unha distancia lateral menor para unha fresa cilíndrica con mango de 2 mm. Un planeado que só precisa unha fila non le ningunha distancia lateral entre pasadas.

**O que a parte plana non alcanza.** Unha fresa tórica ou unha fresa cun ángulo de inclinación do fío deixa material por riba de Cut Z onde a súa parte plana non chega: ao longo dunha parede, ao longo das arestas dunha cara máis ancha que a parte plana que só precisa unha fila, e a carón dun furado que as pasadas cruzan sen levantar a ferramenta. A operación lese entón como incompleta, e a súa nota dá o tamaño: o ancho dunha franxa, a altura e o ancho dunha crista de esquina, ou a área a carón dos furados. Unha fresa cilíndrica plana non deixa tal crista.

**Rexeitamentos habituais:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (a distancia lateral entre pasadas deixa franxas que a ferramenta non pode alcanzar; indícase o máximo para esta ferramenta); "staged facing needs a positive stepdown" (o planeado por niveis precisa unha profundidade de pasada positiva); "Top Z (first cut level) is below Cut Z" (Top Z, o primeiro nivel de corte, está por debaixo de Cut Z); "clearance plane not above the first cut level" (o plano de seguridade non está por riba do primeiro nivel de corte); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (non se pode facer o planeado ata Cut Z sen tocar os elementos protexidos).

<a id="2d-contour"></a>

## 2D Contour

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vista superior dun perfil con desprazamento que se segue arredor dunha parede.](../../../operation-paths.svg#Contour)

**Para:** unha parede, interior ou exterior, seguida nunha serie de niveis: perfís, saíntes e mandriñados. Escóllao en lugar dun caixeado cando só hai que cortar a parede.

**Seleccións:** caras ou cadeas pechadas de arestas para a parede; pódese engadir unha cadea aberta como límite aberto.

**A páxina Contour.** 2D Contour ten unha páxina dunha soa columna, sen lapelas. Unha banda de estado na parte superior amosa unha palabra de estado: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** ou **Blocked**. Debaixo, seis grupos pregables conteñen os axustes: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** e **Accuracy and output**. Un grupo pregado amosa un resumo dunha liña dos seus valores, e un grupo cun problema amosa unha marca de aviso. Cada fila de altura (**Clearance**, **Retract**, **Top**, **Bottom**) amosa debaixo o seu resultado como o Z no cero peza do amarre; cando non se pode afirmar ningún Z do cero peza (un WCS xirado, volteado ou coa peza no fuso), amosa o Z global e di por que. **Generate**, **Apply** e **Close** están ao pé da páxina; **Rename**, **Clear toolpath**, **Discard edits** e **Delete operation** están no seu menú de máis opcións.

**Finish in this operation** (grupo Passes) corta unha secuencia de acabado despois da pasada de desbaste. Se está desactivado, a operación non ten ningún rexistro de acabado. Se está activado, comeza cunha **Finish allowance** (`A`) de 0.25 mm (o material radial que hai por riba de **Stock to leave** `S` e que eliminan as pasadas de acabado), **Finishing passes** (`N`) 1 (de 1 a 64) e **Spring passes** 0 (de 0 a 4).

- **Bandas radiais:** a banda de desbaste corta en `S + A`, cada pasada de acabado `i` (`1..=N`) corta en `S + A * ((N - i) / N)` de xeito que a última pasada de acabado queda en `S`, e cada pasada de repaso repite esa traxectoria final da parede en `S`. O **Stock to leave** (`S`) final permanece na parede e no fondo. Por exemplo, `S = 0` mm, `A = 0.30` mm, `N = 2` e `1` pasada de repaso dan as sobremedidas de banda `0.30, 0.15, 0, 0` mm: a banda de desbaste deixa `0.30` mm, a pasada de acabado 1 deixa `0.15` mm, a pasada de acabado 2 corta ata `0` mm (`S`), e a pasada de repaso repite esa traxectoria da parede de `0` mm. Con `S = 0.10` mm e os mesmos `A`, `N` e pasada de repaso, todas as bandas son `0.10` mm maiores (`0.40, 0.25, 0.10, 0.10`) e quedan `0.10` mm de material en exceso; a sobremedida de acabado `A` é o material que hai entre a banda de desbaste e `S`, non o material que queda ao final.
- **Finish feed:** **Override finish feed** (grupo Tool), ao activalo, copia o valor actual do avance **Feed** en **Finish feed**, e despois mantéñeo independente das edicións posteriores de **Feed**; ao desactivalo, as pasadas de acabado e de repaso volven herdar **Feed**. O valor de substitución consérvase na operación mentres a secuencia está desactivada.
- **Entradas e saídas, retraccións e rexeitamentos:** cada banda reutiliza os axustes de entrada e saída da operación e retráese ata o plano de seguridade entre bandas radiais. Aplícanse as restricións existentes da compensación da fresa (G41/G42), e se unha banda posterior non se pode cortar limpamente, a operación rexéitase cunha mensaxe que a nomea.
- **Cando usar unha operación separada:** use unha operación de desbaste e outra de acabado separadas cando o acabado precise unha ferramenta ou unha estratexia de entrada distintas, e use unha pasada de acabado **2D Pocket** separada para o baleirado da área dun caixeado en vez de repetir unha traxectoria de baleirado de área. Apply envía os valores mediante a mesma edición que se pode desfacer que usa MCP, e un valor incorrecto rexéitase cunha mensaxe que o nomea.

Nun perfil DXF colocado, cada cadea de bosquexo aberta ten unha opción **Centerline**, **Left** ou **Right** en **Per-chain overrides**. Left e Right colocan o centro da ferramenta a un raio da fresa máis **Stock to leave** da cadea. A primeira primitiva, por orde de importación, que pertence á cadea define a súa dirección. As entidades directas van antes dos INSERT expandidos; os elementos propios dun bloque van antes dos INSERT aniñados. A simetría aplícase antes desta opción. As primitivas con direccións mesturadas non teñen unha única dirección debuxada, polo que ten que comprobar os puntos extremos indicados (inicio e fin) e a vista previa. Left e Right usan esa dirección despois de **Reverse**; cambiar o axuste de fresado en concordancia da operación cambia a dirección de corte, non o lado físico escollido. Centerline mantén o percorrido actual sobre a cadea. Unha escolla explícita de Left/Right ten prioridade sobre o axuste Side da operación para esa cadea. As cadeas de bosquexo pechadas conservan as súas opcións Auto, Inside e Outside.

Ao volver seleccionar a xeometría ou cambiar a orixe elimínanse as escollas Left/Right herdadas das cadeas que xa non están seleccionadas; Undo restaura a orixe e as súas escollas xuntas. As filas antigas e inactivas Inside/Outside ou Reverse non teñen efecto. Unha fila Left/Right indicada explicitamente debe nomear unha cadea aberta seleccionada; en caso contrario rexéitase cunha mensaxe que a nomea, tamén despois de abrir un proxecto. Se o perfil seleccionado non se pode ler, CamCraft conserva as súas escollas e informa do erro de lectura en vez de borralas sen avisar.

MCP usa o mesmo axuste en `set_operation_geometry`: unha selección `sketch_chain` pode levar `"side":"left"` ou `"side":"right"`, con `"reverse":true` opcional. Omita `side`, ou indique `null`, para unha liña central aberta. Para unha cadea de bosquexo aberta, `list_features` devolve `drawn_start` e `drawn_end` en coordenadas globais. Escolla Left/Right mirando desde `drawn_start` cara a `drawn_end` e despois aplique Reverse. Ambos os campos son nulos nunha cadea pechada. Os campos antigos `start` e `end` conservan a súa orde canónica para os clientes existentes e o percorrido sen cambios da liña central sen lado asignado; non identifican a dirección do debuxo. Inside/Outside nunha cadea aberta e Left/Right nunha cadea pechada rexéitanse cunha mensaxe que indica o nome da cadea. Estas escollas por cadea non cambian os controis do lado do material de **Boundaries** nin se aplican a 2D Chamfer.

Unha cadea de bosquexo con lado asignado que se toca a si mesma, que volve sobre o seu propio trazado ou que ten un desprazamento pregado rexéitase cunha mensaxe que indica o nome da cadea. O seu percorrido principal, a penetración, as entradas e saídas e as súas extensións deben quedar afastados das paredes pechadas seleccionadas e das paredes abertas con lado asignado, á profundidade de corte, polo menos o raio da fresa máis **Stock to leave**. A marxe de roce admitida é o menor destes dous valores: 0.01 mm ou a metade dese desprazamento; o contacto real segue rexeitándose. Unha entrada ou saída que cruza outro tramo desa parede rexéitase mesmo en traballos só con peza en bruto. As traxectorias de cadeas pechadas tamén se comproban contra as paredes abertas con lado asignado, incluída a altura superior da súa orixe cando esta se traslada ao corte. O rexeitamento nomea a parede e a cadea que se está a cortar, ou di que é un grupo cando se cortan varios contornos pechados nunha soa pasada. As liñas centrais abertas sen lado asignado non son paredes e conservan o movemento solicitado, pero os seus cortes finais tamén deben respectar unha parede con lado asignado da mesma operación. Use unha operación de liña central separada para un cruzamento intencionado. Se non hai ningunha cadea aberta con lado asignado, o comportamento actual non cambia. As liñas centrais sen lado asignado tamén conservan as súas mensaxes de rexeitamento actuais. Para ese percorrido tamén se rexeitan as pontes de suxeición e as seleccións de inicio/saída na orixe. Seguen a aplicarse as comprobacións actuais da compensación no control ou por desgaste en cadeas abertas; as entradas e saídas, os niveis de profundidade, as entradas no material e os movementos de unión conservan o seu comportamento actual. Inspeccione a vista previa e a traxectoria xerada antes de posprocesar.

Estas comprobacións de parede engadidas usan aproximacións por cordas, non a distancia exacta á curva. Os arcos CL piden unha frecha de corda de 0.001 mm; as mostras das cadeas DXF piden 0.0001-0.0005 mm, segundo a tolerancia da operación. Cada mostreador limita un arco a 1024 segmentos. Cando se conseguen eses erros solicitados, a distancia de seguridade real pode ser uns 0.0015 mm menor que o resultado mostreado, ademais da marxe de roce admitida. Nun arco moi grande, os límites do mostreador poden facer que as súas cordas sexan menos precisas. A comprobación esixe entón máis distancia de seguridade, polo que este límite segue a cumprirse. Un arco de entrada vertical (XZ ou YZ) pode rexeitarse xusto por riba do material, dentro do dobre do seu propio erro de corda. Se as cordas dunha cadea aberta con lado asignado se desvían demasiado para comprobar o seu propio percorrido, a cadea rexéitase cunha mensaxe que a nomea. Debe dividir esa curva en arcos máis curtos. Unha cadea pechada non se rexeita só por isto, unicamente cando un corte con lado asignado pasa preto dela.

Se se cambia a xeometría importada, as capas ou a orde de debuxo nun debuxo de orixe, unha operación cunha cadea Left/Right queda desactualizada. Isto inclúe as cadeas que non seleccionou e os cambios que conservan todos os ID de cadea. Xérea de novo.

Con **Do not touch**, a vista previa segue a amosar o percorrido nominal. Le os elementos protexidos para coincidir coa decisión da xeración; Generate comproba a traxectoria de corte que queda despois de que as áreas protexidas a recorten. Nun amarre cun cero peza inclinado, a vista previa pode amosar un percorrido que Generate rexeita.

| Grupo | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Lado | Auto (Inside, Outside); Auto pode resolverse como Inside a partir dos aneis seleccionados, e indícao |
| Alturas | Retracción (entre pasadas) | parte superior da peza en bruto + 10 |
| Alturas | Profundidade de pasada | 5 |
| Alturas | Material no fondo | 0 |
| Pasadas | Material a deixar | 0 |
| Pasadas | Número / ancho / altura das pontes de suxeición | 0 / 5 / 1 |
| Lead in / Lead out | Entrada/saída do corte | Linear, lonxitude 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out | Entrada | Plunge, raio da hélice 1 |
| Precisión e saída | Tolerancia | 0.01 |

Unha ponte de suxeición non debe ser máis alta que o corte. Coas pontes activadas, unha altura de ponte superior á profundidade de corte (Top Z menos Bottom Z) é rexeitada cunha mensaxe que a nomea, por exemplo "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)", de modo que o salto sobre unha ponte nunca poida subir por riba do plano de seguridade.

**Posicións das pontes de suxeición.** De maneira predeterminada, as pontes repártense uniformemente arredor de cada anel pechado. Para colocar cada ponte onde o traballo a necesita, indique a súa posición como un punto X/Y do modelo: en MCP, `edit_operation` con `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (o número debe ser o número de posicións); o ficheiro do proxecto consérvaas en `picks.tabs`, e un ficheiro así gárdase como versión 104 para que un CamCraft máis antigo o rexeite en lugar de repartir as pontes uniformemente. Por agora, a páxina Contour só mostra o número de pontes. Cada posición pertence ao anel pechado máis próximo a ela (seleccione sobre a parede ou a carón dela, a non máis dun diámetro e medio da ferramenta máis o material en exceso desde a traxectoria da fresa) e unha ponte céntrase alí. Cada anel no que o número de pontes poría pontes (cada anel cortado por baixo da parte superior da ponte e, nun contorneado do modelo completo, os aneis de cada banda de profundidade) necesita polo menos unha posición: un anel sen ningunha podería deixar a súa peza solta, polo que o contorneado é rexeitado e a localización do rexeitamento marca ese anel. Só un anel no que non cabe ningunha ponte queda enteiro por baixo da parte superior da ponte, igual que ocorre co número de pontes. Un rexeitamento nomea unha ponte polo seu número na lista. A ponte cumpre a mesma regra que unha ponte contada: o seu ancho máis o diámetro da ferramenta queda sen cortar por baixo da parte superior da ponte, máis ancho onde unha esquina ou un movemento de entrada ou de saída o precisa para manter o ancho, e nunca se move. Unha posición que a regra non pode cumprir é rexeitada cunha mensaxe que a nomea e non se corta nada: fóra de todos os aneis, dúas pontes que se solapan ou que medran ata unirse nunha, unha ponte máis longa que o seu anel, un anel non cortado por baixo da parte superior da ponte, unha ponte na que entra outro corte. Un punto de comezo xunto con posicións indicadas, un contorneado inclinado (3+2), unha orixe de bosquexo DXF, os tramos abertos e os elementos **Do not touch** rexeitan por agora as posicións indicadas; a súa selección na vista e unha lista na páxina Contour chegarán na seguinte entrega.

**Side Auto nun anel seleccionado** le a peza no propio nivel do anel. Mira xusto por baixo do punto superior e xusto por riba do punto inferior do intervalo de alturas da selección e comproba que lado contén material. Polo tanto, o bordo dun mandriñado cego córtase desde dentro, aínda que o fondo do mandriñado enche o contorno da peza visto desde arriba. Se os dous niveis non coinciden, ou se hai material en ambos os lados, Auto rexeita a operación cunha mensaxe que o di: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside". Nese caso, axuste vostede Side. Se ningún nivel mostra material en ningún lado (unha peza de chapa), decide o contorno da peza.

Tamén é rexeitado un anel seleccionado cuxo lado escollido queda dentro da peza en todos os niveis, en lugar de cortar só o plano superior no baleiro. Por exemplo, Outside na parede dun furado: a mensaxe nomea o anel, a parte superior da peza e a solución: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment". Un contorneado do modelo completo non cambia. Onde un contorneado do modelo completo deixa material en pé entre os varridos de dous contornos, unha nota indica o lugar e a altura ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"). A traxectoria da ferramenta é a mesma; elimine ese material cun baleirado ou comprobe que a parede pode manterse en pé.

Un tramo aberto seleccionado nunha peza córtase polo seu lado sen material, cun desprazamento igual ao raio da ferramenta máis o material en exceso. En cambio, para un tramo seleccionado na peza en bruto, **Side** escolle o desprazamento: Inside vai cara á peza en bruto e Outside afástase dela. Auto afástase da peza; necesita unha peza cuxo lado estea claramente determinado en todos os niveis. Un lado ambiguo é rexeitado. Inspeccione a traxectoria xerada antes de posprocesar. CamCraft rexeita un tramo aberto cuxo lado sen material cambia ou cuxo desprazamento corta a peza que se conserva. Un tramo con orixe na peza que non ten material da peza a carón mantén un percorrido pola liña central e as notas da traxectoria indícano.

En **Passes**, active **Arc turns at corners** para arredondar as esquinas que xiran cara ao lado sen material. As esquinas que xiran cara á peza quedan vivas, e as notas da traxectoria identifícanas. **Arc radius = tool radius** é o axuste automático. Desmárqueo para introducir un **Arc radius**.

Unha entrada **Ramp** interior descende ao longo do movemento de entrada e do anel co ángulo de entrada. Un ángulo de entrada sen definir significa 3 graos, independentemente do ángulo de unión. Se non hai espazo suficiente para esa rampla, a traxectoria informa da súa substitución e usa o avance de penetración. Lea as notas de entrada xeradas.

Nun contorneado exterior, **Ramp** tamén descende ao longo da entrada ao corte e do anel ata cada nivel. **Helix** usa a mesma rampla, non unha órbita helicoidal; unha nota da traxectoria explica a substitución unha vez. O **Plunge** predeterminado non cambia. Onde hai pontes de suxeición no nivel, ou a entrada ao corte e o anel son demasiado curtos para o ángulo da rampla, a traxectoria usa no seu lugar unha penetración rasante na entrada ao corte e indica o motivo. Inspeccione estas notas e o descenso xerado. Isto non garante unha rampla entre todos os aneis á mesma profundidade.

Unha entrada **Arc** nun contorneado exterior baixa a carón da parede, nun arco que remata na dirección do primeiro corte. O avance rápido detense na **Plunge height** por riba da parte superior da peza en bruto (2 mm de maneira predeterminada), igual que nas outras entradas. Despois, a ferramenta baixa ata o inicio do arco co avance de penetración. O arco completo execútase co avance de corte, incluída a súa primeira parte empinada. Para que o arco sexa máis lento, axuste **Entry feeds > Ramp / helix / arc feed**.

Unha rampla sobre unha entrada ao corte curva ou en arco permanece no baleiro da entrada ao corte cando o descenso cabe alí, e percorre o anel só cando a entrada ao corte está baleira ou é demasiado curta. Os tramos en arco da rampla escríbense como arcos helicoidais coa tolerancia da operación, non como moitas cordas rectas curtas; o ángulo da rampla mantense en ambos. Isto substitúe a rampla anterior, que continuaba ata a parede.

Coa compensación de control ou de desgaste (**In control (G41/G42)** ou **Wear (G41/G42)** en **Accuracy and output > Cutter compensation > Compensation**), as entradas Ramp e Helix (**Entry > Type**) ou as transicións de nivel (**Linking > Level to level**) son rexeitadas cunha mensaxe que as nomea (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Como a rampla descende ao longo da entrada ao corte e do anel antes de que se active G41/G42, o rexistro de raio de fresa ou de desgaste do control non se aplica a ese descenso, que podería cortar a parede acabada. Use unha entrada e unha transición **Plunge** ou **Arc**, ou cambie á compensación **In computer**; non retire a comprobación da compensación para obter unha traxectoria.

**Compensación de control e de desgaste nun contorno aberto.** **In control** e **Wear** tamén funcionan nun contorno aberto do que se coñece o lado do material: unha cadea de bosquexo axustada a Left ou Right, un límite aberto con contención Inside ou Outside e un tramo aberto de arestas seleccionado nunha peza con material a carón. Unha liña central aberta non ten parede respecto da cal aplicar o desprazamento e segue sendo rexeitada cunha mensaxe que a nomea: unha cadea de bosquexo sen axustar, un límite aberto sobre a súa liña central (contención On) ou un tramo sen material da peza a carón. Escolla **In computer** para eses casos. G41/G42 actívase no camiño de entrada e G40 cancélaa no camiño de saída, polo que os movementos de entrada e de saída necesitan espazo: un movemento Perpendicular ou Linear de lonxitude polo menos igual ao raio da ferramenta ou, cun movemento Arc ou Tangential, unha extensión **Before lead-in** e outra **After lead-out** (**Lead in / Lead out > Extensions**) de polo menos o raio da ferramenta cada unha. Un movemento Linear esténdese no baleiro máis alá dos extremos abertos, polo que unha rañura aberta estreita aínda pode ter a entrada e a saída por carrís paralelos. As pontes de suxeición, as fusións de esquinas, **Overlap past the start**, as unións sen retracción, as entradas Ramp e Helix e os amarres inclinados (3+2) seguen sendo rexeitados coa compensación de control ou de desgaste, igual que un recorte por **Do not touch** e unha esquina interior ou un arco interior demasiado pechados para a fresa no modo de control.

<div class="guide-pair">

![Traxectoria de contorneado 2D sen entrada ao corte que penetra directamente sobre a esquina da peza](../../../images/guide/op-2d-lead-before.png) *Antes: con Lead axustado a None, a ferramenta penetra directamente sobre o contorno.*

![Traxectoria de contorneado 2D cunha entrada ao corte en arco de seis milímetros que se curva tanxencialmente cara á parede](../../../images/guide/op-2d-lead-after.png) *Despois: a entrada ao corte en arco entra tanxencialmente desde unha zona libre de material en bruto.*

</div>

**Rexeitamentos habituais:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (o furado é máis estreito ca a ferramenta: cambie Side a Outside ou escolla unha ferramenta máis pequena); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (non se pode cortar o oco: é máis estreito ca o diámetro da ferramenta); "a Contour's open boundary must be an open chain" (o límite aberto dun Contour debe ser unha cadea aberta); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>".

2D Contour admite caras e arestas **Do not touch** (grupo Geometry, **Boundaries**). A ferramenta enteira mantense afastada delas nos cortes, nos movementos de entrada e saída, nos movementos de unión e nas penetracións. Un corte que non pode manterse afastado rexéitase cunha mensaxe que o nomea.

**Secuencia de acabado.** Con **Finish in this operation** activado (grupo Passes), o Contour corta unha secuencia de acabado nos aneis pechados seleccionados, nos tramos abertos seleccionados e nas orixes de modelo completo e de peza en bruto. A banda de desbaste corta deixando o material en exceso máis o **Finish allowance**. Despois, as pasadas de acabado achéganse á parede en partes iguais ata o material en exceso, e cada pasada de repaso corta deixando o material en exceso. O fondo queda co material en exceso en todas as bandas. A banda de desbaste corta co avance **Feed**; as bandas de acabado e de repaso cortan con **Finish feed**, ou con Feed cando non se define ningún valor propio, e os avances dos movementos de entrada e saída seguen o avance da súa banda. Cada banda planifícase de novo cos seus propios movementos de entrada e saída e niveis de profundidade, e a ferramenta sobe ao plano de seguridade entre bandas. Unha banda radial córtase por completo, con todos os seus aneis, tramos e niveis de profundidade, antes de que comece a seguinte banda. Unha banda que non se pode cortar fai que se rexeite a operación, cunha mensaxe que nomea a banda e a súa distancia á parede, por exemplo `rough band 1 of 2 at 6.0000 mm from the wall`.

Unha mesma lista de selección pode conter aneis pechados xunto con tramos abertos. Entón, cada banda radial corta primeiro os seus aneis e despois os seus tramos, e a ferramenta sobe ao plano de seguridade entre uns e outros. As pontes de suxeición, os elementos **Do not touch**, a compensación Control ou Wear, unha inclinación 3+2 e unha orixe de bosquexo DXF rexéitanse coa secuencia, cunha mensaxe que os nomea, e non se cortan como unha soa pasada.

**Punto de inicio nun tramo aberto.** Un punto de inicio que seleccione nun tramo aberto da peza ou da peza en bruto tómase no extremo do tramo onde comeza o corte. O punto é un punto do tramo, non da traxectoria da ferramenta. Unha selección no outro extremo, ao longo do tramo ou nun inicio que poderían compartir dous extremos rexéitase cunha mensaxe que a nomea, e a mensaxe de rexeitamento indica o extremo que se debe seleccionar.

**As pezas ilexibles rexéitanse.** Un Contour xa non informa dun corte, nin de que "the part is solid below it" (a peza é sólida por debaixo), cando non se pode ler unha sección en profundidade da peza. As traxectorias de modelo completo, de peza, de evitación e seleccionadas rexéitanse cunha mensaxe que indica que non se pode ler a sección (por exemplo, unha envolvente de superficies do modelo (shell) aberta ou con xeometría non válida como sólido (non-manifold)). Un contorno exterior que ao normalizarse queda en nada xa non se interpreta como zona libre. Repare ou volva importar o modelo e despois xere de novo.

**Ferramentas sen corte no centro.** Unha ferramenta que non corta no centro só penetra nun movemento de entrada ao corte, ou dun nivel a outro, onde todo o seu disco queda fóra da peza en bruto declarada no amarre. CamCraft compróbao cunha envolvente conservadora da peza en bruto, ampliada co erro da malla da peza en bruto (unha barra redonda inclúe o redondo verdadeiro entre as cordas da malla). Sen unha peza en bruto declarada, ou onde o disco se superpón coa envolvente, a penetración rexéitase cunha mensaxe que a nomea, e o mesmo ocorre cunha peza en bruto cuxa fidelidade de malla se descoñece.

**Altura de inicio do avance.** O grupo **Feed start** da lapela Lead in / Lead out, onde unha penetración cambia de avance rápido a avance de corte, só o len 2D Contour e 2D Pocket. Calquera outro tipo de operación rexeita unha altura indicada cunha mensaxe que a nomea (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** segue aceptándose en todos os tipos. Un proxecto gardado por unha versión anterior cunha altura indicada noutro tipo ábrese coa altura lida como Auto e cunha nota de carga que nomea a operación.

## 2D Pocket

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vista superior das pasadas que baleiran o interior dun caixeado.](../../../operation-paths.svg#Pocket)

**Para:** baleirar o interior dunha zona pechada ata un fondo, deixando as illas en pé. **Detect pockets / slots** na páxina Model atopa os caixeados e crea un por fila.

**Seleccións:** unha cara de fondo ou unha cadea pechada de arestas; unha cadea aberta rexéitase para un límite de inclusión ou de exclusión.

Nun perfil DXF, seleccione cadeas pechadas ou unha capa do perfil. Unha cadea situada dentro doutra cadea seleccionada do mesmo perfil é unha illa. As cadeas de perfís distintos nunca forman illas unhas dentro das outras. Un bucle seleccionado dun perfil que rodea unha illa doutro perfil baleira tamén esa illa. As cadeas abertas e as cadeas que se superpoñen parcialmente rexéitanse cunha mensaxe que as nomea cando as selecciona. Un caixeado sobre cadeas DXF non admite inclinación. Quite a inclinación. Defina as alturas a partir da peza en bruto, porque un perfil DXF non ten alturas de modelo. 2D Adaptive e 2D Offset admiten as mesmas seleccións.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Pasadas | Estratexia | Auto (Zigzag, Waterline, Offset rings); Auto usa Waterline para un contorno redondo e Zigzag nos demais casos |
| Pasadas | Distancia lateral entre pasadas | 3 |
| Pasadas | Material a deixar | 0 |
| Pasadas | Optimal load (% de D) | aproximadamente 14.6 (usado por Offset rings) |
| Pasadas | A pasada comeza en | Auto (Inside, Outside); usado por Waterline e Offset rings |
| Alturas | Profundidade de pasada | 5 |
| Alturas | Material no fondo | 0 |
| Lead in / Lead out | Entrada | Helix, raio 1 (Plunge, Ramp, Arc) |

**Un paso demasiado pequeno para o posprocesado.** A separación entre pasadas (a distancia lateral entre pasadas, ou o paso que dá **Optimal load**) debe ser polo menos de 0.001 mm, o paso máis pequeno que pode amosar unha coordenada posprocesada. Un paso máis pequeno xeraría movementos que se arredondan á mesma palabra, polo que se rexeita cunha mensaxe que o nomea antes de construír ningunha xeometría ("stepover ... mm is below the 0.001 mm posting lattice", ou "optimal-load step ...").

**Rampla sen ángulo de rampla.** Unha entrada **Ramp** sen ángulo de rampla definido descende a 3 graos ao longo do primeiro corte, nunca con máis pendente. Onde esa rampla non cabe, substitúea unha hélice e a nota da traxectoria indícao. Onde tampouco cabe ningunha hélice, a operación rexéitase cunha mensaxe que a nomea ("entry refused: no ramp at the default ramp angle and no helix fits"); probe cun raio de hélice menor ou con outra entrada. A entrada nunca penetra en material en bruto sólido en lugar de facer a rampla.

![Operación 2D de caixeado seleccionada, co panel de parámetros Passes e a traxectoria de caixeado en varios niveis na área de visualización](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Traxectoria 2D de caixeado en zigzag cunha distancia lateral ampla de catro coma cinco milímetros que deixa as pasadas moi separadas](../../../images/guide/op-2d-stepover-before.png) *Antes: unha maior distancia lateral entre pasadas (4.5 mm) separa máis as pasadas.*

![Traxectoria 2D de caixeado en zigzag cunha distancia lateral fina de un coma oito milímetros que enche o fondo de pasadas densas](../../../images/guide/op-2d-stepover-after.png) *Despois: unha menor distancia lateral entre pasadas (1.8 mm) xunta máis as pasadas no fondo.*

</div>

<div class="guide-pair">

![Traxectoria 2D de caixeado waterline con entrada por penetración vertical directa ata o fondo do caixeado](../../../images/guide/op-2d-entry-before.png) *Antes: a entrada Plunge penetra recta ao longo de Z.*

![Traxectoria 2D de caixeado waterline con entrada en espiral helicoidal que descende gradualmente en cada profundidade do caixeado](../../../images/guide/op-2d-entry-after.png) *Despois: a entrada Helix descende en espiral seguindo o raio programado.*

</div>

**Pass starts at** (lapela Passes) define onde comeza cada nivel de aneis. É a mesma opción que en 2D Offset:

- **Auto** corta os aneis desde o centro da zona cara a fóra. Cando a zona ten unha illa e o seu bordo exterior queda fóra da peza en bruto en todo o seu perímetro, Auto comeza no bordo exterior, como fai **Outside**. Así, un corte pasante non solta a tira de material en bruto que hai entre a illa e o bordo da peza en bruto.
- **Outside** comeza no bordo exterior da zona e avanza cara a dentro. Cun límite de contención Outside, o bordo exterior é o bordo da peza en bruto.
- **Inside** comeza na parede da illa ou da peza e avanza cara a fóra.

Só as estratexias de aneis (Waterline, Offset rings) teñen unha orde de aneis. Nas pasadas en anel arredor dunha peza, un movemento de unión entre aneis que non pode manterse á profundidade sobe ao plano **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** sobe á altura de seguridade, e **Retract plane** ou **Keep down** sobe ao plano de retracción, e a nota agrupada de subidas nomea o plano. Ao seleccionar **Helix**, **Ramp** ou **Plunge** con **Inside** ou **Outside** en Waterline ou Offset rings, mantense esa entrada e emítese un aviso orientativo (`entry_not_recommended`) que recomenda **Arc**. As filas de Zigzag e o mecanizado do material restante manteñen a súa propia orde e os seus movementos de unión anteriores. Cando define Inside ou Outside neles, as notas da traxectoria indican que a opción non se usa.

**Do not touch** tamén se aplica a 2D Pocket, incluído o mecanizado do material restante. En **Geometry > Boundary > Boundaries**, escolla **Pick protected** e seleccione caras do modelo ou cadeas de arestas. Escolla **Done**, axuste **Clearance** e escolla **Apply**. A zona prohibida protexe os labios, o mango e o portaferramentas nos cortes, nas entradas, nos movementos de unión sen levantar a ferramenta, nos movementos de unión rápidos e na subida final de seguridade. Clearance engade unha separación a **Stock to leave**. Un corte sen espazo seguro rexéitase cunha mensaxe que o nomea; inspeccione o material que queda arredor dos elementos protexidos. A ferramenta MCP `set_operation_do_not_touch` define a mesma protección.

Un desafogo de esquina planificado ao que ningunha pasada pode chegar non é un corte completado. As notas da operación identifican a esquina do límite: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Cada esquina non alcanzada noméase unha vez, mesmo se abrangue varios niveis. O material permanece nesa esquina. Inspeccione a traxectoria e cambie a ferramenta, o límite ou a opción de desafogo segundo sexa necesario; rexenere e verifique antes de posprocesar.

**Entry positions (pre-drilled)** (lapela Lead in / Lead out): o texto emerxente do interruptor di que a ferramenta penetra recta por un furado pretradeado por unha operación de tradeado anterior neste amarre cando o furado deixa paso libre á ferramenta ata ese nivel; os outros niveis manteñen o método Entry que está enriba del.

**Aviso de axuste da ferramenta ao editar:** cando a ferramenta dunha operación 2D Pocket non ten ningunha posición dentro da rexión exacta que Generate vai cortar (despois de restar o raio da ferramenta e **Stock to leave**), CamCraft avisa no momento da edición en lugar de agardar a que a xeración se rexeite. O mesmo consello aparece na lapela **Geometry** da operación na aplicación e como campo `warning` de nivel superior nas respostas MCP de `add_operation`, `edit_operation`, `set_tool` e `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). A edición complétase igualmente e pódese desfacer. Non se emite ningún aviso cando a ferramenta cabe (por exemplo, coa contención **Outside**, que corta entrando desde fóra do material), cando o mecanizado do material restante está activado ou cando a rexión do xerador non se pode construír no momento da edición (como nun sistema 3+2 inclinado, un WCS rotado ou un contorno de bosquexo), de xeito que un caixeado válido nunca recibe un aviso por unha estimación aproximada.

**Rexeitamentos habituais:** "pocket is narrower than the tool" (o caixeado é máis estreito ca a ferramenta; para unha banda arredor dunha peza que ten a peza en bruto como orixe, o rexeitamento indica a banda de material en bruto, o diámetro da ferramenta, o material en exceso por parede e, nunha banda rectangular, o ancho lateral mínimo, e suxire unha ferramenta máis pequena, unha marxe de material en bruto máis ancha ou unha operación 2D Contour); "stepover leaves bands the tool cannot reach" (a distancia lateral entre pasadas deixa bandas ás que a ferramenta non pode chegar); unha selección que "projects to a line from above and bounds no area" (vista desde arriba proxéctase nunha liña e non delimita ningunha área).

Pocket, 2D Adaptive e 2D Offset tamén poden usar dúas arestas abertas da peza como paredes dunha banda. O contorno da peza en bruto pecha os seus extremos. As dúas paredes deben estar niveladas á mesma altura e discorrer unha á beira da outra sen cruzarse. **Extend past** prolonga os extremos abertos da banda ao longo das paredes, sen ensanchala. Con prolongación cero, o centro da ferramenta detense a un raio por dentro da aresta da peza en bruto; unha prolongación de polo menos un raio sobrepasa esa aresta. Rexéitanse as seleccións que mesturan elementos abertos e pechados, as bandas ambiguas e a contención da ferramenta On ou Outside.

Unha rañura cega en forma de U pode usar a cara do seu fondo ou as tres arestas do bordo. As dúas paredes laterais e o extremo pechado definen a rañura; o contorno da peza en bruto pecha a súa boca aberta. **Extend past** abre esa boca máis alá da aresta da peza en bruto. Rexéitase se falta unha parede, se as paredes teñen alturas desiguais ou se a boca é ambigua.

**Arc turns at corners and links** arredonda as esquinas nas operacións da familia Pocket. O seu **Arc radius** opcional toma por defecto o raio da ferramenta cando non se indica. Un raio indicado debe ser de polo menos 0.01 mm e non maior ca o raio da ferramenta. As notas da traxectoria informan do material que queda nas esquinas por mor do arredondamento. O método Trochoidal de Adaptive rexeita esta opción porque os seus bucles xa proporcionan o movemento en arco.

**Rest machining** en **Passes** permite que unha ferramenta máis pequena corte o que deixou un desbaste anterior. Actíveo, escolla **Rest stock from > Previous operations** e despois **Apply**. CamCraft le o material en bruto que deixaron as operacións anteriores deste amarre en cada profundidade de corte; oculta as cotas introducidas da ferramenta anterior. **Rest allowance** amplía a área de material restante para que se solape co corte anterior. Por exemplo, faga o desbaste dun caixeado cunha fresa de 12 mm e coloque despois unha operación Pocket de 6 mm para limpar as esquinas que queden. Xere o programa en orde. Se as operacións anteriores non eliminaron nada nesas profundidades, córtase o caixeado enteiro; se non queda nada, a xeración informa "no rest material" (non hai material restante).

O mecanizado do material restante admite Waterline, Offset rings e Zigzag; Auto usa Waterline. A antiga estratexia Adaptive de Pocket rexéitase. As traxectorias anteriores que faltan ou están desactualizadas rexéitanse cunha mensaxe que as nomea: "generate the program in order" (xere o programa en orde) ou "regenerate the program in order" (volva xerar o programa en orde). Unha operación anterior suprimida que teña un corte rexistrado tamén provoca un rexeitamento; anule a súa supresión ou escolla **Entered tool**, que confía nas cotas que vostede escriba en lugar de ler os cortes anteriores. O mecanizado do material restante a partir das operacións anteriores rexéitase nunha operación Pocket inclinada; quite a inclinación ou use Entered tool. A entrada por pretradeado e o mecanizado do material restante non se poden combinar; desactive un dos dous.

**Un furo que atravesa o fondo non é unha illa.** Un furo que se abre no fondo seleccionado dun caixeado córtase por riba, non se deixa en pé como illa: un avellanado cilíndrico sobre un furo pasante caixéase cunha ferramenta que caiba no avellanado cilíndrico, e a unha rañura con furos no fondo non lle quedan nervios atravesados. **Detect pockets / slots** (e a ferramenta MCP `detect_pockets`) só contan como illas os aneis interiores que teñen material que sobresae por riba do fondo, e listan os demais como `holes`.

**Un caixeado aberto córtase máis alá da súa aresta aberta.** Unha operación 2D Pocket sobre un fondo seleccionado sobrepasa cada aresta aberta, alí onde non hai material da peza ao outro lado: o centro da ferramenta vai máis alá da aresta unha distancia de medio raio da ferramenta, polo que a fresa a sobrepasa nun raio e medio e non deixa unha capa fina ao longo da aresta nin material nas esquinas onde unha parede se atopa con ela. **Stock to leave** aplícase só ás paredes, non á aresta aberta. Un caixeado pechado non cambia, e tampouco unha área que debuxase vostede mesmo con **Boundaries**. Unha entalla aberta un pouco máis ancha ca a ferramenta córtase; unha entalla máis estreita ca a ferramenta rexéitase cunha mensaxe que a nomea (igual ca un fondo aberto seleccionado cunha esquina interior viva de menos duns 84 graos). 3D Pocket aplica a mesma regra nas súas caras seleccionadas.

<a id="pre-drilled-entry"></a>

### Entrada por pretradeado

Con **Entry positions (pre-drilled)** activado, 2D Pocket, 2D Adaptive, 3D Pocket e Slot penetran en liña recta por un furo feito por unha operación de tradeado (Drill) anterior a elas no mesmo amarre. Calquera outro tipo de operación rexeita o interruptor cunha mensaxe que o nomea. O furo só se usa cando está comprobado:

- o furo tradeado é polo menos o diámetro da ferramenta máis 0.1 mm a cada lado;
- o material en bruto que deixou a parte do programa anterior a esta operación está aberto baixo o disco da ferramenta, ata o nivel no que se entra;
- o cono da punta da broca só conta onde é máis ancho ca o disco.

Un furo non comprobado nunca se considera baleiro. Cando non hai ningún furo comprobado (ningunha operación Drill anterior, unha broca demasiado estreita, un furo que remata por riba do nivel, unha ferramenta que non corta no centro, unha posición 3+2), mantense o método Entry que vostede escolleu, e unha nota na traxectoria explica o motivo.

- **2D Pocket:** úsase o furo comprobado desde o que o corte pode saír; cada nivel penetra por el.
- **Slot:** o percorrido divídese no seu punto máis próximo ao furo: a cola córtase cara adiante e despois a cabeza córtase en sentido inverso tras unha nova entrada polo furo. Unha rañura de fondo redondo (un **Floor radius** maior ca 0) aínda non le os furos e indícao nunha mensaxe que a nomea.
- **2D Adaptive:** o plan en espiral (Spiral) medra desde o furo, co disco da ferramenta como o seu furado inicial, e cada nivel penetra por el sen hélice e sen rampla. Isto require un furo comprobado como aberto ata o último nivel de corte, un centro polo menos 0.05 mm dentro da área do centro da fresa, unha ferramenta que corte no centro e **Pass starts at** en Auto. O mecanizado do material restante, o método Trochoidal e os elementos **Do not touch** aínda non len os furos, e cada un indícao nunha nota.
- **3D Pocket:** na escaleira simple de niveis, cada nivel penetra por un furo que está aberto ata o plano do nivel, cuxo centro queda dentro da área do centro da fresa dese nivel e desde o cal unha corda dentro desa área chega ao plan sen cruzar unha pasada planificada. **Pass starts at** Inside ou Outside, e os niveis dos que se ocupa un plan HSM, manteñen a súa propia entrada.

**Un punto de entrada escrito a man (2D Pocket).** Un furo que non fixo ningunha operación Drill pódese indicar a man, mediante MCP `edit_operation` con `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` e `hole_exists`). O punto só se acepta coa elección explícita `hole_exists: true`, que declara que o furo está realmente alí, e só nunha operación 2D Pocket coa entrada por pretradeado activada. Sen esa elección, noutro tipo de operación ou cun número que non se poida usar, rexéitase cunha mensaxe que o nomea. Ao xerar, o punto rexéitase indicando os números cando o diámetro é menor ca o diámetro da ferramenta máis 0.1 mm a cada lado, cando o seu centro queda fóra da rexión que corta o caixeado, cando `bottom_z` está por riba do corte máis profundo, cando o caixeado está en posición 3+2 ou cando a súa columna de penetración entra nunha zona de exclusión **Do not touch**. Un punto que supera estas comprobacións súmase aos furos das operacións de tradeado anteriores; a traxectoria ten unha nota que nomea o punto e di que depende da elección de vostede, porque ningunha operación o comproba. Ao editar o punto, a traxectoria queda desactualizada.

## 2D Adaptive

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vista superior de pasadas de caixeado en bucle cun pequeno contacto radial.](../../../operation-paths.svg#Adaptive2D)

**Para:** o desbaste dun caixeado cunha carga lateral constante sobre a ferramenta, de modo que poida traballar a maior profundidade e máis rápido do que permite unha distancia lateral fixa entre pasadas. Escóllao en lugar de Pocket para materiais duros ou desbaste profundo; é o mecanismo de Pocket coa separación determinada pola carga.

**Seleccións:** como en Pocket. Nun perfil DXF, aplícanse as seleccións e os rexeitamentos de 2D Pocket.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Pasadas | Optimal load (% de D) | arredor de 14.6 |
| Pasadas | Material a deixar | 0 |
| Alturas | Profundidade de pasada | 5 |
| Lead in / Lead out | Entrada | Helix, raio 1 |

Adaptive e Offset rings separan as súas pasadas segundo **Optimal load** x o diámetro da ferramenta, non segundo unha distancia lateral entre pasadas. Unha chamada MCP ou de script que indique un `stepover` para 2D Adaptive, ou para unha operación 2D ou 3D Pocket con Adaptive ou Offset rings, rexéitase cunha mensaxe que o nomea: estableza `optimal_load` (stepover / diámetro da ferramenta, como máximo 0.5) e omita `stepover`. Un valor de stepover que gardase unha chamada anterior non se rexeita.

A entrada en hélice mantense cunha inclinación abondo suave para que a primeira volta despois dela quede dentro do límite de carga do planificador. Un paso máis pronunciado mantense nese límite, e a traxectoria da ferramenta indícao ("adaptive: helix pitch held at ... mm"). Cando o límite esixe máis voltas das que unha hélice pode sacar no posprocesador, o caixeado rexéitase cunha mensaxe que o nomea; use unha entrada en rampla ou por penetración, ou un nivel máis profundo.

As pasadas de limpeza Trochoidal de 2D e 3D Adaptive compróbanse fronte ao límite de contacto da fresa co material. Se unha pasada de limpeza supera o límite, a pasada faise por si soa en varios niveis de profundidade sucesivos, e a traxectoria da ferramenta mostra un aviso informativo con nome.

Con **Entry positions (pre-drilled)** activado, o plan en espiral (Spiral) pode comezar nun furado tradeado e comprobado dunha operación Drill (tradeado) anterior do amarre; consulte [Entrada pretradeada](#pre-drilled-entry).

**Method** escolle Spiral (espiral) ou Trochoidal. Trochoidal segue os carrís medios do caixeado, incluídas as ramas paralelas arredor das illas, e despois limpa as esquinas. Con **Method = Trochoidal**, aparecen estes controis adicionais:

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Pasadas | Contacto máximo | 90 graos; o paso cara adiante redúcese para respectar este límite |
| Pasadas | Anchura do bucle | Todo o espazo dispoñible; de xeito opcional, limita a banda varrida polos centros dos bucles |
| Pasadas | Retorno | Auto: unha microelevación de 0.3 mm se a altura de seguridade o permite; se non, Retract |
| Pasadas | Altura da microelevación | 0.3 mm cando está seleccionado Microlift |
| Avances | Avance de retorno | Avance de corte; de xeito opcional, pódese indicar outro avance |

O contacto máximo debe ser superior a 0 e como máximo de 180 graos. Se se indica unha anchura de bucle, debe ser positiva; a canle dispoñible limita a súa anchura real. Rexéitase unha microelevación por riba da altura de seguridade. Escolla Retract cando o retorno deba subir máis. Estes controis non se aplican a Spiral (espiral).

**Pass starts at** (lapela Passes) define onde comeza a pasada en cada nivel. É a mesma opción que en 2D Offset:

- **Auto** é o plan de corte que 2D Adaptive empregou sempre.
- **Outside** comeza no bordo exterior da área e traballa cara dentro. Onde a área se estende máis alá do bordo da peza en bruto con espazo para unha entrada no baleiro, fóra do material, o plan adaptativo fai o corte da banda desde o baleiro cara dentro e remata na parede da peza. Onde non é así (por exemplo, un límite de contención Outside que se detén onde a ferramenta toca a peza en bruto, ou un caixeado pechado), os aneis de desprazamento (Offset rings) cortan a área desde o seu bordo exterior cara dentro, e as notas da operación indícano.
- **Inside** comeza no medio dun caixeado sen illas e medra cara fóra ata a súa parede (o plan adaptativo). Unha área que contén illas ou unha peza córtase con aneis de desprazamento (Offset rings) desde a parede da illa ou da peza cara fóra, e as notas indícano.

O método Trochoidal non ten orde de aneis: rexeita Inside e Outside.

**Do not touch** (lapela Geometry, **Boundaries**): igual que en 2D Offset, cos dous métodos. 2D Adaptive planifica unha soa área para todos os niveis, polo que a súa zona prohibida cobre cada nivel desde o fondo ata a altura de seguridade. Xunto a un elemento protexido que é máis baixo que a parte superior do corte, deixa máis material que 2D Offset, que establece as zonas prohibidas nivel por nivel.

**Rexeitamentos habituais:** os mesmos que en Pocket. Con **Method = Trochoidal**, un **Pass starts at** (comezo da pasada) distinto de Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vista superior de pasadas de desprazamento concéntricas dentro dun caixeado.](../../../operation-paths.svg#Offset2D)

**Para:** o desbaste dun caixeado en aneis concéntricos desde o límite cara dentro cunha distancia lateral fixa entre pasadas. Escóllao en lugar de Adaptive cando se queira un patrón de desprazamento uniforme en vez dunha carga constante.

**Seleccións:** as mesmas que en Pocket. **Axustes:** distancia lateral entre pasadas 3, profundidade de pasada 5, material en exceso 0, entrada en hélice de raio 1.

Nun perfil DXF, 2D Offset admite as mesmas seleccións que 2D Pocket.

**Problema coñecido na versión 0.26.0:** **Inside** e **Outside** en 2D Offset poden producir cortes lineais en rampla e elevacións en lugar dos aneis a nivel previstos. Inspeccione estas traxectorias antes de posprocesar; use **Auto** se isto afecta ao traballo. Esta nota de versión é válida ata que se publique unha compilación coas correccións.

**Pass starts at** (lapela Passes) define onde comeza a pasada en cada nivel:

- **Auto** corta os aneis dun caixeado pechado desde o medio da área cara fóra. Esta é a orde de corte que 2D Offset empregou sempre. Arredor dunha peza, **Auto** selecciona Inside ou Outside (véxase máis abaixo).
- **Outside** comeza no bordo exterior da área e traballa cara dentro. Cada anel está unha distancia lateral entre pasadas máis cara dentro que o anel anterior. A parede da peza vai en último lugar. Cun límite de contención Outside, o bordo exterior é o bordo da peza en bruto: cada nivel comeza fóra da peza en bruto e remata na parede da peza. Úseo para evitar rañuras a toda a anchura no material en bruto.
- **Inside** comeza na parede da peza ou da illa e traballa cara fóra. Cada anel segue as paredes, e o bordo exterior vai en último lugar.
- Onde se unen os aneis de desprazamento de dous lóbulos, os aneis xa non fan unha pasada de corte a toda a anchura na unión.
- Algúns cortes aínda ocupan toda a anchura da ferramenta. Nese caso, a traxectoria da ferramenta mostra un aviso **Pass start** (comezo da pasada) que nomea o caso:
  - **Outside** nun caixeado pechado: o primeiro anel percorre a parede do caixeado.
  - **Inside** cun límite de contención Outside: o primeiro anel percorre a parede da peza.
  - **Inside** arredor dunha illa: o primeiro anel percorre a parede da illa.
  - Un lugar máis estreito que a ferramenta máis unha distancia lateral entre pasadas, ou material en bruto que o bordo de comezo non alcanza.
- O material dentro dun furado (o interior dun saínte oco, o material en bruto dentro dunha peza en forma de anel) comeza desde o seu propio bordo. Con **Inside** non ten ningún furado desde o que comezar, polo que o corte se fai desde o medio cara fóra, como o fai **Auto**, e unha nota indícao.
- Se os aneis desde o lado de comezo deixasen material sen cortar, nesa área o corte faise na orde de **Auto**, e un aviso **Pass start** (comezo da pasada) indica canta área deixarían sen cortar os aneis.

Onde a área rodea unha peza (un límite de contención Outside), Auto, Inside e Outside cortan os mesmos aneis. Os aneis son desprazamentos da peza, recortados á área que pode alcanzar o centro da ferramenta. Onde se unen os aneis de dous lados da peza, uns aneis de recheo cun paso menor fan o corte da banda que queda entre eles. A elección só cambia o lado de comezo e a orde dos aneis:

- **Inside** fai primeiro o corte da parede da peza e traballa cara fóra.
- **Outside** fai o corte dos mesmos aneis na orde oposta. O bordo exterior vai primeiro e a parede da peza vai en último lugar. Ningún anel se detén na parede da peza.
- **Auto** selecciona Outside cando se coñece a peza en bruto e o bordo exterior da área queda no baleiro, fóra do material, en todo o seu contorno. Nos demais casos selecciona Inside.

Cada corte a toda a anchura da ferramenta indícase con nome na traxectoria. Lea estas notas antes de posprocesar.

**Start** e **Exit** (grupo Entry and exit) definen onde entra e sae cada nivel. Prema **Type X Y** e escriba as coordenadas X e Y do modelo, ou prema **Pick start** ou **Pick exit** e despois prema na área de visualización.

- O primeiro anel de cada nivel comeza no seu punto máis próximo ao punto de inicio. Unha penetración, unha hélice ou unha rampla baixa alí. Unha entrada Arc baixa no baleiro, fóra da peza en bruto, e o seu arco atópase alí co anel. **Pass starts at** selecciona que anel é o primeiro.
- O último anel de cada nivel continúa ata o seu punto máis próximo ao punto de saída, e a ferramenta elévase alí.
- Un punto pode estar como máximo a 1.5 diámetros de ferramenta do seu anel. Un punto máis afastado, ou unha entrada que non cabe alí, rexéitase cunha mensaxe que o nomea. O punto non se move.
- Unha operación 2D Offset inclinada (3+2) non admite estes puntos.

**Approach distance** (lapela **Lead in / Lead out**, grupo **Approach**) aplícase cando **Pass starts at** é **Inside** ou **Outside**. É a distancia por fóra do bordo da peza en bruto á que a ferramenta baixa ata a profundidade de corte, no baleiro, antes de avanzar cara ao primeiro corte da pasada. O valor predeterminado é 2 mm, e permítese cero. A fila está oculta para Auto. 2D Pocket e 2D Adaptive teñen a mesma fila. Unha edición é un só paso de desfacer, e o ficheiro de proxecto conserva o valor. Os axentes defíneno como `links.approach.approach_distance` con `edit_operation` ou `add_operation`. Un valor negativo rexéitase cunha mensaxe que o nomea: "the approach distance outside the stock must be zero or a positive length in mm".

**Unións entre aneis no plano e levantamentos con nome:** nas pasadas de aneis Waterline e de aneis por desprazamento arredor dunha peza (en 2D Offset, 2D Pocket e no recurso a aneis de 2D Adaptive) con **Pass starts at** en **Inside**, **Outside** ou **Auto**, os aneis mantéñense en profundidade e únense no plano de corte. Con **Inside** e **Outside**, onde o bordo da peza en bruto queda preto dunha parede curva da peza, CamCraft le a parede da peza como unha soa parede (cunha tolerancia de límite de 10 um que cobre as diferenzas do aplanado de arcos en ambos os lados) en vez de separar pequenos tramos de parede; isto evita levantar a ferramenta e cruzar a peza ata tramos minúsculos para penetrar alí no material. CamCraft demostra ou ben unha corda recta en avance a través do baleiro ou de material xa cortado, ou ben un percorrido ao longo do bordo da área dentro de **Max stay-down distance** que non corta con toda a largura da ferramenta. A ferramenta só se levanta cando non se pode demostrar ningunha unión no plano, segundo **Lead in / Lead out > Linking > Between passes**: levántase ata a altura de seguridade cando **Between passes** é **Clearance plane**, ou ata o plano de retracción cando **Between passes** é **Retract plane** ou **Keep down**. Os levantamentos agrúpanse por motivo e plano. Cada grupo engade unha nota que indica o plano (`the tool lifted to the clearance height` ou `the tool lifted to the retract plane`), o número de levantamentos, a posición do primeiro levantamento e o motivo (saír da área libre, chocar cun útil de suxeición Do not touch, cruzar un corte previsto, cortar material sen cortar con toda a largura da ferramenta, superar a distancia máxima sen levantar, ou non haber ningunha área certificada). Os caixeados pechados, as filas Zigzag e as espirais Adaptive conservan as súas unións anteriores.

**Entrada Arc no baleiro:** nas pasadas de aneis arredor dunha peza con **Pass starts at** en **Inside** ou **Outside** (ou **Auto** unha vez resolto), ao escoller **Entry > Type = Arc** obtense unha entrada **Arc** que penetra no baleiro fóra da caixa da peza en bruto, a unha distancia igual ao raio da ferramenta máis **Approach distance**, baixa en avance ata a profundidade de corte e móvese no plano de corte ata o primeiro anel cun arco G17 tanxente. **Arc radius** toma por defecto o diámetro da ferramenta (`Auto`) e **Arc sweep** toma por defecto 90 graos (`Auto`, ata 90 graos); se o raio nominal non cabe, CamCraft proba ata catro reducións sucesivas á metade e engade unha nota cando usa un raio menor. O raio nominal e estes catro raios menores dan como máximo cinco intentos. Cando ningunha entrada polo baleiro cabe en **Outside** con **Arc**, a xeración rexéitao cunha mensaxe que o nomea (`entry refused: no air room for an Outside entry...`) en vez de recorrer a unha hélice ou a unha rampla; nunha reentrada despois dun levantamento sobre material, proba primeiro un movemento de entrada polo baleiro e despois unha penetración sobre o fondo xa cortado a esa profundidade, e rexéitaa cunha mensaxe que a nomea se non cabe ningunha das dúas. O espazo en baleiro determínase pola silueta completa da peza en bruto vista ao longo da ferramenta, polo que unha pestana delgada dun modelo de peza en bruto tamén conta: 2D Offset, e un 2D Adaptive que recorre aos seus aneis, nunca baixan a través dela. Onde ningún movemento de entrada desde o baleiro chega á peza máis alá da pestana, o nivel rexéitase cunha mensaxe que o nomea ("no air room for an Outside entry") (non hai espazo en baleiro para unha entrada Outside). Unha pestana a un só lado máis ancha que o corpo rexéitase para **Outside**, e un 2D Offset en **Auto** preto dunha pestana así tamén o rexeita, sen recorrer a Inside. En **Inside** con **Arc**, cando ningunha entrada polo baleiro cabe, CamCraft usa no seu lugar unha entrada Helix ou Ramp e indícao (aviso informativo `entry_stand_in`), ou rexéitaa cunha mensaxe que a nomea se non cabe ningunha das dúas.

**Aviso de penetración substituta:** en 2D Pocket e nas outras secuencias de niveis planos, onde a entrada seleccionada (hélice, rampla ou arco) non cabe nun nivel, substitúea unha penetración axial co avance de penetración. A operación leva entón un aviso informativo (`stand_in_dive` a través de MCP) que conta os niveis e indica o primeiro movemento; as notas da traxectoria da ferramenta indican onde se fai cada penetración. Antes, só o dicían as notas. O posprocesado non queda retido, porque o corte aínda se verifica. Use un raio de hélice, un ángulo de rampla ou un raio de arco menor, ou unha área máis ancha, para que a entrada seleccionada caiba, e unha ferramenta que poida cortar en penetración se conserva a substituta.

**Cambio automático a Arc en 2D Offset:** ao cambiar **Pass starts at** de **Auto** a **Inside** ou **Outside** mentres **Entry > Type** segue no valor por defecto **Helix**, **Entry** cambia automaticamente a **Arc** cando escolle **Apply** ou **Generate** (un só paso de Undo restaura tanto **Auto** como **Helix**). O mesmo cambio aplícase en `add_operation` e `edit_operation` de MCP cando se omite `"entry"`. CamCraft conserva a entrada que escolleu cando `"entry"` se define explicitamente na mesma chamada MCP, cando se aplica unha receita de corte, cando xa se escollera **Plunge** ou **Ramp**, cando volve a **Auto**, ou cando selecciona **Helix** de novo despois de pasar a **Inside** ou **Outside**.

**Entrada Helix, Ramp ou Plunge explícita:** os catro tipos de entrada (**Plunge**, **Ramp**, **Helix** e **Arc**) seguen podendo seleccionarse en **Lead in / Lead out > Entry > Type**. Cando **Pass starts at** está en **Inside** ou **Outside** e mantén **Helix**, **Ramp** ou **Plunge**, CamCraft executa a entrada seleccionada tal como se escolleu (non hai recurso automático a unha rampla sen saída), mostra a recomendación de Arc xusto debaixo de **Type** na páxina **Lead in / Lead out** de **2D Offset** e emite na xeración un aviso informativo non bloqueante (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). O posprocesado non queda retido por este aviso informativo unha vez verificado o corte.

**Do not touch** (lapela Geometry, **Boundaries**): seleccione caras ou cadeas de arestas para protexelas de todo corte, penetración, rampla, hélice, unión sen levantar e unión en avance rápido, tendo en conta a ferramenta montada completa (dentes, mango e portaferramentas). **Clearance** define unha separación 3D adicional, ademais de **Stock to leave**. As caras e arestas protexidas permanecen resaltadas na xanela gráfica mentres a operación está seleccionada.

**Cambio de ficheiro incompatible:** as operacións protexidas requiren a versión 73 do formato de proxecto. Unha compilación anterior que só admita a versión 72 ou anteriores rexeita o ficheiro máis novo. Non pode abrilo ignorando a protección. Os proxectos antigos cárganse sen ningunha selección protexida. Garde unha copia antiga se ten que volver a unha compilación anterior.

**Rexeitamentos habituais:** os mesmos que en Pocket; seleccionar un elemento que xa está na selección de mecanizado da operación ou en Include boundary; ou non deixar espazo de corte seguro arredor dun elemento protexido.

## Slot (rañura)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vista superior de pasadas rectas entre os extremos da rañura.](../../../operation-paths.svg#Slot)

**Para:** unha rañura recta dunha largura dada entre dous puntos. A rañura introdúcese manualmente ou toma os valores iniciais dunha xeometría de rañura axeitada que se seleccione; **Detect pockets / slots** pode crear unha ao longo da liña central dunha rañura recoñecida.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Xeometría | Largura da rañura | 4 |
| Xeometría | Prolongar máis alá de A / Prolongar máis alá de B | 0 / 0 |
| Xeometría | Raio do fondo | 0 (fondo plano) |
| Pasadas | Distancia lateral entre pasadas / Material en exceso | 3 / 0 |
| Pasadas | A pasada comeza en | Auto (fixo) |
| Alturas | Profundidade de pasada | 5 |
| Lead in / Lead out | Entrada | Plunge, raio da hélice 1 |

A operación Rañura corta unha pasada continua en cada profundidade. Segue a liña central cando a largura de corte é igual ao diámetro da ferramenta. Un corte máis ancho une as filas e remata cunha volta ao longo das paredes.

**Liña central curva a partir dun perfil DXF.** Seleccione unha cadea aberta de liñas e arcos tanxentes. Os extremos da rañura tómanse dos extremos da cadea, e a largura introducida mantense. As operacións Slot e Trochoidal slot seguen a cadea, e a área de mecanizado é a canle que a largura varre ao longo dela. Os seguintes casos rexéitanse cunha mensaxe que os nomea: unha esquina viva na cadea ("the picked centerline has a sharp corner") (a liña central seleccionada ten unha esquina viva), un arco máis pechado que a metade da largura da rañura ("the picked centerline bends at a radius of ...") (a liña central seleccionada cúrvase cun raio de ...) e unha rañura máis estreita que a ferramenta. Nunha liña central curva aínda non están dispoñibles as prolongacións dos extremos, o fondo redondeado, a selección de puntos de inicio ou de saída, a entrada por un furo tradeado previamente nin os xiros en arco nos extremos das filas. Nunha curva, Trochoidal slot pode rexeitar os bucles que enchen toda a canle ("the centre line turns too tightly for loops this wide") (a liña central xira demasiado pechada para bucles tan anchos): defina unha largura de bucle algo menor que a da canle.

En **Passes**, active **Arc turns at row ends** para arredondar as esquinas onde se unen as filas da rañura. **Arc radius = tool radius** é o axuste automático. Desmárqueo para introducir un **Arc radius**. Unha rañura dunha soa fila non ten ningún xiro que arredondar. En rañuras máis anchas, lea as notas da traxectoria para ver o material que deixa o redondeo.

En Planeado, 2D Contour e Rañura, os xiros en arco están desactivados por defecto. Un raio explícito debe ser como mínimo de 0.01 mm e como máximo igual ao raio da ferramenta.

Os campos A e B están na súa propia sección **Manual** na lapela Geometry; a largura da rañura e as filas de prolongación quedan fóra dela. Mentres a lapela Geometry está aberta na operación, sen nada seleccionado e con Properties visible, a xanela gráfica marca A e B con cruces e debuxa a liña entre eles. As marcas seguen cada edición antes de que escolla Apply. Só son de visualización; a edición confirmada é o cambio de parámetro que se pode desfacer.

**Comprobación da largura e da sobremedida ao editar:** ao cambiar **Slot width**, **Stock to leave** ou **Floor radius** compróbase se a ferramenta cabe no momento de confirmar a edición (na aplicación con **Apply** e a través de `edit_operation` de MCP), e o documento queda sen cambios se a ferramenta non cabe. O espazo dispoñible é `width - 2 * stock_to_leave`; permítese un corte pola liña central a toda a largura cando o diámetro da ferramenta é igual a ese espazo, e calquera ferramenta máis ancha rexéitase cunha mensaxe que a nomea (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, ou `no tool fits - make the stock to leave smaller` cando `width - 2 * stock_to_leave <= 0`). A edición de campos non relacionados, como os avances ou as alturas, nunha rañura estreita existente segue funcionando, de modo que as operacións antigas continúan sendo editables.

**Rexeitamentos habituais:** "slot is narrower than the tool" (a rañura é máis estreita que a ferramenta); "slot width must be positive" (a largura da rañura debe ser positiva); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (a ferramenta mide ... de largo e a rañura ...: escolla unha ferramenta de ... ou menos).

**Floor radius** crea unha rañura de fondo redondo (unha rañura de raio), cortada cunha fresa de punta esférica. Cero é un fondo plano. Bottom Z é o punto máis baixo do fondo redondo: a punta da esfera alcánzao na liña central, e o centro da esfera está un raio de esfera por riba del. Un raio de fondo igual ao raio da esfera dá unha pasada ao longo da liña central en cada profundidade. Un raio de fondo maior dá fileiras separadas como máximo o valor de **Stepover**. Unha fileira está sempre na liña central, e as fileiras dos dous lados son simétricas respecto a ela. Cada fileira córtase ata a profundidade onde a esfera toca o fondo, e a ferramenta levántase ata a altura de seguridade entre fileiras. Unha distancia lateral entre pasadas menor deixa cristas máis baixas no fondo. **Stock to leave** mantense nas paredes e no fondo redondo, medido perpendicularmente ao fondo.

Nos dous extremos, cada fileira avanza á súa profundidade completa ata a parede redonda do extremo. Polo tanto, a sección transversal redonda continúa ata a parede do extremo: o extremo do fondo non é unha forma de revolución (esférica). Use unha operación 3D se a peza precisa un extremo esférico.

Rexéitanse cunha mensaxe que nomea o caso: unha fresa de punta esférica nun fondo plano (as esquinas do fondo quedan sen cortar), unha fresa cilíndrica plana ou tórica nun fondo redondo, un raio de fondo menor que o raio da esfera, un raio de fondo menor que a metade do ancho da rañura, e unha rañura demasiado pouco profunda para o seu fondo redondo.

Con **Entry positions (pre-drilled)** activado, unha operación Slot penetra por un furado que un Drill (tradeado) anterior a ela no mesmo amarre demostra que está aberto; en caso contrario, mantense o método de entrada que pediu, e unha nota explica por que. Consulte [Entrada pretradeada](#pre-drilled-entry).

**Extend past A** e **Extend past B** prolongan a pasada máis alá de cada extremo, ao longo da lonxitude da rañura. Os valores deben ser finitos e non negativos. As extensións tamén pasan polas comprobacións da peza. Unha extensión que entre en material que se conserva bloquea o posprocesado.

## Trochoidal slot (rañura trocoidal)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vista superior de bucles solapados que progresan ao longo dunha rañura.](../../../operation-paths.svg#TrochoidalSlot)

**Para:** unha rañura máis ancha que a ferramenta, despexada con pequenas pasadas en bucle que manteñen pequena a parte da ferramenta en contacto co material. Escóllaa en vez de Slot en material duro ou cando un corte de rañurado a todo o ancho sobrecargaría a ferramenta.

**Xeometría:** introdúcese escribindo os valores, como na rañura (Slot).

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | A / B | (-20, 0) / (20, 0) |
| Xeometría | Largura da rañura | 16 |
| Xeometría | Anchura do bucle | Todo o espazo (o ancho menos a ferramenta) |
| Alturas | Profundidade de pasada | 5 |
| Pasadas | Paso cara adiante | 1 |
| Pasadas | Contacto máximo | 90 deg |
| Pasadas | Retorno | Microlift, altura 0.3 (ou Retract) |
| Pasadas | Raio de suavizado | 1 |
| Pasadas | A pasada comeza en | Auto (fixo) |
| Avances | Avance de retorno | 2 x o avance de corte |

En cada profundidade, a ferramenta abre un furado de entrada e corta bucles solapados ao longo da rañura. Un retorno Microlift volve percorrer o arco que acaba de cortar a un Z lixeiramente máis alto. O corte progresa nesta secuencia para que cada bucle comece desde material despexado polo corte anterior.

**O paso cara adiante máis longo.** Entre dous bucles queda unha pequena crista na parede, e o oco desde o furado de entrada ata o primeiro bucle é aínda máis ancho: nunha canle ancha é máis ancho que un raio de ferramenta. A operación rexeita un paso cara adiante cuxas cristas sexan máis altas que o 6.7 % do diámetro da ferramenta (0.67 mm para unha ferramenta de 10 mm) e indica o paso máis longo que serve. Un paso dun raio de ferramenta serve para unha canle estreita; unha canle ancha precisa un paso máis curto, e nunha canle moi ancha non serve ningún paso cara adiante: a mensaxe de rexeitamento indica unha ferramenta máis grande, ou unha operación Pocket ou Adaptive. O límite predeterminado de 90 graos para a parte da ferramenta en contacto co material acurta un paso máis longo. Unha nota indica a crista cando paga a pena un contorneado de acabado.

**Rexeitamentos habituais:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot"; "a loop width of ... leaves the channel"; "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)"; "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher".

<a id="slot-undercut"></a>

## Slot Undercut (socavado de rañura)

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Vista en sección da fresa baixando por fóra da parede, avanzando lateralmente por baixo do teito e volvendo saír.](../../../operation-paths.svg#SlotUndercut)

**Para:** a parte dunha rañura que é máis ancha abaixo que na boca: unha rañura en T, un chaveteiro, unha cola de milano, unha rañura redonda socavada. A cabeza da fresa é máis ancha que o seu colo, polo que non pode baixar á rañura desde arriba. Baixa por fóra da parede, entra lateralmente en avance na rañura á profundidade, corta alí todas as pasadas, sae en avance polo mesmo camiño e só entón se levanta.

**Ferramenta:** unha fresa para rañuras en T, para chaveteiros, de cola de milano ou de piruleta. Na lista gardada de ferramentas, o diámetro é o da cabeza, a lonxitude de corte é a altura da cabeza, e o diámetro e a lonxitude do mango son os do colo. O ángulo de punta dunha fresa de cola de milano é o ángulo entre a súa cara inferior e o seu flanco (60 para unha cola de milano de 60 graos). A lonxitude de corte dunha fresa de piruleta chega ata onde o colo sae da esfera.

**Xeometría:** introdúcese escribindo os valores. A e B son os extremos da liña central da rañura. Un abombamento 0 é unha rañura recta; calquera outro valor fai que a liña central sexa un arco de A a B (a tanxente dunha cuarta parte do seu ángulo, positiva en sentido antihorario).

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | A / B | (-20, 0) / (20, 0) |
| Xeometría | Abombamento | 0 (recta) |
| Xeometría | Ancho do socavado | 20 |
| Xeometría | Tramo de entrada | 15 |
| Xeometría | Ancho da rañura para o colo | 0 (nada por riba do colo) |
| Alturas | Bottom Z | o fondo do socavado (a punta da fresa) |
| Pasadas | Distancia lateral entre pasadas | 3 |

O ancho do socavado mídese no punto máis ancho da fresa: o bordo exterior dunha fresa para rañuras en T ou para chaveteiros, a esquina da punta dunha cola de milano, o ecuador dunha fresa de piruleta. A primeira pasada percorre a liña central. Cada par de pasadas posterior ensancha o socavado na distancia lateral entre pasadas.

**A distancia lateral máxima entre pasadas.** Slot Undercut rexeita unha distancia lateral que deixe unha franxa entre dúas pasadas. Unha fresa de ranuras en T ou de chaveteiros limpa a parte plana no seu fondo: o diámetro da súa cabeza menos dous raios da esquina, polo que unha fresa de 10 mm cun raio da esquina de 1 mm admite como máximo 8 mm. Unha fresa de rabo de andoriña limpa o extremo estreito da súa cabeza: unha de 20 mm e 60 graos cunha cabeza de 5 mm de altura admite como máximo 14.226 mm. Unha fresa lollipop admite como máximo o diámetro da súa bóla; a bóla deixa cristas no fondo, e unha nota indícaas cando son altas. Unha ranura demasiado estreita para unha franxa admite calquera distancia lateral.

O tramo de entrada é a distancia desde A, cara atrás ao longo da liña da rañura, ata o punto onde a fresa baixa e sobe. Poña ese punto fóra da peza en bruto, ou nun caixeado que cortase unha operación anterior.

Corte primeiro a rañura para o colo, cunha operación Slot, e indique o seu ancho como ancho da rañura para o colo. Unha cola de milano ou un chaveteiro abertos por arriba non precisan rañura para o colo.

**Comprobacións que reteñen o posprocesado:** un movemento en Z mentres hai material dentro ou por riba da cabeza da fresa ("moves the undercut cutter in Z with material in or over its head"); o colo ou o portaferramentas en material por riba da cabeza ("shank/ holder ... collides with the uncut stock"), que é o que provoca unha rañura para o colo ausente ou demasiado estreita; a cabeza ou o colo dentro da peza.

**Rexeitamentos habituais:** "entry slot ... mm is too narrow for the ... mm cutter neck"; "undercut width ... mm is narrower than the ... mm cutter head"; "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (a distancia lateral deixa franxas ás que a ferramenta non pode chegar); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter".

**Simulación:** a vista da peza en bruto resta da peza en bruto a forma real da cabeza e do colo, polo que o socavado se ve por baixo do seu teito. A comprobación do programa que se executa antes dun posprocesado le a peza en bruto desde arriba e deixa o material en bruto dun socavado tal como estaba; no seu lugar, son as comprobacións anteriores as que avalían o socavado.

## Trace (seguimento de curva)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vista superior dunha traxectoria pola liña central que segue unha cadea seleccionada.](../../../operation-paths.svg#Trace)

**Para:** levar o centro da ferramenta exactamente ao longo das arestas seleccionadas a unha profundidade: rañuras, liñas trazadas, corte ao longo dunha cadea. Non se aplica ningún desprazamento de ferramenta, polo que se pode usar calquera fresa ou unha ferramenta de cono.

**Seleccións:** cadeas de arestas, abertas ou pechadas. **Axustes:** Top Z, Bottom Z e Stepdown 5 en Heights, os avances en Feeds. Non ten a lapela Passes. **Rexeitamento habitual:** "empty trace region" cando non se selecciona nada utilizable.

Para marcar a peza en bruto sen unha peza 3D, coloque un bosquexo sobre a peza en bruto e seleccione o perfil, cadeas individuais ou unha capa. Trace e Engrave seguen cadeas abertas e pechadas e conservan os arcos circulares. A ferramenta levántase entre trazos separados. A verificación comproba a marca fronte á peza en bruto e pode bloquear o posprocesado se o corte non é seguro.

**Do not touch** en **Geometry > Boundary > Boundaries** protexe caras do modelo ou cadeas de arestas. Escolla **Pick protected**, remate a selección e prema **Apply**. Trace divide os percorridos de corte arredor dos elementos protexidos e comproba as entradas, os levantamentos e os movementos de unión rápidos fronte ao conxunto completo da ferramenta. **Clearance** engade separación; un corte completamente bloqueado rexéitase cunha mensaxe que o nomea. A mensaxe de rexeitamento nomea todos os elementos protexidos que a ferramenta toca, non só o primeiro, para que poida corrixilos todos nunha soa pasada. Non poña o mesmo elemento nas seleccións de mecanizado e de protección.

Trace admite un **Start point** e un **Exit point**, escritos en X e Y do modelo (as mesmas filas que en 2D Contour) ou definidos mediante `edit_operation` de MCP. O lazo máis próximo ao punto inicial séguese primeiro, desde o lugar onde o punto se atopa con el; o lazo máis próximo ao punto de saída séguese en último lugar, e detense onde o punto de saída se atopa con el. Unha selección só move os puntos de comezo dos lazos pechados e a orde dos lazos, polo que o corte é o mesmo que sen seleccións. Unha selección rexéitase, cunha mensaxe que a nomea, cando está fóra de alcance (a máis de 1.5 diámetros de ferramenta dun lazo), cando está á mesma distancia de dous lugares, cando un mesmo lazo pechado non pode conter tanto o comezo como a saída, e nun Trace inclinado ou nun seleccionado desde un bosquexo.

## Engrave (gravado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vista superior dunha traxectoria de gravado que segue a liña central da marcaxe.](../../../operation-paths.svg#Engrave)

**Para:** o mesmo percorrido pola liña central que Trace, con nome propio para gravar texto e marcas cunha fresa en V. Escolla Engrave cando o traballo consista en marcar, e Trace cando se trate dunha rañura funcional; a traxectoria é a mesma.

**Seleccións e axustes:** como en Trace.

**Do not touch** en **Geometry > Boundary > Boundaries** aplícase tamén a Gravado. Seleccione as caras do modelo ou as cadeas de arestas protexidas e defina **Clearance** como en Trace. A traxectoria deixa ocos arredor delas e mantén afastados os dentes, o mango e o portaferramentas, tamén nas entradas, nas elevacións e nas unións en avance rápido. Un corte sen espazo seguro rexéitase. Escolla **Apply** para confirmar as seleccións.

Gravado admite o **Start point** e o **Exit point** de Trace, co mesmo alcance de 1.5 diámetros de ferramenta e os mesmos rexeitamentos: o lazo máis próximo ao punto inicial córtase primeiro, desde onde o punto se atopa con el, e o lazo máis próximo ao punto de saída córtase en último lugar. Unha selección xunto con elementos **Do not touch**, nun Gravado de trazos de bosquexo ou nun Gravado inclinado (3+2) rexéitase cunha mensaxe que a nomea; non se descarta. Sen unha selección, a traxectoria non cambia.

<a id="typed-text"></a>

### Texto escrito

Para gravar un número de peza ou unha etiqueta, escríbao na páxina Engrave. Na lista **Source**, escolla **New text…**. Ábrese un formulario debaixo da fila Source: o texto, a altura das maiúsculas, o espazado entre letras, X e Y na peza en bruto e o ángulo. **Pick on stock** enche X e Y a partir dun punto da parte superior da peza en bruto. **Engrave this text** coloca o texto como un perfil na parte superior da peza en bruto e convérteo no Source desta operación, nun só paso de desfacer.

O formulario rexeita as mesmas entradas que a páxina Stock, e nomea cada unha delas: un texto baleiro, un carácter sen glifo (tamén as letras minúsculas), unha altura ou un espazado fóra dos límites, ou a falta de peza en bruto. Un texto rexeitado permanece no formulario para que o corrixa.

Cun texto escrito como Source, **Update text** cambia ese perfil nun só paso de desfacer. Unha nova posición é un desprazamento do perfil; un novo texto, altura ou espazado crea de novo o perfil co mesmo nome. O perfil é un perfil normal de peza en bruto: aparece en **Stock → Profiles**, e outra operación tamén pode usalo. Unha actualización cámbiao para cada operación que o usa, e estas deben xerarse de novo. **Close text** pecha o formulario; **Edit text** ábreo outra vez. O formulario coñece os valores dun texto creado nesta sesión; despois de abrir de novo un proxecto, escolla **New text…** para crear un novo.

## V-Carve

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vista superior da punta da fresa en V seguindo a liña central dun contorno seleccionado.](../../../operation-paths.svg#VCarve)

**Para:** tallar letras, logotipos e outras formas pechadas co cono dunha fresa en V. A punta segue a liña central de cada contorno seleccionado e afonda tanto como ancha é a forma nese lugar, de xeito que o cono toca as dúas paredes á vez. Escolla esta operación en lugar de Gravado cando a forma teña anchura, e non só un trazo.

A liña central é o **eixe medial**: os centros dos círculos que caben dentro do contorno e tocan as súas paredes. O seu raio local e o ángulo incluído da fresa en V determinan a profundidade da punta por debaixo de Top Z. Por exemplo, unha fresa en V de 90 graos nun trazo recto de 2 mm de ancho necesita arredor de 1 mm de profundidade (a traxectoria conserva unha pequena sobremedida na parede); un trazo máis estreito sobe cara á superficie. **Bottom Z** en **Heights** limita esa profundidade. Se Bottom Z está só 0.5 mm por debaixo de Top Z, este trazo conserva un fondo sen limpar a menos que **Flat clearing** en **Passes** estea activado. Seleccione contornos pechados e unha fresa en V; os rexeitamentos pola ferramenta e pola altura que falta, máis abaixo, nomean o que se debe corrixir.

**Ferramenta:** unha fresa de chafranar (fresa en V). O ángulo da súa punta determina o cono, e a lonxitude dos seus dentes debe cubrir o corte máis profundo.

**Seleccións:** contornos pechados. A fresa en V corta dentro deles.

Cun modelo completo como orixe, a fresa en V corta dentro do contorno que o modelo ten en Top Z. Use para isto un modelo só das letras, con cada burato dunha letra (como nun O) aberto ata o fondo do modelo. Unha peza que ten as letras gravadas, ou que ten unha cara plana máis baixa a carón do contorno, rexéitase: o gravado cortaría a súa cara superior acabada. Escolla no seu lugar as arestas do gravado.

Coa peza en bruto como orixe, a fresa en V corta dentro do contorno da peza en bruto. Unha peza en bruto que contén unha peza así rexéitase tamén, cando o gravado é o bastante fondo para chegar á peza. O mesmo ocorre cunha peza cunha cara inclinada ou redonda por riba de Bottom. A mensaxe nomea a peza. Para gravar só o material en bruto por riba da peza, poña Bottom por riba da peza.

Unha selección na peza en bruto, por exemplo a súa cara superior, segue a mesma regra cando a área escollida cobre a cara superior dunha peza así, tamén dunha peza escollida a carón da peza en bruto. As arestas do gravado, e o fondo arredor das letras en relevo, grávanse. Poña Bottom no fondo do gravado, ou no fondo arredor das letras: un Bottom máis fondo rexéitase. A fresa en V tamén debe seguir as paredes do gravado. Cando unha parede é máis tendida que o flanco da fresa en V, ou cando hai unha cara empinada no rebaixe escollido, o V-Carve rexéitase e a mensaxe dá a profundidade do corte. Unha fresa en V cun ángulo maior pode seguir unha parede máis tendida. Onde dúas paredes se xuntan nunha esquina da peza que apunta cara ao interior do gravado, deben ser máis empinadas que o flanco. Poña Top á altura da peza a carón do contorno escollido: cando a peza é máis alta que Top alí, o flanco da fresa en V córtaa, e o V-Carve rexéitase.

A malla do modelo, ou dunha peza na peza en bruto, debe mostrar cal dos seus lados é o exterior. Un corpo con facetas orientadas nos dous sentidos, ou cunha casca aberta, rexéitase, porque se pode pasar por alto un gravado nel. Un oco na malla máis ancho que 0.005 mm forma unha casca aberta. Un modelo cun espazo oco pechado por riba de Bottom tamén se rexeita. Repare a malla ou exporte o modelo de novo, ou escolla as arestas do gravado. O mesmo ocorre cunha selección na peza en bruto que cubra a cara superior dunha peza así.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Top Z | a parte superior do modelo (a profundidade inicial) |
| Alturas | Bottom Z | 2 por debaixo de Top Z (a profundidade máxima da punta) |
| Alturas | Profundidade de pasada | 5 |
| Pasadas | Flat clearing | desactivado |
| Pasadas | Floor stepover | 0.25 (só se mostra con flat clearing activado) |

Onde a forma é máis ancha que o cono á profundidade máxima, a punta detense en Bottom Z. Flat clearing corta entón ese fondo en plano co paso lateral do fondo; se está desactivado, as zonas anchas conservan o material que o cono non alcanza.

**O maior paso lateral no fondo.** Flat clearing rexeita un paso lateral no fondo que poida deixar un nervio coa profundidade completa. O límite é a metade da anchura que corta o cono á profundidade máxima: unha fresa en V de 90 graos a 2 mm de profundidade admite como máximo 1.990 mm. A punta aguzada deixa pequenas crestas en cada paso lateral; unha nota noméaas cando son altas.

**Rexeitamentos habituais:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve corta co cono dunha fresa en V: necesita unha ferramenta deste tipo); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (os labios do cono non chegan á profundidade máxima deste corte); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (a distancia lateral entre pasadas no fondo deixa franxas ás que a ferramenta non pode chegar); "V-Carve needs Top of Part Z: set the height" (falta a altura Z da parte superior da peza: defínaa); "this model has a flat floor ... mm under Top beside that outline"; "this model closes a hole of that outline under Top"; "the model has a body with facets that are wound both ways", "with an open shell", "with an edge that more than two facets share", "with no volume" ou "that is wound inside-out" (tamén un espazo oco pechado por riba de Bottom of Part Z: poña Bottom por riba del); "the picked recess has a steep finished face that the V-bit cannot follow"; "this part stands over Top of Part Z beside the picked area".

<a id="2d-chamfer"></a>

## 2D Chamfer (chafrán)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Vista en sección do cono da ferramenta de chafrán apoiado ao longo da cara do chafrán.](../../../operation-paths.svg#Chamfer2D)

**Para:** matar unha aresta superior cunha fresa de chafranar nunha soa pasada: o cono da ferramenta apóiase na cara do chafrán. Escolla esta operación en lugar de Rebarbar para un chafrán dunha anchura indicada en arestas 2D.

**Seleccións:** as arestas ou as caras cuxa aresta superior recibe o chafrán. Necesita unha ferramenta de cono (de chafrán) cuxo cono coincida co ángulo.

Unha operación 2D Chamfer vertical en lazos pechados cun desprazamento da punta de cero admite un **Start point** e un **Exit point**, na páxina da operación e mediante MCP. Cada lazo córtase aínda nun circuíto completo no seu propio sentido, con entrada e saída no punto de unión seleccionado. Cando as dúas seleccións caen en lazos distintos, o lazo de comezo córtase primeiro e o lazo de saída en último lugar. Dúas posicións separadas nun mesmo lazo, os percorridos abertos ou mixtos, a entrada desde bosquexo, unha ferramenta inclinada e un desprazamento da punta rexéitanse cunha mensaxe que os nomea.

Nun amarre vertical con peza en bruto, un perfil DXF colocado ou cadeas de bosquexo pechadas seleccionadas poden gobernar a operación sen un modelo de peza. **Auto** interpreta o aniñamento dentro de cada perfil: os lazos exteriores son arestas de saíntes e os furados son arestas de furado. **Inside** e **Outside** usan o lado do material especificado. Cada cadea seleccionada debe estar pechada e conservar unha rexión non baleira na grella de 0.000001 mm. Unha cadea aberta ou colapsada pola grella fai que se rexeite toda a selección, cunha mensaxe que nomea a cadea, en vez de desaparecer sen aviso ao lado doutra cadea.

Un bosquexo non dá permiso para cortar unha peza que se debe conservar. Aplícanse as comprobacións existentes de cono, alcance, desprazamento da punta, distancia de seguridade e posprocesado. As cadeas circulares de bosquexo usan un axuste de arcos en XY limitado pola tolerancia e poden posprocesarse como G2/G3; os lados rectos seguen sendo lineais. Antes de xerar calquera traxectoria, compróbase cada par seleccionado con todos os desprazamentos da punta e lados do material. As cadeas coincidentes, os límites mostreados en conflito e as cadeas contidas que comparten unha aresta rexéitanse cunha mensaxe que nomea as dúas. Escoller outro lado non evita a comprobación.

A comprobación usa os contornos mostreados e redondeados á grella, non as relacións exactas entre as curvas orixinais. Un límite conexo que nalgún lugar está estritamente fóra doutra rexión e noutro lugar está dentro dela a unha distancia maior que a marxe admitida para o par rexéitase, aínda que a limpeza booleana perda a súa delgada área recortada. Tamén se aplican as comprobacións existentes de profundidade de intersección e de penetración cara ao interior. Unha aritmética de grella comprobada que non sexa válida ou que desborde rexéitase cunha mensaxe que a nomea.

A marxe admitida para o par suma os erros de corda reais de ambas as cadeas, as reservas aritméticas de colocación e 0.000016 mm polos efectos da grella. O erro de corda solicitado é de 0.0001 a 0.0005 mm, pero o máximo de 1,024 (mil vinte e catro) pasos pode facer que o erro real dun arco grande sexa maior. Cunha tolerancia de 0.01, dous círculos R4 iguais teñen unha marxe admitida de arredor de 0.001012884 mm; dous círculos R200 iguais, de arredor de 0.001898476 mm. Algúns cruzamentos menores que a marxe seguen aceptándose; non se detectan todos os solapamentos.

O contacto e o aniñamento estrito non se aceptan en todos os casos. En particular:

- Os círculos R4 que se solapan 0.0001 mm poden ter mostraxes separadas e posprocesarse.
- Unha forma debuxada dentro doutra, tocándoa ou cun oco minúsculo, pode rexeitarse cando a mostraxe de calquera tipo de curva admitido en segmentos rectos fai que os contornos se crucen antes do arredondamento á grade. Cunha tolerancia de 0.01 mm, R4 en `(0,0)` e R2 en `(1.19994,1.59992)` teñen un oco debuxado de 0.0001 mm, pero os seus contornos mostreados crúzanse e rexéitanse. Non se promete ningún oco máximo nin se garante que calquera oco maior funcione; as curvas grandes no límite de 1,024 pasos (mil vinte e catro) poden ter erros de mostraxe maiores.
- Os contactos reais minúsculos entre arestas rectas poden arredondarse a límites coincidentes da grade e rexeitarse.
- Unha forma de lados rectos, **tal como está debuxada**, pode tocar outra desde dentro ou ter un oco positivo menor ca a grade e, despois do arredondamento, quedar parcialmente fóra. Se ese mesmo contorno conectado penetra cara a dentro máis ca a marxe permitida, rexéitase. Un oco debuxado pequeno pode perderse; non se indica cal é exactamente o maior oco que se pode perder nin se dá garantía para todos os contactos ou formas aniñadas. Isto refírese ao arredondamento á grade, á parte da mostraxe de curvas. Este límite de arredondamento non provoca novos rexeitamentos de contactos só exteriores nin dunha forma mostreada que segue dentro despois do arredondamento.

Os casos de control de grade con parede recta, con aresta inclinada que permanece dentro, con formas separadas e con formas aniñadas poden xerarse e posprocesarse. Os casos de control de arco e parede inclinada tamén se posprocesan coa tolerancia de unión predeterminada e con 0.00001 mm. Un caso de control de círculos con contacto interior na dirección dun eixe xérase, pero o aviso existente "cross in XY at shared depth" (crúzanse en XY a unha profundidade compartida) bloquea o seu posprocesamento. Un caso inclinado interior fóra da grade e un contacto interior de círculos nunha dirección non mostreada rexéitanse. Estes son casos de control concretos, non unha promesa para todos os debuxos que encaixen na mesma descrición xeral. Revise o rexeitamento cos nomes indicados e o movemento xerado; a xeración por si soa non garante que se permita posprocesar.

Cun desprazamento da punta distinto de cero, un percorrido desprazado que se solapa cun percorrido veciño seleccionado tamén se rexeita indicando o nome da cadea; a marxe de mostraxe non relaxa a comprobación de distancia de seguridade existente. A proba existente da banda de desprazamento tamén ten un límite de grade: un solapamento ou un oco entre bandas menor ca a grade pode desaparecer no arredondamento. Para paredes en X=0 e X=2 e un raio mínimo do cono de 1.0000002 mm, un solapamento ideal de bandas de 0.0000004 mm queda por debaixo desa grade. A nova comprobación da selección non cambia este límite existente. Manteña os axustes de **Boundary** nos seus valores predeterminados: o cono dun chafrán apóiase na parede seleccionada, polo que o seu percorrido non se pode desprazar nin recortar. Este rexeitamento existente aplícase por igual ás orixes de modelo e de bosquexo; no seu lugar, seleccione outras cadeas.

A través de MCP, indique o nome do perfil como orixe de `add_operation`, ou use `list_features` e `set_operation_geometry` para seleccionar os ID das súas cadeas ou capas. O lado e a dirección seguen sendo parámetros da operación. Xere e verifique antes de posprocesar. Ao gardar e volver abrir consérvanse as cadeas seleccionadas e a traxectoria. O novo compoñente do selo, exclusivo do chafrán de bosquexo, fai que as traxectorias gardadas por compilacións de PR anteriores queden desactualizadas, de xeito que unha traxectoria antiga con solapamentos non pode posprocesarse só porque as súas entradas non cambiaron. Rexenérea coas novas comprobacións da selección. O chafrán de bosquexo tamén calcula unha vez a pegada da xeometría primitiva exacta de cada debuxo usado. Substituír un debuxo por outro co mesmo nome xa non pode deixar a traxectoria antiga como actual só porque os ID das súas cadeas non cambiaron. Editar calquera outra parte dese mesmo debuxo tamén pode deixar a operación desactualizada; rexenérea. Os ID das cadeas usados para a selección mantéñense estables. Os selos do chafrán de modelo, do desbarbado (desbarbar a peza) e das demais operacións non cambian.

Para facer o chafrán só nunha parte dun bucle de arestas dun modelo sólido, seleccione unha ou máis cadeas abertas. As seleccións conectadas forman un só tramo. As cadeas separadas forman tramos separados. A fresa entra e sae de cada tramo polo lado libre de material. Cada tramo necesita unha parede do modelo á profundidade do chafrán. Cando **Top of Part Z** queda por riba da aresta seleccionada e non se atopa ningunha parede á profundidade do chafrán medida cara abaixo desde ese valor Z, o tramo le no seu lugar a parede xusto por debaixo da aresta seleccionada, e o cono traballa desde a altura da propia aresta. Un tramo sen parede en ningún dos dous sitios rexéitase: "the selected open chamfer edge has no model wall at the programmed chamfer depth" (a aresta aberta seleccionada non ten parede do modelo á profundidade de chafrán programada). Para as cadeas abertas, deixe desactivados os axustes de **Boundary** que dan forma á área.

**Do not touch**, na lapela Geometry, protexe caras do modelo ou cadeas de arestas fronte á operación de chafrán 2D Chamfer. Escolla **Pick protected**, seleccione os elementos e prema **Apply**. **Clearance** engade separación. Os demais axustes de Boundary seguen sen aplicarse. O percorrido do cono é a aresta seleccionada, polo que non se despraza nin se recorta arredor dun elemento. Cada corte, penetración e movemento de unión compróbase contra a ferramenta enteira: o cono, os dentes por riba del, o mango e o portaferramentas. O cono lese como un cono, non como o cilindro que o envolve. Nun amarre vertical, os movementos de unión en rápido pasan por riba dos elementos protexidos. Un percorrido que aínda así se achegue máis ca a distancia de seguridade rexéitase indicando o nome (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) e non se posprocesa nada. Seleccione cadeas abertas para facer o chafrán só nas arestas que se manteñen afastadas. Unha cara da propia aresta achafranada non se pode protexer: o cono córtaa, e o rexeitamento indica o seu nome.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Largura do chafrán | 0.8 |
| Xeometría | Ángulo do chafrán | 45° |
| Xeometría | Lado | Auto |
| Xeometría | Tolerancia | 0.01 |

O fondo non se define: resulta da largura e do ángulo. Non ten lapela Passes (pasadas).

**Rexeitamentos habituais:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (o chafrán apoia a súa cara nun cono; necesita unha fresa para facer chafráns); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees" (o ángulo do cono da ferramenta non corresponde ao do chafrán); "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (o dente do cono non chega á profundidade á que está esta cara).

Nunha pasada pechada desde unha orixe de modelo, a operación de chafrán 2D Chamfer escribe arcos con interpolación circular (G2/G3) onde o axuste se mantén dentro da tolerancia.

## Circular

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vista superior de pasadas concéntricas que baleiran un caixeado circular.](../../../operation-paths.svg#Circular)

**Para:** un caixeado redondo cun centro e un raio dados, cortado en aneis, cun fondo plano ou abovedado (**Vault - dome floor**). Escóllao en lugar de Pocket cando o círculo sexa unha cota, non unha cara do modelo.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Centro X / Centro Y | 0 / 0 |
| Xeometría | Raio | 25 |
| Xeometría | Bóveda - fondo abovedado | desactivado |
| Pasadas | Distancia lateral entre pasadas / Material en exceso | 3 / 0 |
| Alturas | Profundidade de pasada | 5 |
| Lead in / Lead out | Entrada | Plunge, raio da hélice 1 |

Unha operación Circular plana corta todos os aneis dun nivel nun só percorrido á profundidade, cunha entrada por nivel, no primeiro anel da orde de **Pass starts at**. O movemento de unión dun anel ao seguinte é un avance radial no plano de corte, demostrado libre pola regra dos aneis, polo que a ferramenta non sobe nin volve entrar en cada anel. Cando non se pode demostrar que un movemento de unión está libre, a ferramenta levántase, e unha nota na traxectoria indica o motivo. Os raios dos aneis e os arcos de cada anel non cambian.

Unha operación Circular plana admite un punto de comezo e un punto de saída (na lapela Geometry, ou cun clic na área gráfica). Cada punto lese como unha semirrecta desde o centro do círculo; só contan as súas coordenadas X e Y. O primeiro anel da orde de **Pass starts at** comeza na semirrecta de comezo, e cada anel seguinte comeza na semirrecta oposta. No último nivel, o último anel corta unha volta completa e despois continúa, na dirección de corte, ata a semirrecta de saída. Un punto no centro, fóra do círculo, nunha operación Circular con bóveda ou nunha operación Circular inclinada rexéitase, e a mensaxe de rexeitamento noméao. Se non se define ningún punto, a traxectoria non cambia.

Cun movemento de saída **Perpendicular**, o último anel de cada nivel abandona a parede co avance de corte, en liña recta cara ao centro do círculo, antes de que a ferramenta se levante. Un anel demasiado pequeno para o movemento de saída non ten espazo para saír de lado: nese caso, a ferramenta avanza en vertical cara arriba fóra do seu propio corte, e a traxectoria indícao. Se non se define ningún movemento de saída, a traxectoria non cambia.

Un movemento de unión levantado volve baixar coa rampla (Ramp) ou a hélice (Helix) que escollese. Cando iso non é posible, a ferramenta penetra en vertical no seu lugar. Se esa penetración entra nunha columna que ningún corte anterior baleirou, a traxectoria avisa con `EntryStandIn` (contando cada unha destas penetracións), e a nota di "plunged into material at the plunge feed" (penetrou no material co avance de penetración). O aviso é só informativo: o posprocesamento non se bloquea. Unha ferramenta sen corte no centro nunca fai esa penetración; os seus movementos de unión levantados volven baixar en hélice. Un centro que está fóra da grade de micrómetros por unha fracción de micrómetro une os seus aneis no plano coma calquera outro.

Un fondo **Vault** mantén a orde anel por anel: cada anel ten a súa propia serie de profundidades, e a operación Circular sobe en vertical ata o plano **Clearance** definido en **Heights**, cruza alí e entra no seguinte anel. Por exemplo, con Top Z 0 e Clearance Z 10 mm, o traslado entre aneis da bóveda cruza en Z 10 mesmo cando os aneis cortan por debaixo de Z 0. Un "clearance plane below the first cut level" (plano de seguridade por debaixo do primeiro nivel de corte) rexéitase; suba Clearance antes de xerar.

**Rexeitamentos habituais:** "circle radius must be positive" (o raio do círculo debe ser positivo); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (a distancia lateral entre pasadas non debe superar o raio da fresa; o último anel podería deixar un núcleo sen cortar).

## Thread (rosca)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vista do percorrido helicoidal da ferramenta arredor dunha rosca interior.](../../../operation-paths.svg#Thread)

**Para:** o fresado dunha rosca interior cunha fresa helicoidal para tallar roscas. Escóllaa en lugar dun ciclo de roscado con macho para roscas grandes, materiais duros ou unha máquina sen fuso para roscado ríxido. O paso vén dado pola ferramenta.

**Seleccións:** furados, localizados con **Detect holes**. Ferramenta: unha fresa para tallar roscas (unha ferramenta de tipo macho que leva o paso).

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Bottom Z | o fondo propio de cada furado (substitución opcional) |
| Pasadas | Penetración radial por pasada | 0.1 |
| Avances | Fresado en concordancia | activado (rosca á dereita) |

**Unha rosca situada debaixo dun avelanado cilíndrico** córtase desde o fondo do avelanado cara abaixo, no furado máis estreito que hai debaixo del. Tres casos rexéitanse cunha mensaxe que indica as coordenadas X Y do furado: un furado que non continúa sen interrupción ata o fondo da rosca ("thread milling cuts only a bore it can see"); unha rosca que se mete dentro do chanzo, onde o furado estreito ten menos dun paso de profundidade por riba do fondo da rosca; e un chanzo que queda dentro do diámetro maior da rosca, onde os dentes da fresa o cortarían.

**Un furado pasante** róscase ata a súa saída. A fresa pasa máis alá da saída na medida do **Break-through** (lapela Heights). O valor predeterminado é un paso, ou un cuarto do avance da rosca por volta nunha rosca con máis de 4 entradas, porque o arco de entrada sobe un cuarto do avance da rosca por volta antes de que comece a rosca. Se indica un break-through máis curto que esa subida, a operación ten unha nota que di canto do furado na súa saída queda sen rosca. A fresa necesita ese espazo libre por debaixo da peza.

**Rexeitamentos habituais:** "thread milling needs at least one hole" (o fresado de roscas precisa polo menos un furado); "a thread mill needs a positive pitch to time its helix against" (unha fresa de roscar precisa un paso positivo para sincronizar a súa hélice); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (a penetración debe estar entre cero e a profundidade de rosca que corresponde a este paso); "the thread at (...) reaches into the step ..." (a rosca métese dentro do chanzo); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (o chanzo que está sobre a rosca queda dentro do seu diámetro maior).

## Drill (tradeado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vista lateral dunha carreira de tradeado axial e da retirada.](../../../operation-paths.svg#Drill)

**Para:** tradear, facer puntos de centrado, roscar con macho e mandrinar con ciclos fixos. **Detect holes** enche a lista de furados a partir do modelo; unha operación de tradeado nova comeza baleira e rexeita xerar ata que ten furados.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Plano R (aquí comeza o avance) (`top_z` en MCP) | parte superior do modelo + 2 mm |
| Alturas | Bottom Z | o fondo propio de cada furado; **Override the hole floors** para fixar un |
| Pasadas | Ciclo | Auto: decide a ferramenta (un macho rosca, unha barra para mandrinar mandrina, unha broca elixe segundo a profundidade no material respecto do seu diámetro); ou Spot, Drill, Peck, Tap (rigid), Bore, Back bore, Tap (floating holder), Ream, Fine bore, Deep peck (full retract), Tap (rigid, chip break) |
| Pasadas | Profundidade de cada paso de tradeado | Auto (segundo o ciclo) |
| Pasadas | Pausa no fondo | 0 s |

Ferramentas: broca, macho ou barra para mandrinar.

En MCP (`add_operation`, `edit_operation` e `list_operation_types`), `top_z` é o plano R dos ciclos de tradeado: a altura onde remata o movemento rápido e comeza o movemento en avance, non a boca do furado. Nunha operación de tradeado nova, `top_z` toma por defecto 2 mm por riba da parte superior do modelo, para que a ferramenta se aproxime sen tocar a cara e o macho teña percorrido de entrada. Se coloca o plano R na parte superior dun furado, CamCraft segue a xerar e posprocesar a operación, e engade unha nota (`R plane on hole top:`) para avisar de que non hai folgo de aproximación nin percorrido de entrada para o macho.

Auto mide a profundidade de cada furado desde a súa boca, non desde o plano R. O espazo baleiro entre o plano R e o furado non conta. Unha broca usa o ciclo Drill (`G81`) ata un diámetro de profundidade en material, o ciclo Peck con rotura de labra (`G73`) ata catro diámetros, e o tradeado por pasos con retirada completa (`G83`) a partir de aí. Elixa **Deep peck (full retract)** para obter `G83` en calquera furado, por exemplo nun material pegañento que compacta as labras.

Elixa **Tap (rigid, chip break)** (`chip_break_tap` en MCP) para un macho que deba romper a labra nun furado profundo ou nun material de labra longa e fibrosa. O macho corta unha **Peck depth**, retrocede para saír da rosca e continúa cortando. Isto só é seguro nun control que manteña sincronizados o fuso e o avance mentres o macho retrocede. Por iso nunca é automático e precisa que se introduza unha profundidade de paso: Auto rexéitase cunha mensaxe que o nomea. Só o posprocesador Fanuc o escribe, como `Q` en `G84` despois de `M29 S`, e unicamente coa súa opción **Rigid tap M29 before G84** activada. Calquera outro posprocesador rexeita a operación, nomeándoa, e non escribe ningún ficheiro. O control decide canto retrocede cada vez (unha distancia curta ou ata o plano R; bit 5 do parámetro 5200 de Fanuc). A traxectoria da ferramenta e a simulación amosan cada retroceso ata o plano R, que é o máis longo dos dous.

O tradeado rexeita, nomeándoo, un valor non finito de altura de salto, fondo, paso de tradeado ou fondo resolto, antes de planificar os pasos. Un Cross Drill tamén comproba contra o raio da peza en bruto cada movemento rápido que enlaza co avance, e rexeita un movemento rápido que cruce o fuso ou que coloque o bordo da broca dentro do raio da peza en bruto.

Os buratos transversais son traballo de ferramentas rotativas con motor (live tooling): precisan un torno ou unha máquina que fresa e tornea (mill-turn) cun portaferramentas xiratorio. Nunha máquina que sexa fresadora, plasma, chorro de auga, láser, electroerosión por fío ou electroerosión por penetración, **Generate** rexeita un Cross Drill, nomeándoo ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). Nunha fresadora, **Detect holes** omite un furado radial e di onde está e que facer: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it".

Un furado transversal ao eixe da peza pode usar un modelo de fidelidade reducida cando o erro da súa malla deixa unha tolerancia de verificación positiva. CamCraft aumenta a distancia de separación, a entrada, o alcance e o folgo do portaferramentas requiridos para ter en conta ese erro. Tamén endurece as comprobacións da peza e dos movementos rápidos radiais. Se o erro consome toda a tolerancia, importe o modelo de novo cun límite de facetas STEP máis alto.

O ciclo **Bore** (un mandrinado expandido: entrada en avance e despois saída en rápido) precisa parar o fuso antes da retirada. Heidenhain, TinyG e Carvera non poden facelo, así que o rexeitan, con pausa ou sen ela: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". O tradeado ordinario segue dispoñible nesos posprocesadores. Elixa outro posprocesador ou outro ciclo.

A detección de furados mantén separados os furados coaxiais de placas distintas. Dous furados aliñados a través dunha cavidade pechada (unha parede máis ancha que as paredes a cada lado dela, de modo que ningunha ferramenta recta chega a ela desde ningún dos extremos) son dous furados, cada un cego na cavidade, e non un único furado pasante escalonado que atravesa o baleiro.

En Drill, Bore e Thread, cada grupo Start point e Exit point ten un botón **Pick**: ao premer nun furado escríbese o centro dese furado. Ao premer onde non hai furado non se escribe nada, e a liña de estado indícao. Unha operación de tradeado que rosca con macho (**Tap (rigid)**, **Tap (floating holder)**, ou Auto cun macho) rexeita un furado que nada tradeou. CamCraft le o material en bruto dentro do círculo menor da rosca desde arriba ata o punto máis baixo do macho, e o material que deixan as operacións anteriores do amarre onde o material en bruto estorba. Un furado que aínda está pechado rexéitase cunha mensaxe que o identifica, coa súa posición, a altura que estorba e o diámetro menor que hai que tradear: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap". Se antes non se corta nada, ou se hai antes un programa que non se pode ler, o furado cóntase como non aberto. Un amarre sen material en bruto nunca se considera baleiro, así que só o programa anterior pode abrir o furado nel. Mover a operación de tradeado despois do macho marca a operación de roscado con macho como desactualizada.

As operacións de tradeado, Bore e Thread xa non informan dun corte non desexado (gouge) en cada movemento cando un furado cego ten un fondo delgado que está sobre unha abertura inferior e a ferramenta cabe no furado. O fondo delgado xa non fai que a abertura de abaixo apareza como unha parede do furado. Unha parede que está dentro do furado, como a cara plana dun furado en D, ou un furado do modelo máis estreito que o declarado, aínda bloquea o posprocesado.

**Rexeitamentos habituais:** "no holes to drill" (non hai furados que tradear); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (a punta atopa aceiro pasada a boca, antes dos mm pedidos; axuste a profundidade e o tamaño ao modelo); "tap leaves no thread core" (o macho non deixa núcleo de rosca); un macho nun furado que non está tradeado.

## Bore (mandrinado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vista da interpolación circular dentro dun furado.](../../../operation-paths.svg#Bore)

**Para:** baleirar e acabar un furado cunha fresa cilíndrica menor que o furado. A estratexia **Rings** corta furados anchos en aneis concéntricos, nivel a nivel: en cada nivel a ferramenta penetra no centro, varridos radiais abren cada banda anular e o último anel fai o acabado da parede. A estratexia **Helical** corta un avelanado cilíndrico ou un furado de ata o dobre do diámetro da ferramenta sen penetración recta (véxase abaixo). Elixa Bore en vez dun ciclo de mandrinado de Drill cando non haxa unha barra para mandrinar do tamaño axeitado.

**Selección:** furados, atopados con **Detect holes**.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Profundidade de pasada (paso da hélice en Helical) | 5 |
| Alturas | Bottom Z | o fondo propio de cada furado |
| Pasadas | Estratexia | Rings (nivel a nivel) |
| Pasadas | Pasada de acabado repetida á mesma profundidade (spring pass; só en Helical) | desactivado |
| Pasadas | A pasada comeza en (só en Rings) | Auto |
| Pasadas | Material a deixar | 0 |
| Pasadas | Tolerancia | 0.01 |

**Pass starts at** fixa a orde dos aneis en cada nivel. **Auto** corta desde o centro cara a fóra e remata na parede. Un furado non ten parede interior, así que **Inside** dá a mesma orde. **Outside** corta primeiro o anel da parede e despois avanza cara ao centro. Cada nivel segue a comezar coa penetración no centro.

**Rexeitamentos habituais:** "boring needs at least one hole" (o mandrinado precisa polo menos un furado); "clearance plane below a hole entry" (o plano de seguridade está por debaixo da entrada dun furado).

Nun furado cego, a separación entre aneis usa o alcance da fresa no fondo, de modo que unha fresa tórica non deixa unha crista interior no fondo. Os furados pequenos conservan un só anel cando as súas bandas no fondo se tocan. Un plan que precise máis de 4,096 (catro mil noventa e seis) aneis rexéitase antes da xeración; revise os tamaños do furado e da ferramenta.

A páxina Bore ten un grupo **Entry**: penetración (o valor predeterminado), **Ramp** ou **Helix**. Os ángulos de rampla e de hélice da aproximación limitan cada descenso. Unha entrada en rampla ou en hélice funciona ata en furados só 0.025 mm máis anchos ca a ferramenta. Unha entrada Arc rexéitase cunha mensaxe que a nomea.

Unha entrada **Ramp** de Bore avanza en zigzag ao longo do primeiro varrido radial. Un ángulo de entrada sen definir significa 3 graos. Un ángulo de unión separado non a fai máis empinada. Se o varrido é demasiado curto, a traxectoria indica que substitúe a entrada en rampla por unha penetración co avance de penetración; o descenso de volta a un anel tamén se indica nas notas de entrada.

### Estratexia Helical

Axuste **Strategy** a **Helical** na lapela Passes. En cada furado, a ferramenta móvese sobre o furado á altura de seguridade e baixa ata a altura de penetración por riba do material. Despois corta unha hélice continua co fío da fresa sobre a parede acabada, desde alí ata o fondo do furado. No fondo fai un círculo plano completo para eliminar o chanzo da rampla. Despois afástase da parede cara ao centro e retráese. **Spring pass** engade un segundo círculo no fondo sen profundidade adicional. Nun furado pasante, a hélice continúa máis alá do fondo a distancia de sobrepaso (break-through).

A lapela Heights chama **Helix pitch** á profundidade de pasada: o descenso en cada volta da hélice. **Climb milling** na lapela Feeds define o sentido (o fresado en concordancia é antihorario, G3). A hélice usa o avance de rampla da lapela Lead-in cando define un, ou, se non, o avance de corte. Cando o límite **Engagement** da lapela Lead-in está activado, o avance da hélice e o avance do primeiro círculo do fondo axústanse ao límite, e as notas da traxectoria indícano. A pasada de acabado repetida mantén o avance de corte. Os movementos de unión entre niveis da lapela Lead-in non se aplican, porque a hélice non ten niveis.

Unha soa hélice limpa o fondo unicamente cando o bordo interior da fresa chega ao centro. Cunha fresa cilíndrica plana, o furado máis grande é o dobre do diámetro da ferramenta (máis o dobre do material a deixar): unha fresa cilíndrica de Ø6 corta furados de ata Ø12. **Detect holes** omite un furado máis ancho e indica cal é. Use a estratexia Rings ou unha ferramenta máis grande para ese furado.

Unha fresa sen corte no centro ten un núcleo sen cortar no seu eixe (un cuarto do seu diámetro, a mesma regra ca para unha penetración). A hélice só corta o eixe do furado cando o círculo da parede queda polo menos a esa distancia del, polo que o furado máis pequeno para unha fresa así é o seu diámetro máis a metade do seu diámetro (máis o dobre do material a deixar): Ø9 cunha fresa cilíndrica de Ø6. Unha ferramenta con corte no centro non ten ese límite.

**Pass starts at** non se aplica á estratexia Helical, porque cunha hélice por furado non hai orde de aneis. Déixeo en **Auto**.

Exemplo: un avellanado cilíndrico M6, de Ø11 x 7 de profundidade, cunha fresa cilíndrica plana de Ø6 e un paso de hélice de 1 mm. A ferramenta comeza a hélice 2 mm por riba do material (a altura de penetración predeterminada) e dá nove voltas ata o fondo. Despois corta un círculo no fondo.

**Rexeitamentos de Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor"; "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (o valor redondéase á baixa, polo que pode escribilo tal como se mostra). Unha hélice cunha inclinación de máis de 15 graos aseméllase a unha penetración. Isto ocorre nun furado só un pouco máis ancho ca a ferramenta. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting"; "Pass starts at ... is not available with the Helical strategy".

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
