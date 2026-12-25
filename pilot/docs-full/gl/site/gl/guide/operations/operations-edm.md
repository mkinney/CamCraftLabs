+++
title = "Electroerosión por fío e por penetración"
description = "As operacións Wire Contour (de fío), Sinker Burn e Sinker Side Burn: a máquina de electroerosión e as condicións que precisan, os seus axustes e valores predeterminados, e os rexeitamentos que é máis probable que atope."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta páxina é a referencia dos tipos EDM da cinta de [operacións](@/guide/operations/_index.md): **Wire Contour**, o único tipo do grupo **Wire EDM**, e **Sinker Burn** e **Sinker Side Burn** (rotulada **Side Burn**), os dous tipos do grupo **Sinker EDM**. Para as propias lapelas e o que selecciona un clic, consulte esa páxina; para o que significa un rexeitamento en xeral, consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

As lonxitudes están en mm (polgadas nun documento en polgadas); os avances están en mm/min. Os tipos de fío van primeiro; os tipos por penetración veñen a continuación, a partir de [electroerosión por penetración](#sinker-edm).

O azul mostra o percorrido da operación; o laranxa descontinuo mostra a aproximación e a retirada; o gris mostra a peza. Estes esquemas non son traxectorias NC xeradas e non teñen escala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Electroerosión por fío: a máquina, o fío e o posprocesador

**Unha máquina de electroerosión por fío.** Wire Contour precisa un amarre cuxo ficheiro de máquina declare o tipo `wire_edm`. A biblioteca inclúe a **Sodick ALC400G**; indícanse o seu percorrido e o seu límite de conicidade. Tamén trae un conxunto inicial de exemplo: tres condicións, alturas das guías e enfiado automático do fío (consulte **Condicións** máis abaixo). Os exemplos permiten xerar e posprocesar unha primeira operación Wire Contour. Non son cifras de Sodick: substitúaos antes de facer un corte. Para outra máquina, proporcione un ficheiro cos seus propios datos (as claves están en [Tipos de máquina](@/guide/check-and-post/machines.md)). O grupo **Wire EDM** da cinta só se mostra cando hai montada unha máquina deste tipo. En calquera outra máquina a operación rexéitase ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), e unha máquina de electroerosión por fío, pola súa parte, non admite ningún outro tipo ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Sen ferramenta da biblioteca.** O fío non é unha ferramenta da biblioteca de ferramentas: o seu diámetro e o oco de chispa proceden da **condición** EDM da máquina, a única fonte para ambos. Unha operación que indica unha ferramenta rexéitase ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Condicións.** O ficheiro de máquina enumera as súas condicións en `edm.conditions`, cada unha cun `id` e, para un corte con fío, un `gap` (por lado) e un `wire_diameter`, tomados do manual da súa máquina. CamCraft só le eses dous números; a potencia e a limpeza por fluxo quedan a cargo do control numérico, que as elixe polo id da condición.

O ficheiro **Sodick ALC400G** trae tres condicións de exemplo para un fío de 0.25 mm: `C110` (desbaste, oco 0.04 mm), `C120` (pasada lixeira de acabado, oco 0.02 mm) e `C130` (acabado, oco 0.01 mm). Cada unha ten a nota "EXAMPLE - not a Sodick figure". O ficheiro tamén indica alturas das guías de exemplo (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) e `edm.awt: true`, polo que o posprocesador Sodick escribe T91 / T90. Para substituír os exemplos:

1. Copie `sodick-alc400g.mch` e dea á copia o seu propio nome de modelo.
2. En `edm.conditions`, escriba unha fila por cada condición da táboa do seu control numérico: o seu número C como `id`, o seu oco de chispa por lado como `gap` e o seu fío como `wire_diameter`.
3. Elimine as filas de exemplo que a súa táboa non teña.
4. Estableza `edm.lower_guide_z` e `edm.upper_guide_z` coas alturas das súas guías. Estableza `edm.awt` en `false` se a súa máquina non ten enfiador automático.
5. Monte a copia no amarre. Unha operación que indique un id de exemplo eliminado rexéitase, e o rexeitamento indica o seu nome.

**Posprocesamento e comprobacións.** Os posprocesadores integrados **Generic ISO Wire EDM** e **Sodick Wire EDM (Mark 21)** serven para máquinas de electroerosión por fío. Un posprocesador `.cps` do usuario pode declarar `wireEdm = true`; o seu manifesto e a compatibilidade coa máquina compróbanse antes de posprocesar. Consulte [Posprocesamento](@/guide/check-and-post/posting.md). Os códigos e as condicións de electroerosión da máquina deben saír do manual do control numérico real. O programa comproba a largura do corte do fío, o perfil, o punto de enfiado, o plan de liberación e os límites declarados da máquina. Simulate non retira material en bruto nos traballos con fío: son as comprobacións do fío as que os avalían.

O posprocesador Sodick só admite cortes verticais de 2 eixes. Rexeita a conicidade, os perfís de 4 eixes, os movementos con palabra de ángulo non admitidos e os correctores de rexistro H con G41/G42 aplicados no control, e indica o nome da operación. CamCraft verifica a traxectoria do centro do fío que xera, non un desprazamento escollido por separado no control. Non se admiten os desprazamentos de pasadas de repaso sobre a mesma traxectoria. Cando a máquina de fío declara o seu **Tank** (somerxido ou non somerxido) e **Flushing** (alto ou baixo) no editor de máquinas, o posprocesador Sodick escribe T94 / T89 e T84 / T85 despois de cada enfiado, antes da palabra de condición; se non se declaran, non se programan e axústanse no control. Nunca se escriben as palabras de enchido do tanque, baleirado, bomba de lavado nin arrastre do fío. A saída para Sodick segue sen verificar nun control real.

