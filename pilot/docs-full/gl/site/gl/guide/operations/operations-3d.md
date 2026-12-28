+++
title = "Operacións de fresado 3D"
description = "Unha sección por cada tipo de fresado 3D: para que serve, os seus axustes principais e valores predeterminados, o que selecciona e os rexeitamentos que é máis probable que atope."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia dos tipos do grupo **Milling 3D** da cinta de [operacións](@/guide/operations/_index.md): 3D Pocket, 3D Finish (acabado) e Deburr (rebarbar). Para as propias lapelas e o que selecciona un clic, consulte esa páxina; para saber o que significa un rexeitamento en xeral, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas) e os avances en mm/min (in/min). Os valores predeterminados seguintes son aqueles cos que comeza unha operación recentemente creada: avance 1200, avance de penetración 300, fresado en concordancia activado, altura de seguridade 25 por riba da parte superior do material en bruto, parte superior na parte superior do modelo, fondo no fondo do modelo, profundidade de pasada 5 e distancia lateral entre pasadas 3. Unha operación á que se lle cambia o tipo conserva os números que xa tiña. Un 3D Pocket novo creado cunha ferramenta dimensiona a súa hélice de entrada en 0.4 x o raio da ferramenta, redondeado a 0.01 mm e limitado ao raio da ferramenta. Sen ferramenta, o raio inicial da hélice é 1.

Os tres tipos traballan a partir do propio modelo: a área na que traballan é a sombra do modelo vista desde arriba, e os niveis, as superficies e as arestas proceden das facetas do modelo. Deburr (rebarbar) pode reducir o seu conxunto de arestas con cadeas seleccionadas, como se describe máis abaixo. 3D Pocket e 3D Finish (acabado) usan os axustes Boundary da lapela Geometry (contención, desprazamento, límites adicionais) para traballar unha área máis pequena; **3D Pocket** tamén admite caras e arestas protexidas con **Do not touch** (mantendo os labios, o mango e o portaferramentas afastados delas en cada corte, entrada, elevación entre capas, pasada de restos e movemento de unión rápido, á distancia **Clearance** configurada máis **Stock to leave**; resáltanse na vista mentres están seleccionadas). Deburr non ten ningunha área que limitar.

**Cambio incompatible no formato de ficheiro:** a protección Do not touch usa a versión 73 do formato de proxecto. As compilacións que só len a versión 72 ou anteriores rexeitan o ficheiro máis novo en lugar de eliminar a protección. Os proxectos máis antigos cárganse coa protección baleira. Conserve unha copia máis antiga cando necesite unha compilación máis antiga.

Nun amarre de fresado aliñado coa peza, **3D Pocket**, **3D Adaptive** e **3D Finish** len o modelo, as alturas e os controis de área no sistema de coordenadas dese amarre. Alí admítense as caras de orixe seleccionadas e os controis Boundary. Isto non activa a inclinación do plano de operación nin outros tipos non verificados; eses seguen recibindo rexeitamentos que os nomean. Consulte [Amarres](@/guide/set-up/setups.md).

Cada tipo comproba a súa ferramenta: 3D Pocket corta cunha fresa cilíndrica plana, de punta esférica ou tórica; 3D Finish (acabado), cunha de punta esférica (ou, só no seu patrón Waterline, cunha fresa cilíndrica plana ou tórica); Deburr (rebarbar), cunha fresa para chafráns. Unha ferramenta incorrecta rexéitase cunha mensaxe que a nomea ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), e nun documento sen ningunha ferramenta axeitada indícase que engada unha á biblioteca de ferramentas.

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

<a id="3d-pocket"></a>

## 3D Pocket

<!-- catalog:examples:start -->
**Casos de exemplo**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vista de pasadas de desbaste en niveis sucesivos arredor dun modelo 3D.](../../../operation-paths.svg#Pocket3D)

**Para:** desbastar unha peza 3D nivel a nivel, desde Top Z ata Bottom Z. En cada nivel, a ferramenta limpa arredor do material que queda por riba del, de modo que os niveis seguen a forma do modelo en vez dun único fondo plano. Escóllao no canto de 2D Pocket cando a peza sexa unha forma 3D, e deixe material para que o retire unha operación 3D Finish (de acabado).

**Seleccións:** non se necesita ningunha; desbasta arredor de todo o modelo. As operacións anteriores a el no programa téñense en conta: só corta onde o material que deixan aínda está presente.

Unha traxectoria de desbaste do modelo completo limpa ata o contorno do material en bruto, incluído o material en bruto situado moi fóra da silueta do modelo. Nunha entalladura aberta por un lado, pasa máis alá do bordo aberto para non deixar unha crista do raio da ferramenta. As outras pezas seguen protexidas; unha traxectoria que corte unha delas produce un aviso e non se pode posprocesar. As áreas seleccionadas e as controladas por Boundary manteñen os seus límites indicados. **3D Adaptive** usa esta mesma traxectoria de desbaste coa súa estratexia adaptativa.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Profundidade de pasada | 5 |
| Alturas | Salto por debaixo da altura de seguridade (Z de retracción) | desactivado: cada movemento de unión sobe ata Clearance Z |
| Pasadas | Distancia lateral entre pasadas | 3 |
| Pasadas | Material a deixar | 0 |
| Pasadas | Estratexia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Pasadas | A pasada comeza en | Auto (Inside, Outside: léno Waterline, os aneis de desprazamento (Offset rings) e os niveis nos que Adaptive recorre á alternativa) |
| Pasadas | Optimal load (% de D) | uns 14.6 (úsano Adaptive e os aneis de desprazamento (Offset rings)) |
| Pasadas | Método (só Adaptive) | Espiral (Trocoidal) |
| Pasadas | Capas con desprazamento | desactivado |
| Pasadas | Desbaste de restos | desactivado |
| Pasadas | Optimización do avance | desactivado |
| Lead in / Lead out | Entrada | Hélice, raio segundo a ferramenta (1 sen ferramenta); tamén están dispoñibles Plunge, Ramp e Arc |
| Lead in / Lead out | Entre pasadas / Entre niveis | Manterse abaixo / Plano de seguridade |

Adaptive planifica cada nivel cunha carga constante; un nivel que o seu planificador rexeita córtase con aneis de desprazamento (Offset rings), e a traxectoria indícao. Un nivel así comeza os seus aneis onde o indique **Pass starts at** (Inside ou Outside); con Auto conserva a orde de Offset rings, e unha nota da traxectoria indica o lado. En Adaptive, **Method** escolle Spiral (espiral) ou Trochoidal. Trochoidal limpa cada nivel con bucles que quedan dentro da área dese nivel. Os bucles entran pola súa propia hélice de furado e únense por riba do plano de retracción, polo que os axustes de Entry e de unión non se len nun nivel trocoidal. Un nivel que os bucles non poden cortar córtase co plan Spiral, e a traxectoria indica a súa Z. Offset shells e Rest roughing conservan Offset rings. **Offset shells** permite que os aneis sigan a superficie do modelo entre niveis, de modo que unha parede empinada se corta como cunha estratexia Waterline en vez de en forma de chanzos. **Rest roughing** engade unha serie final de niveis con medio paso para o que os niveis deixan sen cortar. **Feed optimization** reduce o avance nas pasadas con máis carga por debaixo do avance programado (nunca por riba del).

**A distancia lateral máxima entre pasadas.** Unha distancia lateral entre pasadas maior que a que limpa a punta da ferramenta deixa cristas entre as filas de Zigzag e Auto, ou un resalte no medio dos aneis de Waterline. Por iso o límite depende da punta, e os aneis admiten a metade da distancia lateral das filas:

| Ferramenta | Zigzag e Auto | Waterline |
|---|---|---|
| Fresa cilíndrica de punta plana | o diámetro | a metade do diámetro |
| Fresa tórica | a parte plana (o diámetro menos dous raios da esquina) ou 0.6 do diámetro, o maior dos dous | a metade diso |
| Fresa de punta esférica | 0.6 do diámetro | 0.3 do diámetro |
| Fresa de pracas intercambiables cun ángulo de posición (lead angle) inferior a 90 graos | a parte plana na punta: 48.4 mm para a fresa de planeado de 45 graos, aínda que o seu diámetro indicado é de 60 mm | a metade da parte plana na punta: 24.2 mm |

Unha fresa de punta esférica, ou unha fresa tórica cun raio da esquina grande, deixa no seu límite cristas de como máximo unha décima parte do seu diámetro.

Unha distancia lateral entre pasadas maior rexéitase cunha mensaxe que o nomea ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (a distancia lateral deixa franxas ás que a ferramenta non pode chegar; indícase o máximo para a estratexia)). Rotary Offset e Multi-Axis Rough teñen os mesmos límites.

Cando **3D Adaptive** recorre a Offset rings como alternativa, emite un aviso **Adaptive fell back to Offset rings** que conta un por cada nivel (e área) no que se usou a alternativa. O estado da páxina da operación lista baixo o aviso cada nota sobre a alternativa: as notas nomean cada área e indican por que o planificador adaptativo non puido cortala. Por exemplo, unha capa con desprazamento que segue a superficie do modelo (offset shell) mantén Offset rings porque os retornos elevados do plan adaptativo se comproban sobre un plano. O aviso da alternativa é informativo: **o posprocesado non queda retido**, porque os aneis aínda pasan a verificación. Un aviso de colisión ou de corte non desexado na peza segue bloqueando o posprocesado. Para cambiar o plan, inspeccione a área nomeada e axuste a súa estratexia ou os seus parámetros, e despois rexenere.