<a id="wire-contour"></a>

## Wire Contour (contorneado con fío)

<!-- catalog:examples:start -->
**Casos de exemplo**

Aínda non hai ningún caso no catálogo.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vista superior do percorrido do fío desde un burato inicial arredor dun perfil de matriz.](../../../operation-paths.svg#WireContour)

**Para:** cortar un perfil a través da peza cun fío vertical ou inclinado. Unha **matriz** conserva a abertura (o fío vai por dentro do perfil e o recorte interior cae); un **punzón** conserva a peza (o fío vai por fóra do perfil). O corte comeza nun burato inicial, entra en liña recta ata a traxectoria, dá unha volta ao perfil en sentido antihorario e sae polo mesmo camiño polo que chegou.

**Seleccións:** o único perfil pechado que se vai cortar, na lapela Geometry. Sen unha selección, corta a silueta do modelo que o atravesa de lado a lado, que entón debe ser un único contorno. Un tronzado aberto usa un só tramo aberto que chega ao bordo do material en bruto nos dous extremos, e o lado **Left** ou **Right**. **Run-out clearance** indica canto sobresaen o punto de enfiado e a saída máis alá do material en bruto.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Lado | Die (matriz): o fío vai por dentro do perfil; ou Punch (punzón): o fío vai por fóra do perfil |
| Xeometría | Burato inicial indicado | desactivado |
| Xeometría | X do burato inicial / Y do burato inicial | 0 / 0 ao marcalo por primeira vez |
| Xeometría | Esquinas interiores vivas co raio do fío | desactivado de maneira predeterminada |
| Xeometría | Ángulo de conicidade | 0 graos (vertical) |
| Xeometría | 4 eixes (perfís superior e inferior) | desactivado |
| Alturas | Parte superior da peza | parte superior do modelo |
| Alturas | Parte inferior da peza | parte inferior do modelo |
| Pasadas | Condición | (ningunha elixida) |

Non hai lapela Lead in / Lead out nin lapela Feeds (avances): a entrada é a liña recta desde o burato inicial, e o xerador do control fixa o avance de corte a partir da condición.

**Largura do corte.** A traxectoria é o centro do fío: queda separada do perfil o raio do fío + o oco de chispa, no lado que vostede indique. O lado nunca se deduce da xeometría. As notas da traxectoria xerada indican o lado, o desprazamento e os seus dous sumandos, a largura do corte (o dobre do desprazamento) e o burato inicial.

**Compensación.** Wire Contour ten un modo de compensación: ordenador, control numérico ou desgaste. Coa compensación por ordenador, o posprocesador escribe a traxectoria do centro do fío. Coa compensación no control, un posprocesador que a admita (o posprocesador Sodick LN2W) escribe o contorno da peza e deixa que o control aplique o desprazamento do fío con G41 / G42. As regras do fío seguen avaliando a traxectoria do centro do fío en todos os modos. Un posprocesador que non pode escribir o desprazamento do control rexéitao e nomeao na mensaxe.

**Alcance das guías.** Unha peza coa orixe na súa parte inferior pode posprocesarse cando a guía inferior está en Z0. A comprobación do alcance das guías non interpreta o redondeo de coma flotante como un oco, e as súas mensaxes nunca mostran "-0.000".

**Burato inicial.** Teclee os seus valores X e Y; non se selecciona na xanela de visualización. Nunha matriz é un burato no recorte interior, dentro do perfil; nun punzón é un burato ou o bordo do material en bruto fóra del. En calquera caso, debe estar separado do perfil máis que o desprazamento do corte.

**Alturas.** Unha pasada a través da peza. O perfil lese na parte superior e a traxectoria prográmase no plano inferior; a parte inferior debe quedar por debaixo da superior.

**Condición.** A lista Condition ofrece as condicións que declara a máquina montada. Unha condición que a máquina xa non declara segue aparecendo como "... (not stated by the machine)" (non declarada pola máquina) ata que escolla outra.

**Pasadas e liberación.** **Add skim** engade unha pasada despois do corte de desbaste. Escolla a condición, a opción de inversión e a orde na lista de cada pasada de repaso. Use os botóns de mover e eliminar para cambiar esa orde. As pasadas de repaso non se poden combinar coa conicidade, os 4 eixes, as pontes de suxeición nin o queimado completo do interior. **Freed piece captured** indica que un colector, un imán ou un sistema de retención da máquina recolle a peza solta. Como alternativa, **Hold with tabs** require indicar expresamente o número, a largura, as posicións no perfil e **Tab cut-off condition**. **Burn out the pocket (no core)** elimina o interior con aneis desprazados; **Wall clearance** debe ser polo menos igual ao desprazamento do corte. Un plan de liberación incompleto rexéitase.

**Closing overlap** (perfís pechados) prolonga o corte máis alá do seu punto de peche na lonxitude indicada, antes do movemento de saída, para que non quede ningunha marca no inicio. Unha pasada de repaso aplica o mesmo solapamento. Rexéitase con pontes de suxeición, nun tramo aberto e cunha lonxitude negativa. Nun tramo aberto, o lado **Centre** corta unha fenda ao longo da liña do tramo: o corte queima os dous lados e non se conserva ningún. As pasadas de repaso tamén funcionan en tramos abertos. Cada pasada de repaso volve entrar desde fóra do material polo extremo inicial do tramo. Unha pasada de repaso invertida nun tramo aberto rexéitase cunha mensaxe que a nomea.

**Conicidade.** Un **Taper angle** positivo ensancha o perfil cara abaixo desde o plano superior; un negativo estréitao. A máquina debe declarar unha conicidade máxima. Un valor de conicidade distinto de cero rexéitase ao aplicar (Apply) se falta `edm.max_taper_deg`, se o ángulo o supera ou se unha máquina U/V non ten planos das guías. As máquinas U/V usan a xeometría das súas guías. Os controis con palabra de ángulo, en cambio, precisan en `edm.taper_angle` unha dirección explícita do ángulo positivo e unha regra de esquina, ademais dos códigos de conicidade. CamCraft modela as regras de esquina `mitre` e `cone`. Rexéitase un movemento de entrada cónico (cone) que se atope cunha esquina; mova o burato inicial. Un control con palabra de ángulo non pode cortar perfís superior e inferior diferentes.

**Perfís de 4 eixes.** Seleccione un perfil superior no plano superior e un perfil inferior no plano inferior. Escolla o emparellamento por lonxitude de arco ou **By sync points**, e axuste **Twist tolerance**. Os pares de sincronización pódense teclear ou recoller con **Pick sync points in the viewport**: prema nun vértice do perfil superior e despois nun vértice do perfil inferior. **Apply** garda os pares. Un abano pode manter un extremo quieto mentres o outro percorre un tramo. Rexéitanse os pares en orde cruzada, as xeratrices idénticas e unha volta completa ambigua nun extremo. Os tramos abertos separados non se unen para formar un perfil; seleccione unha cara ou unha soa cadea pechada de arestas.

Onde os dous perfís xiran un respecto do outro, un fío recto non pode apoiarse na superficie que hai entre eles: queda separado dela ata o valor da tolerancia de torsión. **Stand off** indica onde. **Only where the surface twists** (o predeterminado) fai o corte de cada tramo recto á medida e separa o fío unicamente na torsión. **The same all round** separa todos os tramos tanto como o necesite o peor. Unha torsión que precise máis que a tolerancia rexéitase no lugar onde está.

**Tolerancia para verificar.** A comprobación previa ao posprocesamento le as facetas do modelo. As facetas dun modelo por transición sobresaen da súa superficie verdadeira ata o valor da tolerancia de corda coa que se facetou o modelo, polo que un corte de 4 eixes correcto pode interpretarse como un corte non desexado na peza duns poucos micrómetros. Indique esa tolerancia en **Verify tolerance** do corte: a comprobación permite entón que a largura do corte entre nas facetas nesa cantidade e non máis, e o informe indica a lectura máis profunda que deu por boa. 0 (o predeterminado) comproba as facetas tal como son. Un corte non desexado na peza rexéitase sempre indicando a lectura máis profunda a calquera altura, para que poida ver se a tolerancia do modelo o explica. O valor debe ser inferior ao desprazamento do corte e como máximo 0.25 mm.

Un corte cun **Taper angle** avalíase segundo a tolerancia de corda que garante o propio importador, 0.005 mm. Un modelo que se importou con fidelidade reducida nunca amplía esa tolerancia: un modelo groseiro fai a comprobación máis estrita, non máis laxa. Un modelo cuxa precisión CamCraft non coñece (un proxecto gardado antes de que CamCraft rexistrase a fidelidade da malla) rexéitase cunha mensaxe que nomea o modelo; impórteo de novo para que a comprobación teña unha precisión coñecida.

**Esquinas interiores.** En **Geometry**, **Sharp inside corners at the wire radius** está desactivado de maneira predeterminada: unha esquina, rañura ou estreitamento aos que o corte non pode chegar rexéitase. Actíveo só cando o raio de esquina propio do fío sexa aceptable. A traxectoria mantén o raio do fío + o oco de chispa nunha esquina interior viva, e as súas notas indican o peor resto sen cortar e a súa situación. Por exemplo, un fío de 0.25 mm cun oco de chispa de 0.02 mm deixa un raio de esquina de 0.145 mm. O límite permitido admite esquinas vivas de 60 graos ou máis; non admite calquera rañura estreita nin esquinas agudas. Un rexeitamento que di "even with sharp inside corners stated" (mesmo coas esquinas interiores vivas indicadas) significa que o material sobrante supera ese raio do fío + oco de chispa. Abra a esquina ata polo menos 60 graos, redondéea no modelo ou escolla unha condición con fío máis fino.

A nota tamén nomea as entalladuras estreitas: unha entalladura pouco profunda ou unha rañura máis estreita que o dobre da suma do raio do fío e o oco queda sen cortar, e a nota indícao con esa largura. Con pasadas lixeiras de acabado, a nota indica o que deixa a última pasada, porque ningunha pasada queda máis preto do perfil que a última; remata con "(after the last pass, skim N)" e substitúe a nota da pasada de desbaste.

<a id="agie-wire-edm-agievision"></a>

## Electroerosión por fío Agie (AgieVision)

Monte a **AGIECUT Classic 2S (template)** e configúrea para a máquina instalada. Nos axustes **EDM** da máquina, engada a condición de desbaste `AGIE_QN2` para aceiro de matrices para traballo en frío (material 0001) e fío Berco Cut de 0.25 mm. Estableza o oco de vista previa en 0.005 mm. Use unha peza en bruto rectangular dentro do ámbito XY de 350 × 250 mm, coa primeira orixe de traballo, sen rotación, na cara superior da peza en bruto. O oco de vista previa sitúa o fío en CamCraft. O control usa a súa propia tecnoloxía para aplicar o desprazamento ao contorno nominal.

Xere un **Wire Contour** vertical e seleccione **Electroerosión por fío Agie (AgieVision)** en **Post**. Escolla **One program** e un novo directorio de traballo. Estableza **Separation cut length (mm)** en 1.0 para os cortes pechados e en 0 para un tronzado aberto. O traballo ábrese con cero pasos de erosión. Manteña xuntos os seus ficheiros ISO, SBR e SBL. Revise a calidade efectiva e asigne no control a tecnoloxía TECCUT correspondente. Comprobe o cero de traballo real, o percorrido e os desprazamentos en FORMALCHECK e GRAFICHECK antes de cortar. Nos cortes pechados, comprobe a separación e o apoio de cada peza liberada.

### Espesor da peza en bruto e desprazamentos en QN2

Para un punzón modelado, QN2 acepta os espesores de peza en bruto medidos que aparecen abaixo. A matriz, o tronzado aberto recto, o grupo de dous punzóns e o punzón con arcos DXF requiren, cada un, unha peza en bruto de 20 mm. As cotas da táboa están en milímetros.

| Espesor da peza en bruto | Desbaste | Repaso 1 | Repaso 2 | Repaso 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft usa o desprazamento de desbaste medido para o espesor seleccionado para comprobar as esquinas. A marxe nas caras rectas inclúe o raio do fío e arredóndase cara arriba a 0.4 mm con estes espesores. As esquinas exteriores vivas poden requirir máis espazo. O posprocesador rexeita os espesores que non están na táboa.

### Punzón modelado con esquinas interiores

Use un único sólido pechado e vertical con extremos planos nos planos da peza en bruto. Seleccione o punzón completo e estableza **Side** en **Punch**. Confirme **Freed piece captured**. Coloque o burato de enfiado completo de 2 mm no material sobrante, dentro da peza en bruto. O movemento de entrada perpendicular precisa polo menos 3 mm desde o burato e polo menos 3 mm de cara recta a cada lado da entrada.

Unha entalladura cara a dentro pode ser válida se o desprazamento de desbaste chega a cada esquina nominal cun erro máximo de 0.002 mm. CamCraft tamén comproba que cada segmento poida acomodar as súas unións nas esquinas e que o fío, ao longo de todo o seu movemento, non toque as caras non adxacentes. Rexeita unha entalladura demasiado estreita ou un punzón sen un movemento de entrada libre desde unha cara exterior.

### Abertura pasante convexa

En **Geometry**, seleccione todo o bordo superior dunha abertura pasante convexa nunha placa vertical de 20 mm e estableza **Side** en **Die**. Confirme **Freed piece captured** cando o amarre suxeite o retallo. CamCraft compara o bordo seleccionado coa abertura de altura completa e rexeita un fondo cego, un bordo incompleto ou o bordo exterior da placa.

Coloque o burato de enfiado completo de 2 mm dentro da abertura. O movemento de entrada debe chegar a unha parede recta desde dentro da abertura e non tocar as outras paredes. CamCraft comproba a placa que se conserva e o alcance das esquinas co desprazamento de desbaste de 0.245 mm. Unha esquina en escuadra non supera a comprobación de alcance. O traballo indica o lado da matriz, polo que o control aplica o desprazamento cara ao interior da abertura.

### Tronzado aberto recto

En **Geometry**, seleccione unha aresta recta, paralela a X ou a Y, do sólido de altura completa que se conserva e que chegue a caras opostas dunha peza en bruto de 20 mm. Escolla **Left** ou **Right** para situar a largura do corte no lado sobrante e desmarque **Start hole stated**. Estableza **Run-out clearance** en 3.6 mm como máximo.

En **Passes**, confirme **Both pieces clamped through all passes** e **Stock centered in installed XY travel**. O posprocesador prolonga o corte 4 mm fóra do material en cada extremo e coloca un punto de entrada e outro de saída, distintos, ambos desprazados 3 mm cara ao lado sobrante. Comproba as esquinas da peza en bruto e o percorrido co desprazamento de desbaste e o raio do fío. O amarre rexistra o lado escollido e dous puntos finais fóra do material, con separación cero.

### Dous punzóns nun só traballo

Use dúas operacións **Wire Contour** sobre a mesma peza en bruto de 20 mm e o mesmo amarre. Seleccione un punzón completo diferente para cada operación. Use o mesmo fío e a mesma condición QN2. Indique o burato de enfiado e confirme a captura de cada punzón. As áreas de corte deben ter un espazo libre entre elas ao longo de X ou de Y. Cada área inclúe o punzón, o seu burato e movemento de entrada, a esquina de desbaste máis afastada e o raio do fío. CamCraft rexeita o traballo enteiro se as áreas non se poden separar ao longo de ningún dos dous eixes.

Use un nome de traballo de ata sete letras maiúsculas ou díxitos, que comece por unha letra. O traballo ten dous obxectos ISO, un SBR e un SBL. Asigne a tecnoloxía e comprobe no control a secuencia de liberación de cada «work».

### Punzón circular ou en forma de pista desde DXF

Importe un DXF, sitúeo na cara superior da peza en bruto e seleccione unha cadea pechada en **Geometry** para un **Punch** vertical con captura. Use unha peza en bruto de 20 mm e QN2. Un círculo precisa un raio de 6 a 15 mm e un movemento de entrada radial horizontal ou vertical. Unha forma de pista precisa dous semicírculos tanxentes iguais e dous lados rectos paralelos a X ou a Y, cada un de polo menos 6 mm de longo. Coloque o burato a polo menos 3 mm do perfil e entre na forma de pista por un lado recto con polo menos 3 mm de parede recta a cada lado da entrada.

O posprocesador require que os centros, os raios e os puntos finais estean na grella ISO de cinco decimais. Comproba que o corte de desbaste non toque o resto do debuxo e que quede dentro da peza en bruto. A vista previa usa un polígono arredor dos arcos. O obxecto ISO de AgieVision escribe arcos `G03` nominais en sentido antihorario con centros `I` e `J` incrementais.

### Solicitar CCB035 para un punzón

Para un punzón poligonal pechado en aceiro de 20 mm con fío Berco Cut de 0.25 mm, engada a condición de desbaste `AGIE_BERCO_RA035` co mesmo oco de vista previa de 0.005 mm e selecciónea en **Passes**. O traballo solicita **CCB035** con Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm e a opción de velocidade activada. Ábrese con cero pasos de erosión. Con esta condición rexéitanse outros espesores, as aberturas de matriz, os tronzados abertos, os grupos de punzóns e os punzóns con arcos DXF.

Antes de asignar a tecnoloxía, comprobe que TECCUT mostre `TYPE:VS` e preseleccione `estbca25nsn060b035020`. Comprobe os cinco desprazamentos por orde: 0.234, 0.189, 0.154, 0.139 e 0.129 mm. CamCraft usa o primeiro desprazamento para as súas comprobacións de folgura de desbaste. Deteña o proceso se a tecnoloxía ou os desprazamentos son diferentes. Ra 0.35 µm é o acabado de superficie solicitado.

### Solicitar Cobra Cut D 0.25 mm para un punzón de 40 mm

Para un punzón poligonal pechado en aceiro de 40 mm con fío Cobra Cut D de 0.25 mm, engada a condición de desbaste `AGIE_COBRA_RA030` (calidade **CCD030**, Ra 0.30 µm, 4 pasadas) ou `AGIE_COBRA_RA070` (calidade **CCD070**, Ra 0.70 µm, 3 pasadas) co mesmo oco de vista previa de 0.005 mm. Tanto a peza como o «work» establecen o fío Cobra. Comprobe os desprazamentos por orde: 0.250, 0.170, 0.145 e 0.135 mm para CCD030; 0.245, 0.165 e 0.140 mm para CCD070. Con estas condicións rexéitanse outros espesores, as aberturas de matriz, os tronzados abertos, os grupos de punzóns e os punzóns con arcos DXF.

### Inspección nominal para Classic Cut 2S

Use **Setup → Post → Agie nominal inspection** para crear un amarre de inspección a partir dunha abertura DXF pechada. Use unha peza en bruto de referencia de 10 mm co cero Z de traballo na súa cara superior e unha ferramenta de fío de 0.25 mm. Especifique o centro dun burato de enfiado de 3 mm que caiba por completo dentro da abertura. Seleccione a operación gardada e use **Export Agie inspection setup**.

A exportación para AgieVision contén a xeometría nominal e cero pasos de traballo. Úsea para inspeccionar a xeometría no control. Consulte o [procedemento de exportación de inspección](@/guide/automate/mcp.md#agie-nominal-inspection) para os comandos de CLI e MCP e as mensaxes de comprobación do control.

## Rexeitamentos de Wire Contour

Ao premer **Apply** ou na creación, sobre a condición:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (un Wire Contour precisa unha máquina de electroerosión por fío montada no seu amarre; as condicións EDM da máquina indican o diámetro do fío e o oco de chispa);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (un Wire Contour non nomea ningunha condición EDM do fío; escolla unha das da máquina): escolla unha no separador Passes (pasadas); "it states none - add edm.conditions to the machine file" significa que o ficheiro da máquina non contén ningunha;
- "machine ... states no EDM condition \"...\" (it states ...)": o identificador non está no ficheiro da máquina;
- "machine ...: EDM condition \"...\" states no gap" (ou "no wire_diameter"): engada a esa condición o número que falta.

Ao premer **Generate**, sobre a xeometría e o burato previo para enfiar o fío (cada mensaxe comeza por "wire contour:"):

- "no profile to cut" (non hai ningún perfil para o corte);
- Un perfil aberto con lado Die ou Punch: use Left ou Right para un corte aberto admitido. Varios perfís pechados precisan operacións e puntos de inicio separados.
- "the profile crosses itself - a wire path cannot cross its own kerf" (o perfil crúzase consigo mesmo: unha traxectoria de fío non pode cruzar a súa propia largura de corte);
- Un perfil sen área, ou un estreitamento, unha rañura ou unha esquina interior máis pechados do que permite a largura do corte: corrixa o perfil ou use unha condición de fío máis fino.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (non se indicou ningún burato previo: o corte dun perfil pechado comeza nun punto de enfiado, e o fío non se pode enfiar a través de material sólido): marque **Start hole stated** e indique X e Y;
- Un burato previo sobre a traxectoria ou dentro do seu desprazamento pola largura do corte: afaste máis o burato do perfil. Nunha matriz, o fío enfíase dentro do retallo; nun punzón, enfíase fóra da peza que se conserva.
- "the workpiece's bottom (...) does not stand below its top (...)" (o fondo da peza non queda por debaixo da súa parte superior).

Pode premer nunha mensaxe que nomea un lugar para encadralo na vista. Para outras mensaxes, consulte [Resolución de problemas](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Electroerosión por penetración

Unha máquina de electroerosión por penetración (die-sink) erosiona unha cavidade facendo avanzar un eléctrodo conformado cara abaixo en Z ata o interior da peza; a cara do eléctrodo cópiase na peza, aumentada nun oco de faísca. CamCraft inclúe dous tipos de penetración: **Sinker Burn**, unha penetración ata a profundidade (cunha órbita opcional no fondo), e **Sinker Side Burn**, a mesma penetración seguida dun movemento lateral que despraza unha parede cara a fóra.

**Unha máquina de electroerosión por penetración.** Os dous tipos necesitan un amarre cuxo ficheiro de datos da máquina declare o tipo `sinker_edm`, e ese ficheiro debe indicar un eixe Z ("Z axis: required for a sinker EDM machine"). Non se inclúe ningún ficheiro de máquina de penetración. O grupo da cinta **Sinker EDM** só aparece cando hai montada unha máquina deste tipo. En calquera outra máquina a operación rexéitase ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), e unha máquina de electroerosión por penetración non admite traballos de fresado, torneadura, plasma nin fío.

**O eléctrodo é unha ferramenta da biblioteca.** A diferenza do fío, o eléctrodo é unha ferramenta do tipo **Sinker electrode** na biblioteca de ferramentas. A súa cara pode ser un bloque rectangular de esquinas vivas ou un contorno pechado extruído ao longo de Z. O comando MCP `electrode_from_faces` obtén un eléctrodo a partir das caras dunha cavidade, incluídos os baleirados redondeados, as formas en L e os rectángulos xirados. Use `list_features` para identificar o fondo nivelado e todas as paredes verticais planas. Indique esas seleccións, un `undersize` ou un id de `condition` da máquina (non os dous), o `stub` do portaferramentas e o desprazamento `pickup`. Un raio de `orbit` opcional tamén reduce o contorno do eléctrodo. A comprobación da erosión aplica o oco de faísca da condición á cara obtida. Na páxina da ferramenta:

| Campo da ferramenta | Significado |
|---|---|
| Tamaño X do eléctrodo | o tamaño ao longo de X da cara que erosiona |
| Tamaño Y do eléctrodo | o tamaño ao longo de Y da cara que erosiona |
| Lonxitude de corte | a lonxitude do eléctrodo por debaixo do portaferramentas: a maior profundidade á que pode erosionar sen enterrar o portaferramentas |
| Lonxitude do mango | o desprazamento de toma, desde a cara superior do eléctrodo ata o punto de toma desde o que o control o mide |

Nun eléctrodo obtido dun corpo, X e Y son as dimensións máximas do contorno. O proxecto e a biblioteca de ferramentas conservan ese contorno; rexéitase cambiar un tamaño sen un contorno que coincida. A previsualización da ferramenta segue a ser rectangular, polo que non mostra a sección real do corpo.

Un eléctrodo non fai xirar ningún fuso, así que as súas rpm son 0 e non ten raio de esquina. A ferramenta rexéitase cando indica outra cousa:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (un eléctrodo de penetración non fai xirar ningún fuso: as súas rpm deben ser cero);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (un eléctrodo de penetración indica o seu tamaño Y na largura; o seu diámetro é o tamaño X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (a cara dun eléctrodo de penetración ten esquinas vivas: non se modela un raio de esquina).

Unha operación de penetración só monta un eléctrodo de penetración, e ningún outro tipo de operación monta un: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (non hai ningún eléctrodo de penetración nas ferramentas; unha operación Sinker Burn fai o corte cun: engádao á biblioteca de ferramentas), ou "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (unha operación Sinker Burn fai o corte cun eléctrodo de penetración).

**Condicións.** O ficheiro de datos da máquina enumera as súas condicións en `edm.conditions`, igual que na electroerosión por fío. Unha condición de penetración indica un `gap` (o oco de faísca por lado, maior que 0 e como máximo 0.5 mm) e pode indicar un `undersize` (a redución de tamaño do eléctrodo por lado que require, como máximo 1 mm e non menor que o oco); nunca indica un `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). A erosión só le o oco: a punta do eléctrodo detense a esa distancia por riba do fondo da erosión.

**Órbitas.** Unha operación Sinker Burn pode orbitar no fondo. O ficheiro de datos da máquina indica que patróns ofrece o seu control, en `edm.orbits` (cada un cun `kind` - `circular`, `vector` ou `planetary` - e a `word` propia do control para el), e o maior raio de órbita que permite, `edm.max_orbit_radius`. Ningunha das dúas cousas se dá por suposta: unha máquina que non enumera órbitas non admite ningunha, e unha que non indica un máximo tampouco admite ningunha.

**Posprocesado.** O posprocesador "Sinker EDM (ISO)" serve para unha máquina de electroerosión por penetración, e é o único que o fai: calquera outro posprocesador detense con "... does not serve ..., a sinker EDM machine". Escribe el mesmo as palabras de movemento e toma todos os códigos de electroerosión de `edm.codes` no ficheiro de datos da máquina: a palabra de unidades (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opcionalmente `{f}`) e `end`. Un código que a máquina non indica detén o posprocesador, que o nomea na mensaxe. Escribe unha operación Sinker Burn recta e avances laterais aliñados cos eixes para unha operación Sinker Side Burn. Un avance lateral debe manter Z constante e unha velocidade de avance positiva. A máquina debe fornecer `edm.codes.side` con `{x}`, `{y}`, `{z}` e `{f}`. Rexéitase un movemento lateral inferior á resolución do programa. Unha condición que non figura en `edm.conditions` da máquina e unha órbita rexéitanse cunha mensaxe que as nomea. Non se probou nun control de electroerosión real.

**Verificación.** O veredicto do programa fai o corte na peza en bruto coa cara do eléctrodo, ampliada no oco de faísca, en cada movemento. Un eléctrodo obtido dun corpo usa o seu contorno real; un eléctrodo rectangular usa a súa caixa. A vista da peza en bruto aínda non debuxa un eléctrodo de penetración e indícao: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (a vista da peza en bruto aínda non pode representar o eléctrodo de penetración: é o veredicto do programa o que avalía a erosión).

## Sinker Burn

<!-- catalog:examples:start -->
**Casos de exemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vista lateral dun eléctrodo que penetra nunha cavidade e se retrae.](../../../operation-paths.svg#SinkerBurn)

**Para:** erosionar unha cavidade coa forma da cara do eléctrodo, en liña recta cara abaixo en Z. O eléctrodo desprázase en avance rápido ata o plano de aproximación por riba do punto de erosión, baixa en avance ata a profundidade de erosión (coa punta a un oco de faísca por riba do fondo da erosión), opcionalmente orbita alí para abrir a cavidade cara aos lados e volve subir en avance rápido. Escóllaa para unha cavidade cega, un nervio ou un detalle que unha ferramenta de fresado non pode acadar; unha operación é unha penetración nun punto.

**Seleccións:** o punto de erosión escríbese como X e Y; é o centro da cara do eléctrodo. Unha órbita ten ademais as filas opcionais **Orbit start stated** e **Orbit exit stated** con coordenadas X e Y escritas. Unha operación Sinker Side Burn ten as filas **Side move start stated** e **Side move exit stated**. Son puntos escritos, non seleccións na vista. Unha penetración recta sen órbita non admite puntos de inicio nin de saída.

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Xeometría | Erosión en X / Erosión en Y | 0 / 0 |
| Xeometría | Condición de electroerosión | (baleiro): escriba o id da condición da máquina |
| Alturas | Plano de aproximación | o plano de seguridade do borrador |
| Alturas | Parte superior da peza | parte superior do modelo |
| Alturas | Referencia do fondo da cavidade | parte inferior do modelo |
| Pasadas | Profundidade desde | Parte superior da peza (profundidade cara abaixo); ou Fondo da cavidade (separación cara arriba); ou Punta do eléctrodo (cara abaixo desde a aproximación) |
| Pasadas | Profundidade | 5 mm |
| Pasadas | Orbitar | Ningunha (penetración simple); ou Circular, Vectorial, Planetaria |
| Pasadas | Raio da órbita | 0.1 mm cando se escolle un patrón por primeira vez |
| Pasadas | Vectores (só Vectorial) | 4, de 1 a 72 |
| Pasadas | Voltas (só Planetaria) | 1, de 1 a 20 |
| Avances | Avance servocontrolado | 50 mm/min |

Non hai lapela Lead in / Lead out: o eléctrodo entra en liña recta cara abaixo.

**Profundidade.** A profundidade mídese desde a referencia que escolla: cara abaixo desde a parte superior da peza, cara arriba desde a referencia do fondo da cavidade (unha separación que se deixa por riba dela; con 0 erosiónase exactamente ata ela) ou cara abaixo desde o plano de aproximación. Escolla a que escolla, o fondo da erosión non pode sobrepasar a referencia do fondo da cavidade nin o punto máis baixo do modelo, e debe quedar por debaixo da parte superior da peza.

**Órbita.** Unha órbita circular percorre unha vez un círculo co raio da órbita no fondo da erosión; unha órbita vectorial sae e volve ao longo do número indicado de direccións repartidas uniformemente; unha órbita planetaria avanza en espiral cara a fóra durante o número indicado de voltas e despois percorre o círculo. Todas volven ao centro antes da retirada. O patrón debe ser un dos que enumera a máquina e o raio non debe superar o seu máximo.

As notas da traxectoria xerada indican a profundidade e a referencia, o fondo da erosión e a Z da punta, o oco de faísca e a referencia do fondo da cavidade, e o patrón, o raio e o número de movementos da órbita.

**Dimensionamento de desbaste e acabado.** **Electrode pass** selecciona Single electrode, Rough (undersized) (desbaste, con tamaño reducido) ou Finish (to size) (acabado, á medida). Rough e Finish tamén indican **Finished cavity X/Y**. A redución de tamaño da condición determina o tamaño do eléctrodo. A comprobación do tamaño inclúe o dobre da suma do oco de faísca e o raio da órbita en XY. Un desbaste debe quedar dentro da cavidade rematada; un acabado debe acadar o tamaño desta. A separación da punta respecto do fondo é a redución de tamaño menos o raio da órbita. Unha órbita vectorial de acabado necesita un número de direccións divisible por catro para acadar as catro paredes. Rexéitase unha órbita que erosione de máis ou que deixe un acabado sen chegar á medida.

**Capas e desgaste.** **Layer step** pode dividir a penetración en capas. **Measured wear** e **Measured over** indican a lonxitude perdida en relación coa profundidade erosionada. Os dous valores son obrigatorios xuntos. O desgaste medido ten prioridade sobre a taxa da condición; sen ningún dos dous, a erosión queda sen compensar. As notas da traxectoria indican a taxa, o paso de capa, a posición máis profunda ordenada á punta e a lonxitude restante do eléctrodo. A compensación segue suxeita ás comprobacións do fondo e da lonxitude do eléctrodo.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Casos de exemplo**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vista lateral dun eléctrodo que penetra, se move cara a unha parede e regresa.](../../../operation-paths.svg#SinkerSideBurn)

**Para:** mover unha pequena distancia cara a fóra unha parede dunha cavidade erosionada, despois da penetración. O eléctrodo penetra como nun Sinker Burn, logo avanza lateralmente ao longo dun eixe na cantidade que se indique, regresa ao centro e sobe en avance rápido. Escólleo para dar o acabado ou levar á medida un lado dunha cavidade cun eléctrodo fabricado con submedida; para un agrandamento uniforme en todos os lados, use no seu lugar un Sinker Burn con órbita.

As lapelas Geometry, Heights e Feeds, así como **Depth from** e **Depth** en Passes, son as do Sinker Burn, cos mesmos valores predeterminados. En lugar da órbita, Passes ten:

| Lapela | Axuste | Predeterminado |
|---|---|---|
| Pasadas | Parede que se erosiona | Parede +X; ou parede -X, parede +Y, parede -Y |
| Pasadas | A parede desprázase | 0.1 mm |
| Pasadas | Submedida do eléctrodo | 0.2 mm (por lado) |

**Marxe admisible.** O eléctrodo é máis pequeno que a cavidade rematada na súa submedida en cada lado; a separación de descarga xa ocupa parte dela. Por iso, a parede pode desprazarse como máximo a submedida menos a separación da condición. Un movemento maior erosionaría a peza e rexéitase cunha mensaxe que o nomea; nunca se acurta automaticamente. Os números iniciais son un borrador para editar, non valores para a súa máquina.

As notas da traxectoria xerada indican o movemento e a súa parede, o Z de erosión e o Z da punta, a submedida, a separación de descarga e a marxe admisible restante.

Side Burn tamén ofrece **Layer step**, **Measured wear** e **Measured over**. Só se aplica o desgaste axial medido; a taxa de desgaste da condición por si soa non compensa un side burn. O movemento lateral e o retorno execútanse na última posición compensada da punta. O desgaste lateral non alonga o movemento lateral.

## Rexeitamentos de Sinker

Ao premer **Apply** ou na creación, os relativos aos números dun side burn (cada un comeza por "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (a cantidade lateral non move ningunha parede; indique unha cantidade positiva e finita);
- "an electrode undersize of ... per side is not a finite, non-negative number" (a submedida do eléctrodo por lado non é un número finito e non negativo);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (o movemento lateral erosiona a peza porque supera a submedida do eléctrodo por lado);
- unha vez indicada unha condición, tamén os rexeitamentos relativos á condición e á marxe admisible que se enumeran máis abaixo, en Generate.

Ao premer **Generate**, os relativos á máquina e á condición (os do side burn din "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (un Sinker Burn execútase nunha máquina de electroerosión por penetración; a máquina do amarre é doutro tipo);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (o Sinker Burn non indica ningunha condición de EDM; indique unha das da máquina, xa que a súa separación de descarga sitúa o eléctrodo): escriba unha na lapela Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (a máquina non ten sección de EDM e, polo tanto, tampouco a condición): engada unha sección `edm` con `conditions` ao ficheiro de datos da máquina;
- "machine ... states no EDM condition \"...\"" (a máquina non declara esa condición de EDM): o id non está no ficheiro de datos da máquina;
- "machine ...: EDM condition \"...\" states no gap" (a condición de EDM non indica a separación): engada a separación a esa condición.

Sobre a órbita (só Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (a máquina non inclúe esa órbita; erosione sen órbita ou escolla un patrón que a máquina ofreza);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (a máquina non indica o raio máximo de órbita, así que a órbita non se pode comprobar);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (o raio da órbita supera o raio máximo de órbita da máquina);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (a órbita con ese raio non produce ningún movemento; indique un raio positivo).

Sobre a profundidade e o eléctrodo (cada un comeza por "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (a profundidade indicada non erosiona nada; indique unha profundidade positiva);
- "the servo feed ... must be positive" (o avance servo debe ser positivo);
- "the cavity floor datum (...) stands above the work top (...)" (a referencia do fondo da cavidade está por riba da cara superior da peza);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (a profundidade pasa da referencia do fondo da cavidade): erosione a menos profundidade, ou baixe a referencia se a cavidade realmente é máis profunda;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (a profundidade pasa do fondo do modelo);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (o fondo da erosión non entra na peza);
- "the approach plane Z ... must stand above the work top Z ..." (o plano de aproximación debe estar por riba da cara superior da peza): suba o plano de aproximación na lapela Heights;
- Unha separación de descarga tan grande como a profundidade de erosión: erosione a máis profundidade ou seleccione unha separación menor para que o eléctrodo entre na peza.
- Unha erosión máis profunda que a lonxitude do eléctrodo: use un eléctrodo máis longo ou erosione a menos profundidade para que o portaferramentas quede por riba da peza.

Sobre a marxe admisible do side burn (cada un comeza por "sinker side burn:"):

- Unha separación maior que a submedida do eléctrodo: escolla unha condición cuxa separación caiba na submedida.
- Un movemento maior que a submedida menos a separación: mova menos a parede ou use un eléctrodo con maior submedida.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (un Sinker Side Burn móvese ao longo dun só eixe e non admite órbita; para orbitar, use un Sinker Burn).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=gl&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