**Movementos de unión xunto a material restante.** Cando unha operación anterior deixou material nunha parede (por exemplo, un material en exceso, ou unha ferramenta demasiado ancha para unha esquina), un movemento de unión que baixa xunto a esa parede non o atravesa en avance rápido. Baixa en avance rápido ata xusto por riba do material restante e continúa co avance de penetración, sobre a mesma liña. Cunha ferramenta de punta esférica ou tórica, a esquina da ferramenta tamén conta: un avance rápido cuxa esquina redondeada varrería o material restante xunto á parede execútase en avance de traballo do mesmo xeito. As notas da traxectoria indícano, e Verify rexeita, cunha mensaxe que o nomea, un avance rápido a través dese material que aínda quede nun programa.

**Rexeitamentos habituais:** "nothing to cut: the model fills the pocket at every level" (nada que cortar: o modelo enche o caixeado en todos os niveis); "nothing left to cut - the operations ahead in the program already machined this area" (non queda nada que cortar: as operacións anteriores do programa xa mecanizaron esta área); "helix radius must be positive and at most the tool radius" (o raio da hélice debe ser positivo e como máximo o raio da ferramenta); "optimal load must be in (0, 50] % of the tool diameter" (a carga óptima debe estar dentro do intervalo permitido, en porcentaxe do diámetro da ferramenta); "retract plane sits inside the material" (o plano de retracción está dentro do material).

Cando queda espazo pero a fresa non cabe, a mensaxe de rexeitamento nomea o diámetro da ferramenta e o material en exceso. Use unha ferramenta máis pequena ou reduza a sobremedida só se o traballo o permite. Isto é distinto dun modelo que enche todos os niveis, onde non hai nada que baleirar.

Antes de xerar un 3D Pocket vertical, CamCraft comproba se un mango ou un portaferramentas máis ancho chegaría a tocar material en **Bottom of Part Z**. O contacto tamén se rexeita. A mensaxe nomea a ferramenta e a banda do seu mango ou portaferramentas: suba Bottom of Part Z ou use unha ferramenta de maior alcance. Esta comprobación de profundidade, de carácter conservador, non ten en conta o espazo lateral nin o material eliminado antes, polo que un traballo profundo pode rexeitarse mesmo onde parece haber folgura lateral.

3D Pocket admite un punto de inicio e un punto de saída. Cada nivel descende no seu primeiro anel no punto máis próximo ao punto de inicio. As filas de Zigzag comezan polo seu extremo máis próximo. A operación remata no seu último anel no punto máis próximo ao punto de saída. Unha selección imposible rexéitase cunha mensaxe que a nomea. Adaptive e Rest roughing rexeitan as seleccións cunha mensaxe que as nomea.

Un nivel redondo en Adaptive usa a espiral curta. O ruído de redondeo do desprazamento no contorno xa non dá un plan tres veces demasiado longo.

Unha operación de material restante (3D Pocket, Multi-Axis Rough, 2D Pocket ou 2D Adaptive de material restante) simula as operacións anteriores no seu traballo en segundo plano. A interface gráfica e as chamadas MCP seguen respondendo mentres se prepara a operación.

Cando unha pasada recomeza dentro dun nivel despois dun salto por riba de Retract Z ou Clearance Z (por exemplo, no lado afastado dunha illa), CamCraft comproba se un movemento de corte recto anterior, a esa profundidade ou por debaixo dela, xa pasou sobre o punto de reinicio e demostra así que todo o disco da ferramenta está despexado (os arcos non demostran que o disco completo estea despexado). Se non se demostra que o disco completo está despexado e **Entry** non é **Plunge**, CamCraft proba estes descensos por orde, sen cruzar un movemento anterior nin penetrar en material sólido: o **Entry** propio da operación (**Helix**, **Ramp** ou **Arc**) desde o plano de corte superior; unha rampla en zigzag ao longo da pasada (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); ou unha penetración recta (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Cando **Entry** é **Plunge** cunha ferramenta de corte central, ou cando se demostra que o disco completo está despexado, o reinicio penetra sen ningunha nota.

Se a ferramenta ten desactivado **Centre cutting**, un reinicio de pasada dentro dun nivel tamén comproba se os movementos de corte anteriores, a esa profundidade ou por debaixo dela, despexaron o núcleo da ferramenta (a menos da metade do raio da ferramenta, ou dun cuarto do diámetro da ferramenta, do eixe de reinicio). Cando o núcleo aínda está en material sólido, CamCraft proba unha **Helix** ou unha rampla en zigzag ao longo do primeiro corte e, se ningunha das dúas cabe, rexeita a operación cunha mensaxe que a nomea (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Cando os cortes anteriores despexaron o núcleo, CamCraft aínda proba primeiro unha **Helix** ou unha **Ramp** limpa; se ningunha das dúas cabe, non rexeita a operación e penetra sobre o núcleo despexado coa nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**As caras seleccionadas limitan o baleirado.** Un 3D Pocket cunha selección de caras baleira só a pegada das caras seleccionadas, atopadas como as atopa 3D Finish e recortada á rexión de mecanizado. Unha selección que non pode limitar o baleirado rexéitase cunha mensaxe que a nomea, non se interpreta como o modelo enteiro: ningunha cara, unha parede vista de canto ao longo do eixe da ferramenta, seleccións en varios modelos ou unha pegada fóra da área de mecanizado. Un 3D Pocket sen seleccións, ou sobre a entidade enteira, baleira o modelo enteiro. Nun caixeado aberto no bordo da peza, o corte pasa máis alá do seu bordo aberto, como en 2D Pocket; un entalle máis estreito que a ferramenta rexéitase cunha mensaxe que o nomea.

**Unha ferramenta sen corte central (unha fresa de planear).** CamCraft entra en cada nivel nesta orde: desde o aire, separada da peza, e despois cun avance de entrada lateral; se non, cunha rampla; nunca cunha penetración no metal. Un 3D Pocket do modelo enteiro entra en cada nivel cunha penetración no aire, fóra da peza en bruto, con toda ferramenta deste tipo, nos plans Adaptive e nos niveis de Offset rings e Waterline iniciados en **Outside**. **Stock to leave** ensancha esa banda de aire, polo que en cada nivel se segue entrando desde o aire cando se deixa material. Dentro dun nivel, un reinicio de pasada despois dunha elevación baixa primeiro no extremo máis próximo, a non máis dun diámetro da ferramenta, dun corte recto anterior, onde o disco xa está despexado, e avanza cara a dentro desde alí; onde non se demostra que exista un extremo así, segue valendo a regra de entrada anterior. Un movemento de unión ou de reinicio nunca cruza un avance xa feito á profundidade do nivel. A ferramenta tamén pode penetrar onde a parte anterior do programa (ou o propio tramo de material restante da operación, na súa pasada de desbaste) despexou todo o que hai baixo o seu disco, polo que unha fresa de planear que acaba despois dun desbaste baixa en vertical onde o desbaste despexou o material en bruto, en lugar de baixar en rampla desde arriba.

Nos niveis de Offset rings e Waterline iniciados en **Outside**, nun anel ao que chega o espazo libre ao lado da peza en bruto éntrase polo lado: a ferramenta baixa no espazo libre ao lado da peza en bruto e entra en liña recta desde o bordo máis próximo da peza en bruto, en lugar dunha rampla ou dunha hélice. O movemento de entrada só se usa cando se demostra que está despexado respecto de todo o contorno da peza en bruto e non cruza o corte do propio nivel; se non, o anel mantén a entrada descrita antes. Os aneis destes niveis posprocésanse como arcos axustados, non como moitas liñas curtas.

Con **Entry positions (pre-drilled)** activado, cada nivel da secuencia simple penetra recto por un burato comprobado dun tradeado (Drill) anterior no mesmo amarre; consulte [Entrada pretradeada](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Niveis de desbaste Waterline dun caixeado 3D en CamCraft que eliminan o material en bruto sobre unha superficie curva en forma de cúpula](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Casos de exemplo**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vista de pasadas de acabado paralelas que seguen unha superficie curva.](../../../operation-paths.svg#Finish3D)

**Para:** o acabado de superficies 3D cunha fresa de punta esférica, cunha tolerancia indicada. Un só tipo de operación inclúe todos os patróns de acabado; escolla o patrón segundo o terreo. Úseo despois de que un 3D Pocket desbastase a peza.

**Seleccións:** non se precisa ningunha; a traxectoria cobre todo o modelo. Cos axustes de Boundary, a traxectoria de todo o modelo recórtase á área, e sae dela e volve entrar a través do plano de seguridade.

**Do not touch** en **Geometry > Boundary > Boundaries** tamén protexe caras do modelo ou cadeas de arestas en 3D Finish. Escolla **Pick protected**, seleccione os elementos, escolla **Done**, axuste **Clearance** e despois prema **Apply**. CamCraft restrinxe a área de acabado para que o conxunto completo da ferramenta (labios, mango e portaferramentas) quede libre desde as profundidades de corte ata o plano de seguridade. A distancia de seguridade súmase a un valor positivo de **Stock to leave**. A comprobación final inclúe os cortes, as entradas, as subidas e as unións en avance rápido; unha traxectoria non segura rexéitase e non se pode posprocesar. Os elementos protexidos permanecen resaltados mentres a operación está seleccionada.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Alturas | Z superior / Z inferior | parte superior do modelo / parte inferior do modelo: o plano do primeiro anel e o do último nivel |
| Alturas | Salto por debaixo da altura de seguridade (Z de retracción) | desactivado |
| Pasadas | Patrón | Parallel |
| Pasadas | Altura de crista | 0.05 |
| Pasadas | Tolerancia de corda | Auto: un cuarto da altura de crista |
| Pasadas | Distancia lateral entre pasadas | Auto: a partir da altura de crista e da ferramenta segundo a lei da crista entre pasadas |
| Pasadas | Paso mínimo | Auto |
| Pasadas | Rampla entre liñas / Entradas en rampla nos aneis | desactivado / desactivado |
| Pasadas | Ángulo de rampla (cando se usa rampla) | 45° |
| Pasadas | Distancia lateral entre pasadas en zonas empinadas (só Steep and shallow) | Auto |
| Pasadas | Bóla de referencia (só Pencil) | Ningunha: todas as esquinas cóncavas |
| Avances | Pasada de límite primeiro (só Parallel) | desactivado |
| Avances | Avance de límite (coa pasada de límite) | Auto: o avance da operación |

**Boundary pass first** corta unha pasada ao longo do bordo da traxectoria de pasadas paralelas Parallel antes das súas liñas, co avance **Boundary feed**. Así, cada liña comeza en material que a pasada xa cortou, polo que só toma a súa distancia lateral entre pasadas. A pasada segue o rectángulo que rodea as liñas paralelas. Ten estes límites:

- Só funciona co patrón Parallel. Calquera outro patrón rexéitase mentres a caixa está marcada.
- Necesita unha ferramenta esférica. Unha fresa cilíndrica plana ou unha fresa tórica rexéitanse mentres a caixa está marcada.
- O rectángulo debe ser o bordo da área que cortan as liñas. Unha área redonda ou en forma de L, ou unha dirección xirada respecto dos lados da área, rexéitase: a pasada deixaría unha parte do bordo sen cortar. A mensaxe indica o punto que a pasada non alcanza.
- Os puntos de inicio e de saída rexéitanse mentres a caixa está marcada.
- Os axustes de límite, as caras seleccionadas e os elementos **Do not touch** recortan a pasada igual que calquera outro movemento. A pasada non segue o bordo que forman. Se recortan a traxectoria de pasadas paralelas, a operación rexéitase mentres a caixa está marcada: faga menos restritivos eses axustes ou elementos, ou desmarque a caixa.

Desmarque a caixa para xerar a operación sen a pasada.

**Chord tolerance** (tolerancia de corda) limita o erro cando as liñas e os arcos axustados seguen o modelo. É independente de **Cusp height**, que controla a separación das pasadas. A fila está oculta para Pencil, Corner e Geodesic, que non usan este axuste.

Nos patróns que engaden aneis de parede despois das pasadas en zonas pouco inclinadas, **Passes > Steep flanks** ten **Waterlines** como valor predeterminado. Seleccione **Leave uncut** (`waterlines: false`) para omitir os aneis nos flancos con máis de 45° de inclinación. A operación avisa de que os flancos empinados quedan sen cortar. Comprobe o material restante antes da seguinte operación. A xeración rexeita a operación se non hai ningún corte en zonas pouco inclinadas. Waterline, Blend e Morph requiren os aneis.

**Fill openings** está en **Off** de forma predeterminada: a traxectoria segue o modelo, cos furados incluídos. Se lle dá unha anchura, os furados pechados e os caixeados nos que non pode entrar un disco desa anchura cóbrense cunha tapa no seu bordo, de modo que as pasadas voan por riba deles e as súas paredes quedan sen cortar. A tapa segue a superficie circundante a través da abertura, polo que as pasadas se manteñen suaves sobre ela. Cando o bordo é demasiado alto, demasiado ancho ou ten moi poucos puntos para ese axuste, a abertura conserva unha tapa plana, e a nota da traxectoria indica cantas o fixeron. A comprobación de cortes non desexados na peza segue usando o modelo real. Geodesic, Pencil e Corner non poden cubrir aberturas e rexéitanse cunha mensaxe que os nomea; desactive **Fill openings** ou escolla outro patrón.

Con **Ramp ring entries** activado, unha rampla de anel que non se pode facer provoca o rexeitamento da operación; non se substitúe por unha penetración recta, porque nada demostra que a penetración quede libre do material restante. O rexeitamento indica a altura da rampla rexeitada ("ramp entry at z ... refused"). Use unha aproximación da que estea probado que está libre ou outra estratexia de acabado.

**Gap link** (`gap_link`) escolle como cruza 3D Finish un oco entre tramos sobre a superficie. **Jump**, o valor predeterminado, mantén o salto con retracción. **Straight** tenta unha unión con avance á altura das puntas dos tramos e comproba a bóla varrida contra o modelo. Onde esa liña cortaría o modelo, CamCraft mantén a unión Jump. Polo tanto, Straight non garante un avance continuo a través de todos os ocos. Esta opción aplícase aos tramos das pasadas paralelas; os aneis xeodésicos conservan os seus saltos. Os proxectos antigos manteñen Jump.

Con **Hop below clearance (Retract Z)** activado, unha unión entre dous aneis do mesmo nivel desprázase á altura de retracción. CamCraft comproba esa unión contra o modelo coa bóla varrida. Se a unión fose tocar o modelo, desprázase en cambio á altura de seguridade. Só cambia a altura desa unión. Unha unión que non toca o modelo conserva a altura de retracción. O descenso ao seguinte anel compróbase desde a altura que usa a unión.

Cunha fresa de punta esférica non hai profundidade de pasada: os niveis baixan 2 x sqrt(raio da ferramenta x altura de crista), polo que a crista baixo a bóla é aproximadamente a altura de crista (un pouco maior cunha altura de crista grosa).

**Fresa cilíndrica plana ou fresa tórica (só Waterline).** Escolla o patrón Waterline e indique un valor de **Stepdown**. Cada nivel desde Top ata Bottom córtase como lazos completos arredor da peza con movementos rectos, planificados coa forma propia da ferramenta, polo que o terreo pouco inclinado entre niveis conserva marcas de chanzos. A ferramenta non baixa en avance rápido a menos de 1 mm por riba da parte superior do modelo e do material en bruto, e desde aí baixa e sobe con avance. Os niveis planifícanse sobre a malla importada e compróbanse contra ela, igual que os da fresa esférica: unha malla STEP predeterminada pode quedar ata 0.005 mm por dentro da superficie verdadeira, polo que unha traxectoria que non toca a malla pode entrar no CAD ata esa distancia. Verify comproba nestes cortes se hai cortes non desexados na peza coa ferramenta real e mide o material que deixan. As marcas de chanzos entre niveis móstranse como unha nota de crista e non bloquean o posprocesado, polo que un Waterline limpo se pode posprocesar. O material que queda nunha esquina máis pechada ca a ferramenta indícase ("... mm left near move <n> where the flat or bull-nose cannot form the model") e bloquea o posprocesado: use unha ferramenta cuxo raio se axuste á esquina. Todos os demais patróns rexeitan estas ferramentas cunha mensaxe que as nomea. Tamén se rexeitan para elas, cunha mensaxe que os nomea, o recheo de aberturas, as entradas en rampla, as unións rectas sobre ocos, unha tolerancia de corda indicada, os controis de área, as caras seleccionadas, os elementos 'Do not touch' e as seleccións de inicio ou de saída.

![Pasadas paralelas de acabado 3D de CamCraft que flúen suavemente sobre unha cúpula esférica cunha fresa de punta esférica](../../../images/guide/op-3d-finish-parallel.png)

Os patróns, na orde da lista Pattern:

- **Waterline:** aneis a nivel só nas paredes.
- **Parallel**, **Parallel - multi**, **Scallop:** primeiro liñas sobre o terreo plano (ao longo dun eixe, dos dous eixes ou das diagonais), e despois os aneis encárganse das paredes. **Ramp** é Parallel coas entradas inclinadas sempre activadas.
- **Radial**, **Spiral**, **Morphed spiral:** cordas que pasan polo centro, unha curva en espiral que se enrosca cara a dentro, ou esa curva espazada segundo a pendente que ten debaixo.
- **Contour**, **Project:** lazos concéntricos do contorno do modelo, ou o contorno elevado ata quedar apoiado na superficie.
- **Steep and shallow:** os aneis non entran no terreo pouco inclinado, e as paredes teñen a súa propia separación (Steep stepover).
- **Blend:** as liñas quedan co terreo plano e os aneis con todos os tramos en terreo de máis de 30 graos de inclinación, polo que a franxa ata 45 graos recibe o corte de ambos e elimínase o escalonado do bordo.
- **Flat:** só os fondos planos.
- **Pencil**, **Corner:** ao longo de cada esquina cóncava, limpando o que deixa alí unha bóla de referencia máis grosa (Pencil) ou a propia bóla da operación (Corner).
- **Geodesic:** aneis que avanzan cara a fóra desde o bordo aberto do modelo ao longo da superficie. Un sólido pechado non ten ningún bordo aberto e rexéitase.
- **Morph:** os aneis de waterline máis unha guía a medio camiño entre cada par de niveis.
- **Flow:** liñas ao longo da veta propia da superficie; en terreo sen veta convértense na traxectoria recta de pasadas paralelas de ida e volta.

**Rexeitamentos habituais:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (o acabado necesita unha ferramenta de punta esférica); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (a ferramenta é unha fresa plana e o patrón Parallel fai o corte cunha fresa esférica: escolla o patrón Waterline e indique a súa profundidade de pasada, ou use unha fresa esférica); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (o patrón Waterline cunha fresa plana baixa unha cantidade indicada: axuste a profundidade de pasada); "3D finish tolerance ... mm reaches the scallop ceiling" (a tolerancia do acabado alcanza o máximo da crista); "no surface reaches within one ball radius of the requested depths" (ningunha superficie chega a menos dun raio da bóla das profundidades solicitadas); "... needs ... levels (cap ...): refine the spacing or the tolerance" (necesítanse máis niveis que o máximo: axuste a separación ou a tolerancia); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (as pasadas paralelas necesitan máis liñas que o máximo: aumente a distancia lateral entre pasadas ou a tolerancia); "geodesic needs an open boundary to march from - this model is a closed shell" (o patrón xeodésico necesita un bordo aberto desde o que avanzar e o modelo está pechado); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (o acabado de zonas planas non atopou ningún fondo o bastante plano dentro das profundidades programadas); "pencil reference diameter ... does not exceed the op's ball" (o diámetro de referencia de Pencil non é maior que a bóla da operación).

3D Finish admite un punto de inicio e un punto de saída. Estes elixen a esquina da traxectoria de pasadas de ida e volta Parallel na que comeza o corte e na que remata a última pasada. Unha selección que esa traxectoria non pode respectar rexéitase, e o rexeitamento indica o seu nome. Unha pasada de acabado que remata nunha parede pode retraerse: a comprobación xa non interpreta esa retracción como un avance rápido dentro da peza.

<a id="deburr"></a>

## Deburr (desbarbado)

<!-- catalog:examples:start -->
**Casos de exemplo**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vista dunha traxectoria que segue as arestas expostas dun modelo 3D.](../../../operation-paths.svg#Deburr)

**Para:** matar as arestas expostas do modelo cunha fresa de chafrán: o bordo dun modelo aberto, ou unha dobra convexa onde se xuntan dúas caras. O cono apóiase sobre o matado da aresta. Elíxaa en lugar de 2D Chamfer para un matado lixeiro nas propias arestas do modelo a calquera altura; elixa 2D Chamfer para un chafrán cunha anchura e un ángulo indicados nas arestas seleccionadas.

**Seleccións:** as cadeas de arestas seleccionan só as arestas expostas desas cadeas. Cun modelo enteiro, ou con seleccións que non conteñen ningunha cadea de arestas, Desbarbar atopa as arestas automaticamente. As seleccións de caras indican o modelo; non limitan o percorrido da ferramenta a esa cara. Os axustes de límite rexéitanse: non hai ningunha área que delimitar. O dimensionamento e o número de pasadas están en Geometry; non hai unha lapela Passes nin Lead in / Lead out separada.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Modo de matado da aresta | Anchura constante (ou Profundidade constante) |
| Xeometría | Anchura do matado | 0.5; móstrase no modo de anchura constante |
| Xeometría | Profundidade do matado da aresta | 0.25; móstrase no modo de profundidade constante |
| Xeometría | Perfil do matado da aresta | Chafrán (Round rexéitase coa fresa de chafrán actual) |
| Xeometría | Número de pasadas | 1 (de 1 a 100) |
| Xeometría | Ángulo mínimo de aresta | 40 graos para unha operación nova |
| Xeometría | Omitir buratos redondos | desactivado; diámetro mínimo e máximo do burato opcionais |
| Xeometría | Arestas inalcanzables | Omitir con nota (ou rexeitar) |
| Alturas | Z superior da xanela / Z inferior da xanela | parte superior do modelo / parte inferior do modelo |
| Avances | Avance / Avance de penetración | 1200 / 300 |

En **Geometry**, **Constant width** mantén a **anchura da corda** do chafrán a través da aresta. **Constant depth** mantén a profundidade perpendicular desde a aresta orixinal ata a cara do chafrán. Ningunha das dúas é un desprazamento Z directo da punta da ferramenta: CamCraft calcula os contactos do cono coas dúas caras adxacentes. Un bordo aberto usa unha segunda cara virtual ortogonal. Unha cara sen un contacto válido co cono rexéitase, en lugar de asignarlle un corte aproximado.

Por exemplo, unha corda de 0.5 mm nunha aresta de 90 graos ten unha profundidade de matado perpendicular de 0.25 mm. Estableza **Number of passes** en 2 para chegar a ese matado en dous pasos de igual tamaño, desde pouco profundo ata o tamaño completo. Cada pasada retráese ata a altura de seguridade antes de volver entrar. **Constant width** omite os diedros máis agudos que 30 graos; **Constant depth** omite os diedros máis abertos que 150 graos. As notas da traxectoria informan destas arestas omitidas.

Os planos **Window Top Z / Window Bottom Z** limitan a punta da ferramenta, non a propia aresta. Unha aresta que sae fóra da xanela recórtase ao longo da súa propia liña. Todas as pasadas deben caber: "a pass leaves the tip window" significa que debe ampliar a xanela ou usar menos pasadas. **Round** segue sen estar dispoñible cunha fresa de chafrán de cono en punta: "a Round break profile needs a ball-tipped cutter"; elixa **Chamfer**.

**Cambio incompatible no ficheiro:** a versión 76 do formato de proxecto garda o novo dimensionamento do matado da aresta. Ao cargar unha operación Desbarbar da versión 75 ou anterior, a súa anchura antiga multiplícase por sqrt(2), o que converte o retranqueo antigo en anchura de corda nunha aresta de 90 graos, e selecciónase unha pasada de chafrán (Chamfer) de anchura constante. Por exemplo, unha anchura antiga de 0.5 mm pasa a ser duns 0.7071 mm. As compilacións anteriores non poden ler o formato de proxecto máis novo; conserve unha copia antiga se a precisa e rexenere a operación Desbarbar para comprobar os seus contactos reais coas caras antes de posprocesar.

En Geometry, **Exclude the picked edges** engade as cadeas de arestas seleccionadas á lista de excluídas. As arestas excluídas permanecen vivas, mesmo cando tamén están seleccionadas para cortalas. Se falta unha cadea excluída, o rexeitamento indica o seu nome.

O ángulo mínimo de aresta quita do conxunto automático de arestas as dobras convexas pouco marcadas. O filtro de buratos deixa sen tocar os bordos de buratos redondos recoñecidos que estean dentro do intervalo de diámetros indicado. Estes dous filtros non quitan unha aresta seleccionada explicitamente. Cada grupo omitido xera unha nota de traxectoria. Os ficheiros antigos sen ángulo mínimo conservan cero graos, polo que o seu conxunto automático de arestas non cambia. Unha selección gardada de cadeas de arestas agora fai o corte só desas arestas e debe rexenerarse unha vez.

**Unreachable edges** controla as arestas con máis pendente da que o cono pode alcanzar. **Skip with note** déixaas sen mecanizar e informa de cantas se omitiron. **Refuse** detén a xeración, indica o seu número e non deixa ningunha traxectoria. As arestas fóra da xanela de alturas non contan. Lea as notas antes de posprocesar.

**Rexeitamentos habituais:** "Deburr rides its cone over the edge - it needs a chamfer mill"; "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute"; "deburr found no exposed edge inside the programmed window"; "deburr clearance plane below the window top - the plunge would start inside the cut".

Desbarbar admite un punto de inicio e un punto de saída. O corte comeza pola cadea máis próxima ao punto de inicio, desde o seu extremo máis próximo. O corte da cadea máis próxima ao punto de saída faise en último lugar. Unha selección imposible rexéitase, e o rexeitamento indica o seu nome. Isto inclúe un punto de inicio e un punto de saída nunha mesma cadea mentres quedan outras cadeas.

## Nun modelo de fidelidade reducida

Un modelo STEP importado de forma máis grosa do que promete o importador márcase como de fidelidade reducida. 3D Pocket e 3D Finish seguen comprobándose contra el, coas súas tolerancias reducidas segundo o moito máis groso que sexa: máis estritas, nunca máis laxas. Cando o exceso consome unha tolerancia enteira (para 3D Finish, a súa propia Cusp height), o posprocesador rexeita a operación: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget". As comprobacións de Desbarbar aínda non teñen en conta o exceso, polo que esta operación se rexeita en calquera modelo de fidelidade reducida: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget".

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
